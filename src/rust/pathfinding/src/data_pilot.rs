//! Round 12 of the parallel Rust port (2026-12-20): the data pilot: one unit's variables defined in Rust (round 12's pilot for round 13).
//!
//! Only with the cargo feature `data_pilot`, which link-build sets for `--define RUST_DATA_PILOT` (never for a normal `--rust`). The C++
//! definitions of game/new_journal.cpp's 37 data objects are then compiled out (`#ifndef RUST_DATA_PILOT`), and these define them, with
//! the same type layout, size, alignment and start value. 36 come unedited from `tools/data-to-rust.mjs` (journal_gen.rs); one is by hand
//! below. Notes: src/rust/notes/pilots-r12.md.

