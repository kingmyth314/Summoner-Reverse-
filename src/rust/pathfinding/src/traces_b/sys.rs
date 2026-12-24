//! traces_b's calls out: the C runtime (the writers' FILE calls, the same as the C++'s), Win32, the glue's `tb_*` shims
//! (src/decomp/modern/rust_traces_b.cpp: the host's settings and log, the game functions with C++ names) and the layout
//! table the glue fills with the compiler's offsetof / sizeof (the harness's device of round 6).
#![allow(dead_code)]

use core::ffi::{c_char, c_int, c_void};

pub const MAX_PATH: usize = 260;

#[repr(C)]
pub struct File {
    _opaque: [u8; 0],
}

pub use crate::glue::cfmt::{atof, atoi};

extern "C" {
    pub fn fopen(name: *const c_char, mode: *const c_char) -> *mut File;
    pub fn fclose(f: *mut File) -> c_int;
    pub fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut File) -> usize;
    pub fn fflush(f: *mut File) -> c_int;
    pub fn setvbuf(f: *mut File, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
    pub fn malloc(n: usize) -> *mut c_void;
    pub fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    pub fn free(p: *mut c_void);
    pub fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    pub fn strlen(s: *const c_char) -> usize;
    pub fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
}

#[repr(C)]
pub struct MemoryBasicInformation {
    pub base_address: *mut c_void,
    pub allocation_base: *mut c_void,
    pub allocation_protect: u32,
    pub partition_id: u16,
    pub region_size: usize,
    pub state: u32,
    pub protect: u32,
    pub kind: u32,
}
const _: () = assert!(core::mem::size_of::<MemoryBasicInformation>() == 48);
pub const MEM_COMMIT: u32 = 0x1000;
pub const MEM_IMAGE: u32 = 0x100_0000;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetCurrentThreadId() -> u32;
    pub fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
    pub fn GetModuleHandleA(name: *const c_char) -> *mut c_void;
    pub fn VirtualQuery(p: *const c_void, mi: *mut MemoryBasicInformation, n: usize) -> usize;
    pub fn QueryPerformanceCounter(c: *mut i64) -> i32;
    pub fn QueryPerformanceFrequency(f: *mut i64) -> i32;
    pub fn Sleep(ms: u32);
}
#[link(name = "winmm")]
extern "system" {
    pub fn timeGetTime() -> u32;
}

// The glue (modern/rust_traces_b.cpp).
extern "C" {
    pub fn tb_host() -> c_int;
    #[cfg_attr(feature = "retired_traces_b", link_name = "rs_host_display_ini_int")] pub fn tb_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_traces_b", link_name = "rs_host_display_ini_str")] pub fn tb_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    #[cfg_attr(feature = "retired_traces_b", link_name = "rs_host_display_dir")] pub fn tb_dir() -> *const c_char;
    /// modern_log("%s", s).
    pub fn tb_log(s: *const c_char);
    /// exp_log("%s", s).
    pub fn tb_exp_log(s: *const c_char);
    #[cfg_attr(feature = "retired_traces_b", link_name = "_Z11exp_ini_intPKcS0_i")] pub fn tb_exp_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_traces_b", link_name = "_Z14exp_ini_stringPKcS0_S0_Pci")] pub fn tb_exp_ini_string(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, n: c_int) -> c_int;
    /// [Debug] RustTraces: 0 the C++ writers, 1 the Rust ones, 2 both.
    pub fn tb_rust_traces() -> c_int;
    #[cfg_attr(feature = "retired_traces_b", link_name = "rs_ds_layer_ds_get_channel")] pub fn tb_ds_get_channel(sig: c_int) -> c_int;
    #[cfg_attr(feature = "retired_traces_b", link_name = "rs_input_os_os_seed_random")] pub fn tb_os_seed_random(seed: c_int);
    #[cfg_attr(feature = "retired_traces_b", link_name = "rs_input_os_key_flush")] pub fn tb_key_flush();
    /// exp_repro_tick_hook / exp_repro_epoch_hook, when set.
    pub fn tb_call_tick_hook(frame: c_int);
    pub fn tb_call_epoch_hook();
    pub static tb_layout: [i64; super::layout::COUNT];
    pub static tb_layout_count: c_int;
}

/// A C string literal.
macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}
