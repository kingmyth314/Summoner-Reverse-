// engine/rust/input_os_rust.h - the Rust port's module input_os (round 7, 2026-12-16; src/rust/notes/input_os.md):
// the input unit (game/unnamed_input_0x4343a0.cpp), the keyboard (vsdk/unnamed_key_0x5093a0.cpp), the mouse
// (vsdk/unnamed_mouse_0x500a30.cpp) and the os unit (vsdk/unnamed_os_0x530b90.cpp). Not original source.
//
// Included by the four units (at the end of their includes) and by the glue modern/rust_input_os.cpp, only under
// RUST_INPUT_OS. It declares:
//   1. the C++ reference bodies (cpp_<name>, the units' rename windows) and the Rust bodies (rs_input_os_<name>);
//   2. the world shims input_os_w_<call>: every call of the units that reads the clock, changes or asks the OS, or can
//      call back into the game. The Rust calls them in every build; under RUST_INPUT_OS_CHECK the units' C++ calls them
//      too (the #defines at the end, active only in a unit, INPUT_OS_UNIT). Outside a comparison they only make the
//      call. In a comparison the C++ runs first and its world calls are made and recorded (result and out-bytes);
//      the Rust then replays them: it gets the C++'s results and makes no call, and the two lists must agree;
//   3. the function indices of the module's report.
#ifndef ENGINE_RUST_INPUT_OS_RUST_H
#define ENGINE_RUST_INPUT_OS_RUST_H

#include <windows.h>
#include <time.h>

class TextBuffer;

// ---- The function indices (the report's order; also the Rust's counter slots) ----------------------------------------
enum {
    IO_CMD_SLEW, IO_INPUT_DRAIN_EVENTS, IO_PLAYER_INPUT_FRAME, IO_PLAYER_READ_MOUSE_INPUT, IO_CAMERA_PROCESS_INPUT,
    IO_CAMERA_KEY_YAW, IO_CAMERA_KEY_ZOOM, IO_CAMERA_KEY_EXTRA_AXIS, IO_SLEW_SET_ENABLED,
    IO_KEY_MARK, IO_KEY_REMAP_LAYOUT, IO_KEY_NUMLOCK_OFF, IO_KEY_ON_KEYDOWN, IO_KEY_ON_KEYUP, IO_KEY_INIT, IO_KEY_CLOSE,
    IO_KEY_NUMLOCK_ON, IO_KEY_MSG_HANDLER, IO_KEY_NUMLOCK_FIX, IO_KEY_NUMLOCK_IS_ON, IO_KEY_FLUSH, IO_KEY_DOWN_TIME,
    IO_KEY_TO_ASCII, IO_KEY_INKEY, IO_KEY_GET_PRESS_COUNT, IO_KEY_QUEUE_NOT_EMPTY, IO_KEY_IS_DOWN,
    IO_MOUSE_UPDATE, IO_MOUSE_SET_POS, IO_MOUSE_DI_READ, IO_MOUSE_INIT, IO_MOUSE_DI_INIT, IO_MOUSE_MSG_HANDLER,
    IO_MOUSE_CLOSE, IO_MOUSE_DI_CLOSE, IO_MOUSE_FLUSH, IO_MOUSE_MARK_BUTTON, IO_MOUSE_CLEAR_CLICKS, IO_MOUSE_GET_POS,
    IO_MOUSE_MOVE_TO, IO_MOUSE_IS_DOWN, IO_MOUSE_WAS_DOUBLE_CLICKED, IO_MOUSE_TIME_SINCE_PRESS, IO_MOUSE_WAS_PRESSED,
    IO_MOUSE_WAS_RELEASED, IO_MOUSE_GET_DELTA, IO_CLAMP_INT,
    IO_OS_FIND_WINDOW_CALLBACK, IO_TIMER_WAIT, IO_OS_GET_MAIN_WND, IO_OS_FOREGROUND, IO_OS_ADD_MSG_HANDLER, IO_OS_POLL,
    IO_OS_PUMP_MESSAGES, IO_OS_INIT, IO_OS_FIND_PREVIOUS_INSTANCE, IO_OS_INIT_WINDOW, IO_OS_CREATE_WINDOW, IO_OS_WNDPROC,
    IO_OS_ATEXIT_NOP, IO_OS_CLOSE_MAIN_WINDOW, IO_OS_SEED_RANDOM, IO_CPU_READ_TSC, IO_CPU_IDENTIFY, IO_PRINT_SYSTEM_INFO,
    IO_COUNT
};

// ---- Public names no header declares (the units call them before their definitions once renamed) ------------------------
void mouse_msg_handler(UINT msg, WPARAM wparam, LPARAM lparam);
unsigned int cpu_read_tsc();
void cpu_identify(int *family, int *mmx, int *amd3dnow, int *katmai, int *tsc, char *name, int *mhz);
void PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram);

// ---- The C++ reference bodies (the rename windows of the four units) ----------------------------------------------------
void cpp_cmd_slew();
void cpp_input_drain_events();
void cpp_player_input_frame();
void cpp_player_read_mouse_input(unsigned int *in);
void cpp_camera_process_input(unsigned int *in);
int cpp_camera_key_yaw();
int cpp_camera_key_zoom();
int cpp_camera_key_extra_axis();
void cpp_slew_set_enabled(int on);
void cpp_key_mark(int code, int state, int latency);
int cpp_key_remap_layout(int code);
void cpp_key_numlock_off();
void cpp_key_on_keydown(int vk, int lparam, int latency);
void cpp_key_on_keyup(int vk, int lparam, int latency);
void cpp_key_init(int layout, bool fix_numlock);
void cpp_key_close();
void cpp_key_numlock_on();
void cpp_key_msg_handler(UINT msg, WPARAM wparam, LPARAM lparam);
int cpp_key_numlock_fix();
bool cpp_key_numlock_is_on();
void cpp_key_flush();
float cpp_key_down_time(int key);
int cpp_key_to_ascii(int key);
int cpp_key_inkey();
int cpp_key_get_press_count(int key);
int cpp_key_queue_not_empty();
bool cpp_key_is_down(int key);
void cpp_mouse_update();
void cpp_mouse_set_pos(int x, int y);
void cpp_mouse_di_read();
void cpp_mouse_init(int w, int h);
int cpp_mouse_di_init();
void cpp_mouse_msg_handler(UINT msg, WPARAM wparam, LPARAM lparam);
void cpp_mouse_close();
void cpp_mouse_di_close();
void cpp_mouse_flush();
void cpp_mouse_mark_button(int button, bool down);
void cpp_mouse_clear_clicks();
int cpp_mouse_get_pos(int *x, int *y, int *z);
void cpp_mouse_move_to(int x, int y);
bool cpp_mouse_is_down(int button);
bool cpp_mouse_was_double_clicked(int button);
int cpp_mouse_time_since_press(int button);
bool cpp_mouse_was_pressed(int button);
bool cpp_mouse_was_released(int button);
void cpp_mouse_get_delta(int *dx, int *dy, int *dz);
void cpp_clamp_int(int *v, int lo, int hi);
BOOL CALLBACK cpp_os_find_window_callback(HWND hwnd, LPARAM title);
void cpp_timer_wait(int ms);
HWND cpp_os_get_main_wnd();
bool cpp_os_foreground();
void cpp_os_add_msg_handler(void (*handler)(UINT, WPARAM, LPARAM));
void cpp_os_poll();
int cpp_os_pump_messages(int unused);
void cpp_os_init(const char *name, const char *title);
void cpp_os_find_previous_instance();
int cpp_os_init_window(int unused);
int cpp_os_create_window();
LRESULT CALLBACK cpp_os_wndproc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam);
void cpp_os_close_main_window();
void cpp_os_seed_random(int seed);
unsigned int cpp_cpu_read_tsc();
void cpp_cpu_identify(int *family, int *mmx, int *amd3dnow, int *katmai, int *tsc, char *name, int *mhz);
void cpp_PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram);

extern "C" {
// ---- The Rust bodies (src/rust/pathfinding/src/input_os.rs) ----------------------------------------------------------------
extern unsigned long long rs_input_os_counters[IO_COUNT];
void rs_input_os_cmd_slew();
void rs_input_os_input_drain_events();
void rs_input_os_player_input_frame();
void rs_input_os_player_read_mouse_input(unsigned int *in);
void rs_input_os_camera_process_input(unsigned int *in);
int rs_input_os_camera_key_yaw();
int rs_input_os_camera_key_zoom();
int rs_input_os_camera_key_extra_axis();
void rs_input_os_slew_set_enabled(int on);
void rs_input_os_key_mark(int code, int state, int latency);
int rs_input_os_key_remap_layout(int code);
void rs_input_os_key_numlock_off();
void rs_input_os_key_on_keydown(int vk, int lparam, int latency);
void rs_input_os_key_on_keyup(int vk, int lparam, int latency);
void rs_input_os_key_init(int layout, bool fix_numlock);
void rs_input_os_key_close();
void rs_input_os_key_numlock_on();
void rs_input_os_key_msg_handler(UINT msg, WPARAM wparam, LPARAM lparam);
int rs_input_os_key_numlock_fix();
bool rs_input_os_key_numlock_is_on();
void rs_input_os_key_flush();
float rs_input_os_key_down_time(int key);
int rs_input_os_key_to_ascii(int key);
int rs_input_os_key_inkey();
int rs_input_os_key_get_press_count(int key);
int rs_input_os_key_queue_not_empty();
bool rs_input_os_key_is_down(int key);
void rs_input_os_mouse_update();
void rs_input_os_mouse_set_pos(int x, int y);
void rs_input_os_mouse_di_read();
void rs_input_os_mouse_init(int w, int h);
int rs_input_os_mouse_di_init();
void rs_input_os_mouse_msg_handler(UINT msg, WPARAM wparam, LPARAM lparam);
void rs_input_os_mouse_close();
void rs_input_os_mouse_di_close();
void rs_input_os_mouse_flush();
void rs_input_os_mouse_mark_button(int button, bool down);
void rs_input_os_mouse_clear_clicks();
int rs_input_os_mouse_get_pos(int *x, int *y, int *z);
void rs_input_os_mouse_move_to(int x, int y);
bool rs_input_os_mouse_is_down(int button);
bool rs_input_os_mouse_was_double_clicked(int button);
int rs_input_os_mouse_time_since_press(int button);
bool rs_input_os_mouse_was_pressed(int button);
bool rs_input_os_mouse_was_released(int button);
void rs_input_os_mouse_get_delta(int *dx, int *dy, int *dz);
void rs_input_os_clamp_int(int *v, int lo, int hi);
BOOL rs_input_os_os_find_window_callback(HWND hwnd, LPARAM title);
void rs_input_os_timer_wait(int ms);
HWND rs_input_os_os_get_main_wnd();
bool rs_input_os_os_foreground();
void rs_input_os_os_add_msg_handler(void (*handler)(UINT, WPARAM, LPARAM));
void rs_input_os_os_poll();
int rs_input_os_os_pump_messages(int unused);
void rs_input_os_os_init(const char *name, const char *title);
void rs_input_os_os_find_previous_instance();
int rs_input_os_os_init_window(int unused);
int rs_input_os_os_create_window();
LRESULT rs_input_os_os_wndproc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam);
void rs_input_os_os_atexit_nop();
void rs_input_os_os_close_main_window();
void rs_input_os_os_seed_random(int seed);
unsigned int rs_input_os_cpu_read_tsc();
void rs_input_os_cpu_identify(int *family, int *mmx, int *amd3dnow, int *katmai, int *tsc, char *name, int *mhz);
void rs_input_os_PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram);

// ---- The world shims (modern/rust_input_os.cpp) ----------------------------------------------------------------------------
int input_os_w_timer_get(int scale);
LONG input_os_w_GetMessageTime();
DWORD input_os_w_timeGetTime();
long long input_os_w_time(void *null_arg);
unsigned long long input_os_w_rdtsc();
void input_os_w_InitializeCriticalSection(CRITICAL_SECTION *cs);
void input_os_w_EnterCriticalSection(CRITICAL_SECTION *cs);
void input_os_w_LeaveCriticalSection(CRITICAL_SECTION *cs);
void input_os_w_DeleteCriticalSection(CRITICAL_SECTION *cs);
BOOL input_os_w_GetKeyboardState(BYTE *state);
BOOL input_os_w_SetKeyboardState(BYTE *state);
BOOL input_os_w_GetVersionExA(OSVERSIONINFOA *info);
int input_os_w_atexit(void (*fn)());
void input_os_w_Sleep(DWORD ms);
HMODULE input_os_w_GetModuleHandleA(LPCSTR name);
BOOL input_os_w_GetCursorPos(POINT *p);
BOOL input_os_w_screen_to_client(HWND hwnd, POINT *p);
BOOL input_os_w_client_to_screen(HWND hwnd, POINT *p);
BOOL input_os_w_SetCursorPos(int x, int y);
int input_os_w_GetWindowTextA(HWND hwnd, LPSTR text, int max);
BOOL input_os_w_PeekMessageA(MSG *msg, HWND hwnd, UINT lo, UINT hi, UINT remove);
BOOL input_os_w_TranslateMessage(const MSG *msg);
LRESULT input_os_w_DispatchMessageA(const MSG *msg);
HANDLE input_os_w_OpenMutexA(DWORD access, BOOL inherit, LPCSTR name);
BOOL input_os_w_ReleaseMutex(HANDLE h);
HWND input_os_w_FindWindowA(LPCSTR cls, LPCSTR title);
BOOL input_os_w_SetForegroundWindow(HWND hwnd);
void input_os_w_exit(int code);
HANDLE input_os_w_CreateMutexA(LPSECURITY_ATTRIBUTES sa, BOOL owner, LPCSTR name);
DWORD input_os_w_GetLastError();
HRESULT input_os_w_CoInitialize(LPVOID reserved);
DWORD input_os_w_GetModuleFileNameA(HMODULE module, LPSTR path, DWORD size);
BOOL input_os_w_EnumWindows(WNDENUMPROC fn, LPARAM lparam);
ATOM input_os_w_RegisterClassExA(const WNDCLASSEXA *wc);
HICON input_os_w_LoadIconA(HINSTANCE instance, LPCSTR name);
HCURSOR input_os_w_LoadCursorA(HINSTANCE instance, LPCSTR name);
HWND input_os_w_CreateWindowExA(DWORD ex_style, LPCSTR cls, LPCSTR title, DWORD style, int x, int y, int w, int h,
                                HWND parent, HMENU menu, HINSTANCE instance, LPVOID param);
int input_os_w_GetSystemMetrics(int index);
int input_os_w_ShowCursor(BOOL show);
BOOL input_os_w_ClipCursor(const RECT *rect);
HWND input_os_w_SetActiveWindow(HWND hwnd);
BOOL input_os_w_SetWindowPos(HWND hwnd, HWND after, int x, int y, int w, int h, UINT flags);
BOOL input_os_w_SetThreadPriority(HANDLE thread, int priority);
void input_os_w_PostQuitMessage(int code);
LRESULT input_os_w_DefWindowProcA(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam);
bool input_os_w_window_activate(HWND hwnd, bool active);
BOOL input_os_w_PostMessageA(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam);
void input_os_w_srand(unsigned int seed);
int input_os_w_rand();
DWORD input_os_w_GetPriorityClass(HANDLE process);
int input_os_w_GetThreadPriority(HANDLE thread);
BOOL input_os_w_SetPriorityClass(HANDLE process, DWORD cls);
void input_os_w_GlobalMemoryStatus(MEMORYSTATUS *status);
BOOL input_os_w_QueryPerformanceCounter(LARGE_INTEGER *v);
BOOL input_os_w_QueryPerformanceFrequency(LARGE_INTEGER *v);
void input_os_w_movement_init(float max_vel, float max_rotvel, float a3, float a4);
void input_os_w_TextBuffer_printf(TextBuffer *tb, const char *fmt, ...);
// os_wndproc's handler calls (the C++ reaches them through input_os_wp_handlers under RUST_INPUT_OS_CHECK).
void input_os_w_handler(int index, UINT msg, WPARAM wparam, LPARAM lparam);
// DirectInputCreateA (dead in v1.40): made on both sides, not recorded, as the device's COM calls (input_os.md).
HRESULT input_os_w_DirectInputCreateA(HINSTANCE instance, DWORD version, void *out, void *outer);
}

// ---- Under RUST_INPUT_OS_CHECK, in the four units: their world calls through the shims ----------------------------------
#if defined(INPUT_OS_UNIT) && defined(RUST_INPUT_OS_CHECK)
extern "C" void (*input_os_wp_handlers[32])(UINT, WPARAM, LPARAM);   // os_wndproc's handler calls (the glue's thunks)
#define timer_get input_os_w_timer_get
#define GetMessageTime input_os_w_GetMessageTime
#define timeGetTime input_os_w_timeGetTime
#define time(p) input_os_w_time(p)
#define __builtin_ia32_rdtsc input_os_w_rdtsc
#define InitializeCriticalSection input_os_w_InitializeCriticalSection
#define EnterCriticalSection input_os_w_EnterCriticalSection
#define LeaveCriticalSection input_os_w_LeaveCriticalSection
#define DeleteCriticalSection input_os_w_DeleteCriticalSection
#define GetKeyboardState input_os_w_GetKeyboardState
#define SetKeyboardState input_os_w_SetKeyboardState
#define GetVersionExA input_os_w_GetVersionExA
#define atexit input_os_w_atexit
#define Sleep input_os_w_Sleep
#define GetModuleHandleA input_os_w_GetModuleHandleA
#define GetCursorPos input_os_w_GetCursorPos
#define modern_screen_to_client input_os_w_screen_to_client
#define modern_client_to_screen input_os_w_client_to_screen
#define SetCursorPos input_os_w_SetCursorPos
#define GetWindowTextA input_os_w_GetWindowTextA
#define PeekMessageA input_os_w_PeekMessageA
#define TranslateMessage input_os_w_TranslateMessage
#define DispatchMessageA input_os_w_DispatchMessageA
#define OpenMutexA input_os_w_OpenMutexA
#define ReleaseMutex input_os_w_ReleaseMutex
#define FindWindowA input_os_w_FindWindowA
#define SetForegroundWindow input_os_w_SetForegroundWindow
#define exit input_os_w_exit
#define CreateMutexA input_os_w_CreateMutexA
#define GetLastError input_os_w_GetLastError
#define CoInitialize input_os_w_CoInitialize
#define GetModuleFileNameA input_os_w_GetModuleFileNameA
#define EnumWindows input_os_w_EnumWindows
#define RegisterClassExA input_os_w_RegisterClassExA
#define LoadIconA input_os_w_LoadIconA
#define LoadCursorA input_os_w_LoadCursorA
#define CreateWindowExA input_os_w_CreateWindowExA
#define GetSystemMetrics input_os_w_GetSystemMetrics
#define ShowCursor input_os_w_ShowCursor
#define ClipCursor input_os_w_ClipCursor
#define SetActiveWindow input_os_w_SetActiveWindow
#define SetWindowPos input_os_w_SetWindowPos
#define SetThreadPriority input_os_w_SetThreadPriority
#define PostQuitMessage input_os_w_PostQuitMessage
#define DefWindowProcA input_os_w_DefWindowProcA
#define modern_window_activate input_os_w_window_activate
#define PostMessageA input_os_w_PostMessageA
#define srand input_os_w_srand
#define rand input_os_w_rand
#define GetPriorityClass input_os_w_GetPriorityClass
#define GetThreadPriority input_os_w_GetThreadPriority
#define SetPriorityClass input_os_w_SetPriorityClass
#define GlobalMemoryStatus input_os_w_GlobalMemoryStatus
#define QueryPerformanceCounter input_os_w_QueryPerformanceCounter
#define QueryPerformanceFrequency input_os_w_QueryPerformanceFrequency
#define movement_init input_os_w_movement_init
#define TextBuffer_printf input_os_w_TextBuffer_printf
#define DirectInputCreateA(i, v, o, u) input_os_w_DirectInputCreateA(i, v, (void *)(o), u)
#endif

#endif // ENGINE_RUST_INPUT_OS_RUST_H
