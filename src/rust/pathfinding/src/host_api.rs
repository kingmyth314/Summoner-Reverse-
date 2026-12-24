//! The host's settings, folder and log for the instruments (round 15, harness, 2026-12-23; src/rust/notes/harness_r15.md): what
//! each instrument's own C++ wrappers (`tb_*`, `gl_trace_rs_*`, `ds_trace_host_*`) gave it, bound straight to the host's public
//! names (modern/modern.h), or, under `retired_host_display`, to the Rust host's exports. Used by the round 15 modules and, in
//! the `--retire` build, by gl_trace.rs and ds_trace.rs in place of those wrappers.
#![allow(dead_code, clippy::missing_safety_doc)]

use core::ffi::{c_char, c_int};

#[cfg(not(feature = "retired_host_display"))]
extern "C" {
    #[link_name = "_Z11modern_hostv"]
    fn c_host() -> bool;
    #[link_name = "_Z14modern_ini_intPKcS0_i"]
    fn c_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[link_name = "_Z14modern_ini_strPKcS0_S0_Pci"]
    fn c_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    #[link_name = "_Z10modern_dirv"]
    fn c_dir() -> *const c_char;
    #[link_name = "_Z10modern_logPKcz"]
    fn c_log(fmt: *const c_char, ...);
}
#[cfg(feature = "retired_host_display")]
extern "C" {
    #[link_name = "rs_host_display_host"]
    fn c_host() -> c_int;
    #[link_name = "rs_host_display_ini_int"]
    fn c_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[link_name = "rs_host_display_ini_str"]
    fn c_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    #[link_name = "rs_host_display_dir"]
    fn c_dir() -> *const c_char;
    #[link_name = "rs_host_display_log"]
    fn c_log(line: *const c_char);
}

/// modern_host(): the in-source host is on (SummonerFix is not loaded).
pub unsafe fn host() -> c_int {
    #[cfg(not(feature = "retired_host_display"))]
    {
        c_host() as c_int
    }
    #[cfg(feature = "retired_host_display")]
    {
        c_host()
    }
}
pub unsafe fn ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int {
    c_ini_int(sec, key, def)
}
pub unsafe fn ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int) {
    c_ini_str(sec, key, def, out, size)
}
pub unsafe fn dir() -> *const c_char {
    c_dir()
}
/// modern_log("%s", line).
pub unsafe fn log(line: *const c_char) {
    #[cfg(not(feature = "retired_host_display"))]
    c_log(c"%s".as_ptr(), line);
    #[cfg(feature = "retired_host_display")]
    c_log(line);
}

/// A text line on the stack; what does not fit is cut.
pub struct Text<const N: usize> {
    pub b: [u8; N],
    pub n: usize,
}
impl<const N: usize> Text<N> {
    pub const fn new() -> Self {
        Text { b: [0; N], n: 0 }
    }
    /// One byte is kept for the terminating NUL (`as_ptr`).
    pub fn s(&mut self, t: &[u8]) -> &mut Self {
        for &c in t {
            if self.n + 1 < N {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
        self
    }
    /// `%s` of a C string.
    pub unsafe fn cstr(&mut self, mut p: *const c_char) -> &mut Self {
        while !p.is_null() && *p != 0 {
            self.s(&[*p as u8]);
            p = p.add(1);
        }
        self
    }
    /// `%llu`
    pub fn u(&mut self, mut v: u64) -> &mut Self {
        let mut t = [0u8; 20];
        let mut k = 20;
        loop {
            k -= 1;
            t[k] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.s(&t[k..])
    }
    /// `%lld` (and `%d` of an int)
    pub fn d(&mut self, v: i64) -> &mut Self {
        if v < 0 {
            self.s(b"-");
        }
        self.u(v.unsigned_abs())
    }
    pub fn bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
    pub fn as_ptr(&mut self) -> *const c_char {
        self.b[self.n.min(N - 1)] = 0;
        self.b.as_ptr() as *const c_char
    }
}

/// Win32's SRW lock (one pointer, zero at the start).
#[repr(transparent)]
pub struct Srw(core::cell::UnsafeCell<usize>);
unsafe impl Sync for Srw {}
#[link(name = "kernel32")]
extern "system" {
    fn AcquireSRWLockExclusive(l: *mut usize);
    fn ReleaseSRWLockExclusive(l: *mut usize);
}
impl Srw {
    pub const fn new() -> Self {
        Srw(core::cell::UnsafeCell::new(0))
    }
    /// Held until the guard is dropped.
    pub fn lock(&self) -> SrwGuard<'_> {
        unsafe { AcquireSRWLockExclusive(self.0.get()) };
        SrwGuard(self)
    }
}
pub struct SrwGuard<'a>(&'a Srw);
impl Drop for SrwGuard<'_> {
    fn drop(&mut self) {
        unsafe { ReleaseSRWLockExclusive(self.0 .0.get()) };
    }
}
