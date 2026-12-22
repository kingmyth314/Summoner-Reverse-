//! The data of vsdk/character.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ca_character {
    pub name: [u8; 68],
    pub flags: i32,
    pub num_anims: i32,
    pub saved_num_anims: i32,
    pub _unk050: i32,
    pub skeletons: [*mut core::ffi::c_void; 100],
    pub mesh: *mut core::ffi::c_void,
    pub lods: [*mut core::ffi::c_void; 2],
    pub _unk1f0: i32,
    pub pool: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ca_character>() == 928);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ca_character_holder {
    pub c: ca_character,
}
const _: () = assert!(core::mem::size_of::<ca_character_holder>() == 928);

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

// start-up: ca_character::ca_character (0x540950) is empty, its members' constructors store nothing: the zero start value is it (data_c)
#[export_name = "ca_characters"]
pub static mut ca_characters: Al16<[ca_character; 200]> = Al16(unsafe { core::mem::zeroed() });

// start-up: the implicit ca_character_holder constructor (one ca_character): the zero start value is it (data_c)
#[export_name = "ca_character_2ee22f8"]
pub static mut ca_character_2ee22f8: ca_character_holder = unsafe { core::mem::zeroed() };

// start-up: StringPool::StringPool() stores only zeros: the zero start value is it (data_c)
#[export_name = "ca_string_pool"]
pub static mut ca_string_pool: StringPool = unsafe { core::mem::zeroed() };

