//! The data of game/ai.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ai_prof_counters {
    pub path_us: i32,
    pub do_frame_us: i32,
    pub frame_us: i32,
    pub frame_b_us: i32,
    pub frame_c_us: i32,
    pub think_a_us: i32,
    pub think_b_us: i32,
    pub think_c_us: i32,
    pub think_d_us: i32,
}
const _: () = assert!(core::mem::size_of::<ai_prof_counters>() == 36);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ai_profile {
    pub avg_timer: RealtimeTimer,
    pub avg: ai_prof_counters,
    pub timer: RealtimeTimer,
    pub acc: ai_prof_counters,
}
const _: () = assert!(core::mem::size_of::<ai_profile>() == 80);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// By hand (data_a, 2026-12-21; start-up): constant start value: its two RealtimeTimer constructors (-1); the rest zero.
#[export_name = "ai_prof"]
pub static mut ai_prof: ai_profile = ai_profile { avg_timer: RealtimeTimer { value: -1 }, avg: unsafe { core::mem::zeroed() }, timer: RealtimeTimer { value: -1 }, acc: unsafe { core::mem::zeroed() } };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/ai.rs (the unit's start-up slot).
#[export_name = "ccmd_ai_frame_update_rate"]
pub static mut ccmd_ai_frame_update_rate: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/ai.rs (the unit's start-up slot).
#[export_name = "ccmd_slowdown_scaler"]
pub static mut ccmd_slowdown_scaler: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/ai.rs (the unit's start-up slot).
#[export_name = "ccmd_attack_point"]
pub static mut ccmd_attack_point: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/ai.rs (the unit's start-up slot).
#[export_name = "ccmd_offense_point"]
pub static mut ccmd_offense_point: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/ai.rs (the unit's start-up slot).
#[export_name = "ccmd_ai_state"]
pub static mut ccmd_ai_state: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/ai.rs (the unit's start-up slot).
#[export_name = "ccmd_pause_ai"]
pub static mut ccmd_pause_ai: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/ai.rs (the unit's start-up slot).
#[export_name = "ccmd_ai_wander"]
pub static mut ccmd_ai_wander: console_command = unsafe { core::mem::zeroed() };

