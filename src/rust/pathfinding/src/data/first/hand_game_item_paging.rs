//! The data of game/item_paging.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mempool {
    pub destination: *mut core::ffi::c_void,
    pub size: u32,
    pub offset: u32,
    pub name: [u8; 16],
}
const _: () = assert!(core::mem::size_of::<Mempool>() == 32);

// BY HAND: start-up
#[export_name = "ip_general_mempool"]
pub static mut ip_general_mempool: Al16<[Mempool; 19]> = Al16(unsafe { core::mem::zeroed() });

