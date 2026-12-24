// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module ds_layer (the DirectSound layer:
// vsdk/unnamed_ds_0x55bf90.cpp, vsdk/unnamed_ds3d_0x55ddb0.cpp) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_DS_LAYER. Not original code. Notes: src/rust/notes/ds_layer.md.
//
// The public names of the 62 ported functions are defined here (the units' bodies are cpp_<name>,
// engine/rust/ds_layer_rust.h). --rust: each forwards to the Rust export rs_ds_layer_<name> (ds_layer.rs).
//
// The world: the device goes through helper_sound's shims (modern/ds_shims.cpp: the C++'s COM calls reach them through
// proxy objects, the Rust calls them directly). The calls out of the module (sndstream's wav_* / acm_* / snd_stream_*,
// the EAX unit's eax_*, malloc / free, LoadLibrary / FreeLibrary) go through ds_layer_w_* below: in --rust they are made;
// in --rust-check the units #define theirs to the same functions, which record them (C++ side) or replay them (Rust).
//
// Check mode (--rust-check), the outermost call on the game thread only, every function (none is trace-only). A sound
// must never play twice and a buffer never be created twice, so the order is C++ first (the files / mem_time template):
//   1. snd_stream_lock is held for the whole comparison when ds_initialized (the stream timer thread reads ds_channels
//      and ds_buffers under it; never across ds_init or ds_close, which create and delete the lock);
//   2. the snapshot: ds_channels, the scalars, the volume table, and per function the one ds_buffers record, the caller's
//      out values, the stream source buffer; snd_streams (sndstream's) is put back for the Rust and not compared;
//   3. the C++ with both recorders on (helper_sound's for the device, ours for the calls out of the module; the shims
//      are suspended inside our calls, so what sndstream or the EAX unit do inside them is theirs);
//   4. the C++'s end state kept, the snapshot written back; the Rust in replay (no device call, no call out of the
//      module is made: each is matched to the next record and gets the C++'s result and out values);
//   5. compared: results, snapshot, device calls (ds_shim_replay_end), our calls (none missing or extra, same
//      arguments); then the C++'s state is written back: the game always goes on with the C++.
// A call while a comparison of this module runs (the depth guard), from another thread that did not get the module's
// claim in time (rust_glue.h), or while helper_sound's shims record or replay for another module runs the C++ alone and
// is counted (nested, off-thread, foreign).
#if defined(RUST_DS_LAYER) && !defined(RUST_DS_LAYER_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <mmsystem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/snd/ds.h"
#include "vsdk/snd/snd.h"
#include "vsdk/snd/unnamed_sndstream_0x566560.h"
#include "vsdk/os/timestamp.h"
#include "engine/rust/ds_layer_rust.h"
#define RG_SNAP_BYTES (512 * 1024)
#define RG_SNAP_RANGES 32
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "modern/ds_shims.h"

enum { F_COUNT = 62, E_SETFREQ_NO_CHANNEL = 62 };
static const char *const fn_names[F_COUNT] = {
    "ds_is_3d_buffer", "ds_duplicate_buffer", "ds_eax_init", "ds_init", "ds_init_buffers", "ds_init_channels", "ds_channel_init", "ds_init_volume_table", "ds_close", "ds_close_channels", "ds_channel_release", "ds_close_buffers", "ds_sound_release", "ds_load_buffer", "ds_load_buffer_data", "ds_create_buffer", "ds_fill_buffer", "ds_get_3d_interface", "ds_load_buffer_acm", "ds_wav_open", "ds_find_free_buffer", "ds_find_buffer", "ds_unload_buffer", "ds_play_3d", "ds_volume_to_attenuation", "ds_find_free_channel", "ds_play", "ds_play_streamed", "ds_stream_open", "ds_stream_read_chunk", "ds_stop", "ds_stop_fade", "ds_do_frame", "ds_channel_update_fade", "ds_channel_is_playing", "ds_pause_all", "ds_channel_unpause", "ds_unpause_all", "ds_stop_all", "ds_set_volume", "ds_set_pan", "ds_set_frequency", "ds_is_playing", "ds_get_format", "ds_get_frequency", "ds_get_channel", "ds_get_num_playing_channels", "ds_get_primary_buffer", "ds_get_eax_property_set", "ds_error_string", "ds_is_ds3d_enabled", "ds_is_eax_enabled", "ds_disable_eax", "ds_set_group_volume", "ds_estimate_duration", "ds_set_eax_environment", "ds3d_update_buffer", "ds3d_update_listener", "ds3d_close", "ds3d_release_listener", "ds3d_init", "ds3d_init_listener"
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ds_layer", F_COUNT, fn_names, rs_ds_layer_counters, NULL);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_DS_LAYER_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static unsigned long long ev_foreign, ev_w_extra, ev_w_missing, ev_w_differ;

static void report(const char *when)
{
    char extra[384];
    _snprintf(extra, sizeof extra, "; events: set_frequency without a channel %llu, off-thread %llu, foreign %llu, "
              "world extra %llu, missing %llu, differing %llu, overlap %llu, stale %llu", rs_ds_layer_counters[E_SETFREQ_NO_CHANNEL],
              M.off_thread, ev_foreign, ev_w_extra, ev_w_missing, ev_w_differ, M.overlap, M.stale);
    extra[sizeof extra - 1] = 0;
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_ds_layer_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust ds_layer: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_ds_layer_level_loaded() {}

#ifdef DS_LAYER_PLANT_FAULT
// The acceptance's planted fault (notes): the Rust's volume conversion one table entry low (DsTrace sees it).
static struct ds_layer_plant {
    ds_layer_plant() { rs_ds_layer_plant_fault = 1; }
} ds_layer_plant_on;
#endif

#ifndef RUST_DS_LAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ds_layer_rt_set_timeout(int *t, int ms) { ((RealtimeTimer *)t)->SetTimeout(ms); }
extern "C" bool ds_layer_rt_elapsed(int *t) { return ((RealtimeTimer *)t)->elapsed(); }
#endif

// ---- The world calls out of the module: live, recorded (C++ side) or replayed (Rust side) ------------------------------
enum { W_LIVE, W_REC, W_REPLAY };
enum {
    K_LOADLIB = 1, K_FREELIB, K_MALLOC, K_FREE, K_WAV_OPEN, K_WAV_DESCEND, K_WAV_READ, K_WAV_CLOSE, K_ACM_OPEN, K_ACM_CLOSE,
    K_ACM_SIZE, K_ACM_SIZE_B, K_ACM_CONVERT, K_ACM_CLOSE_ALL, K_SS_INIT, K_SS_CLOSE_ALL, K_SS_STOP, K_SS_START, K_EAX_INIT,
    K_EAX_CLOSE, K_EAX_BUFFER_INIT, K_EAX_ENV
};
static const char *const k_names[] = { "?", "LoadLibrary", "FreeLibrary", "malloc", "free", "wav_open", "wav_descend_data",
    "wav_read", "wav_close", "acm_stream_open", "acm_stream_close", "acm_stream_size", "acm_stream_size_b", "acm_convert",
    "acm_close", "snd_stream_init", "snd_stream_close_all", "snd_stream_stop", "snd_stream_start", "eax_init", "eax_close",
    "eax_buffer_init", "eax_set_environment_by_name" };
struct wrec {
    int kind;
    long long a[4];
    long long ret;
    size_t off, len;      // its out values in wblob, in the order the call wrote them
};
static int wmode = W_LIVE;
static wrec *wr;
static int wn, wcap, wpos;
static unsigned char *wblob;
static size_t wblob_len, wblob_cap, wcur;
static rg_check *wck;
static bool wbad;
// the Rust's own blocks of a replayed malloc: (the C++'s pointer, the Rust's block)
struct wblock { void *cpp, *rs; bool freed; };
static wblock wblocks[16];
static int wnblocks;

static unsigned w_hash(const void *p, size_t n)
{
    unsigned h = 2166136261u;
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; p && i < n; i++)
        h = (h ^ b[i]) * 16777619u;
    return h;
}
static void w_blob_put(const void *p, size_t n)
{
    if (wblob_len + n > wblob_cap) {
        size_t c = wblob_cap ? wblob_cap : 1 << 20;
        while (c < wblob_len + n)
            c *= 2;
        wblob = (unsigned char *)realloc(wblob, c);
        wblob_cap = c;
    }
    if (n)
        memcpy(wblob + wblob_len, p, n);
    wblob_len += n;
}
// C++ side: one record (its out values follow with w_out_rec).
static wrec *w_rec(int kind, long long a0, long long a1, long long a2, long long a3, long long ret)
{
    if (wn == wcap) {
        wcap = wcap ? wcap * 2 : 256;
        wr = (wrec *)realloc(wr, (size_t)wcap * sizeof *wr);
    }
    wrec *r = &wr[wn++];
    r->kind = kind;
    r->a[0] = a0, r->a[1] = a1, r->a[2] = a2, r->a[3] = a3;
    r->ret = ret;
    r->off = wblob_len;
    r->len = 0;
    return r;
}
static void w_out_rec(wrec *r, const void *p, size_t n)
{
    w_blob_put(p, n);
    r->len += n;
}
// Rust side: the next record, matched by kind and arguments; NULL (and one note) once the calls stop matching.
static wrec *w_next(int kind, long long a0, long long a1, long long a2, long long a3)
{
    if (wbad)
        return NULL;
    if (wpos >= wn) {
        ev_w_extra++;
        rg_note(wck, " world: extra %s (after %d calls);", k_names[kind], wpos);
        wbad = true;
        return NULL;
    }
    wrec *r = &wr[wpos];
    if (r->kind != kind || r->a[0] != a0 || r->a[1] != a1 || r->a[2] != a2 || r->a[3] != a3) {
        ev_w_differ++;
        rg_note(wck, " world call %d: rs %s(%llx,%llx,%llx,%llx) cpp %s(%llx,%llx,%llx,%llx);", wpos, k_names[kind], a0, a1,
                a2, a3, k_names[r->kind], r->a[0], r->a[1], r->a[2], r->a[3]);
        wbad = true;
        return NULL;
    }
    wpos++;
    wcur = r->off;
    return r;
}
// Rust side: the next out value of the record into the Rust's pointer (skipped for a NULL pointer).
static void w_out(wrec *r, void *p, size_t n)
{
    if (wcur + n > r->off + r->len) {
        rg_note(wck, " world: %s out values short;", k_names[r->kind]);
        return;
    }
    if (p && n)
        memcpy(p, wblob + wcur, n);
    wcur += n;
}
static void w_rec_begin()
{
    wn = 0;
    wblob_len = 0;
    wmode = W_REC;
}
static void w_rec_end() { wmode = W_LIVE; }
static void w_replay_begin(rg_check *k)
{
    wpos = 0;
    wck = k;
    wbad = false;
    wnblocks = 0;
    wmode = W_REPLAY;
}
static void w_replay_end(rg_check *k)
{
    wmode = W_LIVE;
    if (!wbad && wpos < wn) {
        ev_w_missing++;
        rg_note(k, " world: %d calls missing, first %s;", wn - wpos, k_names[wr[wpos].kind]);
    }
    for (int i = 0; i < wnblocks; i++)
        if (!wblocks[i].freed) {
            rg_note(k, " world: the Rust's block of malloc %d not freed;", i);
            free(wblocks[i].rs);
        }
    wnblocks = 0;
}
// The shims are suspended while the C++ side's call out of the module runs: what the callee does is its own.
struct w_suspend {
    w_suspend() { ds_shim_suspend(); }
    ~w_suspend() { ds_shim_resume(); }
};
#define LIVE(expr)                                                                                                            \
    do {                                                                                                                      \
        if (wmode == W_LIVE)                                                                                                  \
            return expr;                                                                                                      \
    } while (0)
#define LIVE_V(stmt)                                                                                                          \
    do {                                                                                                                      \
        if (wmode == W_LIVE) {                                                                                                \
            stmt;                                                                                                             \
            return;                                                                                                           \
        }                                                                                                                     \
    } while (0)
#define LL(x) ((long long)(x))

extern "C" void *ds_layer_w_load_dsound()
{
    LIVE((void *)LoadLibraryA("dsound.dll"));
    if (wmode == W_REC) {
        void *h = (void *)LoadLibraryA("dsound.dll");
        w_rec(K_LOADLIB, 0, 0, 0, 0, LL(h));
        return h;
    }
    wrec *r = w_next(K_LOADLIB, 0, 0, 0, 0);
    return r ? (void *)r->ret : NULL;
}
extern "C" void ds_layer_w_free_library(void *h)
{
    LIVE_V(FreeLibrary((HMODULE)h));
    if (wmode == W_REC) {
        FreeLibrary((HMODULE)h);
        w_rec(K_FREELIB, LL(h), 0, 0, 0, 0);
        return;
    }
    w_next(K_FREELIB, LL(h), 0, 0, 0);
}
extern "C" void *ds_layer_w_malloc(size_t n)
{
    LIVE(malloc(n));
    if (wmode == W_REC) {
        void *p = malloc(n);
        w_rec(K_MALLOC, LL(n), 0, 0, 0, LL(p));
        return p;
    }
    wrec *r = w_next(K_MALLOC, LL(n), 0, 0, 0);
    if (!r || !r->ret || wnblocks == (int)(sizeof wblocks / sizeof *wblocks))
        return NULL;
    void *p = malloc(n ? n : 1);   // the Rust's own block (the C++'s may be freed by now)
    wblocks[wnblocks].cpp = (void *)r->ret;
    wblocks[wnblocks].rs = p;
    wblocks[wnblocks].freed = false;
    wnblocks++;
    return p;
}
extern "C" void ds_layer_w_free(void *p)
{
    LIVE_V(free(p));
    if (wmode == W_REC) {
        free(p);
        w_rec(K_FREE, LL(p), 0, 0, 0, 0);
        return;
    }
    // the Rust's own block: freed for real, compared as the C++'s pointer; any other block is the C++'s: not freed twice
    void *as_cpp = p;
    for (int i = 0; i < wnblocks; i++)
        if (wblocks[i].rs == p && !wblocks[i].freed) {
            as_cpp = wblocks[i].cpp;
            wblocks[i].freed = true;
            free(p);
            break;
        }
    w_next(K_FREE, LL(as_cpp), 0, 0, 0);
}
// the C++ pointer the Rust's argument stands for (the Rust's malloc blocks map back to the C++'s)
static void *w_as_cpp(void *p)
{
    for (int i = 0; i < wnblocks; i++)
        if (wblocks[i].rs == p)
            return wblocks[i].cpp;
    return p;
}

#ifndef RUST_DS_LAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ds_layer_w_wav_open(const char *path, int offset, HMMIO *out, WAVEFORMATEX **fmt, WAVEFORMATEX **pcm,
                                   MMCKINFO *riff)
{
    LIVE(wav_open(path, offset, out, fmt, pcm, riff));
    long long a0 = w_hash(path, strlen(path)), a2 = LL(out), a3 = LL(riff);
    if (wmode == W_REC) {
        int rc;
        {
            w_suspend s;
            rc = wav_open(path, offset, out, fmt, pcm, riff);
        }
        wrec *r = w_rec(K_WAV_OPEN, a0, offset, a2, a3, rc);
        w_out_rec(r, out, sizeof *out);
        w_out_rec(r, fmt, sizeof *fmt);
        w_out_rec(r, pcm, sizeof *pcm);
        w_out_rec(r, riff, sizeof *riff);
        return rc;
    }
    wrec *r = w_next(K_WAV_OPEN, a0, offset, a2, a3);
    if (!r)
        return -1;
    w_out(r, out, sizeof *out);
    w_out(r, fmt, sizeof *fmt);
    w_out(r, pcm, sizeof *pcm);
    w_out(r, riff, sizeof *riff);
    return (int)r->ret;
}
extern "C" int ds_layer_w_wav_descend_data(HMMIO *h, MMCKINFO *data, MMCKINFO *riff)
{
    LIVE(wav_descend_data(h, data, riff));
    long long a3 = LL(*h);
    if (wmode == W_REC) {
        int rc;
        {
            w_suspend s;
            rc = wav_descend_data(h, data, riff);
        }
        wrec *r = w_rec(K_WAV_DESCEND, LL(h), LL(data), LL(riff), a3, rc);
        w_out_rec(r, data, sizeof *data);
        w_out_rec(r, riff, sizeof *riff);
        return rc;
    }
    wrec *r = w_next(K_WAV_DESCEND, LL(h), LL(data), LL(riff), a3);
    if (!r)
        return -1;
    w_out(r, data, sizeof *data);
    w_out(r, riff, sizeof *riff);
    return (int)r->ret;
}
extern "C" int ds_layer_w_wav_read(HMMIO h, UINT bytes, BYTE *dest, MMCKINFO *ck, UINT *read)
{
    LIVE(wav_read(h, bytes, dest, ck, read));
    if (wmode == W_REC) {
        UINT n = bytes > ck->cksize ? ck->cksize : bytes;   // what wav_read can write into dest
        int rc;
        {
            w_suspend s;
            rc = wav_read(h, bytes, dest, ck, read);
        }
        wrec *r = w_rec(K_WAV_READ, LL(h), bytes, LL(ck), 0, rc);
        w_out_rec(r, ck, sizeof *ck);
        w_out_rec(r, read, sizeof *read);
        w_out_rec(r, &n, sizeof n);
        w_out_rec(r, dest, n);
        return rc;
    }
    wrec *r = w_next(K_WAV_READ, LL(h), bytes, LL(ck), 0);
    if (!r) {
        *read = 0;
        return -1;
    }
    UINT n = 0;
    w_out(r, ck, sizeof *ck);
    w_out(r, read, sizeof *read);
    w_out(r, &n, sizeof n);
    w_out(r, dest, n);
    return (int)r->ret;
}
extern "C" void ds_layer_w_wav_close(HMMIO *h)
{
    LIVE_V(wav_close(h));
    long long a1 = LL(*h);
    if (wmode == W_REC) {
        {
            w_suspend s;
            wav_close(h);
        }
        wrec *r = w_rec(K_WAV_CLOSE, LL(h), a1, 0, 0, 0);
        w_out_rec(r, h, sizeof *h);
        return;
    }
    wrec *r = w_next(K_WAV_CLOSE, LL(h), a1, 0, 0);
    if (r)
        w_out(r, h, sizeof *h);
}
extern "C" int ds_layer_w_acm_stream_open(WAVEFORMATEX *src, WAVEFORMATEX *dst, HACMSTREAM *out, int bits)
{
    LIVE(acm_stream_open(src, dst, out, bits));
    long long a1 = w_hash(src, sizeof *src);   // dst and out may be locals: not compared
    if (wmode == W_REC) {
        int rc;
        {
            w_suspend s;
            rc = acm_stream_open(src, dst, out, bits);
        }
        wrec *r = w_rec(K_ACM_OPEN, LL(src), a1, bits, 0, rc);
        w_out_rec(r, dst, sizeof *dst);
        w_out_rec(r, out, sizeof *out);
        return rc;
    }
    wrec *r = w_next(K_ACM_OPEN, LL(src), a1, bits, 0);
    if (!r)
        return -1;
    w_out(r, dst, sizeof *dst);
    w_out(r, out, sizeof *out);
    return (int)r->ret;
}
extern "C" int ds_layer_w_acm_stream_close(HACMSTREAM s)
{
    LIVE(acm_stream_close(s));
    if (wmode == W_REC) {
        int rc;
        {
            w_suspend g;
            rc = acm_stream_close(s);
        }
        w_rec(K_ACM_CLOSE, LL(s), 0, 0, 0, rc);
        return rc;
    }
    wrec *r = w_next(K_ACM_CLOSE, LL(s), 0, 0, 0);
    return r ? (int)r->ret : -1;
}
#endif
static int w_acm_size(int kind, HACMSTREAM s, DWORD n)
{
    if (wmode == W_REC) {
        int rc;
        {
            w_suspend g;
            rc = kind == K_ACM_SIZE ? acm_stream_size(s, n) : acm_stream_size_b(s, n);
        }
        w_rec(kind, LL(s), n, 0, 0, rc);
        return rc;
    }
    wrec *r = w_next(kind, LL(s), n, 0, 0);
    return r ? (int)r->ret : -1;
}
#ifndef RUST_DS_LAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ds_layer_w_acm_stream_size(HACMSTREAM s, DWORD n)
{
    LIVE(acm_stream_size(s, n));
    return w_acm_size(K_ACM_SIZE, s, n);
}
extern "C" int ds_layer_w_acm_stream_size_b(HACMSTREAM s, DWORD n)
{
    LIVE(acm_stream_size_b(s, n));
    return w_acm_size(K_ACM_SIZE_B, s, n);
}
extern "C" int ds_layer_w_acm_convert(HACMSTREAM s, void *src, DWORD src_len, void *dst, DWORD dst_len, DWORD *dst_used,
                                      DWORD *src_used)
{
    LIVE(acm_convert(s, src, src_len, dst, dst_len, dst_used, src_used));
    long long a1 = w_hash(src, src_len);   // the bytes, not the pointer (the Rust's malloc block is its own)
    long long a2 = ((long long)src_len << 32) | dst_len;
    const long long a3 = 0;   // the pointers (a Lock area, a malloc block) differ between the sides: not compared
    if (wmode == W_REC) {
        int rc;
        {
            w_suspend g;
            rc = acm_convert(s, src, src_len, dst, dst_len, dst_used, src_used);
        }
        wrec *r = w_rec(K_ACM_CONVERT, LL(s), a1, a2, a3, rc);
        DWORD n = rc == 0 && *dst_used <= dst_len ? *dst_used : 0;
        w_out_rec(r, dst_used, sizeof *dst_used);
        w_out_rec(r, src_used, sizeof *src_used);
        w_out_rec(r, &n, sizeof n);
        w_out_rec(r, dst, n);
        return rc;
    }
    wrec *r = w_next(K_ACM_CONVERT, LL(s), a1, a2, a3);
    if (!r)
        return -1;
    DWORD n = 0;
    w_out(r, dst_used, sizeof *dst_used);
    w_out(r, src_used, sizeof *src_used);
    w_out(r, &n, sizeof n);
    w_out(r, dst, n);
    return (int)r->ret;
}
#endif
// The calls with no out values: made and recorded, or matched.
#define W_SIMPLE_V(kind, call, a0, a1, a2)                                                                                    \
    do {                                                                                                                      \
        LIVE_V(call);                                                                                                         \
        if (wmode == W_REC) {                                                                                                 \
            {                                                                                                                 \
                w_suspend g;                                                                                                  \
                call;                                                                                                         \
            }                                                                                                                 \
            w_rec(kind, LL(a0), LL(a1), LL(a2), 0, 0);                                                                        \
            return;                                                                                                           \
        }                                                                                                                     \
        w_next(kind, LL(a0), LL(a1), LL(a2), 0);                                                                              \
    } while (0)
#define W_SIMPLE_I(kind, call, a0, a1, a2, fail)                                                                              \
    do {                                                                                                                      \
        LIVE(call);                                                                                                           \
        if (wmode == W_REC) {                                                                                                 \
            int rc;                                                                                                           \
            {                                                                                                                 \
                w_suspend g;                                                                                                  \
                rc = call;                                                                                                    \
            }                                                                                                                 \
            w_rec(kind, LL(a0), LL(a1), LL(a2), 0, rc);                                                                       \
            return rc;                                                                                                        \
        }                                                                                                                     \
        wrec *r = w_next(kind, LL(a0), LL(a1), LL(a2), 0);                                                                    \
        return r ? (int)r->ret : (fail);                                                                                      \
    } while (0)
#ifndef RUST_DS_LAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ds_layer_w_acm_close() { W_SIMPLE_V(K_ACM_CLOSE_ALL, acm_close(), 0, 0, 0); }
#endif
// sndstream's calls write its stream slots, which the module reads afterwards (ds_sound_release): the slots after the
// call are an out value, written back in replay, so the Rust reads what the C++ read.
#define W_STREAMS(kind, call, a0, a1, a2, ret_t, ret_expr, fail)                                                              \
    do {                                                                                                                      \
        long long rc = 0;                                                                                                     \
        if (wmode == W_LIVE) {                                                                                                \
            ret_expr call;                                                                                                    \
            return (ret_t)rc;                                                                                                 \
        }                                                                                                                     \
        if (wmode == W_REC) {                                                                                                 \
            {                                                                                                                 \
                w_suspend g;                                                                                                  \
                ret_expr call;                                                                                                \
            }                                                                                                                 \
            wrec *r = w_rec(kind, LL(a0), LL(a1), LL(a2), 0, rc);                                                             \
            w_out_rec(r, snd_streams, sizeof snd_streams);                                                                    \
            return (ret_t)rc;                                                                                                 \
        }                                                                                                                     \
        wrec *r = w_next(kind, LL(a0), LL(a1), LL(a2), 0);                                                                    \
        if (!r)                                                                                                               \
            return (ret_t)(fail);                                                                                             \
        w_out(r, snd_streams, sizeof snd_streams);                                                                            \
        return (ret_t)r->ret;                                                                                                 \
    } while (0)
#define VOIDCALL(c) (c, 0)
#ifndef RUST_DS_LAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ds_layer_w_snd_stream_init() { W_STREAMS(K_SS_INIT, VOIDCALL(snd_stream_init()), 0, 0, 0, void, rc =, 0); }
extern "C" void ds_layer_w_snd_stream_close_all() { W_STREAMS(K_SS_CLOSE_ALL, VOIDCALL(snd_stream_close_all()), 0, 0, 0, void, rc =, 0); }
extern "C" void ds_layer_w_snd_stream_stop(int stream) { W_STREAMS(K_SS_STOP, VOIDCALL(snd_stream_stop(stream)), stream, 0, 0, void, rc =, 0); }
extern "C" int ds_layer_w_snd_stream_start(int buffer, int channel, bool looping)
{
    W_STREAMS(K_SS_START, snd_stream_start(buffer, channel, looping), buffer, channel, looping, int, rc =, -1);
}
extern "C" void ds_layer_w_eax_close() { W_SIMPLE_V(K_EAX_CLOSE, eax_close(), 0, 0, 0); }
extern "C" void ds_layer_w_eax_buffer_init(IUnknown *buffer) { W_SIMPLE_V(K_EAX_BUFFER_INIT, eax_buffer_init(buffer), buffer, 0, 0); }
extern "C" int ds_layer_w_eax_set_environment_by_name(const char *name)
{
    W_SIMPLE_I(K_EAX_ENV, eax_set_environment_by_name(name), w_hash(name, strlen(name)), 0, 0, -1);
}
#endif
// eax_init calls back into the module (ds_disable_eax, ds_get_eax_property_set): its effect on our flags is an out value.
#ifndef RUST_DS_LAYER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ds_layer_w_eax_init()
{
    LIVE(eax_init());
    if (wmode == W_REC) {
        int rc;
        {
            w_suspend g;
            rc = eax_init();
        }
        wrec *r = w_rec(K_EAX_INIT, 0, 0, 0, 0, rc);
        w_out_rec(r, &ds_eax_enabled, sizeof ds_eax_enabled);
        w_out_rec(r, &ds3d_enabled, sizeof ds3d_enabled);
        return rc;
    }
    wrec *r = w_next(K_EAX_INIT, 0, 0, 0, 0);
    if (!r)
        return -1;
    w_out(r, &ds_eax_enabled, sizeof ds_eax_enabled);
    w_out(r, &ds3d_enabled, sizeof ds3d_enabled);
    return (int)r->ret;
}
#endif

// ---- Not recorded: the stream lock and the real-time timer --------------------------------------------------------------
// In replay the lock is not taken: the comparison holds it already (or, in ds_close, the C++ has deleted it by then).
extern "C" void ds_layer_lock()
{
    if (wmode != W_REPLAY)
        EnterCriticalSection(&snd_stream_lock);
}
extern "C" void ds_layer_unlock()
{
    if (wmode != W_REPLAY)
        LeaveCriticalSection(&snd_stream_lock);
}

#ifndef RUST_DS_LAYER_CHECK
// ---- --rust: the public names are the Rust's ----------------------------------------------------------------------------
bool ds_is_3d_buffer(IDirectSoundBuffer *buf) { return rs_ds_layer_ds_is_3d_buffer(buf); }
int ds_duplicate_buffer(IDirectSoundBuffer *src, int channel) { return rs_ds_layer_ds_duplicate_buffer(src, channel); }
int ds_eax_init() { return rs_ds_layer_ds_eax_init(); }
int ds_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool dsinit) { return rs_ds_layer_ds_init(hwnd, rate, bits, channels, use_ds3d, use_eax, dsinit); }
void ds_init_buffers() { rs_ds_layer_ds_init_buffers(); }
void ds_init_channels() { rs_ds_layer_ds_init_channels(); }
void ds_channel_init(int channel) { rs_ds_layer_ds_channel_init(channel); }
void ds_init_volume_table() { rs_ds_layer_ds_init_volume_table(); }
void ds_close() { rs_ds_layer_ds_close(); }
void ds_close_channels() { rs_ds_layer_ds_close_channels(); }
void ds_channel_release(int channel) { rs_ds_layer_ds_channel_release(channel); }
void ds_close_buffers() { rs_ds_layer_ds_close_buffers(); }
void ds_sound_release(int buffer) { rs_ds_layer_ds_sound_release(buffer); }
int ds_load_buffer(const char *name, const char *path, int offset, int group, bool streamed) { return rs_ds_layer_ds_load_buffer(name, path, offset, group, streamed); }
int ds_load_buffer_data(int buffer, bool streamed) { return rs_ds_layer_ds_load_buffer_data(buffer, streamed); }
int ds_create_buffer(int buffer) { return rs_ds_layer_ds_create_buffer(buffer); }
int ds_fill_buffer(HMMIO h, MMCKINFO *ck, IDirectSoundBuffer *buf, unsigned int size) { return rs_ds_layer_ds_fill_buffer(h, ck, buf, size); }
int ds_get_3d_interface(IDirectSoundBuffer *buf, IDirectSound3DBuffer **out) { return rs_ds_layer_ds_get_3d_interface(buf, out); }
int ds_load_buffer_acm(int buffer) { return rs_ds_layer_ds_load_buffer_acm(buffer); }
int ds_wav_open(int buffer) { return rs_ds_layer_ds_wav_open(buffer); }
int ds_find_free_buffer(const char *name) { return rs_ds_layer_ds_find_free_buffer(name); }
int ds_find_buffer(const char *name) { return rs_ds_layer_ds_find_buffer(name); }
void ds_unload_buffer(int buffer) { rs_ds_layer_ds_unload_buffer(buffer); }
int ds_play_3d(int buffer, const vector3 *pos, const vector3 *vel, float min_range, float max_range, float volume, bool looping, int a) { return rs_ds_layer_ds_play_3d(buffer, pos, vel, min_range, max_range, volume, looping, a); }
int ds_volume_to_attenuation(float volume) { return rs_ds_layer_ds_volume_to_attenuation(volume); }
int ds_find_free_channel(int priority) { return rs_ds_layer_ds_find_free_channel(priority); }
int ds_play(int buffer, float volume, float pan, int looping, int a) { return rs_ds_layer_ds_play(buffer, volume, pan, looping, a); }
int ds_play_streamed(int buffer, float volume, float pan, bool looping, float priority) { return rs_ds_layer_ds_play_streamed(buffer, volume, pan, looping, priority); }
int ds_stream_open(int buffer, int channel) { return rs_ds_layer_ds_stream_open(buffer, channel); }
int ds_stream_read_chunk(HMMIO h, MMCKINFO *ck, HACMSTREAM s, IDirectSoundBuffer *buf, unsigned int size) { return rs_ds_layer_ds_stream_read_chunk(h, ck, s, buf, size); }
void ds_stop(int sig) { rs_ds_layer_ds_stop(sig); }
void ds_stop_fade(int sig, int ms) { rs_ds_layer_ds_stop_fade(sig, ms); }
void ds_do_frame() { rs_ds_layer_ds_do_frame(); }
void ds_channel_update_fade(int channel) { rs_ds_layer_ds_channel_update_fade(channel); }
int ds_channel_is_playing(int channel) { return rs_ds_layer_ds_channel_is_playing(channel); }
void ds_pause_all(int all) { rs_ds_layer_ds_pause_all(all); }
void ds_channel_unpause(int channel) { rs_ds_layer_ds_channel_unpause(channel); }
void ds_unpause_all() { rs_ds_layer_ds_unpause_all(); }
void ds_stop_all() { rs_ds_layer_ds_stop_all(); }
void ds_set_volume(int sig, float volume) { rs_ds_layer_ds_set_volume(sig, volume); }
void ds_set_pan(int sig, float pan) { rs_ds_layer_ds_set_pan(sig, pan); }
void ds_set_frequency(int sig, unsigned int freq) { rs_ds_layer_ds_set_frequency(sig, freq); }
bool ds_is_playing(int sig) { return rs_ds_layer_ds_is_playing(sig); }
void ds_get_format(int buffer, int *rate, int *bits, int *channels) { rs_ds_layer_ds_get_format(buffer, rate, bits, channels); }
int ds_get_frequency(int sig, unsigned int *freq) { return rs_ds_layer_ds_get_frequency(sig, freq); }
int ds_get_channel(int sig) { return rs_ds_layer_ds_get_channel(sig); }
int ds_get_num_playing_channels() { return rs_ds_layer_ds_get_num_playing_channels(); }
IDirectSoundBuffer * ds_get_primary_buffer() { return rs_ds_layer_ds_get_primary_buffer(); }
IKsPropertySet * ds_get_eax_property_set() { return rs_ds_layer_ds_get_eax_property_set(); }
const char * ds_error_string(HRESULT hr) { return rs_ds_layer_ds_error_string(hr); }
bool ds_is_ds3d_enabled() { return rs_ds_layer_ds_is_ds3d_enabled(); }
bool ds_is_eax_enabled() { return rs_ds_layer_ds_is_eax_enabled(); }
void ds_disable_eax() { rs_ds_layer_ds_disable_eax(); }
void ds_set_group_volume(int group, float volume) { rs_ds_layer_ds_set_group_volume(group, volume); }
float ds_estimate_duration(int buffer) { return rs_ds_layer_ds_estimate_duration(buffer); }
void ds_set_eax_environment(const char *name) { rs_ds_layer_ds_set_eax_environment(name); }
int ds3d_update_buffer(int channel, float min_range, float max_range, const vector3 *pos, const vector3 *vel) { return rs_ds_layer_ds3d_update_buffer(channel, min_range, max_range, pos, vel); }
int ds3d_update_listener(const vector3 *pos, const vector3 *vel, const matrix *orient) { return rs_ds_layer_ds3d_update_listener(pos, vel, orient); }
void ds3d_close() { rs_ds_layer_ds3d_close(); }
void ds3d_release_listener() { rs_ds_layer_ds3d_release_listener(); }
int ds3d_init(bool eax) { return rs_ds_layer_ds3d_init(eax); }
int ds3d_init_listener() { return rs_ds_layer_ds3d_init_listener(); }

#else
// ---- --rust-check: every function compared, C++ first ------------------------------------------------------------------
static rg_snapshot snap;
static rg_snapshot snap_ro;   // put back for the Rust, not compared: snd_streams (sndstream's; its calls write it)
static bool ck_locked;

// The depth guard and the thread claim (rust_glue.h, round 9): a call from another thread waits for the claim and then
// compares on its own thread (the shims' recorder is per thread); without the claim within RG_WAIT_MS it runs the C++
// alone (M.off_thread). A call while the shims record or replay for another module runs the C++ alone (foreign).
static bool ck_enter(int f)
{
    if (rg_nested(&M, f))
        return false;
    if (ds_shim_mode() != 0) {
        M.cpp[f]++;
        ev_foreign++;
        if (M.held <= 0)
            rg_release(&M);
        return false;
    }
    return true;
}
static void snap_base()
{
    RG_SNAP_VAR(&snap, ds_channels);
    RG_SNAP_VAR(&snap, ds_volume_table);
    RG_SNAP_VAR(&snap, ds_eax_enabled);
    RG_SNAP_VAR(&snap, ds_com_initialized);
    RG_SNAP_VAR(&snap, ds_primary_buffer);
    RG_SNAP_VAR(&snap, ds_direct_sound);
    RG_SNAP_VAR(&snap, ds3d_enabled);
    RG_SNAP_VAR(&snap, ds_eax_property_set);
    RG_SNAP_VAR(&snap, ds_eax_buffer);
    RG_SNAP_VAR(&snap, ds_eax_buffer3d);
    RG_SNAP_VAR(&snap, ds_initialized);
    RG_SNAP_VAR(&snap, ds_next_signature);
    RG_SNAP_VAR(&snap, ds3d_listener);
    RG_SNAP_VAR(&snap, ds3d_initialized);
    RG_SNAP_VAR(&snap_ro, snd_streams);
}
// (not the stream source buffer: none of the four writes it, and the stream timer may, during ds_init and ds_close)
static void snap_all() { RG_SNAP_VAR(&snap, ds_buffers); }
static void snap_buffer(int b)
{
    if (b >= 0 && b < DS_MAX_BUFFERS)
        rg_snap_add(&snap, "ds_buffers[b]", &ds_buffers[b], sizeof ds_buffers[b]);
}
static void snap_pcm(int b)
{
    if (b >= 0 && b < DS_MAX_BUFFERS && ds_buffers[b].pcm_format)
        rg_snap_add(&snap, "*pcm_format", ds_buffers[b].pcm_format, sizeof *ds_buffers[b].pcm_format);
}
static void ck_begin(rg_check *k, int f, bool lock)
{
    rg_begin(k, &M, f);
    ck_locked = lock && ds_initialized;
    if (ck_locked)
        EnterCriticalSection(&snd_stream_lock);
    rg_snap_clear(&snap);
    rg_snap_clear(&snap_ro);
    snap_base();
}
static void ck_cpp_side(int f)
{
    rg_snap_save(&snap);
    rg_snap_save(&snap_ro);
    M.cpp[f]++;
    w_rec_begin();
    ds_shim_rec_begin();
}
static void ck_rust_side(rg_check *k)
{
    ds_shim_rec_end();
    w_rec_end();
    rg_snap_mid(&snap);
    rg_snap_mid(&snap_ro);
    ds_shim_replay_begin();
    w_replay_begin(k);
}
static void ck_end_sides(rg_check *k)
{
    char msg[300];
    msg[0] = 0;
    int n = ds_shim_replay_end(msg, sizeof msg);
    if (n)
        rg_note(k, " device: %d (%s);", n, msg);
    w_replay_end(k);
    rg_snap_compare(&snap, k, false);
    rg_snap_copy_in(&snap, snap.first);         // the game goes on with the C++'s state
    rg_snap_copy_in(&snap_ro, snap_ro.first);
}
static void ck_finish(rg_check *k)
{
    if (ck_locked) {
        ck_locked = false;
        LeaveCriticalSection(&snd_stream_lock);
    }
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

bool ds_is_3d_buffer(IDirectSoundBuffer *buf)
{
    if (!ck_enter(0)) return cpp_ds_is_3d_buffer(buf);
    rg_check k;
    ck_begin(&k, 0, true);
    ck_cpp_side(0);
    bool cr = cpp_ds_is_3d_buffer(buf);
    ck_rust_side(&k);
    bool rr = rs_ds_layer_ds_is_3d_buffer(buf);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_duplicate_buffer(IDirectSoundBuffer *src, int channel)
{
    if (!ck_enter(1)) return cpp_ds_duplicate_buffer(src, channel);
    rg_check k;
    ck_begin(&k, 1, true);
    ck_cpp_side(1);
    int cr = cpp_ds_duplicate_buffer(src, channel);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_duplicate_buffer(src, channel);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_eax_init()
{
    if (!ck_enter(2)) return cpp_ds_eax_init();
    rg_check k;
    ck_begin(&k, 2, true);
    ck_cpp_side(2);
    int cr = cpp_ds_eax_init();
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_eax_init();
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool dsinit)
{
    if (!ck_enter(3)) return cpp_ds_init(hwnd, rate, bits, channels, use_ds3d, use_eax, dsinit);
    rg_check k;
    ck_begin(&k, 3, false);
    snap_all();
    ck_cpp_side(3);
    int cr = cpp_ds_init(hwnd, rate, bits, channels, use_ds3d, use_eax, dsinit);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_init(hwnd, rate, bits, channels, use_ds3d, use_eax, dsinit);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
void ds_init_buffers()
{
    if (!ck_enter(4)) { cpp_ds_init_buffers(); return; }
    rg_check k;
    ck_begin(&k, 4, true);
    snap_all();
    ck_cpp_side(4);
    cpp_ds_init_buffers();
    ck_rust_side(&k);
    rs_ds_layer_ds_init_buffers();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_init_channels()
{
    if (!ck_enter(5)) { cpp_ds_init_channels(); return; }
    rg_check k;
    ck_begin(&k, 5, true);
    ck_cpp_side(5);
    cpp_ds_init_channels();
    ck_rust_side(&k);
    rs_ds_layer_ds_init_channels();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_channel_init(int channel)
{
    if (!ck_enter(6)) { cpp_ds_channel_init(channel); return; }
    rg_check k;
    ck_begin(&k, 6, true);
    ck_cpp_side(6);
    cpp_ds_channel_init(channel);
    ck_rust_side(&k);
    rs_ds_layer_ds_channel_init(channel);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_init_volume_table()
{
    if (!ck_enter(7)) { cpp_ds_init_volume_table(); return; }
    rg_check k;
    ck_begin(&k, 7, true);
    ck_cpp_side(7);
    cpp_ds_init_volume_table();
    ck_rust_side(&k);
    rs_ds_layer_ds_init_volume_table();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_close()
{
    if (!ck_enter(8)) { cpp_ds_close(); return; }
    rg_check k;
    ck_begin(&k, 8, false);
    snap_all();
    ck_cpp_side(8);
    cpp_ds_close();
    ck_rust_side(&k);
    rs_ds_layer_ds_close();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_close_channels()
{
    if (!ck_enter(9)) { cpp_ds_close_channels(); return; }
    rg_check k;
    ck_begin(&k, 9, true);
    ck_cpp_side(9);
    cpp_ds_close_channels();
    ck_rust_side(&k);
    rs_ds_layer_ds_close_channels();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_channel_release(int channel)
{
    if (!ck_enter(10)) { cpp_ds_channel_release(channel); return; }
    rg_check k;
    ck_begin(&k, 10, true);
    ck_cpp_side(10);
    cpp_ds_channel_release(channel);
    ck_rust_side(&k);
    rs_ds_layer_ds_channel_release(channel);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_close_buffers()
{
    if (!ck_enter(11)) { cpp_ds_close_buffers(); return; }
    rg_check k;
    ck_begin(&k, 11, true);
    snap_all();
    ck_cpp_side(11);
    cpp_ds_close_buffers();
    ck_rust_side(&k);
    rs_ds_layer_ds_close_buffers();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_sound_release(int buffer)
{
    if (!ck_enter(12)) { cpp_ds_sound_release(buffer); return; }
    rg_check k;
    ck_begin(&k, 12, true);
    snap_buffer(buffer);
    ck_cpp_side(12);
    cpp_ds_sound_release(buffer);
    ck_rust_side(&k);
    rs_ds_layer_ds_sound_release(buffer);
    ck_end_sides(&k);
    ck_finish(&k);
}
int ds_load_buffer(const char *name, const char *path, int offset, int group, bool streamed)
{
    if (!ck_enter(13)) return cpp_ds_load_buffer(name, path, offset, group, streamed);
    rg_check k;
    ck_begin(&k, 13, true);
    snap_buffer(cpp_ds_find_buffer(name));
    ck_cpp_side(13);
    int cr = cpp_ds_load_buffer(name, path, offset, group, streamed);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_load_buffer(name, path, offset, group, streamed);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_load_buffer_data(int buffer, bool streamed)
{
    if (!ck_enter(14)) return cpp_ds_load_buffer_data(buffer, streamed);
    rg_check k;
    ck_begin(&k, 14, true);
    snap_buffer(buffer);
    ck_cpp_side(14);
    int cr = cpp_ds_load_buffer_data(buffer, streamed);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_load_buffer_data(buffer, streamed);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_create_buffer(int buffer)
{
    if (!ck_enter(15)) return cpp_ds_create_buffer(buffer);
    rg_check k;
    ck_begin(&k, 15, true);
    snap_buffer(buffer);
    ck_cpp_side(15);
    int cr = cpp_ds_create_buffer(buffer);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_create_buffer(buffer);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_fill_buffer(HMMIO h, MMCKINFO *ck, IDirectSoundBuffer *buf, unsigned int size)
{
    if (!ck_enter(16)) return cpp_ds_fill_buffer(h, ck, buf, size);
    rg_check k;
    ck_begin(&k, 16, true);
    if (ck) rg_snap_add(&snap, "*ck", ck, sizeof *ck);
    ck_cpp_side(16);
    int cr = cpp_ds_fill_buffer(h, ck, buf, size);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_fill_buffer(h, ck, buf, size);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_get_3d_interface(IDirectSoundBuffer *buf, IDirectSound3DBuffer **out)
{
    if (!ck_enter(17)) return cpp_ds_get_3d_interface(buf, out);
    rg_check k;
    ck_begin(&k, 17, true);
    if (out) rg_snap_add(&snap, "*out", out, sizeof *out);
    ck_cpp_side(17);
    int cr = cpp_ds_get_3d_interface(buf, out);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_get_3d_interface(buf, out);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_load_buffer_acm(int buffer)
{
    if (!ck_enter(18)) return cpp_ds_load_buffer_acm(buffer);
    rg_check k;
    ck_begin(&k, 18, true);
    snap_buffer(buffer);
    ck_cpp_side(18);
    int cr = cpp_ds_load_buffer_acm(buffer);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_load_buffer_acm(buffer);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_wav_open(int buffer)
{
    if (!ck_enter(19)) return cpp_ds_wav_open(buffer);
    rg_check k;
    ck_begin(&k, 19, true);
    snap_buffer(buffer);
    ck_cpp_side(19);
    int cr = cpp_ds_wav_open(buffer);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_wav_open(buffer);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_find_free_buffer(const char *name)
{
    if (!ck_enter(20)) return cpp_ds_find_free_buffer(name);
    rg_check k;
    ck_begin(&k, 20, true);
    ck_cpp_side(20);
    int cr = cpp_ds_find_free_buffer(name);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_find_free_buffer(name);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_find_buffer(const char *name)
{
    if (!ck_enter(21)) return cpp_ds_find_buffer(name);
    rg_check k;
    ck_begin(&k, 21, true);
    ck_cpp_side(21);
    int cr = cpp_ds_find_buffer(name);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_find_buffer(name);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
void ds_unload_buffer(int buffer)
{
    if (!ck_enter(22)) { cpp_ds_unload_buffer(buffer); return; }
    rg_check k;
    ck_begin(&k, 22, true);
    snap_buffer(buffer);
    ck_cpp_side(22);
    cpp_ds_unload_buffer(buffer);
    ck_rust_side(&k);
    rs_ds_layer_ds_unload_buffer(buffer);
    ck_end_sides(&k);
    ck_finish(&k);
}
int ds_play_3d(int buffer, const vector3 *pos, const vector3 *vel, float min_range, float max_range, float volume, bool looping, int a)
{
    if (!ck_enter(23)) return cpp_ds_play_3d(buffer, pos, vel, min_range, max_range, volume, looping, a);
    rg_check k;
    ck_begin(&k, 23, true);
    ck_cpp_side(23);
    int cr = cpp_ds_play_3d(buffer, pos, vel, min_range, max_range, volume, looping, a);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_play_3d(buffer, pos, vel, min_range, max_range, volume, looping, a);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_volume_to_attenuation(float volume)
{
    if (!ck_enter(24)) return cpp_ds_volume_to_attenuation(volume);
    rg_check k;
    ck_begin(&k, 24, true);
    ck_cpp_side(24);
    int cr = cpp_ds_volume_to_attenuation(volume);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_volume_to_attenuation(volume);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_find_free_channel(int priority)
{
    if (!ck_enter(25)) return cpp_ds_find_free_channel(priority);
    rg_check k;
    ck_begin(&k, 25, true);
    ck_cpp_side(25);
    int cr = cpp_ds_find_free_channel(priority);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_find_free_channel(priority);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_play(int buffer, float volume, float pan, int looping, int a)
{
    if (!ck_enter(26)) return cpp_ds_play(buffer, volume, pan, looping, a);
    rg_check k;
    ck_begin(&k, 26, true);
    ck_cpp_side(26);
    int cr = cpp_ds_play(buffer, volume, pan, looping, a);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_play(buffer, volume, pan, looping, a);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_play_streamed(int buffer, float volume, float pan, bool looping, float priority)
{
    if (!ck_enter(27)) return cpp_ds_play_streamed(buffer, volume, pan, looping, priority);
    rg_check k;
    ck_begin(&k, 27, true);
    snap_buffer(buffer);
    snap_pcm(buffer);
    RG_SNAP_VAR(&snap, ds_stream_src_buffer);
    ck_cpp_side(27);
    int cr = cpp_ds_play_streamed(buffer, volume, pan, looping, priority);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_play_streamed(buffer, volume, pan, looping, priority);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_stream_open(int buffer, int channel)
{
    if (!ck_enter(28)) return cpp_ds_stream_open(buffer, channel);
    rg_check k;
    ck_begin(&k, 28, true);
    snap_buffer(buffer);
    snap_pcm(buffer);
    RG_SNAP_VAR(&snap, ds_stream_src_buffer);
    ck_cpp_side(28);
    int cr = cpp_ds_stream_open(buffer, channel);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_stream_open(buffer, channel);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_stream_read_chunk(HMMIO h, MMCKINFO *ck, HACMSTREAM s, IDirectSoundBuffer *buf, unsigned int size)
{
    if (!ck_enter(29)) return cpp_ds_stream_read_chunk(h, ck, s, buf, size);
    rg_check k;
    ck_begin(&k, 29, true);
    if (ck) rg_snap_add(&snap, "*ck", ck, sizeof *ck);
    RG_SNAP_VAR(&snap, ds_stream_src_buffer);
    ck_cpp_side(29);
    int cr = cpp_ds_stream_read_chunk(h, ck, s, buf, size);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_stream_read_chunk(h, ck, s, buf, size);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
void ds_stop(int sig)
{
    if (!ck_enter(30)) { cpp_ds_stop(sig); return; }
    rg_check k;
    ck_begin(&k, 30, true);
    ck_cpp_side(30);
    cpp_ds_stop(sig);
    ck_rust_side(&k);
    rs_ds_layer_ds_stop(sig);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_stop_fade(int sig, int ms)
{
    if (!ck_enter(31)) { cpp_ds_stop_fade(sig, ms); return; }
    rg_check k;
    ck_begin(&k, 31, true);
    ck_cpp_side(31);
    cpp_ds_stop_fade(sig, ms);
    ck_rust_side(&k);
    rs_ds_layer_ds_stop_fade(sig, ms);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_do_frame()
{
    if (!ck_enter(32)) { cpp_ds_do_frame(); return; }
    rg_check k;
    ck_begin(&k, 32, true);
    ck_cpp_side(32);
    cpp_ds_do_frame();
    ck_rust_side(&k);
    rs_ds_layer_ds_do_frame();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_channel_update_fade(int channel)
{
    if (!ck_enter(33)) { cpp_ds_channel_update_fade(channel); return; }
    rg_check k;
    ck_begin(&k, 33, true);
    ck_cpp_side(33);
    cpp_ds_channel_update_fade(channel);
    ck_rust_side(&k);
    rs_ds_layer_ds_channel_update_fade(channel);
    ck_end_sides(&k);
    ck_finish(&k);
}
int ds_channel_is_playing(int channel)
{
    if (!ck_enter(34)) return cpp_ds_channel_is_playing(channel);
    rg_check k;
    ck_begin(&k, 34, true);
    ck_cpp_side(34);
    int cr = cpp_ds_channel_is_playing(channel);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_channel_is_playing(channel);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
void ds_pause_all(int all)
{
    if (!ck_enter(35)) { cpp_ds_pause_all(all); return; }
    rg_check k;
    ck_begin(&k, 35, true);
    ck_cpp_side(35);
    cpp_ds_pause_all(all);
    ck_rust_side(&k);
    rs_ds_layer_ds_pause_all(all);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_channel_unpause(int channel)
{
    if (!ck_enter(36)) { cpp_ds_channel_unpause(channel); return; }
    rg_check k;
    ck_begin(&k, 36, true);
    ck_cpp_side(36);
    cpp_ds_channel_unpause(channel);
    ck_rust_side(&k);
    rs_ds_layer_ds_channel_unpause(channel);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_unpause_all()
{
    if (!ck_enter(37)) { cpp_ds_unpause_all(); return; }
    rg_check k;
    ck_begin(&k, 37, true);
    ck_cpp_side(37);
    cpp_ds_unpause_all();
    ck_rust_side(&k);
    rs_ds_layer_ds_unpause_all();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_stop_all()
{
    if (!ck_enter(38)) { cpp_ds_stop_all(); return; }
    rg_check k;
    ck_begin(&k, 38, true);
    ck_cpp_side(38);
    cpp_ds_stop_all();
    ck_rust_side(&k);
    rs_ds_layer_ds_stop_all();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_set_volume(int sig, float volume)
{
    if (!ck_enter(39)) { cpp_ds_set_volume(sig, volume); return; }
    rg_check k;
    ck_begin(&k, 39, true);
    ck_cpp_side(39);
    cpp_ds_set_volume(sig, volume);
    ck_rust_side(&k);
    rs_ds_layer_ds_set_volume(sig, volume);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_set_pan(int sig, float pan)
{
    if (!ck_enter(40)) { cpp_ds_set_pan(sig, pan); return; }
    rg_check k;
    ck_begin(&k, 40, true);
    ck_cpp_side(40);
    cpp_ds_set_pan(sig, pan);
    ck_rust_side(&k);
    rs_ds_layer_ds_set_pan(sig, pan);
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_set_frequency(int sig, unsigned int freq)
{
    if (!ck_enter(41)) { cpp_ds_set_frequency(sig, freq); return; }
    rg_check k;
    ck_begin(&k, 41, true);
    ck_cpp_side(41);
    cpp_ds_set_frequency(sig, freq);
    ck_rust_side(&k);
    rs_ds_layer_ds_set_frequency(sig, freq);
    ck_end_sides(&k);
    ck_finish(&k);
}
bool ds_is_playing(int sig)
{
    if (!ck_enter(42)) return cpp_ds_is_playing(sig);
    rg_check k;
    ck_begin(&k, 42, true);
    ck_cpp_side(42);
    bool cr = cpp_ds_is_playing(sig);
    ck_rust_side(&k);
    bool rr = rs_ds_layer_ds_is_playing(sig);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
void ds_get_format(int buffer, int *rate, int *bits, int *channels)
{
    if (!ck_enter(43)) { cpp_ds_get_format(buffer, rate, bits, channels); return; }
    rg_check k;
    ck_begin(&k, 43, true);
    if (rate) rg_snap_add(&snap, "*rate", rate, sizeof *rate);
    if (bits) rg_snap_add(&snap, "*bits", bits, sizeof *bits);
    if (channels) rg_snap_add(&snap, "*channels", channels, sizeof *channels);
    ck_cpp_side(43);
    cpp_ds_get_format(buffer, rate, bits, channels);
    ck_rust_side(&k);
    rs_ds_layer_ds_get_format(buffer, rate, bits, channels);
    ck_end_sides(&k);
    ck_finish(&k);
}
int ds_get_frequency(int sig, unsigned int *freq)
{
    if (!ck_enter(44)) return cpp_ds_get_frequency(sig, freq);
    rg_check k;
    ck_begin(&k, 44, true);
    if (freq) rg_snap_add(&snap, "*freq", freq, sizeof *freq);
    ck_cpp_side(44);
    int cr = cpp_ds_get_frequency(sig, freq);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_get_frequency(sig, freq);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_get_channel(int sig)
{
    if (!ck_enter(45)) return cpp_ds_get_channel(sig);
    rg_check k;
    ck_begin(&k, 45, true);
    ck_cpp_side(45);
    int cr = cpp_ds_get_channel(sig);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_get_channel(sig);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds_get_num_playing_channels()
{
    if (!ck_enter(46)) return cpp_ds_get_num_playing_channels();
    rg_check k;
    ck_begin(&k, 46, true);
    ck_cpp_side(46);
    int cr = cpp_ds_get_num_playing_channels();
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds_get_num_playing_channels();
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
IDirectSoundBuffer * ds_get_primary_buffer()
{
    if (!ck_enter(47)) return cpp_ds_get_primary_buffer();
    rg_check k;
    ck_begin(&k, 47, true);
    ck_cpp_side(47);
    IDirectSoundBuffer * cr = cpp_ds_get_primary_buffer();
    ck_rust_side(&k);
    IDirectSoundBuffer * rr = rs_ds_layer_ds_get_primary_buffer();
    ck_end_sides(&k);
    rg_ck_p(&k, "result", rr, cr);
    ck_finish(&k);
    return cr;
}
IKsPropertySet * ds_get_eax_property_set()
{
    if (!ck_enter(48)) return cpp_ds_get_eax_property_set();
    rg_check k;
    ck_begin(&k, 48, true);
    ck_cpp_side(48);
    IKsPropertySet * cr = cpp_ds_get_eax_property_set();
    ck_rust_side(&k);
    IKsPropertySet * rr = rs_ds_layer_ds_get_eax_property_set();
    ck_end_sides(&k);
    rg_ck_p(&k, "result", rr, cr);
    ck_finish(&k);
    return cr;
}
const char * ds_error_string(HRESULT hr)
{
    if (!ck_enter(49)) return cpp_ds_error_string(hr);
    rg_check k;
    ck_begin(&k, 49, true);
    ck_cpp_side(49);
    const char * cr = cpp_ds_error_string(hr);
    ck_rust_side(&k);
    const char * rr = rs_ds_layer_ds_error_string(hr);
    ck_end_sides(&k);
    if (strcmp(rr, cr)) rg_note(&k, " result rs %s cpp %s;", rr, cr);
    ck_finish(&k);
    return cr;
}
bool ds_is_ds3d_enabled()
{
    if (!ck_enter(50)) return cpp_ds_is_ds3d_enabled();
    rg_check k;
    ck_begin(&k, 50, true);
    ck_cpp_side(50);
    bool cr = cpp_ds_is_ds3d_enabled();
    ck_rust_side(&k);
    bool rr = rs_ds_layer_ds_is_ds3d_enabled();
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
bool ds_is_eax_enabled()
{
    if (!ck_enter(51)) return cpp_ds_is_eax_enabled();
    rg_check k;
    ck_begin(&k, 51, true);
    ck_cpp_side(51);
    bool cr = cpp_ds_is_eax_enabled();
    ck_rust_side(&k);
    bool rr = rs_ds_layer_ds_is_eax_enabled();
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
void ds_disable_eax()
{
    if (!ck_enter(52)) { cpp_ds_disable_eax(); return; }
    rg_check k;
    ck_begin(&k, 52, true);
    ck_cpp_side(52);
    cpp_ds_disable_eax();
    ck_rust_side(&k);
    rs_ds_layer_ds_disable_eax();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds_set_group_volume(int group, float volume)
{
    if (!ck_enter(53)) { cpp_ds_set_group_volume(group, volume); return; }
    rg_check k;
    ck_begin(&k, 53, true);
    ck_cpp_side(53);
    cpp_ds_set_group_volume(group, volume);
    ck_rust_side(&k);
    rs_ds_layer_ds_set_group_volume(group, volume);
    ck_end_sides(&k);
    ck_finish(&k);
}
float ds_estimate_duration(int buffer)
{
    if (!ck_enter(54)) return cpp_ds_estimate_duration(buffer);
    rg_check k;
    ck_begin(&k, 54, true);
    ck_cpp_side(54);
    float cr = cpp_ds_estimate_duration(buffer);
    ck_rust_side(&k);
    float rr = rs_ds_layer_ds_estimate_duration(buffer);
    ck_end_sides(&k);
    rg_ck_f(&k, "result", rr, cr);
    ck_finish(&k);
    return cr;
}
void ds_set_eax_environment(const char *name)
{
    if (!ck_enter(55)) { cpp_ds_set_eax_environment(name); return; }
    rg_check k;
    ck_begin(&k, 55, true);
    ck_cpp_side(55);
    cpp_ds_set_eax_environment(name);
    ck_rust_side(&k);
    rs_ds_layer_ds_set_eax_environment(name);
    ck_end_sides(&k);
    ck_finish(&k);
}
int ds3d_update_buffer(int channel, float min_range, float max_range, const vector3 *pos, const vector3 *vel)
{
    if (!ck_enter(56)) return cpp_ds3d_update_buffer(channel, min_range, max_range, pos, vel);
    rg_check k;
    ck_begin(&k, 56, true);
    ck_cpp_side(56);
    int cr = cpp_ds3d_update_buffer(channel, min_range, max_range, pos, vel);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds3d_update_buffer(channel, min_range, max_range, pos, vel);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds3d_update_listener(const vector3 *pos, const vector3 *vel, const matrix *orient)
{
    if (!ck_enter(57)) return cpp_ds3d_update_listener(pos, vel, orient);
    rg_check k;
    ck_begin(&k, 57, true);
    ck_cpp_side(57);
    int cr = cpp_ds3d_update_listener(pos, vel, orient);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds3d_update_listener(pos, vel, orient);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
void ds3d_close()
{
    if (!ck_enter(58)) { cpp_ds3d_close(); return; }
    rg_check k;
    ck_begin(&k, 58, true);
    ck_cpp_side(58);
    cpp_ds3d_close();
    ck_rust_side(&k);
    rs_ds_layer_ds3d_close();
    ck_end_sides(&k);
    ck_finish(&k);
}
void ds3d_release_listener()
{
    if (!ck_enter(59)) { cpp_ds3d_release_listener(); return; }
    rg_check k;
    ck_begin(&k, 59, true);
    ck_cpp_side(59);
    cpp_ds3d_release_listener();
    ck_rust_side(&k);
    rs_ds_layer_ds3d_release_listener();
    ck_end_sides(&k);
    ck_finish(&k);
}
int ds3d_init(bool eax)
{
    if (!ck_enter(60)) return cpp_ds3d_init(eax);
    rg_check k;
    ck_begin(&k, 60, true);
    ck_cpp_side(60);
    int cr = cpp_ds3d_init(eax);
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds3d_init(eax);
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}
int ds3d_init_listener()
{
    if (!ck_enter(61)) return cpp_ds3d_init_listener();
    rg_check k;
    ck_begin(&k, 61, true);
    ck_cpp_side(61);
    int cr = cpp_ds3d_init_listener();
    ck_rust_side(&k);
    int rr = rs_ds_layer_ds3d_init_listener();
    ck_end_sides(&k);
    rg_ck_i(&k, "result", (long long)rr, (long long)cr);
    ck_finish(&k);
    return cr;
}

#endif // RUST_DS_LAYER_CHECK

#endif // RUST_DS_LAYER
