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

// start-up: (float)exp(shadow_float_59cd98), computed by rs_startup_shadows (data_c)
#[export_name = "shadow_exp_245cdc8"]
pub static mut shadow_exp_245cdc8: f32 = unsafe { core::mem::zeroed() };

// start-up: a copy of shadow_exp_245cdc8, by rs_startup_shadows (data_c)
#[export_name = "shadow_exp_245cdcc"]
pub static mut shadow_exp_245cdcc: f32 = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_obstacle_height_offset"]
pub static mut ccmd_obstacle_height_offset: console_command = unsafe { core::mem::zeroed() };

// start-up: the implicit blob_shadow constructor: its shadow_record (+0x74) sets its shadow bit, byte +0x78 = 0x20; the rest 0: a constant start value (data_c)
#[export_name = "blob_shadows"]
pub static mut blob_shadows: Al16<[blob_shadow; 16]> = Al16([blob_shadow_start(); 16]);

/// The implicit blob_shadow constructor on zeroed storage: projector_record's constructor leaves zeros, shadow_record's sets the
/// shadow bit (the byte at +0x78 of the blob_shadow, 0x20).
const fn blob_shadow_start() -> blob_shadow {
    let mut b = [0u8; 536];
    b[0x78] = 0x20;
    blob_shadow(b)
}
