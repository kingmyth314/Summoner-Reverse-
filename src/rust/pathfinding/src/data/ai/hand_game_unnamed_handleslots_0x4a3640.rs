//! The data of game/unnamed_handleslots_0x4a3640.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct handle_slot {
    pub _unk00: i32,
    pub _unk04: i32,
    pub _unk08: i32,
    pub _unk0c: vector3,
    pub _unk18: i32,
    pub _unk1c: i32,
    pub _unk20: i32,
    pub _unk24: i32,
    pub _unk28: i32,
    pub active: i32,
    pub handle: i32,
    pub timer: GameTimer,
}
const _: () = assert!(core::mem::size_of::<handle_slot>() == 56);

/// handle_slots's start value: what handle_slot() leaves (game/unnamed_handleslots_0x4a3640.cpp: the stores are zeros, handle = -1,
/// timer.invalidate() = -1; +0x0c..+0x1b and +0x20 untouched, zero in .bss).
const fn start_handle_slots() -> Al16<[handle_slot; 8]> {
    let mut v: Al16<[handle_slot; 8]> = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 8 {
        v.0[i0].handle = -1;
        v.0[i0].timer.value = -1;
        i0 += 1;
    }
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "handle_slots"]
pub static mut handle_slots: Al16<[handle_slot; 8]> = start_handle_slots();

