//! Round 6 of the parallel Rust port (2026-12-16): the Iona, Ikaemosu, catacombs and sewers level scripts. Notes:
//! src/rust/notes/ls_iona.md. Nine C++ units, ten level_script_table records:
//! - game/level_script_ionaext.cpp (IonaExt), game/level_script_iona_ext2.cpp (IonaExt02 and Ionaext02_v2);
//! - game/level_script_ikaemosu.cpp (IkaemosTopInt), game/level_script_ikaemosl2.cpp (IkaemosBottomInt2),
//!   game/level_script_ikaemosext.cpp (IkaemosExt), game/level_script_ikaemosext2.cpp (IkaemosExt2),
//!   game/level_script_ikaemosbottomint.cpp (IkaemosBottomInt);
//! - game/level_script_catacombs.cpp (Catacombs), game/level_script_sewers.cpp (sewer and sewerboss).
//!
//! Each `rs_ls_iona_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `FIXED_BUILD` and `EXPERIMENTAL_BUILD`). The units do no float arithmetic: the floats are constants passed to the
//! game (distances, say times) and one comparison of gr_get_fade_level() with 1.0f, so there is nothing to widen.
//!
//! Everything stays owned by C++: the units' globals (and their three GameTimer objects, plus the IonaExt lift timer,
//! a function-local static in the original, made a file-scope global of the unit under RUST_LS_IONA) are the C++
//! definitions under their plain names. Every call out of the units, every C++ macro (XSTR, level_script_name,
//! level_entry_point, titus_combat_enabled, lobjs) and every field of another unit's structure (the timers' methods,
//! obj / lobj positions, the tentacles, the party list, the characters' flags) goes through an `extern "C"` shim
//! `ls_iona_cb_*` in modern/rust_ls_iona.cpp. Each shim is one statement; the logic (the order of the calls, the
//! tests, the loops) is here.
//!
//! Self-contained on purpose (no `crate::` items): tools/rust-ls_iona-difftest.mjs compiles this file alone with
//! rustc. `--cfg ls_iona_mut` (that test only) adds the per-function mutant switch `rs_ls_iona_mutant`: the function
//! whose counter index it holds returns at once (its default value), so the trace test shows whether it sees that
//! function at all.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]
#![allow(unexpected_cfgs)]

/// The functions (the glue's RS_LS_IONA_FUNCTIONS).
pub const C_FUNCTIONS_CHECK: usize = 67;

// The game part refers to the C++ globals and shims, so `cargo test` (a host build without the game) leaves it out,
// as late_bosses does; the out-of-game test of the module is tools/rust-ls_iona-difftest.mjs.
#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
// (the whole module body, not indented)
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of_mut, null_mut};

// ---- The counters (the order of modern/rust_ls_iona.cpp's fn_names) ---------------------------------------------

// game/level_script_ionaext.cpp
pub const C_IONAEXT_INIT: usize = 0;
pub const C_IONAEXT_FRAME: usize = 1;
pub const C_IONAEXT_FLAG_CHICK_CAM: usize = 2;
pub const C_IONAEXT_PLAYED_INTRO: usize = 3;
pub const C_IONAEXT_NAR_IONA_CS_END: usize = 4;
pub const C_IONAEXT_FLAG_SWEEP: usize = 5;
pub const C_IONAEXT_FLAG_WOOD_CAM: usize = 6;
pub const C_IONAEXT_FOUND_ROSALIND: usize = 7;
pub const C_IONAEXT_ROSL_INTRO_CS_END: usize = 8;
pub const C_IONAEXT_FADE_PLACE_PARTY_FRAME: usize = 9;
pub const C_IONAEXT_ACTION: usize = 10;
// game/level_script_iona_ext2.cpp
pub const C_IONAEXT02_INIT: usize = 11;
pub const C_IONAEXT02_FRAME: usize = 12;
pub const C_IONAEXT02_LUMINAR_INTRO_CS_END: usize = 13;
pub const C_IONAEXT02_LUMINAR_DEATH_CS_END: usize = 14;
pub const C_IONAEXT02_ROSALIND_REMARK: usize = 15;
// game/level_script_ikaemosu.cpp
pub const C_IKTOP_INIT: usize = 16;
pub const C_IKTOP_FRAME: usize = 17;
pub const C_IKTOP_MAIN_DOOR: usize = 18;
pub const C_IKTOP_FOUND_BOSS: usize = 19;
pub const C_IKTOP_PKING_INTRO_CS_END: usize = 20;
pub const C_IKTOP_BOSS_KILLED: usize = 21;
pub const C_IKTOP_USE: usize = 22;
// game/level_script_ikaemosl2.cpp
pub const C_IKBOT2_INIT: usize = 23;
pub const C_IKBOT2_FRAME: usize = 24;
pub const C_IKBOT2_TITUS_INTRO_CS_END: usize = 25;
pub const C_IKBOT2_TITUS_DEATH_CS_END: usize = 26;
pub const C_IKBOT2_JEKHAR_REMARK: usize = 27;
// game/level_script_ikaemosext.cpp, _ikaemosext2.cpp, _ikaemosbottomint.cpp
pub const C_IKEXT_INIT: usize = 28;
pub const C_IKEXT_FRAME: usize = 29;
pub const C_IKEXT2_INIT: usize = 30;
pub const C_IKEXT2_FRAME: usize = 31;
pub const C_IKBOT_INIT: usize = 32;
// game/level_script_catacombs.cpp
pub const C_CAT_INIT: usize = 33;
pub const C_CAT_BALL1_USED: usize = 34;
pub const C_CAT_BALL2_USED: usize = 35;
pub const C_CAT_BOSS_DEAD: usize = 36;
pub const C_CAT_FRAME: usize = 37;
pub const C_CAT_STATUES_COMMENT: usize = 38;
pub const C_CAT_BONES_COMMENT: usize = 39;
pub const C_CAT_WAY_COMMENT: usize = 40;
pub const C_CAT_MAINDOOR_OPEN: usize = 41;
pub const C_CAT_IONA_COMMENT: usize = 42;
pub const C_CAT_SYNC_OBJECT_POSITIONS: usize = 43;
pub const C_CAT_CARADOS_CUTSCENE: usize = 44;
pub const C_CAT_CARADOS_INTRO_CS_END: usize = 45;
pub const C_CAT_LOBJ_STATE: usize = 46;
pub const C_CAT_USE: usize = 47;
// game/level_script_sewers.cpp
pub const C_SEWER_INIT: usize = 48;
pub const C_SEWERBOSS_INIT: usize = 49;
pub const C_SEWERBOSS_LEAVE: usize = 50;
pub const C_SEWER_FRAME: usize = 51;
pub const C_SEWER_SCENE_A: usize = 52;
pub const C_SEWER_FOUND_CRATE: usize = 53;
pub const C_SEWERS_CRATE_COMMENT: usize = 54;
pub const C_SEWERS_DIFFERENT_COMMENT: usize = 55;
pub const C_SEWERS_PASSAGE_COMMENT: usize = 56;
pub const C_SEWERS_DOLL_COMMENT: usize = 57;
pub const C_SEWERS_WHERE_COMMENT: usize = 58;
pub const C_SEWERS_SMELL_COMMENT: usize = 59;
pub const C_SEWERBOSS_FRAME: usize = 60;
pub const C_SEWERBOSS_GOLEMS_DEAD: usize = 61;
pub const C_SEWER_FOUND_TB: usize = 62;
pub const C_SEWER_TB_INTRO_CS_END: usize = 63;
pub const C_SEWER_CREATE_AVOID_SPLINE: usize = 64;
pub const C_SEWER_USE: usize = 65;
pub const C_SEWER_ACTION: usize = 66;
/// The functions.
pub const C_FUNCTIONS: usize = 67;
/// Events after the functions: the Catacombs' ball level object not found (lobj_find_by_name -1: the original keeps
/// &lobjs[-1], and so do both sides here; it is read only while that ball's effect exists).
pub const E_LOBJ_NOT_FOUND: usize = 67;
pub const C_COUNT: usize = 68;
rs_counters!(rs_ls_iona_counters, LsIonaCounters, C_COUNT);

/// The difftest's mutant switch (`--cfg ls_iona_mut` only): the counter index of the function that returns at once.
#[cfg(ls_iona_mut)]
#[no_mangle]
pub static mut rs_ls_iona_mutant: i32 = -1;

/// Counts the function; in the difftest's mutant build, returns its default value when it is the mutant.
macro_rules! enter {
    ($c:expr) => {
        count($c);
        #[cfg(ls_iona_mut)]
        {
            if rs_ls_iona_mutant == $c as i32 {
                return Default::default();
            }
        }
    };
}

// ---- The C++ layouts -----------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct vector2 {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// matrix (vsdk/math/matrix.h): 3 x 3 floats; only its storage is needed here (navpoint_get_position writes it,
/// cut_to_view_stub ignores it). include/engine/rust/ls_iona_rust.h asserts the size.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct matrix {
    pub m: [f32; 9],
}

/// avoid_spline_def (engine/ai/unnamed_avoidance_0x4a6710.h): what avoid_spline_create reads (only `count` entries).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct avoid_spline_def {
    pub count: i32,
    pub cell_x: [i32; 8],
    pub cell_y: [i32; 8],
    pub p0: [vector2; 8],
    pub p1: [vector2; 8],
}

/// GameTimer (vsdk/os/timestamp.h): one int; reached only through the shims.
#[repr(C)]
pub struct GameTimer {
    pub value: i32,
}

const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(size_of::<vector2>() == 8 && size_of::<vector3>() == 12 && size_of::<matrix>() == 36);
    assert!(size_of::<avoid_spline_def>() == 0xc4);
    assert!(offset_of!(avoid_spline_def, cell_x) == 0x04 && offset_of!(avoid_spline_def, cell_y) == 0x24);
    assert!(offset_of!(avoid_spline_def, p0) == 0x44 && offset_of!(avoid_spline_def, p1) == 0x84);
    assert!(size_of::<GameTimer>() == 4);
};

const GF_CUTSCENE: i32 = 0x20;
const GF_CONVERSATION: i32 = 0x100;

// The level indices other levels' flags are read from (the units' own #defines).
const LEVEL_LENELE1D: i32 = 7;
const LEVEL_KHOSANISTRNG: i32 = 0x17;
const LEVEL_SEWER: i32 = 9;
const LEVEL_LPALACEINT: i32 = 0x18;
const LEVEL_LENELE1AA: i32 = 0x23;

const NUM_TENTACLES: i32 = 4;

/// Opaque game objects (only passed back to the shims).
pub type Character = c_void;
pub type Lobj = c_void;
pub type Player = c_void;
pub type DialogueAction = c_void;
pub type CsDone = Option<unsafe extern "C" fn()>;

// ---- The C++ globals and the shims -------------------------------------------------------------------------------

extern "C" {
    // game/level_script_ionaext.cpp
    pub static mut ls_ionaext_cutscene_state: i32;
    pub static mut ls_ionaext_go_up: u8;
    pub static mut ls_ionaext_go_down: u8;
    pub static mut ls_ionaext_go_home: u8;
    pub static mut ls_ionaext_elevator_timer: GameTimer;
    // game/level_script_iona_ext2.cpp
    pub static mut ls_ionaext02_timer: GameTimer;
    pub static mut ls_ionaext02_trapped_luminar_done: u8;
    pub static mut ls_ionaext02_luminar_intro_done: u8;
    // game/level_script_ikaemosu.cpp
    pub static mut ls_ikaemostopint_found_boss_done: u8;
    pub static mut ls_ikaemostopint_boss_killed_done: u8;
    pub static mut ls_ikaemostopint_joseph_spoke: u8;
    // game/level_script_ikaemosl2.cpp
    pub static mut ls_ikaemosbottomint2_trapped_titus_done: u8;
    pub static mut ls_ikaemosbottomint2_timer: GameTimer;
    pub static mut ls_ikaemosbottomint2_titus_intro_done: u8;
    // game/level_script_catacombs.cpp
    pub static mut ls_catacombs_carados_cutscene_done: u8;
    pub static mut ls_catacombs_ball1_fx: i32;
    pub static mut ls_catacombs_ball2_fx: i32;
    pub static mut ls_catacombs_boss_dead_done: u8;
    pub static mut ls_catacombs_ball1_lobj: *mut Lobj;
    pub static mut ls_catacombs_ball2_lobj: *mut Lobj;
    // game/level_script_sewers.cpp
    pub static mut ls_sewerboss_golems_done: u8;
    pub static mut ls_sewerboss_music_timer: GameTimer;
    pub static mut ls_sewerboss_avoid_spline: i32;
    pub static mut ls_sewer_arrival: i32;
    // other units (plain globals)
    pub static mut cur_level_index: i32;
    pub static mut game_flags: i32;
    pub static mut level_music: i32;
    pub static mut level_script_event_active: u8;
    pub static mut rosalind_joined: u8;
    pub static mut tentacle_beast_battle_started: u8;
    pub static mut tentacle_beast_tentacles_up: i32;
    pub static mut cheat_gold_5fbf19: u8;
    pub static mut game_debug_5fc014: u8;

    // The shims (modern/rust_ls_iona.cpp).
    fn ls_iona_cb_stricmp(a: *const c_char, b: *const c_char) -> i32;
    fn ls_iona_cb_xstr(id: i32) -> *const c_char;
    fn ls_iona_cb_level_script_name() -> *const c_char;
    fn ls_iona_cb_level_prev_filename() -> *const c_char;
    fn ls_iona_cb_get_flag(level: i32, name: *const c_char) -> i32;
    fn ls_iona_cb_set_flag(level: i32, name: *const c_char, value: bool);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_game_sound_music_find_by_name")] fn ls_iona_cb_music_find_by_name(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_game_sound_music_play")] fn ls_iona_cb_music_play(index: i32, looped: bool);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_game_sound_music_stop")] fn ls_iona_cb_music_stop(fade_ms: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_core_game_stage_set")] fn ls_iona_cb_game_stage_set(stage: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_core_game_stage_get")] fn ls_iona_cb_game_stage_get() -> i32;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_scene_effects_snow_start")] fn ls_iona_cb_snow_start();
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_npc_set_disabled")] fn ls_iona_cb_npc_set_disabled(name: *const c_char, disabled: bool);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_npc_goto_label")] fn ls_iona_cb_npc_goto_label(name: *const c_char, label: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_npc_near_player")] fn ls_iona_cb_npc_near_player(name: *const c_char, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_npc_is_dead")] fn ls_iona_cb_npc_is_dead(name: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_npc_drop_loot")] fn ls_iona_cb_npc_drop_loot(name: *const c_char);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_npc_send_go")] fn ls_iona_cb_npc_send_go(name: *const c_char);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_npc_talk")] fn ls_iona_cb_npc_talk(name: *const c_char);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_player_near_navpoint")] fn ls_iona_cb_player_near_navpoint(name: *const c_char, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_navpoint_get_position")] fn ls_iona_cb_navpoint_get_position(name: *const c_char, pos: *mut vector3, orient: *mut matrix) -> bool;
    fn ls_iona_cb_camera_cut_to_view_stub(pos: *mut vector3, orient: *mut matrix, distance: f32, a: f32, b: f32);
    fn ls_iona_cb_camera_set_target_cur_character();
    fn ls_iona_cb_camera_snap_to_target(update_target: bool, full: bool);
    fn ls_iona_cb_camera_set_mode(mode: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_play_cutscene")] fn ls_iona_cb_play_cutscene(name: *const c_char, done: CsDone);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_gameplay_party_member_join")] fn ls_iona_cb_party_member_join(name: *const c_char, level: i32, leader: bool, place: bool, index: i32)
        -> *mut Character;
    fn ls_iona_cb_character_equipment(c: *mut Character, slot: i32) -> *mut c_void;
    fn ls_iona_cb_item_type_index(item: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_shops_item_page_in")] fn ls_iona_cb_item_page_in(item_type: i32, slot: i32, unused: i32) -> i32;
    fn ls_iona_cb_set_topic_available(speaker: *const c_char, topic: *const c_char, available: bool) -> i32;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_level_load_script_disable_player_input")] fn ls_iona_cb_disable_player_input();
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_level_load_script_enable_player_input")] fn ls_iona_cb_enable_player_input();
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_mem_time_gt_invalidate")] fn ls_iona_cb_timer_invalidate(t: *mut GameTimer);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_mem_time_gt_valid")] fn ls_iona_cb_timer_valid(t: *mut GameTimer) -> bool;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_mem_time_gt_elapsed")] fn ls_iona_cb_timer_elapsed(t: *mut GameTimer) -> bool;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_mem_time_gt_SetTimeout")] fn ls_iona_cb_timer_set_timeout(t: *mut GameTimer, ms: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_gr2d_fade_out")] fn ls_iona_cb_gr_fade_out(ms: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_gr2d_fade_in")] fn ls_iona_cb_gr_fade_in(ms: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_gr2d_get_fade_level")] fn ls_iona_cb_gr_get_fade_level() -> f32;
    fn ls_iona_cb_set_level_entry_point(entry: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_place_party_at_starts")] fn ls_iona_cb_place_party_at_starts();
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_party_count_item_by_name")] fn ls_iona_cb_party_count_item_by_name(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_party_member_say")] fn ls_iona_cb_party_member_say(name: *const c_char, text: *const c_char, time: f32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_script_party_gain_xp")] fn ls_iona_cb_party_gain_xp(xp: i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_goals_doors_door_apply_saved_state")] fn ls_iona_cb_door_apply_saved_state(name: *const c_char, open: bool);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_level_trigger_set_script_use")] fn ls_iona_cb_trigger_set_script_use(name: *const c_char, script: *const c_char);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_level_trigger_set_exit")] fn ls_iona_cb_trigger_set_exit(name: *const c_char, script: *const c_char);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_level_trigger_set_script_use_by_refname")] fn ls_iona_cb_trigger_set_script_use_by_refname(ref_name: *const c_char);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_common_level_trigger_set_exit_by_refname")] fn ls_iona_cb_trigger_set_exit_by_refname(ref_name: *const c_char);
    fn ls_iona_cb_trigger_trip_cur_character(out_id: *mut i32, out_index: *mut i32);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ui_core_hud_show_message")] fn ls_iona_cb_hud_show_message(text: *const c_char);
    fn ls_iona_cb_set_titus_combat_enabled(on: bool);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_goals_doors_lobj_find_by_name")] fn ls_iona_cb_lobj_find_by_name(name: *const c_char) -> i32;
    fn ls_iona_cb_lobj_at(index: i32) -> *mut Lobj;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_goals_doors_lobj_from_index")] fn ls_iona_cb_lobj_from_index(index: i32) -> *mut Lobj;
    fn ls_iona_cb_lobj_pos(l: *mut Lobj) -> *mut vector3;
    fn ls_iona_cb_two_stage_get(open: *mut bool, locked: *mut bool, l: *mut Lobj);
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_fx_fx_create_world")] fn ls_iona_cb_fx_create_world(effect: *const c_char, flag: bool) -> i32;
    fn ls_iona_cb_obj_pos_from_handle(handle: i32) -> *mut vector3;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_avoidance_avoid_spline_create")] fn ls_iona_cb_avoid_spline_create(def: *mut avoid_spline_def) -> i32;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_avoidance_avoid_spline_free")] fn ls_iona_cb_avoid_spline_free(index: i32);
    fn ls_iona_cb_empty_frame_hook_40acc0();
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_tentacle_beast_battle_update")] fn ls_iona_cb_tentacle_beast_battle_update();
    fn ls_iona_cb_tentacle_begin_sink(i: i32, ms: i32);
    fn ls_iona_cb_tentacle_character(i: i32) -> *mut Character;
    fn ls_iona_cb_character_or_flags(c: *mut Character, flags: u32);
    fn ls_iona_cb_character_go_idle(c: *mut Character);
    fn ls_iona_cb_character_clear_prop_tag(c: *mut Character);
    fn ls_iona_cb_party_first() -> *mut Player;
    fn ls_iona_cb_party_next(p: *mut Player) -> *mut Player;
    fn ls_iona_cb_party_sentinel() -> *mut Player;
    fn ls_iona_cb_player_character(p: *mut Player) -> *mut Character;
    fn ls_iona_cb_action_kind(a: *mut DialogueAction) -> i32;
    fn ls_iona_cb_action_name(a: *mut DialogueAction) -> *const c_char;
    // The compared functions' public names (the glue: --rust forwards to the Rust, the check build compares).
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_iona_ls_catacombs_lobj_state")] fn ls_iona_cb_catacombs_lobj_state(name: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_ls_iona", link_name = "rs_ls_iona_ls_sewerboss_golems_dead")] fn ls_iona_cb_sewerboss_golems_dead() -> bool;
}

/// CF_COMBAT_READY (engine/objects/living_entity.h); ls_iona_rust.h asserts it.
const CF_COMBAT_READY: u32 = 0x1;

// Small helpers (no logic of the original's: argument spelling only).
#[inline(always)]
unsafe fn flag(level: i32, name: &core::ffi::CStr) -> bool {
    ls_iona_cb_get_flag(level, name.as_ptr()) != 0
}
#[inline(always)]
unsafe fn set_flag(level: i32, name: &core::ffi::CStr, value: bool) {
    ls_iona_cb_set_flag(level, name.as_ptr(), value)
}
#[inline(always)]
unsafe fn eq(a: *const c_char, b: &core::ffi::CStr) -> bool {
    ls_iona_cb_stricmp(a, b.as_ptr()) == 0
}
macro_rules! p {
    ($s:literal) => {
        $s.as_ptr()
    };
}

// =================================================================================================================
// game/level_script_ionaext.cpp (IonaExt)
// =================================================================================================================

/// 0x4f7220 ls_ionaext_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext_init() {
    enter!(C_IONAEXT_INIT);
    ls_ionaext_cutscene_state = 0;
    level_music = ls_iona_cb_music_find_by_name(p!(c"IonaExt"));
    ls_iona_cb_game_stage_set(2);
    if flag(LEVEL_LENELE1D, c"lenele1d_mq_talked_to_captain") {
        ls_iona_cb_npc_set_disabled(p!(c"Sister Qelah"), true);
    }
}

/// 0x4f7270 ls_ionaext_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext_frame() {
    enter!(C_IONAEXT_FRAME);
    lsf_iona_ext_flag_sweep();
    lsf_iona_ext_flag_chick_cam();
    lsf_iona_ext_flag_wood_cam();
    ls_ionaext_fade_place_party_frame();
    let not_started = !lsf_iona_ext_played_intro();
    if not_started {
        lsf_iona_ext_found_rosalind();
    }
    if game_flags & GF_CONVERSATION == 0 && ls_ionaext_go_home != 0 {
        ls_ionaext_go_home = 0;
    }
}

/// 0x4f72c0 lsf_iona_ext_flag_chick_cam.
unsafe fn lsf_iona_ext_flag_chick_cam() {
    enter!(C_IONAEXT_FLAG_CHICK_CAM);
    let mut pos = vector3::default();
    let mut orient = matrix::default();
    if !flag(cur_level_index, c"iona_ext_flag_chick_cam") && ls_iona_cb_player_near_navpoint(p!(c"$npc058"), 3.0) {
        set_flag(cur_level_index, c"iona_ext_flag_chick_cam", true);
        ls_iona_cb_navpoint_get_position(p!(c"$camera007"), &mut pos, &mut orient);
        ls_iona_cb_camera_cut_to_view_stub(&mut pos, &mut orient, 17.0, 4.0, 4.0);
        ls_iona_cb_npc_goto_label(p!(c"Aspirant#chick1"), 2);
        ls_iona_cb_npc_goto_label(p!(c"Aspirant#chick2"), 2);
    }
}

/// 0x4f7370 lsf_iona_ext_played_intro.
unsafe fn lsf_iona_ext_played_intro() -> bool {
    enter!(C_IONAEXT_PLAYED_INTRO);
    if flag(cur_level_index, c"iona_ext_played_intro") {
        return false;
    }
    set_flag(cur_level_index, c"iona_ext_played_intro", true);
    ls_iona_cb_play_cutscene(p!(c"Nar-Iona"), Some(rs_ls_iona_ls_ionaext_nar_iona_cs_end));
    true
}

/// 0x4f73c0 ls_ionaext_nar_iona_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext_nar_iona_cs_end() {
    enter!(C_IONAEXT_NAR_IONA_CS_END);
    ls_iona_cb_play_cutscene(p!(c"IonaIntro"), None);
}

/// 0x4f73d0 lsf_iona_ext_flag_sweep.
unsafe fn lsf_iona_ext_flag_sweep() {
    enter!(C_IONAEXT_FLAG_SWEEP);
    if !flag(cur_level_index, c"iona_ext_flag_sweep") && ls_iona_cb_player_near_navpoint(p!(c"$npc036"), 3.0) {
        set_flag(cur_level_index, c"iona_ext_flag_sweep", true);
        ls_iona_cb_npc_goto_label(p!(c"Aspirant#broom1"), 2);
        ls_iona_cb_npc_goto_label(p!(c"Aspirant#broom2"), 2);
    }
}

/// 0x4f7440 lsf_iona_ext_flag_wood_cam.
unsafe fn lsf_iona_ext_flag_wood_cam() {
    enter!(C_IONAEXT_FLAG_WOOD_CAM);
    let mut pos = vector3::default();
    let mut orient = matrix::default();
    if !flag(cur_level_index, c"iona_ext_flag_wood_cam") && ls_iona_cb_player_near_navpoint(p!(c"$npc042"), 3.0) {
        set_flag(cur_level_index, c"iona_ext_flag_wood_cam", true);
        ls_iona_cb_navpoint_get_position(p!(c"$camera008"), &mut pos, &mut orient);
        ls_iona_cb_camera_cut_to_view_stub(&mut pos, &mut orient, 20.0, 4.0, 4.0);
        ls_iona_cb_npc_goto_label(p!(c"Aspirant#wood1"), 2);
        ls_iona_cb_npc_goto_label(p!(c"Aspirant#wood2"), 2);
    }
}

/// 0x4f74f0 lsf_iona_ext_found_rosalind.
unsafe fn lsf_iona_ext_found_rosalind() -> bool {
    enter!(C_IONAEXT_FOUND_ROSALIND);
    if flag(cur_level_index, c"iona_ext_found_rosalind")
        || game_flags & GF_CONVERSATION != 0
        || !ls_iona_cb_npc_near_player(p!(c"Abbot Laurent"), 4.0)
    {
        return false;
    }
    let rosalind = ls_iona_cb_party_member_join(p!(c"Rosalind"), 6, false, true, -1);
    // rosalind->equipment[5]->type - item_types (the original does not test either pointer, nor does this)
    ls_iona_cb_item_page_in(ls_iona_cb_item_type_index(ls_iona_cb_character_equipment(rosalind, 5)), 6, 0);
    rosalind_joined = 1;
    set_flag(cur_level_index, c"iona_ext_found_rosalind", true);
    ls_iona_cb_play_cutscene(p!(c"ROSL-Intro"), Some(rs_ls_iona_ls_ionaext_rosl_intro_cs_end));
    true
}

/// 0x4f75a0 ls_ionaext_rosl_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext_rosl_intro_cs_end() {
    enter!(C_IONAEXT_ROSL_INTRO_CS_END);
    ls_iona_cb_set_topic_available(p!(c"Brother Ovaard"), p!(c"\"Do you have a key to the crypt?\""), true);
    ls_iona_cb_npc_talk(p!(c"Abbot Laurent"));
}

/// 0x4f75d0 ls_ionaext_fade_place_party_frame (the lift). The timer is ls_ionaext_elevator_timer (0x257eb00).
unsafe fn ls_ionaext_fade_place_party_frame() {
    enter!(C_IONAEXT_FADE_PLACE_PARTY_FRAME);
    if game_flags & GF_CONVERSATION != 0 {
        return;
    }
    let timer = addr_of_mut!(ls_ionaext_elevator_timer);
    match ls_ionaext_cutscene_state {
        0 => {
            if ls_ionaext_go_up != 0 || ls_ionaext_go_down != 0 {
                ls_iona_cb_disable_player_input();
                ls_iona_cb_timer_invalidate(timer);
                ls_ionaext_cutscene_state = 1;
            }
        }
        1 => {
            if !ls_iona_cb_timer_valid(timer) {
                ls_iona_cb_timer_set_timeout(timer, 500);
            }
            if ls_iona_cb_timer_elapsed(timer) {
                ls_iona_cb_gr_fade_out(1000);
                ls_iona_cb_timer_invalidate(timer);
                ls_ionaext_cutscene_state = 2;
            }
        }
        2 => {
            if ls_iona_cb_gr_get_fade_level() != 1.0 {
                return;
            }
            if !ls_iona_cb_timer_valid(timer) {
                ls_iona_cb_timer_set_timeout(timer, 500);
                ls_iona_cb_set_level_entry_point((ls_ionaext_go_up != 0) as i32 + 3);
                ls_iona_cb_place_party_at_starts();
                ls_iona_cb_camera_set_target_cur_character();
                ls_iona_cb_camera_snap_to_target(true, true);
            }
            if ls_iona_cb_timer_elapsed(timer) {
                ls_iona_cb_enable_player_input();
                ls_iona_cb_gr_fade_in(1000);
                ls_ionaext_go_up = 0;
                ls_ionaext_go_down = 0;
                ls_ionaext_cutscene_state = 0;
            }
        }
        _ => {}
    }
}

/// 0x4f7760 ls_ionaext_action (kind 0 actions only).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext_action(action: *mut DialogueAction) {
    enter!(C_IONAEXT_ACTION);
    if ls_iona_cb_action_kind(action) == 0 {
        if eq(ls_iona_cb_action_name(action), c"GoUp") {
            ls_ionaext_go_up = 1;
        }
        if eq(ls_iona_cb_action_name(action), c"GoDown") {
            ls_ionaext_go_down = 1;
        }
        if eq(ls_iona_cb_action_name(action), c"GoHome") {
            ls_ionaext_go_home = 1;
        }
    }
}

// =================================================================================================================
// game/level_script_iona_ext2.cpp (IonaExt02, Ionaext02_v2)
// =================================================================================================================

/// 0x4f4570 ls_ionaext02_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext02_init() {
    enter!(C_IONAEXT02_INIT);
    ls_iona_cb_snow_start();
    ls_ionaext02_luminar_intro_done = 0;
    ls_ionaext02_trapped_luminar_done = 0;
    level_music = ls_iona_cb_music_find_by_name(p!(c"IonaExt2"));
    if eq(ls_iona_cb_level_script_name(), c"Ionaext02_v2") {
        ls_iona_cb_game_stage_set(0x10);
        if !flag(cur_level_index, c"trapped_luminar") {
            set_flag(cur_level_index, c"luminar_intro", false);
        } else {
            ls_iona_cb_npc_set_disabled(p!(c"Luminar"), true);
            ls_ionaext02_luminar_intro_done = 1;
            ls_ionaext02_trapped_luminar_done = 1;
        }
        ls_iona_cb_timer_set_timeout(addr_of_mut!(ls_ionaext02_timer), 20000);
        return;
    }
    ls_iona_cb_game_stage_set(0xf);
    if !flag(LEVEL_KHOSANISTRNG, c"open_yago") {
        ls_iona_cb_npc_set_disabled(p!(c"Yago"), true);
    }
}

/// 0x4f4650 ls_ionaext02_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext02_frame() {
    enter!(C_IONAEXT02_FRAME);
    if ls_iona_cb_npc_near_player(p!(c"Luminar"), 20.0) && !flag(cur_level_index, c"luminar_intro") {
        ls_iona_cb_play_cutscene(p!(c"Luminar-Intro"), Some(rs_ls_iona_ls_ionaext02_luminar_intro_cs_end));
        set_flag(cur_level_index, c"luminar_intro", true);
    }
    if ls_ionaext02_luminar_intro_done == 0 && flag(cur_level_index, c"luminar_intro") && game_flags & GF_CUTSCENE == 0 {
        ls_ionaext02_luminar_intro_done = 1;
        let music = ls_iona_cb_music_find_by_name(p!(c"Luminar"));
        ls_iona_cb_music_play(music, true);
    }
    if !flag(cur_level_index, c"trapped_luminar") {
        if flag(cur_level_index, c"luminar_intro") && ls_iona_cb_party_count_item_by_name(p!(c"Ring of Light")) == 0 {
            ls_ionaext02_rosalind_remark();
        } else if flag(cur_level_index, c"luminar_intro")
            && ls_iona_cb_npc_is_dead(p!(c"Luminar"))
            && ls_iona_cb_party_count_item_by_name(p!(c"Ring of Light")) != 0
        {
            ls_iona_cb_npc_drop_loot(p!(c"Luminar"));
            ls_iona_cb_play_cutscene(p!(c"Luminar-Death"), Some(rs_ls_iona_ls_ionaext02_luminar_death_cs_end));
            set_flag(cur_level_index, c"trapped_luminar", true);
        }
    }
    if ls_ionaext02_trapped_luminar_done == 0 && flag(cur_level_index, c"trapped_luminar") && game_flags & GF_CUTSCENE == 0
    {
        ls_ionaext02_trapped_luminar_done = 1;
        ls_iona_cb_music_play(ls_iona_cb_music_find_by_name(p!(c"IonaExt2")), true);
    }
    if game_flags & GF_CONVERSATION == 0 && flag(cur_level_index, c"found_yago") && !flag(cur_level_index, c"rosl_gl") {
        set_flag(cur_level_index, c"rosl_gl", true);
        ls_iona_cb_play_cutscene(p!(c"ROSL-GreatLibrary"), None);
    }
}

/// 0x4f4860 ls_ionaext02_luminar_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext02_luminar_intro_cs_end() {
    enter!(C_IONAEXT02_LUMINAR_INTRO_CS_END);
    ls_iona_cb_npc_send_go(p!(c"Luminar"));
    ls_iona_cb_timer_set_timeout(addr_of_mut!(ls_ionaext02_timer), 30000);
    level_script_event_active = 1;
}

/// 0x4f4890 ls_ionaext02_luminar_death_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ionaext02_luminar_death_cs_end() {
    enter!(C_IONAEXT02_LUMINAR_DEATH_CS_END);
    ls_iona_cb_npc_set_disabled(p!(c"Luminar"), true);
    level_script_event_active = 0;
    ls_iona_cb_music_stop(200);
    ls_iona_cb_music_play(ls_iona_cb_music_find_by_name(p!(c"IonaExt2")), true);
}

/// 0x4f48d0 ls_ionaext02_rosalind_remark.
unsafe fn ls_ionaext02_rosalind_remark() {
    enter!(C_IONAEXT02_ROSALIND_REMARK);
    if ls_iona_cb_timer_elapsed(addr_of_mut!(ls_ionaext02_timer)) {
        ls_iona_cb_party_member_say(p!(c"Rosalind"), ls_iona_cb_xstr(489), 5.0);
        ls_iona_cb_timer_set_timeout(addr_of_mut!(ls_ionaext02_timer), 25000);
    }
}

// =================================================================================================================
// game/level_script_ikaemosu.cpp (IkaemosTopInt)
// =================================================================================================================

/// 0x4f9ec0 ls_ikaemostopint_init, with its FIXED_BUILD branch (K130, the K150 half of BossMusic): the two music
/// flags follow ikaemos_boss_killed (one more get_flag call than the shipped code).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemostopint_init() {
    enter!(C_IKTOP_INIT);
    level_music = ls_iona_cb_music_find_by_name(p!(c"IkaemosPalace"));
    ls_iona_cb_game_stage_set(5);
    if flag(cur_level_index, c"ikaemos_main_door") {
        ls_iona_cb_door_apply_saved_state(p!(c"Door02-01"), true);
    }
    if flag(cur_level_index, c"ikaemos_boss_killed") {
        ls_iona_cb_npc_set_disabled(p!(c"Ikaemos Priest King"), true);
    }
    ls_ikaemostopint_found_boss_done = flag(cur_level_index, c"ikaemos_boss_killed") as u8;
    ls_ikaemostopint_boss_killed_done = ls_ikaemostopint_found_boss_done;
    ls_ikaemostopint_joseph_spoke = 0;
}

/// 0x4f9f50 ls_ikaemostopint_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemostopint_frame() {
    enter!(C_IKTOP_FRAME);
    ls_ikaemostopint_main_door();
    lsf_ikaemos_found_boss();
    lsf_ikaemos_boss_killed();
    if ls_ikaemostopint_joseph_spoke == 0 && ls_iona_cb_player_near_navpoint(p!(c"$ipktrigger"), 5.0) {
        ls_ikaemostopint_joseph_spoke = 1;
        ls_iona_cb_party_member_say(p!(c"Joseph"), ls_iona_cb_xstr(485), 5.0);
    }
}

/// 0x4f9fa0 ls_ikaemostopint_main_door.
unsafe fn ls_ikaemostopint_main_door() {
    enter!(C_IKTOP_MAIN_DOOR);
    if !flag(cur_level_index, c"ikaemos_main_door")
        && flag(cur_level_index, c"ikaemos_slot1")
        && flag(cur_level_index, c"ikaemos_slot2")
        && flag(cur_level_index, c"ikaemos_slot3")
        && flag(cur_level_index, c"ikaemos_slot4")
    {
        ls_iona_cb_door_apply_saved_state(p!(c"Door02-01"), true);
        set_flag(cur_level_index, c"ikaemos_main_door", true);
    }
}

/// 0x4fa050 lsf_ikaemos_found_boss.
unsafe fn lsf_ikaemos_found_boss() {
    enter!(C_IKTOP_FOUND_BOSS);
    if ls_ikaemostopint_found_boss_done == 0
        && flag(cur_level_index, c"ikaemos_found_boss")
        && game_flags & GF_CUTSCENE == 0
    {
        ls_ikaemostopint_found_boss_done = 1;
        let music = ls_iona_cb_music_find_by_name(p!(c"Boss"));
        ls_iona_cb_music_play(music, true);
    }
    if !flag(cur_level_index, c"ikaemos_found_boss")
        && ls_iona_cb_player_near_navpoint(p!(c"$ipktrigger"), 3.0)
        && flag(cur_level_index, c"ikaemos_main_door")
    {
        set_flag(cur_level_index, c"ikaemos_found_boss", true);
        ls_iona_cb_play_cutscene(p!(c"IkmsPKing-Intro"), Some(rs_ls_iona_ls_ikaemos_pking_intro_cs_end));
    }
}

/// 0x4fa110 ls_ikaemos_pking_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemos_pking_intro_cs_end() {
    enter!(C_IKTOP_PKING_INTRO_CS_END);
    ls_iona_cb_npc_send_go(p!(c"Ikaemos Priest King"));
    level_script_event_active = 1;
    ls_iona_cb_trigger_set_script_use(p!(c"ikaemosext"), null_mut());
}

/// 0x4fa140 lsf_ikaemos_boss_killed.
unsafe fn lsf_ikaemos_boss_killed() {
    enter!(C_IKTOP_BOSS_KILLED);
    if ls_ikaemostopint_boss_killed_done == 0
        && flag(cur_level_index, c"ikaemos_boss_killed")
        && game_flags & GF_CUTSCENE == 0
    {
        ls_ikaemostopint_boss_killed_done = 1;
        ls_iona_cb_music_play(level_music, true);
    }
    if !flag(cur_level_index, c"ikaemos_boss_killed")
        && flag(cur_level_index, c"ikaemos_found_boss")
        && ls_iona_cb_npc_is_dead(p!(c"Ikaemos Priest King"))
        && ls_iona_cb_party_count_item_by_name(p!(c"Ring of Stone")) != 0
    {
        set_flag(cur_level_index, c"ikaemos_boss_killed", true);
        set_flag(cur_level_index, c"got_ring_of_stone", true);
        level_script_event_active = 0;
        ls_iona_cb_trigger_set_exit(p!(c"ikaemosext"), null_mut());
        ls_iona_cb_hud_show_message(ls_iona_cb_xstr(484));
    }
}

/// 0x4fa230 ls_ikaemostopint_use.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemostopint_use(name: *const c_char) -> c_char {
    enter!(C_IKTOP_USE);
    const SLOTS: [(&core::ffi::CStr, &core::ffi::CStr); 4] = [
        (c"Puzzle-Slot01", c"ikaemos_slot1"),
        (c"Puzzle-Slot02", c"ikaemos_slot2"),
        (c"Puzzle-Slot03", c"ikaemos_slot3"),
        (c"Puzzle-Slot04", c"ikaemos_slot4"),
    ];
    for (object, slot_flag) in SLOTS {
        if eq(name, object) {
            if flag(cur_level_index, slot_flag) {
                ls_iona_cb_party_member_say(p!(c"Joseph"), ls_iona_cb_xstr(486), 5.0);
            }
            set_flag(cur_level_index, slot_flag, true);
            return 1;
        }
    }
    if eq(name, c"Bellias02") || eq(name, c"Box01") {
        ls_iona_cb_party_member_say(p!(c"Joseph"), ls_iona_cb_xstr(487), 5.0);
        return 1;
    }
    if eq(name, c"ikaemosext") {
        ls_iona_cb_party_member_say(p!(c"Joseph"), ls_iona_cb_xstr(488), 5.0);
    }
    0
}

// =================================================================================================================
// game/level_script_ikaemosl2.cpp (IkaemosBottomInt2)
// =================================================================================================================

/// 0x4eee60 ls_ikaemosbottomint2_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosbottomint2_init() {
    enter!(C_IKBOT2_INIT);
    level_music = ls_iona_cb_music_find_by_name(p!(c"IkaemosPalace"));
    ls_iona_cb_game_stage_set(0xf);
    ls_iona_cb_timer_set_timeout(addr_of_mut!(ls_ikaemosbottomint2_timer), 20000);
    if !flag(cur_level_index, c"trapped_titus") {
        set_flag(cur_level_index, c"titus_intro", false);
        ls_iona_cb_set_titus_combat_enabled(false);
        ls_ikaemosbottomint2_titus_intro_done = 0;
        ls_ikaemosbottomint2_trapped_titus_done = 0;
        return;
    }
    ls_iona_cb_npc_set_disabled(p!(c"Titus"), true);
    ls_ikaemosbottomint2_titus_intro_done = 1;
    ls_ikaemosbottomint2_trapped_titus_done = 1;
}

/// 0x4eeef0 ls_ikaemosbottomint2_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosbottomint2_frame() {
    enter!(C_IKBOT2_FRAME);
    if !flag(cur_level_index, c"titus_intro") {
        ls_iona_cb_play_cutscene(p!(c"Titus-Intro"), Some(rs_ls_iona_ls_ikaemosbottomint2_titus_intro_cs_end));
        set_flag(cur_level_index, c"titus_intro", true);
    }
    if ls_ikaemosbottomint2_titus_intro_done == 0 && flag(cur_level_index, c"titus_intro") && game_flags & GF_CUTSCENE == 0 {
        ls_ikaemosbottomint2_titus_intro_done = 1;
        let music = ls_iona_cb_music_find_by_name(p!(c"Titus"));
        ls_iona_cb_music_play(music, true);
    }
    if !flag(cur_level_index, c"trapped_titus") {
        if flag(cur_level_index, c"titus_intro") && ls_iona_cb_party_count_item_by_name(p!(c"Ring of Stone")) == 0 {
            ls_ikaemosbottomint2_jekhar_remark();
        } else if flag(cur_level_index, c"titus_intro")
            && ls_iona_cb_npc_is_dead(p!(c"Titus"))
            && ls_iona_cb_party_count_item_by_name(p!(c"Ring of Stone")) != 0
        {
            ls_iona_cb_npc_drop_loot(p!(c"Titus"));
            ls_iona_cb_play_cutscene(p!(c"Titus-Death"), Some(rs_ls_iona_ls_ikaemosbottomint2_titus_death_cs_end));
            set_flag(cur_level_index, c"trapped_titus", true);
        }
    }
    if ls_ikaemosbottomint2_trapped_titus_done == 0
        && flag(cur_level_index, c"trapped_titus")
        && game_flags & GF_CUTSCENE == 0
    {
        ls_ikaemosbottomint2_trapped_titus_done = 1;
        ls_iona_cb_music_play(ls_iona_cb_music_find_by_name(p!(c"IkaemosPalace")), true);
    }
}

/// 0x4ef090 ls_ikaemosbottomint2_titus_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosbottomint2_titus_intro_cs_end() {
    enter!(C_IKBOT2_TITUS_INTRO_CS_END);
    ls_iona_cb_npc_send_go(p!(c"Titus"));
    ls_iona_cb_set_titus_combat_enabled(true);
    ls_iona_cb_timer_set_timeout(addr_of_mut!(ls_ikaemosbottomint2_timer), 30000);
    level_script_event_active = 1;
}

/// 0x4ef0c0 ls_ikaemosbottomint2_titus_death_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosbottomint2_titus_death_cs_end() {
    enter!(C_IKBOT2_TITUS_DEATH_CS_END);
    ls_iona_cb_npc_set_disabled(p!(c"Titus"), true);
    level_script_event_active = 0;
}

/// 0x4ef0e0 ls_ikaemosbottomint2_jekhar_remark.
unsafe fn ls_ikaemosbottomint2_jekhar_remark() {
    enter!(C_IKBOT2_JEKHAR_REMARK);
    if ls_iona_cb_timer_elapsed(addr_of_mut!(ls_ikaemosbottomint2_timer)) {
        ls_iona_cb_party_member_say(p!(c"Jekhar"), ls_iona_cb_xstr(483), 5.0);
        ls_iona_cb_timer_set_timeout(addr_of_mut!(ls_ikaemosbottomint2_timer), 25000);
    }
}

// =================================================================================================================
// game/level_script_ikaemosext.cpp, _ikaemosext2.cpp, _ikaemosbottomint.cpp
// =================================================================================================================

/// 0x4f9e50 ls_ikaemosext_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosext_init() {
    enter!(C_IKEXT_INIT);
    level_music = ls_iona_cb_music_find_by_name(p!(c"IkaemosExt"));
    ls_iona_cb_game_stage_set(5);
}

/// 0x4f9e70 ls_ikaemosext_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosext_frame() {
    enter!(C_IKEXT_FRAME);
    if !flag(cur_level_index, c"ikaemos_intro") {
        set_flag(cur_level_index, c"ikaemos_intro", true);
        ls_iona_cb_play_cutscene(p!(c"Nar-Ikaemos"), None);
    }
}

/// 0x4ef120 ls_ikaemosext2_init (the stage before the music here).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosext2_init() {
    enter!(C_IKEXT2_INIT);
    ls_iona_cb_game_stage_set(0xf);
    level_music = ls_iona_cb_music_find_by_name(p!(c"IkaemosExt"));
}

/// 0x4ef140 ls_ikaemosext2_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosext2_frame() {
    enter!(C_IKEXT2_FRAME);
    if !flag(cur_level_index, c"ikaemos2_intro") {
        set_flag(cur_level_index, c"ikaemos2_intro", true);
        ls_iona_cb_play_cutscene(p!(c"Nar-IkaemosAct4"), None);
    }
}

/// 0x4fa400 ls_ikaemosbottomint_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_ikaemosbottomint_init() {
    enter!(C_IKBOT_INIT);
    level_music = ls_iona_cb_music_find_by_name(p!(c"IkaemosPalace"));
    ls_iona_cb_game_stage_set(5);
}

// =================================================================================================================
// game/level_script_catacombs.cpp (Catacombs)
// =================================================================================================================

/// &lobjs[lobj_find_by_name(name)], the index not checked (as the original); a -1 is counted.
unsafe fn ball_lobj(name: &core::ffi::CStr) -> *mut Lobj {
    let index = ls_iona_cb_lobj_find_by_name(name.as_ptr());
    if index == -1 {
        count(E_LOBJ_NOT_FOUND);
    }
    ls_iona_cb_lobj_at(index)
}

/// 0x4fde80 ls_catacombs_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_catacombs_init() {
    enter!(C_CAT_INIT);
    level_music = ls_iona_cb_music_find_by_name(p!(c"Catacombs"));
    ls_catacombs_carados_cutscene_done = 0;
    ls_catacombs_boss_dead_done = 0;
    ls_catacombs_ball1_fx = -1;
    ls_catacombs_ball2_fx = -1;
    ls_catacombs_ball1_lobj = ball_lobj(c"Puzzle-Ball01");
    ls_catacombs_ball2_lobj = ball_lobj(c"Puzzle-Ball02");
    ls_iona_cb_game_stage_set(3);
    if flag(cur_level_index, c"ball1_used") {
        lsf_ball1_used();
    }
    if flag(cur_level_index, c"ball2_used") {
        lsf_ball2_used();
    }
    if flag(cur_level_index, c"maindoor_open") {
        ls_iona_cb_door_apply_saved_state(p!(c"Puzzle-SkullDoor01"), true);
    }
    if flag(cur_level_index, c"main_crypt_open") {
        ls_iona_cb_door_apply_saved_state(p!(c"cry_tombcen"), true);
    }
    if flag(cur_level_index, c"catacombs_boss_dead") {
        ls_iona_cb_npc_set_disabled(p!(c"Carados"), true);
        ls_catacombs_carados_cutscene_done = 1;
        ls_catacombs_boss_dead_done = 1;
    }
}

/// o->pos = lobj->pos for the effect object of `handle` (obj_from_handle not tested for NULL, as the original).
unsafe fn copy_lobj_pos(handle: i32, l: *mut Lobj) {
    let dst = ls_iona_cb_obj_pos_from_handle(handle);
    let src = ls_iona_cb_lobj_pos(l);
    *dst = *src;
}

/// 0x4fdfc0 lsf_ball1_used.
unsafe fn lsf_ball1_used() {
    enter!(C_CAT_BALL1_USED);
    set_flag(cur_level_index, c"ball1_used", true);
    ls_iona_cb_door_apply_saved_state(p!(c"Puzzle-Ball01"), true);
    if ls_catacombs_ball1_fx == -1 {
        ls_catacombs_ball1_fx = ls_iona_cb_fx_create_world(p!(c"CatacombsEffect.vfx"), false);
        if ls_catacombs_ball1_fx != -1 {
            copy_lobj_pos(ls_catacombs_ball1_fx, ls_catacombs_ball1_lobj);
        }
    }
}

/// 0x4fe030 lsf_ball2_used.
unsafe fn lsf_ball2_used() {
    enter!(C_CAT_BALL2_USED);
    set_flag(cur_level_index, c"ball2_used", true);
    ls_iona_cb_door_apply_saved_state(p!(c"Puzzle-Ball02"), true);
    if ls_catacombs_ball2_fx == -1 {
        ls_catacombs_ball2_fx = ls_iona_cb_fx_create_world(p!(c"CatacombsEffect.vfx"), false);
        if ls_catacombs_ball2_fx != -1 {
            copy_lobj_pos(ls_catacombs_ball2_fx, ls_catacombs_ball2_lobj);
        }
    }
}

/// 0x4fe0a0 lsf_catacombs_boss_dead (skipped while the never-written byte 0x5fbf19 is set).
unsafe fn lsf_catacombs_boss_dead() {
    enter!(C_CAT_BOSS_DEAD);
    if cheat_gold_5fbf19 != 0 {
        return;
    }
    if ls_catacombs_boss_dead_done == 0 && flag(cur_level_index, c"catacombs_boss_dead") {
        ls_catacombs_boss_dead_done = 1;
        ls_iona_cb_music_play(level_music, true);
    }
    if flag(cur_level_index, c"got_ring_of_light") {
        return;
    }
    if ls_iona_cb_party_count_item_by_name(p!(c"Ring of Light")) != 0 {
        set_flag(cur_level_index, c"got_ring_of_light", true);
        ls_iona_cb_hud_show_message(ls_iona_cb_xstr(480));
        set_flag(cur_level_index, c"catacombs_boss_dead", true);
    }
    if !flag(cur_level_index, c"catacombs_boss_dead")
        && flag(cur_level_index, c"carados_cutscene")
        && ls_iona_cb_npc_is_dead(p!(c"Carados"))
    {
        set_flag(cur_level_index, c"catacombs_boss_dead", true);
        level_script_event_active = 0;
    }
}

/// 0x4fe1c0 ls_catacombs_frame (the cryptintro block needs the never-written byte 0x5fc014).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_catacombs_frame() {
    enter!(C_CAT_FRAME);
    let mut id: i32 = 0;
    let mut index: i32 = 0;
    ls_catacombs_sync_object_positions();
    lsf_catacombs_flag_statues_comment();
    lsf_catacombs_flag_bones_comment();
    lsf_catacombs_flag_way_comment();
    lsf_maindoor_open();
    lsf_carados_cutscene();
    lsf_catacombs_boss_dead();
    if game_debug_5fc014 != 0 && flag(cur_level_index, c"catacombs_flag_intro_played") {
        set_flag(cur_level_index, c"catacombs_flag_intro_played", true);
        ls_iona_cb_play_cutscene(p!(c"cryptintro"), None);
    }
    ls_iona_cb_trigger_trip_cur_character(&mut id, &mut index);
}

/// 0x4fe250 lsf_catacombs_flag_statues_comment.
unsafe fn lsf_catacombs_flag_statues_comment() {
    enter!(C_CAT_STATUES_COMMENT);
    if !flag(cur_level_index, c"catacombs_flag_statues_comment") && ls_iona_cb_player_near_navpoint(p!(c"$npc009"), 4.0) {
        set_flag(cur_level_index, c"catacombs_flag_statues_comment", true);
        ls_iona_cb_party_member_say(p!(c"Rosalind"), ls_iona_cb_xstr(477), 5.0);
    }
}

/// 0x4fe2c0 lsf_catacombs_flag_bones_comment (said for 6 s).
unsafe fn lsf_catacombs_flag_bones_comment() {
    enter!(C_CAT_BONES_COMMENT);
    if !flag(cur_level_index, c"catacombs_flag_bones_comment") && ls_iona_cb_player_near_navpoint(p!(c"$npc010"), 4.0) {
        set_flag(cur_level_index, c"catacombs_flag_bones_comment", true);
        ls_iona_cb_party_member_say(p!(c"Rosalind"), ls_iona_cb_xstr(478), 6.0);
    }
}

/// 0x4fe330 lsf_catacombs_flag_way_comment (sets its flag, says nothing).
unsafe fn lsf_catacombs_flag_way_comment() {
    enter!(C_CAT_WAY_COMMENT);
    if !flag(cur_level_index, c"CATACOMBS_FLAG_WAY_COMMENT") && ls_iona_cb_player_near_navpoint(p!(c"$npc011"), 5.0) {
        set_flag(cur_level_index, c"CATACOMBS_FLAG_WAY_COMMENT", true);
    }
}

/// 0x4fe380 lsf_maindoor_open.
unsafe fn lsf_maindoor_open() {
    enter!(C_CAT_MAINDOOR_OPEN);
    if !flag(cur_level_index, c"maindoor_open")
        && ls_iona_cb_player_near_navpoint(p!(c"$doortrigger"), 10.0)
        && flag(cur_level_index, c"ball1_used")
        && flag(cur_level_index, c"ball2_used")
    {
        ls_iona_cb_door_apply_saved_state(p!(c"Puzzle-SkullDoor01"), true);
        lsf_catacombs_flag_iona_comment();
        set_flag(cur_level_index, c"maindoor_open", true);
    }
}

/// 0x4fe410 lsf_catacombs_flag_iona_comment.
unsafe fn lsf_catacombs_flag_iona_comment() {
    enter!(C_CAT_IONA_COMMENT);
    if !flag(cur_level_index, c"CATACOMBS_FLAG_IONA_COMMENT") {
        set_flag(cur_level_index, c"CATACOMBS_FLAG_IONA_COMMENT", true);
        ls_iona_cb_party_member_say(p!(c"Rosalind"), ls_iona_cb_xstr(479), 6.0);
    }
}

/// 0x4fe460 ls_catacombs_sync_object_positions.
unsafe fn ls_catacombs_sync_object_positions() {
    enter!(C_CAT_SYNC_OBJECT_POSITIONS);
    if ls_catacombs_ball1_fx != -1 {
        copy_lobj_pos(ls_catacombs_ball1_fx, ls_catacombs_ball1_lobj);
    }
    if ls_catacombs_ball2_fx != -1 {
        copy_lobj_pos(ls_catacombs_ball2_fx, ls_catacombs_ball2_lobj);
    }
}

/// 0x4fe4c0 lsf_carados_cutscene.
unsafe fn lsf_carados_cutscene() {
    enter!(C_CAT_CARADOS_CUTSCENE);
    if ls_catacombs_carados_cutscene_done == 0
        && flag(cur_level_index, c"carados_cutscene")
        && game_flags & GF_CUTSCENE == 0
    {
        ls_catacombs_carados_cutscene_done = 1;
        let music = ls_iona_cb_music_find_by_name(p!(c"Boss"));
        ls_iona_cb_music_play(music, true);
    }
    if !flag(cur_level_index, c"carados_cutscene")
        && flag(cur_level_index, c"maindoor_open")
        && ls_iona_cb_player_near_navpoint(p!(c"$ctrigger"), 4.0)
    {
        set_flag(cur_level_index, c"carados_cutscene", true);
        ls_iona_cb_play_cutscene(p!(c"Carados-Intro"), Some(rs_ls_iona_ls_carados_intro_cs_end));
    }
}

/// 0x4fe580 ls_carados_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_carados_intro_cs_end() {
    enter!(C_CAT_CARADOS_INTRO_CS_END);
    ls_iona_cb_npc_goto_label(p!(c"Carados"), 1);
    ls_iona_cb_npc_goto_label(p!(c"Bone Mage#Guard1"), 1);
    ls_iona_cb_npc_goto_label(p!(c"Bone Mage#Guard2"), 1);
    level_script_event_active = 1;
}

/// 0x4fe5b0 ls_catacombs_lobj_state: the saved open state of a level object (compared in the check build).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_catacombs_lobj_state(name: *const c_char) -> bool {
    enter!(C_CAT_LOBJ_STATE);
    let mut open = false;
    let mut locked = false;
    ls_iona_cb_two_stage_get(&mut open, &mut locked, ls_iona_cb_lobj_from_index(ls_iona_cb_lobj_find_by_name(name)));
    open
}

/// The king tombs other than E and F (A-D, G-M; there is no J) all closed, and the central crypt not yet open: the
/// test of ls_catacombs_use's 2000 XP (the C++ writes the same chain twice, once per tomb).
unsafe fn catacombs_kings_closed() -> bool {
    const OTHERS: [&core::ffi::CStr; 10] = [
        c"cry_kinga", c"cry_kingb", c"cry_kingc", c"cry_kingd", c"cry_kingg", c"cry_kingh", c"cry_kingi", c"cry_kingk",
        c"cry_kingl", c"cry_kingm",
    ];
    for tomb in OTHERS {
        if ls_iona_cb_catacombs_lobj_state(tomb.as_ptr()) {
            return false;
        }
    }
    !flag(cur_level_index, c"main_crypt_open")
}

/// 0x4fe5e0 ls_catacombs_use.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_catacombs_use(name: *const c_char) -> c_char {
    enter!(C_CAT_USE);
    if eq(name, c"Puzzle-Ball01") {
        lsf_ball1_used();
        return 0;
    }
    if eq(name, c"Puzzle-Ball02") {
        lsf_ball2_used();
        return 0;
    }
    if eq(name, c"Puzzle-Pedestal01") {
        lsf_ball1_used();
        return 0;
    }
    if eq(name, c"Puzzle-Pedestal02") {
        lsf_ball2_used();
        return 0;
    }
    if eq(name, c"cry_tombcen") {
        set_flag(cur_level_index, c"main_crypt_open", true);
        return 0;
    }
    for (tomb, other) in [(c"cry_kinge", c"cry_kingf"), (c"cry_kingf", c"cry_kinge")] {
        if eq(name, tomb) {
            if !ls_iona_cb_catacombs_lobj_state(other.as_ptr()) {
                return 0;
            }
            if catacombs_kings_closed() {
                ls_iona_cb_party_gain_xp(2000);
            }
            ls_iona_cb_door_apply_saved_state(p!(c"cry_tombcen"), true);
            set_flag(cur_level_index, c"main_crypt_open", true);
            return 1;
        }
    }
    0
}

// =================================================================================================================
// game/level_script_sewers.cpp (sewer, sewerboss)
// =================================================================================================================

/// The trigger layout of ls_sewer_init by stage: which of the five groups v1x .. v5x are exits (the rest script-use).
unsafe fn sewer_triggers(exit_group: i32) {
    // the fifth group has two triggers only (v51, v52)
    const GROUPS: [&[&core::ffi::CStr]; 5] = [
        &[c"v11", c"v12", c"v13"],
        &[c"v21", c"v22", c"v23"],
        &[c"v31", c"v32", c"v33"],
        &[c"v41", c"v42", c"v43"],
        &[c"v51", c"v52"],
    ];
    for (g, names) in GROUPS.iter().enumerate() {
        for name in names.iter() {
            if g as i32 == exit_group {
                ls_iona_cb_trigger_set_exit_by_refname(name.as_ptr());
            } else {
                ls_iona_cb_trigger_set_script_use_by_refname(name.as_ptr());
            }
        }
    }
}

/// 0x4ed7e0 ls_sewer_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewer_init() {
    enter!(C_SEWER_INIT);
    level_music = ls_iona_cb_music_find_by_name(p!(c"sewer"));
    if eq(ls_iona_cb_level_script_name(), c"sewer_v3") {
        ls_sewer_arrival = 3;
        if ls_iona_cb_game_stage_get() < 0x11 {
            ls_iona_cb_game_stage_set(0x10);
        }
        ls_iona_cb_trigger_set_script_use(p!(c"sewerboss"), null_mut());
        ls_iona_cb_trigger_set_script_use(p!(c"lenele1b"), null_mut());
    } else if eq(ls_iona_cb_level_script_name(), c"sewer_v2") {
        ls_sewer_arrival = 2;
        ls_iona_cb_game_stage_set(7);
    } else {
        ls_sewer_arrival = 1;
        // the original compares with "lenele1d" and sets stage 0 either way (0x4ed88b)
        if eq(ls_iona_cb_level_prev_filename(), c"lenele1d") {
            ls_iona_cb_game_stage_set(0);
        } else {
            ls_iona_cb_game_stage_set(0);
        }
        if !flag(LEVEL_LENELE1AA, c"unhide_cerval") || flag(cur_level_index, c"cerval_done") {
            ls_iona_cb_npc_set_disabled(p!(c"Cerval"), true);
        }
    }

    if ls_iona_cb_game_stage_get() >= 9 {
        // v51 and v52 exits, the others script-use
        sewer_triggers(4);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateC3"), false);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateB2"), true);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateA3"), true);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateA2"), true);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateA1"), true);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateB1"), true);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateC1"), true);
        return;
    }
    if ls_iona_cb_game_stage_get() >= 7 {
        sewer_triggers(3);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateC3"), false);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateB2"), false);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateA3"), true);
        ls_iona_cb_door_apply_saved_state(p!(c"$GateA2"), true);
        if ls_iona_cb_game_stage_get() >= 8 {
            ls_iona_cb_door_apply_saved_state(p!(c"$GateA1"), true);
            ls_iona_cb_door_apply_saved_state(p!(c"$GateB1"), true);
            ls_iona_cb_door_apply_saved_state(p!(c"$GateC1"), false);
        } else {
            ls_iona_cb_door_apply_saved_state(p!(c"$GateA1"), false);
            ls_iona_cb_door_apply_saved_state(p!(c"$GateB1"), false);
            ls_iona_cb_door_apply_saved_state(p!(c"$GateC1"), true);
        }
        return;
    }
    if ls_iona_cb_game_stage_get() >= 6 {
        sewer_triggers(2);
    } else if ls_iona_cb_game_stage_get() >= 4 {
        sewer_triggers(1);
    } else {
        sewer_triggers(0);
    }
}

/// 0x4edc30 ls_sewerboss_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewerboss_init() {
    enter!(C_SEWERBOSS_INIT);
    ls_sewerboss_avoid_spline = -1;
    level_music = ls_iona_cb_music_find_by_name(p!(c"sewer"));
    if flag(LEVEL_LPALACEINT, c"got_ring_of_darkness") {
        ls_iona_cb_trigger_set_script_use(p!(c"lpalaceint"), null_mut());
    } else if flag(LEVEL_SEWER, c"sewer_found_tb") && !flag(LEVEL_SEWER, c"tb_killed") {
        ls_iona_cb_trigger_set_script_use(p!(c"lpalaceint"), null_mut());
        ls_iona_cb_trigger_set_script_use(p!(c"sewer"), null_mut());
    } else {
        ls_iona_cb_trigger_set_exit(p!(c"lpalaceint"), null_mut());
        ls_iona_cb_trigger_set_exit(p!(c"sewer"), null_mut());
    }
    if flag(LEVEL_SEWER, c"tb_killed") {
        ls_iona_cb_npc_set_disabled(p!(c"Broken Brass Golem#boss1"), true);
        ls_iona_cb_npc_set_disabled(p!(c"Broken Brass Golem#boss2"), true);
        ls_iona_cb_npc_set_disabled(p!(c"Brass Golem#block1"), true);
        ls_iona_cb_npc_set_disabled(p!(c"Brass Golem#block2"), true);
        ls_iona_cb_npc_set_disabled(p!(c"Iron Golem#boss"), true);
    }
}

/// 0x4edd30 ls_sewerboss_leave.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewerboss_leave() {
    enter!(C_SEWERBOSS_LEAVE);
    if ls_sewerboss_avoid_spline != -1 {
        ls_iona_cb_avoid_spline_free(ls_sewerboss_avoid_spline);
    }
}

/// 0x4edd50 ls_sewer_frame (the remarks on the first visit only).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewer_frame() {
    enter!(C_SEWER_FRAME);
    if ls_sewer_arrival == 1 {
        lsf_sewers_flag_where_comment();
        lsf_sewers_flag_passage_comment();
        lsf_sewers_flag_smell_comment();
        lsf_sewers_flag_doll_comment();
        lsf_sewers_flag_crate_comment();
        lsf_sewers_flag_different_comment();
        lsf_sewer_flag_scene_a();
        ls_iona_cb_empty_frame_hook_40acc0();
        lsf_sewer_flag_found_crate();
    }
}

/// 0x4edd90 lsf_sewer_flag_scene_a.
unsafe fn lsf_sewer_flag_scene_a() {
    enter!(C_SEWER_SCENE_A);
    if !flag(cur_level_index, c"sewer_flag_scene_a") && ls_iona_cb_player_near_navpoint(p!(c"$ControlA"), 5.0) {
        set_flag(cur_level_index, c"sewer_flag_scene_a", true);
    }
}

/// 0x4edde0 lsf_sewer_flag_found_crate.
unsafe fn lsf_sewer_flag_found_crate() {
    enter!(C_SEWER_FOUND_CRATE);
    if !flag(cur_level_index, c"sewer_flag_found_crate")
        && ls_iona_cb_npc_is_dead(p!(c"Thief#$npc092"))
        && ls_iona_cb_npc_is_dead(p!(c"Thief#$npc093"))
        && ls_iona_cb_npc_is_dead(p!(c"Thief#$npc094"))
    {
        set_flag(cur_level_index, c"sewer_flag_found_crate", true);
    }
}

/// One of Flece's remarks: once, within `dist` of the navpoint.
unsafe fn sewers_remark(flag_name: &core::ffi::CStr, navpoint: &core::ffi::CStr, text: i32, time: f32) {
    if !flag(cur_level_index, flag_name) && ls_iona_cb_player_near_navpoint(navpoint.as_ptr(), 4.0) {
        set_flag(cur_level_index, flag_name, true);
        ls_iona_cb_party_member_say(p!(c"Flece"), ls_iona_cb_xstr(text), time);
    }
}

/// 0x4ede50 lsf_sewers_flag_crate_comment.
unsafe fn lsf_sewers_flag_crate_comment() {
    enter!(C_SEWERS_CRATE_COMMENT);
    sewers_remark(c"sewers_flag_crate_comment", c"$npc100", 549, 5.0);
}

/// 0x4edec0 lsf_sewers_flag_different_comment.
unsafe fn lsf_sewers_flag_different_comment() {
    enter!(C_SEWERS_DIFFERENT_COMMENT);
    sewers_remark(c"sewers_flag_different_comment", c"$npc099", 550, 5.0);
}

/// 0x4edf30 lsf_sewers_flag_passage_comment.
unsafe fn lsf_sewers_flag_passage_comment() {
    enter!(C_SEWERS_PASSAGE_COMMENT);
    sewers_remark(c"sewers_flag_passage_comment", c"$npc098", 551, 5.0);
}

/// 0x4edfa0 lsf_sewers_flag_doll_comment (when the bacite "doll" is dead).
unsafe fn lsf_sewers_flag_doll_comment() {
    enter!(C_SEWERS_DOLL_COMMENT);
    if !flag(cur_level_index, c"sewers_flag_doll_comment") && ls_iona_cb_npc_is_dead(p!(c"Brown Bacite#doll")) {
        set_flag(cur_level_index, c"sewers_flag_doll_comment", true);
        ls_iona_cb_party_member_say(p!(c"Flece"), ls_iona_cb_xstr(552), 5.0);
    }
}

/// 0x4ee000 lsf_sewers_flag_where_comment.
unsafe fn lsf_sewers_flag_where_comment() {
    enter!(C_SEWERS_WHERE_COMMENT);
    sewers_remark(c"sewers_flag_where_comment", c"$npc097", 553, 5.0);
}

/// 0x4ee070 lsf_sewers_flag_smell_comment (said for 4 s).
unsafe fn lsf_sewers_flag_smell_comment() {
    enter!(C_SEWERS_SMELL_COMMENT);
    sewers_remark(c"sewers_flag_smell_comment", c"$npc096", 554, 4.0);
}

/// 0x4ee0e0 ls_sewerboss_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewerboss_frame() {
    enter!(C_SEWERBOSS_FRAME);
    lsf_sewer_found_tb();
    ls_iona_cb_tentacle_beast_battle_update();
    let timer = addr_of_mut!(ls_sewerboss_music_timer);
    if ls_iona_cb_timer_valid(timer) && ls_iona_cb_timer_elapsed(timer) {
        ls_iona_cb_timer_invalidate(timer);
        ls_iona_cb_music_play(ls_iona_cb_music_find_by_name(p!(c"Sewer Boss")), true);
    }
    if ls_iona_cb_sewerboss_golems_dead() && ls_sewerboss_golems_done == 0 {
        ls_iona_cb_camera_set_mode(4);
        ls_sewerboss_golems_done = 1;
        ls_iona_cb_music_play(ls_iona_cb_music_find_by_name(p!(c"Sewer")), true);
    }
    if ls_iona_cb_sewerboss_golems_dead() && !flag(LEVEL_SEWER, c"tb_killed") {
        set_flag(LEVEL_SEWER, c"tb_killed", true);
        ls_iona_cb_npc_goto_label(p!(c"Brass Golem#block1"), 2);
        ls_iona_cb_npc_goto_label(p!(c"Brass Golem#block2"), 2);
        ls_iona_cb_trigger_set_exit(p!(c"lpalaceint"), null_mut());
        ls_iona_cb_trigger_set_exit(p!(c"sewer"), null_mut());
        level_script_event_active = 0;
        if ls_sewerboss_avoid_spline != -1 {
            ls_iona_cb_avoid_spline_free(ls_sewerboss_avoid_spline);
            ls_sewerboss_avoid_spline = -1;
        }
        for i in 0..NUM_TENTACLES {
            ls_iona_cb_tentacle_begin_sink(i, 7000);
        }
        tentacle_beast_battle_started = 0;
    }
}

/// 0x4ee220 ls_sewerboss_golems_dead (compared in the check build).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewerboss_golems_dead() -> bool {
    enter!(C_SEWERBOSS_GOLEMS_DEAD);
    ls_iona_cb_npc_is_dead(p!(c"Broken Brass Golem#boss1"))
        && ls_iona_cb_npc_is_dead(p!(c"Broken Brass Golem#boss2"))
        && ls_iona_cb_npc_is_dead(p!(c"Iron Golem#boss"))
}

/// 0x4ee260 lsf_sewer_found_tb.
unsafe fn lsf_sewer_found_tb() {
    enter!(C_SEWER_FOUND_TB);
    if !flag(LEVEL_SEWER, c"sewer_found_tb") && ls_iona_cb_player_near_navpoint(p!(c"$tbintro"), 10.0) {
        ls_iona_cb_play_cutscene(p!(c"TB-Intro"), Some(rs_ls_iona_ls_sewer_tb_intro_cs_end));
        set_flag(LEVEL_SEWER, c"sewer_found_tb", true);
        ls_iona_cb_trigger_set_script_use(p!(c"lpalaceint"), null_mut());
        ls_iona_cb_trigger_set_script_use(p!(c"sewer"), null_mut());
    }
}

/// 0x4ee2d0 ls_sewer_tb_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewer_tb_intro_cs_end() {
    enter!(C_SEWER_TB_INTRO_CS_END);
    for i in 0..NUM_TENTACLES {
        let c = ls_iona_cb_tentacle_character(i);
        ls_iona_cb_character_or_flags(c, CF_COMBAT_READY);
        ls_iona_cb_character_go_idle(c);
    }
    tentacle_beast_tentacles_up = 4;
    tentacle_beast_battle_started = 1;
    ls_iona_cb_camera_set_mode(3);
    let sentinel = ls_iona_cb_party_sentinel();
    let mut p = ls_iona_cb_party_first();
    while p != sentinel {
        let c = ls_iona_cb_player_character(p);
        ls_iona_cb_character_clear_prop_tag(c);
        ls_iona_cb_character_or_flags(c, CF_COMBAT_READY);
        p = ls_iona_cb_party_next(p);
    }
    ls_iona_cb_timer_set_timeout(addr_of_mut!(ls_sewerboss_music_timer), 500);
    ls_sewerboss_golems_done = 0;
    ls_sewer_create_avoid_spline();
    level_script_event_active = 1;
    ls_iona_cb_npc_goto_label(p!(c"Broken Brass Golem#boss1"), 1);
    ls_iona_cb_npc_goto_label(p!(c"Broken Brass Golem#boss2"), 1);
    ls_iona_cb_npc_goto_label(p!(c"Brass Golem#block1"), 1);
    ls_iona_cb_npc_goto_label(p!(c"Brass Golem#block2"), 1);
    ls_iona_cb_npc_goto_label(p!(c"Iron Golem#boss"), 1);
}

/// 0x4ee3c0 ls_sewer_create_avoid_spline: two segments around the beast's pool, given twice (cells (1, 2), (2, 2)).
/// The original leaves entries 4-7 of the description uninitialised; avoid_spline_create reads only `count` entries,
/// so the zeroes here change nothing.
unsafe fn ls_sewer_create_avoid_spline() {
    enter!(C_SEWER_CREATE_AVOID_SPLINE);
    let c = vector2 { x: 234.7, y: -155.0 };
    let d = vector2 { x: 234.7, y: -145.0 };
    let a = vector2 { x: 258.0, y: -145.0 };
    let b = vector2 { x: 258.0, y: -156.0 };
    let mut def = avoid_spline_def::default();
    def.cell_x[0] = 1;
    def.cell_y[0] = 2;
    def.p0[0] = c;
    def.p1[0] = d;
    def.cell_x[1] = 1;
    def.cell_y[1] = 2;
    def.p0[1] = a;
    def.p1[1] = b;
    def.cell_x[2] = 2;
    def.cell_y[2] = 2;
    def.p0[2] = c;
    def.p1[2] = d;
    def.cell_x[3] = 2;
    def.cell_y[3] = 2;
    def.p0[3] = a;
    def.p1[3] = b;
    def.count = 4;
    ls_sewerboss_avoid_spline = ls_iona_cb_avoid_spline_create(&mut def);
}

/// 0x4ee4f0 ls_sewer_use (both records).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewer_use(name: *const c_char) -> c_char {
    enter!(C_SEWER_USE);
    if eq(name, c"S1-CRmB-LevB02") {
        ls_iona_cb_door_apply_saved_state(p!(c"$GateB2"), true);
        return 0;
    }
    if eq(name, c"lpalaceint") {
        ls_iona_cb_party_member_say(p!(c"Joseph"), ls_iona_cb_xstr(555), 5.0);
        return 0;
    }
    if eq(name, c"lenele3d") {
        ls_iona_cb_party_member_say(p!(c"Joseph"), ls_iona_cb_xstr(556), 5.0);
    }
    0
}

/// 0x4ee580 ls_sewer_action: the gate wheels of the conversation scripts.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_iona_ls_sewer_action(action: *mut DialogueAction) {
    enter!(C_SEWER_ACTION);
    let door = |name: &core::ffi::CStr, open: bool| ls_iona_cb_door_apply_saved_state(name.as_ptr(), open);
    if eq(ls_iona_cb_action_name(action), c"OpenGateA1") {
        door(c"$GateA1", true);
        door(c"$GateB1", false);
        door(c"ControlWheelA01", true);
    }
    if eq(ls_iona_cb_action_name(action), c"OpenGateB1") {
        door(c"$GateB1", true);
        door(c"$GateA1", false);
        door(c"ControlWheelA01", false);
    }
    if eq(ls_iona_cb_action_name(action), c"OpenGateA2") {
        door(c"$GateA2", true);
        door(c"ControlWheelA02", true);
    }
    if eq(ls_iona_cb_action_name(action), c"OpenGateA3") {
        door(c"$GateA3", true);
        door(c"ControlWheelA03", true);
    }
    if eq(ls_iona_cb_action_name(action), c"OpenGateC1") {
        door(c"$GateC1", true);
        door(c"ControlWheelC01", true);
    }
    if eq(ls_iona_cb_action_name(action), c"OpenGateC3") {
        door(c"$GateC3", true);
        door(c"ControlWheelC02", true);
    }
    if eq(ls_iona_cb_action_name(action), c"OpenAllGates") {
        door(c"$GateA1", true);
        door(c"$GateB1", true);
        door(c"$GateA2", true);
        door(c"$GateA3", true);
    }
    if eq(ls_iona_cb_action_name(action), c"CervalHostile") {
        ls_iona_cb_npc_goto_label(p!(c"Cerval"), 1);
    }
}

const _: () = assert!(C_FUNCTIONS == super::C_FUNCTIONS_CHECK);
} // mod game

#[cfg(test)]
mod tests {
    /// The counter layout the glue's fn_names table follows (modern/rust_ls_iona.cpp).
    #[test]
    fn counter_layout() {
        assert_eq!(super::C_FUNCTIONS_CHECK, 67);
    }
}
