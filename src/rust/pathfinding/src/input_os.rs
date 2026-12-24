//! Round 7 of the parallel Rust port, module input_os (2026-12-16; src/rust/notes/input_os.md): the input unit
//! (game/unnamed_input_0x4343a0.cpp, 9 functions and the inline slew_mode_on), the keyboard
//! (vsdk/unnamed_key_0x5093a0.cpp, 18), the mouse (vsdk/unnamed_mouse_0x500a30.cpp, 20) and the os unit
//! (vsdk/unnamed_os_0x530b90.cpp, 18). Not original code. Exports: rs_input_os_<name>.
//!
//! The data stays C++'s: the key tables, the mouse records, the os globals and the input unit's flags are read and
//! written here by their plain names (#[repr(C)] mirrors with size asserts). Every clock read, OS call and call that
//! can call back into the game goes through the glue's world shims `input_os_w_*` (modern/rust_input_os.cpp; in a
//! check they replay the C++'s results); the other calls into the game through the plain forwarders `input_os_c_*`.
//! Calls between the module's own functions stay in Rust.
//!
//! Float semantics (-ffp-eval-method=double): key_down_time's `(float)held / (float)elapsed` (both to f32, the divide
//! in f64, rounded at the return); camera_key_yaw / camera_key_zoom subtract two f32 in f64 and truncate (cvttsd2si):
//! an f32 subtraction would round first and could truncate differently (1.0 - 1e-8); camera_process_input's yaw and
//! zoom steps and the three products with the camera speed in f64, rounded at the store or the argument.
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index, no panic): key_is_down,
//! mouse_is_down, mouse_was_double_clicked, mouse_time_since_press, mouse_was_pressed, mouse_was_released (no range
//! check of the key or button), os_add_msg_handler (no check of the 32 slots), key_inkey's queue head, key_to_ascii's
//! table (the key is masked to 0..255 first), os_find_previous_instance's backward scan (no lower bound).
#![allow(clippy::missing_safety_doc)]
#![cfg_attr(test, allow(unused_imports, dead_code))]

use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

// ---- Counters (the glue's IO_* order) ----------------------------------------------------------------------------------
pub const C_CMD_SLEW: usize = 0;
pub const C_INPUT_DRAIN_EVENTS: usize = 1;
pub const C_PLAYER_INPUT_FRAME: usize = 2;
pub const C_PLAYER_READ_MOUSE_INPUT: usize = 3;
pub const C_CAMERA_PROCESS_INPUT: usize = 4;
pub const C_CAMERA_KEY_YAW: usize = 5;
pub const C_CAMERA_KEY_ZOOM: usize = 6;
pub const C_CAMERA_KEY_EXTRA_AXIS: usize = 7;
pub const C_SLEW_SET_ENABLED: usize = 8;
pub const C_KEY_MARK: usize = 9;
pub const C_KEY_REMAP_LAYOUT: usize = 10;
pub const C_KEY_NUMLOCK_OFF: usize = 11;
pub const C_KEY_ON_KEYDOWN: usize = 12;
pub const C_KEY_ON_KEYUP: usize = 13;
pub const C_KEY_INIT: usize = 14;
pub const C_KEY_CLOSE: usize = 15;
pub const C_KEY_NUMLOCK_ON: usize = 16;
pub const C_KEY_MSG_HANDLER: usize = 17;
pub const C_KEY_NUMLOCK_FIX: usize = 18;
pub const C_KEY_NUMLOCK_IS_ON: usize = 19;
pub const C_KEY_FLUSH: usize = 20;
pub const C_KEY_DOWN_TIME: usize = 21;
pub const C_KEY_TO_ASCII: usize = 22;
pub const C_KEY_INKEY: usize = 23;
pub const C_KEY_GET_PRESS_COUNT: usize = 24;
pub const C_KEY_QUEUE_NOT_EMPTY: usize = 25;
pub const C_KEY_IS_DOWN: usize = 26;
pub const C_MOUSE_UPDATE: usize = 27;
pub const C_MOUSE_SET_POS: usize = 28;
pub const C_MOUSE_DI_READ: usize = 29;
pub const C_MOUSE_INIT: usize = 30;
pub const C_MOUSE_DI_INIT: usize = 31;
pub const C_MOUSE_MSG_HANDLER: usize = 32;
pub const C_MOUSE_CLOSE: usize = 33;
pub const C_MOUSE_DI_CLOSE: usize = 34;
pub const C_MOUSE_FLUSH: usize = 35;
pub const C_MOUSE_MARK_BUTTON: usize = 36;
pub const C_MOUSE_CLEAR_CLICKS: usize = 37;
pub const C_MOUSE_GET_POS: usize = 38;
pub const C_MOUSE_MOVE_TO: usize = 39;
pub const C_MOUSE_IS_DOWN: usize = 40;
pub const C_MOUSE_WAS_DOUBLE_CLICKED: usize = 41;
pub const C_MOUSE_TIME_SINCE_PRESS: usize = 42;
pub const C_MOUSE_WAS_PRESSED: usize = 43;
pub const C_MOUSE_WAS_RELEASED: usize = 44;
pub const C_MOUSE_GET_DELTA: usize = 45;
pub const C_CLAMP_INT: usize = 46;
pub const C_OS_FIND_WINDOW_CALLBACK: usize = 47;
pub const C_TIMER_WAIT: usize = 48;
pub const C_OS_GET_MAIN_WND: usize = 49;
pub const C_OS_FOREGROUND: usize = 50;
pub const C_OS_ADD_MSG_HANDLER: usize = 51;
pub const C_OS_POLL: usize = 52;
pub const C_OS_PUMP_MESSAGES: usize = 53;
pub const C_OS_INIT: usize = 54;
pub const C_OS_FIND_PREVIOUS_INSTANCE: usize = 55;
pub const C_OS_INIT_WINDOW: usize = 56;
pub const C_OS_CREATE_WINDOW: usize = 57;
pub const C_OS_WNDPROC: usize = 58;
pub const C_OS_ATEXIT_NOP: usize = 59;
pub const C_OS_CLOSE_MAIN_WINDOW: usize = 60;
pub const C_OS_SEED_RANDOM: usize = 61;
pub const C_CPU_READ_TSC: usize = 62;
pub const C_CPU_IDENTIFY: usize = 63;
pub const C_PRINT_SYSTEM_INFO: usize = 64;
pub const C_COUNT: usize = 65;
rs_counters!(rs_input_os_counters, InputOsCounters, C_COUNT);

// ---- Mirrors of the C++ data ---------------------------------------------------------------------------------------------
/// vsdk/unnamed_key_0x5093a0.cpp's key_tables (D14001), 0x1468 bytes.
#[repr(C)]
pub struct KeyTables {
    pub queue: [u16; 16],
    pub queue_times: [u32; 16],
    pub timestamps: [u32; 256],
    pub total: [u32; 256],
    pub checked: [u32; 256],
    pub press_counts: [i32; 256],
    pub release_counts: [i32; 256],
    pub queue_head: i32,
    pub queue_tail: i32,
}
const _: () = assert!(core::mem::size_of::<KeyTables>() == 0x1468);

/// vsdk/os/mouse.h's mouse_button (0x10 bytes; the RealtimeTimer is one int).
#[repr(C)]
pub struct MouseButton {
    pub down: u8,
    pub double_clicked: u8,
    pub _pad: [u8; 2],
    pub presses: i32,
    pub releases: i32,
    pub timer: i32,
}
const _: () = assert!(core::mem::size_of::<MouseButton>() == 0x10);

/// A CRITICAL_SECTION (40 bytes on x64); only its address is used here.
#[repr(C)]
pub struct CritSect([u8; 40]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
pub struct Msg {
    pub hwnd: *mut c_void,
    pub message: u32,
    pub wparam: usize,
    pub lparam: isize,
    pub time: u32,
    pub pt: Point,
    pub private: u32,
}
const _: () = assert!(core::mem::size_of::<Msg>() == 48);
#[repr(C)]
pub struct OsVersionInfoA {
    pub size: u32,
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub platform_id: u32,
    pub csd: [u8; 128],
}
const _: () = assert!(core::mem::size_of::<OsVersionInfoA>() == 148);
#[repr(C)]
pub struct WndClassExA {
    pub cb_size: u32,
    pub style: u32,
    pub wnd_proc: *const c_void,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: *mut c_void,
    pub icon: *mut c_void,
    pub cursor: *mut c_void,
    pub background: *mut c_void,
    pub menu_name: *const c_char,
    pub class_name: *const c_char,
    pub icon_sm: *mut c_void,
}
const _: () = assert!(core::mem::size_of::<WndClassExA>() == 80);
#[repr(C)]
pub struct MemoryStatus {
    pub length: u32,
    pub memory_load: u32,
    pub total_phys: usize,
    pub avail_phys: usize,
    pub total_page_file: usize,
    pub avail_page_file: usize,
    pub total_virtual: usize,
    pub avail_virtual: usize,
}
const _: () = assert!(core::mem::size_of::<MemoryStatus>() == 56);
#[repr(C)]
pub struct DiMouseState {
    pub lx: i32,
    pub ly: i32,
    pub lz: i32,
    pub buttons: [u8; 4],
}

// ---- C string helpers (the C runtime's, as the C++ uses them) ------------------------------------------------------------
unsafe fn c_strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn c_strcpy(dst: *mut u8, src: *const u8) {
    let mut i = 0;
    loop {
        let c = *src.add(i);
        *dst.add(i) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
}
unsafe fn c_strcat(dst: *mut u8, src: *const u8) {
    c_strcpy(dst.add(c_strlen(dst)), src);
}
/// strstr: the first occurrence, NULL if none; an empty needle matches at the start.
unsafe fn c_strstr(hay: *const u8, needle: *const u8) -> *const u8 {
    let n = c_strlen(needle);
    if n == 0 {
        return hay;
    }
    let mut p = hay;
    while *p != 0 {
        let mut i = 0;
        while i < n && *p.add(i) == *needle.add(i) {
            i += 1;
        }
        if i == n {
            return p;
        }
        p = p.add(1);
    }
    null()
}
/// _stricmp in the C locale: 0 when equal ignoring the case of A-Z.
unsafe fn c_stricmp(a: *const u8, b: *const u8) -> i32 {
    let low = |c: u8| if c.is_ascii_uppercase() { c + 32 } else { c };
    let mut i = 0;
    loop {
        let x = low(*a.add(i));
        let y = low(*b.add(i));
        if x != y {
            return x as i32 - y as i32;
        }
        if x == 0 {
            return 0;
        }
        i += 1;
    }
}
/// A small text builder for the sprintf calls (no float, %d and %s only).
struct Text<const N: usize> {
    b: [u8; N],
    n: usize,
}
impl<const N: usize> Text<N> {
    fn new() -> Self {
        Text { b: [0; N], n: 0 }
    }
    fn s(&mut self, s: &[u8]) -> &mut Self {
        for &c in s {
            if self.n < N - 1 {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
        self.b[self.n] = 0;
        self
    }
    unsafe fn cs(&mut self, p: *const u8) -> &mut Self {
        let mut i = 0;
        while *p.add(i) != 0 {
            let c = *p.add(i);
            self.s(&[c]);
            i += 1;
        }
        self
    }
    fn d(&mut self, v: i32) -> &mut Self {
        let mut digits = [0u8; 12];
        let mut k = 0;
        let mut u = (v as i64).unsigned_abs();
        loop {
            digits[k] = b'0' + (u % 10) as u8;
            k += 1;
            u /= 10;
            if u == 0 {
                break;
            }
        }
        if v < 0 {
            self.s(b"-");
        }
        while k > 0 {
            k -= 1;
            let c = digits[k];
            self.s(&[c]);
        }
        self
    }
    fn p(&self) -> *const u8 {
        self.b.as_ptr()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn c_strings() {
        unsafe {
            assert_eq!(c_strstr(b"[run] - Sum -\0".as_ptr(), b"Sum\0".as_ptr()), b"[run] - Sum -\0".as_ptr().add(8));
            assert!(c_strstr(b"abc\0".as_ptr(), b"abd\0".as_ptr()).is_null());
            assert_eq!(c_strstr(b"abc\0".as_ptr(), b"\0".as_ptr()), b"abc\0".as_ptr());
            assert_eq!(c_stricmp(b"AuthenticAMD\0".as_ptr(), b"authenticamd\0".as_ptr()), 0);
            assert!(c_stricmp(b"GenuineIntel\0".as_ptr(), b"AuthenticAMD\0".as_ptr()) != 0);
        }
        let mut t = Text::<32>::new();
        t.s(b"Intel i").d(-486).s(b"86");
        assert_eq!(&t.b[..t.n], b"Intel i-48686");
        let mut u = Text::<8>::new();
        u.s(b"0123456789");
        assert_eq!(u.n, 7);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;

type Handler = unsafe extern "C" fn(u32, usize, isize);

extern "C" {
    // The keyboard (bools as bytes: the C++ stores only 0 / 1, and a byte read cannot be invalid in Rust).
    static mut key_tab: KeyTables;
    static mut key_repeat_enabled: u8;
    static key_ascii_table: [i32; 128];
    static key_ascii_table_shifted: [i32; 128];
    static mut key_last_released: i32;
    static mut key_down_state: [u8; 256];
    static mut key_last_pressed: i32;
    static mut key_layout: i32;
    static mut key_lock: CritSect;
    static mut key_last_event_time: u32;
    static mut key_inited: u8;
    static mut key_numlock_restore: u8;
    static mut key_numlock_fix_enabled: u8;
    static mut key_debug_modifier: u8;
    // The mouse.
    static mut mouse_use_cursor: i32;
    static mut mouse_double_click_time: i32;
    static mut mouse_screen_w: i32;
    static mut mouse_wheel: i32;
    static mut mouse_screen_h: i32;
    static mut mouse_buttons: [MouseButton; 3];
    static mut mouse_lock: CritSect;
    static mut mouse_z: i32;
    static mut mouse_y: i32;
    static mut mouse_x: i32;
    static mut mouse_buttons_live: [MouseButton; 3];
    static mut mouse_dinput: *mut c_void;
    static mut mouse_di_device: *mut c_void;
    static mut mouse_di_active: u8;
    static mut mouse_inited: u8;
    static mut mouse_dx: i32;
    static mut mouse_dy: i32;
    static mut mouse_dz: i32;
    static mut mouse_hidden: u8;
    static mut keep_mouse_centered: u8;
    static mut mouse_prev_x: i32;
    static mut mouse_prev_y: i32;
    static mut mouse_last_z: i32;
    // The os unit.
    static mut os_mutex_name: [u8; 0x80];
    static mut os_msg_handlers: [Option<Handler>; 32];
    static mut os_window_title: [u8; 0x80];
    static mut os_critical_section: CritSect;
    static mut os_window_class: [u8; 0x88];
    static mut os_prev_instance_found: i32;
    static mut main_wnd: *mut c_void;
    static mut os_main_thread: *mut c_void;
    static mut os_instance_mutex: *mut c_void;
    static mut is_main_wnd_active: u8;
    static mut os_inited: i32;
    static mut os_num_msg_handlers: i32;
    // The input unit and what it reads of the game.
    static mut player_mouse_held: u8;
    static mut camera_edge_mouse_held: u8;
    static mut camera_edge_turn_blocked: u8;
    static mut move_target_decal_visible: u8;
    static mut player_input: [u32; 3];
    static game_flags: i32;
    static cur_level_index: i32;
    static exp_mouse_raw_x: i32;
    static exp_mouse_raw_y: i32;
    static exp_repro_virtual: i32;
    static calling_a_command_function: i32;
    static checking_status_for_command: i32;
    static doing_help_for_comand: i32;

    // World shims (modern/rust_input_os.cpp).
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_mem_time_timer_get")] fn input_os_w_timer_get(scale: c_int) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetMessageTime")] fn input_os_w_GetMessageTime() -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "timeGetTime")] fn input_os_w_timeGetTime() -> u32;
    #[cfg_attr(feature = "retired_input_os", link_name = "_time64")] fn input_os_w_time(null_arg: *mut c_void) -> i64;
    fn input_os_w_rdtsc() -> u64;
    #[cfg_attr(feature = "retired_input_os", link_name = "InitializeCriticalSection")] fn input_os_w_InitializeCriticalSection(cs: *mut CritSect);
    #[cfg_attr(feature = "retired_input_os", link_name = "EnterCriticalSection")] fn input_os_w_EnterCriticalSection(cs: *mut CritSect);
    #[cfg_attr(feature = "retired_input_os", link_name = "LeaveCriticalSection")] fn input_os_w_LeaveCriticalSection(cs: *mut CritSect);
    #[cfg_attr(feature = "retired_input_os", link_name = "DeleteCriticalSection")] fn input_os_w_DeleteCriticalSection(cs: *mut CritSect);
    #[cfg_attr(feature = "retired_input_os", link_name = "GetKeyboardState")] fn input_os_w_GetKeyboardState(state: *mut u8) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "SetKeyboardState")] fn input_os_w_SetKeyboardState(state: *mut u8) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetVersionExA")] fn input_os_w_GetVersionExA(info: *mut OsVersionInfoA) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "atexit")] fn input_os_w_atexit(f: *const c_void) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "Sleep")] fn input_os_w_Sleep(ms: u32);
    #[cfg_attr(feature = "retired_input_os", link_name = "GetModuleHandleA")] fn input_os_w_GetModuleHandleA(name: *const c_char) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetCursorPos")] fn input_os_w_GetCursorPos(p: *mut Point) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_host_display_screen_to_client")] fn input_os_w_screen_to_client(hwnd: *mut c_void, p: *mut Point) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_host_display_client_to_screen")] fn input_os_w_client_to_screen(hwnd: *mut c_void, p: *mut Point) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "SetCursorPos")] fn input_os_w_SetCursorPos(x: c_int, y: c_int) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetWindowTextA")] fn input_os_w_GetWindowTextA(hwnd: *mut c_void, text: *mut u8, max: c_int) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "PeekMessageA")] fn input_os_w_PeekMessageA(msg: *mut Msg, hwnd: *mut c_void, lo: u32, hi: u32, remove: u32) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "TranslateMessage")] fn input_os_w_TranslateMessage(msg: *const Msg) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "DispatchMessageA")] fn input_os_w_DispatchMessageA(msg: *const Msg) -> isize;
    #[cfg_attr(feature = "retired_input_os", link_name = "OpenMutexA")] fn input_os_w_OpenMutexA(access: u32, inherit: i32, name: *const u8) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "ReleaseMutex")] fn input_os_w_ReleaseMutex(h: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "FindWindowA")] fn input_os_w_FindWindowA(cls: *const u8, title: *const u8) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "SetForegroundWindow")] fn input_os_w_SetForegroundWindow(hwnd: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "exit")] fn input_os_w_exit(code: c_int);
    #[cfg_attr(feature = "retired_input_os", link_name = "CreateMutexA")] fn input_os_w_CreateMutexA(sa: *mut c_void, owner: i32, name: *const u8) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetLastError")] fn input_os_w_GetLastError() -> u32;
    #[cfg_attr(feature = "retired_input_os", link_name = "CoInitialize")] fn input_os_w_CoInitialize(reserved: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetModuleFileNameA")] fn input_os_w_GetModuleFileNameA(module: *mut c_void, path: *mut u8, size: u32) -> u32;
    #[cfg_attr(feature = "retired_input_os", link_name = "EnumWindows")] fn input_os_w_EnumWindows(f: *const c_void, lparam: isize) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "RegisterClassExA")] fn input_os_w_RegisterClassExA(wc: *const WndClassExA) -> u16;
    #[cfg_attr(feature = "retired_input_os", link_name = "LoadIconA")] fn input_os_w_LoadIconA(instance: *mut c_void, name: *const c_char) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "LoadCursorA")] fn input_os_w_LoadCursorA(instance: *mut c_void, name: *const c_char) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "CreateWindowExA")] fn input_os_w_CreateWindowExA(ex_style: u32, cls: *const u8, title: *const u8, style: u32, x: c_int, y: c_int,
                                  w: c_int, h: c_int, parent: *mut c_void, menu: *mut c_void, instance: *mut c_void,
                                  param: *mut c_void) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetSystemMetrics")] fn input_os_w_GetSystemMetrics(index: c_int) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "ShowCursor")] fn input_os_w_ShowCursor(show: i32) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "ClipCursor")] fn input_os_w_ClipCursor(rect: *const c_void) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "SetActiveWindow")] fn input_os_w_SetActiveWindow(hwnd: *mut c_void) -> *mut c_void;
    #[cfg_attr(feature = "retired_input_os", link_name = "SetWindowPos")] fn input_os_w_SetWindowPos(hwnd: *mut c_void, after: *mut c_void, x: c_int, y: c_int, w: c_int, h: c_int,
                               flags: u32) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "SetThreadPriority")] fn input_os_w_SetThreadPriority(thread: *mut c_void, priority: c_int) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "PostQuitMessage")] fn input_os_w_PostQuitMessage(code: c_int);
    #[cfg_attr(feature = "retired_input_os", link_name = "DefWindowProcA")] fn input_os_w_DefWindowProcA(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn input_os_w_window_activate(hwnd: *mut c_void, active: bool) -> bool;
    #[cfg_attr(feature = "retired_input_os", link_name = "PostMessageA")] fn input_os_w_PostMessageA(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "srand")] fn input_os_w_srand(seed: u32);
    #[cfg_attr(feature = "retired_input_os", link_name = "rand")] fn input_os_w_rand() -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetPriorityClass")] fn input_os_w_GetPriorityClass(process: *mut c_void) -> u32;
    #[cfg_attr(feature = "retired_input_os", link_name = "GetThreadPriority")] fn input_os_w_GetThreadPriority(thread: *mut c_void) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "SetPriorityClass")] fn input_os_w_SetPriorityClass(process: *mut c_void, cls: u32) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "GlobalMemoryStatus")] fn input_os_w_GlobalMemoryStatus(status: *mut MemoryStatus);
    #[cfg_attr(feature = "retired_input_os", link_name = "QueryPerformanceCounter")] fn input_os_w_QueryPerformanceCounter(v: *mut i64) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "QueryPerformanceFrequency")] fn input_os_w_QueryPerformanceFrequency(v: *mut i64) -> i32;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_engine_misc_movement_init")] fn input_os_w_movement_init(max_vel: f32, max_rotvel: f32, a3: f32, a4: f32);
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_file_objects_TextBuffer_printf")] fn input_os_w_TextBuffer_printf(tb: *mut c_void, fmt: *const u8, ...);
    fn input_os_w_handler(index: c_int, msg: u32, wparam: usize, lparam: isize);

    // Plain forwarders (the game).
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_level_load_PollInputEvents")] fn input_os_c_poll_input_events() -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_ui_core_interface_frame")] fn input_os_c_interface_frame(key: c_int) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_ui_widgets_ui_process")] fn input_os_c_ui_process(key: c_int, clear_clicks: bool) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_ui_core_interface_screen_is_fullscreen")] fn input_os_c_interface_screen_is_fullscreen() -> bool;
    fn input_os_c_camera_frame();
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_ui_core_ui_message_box_is_active")] fn input_os_c_ui_message_box_is_active() -> bool;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_ui_core_interface_mouse_over_panel")] fn input_os_c_interface_mouse_over_panel() -> bool;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_editor_world_no_window_open")] fn input_os_c_script_editor_no_window_open() -> bool;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_gr2d_screen_width")] fn input_os_c_gr_screen_width() -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_ui_core_interface_get_screen")] fn input_os_c_interface_get_screen() -> c_int;
    fn input_os_c_camera_set_input(yaw: f32, zoom: f32, elevation: f32);
    fn input_os_c_camera_push_state();
    fn input_os_c_camera_pop_state();
    fn input_os_c_camera_set_follow_flags(a: bool, b: bool);
    fn input_os_c_camera_flags() -> u32;
    fn input_os_c_mp_local_type_ge5() -> bool;
    fn input_os_c_invert_camera() -> bool;
    fn input_os_c_camera_speed() -> f32;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_engine_misc_print_to_console")] fn input_os_c_print_to_console(text: *const u8, flags: c_int);
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_host_keys_bind")] fn input_os_c_key_bind(code: c_int) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_host_keys_physical")] fn input_os_c_key_physical(code: c_int) -> c_int;
    fn input_os_c_mouse_button(button: c_int, down: bool);
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_host_display_ini_int")] fn input_os_c_ini_int(section: *const u8, key: *const u8, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_mem_time_rt_elapsed")] fn input_os_c_timer_elapsed(t: *mut i32) -> bool;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_mem_time_rt_SetTimeout")] fn input_os_c_timer_set_timeout(t: *mut i32, ms: c_int);
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_mem_time_rt_GetRemainingTime")] fn input_os_c_timer_remaining(t: *mut i32) -> c_int;
    #[cfg_attr(feature = "retired_input_os", link_name = "_Znay")] fn input_os_c_alloc(n: usize) -> *mut u8;
    #[cfg_attr(feature = "retired_input_os", link_name = "rs_allocators_delete")] fn input_os_c_free(p: *mut u8);
    fn input_os_c_fp(which: c_int) -> *const c_void;
    fn input_os_c_di_create(out: *mut *mut c_void, version: u32) -> i32;
    fn input_os_c_di_create_device(di: *mut c_void, out: *mut *mut c_void) -> i32;
    fn input_os_c_di_set_data_format(d: *mut c_void) -> i32;
    fn input_os_c_di_set_coop(d: *mut c_void, hwnd: *mut c_void, flags: u32) -> i32;
    fn input_os_c_di_acquire(d: *mut c_void) -> i32;
    fn input_os_c_di_unacquire(d: *mut c_void) -> i32;
    fn input_os_c_di_release_device(d: *mut c_void) -> u32;
    fn input_os_c_di_release(di: *mut c_void) -> u32;
    fn input_os_c_di_get_state(d: *mut c_void, size: u32, state: *mut c_void) -> i32;
}

// The public functions the Rust registers (input_os_c_fp).
const FP_KEY_MSG_HANDLER: c_int = 0;
const FP_MOUSE_MSG_HANDLER: c_int = 1;
const FP_KEY_CLOSE: c_int = 2;
const FP_MOUSE_CLOSE: c_int = 3;
const FP_OS_WNDPROC: c_int = 4;
const FP_OS_FIND_WINDOW_CALLBACK: c_int = 5;

// Keys (vsdk/os/key.h) and the input unit's DirectInput codes.
const KEY_ESC: u32 = 0x01;
const KEY_LCONTROL: usize = 0x1d;
const KEY_LAPOSTRO: usize = 0x29;
const KEY_LSHIFT: usize = 0x2a;
const KEY_RSHIFT: usize = 0x36;
const KEY_LALT: usize = 0x38;
const KEY_RCONTROL: usize = 0x9d;
const KEY_SYSRQ: c_int = 0xb7;
const KEY_RALT: usize = 0xb8;
const KEY_SHIFTED: u16 = 0x1000;
const KEY_ALTED: u16 = 0x2000;
const KEY_CTRLED: u16 = 0x4000;
const DIK_UP: c_int = 0xc8;
const DIK_LEFT: c_int = 0xcb;
const DIK_RIGHT: c_int = 0xcd;
const DIK_DOWN: c_int = 0xd0;
const VK_NUMLOCK: usize = 0x90;
const VK_SNAPSHOT: c_int = 0x2c;
const GF_SINGLE_PLAYER: i32 = 0x1;
const GF_CONVERSATION: i32 = 0x100;
const GF_SCRIPT_EDITOR: i32 = 0x80;
const GF_NO_INPUT: i32 = 0x10000;
const GF_PARTY_DEAD: i32 = 0x40000;
const PI_RIGHT_PRESSED: u32 = 0x01;
const PI_RIGHT_RELEASED: u32 = 0x02;
const PI_LEFT_CLICK: u32 = 0x04;
const PI_CTRL_CLICK: u32 = 0x08;
const PI_LEFT_HELD: u32 = 0x10;
const PI_SHIFT: u32 = 0x20;
const PI_ALT: u32 = 0x40;
const PI_GRAVE_SHIFT: u32 = 0x4000_0000;
const PI_GRAVE: u32 = 0x8000_0000;

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
unsafe fn kt() -> *mut KeyTables {
    addr_of_mut!(key_tab)
}
#[inline(always)]
unsafe fn down_state(k: isize) -> *mut u8 {
    (addr_of_mut!(key_down_state) as *mut u8).offset(k)
}
#[inline(always)]
unsafe fn btn(b: isize) -> *mut MouseButton {
    (addr_of_mut!(mouse_buttons) as *mut MouseButton).offset(b)
}
#[inline(always)]
unsafe fn btn_live(b: isize) -> *mut MouseButton {
    (addr_of_mut!(mouse_buttons_live) as *mut MouseButton).offset(b)
}

// =========================================================================================================================
// The input unit (game/unnamed_input_0x4343a0.cpp)
// =========================================================================================================================

/// slew_mode_on (the unit's inline): the camera's follow bit (camera +0xc bit 0) clear.
unsafe fn slew_mode_on() -> bool {
    input_os_c_camera_flags() & 1 == 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_cmd_slew() {
    count(C_CMD_SLEW);
    if calling_a_command_function != 0 {
        if slew_mode_on() {
            rs_input_os_slew_set_enabled(0);
        } else {
            rs_input_os_slew_set_enabled(1);
        }
    }
    if checking_status_for_command != 0 {
        if slew_mode_on() {
            input_os_c_print_to_console(b"Slew mode is on\n\0".as_ptr(), 0);
        } else {
            input_os_c_print_to_console(b"Slew mode is off\n\0".as_ptr(), 0);
        }
    }
    if doing_help_for_comand != 0 {
        input_os_c_print_to_console(b"Usage: slew\n\0".as_ptr(), 0);
    }
}

/// The C++'s function-local `editor_input` (MODERN_BUILD, round 12): -1 unread, else [Debug] Agent != 0.
static mut EDITOR_INPUT: i32 = -1;

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_input_drain_events() {
    count(C_INPUT_DRAIN_EVENTS);
    loop {
        let mut key = input_os_c_poll_input_events();
        // The script editor's windows get the mouse and the keys, in agent mode only (round 13, 2026-12-21; the C++'s
        // comment and src/rust/notes/editor-trial.md have the reasons). The forwarder's ui_process is
        // rs_ui_widgets_ui_process under --rust.
        if EDITOR_INPUT < 0 {
            EDITOR_INPUT = (input_os_c_ini_int(b"Debug\0".as_ptr(), b"Agent\0".as_ptr(), 0) != 0) as i32;
        }
        if (game_flags & GF_SCRIPT_EDITOR) != 0 && EDITOR_INPUT != 0 {
            key = input_os_c_ui_process(key, true);
        }
        if (game_flags & (GF_SINGLE_PLAYER | GF_CONVERSATION)) != 0 || input_os_c_mp_local_type_ge5() {
            key = input_os_c_interface_frame(key);
        }
        if key == 0 {
            break;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_player_input_frame() {
    count(C_PLAYER_INPUT_FRAME);
    if game_flags & GF_NO_INPUT != 0 {
        return;
    }
    rs_input_os_input_drain_events();
    if input_os_c_interface_screen_is_fullscreen() {
        return;
    }
    let pi = addr_of_mut!(player_input) as *mut u32;
    rs_input_os_player_read_mouse_input(pi);
    rs_input_os_camera_process_input(pi);
    input_os_c_camera_frame();
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_player_read_mouse_input(inp: *mut u32) {
    count(C_PLAYER_READ_MOUSE_INPUT);
    if (game_flags & (GF_CONVERSATION | GF_PARTY_DEAD)) != 0 || input_os_c_ui_message_box_is_active() {
        return;
    }
    *inp = 0;
    *inp.add(1) = 0;
    *inp.add(2) = 0;
    *inp.add(1) = exp_mouse_raw_x as u32;
    *inp.add(2) = exp_mouse_raw_y as u32;
    if rs_input_os_key_is_down(KEY_LSHIFT as c_int) || rs_input_os_key_is_down(KEY_RSHIFT as c_int) {
        *inp |= PI_SHIFT;
    }
    if rs_input_os_key_is_down(KEY_LALT as c_int) || rs_input_os_key_is_down(KEY_RALT as c_int) {
        *inp |= PI_ALT;
    }
    let over_panel = input_os_c_interface_mouse_over_panel();
    if !over_panel {
        if rs_input_os_mouse_was_pressed(1) {
            *inp |= PI_RIGHT_PRESSED;
        }
        if rs_input_os_mouse_was_released(1) {
            *inp |= PI_RIGHT_RELEASED;
        }
    }
    if player_mouse_held != 0 && rs_input_os_mouse_is_down(0) {
        if rs_input_os_mouse_time_since_press(0) >= 400 {
            *inp |= PI_LEFT_HELD;
        }
    } else {
        move_target_decal_visible = 1;
        player_mouse_held = 0;
    }
    if !over_panel && rs_input_os_mouse_was_pressed(0) {
        player_mouse_held = 1;
        *inp = PI_LEFT_CLICK;
        if rs_input_os_key_is_down(KEY_LCONTROL as c_int) || rs_input_os_key_is_down(KEY_RCONTROL as c_int) {
            *inp |= PI_CTRL_CLICK;
        }
        if rs_input_os_key_is_down(KEY_LAPOSTRO as c_int) {
            if rs_input_os_key_is_down(KEY_LSHIFT as c_int) {
                *inp |= PI_GRAVE_SHIFT;
            } else {
                *inp |= PI_GRAVE;
            }
        }
        move_target_decal_visible = 0;
    }
}

/// The 64-bit experimental build's form: FIXED_BUILD's K191 (EdgeTurnAfterDrag), the release test on last frame's
/// held bit; the cursor is exp_mouse_raw_x (widescreen: the raw position).
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_camera_process_input(inp: *mut u32) {
    count(C_CAMERA_PROCESS_INPUT);
    if game_flags & GF_CONVERSATION != 0 {
        return;
    }
    if (game_flags & 0x80) != 0 && !input_os_c_script_editor_no_window_open() {
        return;
    }
    let mut zoom: f32 = 0.0;
    let mut yaw: f32;
    if cur_level_index == 4 {
        yaw = rs_input_os_camera_key_yaw() as f32;
    } else {
        yaw = rs_input_os_camera_key_yaw() as f32;
        zoom = rs_input_os_camera_key_zoom() as f32;
    }
    if input_os_c_invert_camera() {
        yaw = -yaw;
    }
    let v = *inp;
    let was_held = camera_edge_mouse_held != 0;
    camera_edge_mouse_held = ((v >> 4) & 1) as u8;
    if exp_mouse_raw_x < 3 || exp_mouse_raw_x > input_os_c_gr_screen_width().wrapping_sub(4) {
        if was_held && ((*inp >> 4) & 1) == 0 {
            camera_edge_mouse_held = 0;
            camera_edge_turn_blocked = 1;
        } else if camera_edge_turn_blocked == 0 && !rs_input_os_mouse_is_down(0) && !rs_input_os_mouse_is_down(1) {
            if exp_mouse_raw_x < 3 {
                yaw = (w(yaw) - 1.0) as f32;
            } else {
                yaw = (w(yaw) + 1.0) as f32;
            }
        }
    }
    let screen = input_os_c_interface_get_screen();
    if screen != 4 && (screen <= 0x12 || screen > 0x14) {
        let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
        rs_input_os_mouse_get_delta(&mut dx, &mut dy, &mut dz);
        if dz > 0 {
            zoom = (w(zoom) - 10.0) as f32;
        } else if dz < 0 {
            zoom = (w(zoom) + 10.0) as f32;
        }
    }
    if camera_edge_turn_blocked == 1 && exp_mouse_raw_x > 2 && exp_mouse_raw_x < input_os_c_gr_screen_width().wrapping_sub(3) {
        camera_edge_turn_blocked = 0;
    }
    let extra = rs_input_os_camera_key_extra_axis() as f32;
    let speed = input_os_c_camera_speed();
    input_os_c_camera_set_input((w(speed) * w(yaw)) as f32, (w(speed) * w(zoom)) as f32, (w(speed) * w(extra)) as f32);
}

/// key_down_time(Left) - key_down_time(Right), in f64, truncated (the left operand first, as clang evaluates it).
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_camera_key_yaw() -> c_int {
    count(C_CAMERA_KEY_YAW);
    let l = rs_input_os_key_down_time(DIK_LEFT);
    let r = rs_input_os_key_down_time(DIK_RIGHT);
    crate::glue::cvtt(w(l) - w(r))
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_camera_key_zoom() -> c_int {
    count(C_CAMERA_KEY_ZOOM);
    let d = rs_input_os_key_down_time(DIK_DOWN);
    let u = rs_input_os_key_down_time(DIK_UP);
    crate::glue::cvtt(w(d) - w(u))
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_camera_key_extra_axis() -> c_int {
    count(C_CAMERA_KEY_EXTRA_AXIS);
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_slew_set_enabled(on: c_int) {
    count(C_SLEW_SET_ENABLED);
    if on != 0 {
        input_os_w_movement_init(10.0, 1.0, 0.1, 0.1);
        input_os_c_camera_push_state();
        input_os_c_camera_set_follow_flags(false, true);
    } else {
        input_os_c_camera_pop_state();
    }
}

// =========================================================================================================================
// The keyboard (vsdk/unnamed_key_0x5093a0.cpp)
// =========================================================================================================================

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_mark(code: c_int, state: c_int, latency: c_int) {
    count(C_KEY_MARK);
    let mut code = rs_input_os_key_remap_layout(code);
    code = input_os_c_key_bind(code);
    if code == 0xc5 && key_numlock_fix_enabled == 1 {
        rs_input_os_key_numlock_off();
    }
    if key_inited == 0 {
        return;
    }
    let lock = addr_of_mut!(key_lock);
    input_os_w_EnterCriticalSection(lock);
    let event_time = input_os_w_timer_get(1000).wrapping_sub(latency) as u32;
    let scancode = (code & 0xff) as u32;
    let s = scancode as usize;
    let t = kt();
    if state == 0 {
        key_last_released = scancode as i32;
        *down_state(s as isize) = 0;
        (*t).release_counts[s] = (*t).release_counts[s].wrapping_add(1);
        if event_time < (*t).timestamps[s] {
            (*t).total[s] = 0;
        } else {
            (*t).total[s] = (*t).total[s].wrapping_add(event_time.wrapping_sub((*t).timestamps[s]));
        }
    } else {
        key_last_pressed = scancode as i32;
        key_last_event_time = event_time;
        if *down_state(s as isize) == 0 {
            (*t).timestamps[s] = event_time;
            (*t).press_counts[s] = (*t).press_counts[s].wrapping_add(1);
            *down_state(s as isize) = 1;
        } else if key_repeat_enabled == 0 || scancode == KEY_ESC {
            input_os_w_LeaveCriticalSection(lock);
            return;
        }
        if scancode != 0xaa {
            let mut keycode = scancode as u16;
            if *down_state(KEY_LSHIFT as isize) != 0 || *down_state(KEY_RSHIFT as isize) != 0 {
                keycode |= KEY_SHIFTED;
            }
            if *down_state(KEY_LALT as isize) != 0 || *down_state(KEY_RALT as isize) != 0 {
                keycode |= KEY_ALTED;
            }
            if *down_state(KEY_LCONTROL as isize) != 0 || *down_state(KEY_RCONTROL as isize) != 0 {
                keycode |= KEY_CTRLED;
            }
            if *down_state(KEY_LAPOSTRO as isize) != 0 && key_debug_modifier != 0 {
                keycode |= 0x800;
            }
            if keycode != 0 {
                let mut next = (*t).queue_tail.wrapping_add(1);
                if next as u32 >= 16 {
                    next = 0;
                }
                if next != (*t).queue_head {
                    let tail = (*t).queue_tail as isize;
                    *((*t).queue.as_mut_ptr().offset(tail)) = keycode;
                    *((*t).queue_times.as_mut_ptr().offset(tail)) = event_time;
                    (*t).queue_tail = next;
                }
            }
        }
    }
    input_os_w_LeaveCriticalSection(lock);
}

/// 1: the UK backslash 0x56 -> 0x2b; 2: AZERTY; 3: QWERTZ; 4: scan code 0 -> A.
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_remap_layout(code: c_int) -> c_int {
    count(C_KEY_REMAP_LAYOUT);
    match key_layout {
        1 => {
            if code == 0x56 {
                0x2b
            } else {
                code
            }
        }
        4 => {
            if code == 0 {
                0x1e
            } else {
                code
            }
        }
        2 => match code {
            0x1e => 0x10,
            0x32 => 0x33,
            0x2c => 0x11,
            0x27 => 0x32,
            0x33 => 0x27,
            0x10 => 0x1e,
            0x11 => 0x2c,
            _ => code,
        },
        3 => match code {
            0x15 => 0x2c,
            0x2c => 0x15,
            _ => code,
        },
        _ => code,
    }
}

unsafe fn set_numlock(on: u8) {
    let mut state = [0u8; 256];
    input_os_w_GetKeyboardState(state.as_mut_ptr());
    state[VK_NUMLOCK] = on;
    input_os_w_SetKeyboardState(state.as_mut_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_numlock_off() {
    count(C_KEY_NUMLOCK_OFF);
    set_numlock(0);
}

/// The scan code from lParam bits 16-23 (+0x80 extended); Print Screen is KEY_SYSRQ, the right shift and alt count as
/// the left ones.
unsafe fn scancode_of(vk: c_int, lparam: c_int) -> c_int {
    let mut scancode = (lparam >> 16) & 0xff;
    if lparam & 0x1000000 != 0 {
        scancode += 0x80;
    }
    if vk == VK_SNAPSHOT {
        scancode = KEY_SYSRQ;
    } else if scancode == KEY_RSHIFT as c_int {
        scancode = KEY_LSHIFT as c_int;
    } else if scancode == KEY_RALT as c_int {
        scancode = KEY_LALT as c_int;
    }
    scancode
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_on_keydown(vk: c_int, lparam: c_int, latency: c_int) {
    count(C_KEY_ON_KEYDOWN);
    if key_inited == 0 {
        return;
    }
    rs_input_os_key_mark(scancode_of(vk, lparam), 1, latency);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_on_keyup(vk: c_int, lparam: c_int, latency: c_int) {
    count(C_KEY_ON_KEYUP);
    if key_inited == 0 {
        return;
    }
    let scancode = scancode_of(vk, lparam);
    if scancode == KEY_SYSRQ {
        rs_input_os_key_mark(KEY_SYSRQ, 1, latency);
        rs_input_os_key_mark(KEY_SYSRQ, 0, latency);
    } else {
        rs_input_os_key_mark(scancode, 0, latency);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_init(layout: c_int, fix_numlock: bool) {
    count(C_KEY_INIT);
    if key_inited != 0 {
        return;
    }
    key_layout = layout;
    key_repeat_enabled = 1;
    let lock = addr_of_mut!(key_lock);
    input_os_w_InitializeCriticalSection(lock);
    input_os_w_EnterCriticalSection(lock);
    key_last_event_time = input_os_w_timer_get(1000) as u32;
    rs_input_os_key_flush();
    input_os_w_LeaveCriticalSection(lock);
    key_numlock_fix_enabled = fix_numlock as u8;
    if fix_numlock && rs_input_os_key_numlock_fix() == -1 {
        key_numlock_fix_enabled = 0;
    }
    rs_input_os_os_add_msg_handler(core::mem::transmute::<*const c_void, Option<Handler>>(input_os_c_fp(FP_KEY_MSG_HANDLER)));
    input_os_w_atexit(input_os_c_fp(FP_KEY_CLOSE));
    key_inited = 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_close() {
    count(C_KEY_CLOSE);
    if key_inited == 0 {
        return;
    }
    if key_numlock_restore != 0 {
        rs_input_os_key_numlock_on();
        key_numlock_restore = 0;
    }
    key_inited = 0;
    input_os_w_DeleteCriticalSection(addr_of_mut!(key_lock));
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_numlock_on() {
    count(C_KEY_NUMLOCK_ON);
    set_numlock(1);
}

/// GetMessageTime before timeGetTime; the latency never negative, 0 under FixedFrameTime ([Debug], FIXED_BUILD).
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_msg_handler(msg: u32, wparam: usize, lparam: isize) {
    count(C_KEY_MSG_HANDLER);
    let msg_time = input_os_w_GetMessageTime();
    let mut latency = input_os_w_timeGetTime().wrapping_sub(msg_time as u32) as i32;
    if latency < 0 {
        latency = 0;
    }
    if exp_repro_virtual != 0 {
        latency = 0;
    }
    match msg {
        0x100 | 0x104 => rs_input_os_key_on_keydown(wparam as c_int, lparam as c_int, latency),
        0x101 | 0x105 => rs_input_os_key_on_keyup(wparam as c_int, lparam as c_int, latency),
        0x8 | 0x7 => rs_input_os_key_flush(),
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_numlock_fix() -> c_int {
    count(C_KEY_NUMLOCK_FIX);
    let mut info = OsVersionInfoA { size: 148, major: 0, minor: 0, build: 0, platform_id: 0, csd: [0; 128] };
    input_os_w_GetVersionExA(&mut info);
    if info.platform_id == 2 {
        return -1;
    }
    if rs_input_os_key_numlock_is_on() {
        key_numlock_restore = 1;
        rs_input_os_key_numlock_off();
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_numlock_is_on() -> bool {
    count(C_KEY_NUMLOCK_IS_ON);
    let mut state = [0u8; 256];
    input_os_w_GetKeyboardState(state.as_mut_ptr());
    state[VK_NUMLOCK] != 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_flush() {
    count(C_KEY_FLUSH);
    if key_inited == 0 {
        return;
    }
    let lock = addr_of_mut!(key_lock);
    input_os_w_EnterCriticalSection(lock);
    let t = kt();
    (*t).queue_tail = 0;
    (*t).queue_head = 0;
    for i in 0..16 {
        (*t).queue[i] = 0;
        (*t).queue_times[i] = 0;
    }
    let now = input_os_w_timer_get(1000) as u32;
    for i in 0..256 {
        *down_state(i as isize) = 0;
        (*t).checked[i] = now;
        (*t).timestamps[i] = now;
        (*t).total[i] = 0;
        (*t).press_counts[i] = 0;
        (*t).release_counts[i] = 0;
    }
    input_os_w_LeaveCriticalSection(lock);
}

/// The fraction of the time since the last call the key was down.
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_down_time(key: c_int) -> f32 {
    count(C_KEY_DOWN_TIME);
    if key_inited == 0 || key as u32 >= 0x100 {
        return 0.0;
    }
    let k = key as usize;
    let lock = addr_of_mut!(key_lock);
    input_os_w_EnterCriticalSection(lock);
    let t = kt();
    let now = input_os_w_timer_get(1000) as u32;
    let elapsed = now.wrapping_sub((*t).checked[k]);
    (*t).checked[k] = now;
    if elapsed <= 1 {
        (*t).timestamps[k] = now;
        if *down_state(k as isize) != 0 {
            input_os_w_LeaveCriticalSection(lock);
            return 1.0;
        }
        input_os_w_LeaveCriticalSection(lock);
        return 0.0;
    }
    let held;
    if *down_state(k as isize) == 0 {
        held = (*t).total[k];
        (*t).total[k] = 0;
    } else {
        held = now.wrapping_sub((*t).timestamps[k]);
        (*t).timestamps[k] = now;
    }
    input_os_w_LeaveCriticalSection(lock);
    (w(held as f32) / w(elapsed as f32)) as f32
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_to_ascii(key: c_int) -> c_int {
    count(C_KEY_TO_ASCII);
    if key_inited == 0 {
        return 0xff;
    }
    let shifted = key & KEY_SHIFTED as c_int;
    let mut key = key & 0xff;
    key = input_os_c_key_physical(key);
    if key >= 0x7f {
        return 0xff;
    }
    if shifted != 0 {
        return *(addr_of!(key_ascii_table_shifted) as *const i32).offset(key as isize);
    }
    *(addr_of!(key_ascii_table) as *const i32).offset(key as isize)
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_inkey() -> c_int {
    count(C_KEY_INKEY);
    let mut key = 0;
    if key_inited == 0 {
        return 0;
    }
    let lock = addr_of_mut!(key_lock);
    input_os_w_EnterCriticalSection(lock);
    let t = kt();
    if (*t).queue_tail != (*t).queue_head {
        key = *(*t).queue.as_ptr().offset((*t).queue_head as isize) as c_int;
        (*t).queue_head = (*t).queue_head.wrapping_add(1);
        if (*t).queue_head as u32 >= 16 {
            (*t).queue_head = 0;
        }
    }
    input_os_w_LeaveCriticalSection(lock);
    key
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_get_press_count(key: c_int) -> c_int {
    count(C_KEY_GET_PRESS_COUNT);
    if key_inited == 0 || key < 0 || key >= 0x100 {
        return 0;
    }
    let lock = addr_of_mut!(key_lock);
    input_os_w_EnterCriticalSection(lock);
    let t = kt();
    let n = (*t).press_counts[key as usize];
    (*t).press_counts[key as usize] = 0;
    input_os_w_LeaveCriticalSection(lock);
    n
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_queue_not_empty() -> c_int {
    count(C_KEY_QUEUE_NOT_EMPTY);
    let mut result = 0;
    if key_inited == 0 {
        return 0;
    }
    let lock = addr_of_mut!(key_lock);
    input_os_w_EnterCriticalSection(lock);
    let t = kt();
    if (*t).queue_tail != (*t).queue_head {
        result = 1;
    }
    input_os_w_LeaveCriticalSection(lock);
    result
}

/// No bounds check (the C++'s raw index).
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_key_is_down(key: c_int) -> bool {
    count(C_KEY_IS_DOWN);
    *down_state(key as isize) != 0
}

// =========================================================================================================================
// The mouse (vsdk/unnamed_mouse_0x500a30.cpp)
// =========================================================================================================================

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_update() {
    count(C_MOUSE_UPDATE);
    mouse_dx = 0;
    mouse_dy = 0;
    mouse_dz = 0;
    if mouse_inited == 0 {
        return;
    }
    let lock = addr_of_mut!(mouse_lock);
    input_os_w_EnterCriticalSection(lock);
    for i in 0..3isize {
        let (b, l) = (btn(i), btn_live(i));
        (*b).down = (*l).down;
        (*b).double_clicked = (*l).double_clicked;
        (*b)._pad = (*l)._pad;
        (*b).presses = (*l).presses;
        (*b).releases = (*l).releases;
        (*b).timer = (*l).timer;
        (*l).presses = 0;
        (*l).releases = 0;
        (*l).double_clicked = 0;
    }
    input_os_w_LeaveCriticalSection(lock);
    if mouse_use_cursor == 0 {
        rs_input_os_mouse_di_read();
        return;
    }
    let cx = mouse_screen_w / 2;
    let cy = mouse_screen_h / 2;
    let mut pt = Point { x: 0, y: 0 };
    input_os_w_GetCursorPos(&mut pt);
    input_os_w_screen_to_client(rs_input_os_os_get_main_wnd(), &mut pt);
    let mut x = pt.x;
    let mut y = pt.y;
    rs_input_os_clamp_int(&mut x, 0, mouse_screen_w.wrapping_sub(1));
    rs_input_os_clamp_int(&mut y, 0, mouse_screen_h.wrapping_sub(1));
    if x != pt.x || y != pt.y {
        rs_input_os_mouse_set_pos(x, y);
    }
    input_os_w_EnterCriticalSection(lock);
    mouse_x = x;
    mouse_y = y;
    mouse_z = mouse_wheel;
    mouse_dx = mouse_x.wrapping_sub(mouse_prev_x);
    mouse_dy = mouse_y.wrapping_sub(mouse_prev_y);
    mouse_dz = mouse_z.wrapping_sub(mouse_last_z);
    input_os_w_LeaveCriticalSection(lock);
    if keep_mouse_centered != 0 && mouse_hidden != 0 {
        if mouse_dx != 0 || mouse_dy != 0 {
            rs_input_os_mouse_set_pos(cx, cy);
        }
        mouse_prev_x = cx;
        mouse_prev_y = cy;
    } else {
        mouse_prev_x = x;
        mouse_prev_y = y;
    }
    mouse_last_z = mouse_z;
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_set_pos(x: c_int, y: c_int) {
    count(C_MOUSE_SET_POS);
    if rs_input_os_os_foreground() {
        let mut pt = Point { x, y };
        input_os_w_client_to_screen(rs_input_os_os_get_main_wnd(), &mut pt);
        input_os_w_SetCursorPos(pt.x, pt.y);
    }
}

const DIERR_INPUTLOST: i32 = 0x8007_001Eu32 as i32;
const DIERR_NOTACQUIRED: i32 = 0x8007_000Cu32 as i32;

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_di_read() {
    count(C_MOUSE_DI_READ);
    let mut state = DiMouseState { lx: 0, ly: 0, lz: 0, buttons: [0; 4] };
    mouse_dx = 0;
    mouse_dy = 0;
    mouse_dz = 0;
    if mouse_di_active == 0 {
        return;
    }
    let mut hr;
    loop {
        hr = input_os_c_di_get_state(mouse_di_device, 16, &mut state as *mut DiMouseState as *mut c_void);
        if hr != DIERR_INPUTLOST && hr != DIERR_NOTACQUIRED {
            break;
        }
        input_os_w_Sleep(500);
        hr = input_os_c_di_acquire(mouse_di_device);
        if hr < 0 {
            break;
        }
    }
    if hr >= 0 {
        mouse_dx = state.lx;
        mouse_dy = state.ly;
        mouse_dz = state.lz;
    } else {
        mouse_dx = 0;
        mouse_dy = 0;
        mouse_dz = 0;
    }
    mouse_x = mouse_x.wrapping_add(mouse_dx);
    mouse_y = mouse_y.wrapping_add(mouse_dy);
    mouse_z = mouse_z.wrapping_add(mouse_dz);
    if mouse_x < 0 {
        mouse_x = 0;
    }
    if mouse_y < 0 {
        mouse_y = 0;
    }
    if mouse_x >= mouse_screen_w {
        mouse_x = mouse_screen_w.wrapping_sub(1);
    }
    if mouse_y >= mouse_screen_h {
        mouse_y = mouse_screen_h.wrapping_sub(1);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_init(wd: c_int, ht: c_int) {
    count(C_MOUSE_INIT);
    if mouse_inited != 0 {
        return;
    }
    mouse_inited = 1;
    mouse_screen_w = wd;
    mouse_screen_h = ht;
    let lock = addr_of_mut!(mouse_lock);
    input_os_w_InitializeCriticalSection(lock);
    input_os_w_EnterCriticalSection(lock);
    mouse_wheel = 0;
    mouse_x = mouse_screen_w / 2;
    mouse_y = mouse_screen_h / 2;
    rs_input_os_mouse_update();
    rs_input_os_mouse_flush();
    if rs_input_os_mouse_di_init() == -1 {
        mouse_use_cursor = 1;
    }
    rs_input_os_os_add_msg_handler(core::mem::transmute::<*const c_void, Option<Handler>>(input_os_c_fp(FP_MOUSE_MSG_HANDLER)));
    input_os_w_LeaveCriticalSection(lock);
    input_os_w_atexit(input_os_c_fp(FP_MOUSE_CLOSE));
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_di_init() -> c_int {
    count(C_MOUSE_DI_INIT);
    if mouse_use_cursor == 1 {
        return -1;
    }
    mouse_di_active = 0;
    if input_os_c_di_create(addr_of_mut!(mouse_dinput), 0x700) < 0 && input_os_c_di_create(addr_of_mut!(mouse_dinput), 0x300) < 0 {
        return -1;
    }
    if input_os_c_di_create_device(mouse_dinput, addr_of_mut!(mouse_di_device)) < 0 {
        return -1;
    }
    if input_os_c_di_set_data_format(mouse_di_device) < 0 {
        return -1;
    }
    if input_os_c_di_set_coop(mouse_di_device, rs_input_os_os_get_main_wnd(), 2 | 4) < 0 {
        return -1;
    }
    input_os_c_di_acquire(mouse_di_device);
    mouse_di_active = 1;
    0
}

/// The buttons through [KeyBindings] (modern_mouse_button, which calls mouse_mark_button); the wheel delta is the
/// signed high word of wparam.
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_msg_handler(msg: u32, wparam: usize, _lparam: isize) {
    count(C_MOUSE_MSG_HANDLER);
    match msg {
        0x201 => input_os_c_mouse_button(0, true),
        0x202 => input_os_c_mouse_button(0, false),
        0x204 => input_os_c_mouse_button(1, true),
        0x205 => input_os_c_mouse_button(1, false),
        0x207 => input_os_c_mouse_button(2, true),
        0x208 => input_os_c_mouse_button(2, false),
        0x20a => {
            let lock = addr_of_mut!(mouse_lock);
            input_os_w_EnterCriticalSection(lock);
            mouse_wheel = mouse_wheel.wrapping_add(((wparam >> 16) & 0xffff) as u16 as i16 as i32);
            input_os_w_LeaveCriticalSection(lock);
        }
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_close() {
    count(C_MOUSE_CLOSE);
    if mouse_inited != 0 {
        rs_input_os_mouse_di_close();
        mouse_inited = 0;
        input_os_w_DeleteCriticalSection(addr_of_mut!(mouse_lock));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_di_close() {
    count(C_MOUSE_DI_CLOSE);
    if !mouse_di_device.is_null() {
        input_os_c_di_unacquire(mouse_di_device);
        input_os_c_di_release_device(mouse_di_device);
        mouse_di_device = null_mut();
    }
    if !mouse_dinput.is_null() {
        input_os_c_di_release(mouse_dinput);
        mouse_dinput = null_mut();
    }
    mouse_di_active = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_flush() {
    count(C_MOUSE_FLUSH);
    if mouse_inited == 0 {
        return;
    }
    rs_input_os_mouse_update();
    mouse_dx = 0;
    mouse_dy = 0;
    mouse_dz = 0;
    let lock = addr_of_mut!(mouse_lock);
    input_os_w_EnterCriticalSection(lock);
    for i in 0..3isize {
        let b = btn(i);
        (*b).double_clicked = 0;
        (*b).releases = 0;
        (*b).presses = 0;
        let l = btn_live(i);
        input_os_c_timer_set_timeout(addr_of_mut!((*l).timer), 0);
        (*l).down = 0;
    }
    input_os_w_LeaveCriticalSection(lock);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_mark_button(button: c_int, down: bool) {
    count(C_MOUSE_MARK_BUTTON);
    if mouse_inited == 0 {
        return;
    }
    if !(0..3).contains(&button) {
        return;
    }
    let lock = addr_of_mut!(mouse_lock);
    input_os_w_EnterCriticalSection(lock);
    let l = btn_live(button as isize);
    if ((*l).down != 0) != down {
        (*l).down = down as u8;
        if down {
            (*l).presses = (*l).presses.wrapping_add(1);
            if !input_os_c_timer_elapsed(addr_of_mut!((*l).timer)) {
                (*l).double_clicked = 1;
            }
            input_os_c_timer_set_timeout(addr_of_mut!((*l).timer), mouse_double_click_time);
        } else {
            (*l).releases = (*l).releases.wrapping_add(1);
        }
    }
    input_os_w_LeaveCriticalSection(lock);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_clear_clicks() {
    count(C_MOUSE_CLEAR_CLICKS);
    if mouse_inited == 0 {
        return;
    }
    let lock = addr_of_mut!(mouse_lock);
    input_os_w_EnterCriticalSection(lock);
    for i in 0..3isize {
        let b = btn(i);
        (*b).double_clicked = 0;
        (*b).releases = 0;
        (*b).presses = 0;
    }
    input_os_w_LeaveCriticalSection(lock);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_get_pos(x: *mut c_int, y: *mut c_int, z: *mut c_int) -> c_int {
    count(C_MOUSE_GET_POS);
    if mouse_inited == 0 {
        *z = 0;
        *y = 0;
        *x = 0;
        return -1;
    }
    *x = mouse_x;
    *y = mouse_y;
    *z = mouse_z;
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_move_to(x: c_int, y: c_int) {
    count(C_MOUSE_MOVE_TO);
    if mouse_use_cursor == 0 {
        mouse_x = x;
        mouse_y = y;
        return;
    }
    if x != mouse_x || y != mouse_y {
        rs_input_os_mouse_set_pos(x, y);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_is_down(button: c_int) -> bool {
    count(C_MOUSE_IS_DOWN);
    if mouse_inited == 0 {
        return false;
    }
    (*btn(button as isize)).down != 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_was_double_clicked(button: c_int) -> bool {
    count(C_MOUSE_WAS_DOUBLE_CLICKED);
    if mouse_inited == 0 {
        return false;
    }
    (*btn(button as isize)).double_clicked != 0
}

/// The latched copy of the timer; no mouse_inited test.
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_time_since_press(button: c_int) -> c_int {
    count(C_MOUSE_TIME_SINCE_PRESS);
    mouse_double_click_time.wrapping_sub(input_os_c_timer_remaining(addr_of_mut!((*btn(button as isize)).timer)))
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_was_pressed(button: c_int) -> bool {
    count(C_MOUSE_WAS_PRESSED);
    if mouse_inited == 0 {
        return false;
    }
    (*btn(button as isize)).presses > 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_was_released(button: c_int) -> bool {
    count(C_MOUSE_WAS_RELEASED);
    if mouse_inited == 0 {
        return false;
    }
    (*btn(button as isize)).releases > 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_mouse_get_delta(dx: *mut c_int, dy: *mut c_int, dz: *mut c_int) {
    count(C_MOUSE_GET_DELTA);
    *dx = mouse_dx;
    *dy = mouse_dy;
    *dz = mouse_dz;
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_clamp_int(v: *mut c_int, lo: c_int, hi: c_int) {
    count(C_CLAMP_INT);
    if *v < lo {
        *v = lo;
    } else if *v > hi {
        *v = hi;
    }
}

// =========================================================================================================================
// The os unit (vsdk/unnamed_os_0x530b90.cpp)
// =========================================================================================================================

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_find_window_callback(hwnd: *mut c_void, title: isize) -> i32 {
    count(C_OS_FIND_WINDOW_CALLBACK);
    let mut text = [0u8; 128];
    if input_os_w_GetWindowTextA(hwnd, text.as_mut_ptr(), 127) != 0 && !c_strstr(text.as_ptr(), title as *const u8).is_null() {
        os_prev_instance_found = 1;
        return 0;
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_timer_wait(ms: c_int) {
    count(C_TIMER_WAIT);
    input_os_w_Sleep(ms as u32);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_get_main_wnd() -> *mut c_void {
    count(C_OS_GET_MAIN_WND);
    main_wnd
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_foreground() -> bool {
    count(C_OS_FOREGROUND);
    is_main_wnd_active != 0
}

/// No bounds check of the 32 slots.
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_add_msg_handler(handler: Option<Handler>) {
    count(C_OS_ADD_MSG_HANDLER);
    let i = os_num_msg_handlers;
    os_num_msg_handlers = i.wrapping_add(1);
    *(addr_of_mut!(os_msg_handlers) as *mut Option<Handler>).offset(i as isize) = handler;
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_poll() {
    count(C_OS_POLL);
    rs_input_os_os_pump_messages(0);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_pump_messages(_unused: c_int) -> c_int {
    count(C_OS_PUMP_MESSAGES);
    let mut msg = Msg { hwnd: null_mut(), message: 0, wparam: 0, lparam: 0, time: 0, pt: Point { x: 0, y: 0 }, private: 0 };
    while input_os_w_PeekMessageA(&mut msg, null_mut(), 0, 0, 1) != 0 {
        input_os_w_TranslateMessage(&msg);
        input_os_w_DispatchMessageA(&msg);
    }
    0
}

/// [Debug] MultiInstance=1 (the 64-bit host, round 6) skips the single-instance check: no mutex at all.
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_init(name: *const u8, title: *const u8) {
    count(C_OS_INIT);
    let mname = addr_of_mut!(os_mutex_name) as *mut u8;
    let wtitle = addr_of_mut!(os_window_title) as *mut u8;
    let wclass = addr_of_mut!(os_window_class) as *mut u8;
    c_strcpy(mname, name);
    c_strcpy(wtitle, title);
    c_strcpy(wclass, name);
    if input_os_c_ini_int(b"Debug\0".as_ptr(), b"MultiInstance\0".as_ptr(), 0) == 0 {
        let mutex = input_os_w_OpenMutexA(0x1F0001, 0, mname);
        if !mutex.is_null() {
            input_os_w_ReleaseMutex(mutex);
            let wnd = input_os_w_FindWindowA(wclass, wtitle);
            if !wnd.is_null() {
                input_os_w_SetForegroundWindow(wnd);
            }
            input_os_w_exit(1);
        }
        os_instance_mutex = input_os_w_CreateMutexA(null_mut(), 1, mname);
        if input_os_w_GetLastError() == 183 {
            let wnd = input_os_w_FindWindowA(wclass, wtitle);
            if !wnd.is_null() {
                input_os_w_SetForegroundWindow(wnd);
            }
            input_os_w_exit(1);
        }
    }
    input_os_w_CoInitialize(null_mut());
    input_os_w_InitializeCriticalSection(addr_of_mut!(os_critical_section));
    rs_input_os_os_init_window(0);
    os_inited = 1;
    rs_input_os_os_find_previous_instance();
    input_os_w_atexit(rs_input_os_os_atexit_nop as *const c_void);
}

/// Looks for a window titled "[run] - <exe name> -"; the result is never read.
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_find_previous_instance() {
    count(C_OS_FIND_PREVIOUS_INSTANCE);
    os_prev_instance_found = 0;
    let module = input_os_w_GetModuleHandleA(null());
    if module.is_null() {
        return;
    }
    let mut path = [0u8; 128];
    if (input_os_w_GetModuleFileNameA(module, path.as_mut_ptr(), 127) as i32) < 1 {
        return;
    }
    let mut p = c_strstr(path.as_ptr(), b".exe\0".as_ptr()) as *mut u8;
    if p.is_null() {
        return;
    }
    *p = 0;
    while *p != b'\\' && *p != b'/' && *p != b':' {
        p = p.wrapping_sub(1);
    }
    p = p.add(1);
    if c_strlen(p) < 1 {
        return;
    }
    let mut title = Text::<256>::new();
    title.s(b"[run] - ").cs(p).s(b" -");
    input_os_w_EnumWindows(input_os_c_fp(FP_OS_FIND_WINDOW_CALLBACK), title.p() as isize);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_init_window(_unused: c_int) -> c_int {
    count(C_OS_INIT_WINDOW);
    rs_input_os_os_create_window();
    0
}

/// A 32x32 WS_POPUP window in the screen centre (the calls in the C++'s order).
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_create_window() -> c_int {
    count(C_OS_CREATE_WINDOW);
    let instance = input_os_w_GetModuleHandleA(null());
    let wclass = addr_of_mut!(os_window_class) as *const c_char;
    let icon = input_os_w_LoadIconA(instance, b"APP_ICON\0".as_ptr() as *const c_char);
    let cursor = input_os_w_LoadCursorA(null_mut(), 32512usize as *const c_char);
    let wc = WndClassExA {
        cb_size: 80,
        style: 0x1023,
        wnd_proc: input_os_c_fp(FP_OS_WNDPROC),
        cls_extra: 0,
        wnd_extra: 0,
        instance,
        icon,
        cursor,
        background: null_mut(),
        menu_name: null(),
        class_name: wclass,
        icon_sm: null_mut(),
    };
    if input_os_w_RegisterClassExA(&wc) == 0 {
        return 0;
    }
    let cx = input_os_w_GetSystemMetrics(0);
    let cy = input_os_w_GetSystemMetrics(1);
    main_wnd = input_os_w_CreateWindowExA(0, wclass as *const u8, addr_of!(os_window_title) as *const u8, 0x8000_0000,
                                          cx.wrapping_sub(32) / 2, cy.wrapping_sub(32) / 2, 32, 32, null_mut(),
                                          null_mut(), instance, null_mut());
    input_os_w_ShowCursor(0);
    input_os_w_ClipCursor(null());
    input_os_w_SetActiveWindow(main_wnd);
    input_os_w_SetForegroundWindow(main_wnd);
    1
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_wndproc(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize {
    count(C_OS_WNDPROC);
    let mut i = 0;
    while i < os_num_msg_handlers {
        input_os_w_handler(i, msg, wparam, lparam);
        i += 1;
    }
    match msg {
        0x6 | 0x1c => {
            let was_active = is_main_wnd_active != 0;
            if msg == 0x6 {
                let lo = wparam & 0xffff;
                is_main_wnd_active = (lo == 1 || lo == 2) as u8;
            } else {
                is_main_wnd_active = (wparam != 0) as u8;
            }
            if was_active != (is_main_wnd_active != 0) {
                if is_main_wnd_active != 0 {
                    if !input_os_w_window_activate(main_wnd, true) {
                        let cx = input_os_w_GetSystemMetrics(0);
                        let cy = input_os_w_GetSystemMetrics(1);
                        input_os_w_SetWindowPos(main_wnd, -1isize as *mut c_void, 0, 0, cx, cy, 0);
                    }
                    input_os_w_SetThreadPriority(os_main_thread, 2);
                } else {
                    if !input_os_w_window_activate(main_wnd, false) {
                        let cx = input_os_w_GetSystemMetrics(0);
                        let cy = input_os_w_GetSystemMetrics(1);
                        input_os_w_SetWindowPos(main_wnd, -2isize as *mut c_void, 0, 0, cx, cy, 0);
                    }
                    input_os_w_SetThreadPriority(os_main_thread, 0);
                }
            }
            0
        }
        0x2 => {
            input_os_w_PostQuitMessage(0);
            0
        }
        0x112 => {
            if wparam == 0xF140 {
                0
            } else {
                input_os_w_DefWindowProcA(hwnd, 0x112, wparam, lparam)
            }
        }
        0x113 | 0x310 | 0x311 | 0x7e => 0,
        0x30f => 1,
        _ => input_os_w_DefWindowProcA(hwnd, msg, wparam, lparam),
    }
}

/// os_init's atexit function (a bare return).
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_atexit_nop() {
    count(C_OS_ATEXIT_NOP);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_close_main_window() {
    count(C_OS_CLOSE_MAIN_WINDOW);
    input_os_w_ReleaseMutex(os_instance_mutex);
    input_os_w_PostMessageA(main_wnd, 0x2, 0, 0);
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_os_seed_random(seed: c_int) {
    count(C_OS_SEED_RANDOM);
    if seed == -1 {
        input_os_w_srand(input_os_w_time(null_mut()) as u32);
    } else {
        input_os_w_srand(seed as u32);
    }
    input_os_w_rand();
    input_os_w_rand();
    input_os_w_rand();
}

#[no_mangle]
pub unsafe extern "C" fn rs_input_os_cpu_read_tsc() -> u32 {
    count(C_CPU_READ_TSC);
    input_os_w_rdtsc() as u32
}

unsafe fn cpuid(leaf: u32) -> [u32; 4] {
    let r = core::arch::x86_64::__cpuid(leaf);
    [r.eax, r.ebx, r.ecx, r.edx]
}

/// (family, mmx, 3dnow, katmai, tsc, name, mhz), as the 64-bit build compiles it (CPUID through the intrinsic). The
/// original's bugs are kept: mmx always 1, the AMD / Intel names test the pointer `mmx` (always "Yes" / " w/ MMX").
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_cpu_identify(family: *mut c_int, mmx: *mut c_int, amd3dnow: *mut c_int, katmai: *mut c_int,
                                                  tsc: *mut c_int, name: *mut u8, mhz: *mut c_int) {
    count(C_CPU_IDENTIFY);
    *family = 0;
    *mmx = 0;
    *amd3dnow = 0;
    *tsc = 0;
    *katmai = 0;
    if !mhz.is_null() {
        *mhz = 0;
    }
    let mut vendor = [0u8; 16];
    let r0 = cpuid(0);
    vendor[0..4].copy_from_slice(&r0[1].to_le_bytes());
    vendor[4..8].copy_from_slice(&r0[3].to_le_bytes());
    vendor[8..12].copy_from_slice(&r0[2].to_le_bytes());
    let r1 = cpuid(1);
    let mut eax1 = r1[0];
    let mut features = r1[3];
    *family = ((eax1 >> 8) & 0xf) as c_int;
    if *family < 5 {
        *family = 4;
        if !name.is_null() {
            c_strcpy(name, b"Not Pentium Compatible\0".as_ptr());
        }
        return;
    }
    if features & 0x10 != 0 {
        *tsc = 1;
    }
    if features & 0x800000 == 0 {
        *mmx = 0;
    }
    *mmx = 1; // mmx_ok is never cleared
    if *family > 5 && features & 0x2000000 != 0 {
        *katmai = 1;
    }
    if c_stricmp(vendor.as_ptr(), b"AuthenticAMD\0".as_ptr()) == 0 {
        eax1 = cpuid(0x8000_0000)[0];
        if eax1 < 0x8000_0005 {
            if !name.is_null() {
                let mut t = Text::<128>::new();
                t.s(b"AMD-K").d(*family).s(b", MMX:").s(if !mmx.is_null() { b"Yes" } else { b"No" });
                c_strcpy(name, t.p());
            }
        } else {
            let r = cpuid(0x8000_0001);
            features = r[3];
            if features & 0x8000_0000 != 0 {
                *amd3dnow = 1;
            }
            if !name.is_null() {
                let mut brand = [0u8; 64];
                for leaf in 0..3u32 {
                    let r = cpuid(0x8000_0002 + leaf);
                    for (k, v) in [r[0], r[1], r[2], r[3]].iter().enumerate() {
                        let o = 16 * leaf as usize + 4 * k;
                        brand[o..o + 4].copy_from_slice(&v.to_le_bytes());
                    }
                }
                c_strcpy(name, brand.as_ptr());
            }
        }
    } else if c_stricmp(vendor.as_ptr(), b"GenuineIntel\0".as_ptr()) == 0 {
        if !name.is_null() {
            match *family {
                5 => {
                    c_strcpy(name, b"Intel Pentium\0".as_ptr());
                    if !mmx.is_null() {
                        c_strcat(name, b" w/ MMX\0".as_ptr());
                    }
                }
                6 => {
                    if *katmai != 0 {
                        c_strcpy(name, b"Intel Pentium III\0".as_ptr());
                    } else if !mmx.is_null() {
                        c_strcpy(name, b"Intel Pentium II w/ MMX\0".as_ptr());
                    } else {
                        c_strcpy(name, b"Intel Pentium Pro\0".as_ptr());
                    }
                }
                f => {
                    let mut t = Text::<128>::new();
                    t.s(b"Intel i").d(f).s(b"86");
                    c_strcpy(name, t.p());
                }
            }
        }
    } else if !name.is_null() {
        let mut t = Text::<128>::new();
        if *mmx != 0 {
            t.d(*family).s(b"86 w/ MMX Compatible");
        } else {
            t.d(*family).s(b"86 Compatible");
        }
        c_strcpy(name, t.p());
    }
    let _ = eax1;
    if !mhz.is_null() {
        *mhz = 0;
        if *tsc != 0 {
            let saved_pclass = input_os_w_GetPriorityClass(null_mut());
            let prev_priority = input_os_w_GetThreadPriority(null_mut());
            input_os_w_SetPriorityClass(null_mut(), 0x100);
            input_os_w_SetThreadPriority(null_mut(), 15);
            input_os_w_Sleep(100);
            let (mut tsc0, mut tsc_end);
            loop {
                let begin = input_os_w_timeGetTime();
                tsc0 = rs_input_os_cpu_read_tsc();
                while input_os_w_timeGetTime() < begin.wrapping_add(100) {}
                tsc_end = rs_input_os_cpu_read_tsc();
                let _time_end = input_os_w_timeGetTime();
                if tsc0 <= tsc_end {
                    break;
                }
            }
            let tsc_diff = tsc_end.wrapping_sub(tsc0) as i32;
            let rate = tsc_diff.wrapping_add(833333) / 1666667;
            *mhz = rate.wrapping_mul(1666667) / 100000;
            input_os_w_SetPriorityClass(null_mut(), saved_pclass);
            input_os_w_SetThreadPriority(null_mut(), prev_priority);
        }
    }
}

unsafe fn tb_line(tb: *mut c_void, text: *const u8) {
    input_os_w_TextBuffer_printf(tb, b"%s\0".as_ptr(), text);
}

/// The CPU type, speed, extensions and RAM size into tb; with test_ram the copy speed (four times the real rate).
#[no_mangle]
pub unsafe extern "C" fn rs_input_os_PrintSystemInfo(tb: *mut c_void, _unused: c_int, test_ram: bool) {
    count(C_PRINT_SYSTEM_INFO);
    let mut name1 = [0u8; 0x80];
    let (mut fam, mut mmx_flag, mut amd_val, mut katmai, mut tsc_val, mut cpu_mhz) = (0, 0, 0, 0, 0, 0);
    rs_input_os_cpu_identify(&mut fam, &mut mmx_flag, &mut amd_val, &mut katmai, &mut tsc_val, name1.as_mut_ptr(), &mut cpu_mhz);
    let mut t = Text::<1024>::new();
    t.s(b"CPU Type: ").cs(name1.as_ptr()).s(b"\n");
    tb_line(tb, t.p());
    let mut t = Text::<1024>::new();
    t.s(b"CPU Speed: ").d(cpu_mhz).s(b" Mhz\n");
    tb_line(tb, t.p());
    let mut ext = Text::<1024>::new();
    if fam > 5 {
        ext.s(b"[PPro] ");
    }
    if mmx_flag != 0 {
        ext.s(b"[MMX] ");
    }
    if amd_val != 0 {
        ext.s(b"[3DNow] ");
    }
    if katmai != 0 {
        ext.s(b"[Katmai] ");
    }
    let mut t = Text::<1024>::new();
    t.s(b"CPU Extensions: ").cs(ext.p()).s(b"\n");
    tb_line(tb, t.p());
    let mut memstat = MemoryStatus { length: 56, memory_load: 0, total_phys: 0, avail_phys: 0, total_page_file: 0,
                                     avail_page_file: 0, total_virtual: 0, avail_virtual: 0 };
    input_os_w_GlobalMemoryStatus(&mut memstat);
    let mut ram_val = (memstat.total_phys.wrapping_add(0x200000) >> 22) as i32;
    ram_val = ram_val.wrapping_shl(2);
    let mut t = Text::<1024>::new();
    t.s(b"Total RAM: ").d(ram_val).s(b" MB\n");
    tb_line(tb, t.p());
    if test_ram {
        let dst = input_os_c_alloc(0x400000);
        let src = input_os_c_alloc(0x400000);
        let mut start: i64 = 0;
        input_os_w_QueryPerformanceCounter(&mut start);
        let mut copies: i32 = 0;
        let end_time = input_os_w_timeGetTime().wrapping_add(1000);
        while input_os_w_timeGetTime() < end_time {
            core::ptr::copy_nonoverlapping(src, dst, 0x10000 * 4);
            core::ptr::read_volatile(dst);
            copies = copies.wrapping_add(1);
        }
        let mut stop: i64 = 0;
        let mut freq: i64 = 0;
        input_os_w_QueryPerformanceCounter(&mut stop);
        input_os_w_QueryPerformanceFrequency(&mut freq);
        input_os_c_free(dst);
        input_os_c_free(src);
        let per_copy = stop.wrapping_sub(start) / copies as i64;
        let speed = (freq / per_copy) as i32;
        let mut t = Text::<1024>::new();
        t.s(b"RAM Speed: ").d(speed).s(b" MB/s\n");
        tb_line(tb, t.p());
    }
}

} // mod game
