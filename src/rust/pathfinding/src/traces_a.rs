//! Round 14 stage 1 of the Rust port (2026-12-22): three instruments of the test harness in Rust, RUST_TRACES_A (cargo
//! feature traces_a): the screen trace (modern/screen_trace.cpp), GrTrace (modern/gr_trace.cpp) and PixTrace
//! (modern/pix_trace.cpp). Notes: src/rust/notes/traces_a.md.
//!
//! Host code (no Sum.exe original): the reference is the C++ writers, which stay compiled whole under cpp_* names. The
//! glue (src/decomp/modern/rust_traces_a.cpp) picks the writer by [Debug] RustTraces (helper_a's switch): 0 the C++
//! writers, 1 these, 2 both on the same calls, each with its own file (this side's with ".rs" before the extension);
//! the files must be byte-identical.
//!
//! - `fields`: the game's data, read through a table of compiler-made descriptors (offsetof, size, kind; round 6's
//!   harness device);
//! - `out`: the hashes and the number printing (pure; tools/rust-traces_a-difftest.mjs checks them against the C++'s
//!   own hashers and the C runtime's printf);
//! - `sys`: the C runtime's stdio, OpenGL, the glue's shims;
//! - `screen`, `gr`, `pix`: the three writers.
//!
//! [Debug] RustTracesAFault=1..3 (test-only) plants a fault in all three Rust writers: 1 a wrong hash seed, 2 a skipped
//! field, 3 an epoch (screen, Gr) or a frame (Pix) off by one; the file comparison must catch each.
#![allow(clippy::missing_safety_doc)]

pub mod fields_list;
pub mod out;
#[cfg(not(test))]
pub mod fields;
#[cfg(not(test))]
#[macro_use]
pub mod sys;
#[cfg(not(test))]
pub mod gr;
#[cfg(not(test))]
pub mod pix;
#[cfg(not(test))]
pub mod screen;

/// The descriptor table matches traces_a/fields_list.rs, and lobj_face's bit fields are where the Rust reads them;
/// else the Rust writers stay off (logged once).
#[cfg(not(test))]
pub(crate) unsafe fn table_ok() -> bool {
    static mut OK: i32 = -1;
    if OK < 0 {
        let bad = fields::check();
        let probe = fields::v(fields::K_LF_WORD) as i32;
        OK = (bad < 0 && probe == 0x05ff_fffe) as i32;
        if OK == 0 {
            let mut b = out::Fixed::<200>::new();
            use out::Sink;
            if bad >= 0 {
                b.put(b"rust traces_a: the field table does not match traces_a/fields_list.rs at entry ");
                out::d(&mut b, bad as i64);
            } else {
                b.put(b"rust traces_a: lobj_face's bit fields are not where the Rust reads them (probe ");
                out::x(&mut b, probe as u32 as u64, 8);
                b.put(b")");
            }
            b.put(b": the Rust writers are off");
            sys::ta_log(b.as_ptr());
        }
    }
    OK == 1
}
