//! The crate root of tools/rust-gl_trace-difftest.mjs (2026-12-22, round 14 stage 1): the module gl_trace alone (rustc, no
//! cargo), with one test export for the number printer. Not part of the game's library (lib.rs does not name this file).
#![no_std]

// The shared helpers (trace_path_rs), as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../gl_trace.rs"]
pub mod gl_trace;

/// `%.<prec>g` of `v` into `out` (NUL-terminated, cut at `cap - 1`); returns the length, as `_snprintf` when it fits.
#[no_mangle]
pub unsafe extern "C" fn rs_gl_trace_test_g(v: f64, prec: i32, out: *mut u8, cap: i32) -> i32 {
    let mut b: gl_trace::Buf<400> = gl_trace::Buf::new();
    gl_trace::fmt_g(&mut b, v, prec as usize);
    let n = b.n.min(cap as usize - 1);
    core::ptr::copy_nonoverlapping(b.b.as_ptr(), out, n);
    *out.add(n) = 0;
    b.n as i32
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
