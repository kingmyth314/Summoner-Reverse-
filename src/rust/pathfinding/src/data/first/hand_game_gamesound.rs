//! The data of game/gamesound.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

extern "C" {
    #[link_name = "feedback_string_buffer"] static mut x_feedback_string_buffer: [u8; 5120];
}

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

// By hand (data_a, 2026-12-21; start-up): constant start value: StringPool(feedback_string_buffer, 0x1400, false): Init stores the buffer, the size and allocated; count stays 0.
#[export_name = "feedback_string_pool"]
pub static mut feedback_string_pool: StringPool = StringPool { pool: &raw mut x_feedback_string_buffer as *mut core::ffi::c_void, allocated: 0, max_length: 0x1400, length: 0, count: 0 };

