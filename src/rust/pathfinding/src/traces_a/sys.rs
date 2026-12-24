//! traces_a's calls out: the C runtime's stdio (the same fopen / setvbuf / fflush the C++ writers use, so the files are
//! text-mode files with CR LF line ends, as theirs), OpenGL (PixTrace's read of the back buffer), and the glue's ta_*
//! shims (modern/rust_traces_a.cpp).
#![allow(dead_code)]

use core::ffi::{c_char, c_int, c_void};

use super::out::Sink;

#[repr(C)]
pub struct File {
    _opaque: [u8; 0],
}

extern "C" {
    pub fn fopen(name: *const c_char, mode: *const c_char) -> *mut File;
    pub fn fclose(f: *mut File) -> c_int;
    pub fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut File) -> usize;
    pub fn fflush(f: *mut File) -> c_int;
    pub fn fgets(s: *mut c_char, n: c_int, f: *mut File) -> *mut c_char;
    pub fn setvbuf(f: *mut File, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
    pub fn malloc(n: usize) -> *mut c_void;
    pub fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    pub fn free(p: *mut c_void);
    pub fn abort() -> !;
}
pub const IOFBF: c_int = 0;

#[link(name = "kernel32")]
extern "system" {
    pub fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> i32;
}

// OpenGL 1.1 (opengl32.dll itself, not the shims: as modern/pix_trace.cpp, nothing of PixTrace reaches GlTrace).
pub const GL_PACK_ALIGNMENT: u32 = 0x0D05;
pub const GL_READ_BUFFER: u32 = 0x0C02;
pub const GL_BACK: u32 = 0x0405;
pub const GL_SCISSOR_TEST: u32 = 0x0C11;
pub const GL_COLOR_CLEAR_VALUE: u32 = 0x0C22;
pub const GL_SCISSOR_BOX: u32 = 0x0C10;
pub const GL_RGBA: u32 = 0x1908;
pub const GL_BGRA_EXT: u32 = 0x80E1;
pub const GL_UNSIGNED_BYTE: u32 = 0x1401;
pub const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
#[link(name = "opengl32")]
extern "system" {
    pub fn glGetIntegerv(pname: u32, out: *mut i32);
    pub fn glGetFloatv(pname: u32, out: *mut f32);
    pub fn glPixelStorei(pname: u32, v: i32);
    pub fn glReadBuffer(mode: u32);
    pub fn glReadPixels(x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32, px: *mut c_void);
    pub fn glIsEnabled(cap: u32) -> u8;
    pub fn glEnable(cap: u32);
    pub fn glDisable(cap: u32);
    pub fn glScissor(x: i32, y: i32, w: i32, h: i32);
    pub fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    pub fn glClear(mask: u32);
}

// The glue (modern/rust_traces_a.cpp).
extern "C" {
    pub fn ta_host() -> c_int;
    #[cfg_attr(feature = "retired_traces_a", link_name = "rs_host_display_ini_int")] pub fn ta_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[cfg_attr(feature = "retired_traces_a", link_name = "rs_host_display_ini_str")] pub fn ta_ini_str(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    #[cfg_attr(feature = "retired_traces_a", link_name = "rs_host_display_dir")] pub fn ta_dir() -> *const c_char;
    pub fn ta_log(line: *const c_char);
    pub fn ta_gl_shim_mode() -> c_int;
    #[cfg_attr(feature = "retired_traces_a", link_name = "rs_bitmaps_get_filename")] pub fn ta_bm_filename(bm: c_int) -> *const c_char;
    #[cfg_attr(feature = "retired_traces_a", link_name = "rs_bitmaps_get_dimensions")] pub fn ta_bm_dimensions(bm: c_int, w: *mut c_int, h: *mut c_int);
    pub fn ta_bm_anim_frame(bm: c_int) -> c_int;
    pub fn ta_credits_timer_valid() -> c_int;
}

/// A C string literal.
macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}
pub(crate) use cs;

/// `[Debug] key` as an int.
pub unsafe fn ini(key: *const c_char, def: i32) -> i32 {
    ta_ini_int(cs!("Debug"), key, def)
}

/// The fault planted for the negative control, `[Debug] RustTracesAFault=1..3` (0 none): 1 a wrong hash seed, 2 a
/// skipped field, 3 an epoch (screen, Gr) or a frame (Pix) off by one. Test-only; read once.
pub unsafe fn fault() -> i32 {
    static mut F: i32 = -1;
    if F < 0 {
        F = ini(cs!("RustTracesAFault"), 0);
        if F > 0 {
            let mut b = super::out::Fixed::<120>::new();
            b.put(b"rust traces_a: planted fault ");
            super::out::d(&mut b, F as i64);
            b.put(b" ([Debug] RustTracesAFault, a test of the check)");
            ta_log(b.as_ptr());
        }
    }
    F
}

/// The writer's path from a key's value as the C++ forms it, then with ".rs" before the extension under RustTraces=2
/// (glue::trace_path_for). `abs`: the value is used as it is when absolute (a drive letter, or also `\\` when unc).
/// Creates `<game>\agent` as the C++ does when the name is relative. NUL-terminated; false if it does not fit.
pub unsafe fn trace_path(name: &[u8], abs_unc: bool, always_dir: bool, out: &mut [u8; 260]) -> bool {
    let n = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    let name = &name[..n];
    let mut p = super::out::Fixed::<260>::new();
    let dir = cstr_bytes(ta_dir());
    let absolute = n >= 2 && (name[1] == b':' || (abs_unc && name[0] == b'\\' && name[1] == b'\\'));
    if always_dir || !absolute {
        let mut a = super::out::Fixed::<260>::new();
        a.put(dir);
        a.put(b"\\agent");
        CreateDirectoryA(a.as_ptr(), core::ptr::null_mut());
    }
    if absolute && !always_dir {
        p.put(name);
    } else {
        p.put(dir);
        p.put(b"\\");
        p.put(name);
    }
    let mut z = [0u8; 261];
    z[..p.n].copy_from_slice(p.as_bytes());
    crate::glue::trace_path_for(&z[..p.n + 1], out).is_some()
}

pub unsafe fn cstr_bytes<'a>(p: *const c_char) -> &'a [u8] {
    if p.is_null() {
        return &[];
    }
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    core::slice::from_raw_parts(p as *const u8, n)
}

/// A log line built in a buffer.
pub unsafe fn log(b: &super::out::Fixed<512>) {
    ta_log(b.as_ptr());
}

/// An output file: every byte goes straight into the C runtime's stream (fwrite), whose buffer is set as the C++ sets its
/// own, so the bytes, their order and what is still in the stream's buffer when the process ends (the C runtime flushes it
/// at exit) are the C++ writer's. (Until 2026-12-22 19:45 the bytes went through a buffer of this side first, which nothing
/// drained at exit: GrTraceCalls' C lines after the last frame were lost, game-lightmaps-walk, the game agent's t2 runs.)
pub struct Out {
    pub f: *mut File,
}

impl Out {
    pub const fn none() -> Out {
        Out { f: core::ptr::null_mut() }
    }
    /// fopen(path, "w") and setvbuf(_IOFBF, size); false if it cannot be opened.
    pub unsafe fn open(&mut self, path: *const c_char, vbuf: usize) -> bool {
        self.f = fopen(path, cs!("w"));
        if self.f.is_null() {
            return false;
        }
        setvbuf(self.f, core::ptr::null_mut(), IOFBF, vbuf);
        true
    }
    pub fn is_open(&self) -> bool {
        !self.f.is_null()
    }
    pub unsafe fn flush(&mut self) {
        if !self.f.is_null() {
            fflush(self.f);
        }
    }
}

impl Sink for Out {
    fn put(&mut self, b: &[u8]) {
        if !self.f.is_null() && !b.is_empty() {
            unsafe { fwrite(b.as_ptr() as *const c_void, 1, b.len(), self.f) };
        }
    }
}
