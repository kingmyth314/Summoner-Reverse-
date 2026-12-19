//! Round 11 of the parallel Rust port (2026-12-19): characters, harm: the damage, spell, status effect, stat and death
//! functions of game/living_entity.cpp (Sum.exe 0x44dbd0-0x46335f). src/rust/notes/char_harm.md has the pre-port check,
//! the ledger and the traps.
//!
//! Each `rs_char_harm_<name>` behaves as the C++ function of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD): an expression of more than one operation is
//! evaluated in f64 (`w`) and rounded at the store, the argument, the cast or the return; a single operation is written
//! in f32 (one rounding either way); an int operand goes to f64 directly.
//!
//! The order of the calls is part of the behaviour. Every call that changes the world, draws a random number or reads
//! what another call can change goes through a shim `char_harm_w_*` (modern/rust_char_harm.cpp), which the check build
//! records on the C++ side and replays here, comparing the arguments and the characters' bytes at every call. So the
//! code keeps the C++'s order of stores against calls too. `char_harm_p_*` are pure look-ups.
//!
//! The records are the C++'s: raw pointers only, every field read again where the C++ reads it again after a call.
//!
//! Files: `layout.rs` (a copy of char_records'), `ffi.rs` (constants, C++ data, shims), `maths.rs` (the arithmetic, with
//! host tests), `life.rs` (cooldowns, HP, AP, death, casting), `status.rs`, `spell_hit.rs`, `stats.rs` (and the console
//! commands). `cargo test` builds only layout and maths.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

#[path = "char_harm/layout.rs"]
pub mod layout;
#[path = "char_harm/maths.rs"]
pub mod maths;

#[cfg(not(test))]
#[path = "char_harm/ffi.rs"]
pub mod ffi;
#[cfg(not(test))]
#[path = "char_harm/life.rs"]
pub mod life;
#[cfg(not(test))]
#[path = "char_harm/spell_hit.rs"]
pub mod spell_hit;
#[cfg(not(test))]
#[path = "char_harm/stats.rs"]
pub mod stats;
#[cfg(not(test))]
#[path = "char_harm/status.rs"]
pub mod status;
