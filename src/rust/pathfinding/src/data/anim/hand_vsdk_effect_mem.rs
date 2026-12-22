//! The data of vsdk/effect_mem.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mempool {
    pub destination: *mut core::ffi::c_void,
    pub size: u32,
    pub offset: u32,
    pub name: [u8; 16],
}
const _: () = assert!(core::mem::size_of::<Mempool>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPool {
    pub pool: *mut core::ffi::c_void,
    pub allocated: u8,
    pub max_length: i32,
    pub length: i32,
    pub count: i32,
}
const _: () = assert!(core::mem::size_of::<StringPool>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// start-up: Mempool(effects_mem_buffer, sizeof(effects_mem_buffer), "Effects") = Copy (strcpy of the name, destination, size, offset 0): a constant start value (data_c)
#[export_name = "effects_mempool"]
pub static mut effects_mempool: Mempool = Mempool { destination: (&raw mut effects_mem_buffer) as *mut core::ffi::c_void, size: 0x4c4c0 + 0x4c4d80, offset: 0, name: *b"Effects\0\0\0\0\0\0\0\0\0" };

// start-up: StringPool::StringPool() stores only zeros: the zero start value is it (data_c)
#[export_name = "effects_string_pool"]
pub static mut effects_string_pool: StringPool = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_show_effect_mem"]
pub static mut ccmd_show_effect_mem: console_command = unsafe { core::mem::zeroed() };

extern "C" {
    static mut effects_mem_buffer: [u8; 0x4c4c0 + 0x4c4d80];
}
