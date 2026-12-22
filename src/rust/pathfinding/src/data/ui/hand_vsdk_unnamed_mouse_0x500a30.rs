//! The data of vsdk/unnamed_mouse_0x500a30.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mouse_button {
    pub down: u8,
    pub double_clicked: u8,
    pub presses: i32,
    pub releases: i32,
    pub timer: RealtimeTimer,
}
const _: () = assert!(core::mem::size_of::<mouse_button>() == 16);

// By hand (data_a, 2026-12-21; start-up): constant start value: the implicit constructor: each button's RealtimeTimer (-1).
#[export_name = "mouse_buttons"]
pub static mut mouse_buttons: Al16<[mouse_button; 3]> = Al16([mouse_button { down: 0, double_clicked: 0, presses: 0, releases: 0, timer: RealtimeTimer { value: -1 } }; 3]);

// By hand (data_a, 2026-12-21; start-up): constant start value: the implicit constructor: each button's RealtimeTimer (-1).
#[export_name = "mouse_buttons_live"]
pub static mut mouse_buttons_live: Al16<[mouse_button; 3]> = Al16([mouse_button { down: 0, double_clicked: 0, presses: 0, releases: 0, timer: RealtimeTimer { value: -1 } }; 3]);

