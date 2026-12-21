//! The data of game/levelrender.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
const _: () = assert!(core::mem::size_of::<vector3>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
const _: () = assert!(core::mem::size_of::<quaternion>() == 16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct attached_light {
    pub type_: u8,
    pub _pad01: [u8; 3],
    pub orient: quaternion,
    pub pos: vector3,
    pub world_pos: vector3,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub intensity: f32,
    pub angle_a: f32,
    pub angle_b: f32,
    pub _unk44: f32,
    pub has_range: u8,
    pub _pad49: [u8; 3],
    pub range_near: f32,
    pub range_far: f32,
    pub _unk54: u8,
    pub _unk55: [u8; 67],
}
const _: () = assert!(core::mem::size_of::<attached_light>() == 152);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// BY HAND: start-up
#[export_name = "levelrender_lights"]
pub static mut levelrender_lights: Al16<[attached_light; 16]> = Al16(unsafe { core::mem::zeroed() });

// BY HAND: start-up
#[export_name = "ccmd_time_mult"]
pub static mut ccmd_time_mult: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_space_mult"]
pub static mut ccmd_space_mult: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_small_mesh_threshold"]
pub static mut ccmd_small_mesh_threshold: console_command = unsafe { core::mem::zeroed() };

