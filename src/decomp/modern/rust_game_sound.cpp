// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module game_sound (game/gamesound.cpp,
// vsdk/unnamed_sound_emitter_0x546150.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_GAME_SOUND. Not original code. Notes: src/rust/notes/game_sound.md.
//
// - The public names of the 29 ported functions, over the Rust (--rust) or over both (--rust-check). For the five
//   emitter functions modern/sound_trace.cpp wraps (create, delete, update position, pause, unpause), the trace's
//   wrapper keeps the public name and calls cpp_<name>, which this file defines; the units' bodies are gs_cpp_<name>.
// - The out-calls game_sound_w_* (every snd_* / sound_emitter_calc_* / ds_get_channel / ds3d_update_buffer call of the
//   two units): the Rust always calls them; in --rust they make the call (through the public names, so SoundTrace logs
//   them as before).
// - The plain helpers game_sound_c_* (timers, rand, frand, species_is_hero, _stricmp, the two texts, level geometry).
// - --rust-check: every ported function is compared, C++ first (a sound must never play twice):
//     1. the snapshot of the module's state the function can write (the emitters, the list head and counters; or the
//        music globals; or the surface table; string_buffer; the caller's sound_ref; the rand state) is saved;
//     2. the C++ runs. Its out-calls (the units' calls are #defined to game_sound_w_* under RUST_GAME_SOUND_CHECK) are
//        made and recorded: kind, arguments (vectors by value, strings by hash), result, out-bytes (snd_get_sound_info's
//        record, snd_get_format's ints), and the change a call made to string_buffer (snd_get_handle's "too long" text);
//     3. its end state is kept, the saved state written back, and the Rust runs in replay: each out-call takes the
//        C++'s next record (same kind and arguments, or a difference is noted), returns its result, writes its
//        out-bytes and its string_buffer change, and makes nothing;
//     4. results, the snapshot and the record lists are compared, and the C++'s end state is written back.
//   The helpers run for real on both sides (they change only the snapshot's state: the timers live in the emitter
//   records; rand is in the snapshot). A call on another thread than the game's runs the C++ alone and is counted.
#if defined(RUST_GAME_SOUND) && !defined(RUST_GAME_SOUND_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/snd/snd.h"
#include "vsdk/snd/ds.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/characterinfo/characterinfo.h"
#include "summoner/summoner.h"
#include "modern/sound_trace.h"          // SOUND_TRACE_WRAPPED only (no unit macro: no rename here)
#include "experimental/experimental.h"
#include "engine/rust/game_sound_rust.h"
#include "engine/rust/rust_glue.h"
#if __has_include("modern/ds_shims.h")
#include "modern/ds_shims.h"            // ds_shim_mode (helper_sound's recorder, round 9)
#define GS_HAVE_DS_SHIMS 1
#endif

int species_is_hero(int species);       // game/characterinfo.cpp

static const char *const fn_names[GS_F_COUNT] = {
    "sound_ref_load", "game_play_sound", "sound_play_2d", "sound_play_3d_at", "surface_play_sound",
    "lobj_face_get_surface", "music_play", "music_is_playing", "music_get_current", "music_stop",
    "music_set_volume", "surface_sound_table_reset", "music_find_by_name", "feedback_play",
    "sound_emitter_reset", "sound_emitter_find_free", "sound_emitter_find_quietest", "sound_emitter_stop",
    "sound_emitter_play", "sound_emitter_stub_false", "sound_emitter_update_volume", "sound_emitter_update_pan",
    "sound_emitter_update_frequency", "sound_emitters_init", "sound_create_emitter", "sound_emitter_delete",
    "sound_emitter_update_position", "sound_emitter_pause", "sound_emitter_unpause",
};
RG_COUNTERS(GS_F_COUNT);
RG_MODULE(M, "game_sound", GS_F_COUNT, fn_names, rs_game_sound_counters, NULL);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_GAME_SOUND_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static unsigned long long off_thread_calls;   // check build: calls on another thread (the C++ alone)
static unsigned long long replay_misses;      // check build: out-calls of the Rust that did not match the C++'s record
static DWORD gs_main_thread;                  // the game's thread (the first caller; the frame hook confirms it)

static unsigned long long in_other_record;     // check build: calls inside another sound module's record or replay
static void report_extra(char *buf, size_t n)
{
    _snprintf(buf, n, "; off-thread calls %llu; replay mismatches %llu; inside another module's record %llu", off_thread_calls,
              replay_misses, in_other_record);
    buf[n - 1] = 0;
}
static void report_at_exit()
{
    char extra[128];
    report_extra(extra, sizeof extra);
    rg_report(&M, &fmt, check, "at exit", extra);
}
// The planted fault (the game agent's acceptance run; src/rust/notes/game_sound.md): [Debug] RustGameSoundFault=1
// (read at the first frame; or build with --define GS_PLANT_FAULT). The Rust's emitter volume updates
// (sound_emitter_update_volume's snd_set_volume) then reach the library 255/256 lower: SoundTrace shows it on every
// level with ambients (the emitters' .snd_set_volume lines), and --rust-check notes it as an out-call argument
// difference. The C++ side is untouched.
extern "C" int rs_game_sound_fault;
#ifdef GS_PLANT_FAULT
static struct gs_fault_on { gs_fault_on() { rs_game_sound_fault = 1; } } gs_fault_on_;
#endif
void rust_game_sound_frame()
{
    static rg_ticker t;
    if (!gs_main_thread)
        gs_main_thread = GetCurrentThreadId();
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        exp_log("rust game_sound: %s", check ? "check mode (--rust-check: C++ first, its sound calls replayed to the Rust)" : "--rust");
        if (int f = exp_ini_int("Debug", "RustGameSoundFault", 0))
            rs_game_sound_fault = f;
        if (rs_game_sound_fault)
            exp_log("rust game_sound: PLANTED FAULT %d ([Debug] RustGameSoundFault): a test run, not a game", rs_game_sound_fault);
    }
    if (r == 2) {
        char extra[128];
        report_extra(extra, sizeof extra);
        rg_report(&M, &fmt, check, "5 s", extra);
    }
}
void rust_game_sound_level_loaded() {}

// ---- The plain helpers -------------------------------------------------------------------------------------------------
extern "C" {
#ifndef RUST_GAME_SOUND_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_sound_c_rt_set_timeout(int *timer, int ms) { ((RealtimeTimer *)timer)->SetTimeout(ms); }
#endif
int game_sound_c_rt_elapsed(int *timer) { return ((RealtimeTimer *)timer)->elapsed() ? 1 : 0; }
#ifndef RUST_GAME_SOUND_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void game_sound_c_gt_set_timeout(int *timer, int ms) { ((GameTimer *)timer)->SetTimeout(ms); }
void game_sound_c_gt_invalidate(int *timer) { ((GameTimer *)timer)->invalidate(); }
#endif
int game_sound_c_gt_valid(int *timer) { return ((GameTimer *)timer)->valid() ? 1 : 0; }
int game_sound_c_gt_elapsed(int *timer) { return ((GameTimer *)timer)->elapsed() ? 1 : 0; }
#ifndef RUST_GAME_SOUND_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int game_sound_c_species_is_hero(int species) { return species_is_hero(species); }
float game_sound_c_frand() { return frand(); }
int game_sound_c_rand() { return rand(); }
#endif
int game_sound_c_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
void game_sound_c_text_no_buffer(const char *name)
{
    sprintf(string_buffer, "FAILED TO CREATE SOUND BUFFER FOR FILE %s\n", name);
}
void game_sound_c_text_no_emitter_file(const char *name)
{
    sprintf(string_buffer, "Failed to create sound emitter since sound file missing: %s\n", name);
}
const void *game_sound_c_lobj_faces(int lobj_index) { return lobjs[lobj_index].faces; }
const int *game_sound_c_texture_bms() { return level_texture_bms; }
int game_sound_c_game_flags() { return game_flags; }
}

// ---- The out-calls: made, recorded (the C++ side of a check) or replayed (its Rust side) -------------------------------
enum {
    GW_GET_HANDLE, GW_LOAD, GW_PLAY, GW_PLAY_LOOPING, GW_PLAY_STREAMED, GW_PLAY_STREAMED_LOOPING, GW_PLAY_3D, GW_STOP,
    GW_STOP_FADE, GW_IS_PLAYING, GW_SET_VOLUME, GW_SET_GROUP_VOLUME, GW_SET_PAN, GW_SET_FREQUENCY, GW_GET_SOUND_INFO,
    GW_GET_SOUND, GW_FILE_EXISTS, GW_GET_FORMAT, GW_CALC_VOLUME_3D, GW_EM_CALC_VOLUME, GW_CALC_PAN, GW_EM_CALC_PAN,
    GW_CALC_DOPPLER, GW_CALC_DOPPLER_SEGMENT, GW_DS_GET_CHANNEL, GW_DS3D_UPDATE_BUFFER, GW_COUNT
};
static const char *const gw_names[GW_COUNT] = {
    "snd_get_handle", "snd_load", "snd_play", "snd_play_looping", "snd_play_streamed", "snd_play_streamed_looping",
    "snd_play_3d", "snd_stop", "snd_stop_fade", "snd_is_playing", "snd_set_volume", "snd_set_group_volume", "snd_set_pan",
    "snd_set_frequency", "snd_get_sound_info", "snd_get_sound", "snd_file_exists", "snd_get_format", "snd_calc_volume_3d",
    "sound_emitter_calc_volume", "snd_calc_pan", "sound_emitter_calc_pan", "sound_emitter_calc_doppler",
    "sound_emitter_calc_doppler_segment", "ds_get_channel", "ds3d_update_buffer",
};

enum { GS_MODE_NONE, GS_MODE_RECORD, GS_MODE_REPLAY };
#define GS_MAX_ARGS 14
#define GS_MAX_RECS 512
#define GS_MAX_FX 16
#define GS_SB_SIZE 0x200                     // string_buffer (game/unnamed_dialogue_table_0x4feb50.cpp)

struct gs_args {
    int kind, n;
    unsigned long long w[GS_MAX_ARGS];
    explicit gs_args(int k) : kind(k), n(0) {}
    void i(long long v) { if (n < GS_MAX_ARGS) w[n++] = (unsigned long long)v; }
    void f(float v) { unsigned u; memcpy(&u, &v, 4); i(u); }
    void v(const vector3 *p)
    {
        if (!p) { i(0x5a5a5a5a5a5aLL); return; }
        f(p->x); f(p->y); f(p->z);
    }
    void s(const char *p)
    {
        if (!p) { i(0x5b5b5b5b5b5bLL); return; }
        unsigned h = 2166136261u;                 // FNV-1a over the bytes
        size_t k = 0;
        for (; p[k]; k++)
            h = (h ^ (unsigned char)p[k]) * 16777619u;
        i(((unsigned long long)k << 32) | h);
    }
};
struct gs_rec {
    int kind, n;
    unsigned long long w[GS_MAX_ARGS];
    unsigned long long res;
    int nout;                                     // out-bytes: snd_get_sound_info's record, snd_get_format's 3 ints
    unsigned char out[0x40];
    int fx;                                       // index into fx_sb + 1 when the call changed string_buffer
};
static int gs_mode;
static DWORD gs_check_thread;
static gs_rec recs[GS_MAX_RECS];
static int nrec, irec;
static bool rec_overflow;
static unsigned char fx_sb[GS_MAX_FX][GS_SB_SIZE];
static int nfx;
static unsigned char sb_before[GS_SB_SIZE];
static rg_check *gs_ck;
static bool gs_noted;

static inline bool gs_on_check_thread() { return GetCurrentThreadId() == gs_check_thread; }

// Replay: true when the call is replayed (r = its record, NULL on a mismatch: the caller returns a zero result).
static bool gs_replay(const gs_args &g, gs_rec **r)
{
    if (gs_mode != GS_MODE_REPLAY || !gs_on_check_thread())
        return false;
    *r = NULL;
    if (irec >= nrec) {
        replay_misses++;
        if (gs_ck && !gs_noted)
            rg_note(gs_ck, " Rust call #%d %s: the C++ made only %d calls;", irec, gw_names[g.kind], nrec);
        gs_noted = true;
        irec++;
        return true;
    }
    gs_rec *x = &recs[irec];
    if (x->kind != g.kind || x->n != g.n || memcmp(x->w, g.w, sizeof(g.w[0]) * g.n) != 0) {
        replay_misses++;
        if (gs_ck && !gs_noted) {
            int a = 0;
            while (a < g.n && a < x->n && x->w[a] == g.w[a])
                a++;
            rg_note(gs_ck, " call #%d rs %s cpp %s (argument %d rs %llx cpp %llx);", irec, gw_names[g.kind], gw_names[x->kind], a,
                    a < g.n ? g.w[a] : 0ULL, a < x->n ? x->w[a] : 0ULL);
        }
        gs_noted = true;
        if (x->kind != g.kind)
            return true;              // not consumed: a zero result
    }
    irec++;
    if (x->fx)
        memcpy(string_buffer, fx_sb[x->fx - 1], GS_SB_SIZE);
    *r = x;
    return true;
}
// Record: the record to fill after the call (NULL when not recording).
static gs_rec *gs_record_begin(const gs_args &g)
{
    if (gs_mode != GS_MODE_RECORD || !gs_on_check_thread())
        return NULL;
    if (nrec >= GS_MAX_RECS) {
        rec_overflow = true;
        return NULL;
    }
    gs_rec *x = &recs[nrec++];
    x->kind = g.kind;
    x->n = g.n;
    memcpy(x->w, g.w, sizeof(g.w[0]) * g.n);
    x->res = 0;
    x->nout = 0;
    x->fx = 0;
    memcpy(sb_before, string_buffer, GS_SB_SIZE);
    return x;
}
static void gs_record_end(gs_rec *x, unsigned long long res)
{
    if (!x)
        return;
    x->res = res;
    if (memcmp(sb_before, string_buffer, GS_SB_SIZE) != 0) {
        if (nfx < GS_MAX_FX) {
            memcpy(fx_sb[nfx], string_buffer, GS_SB_SIZE);
            x->fx = ++nfx;
        } else
            rec_overflow = true;
    }
}
static inline unsigned long long gs_fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static inline float gs_bitsf(unsigned long long b) { unsigned u = (unsigned)b; float f; memcpy(&f, &u, 4); return f; }

// One out-call: replay, or make it (recorded when recording). `call` makes the real call and returns the result bits.
#define GW_CALL(g, T, decode, encode, call)                                                                            \
    do {                                                                                                               \
        gs_rec *r_;                                                                                                    \
        if (gs_replay(g, &r_))                                                                                         \
            return r_ ? decode(r_->res) : decode(0);                                                                   \
        gs_rec *x_ = gs_record_begin(g);                                                                               \
        T v_ = call;                                                                                                   \
        gs_record_end(x_, encode(v_));                                                                                 \
        return v_;                                                                                                     \
    } while (0)
#define GW_VOID(g, call)                                                                                               \
    do {                                                                                                               \
        gs_rec *r_;                                                                                                    \
        if (gs_replay(g, &r_))                                                                                         \
            return;                                                                                                    \
        gs_rec *x_ = gs_record_begin(g);                                                                               \
        call;                                                                                                          \
        gs_record_end(x_, 0);                                                                                          \
    } while (0)
#define DEC_I(b) ((int)(long long)(b))
#define ENC_I(v) ((unsigned long long)(long long)(v))
#define DEC_B(b) ((b) != 0)
#define ENC_B(v) ((unsigned long long)((v) ? 1 : 0))
#define DEC_F(b) gs_bitsf(b)
#define ENC_F(v) gs_fbits(v)
#define DEC_P(b) ((snd_sound *)(uintptr_t)(b))
#define ENC_P(v) ((unsigned long long)(uintptr_t)(v))


extern "C" {
#ifndef RUST_GAME_SOUND_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int game_sound_w_snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start)
{
    gs_args g(GW_GET_HANDLE); g.s(name); g.f(min_range); g.f(volume); g.f(rolloff); g.i(group); g.i(from_start);
    GW_CALL(g, int, DEC_I, ENC_I, snd_get_handle(name, min_range, volume, rolloff, group, from_start));
}
int game_sound_w_snd_load(int handle, bool streamed)
{
    gs_args g(GW_LOAD); g.i(handle); g.i(streamed);
    GW_CALL(g, int, DEC_I, ENC_I, snd_load(handle, streamed));
}
int game_sound_w_snd_play(int handle, float volume, float pan, int a, int unused)
{
    gs_args g(GW_PLAY); g.i(handle); g.f(volume); g.f(pan); g.i(a); g.i(unused);
    GW_CALL(g, int, DEC_I, ENC_I, snd_play(handle, volume, pan, a, unused));
}
int game_sound_w_snd_play_looping(int handle, float volume, float pan, int a, int unused)
{
    gs_args g(GW_PLAY_LOOPING); g.i(handle); g.f(volume); g.f(pan); g.i(a); g.i(unused);
    GW_CALL(g, int, DEC_I, ENC_I, snd_play_looping(handle, volume, pan, a, unused));
}
int game_sound_w_snd_play_streamed(int handle, float volume, float pan)
{
    gs_args g(GW_PLAY_STREAMED); g.i(handle); g.f(volume); g.f(pan);
    GW_CALL(g, int, DEC_I, ENC_I, snd_play_streamed(handle, volume, pan));
}
int game_sound_w_snd_play_streamed_looping(int handle, float volume, float pan)
{
    gs_args g(GW_PLAY_STREAMED_LOOPING); g.i(handle); g.f(volume); g.f(pan);
    GW_CALL(g, int, DEC_I, ENC_I, snd_play_streamed_looping(handle, volume, pan));
}
int game_sound_w_snd_play_3d(int handle, const vector3 *pos, bool looping, int a, int unused)
{
    gs_args g(GW_PLAY_3D); g.i(handle); g.v(pos); g.i(looping); g.i(a); g.i(unused);
    GW_CALL(g, int, DEC_I, ENC_I, snd_play_3d(handle, pos, looping, a, unused));
}
void game_sound_w_snd_stop(int sig)
{
    gs_args g(GW_STOP); g.i(sig);
    GW_VOID(g, snd_stop(sig));
}
void game_sound_w_snd_stop_fade(int sig, int ms)
{
    gs_args g(GW_STOP_FADE); g.i(sig); g.i(ms);
    GW_VOID(g, snd_stop_fade(sig, ms));
}
bool game_sound_w_snd_is_playing(int sig)
{
    gs_args g(GW_IS_PLAYING); g.i(sig);
    GW_CALL(g, bool, DEC_B, ENC_B, snd_is_playing(sig));
}
void game_sound_w_snd_set_volume(int sig, float volume)
{
    gs_args g(GW_SET_VOLUME); g.i(sig); g.f(volume);
    GW_VOID(g, snd_set_volume(sig, volume));
}
void game_sound_w_snd_set_group_volume(int group, float volume)
{
    gs_args g(GW_SET_GROUP_VOLUME); g.i(group); g.f(volume);
    GW_VOID(g, snd_set_group_volume(group, volume));
}
void game_sound_w_snd_set_pan(int sig, float pan)
{
    gs_args g(GW_SET_PAN); g.i(sig); g.f(pan);
    GW_VOID(g, snd_set_pan(sig, pan));
}
void game_sound_w_snd_set_frequency(int sig, int freq)
{
    gs_args g(GW_SET_FREQUENCY); g.i(sig); g.i(freq);
    GW_VOID(g, snd_set_frequency(sig, freq));
}
int game_sound_w_snd_get_sound_info(int handle, snd_sound *out)
{
    gs_args g(GW_GET_SOUND_INFO); g.i(handle);
    gs_rec *r;
    if (gs_replay(g, &r)) {
        if (!r)
            return 0;
        memcpy(out, r->out, sizeof(snd_sound));
        return DEC_I(r->res);
    }
    gs_rec *x = gs_record_begin(g);
    int v = snd_get_sound_info(handle, out);
    if (x) {
        memcpy(x->out, out, sizeof(snd_sound));
        x->nout = (int)sizeof(snd_sound);
    }
    gs_record_end(x, ENC_I(v));
    return v;
}
snd_sound *game_sound_w_snd_get_sound(int handle)
{
    gs_args g(GW_GET_SOUND); g.i(handle);
    GW_CALL(g, snd_sound *, DEC_P, ENC_P, snd_get_sound(handle));
}
bool game_sound_w_snd_file_exists(const char *name)
{
    gs_args g(GW_FILE_EXISTS); g.s(name);
    GW_CALL(g, bool, DEC_B, ENC_B, snd_file_exists(name));
}
void game_sound_w_snd_get_format(int handle, int *a, int *b, int *c)
{
    gs_args g(GW_GET_FORMAT); g.i(handle); g.i(a != NULL); g.i(b != NULL); g.i(c != NULL);
    gs_rec *r;
    if (gs_replay(g, &r)) {
        if (r) {
            int o[3];
            memcpy(o, r->out, sizeof o);
            if (a) *a = o[0];
            if (b) *b = o[1];
            if (c) *c = o[2];
        }
        return;
    }
    gs_rec *x = gs_record_begin(g);
    snd_get_format(handle, a, b, c);
    if (x) {
        int o[3] = { a ? *a : 0, b ? *b : 0, c ? *c : 0 };
        memcpy(x->out, o, sizeof o);
        x->nout = (int)sizeof o;
    }
    gs_record_end(x, 0);
}
float game_sound_w_snd_calc_volume_3d(int handle, const vector3 *pos, float scale)
{
    gs_args g(GW_CALC_VOLUME_3D); g.i(handle); g.v(pos); g.f(scale);
    GW_CALL(g, float, DEC_F, ENC_F, snd_calc_volume_3d(handle, pos, scale));
}
float game_sound_w_sound_emitter_calc_volume(int handle, const vector3 *a, const vector3 *b, float scale)
{
    gs_args g(GW_EM_CALC_VOLUME); g.i(handle); g.v(a); g.v(b); g.f(scale);
    GW_CALL(g, float, DEC_F, ENC_F, sound_emitter_calc_volume(handle, a, b, scale));
}
float game_sound_w_snd_calc_pan(const vector3 *pos)
{
    gs_args g(GW_CALC_PAN); g.v(pos);
    GW_CALL(g, float, DEC_F, ENC_F, snd_calc_pan(pos));
}
float game_sound_w_sound_emitter_calc_pan(const vector3 *a, const vector3 *b)
{
    gs_args g(GW_EM_CALC_PAN); g.v(a); g.v(b);
    GW_CALL(g, float, DEC_F, ENC_F, sound_emitter_calc_pan(a, b));
}
int game_sound_w_sound_emitter_calc_doppler(int freq, const vector3 *pos, const vector3 *vel)
{
    gs_args g(GW_CALC_DOPPLER); g.i(freq); g.v(pos); g.v(vel);
    GW_CALL(g, int, DEC_I, ENC_I, sound_emitter_calc_doppler(freq, pos, vel));
}
int game_sound_w_sound_emitter_calc_doppler_segment(int freq, const vector3 *a, const vector3 *b, const vector3 *vel)
{
    gs_args g(GW_CALC_DOPPLER_SEGMENT); g.i(freq); g.v(a); g.v(b); g.v(vel);
    GW_CALL(g, int, DEC_I, ENC_I, sound_emitter_calc_doppler_segment(freq, a, b, vel));
}
#endif
int game_sound_w_ds_get_channel(int sig)
{
    gs_args g(GW_DS_GET_CHANNEL); g.i(sig);
    GW_CALL(g, int, DEC_I, ENC_I, ds_get_channel(sig));
}
int game_sound_w_ds3d_update_buffer(int channel, float min_range, float max_range, const vector3 *pos, const vector3 *vel)
{
    gs_args g(GW_DS3D_UPDATE_BUFFER); g.i(channel); g.f(min_range); g.f(max_range); g.v(pos); g.v(vel);
    GW_CALL(g, int, DEC_I, ENC_I, ds3d_update_buffer(channel, min_range, max_range, pos, vel));
}
}

// ---- The public names ----------------------------------------------------------------------------------------------------
// The five emitter functions modern/sound_trace.cpp wraps: its wrapper is the public name and calls cpp_<name>.
#ifdef SOUND_TRACE_WRAPPED
#define GS_TRACED(name) cpp_##name
#else
#define GS_TRACED(name) name
#endif
int GS_TRACED(sound_create_emitter)(int sound, int update_ms, int delay_ms);
int GS_TRACED(sound_emitter_delete)(int emitter, int fade);
void GS_TRACED(sound_emitter_update_position)(int emitter, const vector3 *pos, const vector3 *vel, float scale);
void GS_TRACED(sound_emitter_pause)(int emitter);
void GS_TRACED(sound_emitter_unpause)(int emitter);

#define RV(p) ((const vector3 *)(p))

#ifndef RUST_GAME_SOUND_CHECK
// --rust: the Rust alone.
void sound_ref_load(sound_ref *ref, bool load) { rs_game_sound_sound_ref_load(ref, load); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return rs_game_sound_game_play_sound(handle, volume, pan, unused, group);
}
int sound_play_2d(int sound, float volume) { return rs_game_sound_sound_play_2d(sound, volume); }
int sound_play_3d_at(int sound, const vector3 *pos) { return rs_game_sound_sound_play_3d_at(sound, pos); }
int surface_play_sound(int surface, int kind, const vector3 *pos) { return rs_game_sound_surface_play_sound(surface, kind, pos); }
int lobj_face_get_surface(int lobj_index, int face) { return rs_game_sound_lobj_face_get_surface(lobj_index, face); }
void music_play(int index, bool loop) { rs_game_sound_music_play(index, loop); }
bool music_is_playing() { return rs_game_sound_music_is_playing(); }
int music_get_current() { return rs_game_sound_music_get_current(); }
void music_stop(int fade_ms) { rs_game_sound_music_stop(fade_ms); }
void music_set_volume(float volume) { rs_game_sound_music_set_volume(volume); }
void surface_sound_table_reset() { rs_game_sound_surface_sound_table_reset(); }
int music_find_by_name(const char *name) { return rs_game_sound_music_find_by_name(name); }
void feedback_play(int species, int event, const vector3 *pos) { rs_game_sound_feedback_play(species, event, pos); }
void sound_emitter_reset(int emitter) { rs_game_sound_emitter_reset(emitter); }
int sound_emitter_find_free() { return rs_game_sound_emitter_find_free(); }
int sound_emitter_find_quietest() { return rs_game_sound_emitter_find_quietest(); }
void sound_emitter_stop(int emitter, int fade_ms) { rs_game_sound_emitter_stop(emitter, fade_ms); }
void sound_emitter_play(int emitter) { rs_game_sound_emitter_play(emitter); }
bool sound_emitter_stub_false() { return rs_game_sound_emitter_stub_false(); }
void sound_emitter_update_volume(int emitter, float scale) { rs_game_sound_emitter_update_volume(emitter, scale); }
void sound_emitter_update_pan(int emitter) { rs_game_sound_emitter_update_pan(emitter); }
void sound_emitter_update_frequency(int emitter) { rs_game_sound_emitter_update_frequency(emitter); }
int sound_emitters_init() { return rs_game_sound_emitters_init(); }
int GS_TRACED(sound_create_emitter)(int sound, int update_ms, int delay_ms) { return rs_game_sound_create_emitter(sound, update_ms, delay_ms); }
int GS_TRACED(sound_emitter_delete)(int emitter, int fade) { return rs_game_sound_emitter_delete(emitter, fade); }
void GS_TRACED(sound_emitter_update_position)(int emitter, const vector3 *pos, const vector3 *vel, float scale)
{
    rs_game_sound_emitter_update_position(emitter, pos, vel, scale);
}
void GS_TRACED(sound_emitter_pause)(int emitter) { rs_game_sound_emitter_pause(emitter); }
void GS_TRACED(sound_emitter_unpause)(int emitter) { rs_game_sound_emitter_unpause(emitter); }

#else // RUST_GAME_SOUND_CHECK

// The snapshot groups.
enum { GS_SB = 1, GS_EM = 2, GS_MUSIC = 4, GS_TABLE = 8, GS_RAND = 16 };
static rg_snapshot snap;

static void gs_snap_groups(rg_snapshot *s, int grp)
{
    rg_snap_add(s, "string_buffer", string_buffer, GS_SB_SIZE);
    if (grp & GS_EM) {
        RG_SNAP_VAR(s, sound_emitters);
        RG_SNAP_VAR(s, sound_emitter_list_head);
        RG_SNAP_VAR(s, sound_emitters_num_playing);
        RG_SNAP_VAR(s, sound_emitters_enabled);
    }
    if (grp & GS_MUSIC) {
        extern int music_play_signature, music_sound_handle, music_index;
        extern bool music_looping;
        RG_SNAP_VAR(s, music_play_signature);
        RG_SNAP_VAR(s, music_sound_handle);
        RG_SNAP_VAR(s, music_index);
        RG_SNAP_VAR(s, music_looping);
    }
    if (grp & GS_TABLE)
        RG_SNAP_VAR(s, surface_sound_table);
    if (grp & GS_RAND)
        rg_snap_rand(s);
}

// True (the caller runs the C++ alone) on another thread, or nested inside a comparison of this module.
// Inside another sound module's record or replay on this thread (ds_shim_mode, the sound lanes' rule): the C++ alone,
// counted as nested, so no check starts inside someone else's.
static bool gs_alone(int f)
{
    DWORD me = GetCurrentThreadId();
    if (!gs_main_thread)
        gs_main_thread = me;
    if (me != gs_main_thread) {
        M.cpp[f]++;
        off_thread_calls++;
        return true;
    }
#ifdef GS_HAVE_DS_SHIMS
    if (!M.depth && ds_shim_mode() != 0) {
        M.cpp[f]++;
        in_other_record++;
        return true;
    }
#endif
    return rg_nested(&M, f);
}

// One comparison, C++ first. cpp() / rs() run the two sides and return the result as a long long.
template <typename C, typename R>
static long long gs_compare(int f, int grp, void *extra, size_t extra_n, C cpp, R rs)
{
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    gs_snap_groups(&snap, grp);
    if (extra)
        rg_snap_add(&snap, "argument", extra, extra_n);
    rg_snap_save(&snap);
    // The C++, its out-calls made and recorded.
    gs_check_thread = GetCurrentThreadId();
    nrec = irec = nfx = 0;
    rec_overflow = false;
    gs_noted = false;
    gs_mode = GS_MODE_RECORD;
    M.cpp[f]++;
    long long v = cpp();
    // The Rust, from the saved state, its out-calls replayed.
    rg_snap_mid(&snap);
    gs_mode = GS_MODE_REPLAY;
    gs_ck = &k;
    long long r = rs();
    gs_mode = GS_MODE_NONE;
    gs_ck = NULL;
    if (rec_overflow)
        rg_note(&k, " record list full (%d calls): not compared;", nrec);
    else if (irec != nrec && !gs_noted)
        rg_note(&k, " the Rust made %d of the C++'s %d sound calls (next: %s);", irec, nrec, irec < nrec ? gw_names[recs[irec].kind] : "-");
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, false);
    // The C++'s end state stays.
    rg_snap_copy_in(&snap, snap.first);
#ifdef _WIN64
    if (snap.with_rand)
        repro_rand_set(&snap.rnd.first);
#endif
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
#define GS_V(e) ([&]() -> long long { e; return 0; })
#define GS_R(e) ([&]() -> long long { return (long long)(e); })

void sound_ref_load(sound_ref *ref, bool load)
{
    if (gs_alone(GS_F_SOUND_REF_LOAD)) return cpp_sound_ref_load(ref, load);
    gs_compare(GS_F_SOUND_REF_LOAD, GS_SB, ref, sizeof *ref, GS_V(cpp_sound_ref_load(ref, load)), GS_V(rs_game_sound_sound_ref_load(ref, load)));
}
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    if (gs_alone(GS_F_GAME_PLAY_SOUND)) return cpp_game_play_sound(handle, volume, pan, unused, group);
    return (int)gs_compare(GS_F_GAME_PLAY_SOUND, GS_SB, NULL, 0, GS_R(cpp_game_play_sound(handle, volume, pan, unused, group)),
                           GS_R(rs_game_sound_game_play_sound(handle, volume, pan, unused, group)));
}
int sound_play_2d(int sound, float volume)
{
    if (gs_alone(GS_F_SOUND_PLAY_2D)) return cpp_sound_play_2d(sound, volume);
    return (int)gs_compare(GS_F_SOUND_PLAY_2D, GS_SB, NULL, 0, GS_R(cpp_sound_play_2d(sound, volume)),
                           GS_R(rs_game_sound_sound_play_2d(sound, volume)));
}
int sound_play_3d_at(int sound, const vector3 *pos)
{
    if (gs_alone(GS_F_SOUND_PLAY_3D_AT)) return cpp_sound_play_3d_at(sound, pos);
    return (int)gs_compare(GS_F_SOUND_PLAY_3D_AT, GS_SB, NULL, 0, GS_R(cpp_sound_play_3d_at(sound, pos)),
                           GS_R(rs_game_sound_sound_play_3d_at(sound, pos)));
}
int surface_play_sound(int surface, int kind, const vector3 *pos)
{
    if (gs_alone(GS_F_SURFACE_PLAY_SOUND)) return cpp_surface_play_sound(surface, kind, pos);
    return (int)gs_compare(GS_F_SURFACE_PLAY_SOUND, GS_SB, NULL, 0, GS_R(cpp_surface_play_sound(surface, kind, pos)),
                           GS_R(rs_game_sound_surface_play_sound(surface, kind, pos)));
}
int lobj_face_get_surface(int lobj_index, int face)
{
    if (gs_alone(GS_F_LOBJ_FACE_GET_SURFACE)) return cpp_lobj_face_get_surface(lobj_index, face);
    return (int)gs_compare(GS_F_LOBJ_FACE_GET_SURFACE, GS_SB, NULL, 0, GS_R(cpp_lobj_face_get_surface(lobj_index, face)),
                           GS_R(rs_game_sound_lobj_face_get_surface(lobj_index, face)));
}
void music_play(int index, bool loop)
{
    if (gs_alone(GS_F_MUSIC_PLAY)) return cpp_music_play(index, loop);
    gs_compare(GS_F_MUSIC_PLAY, GS_MUSIC, NULL, 0, GS_V(cpp_music_play(index, loop)), GS_V(rs_game_sound_music_play(index, loop)));
}
bool music_is_playing()
{
    if (gs_alone(GS_F_MUSIC_IS_PLAYING)) return cpp_music_is_playing();
    return gs_compare(GS_F_MUSIC_IS_PLAYING, GS_MUSIC, NULL, 0, GS_R(cpp_music_is_playing()), GS_R(rs_game_sound_music_is_playing())) != 0;
}
int music_get_current()
{
    if (gs_alone(GS_F_MUSIC_GET_CURRENT)) return cpp_music_get_current();
    return (int)gs_compare(GS_F_MUSIC_GET_CURRENT, GS_MUSIC, NULL, 0, GS_R(cpp_music_get_current()), GS_R(rs_game_sound_music_get_current()));
}
void music_stop(int fade_ms)
{
    if (gs_alone(GS_F_MUSIC_STOP)) return cpp_music_stop(fade_ms);
    gs_compare(GS_F_MUSIC_STOP, GS_MUSIC, NULL, 0, GS_V(cpp_music_stop(fade_ms)), GS_V(rs_game_sound_music_stop(fade_ms)));
}
void music_set_volume(float volume)
{
    if (gs_alone(GS_F_MUSIC_SET_VOLUME)) return cpp_music_set_volume(volume);
    gs_compare(GS_F_MUSIC_SET_VOLUME, GS_MUSIC, NULL, 0, GS_V(cpp_music_set_volume(volume)), GS_V(rs_game_sound_music_set_volume(volume)));
}
void surface_sound_table_reset()
{
    if (gs_alone(GS_F_SURFACE_SOUND_TABLE_RESET)) return cpp_surface_sound_table_reset();
    gs_compare(GS_F_SURFACE_SOUND_TABLE_RESET, GS_TABLE, NULL, 0, GS_V(cpp_surface_sound_table_reset()),
               GS_V(rs_game_sound_surface_sound_table_reset()));
}
int music_find_by_name(const char *name)
{
    if (gs_alone(GS_F_MUSIC_FIND_BY_NAME)) return cpp_music_find_by_name(name);
    return (int)gs_compare(GS_F_MUSIC_FIND_BY_NAME, GS_SB, NULL, 0, GS_R(cpp_music_find_by_name(name)), GS_R(rs_game_sound_music_find_by_name(name)));
}
void feedback_play(int species, int event, const vector3 *pos)
{
    if (gs_alone(GS_F_FEEDBACK_PLAY)) return cpp_feedback_play(species, event, pos);
    gs_compare(GS_F_FEEDBACK_PLAY, GS_SB | GS_RAND, NULL, 0, GS_V(cpp_feedback_play(species, event, pos)),
               GS_V(rs_game_sound_feedback_play(species, event, pos)));
}
void sound_emitter_reset(int emitter)
{
    if (gs_alone(GS_F_EM_RESET)) return cpp_sound_emitter_reset(emitter);
    gs_compare(GS_F_EM_RESET, GS_EM, NULL, 0, GS_V(cpp_sound_emitter_reset(emitter)), GS_V(rs_game_sound_emitter_reset(emitter)));
}
int sound_emitter_find_free()
{
    if (gs_alone(GS_F_EM_FIND_FREE)) return cpp_sound_emitter_find_free();
    return (int)gs_compare(GS_F_EM_FIND_FREE, GS_EM, NULL, 0, GS_R(cpp_sound_emitter_find_free()), GS_R(rs_game_sound_emitter_find_free()));
}
int sound_emitter_find_quietest()
{
    if (gs_alone(GS_F_EM_FIND_QUIETEST)) return cpp_sound_emitter_find_quietest();
    return (int)gs_compare(GS_F_EM_FIND_QUIETEST, GS_EM, NULL, 0, GS_R(cpp_sound_emitter_find_quietest()),
                           GS_R(rs_game_sound_emitter_find_quietest()));
}
void sound_emitter_stop(int emitter, int fade_ms)
{
    if (gs_alone(GS_F_EM_STOP)) return cpp_sound_emitter_stop(emitter, fade_ms);
    gs_compare(GS_F_EM_STOP, GS_EM, NULL, 0, GS_V(cpp_sound_emitter_stop(emitter, fade_ms)), GS_V(rs_game_sound_emitter_stop(emitter, fade_ms)));
}
void sound_emitter_play(int emitter)
{
    if (gs_alone(GS_F_EM_PLAY)) return cpp_sound_emitter_play(emitter);
    gs_compare(GS_F_EM_PLAY, GS_EM, NULL, 0, GS_V(cpp_sound_emitter_play(emitter)), GS_V(rs_game_sound_emitter_play(emitter)));
}
bool sound_emitter_stub_false()
{
    if (gs_alone(GS_F_EM_STUB_FALSE)) return cpp_sound_emitter_stub_false();
    return gs_compare(GS_F_EM_STUB_FALSE, GS_SB, NULL, 0, GS_R(cpp_sound_emitter_stub_false()), GS_R(rs_game_sound_emitter_stub_false())) != 0;
}
void sound_emitter_update_volume(int emitter, float scale)
{
    if (gs_alone(GS_F_EM_UPDATE_VOLUME)) return cpp_sound_emitter_update_volume(emitter, scale);
    gs_compare(GS_F_EM_UPDATE_VOLUME, GS_EM, NULL, 0, GS_V(cpp_sound_emitter_update_volume(emitter, scale)),
               GS_V(rs_game_sound_emitter_update_volume(emitter, scale)));
}
void sound_emitter_update_pan(int emitter)
{
    if (gs_alone(GS_F_EM_UPDATE_PAN)) return cpp_sound_emitter_update_pan(emitter);
    gs_compare(GS_F_EM_UPDATE_PAN, GS_EM, NULL, 0, GS_V(cpp_sound_emitter_update_pan(emitter)), GS_V(rs_game_sound_emitter_update_pan(emitter)));
}
void sound_emitter_update_frequency(int emitter)
{
    if (gs_alone(GS_F_EM_UPDATE_FREQUENCY)) return cpp_sound_emitter_update_frequency(emitter);
    gs_compare(GS_F_EM_UPDATE_FREQUENCY, GS_EM, NULL, 0, GS_V(cpp_sound_emitter_update_frequency(emitter)),
               GS_V(rs_game_sound_emitter_update_frequency(emitter)));
}
int sound_emitters_init()
{
    if (gs_alone(GS_F_EMITTERS_INIT)) return cpp_sound_emitters_init();
    return (int)gs_compare(GS_F_EMITTERS_INIT, GS_EM, NULL, 0, GS_R(cpp_sound_emitters_init()), GS_R(rs_game_sound_emitters_init()));
}
int GS_TRACED(sound_create_emitter)(int sound, int update_ms, int delay_ms)
{
    if (gs_alone(GS_F_CREATE_EMITTER)) return gs_cpp_sound_create_emitter(sound, update_ms, delay_ms);
    return (int)gs_compare(GS_F_CREATE_EMITTER, GS_EM, NULL, 0, GS_R(gs_cpp_sound_create_emitter(sound, update_ms, delay_ms)),
                           GS_R(rs_game_sound_create_emitter(sound, update_ms, delay_ms)));
}
int GS_TRACED(sound_emitter_delete)(int emitter, int fade)
{
    if (gs_alone(GS_F_EM_DELETE)) return gs_cpp_sound_emitter_delete(emitter, fade);
    return (int)gs_compare(GS_F_EM_DELETE, GS_EM, NULL, 0, GS_R(gs_cpp_sound_emitter_delete(emitter, fade)),
                           GS_R(rs_game_sound_emitter_delete(emitter, fade)));
}
void GS_TRACED(sound_emitter_update_position)(int emitter, const vector3 *pos, const vector3 *vel, float scale)
{
    if (gs_alone(GS_F_EM_UPDATE_POSITION)) return gs_cpp_sound_emitter_update_position(emitter, pos, vel, scale);
    gs_compare(GS_F_EM_UPDATE_POSITION, GS_EM, NULL, 0, GS_V(gs_cpp_sound_emitter_update_position(emitter, pos, vel, scale)),
               GS_V(rs_game_sound_emitter_update_position(emitter, pos, vel, scale)));
}
void GS_TRACED(sound_emitter_pause)(int emitter)
{
    if (gs_alone(GS_F_EM_PAUSE)) return gs_cpp_sound_emitter_pause(emitter);
    gs_compare(GS_F_EM_PAUSE, GS_EM, NULL, 0, GS_V(gs_cpp_sound_emitter_pause(emitter)), GS_V(rs_game_sound_emitter_pause(emitter)));
}
void GS_TRACED(sound_emitter_unpause)(int emitter)
{
    if (gs_alone(GS_F_EM_UNPAUSE)) return gs_cpp_sound_emitter_unpause(emitter);
    gs_compare(GS_F_EM_UNPAUSE, GS_EM, NULL, 0, GS_V(gs_cpp_sound_emitter_unpause(emitter)), GS_V(rs_game_sound_emitter_unpause(emitter)));
}
#endif // RUST_GAME_SOUND_CHECK

#endif // RUST_GAME_SOUND
