//! Round 6 of the parallel Rust port (2026-12-16): the Wolong, Liangshan and Jade Temple level scripts, five units of
//! game/: level_script_wolong.cpp (0x4fe8f0-0x4feb4d), level_script_wolong2.cpp (0x4f1950-0x4f224d),
//! level_script_wolong_caverns.cpp (0x4f66c0-0x4f7210), level_script_liangshan.cpp (0x4f4930-0x4f5661) and
//! level_script_jadetemple.cpp (0x4effe0-0x4f0d70). Notes and the function ledger: src/rust/notes/ls_wolong.md.
//!
//! One file per level under ls_wolong/ (wolong.rs, wolong2.rs, caverns.rs, liangshan.rs, jadetemple.rs). Each
//! `rs_ls_wolong_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD):
//! - every call out of the units goes through an `extern "C"` shim `rs_ls_wolong_cb_*` (modern/rust_ls_wolong.cpp), in
//!   the C++'s order, with the C++'s arguments; `_stricmp`, `_strnicmp`, `strlen` and `strcpy` are the C runtime's;
//! - the units' globals stay C++'s and are reached by their plain names (Itanium does not mangle globals), as are
//!   cur_level_index, game_flags, level_music and level_script_event_active. The function-local static timer of
//!   ls_wolongcaverns_demilich_sequence is the glue's `rs_ls_wolong_wc_demilich_timer` in the Rust builds;
//! - the one float test of the units, a character within r of a trap point (the spear traps and the poison mist), is
//!   `vector3 d = c->pos - p; d.len_sq() < r * r`. clang (x64, read in the IR and the object on 2026-12-16) subtracts
//!   in float (subss), squares and sums in double, rounds the sum to float at len_sq's return (fptrunc) and compares
//!   it with the float constant. The object shows no cvtsd2ss: LLVM folds "(float)s < 9.0f" into "s < 9 - 2^-21" in
//!   double (the midpoint below 9.0f, which rounds to the even 9.0f), the same test. The Rust rounds the sum to f32 and
//!   compares (`maths::within`); `--cfg lsw_naive` (the difftest's negative control only) compares the double sum
//!   unrounded, the reading of the object without the fold (it was this port's first version, caught by the test);
//! - unchecked results stay unchecked: party_add_member's Player, script_object_find_character's Character (Pijian's
//!   resurrect) and cur_character are passed on as the C++ passes them (a NULL crashes in the shim, as in the C++);
//!   the dragon-scale block forms `&item_types[type]` before testing `type >= 0`, as the C++ does (D13203).
//!
//! The scripts change the world (flags, NPCs, cutscenes, triggers, sounds, effects, the party), so every function is
//! trace-only in the check build (the C++ runs alone); the out-of-game trace test (tools/rust-ls_wolong-difftest.mjs)
//! compares them on logging mocks. `cargo test` builds only `maths` and its tests: the game part refers to C++
//! globals and shims a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]
#![allow(unexpected_cfgs)]

/// The float arithmetic of the units, as the 64-bit build evaluates it.
pub mod maths {
    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Debug, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }

    /// `vector3 d = a - b; d.len_sq() < r2`: the differences in float (subss), the squares and the sum
    /// `(dx*dx + dy*dy) + dz*dz` in double, the sum rounded to float (len_sq's return), then compared with r2.
    #[inline(always)]
    pub fn within(a: vector3, b: vector3, r2: f64) -> bool {
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        let dz = a.z - b.z;
        let s = (dx as f64 * dx as f64 + dy as f64 * dy as f64) + dz as f64 * dz as f64;
        if cfg!(lsw_naive) {
            return s < r2;
        }
        ((s as f32) as f64) < r2
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        fn v(x: f32, y: f32, z: f32) -> vector3 {
            vector3 { x, y, z }
        }
        #[test]
        fn within_rounds_the_sum() {
            assert!(within(v(0.0, 0.0, 0.0), v(2.9, 0.0, 0.0), 9.0));
            assert!(!within(v(3.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 9.0));
            // dx = 3 - 2^-22, dy = 2^-10: the double sum is 9 - 2.4e-7, which rounds to 9.0 in float.
            let dx = f32::from_bits(3.0f32.to_bits() - 1);
            let dy = 1.0f32 / 1024.0;
            let s = dx as f64 * dx as f64 + dy as f64 * dy as f64;
            assert!(s < 9.0 && (s as f32) == 9.0);
            assert!(!within(v(dx, dy, 0.0), v(0.0, 0.0, 0.0), 9.0));
            // the folded form clang emits: s < 9 - 2^-21 in double
            let mid = f64::from_bits(0x4021_ffff_f000_0000);
            assert_eq!(mid, 9.0 - 1.0 / 2097152.0);
            assert!(!(s < mid));
            // just below the midpoint the sum rounds down to the float below 9
            let below = f64::from_bits(mid.to_bits() - 1);
            assert!((below as f32) < 9.0);
        }
    }
}

/// A NUL-terminated literal as `*const c_char`.
#[cfg(not(test))]
macro_rules! s {
    ($l:literal) => {
        concat!($l, "\0").as_ptr() as *const core::ffi::c_char
    };
}

#[cfg(not(test))]
#[path = "ls_wolong/ffi.rs"]
pub mod ffi;
#[cfg(not(test))]
pub use ffi::*;

#[cfg(not(test))]
rs_counters!(rs_ls_wolong_counters, LsWolongCounters, C_COUNT);

#[cfg(not(test))]
#[path = "ls_wolong/wolong.rs"]
pub mod wolong;
#[cfg(not(test))]
#[path = "ls_wolong/wolong2.rs"]
pub mod wolong2;
#[cfg(not(test))]
#[path = "ls_wolong/caverns.rs"]
pub mod caverns;
#[cfg(not(test))]
#[path = "ls_wolong/liangshan.rs"]
pub mod liangshan;
#[cfg(not(test))]
#[path = "ls_wolong/jadetemple.rs"]
pub mod jadetemple;
