//! The data of game/unnamed_tentacle_beast_0x4c6480.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tentacle_slot {
    pub handle: i32,
    pub _unk04: [i32; 4],
    pub timer: GameTimer,
}
const _: () = assert!(core::mem::size_of::<tentacle_slot>() == 24);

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
pub struct tentacle_info {
    pub slots: [tentacle_slot; 5],
    pub _unk078: i32,
    pub move_: *mut core::ffi::c_void,
    pub character: *mut core::ffi::c_void,
    pub flags: u32,
    pub splash_fx: i32,
    pub target: i32,
    pub num_hits: i32,
    pub hits: [i32; 4],
    pub death_anim: i32,
    pub think_timer: GameTimer,
    pub pickup_pos: vector3,
    pub grab_tag: i32,
    pub victim: i32,
    pub timer_c0: GameTimer,
    pub hold_timer: GameTimer,
    pub squeeze_timer: GameTimer,
    pub thrown: i32,
    pub throw_velocity: vector3,
    pub throw_gravity: f32,
    pub release_hp: f32,
    pub reach: f32,
    pub swipe_pos: vector3,
    pub squeeze_pos: vector3,
    pub sink_timer: GameTimer,
    pub hold_time: f32,
    pub up_time: f32,
    pub hp_mark: f32,
}
const _: () = assert!(core::mem::size_of::<tentacle_info>() == 288);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// tentacle_beast_tentacles's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_tentacle_beast_tentacles() -> Al16<[tentacle_info; 4]> {
    let mut v: Al16<[tentacle_info; 4]> = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 4 {
        let mut i1 = 0;
        while i1 < 5 {
            v.0[i0].slots[i1].timer.value = -1;
            i1 += 1;
        }
        v.0[i0].think_timer.value = -1;
        v.0[i0].timer_c0.value = -1;
        v.0[i0].hold_timer.value = -1;
        v.0[i0].squeeze_timer.value = -1;
        v.0[i0].sink_timer.value = -1;
        i0 += 1;
    }
    v
}

/// tentacle_beast_grab_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_tentacle_beast_grab_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "tentacle_beast_tentacles"]
pub static mut tentacle_beast_tentacles: Al16<[tentacle_info; 4]> = start_tentacle_beast_tentacles();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "tentacle_beast_grab_timer"]
pub static mut tentacle_beast_grab_timer: GameTimer = start_tentacle_beast_grab_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_tentacle_beast (startup/tentacle_beast.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_tentacles"]
pub static mut ccmd_tentacles: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_tentacle_beast (startup/tentacle_beast.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_tentacle_test"]
pub static mut ccmd_tentacle_test: console_command = unsafe { core::mem::zeroed() };

