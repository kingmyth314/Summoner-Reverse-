//! Round 14, stage 1 (2026-12-22): the device log of the DirectSound shims (`[Debug] DsTrace=1`) in Rust, the writer half
//! of modern/ds_shims.cpp (`dt_*`, `ds_fnv`, `ds_trace_frame`, the `E`, `b blk` and `b wrt` lines) for
//! `tools/link-build.mjs --rust` (define RUST_DS_TRACE, feature `ds_trace`). Notes: src/rust/notes/ds_trace.md, "Round 14".
//!
//! `[Debug] RustTraces` picks the writer: 0 the C++ (the default), 1 this one (the same file name), 2 both (this one writes the
//! file name with `.rs` before the extension). The C++ shims stay the callers in stage 1: they hand every event to both writers, and the
//! C++ keeps the parts the check-mode recorder shares (the proxies, the argument words of each call line). What this writer
//! does on its own: the settings and the file, the window (epochs, `DsTraceLast`, `DsTraceBeforeEpoch`), each call line's
//! frame and thread words, the epoch lines, the handle table with its ids, the 64 KiB `blk` and 16 KiB `wrt` block hashes
//! (FNV-1a), the refill bookkeeping of each thread (which part of an Unlock a stream refill wrote), the flush per frame.
//!
//! **Threads.** The stream timer calls from a multimedia-timer thread. Every function named `_locked` is called by the C++
//! with the shims' lock (`ds_lock`, an SRW lock) held, right after the C++ writer's own part of the same event, so both files
//! see the threads' events in the same order; this module takes no lock of its own (one lock, so no order to get wrong).
//! `rs_ds_trace_prefix` takes none: it reads only what `rs_ds_trace_init` set. Nothing here allocates (fixed tables, stack
//! buffers; the CRT `FILE` is set up on the game thread at init) and nothing panics (no indexing that can fail, no unwrap;
//! every index is checked against the table's length first).
//!
//! **Frames and epochs** come from the C++ (`exp_repro_frame`, `exp_repro_epochs`, read once per event by the caller and
//! passed to both writers): read twice, a frame that changes between the two writers' reads (the timer thread) would differ.
//!
//! Planted faults for the dual-mode check, `[Debug] RustDsTraceFault=1..3` (test only): 1 the block hashes start from a wrong
//! seed, 2 the `blk` / `wrt` lines leave out their block number, 3 every call line's frame is one too high; 4 (round 15) each handle's
//! id counts by two (the `blk` / `wrt` lines, the id comparison of host_ds/state.rs).
#![allow(non_upper_case_globals, clippy::missing_safety_doc)]

use core::cell::UnsafeCell;
use core::ffi::{c_char, c_int, c_void};
use core::sync::atomic::{AtomicI32, Ordering};

pub const FNV0: u64 = 1469598103934665603;
pub const FNV_PRIME: u64 = 1099511628211;
const HANDLES: usize = 512;
const REFILLS: usize = 16;
const MAX_PATH: usize = 260;
const IOFBF: c_int = 0;

extern "C" {
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn fflush(f: *mut c_void) -> c_int;
    fn setvbuf(f: *mut c_void, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
}
// Round 15: the --retire build has no ds_shims.cpp; the host's names directly.
#[cfg(feature = "retired_ds_trace")]
use super::host_api::{dir as ds_trace_host_dir, ini_int as ds_trace_host_ini_int, ini_str as ds_trace_host_ini_str, log as ds_trace_host_log};
#[cfg(not(feature = "retired_ds_trace"))]
extern "C" {
    // The host's settings and log (modern/modern.h, C++ until stage 2): extern "C" wrappers in modern/ds_shims.cpp.
    fn ds_trace_host_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    fn ds_trace_host_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    fn ds_trace_host_dir() -> *const c_char;
    fn ds_trace_host_log(s: *const c_char);
}
extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
}

/// FNV-1a over `n` bytes from `x` (modern/ds_shims.cpp `ds_fnv`; a null `p` hashes nothing).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_fnv(mut x: u64, p: *const c_void, n: usize) -> u64 {
    if p.is_null() {
        return x;
    }
    let c = p as *const u8;
    for k in 0..n {
        x = (x ^ *c.add(k) as u64).wrapping_mul(FNV_PRIME);
    }
    x
}

// ---- state -------------------------------------------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct Blocks {
    h: u64,
    fill: u32,
    n: u32,
}
const B0: Blocks = Blocks { h: 0, fill: 0, n: 0 };

#[derive(Clone, Copy)]
struct Handle {
    h: usize,
    kind: u8,
    id: i32,
    blk: Blocks,
    wrt: Blocks,
}
const H0: Handle = Handle { h: 0, kind: 0, id: 0, blk: B0, wrt: B0 };

/// One thread's stream refill (snd_stream_fill_acm): Lock, acmStreamConvert, the copy, Unlock (C++: thread_local dt_refill).
#[derive(Clone, Copy)]
struct Refill {
    tid: u32,
    buffer: usize,
    stream: usize,
    used: usize,
}
const R0: Refill = Refill { tid: 0, buffer: 0, stream: 0, used: 0 };

struct State {
    file: *mut c_void,
    main_tid: u32,
    last: i32,
    before_epoch: i32,
    epoch_seen: i32,
    fault: i32,
    kind_count: [i32; 128],
    handles: [Handle; HANDLES],
    refills: [Refill; REFILLS],
}

struct Racy(UnsafeCell<State>);
// Every access is under the shims' lock (the `_locked` functions) or reads fields written once at init (see the module doc).
unsafe impl Sync for Racy {}

static S: Racy = Racy(UnsafeCell::new(State {
    file: core::ptr::null_mut(),
    main_tid: 0,
    last: 0,
    before_epoch: 0,
    epoch_seen: -1,
    fault: 0,
    kind_count: [0; 128],
    handles: [H0; HANDLES],
    refills: [R0; REFILLS],
}));
/// 1 once the file is open (read without the lock).
static ON: AtomicI32 = AtomicI32::new(0);

#[inline]
unsafe fn st() -> &'static mut State {
    &mut *S.0.get()
}

// ---- a line on the stack -----------------------------------------------------------------------------------------------
struct Line<const N: usize> {
    b: [u8; N],
    n: usize,
}
impl<const N: usize> Line<N> {
    fn new() -> Self {
        Line { b: [0; N], n: 0 }
    }
    fn byte(&mut self, c: u8) -> &mut Self {
        if self.n < N {
            self.b[self.n] = c;
            self.n += 1;
        }
        self
    }
    fn s(&mut self, t: &[u8]) -> &mut Self {
        for &c in t {
            self.byte(c);
        }
        self
    }
    /// printf "%u"
    fn u(&mut self, mut v: u64) -> &mut Self {
        let mut d = [0u8; 20];
        let mut k = 0;
        loop {
            d[k] = b'0' + (v % 10) as u8;
            k += 1;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        while k > 0 {
            k -= 1;
            self.byte(d[k]);
        }
        self
    }
    /// printf "%d"
    fn i(&mut self, v: i32) -> &mut Self {
        if v < 0 {
            self.byte(b'-');
        }
        self.u((v as i64).unsigned_abs())
    }
    /// printf "%016llx"
    fn x16(&mut self, v: u64) -> &mut Self {
        for k in (0..16).rev() {
            let d = ((v >> (k * 4)) & 15) as u8;
            self.byte(if d < 10 { b'0' + d } else { b'a' + d - 10 });
        }
        self
    }
    unsafe fn write(&self, f: *mut c_void) {
        if self.n > 0 {
            fwrite(self.b.as_ptr() as *const c_void, 1, self.n, f);
        }
    }
}

// ---- the window and the epoch line ---------------------------------------------------------------------------------------
#[inline]
fn window(s: &State, frame: i32, epochs: i32) -> bool {
    if epochs == 0 && s.before_epoch == 0 {
        return false;
    }
    !(s.last > 0 && frame > s.last)
}

unsafe fn epoch_locked(s: &mut State, epochs: i32) {
    if epochs != s.epoch_seen {
        s.epoch_seen = epochs;
        let mut l = Line::<24>::new();
        l.s(b"E ").i(epochs).byte(b'\n');
        l.write(s.file);
    }
}

// ---- init ----------------------------------------------------------------------------------------------------------------
unsafe fn cstr_len(p: *const c_char, cap: usize) -> usize {
    let mut n = 0;
    while n < cap && *p.add(n) != 0 {
        n += 1;
    }
    n
}

/// Opens the Rust writer's file (on the game thread, from the C++ `dt_init`, the lock held; the C++ has already found
/// `[Debug] DsTrace` on). The name is `DsTraceFile` (default `agent\dstrace.txt`); with `both` (RustTraces=2, the C++
/// writes that name) `.rs` before its extension. Returns 1 if the file is open.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_init(both: c_int) -> c_int {
    let s = st();
    if ON.load(Ordering::Relaxed) != 0 {
        return 1;
    }
    let dbg = c"Debug".as_ptr();
    if ds_trace_host_ini_int(dbg, c"DsTrace".as_ptr(), 0) == 0 {
        return 0;
    }
    s.main_tid = GetCurrentThreadId();
    s.last = ds_trace_host_ini_int(dbg, c"DsTraceLast".as_ptr(), ds_trace_host_ini_int(dbg, c"StateTraceLast".as_ptr(), 0));
    s.before_epoch = ds_trace_host_ini_int(dbg, c"DsTraceBeforeEpoch".as_ptr(), 0);
    s.fault = ds_trace_host_ini_int(dbg, c"RustDsTraceFault".as_ptr(), 0);
    let mut name = [0 as c_char; MAX_PATH];
    ds_trace_host_ini_str(dbg, c"DsTraceFile".as_ptr(), c"agent\\dstrace.txt".as_ptr(), name.as_mut_ptr(), MAX_PATH as c_int);
    let dir = ds_trace_host_dir();
    let nd = cstr_len(dir, MAX_PATH);
    let nn = cstr_len(name.as_ptr(), MAX_PATH);
    let name = core::slice::from_raw_parts(name.as_ptr() as *const u8, nn);
    let dir = core::slice::from_raw_parts(dir as *const u8, nd);
    // the name's extension: after the last '.' of its last part
    let base = name.iter().rposition(|&c| c == b'\\' || c == b'/').map_or(0, |k| k + 1);
    let dot = name[base..].iter().rposition(|&c| c == b'.').map(|k| base + k);
    let mut path = Line::<MAX_PATH>::new();
    path.s(dir).byte(b'\\');
    match dot {
        _ if both == 0 => {
            path.s(name);
        }
        Some(d) => {
            path.s(&name[..d]).s(b".rs").s(&name[d..]);
        }
        None => {
            path.s(name).s(b".rs");
        }
    }
    path.n = path.n.min(MAX_PATH - 1); // _snprintf's cut, as the C++ path
    path.b[path.n] = 0;
    let mut adir = Line::<MAX_PATH>::new();
    adir.s(dir).s(b"\\agent");
    adir.n = adir.n.min(MAX_PATH - 1);
    adir.b[adir.n] = 0;
    CreateDirectoryA(adir.b.as_ptr() as *const c_char, core::ptr::null_mut());
    let f = fopen(path.b.as_ptr() as *const c_char, c"w".as_ptr());
    let mut msg = Line::<{ MAX_PATH + 48 }>::new();
    if f.is_null() {
        msg.s(b"ds trace (rust): cannot write ").s(&path.b[..path.n]).byte(0);
        ds_trace_host_log(msg.b.as_ptr() as *const c_char);
        return 0;
    }
    setvbuf(f, core::ptr::null_mut(), IOFBF, 1 << 18);
    let head = b"# dstrace 1\n";
    fwrite(head.as_ptr() as *const c_void, 1, head.len(), f);
    s.file = f;
    msg.s(b"ds trace (rust): ").s(&path.b[..path.n]).byte(0);
    ds_trace_host_log(msg.b.as_ptr() as *const c_char);
    ON.store(1, Ordering::Release);
    1
}

/// 1 if the Rust writer is on.
#[no_mangle]
pub extern "C" fn rs_ds_trace_on() -> c_int {
    ON.load(Ordering::Acquire)
}

// ---- call lines ----------------------------------------------------------------------------------------------------------
/// The frame and thread words of a call line, `"<frame> <m|t> "`, into `out` (at a shim call's start, any thread, no
/// lock). Returns their length, 0 if the call is outside this writer's window (the call is then not logged here).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_prefix(frame: c_int, epochs: c_int, out: *mut c_char, cap: c_int) -> c_int {
    if ON.load(Ordering::Acquire) == 0 || out.is_null() || cap <= 0 {
        return 0;
    }
    let s = &*S.0.get();
    if !window(s, frame, epochs) {
        return 0;
    }
    let mut l = Line::<24>::new();
    l.i(if s.fault == 3 { frame.wrapping_add(1) } else { frame }).byte(b' ');
    l.byte(if GetCurrentThreadId() == s.main_tid { b'm' } else { b't' }).byte(b' ');
    let n = l.n.min(cap as usize - 1);
    core::ptr::copy_nonoverlapping(l.b.as_ptr(), out as *mut u8, n);
    *out.add(n) = 0;
    n as c_int
}

/// One call line: the epoch line if the epoch changed, then `pre` (from rs_ds_trace_prefix) and the C++'s argument words
/// `body` (with the newline). The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_line_locked(epochs: c_int, pre: *const c_char, npre: c_int, body: *const c_char, nbody: c_int) {
    if ON.load(Ordering::Relaxed) == 0 {
        return;
    }
    let s = st();
    epoch_locked(s, epochs);
    if !pre.is_null() && npre > 0 {
        fwrite(pre as *const c_void, 1, npre as usize, s.file);
    }
    if !body.is_null() && nbody > 0 {
        fwrite(body as *const c_void, 1, nbody as usize, s.file);
    }
}

// ---- handles -------------------------------------------------------------------------------------------------------------
/// A handle (`m` mmio file, `a` ACM stream, `r` ACM driver, `i` driver id, `t` timer) gets the next id of its kind; one
/// already in the table keeps its id; a full table (512) takes no more (as the C++ `ds_handle_add`). The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_handle_add_locked(kind: c_char, h: *const c_void) {
    // (since round 15 the shims' table, so not only while the log is on)
    if h.is_null() {
        return;
    }
    let s = st();
    let (k8, hv) = (kind as u8, h as usize);
    let mut free_at = HANDLES;
    for k in 0..HANDLES {
        let x = &s.handles[k];
        if x.h == hv && x.kind == k8 {
            return;
        }
        if x.h == 0 && free_at == HANDLES {
            free_at = k;
        }
    }
    if free_at < HANDLES {
        let c = &mut s.kind_count[(k8 & 127) as usize];
        *c += if s.fault == 4 { 2 } else { 1 };
        s.handles[free_at] = Handle { h: hv, kind: k8, id: *c, blk: B0, wrt: B0 };
    }
}

/// The id of a handle in the table, 0 when it is not there (the C++ `ds_handle_id`). The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_handle_id_locked(kind: c_char, h: *const c_void) -> c_int {
    let (k8, hv) = (kind as u8, h as usize);
    st().handles.iter().find(|x| x.h == hv && x.kind == k8).map_or(0, |x| x.id)
}

/// The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_handle_remove_locked(kind: c_char, h: *const c_void) {
    let s = st();
    let (k8, hv) = (kind as u8, h as usize);
    for x in s.handles.iter_mut() {
        if x.h == hv && x.kind == k8 {
            x.h = 0;
            break;
        }
    }
}

// ---- blocks --------------------------------------------------------------------------------------------------------------
unsafe fn blocks_locked(s: &mut State, kind: u8, h: usize, p: *const u8, n: usize, written: bool, frame: i32, epochs: i32) {
    if p.is_null() || n == 0 {
        return;
    }
    let size: u32 = if written { 16384 } else { 65536 };
    let emit = window(s, frame, epochs);
    let Some(k) = s.handles.iter().position(|x| x.h == h && x.kind == kind) else {
        return;
    };
    if emit {
        epoch_locked(s, epochs);
    }
    let seed = if s.fault == 1 { FNV0 ^ 1 } else { FNV0 };
    let (file, fault, id) = (s.file, s.fault, s.handles[k].id);
    let b = if written { &mut s.handles[k].wrt } else { &mut s.handles[k].blk };
    for j in 0..n {
        if b.fill == 0 {
            b.h = seed;
        }
        b.h = (b.h ^ *p.add(j) as u64).wrapping_mul(FNV_PRIME);
        b.fill += 1;
        if b.fill == size {
            if emit {
                let mut l = Line::<96>::new();
                l.i(frame).s(if written { b" b wrt " } else { b" b blk " }).byte(kind).i(id).byte(b' ');
                if fault != 2 {
                    l.u(b.n as u64).byte(b' ');
                }
                l.byte(b'#').x16(b.h).byte(b'\n');
                l.write(file);
            }
            b.n = b.n.wrapping_add(1);
            b.fill = 0;
        }
    }
}

/// The data that came out of a handle (mmioRead / mmioAdvance's bytes: `written` 0; acmStreamConvert's output: 0 too), in
/// 64 KiB blocks counted from the handle's opening, one `"<frame> b blk <handle> <n> #hash"` line per block in the window.
/// The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_blocks_locked(kind: c_char, h: *const c_void, p: *const c_void, n: usize, frame: c_int,
                                                   epochs: c_int) {
    if ON.load(Ordering::Relaxed) == 0 {
        return;
    }
    blocks_locked(st(), kind as u8, h as usize, p as *const u8, n, false, frame, epochs);
}

unsafe fn refill_slot(s: &mut State, tid: u32, take: bool) -> Option<usize> {
    if let Some(k) = s.refills.iter().position(|r| r.tid == tid) {
        return Some(k);
    }
    if !take {
        return None;
    }
    // a free slot, else one without a refill under way
    let k = s.refills.iter().position(|r| r.tid == 0).or_else(|| s.refills.iter().position(|r| r.buffer == 0))?;
    s.refills[k] = Refill { tid, ..R0 };
    Some(k)
}

/// A successful dsb.lock on this thread: a refill of `buffer` may follow. The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_refill_lock_locked(buffer: *const c_void) {
    if ON.load(Ordering::Relaxed) == 0 {
        return;
    }
    let s = st();
    if let Some(k) = refill_slot(s, GetCurrentThreadId(), true) {
        s.refills[k].buffer = buffer as usize;
        s.refills[k].stream = 0;
    }
}

/// A successful acmStreamConvert on this thread: if a Lock is open, its refill converted `used` bytes of `stream`. The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_refill_convert_locked(stream: *const c_void, used: usize) {
    if ON.load(Ordering::Relaxed) == 0 {
        return;
    }
    let s = st();
    if let Some(k) = refill_slot(s, GetCurrentThreadId(), false) {
        if s.refills[k].buffer != 0 {
            s.refills[k].stream = stream as usize;
            s.refills[k].used = used;
        }
    }
}

/// A dsb.unlock on this thread: what the refill copied into the two parts (exactly the converter's count) goes into the
/// stream's 16 KiB `wrt` blocks; the refill ends. The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_refill_unlock_locked(buffer: *const c_void, p1: *const c_void, n1: u32, p2: *const c_void,
                                                          n2: u32, frame: c_int, epochs: c_int) {
    if ON.load(Ordering::Relaxed) == 0 {
        return;
    }
    let s = st();
    let Some(k) = refill_slot(s, GetCurrentThreadId(), false) else {
        return;
    };
    let r = s.refills[k];
    s.refills[k].buffer = 0;
    s.refills[k].stream = 0;
    if r.buffer == buffer as usize && r.stream != 0 {
        let a = r.used.min(n1 as usize);
        let b = r.used - a;
        blocks_locked(s, b'a', r.stream, p1 as *const u8, a, true, frame, epochs);
        blocks_locked(s, b'a', r.stream, p2 as *const u8, b.min(n2 as usize), true, frame, epochs);
    }
}

/// The frame end (modern_sound_trace_frame): flush, since the run may end by the process being stopped. The lock held.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_trace_frame_locked() {
    if ON.load(Ordering::Relaxed) == 0 {
        return;
    }
    fflush(st().file);
}
