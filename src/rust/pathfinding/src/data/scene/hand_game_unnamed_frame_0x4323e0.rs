//! The data of game/unnamed_frame_0x4323e0.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

// BY HAND: start-up
#[export_name = "ccmd_show_framerate"]
pub static mut ccmd_show_framerate: console_command = unsafe { core::mem::zeroed() };

// start-up: RealtimeTimer::RealtimeTimer (value -1): a constant start value (data_c)
#[export_name = "game_status_message_timer"]
pub static mut game_status_message_timer: RealtimeTimer = RealtimeTimer { value: -1 };

// BY HAND: start-up
#[export_name = "ccmd_show_hud_info"]
pub static mut ccmd_show_hud_info: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_targa"]
pub static mut ccmd_targa: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_net_stats"]
pub static mut ccmd_net_stats: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_gr_info"]
pub static mut ccmd_gr_info: console_command = unsafe { core::mem::zeroed() };

