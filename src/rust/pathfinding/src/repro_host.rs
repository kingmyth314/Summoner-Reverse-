//! The harness's host services in Rust (round 15 stage 1, harness, 2026-12-23; src/rust/notes/harness_r15.md), define
//! `RUST_REPRO_HOST`, cargo feature `repro_host`: what modern/repro.cpp and modern/host_trace.cpp kept in C++ after round 14.
//!
//! - `rand`: rand / srand and the accessor of the check modes and the trace, with the trace's log of callers;
//! - `clock`: `modern_repro_time` (the save screen's clock) and `modern_repro_stamp` (the dates of written files);
//! - `alloc`: `modern_alloc_note` (`[Debug] FillAlloc`, `AllocTrace`);
//! - `crash`: `[Debug] PlantCrash`;
//! - `host_trace`: `[Debug] HostTrace`.
//!
//! Until 2026-12-24 `[Debug] RustHarness` and `RustTraces` could run the C++ beside it and compare (tag rust-beside-cpp-2026-12-24).
#![allow(clippy::missing_safety_doc, non_upper_case_globals, clashing_extern_declarations)]


#[path = "repro_host/alloc.rs"]
pub mod alloc;
#[path = "repro_host/clock.rs"]
pub mod clock;
#[path = "repro_host/crash.rs"]
pub mod crash;
#[path = "repro_host/host_trace.rs"]
pub mod host_trace;
#[path = "repro_host/rand.rs"]
pub mod rand;

use super::host_api as api;

/// operator new[] (src/link/clang_support.cpp, which leaves the `--retire harness` build): the game's operator new, as VC6 compiled
/// `new[]` (docs/future/modern-port.md, rung L1).
#[export_name = "_Znay"]
pub unsafe extern "C" fn operator_new_array(n: usize) -> *mut core::ffi::c_void {
    extern "C" {
        #[link_name = "_Znwy"]
        fn operator_new(n: usize) -> *mut core::ffi::c_void;
    }
    operator_new(n)
}
