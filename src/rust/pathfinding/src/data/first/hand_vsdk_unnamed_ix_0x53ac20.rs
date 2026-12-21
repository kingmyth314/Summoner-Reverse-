//! The data of vsdk/unnamed_ix_0x53ac20.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
const _: () = assert!(core::mem::size_of::<vector3>() == 12);

// BY HAND: optimised
#[export_name = "vsdk_unnamed_ix_0x53ac20$_ZZ21ix_linesegment_sphereP7vector3PKS_S2_S2_fE4unit"]
pub static mut _ZZ21ix_linesegment_sphereP7vector3PKS_S2_S2_fE4unit: vector3 = unsafe { core::mem::zeroed() };

// BY HAND: optimised
#[export_name = "vsdk_unnamed_ix_0x53ac20$_ZZ12ix_line_linePK5planeS1_P6ix_rayE2sq"]
pub static mut _ZZ12ix_line_linePK5planeS1_P6ix_rayE2sq: vector3 = unsafe { core::mem::zeroed() };

