//! The entry points of the device log, the handle table and the lock the DirectSound shims share (round 15 stage 1, harness,
//! 2026-12-23; src/rust/notes/harness_r15.md): `ds_host_*` and `ds_trace_frame`, until then C++ in modern/ds_shims.cpp.
//!
//! `[Debug] RustTraces` picks the side: 0 the C++ (`cpp_ds_host_*`, whole); 1 this one, with ds_trace.rs's table and writer; 2 this
//! one, and the C++ table and writer fed the same events under the same lock (`cpp_dt_*`), the handle ids compared. Under
//! `retired_ds_trace` there is no C++ table, writer or recorder: this side alone.
//!
//! **The lock** `rs_ds_lock` is the one lock of both languages (ds_shims.cpp's `ds_lock` is a macro for it). It is taken here
//! after the device call, never across one (`timeKillEvent` waits for a running timer callback, which takes it), and each event is
//! written to both files inside one hold, so the two see the threads in one order. The frame and the epoch are read once per
//! event and passed to both. Nothing allocates and nothing panics.
#![allow(clippy::missing_safety_doc)]

use super::super::ds_trace::*;
use super::super::host_api::{self as api, Srw};
use core::ffi::{c_char, c_int, c_void};
use core::sync::atomic::{AtomicI32, Ordering};

extern "C" {
    static exp_repro_frame: c_int;
    static exp_repro_epochs: c_int;
}
#[cfg(not(feature = "retired_ds_trace"))]
extern "C" {
    fn modern_rust_traces() -> c_int;
    fn cpp_ds_host_line_begin(pre: *mut c_char, cap: c_int, npre: *mut c_int, rpre: *mut c_char, rcap: c_int, nrpre: *mut c_int) -> c_int;
    fn cpp_ds_host_line_end(log_cpp: c_int, line: *const c_char, n: c_int, npre: c_int, rpre: *const c_char, nrpre: c_int);
    fn cpp_ds_host_handle_add(kind: c_char, h: *const c_void);
    fn cpp_ds_host_handle_remove(kind: c_char, h: *const c_void);
    fn cpp_ds_host_handle_id(kind: c_char, h: *const c_void) -> c_int;
    fn cpp_ds_host_hblocks(kind: c_char, h: *const c_void, p: *const c_void, n: usize);
    fn cpp_ds_host_refill_lock(buffer: *const c_void);
    fn cpp_ds_host_refill_convert(stream: *const c_void, used: usize);
    fn cpp_ds_host_refill_unlock(buffer: *const c_void, p1: *const c_void, n1: u32, p2: *const c_void, n2: u32);
    fn cpp_ds_trace_frame();
    fn cpp_dt_start();
    fn cpp_dt_prefix(frame: c_int, epochs: c_int, pre: *mut c_char, cap: c_int) -> c_int;
    fn cpp_dt_line_locked(epochs: c_int, line: *const c_char);
    fn cpp_ds_table_add_locked(kind: c_char, h: *const c_void);
    fn cpp_ds_table_remove_locked(kind: c_char, h: *const c_void);
    fn cpp_ds_table_id_locked(kind: c_char, h: *const c_void) -> c_int;
    fn cpp_dt_hblocks_locked(kind: c_char, h: *const c_void, p: *const c_void, n: usize, frame: c_int, epochs: c_int);
    fn cpp_dt_refill_lock(buffer: *const c_void);
    fn cpp_dt_refill_convert(stream: *const c_void, used: usize);
    fn cpp_dt_refill_unlock_locked(buffer: *const c_void, p1: *const c_void, n1: u32, p2: *const c_void, n2: u32, frame: c_int,
                                   epochs: c_int);
    fn cpp_dt_flush_locked();
}

/// ds_shims.cpp's `ds_lock`.
#[no_mangle]
pub static rs_ds_lock: Srw = Srw::new();

/// The C++ side's turn (RustTraces=0).
macro_rules! cpp_side {
    ($f:ident ( $($a:expr),* )) => {
        #[cfg(not(feature = "retired_ds_trace"))]
        if modern_rust_traces() == 0 {
            return $f($($a),*);
        }
    };
}
macro_rules! cpp {
    ($e:expr) => {
        #[cfg(not(feature = "retired_ds_trace"))]
        {
            $e;
        }
    };
}

/// 0 not read yet, 1 no DsReadBack, 2 DsReadBack on.
static STATE: AtomicI32 = AtomicI32::new(0);

/// The settings and the files, once, at the first shim call (dt_init). Returns whether `[Debug] DsReadBack` is on.
unsafe fn start() -> bool {
    let s = STATE.load(Ordering::Acquire);
    if s != 0 {
        return s == 2;
    }
    cpp!(cpp_dt_start()); // opens both writers' files (it takes the lock)
    let _g = rs_ds_lock.lock();
    let s = STATE.load(Ordering::Relaxed);
    if s != 0 {
        return s == 2;
    }
    let on = api::host() != 0;
    #[cfg(feature = "retired_ds_trace")]
    if on {
        rs_ds_trace_init(0); // reads [Debug] DsTrace itself
    }
    let rb = on && api::ini_int(c"Debug".as_ptr(), c"DsReadBack".as_ptr(), 0) != 0;
    STATE.store(if rb { 2 } else { 1 }, Ordering::Release);
    rb
}

/// A call line begins: the frame and thread words, the C++ writer's into `pre` (when only the Rust writes, the Rust's: host_ds.rs
/// takes the body from after them), the Rust writer's into `rpre`. Bit 0: the C++ writer logs the call, bit 1: either does,
/// bit 2: `[Debug] DsReadBack`.
#[no_mangle]
pub unsafe extern "C" fn ds_host_line_begin(pre: *mut c_char, cap: c_int, npre: *mut c_int, rpre: *mut c_char, rcap: c_int,
                                            nrpre: *mut c_int) -> c_int {
    cpp_side!(cpp_ds_host_line_begin(pre, cap, npre, rpre, rcap, nrpre));
    let readback = start();
    let (frame, epochs) = (exp_repro_frame, exp_repro_epochs);
    let nr = rs_ds_trace_prefix(frame, epochs, rpre, rcap);
    *nrpre = nr;
    #[cfg(not(feature = "retired_ds_trace"))]
    let nc = cpp_dt_prefix(frame, epochs, pre, cap);
    #[cfg(feature = "retired_ds_trace")]
    let nc = 0;
    *npre = nc;
    if nc == 0 && nr > 0 && nr < cap {
        core::ptr::copy_nonoverlapping(rpre, pre, nr as usize + 1);
        *npre = nr;
    }
    let log = nc > 0 || nr > 0;
    (nc > 0) as c_int | (log as c_int) << 1 | ((log && readback) as c_int) << 2
}

/// The whole line (`pre`, body, newline; NUL-terminated, `n` characters) to the writers.
#[no_mangle]
pub unsafe extern "C" fn ds_host_line_end(log_cpp: c_int, line: *const c_char, n: c_int, npre: c_int, rpre: *const c_char, nrpre: c_int) {
    cpp_side!(cpp_ds_host_line_end(log_cpp, line, n, npre, rpre, nrpre));
    let _g = rs_ds_lock.lock();
    let epochs = exp_repro_epochs;
    if log_cpp != 0 {
        cpp!(cpp_dt_line_locked(epochs, line));
    }
    if nrpre > 0 {
        rs_ds_trace_line_locked(epochs, rpre, nrpre, line.add(npre as usize), n - npre);
    }
}

// ---- the handle table (ds_trace.rs's; the C++ one is kept in step for the C++ host and the recorder of check mode) -------
#[no_mangle]
pub unsafe extern "C" fn ds_host_handle_add(kind: c_char, h: *const c_void) {
    cpp_side!(cpp_ds_host_handle_add(kind, h));
    if h.is_null() {
        return;
    }
    let _g = rs_ds_lock.lock();
    cpp!(cpp_ds_table_add_locked(kind, h));
    rs_ds_trace_handle_add_locked(kind, h);
}
#[no_mangle]
pub unsafe extern "C" fn ds_host_handle_remove(kind: c_char, h: *const c_void) {
    cpp_side!(cpp_ds_host_handle_remove(kind, h));
    let _g = rs_ds_lock.lock();
    cpp!(cpp_ds_table_remove_locked(kind, h));
    rs_ds_trace_handle_remove_locked(kind, h);
}
/// How often a handle's id differed between the two tables under RustTraces 1 or 2.
#[no_mangle]
pub static rs_ds_state_id_diffs: AtomicI32 = AtomicI32::new(0);
/// The handle's id, 0 when it is not in the table.
#[no_mangle]
pub unsafe extern "C" fn ds_host_handle_id(kind: c_char, h: *const c_void) -> c_int {
    cpp_side!(cpp_ds_host_handle_id(kind, h));
    let g = rs_ds_lock.lock();
    let id = rs_ds_trace_handle_id_locked(kind, h);
    #[cfg(not(feature = "retired_ds_trace"))]
    {
        let c = cpp_ds_table_id_locked(kind, h);
        drop(g);
        if c != id && rs_ds_state_id_diffs.fetch_add(1, Ordering::Relaxed) == 0 {
            let mut l = api::Text::<120>::new();
            l.s(b"ds trace: handle ids differ: kind ").s(&[kind as u8]).s(b", C++ ").d(c as i64).s(b", Rust ").d(id as i64);
            api::log(l.as_ptr());
        }
    }
    #[cfg(feature = "retired_ds_trace")]
    drop(g);
    id
}

// ---- the data that came out of a handle, and a stream's refills ------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn ds_host_hblocks(kind: c_char, h: *const c_void, p: *const c_void, n: usize) {
    cpp_side!(cpp_ds_host_hblocks(kind, h, p, n));
    if p.is_null() || n == 0 {
        return;
    }
    let _g = rs_ds_lock.lock();
    let (frame, epochs) = (exp_repro_frame, exp_repro_epochs);
    cpp!(cpp_dt_hblocks_locked(kind, h, p, n, frame, epochs));
    rs_ds_trace_blocks_locked(kind, h, p, n, frame, epochs);
}
#[no_mangle]
pub unsafe extern "C" fn ds_host_refill_lock(buffer: *const c_void) {
    cpp_side!(cpp_ds_host_refill_lock(buffer));
    cpp!(cpp_dt_refill_lock(buffer)); // this thread's own (thread_local in the C++)
    let _g = rs_ds_lock.lock();
    rs_ds_trace_refill_lock_locked(buffer);
}
#[no_mangle]
pub unsafe extern "C" fn ds_host_refill_convert(stream: *const c_void, used: usize) {
    cpp_side!(cpp_ds_host_refill_convert(stream, used));
    cpp!(cpp_dt_refill_convert(stream, used));
    let _g = rs_ds_lock.lock();
    rs_ds_trace_refill_convert_locked(stream, used);
}
#[no_mangle]
pub unsafe extern "C" fn ds_host_refill_unlock(buffer: *const c_void, p1: *const c_void, n1: u32, p2: *const c_void, n2: u32) {
    cpp_side!(cpp_ds_host_refill_unlock(buffer, p1, n1, p2, n2));
    let _g = rs_ds_lock.lock();
    let (frame, epochs) = (exp_repro_frame, exp_repro_epochs);
    cpp!(cpp_dt_refill_unlock_locked(buffer, p1, n1, p2, n2, frame, epochs));
    rs_ds_trace_refill_unlock_locked(buffer, p1, n1, p2, n2, frame, epochs);
}

/// The frame end (modern_sound_trace_frame, the game thread): both files flushed.
#[no_mangle]
pub unsafe extern "C" fn ds_trace_frame() {
    cpp_side!(cpp_ds_trace_frame());
    let _g = rs_ds_lock.lock();
    cpp!(cpp_dt_flush_locked());
    rs_ds_trace_frame_locked();
}
