//! The data of game/gameplay.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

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
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}
const _: () = assert!(core::mem::size_of::<matrix>() == 36);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct camera {
    pub mode: i32,
    pub prev_mode: i32,
    pub high_view_suppressed: u8,
    pub high_view_requested: u8,
    pub _unk00a: [u8; 2],
    pub flags: u32,
    pub num_saved_states: u32,
    pub saved_states: [[u32; 9]; 8],
    pub zoom_high: f32,
    pub zoom_low: f32,
    pub sequence: *mut core::ffi::c_void,
    pub look_at: vector3,
    pub target: *mut core::ffi::c_void,
    pub fixed_eye: vector3,
    pub wanted_dir: vector3,
    pub orient_mode: i32,
    pub default_distance: f32,
    pub default_elevation: f32,
    pub default_zoom: f32,
    pub default_look_height: f32,
    pub default_eye_offset: f32,
    pub yaw: f32,
    pub zoom: f32,
    pub elevation: f32,
    pub fov: f32,
    pub distance: f32,
    pub look_height: f32,
    pub eye_offset: f32,
    pub eye_offset_wanted: f32,
    pub saved_zoom: f32,
    pub eye_pos: vector3,
    pub eye_orient: matrix,
    pub auto_view_timer: GameTimer,
    pub enemy_near: u8,
    pub _pad1d9: [u8; 3],
    pub dir_history: [vector3; 4],
    pub dt_history: [f32; 4],
    pub history_index: i32,
    pub history_count: i32,
    pub eye_velocity: vector3,
    pub _unk230: i32,
    pub height: [f32; 2],
    pub input_yaw: f32,
    pub input_zoom: f32,
    pub input_elevation: f32,
    pub seq_origin: vector3,
    pub seq_orient: matrix,
    pub view_pos: vector3,
    pub view_orient: matrix,
}
const _: () = assert!(core::mem::size_of::<camera>() == 696);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_tooltip {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub owner: *mut core::ffi::c_void,
    pub text: [u8; 256],
    pub delay: i32,
    pub colors: *mut core::ffi::c_void,
    pub x: i32,
    pub y: i32,
    pub font: i32,
}
const _: () = assert!(core::mem::size_of::<ui_tooltip>() == 312);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_element {
    pub _vptr_ui_element: *mut core::ffi::c_void,
    pub initialized: u8,
    pub kind: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub hidden: u8,
    pub disabled: u8,
    pub name: [u8; 258],
    pub id: i32,
    pub tooltips: ui_tooltip,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<ui_element>() == 616);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_gadget {
    pub base_ui_element: ui_element,
    pub owned: u8,
    pub hotkeys: [i32; 2],
    pub gadget_type: i32,
    pub hotspot: i32,
    pub window: *mut core::ffi::c_void,
    pub window_prev: *mut core::ffi::c_void,
    pub window_next: *mut core::ffi::c_void,
    pub parent: *mut core::ffi::c_void,
    pub first_child: *mut core::ffi::c_void,
    pub next_sibling: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ui_gadget>() == 688);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_window {
    pub base_ui_element: ui_element,
    pub flags: i32,
    pub group: i32,
    pub gadgets: ui_gadget,
    pub first_gadget: *mut core::ffi::c_void,
    pub mouse_over: *mut core::ffi::c_void,
    pub selected: *mut core::ffi::c_void,
    pub mask_bm: i32,
    pub background_bm: i32,
    pub mask_data: *mut core::ffi::c_void,
    pub refresh: u8,
    pub colors: *mut core::ffi::c_void,
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ui_window>() == 1384);

// start-up: computed from gr_screen_width() / gr_screen_height() by rs_startup_gameplay (data_c)
#[export_name = "loading_bar_corners"]
pub static mut loading_bar_corners: Al16<[i32; 8]> = Al16(unsafe { core::mem::zeroed() });

// BY HAND: start-up
#[export_name = "ccmd_full_party"]
pub static mut ccmd_full_party: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_dump_sound_usage"]
pub static mut ccmd_dump_sound_usage: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_add_xp"]
pub static mut ccmd_add_xp: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_Give_all_items"]
pub static mut ccmd_Give_all_items: console_command = unsafe { core::mem::zeroed() };

// start-up: camera::camera (0x478d70): fov 73.74, zoom_low 0.8, zoom_high 1.0, the GameTimer -1, the rest 0 (set_follow_flags(false, false) on zero flags leaves 0): a constant start value (data_c)
#[export_name = "game_camera"]
pub static mut game_camera: camera = camera_start();

// BY HAND: start-up
#[export_name = "ccmd_render_3d_obstacles"]
pub static mut ccmd_render_3d_obstacles: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_character"]
pub static mut ccmd_character: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_flece"]
pub static mut ccmd_flece: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_jekhar"]
pub static mut ccmd_jekhar: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_rosalind"]
pub static mut ccmd_rosalind: console_command = unsafe { core::mem::zeroed() };

// start-up; vtable: built by ui_window's C++ constructor from rs_startup_gameplay (data_c)
#[export_name = "gameplay_help_window"]
pub static mut gameplay_help_window: ui_window = unsafe { core::mem::zeroed() };


/// camera::camera (game/unnamed_camera_0x4778b0.cpp 0x478d70) on zeroed storage.
const fn camera_start() -> camera {
    let mut c: camera = unsafe { core::mem::zeroed() };
    c.fov = 73.74;
    c.zoom_low = 0.8;
    c.zoom_high = 1.0;
    c.auto_view_timer = GameTimer { value: -1 };
    c
}
