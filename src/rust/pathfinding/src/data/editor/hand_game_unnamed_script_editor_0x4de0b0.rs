//! The data of game/unnamed_script_editor_0x4de0b0.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct script_action_defaults {
    pub arg0c: i32,
    pub arg10: i32,
    pub flag14: u8,
    pub needs_nav: u8,
    pub has_params: u8,
}
const _: () = assert!(core::mem::size_of::<script_action_defaults>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RealtimeTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<RealtimeTimer>() == 4);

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
pub struct ui_state_bitmap {
    pub state: i32,
    pub bm: i32,
    pub _unk08: [u8; 12],
    pub next: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ui_state_bitmap>() == 32);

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
pub struct ui_inputbox {
    pub base_ui_gadget: ui_gadget,
    pub flags: i32,
    pub text: [u8; 256],
    pub valid_chars: [u8; 256],
    pub invalid_chars: [u8; 256],
    pub font: i32,
    pub colors: *mut core::ffi::c_void,
    pub max_length: i32,
    pub password_char: u8,
    pub _unk585: [u8; 3],
    pub v_justify: i32,
    pub margin: i32,
    pub text_y: i32,
    pub cursor_y: i32,
    pub cursor_w: i32,
    pub cursor_h: i32,
    pub bm_cursor: i32,
    pub bm_normal: i32,
    pub bm_disabled: i32,
    pub char_filter: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<ui_inputbox>() == 1528);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_container {
    pub base_ui_gadget: ui_gadget,
    pub label: [u8; 256],
    pub flags: i32,
    pub mask_bm: i32,
    pub mask_data: *mut core::ffi::c_void,
    pub font: i32,
    pub colors: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ui_container>() == 976);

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
pub struct ui_checkbox {
    pub base_ui_gadget: ui_gadget,
    pub checked: u8,
    pub _unk275: [u8; 3],
    pub box_w: i32,
    pub box_h: i32,
    pub label: [u8; 256],
    pub font: i32,
    pub label_x: i32,
    pub label_y: i32,
    pub state: i32,
    pub colors: *mut core::ffi::c_void,
    pub bm_unchecked: i32,
    pub bm_checked: i32,
    pub bm_pressed: i32,
    pub bm_disabled: i32,
}
const _: () = assert!(core::mem::size_of::<ui_checkbox>() == 1000);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ui_radio_button {
    pub base_ui_checkbox: ui_checkbox,
}
const _: () = assert!(core::mem::size_of::<ui_radio_button>() == 1000);

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct NoRlsAllocPool(pub [u8; 48]);   // C++ bitfield: kept as bytes
const _: () = assert!(core::mem::size_of::<NoRlsAllocPool>() == 48);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// start-up (helper_b, 2026-12-21): the constructor's 33 records as the start value (script_action_names order; rs_startup_script_editor
// stores them only without this group)
#[export_name = "script_action_default_table"]
#[rustfmt::skip]
pub static mut script_action_default_table: Al16<[script_action_defaults; 33]> = Al16([
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 50, arg10: 0, flag14: 1, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 50, arg10: 10, flag14: 1, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 1 },
    script_action_defaults { arg0c: -1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 1 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 5, arg10: 0, flag14: 0, needs_nav: 0, has_params: 1 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 1 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 5, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 1 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 1, has_params: 0 },
    script_action_defaults { arg0c: -1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 1 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: -1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 1 },
    script_action_defaults { arg0c: 0, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: -1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
    script_action_defaults { arg0c: 1, arg10: 0, flag14: 0, needs_nav: 0, has_params: 0 },
]);

// start-up (helper_b, 2026-12-21): RealtimeTimer::RealtimeTimer's -1 as the start value (rs_startup_script_editor stores it only without this group)
#[export_name = "script_editor_status_timer"]
pub static mut script_editor_status_timer: RealtimeTimer = RealtimeTimer { value: -1 };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_window"]
pub static mut script_editor_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_pause_button"]
pub static mut script_editor_pause_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_cutscene_button"]
pub static mut script_editor_cutscene_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_prev_button"]
pub static mut script_editor_prev_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_next_button"]
pub static mut script_editor_next_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_pos_button"]
pub static mut script_editor_pos_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ori_button"]
pub static mut script_editor_ori_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_y_button"]
pub static mut script_editor_y_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_mode_button"]
pub static mut script_editor_mode_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_new_button"]
pub static mut script_editor_new_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_delete_button"]
pub static mut script_editor_delete_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_name_inputbox"]
pub static mut script_editor_name_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_selection_panel"]
pub static mut script_editor_selection_panel: ui_container = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_action_listbox"]
pub static mut script_editor_action_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_append_action_button"]
pub static mut script_editor_append_action_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_insert_action_button"]
pub static mut script_editor_insert_action_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_delete_action_button"]
pub static mut script_editor_delete_action_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_action_up_button"]
pub static mut script_editor_action_up_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_action_down_button"]
pub static mut script_editor_action_down_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_change_button"]
pub static mut script_editor_change_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_edit_button"]
pub static mut script_editor_edit_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_new_window"]
pub static mut script_editor_new_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_new_listbox"]
pub static mut script_editor_new_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_new_ok_button"]
pub static mut script_editor_new_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_new_cancel_button"]
pub static mut script_editor_new_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_action_window"]
pub static mut script_editor_action_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_action_type_listbox"]
pub static mut script_editor_action_type_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_action_ok_button"]
pub static mut script_editor_action_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_action_cancel_button"]
pub static mut script_editor_action_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_button"]
pub static mut script_editor_save_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_button"]
pub static mut script_editor_load_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_time_back_button"]
pub static mut script_editor_time_back_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_window"]
pub static mut script_editor_save_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_name_label"]
pub static mut script_editor_save_name_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_filename_label"]
pub static mut script_editor_save_filename_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_name_inputbox"]
pub static mut script_editor_save_name_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_filename_inputbox"]
pub static mut script_editor_save_filename_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_kind_container"]
pub static mut script_editor_save_kind_container: ui_container = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_level_radio"]
pub static mut script_editor_save_level_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_cutscene_radio"]
pub static mut script_editor_save_cutscene_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_ok_button"]
pub static mut script_editor_save_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_save_cancel_button"]
pub static mut script_editor_save_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_window"]
pub static mut script_editor_load_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_name_inputbox"]
pub static mut script_editor_load_name_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_listbox"]
pub static mut script_editor_load_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_kind_container"]
pub static mut script_editor_load_kind_container: ui_container = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_level_radio"]
pub static mut script_editor_load_level_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_cutscene_radio"]
pub static mut script_editor_load_cutscene_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_ok_button"]
pub static mut script_editor_load_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_load_cancel_button"]
pub static mut script_editor_load_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_window"]
pub static mut script_editor_ambient_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_name_inputbox"]
pub static mut script_editor_ambient_name_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_listbox"]
pub static mut script_editor_ambient_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_min_range_label"]
pub static mut script_editor_ambient_min_range_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_volume_label"]
pub static mut script_editor_ambient_volume_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_rolloff_label"]
pub static mut script_editor_ambient_rolloff_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_loop_delay_label"]
pub static mut script_editor_ambient_loop_delay_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_min_range_inputbox"]
pub static mut script_editor_ambient_min_range_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_volume_inputbox"]
pub static mut script_editor_ambient_volume_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_rolloff_inputbox"]
pub static mut script_editor_ambient_rolloff_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_loop_delay_inputbox"]
pub static mut script_editor_ambient_loop_delay_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_ok_button"]
pub static mut script_editor_ambient_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_ambient_cancel_button"]
pub static mut script_editor_ambient_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_choice_window"]
pub static mut script_editor_choice_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_choice_ok_button"]
pub static mut script_editor_choice_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_choice_cancel_button"]
pub static mut script_editor_choice_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_choice_listbox"]
pub static mut script_editor_choice_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_window"]
pub static mut script_editor_door_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_sound_container"]
pub static mut script_editor_door_sound_container: ui_container = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_opening_radio"]
pub static mut script_editor_door_opening_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_closing_radio"]
pub static mut script_editor_door_closing_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_locked_checkbox"]
pub static mut script_editor_door_locked_checkbox: ui_checkbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_skill_label"]
pub static mut script_editor_door_skill_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_percent_label"]
pub static mut script_editor_door_percent_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_min_range_label"]
pub static mut script_editor_door_min_range_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_volume_label"]
pub static mut script_editor_door_volume_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_rolloff_label"]
pub static mut script_editor_door_rolloff_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_sound_inputbox"]
pub static mut script_editor_door_sound_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_skill_inputbox"]
pub static mut script_editor_door_skill_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_key_inputbox"]
pub static mut script_editor_door_key_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_open_min_range_inputbox"]
pub static mut script_editor_door_open_min_range_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_open_volume_inputbox"]
pub static mut script_editor_door_open_volume_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_open_rolloff_inputbox"]
pub static mut script_editor_door_open_rolloff_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_close_min_range_inputbox"]
pub static mut script_editor_door_close_min_range_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_close_volume_inputbox"]
pub static mut script_editor_door_close_volume_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_close_rolloff_inputbox"]
pub static mut script_editor_door_close_rolloff_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_open_sound_listbox"]
pub static mut script_editor_door_open_sound_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_close_sound_listbox"]
pub static mut script_editor_door_close_sound_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_key_listbox"]
pub static mut script_editor_door_key_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_ok_button"]
pub static mut script_editor_door_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_cancel_button"]
pub static mut script_editor_door_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_window"]
pub static mut script_editor_door_lock_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_name_inputbox"]
pub static mut script_editor_door_lock_name_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_item_inputbox"]
pub static mut script_editor_door_lock_item_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_give_checkbox"]
pub static mut script_editor_door_lock_give_checkbox: ui_checkbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_ok_button"]
pub static mut script_editor_door_lock_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_remove_button"]
pub static mut script_editor_door_lock_remove_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_unused_button"]
pub static mut script_editor_door_lock_unused_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_item_listbox"]
pub static mut script_editor_door_lock_item_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_door_lock_value_inputbox"]
pub static mut script_editor_door_lock_value_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_window"]
pub static mut script_editor_creature_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_team_label"]
pub static mut script_editor_creature_team_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_level_label"]
pub static mut script_editor_creature_level_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_info_label"]
pub static mut script_editor_creature_info_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_team_container"]
pub static mut script_editor_creature_team_container: ui_container = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_friendly_radio"]
pub static mut script_editor_creature_friendly_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_neutral_radio"]
pub static mut script_editor_creature_neutral_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_hostile_radio"]
pub static mut script_editor_creature_hostile_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_evil_radio"]
pub static mut script_editor_creature_evil_radio: ui_radio_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_level_inputbox"]
pub static mut script_editor_creature_level_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_ok_button"]
pub static mut script_editor_creature_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_creature_cancel_button"]
pub static mut script_editor_creature_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_level_item_window"]
pub static mut script_editor_level_item_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_level_item_name_inputbox"]
pub static mut script_editor_level_item_name_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_level_item_count_inputbox"]
pub static mut script_editor_level_item_count_inputbox: ui_inputbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_level_item_listbox"]
pub static mut script_editor_level_item_listbox: ui_listbox = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_level_item_count_label"]
pub static mut script_editor_level_item_count_label: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_level_item_ok_button"]
pub static mut script_editor_level_item_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_level_item_cancel_button"]
pub static mut script_editor_level_item_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_params_window"]
pub static mut script_editor_params_window: ui_window = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_params_title"]
pub static mut script_editor_params_title: ui_static = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_param_labels"]
pub static mut script_editor_param_labels: Al16<[ui_static; 5]> = Al16(unsafe { core::mem::zeroed() });

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_param_inputboxes"]
pub static mut script_editor_param_inputboxes: Al16<[ui_inputbox; 5]> = Al16(unsafe { core::mem::zeroed() });

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_params_ok_button"]
pub static mut script_editor_params_ok_button: ui_button = unsafe { core::mem::zeroed() };

// start-up, vtable (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_params_cancel_button"]
pub static mut script_editor_params_cancel_button: ui_button = unsafe { core::mem::zeroed() };

// start-up (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "script_editor_alloc_pool"]
pub static mut script_editor_alloc_pool: NoRlsAllocPool = unsafe { core::mem::zeroed() };

// start-up (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "ccmd_remove_nav"]
pub static mut ccmd_remove_nav: console_command = unsafe { core::mem::zeroed() };

// start-up (helper_b, 2026-12-21): zero here; built in place by its C++ constructor, from rs_startup_script_editor (startup/script_editor.rs)
#[export_name = "ccmd_render_s3d_navpoints"]
pub static mut ccmd_render_s3d_navpoints: console_command = unsafe { core::mem::zeroed() };

