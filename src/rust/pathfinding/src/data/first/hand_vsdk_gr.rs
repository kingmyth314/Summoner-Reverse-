//! The data of vsdk/gr.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mode {
    pub value: u32,
}
const _: () = assert!(core::mem::size_of::<Mode>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// BY HAND: start-up
#[export_name = "gr_string_mode"]
pub static mut gr_string_mode: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8cdc"]
pub static mut gr_mode_25d8cdc: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_ui_bitmap"]
pub static mut gr_mode_ui_bitmap: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_bitmap_wrap_mode"]
pub static mut gr_bitmap_wrap_mode: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_automap_additive"]
pub static mut gr_mode_automap_additive: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_line_mode"]
pub static mut gr_line_mode: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_rect_mode"]
pub static mut gr_rect_mode: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d88a4"]
pub static mut gr_mode_25d88a4: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_flat_alpha"]
pub static mut gr_mode_flat_alpha: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_line_3d_mode"]
pub static mut gr_line_3d_mode: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_line_quad"]
pub static mut gr_mode_line_quad: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d88cc"]
pub static mut gr_mode_25d88cc: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_particle_alpha"]
pub static mut gr_mode_particle_alpha: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_particle_additive"]
pub static mut gr_mode_particle_additive: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_level_alpha_add"]
pub static mut gr_mode_level_alpha_add: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_lamp_glow"]
pub static mut gr_mode_lamp_glow: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d88a0"]
pub static mut gr_mode_25d88a0: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_vfx_mesh_opaque"]
pub static mut gr_mode_vfx_mesh_opaque: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_mesh_alpha"]
pub static mut gr_mode_mesh_alpha: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8d00"]
pub static mut gr_mode_25d8d00: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_shadow"]
pub static mut gr_mode_shadow: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8cd8"]
pub static mut gr_mode_25d8cd8: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d88c8"]
pub static mut gr_mode_25d88c8: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8dd8"]
pub static mut gr_mode_25d8dd8: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_vfx_flat_additive"]
pub static mut gr_mode_vfx_flat_additive: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_lightmap_multitexture"]
pub static mut gr_mode_lightmap_multitexture: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8d18"]
pub static mut gr_mode_25d8d18: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8cd0"]
pub static mut gr_mode_25d8cd0: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8ce8"]
pub static mut gr_mode_25d8ce8: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "gr_mode_25d8d14"]
pub static mut gr_mode_25d8d14: Mode = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_level_fog"]
pub static mut ccmd_level_fog: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_alpha_fog"]
pub static mut ccmd_alpha_fog: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_gr_show_stats"]
pub static mut ccmd_gr_show_stats: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_antialiasing"]
pub static mut ccmd_antialiasing: console_command = unsafe { core::mem::zeroed() };

