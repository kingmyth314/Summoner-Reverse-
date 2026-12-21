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

// BY HAND: start-up
#[export_name = "hud_portrait_slots"]
pub static mut hud_portrait_slots: Al16<[hud_portrait_slot; 5]> = Al16(unsafe { core::mem::zeroed() });

// BY HAND: start-up
#[export_name = "hud_hot_button_timer"]
pub static mut hud_hot_button_timer: GameTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "hud_death_timer"]
pub static mut hud_death_timer: GameTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "hud_camera_forced_timer"]
pub static mut hud_camera_forced_timer: GameTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "hud_camera_mode_timer"]
pub static mut hud_camera_mode_timer: GameTimer = unsafe { core::mem::zeroed() };

