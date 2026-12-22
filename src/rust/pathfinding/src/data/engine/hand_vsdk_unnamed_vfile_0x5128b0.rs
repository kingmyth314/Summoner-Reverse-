//! The data of vsdk/unnamed_vfile_0x5128b0.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct lfsr_cipher {
    pub regs: [u32; 3],
}
const _: () = assert!(core::mem::size_of::<lfsr_cipher>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct file_slot {
    pub mode: u32,
    pub flags: u32,
    pub version: i32,
    pub error: i32,
    pub pos: i32,
    pub num_ops: i32,
    pub num_bytes: i32,
    pub size: i32,
    pub buf_start: i32,
    pub buf_pos: i32,
    pub buf_len: i32,
    pub buffer: [u8; 32768],
    pub fp: *mut core::ffi::c_void,
    pub owner: *mut core::ffi::c_void,
    pub cipher: lfsr_cipher,
}
const _: () = assert!(core::mem::size_of::<file_slot>() == 32848);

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

// start-up: the implicit file_slot constructor (lfsr_cipher(): three zeros): the zero start value is it (data_c)
#[export_name = "file_slots"]
pub static mut file_slots: Al16<[file_slot; 4]> = Al16(unsafe { core::mem::zeroed() });

// start-up: StringPool::StringPool(pool, max, false) = Init (pool, max_length, allocated false, length 0; count stays 0): a constant start value (data_c)
#[export_name = "file_string_pool"]
pub static mut file_string_pool: StringPool = StringPool { pool: (&raw mut file_string_pool_buffer) as *mut core::ffi::c_void, allocated: 0, max_length: 0x2000, length: 0, count: 0 };

extern "C" {
    // the unit's file static, exported by the AUTO half of this group (vsdk/unnamed_vfile_0x5128b0.cpp): engine_hand needs engine_auto
    #[link_name = "vsdk_unnamed_vfile_0x5128b0$_ZL23file_string_pool_buffer"]
    static mut file_string_pool_buffer: [u8; 0x2000];
}
