//! The data of game/unnamed_effectstream_0x440400.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct File {
    pub path_id: i32,
    pub found: u8,
    pub full_path: [u8; 259],
    pub packentry: *mut core::ffi::c_void,
    pub _unk10c: u8,
    pub slot: i32,
}
const _: () = assert!(core::mem::size_of::<File>() == 280);

// start-up: File::File (full_path[0] 0, packentry NULL, slot -1, found false), a constant start value (data_c)
#[export_name = "effect_stream_file"]
pub static mut effect_stream_file: File = File { path_id: 0, found: 0, full_path: [0; 259], packentry: core::ptr::null_mut(), _unk10c: 0, slot: -1 };

