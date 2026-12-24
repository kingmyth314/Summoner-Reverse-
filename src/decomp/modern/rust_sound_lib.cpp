// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module sound_lib (the sound library
// and EAX: vsdk/unnamed_snd_0x5204c0.cpp, vsdk/unnamed_eax_0x521e40.cpp) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_SOUND_LIB. Not original code. Notes: src/rust/notes/sound_lib.md.
//
// The units' 54 ported functions are their C++ bodies sound_lib_cpp_<name> (engine/rust/sound_lib_rust.h, part 1).
// This file defines their public names: for the 37 that modern/sound_trace.h wraps (SoundTrace) the name the wrapper
// calls, cpp_<name>, so the sound call log keeps firing over the Rust; for the others the plain name. --rust: each
// forwards to the Rust export rs_sound_lib_<name> (src/rust/pathfinding/src/sound_lib.rs).
//
// The world calls: every call the two units make out of the library into the sound device or the OS (ds_*, ds3d_*,
// sound_emitters_init, GetVersionEx, atexit, EAX's ds_get_eax_property_set / ds_disable_eax) goes through the
// recorder sound_lib_w_* below: the Rust calls it in every build, the units in the check build (part 2 of the header).
// Outside a comparison each is the plain call.
//
// Check mode (--rust-check), the outermost call on the game thread only (the depth guard; a call from another thread,
// or while helper_sound's shim recorder is busy, runs the C++ alone and is counted). The order is C++ first, so no
// sound plays twice and no buffer is created twice:
//   1. the snapshot of what the call can write (sounds[] or one record, the listener, the group volumes, the flags,
//      the caller's out values);
//   2. the C++ runs; its world calls are made and recorded (arguments, result, out values); calls made inside a world
//      call (ds_init's eax_init) are not recorded: they run once, inside the C++'s call;
//   3. its state is kept, the snapshot written back;
//   4. the Rust runs; its world calls are not made: each is matched against the next record (kind and arguments) and
//      gets the C++'s result and out values;
//   5. compared: the results, the snapshot, the world calls (none missing, none extra). The C++'s state is written
//      back: the game always goes on with the C++.
// Left in C++ and called by the Rust through shims (a File / TextFile local): snd_load (its ds_load_buffer is recorded
// and replayed like the rest) and snd_file_exists (a read: runs on both sides). EAX's COM calls are not recorded: an
// EAX function that would make one (EAX on) runs the C++ alone and is counted (no EAX device in the test folders).
// eax_save_props / eax_get_listener_props always run the C++ alone (a file is written; the Get is unconditional).
#if defined(RUST_SOUND_LIB) && !defined(RUST_SOUND_LIB_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/snd/snd.h"
#include "vsdk/snd/ds.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/os/console.h"
#include "vsdk/parse/parse.h"
#include "vsdk/math/ix.h"
#include "modern/sound_trace.h"
#include "engine/rust/sound_lib_rust.h"
#define RG_SNAP_BYTES (64 * 1024)
#define RG_SNAP_RANGES 32
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#if __has_include("modern/ds_shims.h")
#include "modern/ds_shims.h"
#define SL_HAVE_DS_SHIMS 1
#endif

// The public name of a ported function that sound_trace.h wraps: cpp_<name> under SOUND_TRACE_WRAPPED.
#ifdef SOUND_TRACE_WRAPPED
#define SLW(n) cpp_##n
#else
#define SLW(n) n
#endif

#define SL_NAME(id, name) name,
static const char *const fn_names[SL_COUNT] = { SOUND_LIB_FUNCTIONS(SL_NAME) };
#undef SL_NAME
// 1 = compared, 0 = trace-only (the C++ alone in the check build).
static unsigned char fn_checked[SL_COUNT];
RG_COUNTERS(SL_COUNT);
RG_MODULE(M, "sound_lib", SL_COUNT, fn_names, rs_sound_lib_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_SOUND_LIB_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

extern "C" {
#ifdef FIXED_BUILD
int sound_lib_fixed_build = 1;
#else
int sound_lib_fixed_build = 0;
#endif
#ifdef SOUND_LIB_PLANT_FAULT
// The acceptance's negative control (notes): the Rust's snd_play halves the volume it hands to ds_play.
int sound_lib_plant_fault = 1;
#else
int sound_lib_plant_fault = 0;
#endif
}
static struct sl_init {
    sl_init()
    {
        for (int f = 0; f < SL_COUNT; f++)
            fn_checked[f] = 1;
        fn_checked[SL_EAX_SAVE_PROPS] = 0;
        fn_checked[SL_EAX_GET_LISTENER_PROPS] = 0;
    }
} sl_init_on;

static void report(const char *when)
{
    char extra[200];
    _snprintf(extra, sizeof extra, "; events: off-thread %llu, nested %llu, eax device (C++ alone) %llu, record full %llu",
              rs_sound_lib_counters[SL_EV_OFF_THREAD], rs_sound_lib_counters[SL_EV_NESTED],
              rs_sound_lib_counters[SL_EV_EAX_DEVICE], rs_sound_lib_counters[SL_EV_RECORD_FULL]);
    extra[sizeof extra - 1] = 0;
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_sound_lib_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust sound_lib: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_sound_lib_level_loaded() {}

// The event counters live after the Rust's function counters (the glue writes them; one thread at a time).
static inline void sl_event(int e) { rs_sound_lib_counters[e]++; }

// The game thread: the thread of the first call into the module (snd_init or sounds_parse_table, at start-up).
static DWORD sl_main_tid;
static inline bool sl_on_main()
{
    DWORD t = GetCurrentThreadId();
    if (!sl_main_tid)
        sl_main_tid = t;
    return t == sl_main_tid;
}

// ---- The recorder ------------------------------------------------------------------------------------------------------

enum { W_OFF, W_REC, W_REPLAY };
enum {
    K_DS_INIT = 1, K_DS_CLOSE, K_DS3D_UPDATE_LISTENER, K_DS_DO_FRAME, K_DS_PAUSE_ALL, K_DS_UNPAUSE_ALL, K_DS_LOAD_BUFFER,
    K_DS_UNLOAD_BUFFER, K_DS_PLAY, K_DS_PLAY_STREAMED, K_DS_PLAY_3D, K_DS_STOP, K_DS_STOP_ALL, K_DS_STOP_FADE,
    K_DS_IS_PLAYING, K_DS_SET_VOLUME, K_DS_SET_PAN, K_DS_SET_FREQUENCY, K_DS_GET_FREQUENCY, K_DS_GET_FORMAT,
    K_DS_SET_GROUP_VOLUME, K_DS_GET_NUM_PLAYING_CHANNELS, K_DS_IS_DS3D_ENABLED, K_DS_IS_EAX_ENABLED,
    K_DS_ESTIMATE_DURATION, K_DS_SET_EAX_ENVIRONMENT, K_DS_GET_EAX_PROPERTY_SET, K_DS_DISABLE_EAX,
    K_SOUND_EMITTERS_INIT, K_GETVERSIONEX, K_ATEXIT, K_COUNT
};
static const char *const k_names[K_COUNT] = { "?", "ds_init", "ds_close", "ds3d_update_listener", "ds_do_frame",
    "ds_pause_all", "ds_unpause_all", "ds_load_buffer", "ds_unload_buffer", "ds_play", "ds_play_streamed", "ds_play_3d",
    "ds_stop", "ds_stop_all", "ds_stop_fade", "ds_is_playing", "ds_set_volume", "ds_set_pan", "ds_set_frequency",
    "ds_get_frequency", "ds_get_format", "ds_set_group_volume", "ds_get_num_playing_channels", "ds_is_ds3d_enabled",
    "ds_is_eax_enabled", "ds_estimate_duration", "ds_set_eax_environment", "ds_get_eax_property_set", "ds_disable_eax",
    "sound_emitters_init", "GetVersionEx", "atexit" };

// One world call: its kind and arguments as 32-bit words (floats by their bits, vectors as three floats, strings as
// an FNV-1a hash, pointers as two words), the result, and up to three out values (the pointer and the 32-bit value
// the call left there) or one out block (GetVersionEx's structure).
struct wargs {
    int kind, na;
    unsigned a[24];
    void w(unsigned x) { if (na < 24) a[na++] = x; }
    void i(long long x) { w((unsigned)x); }
    void f(float x) { w(rg_fbits(x)); }
    void p(const void *x) { unsigned long long u = (unsigned long long)(uintptr_t)x; w((unsigned)u); w((unsigned)(u >> 32)); }
    void v(const vector3 *x)
    {
        if (!x) { w(0xdeadbeefu); return; }
        f(x->x); f(x->y); f(x->z);
    }
    void m(const matrix *x)
    {
        if (!x) { w(0xdeadbeefu); return; }
        v(&x->rvec); v(&x->uvec); v(&x->fvec);
    }
    void s(const char *x)
    {
        unsigned h = 2166136261u;
        if (!x) { w(0); return; }
        for (; *x; x++)
            h = (h ^ (unsigned char)*x) * 16777619u;
        w(h);
    }
};
struct wrec {
    wargs a;
    unsigned long long ret;
    int nout;
    void *outp[3];
    unsigned outv[3];
    unsigned char blob[sizeof(OSVERSIONINFOA)];
};
static int wmode, wlevel;
static wrec *wr;
static int wn, wcap, wpos;
static rg_check *wck;
static bool wbad;

// The state of this call: W_REC only for the outermost world call on the game thread while the C++ side runs.
static inline int w_state()
{
    if (wmode == W_OFF || GetCurrentThreadId() != sl_main_tid)
        return W_OFF;
    if (wmode == W_REC && wlevel > 0)
        return W_OFF;
    return wmode;
}
static wrec *w_put(const wargs &a, unsigned long long ret)
{
    if (wn == wcap) {
        int nc = wcap ? wcap * 2 : 256;
        wrec *n = (wrec *)realloc(wr, (size_t)nc * sizeof(wrec));
        if (!n) {
            sl_event(SL_EV_RECORD_FULL);
            return NULL;
        }
        wr = n;
        wcap = nc;
    }
    wrec *r = &wr[wn++];
    r->a = a;
    r->ret = ret;
    r->nout = 0;
    return r;
}
static inline void w_out_add(wrec *r, void *p)
{
    if (r && r->nout < 3) {
        r->outp[r->nout] = p;
        r->outv[r->nout] = p ? *(unsigned *)p : 0;
        r->nout++;
    }
}
static void w_note_args(char *buf, size_t cap, const wargs &a)
{
    int n = 0;
    buf[0] = 0;
    for (int i = 0; i < a.na && i < 6; i++)
        rg_append(buf, cap, &n, "%s%08x", i ? "," : "", a.a[i]);
}
// The record for the Rust's call (replay); NULL when there is none of that kind (noted once).
static wrec *w_take(const wargs &a)
{
    if (wpos >= wn) {
        if (!wbad && wck) {
            char s[80];
            w_note_args(s, sizeof s, a);
            rg_note(wck, " world: extra %s(%s);", k_names[a.kind], s);
        }
        wbad = true;
        return NULL;
    }
    wrec *r = &wr[wpos++];
    if (r->a.kind != a.kind || r->a.na != a.na || memcmp(r->a.a, a.a, a.na * sizeof(unsigned))) {
        if (!wbad && wck) {
            char s1[80], s2[80];
            w_note_args(s1, sizeof s1, a);
            w_note_args(s2, sizeof s2, r->a);
            rg_note(wck, " world #%d: rs %s(%s) cpp %s(%s);", wpos - 1, k_names[a.kind], s1, k_names[r->a.kind], s2);
        }
        wbad = true;
        if (r->a.kind != a.kind)
            return NULL;
    }
    return r;
}
// Replay of an out value: the C++'s value to the Rust's pointer when it is the same pointer (the caller's).
static void w_out_put(const wrec *r, int i, void *p)
{
    if (!r || i >= r->nout)
        return;
    if (r->outp[i] != p) {
        if (!wbad && wck)
            rg_note(wck, " world %s: out %d at rs %p cpp %p;", k_names[r->a.kind], i, p, r->outp[i]);
        wbad = true;
        return;
    }
    if (p)
        *(unsigned *)p = r->outv[i];
}
static void w_begin(rg_check *k)
{
    wn = wpos = 0;
    wbad = false;
    wck = k;
    wlevel = 0;
    wmode = W_REC;
}
static void w_mid() { wmode = W_REPLAY; }
static void w_end(rg_check *k)
{
    if (wpos < wn && !wbad) {
        char s[80];
        w_note_args(s, sizeof s, wr[wpos].a);
        rg_note(k, " world: missing %s(%s) (%d of %d made);", k_names[wr[wpos].a.kind], s, wpos, wn);
    }
    wmode = W_OFF;
    wck = NULL;
}

// The call made for real, recorded when this is the C++ side's outermost world call.
#define W_ARGS(k) wargs a; a.kind = (k); a.na = 0; const int ws = w_state()
#define W_CALL(stmt) do { if (ws == W_REC) wlevel++; stmt; if (ws == W_REC) wlevel--; } while (0)
#define W_REC_RET(v) wrec *r = ws == W_REC ? w_put(a, (unsigned long long)(v)) : NULL; (void)r
#define W_REPLAY_VOID() if (ws == W_REPLAY) { w_take(a); return; }

static inline unsigned long long fret(float f) { return rg_fbits(f); }
static inline float retf(unsigned long long u) { unsigned b = (unsigned)u; float f; memcpy(&f, &b, 4); return f; }

extern "C" {
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int sound_lib_w_ds_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool dsinit)
{
    W_ARGS(K_DS_INIT);
    a.p(hwnd); a.i(rate); a.i(bits); a.i(channels); a.i(use_ds3d); a.i(use_eax); a.i(dsinit);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : -1; }
    int v;
    W_CALL(v = ds_init(hwnd, rate, bits, channels, use_ds3d, use_eax, dsinit));
    W_REC_RET(v);
    return v;
}
void sound_lib_w_ds_close()
{
    W_ARGS(K_DS_CLOSE);
    W_REPLAY_VOID();
    W_CALL(ds_close());
    W_REC_RET(0);
}
#endif
int sound_lib_w_ds3d_update_listener(const vector3 *pos, const vector3 *vel, const matrix *orient)
{
    W_ARGS(K_DS3D_UPDATE_LISTENER);
    a.v(pos); a.v(vel); a.m(orient);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : 0; }
    int v;
    W_CALL(v = ds3d_update_listener(pos, vel, orient));
    W_REC_RET(v);
    return v;
}
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void sound_lib_w_ds_do_frame()
{
    W_ARGS(K_DS_DO_FRAME);
    W_REPLAY_VOID();
    W_CALL(ds_do_frame());
    W_REC_RET(0);
}
void sound_lib_w_ds_pause_all(int all)
{
    W_ARGS(K_DS_PAUSE_ALL);
    a.i(all);
    W_REPLAY_VOID();
    W_CALL(ds_pause_all(all));
    W_REC_RET(0);
}
void sound_lib_w_ds_unpause_all()
{
    W_ARGS(K_DS_UNPAUSE_ALL);
    W_REPLAY_VOID();
    W_CALL(ds_unpause_all());
    W_REC_RET(0);
}
#endif
int sound_lib_w_ds_load_buffer(const char *name, const char *path, int offset, int group, bool streamed)
{
    W_ARGS(K_DS_LOAD_BUFFER);
    a.p(name); a.s(name); a.s(path); a.i(offset); a.i(group); a.i(streamed);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : -1; }
    int v;
    W_CALL(v = ds_load_buffer(name, path, offset, group, streamed));
    W_REC_RET(v);
    return v;
}
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void sound_lib_w_ds_unload_buffer(int buffer)
{
    W_ARGS(K_DS_UNLOAD_BUFFER);
    a.i(buffer);
    W_REPLAY_VOID();
    W_CALL(ds_unload_buffer(buffer));
    W_REC_RET(0);
}
int sound_lib_w_ds_play(int buffer, float volume, float pan, int looping, int pa)
{
    W_ARGS(K_DS_PLAY);
    a.i(buffer); a.f(volume); a.f(pan); a.i(looping); a.i(pa);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : -1; }
    int v;
    W_CALL(v = ds_play(buffer, volume, pan, looping, pa));
    W_REC_RET(v);
    return v;
}
int sound_lib_w_ds_play_streamed(int buffer, float volume, float pan, bool looping, float priority)
{
    W_ARGS(K_DS_PLAY_STREAMED);
    a.i(buffer); a.f(volume); a.f(pan); a.i(looping); a.f(priority);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : -1; }
    int v;
    W_CALL(v = ds_play_streamed(buffer, volume, pan, looping, priority));
    W_REC_RET(v);
    return v;
}
int sound_lib_w_ds_play_3d(int buffer, const vector3 *pos, const vector3 *vel, float min_range, float max_range,
                           float volume, bool looping, int pa)
{
    W_ARGS(K_DS_PLAY_3D);
    a.i(buffer); a.v(pos); a.v(vel); a.f(min_range); a.f(max_range); a.f(volume); a.i(looping); a.i(pa);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : -1; }
    int v;
    W_CALL(v = ds_play_3d(buffer, pos, vel, min_range, max_range, volume, looping, pa));
    W_REC_RET(v);
    return v;
}
void sound_lib_w_ds_stop(int sig)
{
    W_ARGS(K_DS_STOP);
    a.i(sig);
    W_REPLAY_VOID();
    W_CALL(ds_stop(sig));
    W_REC_RET(0);
}
void sound_lib_w_ds_stop_all()
{
    W_ARGS(K_DS_STOP_ALL);
    W_REPLAY_VOID();
    W_CALL(ds_stop_all());
    W_REC_RET(0);
}
void sound_lib_w_ds_stop_fade(int sig, int ms)
{
    W_ARGS(K_DS_STOP_FADE);
    a.i(sig); a.i(ms);
    W_REPLAY_VOID();
    W_CALL(ds_stop_fade(sig, ms));
    W_REC_RET(0);
}
bool sound_lib_w_ds_is_playing(int sig)
{
    W_ARGS(K_DS_IS_PLAYING);
    a.i(sig);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? r->ret != 0 : false; }
    bool v;
    W_CALL(v = ds_is_playing(sig));
    W_REC_RET(v);
    return v;
}
void sound_lib_w_ds_set_volume(int sig, float volume)
{
    W_ARGS(K_DS_SET_VOLUME);
    a.i(sig); a.f(volume);
    W_REPLAY_VOID();
    W_CALL(ds_set_volume(sig, volume));
    W_REC_RET(0);
}
void sound_lib_w_ds_set_pan(int sig, float pan)
{
    W_ARGS(K_DS_SET_PAN);
    a.i(sig); a.f(pan);
    W_REPLAY_VOID();
    W_CALL(ds_set_pan(sig, pan));
    W_REC_RET(0);
}
void sound_lib_w_ds_set_frequency(int sig, unsigned int freq)
{
    W_ARGS(K_DS_SET_FREQUENCY);
    a.i(sig); a.i(freq);
    W_REPLAY_VOID();
    W_CALL(ds_set_frequency(sig, freq));
    W_REC_RET(0);
}
int sound_lib_w_ds_get_frequency(int sig, unsigned int *freq)
{
    W_ARGS(K_DS_GET_FREQUENCY);
    a.i(sig);
    if (ws == W_REPLAY) {
        wrec *r = w_take(a);
        w_out_put(r, 0, freq);
        return r ? (int)r->ret : -1;
    }
    int v;
    W_CALL(v = ds_get_frequency(sig, freq));
    W_REC_RET(v);
    w_out_add(r, freq);
    return v;
}
void sound_lib_w_ds_get_format(int buffer, int *rate, int *bits, int *channels)
{
    W_ARGS(K_DS_GET_FORMAT);
    a.i(buffer);
    if (ws == W_REPLAY) {
        wrec *r = w_take(a);
        w_out_put(r, 0, rate);
        w_out_put(r, 1, bits);
        w_out_put(r, 2, channels);
        return;
    }
    W_CALL(ds_get_format(buffer, rate, bits, channels));
    W_REC_RET(0);
    w_out_add(r, rate);
    w_out_add(r, bits);
    w_out_add(r, channels);
}
void sound_lib_w_ds_set_group_volume(int group, float volume)
{
    W_ARGS(K_DS_SET_GROUP_VOLUME);
    a.i(group); a.f(volume);
    W_REPLAY_VOID();
    W_CALL(ds_set_group_volume(group, volume));
    W_REC_RET(0);
}
#endif
int sound_lib_w_ds_get_num_playing_channels()
{
    W_ARGS(K_DS_GET_NUM_PLAYING_CHANNELS);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : 0; }
    int v;
    W_CALL(v = ds_get_num_playing_channels());
    W_REC_RET(v);
    return v;
}
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool sound_lib_w_ds_is_ds3d_enabled()
{
    W_ARGS(K_DS_IS_DS3D_ENABLED);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? r->ret != 0 : false; }
    bool v;
    W_CALL(v = ds_is_ds3d_enabled());
    W_REC_RET(v);
    return v;
}
bool sound_lib_w_ds_is_eax_enabled()
{
    W_ARGS(K_DS_IS_EAX_ENABLED);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? r->ret != 0 : false; }
    bool v;
    W_CALL(v = ds_is_eax_enabled());
    W_REC_RET(v);
    return v;
}
#endif
float sound_lib_w_ds_estimate_duration(int buffer)
{
    W_ARGS(K_DS_ESTIMATE_DURATION);
    a.i(buffer);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? retf(r->ret) : 0.0f; }
    float v;
    W_CALL(v = ds_estimate_duration(buffer));
    W_REC_RET(fret(v));
    return v;
}
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void sound_lib_w_ds_set_eax_environment(const char *name)
{
    W_ARGS(K_DS_SET_EAX_ENVIRONMENT);
    a.s(name);
    W_REPLAY_VOID();
    W_CALL(ds_set_eax_environment(name));
    W_REC_RET(0);
}
IKsPropertySet *sound_lib_w_ds_get_eax_property_set()
{
    W_ARGS(K_DS_GET_EAX_PROPERTY_SET);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (IKsPropertySet *)(uintptr_t)r->ret : NULL; }
    IKsPropertySet *v;
    W_CALL(v = ds_get_eax_property_set());
    W_REC_RET((uintptr_t)v);
    return v;
}
void sound_lib_w_ds_disable_eax()
{
    W_ARGS(K_DS_DISABLE_EAX);
    W_REPLAY_VOID();
    W_CALL(ds_disable_eax());
    W_REC_RET(0);
}
int sound_lib_w_sound_emitters_init()
{
    W_ARGS(K_SOUND_EMITTERS_INIT);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : 0; }
    int v;
    W_CALL(v = sound_emitters_init());
    W_REC_RET(v);
    return v;
}
#endif
BOOL sound_lib_w_GetVersionEx(OSVERSIONINFOA *vi)
{
    W_ARGS(K_GETVERSIONEX);
    a.i(vi ? vi->dwOSVersionInfoSize : 0);
    if (ws == W_REPLAY) {
        wrec *r = w_take(a);
        if (r && vi)
            memcpy(vi, r->blob, sizeof *vi);
        return r ? (BOOL)r->ret : FALSE;
    }
    BOOL v;
    W_CALL(v = GetVersionExA(vi));
    W_REC_RET(v);
    if (r && vi)
        memcpy(r->blob, vi, sizeof *vi);
    return v;
}
int sound_lib_w_atexit(void (*fn)())
{
    (void)fn;   // the only use is atexit(snd_close): the public name is registered (the Rust, or the check)
    W_ARGS(K_ATEXIT);
    if (ws == W_REPLAY) { wrec *r = w_take(a); return r ? (int)r->ret : 0; }
    int v;
    W_CALL(v = atexit(snd_close));
    W_REC_RET(v);
    return v;
}

// ---- The other shims ---------------------------------------------------------------------------------------------------

extern CmdLineParam cmdline_param_nosound;
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool sound_lib_nosound_found() { return cmdline_param_nosound.found(); }
#endif
#ifndef RUST_SOUND_LIB_RETIRED
int sound_lib_snd_load(int handle, bool streamed) { return SOUND_LIB_SND_LOAD_BODY(handle, streamed); }
#endif
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool sound_lib_snd_file_exists(const char *name) { return snd_file_exists(name); }
#endif
void sound_lib_name_too_long(const char *name) { sprintf(string_buffer, "Sound filename %s too long\n", name); }
#ifndef RUST_SOUND_LIB_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float sound_lib_v3_normalized_dir(vector3 *out, const vector3 *a, const vector3 *b)
{
    return vector3_normalized_dir(out, a, b);
}
void sound_lib_v3_normalize(vector3 *v) { v->normalize(); }
float sound_lib_ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    return ix_point_linesegment(p, a, b, closest);
}
int sound_lib_tf_parse_string(TextFile *tf, char *dest, int size, char open_quote, char close_quote)
{
    return tf->ParseString(dest, size, open_quote, close_quote);
}
float sound_lib_tf_parse_float(TextFile *tf) { return tf->ParseFloat(); }
#endif
static inline const GUID &sl_set(int set)
{
    return set ? DSPROPSETID_EAX20_BufferProperties : DSPROPSETID_EAX20_ListenerProperties;
}
long sound_lib_ks_set(IKsPropertySet *ps, int set, unsigned long id, void *data, unsigned long len)
{
    return ps->Set(sl_set(set), id, NULL, 0, data, len);
}
long sound_lib_ks_get(IKsPropertySet *ps, int set, unsigned long id, void *data, unsigned long len,
                      unsigned long *returned)
{
    return ps->Get(sl_set(set), id, NULL, 0, data, len, returned);
}
long sound_lib_ks_query_support(IKsPropertySet *ps, int set, unsigned long id, unsigned long *support)
{
    return ps->QuerySupport(sl_set(set), id, support);
}
unsigned long sound_lib_ks_release(IKsPropertySet *ps) { return ps->Release(); }
long sound_lib_unknown_query_ks(IUnknown *obj, IKsPropertySet **out)
{
    return obj->QueryInterface(IID_IKsPropertySet, (void **)out);
}
FILE *sound_lib_fopen(const char *name, const char *mode) { return fopen(name, mode); }
int sound_lib_fclose(FILE *f) { return fclose(f); }
void sound_lib_fprintf_d(FILE *f, int v) { fprintf(f, "%d\n", v); }
void sound_lib_fprintf_f(FILE *f, float v) { fprintf(f, "%f\n", v); }
void sound_lib_fscanf_d(FILE *f, int *v) { fscanf(f, "%d\n", v); }
void sound_lib_fscanf_f(FILE *f, float *v) { fscanf(f, "%f\n", v); }
} // extern "C"

// ---- The public names --------------------------------------------------------------------------------------------------

#ifdef RUST_SOUND_LIB_CHECK
static rg_snapshot snap;

// Whether this call is compared: not when a comparison of the module runs (the depth guard: the C++ alone), not off
// the game thread, not while helper_sound's shim recorder is busy on this thread (another module's record or replay).
static bool sl_enter(int f)
{
    if (!sl_on_main()) {
        M.cpp[f]++;
        sl_event(SL_EV_OFF_THREAD);
        return false;
    }
#ifdef SL_HAVE_DS_SHIMS
    if (ds_shim_mode() != 0) {
        M.cpp[f]++;
        sl_event(SL_EV_NESTED);
        return false;
    }
#endif
    // Last: rg_nested claims the module's comparison for this thread (rust_glue.h, "Threads"); rg_begin follows at once.
    if (rg_nested(&M, f)) {
        sl_event(SL_EV_NESTED);
        return false;
    }
    return true;
}
static void sl_start(rg_check *k, int f)
{
    rg_begin(k, &M, f);
    rg_snap_clear(&snap);
}
static void sl_go(rg_check *k, int f)
{
    rg_snap_save(&snap);
    w_begin(k);
    M.cpp[f]++;
}
static void sl_mid()
{
    w_mid();
    rg_snap_mid(&snap);
}
static void sl_finish(rg_check *k)
{
    w_end(k);
    rg_snap_compare(&snap, k, false);
    rg_snap_copy_in(&snap, snap.first);   // the C++'s state: the game goes on with it
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}
static void snap_sound(int h)
{
    if (h >= 0 && h < SND_MAX_SOUNDS)
        rg_snap_add(&snap, "sounds[h]", &sounds[h], sizeof(snd_sound));
}
static void snap_sounds()
{
    rg_snap_add(&snap, "sounds", sounds, sizeof sounds);
    RG_SNAP_VAR(&snap, snd_sounds_initialized);
}
static void snap_flags()
{
    RG_SNAP_VAR(&snap, snd_backend);
    RG_SNAP_VAR(&snap, snd_disabled);
    RG_SNAP_VAR(&snap, snd_group_volumes);
}
static void snap_listener()
{
    RG_SNAP_VAR(&snap, snd_listener_pos);
    RG_SNAP_VAR(&snap, snd_listener_vel);
    RG_SNAP_VAR(&snap, snd_listener_orient);
}
static void snap_eax()
{
    RG_SNAP_VAR(&snap, eax_reverb_muted);
    RG_SNAP_VAR(&snap, eax_saved_reverb);
    RG_SNAP_VAR(&snap, eax_property_set);
    RG_SNAP_VAR(&snap, eax_enabled);
}
static void snap_out(const char *name, void *p, size_t n)
{
    if (p)
        rg_snap_add(&snap, name, p, n);
}
// A compared call with a result: `snaps` adds the ranges, the C++ then the Rust run, the results are compared.
#define SL_CMP(F, T, snaps, cpp, rs, ck)                                                                               \
    if (!sl_enter(F))                                                                                                  \
        return cpp;                                                                                                    \
    rg_check k;                                                                                                        \
    sl_start(&k, F);                                                                                                   \
    snaps;                                                                                                             \
    sl_go(&k, F);                                                                                                      \
    T c = cpp;                                                                                                         \
    sl_mid();                                                                                                          \
    T r = rs;                                                                                                          \
    ck(&k, "result", r, c);                                                                                            \
    sl_finish(&k);                                                                                                     \
    return c
#define SL_CMP_VOID(F, snaps, cpp, rs)                                                                                 \
    if (!sl_enter(F)) {                                                                                                \
        cpp;                                                                                                           \
        return;                                                                                                        \
    }                                                                                                                  \
    rg_check k;                                                                                                        \
    sl_start(&k, F);                                                                                                   \
    snaps;                                                                                                             \
    sl_go(&k, F);                                                                                                      \
    cpp;                                                                                                               \
    sl_mid();                                                                                                          \
    rs;                                                                                                                \
    sl_finish(&k)
static inline void ck_b(rg_check *k, const char *w, bool r, bool c) { rg_ck_i(k, w, r, c); }
// The C++ alone, counted (EAX with the device on; the trace-only functions).
#define SL_CPP_ALONE(F, ev, body)                                                                                      \
    do {                                                                                                               \
        M.cpp[F]++;                                                                                                    \
        if (ev)                                                                                                        \
            sl_event(SL_EV_EAX_DEVICE);                                                                                \
        return body;                                                                                                   \
    } while (0)
#endif

#ifdef RUST_SOUND_LIB_RETIRED
// --retire sound_lib (round 15, src/rust/notes/retire.md): snd_load's C++ body is not compiled; the sound trace's wrapper
// (or the game, in a build without it) gets the Rust under the same name.
extern "C" int rs_sound_lib_snd_load(int handle, bool streamed);
int SOUND_LIB_SND_LOAD_BODY(int handle, bool streamed) { return rs_sound_lib_snd_load(handle, streamed); }
#endif

// The functions, in unit order. snd_params_equal is the unit's static: only the Rust's snd_get_handle calls the
// Rust's (no public name; compared through snd_get_handle).
#ifndef RUST_SOUND_LIB_CHECK
int SLW(snd_init)(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool no_sound, bool dsinit)
{
    sl_on_main();
    return rs_sound_lib_snd_init(hwnd, rate, bits, channels, use_ds3d, use_eax, no_sound, dsinit);
}
void snd_init_sounds() { sl_on_main(); rs_sound_lib_snd_init_sounds(); }
void snd_init_group_volumes() { rs_sound_lib_snd_init_group_volumes(); }
void snd_close() { rs_sound_lib_snd_close(); }
void SLW(snd_change_listener)(vector3 *pos, vector3 *vel, matrix *orient) { rs_sound_lib_snd_change_listener(pos, vel, orient); }
void SLW(snd_do_frame)() { rs_sound_lib_snd_do_frame(); }
void SLW(snd_pause_all)(int a, int b) { rs_sound_lib_snd_pause_all(a, b); }
void SLW(snd_unpause_all)() { rs_sound_lib_snd_unpause_all(); }
int SLW(snd_get_handle)(const char *name, float min_range, float volume, float rolloff, int group, bool from_start)
{
    return rs_sound_lib_snd_get_handle(name, min_range, volume, rolloff, group, from_start);
}
void SLW(snd_unload)(int handle) { rs_sound_lib_snd_unload(handle); }
void SLW(snd_free)(int handle) { rs_sound_lib_snd_free(handle); }
void SLW(snd_level_page_in)() { rs_sound_lib_snd_level_page_in(); }
void SLW(snd_level_release)() { rs_sound_lib_snd_level_release(); }
int SLW(snd_play)(int handle, float volume, float pan, int a, int unused)
{
    return rs_sound_lib_snd_play(handle, volume, pan, a, unused);
}
float snd_get_volume(int handle, float scale) { return rs_sound_lib_snd_get_volume(handle, scale); }
int SLW(snd_play_looping)(int handle, float volume, float pan, int a, int unused)
{
    return rs_sound_lib_snd_play_looping(handle, volume, pan, a, unused);
}
int SLW(snd_play_streamed)(int handle, float volume, float pan) { return rs_sound_lib_snd_play_streamed(handle, volume, pan); }
int SLW(snd_play_streamed_looping)(int handle, float volume, float pan)
{
    return rs_sound_lib_snd_play_streamed_looping(handle, volume, pan);
}
float SLW(snd_calc_volume_3d)(int handle, const vector3 *pos, float scale)
{
    return rs_sound_lib_snd_calc_volume_3d(handle, pos, scale);
}
float SLW(sound_emitter_calc_volume)(int handle, const vector3 *a, const vector3 *b, float scale)
{
    return rs_sound_lib_sound_emitter_calc_volume(handle, a, b, scale);
}
float SLW(snd_calc_pan)(const vector3 *pos) { return rs_sound_lib_snd_calc_pan(pos); }
float SLW(sound_emitter_calc_pan)(const vector3 *a, const vector3 *b) { return rs_sound_lib_sound_emitter_calc_pan(a, b); }
int SLW(sound_emitter_calc_doppler)(int freq, const vector3 *pos, const vector3 *vel)
{
    return rs_sound_lib_sound_emitter_calc_doppler(freq, pos, vel);
}
int SLW(sound_emitter_calc_doppler_segment)(int freq, const vector3 *a, const vector3 *b, const vector3 *vel)
{
    return rs_sound_lib_sound_emitter_calc_doppler_segment(freq, a, b, vel);
}
int SLW(snd_play_3d)(int handle, const vector3 *pos, bool looping, int a, int unused)
{
    return rs_sound_lib_snd_play_3d(handle, pos, looping, a, unused);
}
void SLW(snd_stop)(int sig) { rs_sound_lib_snd_stop(sig); }
void SLW(snd_stop_all)() { rs_sound_lib_snd_stop_all(); }
void SLW(snd_stop_fade)(int sig, int ms) { rs_sound_lib_snd_stop_fade(sig, ms); }
bool SLW(snd_is_playing)(int sig) { return rs_sound_lib_snd_is_playing(sig); }
void SLW(snd_set_volume)(int sig, float volume) { rs_sound_lib_snd_set_volume(sig, volume); }
void SLW(snd_set_pan)(int sig, float pan) { rs_sound_lib_snd_set_pan(sig, pan); }
void SLW(snd_set_frequency)(int sig, int freq) { rs_sound_lib_snd_set_frequency(sig, freq); }
int SLW(snd_get_frequency)(int sig, unsigned int *freq) { return rs_sound_lib_snd_get_frequency(sig, freq); }
void snd_get_format(int handle, int *a, int *b, int *c) { rs_sound_lib_snd_get_format(handle, a, b, c); }
void SLW(snd_set_group_volume)(int group, float volume) { rs_sound_lib_snd_set_group_volume(group, volume); }
snd_sound *snd_get_sound(int handle) { return rs_sound_lib_snd_get_sound(handle); }
int snd_get_sound_info(int handle, snd_sound *out) { return rs_sound_lib_snd_get_sound_info(handle, out); }
void sounds_parse_entry(TextFile *tf, int index) { rs_sound_lib_sounds_parse_entry(tf, index); }
bool snd_is_ds3d_enabled() { return rs_sound_lib_snd_is_ds3d_enabled(); }
bool SLW(snd_is_eax_enabled)() { return rs_sound_lib_snd_is_eax_enabled(); }
float snd_calc_rolloff(float min_range, float rolloff, float volume)
{
    return rs_sound_lib_snd_calc_rolloff(min_range, rolloff, volume);
}
void SLW(snd_set_eax_environment)(const char *name) { rs_sound_lib_snd_set_eax_environment(name); }
int eax_set_environment(int env) { return rs_sound_lib_eax_set_environment(env); }
int eax_set_environment_by_name(const char *name) { return rs_sound_lib_eax_set_environment_by_name(name); }
void eax_close() { rs_sound_lib_eax_close(); }
int eax_init() { return rs_sound_lib_eax_init(); }
void eax_buffer_init(IUnknown *buffer) { rs_sound_lib_eax_buffer_init(buffer); }
void SLW(eax_mute_reverb)() { rs_sound_lib_eax_mute_reverb(); }
void SLW(eax_restore_reverb)() { rs_sound_lib_eax_restore_reverb(); }
int SLW(eax_save_props)(const char *filename) { return rs_sound_lib_eax_save_props(filename); }
void eax_get_listener_props(EAXLISTENERPROPERTIES *props) { rs_sound_lib_eax_get_listener_props(props); }
int SLW(eax_load_props)(const char *filename) { return rs_sound_lib_eax_load_props(filename); }
void SLW(eax_set_listener_props)(EAXLISTENERPROPERTIES *props) { rs_sound_lib_eax_set_listener_props(props); }

#else // RUST_SOUND_LIB_CHECK

int SLW(snd_init)(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool no_sound, bool dsinit)
{
    // ds_init's nested eax_init writes the EAX data inside the recorded call (once): not in the snapshot.
    SL_CMP(SL_SND_INIT, int, (snap_flags(), snap_sounds()),
           sound_lib_cpp_snd_init(hwnd, rate, bits, channels, use_ds3d, use_eax, no_sound, dsinit),
           rs_sound_lib_snd_init(hwnd, rate, bits, channels, use_ds3d, use_eax, no_sound, dsinit), rg_ck_i);
}
void snd_init_sounds() { SL_CMP_VOID(SL_SND_INIT_SOUNDS, snap_sounds(), sound_lib_cpp_snd_init_sounds(), rs_sound_lib_snd_init_sounds()); }
void snd_init_group_volumes()
{
    SL_CMP_VOID(SL_SND_INIT_GROUP_VOLUMES, snap_flags(), sound_lib_cpp_snd_init_group_volumes(),
                rs_sound_lib_snd_init_group_volumes());
}
void snd_close() { SL_CMP_VOID(SL_SND_CLOSE, snap_sounds(), sound_lib_cpp_snd_close(), rs_sound_lib_snd_close()); }
void SLW(snd_change_listener)(vector3 *pos, vector3 *vel, matrix *orient)
{
    SL_CMP_VOID(SL_SND_CHANGE_LISTENER, snap_listener(), sound_lib_cpp_snd_change_listener(pos, vel, orient),
                rs_sound_lib_snd_change_listener(pos, vel, orient));
}
void SLW(snd_do_frame)() { SL_CMP_VOID(SL_SND_DO_FRAME, (void)0, sound_lib_cpp_snd_do_frame(), rs_sound_lib_snd_do_frame()); }
void SLW(snd_pause_all)(int a, int b)
{
    SL_CMP_VOID(SL_SND_PAUSE_ALL, (void)0, sound_lib_cpp_snd_pause_all(a, b), rs_sound_lib_snd_pause_all(a, b));
}
void SLW(snd_unpause_all)()
{
    SL_CMP_VOID(SL_SND_UNPAUSE_ALL, (void)0, sound_lib_cpp_snd_unpause_all(), rs_sound_lib_snd_unpause_all());
}
int SLW(snd_get_handle)(const char *name, float min_range, float volume, float rolloff, int group, bool from_start)
{
    SL_CMP(SL_SND_GET_HANDLE, int, (snap_sounds(), rg_snap_add(&snap, "string_buffer", string_buffer, 0x140)),
           sound_lib_cpp_snd_get_handle(name, min_range, volume, rolloff, group, from_start),
           rs_sound_lib_snd_get_handle(name, min_range, volume, rolloff, group, from_start), rg_ck_i);
}
void SLW(snd_unload)(int handle)
{
    SL_CMP_VOID(SL_SND_UNLOAD, snap_sound(handle), sound_lib_cpp_snd_unload(handle), rs_sound_lib_snd_unload(handle));
}
void SLW(snd_free)(int handle)
{
    SL_CMP_VOID(SL_SND_FREE, snap_sound(handle), sound_lib_cpp_snd_free(handle), rs_sound_lib_snd_free(handle));
}
void SLW(snd_level_page_in)()
{
    SL_CMP_VOID(SL_SND_LEVEL_PAGE_IN, snap_sounds(), sound_lib_cpp_snd_level_page_in(), rs_sound_lib_snd_level_page_in());
}
void SLW(snd_level_release)()
{
    SL_CMP_VOID(SL_SND_LEVEL_RELEASE, snap_sounds(), sound_lib_cpp_snd_level_release(), rs_sound_lib_snd_level_release());
}
int SLW(snd_play)(int handle, float volume, float pan, int a, int unused)
{
    SL_CMP(SL_SND_PLAY, int, snap_sound(handle), sound_lib_cpp_snd_play(handle, volume, pan, a, unused),
           rs_sound_lib_snd_play(handle, volume, pan, a, unused), rg_ck_i);
}
float snd_get_volume(int handle, float scale)
{
    SL_CMP(SL_SND_GET_VOLUME, float, (void)0, sound_lib_cpp_snd_get_volume(handle, scale),
           rs_sound_lib_snd_get_volume(handle, scale), rg_ck_f);
}
int SLW(snd_play_looping)(int handle, float volume, float pan, int a, int unused)
{
    SL_CMP(SL_SND_PLAY_LOOPING, int, snap_sound(handle), sound_lib_cpp_snd_play_looping(handle, volume, pan, a, unused),
           rs_sound_lib_snd_play_looping(handle, volume, pan, a, unused), rg_ck_i);
}
int SLW(snd_play_streamed)(int handle, float volume, float pan)
{
    SL_CMP(SL_SND_PLAY_STREAMED, int, snap_sound(handle), sound_lib_cpp_snd_play_streamed(handle, volume, pan),
           rs_sound_lib_snd_play_streamed(handle, volume, pan), rg_ck_i);
}
int SLW(snd_play_streamed_looping)(int handle, float volume, float pan)
{
    SL_CMP(SL_SND_PLAY_STREAMED_LOOPING, int, snap_sound(handle),
           sound_lib_cpp_snd_play_streamed_looping(handle, volume, pan),
           rs_sound_lib_snd_play_streamed_looping(handle, volume, pan), rg_ck_i);
}
float SLW(snd_calc_volume_3d)(int handle, const vector3 *pos, float scale)
{
    SL_CMP(SL_SND_CALC_VOLUME_3D, float, (void)0, sound_lib_cpp_snd_calc_volume_3d(handle, pos, scale),
           rs_sound_lib_snd_calc_volume_3d(handle, pos, scale), rg_ck_f);
}
float SLW(sound_emitter_calc_volume)(int handle, const vector3 *a, const vector3 *b, float scale)
{
    SL_CMP(SL_SOUND_EMITTER_CALC_VOLUME, float, (void)0, sound_lib_cpp_sound_emitter_calc_volume(handle, a, b, scale),
           rs_sound_lib_sound_emitter_calc_volume(handle, a, b, scale), rg_ck_f);
}
float SLW(snd_calc_pan)(const vector3 *pos)
{
    SL_CMP(SL_SND_CALC_PAN, float, (void)0, sound_lib_cpp_snd_calc_pan(pos), rs_sound_lib_snd_calc_pan(pos), rg_ck_f);
}
float SLW(sound_emitter_calc_pan)(const vector3 *a, const vector3 *b)
{
    SL_CMP(SL_SOUND_EMITTER_CALC_PAN, float, (void)0, sound_lib_cpp_sound_emitter_calc_pan(a, b),
           rs_sound_lib_sound_emitter_calc_pan(a, b), rg_ck_f);
}
int SLW(sound_emitter_calc_doppler)(int freq, const vector3 *pos, const vector3 *vel)
{
    SL_CMP(SL_SOUND_EMITTER_CALC_DOPPLER, int, (void)0, sound_lib_cpp_sound_emitter_calc_doppler(freq, pos, vel),
           rs_sound_lib_sound_emitter_calc_doppler(freq, pos, vel), rg_ck_i);
}
int SLW(sound_emitter_calc_doppler_segment)(int freq, const vector3 *a, const vector3 *b, const vector3 *vel)
{
    SL_CMP(SL_SOUND_EMITTER_CALC_DOPPLER_SEGMENT, int, (void)0,
           sound_lib_cpp_sound_emitter_calc_doppler_segment(freq, a, b, vel),
           rs_sound_lib_sound_emitter_calc_doppler_segment(freq, a, b, vel), rg_ck_i);
}
int SLW(snd_play_3d)(int handle, const vector3 *pos, bool looping, int a, int unused)
{
    SL_CMP(SL_SND_PLAY_3D, int, snap_sound(handle), sound_lib_cpp_snd_play_3d(handle, pos, looping, a, unused),
           rs_sound_lib_snd_play_3d(handle, pos, looping, a, unused), rg_ck_i);
}
void SLW(snd_stop)(int sig) { SL_CMP_VOID(SL_SND_STOP, (void)0, sound_lib_cpp_snd_stop(sig), rs_sound_lib_snd_stop(sig)); }
void SLW(snd_stop_all)() { SL_CMP_VOID(SL_SND_STOP_ALL, (void)0, sound_lib_cpp_snd_stop_all(), rs_sound_lib_snd_stop_all()); }
void SLW(snd_stop_fade)(int sig, int ms)
{
    SL_CMP_VOID(SL_SND_STOP_FADE, (void)0, sound_lib_cpp_snd_stop_fade(sig, ms), rs_sound_lib_snd_stop_fade(sig, ms));
}
bool SLW(snd_is_playing)(int sig)
{
    SL_CMP(SL_SND_IS_PLAYING, bool, (void)0, sound_lib_cpp_snd_is_playing(sig), rs_sound_lib_snd_is_playing(sig), ck_b);
}
void SLW(snd_set_volume)(int sig, float volume)
{
    SL_CMP_VOID(SL_SND_SET_VOLUME, (void)0, sound_lib_cpp_snd_set_volume(sig, volume), rs_sound_lib_snd_set_volume(sig, volume));
}
void SLW(snd_set_pan)(int sig, float pan)
{
    SL_CMP_VOID(SL_SND_SET_PAN, (void)0, sound_lib_cpp_snd_set_pan(sig, pan), rs_sound_lib_snd_set_pan(sig, pan));
}
void SLW(snd_set_frequency)(int sig, int freq)
{
    SL_CMP_VOID(SL_SND_SET_FREQUENCY, (void)0, sound_lib_cpp_snd_set_frequency(sig, freq),
                rs_sound_lib_snd_set_frequency(sig, freq));
}
int SLW(snd_get_frequency)(int sig, unsigned int *freq)
{
    SL_CMP(SL_SND_GET_FREQUENCY, int, snap_out("*freq", freq, sizeof *freq), sound_lib_cpp_snd_get_frequency(sig, freq),
           rs_sound_lib_snd_get_frequency(sig, freq), rg_ck_i);
}
void snd_get_format(int handle, int *a, int *b, int *c)
{
    SL_CMP_VOID(SL_SND_GET_FORMAT,
                (snap_sound(handle), snap_out("*a", a, sizeof *a), snap_out("*b", b, sizeof *b), snap_out("*c", c, sizeof *c)),
                sound_lib_cpp_snd_get_format(handle, a, b, c), rs_sound_lib_snd_get_format(handle, a, b, c));
}
void SLW(snd_set_group_volume)(int group, float volume)
{
    SL_CMP_VOID(SL_SND_SET_GROUP_VOLUME, snap_flags(), sound_lib_cpp_snd_set_group_volume(group, volume),
                rs_sound_lib_snd_set_group_volume(group, volume));
}
snd_sound *snd_get_sound(int handle)
{
    SL_CMP(SL_SND_GET_SOUND, snd_sound *, (void)0, sound_lib_cpp_snd_get_sound(handle), rs_sound_lib_snd_get_sound(handle),
           rg_ck_p);
}
int snd_get_sound_info(int handle, snd_sound *out)
{
    SL_CMP(SL_SND_GET_SOUND_INFO, int, snap_out("*out", out, sizeof *out), sound_lib_cpp_snd_get_sound_info(handle, out),
           rs_sound_lib_snd_get_sound_info(handle, out), rg_ck_i);
}
void sounds_parse_entry(TextFile *tf, int index)
{
    // The parser reads from its buffer: the TextFile object (its position) is restored before the Rust reads again.
    SL_CMP_VOID(SL_SOUNDS_PARSE_ENTRY, (snap_sound(index), snap_out("TextFile", tf, sizeof *tf)),
                sound_lib_cpp_sounds_parse_entry(tf, index), rs_sound_lib_sounds_parse_entry(tf, index));
}
bool snd_is_ds3d_enabled()
{
    SL_CMP(SL_SND_IS_DS3D_ENABLED, bool, (void)0, sound_lib_cpp_snd_is_ds3d_enabled(), rs_sound_lib_snd_is_ds3d_enabled(),
           ck_b);
}
bool SLW(snd_is_eax_enabled)()
{
    SL_CMP(SL_SND_IS_EAX_ENABLED, bool, (void)0, sound_lib_cpp_snd_is_eax_enabled(), rs_sound_lib_snd_is_eax_enabled(),
           ck_b);
}
float snd_calc_rolloff(float min_range, float rolloff, float volume)
{
    SL_CMP(SL_SND_CALC_ROLLOFF, float, (void)0, sound_lib_cpp_snd_calc_rolloff(min_range, rolloff, volume),
           rs_sound_lib_snd_calc_rolloff(min_range, rolloff, volume), rg_ck_f);
}
void SLW(snd_set_eax_environment)(const char *name)
{
    SL_CMP_VOID(SL_SND_SET_EAX_ENVIRONMENT, (void)0, sound_lib_cpp_snd_set_eax_environment(name),
                rs_sound_lib_snd_set_eax_environment(name));
}

// EAX: compared while EAX is off (no COM call is made then); with EAX on the C++ alone (counted).
int eax_set_environment(int env)
{
    if (eax_enabled)
        SL_CPP_ALONE(SL_EAX_SET_ENVIRONMENT, true, sound_lib_cpp_eax_set_environment(env));
    SL_CMP(SL_EAX_SET_ENVIRONMENT, int, snap_eax(), sound_lib_cpp_eax_set_environment(env),
           rs_sound_lib_eax_set_environment(env), rg_ck_i);
}
int eax_set_environment_by_name(const char *name)
{
    if (eax_enabled)
        SL_CPP_ALONE(SL_EAX_SET_ENVIRONMENT_BY_NAME, true, sound_lib_cpp_eax_set_environment_by_name(name));
    SL_CMP(SL_EAX_SET_ENVIRONMENT_BY_NAME, int, snap_eax(), sound_lib_cpp_eax_set_environment_by_name(name),
           rs_sound_lib_eax_set_environment_by_name(name), rg_ck_i);
}
void eax_close() { SL_CMP_VOID(SL_EAX_CLOSE, snap_eax(), sound_lib_cpp_eax_close(), rs_sound_lib_eax_close()); }
int eax_init()
{
    // With a property set to take, the support test is a COM call: the C++ alone.
    // (read as the data ds_get_eax_property_set returns, so the check makes no call of its own)
    if (eax_enabled != true && ds_eax_property_set != NULL)
        SL_CPP_ALONE(SL_EAX_INIT, true, sound_lib_cpp_eax_init());
    SL_CMP(SL_EAX_INIT, int, snap_eax(), sound_lib_cpp_eax_init(), rs_sound_lib_eax_init(), rg_ck_i);
}
void eax_buffer_init(IUnknown *buffer)
{
    if (eax_enabled) {
        M.cpp[SL_EAX_BUFFER_INIT]++;
        sl_event(SL_EV_EAX_DEVICE);
        sound_lib_cpp_eax_buffer_init(buffer);
        return;
    }
    SL_CMP_VOID(SL_EAX_BUFFER_INIT, snap_eax(), sound_lib_cpp_eax_buffer_init(buffer), rs_sound_lib_eax_buffer_init(buffer));
}
void SLW(eax_mute_reverb)()
{
    if (eax_enabled) {
        M.cpp[SL_EAX_MUTE_REVERB]++;
        sl_event(SL_EV_EAX_DEVICE);
        sound_lib_cpp_eax_mute_reverb();
        return;
    }
    SL_CMP_VOID(SL_EAX_MUTE_REVERB, snap_eax(), sound_lib_cpp_eax_mute_reverb(), rs_sound_lib_eax_mute_reverb());
}
void SLW(eax_restore_reverb)()
{
    if (eax_enabled) {
        M.cpp[SL_EAX_RESTORE_REVERB]++;
        sl_event(SL_EV_EAX_DEVICE);
        sound_lib_cpp_eax_restore_reverb();
        return;
    }
    SL_CMP_VOID(SL_EAX_RESTORE_REVERB, snap_eax(), sound_lib_cpp_eax_restore_reverb(), rs_sound_lib_eax_restore_reverb());
}
// Trace-only: a file is written and the property set is read unconditionally.
int SLW(eax_save_props)(const char *filename) { SL_CPP_ALONE(SL_EAX_SAVE_PROPS, false, sound_lib_cpp_eax_save_props(filename)); }
void eax_get_listener_props(EAXLISTENERPROPERTIES *props)
{
    M.cpp[SL_EAX_GET_LISTENER_PROPS]++;
    sound_lib_cpp_eax_get_listener_props(props);
}
int SLW(eax_load_props)(const char *filename)
{
    if (eax_enabled)
        SL_CPP_ALONE(SL_EAX_LOAD_PROPS, true, sound_lib_cpp_eax_load_props(filename));
    SL_CMP(SL_EAX_LOAD_PROPS, int, snap_eax(), sound_lib_cpp_eax_load_props(filename), rs_sound_lib_eax_load_props(filename),
           rg_ck_i);
}
void SLW(eax_set_listener_props)(EAXLISTENERPROPERTIES *props)
{
    if (eax_property_set != NULL) {
        M.cpp[SL_EAX_SET_LISTENER_PROPS]++;
        sl_event(SL_EV_EAX_DEVICE);
        sound_lib_cpp_eax_set_listener_props(props);
        return;
    }
    SL_CMP_VOID(SL_EAX_SET_LISTENER_PROPS, snap_eax(), sound_lib_cpp_eax_set_listener_props(props),
                rs_sound_lib_eax_set_listener_props(props));
}
#endif // RUST_SOUND_LIB_CHECK

#endif // RUST_SOUND_LIB
