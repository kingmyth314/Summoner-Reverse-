//! The data of game/unnamed_dialogue_box_0x4d6660.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct dialogue_box_base {
    pub _vptr_dialogue_box_base: *mut core::ffi::c_void,
    pub x: i32,
    pub y: i32,
    pub scroll: f32,
    pub scroll_target: i32,
    pub w: i32,
    pub text_height: i32,
    pub lines: i32,
    pub first: i32,
    pub count: i32,
    pub timer: GameTimer,
}
const _: () = assert!(core::mem::size_of::<dialogue_box_base>() == 48);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_3d5(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_3d5>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct dialogue_line {
    pub _vptr_dialogue_line: *mut core::ffi::c_void,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub kind: i32,
    pub f5: anon_3d5,
    pub talker: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<dialogue_line>() == 40);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct dialogue_label {
    pub used: u8,
    pub text: [u8; 128],
}
const _: () = assert!(core::mem::size_of::<dialogue_label>() == 129);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct dialogue_box {
    pub base_dialogue_box_base: dialogue_box_base,
    pub line: [dialogue_line; 64],
    pub label: [dialogue_label; 32],
    pub _unk174c: [u8; 4],
}
const _: () = assert!(core::mem::size_of::<dialogue_box>() == 6744);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct dialogue_topic_entry {
    pub _vptr_dialogue_topic_entry: *mut core::ffi::c_void,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub state: i32,
    pub topic: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<dialogue_topic_entry>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct dialogue_topic_list {
    pub base_dialogue_box_base: dialogue_box_base,
    pub entry: [dialogue_topic_entry; 64],
}
const _: () = assert!(core::mem::size_of::<dialogue_topic_list>() == 2096);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
const _: () = assert!(core::mem::size_of::<Color>() == 4);

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/dialogue_box.rs (the unit's start-up slot).
#[export_name = "dialogue_text_box"]
pub static mut dialogue_text_box: dialogue_box = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/dialogue_box.rs (the unit's start-up slot).
#[export_name = "dialogue_topic_box"]
pub static mut dialogue_topic_box: dialogue_topic_list = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): constant start value: Color(107, 154, 184, 255).
#[export_name = "dialogue_color_blue"]
pub static mut dialogue_color_blue: Color = Color { r: 107, g: 154, b: 184, a: 255 };

// By hand (data_a, 2026-12-21; start-up): constant start value: Color(95, 197, 88, 255).
#[export_name = "dialogue_color_green"]
pub static mut dialogue_color_green: Color = Color { r: 95, g: 197, b: 88, a: 255 };

// By hand (data_a, 2026-12-21; start-up): constant start value: Color(150, 80, 80, 255).
#[export_name = "dialogue_color_red"]
pub static mut dialogue_color_red: Color = Color { r: 150, g: 80, b: 80, a: 255 };

// By hand (data_a, 2026-12-21; start-up): constant start value: Color(180, 180, 180, 255).
#[export_name = "dialogue_color_gray"]
pub static mut dialogue_color_gray: Color = Color { r: 180, g: 180, b: 180, a: 255 };

// By hand (data_a, 2026-12-21; start-up): constant start value: Color(255, 255, 158, 255).
#[export_name = "dialogue_color_yellow"]
pub static mut dialogue_color_yellow: Color = Color { r: 255, g: 255, b: 158, a: 255 };

// By hand (data_a, 2026-12-21; start-up): constant start value: Color(255, 255, 158, 255).
#[export_name = "dialogue_color_highlight"]
pub static mut dialogue_color_highlight: Color = Color { r: 255, g: 255, b: 158, a: 255 };

