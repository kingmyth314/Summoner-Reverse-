//! Round 14 of the Rust port, stage 1 (2026-12-22): five of the harness's instruments in Rust, RUST_TRACES_B. Notes:
//! src/rust/notes/traces_b.md.
//!
//! Host code (no Sum.exe original): the reference is the C++ writer of each, which stays compiled whole.
//! `[Debug] RustTraces` (helper_a's switch, read by the glue) picks the writer: 0 the C++ (the default), 1 this side,
//! 2 both, each into its own file; this side's name has ".rs" before the extension (agent\soundtrace.rs.txt), so the
//! files compare with `cmp` and the existing diff tools. The hooks stay where they were (the C++ entry points the game
//! calls from both languages); they hand the same events to both writers.
//!
//! - `sound`: modern/sound_trace.cpp's log ([Debug] SoundTrace);
//! - `file`: modern/file_trace.cpp ([Debug] FileTrace: the files written and the parsed tables);
//! - `globals`: modern/globals_image.cpp ([Debug] GlobalsImage, the second form);
//! - `startup`: modern/startup_lists.cpp ([Debug] StartupLists);
//! - `repro`: experimental/repro.cpp, the repeatable runs' clock and epoch (no file: under 2 the C++ drives and this
//!   side runs beside it on the same calls and compares, agent\reprocheck.txt);
//! - `fmt`: the number printing (difftested against the C runtime's printf: tools/rust-traces_b-difftest.mjs).
//!
//! `[Debug] RustTracesBFault=1..3` (test only) plants a fault in this side: 1 a wrong FNV seed, 2 a skipped field, 3 a
//! frame or epoch off by one (what each writer does with it: the notes). Each must make its file differ from the C++'s.
#![allow(clippy::missing_safety_doc)]

pub mod fmt;
#[cfg(not(test))]
pub mod layout;
#[cfg(not(test))]
#[macro_use]
pub mod sys;
#[cfg(not(test))]
pub mod sound;
#[cfg(not(test))]
pub mod file;
#[cfg(not(test))]
pub mod globals;
#[cfg(not(test))]
pub mod startup;
#[cfg(not(test))]
pub mod repro;

#[cfg(not(test))]
pub use imp::*;

#[cfg(not(test))]
mod imp {
    use super::fmt::Buf;
    use super::sys::*;
    use core::ffi::{c_char, c_int};

    static mut FAULT: c_int = -1;
    static mut LAYOUT_OK: c_int = -1;

    /// [Debug] RustTracesBFault (0 none), read once.
    pub unsafe fn fault() -> c_int {
        if FAULT < 0 {
            FAULT = tb_ini_int(cs!("Debug"), cs!("RustTracesBFault"), 0);
            if FAULT < 0 || FAULT > 3 {
                FAULT = 0;
            }
            if FAULT != 0 {
                let mut b: Buf<80> = Buf::new();
                b.s(b"traces_b: planted fault ").dec(FAULT).s(b" (RustTracesBFault)\0");
                tb_log(b.b.as_ptr() as *const c_char);
            }
        }
        FAULT
    }

    /// The layout table matches (checked once; logged when not).
    pub unsafe fn layout_ok() -> bool {
        if LAYOUT_OK < 0 {
            LAYOUT_OK = 1;
            if let Some(row) = super::layout::check() {
                LAYOUT_OK = 0;
                let mut b: Buf<120> = Buf::new();
                b.s(b"traces_b: the layout table does not match traces_b/layout.rs at row ").dec(row as c_int)
                    .s(b": the Rust writers are off\0");
                tb_log(b.b.as_ptr() as *const c_char);
            }
        }
        LAYOUT_OK == 1
    }

    /// The writer's side: 0 the C++ only, 1 this one only, 2 both.
    #[inline]
    pub unsafe fn mode() -> c_int {
        tb_rust_traces()
    }

    /// The path of a trace file: `<game folder>\<name>` (the C++'s `_snprintf(path, MAX_PATH, "%s\\%s")`, at most
    /// MAX_PATH - 1 bytes), with ".rs" before the extension when both writers run. Also creates `<game folder>\agent`
    /// (as the C++ does, whatever the name). NUL-terminated in `out`.
    pub unsafe fn trace_path(out: &mut [u8; MAX_PATH + 8], name: *const c_char) {
        let mut p: Buf<{ MAX_PATH * 2 }> = Buf::new();
        p.cstr(tb_dir() as *const u8).c(b'\\').cstr(name as *const u8);
        let mut n = p.n.min(MAX_PATH - 1);
        let mut b = [0u8; MAX_PATH + 8];
        b[..n].copy_from_slice(&p.b[..n]);
        let mut d: Buf<{ MAX_PATH + 8 }> = Buf::new();
        d.cstr(tb_dir() as *const u8).s(b"\\agent");
        let dn = d.n.min(MAX_PATH - 1);
        d.b[dn] = 0;
        CreateDirectoryA(d.b.as_ptr() as *const c_char, core::ptr::null_mut());
        if mode() == 2 {
            // ".rs" before the extension of the last part (after the last '\' or '/'), else at the end.
            let mut start = 0;
            for i in 0..n {
                if b[i] == b'\\' || b[i] == b'/' {
                    start = i + 1;
                }
            }
            let mut dot = n;
            for i in start..n {
                if b[i] == b'.' {
                    dot = i;
                }
            }
            let mut r = [0u8; MAX_PATH + 8];
            r[..dot].copy_from_slice(&b[..dot]);
            r[dot..dot + 3].copy_from_slice(b".rs");
            r[dot + 3..n + 3].copy_from_slice(&b[dot..n]);
            b = r;
            n += 3;
        }
        b[n] = 0;
        *out = b;
    }

    /// A C FILE opened as the C++ writers open theirs (text "w" or binary "wb", a full buffer of `buf` bytes).
    pub struct Out(pub *mut File);
    impl Out {
        pub const fn none() -> Out {
            Out(core::ptr::null_mut())
        }
        pub unsafe fn open(path: &[u8; MAX_PATH + 8], binary: bool, buf: usize) -> Out {
            let f = fopen(path.as_ptr() as *const c_char, if binary { cs!("wb") } else { cs!("w") });
            if !f.is_null() {
                setvbuf(f, core::ptr::null_mut(), 0 /* _IOFBF */, buf);
            }
            Out(f)
        }
        #[inline]
        pub unsafe fn w(&self, b: &[u8]) {
            if !b.is_empty() {
                fwrite(b.as_ptr() as *const core::ffi::c_void, 1, b.len(), self.0);
            }
        }
        #[inline]
        pub unsafe fn c(&self, c: u8) {
            self.w(&[c]);
        }
        pub unsafe fn flush(&self) {
            fflush(self.0);
        }
    }

    /// One log line (modern_log).
    pub unsafe fn log(b: &[u8]) {
        let mut l: Buf<1100> = Buf::new();
        l.s(&b[..b.len().min(1000)]).c(0);
        tb_log(l.b.as_ptr() as *const c_char);
    }
}
