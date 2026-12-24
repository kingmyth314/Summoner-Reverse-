//! `[Debug] FillAlloc` and `[Debug] AllocTrace` (modern/repro.cpp, include/modern/repro_alloc.h): `modern_alloc_note`, called for every
//! block the game's allocator hands out while `modern_alloc_hooks` is not 0 (-1: the keys are not read yet).
//!
//! The first allocation comes before WinMain, so the keys are read here straight from the ini, `RustTraces` among them (0 the C++
//! writer, 1 this one, 2 both, into `alloctrace.rs.txt`; both under one lock then, so that another thread's block cannot fall
//! between the two counts). Win32 and the C runtime only: nothing here may reach the game's operator new.
#[cfg(not(feature = "retired_harness"))]
use super::api::Srw;
use super::api::Text;
use super::fault;
use core::cell::UnsafeCell;
use core::ffi::{c_char, c_int, c_uint, c_void};
use core::sync::atomic::{AtomicI32, AtomicU64, Ordering};

const MAX_PATH: usize = 260;

extern "C" {
    static exp_repro_epochs: c_int;
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn fflush(f: *mut c_void) -> c_int;
    fn setvbuf(f: *mut c_void, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
    fn atoi(s: *const c_char) -> c_int;
    fn strtol(s: *const c_char, end: *mut *mut c_char, base: c_int) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleFileNameA(m: *mut c_void, out: *mut c_char, n: u32) -> u32;
    fn GetPrivateProfileStringA(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, n: u32, file: *const c_char) -> u32;
    fn GetPrivateProfileIntA(sec: *const c_char, key: *const c_char, def: c_int, file: *const c_char) -> u32;
    fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
    fn GetCurrentThreadId() -> u32;
    fn Sleep(ms: u32);
}
#[cfg(not(feature = "retired_harness"))]
extern "C" {
    /// modern/repro.cpp's (the C++ allocator's macro reads it too).
    static mut modern_alloc_hooks: c_int;
    fn cpp_modern_alloc_note(kind: c_int, size: u64, pool: *const c_void, offset: c_uint, p: *mut c_void);
}
#[cfg(feature = "retired_harness")]
#[no_mangle]
pub static mut modern_alloc_hooks: c_int = -1;

struct State {
    fill: c_int,
    file: *mut c_void, // not null: AllocTrace is on
    main: u32,
    ordinal: u64,
    epoch_written: c_int,
    traces: c_int,
}
struct Cell(UnsafeCell<State>);
unsafe impl Sync for Cell {} // set once in load; the counters are the main thread's
static S: Cell = Cell(UnsafeCell::new(State { fill: -1, file: core::ptr::null_mut(), main: 0, ordinal: 0, epoch_written: -1, traces: 0 }));
static OTHERS: AtomicU64 = AtomicU64::new(0);
/// 0 not read, 1 being read, 2 read.
static LOADED: AtomicI32 = AtomicI32::new(0);
#[cfg(not(feature = "retired_harness"))]
static DUAL: Srw = Srw::new();

unsafe fn load() {
    if LOADED.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire).is_err() {
        while LOADED.load(Ordering::Acquire) != 2 {
            Sleep(0);
        }
        return;
    }
    let s = &mut *S.0.get();
    let mut dir = [0 as c_char; MAX_PATH];
    let n = GetModuleFileNameA(core::ptr::null_mut(), dir.as_mut_ptr(), MAX_PATH as u32) as usize;
    if n != 0 && n < MAX_PATH {
        read_keys(s, &mut dir[..n + 1]);
    }
    s.main = GetCurrentThreadId();
    // Under RustTraces 0 and 2 the C++ side's own reading sets the hooks (the same keys, the same answer).
    if s.traces == 1 {
        modern_alloc_hooks = (s.fill >= 0 || !s.file.is_null()) as c_int;
    }
    LOADED.store(2, Ordering::Release);
}

unsafe fn read_keys(s: &mut State, dir: &mut [c_char]) {
    if let Some(k) = dir.iter().rposition(|&c| c == b'\\' as c_char) {
        dir[k] = 0;
    }
    let mut ini = Text::<MAX_PATH>::new();
    ini.cstr(dir.as_ptr()).s(b"\\summonerfix.ini");
    let ini = ini.as_ptr();
    let dbg = c"Debug".as_ptr();
    let get = |key: *const c_char, def: *const c_char, out: &mut [c_char]| {
        GetPrivateProfileStringA(dbg, key, def, out.as_mut_ptr(), out.len() as u32, ini);
    };
    #[cfg(feature = "retired_harness")]
    {
        s.traces = 1;
    }
    #[cfg(not(feature = "retired_harness"))]
    {
        let t = GetPrivateProfileIntA(dbg, c"RustTraces".as_ptr(), 0, ini) as c_int;
        s.traces = if (0..=2).contains(&t) { t } else { 0 };
    }
    // Repeatable runs only (experimental/repro.cpp's keys, read the same way).
    let (mut seed, mut dt, mut buf) = ([0 as c_char; 32], [0 as c_char; 32], [0 as c_char; 64]);
    get(c"FixedSeed".as_ptr(), c"".as_ptr(), &mut seed);
    get(c"FixedFrameTime".as_ptr(), c"".as_ptr(), &mut dt);
    let repeatable = (seed[0] != 0 && atoi(seed.as_ptr()) != -1) || dt[0] != 0;
    get(c"FillAlloc".as_ptr(), c"".as_ptr(), &mut buf);
    if buf[0] != 0 && repeatable {
        let v = strtol(buf.as_ptr(), core::ptr::null_mut(), 0);
        if (0..=255).contains(&v) {
            s.fill = v;
        }
    }
    if !repeatable || s.traces == 0 || GetPrivateProfileIntA(dbg, c"AllocTrace".as_ptr(), 0, ini) == 0 {
        return;
    }
    let mut name = [0 as c_char; MAX_PATH];
    get(c"AllocTraceFile".as_ptr(), c"agent\\alloctrace.txt".as_ptr(), &mut name);
    let mut path = Text::<MAX_PATH>::new();
    path.cstr(dir.as_ptr()).s(b"\\agent");
    CreateDirectoryA(path.as_ptr(), core::ptr::null_mut());
    let mut path = Text::<MAX_PATH>::new();
    path.cstr(dir.as_ptr()).s(b"\\").cstr(name.as_ptr());
    let mut dual = [0u8; MAX_PATH + 8];
    let mut p = path.as_ptr();
    if s.traces == 2 && super::super::glue::trace_path_rs(path.bytes(), &mut dual).is_some() {
        p = dual.as_ptr() as *const c_char;
    }
    s.file = fopen(p, c"w".as_ptr());
    if !s.file.is_null() {
        setvbuf(s.file, core::ptr::null_mut(), 0 /* _IOFBF */, 1 << 16);
        let mut l = Text::<64>::new();
        l.s(b"# alloctrace 1: FillAlloc ").d(s.fill as i64).s(b"\n");
        put(s.file, l.bytes());
    }
}

unsafe fn put(f: *mut c_void, b: &[u8]) {
    fwrite(b.as_ptr() as *const c_void, 1, b.len(), f);
}

unsafe fn rs_note(kind: c_int, size: u64, pool: *const c_void, offset: c_uint, p: *mut c_void) {
    let s = &mut *S.0.get();
    if p.is_null() {
        return;
    }
    if s.fill >= 0 {
        core::ptr::write_bytes(p as *mut u8, s.fill as u8, size as usize);
    }
    if s.file.is_null() {
        return;
    }
    if GetCurrentThreadId() != s.main {
        OTHERS.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let mut l = Text::<200>::new();
    if s.epoch_written != exp_repro_epochs {
        s.epoch_written = exp_repro_epochs;
        l.s(b"# other threads so far: ").u(OTHERS.load(Ordering::Relaxed)).s(b"\nE ").d(s.epoch_written as i64).s(b"\n");
        put(s.file, l.bytes());
        fflush(s.file);
        l = Text::new();
    }
    s.ordinal += 1;
    let size = if fault() == 3 { size + 1 } else { size };
    l.u(s.ordinal).s(if kind == 0 { b" h " } else { b" m " }).u(size);
    if kind != 0 {
        // the Mempool's name: 16 bytes at +0x10 (allocators.rs `Mempool`; Mempool::Copy's strcpy writes it)
        l.s(b" ");
        let name = core::slice::from_raw_parts((pool as *const u8).add(0x10), 16);
        let n = name.iter().position(|&c| c == 0).unwrap_or(16);
        if n == 0 {
            l.s(b"-");
        }
        for &c in &name[..n] {
            l.s(&[if c == b' ' { b'_' } else { c }]);
        }
        l.s(b" ").u(offset as u64);
    }
    l.s(b"\n");
    put(s.file, l.bytes());
    if s.ordinal & 255 == 0 {
        fflush(s.file);
    }
}

#[no_mangle]
pub unsafe extern "C" fn modern_alloc_note(kind: c_int, size: u64, pool: *const c_void, offset: c_uint, p: *mut c_void) {
    if LOADED.load(Ordering::Acquire) != 2 {
        load();
    }
    match (*S.0.get()).traces {
        #[cfg(not(feature = "retired_harness"))]
        0 => cpp_modern_alloc_note(kind, size, pool, offset, p),
        #[cfg(not(feature = "retired_harness"))]
        2 => {
            let _g = DUAL.lock();
            cpp_modern_alloc_note(kind, size, pool, offset, p);
            rs_note(kind, size, pool, offset, p);
        }
        _ => rs_note(kind, size, pool, offset, p),
    }
}
