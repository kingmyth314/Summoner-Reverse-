//! The keys host's calls out: Win32 (declared by hand, so tools/rust-host_keys-difftest.mjs can compile the module with
//! rustc alone), the C runtime, and the glue's `host_keys_c_*` (src/decomp/modern/rust_host_keys.cpp: the C++ host's
//! settings and log, the game's input and globals). Under `--cfg host_keys_difftest` the clock, the ini section reader and
//! the loader are the driver's stand-ins (`dt_*`, src/rust/pathfinding/src/host_keys/difftest.cpp), the same ones the
//! C++ reference is compiled against there.
#![allow(dead_code, non_snake_case, non_camel_case_types)]

use core::ffi::{c_char, c_int, c_void};

pub type HANDLE = *mut c_void;
pub type HWND = *mut c_void;
pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
pub const WAIT_OBJECT_0: u32 = 0;
pub const INFINITE: u32 = 0xffff_ffff;
pub const FILE_NOTIFY_CHANGE_SIZE: u32 = 0x8;
pub const FILE_NOTIFY_CHANGE_LAST_WRITE: u32 = 0x10;
pub const SW_RESTORE: i32 = 9;
pub const MAX_PATH: usize = 260;
pub const ERROR_SUCCESS: u32 = 0;

#[repr(C)]
pub struct STARTUPINFOA {
    pub cb: u32,
    pub lpReserved: *mut c_char,
    pub lpDesktop: *mut c_char,
    pub lpTitle: *mut c_char,
    pub dwX: u32,
    pub dwY: u32,
    pub dwXSize: u32,
    pub dwYSize: u32,
    pub dwXCountChars: u32,
    pub dwYCountChars: u32,
    pub dwFillAttribute: u32,
    pub dwFlags: u32,
    pub wShowWindow: u16,
    pub cbReserved2: u16,
    pub lpReserved2: *mut u8,
    pub hStdInput: HANDLE,
    pub hStdOutput: HANDLE,
    pub hStdError: HANDLE,
}
const _: () = assert!(core::mem::size_of::<STARTUPINFOA>() == 104);

#[repr(C)]
pub struct PROCESS_INFORMATION {
    pub hProcess: HANDLE,
    pub hThread: HANDLE,
    pub dwProcessId: u32,
    pub dwThreadId: u32,
}
const _: () = assert!(core::mem::size_of::<PROCESS_INFORMATION>() == 24);

pub type ThreadProc = unsafe extern "system" fn(*mut c_void) -> u32;

#[link(name = "kernel32")]
extern "system" {
    pub fn Sleep(ms: u32);
    pub fn CloseHandle(h: HANDLE) -> i32;
    pub fn GetModuleHandleA(name: *const c_char) -> HANDLE;
    pub fn FindFirstChangeNotificationA(path: *const c_char, subtree: i32, filter: u32) -> HANDLE;
    pub fn FindNextChangeNotification(h: HANDLE) -> i32;
    pub fn FindCloseChangeNotification(h: HANDLE) -> i32;
    pub fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    pub fn CreateProcessA(app: *const c_char, cmd: *mut c_char, pa: *mut c_void, ta: *mut c_void, inherit: i32, flags: u32,
                          env: *mut c_void, dir: *const c_char, si: *mut STARTUPINFOA, pi: *mut PROCESS_INFORMATION) -> i32;
    pub fn GetLastError() -> u32;
}

// The stand-ins of the difftest take these names (the C++ reference there is compiled with the same #defines).
#[cfg_attr(not(host_keys_difftest), link(name = "kernel32"))]
extern "system" {
    #[cfg_attr(host_keys_difftest, link_name = "dt_CreateThread")]
    pub fn CreateThread(sa: *mut c_void, stack: usize, start: ThreadProc, arg: *mut c_void, flags: u32, tid: *mut u32) -> HANDLE;
    #[cfg_attr(host_keys_difftest, link_name = "dt_GetTickCount")]
    pub fn GetTickCount() -> u32;
    #[cfg_attr(host_keys_difftest, link_name = "dt_QueryPerformanceCounter")]
    pub fn QueryPerformanceCounter(c: *mut i64) -> i32;
    #[cfg_attr(host_keys_difftest, link_name = "dt_QueryPerformanceFrequency")]
    pub fn QueryPerformanceFrequency(f: *mut i64) -> i32;
    #[cfg_attr(host_keys_difftest, link_name = "dt_LoadLibraryA")]
    pub fn LoadLibraryA(name: *const c_char) -> HANDLE;
    #[cfg_attr(host_keys_difftest, link_name = "dt_GetProcAddress")]
    pub fn GetProcAddress(m: HANDLE, name: *const c_char) -> *mut c_void;
    #[cfg_attr(host_keys_difftest, link_name = "dt_FreeLibrary")]
    pub fn FreeLibrary(m: HANDLE) -> i32;
    #[cfg_attr(host_keys_difftest, link_name = "dt_GetPrivateProfileSectionA")]
    pub fn GetPrivateProfileSectionA(app: *const c_char, out: *mut c_char, size: u32, file: *const c_char) -> u32;
}

#[link(name = "user32")]
extern "system" {
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetForegroundWindow() -> HWND;
    pub fn MapVirtualKeyA(code: u32, kind: u32) -> u32;
    pub fn FindWindowA(class: *const c_char, title: *const c_char) -> HWND;
    pub fn ShowWindow(w: HWND, cmd: i32) -> i32;
    pub fn SetForegroundWindow(w: HWND) -> i32;
}

pub(crate) use crate::glue::cfmt::atof;

/// The game's globals the keys host reads and writes (rust_host_keys.cpp fills it; the C++ names, whoever defines them).
#[repr(C)]
pub struct HostKeysGlobals {
    pub gameseq_state_cur: *mut c_int,
    pub game_flags: *mut c_int,
    pub frametime_divisor: *mut f32,
    pub key_layout: *mut c_int,
    pub mouse_screen_w: *mut c_int,
    pub mouse_screen_h: *mut c_int,
    pub mouse_inited: *mut u8,
    pub game_mouse_x: *mut c_int,
    pub game_mouse_y: *mut c_int,
    pub mouse_x: *mut c_int,
    pub mouse_y: *mut c_int,
}

pub type MsgHandler = extern "C" fn(u32, usize, isize);

// The glue (modern/rust_host_keys.cpp; the difftest's driver defines the same names).
extern "C" {
    /// `modern_log("%s", s)`.
    pub fn host_keys_c_log(s: *const c_char);
    /// `exp_log("%s", s)`.
    pub fn host_keys_c_exp_log(s: *const c_char);
    pub fn host_keys_c_host() -> c_int;
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_host_display_ini_path")] pub fn host_keys_c_ini_path() -> *const c_char;
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_host_display_dir")] pub fn host_keys_c_dir() -> *const c_char;
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_host_display_ini_int")] pub fn host_keys_c_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_host_display_ini_str")] pub fn host_keys_c_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    #[cfg_attr(feature = "retired_host_keys", link_name = "_Z11exp_ini_intPKcS0_i")] pub fn host_keys_c_exp_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_host_keys", link_name = "_Z14exp_ini_stringPKcS0_S0_Pci")] pub fn host_keys_c_exp_ini_string(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, n: c_int) -> c_int;
    pub fn host_keys_c_trace_on() -> c_int;
    /// `modern_host_trace("%s", s)`.
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_host_trace_line")] pub fn host_keys_c_trace(s: *const c_char);
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_input_os_key_mark")] pub fn host_keys_c_key_mark(code: c_int, down: c_int, latency: c_int);
    pub fn host_keys_c_mouse_mark_button(button: c_int, down: c_int);
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_input_os_mouse_set_pos")] pub fn host_keys_c_mouse_set_pos(x: c_int, y: c_int);
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_input_os_os_get_main_wnd")] pub fn host_keys_c_main_wnd() -> HWND;
    pub fn host_keys_c_foreground() -> c_int;
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_input_os_os_add_msg_handler")] pub fn host_keys_c_add_msg_handler(h: MsgHandler);
    #[cfg_attr(feature = "retired_host_keys", link_name = "_Z20execute_command_linePKc")] pub fn host_keys_c_execute_command_line(line: *const c_char) -> c_int;
    /// exp_cheats_load_keys (FIXED_BUILD; empty otherwise).
    #[cfg_attr(feature = "retired_host_keys", link_name = "_Z20exp_cheats_load_keysv")] pub fn host_keys_c_cheats_load_keys();
    /// exp_cheat_key (FIXED_BUILD; empty otherwise).
    #[cfg_attr(feature = "retired_host_keys", link_name = "_Z13exp_cheat_keyi")] pub fn host_keys_c_cheat_key(scan: c_int);
    pub fn host_keys_c_globals() -> *const HostKeysGlobals;
}

/// A C string literal.
macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}
pub(crate) use cs;

/// `modern_log(fmt, ...)`: formatted by glue::cfmt's _snprintf into 1024 bytes (modern_log's own room is 1024 less its
/// time stamp, so a line that long is cut there in both hosts), then logged with "%s".
macro_rules! klog {
    ($fmt:literal $(, $a:expr)* $(,)?) => {{
        let mut b = [0 as core::ffi::c_char; 1024];
        $crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 1023, $crate::host_keys::sys::cs!($fmt) $(, $a)*);
        b[1023] = 0;
        $crate::host_keys::sys::host_keys_c_log(b.as_ptr());
    }};
}
pub(crate) use klog;

/// `exp_log(fmt, ...)`: exp_log formats into 1023 bytes; the same here, then "%s".
macro_rules! xlog {
    ($fmt:literal $(, $a:expr)* $(,)?) => {{
        let mut b = [0 as core::ffi::c_char; 1024];
        $crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 1023, $crate::host_keys::sys::cs!($fmt) $(, $a)*);
        b[1023] = 0;
        $crate::host_keys::sys::host_keys_c_exp_log(b.as_ptr());
    }};
}
pub(crate) use xlog;

/// `modern_host_trace(fmt, ...)` (the caller checks host_keys_c_trace_on first, as the C++ does).
macro_rules! ktrace {
    ($fmt:literal $(, $a:expr)* $(,)?) => {{
        let mut b = [0 as core::ffi::c_char; 512];
        $crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 511, $crate::host_keys::sys::cs!($fmt) $(, $a)*);
        b[511] = 0;
        $crate::host_keys::sys::host_keys_c_trace(b.as_ptr());
    }};
}
pub(crate) use ktrace;
