//! rand / srand (modern/repro.cpp): the C runtime's algorithm, `holdrand * 214013 + 2531011`, bits 16 to 30, one state per thread
//! starting at 1, with a call count, and the `[Debug] StateTraceRand=1` log of the game thread's callers.
//!
//! **The per-thread state** is one Win32 TLS slot holding the value itself (stable Rust without std has no `thread_local`): the call
//! count in the high half, `holdrand ^ 1` in the low half, so a new thread's zero means state 1, 0 calls. The slot's
//! functions set the thread's last error, which the C++'s `thread_local` did not touch, so it is put back.
#![cfg_attr(feature = "retired_harness", allow(unused_imports))]
use super::{compared, fault, side, BOTH, CPP, K_RAND, RUST};
use core::cell::UnsafeCell;
use core::ffi::{c_int, c_void};
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering};

#[link(name = "kernel32")]
extern "system" {
    fn TlsAlloc() -> u32;
    fn TlsFree(i: u32) -> i32;
    fn TlsGetValue(i: u32) -> *mut c_void;
    fn TlsSetValue(i: u32, v: *mut c_void) -> i32;
    fn GetLastError() -> u32;
    fn SetLastError(e: u32);
    fn GetCurrentThreadId() -> u32;
    fn GetModuleHandleA(name: *const core::ffi::c_char) -> *mut c_void;
    fn RtlCaptureStackBackTrace(skip: u32, count: u32, frames: *mut *mut c_void, hash: *mut u32) -> u16;
}
extern "C" {
    fn abort() -> !;
}
#[cfg(not(feature = "retired_harness"))]
extern "C" {
    fn cpp_repro_rand() -> c_int;
    fn cpp_repro_srand(seed: u32);
    fn cpp_repro_rand_get(s: *mut RandState);
    fn cpp_repro_rand_set(s: *const RandState);
}

/// include/modern/repro_rand.h `repro_rand_state`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RandState {
    pub holdrand: u32,
    pub calls: u32,
    pub log_n: c_int,
}
const _: () = assert!(core::mem::size_of::<RandState>() == 12);

const NO_SLOT: u32 = u32::MAX; // TLS_OUT_OF_INDEXES
static SLOT: AtomicU32 = AtomicU32::new(NO_SLOT);

unsafe fn slot() -> u32 {
    let s = SLOT.load(Ordering::Acquire);
    if s != NO_SLOT {
        return s;
    }
    let n = TlsAlloc();
    if n == NO_SLOT {
        abort();
    }
    match SLOT.compare_exchange(NO_SLOT, n, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => n,
        Err(other) => {
            TlsFree(n);
            other
        }
    }
}
/// This thread's (holdrand, calls).
unsafe fn load() -> (u32, u32) {
    let e = GetLastError();
    let v = TlsGetValue(slot()) as usize as u64;
    SetLastError(e);
    (v as u32 ^ 1, (v >> 32) as u32)
}
unsafe fn store(holdrand: u32, calls: u32) {
    let e = GetLastError();
    TlsSetValue(slot(), ((calls as u64) << 32 | (holdrand ^ 1) as u64) as usize as *mut c_void);
    SetLastError(e);
}

/// The generator's step: the next state and the value.
#[inline]
pub fn step(holdrand: u32) -> (u32, c_int) {
    let h = holdrand.wrapping_mul(214013).wrapping_add(2531011);
    (h, ((h >> 16) & 0x7fff) as c_int)
}

// ---- the trace's log of callers (the "R" lines) ----
pub const LOG: usize = 256;
struct Log(UnsafeCell<[[u32; 3]; LOG]>);
unsafe impl Sync for Log {} // written and read by the thread LOG_TID names
static CALLERS: Log = Log(UnsafeCell::new([[0; 3]; LOG]));
static LOG_TID: AtomicU32 = AtomicU32::new(0);
static LOG_N: AtomicI32 = AtomicI32::new(0);

/// harness/trace.rs: the log is on from the first frame of a StateTraceRand trace, for the calling (game) thread.
pub unsafe fn log_start() {
    if LOG_TID.load(Ordering::Relaxed) == 0 {
        LOG_TID.store(GetCurrentThreadId(), Ordering::Relaxed);
    }
}
pub fn log_count() -> c_int {
    LOG_N.load(Ordering::Relaxed)
}
pub unsafe fn log_entry(i: usize) -> [u32; 3] {
    (*CALLERS.0.get()).get(i).copied().unwrap_or([0; 3])
}
pub fn log_reset() {
    LOG_N.store(0, Ordering::Relaxed);
}

/// This side's rand, inlined into the public one, whose frame the capture skips.
#[inline(always)]
unsafe fn rs_rand() -> c_int {
    let (h, calls) = load();
    let tid = LOG_TID.load(Ordering::Relaxed);
    if tid != 0 && GetCurrentThreadId() == tid {
        let n = LOG_N.load(Ordering::Relaxed);
        if (n as usize) < LOG {
            // three callers up (rand is mostly reached through frand / frand_range / SetRandomTimeout)
            let mut bt = [core::ptr::null_mut::<c_void>(); 3];
            RtlCaptureStackBackTrace(1, 3, bt.as_mut_ptr(), core::ptr::null_mut());
            let base = GetModuleHandleA(core::ptr::null()) as usize;
            let e = &mut (*CALLERS.0.get())[n as usize];
            for k in 0..3 {
                e[k] = if bt[k].is_null() { 0 } else { (bt[k] as usize).wrapping_sub(base) as u32 };
            }
        }
        LOG_N.store(n + 1, Ordering::Relaxed);
    }
    let (h, v) = step(h);
    store(h, calls.wrapping_add(1));
    v
}
unsafe fn rs_srand(seed: u32) {
    let (_, calls) = load();
    store(if fault() == 1 { seed.wrapping_add(1) } else { seed }, calls);
}

/// The game's `rand()`, every module's in both languages. Never inlined: the callers' log counts one frame for it.
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn rand() -> c_int {
    let s = side();
    if s == RUST {
        return rs_rand();
    }
    #[cfg(not(feature = "retired_harness"))]
    {
        // black_box: a call, not a tail jump, so that the C++'s log skips the same frames on every path
        let c = core::hint::black_box(cpp_repro_rand());
        if s != CPP {
            compared(K_RAND, c as i64, rs_rand() as i64);
        }
        c
    }
    #[cfg(feature = "retired_harness")]
    0 // side() is RUST there
}

#[no_mangle]
pub unsafe extern "C" fn srand(seed: u32) {
    let s = side();
    #[cfg(not(feature = "retired_harness"))]
    if s != RUST {
        cpp_repro_srand(seed);
    }
    if s != CPP {
        rs_srand(seed);
    }
}

pub unsafe fn rs_get() -> RandState {
    let (holdrand, calls) = load();
    RandState { holdrand, calls, log_n: log_count() }
}
unsafe fn rs_set(s: &RandState) {
    store(s.holdrand, s.calls);
    let tid = LOG_TID.load(Ordering::Relaxed);
    if tid == 0 || GetCurrentThreadId() == tid {
        LOG_N.store(s.log_n, Ordering::Relaxed); // the log counts the game thread's calls only
    }
}

/// The calling thread's state (include/modern/repro_rand.h).
#[no_mangle]
pub unsafe extern "C" fn repro_rand_get(out: *mut RandState) {
    let s = side();
    if s == RUST {
        *out = rs_get();
        return;
    }
    #[cfg(not(feature = "retired_harness"))]
    {
        cpp_repro_rand_get(out);
        if s == BOTH {
            let r = rs_get();
            let c = *out;
            compared(K_RAND, (c.holdrand as i64) << 31 ^ c.calls as i64, (r.holdrand as i64) << 31 ^ r.calls as i64);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn repro_rand_set(p: *const RandState) {
    let s = side();
    #[cfg(not(feature = "retired_harness"))]
    if s != RUST {
        cpp_repro_rand_set(p);
    }
    if s != CPP {
        rs_set(&*p);
    }
}
