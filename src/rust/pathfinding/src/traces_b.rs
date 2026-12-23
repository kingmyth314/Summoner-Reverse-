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
//! - `hooks` (round 15): the public names of the sound library's functions, which call `sound` around the bodies;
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
pub mod layout_values;
#[cfg(not(test))]
#[macro_use]
pub mod sys;
#[cfg(not(test))]
pub mod sound;
#[cfg(not(test))]
pub mod hooks;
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
mod imp;
