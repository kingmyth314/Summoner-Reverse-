//! Round 14 stage 2 (2026-12-22), the host lane `display`: modern/display.cpp (the window modes, exclusive mode, the viewport
//! and mouse mapping, the bars, captures), modern/gamma.cpp (the brightness pass with OpenGL 2.0, the monitor's gamma ramp, the
//! fast-mode badge) and modern/host.cpp (the ini, the address table, the log, the round 14 switches) in Rust, for
//! `tools/link-build.mjs --rust` / `--rust-check` / `--retire` (C++ define RUST_HOST_DISPLAY, cargo feature `host_display`).
//! Notes: src/rust/notes/display_host.md.
//!
//! The units have no Sum.exe original: the reference is the C++ host, kept whole behind `[Debug] RustHost=0` (its public
//! functions renamed cpp_*; the glue modern/rust_host_display.cpp defines the public C++ names and picks the side). The Rust
//! keeps the C++'s behaviour, its log lines and its host trace lines byte for byte.
//!
//! - `host`: modern_host_init (the Rust reads RustHost itself, first), the log, the ini, the address table, and the extern "C"
//!   switches `modern_rust_host` / `modern_rust_traces` / `modern_rust_trace_path`, whose public names are the Rust's;
//! - `display`, `gamma`: the rest, with raw statics only (Windows re-enters the host from SetWindowPos and the display changes);
//! - `pure`, `cfmt`: the arithmetic and the printf conversions, unit-tested and difftested against the C++ expressions and the
//!   C runtime (host_display/difftest.cpp, tools/host-display-difftest.mjs).
//!
//! `[Debug] RustDisplayFault=1..3` (test only, under RustHost=1): 1 every mapped viewport one pixel to the right, 2 the window
//! one pixel narrower, 3 the bars dark blue. All three are in the forwarding (the arguments given to OpenGL and Win32).
#![allow(non_upper_case_globals, non_snake_case, clippy::missing_safety_doc, static_mut_refs)]

pub mod cfmt;
pub mod pure;
#[cfg(not(test))]
mod sys;
#[cfg(not(test))]
pub mod display;
#[cfg(not(test))]
pub mod gamma;
#[cfg(not(test))]
pub mod host;
