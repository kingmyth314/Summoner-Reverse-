//! The data of game/player.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct anon_5b2f(pub [u8; 8]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_5b2f>() == 8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Player {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub char_info: i32,
    pub handle: i32,
    pub flags: u32,
    pub f5: anon_5b2f,
    pub _unk18: i32,
    pub _unk1c: i32,
    pub num_progression: i32,
    pub progression: *mut core::ffi::c_void,
    pub skill_cooldown: [GameTimer; 84],
    pub lent_max_hp: f32,
    pub skill_points: i32,
    pub skill_cap: i32,
    pub default_chain: i32,
}
const _: () = assert!(core::mem::size_of::<Player>() == 416);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// start-up: the implicit Player constructor runs GameTimer::GameTimer on the 84 skill_cooldown timers (-1): a constant start value (data_c)
#[export_name = "party_list"]
pub static mut party_list: Player = player_start();

// start-up: the implicit Player constructor runs GameTimer::GameTimer on the 84 skill_cooldown timers (-1): a constant start value (data_c)
#[export_name = "player_free_list"]
pub static mut player_free_list: Player = player_start();

// start-up: the implicit Player constructor runs GameTimer::GameTimer on the 84 skill_cooldown timers (-1): a constant start value (data_c)
#[export_name = "player_list_other"]
pub static mut player_list_other: Player = player_start();

// start-up: five Players, each as above: a constant start value (data_c)
#[export_name = "Players"]
pub static mut Players: Al16<[Player; 5]> = Al16([player_start(); 5]);

// BY HAND: start-up
#[export_name = "ccmd_max_skills"]
pub static mut ccmd_max_skills: console_command = unsafe { core::mem::zeroed() };

/// The implicit Player constructor (0x4333a0's loop): every skill_cooldown timer -1, the rest 0.
const fn player_start() -> Player {
    let mut p: Player = unsafe { core::mem::zeroed() };
    p.skill_cooldown = [GameTimer { value: -1 }; 84];
    p
}
