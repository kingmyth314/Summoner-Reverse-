//! The data of game/unnamed_murod_0x4c5140.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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

/// murod_threat_table's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_murod_threat_table() -> Al16<[boss_threat; 5]> {
    let mut v: Al16<[boss_threat; 5]> = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 5 {
        v.0[i0].timer.value = -1;
        i0 += 1;
    }
    v
}

/// murod_attack_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_murod_attack_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

/// murod_leap_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_murod_leap_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

/// murod_heal_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_murod_heal_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

/// murod_spell_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_murod_spell_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "murod_threat_table"]
pub static mut murod_threat_table: Al16<[boss_threat; 5]> = start_murod_threat_table();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "murod_attack_timer"]
pub static mut murod_attack_timer: GameTimer = start_murod_attack_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "murod_leap_timer"]
pub static mut murod_leap_timer: GameTimer = start_murod_leap_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "murod_heal_timer"]
pub static mut murod_heal_timer: GameTimer = start_murod_heal_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "murod_spell_timer"]
pub static mut murod_spell_timer: GameTimer = start_murod_spell_timer();

