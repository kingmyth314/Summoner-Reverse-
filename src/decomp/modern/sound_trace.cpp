// sound_trace.cpp - the sound call log (round 6 pilot "sound_log", 2026-12-16; src/rust/notes/sound_log.md).
// Not original source. The 64-bit builds with FIXED_BUILD only (SOUND_TRACE_WRAPPED, modern/sound_trace.h).
//
// This file defines the public names of the sound library's game-facing functions; their bodies are cpp_<name> in
// vsdk/unnamed_snd_0x5204c0.cpp, vsdk/unnamed_sound_emitter_0x546150.cpp and vsdk/unnamed_eax_0x521e40.cpp (renamed
// there by modern/sound_trace.h). Each wrapper calls its body; with [Debug] SoundTrace=1 it first writes one line:
//     <frame> <dots><name> <arguments> [= <result>]
// in agent\soundtrace.txt (or [Debug] SoundTraceFile, relative to the game folder). <frame> is exp_repro_frame (frames
// since the last save load, the frame numbers of the StateTrace of modern/repro.cpp); an "E <epoch>" line opens each
// epoch. <dots>: one '.' per enclosing logged call (an emitter's snd_play inside sound_emitter_update_position is
// ".snd_play"); a call made inside its own unit (snd_play_3d's snd_play) goes straight to the body and is not logged.
// A result follows " = " on the call's line, or, when deeper lines came between, on a line "<frame> <dots>= <result>".
// A name starting with '?' is a question to the sound system whose answer depends on the device and on real time
// (snd_is_playing, snd_get_frequency, snd_get_num_playing_channels, snd_is_eax_enabled).
// Arguments: h<handle>:<file name> for a sound record (sounds.tbl slot and its file), s<sig> for a playing instance,
// floats with %.9g (exact), vectors x,y,z, strings with white space as '_'. A play's result is s<sig> and, for a sig
// >= 0, ch<DirectSound channel>.
// Only the game thread's calls are written (the stream timer thread calls none of these, Inferred from the sources);
// calls from another thread are counted on an "X <frame> other-thread <n>" line. Nothing is written before the first
// epoch (frame numbers there depend on load times) unless SoundTraceBeforeEpoch=1, nor after frame SoundTraceLast (0:
// no limit; by default [Debug] StateTraceLast). eax_load_props / eax_save_props log the file name without its folder.
// With the key off this file opens no file and each wrapper only tests a flag.
// tools/sound-trace-diff.mjs compares two logs.
#include "modern/sound_trace.h"

#ifdef SOUND_TRACE_WRAPPED

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "modern/modern.h"
#include "experimental/experimental.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/snd/snd.h"
#include "vsdk/snd/ds.h"
#include "modern/ds_shims.h"

// ---- the bodies (renamed in their units by modern/sound_trace.h) -------------------------------------------------
int  cpp_snd_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool no_sound, bool dsinit);
int  cpp_snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start);
int  cpp_snd_load(int handle, bool streamed);
void cpp_snd_unload(int handle);
void cpp_snd_free(int handle);
void cpp_snd_level_page_in();
void cpp_snd_level_release();
int  cpp_snd_play(int handle, float volume, float pan, int a, int unused);
int  cpp_snd_play_looping(int handle, float volume, float pan, int a, int unused);
int  cpp_snd_play_streamed(int handle, float volume, float pan);
int  cpp_snd_play_streamed_looping(int handle, float volume, float pan);
int  cpp_snd_play_3d(int handle, const vector3 *pos, bool looping, int a, int unused);
void cpp_snd_stop(int sig);
void cpp_snd_stop_all();
void cpp_snd_stop_fade(int sig, int ms);
bool cpp_snd_is_playing(int sig);
void cpp_snd_set_volume(int sig, float volume);
void cpp_snd_set_volume_in_group(int handle, int sig, float volume);
void cpp_snd_set_pan(int sig, float pan);
void cpp_snd_set_frequency(int sig, int freq);
int  cpp_snd_get_frequency(int sig, unsigned int *freq);
void cpp_snd_set_group(int handle, int group);
void cpp_snd_set_group_volume(int group, float volume);
int  cpp_snd_get_num_playing_channels();
void cpp_snd_change_listener(vector3 *pos, vector3 *vel, matrix *orient);
void cpp_snd_do_frame();
void cpp_snd_pause_all(int a, int b);
void cpp_snd_unpause_all();
float cpp_snd_calc_volume_3d(int handle, const vector3 *pos, float scale);
float cpp_sound_emitter_calc_volume(int handle, const vector3 *a, const vector3 *b, float scale);
float cpp_snd_calc_pan(const vector3 *pos);
float cpp_sound_emitter_calc_pan(const vector3 *a, const vector3 *b);
int  cpp_sound_emitter_calc_doppler(int freq, const vector3 *pos, const vector3 *vel);
int  cpp_sound_emitter_calc_doppler_segment(int freq, const vector3 *a, const vector3 *b, const vector3 *vel);
bool cpp_snd_is_eax_enabled();
void cpp_snd_restore_reverb();
void cpp_snd_mute_reverb();
void cpp_snd_set_eax_environment(const char *name);
int  cpp_sound_create_emitter(int sound, int update_ms, int delay_ms);
int  cpp_sound_emitter_create_segment(int sound, const vector3 *a, const vector3 *b, int update_ms, int delay_ms);
int  cpp_sound_emitter_delete(int emitter, int fade);
void cpp_sound_emitter_update_position(int emitter, const vector3 *pos, const vector3 *vel, float scale);
void cpp_sound_emitter_set_pos_vel(int emitter, const vector3 *a, const vector3 *b, const vector3 *vel, float scale);
void cpp_sound_emitter_pause(int emitter);
void cpp_sound_emitter_unpause(int emitter);
void cpp_sound_emitter_set_frequency(int emitter, int freq);
void cpp_eax_mute_reverb();
void cpp_eax_restore_reverb();
int  cpp_eax_save_props(const char *filename);
int  cpp_eax_load_props(const char *filename);
void cpp_eax_set_listener_props(EAXLISTENERPROPERTIES *props);
// The two emitter functions without a declaration in snd.h.
int  sound_emitter_create_segment(int sound, const vector3 *a, const vector3 *b, int update_ms, int delay_ms);
void sound_emitter_set_pos_vel(int emitter, const vector3 *a, const vector3 *b, const vector3 *vel, float scale);
void sound_emitter_set_frequency(int emitter, int freq);

// ---- the Rust writer (round 14, stage 1; src/rust/notes/traces_b.md) -----------------------------------------------
// Under RUST_TRACES_B every sl_call also hands its name, arguments and result to the Rust writer
// (src/rust/pathfinding/src/traces_b/sound.rs) when [Debug] RustTraces is 1 (the Rust writer alone: this one opens no
// file) or 2 (both, the Rust into <file>.rs.txt). The Rust decides by itself whether it writes the call.
#ifdef RUST_TRACES_B
extern "C" {
int  rs_tb_snd_begin(const char *name);
void rs_tb_snd_end();
void rs_tb_snd_arg(int kind, long long i, float f, const void *p, size_t n);
void rs_tb_snd_result(int kind, long long i, float f, const void *p);
int  tb_rust_traces();
}
enum { TB_A_I, TB_A_B, TB_A_F, TB_A_SIG, TB_A_EM, TB_A_H, TB_A_V3, TB_A_STR, TB_A_FILE, TB_A_BYTES };
enum { TB_R_START, TB_R_I, TB_R_B, TB_R_F, TB_R_SIG, TB_R_EM, TB_R_FREQ, TB_R_H };
#define TB_ARG(k, i, f, p, n) do { if (ract) rs_tb_snd_arg(k, (long long)(i), f, p, n); } while (0)
#define TB_RES(k, i, f, p) do { if (ract) rs_tb_snd_result(k, (long long)(i), f, p); } while (0)
#else
#define TB_ARG(k, i, f, p, n) do { } while (0)
#define TB_RES(k, i, f, p) do { } while (0)
#endif

// ---- the log ------------------------------------------------------------------------------------------------------
static int sl_on = -1;          // -1: the keys not read yet (read on the game thread's first frame end)
static FILE *sl_file;
static DWORD sl_thread;
static int sl_last, sl_before_epoch;
static int sl_epoch_seen = -1;
static int sl_depth;            // logged calls open on the game thread
static bool sl_open;            // the last line has no newline yet (its call may still add a result)
static int sl_other;            // calls from other threads since the last frame end

static bool sl_active()
{
    if (sl_on != 1)
        return false;
    if (GetCurrentThreadId() != sl_thread) {
        InterlockedIncrement((LONG *)&sl_other);
        return false;
    }
    if (exp_repro_epochs == 0 && !sl_before_epoch)
        return false;
    if (sl_last > 0 && exp_repro_frame > sl_last)
        return false;
    return true;
}

static void sl_close_line()
{
    if (sl_open) {
        fputc('\n', sl_file);
        sl_open = false;
    }
}

static void sl_begin(int depth)
{
    sl_close_line();
    if (exp_repro_epochs != sl_epoch_seen) {
        sl_epoch_seen = exp_repro_epochs;
        fprintf(sl_file, "E %d\n", exp_repro_epochs);
    }
    fprintf(sl_file, "%d ", exp_repro_frame);
    for (int k = 0; k < depth; k++)
        fputc('.', sl_file);
}

static void sl_word(const char *t, size_t max)
{
    size_t k = 0;
    if (t)
        for (; t[k] && k < max; k++) {
            unsigned char c = (unsigned char)t[k];
            fputc((c <= ' ' || c >= 0x7f) ? '_' : (char)c, sl_file);
        }
    if (k == 0)
        fputc('~', sl_file);
}

// One logged call: the constructor writes the start of the line, the argument writers append, ret() / the destructor
// end it.
struct sl_call {
#ifdef RUST_TRACES_B_RETIRED
    static const bool act = false;   // --retire traces_b: the C++ writer's lines are compiled out (only the Rust's are written)
#else
    bool act;
#endif
    int depth;
#ifdef RUST_TRACES_B
    bool ract;          // the Rust writer logs this call
#else
    static const bool ract = false;
#endif
    sl_call(const char *name)
    {
#ifdef RUST_TRACES_B
        ract = tb_rust_traces() != 0 && rs_tb_snd_begin(name);
#endif
#ifndef RUST_TRACES_B_RETIRED
        act = sl_active();
        if (!act)
            return;
        depth = sl_depth++;
        sl_begin(depth);
        fputs(name, sl_file);
        sl_open = true;
#endif
    }
    ~sl_call()
    {
#ifdef RUST_TRACES_B
        if (ract)
            rs_tb_snd_end();
#endif
        if (!act)
            return;
        sl_close_line();
        sl_depth--;
    }
    void sep() { fputc(' ', sl_file); }
    void i(int v) { TB_ARG(TB_A_I, v, 0, 0, 0); if (act) { sep(); fprintf(sl_file, "%d", v); } }
    void b(bool v) { TB_ARG(TB_A_B, v, 0, 0, 0); if (act) { sep(); fputc(v ? '1' : '0', sl_file); } }
    void f(float v) { TB_ARG(TB_A_F, 0, v, 0, 0); if (act) { sep(); fprintf(sl_file, "%.9g", (double)v); } }
    void sig(int v) { TB_ARG(TB_A_SIG, v, 0, 0, 0); if (act) { sep(); fprintf(sl_file, "s%d", v); } }
    void em(int v) { TB_ARG(TB_A_EM, v, 0, 0, 0); if (act) { sep(); fprintf(sl_file, "e%d", v); } }
    void h(int v) { TB_ARG(TB_A_H, v, 0, 0, 0); h_cpp(v); }
    void h_cpp(int v)
    {
        if (!act)
            return;
        sep();
        fprintf(sl_file, "h%d", v);
        if (v >= 0 && v < SND_MAX_SOUNDS && sounds[v].name[0]) {
            fputc(':', sl_file);
            sl_word(sounds[v].name, sizeof sounds[v].name);
        }
    }
    void v3(const vector3 *p)
    {
        TB_ARG(TB_A_V3, 0, 0, p, 0);
        if (!act)
            return;
        sep();
        if (p)
            fprintf(sl_file, "%.9g,%.9g,%.9g", (double)p->x, (double)p->y, (double)p->z);
        else
            fputs("null", sl_file);
    }
    void str(const char *t) { TB_ARG(TB_A_STR, 0, 0, t, 0); str_cpp(t); }
    void str_cpp(const char *t)
    {
        if (act) {
            sep();
            sl_word(t, 256);
        }
    }
    void file(const char *t)                // a path's last part: the folder differs between test folders
    {
        TB_ARG(TB_A_FILE, 0, 0, t, 0);
        const char *p = t ? strrchr(t, '\\') : NULL;
        str_cpp(p ? p + 1 : t);
    }
    void bytes(const void *p, size_t n)     // an FNV-1a hash of a structure
    {
        TB_ARG(TB_A_BYTES, 0, 0, p, n);
        if (!act)
            return;
        unsigned long long x = 1469598103934665603ull;
        const unsigned char *c = (const unsigned char *)p;
        for (size_t k = 0; p && k < n; k++)
            x = (x ^ c[k]) * 1099511628211ull;
        sep();
        fprintf(sl_file, p ? "#%016llx" : "null", x);
    }
    void result_start()
    {
        if (sl_open)
            fputs(" =", sl_file);
        else {
            sl_begin(depth);
            fputc('=', sl_file);
            sl_open = true;
        }
    }
    int ri(int r) { TB_RES(TB_R_I, r, 0, 0); if (act) { result_start(); fprintf(sl_file, " %d", r); } return r; }
    bool rb(bool r) { TB_RES(TB_R_B, r, 0, 0); if (act) { result_start(); fprintf(sl_file, " %d", r ? 1 : 0); } return r; }
    float rf(float r) { TB_RES(TB_R_F, 0, r, 0); if (act) { result_start(); fprintf(sl_file, " %.9g", (double)r); } return r; }
    int rsig(int r)
    {
        TB_RES(TB_R_SIG, r, 0, 0);
        if (act) {
            result_start();
            fprintf(sl_file, " s%d", r);
            if (r >= 0)
                fprintf(sl_file, " ch%d", ds_get_channel(r));
        }
        return r;
    }
    int rem(int r) { TB_RES(TB_R_EM, r, 0, 0); if (act) { result_start(); fprintf(sl_file, " e%d", r); } return r; }
};

static void sl_init()
{
    sl_on = 0;
    if (!modern_host() || modern_ini_int("Debug", "SoundTrace", 0) == 0)
        return;
#ifdef RUST_TRACES_B
    if (tb_rust_traces() == 1)
        return;     // the Rust writer alone
#endif
    // SoundTraceLast: by default StateTraceLast (tools/repro-run.mjs sets it to the scenario's last frame; the game runs
    // on until it is stopped).
    sl_last = modern_ini_int("Debug", "SoundTraceLast", modern_ini_int("Debug", "StateTraceLast", 0));
    sl_before_epoch = modern_ini_int("Debug", "SoundTraceBeforeEpoch", 0);
    char name[MAX_PATH], path[MAX_PATH], dir[MAX_PATH];
    modern_ini_str("Debug", "SoundTraceFile", "agent\\soundtrace.txt", name, sizeof name);
    _snprintf(path, MAX_PATH, "%s\\%s", modern_dir(), name);
    path[MAX_PATH - 1] = 0;
    _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
    dir[MAX_PATH - 1] = 0;
    CreateDirectoryA(dir, NULL);
    sl_file = fopen(path, "w");
    if (!sl_file) {
        modern_log("sound trace: cannot write %s", path);
        return;
    }
    setvbuf(sl_file, NULL, _IOFBF, 1 << 18);
    fprintf(sl_file, "# soundtrace 1\n");
    modern_log("sound trace: %s", path);
    sl_thread = GetCurrentThreadId();
    sl_on = 1;
}

#ifndef RUST_TRACES_B_RETIRED
// Once per frame from exp_frame_end (experimental/exp_hooks.cpp), on the game thread. Under RUST_TRACES_B this is
// cpp_modern_sound_trace_frame and modern/rust_traces_b.cpp's modern_sound_trace_frame calls it, then the Rust writer's.
#ifdef RUST_TRACES_B
#define modern_sound_trace_frame cpp_modern_sound_trace_frame
#endif
void modern_sound_trace_frame()
{
    ds_trace_frame();   // round 9: the device log's flush (modern/ds_shims.cpp, [Debug] DsTrace)
    if (sl_on < 0)
        sl_init();
    if (sl_on != 1)
        return;
    LONG other = InterlockedExchange((LONG *)&sl_other, 0);
    if (other && (exp_repro_epochs > 0 || sl_before_epoch)) {
        sl_close_line();
        fprintf(sl_file, "X %d other-thread %ld\n", exp_repro_frame, other);
    }
    sl_close_line();
    fflush(sl_file);    // every frame: the run may end by the process being stopped
}
#endif // RUST_TRACES_B_RETIRED

// ---- the wrappers: the snd_* layer ---------------------------------------------------------------------------------
int snd_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool no_sound, bool dsinit)
{
    sl_call c("snd_init");
    c.i(rate); c.i(bits); c.i(channels); c.b(use_ds3d); c.b(use_eax); c.b(no_sound); c.b(dsinit);
    return c.ri(cpp_snd_init(hwnd, rate, bits, channels, use_ds3d, use_eax, no_sound, dsinit));
}
int snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start)
{
    sl_call c("snd_get_handle");
    c.str(name); c.f(min_range); c.f(volume); c.f(rolloff); c.i(group); c.b(from_start);
    int r = cpp_snd_get_handle(name, min_range, volume, rolloff, group, from_start);
    { bool ract = c.ract; TB_RES(TB_R_H, r, 0, 0); }
    if (c.act) {
        c.result_start();
        c.h_cpp(r);
    }
    return r;
}
int snd_load(int handle, bool streamed)
{
    sl_call c("snd_load");
    c.h(handle); c.b(streamed);
    return c.ri(cpp_snd_load(handle, streamed));
}
void snd_unload(int handle) { sl_call c("snd_unload"); c.h(handle); cpp_snd_unload(handle); }
void snd_free(int handle) { sl_call c("snd_free"); c.h(handle); cpp_snd_free(handle); }
void snd_level_page_in() { sl_call c("snd_level_page_in"); cpp_snd_level_page_in(); }
void snd_level_release() { sl_call c("snd_level_release"); cpp_snd_level_release(); }
int snd_play(int handle, float volume, float pan, int a, int unused)
{
    sl_call c("snd_play");
    c.h(handle); c.f(volume); c.f(pan); c.i(a); c.i(unused);
    return c.rsig(cpp_snd_play(handle, volume, pan, a, unused));
}
int snd_play_looping(int handle, float volume, float pan, int a, int unused)
{
    sl_call c("snd_play_looping");
    c.h(handle); c.f(volume); c.f(pan); c.i(a); c.i(unused);
    return c.rsig(cpp_snd_play_looping(handle, volume, pan, a, unused));
}
int snd_play_streamed(int handle, float volume, float pan)
{
    sl_call c("snd_play_streamed");
    c.h(handle); c.f(volume); c.f(pan);
    return c.rsig(cpp_snd_play_streamed(handle, volume, pan));
}
int snd_play_streamed_looping(int handle, float volume, float pan)
{
    sl_call c("snd_play_streamed_looping");
    c.h(handle); c.f(volume); c.f(pan);
    return c.rsig(cpp_snd_play_streamed_looping(handle, volume, pan));
}
int snd_play_3d(int handle, const vector3 *pos, bool looping, int a, int unused)
{
    sl_call c("snd_play_3d");
    c.h(handle); c.v3(pos); c.b(looping); c.i(a); c.i(unused);
    return c.rsig(cpp_snd_play_3d(handle, pos, looping, a, unused));
}
void snd_stop(int sig) { sl_call c("snd_stop"); c.sig(sig); cpp_snd_stop(sig); }
void snd_stop_all() { sl_call c("snd_stop_all"); cpp_snd_stop_all(); }
void snd_stop_fade(int sig, int ms) { sl_call c("snd_stop_fade"); c.sig(sig); c.i(ms); cpp_snd_stop_fade(sig, ms); }
bool snd_is_playing(int sig)
{
    sl_call c("?snd_is_playing");
    c.sig(sig);
    return c.rb(cpp_snd_is_playing(sig));
}
void snd_set_volume(int sig, float volume) { sl_call c("snd_set_volume"); c.sig(sig); c.f(volume); cpp_snd_set_volume(sig, volume); }
void snd_set_volume_in_group(int handle, int sig, float volume)
{
    sl_call c("snd_set_volume_in_group");
    c.h(handle); c.sig(sig); c.f(volume);
    cpp_snd_set_volume_in_group(handle, sig, volume);
}
void snd_set_pan(int sig, float pan) { sl_call c("snd_set_pan"); c.sig(sig); c.f(pan); cpp_snd_set_pan(sig, pan); }
void snd_set_frequency(int sig, int freq) { sl_call c("snd_set_frequency"); c.sig(sig); c.i(freq); cpp_snd_set_frequency(sig, freq); }
int snd_get_frequency(int sig, unsigned int *freq)
{
    sl_call c("?snd_get_frequency");
    c.sig(sig);
    int r = cpp_snd_get_frequency(sig, freq);
    { bool ract = c.ract; TB_RES(TB_R_FREQ, r, 0, freq); }
    if (c.act) {
        c.result_start();
        // The frequency only when the call wrote it: on failure (-1) it is the caller's unwritten local (living_entity.cpp's
        // play_footstep reads it anyway: src/rust/notes/sound_log.md).
        if (r == 0 && freq)
            fprintf(sl_file, " %d %u", r, *freq);
        else
            fprintf(sl_file, " %d -", r);
    }
    return r;
}
void snd_set_group(int handle, int group) { sl_call c("snd_set_group"); c.h(handle); c.i(group); cpp_snd_set_group(handle, group); }
void snd_set_group_volume(int group, float volume)
{
    sl_call c("snd_set_group_volume");
    c.i(group); c.f(volume);
    cpp_snd_set_group_volume(group, volume);
}
int snd_get_num_playing_channels()
{
    sl_call c("?snd_get_num_playing_channels");
    return c.ri(cpp_snd_get_num_playing_channels());
}
void snd_change_listener(vector3 *pos, vector3 *vel, matrix *orient)
{
    sl_call c("snd_change_listener");
    c.v3(pos); c.v3(vel);
    if (orient) {
        c.v3(&orient->rvec); c.v3(&orient->uvec); c.v3(&orient->fvec);
    } else
        c.v3(NULL);
    cpp_snd_change_listener(pos, vel, orient);
}
void snd_do_frame() { sl_call c("snd_do_frame"); cpp_snd_do_frame(); }
void snd_pause_all(int a, int b) { sl_call c("snd_pause_all"); c.i(a); c.i(b); cpp_snd_pause_all(a, b); }
void snd_unpause_all() { sl_call c("snd_unpause_all"); cpp_snd_unpause_all(); }
float snd_calc_volume_3d(int handle, const vector3 *pos, float scale)
{
    sl_call c("snd_calc_volume_3d");
    c.h(handle); c.v3(pos); c.f(scale);
    return c.rf(cpp_snd_calc_volume_3d(handle, pos, scale));
}
float sound_emitter_calc_volume(int handle, const vector3 *a, const vector3 *b, float scale)
{
    sl_call c("sound_emitter_calc_volume");
    c.h(handle); c.v3(a); c.v3(b); c.f(scale);
    return c.rf(cpp_sound_emitter_calc_volume(handle, a, b, scale));
}
float snd_calc_pan(const vector3 *pos)
{
    sl_call c("snd_calc_pan");
    c.v3(pos);
    return c.rf(cpp_snd_calc_pan(pos));
}
float sound_emitter_calc_pan(const vector3 *a, const vector3 *b)
{
    sl_call c("sound_emitter_calc_pan");
    c.v3(a); c.v3(b);
    return c.rf(cpp_sound_emitter_calc_pan(a, b));
}
int sound_emitter_calc_doppler(int freq, const vector3 *pos, const vector3 *vel)
{
    sl_call c("sound_emitter_calc_doppler");
    c.i(freq); c.v3(pos); c.v3(vel);
    return c.ri(cpp_sound_emitter_calc_doppler(freq, pos, vel));
}
int sound_emitter_calc_doppler_segment(int freq, const vector3 *a, const vector3 *b, const vector3 *vel)
{
    sl_call c("sound_emitter_calc_doppler_segment");
    c.i(freq); c.v3(a); c.v3(b); c.v3(vel);
    return c.ri(cpp_sound_emitter_calc_doppler_segment(freq, a, b, vel));
}
bool snd_is_eax_enabled()
{
    sl_call c("?snd_is_eax_enabled");
    return c.rb(cpp_snd_is_eax_enabled());
}
void snd_restore_reverb() { sl_call c("snd_restore_reverb"); cpp_snd_restore_reverb(); }
void snd_mute_reverb() { sl_call c("snd_mute_reverb"); cpp_snd_mute_reverb(); }
void snd_set_eax_environment(const char *name) { sl_call c("snd_set_eax_environment"); c.str(name); cpp_snd_set_eax_environment(name); }

// ---- the emitters --------------------------------------------------------------------------------------------------
int sound_create_emitter(int sound, int update_ms, int delay_ms)
{
    sl_call c("sound_create_emitter");
    c.h(sound); c.i(update_ms); c.i(delay_ms);
    return c.rem(cpp_sound_create_emitter(sound, update_ms, delay_ms));
}
int sound_emitter_create_segment(int sound, const vector3 *a, const vector3 *b, int update_ms, int delay_ms)
{
    sl_call c("sound_emitter_create_segment");
    c.h(sound); c.v3(a); c.v3(b); c.i(update_ms); c.i(delay_ms);
    return c.rem(cpp_sound_emitter_create_segment(sound, a, b, update_ms, delay_ms));
}
int sound_emitter_delete(int emitter, int fade)
{
    sl_call c("sound_emitter_delete");
    c.em(emitter); c.i(fade);
    return c.ri(cpp_sound_emitter_delete(emitter, fade));
}
void sound_emitter_update_position(int emitter, const vector3 *pos, const vector3 *vel, float scale)
{
    sl_call c("sound_emitter_update_position");
    c.em(emitter); c.v3(pos); c.v3(vel); c.f(scale);
    cpp_sound_emitter_update_position(emitter, pos, vel, scale);
}
void sound_emitter_set_pos_vel(int emitter, const vector3 *a, const vector3 *b, const vector3 *vel, float scale)
{
    sl_call c("sound_emitter_set_pos_vel");
    c.em(emitter); c.v3(a); c.v3(b); c.v3(vel); c.f(scale);
    cpp_sound_emitter_set_pos_vel(emitter, a, b, vel, scale);
}
void sound_emitter_pause(int emitter) { sl_call c("sound_emitter_pause"); c.em(emitter); cpp_sound_emitter_pause(emitter); }
void sound_emitter_unpause(int emitter) { sl_call c("sound_emitter_unpause"); c.em(emitter); cpp_sound_emitter_unpause(emitter); }
void sound_emitter_set_frequency(int emitter, int freq)
{
    sl_call c("sound_emitter_set_frequency");
    c.em(emitter); c.i(freq);
    cpp_sound_emitter_set_frequency(emitter, freq);
}

// ---- EAX (the reverb; the level reverb of the fixed build, experimental/levelreverb.cpp, calls eax_load_props and
// eax_set_listener_props) ------------------------------------------------------------------------------------------
void eax_mute_reverb() { sl_call c("eax_mute_reverb"); cpp_eax_mute_reverb(); }
void eax_restore_reverb() { sl_call c("eax_restore_reverb"); cpp_eax_restore_reverb(); }
int eax_save_props(const char *filename)
{
    sl_call c("eax_save_props");
    c.file(filename);
    return c.ri(cpp_eax_save_props(filename));
}
int eax_load_props(const char *filename)
{
    sl_call c("eax_load_props");
    c.file(filename);
    return c.ri(cpp_eax_load_props(filename));
}
void eax_set_listener_props(EAXLISTENERPROPERTIES *props)
{
    sl_call c("eax_set_listener_props");
    c.bytes(props, sizeof(EAXLISTENERPROPERTIES));
    cpp_eax_set_listener_props(props);
}

#endif // SOUND_TRACE_WRAPPED
