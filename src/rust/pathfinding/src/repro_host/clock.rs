//! The save screen's clock and the dates of written files under repeatable runs (modern/repro.cpp, include/modern/repro_time.h):
//! `time()` everywhere except with `[Debug] FixedFrameTime`, where it is a fixed date plus the virtual clock's whole seconds. Every
//! call is logged (summonerfix.log).
#![cfg_attr(feature = "retired_harness", allow(unused_imports))]
use super::{api, compared, fault, side, BOTH, CPP, K_CLOCK, RUST};
use core::ffi::{c_int, c_void};

/// repro_time.h REPRO_TIME_FIXED_BASE: 2026-12-31 12:00:00 UTC.
pub const FIXED_BASE: i64 = 1798718400;

extern "C" {
    // experimental/repro.cpp's public names (rust_traces_b.cpp picks their side)
    #[link_name = "_Z18exp_repro_clock_onv"]
    fn exp_repro_clock_on() -> c_int;
    #[link_name = "_Z19exp_repro_timer_geti"]
    fn exp_repro_timer_get(scale: c_int) -> c_int;
    fn _time64(t: *mut i64) -> i64;
    fn fflush(f: *mut c_void) -> c_int;
    fn _fileno(f: *mut c_void) -> c_int;
    fn _get_osfhandle(fd: c_int) -> isize;
}
#[link(name = "kernel32")]
extern "system" {
    fn SetFileTime(h: isize, created: *const u32, read: *const u32, written: *const u32) -> i32;
    fn GetLastError() -> u32;
}
#[cfg(not(feature = "retired_harness"))]
extern "C" {
    fn cpp_modern_repro_time(t: *mut i64) -> i64;
    fn cpp_modern_repro_stamp(fp: *mut c_void);
}

/// The fixed date at `seconds` of the virtual clock.
pub fn fixed(seconds: c_int) -> i64 {
    FIXED_BASE + seconds as i64
}
/// A time in seconds since 1970 as a FILETIME's (low, high) words.
pub fn filetime(t: i64) -> [u32; 2] {
    let v = (t as u64).wrapping_add(11644473600).wrapping_mul(10000000);
    [v as u32, (v >> 32) as u32]
}

unsafe fn fixed_now() -> i64 {
    fixed(exp_repro_timer_get(1)) + if fault() == 4 { 1 } else { 0 }
}

unsafe fn rs_time(t: *mut i64) -> i64 {
    let mut l = api::Text::<96>::new();
    let v;
    if exp_repro_clock_on() != 0 {
        v = fixed_now();
        if !t.is_null() {
            *t = v;
        }
        l.s(b"repro time: fixed ").d(v).s(b" (FixedFrameTime)");
    } else {
        v = _time64(t);
        l.s(b"repro time: real ").d(v);
    }
    api::log(l.as_ptr());
    v
}

#[no_mangle]
pub unsafe extern "C" fn modern_repro_time(t: *mut i64) -> i64 {
    let s = side();
    if s == RUST {
        return rs_time(t);
    }
    #[cfg(not(feature = "retired_harness"))]
    {
        let c = cpp_modern_repro_time(t);
        if s != CPP && exp_repro_clock_on() != 0 {
            compared(K_CLOCK, c, fixed_now()); // the real clock may tick between two reads
        }
        c
    }
    #[cfg(feature = "retired_harness")]
    0
}

/// The date of a file the game has just written: what is buffered is written first; a file time set through the handle then
/// stays when the handle closes (nothing is written after it).
#[no_mangle]
pub unsafe extern "C" fn modern_repro_stamp(fp: *mut c_void) {
    #[cfg(not(feature = "retired_harness"))]
    if side() != RUST {
        return cpp_modern_repro_stamp(fp); // RustHarness=2: one side writes the date
    }
    let _ = BOTH;
    if fp.is_null() || exp_repro_clock_on() == 0 {
        return;
    }
    fflush(fp);
    let ft = filetime(rs_time(core::ptr::null_mut()));
    if SetFileTime(_get_osfhandle(_fileno(fp)), core::ptr::null(), core::ptr::null(), ft.as_ptr()) == 0 {
        let e = GetLastError();
        let mut l = api::Text::<96>::new();
        l.s(b"repro time: a file's date could not be set (error ").u(e as u64).s(b")");
        api::log(l.as_ptr());
    }
}
