//! The data of game/level_script_wolong_caverns.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

/// ls_wolongcaverns_trap1_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_ls_wolongcaverns_trap1_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

/// ls_wolongcaverns_trap2_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_ls_wolongcaverns_trap2_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

/// ls_wolongcaverns_ptrap_timer's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_ls_wolongcaverns_ptrap_timer() -> GameTimer {
    let mut v: GameTimer = unsafe { core::mem::zeroed() };
    v.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "ls_wolongcaverns_trap1_timer"]
pub static mut ls_wolongcaverns_trap1_timer: GameTimer = start_ls_wolongcaverns_trap1_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "ls_wolongcaverns_trap2_timer"]
pub static mut ls_wolongcaverns_trap2_timer: GameTimer = start_ls_wolongcaverns_trap2_timer();

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "ls_wolongcaverns_ptrap_timer"]
pub static mut ls_wolongcaverns_ptrap_timer: GameTimer = start_ls_wolongcaverns_ptrap_timer();

