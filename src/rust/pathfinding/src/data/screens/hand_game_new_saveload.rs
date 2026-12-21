//! The data of game/new_saveload.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

// BY HAND: start-up
#[export_name = "saveload_cursor_timer"]
pub static mut saveload_cursor_timer: RealtimeTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "saveload_button_timer"]
pub static mut saveload_button_timer: RealtimeTimer = unsafe { core::mem::zeroed() };

