// [Debug] repeatable runs (docs/future/repeatable-runs.md, 2026-12-12). Not part of Sum.exe: compiled for the fixed and
// experimental configurations; every key is off by default, and with all of them off nothing here changes the game.
//
// Two runs of the same exe, save and frame-numbered agent commands play out the same frame for frame:
//   FixedSeed=N        the random seed: GameInit's os_seed_random(-1) (time(NULL)) becomes os_seed_random(N), and
//                      the epoch (below) seeds again with N.
//   FixedFrameTime=T   every frame advances the game by exactly T: "1/60" (a fraction of a second) or milliseconds
//                      ("16.667"). FrameDone stops measuring (vsdk/frametime.cpp); the virtual clock below replaces
//                      the QueryPerformanceCounter clock (timer_get) and the cutscene clock (timeGetTime).
//   FixedFramePace=1   with FixedFrameTime, wait each frame until T of real time has passed (default 0: as fast as the
//                      renderer goes). The game state does not depend on it; only the wall time of a run does.
//   StateTrace=1 and the agent's frame commands: modern/repro.cpp and modern/agent.cpp (the 64-bit host).
//
// The virtual clock (FixedFrameTime): microseconds, advanced by T in each FrameDone of a game frame (not those of the
// loading screen, whose number depends on the progress callback's timing) and nothing else. timer_get(scale) and the
// cutscene clock read it, so the camera keys (key_down_time), the key event times, the progress callback and the
// cutscene shots all move with the frames, not with the wall clock.
//
// The epoch (exp_repro_epoch): the moment a scenario starts, a save load (the agent's loadsave, or the Load screen's
// saveload_load_selected). There the frame counter becomes 0, the virtual clock 1 s, the random seed FixedSeed again,
// the tickers' millisecond carry 0 and the key states are flushed: what the menu did before (its frame count and its
// rand calls depend on how long it was shown) no longer matters. The tickers themselves are not reset (live timers
// hold absolute ticker values); the trace prints them relative to their values at the epoch.
#include <windows.h>
#include <stdlib.h>
#include <string.h>
// Round 14, stage 1 (src/rust/notes/traces_b.md): under RUST_TRACES_B the public functions of this file are cpp_exp_repro_*
// (the reference) and modern/rust_traces_b.cpp defines the public names: [Debug] RustTraces 0 this C++, 1 the Rust
// (src/rust/pathfinding/src/traces_b/repro.rs), 2 this C++ with the Rust beside it on each call, comparing. The data stay
// here.
#ifdef RUST_TRACES_B
#define exp_repro_game_seed cpp_exp_repro_game_seed
#define exp_repro_clock_on cpp_exp_repro_clock_on
#define exp_repro_timer_get cpp_exp_repro_timer_get
#define exp_repro_time_ms cpp_exp_repro_time_ms
#define exp_repro_frame_done cpp_exp_repro_frame_done
#define exp_repro_tick cpp_exp_repro_tick
#define exp_repro_epoch cpp_exp_repro_epoch
#endif
#include "experimental/experimental.h"

#ifdef FIXED_BUILD

#include "vsdk/os/os.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"

extern bool loading_screen_active;     // 0x609fbc (summoner/gameplay.h; not included: it brings in the level headers)
extern float interface_pulse_time;     // 0x58bdc4 (summoner/interface/interface.h; 1.0 at start)

#ifndef RUST_TRACES_B_RETIRED   // retired: src/rust/pathfinding/src/rewire/traces_b.rs
int exp_repro_frame;                   // frames since the epoch (since the start before the first epoch)
int exp_repro_epochs;                  // epochs so far
int exp_repro_virtual;                 // nonzero: FixedFrameTime is set (the virtual clock is on)
float exp_repro_dt;                    // FixedFrameTime in seconds, 0 = off
int exp_repro_ticker_base, exp_repro_realtime_base, exp_repro_unpaused_base;   // the tickers at the epoch
void (*exp_repro_tick_hook)(int frame);   // modern/repro.cpp: the trace and the agent's frame commands
void (*exp_repro_epoch_hook)();

// link-build --retire traces_b (RUST_TRACES_B_RETIRED): the functions are left out (the Rust drives), and since round 15 stage 2 the data above.
static int repro_loaded;
static int repro_seed_set, repro_seed;
static int repro_pace;
static int repro_on;                   // any of FixedSeed, FixedFrameTime, StateTrace set
static __int64 repro_dt_us;
static __int64 repro_clock_us;         // the virtual clock
static double repro_ms_carry;          // the tickers' millisecond fraction (as display.cpp's FrameRateCap carries it)
static LARGE_INTEGER repro_qpc_freq, repro_qpc_next;

static void repro_load()
{
    char buf[64];
    if (repro_loaded)
        return;
    repro_loaded = 1;
    exp_ini_string("Debug", "FixedSeed", "", buf, sizeof buf);
    if (buf[0]) {
        repro_seed_set = 1;
        repro_seed = atoi(buf);
        if (repro_seed == -1)
            repro_seed_set = 0;   // -1 is the game's "seed from the clock"
    }
    exp_ini_string("Debug", "FixedFrameTime", "", buf, sizeof buf);
    if (buf[0]) {
        double t;
        char *slash = strchr(buf, '/');
        if (slash) {
            double den = atof(slash + 1);
            *slash = 0;
            t = den > 0.0 ? atof(buf) / den : 0.0;   // "1/60": a fraction of a second
        } else {
            t = atof(buf) / 1000.0;                  // milliseconds
        }
        if (t > 0.0005 && t <= 0.25) {
            exp_repro_dt = (float)t;
            repro_dt_us = (__int64)(t * 1000000.0 + 0.5);
            exp_repro_virtual = 1;
            repro_clock_us = 1000000;
        }
    }
    repro_pace = exp_ini_int("Debug", "FixedFramePace", 0) != 0;
    repro_on = repro_seed_set || exp_repro_virtual || exp_ini_int("Debug", "StateTrace", 0) != 0;
    QueryPerformanceFrequency(&repro_qpc_freq);
    repro_qpc_next.QuadPart = 0;
    exp_log("repro: FixedSeed %s%d, FixedFrameTime %.6f s (%d us), FixedFramePace %d", repro_seed_set ? "" : "off ",
            repro_seed, (double)exp_repro_dt, (int)repro_dt_us, repro_pace);
}

int exp_repro_game_seed()
{
    repro_load();
    return repro_seed_set ? repro_seed : -1;
}

int exp_repro_clock_on()
{
    repro_load();
    return exp_repro_virtual;
}

int exp_repro_timer_get(int scale)
{
    return (int)(repro_clock_us * scale / 1000000);
}

unsigned int exp_repro_time_ms()
{
    repro_load();
    if (exp_repro_virtual)
        return (unsigned int)(repro_clock_us / 1000);
    return timeGetTime();
}

// FrameDone, with FixedFrameTime: whether this FrameDone is a game frame (the loading screen's are not), and if so
// the virtual clock moves on by T, the optional pacing waits, and *ms gets the tickers' whole milliseconds.
bool exp_repro_frame_done(float reported, int *ms)
{
    if (loading_screen_active)
        return false;
    repro_clock_us += repro_dt_us;
    if (repro_pace) {
        LARGE_INTEGER now;
        __int64 step = repro_qpc_freq.QuadPart * repro_dt_us / 1000000;
        QueryPerformanceCounter(&now);
        if (repro_qpc_next.QuadPart == 0 || now.QuadPart - repro_qpc_next.QuadPart > repro_qpc_freq.QuadPart / 4)
            repro_qpc_next.QuadPart = now.QuadPart;   // the first frame, or far behind (a load): start again
        repro_qpc_next.QuadPart += step;
        for (;;) {
            QueryPerformanceCounter(&now);
            __int64 left = repro_qpc_next.QuadPart - now.QuadPart;
            if (left <= 0)
                break;
            Sleep(left * 1000 / repro_qpc_freq.QuadPart > 2 ? 1 : 0);
        }
    }
    double exact = reported * 1000.0 + repro_ms_carry;
    *ms = (int)exact;
    repro_ms_carry = exact - *ms;
    return true;
}

// GameTick, first thing (before the state switches): the frame boundary where the agent's frame commands run.
void exp_repro_tick()
{
    repro_load();
    exp_repro_frame++;
    if (exp_repro_virtual)
        is_main_wnd_active = true;   // never pause for a lost focus (PollInputEvents' wait would pump mid-frame)
    if (exp_repro_tick_hook)
        exp_repro_tick_hook(exp_repro_frame);
}

void exp_repro_epoch()
{
    repro_load();
    if (!repro_on)
        return;   // none of the keys set: a save load as before
    exp_repro_epochs++;
    exp_repro_frame = 0;
    if (repro_seed_set)
        os_seed_random(repro_seed);
    if (exp_repro_virtual) {
        repro_clock_us = 1000000;
        repro_qpc_next.QuadPart = 0;
    }
    repro_ms_carry = 0.0;
    // The interface pulse (interface_pulse_update) sums the frame times since the start, menu included, and drives the
    // hover tint of the object under the cursor (world_hover_tint_object) and the blinking interface: its phase at the
    // epoch depended on how long the menu was shown. The state trace does not see it; the renderer call hash
    // ([Debug] GrTrace, modern/gr_trace.cpp) found it on 2026-12-16 (combat-golems frame 1634, tint 0.93 / 0.50 / 0.57
    // in three runs of the same exe). Back to its start value, as the clocks above.
    interface_pulse_time = 1.0f;
    // The animated textures' clock (round 10, 2026-12-18): bm_get_current_frame picks a frame from the absolute value of
    // milliseconds_unpaused, which FrameDone sums from the program's start, menu included, so water and effect glows
    // showed another frame in every run. Back to 0, its start value (frametime_initialize). The state trace prints it
    // relative to exp_repro_unpaused_base, taken below, so it reads the same as before.
    int unpaused_was = milliseconds_unpaused;
    milliseconds_unpaused = 0;
    key_flush();
    exp_repro_ticker_base = Timestamp_ticker;
    exp_repro_realtime_base = Timestamp_realtime_ticker;
    exp_repro_unpaused_base = milliseconds_unpaused;
    exp_log("repro: epoch %d (seed %s%d, tickers %d / %d, animation clock %d -> 0)", exp_repro_epochs,
            repro_seed_set ? "" : "not set, ", repro_seed, Timestamp_ticker, Timestamp_realtime_ticker, unpaused_was);
    if (exp_repro_epoch_hook)
        exp_repro_epoch_hook();
}

#endif // RUST_TRACES_B_RETIRED
#endif // FIXED_BUILD
