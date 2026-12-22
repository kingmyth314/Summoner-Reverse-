//! The data of game/unnamed_tiger_0x499e50.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct tiger_boss {
    pub stage: i32,
    pub target_stage: i32,
    pub dismount_stage_reached: u8,
    pub stage_trigger: u8,
    pub combat: u8,
    pub has_rider: u8,
    pub anim_remap_count: i32,
    pub remap_slot: [i32; 2],
    pub remap_weight: [f32; 2],
    pub weapon: *mut core::ffi::c_void,
    pub axe: *mut core::ffi::c_void,
    pub spear_uses_left: i32,
    pub weapon_ready: u8,
    pub _pad02d: [u8; 3],
    pub threat: [boss_threat; 5],
    pub wander_point: vector3,
    pub _unk0b4: [u8; 12],
    pub wander_state: i32,
    pub state_b54: i32,
    pub reposition_state: i32,
    pub reposition_timer: GameTimer,
    pub wander_failures: i32,
    pub reposition_failures: i32,
    pub charge_state: i32,
    pub charge_trigger_time: f32,
    pub charging: u8,
    pub charge_fired: u8,
    pub move_trigger_pending: u8,
    pub _pad0e3: u8,
    pub cached_move: *mut core::ffi::c_void,
    pub move_b78: *mut core::ffi::c_void,
    pub pending_submode: i32,
    pub moves: [boss_attack; 6],
    pub cur_move: *mut core::ffi::c_void,
    pub target_timer: GameTimer,
    pub target: i32,
    pub flinch_status: [*mut core::ffi::c_void; 3],
    pub flinch_area: [*mut core::ffi::c_void; 3],
    pub anim_ride_stand: i32,
    pub anim_ride_ready: i32,
    pub anim_ride_walk: i32,
    pub anim_stage1_walk: i32,
    pub anim_ride_run: i32,
    pub anim_stage1_run: i32,
    pub anim_ride_ready_axe: i32,
    pub anim_stage2_walk: i32,
    pub anim_stage2_run: i32,
    pub anim_ready: i32,
    pub anim_ready_hurt: i32,
    pub anim_walk: i32,
    pub anim_run: i32,
}
const _: () = assert!(core::mem::size_of::<tiger_boss>() == 576);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// tiger's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_tiger() -> tiger_boss {
    let mut v: tiger_boss = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 5 {
        v.threat[i0].timer.value = -1;
        i0 += 1;
    }
    v.reposition_timer.value = -1;
    v.target_timer.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "tiger"]
pub static mut tiger: tiger_boss = start_tiger();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_tiger (startup/tiger.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_tiger_stage"]
pub static mut ccmd_tiger_stage: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_tiger (startup/tiger.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_tiger_unlink"]
pub static mut ccmd_tiger_unlink: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_tiger (startup/tiger.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_tiger_combat"]
pub static mut ccmd_tiger_combat: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_tiger (startup/tiger.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_tiger_solo"]
pub static mut ccmd_tiger_solo: console_command = unsafe { core::mem::zeroed() };

