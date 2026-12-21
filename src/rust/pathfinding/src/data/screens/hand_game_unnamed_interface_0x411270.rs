//! The data of game/unnamed_interface_0x411270.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
const _: () = assert!(core::mem::size_of::<Color>() == 4);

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
pub struct ci_anim_speed {
    pub anim: i32,
    pub scale: f32,
}
const _: () = assert!(core::mem::size_of::<ci_anim_speed>() == 8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct character_instance {
    pub speeds: [ci_anim_speed; 5],
    pub pos: vector3,
    pub _unk34: i32,
    pub _unk38: i32,
    pub character: *mut core::ffi::c_void,
    pub times: *mut core::ffi::c_void,
    pub weights: *mut core::ffi::c_void,
    pub bone_cache: *mut core::ffi::c_void,
    pub skin_matrices: *mut core::ffi::c_void,
    pub frame: i32,
    pub held_anim: i32,
    pub action_anim: i32,
    pub state_anim: i32,
    pub phase: f32,
    pub root_velocity: vector3,
    pub motion_valid: u8,
    pub turn_from: f32,
    pub turn_to: f32,
    pub motion_cur: vector3,
    pub motion_prev: vector3,
    pub root_offset: vector3,
    pub turn_start: f32,
    pub turn_end: f32,
    pub trigger_hit: [u8; 5],
    pub trigger_anim: i32,
    pub _unkb4: u8,
    pub lod: i32,
    pub _unkbc: f32,
    pub _unkc0: i32,
    pub _unkc4: f32,
    pub culled: u8,
    pub tint_r: u8,
    pub tint_g: u8,
    pub tint_b: u8,
}
const _: () = assert!(core::mem::size_of::<character_instance>() == 232);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// BY HAND: start-up
#[export_name = "ui_color_text"]
pub static mut ui_color_text: Al4<Color> = Al4(unsafe { core::mem::zeroed() });

// BY HAND: start-up
#[export_name = "ui_color_highlight"]
pub static mut ui_color_highlight: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_disabled"]
pub static mut ui_color_disabled: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_white"]
pub static mut ui_color_white: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_chain_message"]
pub static mut ui_color_chain_message: Al4<Color> = Al4(unsafe { core::mem::zeroed() });

// BY HAND: start-up
#[export_name = "ui_color_red"]
pub static mut ui_color_red: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_dark_red"]
pub static mut ui_color_dark_red: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_dark_green"]
pub static mut ui_color_dark_green: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_green"]
pub static mut ui_color_green: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_blue"]
pub static mut ui_color_blue: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_dark_blue"]
pub static mut ui_color_dark_blue: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_loading_bar"]
pub static mut ui_color_loading_bar: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_magenta"]
pub static mut ui_color_magenta: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_gold"]
pub static mut ui_color_gold: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_text_box_bg"]
pub static mut ui_color_text_box_bg: Al4<Color> = Al4(unsafe { core::mem::zeroed() });

// BY HAND: start-up
#[export_name = "ui_color_black"]
pub static mut ui_color_black: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_character_instance"]
pub static mut ui_character_instance: character_instance = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_panel_shadow"]
pub static mut ui_color_panel_shadow: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_panel_frame"]
pub static mut ui_color_panel_frame: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ui_color_panel_inner"]
pub static mut ui_color_panel_inner: Color = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "interface_input_delay_timer"]
pub static mut interface_input_delay_timer: RealtimeTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "hud_message_timer"]
pub static mut hud_message_timer: GameTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "hud_chain_message_timer"]
pub static mut hud_chain_message_timer: GameTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_show_ui"]
pub static mut ccmd_show_ui: console_command = unsafe { core::mem::zeroed() };

