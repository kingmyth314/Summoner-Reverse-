//! The data of game/unnamed_cutscene_0x434900.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct camera_sequence {
    pub _vptr_camera_sequence: *mut core::ffi::c_void,
    pub state: i32,
}
const _: () = assert!(core::mem::size_of::<camera_sequence>() == 16);

#[repr(C, align(1))]
#[derive(Clone, Copy)]
pub struct anim_track(pub [u8; 44]);   // C++ packed: kept as bytes
const _: () = assert!(core::mem::size_of::<anim_track>() == 44);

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
pub struct cutscene_camera_sequence {
    pub base_camera_sequence: camera_sequence,
    pub fov: f32,
    pub start: f32,
    pub end: f32,
    pub track: anim_track,
    pub pos: vector3,
    pub orient: matrix,
}
const _: () = assert!(core::mem::size_of::<cutscene_camera_sequence>() == 120);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cutscene {
    pub data: *mut core::ffi::c_void,
    pub path_id: i32,
    pub time_offset: f32,
    pub end_time: f32,
    pub start_time: u32,
    pub num_sequences: i16,
    pub sequences: [cutscene_camera_sequence; 50],
    pub cur_sequence: i16,
    pub cur_fade_event: i16,
    pub sequence_started: u8,
    pub effect_handles: [i32; 2],
    pub fx_handles: [i32; 10],
    pub soundtrack_sound: i32,
    pub minitrack_sounds: [i32; 4],
    pub vis_index: i32,
}
const _: () = assert!(core::mem::size_of::<cutscene>() == 6112);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cutscene_entry {
    pub name: *mut core::ffi::c_void,
    pub flags: u16,
    pub level: *mut core::ffi::c_void,
    pub script: *mut core::ffi::c_void,
    pub num_cameras: i16,
    pub cameras: [*mut core::ffi::c_void; 4],
    pub num_effects: i16,
    pub effects: [*mut core::ffi::c_void; 2],
    pub num_shot_effects: i16,
    pub shot_effects: [*mut core::ffi::c_void; 10],
    pub soundtrack: *mut core::ffi::c_void,
    pub num_minitracks: i16,
    pub minitracks: [*mut core::ffi::c_void; 4],
    pub num_fogs: i16,
    pub fogs: [*mut core::ffi::c_void; 16],
    pub num_vissets: i16,
    pub vissets: [*mut core::ffi::c_void; 16],
    pub num_fades: i16,
    pub fades: [*mut core::ffi::c_void; 16],
}
const _: () = assert!(core::mem::size_of::<cutscene_entry>() == 640);

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct NoRlsAllocPool(pub [u8; 48]);   // C++ bitfield: kept as bytes
const _: () = assert!(core::mem::size_of::<NoRlsAllocPool>() == 48);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// start-up; vtable: built by cutscene's C++ constructor (its 50 cutscene_camera_sequences have a virtual table) from rs_startup_cutscene (data_c)
#[export_name = "the_cutscene"]
pub static mut the_cutscene: cutscene = unsafe { core::mem::zeroed() };

// start-up: cutscene_entry::cutscene_entry (0x4349b0) stores only NULLs and zeros (flags and script left alone): the zero start value is it (data_c)
#[export_name = "cutscene_entries"]
pub static mut cutscene_entries: Al16<[cutscene_entry; 85]> = Al16(unsafe { core::mem::zeroed() });

// start-up: NoRlsAllocPool::NoRlsAllocPool stores only zeros: the zero start value is it (data_c)
#[export_name = "cutscene_alloc_pool"]
pub static mut cutscene_alloc_pool: NoRlsAllocPool = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_play_cutscene"]
pub static mut ccmd_play_cutscene: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_play_and_load_cutscene"]
pub static mut ccmd_play_and_load_cutscene: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_stop_cutscene"]
pub static mut ccmd_stop_cutscene: console_command = unsafe { core::mem::zeroed() };

