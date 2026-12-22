//! The data of game/conversation.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct anon_61e(pub [u8; 8]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_61e>() == 8);

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct anon_64b(pub [u8; 8]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_64b>() == 8);

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct NoRlsAllocPool(pub [u8; 48]);   // C++ bitfield: kept as bytes
const _: () = assert!(core::mem::size_of::<NoRlsAllocPool>() == 48);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct conversation_topic_entry {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub topic: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<conversation_topic_entry>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct conversation {
    pub names: [*mut core::ffi::c_void; 128],
    pub name_count: u32,
    pub f2: anon_61e,
    pub f3: anon_64b,
    pub speakers: *mut core::ffi::c_void,
    pub pool: NoRlsAllocPool,
    pub level: i32,
    pub slot: i32,
    pub journal_updated: i32,
    pub topic_list: conversation_topic_entry,
    pub free_entries: conversation_topic_entry,
    pub entries: [conversation_topic_entry; 16],
}
const _: () = assert!(core::mem::size_of::<conversation>() == 1552);

// By hand (data_a, 2026-12-21; start-up): zero here; filled before WinMain by startup/conversation.rs (the unit's start-up slot).
#[export_name = "conversation_db"]
pub static mut conversation_db: conversation = unsafe { core::mem::zeroed() };

