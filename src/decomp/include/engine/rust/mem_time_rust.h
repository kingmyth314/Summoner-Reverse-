// engine/rust/mem_time_rust.h - the Rust port, round 7 (2026-12-16): the module mem_time (vsdk/timer.cpp,
// vsdk/timestamp.cpp, vsdk/frametime.cpp, vsdk/debug.cpp, vsdk/unnamed_debug_stubs_0x531c10.cpp). Not original code.
// Notes: src/rust/notes/mem_time.md. Used by the five units (their rename windows and data tables), the glue
// modern/rust_mem_time.cpp and the difftest src/rust/pathfinding/src/mem_time/difftest.cpp.
//
// - The C++ reference bodies (cpp_*), named by the units' windows under RUST_MEM_TIME.
// - The data stays the C++'s: each unit exports one table of pointers to its globals and statics (mem_time_*_d), so no
//   static of a unit becomes a global name. Layouts are asserted here and in the Rust (mem_time.rs).
// - The world calls of the check build (RUST_MEM_TIME_CHECK): the units' Win32 / host calls are #defined to the glue's
//   recorders (mem_time_cpp_*), and the Rust reaches the same calls through the shims mem_time_w_*.
#ifndef ENGINE_RUST_MEM_TIME_RUST_H
#define ENGINE_RUST_MEM_TIME_RUST_H

#include <windows.h>
#include <stddef.h>
#include "vsdk/os/timestamp.h"

class File;

// ---- The C++ reference bodies ---------------------------------------------------------------------------------------
// The window device (src/rust/notes/README.md, "Shared helpers"): classes derived from the public ones with no data.
struct GameTimer_mt_cpp : GameTimer {
    void cpp_reset();
    void cpp_SetTimeout(int ms);
    void cpp_SetRandomTimeout(int min_ms, int max_ms);
    void cpp_invalidate();
    bool cpp_elapsed();
    int cpp_GetRemainingTime();
    int cpp_GetElapsedTime();
    bool cpp_valid();
    void cpp_read(File *f);
    void cpp_write(File *f);
};
struct RealtimeTimer_mt_cpp : RealtimeTimer {
    void cpp_reset();
    void cpp_SetTimeout(int ms);
    void cpp_SetRandomTimeout(int min_ms, int max_ms);
    void cpp_invalidate();
    bool cpp_elapsed();
    int cpp_GetRemainingTime();
    int cpp_GetElapsedTime();
    bool cpp_valid();
};
static_assert(sizeof(GameTimer) == 4 && sizeof(RealtimeTimer) == 4, "the Rust reads a timer as one int");

void timer_close();     // the public name (timer.h does not declare it: timer_init registers it with atexit)
void cpp_timer_close();
void cpp_timer_init();
int cpp_timer_get(int scale);
int cpp_read_tsc();
void cpp_UpdateTicker(int ms);
void cpp_IncrementPauseCounter();
void cpp_DecrementPauseCounter();
void cpp_frametime_initialize();
void cpp_FrameDone();
void cpp_frametime_set_limits(float a, float b);
void cpp_frametime_restore_limits();
void cpp_increase_animation_pause_counter();
void cpp_decrease_animation_pause_counter();
void debug_error_deactivate_gr();   // the public name (declared only in debug.cpp)
void cpp_debug_error_deactivate_gr();
void cpp_DebugError(const char *file, int line, const char *msg);
void cpp_debug_noop_frame_end(int a, int b, int c);
void cpp_debug_noop_cleanup();
void cpp_debug_noop_disp_rate(int a, const char *name, unsigned char display);

// frametime.cpp's FIXED_BUILD wait (left in C++: a Win32 wait through GetProcAddress, the world call the check records).
void mem_time_frametime_wait_us(int us);

// ---- The data tables (defined in the units) -------------------------------------------------------------------------
struct mem_time_timer_data {
    long long *qpc_last;            // timer_qpc_last
    int *tsc_ticks;                 // timer_tsc_ticks
    long long *qpc_base;            // timer_qpc_base
    bool *initialized;              // timer_initialized
    unsigned int *freq_low32;       // timer_qpc_freq_low32
    int *qpc_shift;                 // timer_qpc_shift (static, FIXED_BUILD G2)
    CRITICAL_SECTION *lock;         // timer_lock (never in a snapshot: the C++ side initialises it)
};
struct mem_time_ts_data {
    int *ticker;                    // Timestamp_ticker
    int *realtime;                  // Timestamp_realtime_ticker
    int *paused;                    // Timestamp_paused (static)
};
struct mem_time_ft_data {
    float *actual;                  // actual_frametime
    float *reported;                // reported_frametime
    float *fps;                     // fps
    float *divisor;                 // frametime_divisor
    float *min;                     // min_reported_frametime
    float *max;                     // max_reported_frametime
    int *history_index;             // frametime_history_index (static)
    float *history;                 // frametime_history[16] (static)
    float *saved_min;               // frametime_saved_min (static)
    float *saved_max;               // frametime_saved_max (static)
    int *frames_rendered;           // (static)
    int *ms_unpaused;               // milliseconds_unpaused
    int *previous_done_time;        // (static)
    float *total_history;           // total_history_frametime (static)
    bool *initialized;              // Frametime_initialized (static)
    int *paused;                    // Frametime_paused (static)
    int *anim_paused;               // Animation_timer_paused (static)
    float *ms_carry;                // frametime_ms_carry (static, FIXED_BUILD)
    int *repro_virtual;             // exp_repro_virtual (experimental/repro.cpp)
    float *repro_dt;                // exp_repro_dt
    int *display_exact_ms;          // exp_display_exact_ms (experimental/display.cpp)
};
static_assert(sizeof(mem_time_timer_data) == 7 * 8 && sizeof(mem_time_ts_data) == 3 * 8 && sizeof(mem_time_ft_data) == 21 * 8,
              "mem_time data tables: the Rust mirrors them field by field");
extern "C" const mem_time_timer_data mem_time_timer_d;
extern "C" const mem_time_ts_data mem_time_ts_d;
extern "C" const mem_time_ft_data mem_time_ft_d;

// ---- The check build's recorders of the C++ side's world calls (modern/rust_mem_time.cpp) ----------------------------
extern "C" {
BOOL WINAPI mem_time_cpp_qpc(LARGE_INTEGER *x);
BOOL WINAPI mem_time_cpp_qpf(LARGE_INTEGER *x);
void WINAPI mem_time_cpp_enter(CRITICAL_SECTION *cs);
void WINAPI mem_time_cpp_leave(CRITICAL_SECTION *cs);
void WINAPI mem_time_cpp_init_cs(CRITICAL_SECTION *cs);
void WINAPI mem_time_cpp_delete_cs(CRITICAL_SECTION *cs);
void WINAPI mem_time_cpp_sleep(DWORD ms);
int mem_time_cpp_atexit(void (*fn)());
int mem_time_cpp_rdtsc();
int mem_time_cpp_clock_on();
int mem_time_cpp_repro_timer_get(int scale);
bool mem_time_cpp_frame_done(float reported, int *ms);
void mem_time_cpp_timer_wait(int ms);
void mem_time_cpp_wait_us(int us);
void mem_time_cpp_gr_deactivate();
int WINAPI mem_time_cpp_messagebox(HWND w, const char *text, const char *caption, UINT type);
void mem_time_cpp_exit(int code);
}

// ---- The Rust (src/rust/pathfinding/src/mem_time.rs) ----------------------------------------------------------------
enum {
    MT_F_TIMER_CLOSE, MT_F_TIMER_INIT, MT_F_TIMER_GET, MT_F_READ_TSC,
    MT_F_UPDATE_TICKER, MT_F_INC_PAUSE, MT_F_DEC_PAUSE,
    MT_F_GT_RESET, MT_F_GT_SET_TIMEOUT, MT_F_GT_SET_RANDOM, MT_F_GT_INVALIDATE, MT_F_GT_ELAPSED, MT_F_GT_REMAINING,
    MT_F_GT_ELAPSED_TIME, MT_F_GT_VALID, MT_F_GT_READ, MT_F_GT_WRITE,
    MT_F_RT_RESET, MT_F_RT_SET_TIMEOUT, MT_F_RT_SET_RANDOM, MT_F_RT_INVALIDATE, MT_F_RT_ELAPSED, MT_F_RT_REMAINING,
    MT_F_RT_ELAPSED_TIME, MT_F_RT_VALID,
    MT_F_FT_INITIALIZE, MT_F_FRAME_DONE, MT_F_FT_SET_LIMITS, MT_F_FT_RESTORE_LIMITS, MT_F_INC_ANIM_PAUSE, MT_F_DEC_ANIM_PAUSE,
    MT_F_DEBUG_DEACTIVATE_GR, MT_F_DEBUG_ERROR,
    MT_F_NOOP_FRAME_END, MT_F_NOOP_CLEANUP, MT_F_NOOP_DISP_RATE,
    MT_F_COUNT,
    MT_C_TEXT_OVERFLOW = MT_F_COUNT,   // event: DebugError's text longer than the C++'s 0x418-byte buffer (cut in the Rust)
    MT_C_COUNT
};
extern "C" {
extern unsigned long long rs_mem_time_counters[MT_C_COUNT];
void rs_mem_time_timer_close();
void rs_mem_time_timer_init();
int rs_mem_time_timer_get(int scale);
int rs_mem_time_read_tsc();
void rs_mem_time_UpdateTicker(int ms);
void rs_mem_time_IncrementPauseCounter();
void rs_mem_time_DecrementPauseCounter();
void rs_mem_time_gt_reset(int *t);
void rs_mem_time_gt_SetTimeout(int *t, int ms);
void rs_mem_time_gt_SetRandomTimeout(int *t, int min_ms, int max_ms);
void rs_mem_time_gt_invalidate(int *t);
bool rs_mem_time_gt_elapsed(const int *t);
int rs_mem_time_gt_GetRemainingTime(const int *t);
int rs_mem_time_gt_GetElapsedTime(const int *t);
bool rs_mem_time_gt_valid(const int *t);
void rs_mem_time_gt_read(int *t, File *f);
void rs_mem_time_gt_write(const int *t, File *f);
void rs_mem_time_rt_reset(int *t);
void rs_mem_time_rt_SetTimeout(int *t, int ms);
void rs_mem_time_rt_SetRandomTimeout(int *t, int min_ms, int max_ms);
void rs_mem_time_rt_invalidate(int *t);
bool rs_mem_time_rt_elapsed(const int *t);
int rs_mem_time_rt_GetRemainingTime(const int *t);
int rs_mem_time_rt_GetElapsedTime(const int *t);
bool rs_mem_time_rt_valid(const int *t);
void rs_mem_time_frametime_initialize();
void rs_mem_time_FrameDone();
void rs_mem_time_frametime_set_limits(float a, float b);
void rs_mem_time_frametime_restore_limits();
void rs_mem_time_increase_animation_pause_counter();
void rs_mem_time_decrease_animation_pause_counter();
void rs_mem_time_debug_error_deactivate_gr();
void rs_mem_time_DebugError(const char *file, int line, const char *msg);
void rs_mem_time_debug_noop_frame_end(int a, int b, int c);
void rs_mem_time_debug_noop_cleanup();
void rs_mem_time_debug_noop_disp_rate(int a, const char *name, unsigned char display);
}

#endif // ENGINE_RUST_MEM_TIME_RUST_H
