//! The data of vsdk/unnamed_snd_0x5204c0.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmdLineParam {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub name: *mut core::ffi::c_void,
    pub help: *mut core::ffi::c_void,
    pub arg: *mut core::ffi::c_void,
    pub name_found: u8,
    pub has_argument: u8,
}
const _: () = assert!(core::mem::size_of::<CmdLineParam>() == 48);

// BY HAND: start-up
#[export_name = "cmdline_param_nosound"]
pub static mut cmdline_param_nosound: CmdLineParam = unsafe { core::mem::zeroed() };

