//! The data of game/new_tutorial.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

extern "C" {
    #[link_name = "rs_side_screens_tutorial_cond_basic_controls"] fn x_tutorial_cond_basic_controls();
    #[link_name = "rs_side_screens_tutorial_cond_combat_part1"] fn x_tutorial_cond_combat_part1();
    #[link_name = "rs_side_screens_tutorial_cond_combat_part2"] fn x_tutorial_cond_combat_part2();
    #[link_name = "rs_side_screens_tutorial_cond_sewer_flece"] fn x_tutorial_cond_sewer_flece();
    #[link_name = "rs_side_screens_tutorial_cond_ring"] fn x_tutorial_cond_ring();
}

extern "C" {
    #[link_name = "localize_strings"] static x_localize_strings: u8;
}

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
pub struct tutorial_str_ref {
    pub s: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<tutorial_str_ref>() == 8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tutorial_entry {
    pub cond: Option<unsafe extern "C" fn()>,
    pub pages: *mut core::ffi::c_void,
    pub num_pages: i32,
    pub level: i32,
    pub script: i32,
    pub screen: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
}
const _: () = assert!(core::mem::size_of::<tutorial_entry>() == 48);

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/tutorial.rs (the unit's start-up slot).
#[export_name = "ccmd_Ignore_tutorial"]
pub static mut ccmd_Ignore_tutorial: console_command = unsafe { core::mem::zeroed() };

// By hand (data_a, 2026-12-21; start-up): constant start value: XSTR(text, id) is a reference to localize_strings[id] (the slot's address), as the tool wrote it.
#[export_name = "tutorial_controls_pages"]
pub static mut tutorial_controls_pages: Al16<[tutorial_str_ref; 4]> = Al16([tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7304) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7320) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7328) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7336) }]);

// By hand (data_a, 2026-12-21; start-up): constant start value: XSTR(text, id) is a reference to localize_strings[id] (the slot's address), as the tool wrote it.
#[export_name = "tutorial_combat1_pages"]
pub static mut tutorial_combat1_pages: Al16<[tutorial_str_ref; 4]> = Al16([tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7344) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7360) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7368) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7376) }]);

// By hand (data_a, 2026-12-21; start-up): constant start value: XSTR(text, id) is a reference to localize_strings[id] (the slot's address), as the tool wrote it.
#[export_name = "tutorial_combat2_pages"]
pub static mut tutorial_combat2_pages: Al16<[tutorial_str_ref; 2]> = Al16([tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7384) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7392) }]);

// By hand (data_a, 2026-12-21; start-up): constant start value: XSTR(text, id) is a reference to localize_strings[id] (the slot's address), as the tool wrote it.
#[export_name = "tutorial_sewer_flece_pages"]
pub static mut tutorial_sewer_flece_pages: Al16<[tutorial_str_ref; 3]> = Al16([tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7400) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7408) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7416) }]);

// By hand (data_a, 2026-12-21; start-up): constant start value: XSTR(text, id) is a reference to localize_strings[id] (the slot's address), as the tool wrote it.
#[export_name = "tutorial_ring_pages"]
pub static mut tutorial_ring_pages: Al16<[tutorial_str_ref; 4]> = Al16([tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7424) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7432) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7440) }, tutorial_str_ref { s: (&raw const x_localize_strings as *mut core::ffi::c_void).wrapping_byte_add(7448) }]);

// By hand (data_a, 2026-12-21; start-up): constant start value, as the tool wrote it (start-up only because the C++ statement shares its guard with tutorial_entries' sources).
#[export_name = "tutorial_box_width"]
pub static mut tutorial_box_width: [i32; 3] = [480, 600, 768];

// By hand (data_a, 2026-12-21; start-up): constant start value, as the tool wrote it (start-up only because the C++ statement shares its guard with tutorial_entries' sources).
#[export_name = "tutorial_box_pos"]
pub static mut tutorial_box_pos: Al16<[[[i32; 2]; 5]; 3]> = Al16([[[60, 60], [60, 200], [60, 60], [60, 60], [60, 60]], [[75, 75], [75, 250], [75, 75], [75, 75], [75, 75]], [[96, 96], [96, 320], [96, 96], [96, 96], [96, 96]]]);

// By hand (data_a, 2026-12-21; start-up): constant start value: the C++ initialiser reads tutorial_box_pos / tutorial_box_width at resolution_index, which is 0 before WinMain (game/summoner.cpp).
#[export_name = "tutorial_entries"]
pub static mut tutorial_entries: Al16<[tutorial_entry; 5]> = Al16([tutorial_entry { cond: Some(x_tutorial_cond_basic_controls), pages: &raw mut tutorial_controls_pages as *mut core::ffi::c_void, num_pages: 4, level: 3, script: 0, screen: 0, x: 60, y: 60, w: 480 },
    tutorial_entry { cond: Some(x_tutorial_cond_combat_part1), pages: &raw mut tutorial_combat1_pages as *mut core::ffi::c_void, num_pages: 4, level: 3, script: 0, screen: 0, x: 60, y: 200, w: 480 },
    tutorial_entry { cond: Some(x_tutorial_cond_combat_part2), pages: &raw mut tutorial_combat2_pages as *mut core::ffi::c_void, num_pages: 2, level: 3, script: 0, screen: 0, x: 60, y: 60, w: 480 },
    tutorial_entry { cond: Some(x_tutorial_cond_sewer_flece), pages: &raw mut tutorial_sewer_flece_pages as *mut core::ffi::c_void, num_pages: 3, level: 9, script: 0, screen: 0, x: 60, y: 60, w: 480 },
    tutorial_entry { cond: Some(x_tutorial_cond_ring), pages: &raw mut tutorial_ring_pages as *mut core::ffi::c_void, num_pages: 4, level: 24, script: 0, screen: 0, x: 60, y: 60, w: 480 }]);

