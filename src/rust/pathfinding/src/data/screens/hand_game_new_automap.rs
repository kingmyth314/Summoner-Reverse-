//! The data of game/new_automap.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
const _: () = assert!(core::mem::size_of::<Color>() == 4);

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
#[export_name = "automap_label_type_colors"]
pub static mut automap_label_type_colors: [Color; 2] = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_map_grid"]
pub static mut ccmd_map_grid: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "automap_label_blink_timer"]
pub static mut automap_label_blink_timer: RealtimeTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_show_coordinates"]
pub static mut ccmd_show_coordinates: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_reset_map_labels"]
pub static mut ccmd_reset_map_labels: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_map_mask"]
pub static mut ccmd_map_mask: console_command = unsafe { core::mem::zeroed() };

