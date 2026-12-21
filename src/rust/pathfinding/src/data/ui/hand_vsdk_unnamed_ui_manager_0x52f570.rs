//! The data of vsdk/unnamed_ui_manager_0x52f570.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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

// BY HAND: start-up
#[export_name = "ui_tooltip_timer"]
pub static mut ui_tooltip_timer: RealtimeTimer = unsafe { core::mem::zeroed() };

// BY HAND: start-up; vtable
#[export_name = "ui_window_sentinel"]
pub static mut ui_window_sentinel: ui_window = unsafe { core::mem::zeroed() };

