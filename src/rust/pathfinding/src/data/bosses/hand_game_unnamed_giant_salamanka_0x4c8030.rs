//! The data of game/unnamed_giant_salamanka_0x4c8030.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct giant_salamanka_boss {
    pub combat_enabled: u8,
    pub _pad001: [u8; 3],
    pub stage: i32,
    pub forced_stage: i32,
    pub stage2_reached: u8,
    pub stage2_ack: u8,
    pub stage3_reached: u8,
    pub stage3_ack: u8,
    pub _unk010: i32,
    pub missile_tag: i32,
    pub _unk018: i32,
    pub threat: [boss_threat; 5],
    pub attack_timer: GameTimer,
    pub num_offense_points: i32,
    pub offense_points: [boss_offense_point; 10],
    pub moves: [[boss_attack; 10]; 3],
    pub stage_move_id: [i32; 3],
    pub current_move: *mut core::ffi::c_void,
    pub target_handle: i32,
    pub _unk588: i32,
    pub flinch_status: [*mut core::ffi::c_void; 3],
    pub flinch_area: [*mut core::ffi::c_void; 3],
    pub flinch_right: [*mut core::ffi::c_void; 3],
    pub flinch_left: [*mut core::ffi::c_void; 3],
    pub flinch_front: [*mut core::ffi::c_void; 3],
    pub stage1_attacks: [u8; 8],
    pub stage2_attacks: [u8; 8],
    pub stage3_attacks: [u8; 8],
}
const _: () = assert!(core::mem::size_of::<giant_salamanka_boss>() == 1568);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

/// gsal's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_gsal() -> giant_salamanka_boss {
    let mut v: giant_salamanka_boss = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 5 {
        v.threat[i0].timer.value = -1;
        i0 += 1;
    }
    v.attack_timer.value = -1;
    v
}

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "gsal"]
pub static mut gsal: giant_salamanka_boss = start_gsal();

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_giant_salamanka (startup/giant_salamanka.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_gs_stage"]
pub static mut ccmd_gs_stage: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_giant_salamanka (startup/giant_salamanka.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_gsal_combat"]
pub static mut ccmd_gsal_combat: console_command = unsafe { core::mem::zeroed() };

