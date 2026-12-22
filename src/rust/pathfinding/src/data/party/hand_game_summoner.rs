//! The data of game/summoner.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SummonerOptions {
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub eax: u8,
    pub invert_camera: u8,
    pub unk_0a: u8,
    pub unk_0b: u8,
    pub combat_flag: u8,
    pub solo_confirm: u8,
    pub dialogue_camera: i32,
    pub detail_14: i32,
    pub detail_18: i32,
    pub texture_quality: i32,
    pub lightmaps_off: u8,
    pub cfg_21: u8,
    pub detail_24: i32,
    pub fog_quality: i32,
    pub antialias: u8,
    pub gamma_correction: f32,
    pub cfg_34: u8,
    pub camera_speed: f32,
    pub cfg_3c: u8,
}
const _: () = assert!(core::mem::size_of::<SummonerOptions>() == 64);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmdLineParam {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub name: *mut core::ffi::c_void,
    pub help: *mut core::ffi::c_void,
    pub arg: *mut core::ffi::c_void,
    pub name_found: u8,
    pub has_argument: u8,
}
const _: () = assert!(core::mem::size_of::<CmdLineParam>() == 48);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// a constant (writable under FIXED_BUILD: LoadSettings writes slot 2); its C++ guard is written by hand in game/summoner.cpp (data_c)
#[export_name = "resolution_table"]
pub static mut resolution_table: Al16<[[u32; 2]; 3]> = Al16([[640, 480], [800, 600], [1024, 768]]);

// BY HAND: start-up
#[export_name = "Summoner_options"]
pub static mut Summoner_options: Al8<SummonerOptions> = Al8(unsafe { core::mem::zeroed() });

// BY HAND: start-up
#[export_name = "cmdline_param_port"]
pub static mut cmdline_param_port: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_directsound3d"]
pub static mut cmdline_param_directsound3d: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_eax"]
pub static mut cmdline_param_eax: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_pack"]
pub static mut cmdline_param_pack: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_glide"]
pub static mut cmdline_param_glide: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_direct3d"]
pub static mut cmdline_param_direct3d: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_800"]
pub static mut cmdline_param_800: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_1024"]
pub static mut cmdline_param_1024: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "cmdline_param_dsinit"]
pub static mut cmdline_param_dsinit: CmdLineParam = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_gamma"]
pub static mut ccmd_gamma: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_play_sound"]
pub static mut ccmd_play_sound: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_stop_sound"]
pub static mut ccmd_stop_sound: console_command = unsafe { core::mem::zeroed() };

