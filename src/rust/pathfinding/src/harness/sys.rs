//! The harness's calls out: Win32 (declared by hand: the crate's windows-sys features do not cover them; the features
//! that would are listed in src/rust/notes/harness.md), the C runtime (the same functions the C++ calls), and the
//! glue's `harness_*` shims (src/decomp/modern/rust_harness.cpp: C++ names, member functions, header inlines).
#![allow(dead_code)]

use core::ffi::{c_char, c_int, c_void};

pub type Handle = *mut c_void;
pub const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
pub const GENERIC_READ: u32 = 0x8000_0000;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const CREATE_ALWAYS: u32 = 2;
pub const OPEN_EXISTING: u32 = 3;
pub const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
pub const MOVEFILE_REPLACE_EXISTING: u32 = 1;
pub const WM_APP: u32 = 0x8000;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const MAX_PATH: usize = 260;

#[link(name = "kernel32")]
extern "system" {
    pub fn CreateFileA(name: *const c_char, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32,
                       template: Handle) -> Handle;
    pub fn ReadFile(f: Handle, buf: *mut c_void, n: u32, read: *mut u32, ov: *mut c_void) -> i32;
    pub fn WriteFile(f: Handle, buf: *const c_void, n: u32, written: *mut u32, ov: *mut c_void) -> i32;
    pub fn CloseHandle(h: Handle) -> i32;
    pub fn MoveFileExA(from: *const c_char, to: *const c_char, flags: u32) -> i32;
    pub fn DeleteFileA(name: *const c_char) -> i32;
    pub fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
    pub fn Sleep(ms: u32);
    pub fn GetCurrentThreadId() -> u32;
    pub fn CreateThread(sa: *mut c_void, stack: usize, start: unsafe extern "system" fn(*mut c_void) -> u32,
                        arg: *mut c_void, flags: u32, tid: *mut u32) -> Handle;
    pub fn QueryPerformanceCounter(c: *mut i64) -> i32;
    pub fn QueryPerformanceFrequency(f: *mut i64) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub fn PostMessageA(wnd: Handle, msg: u32, w: usize, l: isize) -> i32;
    pub fn SendMessageA(wnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    pub fn MapVirtualKeyA(code: u32, kind: u32) -> u32;
}

/// The C runtime's FILE (opaque).
#[repr(C)]
pub struct File {
    _opaque: [u8; 0],
}

extern "C" {
    pub fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    pub fn strlen(s: *const c_char) -> usize;
    pub fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    pub fn malloc(n: usize) -> *mut c_void;
    pub fn calloc(n: usize, s: usize) -> *mut c_void;
    pub fn free(p: *mut c_void);
    pub fn sqrtf(x: f32) -> f32;
    pub fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int);
    pub fn fopen(name: *const c_char, mode: *const c_char) -> *mut File;
    pub fn fclose(f: *mut File) -> c_int;
    pub fn fputs(s: *const c_char, f: *mut File) -> c_int;
    pub fn fputc(c: c_int, f: *mut File) -> c_int;
    pub fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut File) -> usize;
    pub fn fflush(f: *mut File) -> c_int;
    pub fn setvbuf(f: *mut File, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
}

// Reading and formatting numbers: Rust since round 15 (cfmt.rs). `snprintf_ms!` is the `_vsnprintf` of agent.cpp's out and
// repro.cpp's dline and dump_floats; `snprintf!` the `vsnprintf` family of repro.cpp's `fprintf`.
pub use crate::glue::cfmt::{atof, atoi, strtol, strtoul};
pub(crate) use crate::glue::cfmt::{snprintf, snprintf_ms};

// The glue's shims (modern/rust_harness.cpp).
extern "C" {
    pub fn harness_log(s: *const c_char);
    pub fn harness_host() -> c_int;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_host_display_ini_int")] pub fn harness_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_host_display_ini_str")] pub fn harness_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_host_display_dir")] pub fn harness_dir() -> *const c_char;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_host_display_sum_va")] pub fn harness_sum_va(addr: u32) -> *mut c_void;
    pub fn harness_key_parse(s: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_host_keys_mark_raw")] pub fn harness_key_mark_raw(code: c_int, down: c_int);
    pub fn harness_mouse_mark_button(b: c_int, down: c_int);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_host_display_set_agent_cursor")] pub fn harness_set_cursor(x: c_int, y: c_int);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_host_display_get_agent_cursor")] pub fn harness_get_cursor(x: *mut c_int, y: *mut c_int);
    pub fn harness_request_capture(path: *const c_char, full: c_int);
    pub fn harness_capture_pending() -> c_int;
    pub fn harness_agent_speed(on: c_int);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_input_os_os_get_main_wnd")] pub fn harness_main_wnd() -> Handle;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_input_os_os_add_msg_handler")] pub fn harness_add_msg_handler(h: extern "C" fn(u32, usize, isize));
    pub fn harness_is_living(o: *mut u8) -> c_int;
    pub fn harness_door_is_open(d: *mut u8, f: f32) -> c_int;
    pub fn harness_door_set_open(l: *mut u8) -> c_int;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_goals_doors_door_set_closed")] pub fn harness_door_set_closed(l: *mut u8);
    pub fn harness_teleport(p: *const f32, layer: c_int);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_ls_common_navpoint_find")] pub fn harness_navpoint_find(name: *const c_char) -> *mut u8;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_visibility_states_game_change_level")] pub fn harness_change_level(name: *const c_char, script: *const c_char);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_game_misc_gameseq_set_state")] pub fn harness_set_state(s: c_int);
    pub fn harness_read_info(file: *const c_char, lname: *mut c_char, sname: *mut c_char, desc: *mut c_char) -> c_int;
    pub fn harness_set_pending_load(file: *const c_char);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_ls_core_level_script_find")] pub fn harness_level_script_find(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_ls_core_level_script_find_index")] pub fn harness_level_script_find_index(level: c_int, name: *const c_char) -> c_int;
    pub fn harness_set_flag(level: c_int, name: *const c_char, v: c_int);
    pub fn harness_get_flag(level: c_int, name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_harness", link_name = "_Z15exp_repro_epochv")] pub fn harness_epoch();
    #[cfg_attr(feature = "retired_harness", link_name = "rs_ls_common_script_object_find_character")] pub fn harness_find_character(name: *const c_char) -> *mut u8;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_ls_common_script_object_find")] pub fn harness_script_object_find(name: *const c_char) -> c_int;
    pub fn harness_npc_is_dead(name: *const c_char) -> c_int;
    pub fn harness_is_shopkeeper(c: *mut u8) -> c_int;
    pub fn harness_shop_open(c: *mut u8);
    pub fn harness_summon(c: *mut u8, pos: *const f32, layer: c_int, spell: c_int);
    pub fn harness_knock(c: *mut u8, ms: c_int) -> c_int;
    pub fn harness_add_hp(c: *mut u8, v: f32);
    pub fn harness_join(name: *const c_char, level: c_int) -> *mut u8;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_gameplay_xp_for_level")] pub fn harness_xp_for_level(level: c_int) -> c_int;
    pub fn harness_add_xp(c: *mut u8, xp: c_int);
    #[cfg_attr(feature = "retired_harness", link_name = "rs_player_talk_to")] pub fn harness_talk_to(c: *mut u8);
    pub fn harness_open_container(c: *mut u8);
    pub fn harness_use_item(ch: *mut u8, e: *mut u8, handle: c_int, point: *const f32, layer: c_int) -> c_int;
    #[cfg_attr(feature = "retired_harness", link_name = "rs_item_type_find")] pub fn harness_item_type_find(name: *const c_char) -> c_int;
    pub fn harness_get_rand(state: *mut u32, calls: *mut u32);
    pub fn harness_script_cutscene_done() -> *mut c_void;
    pub fn harness_bits(which: c_int, record: *const u8) -> c_int;
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_host_keys_set_synthetic")] pub fn ExpControllerSetSynthetic(lx: c_int, ly: c_int, rx: c_int, ry: c_int, buttons: u32, ms: u32);
    #[cfg_attr(feature = "retired_host_keys", link_name = "rs_host_keys_synthetic_done")] pub fn ExpControllerSyntheticDone() -> c_int;
}

/// A C string literal.
macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}
pub(crate) use cs;

/// lstrcpynA: at most n - 1 bytes, always terminated (n > 0).
pub unsafe fn lstrcpyn(dst: *mut c_char, src: *const c_char, n: usize) {
    if n == 0 {
        return;
    }
    let mut i = 0;
    while i + 1 < n && *src.add(i) != 0 {
        *dst.add(i) = *src.add(i);
        i += 1;
    }
    *dst.add(i) = 0;
}

/// strlen bounded by the buffer (the C++'s memchr device).
pub unsafe fn cstrlen(s: *const c_char) -> usize {
    strlen(s)
}

/// Case-insensitive equality through the CRT (as the C++'s `!_stricmp`).
#[inline]
pub unsafe fn ieq(a: *const c_char, b: *const c_char) -> bool {
    _stricmp(a, b) == 0
}

/// One log line (the C++'s `modern_log` with the line formatted here, logged with "%s": the same bytes).
pub unsafe fn log_bytes(b: &[u8]) {
    let mut line = [0u8; 1100];
    let n = if b.len() < line.len() - 1 { b.len() } else { line.len() - 1 };
    line[..n].copy_from_slice(&b[..n]);
    line[n] = 0;
    harness_log(line.as_ptr() as *const c_char);
}

/// `modern_log(fmt, ...)`: formatted with `_vsnprintf` into 1024 bytes, then logged.
macro_rules! hlog {
    ($fmt:literal $(, $a:expr)* $(,)?) => {{
        let mut b = [0 as core::ffi::c_char; 1024];
        $crate::harness::sys::snprintf_ms!(b.as_mut_ptr(), 1023, $crate::harness::sys::cs!($fmt) $(, $a)*);
        b[1023] = 0;
        $crate::harness::sys::harness_log(b.as_ptr());
    }};
}
pub(crate) use hlog;

