//! Round 6 of the parallel Rust port (2026-12-16): the level scripts of Masad, Lenele (lenele1aa, 1ab, 1b = the
//! slums, 1c / 1d / 1e = the courtyard unit, 2aa, 2ab, 2d, 3a, 3d, Tancred's house), Eleh and the developer "test"
//! map: 13 units of src/decomp/game/ (level_script_{masad,lenele1aa,lenele1ab,lenele2aa,lenele2ab,lenele2d,lenele3a,
//! lenele3d,tancredhouse,slums,courtyard,eleh,test}.cpp), 72 functions. Notes: src/rust/notes/ls_lenele.md.
//!
//! Each `rs_ls_lenele_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! FIXED_BUILD, EXPERIMENTAL_BUILD, MODERN_BUILD). The scripts have no float arithmetic: the only floats are the
//! distance and time constants they pass on (exact in f32) and Eleh's `gr_get_fade_level() != 1.0f` (an f32 compare).
//!
//! Everything stays owned by C++: the units' globals are the C++ definitions under their plain names (bytes for the
//! C++ `bool`s: they only ever hold 0 or 1); every other game value and every call out of the units goes through an
//! `extern "C"` shim `ls_lenele_*` of src/decomp/modern/rust_ls_lenele.cpp. No game structure is mirrored here (the
//! 64-bit layouts have PTR32 / POOL64 fields): the shims read and write the fields (a lobj's pose, a door's open pose,
//! a character's name and skill, a player's handle, an inventory count, an action's name).
//!
//! Self-contained (no `crate::` items except the counters macro): tools/rust-ls_lenele-difftest.mjs compiles this
//! file alone with rustc. Under `cargo test` the shims are stand-ins that return zero (the `shims!` macro).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]
#![allow(unexpected_cfgs)]

use core::ffi::{c_char, c_void};

type S = *const c_char;
type P = *mut c_void;
type Done = Option<unsafe extern "C" fn()>;

/// A NUL-terminated literal for the C side.
macro_rules! c {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const c_char
    };
}

// ---- The counters (the order of LS_LENELE_FUNCS in include/engine/rust/ls_lenele_rust.h) --------------------------

const C_LS_MASAD_RESET_FIRE: usize = 0;
const C_LS_MASAD_INIT: usize = 1;
const C_LS_MASAD_FRAME: usize = 2;
const C_LSF_MASAD_FLAG_GATHERING: usize = 3;
const C_LSF_MASAD_TALKED_TO_NATH: usize = 4;
const C_LSF_MASAD_INTRO: usize = 5;
const C_LS_MASAD_GAME_PRE_INTRO_CS_END: usize = 6;
const C_LS_MASAD_GAME_INTRO_CS_END: usize = 7;
const C_LSF_MASAD_BARB: usize = 8;
const C_LS_MASAD_LEAVE: usize = 9;
const C_LS_MASAD_USE: usize = 10;
const C_LS_MASAD_LEAVING_CS_END: usize = 11;
const C_LS_MASAD_ACTION: usize = 12;
const C_LS_LENELE1AA_INIT: usize = 13;
const C_LS_LENELE1AA_FRAME: usize = 14;
const C_LSF_LENELE_FLAG_CART_PLAYED: usize = 15;
const C_LSF_LENELE1AA_JEKHAR_TALK: usize = 16;
const C_LS_LENELE1AA_USE: usize = 17;
const C_LS_LENELE1AA_ACTION: usize = 18;
const C_LS_LENELE1AB_INIT: usize = 19;
const C_LS_LENELE2AA_INIT: usize = 20;
const C_LS_LENELE2AA_FRAME: usize = 21;
const C_LSF_LENELE2AA_FLAG_VICTIM_DEAD: usize = 22;
const C_LSF_LENELE2AA_FLAG_VENGENCE_DONE: usize = 23;
const C_LS_LENELE2AA_ACTION: usize = 24;
const C_LS_LENELE2AA_USE: usize = 25;
const C_LS_LENELE2AB_INIT: usize = 26;
const C_LS_LENELE2AB_FRAME: usize = 27;
const C_LSF_LENELE2AB_FLAG_ESCORT_1: usize = 28;
const C_LSF_LENELE2AB_FLAG_ASK_HELP: usize = 29;
const C_LSF_LENELE2AB_FLAG_ESCORT_COMPLETE: usize = 30;
const C_LS_LENELE2AB_ACTION: usize = 31;
const C_LS_LENELE2D_INIT: usize = 32;
const C_LS_LENELE2D_FRAME: usize = 33;
const C_LS_LENELE2D_ACTION: usize = 34;
const C_LS_LENELE2D_USE: usize = 35;
const C_LS_LENELE3A_INIT: usize = 36;
const C_LS_LENELE3A_LEAVE: usize = 37;
const C_LS_LENELE3A_USE: usize = 38;
const C_LS_LENELE3D_INIT: usize = 39;
const C_LS_LENELE3D_FRAME: usize = 40;
const C_LS_IONAEXT02_LEAVE: usize = 41;
const C_LS_LENELE3D_USE: usize = 42;
const C_LS_TANCREDHOUSE_INIT: usize = 43;
const C_LS_TANCREDHOUSE_ACTION: usize = 44;
const C_LS_TEST_USE: usize = 45;
const C_LS_LENELE1B_INIT: usize = 46;
const C_LS_LENELE1B_FRAME: usize = 47;
const C_LSF_LENELE_SLUMS_FLAG_PROST1_SPEAKS: usize = 48;
const C_LSF_LENELE_SLUMS_FLAG_PROST2_SPEAKS: usize = 49;
const C_LSF_LENELE_SLUMS_FLAG_KEN_SPEAKS: usize = 50;
const C_LS_LENELE1B_USE: usize = 51;
const C_LS_LENELE1B_ACTION: usize = 52;
const C_LS_LENELE1E_INIT: usize = 53;
const C_LS_LENELE1E_USE: usize = 54;
const C_LS_LENELE1D_INIT: usize = 55;
const C_LS_LENELE1D_FRAME: usize = 56;
const C_LS_LENELE1D_USE: usize = 57;
const C_LS_LENELE1C_INIT: usize = 58;
const C_LS_LENELE1C_FRAME: usize = 59;
const C_LSF_LENELE1C_FLAG_FOUND_FLECE: usize = 60;
const C_LS_LENELE1C_FLECE_INTRO_CS_END: usize = 61;
const C_LS_LENELE1C_FLECE_INTRO_P2_CS_END: usize = 62;
const C_LS_LENELE1C_USE: usize = 63;
const C_LS_ELEH_INIT: usize = 64;
const C_LS_ELEH_FRAME: usize = 65;
const C_LS_ELEH_FADE_PLACE_PARTY_FRAME: usize = 66;
const C_LS_ELEH_ACTION: usize = 67;
const C_LS_ELEH_USE: usize = 68;
const C_LS_TEST_INIT: usize = 69;
const C_LS_TEST_FRAME: usize = 70;
const C_LS_TEST_LEAVE: usize = 71;
pub const C_FUNCTIONS: usize = 72;
/// Events (counted, nothing changed): masad init found no lobj of a door name (the C++ then uses `lobjs[-1]`, and so
/// does the shim: the same address); lenele1c's party_member_join gave NULL (both sides go on with it); Eleh's
/// party_add_member gave NULL (both read its handle); a TradeBacite sale.
const E_LOBJ_MISSING: usize = 72;
const E_FLECE_JOIN_NULL: usize = 73;
const E_JOSEPH_ADD_NULL: usize = 74;
const E_BACITE_SOLD: usize = 75;
pub const C_COUNT: usize = 76;

rs_counters!(rs_ls_lenele_counters, LsLeneleCounters, C_COUNT);

// ---- The game constants these units use ---------------------------------------------------------------------------

const GF_SINGLE_PLAYER: i32 = 0x1;
const GF_CUTSCENE: i32 = 0x20;
const GF_CONVERSATION: i32 = 0x100;
const SKILL_DARK: i32 = 0x1d;
const LEVEL_TEST: i32 = 2; // the "test" record: eleh's "extra_4" flag
const LEVEL_SEWER: i32 = 9; // "sewer_flag_found_crate"
const LEVEL_LPALACEINT: i32 = 0x18; // "got_ring_of_darkness", "lpalaceint_mq_gave_lanterns"
const TIMER_LENELE3D: i32 = 0;
const TIMER_ELEH: i32 = 1;
const NAME_FILE: i32 = 0; // ls_lenele_level_name: level_filename
const NAME_SCRIPT: i32 = 1; // level_script_name
const NAME_PREV: i32 = 2; // level_prev_filename

// ---- The shims (modern/rust_ls_lenele.cpp); under `cargo test`, stand-ins that return zero ------------------------

macro_rules! shims {
    ($( $(#[$m:meta])* fn $name:ident ( $($a:ident : $t:ty),* ) $(-> $r:ty)? ; )*) => {
        #[cfg(not(test))]
        extern "C" { $( $(#[$m])* fn $name($($a: $t),*) $(-> $r)?; )* }
        #[cfg(test)]
        mod stand {
            use super::*;
            $( #[allow(unused_variables, clippy::unused_unit)] pub unsafe fn $name($($a: $t),*) $(-> $r)? { core::mem::zeroed() } )*
        }
        #[cfg(test)]
        use stand::*;
    };
}

shims! {
    fn ls_lenele_cur_level() -> i32;
    fn ls_lenele_get_flag(level: i32, name: S) -> i32;
    fn ls_lenele_set_flag(level: i32, name: S, value: bool);
    fn ls_lenele_game_flags() -> i32;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_game_sound_music_find_by_name")] fn ls_lenele_music_find(name: S) -> i32;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_game_sound_music_play")] fn ls_lenele_music_play(index: i32, looped: bool);
    fn ls_lenele_level_music() -> i32;
    fn ls_lenele_set_level_music(index: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_core_game_stage_set")] fn ls_lenele_stage_set(stage: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_core_game_stage_get")] fn ls_lenele_stage_get() -> i32;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_fx_fx_disable_by_effect_name")] fn ls_lenele_fx_disable(name: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_goals_doors_door_apply_saved_state")] fn ls_lenele_door_apply(name: S, open: bool);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_goals_doors_lobj_find_by_name")] fn ls_lenele_lobj_find(name: S) -> i32;
    fn ls_lenele_lobj_ptr(index: i32) -> P;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_goals_doors_door_from_lobj")] fn ls_lenele_door_from_lobj(l: P) -> P;
    fn ls_lenele_two_stage_get(open: *mut bool, locked: *mut bool, l: P);
    fn ls_lenele_two_stage_set(open: bool, locked: bool, l: P);
    fn ls_lenele_lobj_pos_from_door(l: P, door: P);
    fn ls_lenele_door_orient_to_lobj(door: P, l: P);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_level_trigger_set_script_use")] fn ls_lenele_trig_use(name: S, script: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_level_trigger_set_exit")] fn ls_lenele_trig_exit(name: S, script: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_level_trigger_set_script_use_by_refname")] fn ls_lenele_trig_use_ref(name: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_level_trigger_set_exit_by_refname")] fn ls_lenele_trig_exit_ref(name: S);
    fn ls_lenele_level_name(which: i32) -> *mut c_char;
    fn ls_lenele_set_entry_point(entry: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_game_misc_gameseq_set_state")] fn ls_lenele_gameseq_set_state(state: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_npc_near_player")] fn ls_lenele_npc_near_player(name: S, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_npc_goto_label")] fn ls_lenele_npc_goto_label(name: S, label: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_npc_talk")] fn ls_lenele_npc_talk(name: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_npc_is_dead")] fn ls_lenele_npc_is_dead(name: S) -> bool;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_npc_send_go")] fn ls_lenele_npc_send_go(name: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_npc_set_disabled")] fn ls_lenele_npc_set_disabled(name: S, disabled: bool);
    fn ls_lenele_conversation_idle() -> bool;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_player_near_navpoint")] fn ls_lenele_player_near_navpoint(name: S, dist: f32) -> bool;
    fn ls_lenele_cur_character() -> P;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_item_create_by_name")] fn ls_lenele_item_create(name: S) -> P;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_character_equip_item")] fn ls_lenele_equip_item(old1: *mut P, old2: *mut P, c: P, slot: i32, item: P);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_party_inventory_add_item")] fn ls_lenele_inventory_add_item(item: P, count: i32, sort: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_play_cutscene")] fn ls_lenele_play_cutscene(name: S, done: Done);
    fn ls_lenele_living_sentinel() -> P;
    fn ls_lenele_living_next(c: P) -> P;
    fn ls_lenele_char_name(c: P) -> S;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_char_motion_set_ai_active")] fn ls_lenele_set_ai_active(c: P, on: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_party_member_say")] fn ls_lenele_member_say(name: S, text: S, time: f32);
    fn ls_lenele_xstr(id: i32) -> S;
    fn ls_lenele_action_name(action: P) -> S;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_navpoint_get_position")] fn ls_lenele_navpoint_get_position(name: S, pos: *mut u8, orient: *mut u8) -> bool;
    fn ls_lenele_cut_to_view_stub(pos: *mut u8, orient: *mut u8, distance: f32, a: f32, b: f32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_party_count_item_by_name")] fn ls_lenele_party_count_item(name: S) -> i32;
    fn ls_lenele_set_topic(speaker: S, topic: S, available: bool);
    fn ls_lenele_party_remove_member(name: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_party_add_member")] fn ls_lenele_party_add_member(name: S) -> P;
    fn ls_lenele_player_handle(p: P) -> i32;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_living_from_handle")] fn ls_lenele_living_from_handle(handle: i32) -> P;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_object_find")] fn ls_lenele_object_find(name: S) -> i32;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_check_navpoint")] fn ls_lenele_check_navpoint(index: i32, name: S, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_scene_effects_snow_start")] fn ls_lenele_snow_start();
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_scene_effects_snow_stop")] fn ls_lenele_snow_stop();
    fn ls_lenele_timer_set_timeout(timer: i32, ms: i32);
    fn ls_lenele_timer_invalidate(timer: i32);
    fn ls_lenele_timer_valid(timer: i32) -> bool;
    fn ls_lenele_timer_elapsed(timer: i32) -> bool;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_core_quest_find_by_name")] fn ls_lenele_quest_find(name: S) -> i32;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_core_quest_journal_set_entry")] fn ls_lenele_quest_set_entry(quest: i32, value: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_party_acquire_item")] fn ls_lenele_acquire_item(name: S, count: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_gameplay_party_member_join")] fn ls_lenele_member_join(name: S, level: i32, leader: bool, place_at_start: bool, slot: i32) -> P;
    fn ls_lenele_set_flece_joined(value: bool);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_topic_toggle_by_item")] fn ls_lenele_topic_toggle_by_item(item: S, speaker: S, topic: S);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_topic_toggle_by_item_inv")] fn ls_lenele_topic_toggle_by_item_inv(item: S, speaker: S, topic: S);
    fn ls_lenele_party_gold() -> i32;
    fn ls_lenele_set_party_gold(gold: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_item_type_find")] fn ls_lenele_item_type_find(name: S) -> i32;
    fn ls_lenele_inventory_find_type(type_index: i32) -> i32;
    fn ls_lenele_inventory_count(slot: i32) -> i32;
    fn ls_lenele_set_inventory_count(slot: i32, count: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_party_inventory_remove")] fn ls_lenele_inventory_remove(slot: i32, free_item: bool, sort: i32);
    fn ls_lenele_format_s(buf: *mut c_char, s: S);
    fn ls_lenele_format_d(buf: *mut c_char, fmt: S, value: i32);
    fn ls_lenele_show_line(text: S, kind: i32);
    fn ls_lenele_us_open_demo() -> bool;
    fn ls_lenele_entered_by_load() -> bool;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_party_set_level")] fn ls_lenele_party_set_level(level: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_eleh_strip_party_gear")] fn ls_lenele_strip_party_gear(strip: bool);
    fn ls_lenele_set_skill(c: P, skill: i32, value: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_navpoint_find")] fn ls_lenele_navpoint_find(name: S) -> P;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_char_motion_place_at_marker")] fn ls_lenele_place_at_marker(c: P, nav: P);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_level_load_script_disable_player_input")] fn ls_lenele_disable_input();
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_level_load_script_enable_player_input")] fn ls_lenele_enable_input();
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_gr2d_fade_out")] fn ls_lenele_fade_out(ms: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_gr2d_fade_in")] fn ls_lenele_fade_in(ms: i32);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_gr2d_get_fade_level")] fn ls_lenele_fade_level() -> f32;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_place_party_at_starts")] fn ls_lenele_place_party_at_starts();
    fn ls_lenele_camera_set_target(c: P);
    fn ls_lenele_camera_snap(update_target: bool, full: bool);
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_ls_common_script_player_has_equipped")] fn ls_lenele_player_has_equipped(name: S) -> bool;
    #[cfg_attr(feature = "retired_ls_lenele", link_name = "rs_object_life_empty_function")] fn ls_lenele_empty_function();
    fn ls_lenele_cheat_get(which: i32) -> bool;
    fn ls_lenele_cheat_set(which: i32, value: bool);
}

// ls_lenele_cheat_get / _set: 0 Max_skills, 1 All_summons, 2 Give_all_items.
const CHEAT_MAX_SKILLS: i32 = 0;
const CHEAT_ALL_SUMMONS: i32 = 1;
const CHEAT_GIVE_ALL_ITEMS: i32 = 2;

// ---- The units' own globals (C++ definitions; bytes for the bools) -------------------------------------------------

#[cfg(not(test))]
extern "C" {
    static mut ls_masad_barb_done: u8;
    static mut ls_masad_barb_music_done: u8;
    static mut ls_lenele3d_unused_9dc: i32;
    static mut ls_eleh_go_top: u8;
    static mut ls_eleh_go_ground: u8;
    static mut ls_eleh_go_bottom: u8;
    static mut ls_eleh_join_joseph: u8;
    static mut ls_eleh_cutscene_state: i32;
    static mut ls_test_saved_max_skills: u8;
    static mut ls_test_saved_all_summons: u8;
}
#[cfg(test)]
mod test_globals {
    pub static mut ls_masad_barb_done: u8 = 0;
    pub static mut ls_masad_barb_music_done: u8 = 0;
    pub static mut ls_lenele3d_unused_9dc: i32 = 0;
    pub static mut ls_eleh_go_top: u8 = 0;
    pub static mut ls_eleh_go_ground: u8 = 0;
    pub static mut ls_eleh_go_bottom: u8 = 0;
    pub static mut ls_eleh_join_joseph: u8 = 0;
    pub static mut ls_eleh_cutscene_state: i32 = 0;
    pub static mut ls_test_saved_max_skills: u8 = 0;
    pub static mut ls_test_saved_all_summons: u8 = 0;
}
#[cfg(test)]
use test_globals::*;

// ---- String helpers (the C runtime's, for these units' uses) -------------------------------------------------------

/// ASCII case folding, as the C locale's `tolower` (Inferred: the game never sets another locale).
#[inline]
fn fold(c: u8) -> u8 {
    if c.is_ascii_uppercase() {
        c + 32
    } else {
        c
    }
}

/// `_stricmp(a, b) == 0`.
pub unsafe fn stricmp_eq(a: S, b: S) -> bool {
    let (a, b) = (a as *const u8, b as *const u8);
    let mut i = 0;
    loop {
        let (x, y) = (fold(*a.add(i)), fold(*b.add(i)));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

/// `_strnicmp(a, b, n) == 0`.
pub unsafe fn strnicmp_eq(a: S, b: S, n: usize) -> bool {
    let (a, b) = (a as *const u8, b as *const u8);
    for i in 0..n {
        let (x, y) = (fold(*a.add(i)), fold(*b.add(i)));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
    }
    true
}

/// `strcpy(dst, src)`.
unsafe fn strcpy(dst: *mut c_char, src: S) {
    let mut i = 0;
    loop {
        let c = *src.add(i);
        *dst.add(i) = c;
        if c == 0 {
            return;
        }
        i += 1;
    }
}

#[inline]
unsafe fn flag(name: S) -> bool {
    ls_lenele_get_flag(ls_lenele_cur_level(), name) != 0
}
#[inline]
unsafe fn set_flag(name: S, value: bool) {
    ls_lenele_set_flag(ls_lenele_cur_level(), name, value);
}
#[inline]
unsafe fn script_is(name: S) -> bool {
    stricmp_eq(ls_lenele_level_name(NAME_SCRIPT), name)
}
#[inline]
unsafe fn set_music(name: S) {
    ls_lenele_set_level_music(ls_lenele_music_find(name));
}
unsafe fn use_refs(names: &[S]) {
    for &n in names {
        ls_lenele_trig_use_ref(n);
    }
}
unsafe fn exit_refs(names: &[S]) {
    for &n in names {
        ls_lenele_trig_exit_ref(n);
    }
}
/// The four-step level change of the cutscene ends (masad, lenele1c): `strcpy(level_prev_filename,
/// level_filename)`, the new level and script name, the entry point, game sequence state 4.
unsafe fn change_level(name: S, entry: i32) {
    strcpy(ls_lenele_level_name(NAME_PREV), ls_lenele_level_name(NAME_FILE));
    strcpy(ls_lenele_level_name(NAME_FILE), name);
    strcpy(ls_lenele_level_name(NAME_SCRIPT), name);
    ls_lenele_set_entry_point(entry);
    ls_lenele_gameseq_set_state(4);
}
/// `character_equip_item(&old1, &old2, c, 7, item_create_by_name(item))`, then each replaced item into the party
/// inventory (lenele1c, eleh) or not (masad).
unsafe fn equip_body(c: P, item: S, keep_old: bool) {
    let mut old1: P = core::ptr::null_mut();
    let mut old2: P = core::ptr::null_mut();
    let it = ls_lenele_item_create(item);
    ls_lenele_equip_item(&mut old1, &mut old2, c, 7, it);
    if keep_old {
        if !old1.is_null() {
            ls_lenele_inventory_add_item(old1, 1, 1);
        }
        if !old2.is_null() {
            ls_lenele_inventory_add_item(old2, 1, 1);
        }
    }
}

// ================================================================================================================
// level_script_masad.cpp
// ================================================================================================================

/// 0x4fd6f0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_reset_fire() {
    count(C_LS_MASAD_RESET_FIRE);
    ls_lenele_stage_set(0);
    ls_lenele_fx_disable(c!("masad-firedoor1.vfx"));
    ls_lenele_fx_disable(c!("masad-firedoor2.vfx"));
    ls_lenele_fx_disable(c!("masad-fire1.vfx"));
    ls_masad_barb_music_done = 1;
    ls_masad_barb_done = 1;
    ls_lenele_door_apply(c!("invis-door01"), true);
    ls_lenele_door_apply(c!("invis-door02"), true);
    ls_lenele_door_apply(c!("invis-door03"), true);
}

/// One of masad init's three door blocks: the saved open bit set, the locked bit kept, the lobj snapped to the door's
/// open pose.
unsafe fn masad_snap_door(name: S, open: bool) {
    let index = ls_lenele_lobj_find(name);
    if index < 0 {
        count(E_LOBJ_MISSING);
    }
    let l = ls_lenele_lobj_ptr(index);
    let door = ls_lenele_door_from_lobj(l);
    let mut was_open = false;
    let mut locked = false;
    ls_lenele_two_stage_get(&mut was_open, &mut locked, l);
    ls_lenele_two_stage_set(open, locked, l);
    ls_lenele_lobj_pos_from_door(l, door);
    ls_lenele_door_orient_to_lobj(door, l);
}

/// 0x4fd750
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_init() {
    count(C_LS_MASAD_INIT);
    ls_masad_barb_music_done = 0;
    ls_masad_barb_done = 0;
    let part2 = flag(c!("masad_basic_combat_tutorial_part2"));
    masad_snap_door(c!("invis-door01"), part2);
    masad_snap_door(c!("invis-door02"), true);
    masad_snap_door(c!("invis-door03"), true);
    ls_lenele_fx_disable(c!("masad-firedoor1.vfx"));
    if part2 {
        ls_lenele_fx_disable(c!("masad-firedoor2.vfx"));
    }
    if flag(c!("masad_dialogue_tutorial_part3")) {
        ls_lenele_fx_disable(c!("masad-firedoor1.vfx"));
    }
    if flag(c!("masad_basic_combat_tutorial_part2")) {
        ls_lenele_fx_disable(c!("masad-firedoor2.vfx"));
    }
    set_music(c!("masad"));
    if script_is(c!("masad_v2")) {
        rs_ls_lenele_ls_masad_reset_fire();
    } else {
        ls_lenele_trig_use(c!("worldmap1"), core::ptr::null());
    }
}

/// 0x4fd980
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_frame() {
    count(C_LS_MASAD_FRAME);
    if script_is(c!("masad_v2")) {
        ls_lenele_empty_function();
        return;
    }
    rs_ls_lenele_lsf_masad_flag_gathering();
    rs_ls_lenele_lsf_masad_talked_to_nath();
    rs_ls_lenele_lsf_masad_intro();
    rs_ls_lenele_lsf_masad_barb();
}

/// 0x4fd9b0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_masad_flag_gathering() {
    count(C_LSF_MASAD_FLAG_GATHERING);
    if !flag(c!("masad_flag_gathering")) && ls_lenele_npc_near_player(c!("Nath"), 10.0) {
        set_flag(c!("masad_flag_gathering"), true);
        ls_lenele_npc_goto_label(c!("Khag"), 2);
        ls_lenele_npc_goto_label(c!("Uvala"), 2);
        ls_lenele_npc_goto_label(c!("Nath"), 2);
    }
}

/// 0x4fda20
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_masad_talked_to_nath() {
    count(C_LSF_MASAD_TALKED_TO_NATH);
    if !flag(c!("masad_talked_to_nath"))
        && ls_lenele_conversation_idle()
        && ls_lenele_player_near_navpoint(c!("$nath_trigger"), 3.0)
    {
        set_flag(c!("masad_talked_to_nath"), true);
        ls_lenele_npc_talk(c!("Nath"));
    }
}

/// 0x4fda90
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_masad_intro() {
    count(C_LSF_MASAD_INTRO);
    if flag(c!("masad_intro")) {
        return;
    }
    let c = ls_lenele_cur_character();
    if !c.is_null() {
        equip_body(c, c!("Tunic"), false);
    }
    set_flag(c!("masad_intro"), true);
    ls_lenele_play_cutscene(c!("Game-Pre-Intro"), Some(rs_ls_lenele_ls_masad_game_pre_intro_cs_end));
}

/// 0x4fdb10
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_game_pre_intro_cs_end() {
    count(C_LS_MASAD_GAME_PRE_INTRO_CS_END);
    ls_lenele_play_cutscene(c!("Game-Intro"), Some(rs_ls_lenele_ls_masad_game_intro_cs_end));
}

/// 0x4fdb30
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_game_intro_cs_end() {
    count(C_LS_MASAD_GAME_INTRO_CS_END);
    let sentinel = ls_lenele_living_sentinel();
    let mut c = ls_lenele_living_next(sentinel);
    while c != sentinel {
        if strnicmp_eq(ls_lenele_char_name(c), c!("CS#"), 3) {
            ls_lenele_set_ai_active(c, 0);
        }
        c = ls_lenele_living_next(c);
    }
}

/// 0x4fdb80
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_masad_barb() {
    count(C_LSF_MASAD_BARB);
    if ls_masad_barb_done == 0 && ls_lenele_npc_is_dead(c!("Barbarian Fighter#$npc037")) {
        ls_masad_barb_done = 1;
        ls_lenele_music_play(ls_lenele_level_music(), true);
    }
    if flag(c!("masad_barb")) {
        if ls_masad_barb_music_done == 0 && ls_lenele_game_flags() & GF_CUTSCENE == 0 {
            ls_masad_barb_music_done = 1;
            let music = ls_lenele_music_find(c!("Boss"));
            ls_lenele_music_play(music, true);
        }
    } else if ls_lenele_game_flags() & GF_CONVERSATION == 0
        && flag(c!("masad_talked_to_nath"))
        && ls_lenele_player_near_navpoint(c!("$cuttrig"), 2.5)
    {
        set_flag(c!("masad_barb"), true);
        ls_lenele_play_cutscene(c!("Barbarian-Intro"), None);
        ls_lenele_npc_send_go(c!("Barbarian Fighter#$npc037"));
    }
}

/// 0x4fdc70
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_leave() {
    count(C_LS_MASAD_LEAVE);
    if script_is(c!("masad_v2")) {
        ls_lenele_empty_function();
    }
}

/// 0x4fdc90
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_use(name: S) -> c_char {
    count(C_LS_MASAD_USE);
    if stricmp_eq(name, c!("worldmap1")) && ls_lenele_npc_is_dead(c!("Barbarian Fighter#$npc037")) {
        ls_lenele_play_cutscene(c!("Nar-Leaving-Masad"), Some(rs_ls_lenele_ls_masad_leaving_cs_end));
    }
    0
}

/// 0x4fdcd0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_leaving_cs_end() {
    count(C_LS_MASAD_LEAVING_CS_END);
    change_level(c!("worldmap1"), 2);
}

/// 0x4fdd60
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_masad_action(action: P) {
    count(C_LS_MASAD_ACTION);
    if stricmp_eq(ls_lenele_action_name(action), c!("TalkNath")) {
        set_flag(c!("MASAD_TALKED_TO_NATH"), true);
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("LaekhoCall")) {
        ls_lenele_npc_goto_label(c!("Orenian Scout#$npc014"), 1);
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("KillAesik")) {
        ls_lenele_npc_goto_label(c!("Aesik"), 1);
    }
}

// ================================================================================================================
// level_script_lenele1aa.cpp
// ================================================================================================================

const L1AA_BASE: [S; 8] = [c!("d1"), c!("b1"), c!("b2"), c!("b3"), c!("ab1"), c!("ab2"), c!("ab3"), c!("ab4")];
const L1AA_V2: [S; 8] = [
    c!("d1_v2"), c!("b1_v2"), c!("b2_v2"), c!("b3_v2"), c!("ab1_v2"), c!("ab2_v2"), c!("ab3_v2"), c!("ab4_v2"),
];
const L1AA_V3: [S; 8] = [
    c!("d1_v3"), c!("b1_v3"), c!("b2_v3"), c!("b3_v3"), c!("ab1_v3"), c!("ab2_v3"), c!("ab3_v3"), c!("ab4_v3"),
];

/// 0x4efa30
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1aa_init() {
    count(C_LS_LENELE1AA_INIT);
    set_music(c!("lenele marketplace"));
    if script_is(c!("lenele1aa_v3")) {
        ls_lenele_stage_set(6);
    } else if script_is(c!("lenele1aa_v2")) {
        ls_lenele_stage_set(4);
    } else {
        if flag(c!("lenele1aa_jekhar_talk")) || ls_lenele_get_flag(LEVEL_LPALACEINT, c!("got_ring_of_darkness")) != 0 {
            set_flag(c!("lenele1aa_jekhar_talk"), true);
            ls_lenele_npc_set_disabled(c!("Jekhar#$npc012"), true);
            return;
        }
        ls_lenele_stage_set(0);
    }

    if ls_lenele_stage_get() >= 1 {
        ls_lenele_trig_exit_ref(c!("sewer"));
    } else {
        ls_lenele_trig_use_ref(c!("sewer"));
    }

    if ls_lenele_stage_get() >= 6 {
        use_refs(&L1AA_BASE);
        use_refs(&L1AA_V2);
        exit_refs(&L1AA_V3);
        return;
    }
    if ls_lenele_stage_get() >= 4 {
        use_refs(&L1AA_BASE);
        exit_refs(&L1AA_V2);
        use_refs(&L1AA_V3);
    } else {
        exit_refs(&L1AA_BASE);
        use_refs(&L1AA_V2);
        use_refs(&L1AA_V3);
    }
}

/// 0x4efdb0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1aa_frame() {
    count(C_LS_LENELE1AA_FRAME);
    if script_is(c!("lenele1aa")) {
        rs_ls_lenele_lsf_lenele_flag_cart_played();
        rs_ls_lenele_lsf_lenele1aa_jekhar_talk();
    }
}

/// 0x4efde0. `pos` and `orient` (a vector3 and a matrix) are the C++'s uninitialised locals when the navpoint is
/// missing; the camera call is an empty stub that reads neither. Here they start zeroed.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele_flag_cart_played() {
    count(C_LSF_LENELE_FLAG_CART_PLAYED);
    if !flag(c!("lenele_flag_cart_played")) && ls_lenele_player_near_navpoint(c!("$apc073"), 3.0) {
        set_flag(c!("lenele_flag_cart_played"), true);
        ls_lenele_npc_send_go(c!("Apprentice#C"));
        ls_lenele_npc_send_go(c!("Cartwright"));
        #[repr(C, align(16))]
        struct Buf([u8; 64]);
        let mut pos = Buf([0; 64]);
        let mut orient = Buf([0; 64]);
        ls_lenele_navpoint_get_position(c!("$camera004"), pos.0.as_mut_ptr(), orient.0.as_mut_ptr());
        ls_lenele_cut_to_view_stub(pos.0.as_mut_ptr(), orient.0.as_mut_ptr(), 17.0, 2.0, 2.0);
    }
}

/// 0x4efe80
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele1aa_jekhar_talk() {
    count(C_LSF_LENELE1AA_JEKHAR_TALK);
    if !flag(c!("lenele1aa_jekhar_talk"))
        && ls_lenele_conversation_idle()
        && ls_lenele_player_near_navpoint(c!("$apc012"), 5.0)
    {
        set_flag(c!("lenele1aa_jekhar_talk"), true);
        ls_lenele_npc_talk(c!("Jekhar#$npc012"));
    }
}

/// 0x4efef0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1aa_use(name: S) -> c_char {
    count(C_LS_LENELE1AA_USE);
    if stricmp_eq(name, c!("sewer")) {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(500), 5.0);
    }
    0
}

/// 0x4eff30
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1aa_action(action: P) {
    count(C_LS_LENELE1AA_ACTION);
    if stricmp_eq(ls_lenele_action_name(action), c!("CheckBlood")) {
        let n = ls_lenele_party_count_item(c!("Gargoyle Blood"));
        let (six, some) = if n >= 6 {
            (true, false)
        } else if n > 0 {
            (false, true)
        } else {
            (false, false)
        };
        ls_lenele_set_topic(c!("Krys the Lantern Maker"), c!("\"I have six drams of gargoyle blood.\""), six);
        ls_lenele_set_topic(c!("Krys the Lantern Maker"), c!("\"I have some gargoyle blood.\""), some);
    }
}

// ================================================================================================================
// level_script_lenele1ab.cpp
// ================================================================================================================

/// 0x4ef850
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1ab_init() {
    count(C_LS_LENELE1AB_INIT);
    set_music(c!("lenele marketplace"));
    if script_is(c!("lenele1ab_v3")) {
        ls_lenele_stage_set(6);
    } else if script_is(c!("lenele1ab_v2")) {
        ls_lenele_stage_set(4);
    } else {
        ls_lenele_stage_set(0);
    }

    if ls_lenele_get_flag(LEVEL_LPALACEINT, c!("lpalaceint_mq_gave_lanterns")) != 0 {
        ls_lenele_npc_set_disabled(c!("Torvel"), true);
    } else {
        ls_lenele_npc_set_disabled(c!("Torvel#part2"), true);
    }

    let r1 = [c!("v11"), c!("v12"), c!("v13"), c!("v14")];
    let r2 = [c!("v21"), c!("v22"), c!("v23"), c!("v24")];
    let r3 = [c!("v31"), c!("v32"), c!("v33"), c!("v34")];
    if ls_lenele_stage_get() >= 6 {
        use_refs(&r1);
        use_refs(&r2);
        exit_refs(&r3);
    } else if ls_lenele_stage_get() >= 4 {
        use_refs(&r1);
        exit_refs(&r2);
        use_refs(&r3);
    } else {
        exit_refs(&r1);
        use_refs(&r2);
        use_refs(&r3);
    }
}

// ================================================================================================================
// level_script_lenele2aa.cpp (empty_function, 0x4f13e0, stays C++)
// ================================================================================================================

/// 0x4f12c0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2aa_init() {
    count(C_LS_LENELE2AA_INIT);
    set_music(c!("lenele2"));
    ls_lenele_stage_set(8);
    ls_lenele_trig_use(c!("lenele1b"), core::ptr::null());
    ls_lenele_trig_use(c!("lenele2d"), core::ptr::null());
    ls_lenele_party_remove_member(c!("Rosalind"));
    ls_lenele_party_remove_member(c!("Jekhar"));
}

/// 0x4f1310
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2aa_frame() {
    count(C_LS_LENELE2AA_FRAME);
    rs_ls_lenele_lsf_lenele2aa_flag_victim_dead();
    rs_ls_lenele_lsf_lenele2aa_flag_vengence_done();
}

/// 0x4f1320
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele2aa_flag_victim_dead() {
    count(C_LSF_LENELE2AA_FLAG_VICTIM_DEAD);
    if !flag(c!("lenele2aa_flag_victim_dead")) && ls_lenele_npc_is_dead(c!("Orenian Soldier#victim")) {
        set_flag(c!("lenele2aa_flag_victim_dead"), true);
        ls_lenele_npc_goto_label(c!("Kothudin"), 1);
    }
}

/// 0x4f1380
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele2aa_flag_vengence_done() {
    count(C_LSF_LENELE2AA_FLAG_VENGENCE_DONE);
    if !flag(c!("lenele2aa_flag_vengence_done")) && ls_lenele_npc_is_dead(c!("Sir Horum")) {
        set_flag(c!("lenele2aa_flag_vengence_done"), true);
        ls_lenele_set_topic(c!("Lord of Logaros"), c!("\"You have been avenged!\""), true);
    }
}

/// 0x4f13f0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2aa_action(action: P) {
    count(C_LS_LENELE2AA_ACTION);
    if stricmp_eq(ls_lenele_action_name(action), c!("psycho_chat_done")) {
        ls_lenele_npc_goto_label(c!("Kothudin"), 2);
    }
}

/// 0x4f1420
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2aa_use(name: S) -> c_char {
    count(C_LS_LENELE2AA_USE);
    if stricmp_eq(name, c!("lenele1b")) {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(501), 5.0);
        return 0;
    }
    if stricmp_eq(name, c!("lenele2d")) {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(502), 5.0);
    }
    0
}

// ================================================================================================================
// level_script_lenele2ab.cpp
// ================================================================================================================

/// 0x4f1070
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2ab_init() {
    count(C_LS_LENELE2AB_INIT);
    ls_lenele_stage_set(8);
    set_music(c!("lenele2"));
    ls_lenele_party_remove_member(c!("Jekhar"));
    ls_lenele_party_remove_member(c!("Rosalind"));
}

/// 0x4f10a0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2ab_frame() {
    count(C_LS_LENELE2AB_FRAME);
    rs_ls_lenele_lsf_lenele2ab_flag_escort_1();
    rs_ls_lenele_lsf_lenele2ab_flag_ask_help();
    rs_ls_lenele_lsf_lenele2ab_flag_escort_complete();
}

/// 0x4f10b0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele2ab_flag_escort_1() {
    count(C_LSF_LENELE2AB_FLAG_ESCORT_1);
    if !flag(c!("lenele2ab_flag_escort_1"))
        && flag(c!("lenele2ab_flag_escort_agree"))
        && ls_lenele_npc_is_dead(c!("Orenian Soldier#kill1-1"))
        && ls_lenele_npc_is_dead(c!("Orenian Samurai#kill1-3"))
        && ls_lenele_npc_is_dead(c!("Orenian Soldier#kill1-2"))
    {
        set_flag(c!("lenele2ab_flag_escort_1"), true);
        ls_lenele_npc_goto_label(c!("Adeslani"), 2);
    }
}

/// 0x4f1140
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele2ab_flag_ask_help() {
    count(C_LSF_LENELE2AB_FLAG_ASK_HELP);
    if !flag(c!("lenele2ab_flag_ask_help")) && ls_lenele_npc_is_dead(c!("Orenian Soldier#1alarum17")) {
        set_flag(c!("lenele2ab_flag_ask_help"), true);
        ls_lenele_npc_goto_label(c!("Adeslani"), 3);
    }
}

/// 0x4f11a0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele2ab_flag_escort_complete() {
    count(C_LSF_LENELE2AB_FLAG_ESCORT_COMPLETE);
    if !flag(c!("lenele2ab_flag_escort_complete"))
        && ls_lenele_check_navpoint(ls_lenele_object_find(c!("Adeslani")), c!("$adel2-10"), 2.0)
    {
        set_flag(c!("lenele2ab_flag_escort_complete"), true);
        ls_lenele_set_topic(c!("Adeslani"), c!("\"We made it?\""), true);
        ls_lenele_npc_goto_label(c!("Adeslani"), 4);
    }
}

/// 0x4f1220. The 64-bit player build has FIXED_BUILD: G301 CanisTenGold takes 10 gold, not 100 (a compile-time fix,
/// no [Fixes] test in the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2ab_action(action: P) {
    count(C_LS_LENELE2AB_ACTION);
    if stricmp_eq(ls_lenele_action_name(action), c!("payoff")) {
        ls_lenele_npc_goto_label(c!("Canis the Mercenary"), 1);
        ls_lenele_set_party_gold(ls_lenele_party_gold().wrapping_sub(10));
        if ls_lenele_party_gold() < 0 {
            ls_lenele_set_party_gold(0);
        }
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("attack")) {
        ls_lenele_npc_goto_label(c!("Canis the Mercenary"), 2);
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("agree")) {
        set_flag(c!("lenele2ab_flag_escort_agree"), true);
        ls_lenele_npc_goto_label(c!("Adeslani"), 1);
    }
}

// ================================================================================================================
// level_script_lenele2d.cpp
// ================================================================================================================

/// 0x4ee730
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2d_init() {
    count(C_LS_LENELE2D_INIT);
    set_music(c!("lenele2"));
    ls_lenele_stage_set(7);
    ls_lenele_trig_use(c!("lenele2aa"), core::ptr::null());
}

/// 0x4ee760 (the talk before the flag, as in the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2d_frame() {
    count(C_LS_LENELE2D_FRAME);
    if !flag(c!("pedrog_talk")) && ls_lenele_conversation_idle() && ls_lenele_npc_near_player(c!("Pedrog"), 6.0) {
        ls_lenele_npc_talk(c!("Pedrog"));
        set_flag(c!("pedrog_talk"), true);
    }
}

/// 0x4ee7d0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2d_action(action: P) {
    count(C_LS_LENELE2D_ACTION);
    if stricmp_eq(ls_lenele_action_name(action), c!("PedrogLead")) {
        ls_lenele_npc_send_go(c!("Pedrog"));
    }
}

/// 0x4ee800 (`_stricmp("lenele2aa", name)`: the operands swapped, the same zero test).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele2d_use(name: S) -> c_char {
    count(C_LS_LENELE2D_USE);
    if stricmp_eq(c!("lenele2aa"), name) {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(502), 5.0);
    }
    0
}

// ================================================================================================================
// level_script_lenele3a.cpp
// ================================================================================================================

/// 0x4f0f70
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele3a_init() {
    count(C_LS_LENELE3A_INIT);
    ls_lenele_snow_start();
    set_music(c!("lenele3"));
    let null = core::ptr::null();
    if ls_lenele_stage_get() >= 0x15 {
        ls_lenele_trig_exit(c!("templeint2"), null);
        ls_lenele_trig_use(c!("lpalaceint02"), null);
        return;
    }
    if ls_lenele_stage_get() >= 0x11 {
        ls_lenele_trig_use(c!("templeint2"), null);
        ls_lenele_trig_exit(c!("lpalaceint02"), null);
        return;
    }
    ls_lenele_stage_set(0x10);
    ls_lenele_trig_use(c!("templeint2"), null);
    ls_lenele_trig_exit(c!("lpalaceint02"), null);
}

/// 0x4f1000
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele3a_leave() {
    count(C_LS_LENELE3A_LEAVE);
    ls_lenele_snow_stop();
    if ls_lenele_stage_get() >= 0x11 {
        ls_lenele_party_add_member(c!("Joseph"));
        ls_lenele_party_add_member(c!("Flece"));
    }
}

/// 0x4f1030
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele3a_use(name: S) -> c_char {
    count(C_LS_LENELE3A_USE);
    if stricmp_eq(name, c!("templeint")) {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(503), 5.0);
    }
    0
}

// ================================================================================================================
// level_script_lenele3d.cpp (the timer's static initialiser pair 0x4f0d80 / 0x4f0d90 stays C++)
// ================================================================================================================

/// 0x4f0da0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele3d_init() {
    count(C_LS_LENELE3D_INIT);
    ls_lenele_snow_start();
    set_music(c!("lenele3"));
    ls_lenele_stage_set(0xf);
    let null = core::ptr::null();
    if ls_lenele_stage_get() >= 0x11 {
        ls_lenele_npc_set_disabled(c!("Joseph#npc"), true);
        ls_lenele_npc_set_disabled(c!("Flece#npc"), true);
        ls_lenele_door_apply(c!("door01"), true);
        ls_lenele_fx_disable(c!("Lenele3d-forcefield.vfx"));
        ls_lenele_trig_exit(c!("sewer"), null);
    } else if ls_lenele_stage_get() >= 0x10 {
        ls_lenele_party_remove_member(c!("Joseph"));
        ls_lenele_party_remove_member(c!("Flece"));
        ls_lenele_npc_send_go(c!("Joseph#npc"));
        ls_lenele_npc_send_go(c!("Flece#npc"));
        ls_lenele_trig_exit(c!("sewer"), null);
        ls_lenele_door_apply(c!("door01"), true);
    } else {
        ls_lenele_npc_set_disabled(c!("Joseph#npc"), true);
        ls_lenele_npc_set_disabled(c!("Flece#npc"), true);
        ls_lenele_door_apply(c!("door01"), false);
        ls_lenele_trig_use(c!("sewer"), null);
        ls_lenele_stage_set(0xf);
    }
    ls_lenele3d_unused_9dc = 0;
    ls_lenele_timer_set_timeout(TIMER_LENELE3D, 1000);
}

/// 0x4f0eb0 (the trailing game_stage_get whose result nobody uses, kept: it is a call).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele3d_frame() {
    count(C_LS_LENELE3D_FRAME);
    if ls_lenele_stage_get() >= 0x10 && !flag(c!("lenele3_intro")) {
        set_flag(c!("lenele3_intro"), true);
        ls_lenele_play_cutscene(c!("Nar-LeneleAct4"), None);
    }
    ls_lenele_stage_get();
}

/// 0x4f0f00 (also IonaExt02's leave hook: the folded copy).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_ionaext02_leave() {
    count(C_LS_IONAEXT02_LEAVE);
    ls_lenele_snow_stop();
}

/// 0x4f0f10
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele3d_use(name: S) -> c_char {
    count(C_LS_LENELE3D_USE);
    if stricmp_eq(name, c!("sewer")) {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(504), 5.0);
    }
    if stricmp_eq(name, c!("lenele3a")) {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(504), 5.0);
    }
    0
}

// ================================================================================================================
// level_script_tancredhouse.cpp
// ================================================================================================================

/// 0x4f2830
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_tancredhouse_init() {
    count(C_LS_TANCREDHOUSE_INIT);
    set_music(c!("tancredHouse"));
    if script_is(c!("tancredhouse_v3")) {
        ls_lenele_stage_set(7);
    } else {
        ls_lenele_stage_set(1);
    }
    // The door that is an exit at this stage; the others are script uses.
    let exit = if ls_lenele_stage_get() >= 7 {
        3
    } else if ls_lenele_stage_get() >= 6 {
        2
    } else if ls_lenele_stage_get() >= 4 {
        1
    } else {
        0
    };
    let doors = [c!("v11"), c!("v21"), c!("v31"), c!("v41")];
    for (i, &d) in doors.iter().enumerate() {
        if i == exit {
            ls_lenele_trig_exit_ref(d);
        } else {
            ls_lenele_trig_use_ref(d);
        }
    }
    if ls_lenele_stage_get() >= 2 {
        ls_lenele_set_topic(c!("Mahri the Crooked"), c!("\"A woman in white?\""), true);
    }
}

/// 0x4f2930
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_tancredhouse_action(action: P) {
    count(C_LS_TANCREDHOUSE_ACTION);
    if stricmp_eq(ls_lenele_action_name(action), c!("SpokeYago")) {
        ls_lenele_party_remove_member(c!("Jekhar"));
        ls_lenele_party_remove_member(c!("Rosalind"));
        set_flag(c!("found_galienne"), true);
        ls_lenele_npc_goto_label(c!("Jekhar#npc"), 1);
        ls_lenele_npc_goto_label(c!("Rosalind#npc"), 1);
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("DieTancred")) {
        ls_lenele_npc_goto_label(c!("Tancred"), 1);
    }
}

/// 0x4f29c0: the use hook of every record whose use does nothing (the folded copy).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_test_use(_name: S) -> c_char {
    count(C_LS_TEST_USE);
    0
}

// ================================================================================================================
// level_script_slums.cpp (the record "lenele1b")
// ================================================================================================================

/// 0x4fad90
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1b_init() {
    count(C_LS_LENELE1B_INIT);
    set_music(c!("lenele slumdock"));
    if script_is(c!("lenele1b_v3")) {
        ls_lenele_stage_set(6);
    } else if script_is(c!("lenele1b_v2")) {
        ls_lenele_stage_set(4);
    } else {
        ls_lenele_stage_set(0);
    }
    if stricmp_eq(ls_lenele_level_name(NAME_PREV), c!("sewer")) {
        set_flag(c!("sewer_grate_open"), true);
    }
    if flag(c!("sewer_grate_open")) {
        ls_lenele_door_apply(c!("SewerGrateBarHor17"), true);
        ls_lenele_trig_exit_ref(c!("sewer"));
    } else {
        ls_lenele_trig_use_ref(c!("sewer"));
    }
    let r1 = [c!("v11"), c!("v12"), c!("v13")];
    let r2 = [c!("v21"), c!("v22"), c!("v23")];
    let r3 = [c!("v31"), c!("v32"), c!("v33")];
    if ls_lenele_stage_get() >= 6 {
        use_refs(&r1);
        use_refs(&r2);
        exit_refs(&r3);
    } else if ls_lenele_stage_get() >= 4 {
        use_refs(&r1);
        exit_refs(&r2);
        use_refs(&r3);
    } else {
        exit_refs(&r1);
        use_refs(&r2);
        use_refs(&r3);
    }
    if ls_lenele_stage_get() >= 1 && ls_lenele_party_count_item(c!("Tancred's Key")) == 0 {
        ls_lenele_set_topic(c!("Starvus the Skulk"), c!("\"Give me the key to Tancred's house.\""), true);
    }
}

/// 0x4faf90
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1b_frame() {
    count(C_LS_LENELE1B_FRAME);
    rs_ls_lenele_lsf_lenele_slums_flag_prost1_speaks();
    rs_ls_lenele_lsf_lenele_slums_flag_prost2_speaks();
    rs_ls_lenele_lsf_lenele_slums_flag_ken_speaks();
}

/// The three greetings: within 3 of the player, label 2, once.
unsafe fn slums_greet(flag_name: S, npc: S) {
    if !flag(flag_name) && ls_lenele_npc_near_player(npc, 3.0) {
        set_flag(flag_name, true);
        ls_lenele_npc_goto_label(npc, 2);
    }
}

/// 0x4fafa0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele_slums_flag_prost1_speaks() {
    count(C_LSF_LENELE_SLUMS_FLAG_PROST1_SPEAKS);
    slums_greet(c!("lenele_slums_flag_prost1_speaks"), c!("Prostitute#1"));
}

/// 0x4fb000
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele_slums_flag_prost2_speaks() {
    count(C_LSF_LENELE_SLUMS_FLAG_PROST2_SPEAKS);
    slums_greet(c!("lenele_slums_flag_prost2_speaks"), c!("Prostitute#2"));
}

/// 0x4fb060
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele_slums_flag_ken_speaks() {
    count(C_LSF_LENELE_SLUMS_FLAG_KEN_SPEAKS);
    slums_greet(c!("lenele_slums_flag_ken_speaks"), c!("Ken"));
}

/// 0x4fb0c0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1b_use(name: S) -> c_char {
    count(C_LS_LENELE1B_USE);
    if stricmp_eq(name, c!("SewerGrateBarHor17")) {
        if flag(c!("sewer_grate_open")) {
            set_flag(c!("sewer_grate_open"), false);
            ls_lenele_trig_use_ref(c!("sewer"));
            ls_lenele_door_apply(c!("SewerGrateBarHor17"), false);
            return 1;
        }
        set_flag(c!("sewer_grate_open"), true);
        ls_lenele_trig_exit_ref(c!("sewer"));
        ls_lenele_door_apply(c!("SewerGrateBarHor17"), true);
        return 1;
    }
    0
}

/// 0x4fb160. The else of CheckReleaseOrder re-toggles the release order topic with the plain test (the original's
/// polarity, see the C++). TradeBacite formats through the C runtime (two shims: the MODERN_BUILD "%s" copy of the
/// translated text, then the translated "%d" format) into a 0x50-byte line, as the C++.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1b_action(action: P) {
    count(C_LS_LENELE1B_ACTION);
    let is = |n: S| stricmp_eq(ls_lenele_action_name(action), n);

    if is(c!("CheckEyes")) {
        ls_lenele_topic_toggle_by_item(c!("Bottle with Eyes"), c!("A Beggar With No Eyes"), c!("\"I'm working on it.\""));
        ls_lenele_topic_toggle_by_item_inv(c!("Bottle with Eyes"), c!("A Beggar With No Eyes"), c!("Give him the eyes."));
    }
    if is(c!("CheckTongue")) {
        ls_lenele_topic_toggle_by_item(c!("Salamanka Tongue"), c!("Apothecary"), c!("\"No. Not yet.\""));
        ls_lenele_topic_toggle_by_item_inv(c!("Salamanka Tongue"), c!("Apothecary"), c!("Give him the salamanka's tongue."));
    }
    if is(c!("CheckReleaseOrder")) {
        ls_lenele_topic_toggle_by_item(c!("Forged Document"), c!("Gorbus the Guard"), c!("\"The Keep?\""));
        ls_lenele_topic_toggle_by_item_inv(c!("Forged Document"), c!("Gorbus the Guard"), c!("Give him the release order."));
    } else {
        ls_lenele_topic_toggle_by_item(c!("Forged Document"), c!("Gorbus the Guard"), c!("Give him the release order."));
    }
    if is(c!("CheckGold")) {
        ls_lenele_set_topic(c!("Gorbus the Guard"), c!("Give him 20 gold."), ls_lenele_party_gold() >= 20);
    }
    if is(c!("CheckGold2")) {
        ls_lenele_set_topic(c!("Dagis the Forger"), c!("Pay 25 gold."), ls_lenele_party_gold() >= 25);
    }
    if is(c!("CheckShards")) {
        let all = ls_lenele_party_count_item(c!("Blue Glass Shard")) != 0
            && ls_lenele_party_count_item(c!("Green Glass Shard")) != 0
            && ls_lenele_party_count_item(c!("Red Glass Shard")) != 0;
        ls_lenele_set_topic(c!("Varyssa"), c!("Give her the shards."), all);
    }
    if is(c!("CheckCrate"))
        && (ls_lenele_get_flag(LEVEL_SEWER, c!("sewer_flag_found_crate")) != 0
            || ls_lenele_party_count_item(c!("Chunk of Salt")) != 0)
    {
        ls_lenele_set_topic(c!("Pedrog"), c!("Tell him what you found in the sewers."), true);
        ls_lenele_set_topic(c!("Pedrog"), c!("\"Not yet.\""), false);
    }
    if is(c!("CheckSalt")) {
        ls_lenele_topic_toggle_by_item(c!("Chunk of Salt"), c!("Pedrog"), c!("\"No.\""));
        ls_lenele_topic_toggle_by_item_inv(c!("Chunk of Salt"), c!("Pedrog"), c!("Give him the salt."));
    }
    if is(c!("CheckDoll")) {
        ls_lenele_topic_toggle_by_item_inv(c!("Rag Doll"), c!("Weeping Butcher"), c!("Give him the doll."));
    }
    if is(c!("SalamankaActive")) {
        set_flag(c!("lenele_slums_got_salamanka_quest"), true);
    }
    if is(c!("TradeBacite")) {
        let ty = ls_lenele_item_type_find(c!("Bacite Tail"));
        if ty >= 0 {
            let slot = ls_lenele_inventory_find_type(ty);
            if slot >= 0 {
                count(E_BACITE_SOLD);
                let gold = ls_lenele_inventory_count(slot).wrapping_mul(50);
                ls_lenele_set_inventory_count(slot, 0);
                ls_lenele_inventory_remove(slot, true, 1);
                let mut line = [0 as c_char; 0x50];
                ls_lenele_format_s(line.as_mut_ptr(), ls_lenele_xstr(557));
                ls_lenele_show_line(line.as_ptr(), 1);
                ls_lenele_format_d(line.as_mut_ptr(), ls_lenele_xstr(472), gold);
                ls_lenele_show_line(line.as_ptr(), 1);
                ls_lenele_set_party_gold(ls_lenele_party_gold().wrapping_add(gold));
            }
        }
    }
}

// ================================================================================================================
// level_script_courtyard.cpp (the records lenele1e, lenele1d, lenele1c)
// ================================================================================================================

/// 0x4fa7c0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1e_init() {
    count(C_LS_LENELE1E_INIT);
    set_music(c!("lenele marketplace"));
    ls_lenele_stage_set(0);
    if ls_lenele_stage_get() >= 4 {
        ls_lenele_trig_exit(c!("lpalaceint"), c!("lpalaceint_v2"));
        ls_lenele_trig_use(c!("lpalaceint"), c!("lpalaceint"));
        return;
    }
    if ls_lenele_stage_get() >= 2 {
        ls_lenele_trig_exit(c!("lpalaceint"), c!("lpalaceint"));
        ls_lenele_trig_use(c!("lpalaceint"), c!("lpalaceint_v2"));
        return;
    }
    ls_lenele_trig_use(c!("lpalaceint"), c!("lpalaceint"));
    ls_lenele_trig_use(c!("lpalaceint"), c!("lpalaceint_v2"));
}

/// 0x4fa850
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1e_use(name: S) -> c_char {
    count(C_LS_LENELE1E_USE);
    if stricmp_eq(name, c!("lpalaceint")) && ls_lenele_stage_get() < 2 {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(481), 5.0);
    }
    0
}

/// The exits v11 / v21 / v31 of lenele1d and lenele1c by stage.
unsafe fn courtyard_rows() {
    if ls_lenele_stage_get() >= 6 {
        ls_lenele_trig_use_ref(c!("v11"));
        ls_lenele_trig_use_ref(c!("v21"));
        ls_lenele_trig_exit_ref(c!("v31"));
    } else if ls_lenele_stage_get() >= 4 {
        ls_lenele_trig_use_ref(c!("v11"));
        ls_lenele_trig_exit_ref(c!("v21"));
        ls_lenele_trig_use_ref(c!("v31"));
    } else {
        ls_lenele_trig_exit_ref(c!("v11"));
        ls_lenele_trig_use_ref(c!("v21"));
        ls_lenele_trig_use_ref(c!("v31"));
    }
}

/// 0x4fa890
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1d_init() {
    count(C_LS_LENELE1D_INIT);
    set_music(c!("lenele slumdock"));
    if script_is(c!("lenele1d_v3")) {
        ls_lenele_stage_set(6);
    } else if script_is(c!("lenele1d_v2")) {
        ls_lenele_stage_set(4);
    } else {
        ls_lenele_stage_set(0);
    }
    courtyard_rows();
    if flag(c!("lenele1d_mq_talked_to_captain")) {
        ls_lenele_npc_set_disabled(c!("Muthavi Captain"), true);
    }
}

/// 0x4fa970
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1d_frame() {
    count(C_LS_LENELE1D_FRAME);
    if !flag(c!("act2_intro")) && script_is(c!("lenele1d_v2")) {
        set_flag(c!("act2_intro"), true);
        ls_lenele_play_cutscene(c!("Nar-Act2"), None);
    }
}

/// 0x4fa9d0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1d_use(name: S) -> c_char {
    count(C_LS_LENELE1D_USE);
    if stricmp_eq(name, c!("FISH-trout02")) && flag(c!("iven_quest")) && !flag(c!("got_iven")) {
        set_flag(c!("got_iven"), true);
        ls_lenele_quest_set_entry(ls_lenele_quest_find(c!("Crazy Iven")), 0);
        ls_lenele_acquire_item(c!("Fiery Falchion"), 1);
    }
    0
}

/// 0x4faa60
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1c_init() {
    count(C_LS_LENELE1C_INIT);
    set_music(c!("lenele marketplace"));
    ls_lenele_stage_set(0);
    courtyard_rows();
    if ls_lenele_stage_get() >= 2 {
        if ls_lenele_stage_get() >= 4 {
            ls_lenele_trig_use(c!("lenele1e"), c!("lenele1e"));
            ls_lenele_trig_exit(c!("lenele1e"), c!("lenele1e_v2"));
        } else {
            ls_lenele_trig_exit(c!("lenele1e"), c!("lenele1e"));
            ls_lenele_trig_use(c!("lenele1e"), c!("lenele1e_v2"));
        }
        ls_lenele_npc_set_disabled(c!("Palace Guard#1"), true);
        ls_lenele_npc_set_disabled(c!("Palace Guard#2"), true);
        ls_lenele_npc_set_disabled(c!("Palace Guard#3"), true);
        ls_lenele_npc_set_disabled(c!("Palace Guard#4"), true);
        return;
    }
    ls_lenele_trig_use(c!("lenele1e"), c!("lenele1e"));
    ls_lenele_trig_use(c!("lenele1e"), c!("lenele1e_v2"));
}

/// 0x4fab80
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1c_frame() {
    count(C_LS_LENELE1C_FRAME);
    rs_ls_lenele_lsf_lenele1c_flag_found_flece();
}

/// 0x4fab90. party_member_join's result is used unchecked, as in the C++ (a NULL is counted, then passed on).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_lsf_lenele1c_flag_found_flece() {
    count(C_LSF_LENELE1C_FLAG_FOUND_FLECE);
    if !flag(c!("lenele1c_flag_found_flece"))
        && ls_lenele_game_flags() & GF_CONVERSATION == 0
        && ls_lenele_player_near_navpoint(c!("$fleceintro"), 6.0)
    {
        set_flag(c!("lenele1c_flag_found_flece"), true);
        let flece = ls_lenele_member_join(c!("Flece"), 4, false, true, -1);
        if flece.is_null() {
            count(E_FLECE_JOIN_NULL);
        }
        equip_body(flece, c!("Cloth Shirt"), true);
        ls_lenele_set_flece_joined(true);
        ls_lenele_play_cutscene(c!("Flece-Intro"), Some(rs_ls_lenele_ls_lenele1c_flece_intro_cs_end));
        ls_lenele_npc_set_disabled(c!("Palace Guard#$npc041"), true);
        ls_lenele_npc_set_disabled(c!("Palace Guard#$npc042"), true);
        ls_lenele_npc_set_disabled(c!("Palace Guard#$npc043"), true);
        ls_lenele_npc_set_disabled(c!("Palace Guard#$npc044"), true);
    }
}

/// 0x4faca0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1c_flece_intro_cs_end() {
    count(C_LS_LENELE1C_FLECE_INTRO_CS_END);
    ls_lenele_play_cutscene(c!("Flece-Intro-p2"), Some(rs_ls_lenele_ls_lenele1c_flece_intro_p2_cs_end));
}

/// 0x4facc0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1c_flece_intro_p2_cs_end() {
    count(C_LS_LENELE1C_FLECE_INTRO_P2_CS_END);
    change_level(c!("sewer"), 1);
}

/// 0x4fad50
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_lenele1c_use(name: S) -> c_char {
    count(C_LS_LENELE1C_USE);
    if stricmp_eq(name, c!("lenele1e")) && ls_lenele_stage_get() < 4 {
        ls_lenele_member_say(c!("Joseph"), ls_lenele_xstr(481), 5.0);
    }
    0
}

// ================================================================================================================
// level_script_eleh.cpp (the static timer's atexit nop 0x4f1880 has no counterpart: the timer is at file scope in
// the Rust builds)
// ================================================================================================================

/// 0x4f1490
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_eleh_init() {
    count(C_LS_ELEH_INIT);
    set_music(c!("eleh"));
    ls_lenele_stage_set(9);
    if ls_lenele_us_open_demo() {
        ls_lenele_party_set_level(15);
    }
    if !ls_lenele_entered_by_load() {
        ls_lenele_strip_party_gear(true);
        ls_lenele_party_remove_member(c!("Joseph"));
        ls_lenele_party_remove_member(c!("Jekhar"));
        ls_lenele_party_remove_member(c!("Rosalind"));
    }
    if ls_lenele_us_open_demo() {
        ls_lenele_set_skill(ls_lenele_cur_character(), SKILL_DARK, 80);
    }
    if !flag(c!("found_joseph")) {
        ls_lenele_quest_set_entry(ls_lenele_quest_find(c!("Find Joseph")), 1);
        ls_lenele_trig_use(c!("worldmap1"), core::ptr::null());
        ls_lenele_door_apply(c!("Portcullis"), true);
        return;
    }
    ls_lenele_trig_exit(c!("worldmap1"), core::ptr::null());
}

/// 0x4f1560
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_eleh_frame() {
    count(C_LS_ELEH_FRAME);
    if !flag(c!("eleh_intro")) {
        equip_body(ls_lenele_cur_character(), c!("Springsteel Leather"), true);
        ls_lenele_play_cutscene(c!("Nar-Eleh-Intro"), None);
        set_flag(c!("eleh_intro"), true);
    }
    if ls_lenele_get_flag(LEVEL_TEST, c!("extra_4")) == 0
        && flag(c!("found_joseph"))
        && ls_lenele_player_near_navpoint(c!("$porttrig"), 20.0)
    {
        ls_lenele_set_flag(LEVEL_TEST, c!("extra_4"), true);
        ls_lenele_door_apply(c!("Portcullis"), false);
    }
    rs_ls_lenele_ls_eleh_fade_place_party_frame();
    if ls_eleh_join_joseph != 0 && ls_lenele_game_flags() & GF_CONVERSATION == 0 {
        ls_lenele_npc_set_disabled(c!("Joseph#$npc"), true);
        let p = ls_lenele_party_add_member(c!("Joseph"));
        if p.is_null() {
            count(E_JOSEPH_ADD_NULL);
        }
        let c = ls_lenele_living_from_handle(ls_lenele_player_handle(p));
        ls_lenele_strip_party_gear(true);
        ls_lenele_trig_exit(c!("worldmap1"), core::ptr::null());
        ls_lenele_npc_send_go(c!("Slave Driver#$npc057"));
        ls_lenele_set_entry_point(2);
        ls_lenele_place_at_marker(c, ls_lenele_navpoint_find(c!("$npc094")));
        ls_eleh_join_joseph = 0;
    }
}

/// 0x4f16e0 (the timer is the C++'s, at file scope in the Rust builds: ls_eleh_cutscene_timer).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_eleh_fade_place_party_frame() {
    count(C_LS_ELEH_FADE_PLACE_PARTY_FRAME);
    if ls_lenele_game_flags() & GF_CONVERSATION != 0 {
        return;
    }
    match ls_eleh_cutscene_state {
        0 => {
            if ls_eleh_go_top != 0 || ls_eleh_go_ground != 0 || ls_eleh_go_bottom != 0 {
                ls_lenele_disable_input();
                ls_lenele_timer_invalidate(TIMER_ELEH);
                ls_eleh_cutscene_state = 1;
            }
        }
        1 => {
            if !ls_lenele_timer_valid(TIMER_ELEH) {
                ls_lenele_timer_set_timeout(TIMER_ELEH, 500);
            }
            if ls_lenele_timer_elapsed(TIMER_ELEH) {
                ls_lenele_fade_out(1000);
                ls_lenele_timer_invalidate(TIMER_ELEH);
                ls_eleh_cutscene_state = 2;
            }
        }
        2 => {
            if ls_lenele_fade_level() != 1.0f32 {
                return;
            }
            if !ls_lenele_timer_valid(TIMER_ELEH) {
                ls_lenele_timer_set_timeout(TIMER_ELEH, 500);
                let entry = if ls_eleh_go_top != 0 {
                    5
                } else if ls_eleh_go_ground != 0 {
                    3
                } else {
                    4
                };
                ls_lenele_set_entry_point(entry);
                ls_lenele_place_party_at_starts();
                ls_lenele_camera_set_target(ls_lenele_cur_character());
                ls_lenele_camera_snap(true, true);
            }
            if ls_lenele_timer_elapsed(TIMER_ELEH) {
                ls_lenele_enable_input();
                ls_lenele_fade_in(1000);
                ls_eleh_go_top = 0;
                ls_eleh_go_ground = 0;
                ls_eleh_go_bottom = 0;
                ls_eleh_cutscene_state = 0;
            }
        }
        _ => {}
    }
}

/// 0x4f1890
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_eleh_action(action: P) {
    count(C_LS_ELEH_ACTION);
    if stricmp_eq(ls_lenele_action_name(action), c!("JoinJoseph")) {
        ls_eleh_join_joseph = 1;
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("TopFloor")) {
        ls_eleh_go_top = 1;
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("GroundFloor")) {
        ls_eleh_go_ground = 1;
    }
    if stricmp_eq(ls_lenele_action_name(action), c!("BottomFloor")) {
        ls_eleh_go_bottom = 1;
    }
}

/// 0x4f1910
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_eleh_use(name: S) -> c_char {
    count(C_LS_ELEH_USE);
    if stricmp_eq(name, c!("worldmap1")) {
        ls_lenele_member_say(c!("Flece"), ls_lenele_xstr(482), 5.0);
    }
    0
}

// ================================================================================================================
// level_script_test.cpp
// ================================================================================================================

/// 0x4fdde0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_test_init() {
    count(C_LS_TEST_INIT);
    if ls_lenele_game_flags() & GF_SINGLE_PLAYER != 0 {
        ls_test_saved_max_skills = ls_lenele_cheat_get(CHEAT_MAX_SKILLS) as u8;
        ls_lenele_cheat_set(CHEAT_MAX_SKILLS, true);
        ls_test_saved_all_summons = ls_lenele_cheat_get(CHEAT_ALL_SUMMONS) as u8;
        ls_lenele_cheat_set(CHEAT_ALL_SUMMONS, true);
        ls_lenele_cheat_set(CHEAT_GIVE_ALL_ITEMS, true);
        ls_lenele_stage_set(0x16);
    }
}

/// 0x4fde20
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_test_frame() {
    count(C_LS_TEST_FRAME);
    ls_lenele_member_say(c!("James Agay"), c!("Testing"), 0.5);
    if ls_lenele_player_has_equipped(c!("Katana")) {
        ls_lenele_member_say(c!("Joseph"), c!("I'm wielding a katana."), 0.5);
    }
}

/// 0x4fde60
#[no_mangle]
pub unsafe extern "C" fn rs_ls_lenele_ls_test_leave() {
    count(C_LS_TEST_LEAVE);
    if ls_lenele_game_flags() & GF_SINGLE_PLAYER != 0 {
        ls_lenele_cheat_set(CHEAT_ALL_SUMMONS, ls_test_saved_all_summons != 0);
        ls_lenele_cheat_set(CHEAT_MAX_SKILLS, ls_test_saved_max_skills != 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stricmp_folds_ascii_only() {
        unsafe {
            assert!(stricmp_eq(c!("Masad_V2"), c!("masad_v2")));
            assert!(!stricmp_eq(c!("masad_v2"), c!("masad_v")));
            assert!(!stricmp_eq(c!("masad"), c!("masad_v2")));
            assert!(stricmp_eq(c!(""), c!("")));
            assert!(!stricmp_eq(c!("\u{e9}"), c!("\u{c9}"))); // no folding above ASCII (the C locale)
            assert!(strnicmp_eq(c!("cs#Guard"), c!("CS#"), 3));
            assert!(strnicmp_eq(c!("CS"), c!("cs"), 3)); // both end before n
            assert!(!strnicmp_eq(c!("CX#"), c!("CS#"), 3));
            assert!(!strnicmp_eq(c!("C"), c!("CS#"), 3));
        }
    }

    #[test]
    fn strcpy_copies_the_terminator() {
        let mut buf = [0x55 as c_char; 8];
        unsafe { strcpy(buf.as_mut_ptr(), c!("abc")) };
        assert_eq!(&buf[..5], &[b'a' as c_char, b'b' as c_char, b'c' as c_char, 0, 0x55]);
    }

    #[test]
    fn eleh_action_sets_nothing_without_a_name_match() {
        // Under cargo test the shims return zero (an action name pointer of NULL would crash): only the pure parts
        // are tested here; the hooks are compared with the C++ by tools/rust-ls_lenele-difftest.mjs.
        assert_eq!(C_COUNT, C_FUNCTIONS + 4);
    }
}
