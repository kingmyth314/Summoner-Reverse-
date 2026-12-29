//! Round 14 of the Rust port, stage 2 (2026-12-22): the features of the fixed and experimental builds in Rust, the host lane
//! "features" (RUST_HOST_FEATURES, cargo feature `host_features`). Notes: src/rust/notes/features_host.md.
//!
//! Host code (no Sum.exe original): src/decomp/experimental/ except controller.cpp (the keys lane) and repro.cpp (traces_b). This module
//! defines the public names the other modules call (by their C++ names: `#[export_name]`) and the shared data.
//!
//! - `config`: summonerfix.ini and experimental.log (exp_config.cpp);
//! - `gameopts`, `levelreverb`, `cheats`, `widescreen`, `hires`, `autosave`, `display`: one per file;
//! - `hooks`: exp_frame_begin / exp_frame_end / exp_level_loaded (exp_hooks.cpp);
//! - `pure`: the arithmetic and decisions its unit tests check.
#![allow(clippy::missing_safety_doc)]

pub mod pure;
/// Round 20 (2026-12-26): several quicksaves in turn.
pub mod quicksave;

#[cfg(not(test))]
#[macro_use]
pub mod sys;
/// Round 21 (2026-12-29): an interface larger than 100 % in play.
pub mod play_space;
#[cfg(not(test))]
pub mod config;
#[cfg(not(test))]
pub mod gameopts;
#[cfg(not(test))]
pub mod levelreverb;
#[cfg(not(test))]
pub mod cheats;
#[cfg(not(test))]
pub mod widescreen;
#[cfg(not(test))]
pub mod hires;
#[cfg(not(test))]
pub mod autosave;
#[cfg(not(test))]
pub mod display;
#[cfg(not(test))]
pub mod hooks;

