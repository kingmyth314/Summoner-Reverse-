//! The movie host's calls out (round 14 stage 2, notes/movies_host.md): the C runtime, kernel32 and winmm, declared by hand
//! so the same file builds in the game's library and in tools/rust-movies-difftest.mjs's crate (rustc alone, no
//! windows-sys), and the glue's `mv_*` (src/decomp/modern/rust_movies.cpp in the game; the difftest's driver out of it).
#![allow(dead_code, non_snake_case, non_camel_case_types)]

use core::ffi::{c_char, c_int, c_void};

pub const MAX_PATH: usize = 260;

#[repr(C)]
pub struct File {
    _opaque: [u8; 0],
}

extern "C" {
    pub fn fopen(name: *const c_char, mode: *const c_char) -> *mut File;
    pub fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut File) -> usize;
    pub fn fflush(f: *mut File) -> c_int;
    pub fn malloc(n: usize) -> *mut c_void;
    pub fn calloc(n: usize, size: usize) -> *mut c_void;
    pub fn free(p: *mut c_void);
    pub fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    pub fn fread(p: *mut c_void, size: usize, n: usize, f: *mut File) -> usize;
    pub fn fclose(f: *mut File) -> c_int;
    pub fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void;
}
pub(crate) use crate::glue::cfmt::sprintf;

pub type HMODULE = *mut c_void;
pub type HWAVEOUT = *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    pub fn LoadLibraryA(name: *const c_char) -> HMODULE;
    pub fn GetProcAddress(m: HMODULE, name: *const c_char) -> *mut c_void;
    pub fn QueryPerformanceCounter(c: *mut i64) -> i32;
    pub fn QueryPerformanceFrequency(f: *mut i64) -> i32;
    pub fn Sleep(ms: u32);
    pub fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
}

/// `WAVEHDR` (mmeapi.h), x64: 48 bytes.
#[repr(C)]
pub struct WAVEHDR {
    pub lpData: *mut u8,
    pub dwBufferLength: u32,
    pub dwBytesRecorded: u32,
    pub dwUser: usize,
    pub dwFlags: u32,
    pub dwLoops: u32,
    pub lpNext: *mut WAVEHDR,
    pub reserved: usize,
}
const _: () = assert!(core::mem::size_of::<WAVEHDR>() == 48);

/// `WAVEFORMATEX` (mmeapi.h, packed to 1): 18 bytes.
#[repr(C, packed(1))]
pub struct WAVEFORMATEX {
    pub wFormatTag: u16,
    pub nChannels: u16,
    pub nSamplesPerSec: u32,
    pub nAvgBytesPerSec: u32,
    pub nBlockAlign: u16,
    pub wBitsPerSample: u16,
    pub cbSize: u16,
}
const _: () = assert!(core::mem::size_of::<WAVEFORMATEX>() == 18);

/// `MMTIME` (mmsyscom.h, packed to 1): the type and an 8-byte union; bink.cpp reads `u.sample`.
#[repr(C, packed(1))]
pub struct MMTIME {
    pub wType: u32,
    pub u: [u32; 2],
}
const _: () = assert!(core::mem::size_of::<MMTIME>() == 12);

pub const WAVE_FORMAT_PCM: u16 = 1;
pub const WAVE_MAPPER: u32 = 0xffff_ffff;
pub const CALLBACK_NULL: u32 = 0;
pub const MMSYSERR_NOERROR: u32 = 0;
pub const WHDR_DONE: u32 = 1;
pub const TIME_SAMPLES: u32 = 2;

#[link(name = "winmm")]
extern "system" {
    pub fn waveOutOpen(h: *mut HWAVEOUT, dev: u32, wf: *const WAVEFORMATEX, cb: usize, inst: usize, flags: u32) -> u32;
    pub fn waveOutPrepareHeader(h: HWAVEOUT, w: *mut WAVEHDR, n: u32) -> u32;
    pub fn waveOutUnprepareHeader(h: HWAVEOUT, w: *mut WAVEHDR, n: u32) -> u32;
    pub fn waveOutWrite(h: HWAVEOUT, w: *mut WAVEHDR, n: u32) -> u32;
    pub fn waveOutReset(h: HWAVEOUT) -> u32;
    pub fn waveOutClose(h: HWAVEOUT) -> u32;
    pub fn waveOutGetPosition(h: HWAVEOUT, t: *mut MMTIME, n: u32) -> u32;
}

// The glue: the host's settings and log (modern_ini_int, modern_ini_str, modern_dir, modern_log("%s")).
extern "C" {
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_host_display_ini_int")] pub fn mv_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_host_display_ini_str")] pub fn mv_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_host_display_dir")] pub fn mv_dir() -> *const c_char;
    pub fn mv_log(s: *const c_char);
}

/// A C string literal.
macro_rules! mvs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}
pub(crate) use mvs;
