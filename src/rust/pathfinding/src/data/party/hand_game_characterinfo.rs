//! The data of game/characterinfo.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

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

// BY HAND: start-up
#[export_name = "ccmd_All_summons"]
pub static mut ccmd_All_summons: console_command = unsafe { core::mem::zeroed() };

// start-up: StringPool::StringPool(pool, max, false) = Init (pool, max_length, allocated false, length 0; count stays 0): a constant start value (data_c)
#[export_name = "charinfo_string_pool"]
pub static mut charinfo_string_pool: StringPool = StringPool { pool: (&raw mut charinfo_string_pool_buffer) as *mut core::ffi::c_void, allocated: 0, max_length: 0x29800, length: 0, count: 0 };

// start-up: StringPool::StringPool(pool, max, false) = Init (pool, max_length, allocated false, length 0; count stays 0): a constant start value (data_c)
#[export_name = "charinfo_script_anim_pool"]
pub static mut charinfo_script_anim_pool: StringPool = StringPool { pool: (&raw mut charinfo_script_anim_pool_buffer) as *mut core::ffi::c_void, allocated: 0, max_length: 0x2800, length: 0, count: 0 };

// BY HAND: start-up
#[export_name = "ccmd_Quick_combo"]
pub static mut ccmd_Quick_combo: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_charinfo"]
pub static mut ccmd_charinfo: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_levelchars"]
pub static mut ccmd_levelchars: console_command = unsafe { core::mem::zeroed() };

extern "C" {
    static mut charinfo_string_pool_buffer: [u8; 0x29800];
    static mut charinfo_script_anim_pool_buffer: [u8; 0x2800];
}
