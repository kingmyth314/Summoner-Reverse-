//! The data of game/conversationctl.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct conversation_controller(pub [u8; 936]);   // C++ bitfield: kept as bytes
const _: () = assert!(core::mem::size_of::<conversation_controller>() == 936);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/conversationctl.rs (the unit's start-up slot).
#[export_name = "conversation_active"]
pub static mut conversation_active: conversation_controller = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/conversationctl.rs (the unit's start-up slot).
#[export_name = "ccmd_dialogue_make_topic_available"]
pub static mut ccmd_dialogue_make_topic_available: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/conversationctl.rs (the unit's start-up slot).
#[export_name = "ccmd_dialogue_make_topic_unavailable"]
pub static mut ccmd_dialogue_make_topic_unavailable: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/conversationctl.rs (the unit's start-up slot).
#[export_name = "ccmd_dcamera"]
pub static mut ccmd_dcamera: console_command = unsafe { core::mem::zeroed() };

