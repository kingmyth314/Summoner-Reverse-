//! The data of game/level_scripts.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct savegame_section {
    pub data: *mut core::ffi::c_void,
    pub size: i32,
}
const _: () = assert!(core::mem::size_of::<savegame_section>() == 16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct savegame_level_data {
    pub data: *mut core::ffi::c_void,
    pub num_flags: u32,
    pub num_bits: u32,
    pub num_ints: i32,
    pub num_floats: i32,
    pub size: i32,
}
const _: () = assert!(core::mem::size_of::<savegame_level_data>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct savegame {
    pub buffer: *mut core::ffi::c_void,
    pub buffer_size: i32,
    pub used: i32,
    pub header: savegame_section,
    pub thumbnail: savegame_section,
    pub visit_counts: *mut core::ffi::c_void,
    pub levels: [savegame_level_data; 51],
    pub conversation_data: *mut core::ffi::c_void,
    pub conversations: [[savegame_section; 7]; 51],
    pub items: savegame_section,
    pub inventory: savegame_section,
    pub living: savegame_section,
    pub camera: savegame_section,
    pub item_objects: savegame_section,
    pub quest_flags: savegame_section,
    pub level_item_hashes: savegame_section,
    pub two_stage: savegame_section,
    pub map_labels: savegame_section,
    pub hot_buttons: savegame_section,
    pub pending_load: [u8; 128],
    pub pending_slot: i32,
}
const _: () = assert!(core::mem::size_of::<savegame>() == 7704);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct anon_11a93(pub [u8; 8]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_11a93>() == 8);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_11ab9(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_11ab9>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct script_action {
    pub type_: i32,
    pub f1: anon_11a93,
    pub f2: anon_11ab9,
    pub arg0c: i32,
    pub arg10: i32,
    pub flag14: u8,
    pub _pad15: [u8; 3],
}
const _: () = assert!(core::mem::size_of::<script_action>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct script_object {
    pub end_mode: i32,
    pub actions: [script_action; 54],
    pub path: *mut core::ffi::c_void,
    pub timer: GameTimer,
    pub num_actions: i32,
    pub cur_action: i32,
    pub handle: i32,
    pub suspended: u8,
    pub hidden: u8,
    pub _pad52a: [u8; 2],
    pub trigger_level: i32,
    pub trigger: [u8; 32],
}
const _: () = assert!(core::mem::size_of::<script_object>() == 1800);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPool {
    pub pool: *mut core::ffi::c_void,
    pub allocated: u8,
    pub max_length: i32,
    pub length: i32,
    pub count: i32,
}
const _: () = assert!(core::mem::size_of::<StringPool>() == 24);

/// script_objects's start value: what its constructor leaves (each GameTimer's value -1, the rest zero).
const fn start_script_objects() -> Al16<[script_object; 200]> {
    let mut v: Al16<[script_object; 200]> = unsafe { core::mem::zeroed() };
    let mut i0 = 0;
    while i0 < 200 {
        v.0[i0].timer.value = -1;
        i0 += 1;
    }
    v
}

// The three pools' buffers (level_scripts.cpp, external names: C++ or, with levels_auto, this group's generated Rust).
extern "C" {
    static mut events_string_buffer: [u8; 0x8400];
    static mut level_script_string_buffer: [u8; 0x5000];
    static mut script_filenames_string_buffer: [u8; 0x800];
}

/// `StringPool(pool, max_length, false)` (vsdk/stringpool.cpp 0x544de0 -> Init): pool, allocated false, max_length, length 0; count is
/// not written (zero in .bss).
const fn string_pool(pool: *mut core::ffi::c_void, max_length: i32) -> StringPool {
    StringPool { pool, allocated: 0, max_length, length: 0, count: 0 }
}

// BY HAND: start-up; done (data_b, 2026-12-21): zero: savegame() stores only NULLs and zeros
#[export_name = "savegame_state"]
pub static mut savegame_state: savegame = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts (startup/level_scripts.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_Preparse_scripts"]
pub static mut ccmd_Preparse_scripts: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): its constructor's stores are its start value
#[export_name = "script_objects"]
pub static mut script_objects: Al16<[script_object; 200]> = start_script_objects();

// BY HAND: start-up; done (data_b, 2026-12-21): StringPool(buffer, size, false) as its start value
#[export_name = "events_string_pool"]
pub static mut events_string_pool: StringPool = string_pool(&raw mut events_string_buffer as *mut core::ffi::c_void, 0x8400);   // StringPool events_string_pool(events_string_buffer, 0x8400, false)

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts (startup/level_scripts.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_gamestage"]
pub static mut ccmd_gamestage: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts (startup/level_scripts.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_savegame"]
pub static mut ccmd_savegame: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts (startup/level_scripts.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_loadgame"]
pub static mut ccmd_loadgame: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): StringPool(buffer, size, false) as its start value
#[export_name = "level_script_stringpool"]
pub static mut level_script_stringpool: StringPool = string_pool(&raw mut level_script_string_buffer as *mut core::ffi::c_void, 0x5000);   // StringPool level_script_stringpool(level_script_string_buffer, 0x5000, false)

// BY HAND: start-up; done (data_b, 2026-12-21): StringPool(buffer, size, false) as its start value
#[export_name = "script_filenames_string_pool"]
pub static mut script_filenames_string_pool: StringPool = string_pool(&raw mut script_filenames_string_buffer as *mut core::ffi::c_void, 0x800);   // StringPool script_filenames_string_pool(script_filenames_string_buffer, 0x800, false)

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts (startup/level_scripts.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_door_open"]
pub static mut ccmd_door_open: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts (startup/level_scripts.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_door_close"]
pub static mut ccmd_door_close: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up; done (data_b, 2026-12-21): zero here; rs_startup_level_scripts (startup/level_scripts.rs) runs its constructor from the unit's slot
#[export_name = "ccmd_door_toggle"]
pub static mut ccmd_door_toggle: console_command = unsafe { core::mem::zeroed() };

