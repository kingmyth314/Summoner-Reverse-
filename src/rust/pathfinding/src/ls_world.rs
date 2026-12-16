//! Round 6 of the parallel Rust port (2026-12-16): the world map, random-level and Khosani level scripts
//! (game/level_script_worldmap.cpp, _rand_forest01, _rand_hills01, _rand_forestnite1, _rand_desert, _khosanistrng,
//! _khosanilab2; Sum.exe 0x4f2250-0x4fd6e1 in seven pieces). Notes: src/rust/notes/ls_world.md.
//!
//! 51 functions, one `rs_ls_world_<name>` export each, which behaves as the C++ function of the 64-bit player build
//! (clang x64, `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD). The 8 static initialisers of the
//! world map unit (a navpoint, a GameTimer, two console_command objects) stay in C++.
//!
//! - The world map's encounter code (the roll, the four pickers, the five navpoint searches) is logic over the
//!   navpoint table, the save's flags and rand. The check build compares the nine that write only what a snapshot can
//!   hold (modern/rust_ls_world.cpp); the stage 15 picker sets save flags (quest_evaluate, the refreshes) and is
//!   trace-only.
//! - Everything else (the hooks, the location setups, the cutscene ends, the actions, the console commands) changes the
//!   world: triggers, doors, NPCs, cutscenes, music, save flags, the level change. Trace-only.
//!
//! The data stays C++'s: the units' own globals by their plain names (`ffi.rs`), every other global and every call out
//! of the units through the `extern "C"` shims `ls_world_cb_*` of modern/rust_ls_world.cpp. The float arithmetic is
//! single operations except the navpoint distance (`vector3::len`, in f64 as the C++ evaluates it) and the leader's
//! map speed ((walk + run) * 0.5, in f64).
//!
//! Self-contained (only `crate::glue` items, which the stand-alone difftest root also has): tools/rust-ls_world-difftest.mjs
//! compiles this file alone with rustc. Under `cargo test` only the pure string helpers are compiled (`strs.rs`).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]

#[path = "ls_world/strs.rs"]
pub mod strs;

#[cfg(not(test))]
#[path = "ls_world/ffi.rs"]
pub mod ffi;
#[cfg(not(test))]
#[path = "ls_world/worldmap.rs"]
pub mod worldmap;
#[cfg(not(test))]
#[path = "ls_world/rand_levels.rs"]
pub mod rand_levels;
#[cfg(not(test))]
#[path = "ls_world/khosani.rs"]
pub mod khosani;

#[cfg(test)]
#[path = "ls_world/tests.rs"]
mod tests;

// ---- The counters (the glue's fn_names has the same order; include/engine/rust/ls_world_rust.h) ------------------

pub const C_WM_INIT: usize = 0;
pub const C_WM_SETUP_LENELE: usize = 1;
pub const C_WM_SETUP_MASAD: usize = 2;
pub const C_WM_SETUP_IONA: usize = 3;
pub const C_WM_SETUP_IKAEMOS: usize = 4;
pub const C_WM_SETUP_KHOSANI: usize = 5;
pub const C_WM_SETUP_JADETEMPLE: usize = 6;
pub const C_WM_SETUP_WOLONG: usize = 7;
pub const C_WM_SETUP_LIANGSHAN: usize = 8;
pub const C_WM_FRAME: usize = 9;
pub const C_WM_ROLL: usize = 10;
pub const C_WM_PICK_EARLY: usize = 11;
pub const C_WM_NEAR_HILLS: usize = 12;
pub const C_WM_NEAR_FOREST: usize = 13;
pub const C_WM_NEAR_GRASS: usize = 14;
pub const C_WM_PICK_STAGE4: usize = 15;
pub const C_WM_PICK_STAGE9: usize = 16;
pub const C_WM_NEAR_DESERT: usize = 17;
pub const C_WM_NEAR_ORENIAN: usize = 18;
pub const C_WM_PICK_STAGE15: usize = 19;
pub const C_WM_LEAVE: usize = 20;
pub const C_CMD_IW: usize = 21;
pub const C_CMD_RANDOM_ENCOUNTERS: usize = 22;
pub const C_F01_INIT: usize = 23;
pub const C_F01_FRAME: usize = 24;
pub const C_F01_INTRO_END: usize = 25;
pub const C_F01_DISMOUNT_END: usize = 26;
pub const C_F01_ESCAPE_END: usize = 27;
pub const C_F01_ACTION: usize = 28;
pub const C_H01_INIT: usize = 29;
pub const C_H01_FRAME: usize = 30;
pub const C_H01_INTRO_END: usize = 31;
pub const C_H01_DISMOUNT_END: usize = 32;
pub const C_H01_ESCAPE_END: usize = 33;
pub const C_H01_GOTO_KHOSANI: usize = 34;
pub const C_H01_ACTION: usize = 35;
pub const C_FN1_INIT: usize = 36;
pub const C_FN1_FRAME: usize = 37;
pub const C_FN1_INTRO_END: usize = 38;
pub const C_FN1_DISMOUNT_END: usize = 39;
pub const C_FN1_ESCAPE_END: usize = 40;
pub const C_DESERT_INIT: usize = 41;
pub const C_KS_INIT: usize = 42;
pub const C_KS_FRAME: usize = 43;
pub const C_KS_TALKED_TO_PORTAL: usize = 44;
pub const C_KS_ACTION: usize = 45;
pub const C_KL2_INIT: usize = 46;
pub const C_KL2_FRAME: usize = 47;
pub const C_KL2_PYRULSTART: usize = 48;
pub const C_KL2_INTRO_END: usize = 49;
pub const C_KL2_DEATH_END: usize = 50;
pub const C_FUNCTIONS: usize = 51;
/// Events (after the functions): the stage 4 picker about to read the name of a NULL nearest navpoint (the original's
/// crash when the map has no `$hills` navpoint and none of the three kinds is nearer than 10000); a boss rider about
/// to be read through NULL (forestnite1, hills01: the original does not check); the serpent rider NULL (checked).
pub const C_EV_NEAREST_NULL: usize = 51;
pub const C_EV_RIDER_NULL: usize = 52;
pub const C_EV_SERPENT_RIDER_NULL: usize = 53;
pub const C_COUNT: usize = 54;

rs_counters!(rs_ls_world_counters, LsWorldCounters, C_COUNT);
