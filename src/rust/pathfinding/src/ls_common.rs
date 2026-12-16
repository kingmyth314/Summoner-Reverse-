//! Round 6 of the parallel Rust port (2026-12-16): the level-script machinery, part 2: game/level_scripts_common.cpp
//! (0x4ca700-0x4ceebf: the level triggers and exits, the player starts, restart / reload / reparse, the table
//! parsers' sections, the per-frame hooks, the cutscene hook, the ambient emitters, the level containers, the script
//! helpers the ls_* units call, the guards, the avoid splines) and game/script_internal.cpp (0x4db250-0x4de0a3: the
//! #Navpoints / #Objects parsers, the navpoint lookups, the script actions and the script entry state machine).
//! Notes and the function ledger: src/rust/notes/ls_common.md.
//!
//! Each `rs_ls_common_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD), as read in the clang x64 assembly of the two
//! units (2026-12-16):
//! - vector3's inline operators round each component to float (the constructor's float arguments); `len_sq` and
//!   `dot` sum in double and round at the return; `len` is `(float)sqrt(sum)` in double. A compare of such a float
//!   with a constant (`len_sq() > 100.0f`, `dot < 0.71f`) is compiled as a compare of the unrounded double with the
//!   float's rounding boundary (100.00000381..., 0.70999994...), which is the rounded compare: the Rust rounds and
//!   compares. `len_sq() <= dist * dist` keeps `dist * dist` in double.
//! - `(int)(x * 0.1f)` with an int x: cvtsi2sd of x (no float step), mulsd with (double)0.1f, cvttsd2si (`cvtt`).
//! - level_script_init's `frand * level` is a float product; `(short)(int)(target + 0.5f)` adds in double.
//! - script_build_avoid_spline carries the 64-bit fix D27661 (round 6): `rvec.x * 20` and `rvec.x * 0.1f` unrounded
//!   in the x sums, as the original's x87 code.
//! - script_parse_navpoints carries the MODERN_BUILD rounding of the ground height (L3b); script_parse_navpoint
//!   (the cutscene one) the plain operators.
//! - Indexes and pointers the C++ uses without a check are used the same way (wrapping arithmetic on the C++'s own
//!   arrays); the out-of-range cases are counted (C_EV_*). Two places differ by design, counted: lc_find_by_hash
//!   formats into a large buffer where the C++'s 0x44-byte one would overrun, and script_parse_objects' `trigger`
//!   is "" on the +No create path, as the C++ under RUST_LS_COMMON / SETTLE_UNINIT.
//!
//! The data stays C++'s, reached by its plain names; records are read through byte offsets (defs.rs; the same numbers
//! are static_asserts in src/decomp/include/engine/rust/ls_common_rust.h). Every call out of the units goes through an
//! `extern "C"` shim `rs_ls_common_cb_*` (src/decomp/modern/rust_ls_common.cpp), except the C runtime's sprintf,
//! printf, sscanf, string functions and the compare functions. Calls between the units' ported functions are plain
//! Rust calls (counted); every external call of the C++ is made in the same order with the same arguments.
//!
//! `cargo test` builds only the arithmetic below (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The float arithmetic of the units, as the 64-bit build evaluates it.
pub mod maths {
    /// vector3::len_sq: `x * x + y * y + z * z` in double, rounded to float.
    #[inline(always)]
    pub fn len_sq(x: f32, y: f32, z: f32) -> f32 {
        let (x, y, z) = (x as f64, y as f64, z as f64);
        (x * x + y * y + z * z) as f32
    }
    /// vector3::len: `(double)(float)sqrt(x * x + y * y + z * z)` returned as float.
    #[inline(always)]
    pub fn len(x: f32, y: f32, z: f32) -> f32 {
        let (x, y, z) = (x as f64, y as f64, z as f64);
        crate::glue::sqrt_f64(x * x + y * y + z * z) as f32
    }
    /// vector3::dot: `x * v.x + y * v.y + z * v.z` in double, rounded to float.
    #[inline(always)]
    pub fn dot(a: super::V3, b: super::V3) -> f32 {
        (a.x as f64 * b.x as f64 + a.y as f64 * b.y as f64 + a.z as f64 * b.z as f64) as f32
    }
    /// A shop's buy price: `(int)(price * f)` (cvtsi2sd, mulsd with the float constant, cvttsd2si).
    #[inline(always)]
    pub fn buy_price(price: i32, f: f32) -> i32 {
        crate::glue::cvtt(price as f64 * f as f64)
    }
    /// The x of an avoid-spline end (D27661): `start + rvec.x * k` with the product unrounded.
    #[inline(always)]
    pub fn spline_x(start: f32, rvec_x: f32, k: f32, sign: f64) -> f32 {
        (start as f64 + sign * (rvec_x as f64 * k as f64)) as f32
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn len_sq_rounds_once() {
            assert_eq!(len_sq(3.0, 4.0, 0.0), 25.0);
            // 0.1^2 * 3 in double, then float: not the f32 sum of f32 squares
            let d = (0.1f32 as f64 * 0.1f32 as f64) * 3.0;
            assert_eq!(len_sq(0.1, 0.1, 0.1), d as f32);
        }
        #[test]
        fn len_is_double_sqrt() {
            assert_eq!(len(3.0, 4.0, 0.0), 5.0);
            assert_eq!(len(1.0, 1.0, 0.0), core::f64::consts::SQRT_2 as f32);
        }
        #[test]
        fn prices() {
            // (double)0.7f is 0.699999988..., so 100 * 0.7f truncates to 69
            assert_eq!(buy_price(100, 0.7), 69);
            assert_eq!(buy_price(10, 0.1), 1);
            assert_eq!(buy_price(9, 0.1), 0);
            assert_eq!(buy_price(1000, 0.7), 699);
            assert_eq!(buy_price(1000, 0.1), 100);
        }
        #[test]
        fn spline_x_unrounded() {
            // rvec.x * 0.1f has 48 significant bits: rounding it to float first can move the sum's last bit.
            let mut differ = 0;
            for i in 1..2000 {
                let r = ((i * 7919) % 1000) as f32 / 997.0;
                let s = i as f32 * 0.00137 - 1.3;
                let fixed = spline_x(s, r, 0.1, -1.0);
                let rounded = (s as f64 - (r * 0.1) as f64) as f32;
                if fixed != rounded {
                    differ += 1;
                }
            }
            assert!(differ > 0, "the test should find a case where the rounding differs");
        }
    }
}

/// A vector3 (x, y, z floats).
pub use defs_v3::V3;
mod defs_v3 {
    #[repr(C)]
    #[derive(Clone, Copy, Default, PartialEq, Debug)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
}

#[cfg(not(test))]
#[path = "ls_common/defs.rs"]
pub mod defs;
#[cfg(not(test))]
#[path = "ls_common/common.rs"]
pub mod common;
#[cfg(not(test))]
#[path = "ls_common/internal.rs"]
pub mod internal;
