// The differential test of the Rust port's module input_os (round 7, 2026-12-16; src/rust/notes/input_os.md), built
// and run by tools/rust-input_os-difftest.mjs. Not original code. No game files; nothing here touches the real
// desktop, keyboard, cursor or windows: every Win32 call of the units and the Rust goes to the fake world below
// (the glue is compiled with INPUT_OS_DIFFTEST, so its world shims call dt_<name>).
//
// The check build's arrangement out of the game: the four units with RUST_INPUT_OS_CHECK (their bodies cpp_*, their
// world calls through the recorder), the glue modern/rust_input_os.cpp in check mode (each public call: the C++ first,
// world calls made and recorded, then the Rust replaying them; results, the unit state and the lists compared), the
// Rust module, and this file: the fake world, the game's stand-ins, and random calls of every public function on
// random unit state. The two functions that are trace-only in the game (input_drain_events, player_input_frame) and
// os_atexit_nop are compared here directly: every byte of state saved, cpp_* run, the state swapped, rs_* run, compared.
// cpu_identify and PrintSystemInfo go through the glue with input_os_check_heavy = 1 (the fake clock ends their loops).
//
// argv: cases seed. Output: one row per function, "  <name>  <N> calls  <D> differences", then the total line. Exit
// code 0 only if there was no difference.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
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
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#define RG_SNAP_RANGES 96
#include "engine/rust/rust_glue.h"

extern "C" void input_os_check_counts(int f, unsigned long long *checks, unsigned long long *diffs, unsigned long long *cpp);
extern "C" int input_os_check_heavy;

// ---- Random -----------------------------------------------------------------------------------------------------------
static unsigned long long rng = 1;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 16);
}
static int pick(int n) { return (int)(rnd() % (unsigned)n); }
static bool chance(int pct) { return pick(100) < pct; }

// ---- The fake world (changed only by world calls, which only the C++ side makes in a check) ---------------------------
struct fake_world {
    unsigned clock_ms;          // timeGetTime
    int timer;                  // timer_get(1000)
    LONG msg_time;
    long long qpc;
    unsigned long long tsc;
    BYTE kbd[256];
    DWORD platform;
    POINT cursor;
    int metrics_w, metrics_h;
    int msgs_left;              // PeekMessage's queue
    unsigned msg_seed;
    int open_mutex, last_error, register_ok, module_null, path_kind, window_titles;
    int di_create_mode;         // 0 ok, 1 0x700 fails, 2 both fail, 3 CreateDevice fails, 4 SetDataFormat fails, 5 coop fails
    int di_state_mode;          // 0 ok, 1 INPUTLOST + Acquire fails, 2 NOTACQUIRED + Acquire fails
    int activate_handled;
    int exits, atexits, posts, sets, sleeps, cs_calls;
    unsigned long long log;     // a hash of every made world call that changes something
} W;
static void wlog(unsigned long long v) { W.log = (W.log ^ v) * 1099511628211ull; }

// The fake DirectInput objects (stateless: their results depend only on W's modes).
struct FakeDevice : IDirectInputDeviceA {
    STDMETHOD(QueryInterface)(REFIID, LPVOID *) { return E_NOINTERFACE; }
    STDMETHOD_(ULONG, AddRef)() { return 2; }
    STDMETHOD_(ULONG, Release)() { wlog(0xd1); return 1; }
    STDMETHOD(GetCapabilities)(LPDIDEVCAPS) { return 0; }
    STDMETHOD(EnumObjects)(LPDIENUMDEVICEOBJECTSCALLBACKA, LPVOID, DWORD) { return 0; }
    STDMETHOD(GetProperty)(REFGUID, LPDIPROPHEADER) { return 0; }
    STDMETHOD(SetProperty)(REFGUID, LPCDIPROPHEADER) { return 0; }
    STDMETHOD(Acquire)() { return W.di_state_mode ? E_FAIL : 0; }
    STDMETHOD(Unacquire)() { wlog(0xd2); return 0; }
    STDMETHOD(GetDeviceState)(DWORD n, LPVOID p)
    {
        if (W.di_state_mode == 1)
            return DIERR_INPUTLOST;
        if (W.di_state_mode == 2)
            return DIERR_NOTACQUIRED;
        DIMOUSESTATE *s = (DIMOUSESTATE *)p;
        s->lX = (int)(W.msg_seed % 41) - 20;
        s->lY = (int)(W.msg_seed % 37) - 18;
        s->lZ = (int)(W.msg_seed % 7) - 3;
        (void)n;
        return 0;
    }
    STDMETHOD(GetDeviceData)(DWORD, LPDIDEVICEOBJECTDATA, LPDWORD, DWORD) { return 0; }
    STDMETHOD(SetDataFormat)(LPCDIDATAFORMAT) { return W.di_create_mode == 4 ? E_FAIL : 0; }
    STDMETHOD(SetEventNotification)(HANDLE) { return 0; }
    STDMETHOD(SetCooperativeLevel)(HWND, DWORD) { return W.di_create_mode == 5 ? E_FAIL : 0; }
    STDMETHOD(GetObjectInfo)(LPDIDEVICEOBJECTINSTANCEA, DWORD, DWORD) { return 0; }
    STDMETHOD(GetDeviceInfo)(LPDIDEVICEINSTANCEA) { return 0; }
    STDMETHOD(RunControlPanel)(HWND, DWORD) { return 0; }
    STDMETHOD(Initialize)(HINSTANCE, DWORD, REFGUID) { return 0; }
};
static FakeDevice fake_device;
struct FakeDI : IDirectInputA {
    STDMETHOD(QueryInterface)(REFIID, LPVOID *) { return E_NOINTERFACE; }
    STDMETHOD_(ULONG, AddRef)() { return 2; }
    STDMETHOD_(ULONG, Release)() { wlog(0xd3); return 1; }
    STDMETHOD(CreateDevice)(REFGUID, LPDIRECTINPUTDEVICEA *out, LPUNKNOWN)
    {
        if (W.di_create_mode == 3)
            return E_FAIL;
        *out = &fake_device;
        return 0;
    }
    STDMETHOD(EnumDevices)(DWORD, LPDIENUMDEVICESCALLBACKA, LPVOID, DWORD) { return 0; }
    STDMETHOD(GetDeviceStatus)(REFGUID) { return 0; }
    STDMETHOD(RunControlPanel)(HWND, DWORD) { return 0; }
    STDMETHOD(Initialize)(HINSTANCE, DWORD) { return 0; }
};
static FakeDI fake_di;

extern "C" {
LONG dt_GetMessageTime() { return W.msg_time; }
DWORD dt_timeGetTime() { return W.clock_ms += 1 + pick(3); }
long long dt_time() { return 1700000000 + W.clock_ms; }
unsigned long long dt_rdtsc() { return W.tsc += 1000000000ull + pick(1000) * 1000ull; }
void dt_InitializeCriticalSection(CRITICAL_SECTION *) { W.cs_calls++; }
void dt_EnterCriticalSection(CRITICAL_SECTION *) { W.cs_calls++; }
void dt_LeaveCriticalSection(CRITICAL_SECTION *) { W.cs_calls++; }
void dt_DeleteCriticalSection(CRITICAL_SECTION *) { W.cs_calls++; }
BOOL dt_GetKeyboardState(BYTE *s) { memcpy(s, W.kbd, 256); return TRUE; }
BOOL dt_SetKeyboardState(BYTE *s) { memcpy(W.kbd, s, 256); wlog(s[VK_NUMLOCK] + 0x100); return TRUE; }
BOOL dt_GetVersionExA(OSVERSIONINFOA *i) { i->dwPlatformId = W.platform; i->dwMajorVersion = 4; return TRUE; }
int dt_atexit(void (*fn)()) { W.atexits++; wlog((unsigned long long)fn); return 0; }
void dt_Sleep(DWORD ms) { W.sleeps++; W.clock_ms += ms; wlog(ms); }
HMODULE dt_GetModuleHandleA(LPCSTR) { return W.module_null ? NULL : (HMODULE)0x400000; }
BOOL dt_GetCursorPos(POINT *p) { *p = W.cursor; return TRUE; }
BOOL dt_SetCursorPos(int x, int y) { W.cursor.x = x; W.cursor.y = y; wlog(x * 65536 + y); return TRUE; }
static const char *const titles[] = {"Notepad", "[run] - Sum -", "[run] - Sum-exp-clang -", "Summoner"};
int dt_GetWindowTextA(HWND hwnd, LPSTR text, int max)
{
    const char *t = titles[(size_t)hwnd % 4];
    int n = (int)strlen(t) < max - 1 ? (int)strlen(t) : max - 1;
    memcpy(text, t, n);
    text[n] = 0;
    return n;
}
BOOL dt_PeekMessageA(MSG *m, HWND, UINT, UINT, UINT)
{
    if (W.msgs_left <= 0)
        return FALSE;
    W.msgs_left--;
    static const UINT kinds[] = {WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEWHEEL,
                                 WM_ACTIVATE, WM_ACTIVATEAPP, WM_TIMER, WM_SYSCOMMAND, WM_USER + 5};
    W.msg_seed = W.msg_seed * 1103515245u + 12345u;
    m->hwnd = (HWND)0x1234;
    m->message = kinds[(W.msg_seed >> 8) % 11];
    m->wParam = (W.msg_seed >> 4) % 3 == 0 ? 0x2c : (W.msg_seed >> 12) & 0xff;
    m->lParam = (LPARAM)(((W.msg_seed >> 3) & 0x7f) << 16 | ((W.msg_seed & 1) << 24));
    m->time = W.clock_ms;
    m->pt.x = m->pt.y = 0;
    return TRUE;
}
BOOL dt_TranslateMessage(const MSG *m) { wlog(m->message + 0x2000); return TRUE; }
LRESULT dt_DispatchMessageA(const MSG *m) { return os_wndproc(m->hwnd, m->message, m->wParam, m->lParam); }
HANDLE dt_OpenMutexA(DWORD, BOOL, LPCSTR) { return W.open_mutex ? (HANDLE)0x77 : NULL; }
BOOL dt_ReleaseMutex(HANDLE h) { wlog((unsigned long long)h + 0x3000); return TRUE; }
HWND dt_FindWindowA(LPCSTR, LPCSTR) { return W.open_mutex == 2 ? NULL : (HWND)0x5678; }
BOOL dt_SetForegroundWindow(HWND h) { wlog((unsigned long long)h + 0x4000); return TRUE; }
void dt_exit(int code) { W.exits++; wlog(code + 0x5000); }
HANDLE dt_CreateMutexA(LPSECURITY_ATTRIBUTES, BOOL, LPCSTR) { return (HANDLE)0x99; }
DWORD dt_GetLastError() { return W.last_error; }
HRESULT dt_CoInitialize(LPVOID) { wlog(0x6000); return 0; }
DWORD dt_GetModuleFileNameA(HMODULE, LPSTR path, DWORD size)
{
    static const char *const paths[] = {"C:\\Games\\Summoner\\Sum.exe", "C:Sum-exp.exe", "D:/x/y/Sum-exp-clang-x64.exe",
                                        "C:\\noexe\\file.bin", "", "C:\\a\\.exe"};
    const char *p = paths[W.path_kind % 6];
    DWORD n = (DWORD)strlen(p) < size - 1 ? (DWORD)strlen(p) : size - 1;
    memcpy(path, p, n);
    path[n] = 0;
    return n;
}
BOOL dt_EnumWindows(WNDENUMPROC fn, LPARAM lparam)
{
    for (int i = 0; i < W.window_titles; i++)
        if (!fn((HWND)(size_t)i, lparam))
            return FALSE;
    return TRUE;
}
ATOM dt_RegisterClassExA(const WNDCLASSEXA *wc) { wlog(wc->style); return W.register_ok ? 0xc001 : 0; }
HICON dt_LoadIconA(HINSTANCE, LPCSTR) { return (HICON)0x111; }
HCURSOR dt_LoadCursorA(HINSTANCE, LPCSTR) { return (HCURSOR)0x222; }
HWND dt_CreateWindowExA(DWORD, LPCSTR, LPCSTR, DWORD, int x, int y, int, int, HWND, HMENU, HINSTANCE, LPVOID)
{
    wlog(x * 31 + y);
    return (HWND)0x1234;
}
int dt_GetSystemMetrics(int i) { return i == SM_CXSCREEN ? W.metrics_w : W.metrics_h; }
int dt_ShowCursor(BOOL) { wlog(0x7000); return -1; }
BOOL dt_ClipCursor(const RECT *) { wlog(0x7100); return TRUE; }
HWND dt_SetActiveWindow(HWND h) { wlog((unsigned long long)h + 0x7200); return NULL; }
BOOL dt_SetWindowPos(HWND, HWND after, int, int, int w, int h, UINT) { W.sets++; wlog((unsigned long long)after * 7 + w + h); return TRUE; }
BOOL dt_SetThreadPriority(HANDLE, int p) { wlog(p + 0x7300); return TRUE; }
void dt_PostQuitMessage(int c) { wlog(c + 0x7400); }
LRESULT dt_DefWindowProcA(HWND, UINT msg, WPARAM w, LPARAM l) { return (LRESULT)(msg * 3 + w * 5 + l); }
BOOL dt_PostMessageA(HWND, UINT msg, WPARAM, LPARAM) { W.posts++; wlog(msg + 0x7500); return TRUE; }
DWORD dt_GetPriorityClass(HANDLE) { return NORMAL_PRIORITY_CLASS; }
int dt_GetThreadPriority(HANDLE) { return 0; }
BOOL dt_SetPriorityClass(HANDLE, DWORD c) { wlog(c + 0x7600); return TRUE; }
void dt_GlobalMemoryStatus(MEMORYSTATUS *m) { m->dwTotalPhys = (SIZE_T)(8ull << 30) + W.clock_ms; m->dwMemoryLoad = 5; }
BOOL dt_QueryPerformanceCounter(LARGE_INTEGER *v) { v->QuadPart = W.qpc += 1000 + pick(100); return TRUE; }
BOOL dt_QueryPerformanceFrequency(LARGE_INTEGER *v) { v->QuadPart = 10000000; return TRUE; }
HRESULT dt_DirectInputCreateA(HINSTANCE, DWORD version, LPDIRECTINPUT *out, LPUNKNOWN)
{
    if (W.di_create_mode == 2 || (W.di_create_mode == 1 && version == 0x700))
        return E_FAIL;
    *out = &fake_di;
    return 0;
}
}

// ---- The game's stand-ins ----------------------------------------------------------------------------------------------
// State both sides read and write through calls (added to every snapshot: dt_snap_extra).
struct standin_state {
    unsigned console_hash;   // print_to_console
    int screen_w, interface_screen, msgbox, over_panel, editor_no_window, fullscreen;
    int key_bind_shift;      // modern_key_bind: code + shift (0 = identity)
    int poll_left, poll_key, iface_calls, iface_eats;
    int ui_calls, ui_clear, ui_eats;   // ui_process, the script editor's input (round 13)
    unsigned camera_frames;
} D;
void dt_snap_extra(rg_snapshot *s)
{
    rg_snap_add(s, "dt.console_hash", &D.console_hash, sizeof D.console_hash);
}

int timer_get(int scale) { return W.timer += pick(4) * (scale / 1000); }
void print_to_console(const char *text, int) { D.console_hash = D.console_hash * 31 + (unsigned)strlen(text) * 7 + (unsigned char)text[strlen(text) / 2]; }
int gr_screen_width() { return D.screen_w; }
int interface_get_screen() { return D.interface_screen; }
bool ui_message_box_is_active() { return D.msgbox != 0; }
bool interface_mouse_over_panel() { return D.over_panel != 0; }
bool script_editor_no_window_open() { return D.editor_no_window != 0; }
bool interface_screen_is_fullscreen() { return D.fullscreen != 0; }
int PollInputEvents()
{
    if (D.poll_left <= 0)
        return 0;
    D.poll_left--;
    return D.poll_key = (D.poll_key * 13 + 7) & 0x1ff;
}
int interface_frame(int key)
{
    D.iface_calls++;
    return (key % 3 == 0 || D.iface_eats) ? 0 : key;
}
int ui_process(int key, bool clear_clicks)
{
    D.ui_calls = D.ui_calls * 31 + key + 1;
    D.ui_clear += clear_clicks;
    return key == 0 || D.ui_eats ? 0 : key + 0x200;
}
int modern_key_bind(int code) { return D.key_bind_shift && code >= 0 && code < 0x80 ? (code + D.key_bind_shift) & 0xff : code; }
int modern_key_physical(int code) { return (code & 0xff) ^ (D.key_bind_shift & 1); }
void modern_mouse_button(int button, bool down) { mouse_mark_button(button == 2 && D.key_bind_shift ? 0 : button, down); }
static int agent_mode;   // [Debug] Agent: both sides read it once per run, so it is the seed's (odd seeds on)
int modern_ini_int(const char *section, const char *key, int def)
{
    if (strcmp(key, "Agent") == 0)
        return strcmp(section, "Debug") == 0 ? agent_mode : def;
    return strcmp(key, "MultiInstance") == 0 ? (int)(W.msg_seed & 1) : def;
}
bool modern_window_activate(HWND, bool active) { return W.activate_handled && active; }
BOOL modern_screen_to_client(HWND, POINT *p)
{
    p->x -= 100;
    p->y -= 50;
    return TRUE;
}
BOOL modern_client_to_screen(HWND, POINT *p)
{
    p->x += 100;
    p->y += 50;
    return TRUE;
}
void exp_log(const char *fmt, ...)
{
    static int shown;
    char line[1200];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    if (strstr(line, "differs") && shown < 16) {
        shown++;
        fprintf(stderr, "%s\n", line);
    }
}
void modern_log(const char *, ...) {}
static float movement_args[4];
static int movement_calls;
void movement_init(float a, float b, float c, float d)
{
    movement_args[0] = a, movement_args[1] = b, movement_args[2] = c, movement_args[3] = d;
    movement_calls++;
    wlog(rg_fbits(a) ^ rg_fbits(b) * 3 ^ rg_fbits(c) * 5 ^ rg_fbits(d) * 7);
}
// The console (os unit: ccmd_sysinfo; input unit: ccmd_slew) and the text buffer.
console_command::console_command(const char *n, const char *h, void (*f)()) : name(n), description(h), callback(f) {}
int calling_a_command_function, checking_status_for_command, doing_help_for_comand;
TextBuffer::TextBuffer(char *b, int s, int m) : buf(b), external(true), size(s), length(0), max_lines(m), num_lines(1) {}
TextBuffer::~TextBuffer() {}
char *TextBuffer::get_text() { return buf; }
void TextBuffer_printf(TextBuffer *tb, const char *fmt, ...)
{
    char text[1024];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(text, sizeof text, fmt, ap);
    va_end(ap);
    int n = (int)strlen(text);
    if (tb->length + n < tb->size - 1) {
        memcpy(tb->buf + tb->length, text, n + 1);
        tb->length += n;
    }
}
// RealtimeTimer (vsdk/timestamp.cpp's logic, over a ticker the difftest sets).
int Timestamp_realtime_ticker;
// MAX_TIME, HALF_MAX_TIME: vsdk/os/timestamp.h
void RealtimeTimer::SetTimeout(int ms) { value = ms >= 0 ? (Timestamp_realtime_ticker + ms) % MAX_TIME : -1; }
bool RealtimeTimer::elapsed()
{
    if (value < 0)
        return false;
    if (value > Timestamp_realtime_ticker)
        return value - Timestamp_realtime_ticker > HALF_MAX_TIME;
    return Timestamp_realtime_ticker - value <= HALF_MAX_TIME;
}
int RealtimeTimer::GetRemainingTime()
{
    if (value < 0)
        return MAX_TIME;
    return value - Timestamp_realtime_ticker;
}
RealtimeTimer::RealtimeTimer() : value(-1) {}
GameTimer::GameTimer() : value(-1) {}
// The camera: the four methods the input unit calls, over its fields (game_camera is in the snapshot).
camera::camera() {}
camera::~camera() {}
camera game_camera;
void camera::frame() { D.camera_frames++; }
void camera::set_input(float yaw, float zoom, float elevation)
{
    input_yaw = yaw;
    float *f = &input_yaw;
    f[1] = zoom;
    f[2] = elevation;
}
void camera::push_state()
{
    unsigned *f = (unsigned *)&input_yaw;
    f[3] = f[3] * 3 + flags;
    flags |= 0x100000;
}
void camera::pop_state()
{
    unsigned *f = (unsigned *)&input_yaw;
    f[3] = f[3] * 5 + 1;
    flags &= ~0x100000u;
}
void camera::set_follow_flags(bool a, bool b) { flags = (flags & ~0x13u) | (a ? 2 : 0) | (b ? 0x10 : 0); }
// The rest of the game the units name.
int game_flags, cur_level_index, exp_mouse_raw_x, exp_mouse_raw_y, exp_repro_virtual;
bool move_target_decal_visible;
unsigned int player_input[3];
mp_player *mp_local_player;
SummonerOptions Summoner_options;
static mp_player local_player;

// The units' data (no header declares these).
struct key_tables_mirror {
    unsigned short queue[16];
    unsigned int queue_times[16], timestamps[256], total[256], checked[256];
    int press_counts[256], release_counts[256], queue_head, queue_tail;
};
extern key_tables_mirror key_tab;   // (declared with the unit's type there; the same bytes)
extern bool key_repeat_enabled, key_down_state[256], key_inited, key_numlock_restore, key_numlock_fix_enabled,
    key_debug_modifier;
extern int key_last_released, key_last_pressed, key_layout;
extern unsigned int key_last_event_time;
extern LPDIRECTINPUT mouse_dinput;
extern LPDIRECTINPUTDEVICE mouse_di_device;
extern char os_mutex_name[0x80], os_window_title[0x80], os_window_class[0x88];
extern os_msg_handler os_msg_handlers[32];
extern int os_prev_instance_found, os_inited, os_num_msg_handlers;
extern HANDLE os_instance_mutex, os_main_thread;
extern bool player_mouse_held, camera_edge_mouse_held, camera_edge_turn_blocked;

// ---- Random state ----------------------------------------------------------------------------------------------------
static void dt_handler(UINT msg, WPARAM w, LPARAM l) { wlog(msg * 17 + w * 3 + l); }
static void reset_handlers()
{
    os_num_msg_handlers = 0;
    os_msg_handlers[os_num_msg_handlers++] = key_msg_handler;
    os_msg_handlers[os_num_msg_handlers++] = mouse_msg_handler;
    os_msg_handlers[os_num_msg_handlers++] = dt_handler;
}
static void randomize()
{
    // the world's modes
    W.platform = chance(50) ? VER_PLATFORM_WIN32_NT : VER_PLATFORM_WIN32_WINDOWS;
    W.cursor.x = pick(2200) - 100;
    W.cursor.y = pick(1300) - 100;
    W.metrics_w = chance(80) ? 1920 : pick(4000);
    W.metrics_h = chance(80) ? 1080 : pick(3000);
    W.msg_time = (LONG)(W.clock_ms - pick(50) + 10);
    W.open_mutex = pick(3);
    W.last_error = chance(30) ? ERROR_ALREADY_EXISTS : 0;
    W.register_ok = chance(85);
    W.module_null = chance(5);
    W.path_kind = pick(6);
    W.window_titles = pick(5);
    W.di_create_mode = pick(6);
    W.di_state_mode = pick(3);
    W.activate_handled = chance(40);
    W.msg_seed = rnd();
    for (int i = 0; i < 256; i++)
        W.kbd[i] = chance(10) ? (BYTE)rnd() : 0;
    W.kbd[VK_NUMLOCK] = (BYTE)(chance(80) ? pick(3) : rnd());
    // the keyboard
    key_inited = chance(92);
    key_layout = pick(6);
    key_repeat_enabled = chance(70);
    key_numlock_fix_enabled = chance(30);
    key_debug_modifier = chance(30);
    key_numlock_restore = chance(30);
    for (int i = 0; i < 256; i++) {
        key_down_state[i] = chance(8);
        key_tab.timestamps[i] = W.timer - pick(3000);
        key_tab.checked[i] = W.timer - pick(4);
        key_tab.total[i] = pick(100);
        key_tab.press_counts[i] = pick(3);
        key_tab.release_counts[i] = pick(3);
    }
    if (chance(30))   // a few repeats of the same key, so key_down_time sees long and short gaps
        for (int i = 0xc8; i <= 0xd0; i++)
            key_tab.checked[i] = W.timer - pick(2000);
    if (chance(25)) {
        // one arrow key at 1.0 (checked within 1 ms, down) and its opposite at a tiny fraction (held 1 ms over 2^25 ms,
        // up): 1.0 - 3e-8 truncates to 0 in double and to 1 in float (camera_key_yaw / camera_key_zoom)
        static const int pairs[4][2] = {{0xcb, 0xcd}, {0xcd, 0xcb}, {0xd0, 0xc8}, {0xc8, 0xd0}};
        const int *pr = pairs[pick(4)];
        key_down_state[pr[0]] = true;
        key_tab.checked[pr[0]] = W.timer;
        key_down_state[pr[1]] = false;
        key_tab.checked[pr[1]] = W.timer - (1 << 25);
        key_tab.total[pr[1]] = 1;
    }
    key_tab.queue_head = pick(16);
    key_tab.queue_tail = chance(30) ? key_tab.queue_head : pick(16);
    for (int i = 0; i < 16; i++) {
        key_tab.queue[i] = (unsigned short)rnd();
        key_tab.queue_times[i] = rnd();
    }
    // the mouse
    mouse_inited = chance(92);
    mouse_use_cursor = chance(85) ? 1 : 0;
    mouse_screen_w = chance(90) ? 1024 + pick(900) : pick(3);
    mouse_screen_h = chance(90) ? 768 + pick(400) : pick(3);
    mouse_double_click_time = chance(90) ? 400 : pick(1000);
    for (int i = 0; i < 3; i++) {
        mouse_button *b[2] = {&mouse_buttons[i], &mouse_buttons_live[i]};
        for (mouse_button *m : b) {
            m->down = chance(40);
            m->double_clicked = chance(20);
            m->presses = chance(60) ? 0 : pick(3);
            m->releases = chance(60) ? 0 : pick(3);
            m->timer.value = chance(20) ? -1 : Timestamp_realtime_ticker + pick(900) - 450;
        }
    }
    mouse_x = pick(2000);
    mouse_y = pick(1200);
    mouse_z = pick(100) - 50;
    mouse_wheel = pick(600) - 300;
    mouse_prev_x = pick(2000);
    mouse_prev_y = pick(1200);
    mouse_last_z = pick(100) - 50;
    keep_mouse_centered = chance(30);
    mouse_hidden = chance(30);
    mouse_di_active = chance(50);
    mouse_di_device = mouse_di_active || chance(60) ? &fake_device : NULL;   // active means a device (the original would crash)
    mouse_dinput = chance(60) ? &fake_di : NULL;
    Timestamp_realtime_ticker += pick(500);
    // the os unit
    is_main_wnd_active = chance(60);
    main_wnd = (HWND)0x1234;
    os_inited = 0;
    // the input unit and the game
    static const int flag_bits[] = {0, GF_SINGLE_PLAYER, GF_CONVERSATION, GF_NO_INPUT, GF_PARTY_DEAD, 0x80, 0x101};
    game_flags = flag_bits[pick(7)] | (chance(50) ? GF_SINGLE_PLAYER : 0);
    cur_level_index = chance(20) ? 4 : pick(40);
    D.screen_w = chance(90) ? 1024 + pick(900) : pick(10);
    exp_mouse_raw_x = chance(30) ? pick(4) : chance(30) ? D.screen_w - pick(5) : pick(2000);
    exp_mouse_raw_y = pick(1200);
    exp_repro_virtual = chance(30);
    D.interface_screen = pick(24);
    D.msgbox = chance(10);
    D.over_panel = chance(30);
    D.editor_no_window = chance(50);
    D.fullscreen = chance(15);
    D.key_bind_shift = chance(70) ? 0 : pick(4);
    D.poll_left = pick(5);
    D.iface_eats = chance(30);
    D.ui_eats = chance(30);
    player_mouse_held = chance(50);
    camera_edge_mouse_held = chance(30);
    camera_edge_turn_blocked = chance(30);
    move_target_decal_visible = chance(50);
    for (int i = 0; i < 3; i++)
        player_input[i] = chance(50) ? rnd() : 0;
    game_camera.flags = rnd();
    Summoner_options.invert_camera = chance(30);
    Summoner_options.camera_speed = 1.0f + (float)pick(1000) / 1000.0f;
    mp_local_player = chance(50) ? &local_player : NULL;
    local_player.type = pick(8);
    calling_a_command_function = chance(60);
    checking_status_for_command = chance(50);
    doing_help_for_comand = chance(40);
    W.timer += pick(50);
    W.clock_ms += pick(50);
}

// ---- Direct comparison of the trace-only functions -------------------------------------------------------------------
struct range {
    void *p;
    size_t n;
};
static range ranges[64];
static int nranges;
static void add(void *p, size_t n) { ranges[nranges++] = {p, n}; }
static unsigned char s0[65536], s1[65536];
static void save(unsigned char *b)
{
    size_t o = 0;
    for (int i = 0; i < nranges; i++)
        memcpy(b + o, ranges[i].p, ranges[i].n), o += ranges[i].n;
}
static void load(const unsigned char *b)
{
    size_t o = 0;
    for (int i = 0; i < nranges; i++)
        memcpy(ranges[i].p, b + o, ranges[i].n), o += ranges[i].n;
}
static size_t total() { size_t o = 0; for (int i = 0; i < nranges; i++) o += ranges[i].n; return o; }
static void setup_ranges()
{
    add(&W, sizeof W);
    add(&D, sizeof D);
    add(&key_tab, sizeof key_tab);
    add(key_down_state, sizeof key_down_state);
    add(mouse_buttons, sizeof mouse_buttons);
    add(mouse_buttons_live, sizeof mouse_buttons_live);
    add(&mouse_x, sizeof mouse_x);
    add(&mouse_y, sizeof mouse_y);
    add(&mouse_z, sizeof mouse_z);
    add(&mouse_dx, sizeof mouse_dx);
    add(&mouse_dy, sizeof mouse_dy);
    add(&mouse_dz, sizeof mouse_dz);
    add(&mouse_prev_x, sizeof mouse_prev_x);
    add(&mouse_prev_y, sizeof mouse_prev_y);
    add(&mouse_last_z, sizeof mouse_last_z);
    add(&player_mouse_held, sizeof player_mouse_held);
    add(&camera_edge_mouse_held, sizeof camera_edge_mouse_held);
    add(&camera_edge_turn_blocked, sizeof camera_edge_turn_blocked);
    add(&move_target_decal_visible, sizeof move_target_decal_visible);
    add(player_input, sizeof player_input);
    add(&game_camera, sizeof game_camera);
    add(&rng, sizeof rng);   // the fake clock draws random steps: both sides must draw the same
}
static unsigned long long direct_calls[IO_COUNT], direct_diffs[IO_COUNT];
static void direct(int f, void (*cpp)(), void (*rs)())
{
    save(s0);
    cpp();
    save(s1);
    load(s0);
    rs();
    direct_calls[f]++;
    size_t n = total();
    unsigned char now[65536];
    save(now);
    if (memcmp(now, s1, n)) {
        direct_diffs[f]++;
        if (direct_diffs[f] <= 3) {
            size_t o = 0;
            while (o < n && now[o] == s1[o])
                o++;
            fprintf(stderr, "direct %d differs at byte %zu\n", f, o);
        }
    }
    load(s1);
}
static void rs_atexit_nop() { rs_input_os_os_atexit_nop(); }
static void cpp_atexit_nop() {}

// ---- The driver ------------------------------------------------------------------------------------------------------
static const char *const names[IO_COUNT] = {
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
static int rand_key() { return chance(80) ? pick(256) : chance(50) ? -pick(5) - 1 : 256 + pick(10); }
static int rand_code()
{
    static const int interesting[] = {0, 0x01, 0x10, 0x11, 0x15, 0x1d, 0x1e, 0x27, 0x29, 0x2a, 0x2c, 0x32, 0x33, 0x36,
                                      0x38, 0x56, 0x7e, 0x7f, 0x9d, 0xaa, 0xb7, 0xb8, 0xc5};
    if (chance(50))
        return interesting[pick(sizeof interesting / sizeof interesting[0])];
    return chance(85) ? pick(256) : rnd() & 0xffff;
}
static int rand_lparam() { return (int)((pick(256) << 16) | (chance(30) ? 0x1000000 : 0) | (rnd() & 0xffff)); }
static UINT rand_msg()
{
    static const UINT m[] = {WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_KILLFOCUS, WM_SETFOCUS, WM_LBUTTONDOWN,
                             WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, 0x20a, 0x203, 0x20b,
                             WM_ACTIVATE, WM_ACTIVATEAPP, WM_DESTROY, WM_SYSCOMMAND, WM_TIMER, WM_PALETTEISCHANGING,
                             WM_PALETTECHANGED, WM_DISPLAYCHANGE, WM_QUERYNEWPALETTE, WM_PAINT, WM_USER};
    return m[pick(sizeof m / sizeof m[0])];
}
static WPARAM rand_wparam(UINT msg)
{
    if (msg == WM_SYSCOMMAND)
        return chance(50) ? SC_SCREENSAVE : SC_MINIMIZE;
    if (msg == WM_ACTIVATE)
        return pick(4) | (chance(20) ? 0x10000 : 0);
    if (msg == 0x20a)
        return (WPARAM)(unsigned short)(pick(1000) - 500) << 16;
    return chance(20) ? 0x2c : pick(256);
}

static void one_case()
{
    randomize();
    int f = pick(IO_COUNT);
    static int trace = getenv("DT_TRACE") != NULL;
    if (trace)
        fprintf(stderr, "case %s\n", names[f]);
    char textbuf[2048];
    TextBuffer tb(textbuf, sizeof textbuf, 0);
    int a = 0, b = 0, c = 0;
    switch (f) {
    case IO_CMD_SLEW: cmd_slew(); break;
    case IO_INPUT_DRAIN_EVENTS: direct(f, cpp_input_drain_events, rs_input_os_input_drain_events); break;
    case IO_PLAYER_INPUT_FRAME: direct(f, cpp_player_input_frame, rs_input_os_player_input_frame); break;
    case IO_PLAYER_READ_MOUSE_INPUT: player_read_mouse_input(player_input); break;
    case IO_CAMERA_PROCESS_INPUT: camera_process_input(player_input); break;
    case IO_CAMERA_KEY_YAW: camera_key_yaw(); break;
    case IO_CAMERA_KEY_ZOOM: camera_key_zoom(); break;
    case IO_CAMERA_KEY_EXTRA_AXIS: camera_key_extra_axis(); break;
    case IO_SLEW_SET_ENABLED: slew_set_enabled(pick(3) - 1); break;
    case IO_KEY_MARK: key_mark(rand_code(), pick(2), pick(40) - 5); break;
    case IO_KEY_REMAP_LAYOUT: key_remap_layout(rand_code()); break;
    case IO_KEY_NUMLOCK_OFF: key_numlock_off(); break;
    case IO_KEY_ON_KEYDOWN: key_on_keydown(chance(15) ? VK_SNAPSHOT : pick(256), rand_lparam(), pick(30)); break;
    case IO_KEY_ON_KEYUP: key_on_keyup(chance(15) ? VK_SNAPSHOT : pick(256), rand_lparam(), pick(30)); break;
    case IO_KEY_INIT: key_init(pick(6), chance(50)); reset_handlers(); break;
    case IO_KEY_CLOSE: key_close(); break;
    case IO_KEY_NUMLOCK_ON: key_numlock_on(); break;
    case IO_KEY_MSG_HANDLER: {
        UINT m = rand_msg();
        key_msg_handler(m, rand_wparam(m), (LPARAM)rand_lparam());
        break;
    }
    case IO_KEY_NUMLOCK_FIX: key_numlock_fix(); break;
    case IO_KEY_NUMLOCK_IS_ON: key_numlock_is_on(); break;
    case IO_KEY_FLUSH: key_flush(); break;
    case IO_KEY_DOWN_TIME: key_down_time(rand_key()); break;
    case IO_KEY_TO_ASCII: key_to_ascii(rand_code() | (chance(40) ? KEY_SHIFTED : 0)); break;
    case IO_KEY_INKEY: key_inkey(); break;
    case IO_KEY_GET_PRESS_COUNT: key_get_press_count(rand_key()); break;
    case IO_KEY_QUEUE_NOT_EMPTY: key_queue_not_empty(); break;
    case IO_KEY_IS_DOWN: key_is_down(pick(256)); break;
    case IO_MOUSE_UPDATE: mouse_update(); break;
    case IO_MOUSE_SET_POS: mouse_set_pos(pick(2000) - 100, pick(1200) - 100); break;
    case IO_MOUSE_DI_READ: mouse_di_read(); break;
    case IO_MOUSE_INIT:
        mouse_init(640 + pick(1300), 480 + pick(700));
        reset_handlers();
        break;
    case IO_MOUSE_DI_INIT: mouse_di_init(); break;
    case IO_MOUSE_MSG_HANDLER: {
        UINT m = rand_msg();
        mouse_msg_handler(m, rand_wparam(m), (LPARAM)rand_lparam());
        break;
    }
    case IO_MOUSE_CLOSE: mouse_close(); break;
    case IO_MOUSE_DI_CLOSE: mouse_di_close(); break;
    case IO_MOUSE_FLUSH: mouse_flush(); break;
    case IO_MOUSE_MARK_BUTTON: mouse_mark_button(pick(5) - 1, chance(50)); break;
    case IO_MOUSE_CLEAR_CLICKS: mouse_clear_clicks(); break;
    case IO_MOUSE_GET_POS: mouse_get_pos(&a, &b, &c); break;
    case IO_MOUSE_MOVE_TO: mouse_move_to(chance(30) ? mouse_x : pick(2000), chance(30) ? mouse_y : pick(1200)); break;
    case IO_MOUSE_IS_DOWN: mouse_is_down(pick(3)); break;
    case IO_MOUSE_WAS_DOUBLE_CLICKED: mouse_was_double_clicked(pick(3)); break;
    case IO_MOUSE_TIME_SINCE_PRESS: mouse_time_since_press(pick(3)); break;
    case IO_MOUSE_WAS_PRESSED: mouse_was_pressed(pick(3)); break;
    case IO_MOUSE_WAS_RELEASED: mouse_was_released(pick(3)); break;
    case IO_MOUSE_GET_DELTA: mouse_get_delta(&a, &b, &c); break;
    case IO_CLAMP_INT: a = pick(3000) - 1000; clamp_int(&a, pick(200) - 100, pick(2000) - 100); break;
    case IO_OS_FIND_WINDOW_CALLBACK: os_find_window_callback((HWND)(size_t)pick(4), (LPARAM)(chance(70) ? "[run] - Sum" : chance(50) ? "" : "zzz")); break;
    case IO_TIMER_WAIT: timer_wait(pick(100)); break;
    case IO_OS_GET_MAIN_WND: os_get_main_wnd(); break;
    case IO_OS_FOREGROUND: os_foreground(); break;
    case IO_OS_ADD_MSG_HANDLER: os_add_msg_handler(chance(50) ? dt_handler : key_msg_handler); reset_handlers(); break;
    case IO_OS_POLL: W.msgs_left = pick(4); os_poll(); break;
    case IO_OS_PUMP_MESSAGES: W.msgs_left = pick(5); os_pump_messages(pick(3)); break;
    case IO_OS_INIT: os_init(chance(50) ? "Summoner" : "SumTest", chance(50) ? "Summoner" : "Summoner (test)"); reset_handlers(); break;
    case IO_OS_FIND_PREVIOUS_INSTANCE: os_find_previous_instance(); break;
    case IO_OS_INIT_WINDOW: os_init_window(0); break;
    case IO_OS_CREATE_WINDOW: os_create_window(); break;
    case IO_OS_WNDPROC: {
        UINT m = rand_msg();
        os_wndproc((HWND)0x1234, m, rand_wparam(m), (LPARAM)rand_lparam());
        break;
    }
    case IO_OS_ATEXIT_NOP: direct(f, cpp_atexit_nop, rs_atexit_nop); break;
    case IO_OS_CLOSE_MAIN_WINDOW: os_close_main_window(); break;
    case IO_OS_SEED_RANDOM: os_seed_random(chance(50) ? -1 : (int)rnd()); break;
    case IO_CPU_READ_TSC: cpu_read_tsc(); break;
    case IO_CPU_IDENTIFY: {
        int fam, mmx, amd, kat, tsc, mhz;
        char name[64];
        memset(name, 0x55, sizeof name);
        cpu_identify(&fam, &mmx, &amd, &kat, &tsc, chance(80) ? name : NULL, chance(70) ? &mhz : NULL);
        break;
    }
    case IO_PRINT_SYSTEM_INFO: PrintSystemInfo(&tb, 1, chance(30)); break;
    }
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 20000;
    rng = argc > 2 ? strtoull(argv[2], NULL, 10) * 2654435761ull + 1 : 1;
    agent_mode = argc > 2 ? (int)(strtoull(argv[2], NULL, 10) & 1) : 1;
    input_os_check_heavy = 1;
    setup_ranges();
    reset_handlers();
    for (int i = 0; i < cases; i++)
        one_case();
    unsigned long long total_diffs = 0;
    for (int f = 0; f < IO_COUNT; f++) {
        unsigned long long checks, diffs, cpp;
        input_os_check_counts(f, &checks, &diffs, &cpp);
        checks += direct_calls[f];
        diffs += direct_diffs[f];
        printf("  %-26s %llu calls %llu differences\n", names[f], checks, diffs);
        total_diffs += diffs;
    }
    printf("input_os difftest: %d cases: %llu differences\n", cases, total_diffs);
    return total_diffs ? 1 : 0;
}
