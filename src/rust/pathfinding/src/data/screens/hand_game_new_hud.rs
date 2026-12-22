//! The data of game/new_hud.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hud_portrait_slot {
    pub character: *mut core::ffi::c_void,
    pub state: i32,
    pub timer: GameTimer,
    pub species: i32,
}
const _: () = assert!(core::mem::size_of::<hud_portrait_slot>() == 24);

// By hand (data_a, 2026-12-21; start-up): constant start value: each slot's GameTimer (-1).
#[export_name = "hud_portrait_slots"]
pub static mut hud_portrait_slots: Al16<[hud_portrait_slot; 5]> = Al16([hud_portrait_slot { character: core::ptr::null_mut(), state: 0, timer: GameTimer { value: -1 }, species: 0 }; 5]);

// By hand (data_a, 2026-12-21; start-up): constant start value: GameTimer::GameTimer (-1).
#[export_name = "hud_hot_button_timer"]
pub static mut hud_hot_button_timer: GameTimer = GameTimer { value: -1 };

// By hand (data_a, 2026-12-21; start-up): constant start value: GameTimer::GameTimer (-1).
#[export_name = "hud_death_timer"]
pub static mut hud_death_timer: GameTimer = GameTimer { value: -1 };

// By hand (data_a, 2026-12-21; start-up): constant start value: GameTimer::GameTimer (-1).
#[export_name = "hud_camera_forced_timer"]
pub static mut hud_camera_forced_timer: GameTimer = GameTimer { value: -1 };

// By hand (data_a, 2026-12-21; start-up): constant start value: GameTimer::GameTimer (-1).
#[export_name = "hud_camera_mode_timer"]
pub static mut hud_camera_mode_timer: GameTimer = GameTimer { value: -1 };

