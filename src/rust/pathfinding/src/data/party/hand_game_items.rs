//! The data of game/items.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct NoRlsAllocPool(pub [u8; 48]);   // C++ bitfield: kept as bytes
const _: () = assert!(core::mem::size_of::<NoRlsAllocPool>() == 48);

// start-up: NoRlsAllocPool::NoRlsAllocPool stores only zeros (start, blocks, the two bits, last_allocation): the zero start value is it (data_c)
#[export_name = "items_alloc_pool"]
pub static mut items_alloc_pool: NoRlsAllocPool = unsafe { core::mem::zeroed() };

