//! The data of game/unnamed_ai_move_0x4b1410.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_ai_move (startup/ai_move.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_Turn_anims"]
pub static mut ccmd_Turn_anims: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_ai_move (startup/ai_move.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_turn_scaler"]
pub static mut ccmd_turn_scaler: console_command = unsafe { core::mem::zeroed() };

