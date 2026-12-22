//! The data of game/unnamed_ghost_rider_0x4b9e70.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct ghost_boss {
    pub stage: i32,
    pub target_stage: i32,
    pub dismount_requested: u8,
    pub dismount_done: u8,
    pub combat_enabled: u8,
    pub mounted: u8,
    pub _unk00c: i32,
    pub remap_count: i32,
    pub remap_kind: [i32; 2],
    pub remap_weight: [f32; 2],
    pub num_offense_points: i32,
    pub offense_points: [boss_offense_point; 10],
    pub attacks: [[boss_attack; 10]; 3],
    pub cur_move: *mut core::ffi::c_void,
    pub pending_submode: i32,
    pub _unk508: i32,
    pub threat: [boss_threat; 5],
    pub target: i32,
    pub target_timer: GameTimer,
    pub think_timer: GameTimer,
    pub wander_timer: GameTimer,
    pub fear_timer: GameTimer,
    pub summon_timer: GameTimer,
    pub saved_trip_anim: i32,
    pub bone_servants: [i32; 2],
    pub bone_mages: [i32; 2],
    pub undead: [i32; 2],
    pub minions_raised: i32,
    pub summon_minion: i32,
    pub summon_pos: vector3,
    pub num_hits: i32,
    pub hits: [i32; 12],
}
const _: () = assert!(core::mem::size_of::<ghost_boss>() == 1544);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// ghost's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_ghost() -> ghost_boss {
    let mut v: ghost_boss = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 5 {
        v.threat[i0].timer.value = -1;
        i0 += 1;
    }
    v.target_timer.value = -1;
    v.think_timer.value = -1;
    v.wander_timer.value = -1;
    v.fear_timer.value = -1;
    v.summon_timer.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "ghost"]
pub static mut ghost: ghost_boss = start_ghost();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_ghost_rider (startup/ghost_rider.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_ghost_stage"]
pub static mut ccmd_ghost_stage: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_ghost_rider (startup/ghost_rider.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_ghost_unlink"]
pub static mut ccmd_ghost_unlink: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_ghost_rider (startup/ghost_rider.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_ghost_combat"]
pub static mut ccmd_ghost_combat: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_ghost_rider (startup/ghost_rider.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_ghost_solo"]
pub static mut ccmd_ghost_solo: console_command = unsafe { core::mem::zeroed() };

