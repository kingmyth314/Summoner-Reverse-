// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module sndstream (the sound streams:
// vsdk/unnamed_sndstream_0x566560.cpp, 26 functions) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_SNDSTREAM. Not original code. Notes: src/rust/notes/sndstream.md.
//
// What is here:
//   1. the public names of the unit (the C++ bodies are cpp_* in the unit's rename window): in --rust they call the
//      Rust (src/rust/pathfinding/src/sndstream.rs); in --rust-check they compare;
//   2. the world calls of the Rust (sndstream_w_*): the DirectSound buffer methods through the interface pointers (in
//      the 64-bit build these are helper_sound's proxies, so they reach ds_shim_dsb_*), mmio / ACM / the multimedia
//      timer through ds_shim_<API> (modern/ds_shims.h), and the "side calls" the shims do not see (the critical
//      section, LoadLibraryA / FreeLibrary, malloc / free), which the unit's check build routes here too;
//   3. the check mode (RUST_SNDSTREAM_CHECK): the C++ first, its device calls recorded by the shims
//      (ds_shim_rec_begin / _end) and its side calls by this file; the state written back; the Rust replayed
//      (ds_shim_replay_begin / _end: no device call is made twice, no sound plays twice, no buffer or timer is created
//      twice); then results, state, the caller's buffers, the side calls and the device calls compared, and the C++'s
//      state written back. All check state is per thread (thread_local), so the stream timer's thread compares
//      `snd_timer_proc` on its own thread, under snd_stream_lock (taken here first, the order the game already uses);
//   4. the report (rust sndstream: ... lines) from the frame hook.
#if defined(RUST_SNDSTREAM) && !defined(RUST_SNDSTREAM_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <mmsystem.h>
#include <mmreg.h>
#include <msacm.h>
#include <string.h>
#include <stdlib.h>
#include "vsdk/snd/unnamed_sndstream_0x566560.h"
#include "engine/rust/sndstream_rust.h"
#if defined(MODERN_BUILD) && defined(_WIN64) && __has_include("modern/ds_shims.h")
#include "modern/ds_shims.h"
#endif
#include "experimental/experimental.h"
#include "engine/rust/rust_glue.h"

// The check needs the shims' record / replay (helper_sound, round 9). Without them every function runs the C++ only.
#if defined(DS_SHIMS) && defined(RUST_SNDSTREAM_CHECK)
#define SX_CAN_CHECK 1
#else
#define SX_CAN_CHECK 0
#endif
#ifdef DS_SHIMS
#define SX_API(n) ds_shim_##n
#else
#define SX_API(n) n
#endif

// ---- the callbacks the Rust passes: the public names, as the C++ bodies pass them ------------------------------------
extern "C" LPTIMECALLBACK const sndstream_cb_timer_proc = snd_timer_proc;
extern "C" ACMDRIVERENUMCB const sndstream_cb_enum = acm_driver_enum_callback;

// ---- the planted faults (acceptance; sndstream.rs, PLANT_*) ------------------------------------------------------------
static struct sx_plant {
    sx_plant()
    {
#ifdef SNDSTREAM_PLANT_FAULT
        rs_sndstream_plant_fault |= 1;
#endif
#ifdef SNDSTREAM_PLANT_FAULT_ACM
        rs_sndstream_plant_fault |= 2;
#endif
    }
} sx_plant_init;

// ---- the module, its report -----------------------------------------------------------------------------------------
enum {
    F_START_TIMER, F_TIMER_PROC, F_KILL_TIMER, F_GET_WRITABLE, F_FILL_ACM, F_FILL_PCM, F_FILL_SILENCE, F_STOP, F_REWIND,
    F_SERVICE, F_FIND_FREE, F_START, F_INIT, F_CLOSE_ALL, F_ENUM_CALLBACK, F_ACM_OPEN, F_ACM_CLOSE_STREAM, F_ACM_CONVERT,
    F_ACM_SIZE, F_ACM_SIZE_B, F_ACM_INIT, F_ACM_CLOSE, F_WAV_OPEN, F_WAV_DESCEND, F_WAV_READ, F_WAV_CLOSE, F_COUNT
};
static_assert(F_COUNT == RS_SNDSTREAM_COUNT, "the Rust's counters");
static const char *const fn_names[F_COUNT] = {
    "snd_start_timer", "snd_timer_proc", "snd_stream_kill_timer", "snd_stream_get_writable", "snd_stream_fill_acm",
    "snd_stream_fill_pcm", "snd_stream_fill_silence", "snd_stream_stop", "snd_stream_rewind", "snd_stream_service",
    "snd_stream_find_free", "snd_stream_start", "snd_stream_init", "snd_stream_close_all", "acm_driver_enum_callback",
    "acm_stream_open", "acm_stream_close", "acm_convert", "acm_stream_size", "acm_stream_size_b", "acm_init", "acm_close",
    "wav_open", "wav_descend_data", "wav_read", "wav_close",
};
static const unsigned char fn_checked[F_COUNT] = {
    SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK,
    SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK,
    SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK, SX_CAN_CHECK,
    SX_CAN_CHECK, SX_CAN_CHECK,
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "sndstream", F_COUNT, fn_names, rs_sndstream_counters, fn_checked);
#ifdef RUST_SNDSTREAM_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
// Counted from two threads (the game's and the stream timer's): atomic adds.
static inline unsigned long long sx_add(unsigned long long *p) { return __atomic_add_fetch(p, 1, __ATOMIC_RELAXED); }
static unsigned long long sx_nested_other;   // calls inside another module's check (C++ only)
static unsigned long long sx_off_thread;     // compared calls on a thread other than the first one seen
static unsigned long long sx_skipped_other;  // side calls skipped inside another module's replay (see sx_other_replay)

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[240];
    snprintf(extra, sizeof extra, "; %llu calls inside another module's check (C++ only), %llu compared off the game thread, "
             "%llu side calls skipped in another module's replay",
             (unsigned long long)__atomic_load_n(&sx_nested_other, __ATOMIC_RELAXED),
             (unsigned long long)__atomic_load_n(&sx_off_thread, __ATOMIC_RELAXED),
             (unsigned long long)__atomic_load_n(&sx_skipped_other, __ATOMIC_RELAXED));
    rg_report(&M, &fmt, check, when, check ? extra : NULL);
}
static void report_at_exit() { report("at exit"); }
void rust_sndstream_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust sndstream: %s%s", check ? "check mode (--rust-check)" : "--rust",
                check && !SX_CAN_CHECK ? " without the device shims' replay: every function runs the C++ only" : "");
    if (r == 2)
        report("5 s");
}
#else
void rust_sndstream_frame() {}
#endif
void rust_sndstream_level_loaded() {}

// ---- the world calls of the Rust ------------------------------------------------------------------------------------------
extern "C" {
HRESULT sndstream_w_dsb_get_current_position(void *b, DWORD *play, DWORD *write)
{
    return ((IDirectSoundBuffer *)b)->GetCurrentPosition(play, write);
}
HRESULT sndstream_w_dsb_lock(void *b, DWORD off, DWORD bytes, void **p1, DWORD *n1, void **p2, DWORD *n2, DWORD flags)
{
    return ((IDirectSoundBuffer *)b)->Lock(off, bytes, p1, n1, p2, n2, flags);
}
HRESULT sndstream_w_dsb_unlock(void *b, void *p1, DWORD n1, void *p2, DWORD n2)
{
    return ((IDirectSoundBuffer *)b)->Unlock(p1, n1, p2, n2);
}
HRESULT sndstream_w_dsb_stop(void *b) { return ((IDirectSoundBuffer *)b)->Stop(); }
#ifndef RUST_SNDSTREAM_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
MMRESULT sndstream_w_timeSetEvent(UINT delay, UINT res, LPTIMECALLBACK fn, DWORD_PTR user, UINT flags)
{
    return SX_API(timeSetEvent)(delay, res, fn, user, flags);
}
MMRESULT sndstream_w_timeKillEvent(UINT id) { return SX_API(timeKillEvent)(id); }
MMRESULT sndstream_w_timeBeginPeriod(UINT p) { return SX_API(timeBeginPeriod)(p); }
MMRESULT sndstream_w_timeEndPeriod(UINT p) { return SX_API(timeEndPeriod)(p); }
HMMIO sndstream_w_mmioOpenA(LPSTR path, LPMMIOINFO info, DWORD flags) { return SX_API(mmioOpenA)(path, info, flags); }
MMRESULT sndstream_w_mmioClose(HMMIO h, UINT flags) { return SX_API(mmioClose)(h, flags); }
LONG sndstream_w_mmioSeek(HMMIO h, LONG off, int origin) { return SX_API(mmioSeek)(h, off, origin); }
LONG sndstream_w_mmioRead(HMMIO h, HPSTR buf, LONG n) { return SX_API(mmioRead)(h, buf, n); }
MMRESULT sndstream_w_mmioDescend(HMMIO h, LPMMCKINFO ck, const MMCKINFO *parent, UINT flags)
{
    return SX_API(mmioDescend)(h, ck, parent, flags);
}
MMRESULT sndstream_w_mmioAscend(HMMIO h, LPMMCKINFO ck, UINT flags) { return SX_API(mmioAscend)(h, ck, flags); }
MMRESULT sndstream_w_mmioGetInfo(HMMIO h, LPMMIOINFO info, UINT flags) { return SX_API(mmioGetInfo)(h, info, flags); }
MMRESULT sndstream_w_mmioAdvance(HMMIO h, LPMMIOINFO info, UINT flags) { return SX_API(mmioAdvance)(h, info, flags); }
MMRESULT sndstream_w_mmioSetInfo(HMMIO h, LPCMMIOINFO info, UINT flags) { return SX_API(mmioSetInfo)(h, info, flags); }
MMRESULT sndstream_w_acmDriverDetailsA(HACMDRIVERID id, LPACMDRIVERDETAILSA dd, DWORD flags)
{
    return SX_API(acmDriverDetailsA)(id, dd, flags);
}
MMRESULT sndstream_w_acmMetrics(HACMOBJ obj, UINT metric, LPVOID out) { return SX_API(acmMetrics)(obj, metric, out); }
MMRESULT sndstream_w_acmStreamOpen(LPHACMSTREAM out, HACMDRIVER had, LPWAVEFORMATEX src, LPWAVEFORMATEX dst,
                                   LPWAVEFILTER filter, DWORD_PTR cb, DWORD_PTR inst, DWORD flags)
{
    return SX_API(acmStreamOpen)(out, had, src, dst, filter, cb, inst, flags);
}
MMRESULT sndstream_w_acmStreamClose(HACMSTREAM s, DWORD flags) { return SX_API(acmStreamClose)(s, flags); }
MMRESULT sndstream_w_acmStreamPrepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    return SX_API(acmStreamPrepareHeader)(s, h, flags);
}
MMRESULT sndstream_w_acmStreamConvert(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    return SX_API(acmStreamConvert)(s, h, flags);
}
MMRESULT sndstream_w_acmStreamUnprepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    return SX_API(acmStreamUnprepareHeader)(s, h, flags);
}
MMRESULT sndstream_w_acmStreamSize(HACMSTREAM s, DWORD n, LPDWORD out, DWORD flags)
{
    return SX_API(acmStreamSize)(s, n, out, flags);
}
DWORD sndstream_w_acmGetVersion() { return SX_API(acmGetVersion)(); }
MMRESULT sndstream_w_acmDriverEnum(ACMDRIVERENUMCB cb, DWORD_PTR inst, DWORD flags)
{
    return SX_API(acmDriverEnum)(cb, inst, flags);
}
MMRESULT sndstream_w_acmDriverOpen(LPHACMDRIVER out, HACMDRIVERID id, DWORD flags)
{
    return SX_API(acmDriverOpen)(out, id, flags);
}
MMRESULT sndstream_w_acmDriverPriority(HACMDRIVERID id, DWORD prio, DWORD flags)
{
    return SX_API(acmDriverPriority)(id, prio, flags);
}
MMRESULT sndstream_w_acmDriverClose(HACMDRIVER had, DWORD flags) { return SX_API(acmDriverClose)(had, flags); }
#endif
}

// ---- the per-thread check state, and the side calls ---------------------------------------------------------------------
enum { SX_ENTER, SX_LEAVE, SX_INIT, SX_DELETE, SX_LOADLIB, SX_FREELIB, SX_MALLOC, SX_FREE };
static const char *const sx_side_names[] = { "EnterCriticalSection", "LeaveCriticalSection", "InitializeCriticalSection",
                                             "DeleteCriticalSection", "LoadLibraryA", "FreeLibrary", "malloc", "free" };
enum { SX_MAX_SIDE = 256, SX_MAX_SCRATCH = 16, SX_MAX_POST = 8 };
struct sx_side {
    int kind;
    unsigned long long arg, ret;
};
struct sx_scratch {
    void *p;            // the Rust's block in replay (this file's)
    void *cpp;          // the C++'s block of the same malloc
    size_t n;
};
struct sx_post {        // a caller's buffer the function can write: before, after the C++
    const char *name;
    void *p;
    size_t n;
    unsigned char *pre, *cpp;
};
struct sx_ctx {
    int mode;           // 0 the side calls are made; 1 made and recorded (the C++ side); 2 answered (the Rust side)
    int depth;          // > 0 while this thread compares
    sx_side side[SX_MAX_SIDE];
    int nside, cursor;
    bool side_overflow;
    int side_diffs;
    char side_msg[200];
    sx_scratch scratch[SX_MAX_SCRATCH];
    int nscratch;
    sx_post post[SX_MAX_POST];
    int npost;
    rg_snapshot snap;
};
static thread_local sx_ctx *t_sx;
static sx_ctx *sx_get()
{
    if (!t_sx)
        t_sx = (sx_ctx *)calloc(1, sizeof(sx_ctx));
    return t_sx;
}
static inline int sx_mode() { return t_sx ? t_sx->mode : 0; }
// Another module's check replaying on this thread (ds_layer's, whose Rust calls this unit's public names, which then
// run the C++): the shims answer the device calls, but the side calls are this file's. Those that would undo or repeat
// what the recording side already did (free, InitializeCriticalSection, DeleteCriticalSection) are skipped and counted;
// the rest (the lock, the DLL probe, malloc) are made (a block of the replay side's leaks: check builds only).
static inline bool sx_other_replay()
{
#ifdef DS_SHIMS
    return (!t_sx || t_sx->mode == 0) && ds_shim_mode() == 2;
#else
    return false;
#endif
}

static void sx_side_diff(sx_ctx *x, const char *fmt, ...)
{
    if (x->side_diffs++)
        return;
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(x->side_msg, sizeof x->side_msg, fmt, ap);
    va_end(ap);
}
static void sx_rec(sx_ctx *x, int kind, unsigned long long arg, unsigned long long ret)
{
    if (x->nside >= SX_MAX_SIDE) {
        x->side_overflow = true;
        return;
    }
    x->side[x->nside].kind = kind;
    x->side[x->nside].arg = arg;
    x->side[x->nside].ret = ret;
    x->nside++;
}
// The Rust's side call matched against the next record: true with its result, or false (a difference) when the C++ made
// another call there.
static bool sx_take(sx_ctx *x, int kind, unsigned long long arg, unsigned long long *ret)
{
    if (x->cursor >= x->nside) {
        sx_side_diff(x, "extra %s(%llx) after the C++'s %d side calls", sx_side_names[kind], arg, x->nside);
        return false;
    }
    const sx_side &s = x->side[x->cursor++];
    if (s.kind != kind || s.arg != arg) {
        sx_side_diff(x, "side call %d: rs %s(%llx) cpp %s(%llx)", x->cursor - 1, sx_side_names[kind], arg,
                     sx_side_names[s.kind], s.arg);
        return false;
    }
    *ret = s.ret;
    return true;
}
static unsigned long long sx_unscratch(sx_ctx *x, const void *p)
{
    for (int i = 0; i < x->nscratch; i++)
        if (x->scratch[i].p == p)
            return (unsigned long long)x->scratch[i].cpp;
    return (unsigned long long)p;
}

extern "C" {
void sndstream_w_EnterCriticalSection(CRITICAL_SECTION *cs)
{
    sx_ctx *x = t_sx;
    unsigned long long r;
    if (x && x->mode == 2) {
        sx_take(x, SX_ENTER, (unsigned long long)cs, &r);
        return;
    }
    EnterCriticalSection(cs);
    if (x && x->mode == 1)
        sx_rec(x, SX_ENTER, (unsigned long long)cs, 0);
}
void sndstream_w_LeaveCriticalSection(CRITICAL_SECTION *cs)
{
    sx_ctx *x = t_sx;
    unsigned long long r;
    if (x && x->mode == 2) {
        sx_take(x, SX_LEAVE, (unsigned long long)cs, &r);
        return;
    }
    LeaveCriticalSection(cs);
    if (x && x->mode == 1)
        sx_rec(x, SX_LEAVE, (unsigned long long)cs, 0);
}
void sndstream_w_InitializeCriticalSection(CRITICAL_SECTION *cs)
{
    sx_ctx *x = t_sx;
    unsigned long long r;
    if (x && x->mode == 2) {
        sx_take(x, SX_INIT, (unsigned long long)cs, &r);
        return;
    }
    if (sx_other_replay()) {
        __atomic_add_fetch(&sx_skipped_other, 1, __ATOMIC_RELAXED);
        return;
    }
    InitializeCriticalSection(cs);
    if (x && x->mode == 1)
        sx_rec(x, SX_INIT, (unsigned long long)cs, 0);
}
void sndstream_w_DeleteCriticalSection(CRITICAL_SECTION *cs)
{
    sx_ctx *x = t_sx;
    unsigned long long r;
    if (x && x->mode == 2) {
        sx_take(x, SX_DELETE, (unsigned long long)cs, &r);
        return;
    }
    if (sx_other_replay()) {
        __atomic_add_fetch(&sx_skipped_other, 1, __ATOMIC_RELAXED);
        return;
    }
    DeleteCriticalSection(cs);
    if (x && x->mode == 1)
        sx_rec(x, SX_DELETE, (unsigned long long)cs, 0);
}
// The name is compared by its hash (it is a constant in both: "msacm32.dll").
static unsigned long long sx_str_hash(const char *s)
{
    unsigned long long h = 1469598103934665603ull;
    for (; s && *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
HMODULE sndstream_w_LoadLibraryA(const char *name)
{
    sx_ctx *x = t_sx;
    unsigned long long r = 0;
    if (x && x->mode == 2)
        return sx_take(x, SX_LOADLIB, sx_str_hash(name), &r) ? (HMODULE)r : NULL;
    HMODULE h = LoadLibraryA(name);
    if (x && x->mode == 1)
        sx_rec(x, SX_LOADLIB, sx_str_hash(name), (unsigned long long)h);
    return h;
}
BOOL sndstream_w_FreeLibrary(HMODULE h)
{
    sx_ctx *x = t_sx;
    unsigned long long r = 0;
    if (x && x->mode == 2)
        return sx_take(x, SX_FREELIB, (unsigned long long)h, &r) ? (BOOL)r : FALSE;
    BOOL b = FreeLibrary(h);
    if (x && x->mode == 1)
        sx_rec(x, SX_FREELIB, (unsigned long long)h, (unsigned long long)b);
    return b;
}
// In replay the Rust gets a block of its own (this file frees it after the comparison): never the C++'s, which the C++
// may already have freed on a failure path. Compared by size; the contents by the caller (wav_open's comparison).
void *sndstream_w_malloc(size_t n)
{
    sx_ctx *x = t_sx;
    unsigned long long r = 0;
    if (x && x->mode == 2) {
        if (!sx_take(x, SX_MALLOC, n, &r) || !r)
            return NULL;
        if (x->nscratch >= SX_MAX_SCRATCH) {
            sx_side_diff(x, "more than %d blocks", SX_MAX_SCRATCH);
            return NULL;
        }
        void *p = calloc(1, n ? n : 1);
        x->scratch[x->nscratch].p = p;
        x->scratch[x->nscratch].cpp = (void *)r;
        x->scratch[x->nscratch].n = n;
        x->nscratch++;
        return p;
    }
    void *p = malloc(n);
    if (x && x->mode == 1)
        sx_rec(x, SX_MALLOC, n, (unsigned long long)p);
    return p;
}
// In replay nothing is freed (a block of the Rust's is freed after the comparison); the pointer is compared as the C++'s.
void sndstream_w_free(void *p)
{
    sx_ctx *x = t_sx;
    unsigned long long r;
    if (x && x->mode == 2) {
        sx_take(x, SX_FREE, sx_unscratch(x, p), &r);
        return;
    }
    if (sx_other_replay()) {
        __atomic_add_fetch(&sx_skipped_other, 1, __ATOMIC_RELAXED);
        return;
    }
    if (x && x->mode == 1)
        sx_rec(x, SX_FREE, (unsigned long long)p, 0);
    free(p);
}
}

// ---- the public names ---------------------------------------------------------------------------------------------------
#ifndef RUST_SNDSTREAM_CHECK

MMRESULT snd_start_timer(int delay, int stream) { return rs_sndstream_snd_start_timer(delay, stream); }
void CALLBACK snd_timer_proc(UINT id, UINT msg, snd_callback_param user, snd_callback_param dw1, snd_callback_param dw2)
{
    rs_sndstream_snd_timer_proc(id, msg, user, dw1, dw2);
}
void snd_stream_kill_timer(snd_stream_slot *s) { rs_sndstream_snd_stream_kill_timer(s); }
unsigned int snd_stream_get_writable(int stream) { return rs_sndstream_snd_stream_get_writable(stream); }
int snd_stream_fill_acm(int stream, unsigned int bytes, unsigned int *written)
{
    return rs_sndstream_snd_stream_fill_acm(stream, bytes, written);
}
int snd_stream_fill_pcm(int stream, unsigned int bytes, unsigned int *written)
{
    return rs_sndstream_snd_stream_fill_pcm(stream, bytes, written);
}
int snd_stream_fill_silence(int stream, unsigned int bytes) { return rs_sndstream_snd_stream_fill_silence(stream, bytes); }
void snd_stream_stop(int stream) { rs_sndstream_snd_stream_stop(stream); }
int snd_stream_rewind(int stream) { return rs_sndstream_snd_stream_rewind(stream); }
void snd_stream_service(int stream) { rs_sndstream_snd_stream_service(stream); }
int snd_stream_find_free() { return rs_sndstream_snd_stream_find_free(); }
int snd_stream_start(int buffer, int channel, bool looping) { return rs_sndstream_snd_stream_start(buffer, channel, looping); }
void snd_stream_init() { rs_sndstream_snd_stream_init(); }
void snd_stream_close_all() { rs_sndstream_snd_stream_close_all(); }
BOOL CALLBACK acm_driver_enum_callback(HACMDRIVERID id, snd_callback_param instance, DWORD support)
{
    return rs_sndstream_acm_driver_enum_callback(id, instance, support);
}
int acm_stream_open(WAVEFORMATEX *src, WAVEFORMATEX *dst, HACMSTREAM *out, int bits)
{
    return rs_sndstream_acm_stream_open(src, dst, out, bits);
}
int acm_stream_close(HACMSTREAM s) { return rs_sndstream_acm_stream_close(s); }
int acm_convert(HACMSTREAM s, void *src, DWORD src_len, void *dst, DWORD dst_len, DWORD *dst_used, DWORD *src_used)
{
    return rs_sndstream_acm_convert(s, src, src_len, dst, dst_len, dst_used, src_used);
}
int acm_stream_size(HACMSTREAM s, DWORD dst_bytes) { return rs_sndstream_acm_stream_size(s, dst_bytes); }
int acm_stream_size_b(HACMSTREAM s, DWORD src_bytes) { return rs_sndstream_acm_stream_size_b(s, src_bytes); }
int acm_init() { return rs_sndstream_acm_init(); }
void acm_close() { rs_sndstream_acm_close(); }
int wav_open(const char *path, int offset, HMMIO *out, WAVEFORMATEX **fmt, WAVEFORMATEX **pcm, MMCKINFO *riff)
{
    return rs_sndstream_wav_open(path, offset, out, fmt, pcm, riff);
}
int wav_descend_data(HMMIO *h, MMCKINFO *data, MMCKINFO *riff) { return rs_sndstream_wav_descend_data(h, data, riff); }
int wav_read(HMMIO h, UINT bytes, BYTE *dest, MMCKINFO *ck, UINT *read)
{
    return rs_sndstream_wav_read(h, bytes, dest, ck, read);
}
void wav_close(HMMIO *h) { rs_sndstream_wav_close(h); }

#else // RUST_SNDSTREAM_CHECK

#if !SX_CAN_CHECK
static inline int ds_shim_mode() { return 0; }
static inline void ds_shim_rec_begin() {}
static inline void ds_shim_rec_end() {}
static inline void ds_shim_replay_begin() {}
static inline int ds_shim_replay_end(char *msg, int cap) { (void)msg; (void)cap; return 0; }
#endif

// The stream lock, taken by the comparison of every function that reads or writes snd_streams once the lock exists
// (not snd_stream_init / snd_stream_close_all, which make and delete it). The game takes it before nothing else, so
// taking it first here keeps its order (the main thread calls snd_stream_stop holding it).
static inline void sx_lock() { EnterCriticalSection(&snd_stream_lock); }
static inline void sx_unlock() { LeaveCriticalSection(&snd_stream_lock); }
// The lock exists (set after snd_stream_init's comparison, cleared before snd_stream_close_all's): wav_read and
// acm_convert take it around their comparison then, because the buffer they read into or convert from can be the shared
// ds_stream_src_buffer (ds_stream_read_chunk) that a timer thread comparison writes and puts back meanwhile.
static volatile bool sx_lock_ok;
static inline bool sx_lock_if() { if (!__atomic_load_n(&sx_lock_ok, __ATOMIC_ACQUIRE)) return false; sx_lock(); return true; }

static DWORD sx_first_thread;
static inline void sx_note_thread()
{
    DWORD me = GetCurrentThreadId();
    DWORD zero = 0;
    if (!__atomic_compare_exchange_n(&sx_first_thread, &zero, me, false, __ATOMIC_RELAXED, __ATOMIC_RELAXED) && zero != me)
        sx_add(&sx_off_thread);
}

// One comparison. The order: sx_begin, the snapshot (rg_snap_add) and the caller's buffers (sx_post_add), sx_cpp_begin,
// the C++, sx_cpp_end, the Rust, sx_rs_end, the results (rg_ck_*), sx_finish (state compared, the C++'s written back).
struct sx_run {
    sx_ctx *x;
    rg_check k;
};
static unsigned long long sx_hash(const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    unsigned long long h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++)
        h = (h ^ b[i]) * 1099511628211ull;
    return h;
}
static void sx_begin(sx_run *r, sx_ctx *x, int f)
{
    r->x = x;
    x->depth++;
    r->k.m = &M;
    r->k.f = f;
    r->k.n = 0;
    r->k.why[0] = 0;
    sx_add(&M.checks[f]);
    sx_note_thread();
    rg_snap_clear(&x->snap);
    x->npost = 0;
    x->nside = x->cursor = 0;
    x->side_overflow = false;
    x->side_diffs = 0;
    x->side_msg[0] = 0;
    x->nscratch = 0;
}
static void sx_post_add(sx_run *r, const char *name, void *p, size_t n)
{
    sx_ctx *x = r->x;
    if (!p || !n)
        return;
    if (x->npost >= SX_MAX_POST) {
        rg_note(&r->k, " post ranges full (%s);", name);
        return;
    }
    sx_post &q = x->post[x->npost++];
    q.name = name;
    q.p = p;
    q.n = n;
    q.pre = (unsigned char *)malloc(n);
    q.cpp = (unsigned char *)malloc(n);
}
// The stream functions: the record of the stream (and the "data" chunk of its sound, which wav_read counts down). The two
// shared scratch buffers (ds_stream_src_buffer, snd_acm_out_buf) are not snapshotted or hashed: the game thread's
// stream opens write ds_stream_src_buffer while the timer refills another stream (the original's race), and a Rust
// that wrote wrong bytes there shows in the replay anyway (Convert's source hash, Unlock's bytes).
static void sx_snap_stream(sx_run *r, int stream)
{
    if (stream < 0 || stream >= SND_MAX_STREAMS)
        return;
    snd_stream_slot *s = &snd_streams[stream];
    rg_snap_add(&r->x->snap, "snd_streams[i]", s, sizeof *s);
    if (s->buffer >= 0 && s->buffer < DS_MAX_BUFFERS)
        rg_snap_add(&r->x->snap, "ds_buffers[b].data_ck", &ds_buffers[s->buffer].data_ck, sizeof(MMCKINFO));
}
static void sx_snap_acm(sx_run *r)
{
    RG_SNAP_VAR(&r->x->snap, acm_driver_handle);
    RG_SNAP_VAR(&r->x->snap, acm_dll);
    RG_SNAP_VAR(&r->x->snap, acm_driver_id);
    RG_SNAP_VAR(&r->x->snap, acm_initialized);
}
static void sx_cpp_begin(sx_run *r)
{
    sx_ctx *x = r->x;
    rg_snap_save(&x->snap);
    for (int i = 0; i < x->npost; i++)
        memcpy(x->post[i].pre, x->post[i].p, x->post[i].n);
    sx_add(&M.cpp[r->k.f]);
    x->mode = 1;
    ds_shim_rec_begin();
}
static void sx_cpp_end(sx_run *r)
{
    sx_ctx *x = r->x;
    ds_shim_rec_end();
    x->mode = 0;
    rg_snap_mid(&x->snap);   // the C++'s end state kept, the state before written back
    for (int i = 0; i < x->npost; i++) {
        memcpy(x->post[i].cpp, x->post[i].p, x->post[i].n);
        memcpy(x->post[i].p, x->post[i].pre, x->post[i].n);
    }
    x->mode = 2;
    ds_shim_replay_begin();
}
static void sx_rs_end(sx_run *r)
{
    sx_ctx *x = r->x;
    char msg[400];
    msg[0] = 0;
    int nd = ds_shim_replay_end(msg, sizeof msg);
    x->mode = 0;
    if (nd)
        rg_note(&r->k, " device calls: %d differ (%s);", nd, msg);
    if (x->cursor < x->nside)
        sx_side_diff(x, "the Rust left out %d of the C++'s side calls, first %s(%llx)", x->nside - x->cursor,
                     sx_side_names[x->side[x->cursor].kind], x->side[x->cursor].arg);
    if (x->side_overflow)
        sx_side_diff(x, "more than %d side calls", SX_MAX_SIDE);
    if (x->side_diffs)
        rg_note(&r->k, " side calls: %d differ (%s);", x->side_diffs, x->side_msg);
}
static void sx_finish(sx_run *r)
{
    sx_ctx *x = r->x;
    rg_snap_compare(&x->snap, &r->k, false);
    rg_snap_copy_in(&x->snap, x->snap.first);   // the game goes on with the C++'s state
    for (int i = 0; i < x->npost; i++) {
        sx_post &q = x->post[i];
        if (memcmp(q.p, q.cpp, q.n)) {
            size_t o = 0;
            const unsigned char *a = (const unsigned char *)q.p;
            while (o < q.n && a[o] == q.cpp[o])
                o++;
            rg_note(&r->k, " %s +0x%zx rs %02x cpp %02x;", q.name, o, a[o], q.cpp[o]);
        }
        memcpy(q.p, q.cpp, q.n);
        free(q.pre);
        free(q.cpp);
    }
    x->npost = 0;
    for (int i = 0; i < x->nscratch; i++)
        free(x->scratch[i].p);
    x->nscratch = 0;
    x->depth--;
    if (r->k.n) {
        unsigned long long d = sx_add(&M.diffs[r->k.f]);
        if (d <= 10 || d % 1000 == 0)
            rg_log_diff(&r->k, "compared calls):%s", r->k.why);
    }
}

// A call this thread cannot compare: inside its own comparison (the C++ side's nested calls run the C++; a callback the
// replayed Rust side gets, the Rust), inside another module's check (the C++), or without the shims (the C++).
#define SX_ENTER(f, cpp_expr, rs_expr)                                                                                     \
    sx_ctx *x = sx_get();                                                                                              \
    if (x->depth > 0) {                                                                                                \
        if (x->mode == 2)                                                                                              \
            return rs_expr;                                                                                            \
        sx_add(&M.cpp[f]);                                                                                             \
        return cpp_expr;                                                                                               \
    }                                                                                                                  \
    if (!SX_CAN_CHECK || ds_shim_mode() != 0) {                                                                        \
        sx_add(&M.cpp[f]);                                                                                             \
        if (SX_CAN_CHECK)                                                                                              \
            sx_add(&sx_nested_other);                                                                                  \
        return cpp_expr;                                                                                               \
    }

MMRESULT snd_start_timer(int delay, int stream)
{
    SX_ENTER(F_START_TIMER, cpp_snd_start_timer(delay, stream), rs_sndstream_snd_start_timer(delay, stream));
    sx_run r;
    sx_begin(&r, x, F_START_TIMER);
    sx_cpp_begin(&r);
    MMRESULT c = cpp_snd_start_timer(delay, stream);
    sx_cpp_end(&r);
    MMRESULT s = rs_sndstream_snd_start_timer(delay, stream);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

// The stream timer's callback, on the multimedia timer's thread: compared there, under snd_stream_lock.
void CALLBACK snd_timer_proc(UINT id, UINT msg, snd_callback_param user, snd_callback_param dw1, snd_callback_param dw2)
{
    SX_ENTER(F_TIMER_PROC, cpp_snd_timer_proc(id, msg, user, dw1, dw2), rs_sndstream_snd_timer_proc(id, msg, user, dw1, dw2));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_TIMER_PROC);
    sx_snap_stream(&r, (int)user);
    sx_cpp_begin(&r);
    cpp_snd_timer_proc(id, msg, user, dw1, dw2);
    sx_cpp_end(&r);
    rs_sndstream_snd_timer_proc(id, msg, user, dw1, dw2);
    sx_rs_end(&r);
    sx_finish(&r);
    sx_unlock();
}

void snd_stream_kill_timer(snd_stream_slot *s)
{
    SX_ENTER(F_KILL_TIMER, cpp_snd_stream_kill_timer(s), rs_sndstream_snd_stream_kill_timer(s));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_KILL_TIMER);
    sx_post_add(&r, "*s", s, sizeof *s);
    sx_cpp_begin(&r);
    cpp_snd_stream_kill_timer(s);
    sx_cpp_end(&r);
    rs_sndstream_snd_stream_kill_timer(s);
    sx_rs_end(&r);
    sx_finish(&r);
    sx_unlock();
}

unsigned int snd_stream_get_writable(int stream)
{
    SX_ENTER(F_GET_WRITABLE, cpp_snd_stream_get_writable(stream), rs_sndstream_snd_stream_get_writable(stream));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_GET_WRITABLE);
    sx_snap_stream(&r, stream);
    sx_cpp_begin(&r);
    unsigned int c = cpp_snd_stream_get_writable(stream);
    sx_cpp_end(&r);
    unsigned int s = rs_sndstream_snd_stream_get_writable(stream);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    sx_unlock();
    return c;
}

int snd_stream_fill_acm(int stream, unsigned int bytes, unsigned int *written)
{
    SX_ENTER(F_FILL_ACM, cpp_snd_stream_fill_acm(stream, bytes, written), rs_sndstream_snd_stream_fill_acm(stream, bytes, written));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_FILL_ACM);
    sx_snap_stream(&r, stream);
    sx_post_add(&r, "*written", written, sizeof *written);
    sx_cpp_begin(&r);
    int c = cpp_snd_stream_fill_acm(stream, bytes, written);
    sx_cpp_end(&r);
    int s = rs_sndstream_snd_stream_fill_acm(stream, bytes, written);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    sx_unlock();
    return c;
}

int snd_stream_fill_pcm(int stream, unsigned int bytes, unsigned int *written)
{
    SX_ENTER(F_FILL_PCM, cpp_snd_stream_fill_pcm(stream, bytes, written), rs_sndstream_snd_stream_fill_pcm(stream, bytes, written));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_FILL_PCM);
    sx_snap_stream(&r, stream);
    sx_post_add(&r, "*written", written, sizeof *written);
    sx_cpp_begin(&r);
    int c = cpp_snd_stream_fill_pcm(stream, bytes, written);
    sx_cpp_end(&r);
    int s = rs_sndstream_snd_stream_fill_pcm(stream, bytes, written);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    sx_unlock();
    return c;
}

int snd_stream_fill_silence(int stream, unsigned int bytes)
{
    SX_ENTER(F_FILL_SILENCE, cpp_snd_stream_fill_silence(stream, bytes), rs_sndstream_snd_stream_fill_silence(stream, bytes));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_FILL_SILENCE);
    sx_snap_stream(&r, stream);
    sx_cpp_begin(&r);
    int c = cpp_snd_stream_fill_silence(stream, bytes);
    sx_cpp_end(&r);
    int s = rs_sndstream_snd_stream_fill_silence(stream, bytes);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    sx_unlock();
    return c;
}

void snd_stream_stop(int stream)
{
    SX_ENTER(F_STOP, cpp_snd_stream_stop(stream), rs_sndstream_snd_stream_stop(stream));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_STOP);
    sx_snap_stream(&r, stream);
    sx_cpp_begin(&r);
    cpp_snd_stream_stop(stream);
    sx_cpp_end(&r);
    rs_sndstream_snd_stream_stop(stream);
    sx_rs_end(&r);
    sx_finish(&r);
    sx_unlock();
}

int snd_stream_rewind(int stream)
{
    SX_ENTER(F_REWIND, cpp_snd_stream_rewind(stream), rs_sndstream_snd_stream_rewind(stream));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_REWIND);
    sx_snap_stream(&r, stream);
    sx_cpp_begin(&r);
    int c = cpp_snd_stream_rewind(stream);
    sx_cpp_end(&r);
    int s = rs_sndstream_snd_stream_rewind(stream);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    sx_unlock();
    return c;
}

void snd_stream_service(int stream)
{
    SX_ENTER(F_SERVICE, cpp_snd_stream_service(stream), rs_sndstream_snd_stream_service(stream));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_SERVICE);
    sx_snap_stream(&r, stream);
    sx_cpp_begin(&r);
    cpp_snd_stream_service(stream);
    sx_cpp_end(&r);
    rs_sndstream_snd_stream_service(stream);
    sx_rs_end(&r);
    sx_finish(&r);
    sx_unlock();
}

int snd_stream_find_free()
{
    SX_ENTER(F_FIND_FREE, cpp_snd_stream_find_free(), rs_sndstream_snd_stream_find_free());
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_FIND_FREE);
    sx_cpp_begin(&r);
    int c = cpp_snd_stream_find_free();
    sx_cpp_end(&r);
    int s = rs_sndstream_snd_stream_find_free();
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    sx_unlock();
    return c;
}

int snd_stream_start(int buffer, int channel, bool looping)
{
    SX_ENTER(F_START, cpp_snd_stream_start(buffer, channel, looping), rs_sndstream_snd_stream_start(buffer, channel, looping));
    sx_lock();
    sx_run r;
    sx_begin(&r, x, F_START);
    RG_SNAP_VAR(&x->snap, snd_streams);
    sx_cpp_begin(&r);
    int c = cpp_snd_stream_start(buffer, channel, looping);
    sx_cpp_end(&r);
    int s = rs_sndstream_snd_stream_start(buffer, channel, looping);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    sx_unlock();
    return c;
}

void snd_stream_init()
{
    SX_ENTER(F_INIT, cpp_snd_stream_init(), rs_sndstream_snd_stream_init());
    sx_run r;
    sx_begin(&r, x, F_INIT);
    RG_SNAP_VAR(&x->snap, snd_streams);
    sx_cpp_begin(&r);
    cpp_snd_stream_init();
    sx_cpp_end(&r);
    rs_sndstream_snd_stream_init();
    sx_rs_end(&r);
    sx_finish(&r);
    __atomic_store_n(&sx_lock_ok, true, __ATOMIC_RELEASE);
}

void snd_stream_close_all()
{
    SX_ENTER(F_CLOSE_ALL, cpp_snd_stream_close_all(), rs_sndstream_snd_stream_close_all());
    __atomic_store_n(&sx_lock_ok, false, __ATOMIC_RELEASE);
    sx_run r;
    sx_begin(&r, x, F_CLOSE_ALL);
    RG_SNAP_VAR(&x->snap, snd_streams);
    sx_cpp_begin(&r);
    cpp_snd_stream_close_all();
    sx_cpp_end(&r);
    rs_sndstream_snd_stream_close_all();
    sx_rs_end(&r);
    sx_finish(&r);
}

// Called by the driver enumeration: inside acm_init's comparison it is nested (the C++ side's enumeration runs the
// C++ callback; the replayed Rust side's, the Rust one); alone it compares.
BOOL CALLBACK acm_driver_enum_callback(HACMDRIVERID id, snd_callback_param instance, DWORD support)
{
    SX_ENTER(F_ENUM_CALLBACK, cpp_acm_driver_enum_callback(id, instance, support),
             rs_sndstream_acm_driver_enum_callback(id, instance, support));
    sx_run r;
    sx_begin(&r, x, F_ENUM_CALLBACK);
    sx_snap_acm(&r);
    sx_cpp_begin(&r);
    BOOL c = cpp_acm_driver_enum_callback(id, instance, support);
    sx_cpp_end(&r);
    BOOL s = rs_sndstream_acm_driver_enum_callback(id, instance, support);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

int acm_stream_open(WAVEFORMATEX *src, WAVEFORMATEX *dst, HACMSTREAM *out, int bits)
{
    SX_ENTER(F_ACM_OPEN, cpp_acm_stream_open(src, dst, out, bits), rs_sndstream_acm_stream_open(src, dst, out, bits));
    sx_run r;
    sx_begin(&r, x, F_ACM_OPEN);
    sx_snap_acm(&r);
    sx_post_add(&r, "*dst", dst, sizeof *dst);
    sx_post_add(&r, "*out", out, sizeof *out);
    sx_cpp_begin(&r);
    int c = cpp_acm_stream_open(src, dst, out, bits);
    sx_cpp_end(&r);
    int s = rs_sndstream_acm_stream_open(src, dst, out, bits);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

int acm_stream_close(HACMSTREAM h)
{
    SX_ENTER(F_ACM_CLOSE_STREAM, cpp_acm_stream_close(h), rs_sndstream_acm_stream_close(h));
    sx_run r;
    sx_begin(&r, x, F_ACM_CLOSE_STREAM);
    sx_cpp_begin(&r);
    int c = cpp_acm_stream_close(h);
    sx_cpp_end(&r);
    int s = rs_sndstream_acm_stream_close(h);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

int acm_convert(HACMSTREAM h, void *src, DWORD src_len, void *dst, DWORD dst_len, DWORD *dst_used, DWORD *src_used)
{
    SX_ENTER(F_ACM_CONVERT, cpp_acm_convert(h, src, src_len, dst, dst_len, dst_used, src_used),
             rs_sndstream_acm_convert(h, src, src_len, dst, dst_len, dst_used, src_used));
    bool locked = sx_lock_if();
    sx_run r;
    sx_begin(&r, x, F_ACM_CONVERT);
    sx_post_add(&r, "*dst_used", dst_used, sizeof *dst_used);
    sx_post_add(&r, "*src_used", src_used, sizeof *src_used);
    sx_cpp_begin(&r);
    int c = cpp_acm_convert(h, src, src_len, dst, dst_len, dst_used, src_used);
    sx_cpp_end(&r);
    int s = rs_sndstream_acm_convert(h, src, src_len, dst, dst_len, dst_used, src_used);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    if (locked)
        sx_unlock();
    return c;
}

int acm_stream_size(HACMSTREAM h, DWORD dst_bytes)
{
    SX_ENTER(F_ACM_SIZE, cpp_acm_stream_size(h, dst_bytes), rs_sndstream_acm_stream_size(h, dst_bytes));
    sx_run r;
    sx_begin(&r, x, F_ACM_SIZE);
    sx_cpp_begin(&r);
    int c = cpp_acm_stream_size(h, dst_bytes);
    sx_cpp_end(&r);
    int s = rs_sndstream_acm_stream_size(h, dst_bytes);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

int acm_stream_size_b(HACMSTREAM h, DWORD src_bytes)
{
    SX_ENTER(F_ACM_SIZE_B, cpp_acm_stream_size_b(h, src_bytes), rs_sndstream_acm_stream_size_b(h, src_bytes));
    sx_run r;
    sx_begin(&r, x, F_ACM_SIZE_B);
    sx_cpp_begin(&r);
    int c = cpp_acm_stream_size_b(h, src_bytes);
    sx_cpp_end(&r);
    int s = rs_sndstream_acm_stream_size_b(h, src_bytes);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

int acm_init()
{
    SX_ENTER(F_ACM_INIT, cpp_acm_init(), rs_sndstream_acm_init());
    sx_run r;
    sx_begin(&r, x, F_ACM_INIT);
    sx_snap_acm(&r);
    sx_cpp_begin(&r);
    int c = cpp_acm_init();
    sx_cpp_end(&r);
    int s = rs_sndstream_acm_init();
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

void acm_close()
{
    SX_ENTER(F_ACM_CLOSE, cpp_acm_close(), rs_sndstream_acm_close());
    sx_run r;
    sx_begin(&r, x, F_ACM_CLOSE);
    sx_snap_acm(&r);
    sx_cpp_begin(&r);
    cpp_acm_close();
    sx_cpp_end(&r);
    rs_sndstream_acm_close();
    sx_rs_end(&r);
    sx_finish(&r);
}

// The two format blocks: the C++'s are the game's (written back); the Rust's are its replay blocks (sndstream_w_malloc),
// compared with the C++'s by contents and then put back as the C++'s pointers.
int wav_open(const char *path, int offset, HMMIO *out, WAVEFORMATEX **fmt, WAVEFORMATEX **pcm, MMCKINFO *riff)
{
    SX_ENTER(F_WAV_OPEN, cpp_wav_open(path, offset, out, fmt, pcm, riff), rs_sndstream_wav_open(path, offset, out, fmt, pcm, riff));
    sx_run r;
    sx_begin(&r, x, F_WAV_OPEN);
    sx_post_add(&r, "*out", out, sizeof *out);
    sx_post_add(&r, "*fmt", fmt, sizeof *fmt);
    sx_post_add(&r, "*pcm", pcm, sizeof *pcm);
    sx_post_add(&r, "*riff", riff, sizeof *riff);
    sx_cpp_begin(&r);
    int c = cpp_wav_open(path, offset, out, fmt, pcm, riff);
    WAVEFORMATEX *cf = *fmt, *cp = *pcm;
    unsigned char fbytes[18 + 256], pbytes[18];
    size_t nf = 0;
    if (c == 0 && cf) {
        nf = 18 + (size_t)cf->cbSize;
        if (nf > sizeof fbytes)
            nf = sizeof fbytes;
        memcpy(fbytes, cf, nf);
    }
    if (c == 0 && cp)
        memcpy(pbytes, cp, sizeof pbytes);
    sx_cpp_end(&r);
    int s = rs_sndstream_wav_open(path, offset, out, fmt, pcm, riff);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    if (c == 0 && s == 0) {
        if (*fmt && nf && memcmp(*fmt, fbytes, nf))
            rg_note(&r.k, " format block differs;");
        if (*pcm && cp && memcmp(*pcm, pbytes, sizeof pbytes))
            rg_note(&r.k, " PCM format block differs;");
    }
    // the Rust's blocks stand for the C++'s of the same malloc
    *fmt = (WAVEFORMATEX *)sx_unscratch(x, *fmt);
    *pcm = (WAVEFORMATEX *)sx_unscratch(x, *pcm);
    sx_finish(&r);
    return c;
}

int wav_descend_data(HMMIO *h, MMCKINFO *data, MMCKINFO *riff)
{
    SX_ENTER(F_WAV_DESCEND, cpp_wav_descend_data(h, data, riff), rs_sndstream_wav_descend_data(h, data, riff));
    sx_run r;
    sx_begin(&r, x, F_WAV_DESCEND);
    sx_post_add(&r, "*data", data, sizeof *data);
    sx_cpp_begin(&r);
    int c = cpp_wav_descend_data(h, data, riff);
    sx_cpp_end(&r);
    int s = rs_sndstream_wav_descend_data(h, data, riff);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    return c;
}

int wav_read(HMMIO h, UINT bytes, BYTE *dest, MMCKINFO *ck, UINT *read)
{
    SX_ENTER(F_WAV_READ, cpp_wav_read(h, bytes, dest, ck, read), rs_sndstream_wav_read(h, bytes, dest, ck, read));
    bool locked = sx_lock_if();
    sx_run r;
    sx_begin(&r, x, F_WAV_READ);
    UINT n = ck && bytes > ck->cksize ? ck->cksize : bytes;
    sx_post_add(&r, "dest", dest, n);
    sx_post_add(&r, "*ck", ck, sizeof *ck);
    sx_post_add(&r, "*read", read, sizeof *read);
    sx_cpp_begin(&r);
    int c = cpp_wav_read(h, bytes, dest, ck, read);
    sx_cpp_end(&r);
    int s = rs_sndstream_wav_read(h, bytes, dest, ck, read);
    sx_rs_end(&r);
    rg_ck_i(&r.k, "result", s, c);
    sx_finish(&r);
    if (locked)
        sx_unlock();
    return c;
}

void wav_close(HMMIO *h)
{
    SX_ENTER(F_WAV_CLOSE, cpp_wav_close(h), rs_sndstream_wav_close(h));
    sx_run r;
    sx_begin(&r, x, F_WAV_CLOSE);
    sx_post_add(&r, "*h", h, sizeof *h);
    sx_cpp_begin(&r);
    cpp_wav_close(h);
    sx_cpp_end(&r);
    rs_sndstream_wav_close(h);
    sx_rs_end(&r);
    sx_finish(&r);
}

#endif // RUST_SNDSTREAM_CHECK

#endif // RUST_SNDSTREAM
