//! The data of game/unnamed_cutscene_camera_0x493e50.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct anim_key {
    pub time: i32,
}
const _: () = assert!(core::mem::size_of::<anim_key>() == 4);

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
pub struct anim_pos_key {
    pub base_anim_key: anim_key,
    pub pos: vector3,
    pub in_: vector3,
    pub out: vector3,
}
const _: () = assert!(core::mem::size_of::<anim_pos_key>() == 40);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cquat {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub w: i16,
}
const _: () = assert!(core::mem::size_of::<cquat>() == 8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct anim_rot_key {
    pub base_anim_key: anim_key,
    pub q: cquat,
    pub tangent: [u8; 3],
    pub ease_in: u8,
    pub ease_out: u8,
}
const _: () = assert!(core::mem::size_of::<anim_rot_key>() == 20);

// start-up: anim_pos_key(0, identity_matrix43): time 0, pos = the identity's position (0, 0, 0): the zero start value is it (data_c)
#[export_name = "cutscene_cam_keys40"]
pub static mut cutscene_cam_keys40: Al16<[anim_pos_key; 250]> = Al16(unsafe { core::mem::zeroed() });

// start-up: the implicit anim_rot_key constructor: anim_key(0) and the empty cquat(): the zero start value is it (data_c)
#[export_name = "cutscene_cam_keys20"]
pub static mut cutscene_cam_keys20: Al16<[anim_rot_key; 250]> = Al16(unsafe { core::mem::zeroed() });

