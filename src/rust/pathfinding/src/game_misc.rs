//! Round 7 of the parallel Rust port (2026-12-16): the module game_misc, eight small game units of "the rest"
//! (round7-plan.md, lane 1). Notes: src/rust/notes/game_misc.md.
//!
//! - `gameseq.rs`: game/unnamed_gameseq_0x401000.cpp (the state sequencer, GameTick), _handleslots_0x4a3640.cpp and
//!   _containers_0x489730.cpp;
//! - `effectstream.rs`: game/unnamed_effectstream_0x440400.cpp (the asynchronous effect streamer);
//! - `cutscene.rs`: game/unnamed_cutscene_script_0x4ed050.cpp (four of its six functions);
//! - `lobj.rs`: game/unnamed_lobj_raycast_0x4ae890.cpp (rays and swept spheres against the level objects);
//! - `levels.rs`: game/unnamed_rand_levels_0x4ee840.cpp (seven random-encounter level scripts) and
//!   _level_complete_0x4b0960.cpp (eight of its ten multiplayer functions).
//!
//! 55 functions, one `rs_game_misc_<name>` export each, which behaves as the C++ function of the 64-bit player build
//! (clang x64, `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD). The data stays C++'s: the plain
//! globals by their names, every C++ function and member through the shims `game_misc_cb_*` (modern/rust_game_misc.cpp).
//!
//! Self-contained (only `crate::glue` items, which the stand-alone difftest root also has):
//! tools/rust-game_misc-difftest.mjs compiles this file alone with rustc. Under `cargo test` only the pure helpers are
//! compiled (`strs.rs`, the BSP normal decoding of `lobjmath.rs`).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]

#[path = "game_misc/strs.rs"]
pub mod strs;
#[path = "game_misc/lobjmath.rs"]
pub mod lobjmath;

#[cfg(not(test))]
#[path = "game_misc/ffi.rs"]
pub mod ffi;
#[cfg(not(test))]
#[path = "game_misc/gameseq.rs"]
pub mod gameseq;
#[cfg(not(test))]
#[path = "game_misc/effectstream.rs"]
pub mod effectstream;
#[cfg(not(test))]
#[path = "game_misc/cutscene.rs"]
pub mod cutscene;
#[cfg(not(test))]
#[path = "game_misc/lobj.rs"]
pub mod lobj;
#[cfg(not(test))]
#[path = "game_misc/levels.rs"]
pub mod levels;

#[cfg(test)]
#[path = "game_misc/tests.rs"]
mod tests;

// ---- The counters (the glue's fn_names has the same order; include/engine/rust/game_misc_rust.h) ------------------

pub const C_GAMESEQ_INIT: usize = 0;
pub const C_GAMESEQ_SET_STATE: usize = 1;
pub const C_GAMESEQ_GET_STATE: usize = 2;
pub const C_GAMESEQ_GET_PREV: usize = 3;
pub const C_GAMESEQ_GET_NEXT: usize = 4;
pub const C_GAME_TICK: usize = 5;
pub const C_GAME_STATE_SWAP: usize = 6;
pub const C_MP_SEND_LEVEL: usize = 7;
pub const C_MP_HANDLE_LEVEL: usize = 8;
pub const C_MP_MARK_LEVEL: usize = 9;
pub const C_MP_SEND_DIFF: usize = 10;
pub const C_MP_HANDLE_DIFF: usize = 11;
pub const C_MP_MARK_DIFF: usize = 12;
pub const C_MP_SEND_COMBAT: usize = 13;
pub const C_MP_HANDLE_COMBAT: usize = 14;
pub const C_ICELAND01_INIT: usize = 15;
pub const C_GRASSLANDNITE01_INIT: usize = 16;
pub const C_DESERTNITE01_INIT: usize = 17;
pub const C_ORENIANITE01_INIT: usize = 18;
pub const C_ORENIA01_INIT: usize = 19;
pub const C_GRASSLAND01_INIT: usize = 20;
pub const C_GRASSLAND01_ACTION: usize = 21;
pub const C_HILLSNITE01_INIT: usize = 22;
pub const C_CONTAINERS_RESET: usize = 23;
pub const C_CONTAINERS_FREE_ALL: usize = 24;
pub const C_CONTAINER_CREATE: usize = 25;
pub const C_OBJ_MARK_DELETE: usize = 26;
pub const C_HANDLE_SLOT_RELEASE: usize = 27;
pub const C_HANDLE_SLOTS_RESET_THUNK: usize = 28;
pub const C_HANDLE_SLOTS_RESET: usize = 29;
pub const C_CS_UNLOAD: usize = 30;
pub const C_CS_ENTRIES_FRAME: usize = 31;
pub const C_CS_TABLE: usize = 32;
pub const C_CS_IS_ACTIVE: usize = 33;
pub const C_ES_READ_ALL_BASES: usize = 34;
pub const C_ES_INIT: usize = 35;
pub const C_ES_QUEUE_ADD: usize = 36;
pub const C_ES_QUEUE_CONTAINS: usize = 37;
pub const C_ES_START: usize = 38;
pub const C_ES_NEXT: usize = 39;
pub const C_ES_FILE_TYPE: usize = 40;
pub const C_ES_OPEN_CURRENT: usize = 41;
pub const C_ES_PUSH_MEMPOOL: usize = 42;
pub const C_ES_POP_MEMPOOL: usize = 43;
pub const C_ES_UPDATE: usize = 44;
pub const C_ES_FINISH_ENTRY: usize = 45;
pub const C_ES_RESET: usize = 46;
pub const C_ES_FLUSH: usize = 47;
pub const C_LOBJ_RAYCAST: usize = 48;
pub const C_LOBJ_TEST_GEOMETRY: usize = 49;
pub const C_LOBJ_TEST_FACES: usize = 50;
pub const C_LOBJ_SPHERE_FACES: usize = 51;
pub const C_LOBJ_BSP: usize = 52;
pub const C_LOBJ_RAYCAST_ALL: usize = 53;
pub const C_LIGHTING_STUB: usize = 54;
pub const C_FUNCTIONS: usize = 55;
/// Events (after the functions): the BSP walk's stack full (a crossed node and its near child dropped, D5216); an
/// .mvf / .vim entry finished (never in v1.40: only .rfx names are queued); the container pool full or the mesh item
/// missing (container_obj_create returns NULL); GameTick's multiplayer branch; a cutscene script object freed
/// because its character is gone.
pub const C_EV_BSP_FULL: usize = 55;
pub const C_EV_MVF_VIM: usize = 56;
pub const C_EV_CONTAINER_NULL: usize = 57;
pub const C_EV_TICK_MULTI: usize = 58;
pub const C_EV_CS_OBJECT_FREED: usize = 59;
pub const C_COUNT: usize = 60;

rs_counters!(rs_game_misc_counters, GameMiscCounters, C_COUNT);
