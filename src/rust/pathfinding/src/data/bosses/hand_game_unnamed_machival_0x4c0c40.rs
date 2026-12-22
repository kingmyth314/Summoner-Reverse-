//! The data of game/unnamed_machival_0x4c0c40.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
const _: () = assert!(core::mem::size_of::<vector3>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct boss_offense_point {
    pub tag: i32,
    pub dir: vector3,
    pub pos: vector3,
}
const _: () = assert!(core::mem::size_of::<boss_offense_point>() == 28);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct boss_attack {
    pub offense_point: i32,
    pub range_min: f32,
    pub range_max: f32,
    pub cos_max_angle: f32,
    pub enabled: i32,
    pub spell: i32,
    pub variation: i32,
    pub flags: u32,
}
const _: () = assert!(core::mem::size_of::<boss_attack>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct machival_boss {
    pub _unk030: i32,
    pub combat_enabled: u8,
    pub timers_started: u8,
    pub _pad036: [u8; 2],
    pub threat: [boss_threat; 5],
    pub num_offense_points: i32,
    pub offense_points: [boss_offense_point; 10],
    pub attacks: [[boss_attack; 10]; 1],
    pub current_move: *mut core::ffi::c_void,
    pub timer_310: GameTimer,
    pub target_handle: i32,
    pub attack_timer: GameTimer,
    pub teleport_timer: GameTimer,
    pub spell100_timer: GameTimer,
    pub spell101_timer: GameTimer,
    pub spell102_timer: GameTimer,
    pub cast_anim: i32,
    pub casting_spell: i32,
    pub party_spell_timer: GameTimer,
    pub area_hit_count: i32,
    pub area_hits: [i32; 5],
    pub teleports: [*mut core::ffi::c_void; 6],
    pub teleport_navpoint: *mut core::ffi::c_void,
    pub teleport_pos: vector3,
}
const _: () = assert!(core::mem::size_of::<machival_boss>() == 880);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// machival's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_machival() -> machival_boss {
    let mut v: machival_boss = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 5 {
        v.threat[i0].timer.value = -1;
        i0 += 1;
    }
    v.timer_310.value = -1;
    v.attack_timer.value = -1;
    v.teleport_timer.value = -1;
    v.spell100_timer.value = -1;
    v.spell101_timer.value = -1;
    v.spell102_timer.value = -1;
    v.party_spell_timer.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "machival"]
pub static mut machival: machival_boss = start_machival();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_machival (startup/machival.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_machival_combat"]
pub static mut ccmd_machival_combat: console_command = unsafe { core::mem::zeroed() };

