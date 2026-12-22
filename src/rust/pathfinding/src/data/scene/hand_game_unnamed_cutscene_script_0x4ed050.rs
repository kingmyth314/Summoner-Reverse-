//! The data of game/unnamed_cutscene_script_0x4ed050.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct anon_85c3(pub [u8; 8]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_85c3>() == 8);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_85e9(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_85e9>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct script_action {
    pub type_: i32,
    pub f1: anon_85c3,
    pub f2: anon_85e9,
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

// start-up: the implicit script_object constructor runs GameTimer::GameTimer on each timer (-1): a constant start value (data_c)
#[export_name = "cutscene_script_objects"]
pub static mut cutscene_script_objects: Al16<[script_object; 32]> = Al16(script_objects_start());

// start-up: StringPool::StringPool(pool, max, false) = Init (pool, max_length, allocated false, length 0; count stays 0): a constant start value (data_c)
#[export_name = "cutscene_script_stringpool"]
pub static mut cutscene_script_stringpool: StringPool = StringPool { pool: (&raw mut cutscene_script_string_buffer) as *mut core::ffi::c_void, allocated: 0, max_length: 0x2800, length: 0, count: 0 };

extern "C" {
    static mut cutscene_script_string_buffer: [u8; 0x2800];
}

const fn script_objects_start() -> [script_object; 32] {
    let mut a: [script_object; 32] = unsafe { core::mem::zeroed() };
    let mut i = 0;
    while i < 32 {
        a[i].timer = GameTimer { value: -1 };
        i += 1;
    }
    a
}
