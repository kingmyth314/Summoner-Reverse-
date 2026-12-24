// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module mem_time (vsdk/timer.cpp,
// vsdk/timestamp.cpp, vsdk/frametime.cpp, vsdk/debug.cpp, vsdk/unnamed_debug_stubs_0x531c10.cpp; memory.cpp and
// norlsallocpool.cpp stay C++: the allocator measurement in src/rust/notes/mem_time.md) for tools/link-build.mjs
// --rust / --rust-check. Empty without RUST_MEM_TIME. Not original code.
//
// - The public names of the ported functions, over the Rust (--rust) or over both (--rust-check).
// - The world shims mem_time_w_* the Rust calls for the clock, the waits, the critical section, the repeatable mode's
//   virtual clock, the file int of a GameTimer, the error box. In --rust they make the call.
// - --rust-check: every ported function is compared. A module lock (recursive, its own) serialises the checks, because
//   timer_get is also called from other threads (the agent thread's key commands reach key_mark).
//   * C++ first (functions that read the clock or wait: timer_init, timer_close, timer_get, read_tsc, FrameDone): the
//     C++ runs for real with its world calls recorded (the units' Win32 / host calls are #defined to the recorders
//     mem_time_cpp_* below); its state is kept, the snapshot written back; the Rust runs in replay mode: each world
//     call gets the C++'s recorded result (the clock is read once, both sides see the same values) and makes no call;
//     the two lists of world calls and the states are compared, and the C++'s state is written back.
//   * Rust first (the rest): the Rust runs in dry mode (a world call is recorded, not made), the snapshot is written
//     back, the C++ runs (its world calls recorded and made), results, states and lists are compared.
//     GameTimer::read / write: the file int is read (written) once by the glue; the C++ side is the body's
//     SetTimeout(int) (write_int(GetRemainingTime())). DebugError: the C++ never returns; the comparison is made in
//     its exit recorder, before the real exit.
#if defined(RUST_MEM_TIME) && !defined(RUST_MEM_TIME_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/debug.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/gr.h"
#include "summoner/summoner.h"
#include "experimental/experimental.h"
#include "engine/rust/mem_time_rust.h"
#define RG_SNAP_BYTES 1024
#include "engine/rust/rust_glue.h"

static const char *const fn_names[MT_F_COUNT] = {
    "timer_close", "timer_init", "timer_get", "read_tsc",
    "UpdateTicker", "IncrementPauseCounter", "DecrementPauseCounter",
    "GameTimer::reset", "GameTimer::SetTimeout", "GameTimer::SetRandomTimeout", "GameTimer::invalidate",
    "GameTimer::elapsed", "GameTimer::GetRemainingTime", "GameTimer::GetElapsedTime", "GameTimer::valid",
    "GameTimer::read", "GameTimer::write",
    "RealtimeTimer::reset", "RealtimeTimer::SetTimeout", "RealtimeTimer::SetRandomTimeout", "RealtimeTimer::invalidate",
    "RealtimeTimer::elapsed", "RealtimeTimer::GetRemainingTime", "RealtimeTimer::GetElapsedTime", "RealtimeTimer::valid",
    "frametime_initialize", "FrameDone", "frametime_set_limits", "frametime_restore_limits",
    "increase_animation_pause_counter", "decrease_animation_pause_counter",
    "debug_error_deactivate_gr", "DebugError",
    "debug_noop_frame_end", "debug_noop_cleanup", "debug_noop_disp_rate",
};
RG_COUNTERS(MT_F_COUNT);
RG_MODULE(M, "mem_time", MT_F_COUNT, fn_names, rs_mem_time_counters, NULL);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_MEM_TIME_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_extra(char *buf, size_t n)
{
    _snprintf(buf, n, "; DebugError texts cut: %llu", rs_mem_time_counters[MT_C_TEXT_OVERFLOW]);
    buf[n - 1] = 0;
}
static void report_at_exit()
{
    char extra[96];
    report_extra(extra, sizeof extra);
    rg_report(&M, &fmt, check, "at exit", extra);
}
void rust_mem_time_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust mem_time: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2) {
        char extra[96];
        report_extra(extra, sizeof extra);
        rg_report(&M, &fmt, check, "5 s", extra);
    }
}
void rust_mem_time_level_loaded() {}

// ---- The recorder of world calls (used in --rust-check only) ---------------------------------------------------------
enum {
    K_QPC, K_QPF, K_ENTER, K_LEAVE, K_INITCS, K_DELCS, K_SLEEP, K_ATEXIT, K_RDTSC, K_CLOCK_ON, K_REPRO_TIMER,
    K_FRAME_DONE, K_TIMER_WAIT, K_WAIT_US, K_GR_DEACTIVATE, K_MSGBOX, K_EXIT, K_READ_INT, K_WRITE_INT, K_RAND_UNUSED
};
static const char *const k_names[] = { "QueryPerformanceCounter", "QueryPerformanceFrequency", "EnterCriticalSection",
                                       "LeaveCriticalSection", "InitializeCriticalSection", "DeleteCriticalSection",
                                       "Sleep", "atexit", "rdtsc", "exp_repro_clock_on", "exp_repro_timer_get",
                                       "exp_repro_frame_done", "timer_wait", "frametime_wait_us", "gr_deactivate",
                                       "MessageBoxA", "exit", "File::read_int", "File::write_int", "?" };
struct rec_entry {
    int kind;
    int res2;                 // a second result (exp_repro_frame_done's ms)
    long long arg, arg2;      // compared
    long long res;            // the world's answer (not compared)
};
#define REC_MAX 131072        // FrameDone's limiter yields in a loop: about 5 calls per microsecond-long turn
struct rec_list {
    rec_entry e[REC_MAX];
    int n;
    int overflow;
};
enum { RM_OFF, RM_REAL, RM_REPLAY, RM_DRY };
static rec_list rec[2];       // [0] the first side's calls, [1] the second side's
static int rec_mode = RM_OFF; // the current side's mode
static int rec_side;
static DWORD rec_thread;

static inline bool rec_on() { return check && rec_mode != RM_OFF && GetCurrentThreadId() == rec_thread; }
static int cur_fn;            // the function being compared (for the runaway stop below)
static rec_entry *rec_push(int kind, long long arg, long long arg2)
{
    rec_list &l = rec[rec_side];
    if (l.n >= REC_MAX) {
        l.overflow++;
        // The Rust in replay ran far past the C++'s calls without returning: a loop on the clock whose end the
        // replay cannot give (the G1 limiter with a wrong target). Count the difference and end the program with
        // the report rather than hang.
        if (check && rec_mode == RM_REPLAY && rec_side == 1 && l.overflow == 1 && rec[0].n < REC_MAX) {
            M.diffs[cur_fn]++;
            exp_log("rust mem_time: %s differs (#%llu of %llu compared calls): the Rust made %d world calls against the "
                    "C++'s %d and did not return (a clock loop that does not end); stopping",
                    fn_names[cur_fn], M.diffs[cur_fn], M.checks[cur_fn], REC_MAX, rec[0].n);
            rec_mode = RM_OFF;
            exit(3);
        }
        static rec_entry spare;
        spare.kind = kind;
        return &spare;
    }
    rec_entry &e = l.e[l.n++];
    e.kind = kind;
    e.arg = arg;
    e.arg2 = arg2;
    e.res = 0;
    e.res2 = 0;
    return &e;
}
// Replay: the first side's entry at the position of this call, if it is the same call; else NULL.
static const rec_entry *rec_replayed(int kind, long long arg, long long arg2)
{
    int i = rec[1].n - 1;     // this call was just pushed
    if (i < 0 || i >= rec[0].n || rec[0].overflow || rec[1].overflow)
        return NULL;          // (a full list has no answer: a clock read then reads the real clock, see CLOCK_MISS)
    const rec_entry &e = rec[0].e[i];
    return e.kind == kind && e.arg == arg && e.arg2 == arg2 ? &e : NULL;
}
static void rec_start(int mode)
{
    rec[0].n = rec[1].n = 0;
    rec[0].overflow = rec[1].overflow = 0;
    rec_side = 0;
    rec_mode = mode;
    rec_thread = GetCurrentThreadId();
}
static void rec_second(int mode)
{
    rec_side = 1;
    rec_mode = mode;
}
// Ends the recording and notes the first difference of the two lists. first_is_rust: names the sides.
static void rec_stop(rg_check *c, bool first_is_rust)
{
    rec_mode = RM_OFF;
    const rec_list &a = rec[0], &b = rec[1];
    const char *na = first_is_rust ? "rs" : "cpp", *nb = first_is_rust ? "cpp" : "rs";
    if (a.overflow || b.overflow)
        rg_note(c, " world calls: recorder full (%d / %d over %d);", a.overflow, b.overflow, REC_MAX);
    int n = a.n < b.n ? a.n : b.n;
    for (int i = 0; i < n; i++) {
        const rec_entry &x = a.e[i], &y = b.e[i];
        if (x.kind != y.kind || x.arg != y.arg || x.arg2 != y.arg2) {
            rg_note(c, " world call %d: %s %s(%lld,%lld) %s %s(%lld,%lld);", i, na, k_names[x.kind], x.arg, x.arg2, nb,
                    k_names[y.kind], y.arg, y.arg2);
            return;
        }
    }
    if (a.n != b.n)
        rg_note(c, " world calls: %s %d %s %d (next %s);", na, a.n, nb, b.n,
                k_names[a.n > b.n ? a.e[n].kind : b.e[n].kind]);
}

// The recorder's state as text (the difftest's watchdog prints it when a call does not return).
extern "C" void mem_time_debug_dump(char *buf, int n)
{
    int k = _snprintf(buf, (size_t)n, "mode %d side %d; first side %d calls, second %d;", rec_mode, rec_side, rec[0].n, rec[1].n);
    for (int s = 0; s < 2 && k > 0 && k < n; s++) {
        int from = rec[s].n > 6 ? rec[s].n - 6 : 0;
        for (int i = from; i < rec[s].n && k > 0 && k < n; i++)
            k += _snprintf(buf + k, (size_t)(n - k), " [%d] %d:%s(%lld,%lld)=%lld", s, i, k_names[rec[s].e[i].kind], rec[s].e[i].arg,
                           rec[s].e[i].arg2, rec[s].e[i].res);
    }
    buf[n - 1] = 0;
}

// ---- The module lock (--rust-check): recursive, usable before any static initialiser ran -------------------------------
static SRWLOCK mt_srw = SRWLOCK_INIT;
static volatile DWORD mt_owner;
static int mt_count;
struct mt_guard {
    bool on;
    mt_guard() : on(check)
    {
        if (!on)
            return;
        DWORD me = GetCurrentThreadId();
        if (mt_owner == me) {
            mt_count++;
            return;
        }
        AcquireSRWLockExclusive(&mt_srw);
        mt_owner = me;
        mt_count = 1;
    }
    ~mt_guard()
    {
        if (on && --mt_count == 0) {
            mt_owner = 0;
            ReleaseSRWLockExclusive(&mt_srw);
        }
    }
};

// ---- The world shims the Rust calls ------------------------------------------------------------------------------------
// In --rust (and --rust-check outside a recording) they make the call. In a recording: RM_REPLAY gives the first side's
// recorded answer and makes no call; RM_DRY records and makes no call (the answer is 0); RM_REAL records and makes it.
#define MT_SHIM_BEGIN(kind, a, a2)                                                                                     \
    rec_entry *re_ = NULL;                                                                                             \
    const rec_entry *rp_ = NULL;                                                                                       \
    bool real_ = true;                                                                                                 \
    if (rec_on()) {                                                                                                    \
        re_ = rec_push(kind, (long long)(a), (long long)(a2));                                                         \
        if (rec_mode == RM_REPLAY) {                                                                                   \
            rp_ = rec_replayed(kind, (long long)(a), (long long)(a2));                                                 \
            real_ = false;                                                                                             \
        } else if (rec_mode == RM_DRY)                                                                                 \
            real_ = false;                                                                                             \
    }
// A clock read the replay has no answer for (the Rust left the C++'s sequence of world calls: already a difference in
// the lists): the real clock is read, so a Rust loop that waits on the clock (the G1 limiter) still ends.
#define CLOCK_MISS (re_ && rec_mode == RM_REPLAY && !rp_)
extern "C" {
int mem_time_w_clock_on()
{
    MT_SHIM_BEGIN(K_CLOCK_ON, 0, 0);
    int r = real_ || CLOCK_MISS ? exp_repro_clock_on() : rp_ ? (int)rp_->res : 0;
    if (re_)
        re_->res = r;
    return r;
}
int mem_time_w_repro_timer_get(int scale)
{
    MT_SHIM_BEGIN(K_REPRO_TIMER, scale, 0);
    int r = real_ || CLOCK_MISS ? exp_repro_timer_get(scale) : rp_ ? (int)rp_->res : 0;
    if (re_)
        re_->res = r;
    return r;
}
long long mem_time_w_qpc()
{
    MT_SHIM_BEGIN(K_QPC, 0, 0);
    LARGE_INTEGER x;
    x.QuadPart = 0;
    if (real_ || CLOCK_MISS)
        QueryPerformanceCounter(&x);
    else if (rp_)
        x.QuadPart = rp_->res;
    if (re_)
        re_->res = x.QuadPart;
    return x.QuadPart;
}
long long mem_time_w_qpf()
{
    MT_SHIM_BEGIN(K_QPF, 0, 0);
    LARGE_INTEGER x;
    x.QuadPart = 0;
    if (real_)
        QueryPerformanceFrequency(&x);
    else if (rp_)
        x.QuadPart = rp_->res;
    if (re_)
        re_->res = x.QuadPart;
    return x.QuadPart;
}
void mem_time_w_enter()
{
    MT_SHIM_BEGIN(K_ENTER, 0, 0);
    if (real_)
        EnterCriticalSection(mem_time_timer_d.lock);
}
void mem_time_w_leave()
{
    MT_SHIM_BEGIN(K_LEAVE, 0, 0);
    if (real_)
        LeaveCriticalSection(mem_time_timer_d.lock);
}
void mem_time_w_init_cs()
{
    MT_SHIM_BEGIN(K_INITCS, 0, 0);
    if (real_)
        InitializeCriticalSection(mem_time_timer_d.lock);
}
void mem_time_w_delete_cs()
{
    MT_SHIM_BEGIN(K_DELCS, 0, 0);
    if (real_)
        DeleteCriticalSection(mem_time_timer_d.lock);
}
void mem_time_w_sleep(int ms)
{
    MT_SHIM_BEGIN(K_SLEEP, ms, 0);
    if (real_)
        Sleep((DWORD)ms);
}
void mem_time_w_atexit_timer_close()
{
    MT_SHIM_BEGIN(K_ATEXIT, 0, 0);
    if (real_)
        atexit(timer_close);
}
int mem_time_w_rdtsc()
{
    MT_SHIM_BEGIN(K_RDTSC, 0, 0);
    int r = real_ || CLOCK_MISS ? (int)(unsigned int)__builtin_ia32_rdtsc() : rp_ ? (int)rp_->res : 0;
    if (re_)
        re_->res = r;
    return r;
}
bool mem_time_w_frame_done(float reported, int *ms)
{
    unsigned bits;
    memcpy(&bits, &reported, 4);
    MT_SHIM_BEGIN(K_FRAME_DONE, bits, 0);
    bool r = false;
    if (real_)
        r = exp_repro_frame_done(reported, ms);
    else if (rp_) {
        r = rp_->res != 0;
        *ms = rp_->res2;    // exp_repro_frame_done writes *ms only when it returns true; the replay gives what it wrote
    }
    if (re_) {
        re_->res = r;
        re_->res2 = *ms;
    }
    return r;
}
#ifndef RUST_MEM_TIME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void mem_time_w_timer_wait(int ms)
{
    MT_SHIM_BEGIN(K_TIMER_WAIT, ms, 0);
    if (real_)
        timer_wait(ms);
}
void mem_time_w_wait_us(int us)
{
    MT_SHIM_BEGIN(K_WAIT_US, us, 0);
    if (real_)
        mem_time_frametime_wait_us(us);
}
void mem_time_w_gr_deactivate()
{
    MT_SHIM_BEGIN(K_GR_DEACTIVATE, 0, 0);
    if (real_)
        gr_deactivate();
}
#endif
static unsigned text_hash(const char *s)
{
    unsigned h = 2166136261u;
    for (; s && *s; s++)
        h = (h ^ (unsigned char)*s) * 16777619u;
    return h;
}
void mem_time_w_messagebox(const char *text)
{
    MT_SHIM_BEGIN(K_MSGBOX, text_hash(text), MB_TASKMODAL | MB_SETFOREGROUND);
    if (real_)
        MessageBoxA(NULL, text, "Error!", MB_TASKMODAL | MB_SETFOREGROUND);
}
void mem_time_w_exit(int code)
{
    MT_SHIM_BEGIN(K_EXIT, code, 0);
    if (real_)
        exit(code);
}
#ifndef RUST_MEM_TIME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int mem_time_w_read_int(File *f)
{
    MT_SHIM_BEGIN(K_READ_INT, (long long)(size_t)f, 0);
    int r = real_ ? f->read_int(0, 0) : rp_ ? (int)rp_->res : 0;
    if (re_)
        re_->res = r;
    return r;
}
void mem_time_w_write_int(File *f, int v)
{
    MT_SHIM_BEGIN(K_WRITE_INT, (long long)(size_t)f, v);
    if (real_)
        f->write_int(v);
}
int mem_time_w_rand() { return rand(); }
#endif
}

// ---- The recorders of the C++ side's world calls (the units' #defines under RUST_MEM_TIME_CHECK) ------------------------
#ifdef RUST_MEM_TIME_CHECK
static rg_check *debug_error_check;   // DebugError's comparison, finished in the exit recorder
extern "C" {
BOOL WINAPI mem_time_cpp_qpc(LARGE_INTEGER *x)
{
    BOOL r = QueryPerformanceCounter(x);
    if (rec_on())
        rec_push(K_QPC, 0, 0)->res = x->QuadPart;
    return r;
}
BOOL WINAPI mem_time_cpp_qpf(LARGE_INTEGER *x)
{
    BOOL r = QueryPerformanceFrequency(x);
    if (rec_on())
        rec_push(K_QPF, 0, 0)->res = x->QuadPart;
    return r;
}
void WINAPI mem_time_cpp_enter(CRITICAL_SECTION *cs)
{
    if (rec_on())
        rec_push(K_ENTER, cs != mem_time_timer_d.lock, 0);
    EnterCriticalSection(cs);
}
void WINAPI mem_time_cpp_leave(CRITICAL_SECTION *cs)
{
    if (rec_on())
        rec_push(K_LEAVE, cs != mem_time_timer_d.lock, 0);
    LeaveCriticalSection(cs);
}
void WINAPI mem_time_cpp_init_cs(CRITICAL_SECTION *cs)
{
    if (rec_on())
        rec_push(K_INITCS, cs != mem_time_timer_d.lock, 0);
    InitializeCriticalSection(cs);
}
void WINAPI mem_time_cpp_delete_cs(CRITICAL_SECTION *cs)
{
    if (rec_on())
        rec_push(K_DELCS, cs != mem_time_timer_d.lock, 0);
    DeleteCriticalSection(cs);
}
void WINAPI mem_time_cpp_sleep(DWORD ms)
{
    if (rec_on())
        rec_push(K_SLEEP, (long long)ms, 0);
    Sleep(ms);
}
int mem_time_cpp_atexit(void (*fn)())
{
    if (rec_on())
        rec_push(K_ATEXIT, fn != timer_close, 0);
    return atexit(fn);
}
int mem_time_cpp_rdtsc()
{
    int r = (int)(unsigned int)__builtin_ia32_rdtsc();
    if (rec_on())
        rec_push(K_RDTSC, 0, 0)->res = r;
    return r;
}
int mem_time_cpp_clock_on()
{
    int r = exp_repro_clock_on();
    if (rec_on())
        rec_push(K_CLOCK_ON, 0, 0)->res = r;
    return r;
}
int mem_time_cpp_repro_timer_get(int scale)
{
    int r = exp_repro_timer_get(scale);
    if (rec_on())
        rec_push(K_REPRO_TIMER, scale, 0)->res = r;
    return r;
}
bool mem_time_cpp_frame_done(float reported, int *ms)
{
    rec_entry *e = NULL;
    if (rec_on()) {
        unsigned bits;
        memcpy(&bits, &reported, 4);
        e = rec_push(K_FRAME_DONE, bits, 0);
    }
    bool r = exp_repro_frame_done(reported, ms);
    if (e) {
        e->res = r;
        e->res2 = *ms;
    }
    return r;
}
void mem_time_cpp_timer_wait(int ms)
{
    if (rec_on())
        rec_push(K_TIMER_WAIT, ms, 0);
    timer_wait(ms);
}
void mem_time_cpp_wait_us(int us)
{
    if (rec_on())
        rec_push(K_WAIT_US, us, 0);
    mem_time_frametime_wait_us(us);
}
void mem_time_cpp_gr_deactivate()
{
    if (rec_on())
        rec_push(K_GR_DEACTIVATE, 0, 0);
    gr_deactivate();
}
int WINAPI mem_time_cpp_messagebox(HWND w, const char *text, const char *caption, UINT type)
{
    if (rec_on())
        rec_push(K_MSGBOX, text_hash(text) ^ (caption && strcmp(caption, "Error!") ? 1u : 0u), type);
    return MessageBoxA(w, text, caption, type);
}
void mem_time_cpp_exit(int code)
{
    if (rec_on()) {
        rec_push(K_EXIT, code, 0);
        if (debug_error_check) {
            rg_check *c = debug_error_check;
            debug_error_check = NULL;
            rec_stop(c, true);
            if (rg_end(c))
                rg_log_diff(c, "compared calls):%s", c->why);
        }
    }
    exit(code);
}
}
#endif

// ---- The public names -------------------------------------------------------------------------------------------------
#ifndef RUST_MEM_TIME_CHECK

void timer_close() { rs_mem_time_timer_close(); }
void timer_init() { rs_mem_time_timer_init(); }
int timer_get(int scale) { return rs_mem_time_timer_get(scale); }
int read_tsc() { return rs_mem_time_read_tsc(); }
void UpdateTicker(int ms) { rs_mem_time_UpdateTicker(ms); }
void IncrementPauseCounter() { rs_mem_time_IncrementPauseCounter(); }
void DecrementPauseCounter() { rs_mem_time_DecrementPauseCounter(); }
void GameTimer::reset() { rs_mem_time_gt_reset(&value); }
void GameTimer::SetTimeout(int ms) { rs_mem_time_gt_SetTimeout(&value, ms); }
void GameTimer::SetRandomTimeout(int min_ms, int max_ms) { rs_mem_time_gt_SetRandomTimeout(&value, min_ms, max_ms); }
void GameTimer::invalidate() { rs_mem_time_gt_invalidate(&value); }
bool GameTimer::elapsed() { return rs_mem_time_gt_elapsed(&value); }
int GameTimer::GetRemainingTime() { return rs_mem_time_gt_GetRemainingTime(&value); }
int GameTimer::GetElapsedTime() { return rs_mem_time_gt_GetElapsedTime(&value); }
bool GameTimer::valid() { return rs_mem_time_gt_valid(&value); }
void GameTimer::read(File *f) { rs_mem_time_gt_read(&value, f); }
void GameTimer::write(File *f) { rs_mem_time_gt_write(&value, f); }
void RealtimeTimer::reset() { rs_mem_time_rt_reset(&value); }
void RealtimeTimer::SetTimeout(int ms) { rs_mem_time_rt_SetTimeout(&value, ms); }
void RealtimeTimer::SetRandomTimeout(int min_ms, int max_ms) { rs_mem_time_rt_SetRandomTimeout(&value, min_ms, max_ms); }
void RealtimeTimer::invalidate() { rs_mem_time_rt_invalidate(&value); }
bool RealtimeTimer::elapsed() { return rs_mem_time_rt_elapsed(&value); }
int RealtimeTimer::GetRemainingTime() { return rs_mem_time_rt_GetRemainingTime(&value); }
int RealtimeTimer::GetElapsedTime() { return rs_mem_time_rt_GetElapsedTime(&value); }
bool RealtimeTimer::valid() { return rs_mem_time_rt_valid(&value); }
void frametime_initialize() { rs_mem_time_frametime_initialize(); }
void FrameDone() { rs_mem_time_FrameDone(); }
void frametime_set_limits(float a, float b) { rs_mem_time_frametime_set_limits(a, b); }
void frametime_restore_limits() { rs_mem_time_frametime_restore_limits(); }
void increase_animation_pause_counter() { rs_mem_time_increase_animation_pause_counter(); }
void decrease_animation_pause_counter() { rs_mem_time_decrease_animation_pause_counter(); }
void debug_error_deactivate_gr() { rs_mem_time_debug_error_deactivate_gr(); }
void DebugError(const char *file, int line, const char *msg) { rs_mem_time_DebugError(file, line, msg); }
void debug_noop_frame_end(int a, int b, int c) { rs_mem_time_debug_noop_frame_end(a, b, c); }
void debug_noop_cleanup() { rs_mem_time_debug_noop_cleanup(); }
void debug_noop_disp_rate(int a, const char *name, unsigned char display) { rs_mem_time_debug_noop_disp_rate(a, name, display); }

#else // RUST_MEM_TIME_CHECK

static rg_snapshot snap;

static void snap_timer(rg_snapshot *s)
{
    rg_snap_add(s, "timer_qpc_last", mem_time_timer_d.qpc_last, 8);
    rg_snap_add(s, "timer_tsc_ticks", mem_time_timer_d.tsc_ticks, 4);
    rg_snap_add(s, "timer_qpc_base", mem_time_timer_d.qpc_base, 8);
    rg_snap_add(s, "timer_initialized", mem_time_timer_d.initialized, 1);
    rg_snap_add(s, "timer_qpc_freq_low32", mem_time_timer_d.freq_low32, 4);
    rg_snap_add(s, "timer_qpc_shift", mem_time_timer_d.qpc_shift, 4);
}
static void snap_tickers(rg_snapshot *s)
{
    rg_snap_add(s, "Timestamp_ticker", mem_time_ts_d.ticker, 4);
    rg_snap_add(s, "Timestamp_realtime_ticker", mem_time_ts_d.realtime, 4);
    rg_snap_add(s, "Timestamp_paused", mem_time_ts_d.paused, 4);
}
static void snap_frametime(rg_snapshot *s)
{
    const mem_time_ft_data &d = mem_time_ft_d;
    rg_snap_add(s, "actual_frametime", d.actual, 4);
    rg_snap_add(s, "reported_frametime", d.reported, 4);
    rg_snap_add(s, "fps", d.fps, 4);
    rg_snap_add(s, "frametime_divisor", d.divisor, 4);
    rg_snap_add(s, "min_reported_frametime", d.min, 4);
    rg_snap_add(s, "max_reported_frametime", d.max, 4);
    rg_snap_add(s, "frametime_history_index", d.history_index, 4);
    rg_snap_add(s, "frametime_history", d.history, 16 * 4);
    rg_snap_add(s, "frametime_saved_min", d.saved_min, 4);
    rg_snap_add(s, "frametime_saved_max", d.saved_max, 4);
    rg_snap_add(s, "frames_rendered", d.frames_rendered, 4);
    rg_snap_add(s, "milliseconds_unpaused", d.ms_unpaused, 4);
    rg_snap_add(s, "previous_done_time", d.previous_done_time, 4);
    rg_snap_add(s, "total_history_frametime", d.total_history, 4);
    rg_snap_add(s, "Frametime_initialized", d.initialized, 1);
    rg_snap_add(s, "Frametime_paused", d.paused, 4);
    rg_snap_add(s, "Animation_timer_paused", d.anim_paused, 4);
    rg_snap_add(s, "frametime_ms_carry", d.ms_carry, 4);
}

// One comparison, C++ first (the clock and the waits): begin, add ranges, cf_cpp(), <C++>, cf_rust(), <Rust>, cf_end().
static void cf_cpp() { rg_snap_save(&snap); rec_start(RM_REAL); }
static void cf_rust(int f)
{
    rg_snap_mid(&snap);
    M.cpp[f]++;
    rec_second(RM_REPLAY);
}
static void cf_end(rg_check *c)
{
    rec_stop(c, false);
    rg_snap_compare(&snap, c, false);
    rg_snap_copy_in(&snap, snap.first);    // the game goes on with the C++'s state
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}
// Rust first (everything else): begin, add ranges, rf_rust(), <Rust>, rf_cpp(), <C++>, rf_end().
static void rf_rust(bool with_rand)
{
    if (with_rand)
        rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rec_start(RM_DRY);
}
static void rf_cpp(int f)
{
    rg_snap_mid(&snap);
    M.cpp[f]++;
    rec_second(RM_REAL);
}
static void rf_end(rg_check *c)
{
    rec_stop(c, true);
    rg_snap_compare(&snap, c, true);
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}
#define BEGIN(f, cpp_expr)                                                                                             \
    mt_guard g_;                                                                                                       \
    RG_NESTED(&M, f, cpp_expr);                                                                                        \
    rg_check c;                                                                                                        \
    rg_begin(&c, &M, f);                                                                                               \
    cur_fn = f;                                                                                                        \
    rg_snap_clear(&snap)

// timer.cpp
void timer_close()
{
    BEGIN(MT_F_TIMER_CLOSE, cpp_timer_close());
    snap_timer(&snap);
    cf_cpp();
    cpp_timer_close();
    cf_rust(MT_F_TIMER_CLOSE);
    rs_mem_time_timer_close();
    cf_end(&c);
}
void timer_init()
{
    BEGIN(MT_F_TIMER_INIT, cpp_timer_init());
    snap_timer(&snap);
    cf_cpp();
    cpp_timer_init();
    cf_rust(MT_F_TIMER_INIT);
    rs_mem_time_timer_init();
    cf_end(&c);
}
int timer_get(int scale)
{
    BEGIN(MT_F_TIMER_GET, cpp_timer_get(scale));
    snap_timer(&snap);
    cf_cpp();
    int k = cpp_timer_get(scale);
    cf_rust(MT_F_TIMER_GET);
    int r = rs_mem_time_timer_get(scale);
    rg_ck_i(&c, "result", r, k);
    cf_end(&c);
    return k;
}
int read_tsc()
{
    BEGIN(MT_F_READ_TSC, cpp_read_tsc());
    cf_cpp();
    int k = cpp_read_tsc();
    cf_rust(MT_F_READ_TSC);
    int r = rs_mem_time_read_tsc();
    rg_ck_i(&c, "result", r, k);
    cf_end(&c);
    return k;
}

// timestamp.cpp
void UpdateTicker(int ms)
{
    BEGIN(MT_F_UPDATE_TICKER, cpp_UpdateTicker(ms));
    snap_tickers(&snap);
    rf_rust(false);
    rs_mem_time_UpdateTicker(ms);
    rf_cpp(MT_F_UPDATE_TICKER);
    cpp_UpdateTicker(ms);
    rf_end(&c);
}
void IncrementPauseCounter()
{
    BEGIN(MT_F_INC_PAUSE, cpp_IncrementPauseCounter());
    snap_tickers(&snap);
    rf_rust(false);
    rs_mem_time_IncrementPauseCounter();
    rf_cpp(MT_F_INC_PAUSE);
    cpp_IncrementPauseCounter();
    rf_end(&c);
}
void DecrementPauseCounter()
{
    BEGIN(MT_F_DEC_PAUSE, cpp_DecrementPauseCounter());
    snap_tickers(&snap);
    rf_rust(false);
    rs_mem_time_DecrementPauseCounter();
    rf_cpp(MT_F_DEC_PAUSE);
    cpp_DecrementPauseCounter();
    rf_end(&c);
}

// The timers: the value and the tickers; SetRandomTimeout draws rand.
#define TIMER_VOID(Cls, Ref, f, rsname, cppcall, rscall, rnd)                                                          \
    {                                                                                                                  \
        BEGIN(f, RG_CPP_REF(Ref, this)->cppcall);                                                                      \
        RG_SNAP_VAR(&snap, value);                                                                                     \
        snap_tickers(&snap);                                                                                           \
        rf_rust(rnd);                                                                                                  \
        rscall;                                                                                                        \
        rf_cpp(f);                                                                                                     \
        RG_CPP_REF(Ref, this)->cppcall;                                                                                \
        rf_end(&c);                                                                                                    \
    }
#define TIMER_RET(T, Ref, f, cppcall, rscall)                                                                          \
    {                                                                                                                  \
        BEGIN(f, RG_CPP_REF(Ref, this)->cppcall);                                                                      \
        RG_SNAP_VAR(&snap, value);                                                                                     \
        snap_tickers(&snap);                                                                                           \
        rf_rust(false);                                                                                                \
        T r = rscall;                                                                                                  \
        rf_cpp(f);                                                                                                     \
        T k = RG_CPP_REF(Ref, this)->cppcall;                                                                          \
        rg_ck_i(&c, "result", (long long)r, (long long)k);                                                             \
        rf_end(&c);                                                                                                    \
        return k;                                                                                                      \
    }

void GameTimer::reset() TIMER_VOID(GameTimer, GameTimer_mt_cpp, MT_F_GT_RESET, _, cpp_reset(), rs_mem_time_gt_reset(&value), false)
void GameTimer::SetTimeout(int ms)
    TIMER_VOID(GameTimer, GameTimer_mt_cpp, MT_F_GT_SET_TIMEOUT, _, cpp_SetTimeout(ms), rs_mem_time_gt_SetTimeout(&value, ms), false)
void GameTimer::SetRandomTimeout(int min_ms, int max_ms)
    TIMER_VOID(GameTimer, GameTimer_mt_cpp, MT_F_GT_SET_RANDOM, _, cpp_SetRandomTimeout(min_ms, max_ms),
               rs_mem_time_gt_SetRandomTimeout(&value, min_ms, max_ms), true)
void GameTimer::invalidate()
    TIMER_VOID(GameTimer, GameTimer_mt_cpp, MT_F_GT_INVALIDATE, _, cpp_invalidate(), rs_mem_time_gt_invalidate(&value), false)
bool GameTimer::elapsed() TIMER_RET(bool, GameTimer_mt_cpp, MT_F_GT_ELAPSED, cpp_elapsed(), rs_mem_time_gt_elapsed(&value))
int GameTimer::GetRemainingTime()
    TIMER_RET(int, GameTimer_mt_cpp, MT_F_GT_REMAINING, cpp_GetRemainingTime(), rs_mem_time_gt_GetRemainingTime(&value))
int GameTimer::GetElapsedTime()
    TIMER_RET(int, GameTimer_mt_cpp, MT_F_GT_ELAPSED_TIME, cpp_GetElapsedTime(), rs_mem_time_gt_GetElapsedTime(&value))
bool GameTimer::valid() TIMER_RET(bool, GameTimer_mt_cpp, MT_F_GT_VALID, cpp_valid(), rs_mem_time_gt_valid(&value))
// The file int is read once (the glue); the Rust gets it through its read_int shim, the C++ side is read's body:
// SetTimeout(f->read_int(0, 0)).
void GameTimer::read(File *f)
{
    BEGIN(MT_F_GT_READ, RG_CPP_REF(GameTimer_mt_cpp, this)->cpp_read(f));
    int v = f->read_int(0, 0);
    RG_SNAP_VAR(&snap, value);
    snap_tickers(&snap);
    rg_snap_save(&snap);
    rec_start(RM_REAL);
    rec_push(K_READ_INT, (long long)(size_t)f, 0)->res = v;   // the C++'s call, made above
    rec_second(RM_REPLAY);
    rs_mem_time_gt_read(&value, f);
    rec_stop(&c, false);
    rg_snap_mid(&snap);
    M.cpp[MT_F_GT_READ]++;
    RG_CPP_REF(GameTimer_mt_cpp, this)->cpp_SetTimeout(v);
    rg_snap_compare(&snap, &c, true);
    if (rg_end(&c))
        rg_log_diff(&c, "compared calls):%s", c.why);
}
// The Rust's write in dry mode; the C++ side is write's body: f->write_int(GetRemainingTime()), made once.
void GameTimer::write(File *f)
{
    BEGIN(MT_F_GT_WRITE, RG_CPP_REF(GameTimer_mt_cpp, this)->cpp_write(f));
    RG_SNAP_VAR(&snap, value);
    snap_tickers(&snap);
    rf_rust(false);
    rs_mem_time_gt_write(&value, f);
    rf_cpp(MT_F_GT_WRITE);
    int k = RG_CPP_REF(GameTimer_mt_cpp, this)->cpp_GetRemainingTime();
    rec_push(K_WRITE_INT, (long long)(size_t)f, k);
    rec_mode = RM_OFF;
    f->write_int(k);
    rf_end(&c);
}
void RealtimeTimer::reset()
    TIMER_VOID(RealtimeTimer, RealtimeTimer_mt_cpp, MT_F_RT_RESET, _, cpp_reset(), rs_mem_time_rt_reset(&value), false)
void RealtimeTimer::SetTimeout(int ms)
    TIMER_VOID(RealtimeTimer, RealtimeTimer_mt_cpp, MT_F_RT_SET_TIMEOUT, _, cpp_SetTimeout(ms), rs_mem_time_rt_SetTimeout(&value, ms), false)
void RealtimeTimer::SetRandomTimeout(int min_ms, int max_ms)
    TIMER_VOID(RealtimeTimer, RealtimeTimer_mt_cpp, MT_F_RT_SET_RANDOM, _, cpp_SetRandomTimeout(min_ms, max_ms),
               rs_mem_time_rt_SetRandomTimeout(&value, min_ms, max_ms), true)
void RealtimeTimer::invalidate()
    TIMER_VOID(RealtimeTimer, RealtimeTimer_mt_cpp, MT_F_RT_INVALIDATE, _, cpp_invalidate(), rs_mem_time_rt_invalidate(&value), false)
bool RealtimeTimer::elapsed() TIMER_RET(bool, RealtimeTimer_mt_cpp, MT_F_RT_ELAPSED, cpp_elapsed(), rs_mem_time_rt_elapsed(&value))
int RealtimeTimer::GetRemainingTime()
    TIMER_RET(int, RealtimeTimer_mt_cpp, MT_F_RT_REMAINING, cpp_GetRemainingTime(), rs_mem_time_rt_GetRemainingTime(&value))
int RealtimeTimer::GetElapsedTime()
    TIMER_RET(int, RealtimeTimer_mt_cpp, MT_F_RT_ELAPSED_TIME, cpp_GetElapsedTime(), rs_mem_time_rt_GetElapsedTime(&value))
bool RealtimeTimer::valid() TIMER_RET(bool, RealtimeTimer_mt_cpp, MT_F_RT_VALID, cpp_valid(), rs_mem_time_rt_valid(&value))

// frametime.cpp
void frametime_initialize()
{
    BEGIN(MT_F_FT_INITIALIZE, cpp_frametime_initialize());
    snap_frametime(&snap);
    rf_rust(false);
    rs_mem_time_frametime_initialize();
    rf_cpp(MT_F_FT_INITIALIZE);
    cpp_frametime_initialize();
    rf_end(&c);
}
// C++ first: the clock (or the virtual clock's exp_repro_frame_done) and the waits happen once, on the C++ side.
void FrameDone()
{
    BEGIN(MT_F_FRAME_DONE, cpp_FrameDone());
    snap_frametime(&snap);
    snap_tickers(&snap);
    snap_timer(&snap);
    cf_cpp();
    cpp_FrameDone();
    cf_rust(MT_F_FRAME_DONE);
    rs_mem_time_FrameDone();
    cf_end(&c);
}
void frametime_set_limits(float a, float b)
{
    BEGIN(MT_F_FT_SET_LIMITS, cpp_frametime_set_limits(a, b));
    snap_frametime(&snap);
    rf_rust(false);
    rs_mem_time_frametime_set_limits(a, b);
    rf_cpp(MT_F_FT_SET_LIMITS);
    cpp_frametime_set_limits(a, b);
    rf_end(&c);
}
void frametime_restore_limits()
{
    BEGIN(MT_F_FT_RESTORE_LIMITS, cpp_frametime_restore_limits());
    snap_frametime(&snap);
    rf_rust(false);
    rs_mem_time_frametime_restore_limits();
    rf_cpp(MT_F_FT_RESTORE_LIMITS);
    cpp_frametime_restore_limits();
    rf_end(&c);
}
void increase_animation_pause_counter()
{
    BEGIN(MT_F_INC_ANIM_PAUSE, cpp_increase_animation_pause_counter());
    snap_frametime(&snap);
    rf_rust(false);
    rs_mem_time_increase_animation_pause_counter();
    rf_cpp(MT_F_INC_ANIM_PAUSE);
    cpp_increase_animation_pause_counter();
    rf_end(&c);
}
void decrease_animation_pause_counter()
{
    BEGIN(MT_F_DEC_ANIM_PAUSE, cpp_decrease_animation_pause_counter());
    snap_frametime(&snap);
    rf_rust(false);
    rs_mem_time_decrease_animation_pause_counter();
    rf_cpp(MT_F_DEC_ANIM_PAUSE);
    cpp_decrease_animation_pause_counter();
    rf_end(&c);
}

// debug.cpp
void debug_error_deactivate_gr()
{
    BEGIN(MT_F_DEBUG_DEACTIVATE_GR, cpp_debug_error_deactivate_gr());
    rf_rust(false);
    rs_mem_time_debug_error_deactivate_gr();
    rf_cpp(MT_F_DEBUG_DEACTIVATE_GR);
    cpp_debug_error_deactivate_gr();
    rf_end(&c);
}
// The Rust in dry mode (it builds the text and names the box and the exit), then the C++ for real; its exit recorder
// compares the two lists before the program ends. The lock stays held: the process is ending.
void DebugError(const char *file, int line, const char *msg)
{
    static rg_check c;
    {
        mt_guard g_;
        if (rg_nested(&M, MT_F_DEBUG_ERROR)) {
            cpp_DebugError(file, line, msg);
            return;
        }
        rg_begin(&c, &M, MT_F_DEBUG_ERROR);
        rg_snap_clear(&snap);
        rf_rust(false);
        rs_mem_time_DebugError(file, line, msg);
        rf_cpp(MT_F_DEBUG_ERROR);
        debug_error_check = &c;
        mt_count++;   // never released: the C++ ends the process
    }
    cpp_DebugError(file, line, msg);
}

// unnamed_debug_stubs_0x531c10.cpp: empty bodies; compared for their world calls (none on either side).
void debug_noop_frame_end(int a, int b, int x)
{
    BEGIN(MT_F_NOOP_FRAME_END, cpp_debug_noop_frame_end(a, b, x));
    rf_rust(false);
    rs_mem_time_debug_noop_frame_end(a, b, x);
    rf_cpp(MT_F_NOOP_FRAME_END);
    cpp_debug_noop_frame_end(a, b, x);
    rf_end(&c);
}
void debug_noop_cleanup()
{
    BEGIN(MT_F_NOOP_CLEANUP, cpp_debug_noop_cleanup());
    rf_rust(false);
    rs_mem_time_debug_noop_cleanup();
    rf_cpp(MT_F_NOOP_CLEANUP);
    cpp_debug_noop_cleanup();
    rf_end(&c);
}
void debug_noop_disp_rate(int a, const char *name, unsigned char display)
{
    BEGIN(MT_F_NOOP_DISP_RATE, cpp_debug_noop_disp_rate(a, name, display));
    rf_rust(false);
    rs_mem_time_debug_noop_disp_rate(a, name, display);
    rf_cpp(MT_F_NOOP_DISP_RATE);
    cpp_debug_noop_disp_rate(a, name, display);
    rf_end(&c);
}

#endif // RUST_MEM_TIME_CHECK

#endif // RUST_MEM_TIME
