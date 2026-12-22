//! The data of game/unnamed_containers_0x489730.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}
const _: () = assert!(core::mem::size_of::<matrix>() == 36);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct obj {
    pub _vptr_obj: *mut core::ffi::c_void,
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub type_: i32,
    pub pos: vector3,
    pub last_pos: vector3,
    pub centre_offset: vector3,
    pub start_navpoint: *mut core::ffi::c_void,
    pub orient: matrix,
    pub last_orient: matrix,
    pub handle: i32,
    pub obj_flags: u32,
    pub bound_radius: f32,
    pub net_handle: i32,
    pub _unk90: i32,
    pub _unk94: i32,
}
const _: () = assert!(core::mem::size_of::<obj>() == 168);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container {
    pub base_obj: obj,
    pub items: [*mut core::ffi::c_void; 16],
    pub num_items: i32,
    pub user: i32,
    pub mesh_item_type: i32,
    pub lock: f32,
}
const _: () = assert!(core::mem::size_of::<container>() == 312);

// BY HAND: start-up; vtable; done (data_b, 2026-12-21): zero here; rs_startup_containers (startup/containers.rs) runs its constructor from the unit's slot
#[export_name = "containers"]
pub static mut containers: Al16<[container; 40]> = Al16(unsafe { core::mem::zeroed() });

