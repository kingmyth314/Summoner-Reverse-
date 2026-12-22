//! The data of game/level_scripts_common.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// level_music_stop_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_level_music_stop_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "level_music_stop_timer"]
pub static mut level_music_stop_timer: GameTimer = start_level_music_stop_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts_common (startup/level_scripts_common.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_dont_load_fx"]
pub static mut ccmd_dont_load_fx: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts_common (startup/level_scripts_common.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_do_frame_callback"]
pub static mut ccmd_do_frame_callback: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts_common (startup/level_scripts_common.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_eax_save_props"]
pub static mut ccmd_eax_save_props: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts_common (startup/level_scripts_common.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_No_cutscenes"]
pub static mut ccmd_No_cutscenes: console_command = unsafe { core::mem::zeroed() };

