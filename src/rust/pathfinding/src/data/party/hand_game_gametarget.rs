//! The data of game/gametarget.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

// start-up: GameTimer::GameTimer (value -1), a constant start value (data_c)
#[export_name = "chain_attack_timer"]
pub static mut chain_attack_timer: GameTimer = GameTimer { value: -1 };

// start-up: GameTimer::GameTimer (value -1), a constant start value (data_c)
#[export_name = "gold_highlight_timer"]
pub static mut gold_highlight_timer: GameTimer = GameTimer { value: -1 };

