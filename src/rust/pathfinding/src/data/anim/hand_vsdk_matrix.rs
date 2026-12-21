//! The data of vsdk/matrix.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}
const _: () = assert!(core::mem::size_of::<matrix>() == 36);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct matrix43 {
    pub m: [[f32; 3]; 4],
}
const _: () = assert!(core::mem::size_of::<matrix43>() == 48);

// BY HAND: start-up
#[export_name = "identity_matrix"]
pub static mut identity_matrix: matrix = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "identity_matrix43"]
pub static mut identity_matrix43: matrix43 = unsafe { core::mem::zeroed() };

