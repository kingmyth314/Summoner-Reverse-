//! The data of game/unnamed_evil_urath_0x4c4170.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct boss_threat {
    pub handle: i32,
    pub threat: [f32; 4],
    pub timer: GameTimer,
}
const _: () = assert!(core::mem::size_of::<boss_threat>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// evil_urath_threat_table's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_evil_urath_threat_table() -> Al16<[boss_threat; 5]> {
    let mut v: Al16<[boss_threat; 5]> = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 5 {
        v.0[i0].timer.value = -1;
        i0 += 1;
    }
    v
}

/// evil_urath_attack_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_evil_urath_attack_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "evil_urath_threat_table"]
pub static mut evil_urath_threat_table: Al16<[boss_threat; 5]> = start_evil_urath_threat_table();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "evil_urath_attack_timer"]
pub static mut evil_urath_attack_timer: GameTimer = start_evil_urath_attack_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_evil_urath (startup/evil_urath.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_urath_combat"]
pub static mut ccmd_urath_combat: console_command = unsafe { core::mem::zeroed() };

