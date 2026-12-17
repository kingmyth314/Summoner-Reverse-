// The differential test of the Rust port's module mem_time (round 7, 2026-12-16; src/rust/notes/mem_time.md), built
// and run by tools/rust-mem_time-difftest.mjs. Not original code. No game files.
//
// The check build's arrangement out of the game: the five units compiled with RUST_MEM_TIME and RUST_MEM_TIME_CHECK
// (their bodies cpp_*, their world calls through the glue's recorders), the glue modern/rust_mem_time.cpp in check mode
// (every public name compares the C++ and the Rust: results, the units' data, the rand state and the two lists of
// world calls), and the Rust module. This file stands in for the host (exp_log, the repeatable mode's functions,
// timer_wait, gr_deactivate, File's int read and write, MessageBoxA) and drives random calls of the public names over
// random states written through the units' data tables, so that every branch is taken: the clock going backwards, a
// negative `now`, both clamps and the FIXED_BUILD limiter (real waits on the C++ side), the history reset and wrap,
// fewer than 16 frames, a zero / NaN history total, the FrameRateCap carry, the virtual clock (frame done or not),
// the pauses; the timers at and around the wrap and the half range; NaN, equal and signed-zero limits.
//
// argv: cases seed mode. mode "main" (the random calls) or "debug" (one DebugError call; the process ends in exit(1)).
// Output (stdout): the glue's report lines at exit ("rust mem_time: at exit: ..."), and every "differs" line.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <stdarg.h>
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/debug.h"
#include "vsdk/vfile/file.h"
#include "summoner/summoner.h"
#include "experimental/experimental.h"
#include "engine/rust/mem_time_rust.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

// ---- Random ------------------------------------------------------------------------------------------------------------
static unsigned long long rng = 88172645463325252ull;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 16);
}
static int pick(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_float()
{
    switch (pick(10)) {
    case 0: return 0.0f;
    case 1: return -0.0f;
    case 2: return NAN;
    case 3: return INFINITY;
    case 4: { unsigned u = rnd() << 16 ^ rnd(); float f; memcpy(&f, &u, 4); return f; }
    default: return (float)(rnd() % 100000) / (float)(1 + rnd() % 1000) * (pick(4) ? 1.0f : -1.0f);
    }
}
static int rnd_int()
{
    switch (pick(8)) {
    case 0: return INT_MIN;
    case 1: return INT_MAX;
    case 2: return -1;
    case 3: return 0;
    case 4: return (int)(rnd() << 16 ^ rnd());
    default: return (int)(rnd() % 4000) - 1000;
    }
}
// A ticker value: around the start, the wrap (MAX_TIME 0x3ff1a100), the half range, or anywhere in range.
static int rnd_tick()
{
    switch (pick(6)) {
    case 0: return 1 + pick(100);
    case 1: return MAX_TIME - pick(200);
    case 2: return HALF_MAX_TIME + pick(400) - 200;
    case 3: return rnd_int();
    default: return (int)((rnd() << 16 ^ rnd()) % MAX_TIME);
    }
}

// ---- The host's stand-ins ----------------------------------------------------------------------------------------------
static int shown;
void exp_log(const char *fmt, ...)
{
    char line[2048];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    bool diff = strstr(line, "differs") != NULL;
    if (!diff || shown < 20) {
        if (diff)
            shown++;
        printf("%s\n", line);
        fflush(stdout);
    }
}
int exp_repro_virtual;
float exp_repro_dt;
int exp_display_exact_ms;
static int clock_on_mode;
static long long repro_clock_us;
static int frame_done_calls;
int exp_repro_clock_on() { return clock_on_mode; }
int exp_repro_timer_get(int scale) { return (int)(repro_clock_us * scale / 1000000); }
bool exp_repro_frame_done(float reported, int *ms)
{
    frame_done_calls++;       // a side effect: the check must make this call once
    repro_clock_us += 16667;
    if (pick(5) == 0)
        return false;          // a loading screen frame
    *ms = pick(8) ? (int)(reported * 1000.0f) : rnd_int();
    return true;
}
static int waits;
void timer_wait(int ms)
{
    waits++;
    Sleep((DWORD)(ms > 2 ? 2 : ms < 0 ? 0 : ms));
}
static int gr_calls;
void gr_deactivate() { gr_calls++; }
static int file_ints[4096], file_n, file_pos;
int File::read_int(int, int) { return file_pos < file_n ? file_ints[file_pos++] : rnd_int(); }
void File::write_int(int v)
{
    if (file_n < 4096)
        file_ints[file_n++] = v;
}
// MessageBoxA: the import's pointer, so no box is shown (user32 is not linked).
static int WINAPI fake_messagebox(HWND, const char *text, const char *caption, UINT type)
{
    printf("box: %u bytes, caption %s, type %x\n", (unsigned)strlen(text), caption, type);
    return IDOK;
}
extern "C" void *__imp_MessageBoxA = (void *)fake_messagebox;

// ---- The calls -------------------------------------------------------------------------------------------------------
static unsigned real_freq;
static void random_timer_state()
{
    const mem_time_timer_data &d = mem_time_timer_d;
    LARGE_INTEGER now;
    QueryPerformanceCounter(&now);
    *d.qpc_shift = pick(4) ? 0 : pick(4);
    long long r = now.QuadPart >> *d.qpc_shift;
    long long f = (long long)*d.freq_low32;
    switch (pick(6)) {
    case 0: *d.qpc_last = r + 1000000; break;                       // the counter goes backwards
    case 1: *d.qpc_base = r - f * 3000; break;                      // 3000 s: timer_get(1e6) wraps negative
    case 2: *d.qpc_base = r - (long long)(rnd() % 100000); break;
    case 3: *d.qpc_base = r - f * (long long)pick(5000); break;
    default: break;
    }
    if (pick(20) == 0)
        *d.freq_low32 = 1 + rnd() % 0xfffffffeu;                                   // any frequency but 0 (0 faults in both)
    else if (pick(4) == 0)
        *d.freq_low32 = 10000000u;
    clock_on_mode = pick(10) == 0;
    repro_clock_us = (long long)rnd() * 1000;
}
static void random_tickers()
{
    *mem_time_ts_d.ticker = rnd_tick();
    *mem_time_ts_d.realtime = rnd_tick();
    *mem_time_ts_d.paused = pick(4) ? 0 : pick(3) - 1;
}
static void random_frametime_state()
{
    const mem_time_ft_data &d = mem_time_ft_d;
    *d.initialized = pick(10) != 0;
    *d.paused = pick(10) ? 0 : 1;
    *d.anim_paused = pick(6) ? 0 : 1;
    *d.repro_virtual = pick(5) == 0;
    *d.repro_dt = pick(3) ? 1.0f / 60.0f : rnd_float();
    *d.display_exact_ms = pick(2);
    *d.ms_carry = pick(3) ? (float)(rnd() % 1000) / 1000.0f : rnd_float();
    // (the minimum frame stays short: the C++ side really waits up to one minimum frame in the limiter)
    static const float odd_min[] = { 0.0f, -0.0f, NAN, -1.0f, -INFINITY, 1.0f / 120.0f, 0.004f };
    *d.min = pick(3) ? (float)(rnd() % 3000) / 1000000.0f : odd_min[pick(7)];
    *d.max = pick(4) ? 0.25f : pick(2) ? 0.000001f : rnd_float();
    *d.divisor = pick(4) ? 1.0f : rnd_float();
    // (a negative clock takes the frame from reported_frametime; a large, NaN or infinite one there gives a negative
    // frame, and the C++'s limiter then really waits up to 2^31 us: the odd values stay finite and small)
    static const float odd_rep[] = { 0.0f, -0.0f, 1e-30f, 1.0f / 120.0f, 0.25f, 0.3f };
    *d.reported = pick(3) ? (float)(rnd() % 300000) / 1000000.0f : odd_rep[pick(6)];
    *d.history_index = pick(6) == 0 ? -1 : pick(16);
    for (int k = 0; k < 16; k++)
        d.history[k] = pick(4) ? (float)(rnd() % 50) / 1000.0f : rnd_float();
    *d.total_history = pick(6) == 0 ? 0.0f : pick(8) == 0 ? NAN : (float)(rnd() % 800) / 1000.0f;
    *d.frames_rendered = pick(3) == 0 ? pick(16) : pick(8) == 0 ? INT_MAX : 16 + pick(100000);
    *d.ms_unpaused = rnd_int();
    *d.saved_min = rnd_float();
    *d.saved_max = rnd_float();
    // previous_done_time against the clock: just before (short frame: the limiter), long before (delta > 2^24),
    // after (the clock went backwards), or anything.
    int now = 0;
    {
        // read the clock as timer_get would, without calling it
        const mem_time_timer_data &t = mem_time_timer_d;
        LARGE_INTEGER q;
        QueryPerformanceCounter(&q);
        long long r = q.QuadPart >> *t.qpc_shift;
        long long el = r < *t.qpc_last ? 0 : r - *t.qpc_base;          // a counter behind the last reading: base = now
        now = (int)(unsigned)((unsigned long long)(el * 1000000) / *t.freq_low32);
    }
    switch (pick(5)) {
    case 0: *d.previous_done_time = now - pick(3000); break;
    case 1: *d.previous_done_time = now - (1 << 25) - pick(1 << 20); break;
    case 2: *d.previous_done_time = now + 1 + pick(100000); break;
    case 3:
        *d.previous_done_time = rnd_int();     // (now - previous may overflow: the compiled limiter's signed compare)
        break;
    default: *d.previous_done_time = now - 10000 - pick(300000); break;
    }
    // The C++ really waits in the limiter until target = now + min_us - delta: a state whose wait would be over 5 ms
    // (an overflowing or negative frame with a negative minimum, a backwards counter with previous far below...) gets a
    // short previous frame instead.
    {
        int prev = *d.previous_done_time;
        int delta = now < prev ? (now < 0 ? (int)((double)*d.reported * 1000000.0) : now) : (int)((unsigned)now - (unsigned)prev);
        float actual = (float)((double)delta * (double)0.000001f);
        if (actual < *d.min) {
            double min_us = (double)*d.min * 1000000.0;
            int mu = min_us > -2147483649.0 && min_us < 2147483648.0 ? (int)min_us : INT_MIN;
            int target = (int)((unsigned)now + (unsigned)mu - (unsigned)delta);
            if (target > now && (unsigned)target - (unsigned)now > 5000u)
                *d.previous_done_time = now - pick(3000);
        }
    }
}

extern "C" void mem_time_debug_dump(char *buf, int n);
static volatile LONG call_serial;
static char state_before[2048];
// The watchdog: a call that runs over 10 s is reported with the state it started from and the recorder's lists.
static DWORD WINAPI watchdog(void *)
{
    LONG last = -1;
    int same = 0;
    for (;;) {
        Sleep(1000);
        LONG s = call_serial;
        same = s == last ? same + 1 : 0;
        last = s;
        if (same == 10) {
            static char buf[4096];
            mem_time_debug_dump(buf, sizeof buf);
            fprintf(stderr, "STUCK in call %ld: %s\n  recorder: %s\n", s, state_before, buf);
            fflush(stderr);
            ExitProcess(3);
        }
    }
}
static double kind_ms[33];
static int kind_n[33];
static void one_call()
{
    LARGE_INTEGER q0, q1, qf;
    QueryPerformanceCounter(&q0);
    int kind = pick(32);
    static const bool trace = getenv("MT_TRACE") != NULL;
    if (trace)
        fprintf(stderr, "case %d\n", kind);
    GameTimer gt;
    RealtimeTimer rt;
    gt.value = pick(5) == 0 ? -1 : rnd_tick();
    rt.value = pick(5) == 0 ? -1 : rnd_tick();
    switch (kind) {
    case 0: random_timer_state(); timer_get(pick(3) ? 1000000 : pick(2) ? 1000 : rnd_int()); break;
    case 1: random_timer_state(); timer_get(1000); break;
    case 2: read_tsc(); break;
    case 3: timer_init(); break;   // already initialised: returns at once
    case 4: random_tickers(); UpdateTicker(pick(4) ? pick(300) : rnd_int()); break;
    case 5: random_tickers(); pick(2) ? IncrementPauseCounter() : DecrementPauseCounter(); break;
    case 6: random_tickers(); pick(2) ? gt.reset() : gt.invalidate(); break;
    case 7: random_tickers(); gt.SetTimeout(pick(3) ? pick(100000) : rnd_int()); break;
    case 8: random_tickers(); { int a = rnd_int() % 5000, b = a + pick(10000); gt.SetRandomTimeout(a, b); } break;
    case 9: random_tickers(); gt.elapsed(); gt.valid(); break;
    case 10: random_tickers(); gt.GetRemainingTime(); break;
    case 11: random_tickers(); gt.GetElapsedTime(); break;
    case 12: random_tickers(); file_n = file_pos = 0; file_ints[file_n++] = pick(3) ? pick(100000) : rnd_int(); gt.read((File *)&rt); break;
    case 13: random_tickers(); file_n = file_pos = 0; gt.write((File *)&rt); break;
    case 14: random_tickers(); pick(2) ? rt.reset() : rt.invalidate(); break;
    case 15: random_tickers(); rt.SetTimeout(pick(3) ? pick(100000) : rnd_int()); break;
    case 16: random_tickers(); { int a = rnd_int() % 5000, b = a + pick(10000); rt.SetRandomTimeout(a, b); } break;
    case 17: random_tickers(); rt.elapsed(); rt.valid(); break;
    case 18: random_tickers(); rt.GetRemainingTime(); break;
    case 19: random_tickers(); rt.GetElapsedTime(); break;
    case 20: random_frametime_state(); frametime_initialize(); break;
    case 21: random_frametime_state(); { float a = rnd_float(), b = pick(5) ? rnd_float() : a; frametime_set_limits(a, b); } break;
    case 22: random_frametime_state(); frametime_restore_limits(); break;
    case 23: random_frametime_state(); pick(2) ? increase_animation_pause_counter() : decrease_animation_pause_counter(); break;
    case 24: debug_error_deactivate_gr(); break;
    case 25: debug_noop_frame_end(0, 10, 10); debug_noop_cleanup(); debug_noop_disp_rate(0, "rate", 1); break;
    default:
        // FrameDone over the machine's own counter rate (a random frequency would make the limiter's real wait
        // arbitrarily long), with the base and the last reading random
        random_timer_state();
        clock_on_mode = 0;
        *mem_time_timer_d.freq_low32 = real_freq;
        *mem_time_timer_d.qpc_shift = 0;
        random_tickers();
        random_frametime_state();
        {
            const mem_time_ft_data &d = mem_time_ft_d;
            _snprintf(state_before, sizeof state_before,
                      "FrameDone: init %d paused %d virt %d prev %d actual %08x reported %08x min %08x max %08x idx %d "
                      "frames %d total %08x div %08x base %lld last %lld freq %u",
                      *d.initialized, *d.paused, *d.repro_virtual, *d.previous_done_time, *(unsigned *)d.actual,
                      *(unsigned *)d.reported, *(unsigned *)d.min, *(unsigned *)d.max, *d.history_index,
                      *d.frames_rendered, *(unsigned *)d.total_history, *(unsigned *)d.divisor, *mem_time_timer_d.qpc_base,
                      *mem_time_timer_d.qpc_last, *mem_time_timer_d.freq_low32);
        }
        FrameDone();
        break;
    }
    InterlockedIncrement(&call_serial);
    QueryPerformanceCounter(&q1);
    QueryPerformanceFrequency(&qf);
    int k = kind < 26 ? kind : 26;
    kind_ms[k] += (double)(q1.QuadPart - q0.QuadPart) * 1000.0 / (double)qf.QuadPart;
    kind_n[k]++;
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 20000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    const char *mode = argc > 3 ? argv[3] : "main";
    rng ^= seed * 0x9E3779B97F4A7C15ull;
    for (int i = 0; i < 16; i++)
        rnd();
    rust_mem_time_frame();      // the glue's report at exit
    CreateThread(NULL, 0, watchdog, NULL, 0, NULL);
    if (!strcmp(mode, "debug")) {
        static char file[700], msg[700];
        int fl = pick(450), ml = pick(450);   // (the text stays within the C++'s 0x418 bytes: past it the C++ overruns its stack)
        for (int i = 0; i < fl; i++) file[i] = (char)(' ' + pick(95));
        for (int i = 0; i < ml; i++) msg[i] = (char)(' ' + pick(95));
        DebugError(pick(8) ? file : NULL, rnd_int(), pick(8) ? msg : NULL);
        printf("DebugError returned\n");
        return 2;
    }
    // timer_init for real (C++ and Rust), then timer_close and timer_init again (the atexit handler twice is harmless)
    timer_init();
    timer_close();
    timer_init();
    real_freq = *mem_time_timer_d.freq_low32;
    for (int i = 0; i < cases; i++)
        one_call();
    // the state the tables point to stays sane for the at-exit timer_close
    *mem_time_timer_d.freq_low32 = 10000000u;
    for (int k = 0; k <= 26; k++)
        if (kind_ms[k] > 100.0)
            printf("time: case %d: %d calls, %.0f ms\n", k, kind_n[k], kind_ms[k]);
    printf("mem_time difftest: %d cases, %d frame_done calls, %d waits, %d gr_deactivate\n", cases, frame_done_calls,
           waits, gr_calls);
    return 0;
}
