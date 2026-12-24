// frametime.cpp - Sum.exe v1.40, code 0x501470-0x5017e6
// Written from the Sum.exe disassembly (build/sum.asm). Target: VC++ 6.0 (cl 12.00.8966), /O2 /Ob1.
// Confidence per function: exact = expect identical code, likely = same semantics, small layout risk,
// unsure = the source shape is a guess.

#include <string.h>
#include "vsdk/os/frametime.h"
#include "vsdk/os/timestamp.h"

#include "vsdk/os/timer.h"       // timer_get, timer_wait (timer.cpp)

// ---- .data, in address order ---------------------------------------------------------------
#ifdef RUST_DATA_FIRST_AUTO   // data-to-rust
extern float actual_frametime;
extern float reported_frametime;
extern float fps;
extern float frametime_divisor;
extern float min_reported_frametime;
extern float max_reported_frametime;
extern int frametime_history_index __asm__("vsdk_frametime$_ZL23frametime_history_index");
extern float frametime_history[16] __asm__("vsdk_frametime$_ZL17frametime_history");
extern float frametime_saved_min __asm__("vsdk_frametime$_ZL19frametime_saved_min");
extern float frametime_saved_max __asm__("vsdk_frametime$_ZL19frametime_saved_max");
extern int frames_rendered __asm__("vsdk_frametime$_ZL15frames_rendered");
extern int milliseconds_unpaused;
extern int cutscene_active_count;
extern float cutscene_frametime;
extern int previous_done_time __asm__("vsdk_frametime$_ZL18previous_done_time");
extern float total_history_frametime __asm__("vsdk_frametime$_ZL23total_history_frametime");
extern bool Frametime_initialized __asm__("vsdk_frametime$_ZL21Frametime_initialized");
extern int Frametime_paused __asm__("vsdk_frametime$_ZL16Frametime_paused");
extern int Animation_timer_paused __asm__("vsdk_frametime$_ZL22Animation_timer_paused");
#else
float actual_frametime = 1.0f / 30.0f;        // 0x5a573c  0x3d088889
float reported_frametime = 1.0f / 30.0f;      // 0x5a5740  0x3d088889
float fps = 30.0f;                            // 0x5a5744
float frametime_divisor = 1.0f;               // 0x5a5748
float min_reported_frametime = 1.0f / 120.0f; // 0x5a574c  0x3c088889
float max_reported_frametime = 0.25f;         // 0x5a5750
static int frametime_history_index = -1;      // 0x5a5754  -1 = history needs a reset

// ---- .bss, in address order ----------------------------------------------------------------
// Only FrameDone touches the history; nothing outside this file reads the statics below.
static float frametime_history[16];           // 0x257f040
// The two saved limits are dynamically initialised (static initialiser table 0x5887cc, 0x5887d0),
// so they live in .bss. The table order (min first) gives the definition order; the addresses are
// the other way round (max 0x257f080, min 0x257f084). VC6 may allocate .bss in reverse of
// definition order for these, or the source defined max first and initialised min first - open.
static float frametime_saved_min = min_reported_frametime; // 0x257f084  init_frametime_saved_min 0x501470
static float frametime_saved_max = max_reported_frametime; // 0x257f080  init_frametime_saved_max 0x501490
static int frames_rendered;                   // 0x257f088
int milliseconds_unpaused;                    // 0x257f08c  read by bm_get_current_frame
// The next two are only used by cutscene and game code, but they sit inside this file's .bss,
// so this file defines them (labels are ours).
int cutscene_active_count;                    // 0x257f090
float cutscene_frametime;                     // 0x257f094
static int previous_done_time;                // 0x257f098  microseconds (timer_get(1000000))
static float total_history_frametime;         // 0x257f09c
static bool Frametime_initialized;            // 0x257f0a0  (dword slot)
static int Frametime_paused;                  // 0x257f0a4
static int Animation_timer_paused;            // 0x257f0a8
#endif   // data-to-rust

#ifdef FIXED_BUILD
// experimental/display.cpp: nonzero while [Experimental] FrameRateCap is set (declared here until
// include/experimental/experimental.h has it).
extern int exp_display_exact_ms;
#include "experimental/experimental.h"   // exp_repro_* ([Debug] FixedFrameTime, experimental/repro.cpp)
#ifdef RUST_DATA_FIRST_AUTO   // data-to-rust
extern float frametime_ms_carry __asm__("vsdk_frametime$_ZL18frametime_ms_carry");
#else
static float frametime_ms_carry;             // the millisecond fraction not yet given to the tickers, 0 <= x < 1
#endif   // data-to-rust
#endif

#ifdef FIXED_BUILD
#include <windows.h>
// Part of FIXED_BUILD G1 (FrameDone). Sleep wakes up as late as the Windows timer resolution allows: 1 ms
// after the game's timeBeginPeriod(1) (snd_stream_init), but on Windows 11 only while the window is visible;
// covered or minimised it is 15.6 ms, more than a frame. A high-resolution waitable timer (Windows 10 1803
// and later, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION) wakes up on time either way, as in SummonerFix's
// FrameSleep (src/summonerfix/timing.c). Without it (older Windows) Sleep is used.
// Both functions are loaded at run time: VC6's headers declare neither for this build's Windows version.
typedef HANDLE (WINAPI *frametime_create_timer_fn)(LPSECURITY_ATTRIBUTES, LPCWSTR, DWORD, DWORD);
typedef BOOL (WINAPI *frametime_set_timer_fn)(HANDLE, const LARGE_INTEGER *, LONG, void *, void *, BOOL);
#ifdef RUST_DATA_FIRST_AUTO   // data-to-rust
extern HANDLE frametime_wait_timer __asm__("vsdk_frametime$_ZL20frametime_wait_timer");
extern frametime_set_timer_fn frametime_set_timer __asm__("vsdk_frametime$_ZL19frametime_set_timer");
extern bool frametime_wait_timer_tried __asm__("vsdk_frametime$_ZL26frametime_wait_timer_tried");
#else
static HANDLE frametime_wait_timer;
static frametime_set_timer_fn frametime_set_timer;
static bool frametime_wait_timer_tried;
#endif   // data-to-rust

static void frametime_wait_us(int us)
{
    if (!frametime_wait_timer_tried) {
        HMODULE k = GetModuleHandleA("kernel32.dll");
        frametime_create_timer_fn create = (frametime_create_timer_fn)GetProcAddress(k, "CreateWaitableTimerExW");
        frametime_set_timer = (frametime_set_timer_fn)GetProcAddress(k, "SetWaitableTimer");
        if (create && frametime_set_timer)
            frametime_wait_timer = create(NULL, NULL, 0x2 /* CREATE_WAITABLE_TIMER_HIGH_RESOLUTION */,
                                          0x1F0003 /* TIMER_ALL_ACCESS */);
        frametime_wait_timer_tried = true;
    }
    if (frametime_wait_timer) {
        LARGE_INTEGER due;
        due.QuadPart = -(__int64)us * 10;   // relative, 100 ns units
        if (frametime_set_timer(frametime_wait_timer, &due, 0, NULL, NULL, FALSE)) {
            WaitForSingleObject(frametime_wait_timer, INFINITE);
            return;
        }
    }
    timer_wait(us / 1000);
}
#endif

#ifdef RUST_MEM_TIME
// The Rust port, round 7 (module mem_time, src/rust/notes/mem_time.md; not original code): the ported bodies below
// are the C++ reference cpp_* (rename windows); the glue modern/rust_mem_time.cpp defines the public names. The data
// stays here; the Rust reaches it through this table. frametime_wait_us stays C++ (the Rust calls it as a world call
// through the wrapper below). Under RUST_MEM_TIME_CHECK the windows' world calls go to the glue's recorders.
#include "engine/rust/mem_time_rust.h"
#ifndef RUST_DATA_RETIRED   // link-build --retire data: src/rust/pathfinding/src/retired_data.rs
extern "C" const mem_time_ft_data mem_time_ft_d = {
    &actual_frametime, &reported_frametime, &fps, &frametime_divisor, &min_reported_frametime, &max_reported_frametime,
    &frametime_history_index, frametime_history, &frametime_saved_min, &frametime_saved_max, &frames_rendered,
    &milliseconds_unpaused, &previous_done_time, &total_history_frametime, &Frametime_initialized, &Frametime_paused,
    &Animation_timer_paused, &frametime_ms_carry, &exp_repro_virtual, &exp_repro_dt, &exp_display_exact_ms };
#endif
// Round 12 (module main_loop, src/rust/notes/main_loop.md): with RUST_MAIN_LOOP the wrapper is the C++ reference
// cpp_mem_time_frametime_wait_us and modern/rust_main_loop.cpp defines the public name (the Rust's frametime_wait_us).
// The static frametime_wait_us above stays the reference body under its own name (internal; FrameDone's C++ reference
// still calls it, so --retire main_loop keeps it).
#ifndef RUST_MAIN_LOOP_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_MAIN_LOOP
#define mem_time_frametime_wait_us cpp_mem_time_frametime_wait_us
#endif
void mem_time_frametime_wait_us(int us) { frametime_wait_us(us); }
#ifdef RUST_MAIN_LOOP
#undef mem_time_frametime_wait_us
#endif
#endif // RUST_MAIN_LOOP_RETIRED
#endif

// 0x501470 init_frametime_saved_min (jmp 0x501480, the store) /
// 0x501490 init_frametime_saved_max (jmp 0x5014a0, the store): the compiler-generated
// dynamic initialisers for the two definitions above (a jmp thunk into the store, VC6 $E pair).
// Confidence: likely (order of the two .bss slots, see above).

#ifndef RUST_MEM_TIME_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_MEM_TIME
#define frametime_initialize cpp_frametime_initialize
#define FrameDone cpp_FrameDone
#define timer_get cpp_timer_get
#define UpdateTicker cpp_UpdateTicker
#ifdef RUST_MEM_TIME_CHECK
#define exp_repro_frame_done mem_time_cpp_frame_done
#define timer_wait mem_time_cpp_timer_wait
#define frametime_wait_us mem_time_cpp_wait_us
#endif
#endif
// 0x5014b0  Confidence: exact.
// The store order in the binary matches this statement order. total_history_frametime = 0.0f is
// stored as integer 0 from EAX (VC6 does this for float zero constants).
void frametime_initialize()
{
    actual_frametime = 1.0f / 30.0f;
    reported_frametime = 1.0f / 30.0f;
    fps = 30.0f;
    frames_rendered = 0;
    milliseconds_unpaused = 0;
    frametime_divisor = 1.0f;
    min_reported_frametime = 1.0f / 120.0f;
    max_reported_frametime = 0.25f;
    previous_done_time = 0;
    frametime_history_index = -1;
    total_history_frametime = 0.0f;
}

// 0x501510  Confidence: exact (delta = now before the negative test).
// Known defect (docs/sum-exe/timing-bugs.md #3): previous_done_time is taken before the
// timer_wait sleep, so the next frame counts the sleep again.
// Layout notes:
// - one stack slot (push ecx) holds delta for the FILD.
// - reported_frametime stays in ST0 from the first store to the final divide. After timer_wait
//   the binary loads min_reported_frametime into ST0 and does not store it; the store is merged
//   into the final reported_frametime /= divisor. If VC6 does not drop that dead store, the
//   source used a local float instead of the global (same code otherwise).
// - the compares reload actual_frametime from memory, so the source compares the global.
// - the reset branch keeps 0.0f in ST0 for total and 0 in EAX for the index (stores elided);
//   memset becomes "mov ecx,16; xor eax,eax; rep stosd" (intrinsic). A for loop might too.
// - frames_rendered++ is scheduled between the FDIV and its FSTP; source order of those two
//   statements is a guess.
void FrameDone()
{
    if (!Frametime_initialized) {
        frametime_initialize();
        Frametime_initialized = true;
    }

#ifdef FIXED_BUILD
    // [Debug] FixedFrameTime (experimental/repro.cpp, repeatable runs): every game frame takes exactly that long; no
    // measurement, no limiter, no clamps. The loading screen's frames (their number follows the progress callback's
    // timing) advance nothing. The fast-mode divisor (the speed key, set from a host thread at any moment) is not
    // applied.
    if (exp_repro_virtual) {
        int ms;
        if (!Frametime_paused && exp_repro_frame_done(exp_repro_dt, &ms)) {
            actual_frametime = exp_repro_dt;
            reported_frametime = exp_repro_dt;
            fps = 1.0f / exp_repro_dt;
            frames_rendered++;
            UpdateTicker(ms);
            if (!Animation_timer_paused)
                milliseconds_unpaused += ms;
        }
        return;
    }
#endif
    if (!Frametime_paused) {
        int now = timer_get(1000000);
        int delta;

        if (now < previous_done_time) {     // signed compare (JGE)
            delta = now;
            if (now < 0)
                delta = (int)(reported_frametime * 1000000.0f);
        } else {
            delta = now - previous_done_time;
        }
        previous_done_time = now;

        actual_frametime = delta * 0.000001f;   // FILD, FMUL dword 1e-6
        reported_frametime = actual_frametime;

        if (actual_frametime < min_reported_frametime) {
#ifdef FIXED_BUILD
            // FIXED_BUILD: G1 FrameLimiter (docs/sum-exe/timing-bugs.md #3, the 2x game speed). The original took
            // previous_done_time before the sleep, so the next frame counted the sleep again. Wait until the frame's
            // end (one minimum frame after its start: a high-resolution wait, then yields), and start the next
            // frame there. A late wake-up is carried into the next frame, however late: that frame then measures
            // at least a whole minimum frame, takes the branch without a wait and starts from its own time. (Until
            // 2026-10-25 a wake-up a whole frame late resynchronised instead and the lateness was never counted:
            // with Sleep at 15.6 ms that was most frames, and the game clock ran at 82% of real time.)
            int min_us = (int)(min_reported_frametime * 1000000.0f);
            // FIXED_BUILD: G1 FrameLimiter, the clock wrap (2026-12-17). The sums are done in unsigned arithmetic:
            // with signed ints the overflow is undefined, and clang compiled `remain <= 0` as the signed compare
            // `target <= t` (sub + jle), which is wrong once target wraps past INT_MAX and the clock has not, 35.8
            // minutes after start and every 71.6 minutes: the wait was skipped for a few frames (mem_time.md).
            int target = (int)((unsigned)now + (unsigned)min_us - (unsigned)delta);
            for (;;) {
                int remain = (int)((unsigned)target - (unsigned)timer_get(1000000));   // wrap-safe difference
                // A wait longer than one minimum frame cannot be meant (target is at most one minimum frame past the
                // frame's start); only a previous_done_time 2^31 us away gives one, and the loop ends there as the
                // compiled signed compare did.
                if (remain <= 0 || remain > min_us)
                    break;
                if (remain > 1500)
                    frametime_wait_us(remain - 1000);
                else
                    timer_wait(0);
            }
            previous_done_time = target;
#else
            timer_wait((int)((min_reported_frametime - actual_frametime) * 1000.0f));
#endif
            reported_frametime = min_reported_frametime;
        } else if (actual_frametime > max_reported_frametime) {
            reported_frametime = max_reported_frametime;
        }

        if (frametime_history_index == -1) {
            memset(frametime_history, 0, sizeof(frametime_history));
            frametime_history_index = 0;
            total_history_frametime = 0.0f;
        }
        total_history_frametime = total_history_frametime - frametime_history[frametime_history_index] + reported_frametime;
        frametime_history[frametime_history_index] = reported_frametime;
        frametime_history_index = (frametime_history_index + 1) % 16;   // signed % (AND 0x8000000F / JNS fixup)

        if (total_history_frametime != 0.0f) {
            if (frames_rendered >= 16)
                fps = 16.0f / total_history_frametime;
            else
                fps = frames_rendered / total_history_frametime;
        } else {
            fps = 0.0f;
        }

        reported_frametime /= frametime_divisor;
        frames_rendered++;

#ifdef FIXED_BUILD
        // Experimental FrameRateCap (experimental/display.cpp). The game truncates each frame to whole milliseconds
        // for the tickers, so they run slower than the frame time by up to a millisecond per frame (at 144 frames a
        // second, 6.94 ms count as 6). With a cap set, the fraction is carried to the next frame.
        int ms;
        if (exp_display_exact_ms) {
            float exact_ms = reported_frametime * 1000.0f + frametime_ms_carry;
            ms = (int)exact_ms;
            frametime_ms_carry = exact_ms - (float)ms;
        } else {
            ms = (int)(reported_frametime * 1000.0f);
        }
#else
        int ms = (int)(reported_frametime * 1000.0f);
#endif
        UpdateTicker(ms);
        if (!Animation_timer_paused)
            milliseconds_unpaused += ms;
    }
}

#ifdef RUST_MEM_TIME
#undef frametime_initialize
#undef FrameDone
#undef timer_get
#undef UpdateTicker
#undef exp_repro_frame_done
#undef timer_wait
#undef frametime_wait_us
#endif

// 0x5016d0  Confidence: exact.
void frametime_set_divisor(float divisor)
{
    frametime_divisor = divisor;
}

// 0x5016e0  Confidence: exact.
float frametime_get_divisor()
{
    return frametime_divisor;
}

#ifdef RUST_MEM_TIME
#define frametime_set_limits cpp_frametime_set_limits
#endif
// 0x5016f0  Confidence: exact (VC6 byte match, m-1019 w3; was likely; b is copied as an integer through int pointers, D10202). FLD a / FCOM b; the smaller value becomes the minimum.
void frametime_set_limits(float a, float b)
{
    if (a < b) {
        min_reported_frametime = a;
        *(int *)&max_reported_frametime = *(int *)&b;
    } else {
        max_reported_frametime = a;
        *(int *)&min_reported_frametime = *(int *)&b;
    }
}

#ifdef RUST_MEM_TIME
#undef frametime_set_limits
#endif

// 0x501720  Confidence: exact. No direct callers in Sum.exe.
void frametime_get_limits(float *min_out, float *max_out)
{
    if (min_out)
        *min_out = min_reported_frametime;
    if (max_out)
        *max_out = max_reported_frametime;
}

// 0x501750  Confidence: exact. 0x41200000 = 10.0f, 0x3727c5ac = 1e-5f.
void frametime_unlimit()
{
    frametime_saved_min = min_reported_frametime;
    frametime_saved_max = max_reported_frametime;
    frametime_set_limits(10.0f, 0.00001f);
}

#ifdef RUST_MEM_TIME
#define frametime_restore_limits cpp_frametime_restore_limits
#define frametime_set_limits cpp_frametime_set_limits
#endif
// 0x501780  Confidence: exact. Only caller cutscene_cleanup.
void frametime_restore_limits()
{
    frametime_set_limits(frametime_saved_min, frametime_saved_max);
}

#ifdef RUST_MEM_TIME
#undef frametime_restore_limits
#undef frametime_set_limits
#endif

// 0x5017a0  Confidence: exact.
void increase_frametime_pause_counter()
{
    Frametime_paused++;
}

// 0x5017b0  Confidence: exact. Restarting the measurement keeps the pause out of the next frame.
void decrease_frametime_pause_counter()
{
    Frametime_paused--;
    previous_done_time = timer_get(1000000);
}

#ifdef RUST_MEM_TIME
#define increase_animation_pause_counter cpp_increase_animation_pause_counter
#define decrease_animation_pause_counter cpp_decrease_animation_pause_counter
#endif
// 0x5017d0  Confidence: exact. Caller game_pause.
void increase_animation_pause_counter()
{
    Animation_timer_paused++;
}

// 0x5017e0  Confidence: exact. Caller game_unpause.
void decrease_animation_pause_counter()
{
    Animation_timer_paused--;
}
#ifdef RUST_MEM_TIME
#undef increase_animation_pause_counter
#undef decrease_animation_pause_counter
#endif
#endif // RUST_MEM_TIME_RETIRED
