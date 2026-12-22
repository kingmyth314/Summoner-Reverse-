//! The data of vsdk/unnamed_sound_emitter_0x546150.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sound_emitter {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub sound: i32,
    pub sig: i32,
    pub volume: f32,
    pub pan: f32,
    pub volume_scale: f32,
    pub frequency_set: i32,
    pub frequency: i32,
    pub pos: vector3,
    pub last_pos: vector3,
    pub vel: vector3,
    pub update_ms: i32,
    pub update_timer: RealtimeTimer,
    pub flags: i32,
    pub repeat_delay: i32,
    pub repeat_timer: GameTimer,
    pub seg_a: vector3,
    pub seg_b: vector3,
}
const _: () = assert!(core::mem::size_of::<sound_emitter>() == 128);

// start-up: the implicit sound_emitter constructor: update_timer and repeat_timer -1: a constant start value (data_c)
#[export_name = "sound_emitters"]
pub static mut sound_emitters: Al16<[sound_emitter; 128]> = Al16([sound_emitter_start(); 128]);

// start-up: the implicit sound_emitter constructor: update_timer and repeat_timer -1: a constant start value (data_c)
#[export_name = "sound_emitter_list_head"]
pub static mut sound_emitter_list_head: sound_emitter = sound_emitter_start();

const fn sound_emitter_start() -> sound_emitter {
    let mut e: sound_emitter = unsafe { core::mem::zeroed() };
    e.update_timer = RealtimeTimer { value: -1 };
    e.repeat_timer = GameTimer { value: -1 };
    e
}
