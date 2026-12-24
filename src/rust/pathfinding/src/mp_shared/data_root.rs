//! The second crate root of tools/rust-mp_shared-difftest.mjs (2026-12-23, round 15): mp_stub's data alone, as one object whose
//! symbols the tool renames to stub_<name>, so the test can compare the button tables with the C++ units'. Not part of the game.
#![no_std]

#[path = "types.rs"]
pub mod types;
pub mod mp_shared {
    pub use super::types::*;
}
#[path = "../mp_stub/data.rs"]
pub mod data;
