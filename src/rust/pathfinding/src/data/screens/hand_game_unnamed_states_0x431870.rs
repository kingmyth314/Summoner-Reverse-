//! The data of game/unnamed_states_0x431870.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_listbox_entry {
    pub _vptr_ui_listbox_entry: *mut core::ffi::c_void,
    pub dirty: u8,
    pub _unk05: [u8; 3],
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub indent: i32,
    pub wrap_indent: i32,
    pub line_spacing: i32,
    pub font: i32,
    pub num_lines: i32,
    pub text: *mut core::ffi::c_void,
    pub data: i32,
    pub colors: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ui_listbox_entry>() == 88);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_listbox {
    pub base_ui_gadget: ui_gadget,
    pub flags: i32,
    pub typeahead: [u8; 32],
    pub typeahead_len: i32,
    pub typeahead_timer: RealtimeTimer,
    pub max_content_w: i32,
    pub max_content_h: i32,
    pub content_width: i32,
    pub content_height: i32,
    pub user_selected: u8,
    pub selected: *mut core::ffi::c_void,
    pub bm_background: i32,
    pub margin: i32,
    pub v_margin: i32,
    pub hscroll: i32,
    pub vscroll: i32,
    pub entry_spacing: i32,
    pub hscroll_step: i32,
    pub entries: ui_listbox_entry,
    pub vscrollbar: *mut core::ffi::c_void,
    pub hscrollbar: *mut core::ffi::c_void,
    pub colors: *mut core::ffi::c_void,
    pub wrap_width_cb: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<ui_listbox>() == 912);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_state_bitmap {
    pub state: i32,
    pub bm: i32,
    pub _unk08: [u8; 12],
    pub next: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ui_state_bitmap>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_static {
    pub base_ui_gadget: ui_gadget,
    pub text: [u8; 256],
    pub bm_w: i32,
    pub bm_h: i32,
    pub bm_u: i32,
    pub bm_v: i32,
    pub font: i32,
    pub colors: *mut core::ffi::c_void,
    pub state_normal: ui_state_bitmap,
    pub state_disabled: ui_state_bitmap,
    pub h_justify: i32,
    pub v_justify: i32,
    pub text_x: i32,
    pub text_y: i32,
}
const _: () = assert!(core::mem::size_of::<ui_static>() == 1056);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_button {
    pub base_ui_gadget: ui_gadget,
    pub flags: i32,
    pub state: i32,
    pub text: [u8; 256],
    pub repeat_timer: RealtimeTimer,
    pub press_timer: RealtimeTimer,
    pub press_x: i32,
    pub press_y: i32,
    pub font: i32,
    pub colors: *mut core::ffi::c_void,
    pub state_normal: ui_state_bitmap,
    pub state_highlighted: ui_state_bitmap,
    pub state_pressed: ui_state_bitmap,
    pub state_disabled: ui_state_bitmap,
    pub state_drag: ui_state_bitmap,
    pub drag_type: i32,
    pub drop_types: i32,
    pub count: i32,
    pub capacity: i32,
    pub drag_amount: i32,
    pub _unk420: i32,
    pub drag_data: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ui_button>() == 1176);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "loadgame_window"]
pub static mut loadgame_window: ui_window = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "loadgame_window_unused"]
pub static mut loadgame_window_unused: ui_window = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "loadgame_level_listbox"]
pub static mut loadgame_level_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "loadgame_save_listbox"]
pub static mut loadgame_save_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "loadgame_title_static"]
pub static mut loadgame_title_static: ui_static = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "loadgame_load_button"]
pub static mut loadgame_load_button: ui_button = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up; vtable): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "loadgame_cancel_button"]
pub static mut loadgame_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/loadgame_states.rs (the unit's start-up slot).
#[export_name = "ccmd_us_open_demo"]
pub static mut ccmd_us_open_demo: console_command = unsafe { core::mem::zeroed() };

