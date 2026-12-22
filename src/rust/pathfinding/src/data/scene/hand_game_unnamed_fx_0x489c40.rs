//! The data of game/unnamed_fx_0x489c40.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_7c5d(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_7c5d>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct effect_object {
    pub base_obj: obj,
    pub fx_next: *mut core::ffi::c_void,
    pub fx_prev: *mut core::ffi::c_void,
    pub instance: *mut core::ffi::c_void,
    pub kind: i32,
    pub spell: i32,
    pub source: i32,
    pub caster: i32,
    pub owner: i32,
    pub trail_bitmap: i32,
    pub f10: anon_7c5d,
    pub target: i32,
    pub hit_handles: [i32; 6],
    pub timer: GameTimer,
    pub sound: i32,
    pub radius: f32,
    pub start: vector3,
    pub aim: vector3,
    pub avoid_area: i32,
    pub timer2: GameTimer,
    pub spell_effect: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<effect_object>() == 304);

// start-up; vtable: built by effect_object's C++ constructor from rs_startup_fx (data_c)
#[export_name = "fx_active_list"]
pub static mut fx_active_list: effect_object = unsafe { core::mem::zeroed() };

// start-up; vtable: built by effect_object's C++ constructor, element by element, from rs_startup_fx (data_c)
#[export_name = "fx_pool"]
pub static mut fx_pool: Al16<[effect_object; 48]> = Al16(unsafe { core::mem::zeroed() });

