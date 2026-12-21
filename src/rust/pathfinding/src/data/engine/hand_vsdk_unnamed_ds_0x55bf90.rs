//! The data of vsdk/unnamed_ds_0x55bf90.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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
pub struct ds_channel {
    pub pdsb: *mut core::ffi::c_void,
    pub pds3db: *mut core::ffi::c_void,
    pub buffer: i32,
    pub stream: i32,
    pub signature: i32,
    pub volume: f32,
    pub group: i32,
    pub _unk1c: i32,
    pub fade_step: f32,
    pub fade_timer: RealtimeTimer,
    pub flags: u32,
}
const _: () = assert!(core::mem::size_of::<ds_channel>() == 56);

// BY HAND: start-up
#[export_name = "ds_channels"]
pub static mut ds_channels: Al16<[ds_channel; 32]> = Al16(unsafe { core::mem::zeroed() });

