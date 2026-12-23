//! Round 14 of the Rust port, stage 2 (2026-12-22): the features of the fixed and experimental builds in Rust, the host lane
//! "features" (RUST_HOST_FEATURES, cargo feature `host_features`). Notes: src/rust/notes/features_host.md.
//!
//! Host code (no Sum.exe original): src/decomp/experimental/ except controller.cpp (the keys lane) and repro.cpp (traces_b). The
//! reference is the C++ of each file, which stays compiled whole as `cpp_<name>` (experimental.h's EXP_CPP). This module defines
//! the public names the game's C++ and the other Rust modules call (by their C++ names: `#[export_name]`) and the shared data;
//! each entry point asks `[Debug] RustHost` (`host_cpp()`): 0 calls the C++ through the glue's table (`sys::ft_cpp`), 1 runs the
//! Rust. Under `--retire host_features` the table is all NULL and the switch reads 1.
//!
//! - `config`: summonerfix.ini and experimental.log (exp_config.cpp);
//! - `gameopts`, `levelreverb`, `cheats`, `widescreen`, `hires`, `autosave`, `display`: one per file;
//! - `hooks`: exp_frame_begin / exp_frame_end / exp_level_loaded (exp_hooks.cpp);
//! - `pure`: the arithmetic and decisions the difftest checks (tools/rust-features-difftest.mjs).
//!
//! `[Debug] RustFeaturesFault=1..3` (test only) plants a fault in the Rust: 1 the widescreen wrappers' bitmap call one pixel to the
//! right (the forwarding only), 2 the autosave's slot number in its description one higher, 3 the experience multiplier truncates
//! instead of rounding. Each must show in the witnesses (the notes).
#![allow(clippy::missing_safety_doc)]

pub mod pure;

#[cfg(not(test))]
#[macro_use]
pub mod sys;
#[cfg(not(test))]
pub mod config;
#[cfg(not(test))]
pub mod gameopts;
#[cfg(not(test))]
pub mod levelreverb;
#[cfg(not(test))]
pub mod cheats;
#[cfg(not(test))]
pub mod widescreen;
#[cfg(not(test))]
pub mod hires;
#[cfg(not(test))]
pub mod autosave;
#[cfg(not(test))]
pub mod display;
#[cfg(not(test))]
pub mod hooks;

#[cfg(not(test))]
pub use imp::*;

#[cfg(not(test))]
mod imp {
    use super::sys::*;
    use core::ffi::c_int;

    static mut TABLE_OK: c_int = -1;
    static mut FAULT: c_int = -1;

    /// The glue's table and constants match this side (checked once). A mismatch is a build error in practice; here the Rust then
    /// runs (the C++ table is not used) and the log says so.
    unsafe fn table_ok() -> bool {
        if TABLE_OK < 0 {
            TABLE_OK = (ft_cpp.count == FT_CPP_COUNT && ft_consts[K_END] == K_END_MARK
                && ft_consts[K_SIZEOF_EAX] == core::mem::size_of::<EaxListenerProps>() as i64
                && ft_consts[K_MAX_BITMAPS] == super::hires::MAX_BITMAPS as i64) as c_int;
        }
        TABLE_OK == 1
    }

    /// [Debug] RustHost=0: the C++ reference runs (the glue's switch; never under --retire host_features, where the table is NULL).
    #[inline]
    pub unsafe fn host_cpp() -> bool {
        ft_host() == 0 && table_ok()
    }

    /// [Debug] RustFeaturesFault (0 none, 1..3 a planted fault), read once through the Rust's own ini reader. Not logged into
    /// experimental.log, which the witnesses compare (the fault must show in the game's traces).
    pub unsafe fn fault() -> c_int {
        if FAULT < 0 {
            FAULT = 0;
            let f = super::config::ini_int(cs!("Debug"), cs!("RustFeaturesFault"), 0);
            FAULT = if (1..=3).contains(&f) { f } else { 0 };
        }
        FAULT
    }
}
