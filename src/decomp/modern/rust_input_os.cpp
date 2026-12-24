// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module input_os (the input unit, the
// keyboard, the mouse and the os unit) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_INPUT_OS.
// Not original code. Notes: src/rust/notes/input_os.md.
//
// The data stays C++'s (the four units' globals; the harness, peek and the C++ callers read them); the Rust reads and
// writes it as extern statics with #[repr(C)] mirrors. Under RUST_INPUT_OS the units' ported bodies are cpp_<name>
// (their rename windows) and this file defines the public names: the Rust (--rust), or both (--rust-check).
//
// The world shims input_os_w_<call> (every clock read, OS call and call that can call back into the game): the Rust
// calls them in every build, the units' C++ only under RUST_INPUT_OS_CHECK (input_os_rust.h). The check (C++ first, the
// form of registry.md turned round, because the C++ must touch the real world first and the Rust cannot know a window
// handle or a message before the C++ has got it):
//   1. the snapshot of the unit state the function can write (and the caller's out-values) is saved;
//   2. the C++ runs; its world calls are made and recorded (arguments, result, out-bytes). A world call that is made
//      runs as a fresh top level: the module's depth guard is 0 inside it, so what it calls back (DispatchMessage ->
//      os_wndproc -> the handlers -> key_mark ...) is compared on its own, at its own level;
//   3. the C++'s end state is kept, the saved state written back, and the Rust runs in replay: each world call takes
//      the C++'s next record (same call and arguments, or a difference is noted), returns its result and out-bytes,
//      and makes nothing;
//   4. results, the snapshot and the two lists are compared; the C++'s end state is written back (the game goes on with
//      the C++'s).
// The context stack (one record list and one snapshot per level) carries the nesting. Calls from other threads (the
// host's hot-key thread reads os_get_main_wnd every 15 ms) run the C++ alone and are not recorded.
#if defined(RUST_INPUT_OS) && !defined(RUST_INPUT_OS_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <time.h>
#define DIRECTINPUT_VERSION 0x0700
#include <dinput.h>
#include "vsdk/os/os.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/console.h"
#include "vsdk/os/vstring.h"
#include "vsdk/gr/gr.h"
#include "vsdk/ui/ui.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/interface/interface.h"
#include "engine/camera/camera.h"
#include "levelscripts/level_scripts.h"
#include "modern/modern.h"
#include "experimental/experimental.h"
#include "engine/rust/input_os_rust.h"
#define RG_SNAP_RANGES 96
#include "engine/rust/rust_glue.h"

// The difftest (src/rust/pathfinding/src/input_os/difftest.cpp) makes the Win32 calls on a fake world.
#ifdef INPUT_OS_DIFFTEST
#define WP(name) dt_##name
extern "C" {
LONG dt_GetMessageTime();
DWORD dt_timeGetTime();
long long dt_time();
unsigned long long dt_rdtsc();
void dt_InitializeCriticalSection(CRITICAL_SECTION *);
void dt_EnterCriticalSection(CRITICAL_SECTION *);
void dt_LeaveCriticalSection(CRITICAL_SECTION *);
void dt_DeleteCriticalSection(CRITICAL_SECTION *);
BOOL dt_GetKeyboardState(BYTE *);
BOOL dt_SetKeyboardState(BYTE *);
BOOL dt_GetVersionExA(OSVERSIONINFOA *);
int dt_atexit(void (*)());
void dt_Sleep(DWORD);
HMODULE dt_GetModuleHandleA(LPCSTR);
BOOL dt_GetCursorPos(POINT *);
BOOL dt_SetCursorPos(int, int);
int dt_GetWindowTextA(HWND, LPSTR, int);
BOOL dt_PeekMessageA(MSG *, HWND, UINT, UINT, UINT);
BOOL dt_TranslateMessage(const MSG *);
LRESULT dt_DispatchMessageA(const MSG *);
HANDLE dt_OpenMutexA(DWORD, BOOL, LPCSTR);
BOOL dt_ReleaseMutex(HANDLE);
HWND dt_FindWindowA(LPCSTR, LPCSTR);
BOOL dt_SetForegroundWindow(HWND);
void dt_exit(int);
HANDLE dt_CreateMutexA(LPSECURITY_ATTRIBUTES, BOOL, LPCSTR);
DWORD dt_GetLastError();
HRESULT dt_CoInitialize(LPVOID);
DWORD dt_GetModuleFileNameA(HMODULE, LPSTR, DWORD);
BOOL dt_EnumWindows(WNDENUMPROC, LPARAM);
ATOM dt_RegisterClassExA(const WNDCLASSEXA *);
HICON dt_LoadIconA(HINSTANCE, LPCSTR);
HCURSOR dt_LoadCursorA(HINSTANCE, LPCSTR);
HWND dt_CreateWindowExA(DWORD, LPCSTR, LPCSTR, DWORD, int, int, int, int, HWND, HMENU, HINSTANCE, LPVOID);
int dt_GetSystemMetrics(int);
int dt_ShowCursor(BOOL);
BOOL dt_ClipCursor(const RECT *);
HWND dt_SetActiveWindow(HWND);
BOOL dt_SetWindowPos(HWND, HWND, int, int, int, int, UINT);
BOOL dt_SetThreadPriority(HANDLE, int);
void dt_PostQuitMessage(int);
LRESULT dt_DefWindowProcA(HWND, UINT, WPARAM, LPARAM);
BOOL dt_PostMessageA(HWND, UINT, WPARAM, LPARAM);
DWORD dt_GetPriorityClass(HANDLE);
int dt_GetThreadPriority(HANDLE);
BOOL dt_SetPriorityClass(HANDLE, DWORD);
void dt_GlobalMemoryStatus(MEMORYSTATUS *);
BOOL dt_QueryPerformanceCounter(LARGE_INTEGER *);
BOOL dt_QueryPerformanceFrequency(LARGE_INTEGER *);
HRESULT dt_DirectInputCreateA(HINSTANCE, DWORD, LPDIRECTINPUT *, LPUNKNOWN);
}
#else
#define WP(name) name
static long long WP_time() { return (long long)time(NULL); }
static unsigned long long WP_rdtsc() { return __builtin_ia32_rdtsc(); }
#endif

// ---- The units' data (the declarations the headers lack) --------------------------------------------------------------
struct key_tables;                       // vsdk/unnamed_key_0x5093a0.cpp (0x1468 bytes, D14001)
extern key_tables key_tab;
extern bool key_repeat_enabled;
extern int key_last_released, key_last_pressed, key_layout;
extern bool key_down_state[256];
extern unsigned int key_last_event_time;
extern bool key_inited, key_numlock_restore, key_numlock_fix_enabled, key_debug_modifier;
extern LPDIRECTINPUT mouse_dinput;
extern LPDIRECTINPUTDEVICE mouse_di_device;
extern char os_mutex_name[0x80];
extern os_msg_handler os_msg_handlers[32];
extern char os_window_title[0x80];
extern char os_window_class[0x88];
extern int os_prev_instance_found;
extern HANDLE os_instance_mutex;
extern int os_inited, os_num_msg_handlers;
extern HANDLE os_main_thread;
extern bool player_mouse_held, camera_edge_mouse_held, camera_edge_turn_blocked;
static const size_t KEY_TABLES_SIZE = 0x1468;

// ---- The module ----------------------------------------------------------------------------------------------------
static const char *const fn_names[IO_COUNT] = {
    "cmd_slew", "input_drain_events", "player_input_frame", "player_read_mouse_input", "camera_process_input",
    "camera_key_yaw", "camera_key_zoom", "camera_key_extra_axis", "slew_set_enabled",
    "key_mark", "key_remap_layout", "key_numlock_off", "key_on_keydown", "key_on_keyup", "key_init", "key_close",
    "key_numlock_on", "key_msg_handler", "key_numlock_fix", "key_numlock_is_on", "key_flush", "key_down_time",
    "key_to_ascii", "key_inkey", "key_get_press_count", "key_queue_not_empty", "key_is_down",
    "mouse_update", "mouse_set_pos", "mouse_di_read", "mouse_init", "mouse_di_init", "mouse_msg_handler",
    "mouse_close", "mouse_di_close", "mouse_flush", "mouse_mark_button", "mouse_clear_clicks", "mouse_get_pos",
    "mouse_move_to", "mouse_is_down", "mouse_was_double_clicked", "mouse_time_since_press", "mouse_was_pressed",
    "mouse_was_released", "mouse_get_delta", "clamp_int",
    "os_find_window_callback", "timer_wait", "os_get_main_wnd", "os_foreground", "os_add_msg_handler", "os_poll",
    "os_pump_messages", "os_init", "os_find_previous_instance", "os_init_window", "os_create_window", "os_wndproc",
    "os_atexit_nop", "os_close_main_window", "os_seed_random", "cpu_read_tsc", "cpu_identify", "PrintSystemInfo",
};
// 1 = compared in --rust-check; 0 = trace-only (input_os.md, "Check forms").
static const unsigned char fn_checked[IO_COUNT] = {
    1, 0, 0, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0,
};
RG_COUNTERS(IO_COUNT);
RG_MODULE(M, "input_os", IO_COUNT, fn_names, rs_input_os_counters, fn_checked);

// ---- The world log: one context per level ------------------------------------------------------------------------------
enum { WL_OFF, WL_REC, WL_REPLAY };
enum {
    K_timer_get, K_GetMessageTime, K_timeGetTime, K_time, K_rdtsc, K_InitCS, K_EnterCS, K_LeaveCS, K_DeleteCS,
    K_GetKeyboardState, K_SetKeyboardState, K_GetVersionExA, K_atexit, K_Sleep, K_GetModuleHandleA, K_GetCursorPos,
    K_screen_to_client, K_client_to_screen, K_SetCursorPos, K_GetWindowTextA, K_PeekMessageA, K_TranslateMessage,
    K_DispatchMessageA, K_OpenMutexA, K_ReleaseMutex, K_FindWindowA, K_SetForegroundWindow, K_exit, K_CreateMutexA,
    K_GetLastError, K_CoInitialize, K_GetModuleFileNameA, K_EnumWindows, K_RegisterClassExA, K_LoadIconA,
    K_LoadCursorA, K_CreateWindowExA, K_GetSystemMetrics, K_ShowCursor, K_ClipCursor, K_SetActiveWindow,
    K_SetWindowPos, K_SetThreadPriority, K_PostQuitMessage, K_DefWindowProcA, K_window_activate, K_PostMessageA,
    K_srand, K_rand, K_GetPriorityClass, K_GetThreadPriority, K_SetPriorityClass, K_GlobalMemoryStatus,
    K_QueryPerformanceCounter, K_QueryPerformanceFrequency, K_movement_init, K_TextBuffer_printf, K_handler, K_mouse_button, K_COUNT
};
static const char *const k_names[K_COUNT] = {
    "timer_get", "GetMessageTime", "timeGetTime", "time", "rdtsc", "InitializeCriticalSection", "EnterCriticalSection",
    "LeaveCriticalSection", "DeleteCriticalSection", "GetKeyboardState", "SetKeyboardState", "GetVersionExA", "atexit",
    "Sleep", "GetModuleHandleA", "GetCursorPos", "screen_to_client", "client_to_screen", "SetCursorPos",
    "GetWindowTextA", "PeekMessageA", "TranslateMessage", "DispatchMessageA", "OpenMutexA", "ReleaseMutex",
    "FindWindowA", "SetForegroundWindow", "exit", "CreateMutexA", "GetLastError", "CoInitialize", "GetModuleFileNameA",
    "EnumWindows", "RegisterClassExA", "LoadIconA", "LoadCursorA", "CreateWindowExA", "GetSystemMetrics", "ShowCursor",
    "ClipCursor", "SetActiveWindow", "SetWindowPos", "SetThreadPriority", "PostQuitMessage", "DefWindowProcA",
    "window_activate", "PostMessageA", "srand", "rand", "GetPriorityClass", "GetThreadPriority", "SetPriorityClass",
    "GlobalMemoryStatus", "QueryPerformanceCounter", "QueryPerformanceFrequency", "movement_init", "TextBuffer_printf",
    "handler", "mouse_button",
};

enum { WL_LEVELS = 12, WL_EVENTS = 4096, WL_OUT = 65536, WL_ARGS = 7 };
struct wl_event {
    int kind, na;
    long long a[WL_ARGS];
    long long ret;
    int out_off, out_n;
    int fx_off, fx_n;         // a call-back's changes to the compared state (runs: offset, length, bytes)
};
struct wl_ctx {
    int mode;                 // WL_OFF (the top, or a world call being made), WL_REC (the C++ side), WL_REPLAY (the Rust)
    int n, pos;               // records; the Rust's next record
    bool full;                // a record or its out-bytes did not fit
    int desync;               // replay mismatches
    int outn;
    int saved_depth;          // a made world call: the guard's depth outside it
    char why[384];
    int whyn;
    wl_event ev[WL_EVENTS];
    unsigned char out[WL_OUT];
    unsigned char pre[RG_SNAP_BYTES];   // the compared state before a call-back-capable world call
    rg_snapshot snap;
};
static wl_ctx wl_stack[WL_LEVELS];
static int wl_level;
static unsigned long long wl_level_overflow, wl_foreign_calls;
static DWORD io_tid;
static inline bool io_other_thread()
{
    DWORD t = GetCurrentThreadId();
    if (!io_tid)
        io_tid = t;
    return t != io_tid;
}
static inline wl_ctx *wl_cur() { return &wl_stack[wl_level]; }

static void wl_note(wl_ctx *c, const char *fmt, ...)
{
    if (c->whyn >= (int)sizeof c->why - 1)
        return;
    va_list ap;
    va_start(ap, fmt);
    int k = vsnprintf(c->why + c->whyn, sizeof c->why - c->whyn, fmt, ap);
    va_end(ap);
    if (k > 0)
        c->whyn = c->whyn + k < (int)sizeof c->why - 1 ? c->whyn + k : (int)sizeof c->why - 1;
}

// A level: a comparison (REC, then REPLAY) or a world call being made (OFF, the depth guard 0 inside).
static wl_ctx *wl_push(int mode)
{
    if (wl_level + 1 >= WL_LEVELS) {
        wl_level_overflow++;
        return NULL;
    }
    wl_ctx *c = &wl_stack[++wl_level];
    c->mode = mode;
    c->n = c->pos = c->outn = c->desync = c->whyn = 0;
    c->full = false;
    c->why[0] = 0;
    return c;
}
static void wl_pop() { wl_level--; }

static unsigned long long wl_hash(const void *p, size_t n)
{
    unsigned long long h = 1469598103934665603ull;
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        h = (h ^ b[i]) * 1099511628211ull;
    return h;
}
static long long wl_str(const char *s) { return s ? (long long)wl_hash(s, strlen(s)) : 0; }

// Before a world call: true when the caller makes it (and records it after, wl_post). In replay the C++'s record is
// taken: its result into *ret and its out-bytes into out, and false is returned.
static bool wl_pre(int kind, const long long *a, int na, long long *ret, void *out, int nout)
{
    wl_ctx *c = wl_cur();
    if (c->mode != WL_REPLAY || io_other_thread())
        return true;
    if (c->pos >= c->n) {
        if (!c->desync++)
            wl_note(c, " world call %d: rs %s, cpp none;", c->pos, k_names[kind]);
        *ret = 0;
        if (out && nout)
            memset(out, 0, nout);
        return false;
    }
    wl_event &e = c->ev[c->pos];
    if (e.kind != kind) {
        if (!c->desync++)
            wl_note(c, " world call %d: rs %s cpp %s;", c->pos, k_names[kind], k_names[e.kind]);
        *ret = 0;
        if (out && nout)
            memset(out, 0, nout);
        return false;
    }
    for (int i = 0; i < na && i < e.na; i++)
        if (a[i] != e.a[i]) {
            if (!c->desync++)
                wl_note(c, " world call %d %s arg %d: rs %llx cpp %llx;", c->pos, k_names[kind], i,
                        (unsigned long long)a[i], (unsigned long long)e.a[i]);
            break;
        }
    *ret = e.ret;
    if (out && nout) {
        int n = e.out_n < nout ? e.out_n : nout;
        memcpy(out, c->out + e.out_off, n);
        if (n < nout)
            memset((char *)out + n, 0, nout - n);
    }
    // What the C++'s call called back changed in the compared state (os_wndproc's is_main_wnd_active after a
    // DispatchMessage or a SetForegroundWindow, os_find_window_callback's flag after EnumWindows): the same bytes.
    for (int o = e.fx_off; o < e.fx_off + e.fx_n;) {
        unsigned off, len;
        memcpy(&off, c->out + o, 4);
        memcpy(&len, c->out + o + 4, 4);
        for (int i = 0; i < c->snap.nr; i++)
            if (off >= c->snap.r[i].off && off + len <= c->snap.r[i].off + c->snap.r[i].n)
                memcpy((char *)c->snap.r[i].p + (off - c->snap.r[i].off), c->out + o + 8, len);
        o += 8 + len;
    }
    c->pos++;
    return false;
}
// The world calls that can call back into the game (messages sent to the window procedure, the EnumWindows callback,
// the handlers): their effects on the compared state are recorded as changed bytes and replayed.
static bool wl_calls_back(int kind)
{
    switch (kind) {
    case K_PeekMessageA: case K_DispatchMessageA: case K_EnumWindows: case K_handler: case K_SetWindowPos:
    case K_DefWindowProcA: case K_CreateWindowExA: case K_SetForegroundWindow: case K_SetActiveWindow:
    case K_window_activate: case K_exit: case K_mouse_button:
        return true;
    }
    return false;
}
// The made call runs at a fresh top level (depth guard 0), so its call-backs are compared on their own.
static inline wl_ctx *wl_make_begin(int kind)
{
    wl_ctx *c = wl_cur();
    if (c->mode != WL_REC || io_other_thread())
        return NULL;
    if (wl_calls_back(kind))
        rg_snap_copy_out(&c->snap, c->pre);
    int depth = M.depth;
    wl_ctx *b = wl_push(WL_OFF);
    if (b) {
        b->saved_depth = depth;
        M.depth = 0;
    }
    return b;
}
static inline void wl_make_end(wl_ctx *b)
{
    if (b) {
        M.depth = b->saved_depth;
        wl_pop();
    }
}
static void wl_post(int kind, const long long *a, int na, long long ret, const void *out, int nout)
{
    wl_ctx *c = wl_cur();
    if (c->mode != WL_REC || io_other_thread())
        return;
    if (c->n >= WL_EVENTS || c->outn + nout > WL_OUT) {
        c->full = true;
        return;
    }
    wl_event &e = c->ev[c->n];
    e.fx_off = e.fx_n = 0;
    if (wl_calls_back(kind)) {
        // runs of changed bytes, one range at a time (offsets in the snapshot's layout)
        int o = c->outn + nout, start = o;
        for (int i = 0; i < c->snap.nr; i++) {
            const unsigned char *now = (const unsigned char *)c->snap.r[i].p, *was = c->pre + c->snap.r[i].off;
            size_t n = c->snap.r[i].n;
            for (size_t k = 0; k < n;) {
                if (now[k] == was[k]) {
                    k++;
                    continue;
                }
                size_t j = k;
                while (j < n && now[j] != was[j])
                    j++;
                unsigned off = (unsigned)(c->snap.r[i].off + k), len = (unsigned)(j - k);
                if (o + 8 + (int)len > WL_OUT) {
                    c->full = true;
                    return;
                }
                memcpy(c->out + o, &off, 4);
                memcpy(c->out + o + 4, &len, 4);
                memcpy(c->out + o + 8, now + k, len);
                o += 8 + len;
                k = j;
            }
        }
        e.fx_off = start;
        e.fx_n = o - start;
    }
    c->n++;
    e.kind = kind;
    e.na = na;
    for (int i = 0; i < na; i++)
        e.a[i] = a[i];
    e.ret = ret;
    e.out_off = c->outn;
    e.out_n = nout;
    if (nout)
        memcpy(c->out + c->outn, out, nout);
    c->outn += nout + e.fx_n;
}
// One world call: K kind, args A..., the call expression CALL (its result into r), out-bytes OUT / NOUT.
#define WL_CALL(K, A, NA, OUT, NOUT, CALL)                                                                             \
    long long r = 0;                                                                                                   \
    if (wl_pre(K, A, NA, &r, OUT, NOUT)) {                                                                             \
        wl_ctx *b_ = wl_make_begin(K);                                                                                  \
        CALL;                                                                                                          \
        wl_make_end(b_);                                                                                               \
        wl_post(K, A, NA, r, OUT, NOUT);                                                                               \
    }

// ---- The world shims -----------------------------------------------------------------------------------------------------
extern "C" {
int input_os_w_timer_get(int scale)
{
    long long a[] = {scale};
    WL_CALL(K_timer_get, a, 1, NULL, 0, r = timer_get(scale));
    return (int)r;
}
LONG input_os_w_GetMessageTime()
{
    WL_CALL(K_GetMessageTime, NULL, 0, NULL, 0, r = WP(GetMessageTime)());
    return (LONG)r;
}
DWORD input_os_w_timeGetTime()
{
    WL_CALL(K_timeGetTime, NULL, 0, NULL, 0, r = WP(timeGetTime)());
    return (DWORD)r;
}
long long input_os_w_time(void *null_arg)
{
    long long a[] = {(long long)null_arg};
#ifdef INPUT_OS_DIFFTEST
    WL_CALL(K_time, a, 1, NULL, 0, r = dt_time());
#else
    WL_CALL(K_time, a, 1, NULL, 0, r = WP_time());
#endif
    return r;
}
unsigned long long input_os_w_rdtsc()
{
#ifdef INPUT_OS_DIFFTEST
    WL_CALL(K_rdtsc, NULL, 0, NULL, 0, r = (long long)dt_rdtsc());
#else
    WL_CALL(K_rdtsc, NULL, 0, NULL, 0, r = (long long)WP_rdtsc());
#endif
    return (unsigned long long)r;
}
void input_os_w_InitializeCriticalSection(CRITICAL_SECTION *cs)
{
    long long a[] = {(long long)cs};
    WL_CALL(K_InitCS, a, 1, NULL, 0, WP(InitializeCriticalSection)(cs));
}
void input_os_w_EnterCriticalSection(CRITICAL_SECTION *cs)
{
    long long a[] = {(long long)cs};
    WL_CALL(K_EnterCS, a, 1, NULL, 0, WP(EnterCriticalSection)(cs));
}
void input_os_w_LeaveCriticalSection(CRITICAL_SECTION *cs)
{
    long long a[] = {(long long)cs};
    WL_CALL(K_LeaveCS, a, 1, NULL, 0, WP(LeaveCriticalSection)(cs));
}
void input_os_w_DeleteCriticalSection(CRITICAL_SECTION *cs)
{
    long long a[] = {(long long)cs};
    WL_CALL(K_DeleteCS, a, 1, NULL, 0, WP(DeleteCriticalSection)(cs));
}
BOOL input_os_w_GetKeyboardState(BYTE *state)
{
    WL_CALL(K_GetKeyboardState, NULL, 0, state, 256, r = WP(GetKeyboardState)(state));
    return (BOOL)r;
}
BOOL input_os_w_SetKeyboardState(BYTE *state)
{
    long long a[] = {(long long)wl_hash(state, 256), state[VK_NUMLOCK]};
    WL_CALL(K_SetKeyboardState, a, 2, NULL, 0, r = WP(SetKeyboardState)(state));
    return (BOOL)r;
}
BOOL input_os_w_GetVersionExA(OSVERSIONINFOA *info)
{
    long long a[] = {info->dwOSVersionInfoSize};
    WL_CALL(K_GetVersionExA, a, 1, info, sizeof *info, r = WP(GetVersionExA)(info));
    return (BOOL)r;
}
// The function as an id, so that the C++'s and the Rust's registrations compare: 1 key_close, 2 mouse_close, 0 another.
static long long fn_id(void (*fn)())
{
    return fn == (void (*)())key_close ? 1 : fn == (void (*)())mouse_close ? 2 : 0;
}
int input_os_w_atexit(void (*fn)())
{
    long long a[] = {fn_id(fn)};
    WL_CALL(K_atexit, a, 1, NULL, 0, r = WP(atexit)(fn));
    return (int)r;
}
void input_os_w_Sleep(DWORD ms)
{
    long long a[] = {(long long)ms};
    WL_CALL(K_Sleep, a, 1, NULL, 0, WP(Sleep)(ms));
}
HMODULE input_os_w_GetModuleHandleA(LPCSTR name)
{
    long long a[] = {wl_str(name)};
    WL_CALL(K_GetModuleHandleA, a, 1, NULL, 0, r = (long long)WP(GetModuleHandleA)(name));
    return (HMODULE)r;
}
BOOL input_os_w_GetCursorPos(POINT *p)
{
    WL_CALL(K_GetCursorPos, NULL, 0, p, sizeof *p, r = WP(GetCursorPos)(p));
    return (BOOL)r;
}
BOOL input_os_w_screen_to_client(HWND hwnd, POINT *p)
{
    long long a[] = {(long long)hwnd, p->x, p->y};
    WL_CALL(K_screen_to_client, a, 3, p, sizeof *p, r = modern_screen_to_client(hwnd, p));
    return (BOOL)r;
}
BOOL input_os_w_client_to_screen(HWND hwnd, POINT *p)
{
    long long a[] = {(long long)hwnd, p->x, p->y};
    WL_CALL(K_client_to_screen, a, 3, p, sizeof *p, r = modern_client_to_screen(hwnd, p));
    return (BOOL)r;
}
BOOL input_os_w_SetCursorPos(int x, int y)
{
    long long a[] = {x, y};
    WL_CALL(K_SetCursorPos, a, 2, NULL, 0, r = WP(SetCursorPos)(x, y));
    return (BOOL)r;
}
int input_os_w_GetWindowTextA(HWND hwnd, LPSTR text, int max)
{
    long long a[] = {(long long)hwnd, max};
    WL_CALL(K_GetWindowTextA, a, 2, text, max > 0 ? max : 0, r = WP(GetWindowTextA)(hwnd, text, max));
    return (int)r;
}
BOOL input_os_w_PeekMessageA(MSG *msg, HWND hwnd, UINT lo, UINT hi, UINT remove)
{
    long long a[] = {(long long)hwnd, lo, hi, remove};
    WL_CALL(K_PeekMessageA, a, 4, msg, sizeof *msg, r = WP(PeekMessageA)(msg, hwnd, lo, hi, remove));
    return (BOOL)r;
}
BOOL input_os_w_TranslateMessage(const MSG *msg)
{
    long long a[] = {(long long)msg->hwnd, msg->message, (long long)msg->wParam, (long long)msg->lParam};
    WL_CALL(K_TranslateMessage, a, 4, NULL, 0, r = WP(TranslateMessage)(msg));
    return (BOOL)r;
}
LRESULT input_os_w_DispatchMessageA(const MSG *msg)
{
    long long a[] = {(long long)msg->hwnd, msg->message, (long long)msg->wParam, (long long)msg->lParam};
    WL_CALL(K_DispatchMessageA, a, 4, NULL, 0, r = WP(DispatchMessageA)(msg));
    return (LRESULT)r;
}
HANDLE input_os_w_OpenMutexA(DWORD access, BOOL inherit, LPCSTR name)
{
    long long a[] = {(long long)access, inherit, wl_str(name)};
    WL_CALL(K_OpenMutexA, a, 3, NULL, 0, r = (long long)WP(OpenMutexA)(access, inherit, name));
    return (HANDLE)r;
}
BOOL input_os_w_ReleaseMutex(HANDLE h)
{
    long long a[] = {(long long)h};
    WL_CALL(K_ReleaseMutex, a, 1, NULL, 0, r = WP(ReleaseMutex)(h));
    return (BOOL)r;
}
HWND input_os_w_FindWindowA(LPCSTR cls, LPCSTR title)
{
    long long a[] = {wl_str(cls), wl_str(title)};
    WL_CALL(K_FindWindowA, a, 2, NULL, 0, r = (long long)WP(FindWindowA)(cls, title));
    return (HWND)r;
}
BOOL input_os_w_SetForegroundWindow(HWND hwnd)
{
    long long a[] = {(long long)hwnd};
    WL_CALL(K_SetForegroundWindow, a, 1, NULL, 0, r = WP(SetForegroundWindow)(hwnd));
    return (BOOL)r;
}
void input_os_w_exit(int code)
{
    long long a[] = {code};
    WL_CALL(K_exit, a, 1, NULL, 0, WP(exit)(code));
}
HANDLE input_os_w_CreateMutexA(LPSECURITY_ATTRIBUTES sa, BOOL owner, LPCSTR name)
{
    long long a[] = {(long long)sa, owner, wl_str(name)};
    WL_CALL(K_CreateMutexA, a, 3, NULL, 0, r = (long long)WP(CreateMutexA)(sa, owner, name));
    return (HANDLE)r;
}
DWORD input_os_w_GetLastError()
{
    WL_CALL(K_GetLastError, NULL, 0, NULL, 0, r = WP(GetLastError)());
    return (DWORD)r;
}
HRESULT input_os_w_CoInitialize(LPVOID reserved)
{
    long long a[] = {(long long)reserved};
    WL_CALL(K_CoInitialize, a, 1, NULL, 0, r = WP(CoInitialize)(reserved));
    return (HRESULT)r;
}
DWORD input_os_w_GetModuleFileNameA(HMODULE module, LPSTR path, DWORD size)
{
    long long a[] = {(long long)module, (long long)size};
    WL_CALL(K_GetModuleFileNameA, a, 2, path, (int)size, r = WP(GetModuleFileNameA)(module, path, size));
    return (DWORD)r;
}
BOOL input_os_w_EnumWindows(WNDENUMPROC fn, LPARAM lparam)
{
    long long a[] = {fn == (WNDENUMPROC)os_find_window_callback, wl_str((const char *)lparam)};
    WL_CALL(K_EnumWindows, a, 2, NULL, 0, r = WP(EnumWindows)(fn, lparam));
    return (BOOL)r;
}
ATOM input_os_w_RegisterClassExA(const WNDCLASSEXA *wc)
{
    long long fields[] = {(long long)wc->cbSize, (long long)wc->style, wc->cbClsExtra, wc->cbWndExtra,
                          (long long)wc->hbrBackground, (long long)wc->lpszMenuName, (long long)wc->hIconSm};
    long long a[] = {(long long)wl_hash(fields, sizeof fields), wc->lpfnWndProc == os_wndproc, (long long)wc->hInstance,
                     (long long)wc->hIcon, (long long)wc->hCursor, (long long)wc->lpszClassName};
    WL_CALL(K_RegisterClassExA, a, 6, NULL, 0, r = WP(RegisterClassExA)(wc));
    return (ATOM)r;
}
HICON input_os_w_LoadIconA(HINSTANCE instance, LPCSTR name)
{
    long long a[] = {(long long)instance, IS_INTRESOURCE(name) ? (long long)name : wl_str(name)};
    WL_CALL(K_LoadIconA, a, 2, NULL, 0, r = (long long)WP(LoadIconA)(instance, name));
    return (HICON)r;
}
HCURSOR input_os_w_LoadCursorA(HINSTANCE instance, LPCSTR name)
{
    long long a[] = {(long long)instance, IS_INTRESOURCE(name) ? (long long)name : wl_str(name)};
    WL_CALL(K_LoadCursorA, a, 2, NULL, 0, r = (long long)WP(LoadCursorA)(instance, name));
    return (HCURSOR)r;
}
HWND input_os_w_CreateWindowExA(DWORD ex_style, LPCSTR cls, LPCSTR title, DWORD style, int x, int y, int w, int h,
                                HWND parent, HMENU menu, HINSTANCE instance, LPVOID param)
{
    long long a[] = {(long long)ex_style | (long long)style << 32, (long long)cls, (long long)title,
                     (long long)(unsigned)x | (long long)y << 32, (long long)(unsigned)w | (long long)h << 32,
                     (long long)parent ^ (long long)menu ^ (long long)param, (long long)instance};
    WL_CALL(K_CreateWindowExA, a, 7, NULL, 0,
            r = (long long)WP(CreateWindowExA)(ex_style, cls, title, style, x, y, w, h, parent, menu, instance, param));
    return (HWND)r;
}
int input_os_w_GetSystemMetrics(int index)
{
    long long a[] = {index};
    WL_CALL(K_GetSystemMetrics, a, 1, NULL, 0, r = WP(GetSystemMetrics)(index));
    return (int)r;
}
int input_os_w_ShowCursor(BOOL show)
{
    long long a[] = {show};
    WL_CALL(K_ShowCursor, a, 1, NULL, 0, r = WP(ShowCursor)(show));
    return (int)r;
}
BOOL input_os_w_ClipCursor(const RECT *rect)
{
    long long a[] = {(long long)rect};
    WL_CALL(K_ClipCursor, a, 1, NULL, 0, r = WP(ClipCursor)(rect));
    return (BOOL)r;
}
HWND input_os_w_SetActiveWindow(HWND hwnd)
{
    long long a[] = {(long long)hwnd};
    WL_CALL(K_SetActiveWindow, a, 1, NULL, 0, r = (long long)WP(SetActiveWindow)(hwnd));
    return (HWND)r;
}
BOOL input_os_w_SetWindowPos(HWND hwnd, HWND after, int x, int y, int w, int h, UINT flags)
{
    long long a[] = {(long long)hwnd, (long long)after, x, y, w, h, flags};
    WL_CALL(K_SetWindowPos, a, 7, NULL, 0, r = WP(SetWindowPos)(hwnd, after, x, y, w, h, flags));
    return (BOOL)r;
}
BOOL input_os_w_SetThreadPriority(HANDLE thread, int priority)
{
    long long a[] = {(long long)thread, priority};
    WL_CALL(K_SetThreadPriority, a, 2, NULL, 0, r = WP(SetThreadPriority)(thread, priority));
    return (BOOL)r;
}
void input_os_w_PostQuitMessage(int code)
{
    long long a[] = {code};
    WL_CALL(K_PostQuitMessage, a, 1, NULL, 0, WP(PostQuitMessage)(code));
}
LRESULT input_os_w_DefWindowProcA(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam)
{
    long long a[] = {(long long)hwnd, msg, (long long)wparam, (long long)lparam};
    WL_CALL(K_DefWindowProcA, a, 4, NULL, 0, r = WP(DefWindowProcA)(hwnd, msg, wparam, lparam));
    return (LRESULT)r;
}
bool input_os_w_window_activate(HWND hwnd, bool active)
{
    long long a[] = {(long long)hwnd, active};
    WL_CALL(K_window_activate, a, 2, NULL, 0, r = modern_window_activate(hwnd, active));
    return r != 0;
}
BOOL input_os_w_PostMessageA(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam)
{
    long long a[] = {(long long)hwnd, msg, (long long)wparam, (long long)lparam};
    WL_CALL(K_PostMessageA, a, 4, NULL, 0, r = WP(PostMessageA)(hwnd, msg, wparam, lparam));
    return (BOOL)r;
}
void input_os_w_srand(unsigned int seed)
{
    long long a[] = {seed};
    WL_CALL(K_srand, a, 1, NULL, 0, srand(seed));
}
int input_os_w_rand()
{
    WL_CALL(K_rand, NULL, 0, NULL, 0, r = rand());
    return (int)r;
}
DWORD input_os_w_GetPriorityClass(HANDLE process)
{
    long long a[] = {(long long)process};
    WL_CALL(K_GetPriorityClass, a, 1, NULL, 0, r = WP(GetPriorityClass)(process));
    return (DWORD)r;
}
int input_os_w_GetThreadPriority(HANDLE thread)
{
    long long a[] = {(long long)thread};
    WL_CALL(K_GetThreadPriority, a, 1, NULL, 0, r = WP(GetThreadPriority)(thread));
    return (int)r;
}
BOOL input_os_w_SetPriorityClass(HANDLE process, DWORD cls)
{
    long long a[] = {(long long)process, (long long)cls};
    WL_CALL(K_SetPriorityClass, a, 2, NULL, 0, r = WP(SetPriorityClass)(process, cls));
    return (BOOL)r;
}
void input_os_w_GlobalMemoryStatus(MEMORYSTATUS *status)
{
    long long a[] = {(long long)status->dwLength};
    WL_CALL(K_GlobalMemoryStatus, a, 1, status, sizeof *status, WP(GlobalMemoryStatus)(status));
}
BOOL input_os_w_QueryPerformanceCounter(LARGE_INTEGER *v)
{
    WL_CALL(K_QueryPerformanceCounter, NULL, 0, v, sizeof *v, r = WP(QueryPerformanceCounter)(v));
    return (BOOL)r;
}
BOOL input_os_w_QueryPerformanceFrequency(LARGE_INTEGER *v)
{
    WL_CALL(K_QueryPerformanceFrequency, NULL, 0, v, sizeof *v, r = WP(QueryPerformanceFrequency)(v));
    return (BOOL)r;
}
void input_os_w_movement_init(float max_vel, float max_rotvel, float a3, float a4)
{
    long long a[] = {rg_fbits(max_vel), rg_fbits(max_rotvel), rg_fbits(a3), rg_fbits(a4)};
    WL_CALL(K_movement_init, a, 4, NULL, 0, movement_init(max_vel, max_rotvel, a3, a4));
}
// The text is formatted here (vsnprintf, as TextBuffer_printf's 1 KB vsprintf) and given to TextBuffer_printf as "%s".
void input_os_w_TextBuffer_printf(TextBuffer *tb, const char *fmt, ...)
{
    char text[1024];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(text, sizeof text, fmt, ap);
    va_end(ap);
    long long a[] = {(long long)tb, wl_str(text)};
    WL_CALL(K_TextBuffer_printf, a, 2, NULL, 0, TextBuffer_printf(tb, "%s", text));
}
void input_os_w_handler(int index, UINT msg, WPARAM wparam, LPARAM lparam)
{
    long long a[] = {index, (long long)os_msg_handlers[index], msg, (long long)wparam, (long long)lparam};
    WL_CALL(K_handler, a, 5, NULL, 0, os_msg_handlers[index](msg, wparam, lparam));
}
} // extern "C"

// os_wndproc's handler table under RUST_INPUT_OS_CHECK: 32 thunks, each the call of handler i through the recorder.
template <int I> static void wp_thunk(UINT msg, WPARAM wparam, LPARAM lparam) { input_os_w_handler(I, msg, wparam, lparam); }
#define WP4(i) wp_thunk<i>, wp_thunk<i + 1>, wp_thunk<i + 2>, wp_thunk<i + 3>
extern "C" os_msg_handler input_os_wp_handlers[32] = {WP4(0), WP4(4), WP4(8), WP4(12), WP4(16), WP4(20), WP4(24), WP4(28)};

// ---- What the Rust calls of the game (plain forwarders) ------------------------------------------------------------------
extern "C" {
#ifndef RUST_INPUT_OS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int input_os_c_poll_input_events() { return PollInputEvents(); }
int input_os_c_interface_frame(int key) { return interface_frame(key); }
int input_os_c_ui_process(int key, bool clear_clicks) { return ui_process(key, clear_clicks); }
bool input_os_c_interface_screen_is_fullscreen() { return interface_screen_is_fullscreen(); }
void input_os_c_camera_frame() { game_camera.frame(); }
bool input_os_c_ui_message_box_is_active() { return ui_message_box_is_active(); }
bool input_os_c_interface_mouse_over_panel() { return interface_mouse_over_panel(); }
bool input_os_c_script_editor_no_window_open() { return script_editor_no_window_open(); }
int input_os_c_gr_screen_width() { return gr_screen_width(); }
int input_os_c_interface_get_screen() { return interface_get_screen(); }
#endif
void input_os_c_camera_set_input(float yaw, float zoom, float elevation) { game_camera.set_input(yaw, zoom, elevation); }
#ifndef RUST_INPUT_OS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void input_os_c_camera_push_state() { game_camera.push_state(); }
void input_os_c_camera_pop_state() { game_camera.pop_state(); }
void input_os_c_camera_set_follow_flags(bool a, bool b) { game_camera.set_follow_flags(a, b); }
#endif
unsigned int input_os_c_camera_flags() { return game_camera.flags; }
bool input_os_c_mp_local_type_ge5() { return mp_local_player != NULL && mp_local_player->type >= 5; }
bool input_os_c_invert_camera() { return config_invert_camera; }
float input_os_c_camera_speed() { return config_camera_speed; }
#ifndef RUST_INPUT_OS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void input_os_c_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
#endif
int input_os_c_key_bind(int code) { return modern_key_bind(code); }
int input_os_c_key_physical(int code) { return modern_key_physical(code); }
// [KeyBindings]' mouse buttons (modern/keys.cpp): a binding to a key calls key_mark, which is outside mouse_msg_handler's
// compared groups, so before 2026-12-23 the check mode marked the key twice, once from each side (keys-bindings-mouse:
// MouseMiddle=Space paused and unpaused at once; round 15 step 0, src/rust/notes/round15-step0-unknowns.md). Now a world
// call: the C++ side (cpp_mouse_msg_handler calls it under RUST_INPUT_OS) makes and records it, the Rust side replays it.
void input_os_c_mouse_button(int button, bool down)
{
    long long a[] = {button, down ? 1 : 0};
    WL_CALL(K_mouse_button, a, 2, NULL, 0, modern_mouse_button(button, down));
    (void)r;
}
int input_os_c_ini_int(const char *section, const char *key, int def) { return modern_ini_int(section, key, def); }
#ifndef RUST_INPUT_OS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool input_os_c_timer_elapsed(RealtimeTimer *t) { return t->elapsed(); }
void input_os_c_timer_set_timeout(RealtimeTimer *t, int ms) { t->SetTimeout(ms); }
int input_os_c_timer_remaining(RealtimeTimer *t) { return t->GetRemainingTime(); }
#endif
void *input_os_c_alloc(size_t n) { return new char[n]; }
void input_os_c_free(void *p) { delete (char *)p; }
// The public functions the Rust registers (handlers, atexit, the window procedure, the EnumWindows callback).
void *input_os_c_fp(int which)
{
    switch (which) {
    case 0: return (void *)key_msg_handler;
    case 1: return (void *)mouse_msg_handler;
    case 2: return (void *)key_close;
    case 3: return (void *)mouse_close;
    case 4: return (void *)os_wndproc;
    case 5: return (void *)os_find_window_callback;
    }
    return NULL;
}
// DirectInput (dead in v1.40: mouse_use_cursor is never cleared, D2903): the COM calls, made on both sides in a check.
HRESULT input_os_w_DirectInputCreateA(HINSTANCE instance, DWORD version, void *out, void *outer)
{
    return WP(DirectInputCreateA)(instance, version, (LPDIRECTINPUT *)out, (LPUNKNOWN)outer);
}
HRESULT input_os_c_di_create(LPDIRECTINPUT *out, DWORD version)
{
    return input_os_w_DirectInputCreateA(input_os_w_GetModuleHandleA(NULL), version, out, NULL);
}
HRESULT input_os_c_di_create_device(LPDIRECTINPUT di, LPDIRECTINPUTDEVICE *out)
{
    return di->CreateDevice(GUID_SysMouse, out, NULL);
}
HRESULT input_os_c_di_set_data_format(LPDIRECTINPUTDEVICE d) { return d->SetDataFormat(&c_dfDIMouse); }
HRESULT input_os_c_di_set_coop(LPDIRECTINPUTDEVICE d, HWND hwnd, DWORD flags) { return d->SetCooperativeLevel(hwnd, flags); }
HRESULT input_os_c_di_acquire(LPDIRECTINPUTDEVICE d) { return d->Acquire(); }
HRESULT input_os_c_di_unacquire(LPDIRECTINPUTDEVICE d) { return d->Unacquire(); }
unsigned long input_os_c_di_release_device(LPDIRECTINPUTDEVICE d) { return d->Release(); }
unsigned long input_os_c_di_release(LPDIRECTINPUT di) { return di->Release(); }
HRESULT input_os_c_di_get_state(LPDIRECTINPUTDEVICE d, DWORD size, void *state) { return d->GetDeviceState(size, state); }
}

// ---- The report ----------------------------------------------------------------------------------------------------------
#ifdef RUST_INPUT_OS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
#ifdef FIXED_BUILD
static const rg_report_fmt fmt = {6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false};
static void report(const char *when)
{
    char extra[160] = "";
    if (check)
        snprintf(extra, sizeof extra, "; %llu calls from other threads (C++ alone), %llu level overflows", wl_foreign_calls,
                 wl_level_overflow);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_input_os_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust input_os: %s", check ? "check mode (--rust-check): C++ first, world calls recorded and replayed" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_input_os_level_loaded() {}
#endif

// ---- The public names ----------------------------------------------------------------------------------------------------
#ifndef RUST_INPUT_OS_CHECK
#define IO_V(F, NAME, PARAMS, ARGS, SNAP) void NAME PARAMS { rs_input_os_##NAME ARGS; }
#define IO_R(F, T, NAME, PARAMS, ARGS, SNAP, CK) T NAME PARAMS { return rs_input_os_##NAME ARGS; }
#define IO_TV(F, NAME, PARAMS, ARGS) void NAME PARAMS { rs_input_os_##NAME ARGS; }
#else
// The snapshot groups: the unit state a function can write (input_os.md, "Check forms").
enum { S_KEY = 1, S_MOUSE = 2, S_OS = 4, S_INPUT = 8, S_CAMERA = 16 };
static void snap_groups(rg_snapshot *s, int g)
{
    if (g & S_KEY) {
        rg_snap_add(s, "key_tab", (void *)&key_tab, KEY_TABLES_SIZE);
        RG_SNAP_VAR(s, key_down_state);
        RG_SNAP_VAR(s, key_repeat_enabled);
        RG_SNAP_VAR(s, key_last_released);
        RG_SNAP_VAR(s, key_last_pressed);
        RG_SNAP_VAR(s, key_layout);
        RG_SNAP_VAR(s, key_last_event_time);
        RG_SNAP_VAR(s, key_inited);
        RG_SNAP_VAR(s, key_numlock_restore);
        RG_SNAP_VAR(s, key_numlock_fix_enabled);
        RG_SNAP_VAR(s, key_debug_modifier);
    }
    if (g & S_MOUSE) {
        RG_SNAP_VAR(s, mouse_use_cursor);
        RG_SNAP_VAR(s, mouse_double_click_time);
        RG_SNAP_VAR(s, mouse_screen_w);
        RG_SNAP_VAR(s, mouse_wheel);
        RG_SNAP_VAR(s, mouse_screen_h);
        RG_SNAP_VAR(s, mouse_buttons);
        RG_SNAP_VAR(s, mouse_z);
        RG_SNAP_VAR(s, mouse_y);
        RG_SNAP_VAR(s, mouse_x);
        RG_SNAP_VAR(s, mouse_buttons_live);
        RG_SNAP_VAR(s, mouse_dinput);
        RG_SNAP_VAR(s, mouse_di_device);
        RG_SNAP_VAR(s, mouse_di_active);
        RG_SNAP_VAR(s, mouse_inited);
        RG_SNAP_VAR(s, mouse_dx);
        RG_SNAP_VAR(s, mouse_dy);
        RG_SNAP_VAR(s, mouse_dz);
        RG_SNAP_VAR(s, mouse_hidden);
        RG_SNAP_VAR(s, keep_mouse_centered);
        RG_SNAP_VAR(s, mouse_prev_x);
        RG_SNAP_VAR(s, mouse_prev_y);
        RG_SNAP_VAR(s, mouse_last_z);
    }
    if (g & S_OS) {
        RG_SNAP_VAR(s, os_mutex_name);
        RG_SNAP_VAR(s, os_msg_handlers);
        RG_SNAP_VAR(s, os_window_title);
        RG_SNAP_VAR(s, os_window_class);
        RG_SNAP_VAR(s, os_prev_instance_found);
        RG_SNAP_VAR(s, main_wnd);
        RG_SNAP_VAR(s, os_main_thread);
        RG_SNAP_VAR(s, os_instance_mutex);
        RG_SNAP_VAR(s, is_main_wnd_active);
        RG_SNAP_VAR(s, os_inited);
        RG_SNAP_VAR(s, os_num_msg_handlers);
    }
    if (g & S_INPUT) {
        RG_SNAP_VAR(s, player_mouse_held);
        RG_SNAP_VAR(s, camera_edge_mouse_held);
        RG_SNAP_VAR(s, camera_edge_turn_blocked);
        RG_SNAP_VAR(s, move_target_decal_visible);
        RG_SNAP_VAR(s, player_input);
    }
    if (g & S_CAMERA)
        RG_SNAP_VAR(s, game_camera);
}
// cpu_identify and PrintSystemInfo spin on the clock (100 ms, 1 s): in the game they are trace-only; the difftest,
// whose clock is fake, compares them (input_os_check_heavy = 1).
extern "C" int input_os_check_heavy;
int input_os_check_heavy;
#ifdef INPUT_OS_DIFFTEST
void dt_snap_extra(rg_snapshot *s);
#endif

// One comparison, C++ first. Returns the context, or NULL when the call runs the C++ alone (nested, another thread, the
// level stack full).
static wl_ctx *io_begin(rg_check *k, int f, int groups)
{
    if (io_other_thread()) {
        wl_foreign_calls++;
        M.cpp[f]++;
        return NULL;
    }
    if (rg_nested(&M, f))
        return NULL;
    wl_ctx *c = wl_push(WL_REC);
    if (!c) {
        M.cpp[f]++;
        return NULL;
    }
    rg_begin(k, &M, f);
    rg_snap_clear(&c->snap);
    snap_groups(&c->snap, groups);
#ifdef INPUT_OS_DIFFTEST
    dt_snap_extra(&c->snap);   // the difftest's stand-ins that both sides call (the camera, the console)
#endif
    return c;
}
static void io_save(wl_ctx *c, int f)
{
    rg_snap_save(&c->snap);
    M.cpp[f]++;
}
static void io_mid(wl_ctx *c)
{
    rg_snap_mid(&c->snap);
    c->mode = WL_REPLAY;
    c->pos = 0;
}
static void io_end(wl_ctx *c, rg_check *k)
{
    if (c->full)
        rg_note(k, " world log full (%d calls);", c->n);
    if (c->pos != c->n && !c->desync)
        wl_note(c, " world calls: cpp %d, rs %d;", c->n, c->pos);
    if (c->whyn)
        rg_note(k, "%s", c->why);
    rg_snap_compare(&c->snap, k, false);
    rg_snap_copy_in(&c->snap, c->snap.first);   // the game goes on with the C++'s state
    wl_pop();
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}
#define IO_SNAP_EXTRA(c, ...)
#define IO_V(F, NAME, PARAMS, ARGS, SNAP)                                                                               \
    void NAME PARAMS                                                                                                    \
    {                                                                                                                   \
        rg_check k;                                                                                                     \
        wl_ctx *c = io_begin(&k, F, SNAP);                                                                              \
        if (!c) {                                                                                                       \
            cpp_##NAME ARGS;                                                                                            \
            return;                                                                                                     \
        }                                                                                                               \
        io_extra_##NAME(c);                                                                                             \
        io_save(c, F);                                                                                                  \
        cpp_##NAME ARGS;                                                                                                \
        io_mid(c);                                                                                                      \
        rs_input_os_##NAME ARGS;                                                                                        \
        io_end(c, &k);                                                                                                  \
    }
#define IO_R(F, T, NAME, PARAMS, ARGS, SNAP, CK)                                                                        \
    T NAME PARAMS                                                                                                       \
    {                                                                                                                   \
        rg_check k;                                                                                                     \
        wl_ctx *c = io_begin(&k, F, SNAP);                                                                              \
        if (!c)                                                                                                         \
            return cpp_##NAME ARGS;                                                                                     \
        io_extra_##NAME(c);                                                                                             \
        io_save(c, F);                                                                                                  \
        T v = cpp_##NAME ARGS;                                                                                          \
        io_mid(c);                                                                                                      \
        T r = rs_input_os_##NAME ARGS;                                                                                  \
        CK(&k, "result", r, v);                                                                                         \
        io_end(c, &k);                                                                                                  \
        return v;                                                                                                       \
    }
// Trace-only: the C++ alone, counted.
#define IO_TV(F, NAME, PARAMS, ARGS)                                                                                    \
    void NAME PARAMS                                                                                                    \
    {                                                                                                                   \
        M.cpp[F]++;                                                                                                     \
        cpp_##NAME ARGS;                                                                                                \
    }
static inline void ck_p(rg_check *k, const char *w, const void *r, const void *v) { rg_ck_p(k, w, r, v); }
// The caller's out-values (and in-arrays) a function writes, beside its groups.
#define NO_EXTRA(NAME) static inline void io_extra_##NAME(wl_ctx *) {}
NO_EXTRA(cmd_slew) NO_EXTRA(camera_key_yaw) NO_EXTRA(camera_key_zoom) NO_EXTRA(camera_key_extra_axis)
NO_EXTRA(slew_set_enabled) NO_EXTRA(key_mark) NO_EXTRA(key_remap_layout) NO_EXTRA(key_numlock_off)
NO_EXTRA(key_on_keydown) NO_EXTRA(key_on_keyup) NO_EXTRA(key_init) NO_EXTRA(key_close) NO_EXTRA(key_numlock_on)
NO_EXTRA(key_msg_handler) NO_EXTRA(key_numlock_fix) NO_EXTRA(key_numlock_is_on) NO_EXTRA(key_flush)
NO_EXTRA(key_down_time) NO_EXTRA(key_to_ascii) NO_EXTRA(key_inkey) NO_EXTRA(key_get_press_count)
NO_EXTRA(key_queue_not_empty) NO_EXTRA(key_is_down) NO_EXTRA(mouse_update) NO_EXTRA(mouse_set_pos)
NO_EXTRA(mouse_di_read) NO_EXTRA(mouse_init) NO_EXTRA(mouse_di_init) NO_EXTRA(mouse_msg_handler) NO_EXTRA(mouse_close)
NO_EXTRA(mouse_di_close) NO_EXTRA(mouse_flush) NO_EXTRA(mouse_mark_button) NO_EXTRA(mouse_clear_clicks)
NO_EXTRA(mouse_move_to) NO_EXTRA(mouse_is_down) NO_EXTRA(mouse_was_double_clicked) NO_EXTRA(mouse_time_since_press)
NO_EXTRA(mouse_was_pressed) NO_EXTRA(mouse_was_released) NO_EXTRA(os_find_window_callback) NO_EXTRA(timer_wait)
NO_EXTRA(os_get_main_wnd) NO_EXTRA(os_foreground) NO_EXTRA(os_add_msg_handler) NO_EXTRA(os_poll)
NO_EXTRA(os_pump_messages) NO_EXTRA(os_init) NO_EXTRA(os_find_previous_instance) NO_EXTRA(os_init_window)
NO_EXTRA(os_create_window) NO_EXTRA(os_wndproc) NO_EXTRA(os_close_main_window) NO_EXTRA(os_seed_random)
NO_EXTRA(cpu_read_tsc)
// Defined with their wrappers below (they need the arguments): player_read_mouse_input, camera_process_input,
// mouse_get_pos, mouse_get_delta, clamp_int, cpu_identify, PrintSystemInfo.
#endif

IO_V(IO_CMD_SLEW, cmd_slew, (), (), S_CAMERA)
IO_TV(IO_INPUT_DRAIN_EVENTS, input_drain_events, (), ())
IO_TV(IO_PLAYER_INPUT_FRAME, player_input_frame, (), ())
IO_R(IO_CAMERA_KEY_YAW, int, camera_key_yaw, (), (), S_KEY, rg_ck_i)
IO_R(IO_CAMERA_KEY_ZOOM, int, camera_key_zoom, (), (), S_KEY, rg_ck_i)
IO_R(IO_CAMERA_KEY_EXTRA_AXIS, int, camera_key_extra_axis, (), (), 0, rg_ck_i)
IO_V(IO_SLEW_SET_ENABLED, slew_set_enabled, (int on), (on), S_CAMERA)
IO_V(IO_KEY_MARK, key_mark, (int code, int state, int latency), (code, state, latency), S_KEY)
IO_R(IO_KEY_REMAP_LAYOUT, int, key_remap_layout, (int code), (code), S_KEY, rg_ck_i)
IO_V(IO_KEY_NUMLOCK_OFF, key_numlock_off, (), (), S_KEY)
IO_V(IO_KEY_ON_KEYDOWN, key_on_keydown, (int vk, int lparam, int latency), (vk, lparam, latency), S_KEY)
IO_V(IO_KEY_ON_KEYUP, key_on_keyup, (int vk, int lparam, int latency), (vk, lparam, latency), S_KEY)
IO_V(IO_KEY_INIT, key_init, (int layout, bool fix_numlock), (layout, fix_numlock), S_KEY | S_OS)
IO_V(IO_KEY_CLOSE, key_close, (), (), S_KEY)
IO_V(IO_KEY_NUMLOCK_ON, key_numlock_on, (), (), S_KEY)
IO_V(IO_KEY_MSG_HANDLER, key_msg_handler, (UINT msg, WPARAM wparam, LPARAM lparam), (msg, wparam, lparam), S_KEY)
IO_R(IO_KEY_NUMLOCK_FIX, int, key_numlock_fix, (), (), S_KEY, rg_ck_i)
IO_R(IO_KEY_NUMLOCK_IS_ON, bool, key_numlock_is_on, (), (), S_KEY, rg_ck_i)
IO_V(IO_KEY_FLUSH, key_flush, (), (), S_KEY)
IO_R(IO_KEY_DOWN_TIME, float, key_down_time, (int key), (key), S_KEY, rg_ck_f)
IO_R(IO_KEY_TO_ASCII, int, key_to_ascii, (int key), (key), S_KEY, rg_ck_i)
IO_R(IO_KEY_INKEY, int, key_inkey, (), (), S_KEY, rg_ck_i)
IO_R(IO_KEY_GET_PRESS_COUNT, int, key_get_press_count, (int key), (key), S_KEY, rg_ck_i)
IO_R(IO_KEY_QUEUE_NOT_EMPTY, int, key_queue_not_empty, (), (), S_KEY, rg_ck_i)
IO_R(IO_KEY_IS_DOWN, bool, key_is_down, (int key), (key), S_KEY, rg_ck_i)
IO_V(IO_MOUSE_UPDATE, mouse_update, (), (), S_MOUSE)
IO_V(IO_MOUSE_SET_POS, mouse_set_pos, (int x, int y), (x, y), S_MOUSE)
IO_V(IO_MOUSE_DI_READ, mouse_di_read, (), (), S_MOUSE)
IO_V(IO_MOUSE_INIT, mouse_init, (int w, int h), (w, h), S_MOUSE | S_OS)
IO_R(IO_MOUSE_DI_INIT, int, mouse_di_init, (), (), S_MOUSE, rg_ck_i)
IO_V(IO_MOUSE_MSG_HANDLER, mouse_msg_handler, (UINT msg, WPARAM wparam, LPARAM lparam), (msg, wparam, lparam), S_MOUSE)
IO_V(IO_MOUSE_CLOSE, mouse_close, (), (), S_MOUSE)
IO_V(IO_MOUSE_DI_CLOSE, mouse_di_close, (), (), S_MOUSE)
IO_V(IO_MOUSE_FLUSH, mouse_flush, (), (), S_MOUSE)
IO_V(IO_MOUSE_MARK_BUTTON, mouse_mark_button, (int button, bool down), (button, down), S_MOUSE)
IO_V(IO_MOUSE_CLEAR_CLICKS, mouse_clear_clicks, (), (), S_MOUSE)
IO_V(IO_MOUSE_MOVE_TO, mouse_move_to, (int x, int y), (x, y), S_MOUSE)
IO_R(IO_MOUSE_IS_DOWN, bool, mouse_is_down, (int button), (button), S_MOUSE, rg_ck_i)
IO_R(IO_MOUSE_WAS_DOUBLE_CLICKED, bool, mouse_was_double_clicked, (int button), (button), S_MOUSE, rg_ck_i)
IO_R(IO_MOUSE_TIME_SINCE_PRESS, int, mouse_time_since_press, (int button), (button), S_MOUSE, rg_ck_i)
IO_R(IO_MOUSE_WAS_PRESSED, bool, mouse_was_pressed, (int button), (button), S_MOUSE, rg_ck_i)
IO_R(IO_MOUSE_WAS_RELEASED, bool, mouse_was_released, (int button), (button), S_MOUSE, rg_ck_i)
IO_R(IO_OS_FIND_WINDOW_CALLBACK, BOOL, os_find_window_callback, (HWND hwnd, LPARAM title), (hwnd, title), S_OS, rg_ck_i)
IO_V(IO_TIMER_WAIT, timer_wait, (int ms), (ms), 0)
#ifdef RUST_INPUT_OS_CHECK
IO_R(IO_OS_GET_MAIN_WND, HWND, os_get_main_wnd, (), (), S_OS, ck_p)
#else
IO_R(IO_OS_GET_MAIN_WND, HWND, os_get_main_wnd, (), (), S_OS, x)
#endif
IO_R(IO_OS_FOREGROUND, bool, os_foreground, (), (), S_OS, rg_ck_i)
IO_V(IO_OS_ADD_MSG_HANDLER, os_add_msg_handler, (os_msg_handler handler), (handler), S_OS)
IO_V(IO_OS_POLL, os_poll, (), (), S_OS)
IO_R(IO_OS_PUMP_MESSAGES, int, os_pump_messages, (int unused), (unused), S_OS, rg_ck_i)
IO_V(IO_OS_INIT, os_init, (const char *name, const char *title), (name, title), S_OS)
IO_V(IO_OS_FIND_PREVIOUS_INSTANCE, os_find_previous_instance, (), (), S_OS)
IO_R(IO_OS_INIT_WINDOW, int, os_init_window, (int unused), (unused), S_OS, rg_ck_i)
IO_R(IO_OS_CREATE_WINDOW, int, os_create_window, (), (), S_OS, rg_ck_i)
LRESULT CALLBACK os_wndproc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam);
IO_R(IO_OS_WNDPROC, LRESULT, os_wndproc, (HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam), (hwnd, msg, wparam, lparam), S_OS, rg_ck_i)
IO_V(IO_OS_CLOSE_MAIN_WINDOW, os_close_main_window, (), (), S_OS)
IO_V(IO_OS_SEED_RANDOM, os_seed_random, (int seed), (seed), 0)
IO_R(IO_CPU_READ_TSC, unsigned int, cpu_read_tsc, (), (), 0, rg_ck_i)

#ifndef RUST_INPUT_OS_CHECK
void player_read_mouse_input(unsigned int *in) { rs_input_os_player_read_mouse_input(in); }
void camera_process_input(unsigned int *in) { rs_input_os_camera_process_input(in); }
int mouse_get_pos(int *x, int *y, int *z) { return rs_input_os_mouse_get_pos(x, y, z); }
void mouse_get_delta(int *dx, int *dy, int *dz) { rs_input_os_mouse_get_delta(dx, dy, dz); }
void clamp_int(int *v, int lo, int hi) { rs_input_os_clamp_int(v, lo, hi); }
void cpu_identify(int *family, int *mmx, int *amd3dnow, int *katmai, int *tsc, char *name, int *mhz)
{
    rs_input_os_cpu_identify(family, mmx, amd3dnow, katmai, tsc, name, mhz);
}
void PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram) { rs_input_os_PrintSystemInfo(tb, unused, test_ram); }
#else
static inline void io_extra_player_read_mouse_input(wl_ctx *) {}
static inline void io_extra_camera_process_input(wl_ctx *) {}
static inline void io_extra_mouse_get_pos(wl_ctx *) {}
static inline void io_extra_mouse_get_delta(wl_ctx *) {}
static inline void io_extra_clamp_int(wl_ctx *) {}
static inline void io_extra_cpu_identify(wl_ctx *) {}
static inline void io_extra_PrintSystemInfo(wl_ctx *) {}
#undef IO_SNAP_EXTRA
// As IO_V / IO_R, with the caller's buffers added to the snapshot (ADD: statements over c->snap).
#define IO_V_X(F, NAME, PARAMS, ARGS, SNAP, ADD)                                                                        \
    void NAME PARAMS                                                                                                    \
    {                                                                                                                   \
        rg_check k;                                                                                                     \
        wl_ctx *c = io_begin(&k, F, SNAP);                                                                              \
        if (!c) {                                                                                                       \
            cpp_##NAME ARGS;                                                                                            \
            return;                                                                                                     \
        }                                                                                                               \
        ADD;                                                                                                            \
        io_save(c, F);                                                                                                  \
        cpp_##NAME ARGS;                                                                                                \
        io_mid(c);                                                                                                      \
        rs_input_os_##NAME ARGS;                                                                                        \
        io_end(c, &k);                                                                                                  \
    }
IO_V_X(IO_PLAYER_READ_MOUSE_INPUT, player_read_mouse_input, (unsigned int *in), (in), S_INPUT,
       rg_snap_add(&c->snap, "in", in, 12))
IO_V_X(IO_CAMERA_PROCESS_INPUT, camera_process_input, (unsigned int *in), (in), S_INPUT | S_KEY | S_CAMERA,
       rg_snap_add(&c->snap, "in", in, 12))
IO_V_X(IO_MOUSE_GET_DELTA, mouse_get_delta, (int *dx, int *dy, int *dz), (dx, dy, dz), S_MOUSE,
       (rg_snap_add(&c->snap, "dx", dx, 4), rg_snap_add(&c->snap, "dy", dy, 4), rg_snap_add(&c->snap, "dz", dz, 4)))
IO_V_X(IO_CLAMP_INT, clamp_int, (int *v, int lo, int hi), (v, lo, hi), 0, rg_snap_add(&c->snap, "v", v, 4))
int mouse_get_pos(int *x, int *y, int *z)
{
    rg_check k;
    wl_ctx *c = io_begin(&k, IO_MOUSE_GET_POS, S_MOUSE);
    if (!c)
        return cpp_mouse_get_pos(x, y, z);
    rg_snap_add(&c->snap, "x", x, 4);
    rg_snap_add(&c->snap, "y", y, 4);
    rg_snap_add(&c->snap, "z", z, 4);
    io_save(c, IO_MOUSE_GET_POS);
    int v = cpp_mouse_get_pos(x, y, z);
    io_mid(c);
    int r = rs_input_os_mouse_get_pos(x, y, z);
    rg_ck_i(&k, "result", r, v);
    io_end(c, &k);
    return v;
}
void cpu_identify(int *family, int *mmx, int *amd3dnow, int *katmai, int *tsc, char *name, int *mhz)
{
    rg_check k;
    wl_ctx *c = input_os_check_heavy ? io_begin(&k, IO_CPU_IDENTIFY, 0) : NULL;
    if (!c) {
        if (!input_os_check_heavy)
            M.cpp[IO_CPU_IDENTIFY]++;
        cpp_cpu_identify(family, mmx, amd3dnow, katmai, tsc, name, mhz);
        return;
    }
    rg_snap_add(&c->snap, "family", family, 4);
    rg_snap_add(&c->snap, "mmx", mmx, 4);
    rg_snap_add(&c->snap, "amd3dnow", amd3dnow, 4);
    rg_snap_add(&c->snap, "katmai", katmai, 4);
    rg_snap_add(&c->snap, "tsc", tsc, 4);
    if (name)
        rg_snap_add(&c->snap, "name", name, 64);
    if (mhz)
        rg_snap_add(&c->snap, "mhz", mhz, 4);
    io_save(c, IO_CPU_IDENTIFY);
    cpp_cpu_identify(family, mmx, amd3dnow, katmai, tsc, name, mhz);
    io_mid(c);
    rs_input_os_cpu_identify(family, mmx, amd3dnow, katmai, tsc, name, mhz);
    io_end(c, &k);
}
void PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram)
{
    rg_check k;
    wl_ctx *c = input_os_check_heavy ? io_begin(&k, IO_PRINT_SYSTEM_INFO, 0) : NULL;
    if (!c) {
        if (!input_os_check_heavy)
            M.cpp[IO_PRINT_SYSTEM_INFO]++;
        cpp_PrintSystemInfo(tb, unused, test_ram);
        return;
    }
    io_save(c, IO_PRINT_SYSTEM_INFO);
    cpp_PrintSystemInfo(tb, unused, test_ram);
    io_mid(c);
    rs_input_os_PrintSystemInfo(tb, unused, test_ram);
    io_end(c, &k);
}
// The difftest reads the counters.
extern "C" void input_os_check_counts(int f, unsigned long long *checks, unsigned long long *diffs, unsigned long long *cpp)
{
    *checks = M.checks[f];
    *diffs = M.diffs[f];
    *cpp = M.cpp[f];
}
#endif

#endif // RUST_INPUT_OS
