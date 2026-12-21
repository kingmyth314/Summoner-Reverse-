//! The data of game/unnamed_shadows_0x4a37d0.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct blob_shadow(pub [u8; 536]);   // C++ bitfield: kept as bytes
const _: () = assert!(core::mem::size_of::<blob_shadow>() == 536);

// BY HAND: start-up
#[export_name = "shadow_exp_245cdc8"]
pub static mut shadow_exp_245cdc8: f32 = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "shadow_exp_245cdcc"]
pub static mut shadow_exp_245cdcc: f32 = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_obstacle_height_offset"]
pub static mut ccmd_obstacle_height_offset: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "blob_shadows"]
pub static mut blob_shadows: Al16<[blob_shadow; 16]> = Al16(unsafe { core::mem::zeroed() });

