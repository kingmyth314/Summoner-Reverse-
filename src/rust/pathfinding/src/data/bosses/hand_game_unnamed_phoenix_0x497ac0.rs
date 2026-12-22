//! The data of game/unnamed_phoenix_0x497ac0.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct serpent_offense_point {
    pub tag: i32,
    pub up: vector3,
    pub pos: vector3,
}
const _: () = assert!(core::mem::size_of::<serpent_offense_point>() == 28);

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
pub struct phoenix_boss {
    pub stage: i32,
    pub target_stage: i32,
    pub dismount_stage_reached: u8,
    pub stage_trigger: u8,
    pub combat: u8,
    pub has_rider: u8,
    pub _unk00c: i32,
    pub anim_remap_count: i32,
    pub remap_slot: [i32; 2],
    pub remap_weight: [f32; 2],
    pub num_offense_points: i32,
    pub offense_points: [serpent_offense_point; 10],
    pub attacks: [[boss_attack; 10]; 3],
    pub cur_attack: *mut core::ffi::c_void,
    pub pending_submode: i32,
    pub dive_point: vector3,
    pub flags: u32,
    pub threat: [boss_threat; 5],
    pub target_handle: i32,
    pub ranged_count: i32,
    pub _unk598: i32,
    pub ground_effect: i32,
    pub timer_c0: GameTimer,
    pub timer_c4: GameTimer,
    pub wander_timer: GameTimer,
    pub timer_cc: GameTimer,
    pub timer_d0: GameTimer,
    pub timer_d4: GameTimer,
    pub saved_move: i32,
    pub flinch_status: [*mut core::ffi::c_void; 3],
    pub flinch_area: [*mut core::ffi::c_void; 3],
    pub _unk5d4: i32,
}
const _: () = assert!(core::mem::size_of::<phoenix_boss>() == 1528);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// phoenix's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_phoenix() -> phoenix_boss {
    let mut v: phoenix_boss = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 5 {
        v.threat[i0].timer.value = -1;
        i0 += 1;
    }
    v.timer_c0.value = -1;
    v.timer_c4.value = -1;
    v.wander_timer.value = -1;
    v.timer_cc.value = -1;
    v.timer_d0.value = -1;
    v.timer_d4.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "phoenix"]
pub static mut phoenix: phoenix_boss = start_phoenix();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_phoenix (startup/phoenix.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_phoenix_stage"]
pub static mut ccmd_phoenix_stage: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_phoenix (startup/phoenix.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_phoenix_unlink"]
pub static mut ccmd_phoenix_unlink: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_phoenix (startup/phoenix.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_phoenix_solo"]
pub static mut ccmd_phoenix_solo: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_phoenix (startup/phoenix.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_phoenix_combat"]
pub static mut ccmd_phoenix_combat: console_command = unsafe { core::mem::zeroed() };

