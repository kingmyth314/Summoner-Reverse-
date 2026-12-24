//! The harness's host services in Rust (round 15 stage 1, harness, 2026-12-23; src/rust/notes/harness_r15.md), define
//! `RUST_REPRO_HOST`, cargo feature `repro_host`: what modern/repro.cpp and modern/host_trace.cpp kept in C++ after round 14.
//!
//! - `rand`: rand / srand and the accessor of the check modes and the trace, with the trace's log of callers;
//! - `clock`: `modern_repro_time` (the save screen's clock) and `modern_repro_stamp` (the dates of written files);
//! - `alloc`: `modern_alloc_note` (`[Debug] FillAlloc`, `AllocTrace`);
//! - `crash`: `[Debug] PlantCrash`;
//! - `host_trace`: `[Debug] HostTrace`.
//!
//! The public names are these; the C++ stays whole behind them as `cpp_*`. **The side:** `[Debug] RustHarness` for rand, the clock
//! and the crash (0 the C++, 1 this, 2 both, compared; modern/rust_harness.cpp tells it here by `rs_repro_host_side`), `[Debug]
//! RustTraces` for the two writers (0, 1, 2: the Rust file with `.rs` before the extension). Under `retired_harness` there is no
//! C++ and this side runs alone.
//!
//! **Before the side is known** (the static initialisers and WinMain's start) rand and the clock run both sides and give the
//! C++'s answer, so that whichever side is picked goes on from the same state on every thread.
//!
//! `[Debug] RustHarnessFault=1..6` (test only, this side only): 1 `srand` seeds with one more; 2 HostTrace's frame one too high; 3
//! AllocTrace's sizes one too high; 4 the fixed clock one second late; 5 (traces_b/hooks.rs) `snd_set_volume`'s volume left out of
//! the log; 6 (host_gl.rs) `glBindTexture` not given to the Rust GlTrace.
#![allow(clippy::missing_safety_doc, non_upper_case_globals, clashing_extern_declarations)]

use core::ffi::{c_char, c_int};
use core::sync::atomic::{AtomicI32, AtomicU64, Ordering};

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

/// The side: BOTH_EARLY until modern/rust_harness.cpp has read the key.
pub const CPP: i32 = 0;
pub const RUST: i32 = 1;
pub const BOTH: i32 = 2;
#[cfg(not(feature = "retired_harness"))]
const BOTH_EARLY: i32 = -1;
#[cfg(not(feature = "retired_harness"))]
static SIDE: AtomicI32 = AtomicI32::new(BOTH_EARLY);

#[inline(always)]
pub fn side() -> i32 {
    #[cfg(feature = "retired_harness")]
    {
        RUST
    }
    #[cfg(not(feature = "retired_harness"))]
    {
        SIDE.load(Ordering::Relaxed)
    }
}

/// modern/rust_harness.cpp: `[Debug] RustHarness`, once it is read (0 when the host is off).
#[cfg(not(feature = "retired_harness"))]
#[no_mangle]
pub extern "C" fn rs_repro_host_side(side: c_int) {
    SIDE.store(side, Ordering::Relaxed);
}

/// The compared calls and the differences (RustHarness=2, and every call before the side is known): rand, the clock.
pub static COMPARED: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
pub static DIFFS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
pub const K_RAND: usize = 0;
pub const K_CLOCK: usize = 1;

/// Counts a compared call; the first difference of a kind is logged.
pub unsafe fn compared(kind: usize, cpp: i64, rust: i64) {
    COMPARED[kind].fetch_add(1, Ordering::Relaxed);
    if cpp != rust && DIFFS[kind].fetch_add(1, Ordering::Relaxed) == 0 {
        let mut l = api::Text::<160>::new();
        l.s(b"rust harness: ").s(if kind == K_RAND { b"rand" } else { b"clock" }).s(b" differs: C++ ").d(cpp).s(b", Rust ").d(rust);
        api::log(l.as_ptr());
    }
}

/// modern/rust_harness.cpp's report: what was compared, in one line; 0 when nothing was.
#[no_mangle]
pub unsafe extern "C" fn rs_repro_host_report(out: *mut c_char, cap: c_int) -> c_int {
    let g = |a: &AtomicU64| a.load(Ordering::Relaxed);
    if out.is_null() || cap <= 0 || (g(&COMPARED[0]) == 0 && g(&COMPARED[1]) == 0) {
        return 0;
    }
    let mut l = api::Text::<200>::new();
    l.s(b"rand compared ").u(g(&COMPARED[0])).s(b", differences ").u(g(&DIFFS[0]));
    l.s(b"; clock compared ").u(g(&COMPARED[1])).s(b", differences ").u(g(&DIFFS[1]));
    let n = l.n.min(cap as usize - 1);
    core::ptr::copy_nonoverlapping(l.as_ptr(), out, n);
    *out.add(n) = 0;
    1
}

static FAULT: AtomicI32 = AtomicI32::new(-1);
/// `[Debug] RustHarnessFault`, 0 until the host has read its ini (read once then).
pub fn fault() -> i32 {
    let f = FAULT.load(Ordering::Relaxed);
    if f >= 0 {
        return f;
    }
    unsafe {
        if api::host() == 0 {
            return 0;
        }
        let f = api::ini_int(c"Debug".as_ptr(), c"RustHarnessFault".as_ptr(), 0).max(0);
        FAULT.store(f, Ordering::Relaxed);
        f
    }
}

/// operator new[] (src/link/clang_support.cpp, which leaves the `--retire harness` build): the game's operator new, as VC6 compiled
/// `new[]` (docs/future/modern-port.md, rung L1).
#[cfg(feature = "retired_harness")]
#[export_name = "_Znay"]
pub unsafe extern "C" fn operator_new_array(n: usize) -> *mut core::ffi::c_void {
    extern "C" {
        #[link_name = "_Znwy"]
        fn operator_new(n: usize) -> *mut core::ffi::c_void;
    }
    operator_new(n)
}
