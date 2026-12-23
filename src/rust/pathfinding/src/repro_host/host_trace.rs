//! `[Debug] HostTrace=1` (modern/host_trace.cpp, whose header has the format): one line per Win32 call of the host that changes the
//! window, the display mode, the gamma ramp or a thread. `[Debug] RustTraces` 0: the C++ writer; 1: this one; 2: both, this one
//! into hosttrace.rs.txt. Each line goes to both files inside one hold of one lock (this module's, taken before the C++'s own), so
//! the lines of other threads fall in the same place in both.
//!
//! The Rust callers may bind to `rs_host_trace_line(line)` directly; `modern_host_trace(fmt, ...)` is the C++ hosts' front of it.
use super::api::{self, Srw, Text};
use super::fault;
use core::cell::UnsafeCell;
use core::ffi::{c_char, c_int, c_void};
use core::sync::atomic::{AtomicI32, Ordering};

const MAX_PATH: usize = 260;

extern "C" {
    static exp_repro_frame: c_int;
    static exp_repro_epochs: c_int;
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn fflush(f: *mut c_void) -> c_int;
    fn strlen(s: *const c_char) -> usize;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
}
#[cfg(not(feature = "retired_harness"))]
extern "C" {
    fn cpp_host_trace_init_c();
    fn cpp_host_trace_on_c() -> c_int;
    fn cpp_host_trace_line_c(line: *const c_char);
}

struct State {
    file: *mut c_void,
    main: u32,
    epoch_seen: c_int,
}
struct Cell(UnsafeCell<State>);
unsafe impl Sync for Cell {} // set in init (the game thread, before the other threads start), then under LOCK
static S: Cell = Cell(UnsafeCell::new(State { file: core::ptr::null_mut(), main: 0, epoch_seen: -1 }));
static LOCK: Srw = Srw::new();
/// Bit 0: the C++ writer is on, bit 1: this one.
static ON: AtomicI32 = AtomicI32::new(0);

fn traces() -> i32 {
    #[cfg(feature = "retired_harness")]
    {
        1
    }
    #[cfg(not(feature = "retired_harness"))]
    {
        super::super::glue::rust_traces()
    }
}

/// modern_host_init: the key, the file.
#[export_name = "_Z22modern_host_trace_initv"]
pub unsafe extern "C" fn modern_host_trace_init() {
    let t = traces();
    #[cfg(not(feature = "retired_harness"))]
    if t != 1 {
        cpp_host_trace_init_c();
        ON.fetch_or((cpp_host_trace_on_c() != 0) as c_int, Ordering::Release);
    }
    let dbg = c"Debug".as_ptr();
    if t == 0 || api::host() == 0 || api::ini_int(dbg, c"HostTrace".as_ptr(), 0) == 0 {
        return;
    }
    let mut name = [0 as c_char; MAX_PATH];
    api::ini_str(dbg, c"HostTraceFile".as_ptr(), c"agent\\hosttrace.txt".as_ptr(), name.as_mut_ptr(), MAX_PATH as c_int);
    let mut path = Text::<MAX_PATH>::new();
    path.cstr(api::dir()).s(b"\\agent");
    CreateDirectoryA(path.as_ptr(), core::ptr::null_mut());
    let mut path = Text::<MAX_PATH>::new();
    path.cstr(api::dir()).s(b"\\").cstr(name.as_ptr());
    let mut dual = [0u8; MAX_PATH + 8];
    let mut p = path.as_ptr();
    if t == 2 && super::super::glue::trace_path_rs(path.bytes(), &mut dual).is_some() {
        p = dual.as_ptr() as *const c_char;
    }
    let f = fopen(p, c"wb".as_ptr());
    let mut l = Text::<320>::new();
    if f.is_null() {
        l.s(b"host trace (Rust): cannot write ").cstr(p);
        api::log(l.as_ptr());
        return;
    }
    let s = &mut *S.0.get();
    s.file = f;
    s.main = GetCurrentThreadId();
    put(f, b"# hosttrace 1\n");
    fflush(f);
    ON.fetch_or(2, Ordering::Release);
    l.s(b"host trace (Rust): ").cstr(p);
    api::log(l.as_ptr());
}

#[export_name = "_Z20modern_host_trace_onv"]
pub extern "C" fn modern_host_trace_on() -> bool {
    ON.load(Ordering::Acquire) != 0
}

unsafe fn put(f: *mut c_void, b: &[u8]) {
    fwrite(b.as_ptr() as *const c_void, 1, b.len(), f);
}

/// One line, without its frame word and newline.
#[no_mangle]
pub unsafe extern "C" fn rs_host_trace_line(line: *const c_char) {
    let on = ON.load(Ordering::Acquire);
    if on == 0 {
        return;
    }
    let _g = LOCK.lock();
    #[cfg(not(feature = "retired_harness"))]
    if on & 1 != 0 {
        cpp_host_trace_line_c(line);
    }
    if on & 2 == 0 {
        return;
    }
    let s = &mut *S.0.get();
    let mut l = Text::<64>::new();
    if GetCurrentThreadId() != s.main {
        l.s(b"T ");
    } else {
        let epoch = exp_repro_epochs;
        if epoch != s.epoch_seen {
            s.epoch_seen = epoch;
            l.s(b"E ").d(epoch as i64).s(b"\n");
        }
        if epoch == 0 {
            l.s(b"- ");
        } else {
            l.d((exp_repro_frame + (fault() == 2) as c_int) as i64).s(b" ");
        }
    }
    put(s.file, l.bytes());
    fwrite(line as *const c_void, 1, strlen(line), s.file);
    put(s.file, b"\n");
    fflush(s.file); // rare calls; the lines survive a crash
}

/// FNV-1a 64 (the gamma ramp).
#[export_name = "_Z22modern_host_trace_hashPKvy"]
pub unsafe extern "C" fn modern_host_trace_hash(p: *const c_void, n: usize) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for i in 0..n {
        h = (h ^ *(p as *const u8).add(i) as u64).wrapping_mul(1099511628211);
    }
    h
}
