//! Round 6 of the parallel Rust port (2026-12-16): the palace and temple interior level scripts. Notes:
//! src/rust/notes/ls_temples.md. Four units, in Sum.exe address order of their files:
//! - game/level_script_templeint2.cpp (0x4ef190-0x4ef849): the Temple of Urath, act 4 (Machival, the two endings);
//! - game/level_script_lpalaceint02.cpp (0x4f2450-0x4f2821): the Lenele palace after the fall (Sornehan, Galienne);
//! - game/level_script_lpalaceint.cpp (0x4f29d0-0x4f3a71): the Lenele palace, act 1 (Flece's sneak) and act 2;
//! - game/level_script_temple_inside.cpp (0x4f5e90-0x4f6611): the Temple of Urath, acts 1-2 (Urath stories, the
//!   Tiger Rider).
//!
//! Each `rs_ls_temples_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`). The scripts are call sequences: flags, cutscenes, NPC commands, doors. The one float
//! expression that is more than a compare is the Black Knights' revive roll, `frand() < reported_frametime * 0.1f`,
//! a double multiply and a double compare under `-ffp-eval-method=double` (`maths::revive_roll`).
//!
//! Everything stays owned by C++: the units' globals are the C++ definitions under their plain names (the palace's
//! sneak timer included, made file-scope under RUST_LS_TEMPLES: engine/rust/ls_temples_rust.h); every call out of the
//! units, every member function and every field of another unit's object goes through an `extern "C"` shim
//! `ls_temples_cb_*` in modern/rust_ls_temples.cpp. The CRT functions (`_stricmp`, `_strnicmp`, `sprintf`, `printf`,
//! `strcpy`, and the game's own `rand`, modern/repro.cpp) are called directly. Pointer dereferences the original does
//! without a NULL test (a navpoint that `navpoint_find` did not find, `tiger_find_rider()` with no rider) happen in the
//! shims, so the Rust build faults where the C++ does.
//!
//! Self-contained on purpose (no `crate::` items except the counters macro): tools/rust-ls_temples-difftest.mjs
//! compiles this file alone with rustc (src/rust/pathfinding/src/ls_temples/difftest_root.rs).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]
#![allow(unexpected_cfgs)]

/// The float expressions (host-testable).
pub mod maths {
    /// `frand() < reported_frametime * 0.1f` under `-ffp-eval-method=double`: the product in double (0.1f widened),
    /// the compare in double.
    #[cfg(not(lt_naive_f32))]
    #[inline(always)]
    pub fn revive_roll(r: f32, frametime: f32) -> bool {
        (r as f64) < (frametime as f64) * (0.1f32 as f64)
    }
    /// The negative control of tools/rust-ls_temples-difftest.mjs --naive: the "obvious" f32 port.
    #[cfg(lt_naive_f32)]
    #[inline(always)]
    pub fn revive_roll(r: f32, frametime: f32) -> bool {
        r < frametime * 0.1f32
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn roll_is_double() {
            // 0.1f is 0.100000001490116...; 1.0f * 0.1f in double is that value, in float the same; pick a frame
            // time where the float product rounds up past a float r that the double product stays below.
            let ft = 0.033333335f32;
            let wide = (ft as f64) * (0.1f32 as f64);
            let narrow = ft * 0.1f32;
            assert!((narrow as f64) != wide);
            // r = the float product itself: below it in double iff the double product is larger
            let r = narrow;
            assert_eq!(revive_roll(r, ft), (r as f64) < wide);
            assert!(revive_roll(0.0, 0.016));
            assert!(!revive_roll(1.0, 0.25));
            assert!(!revive_roll(0.5, f32::NAN));
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::{c_char, c_int, c_void};
    use core::ptr::{addr_of_mut, null, null_mut};

    pub type Character = c_void;
    pub type Player = c_void;
    pub type navpoint = c_void;
    pub type GameTimer = c_void;
    pub type dialogue_action = c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }

    macro_rules! cs {
        ($s:literal) => {
            concat!($s, "\0").as_ptr() as *const c_char
        };
    }

    // ---- The counters (one per function, in the glue's fn_names order), then the events ----
    pub const C_TI2_INIT: usize = 0;
    pub const C_TI2_FRAME: usize = 1;
    pub const C_TI2_ACT4_END: usize = 2;
    pub const C_TI2_MACH_INTRO_END: usize = 3;
    pub const C_TI2_URATH_KILLED: usize = 4;
    pub const C_TI2_TRANS1_END: usize = 5;
    pub const C_TI2_JOSEPH_KILLED: usize = 6;
    pub const C_TI2_TRANS2_END: usize = 7;
    pub const C_TI2_MACH_KILLED: usize = 8;
    pub const C_TI2_DEATH_END: usize = 9;
    pub const C_TI2_ENTER_FORGE: usize = 10;
    pub const C_TI2_FORGE_END: usize = 11;
    pub const C_GOTO_CREDITS: usize = 12;
    pub const C_TI2_REVIVE: usize = 13;
    pub const C_TI2_USE: usize = 14;
    pub const C_TI2_LEAVE_END: usize = 15;
    pub const C_LP2_INIT: usize = 16;
    pub const C_LP2_FRAME: usize = 17;
    pub const C_LP2_SG_END: usize = 18;
    pub const C_LP2_LEAVE: usize = 19;
    pub const C_LP2_USE: usize = 20;
    pub const C_LP_INIT: usize = 21;
    pub const C_LP_FRAME: usize = 22;
    pub const C_LP_SNEAK: usize = 23;
    pub const C_LP_GUARD: usize = 24;
    pub const C_LP_REMARK: usize = 25;
    pub const C_LP_JOE: usize = 26;
    pub const C_LP_AOQI_END: usize = 27;
    pub const C_LP_YAGO_END: usize = 28;
    pub const C_LP_AUDIENCE_END: usize = 29;
    pub const C_LP_TALK_KING: usize = 30;
    pub const C_LP_ACTION: usize = 31;
    pub const C_LP_USE: usize = 32;
    pub const C_TI_INIT: usize = 33;
    pub const C_TI_FRAME: usize = 34;
    pub const C_TI_MYTH_END: usize = 35;
    pub const C_TI_TIGER_INTRO_END: usize = 36;
    pub const C_TI_DISMOUNT_END: usize = 37;
    pub const C_TI_ESCAPE_END: usize = 38;
    pub const C_TI_OUTRO_END: usize = 39;
    pub const C_TI_EAVES_END: usize = 40;
    pub const C_TI_ACTION: usize = 41;
    pub const C_TI_USE: usize = 42;
    pub const C_FUNCTIONS: usize = 43;
    /// Event: a localized line of ls_lpalaceint_action 80 characters or longer (the C++ and the Rust both sprintf it
    /// into an 80-byte buffer: an overflow of the original; not expected with the game's strings.tbl).
    pub const C_LINE_LONG: usize = 43;
    pub const C_COUNT: usize = 44;

    rs_counters!(rs_ls_temples_counters, LsTemplesCounters, C_COUNT);

    // The variables of other units reached through ls_temples_cb_get_var / _set_var (most are fields of structs
    // behind macros in the C++ headers).
    pub const V_LEVEL_MUSIC: c_int = 0;
    pub const V_CUR_LEVEL_INDEX: c_int = 1;
    pub const V_GAME_FLAGS: c_int = 2;
    pub const V_LEVEL_ENTRY_POINT: c_int = 3;
    pub const V_EVENT_ACTIVE: c_int = 4;
    pub const V_JEKHAR_JOINED: c_int = 5;
    pub const V_EVIL_URATH_COMBAT: c_int = 6;
    pub const V_EVIL_JOSEPH_COMBAT: c_int = 7;
    pub const V_MACHIVAL_COMBAT: c_int = 8;
    pub const V_TIGER_COMBAT: c_int = 9;
    pub const V_TIGER_STAGE_TRIGGER: c_int = 10;
    pub const V_TIGER_DISMOUNT_REACHED: c_int = 11;
    // ls_temples_cb_level_str
    pub const S_FILENAME: c_int = 0;
    pub const S_SCRIPT_NAME: c_int = 1;
    pub const S_PREV_FILENAME: c_int = 2;
    // ls_temples_cb_camera
    pub const CAM_RESET_DEFAULT: c_int = 0;
    pub const CAM_SNAP_TO_TARGET_1_1: c_int = 1;
    pub const CAM_SET_MODE_2: c_int = 2;
    // ls_temples_cb_char_anim (the reset of a resurrected character)
    pub const ANIM_CLEAR_STATE: c_int = 0;
    pub const ANIM_CLEAR_ACTION: c_int = 1;
    pub const ANIM_UPDATE_LOCOMOTION: c_int = 2;

    const GF_CUTSCENE: c_int = 0x20;
    const GF_CONVERSATION: c_int = 0x100;
    const CF_SUMMON: c_int = 0x100;
    const AI_FLAG_PLAYER_CONTROL: c_int = 0x1;
    const LEVEL_LENELE1B: c_int = 5;
    const LEVEL_IKAEMOSTOPINT: c_int = 0xc;
    const LEVEL_KHOSANILAB: c_int = 0xe;
    const LEVEL_LPALACEINT: c_int = 0x18;
    const LP_GUARD_TYPE: c_int = 4;
    const LP_GUARD_SPECIES: c_int = 0x22;

    extern "C" {
        // ---- The units' globals (C++ definitions, plain names; bool is a byte) ----
        // level_script_templeint2.cpp
        static mut ls_templeint2_mach_killed_done: u8;
        static mut ls_templeint2_unused_9b5: u8;
        static mut ls_templeint2_forge_entered: u8;
        static mut ls_templeint2_act4_played: u8;
        static mut ls_templeint2_end2_ready: u8;
        // level_script_lpalaceint02.cpp
        static mut ls_lpalaceint02_sgintro_done: u8;
        static mut ls_lpalaceint02_bothdead_done: u8;
        // level_script_lpalaceint.cpp
        static ls_lpalaceint_upper_guards: [*const c_char; 4];
        static ls_lpalaceint_lower_guards: [*const c_char; 7];
        static mut ls_lpalaceint_sneak_timer: [i32; 1];
        static mut ls_lpalaceint_sneak_frame_timer: [i32; 1];
        static mut ls_lpalaceint_caught_counts: u8;
        static mut ls_lpalaceint_got_suit_done: u8;
        static mut ls_lpalaceint_sneak_state: i32;
        static mut ls_lpalaceint_yago_meeting_pending: u8;
        static mut ls_lpalaceint_remark_stage: i32;
        static mut ls_lpalaceint_caught_remark_pending: u8;
        static mut ls_lpalaceint_guard_halt_lines: [*mut *mut c_char; 7];
        static mut ls_lpalaceint_guard_servant_lines: [*mut *mut c_char; 5];
        static mut ls_lpalaceint_guard_servant_line: [*mut *mut c_char; 1];
        static mut ls_lpalaceint_king_audience_pending: u8;
        static mut ls_lpalaceint_talked_to_joe: u8;
        // level_script_temple_inside.cpp
        static mut ls_templeint_tiger_intro_done: u8;
        static mut ls_templeint_tiger_killed_done: u8;
        static mut ls_templeint_play_urathmyth1a: u8;
        static mut ls_templeint_play_urathmyth1b: u8;
        static mut ls_templeint_play_urathmyth1c: u8;
        static mut ls_templeint_play_urathmyth1d: u8;
        static mut ls_templeint_play_urathmyth2a: u8;
        static mut ls_templeint_play_urathmyth2b: u8;
        static mut ls_templeint_play_urathmyth2c: u8;
        static mut ls_templeint_play_urathmyth2d: u8;
        static mut ls_templeint_eavesdrop_pending: u8;

        // ---- The C runtime and the game's rand (modern/repro.cpp in the 64-bit build) ----
        fn rand() -> c_int;
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
        fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
        fn strlen(s: *const c_char) -> usize;

        // ---- The shims (modern/rust_ls_temples.cpp) ----
        fn ls_temples_cb_get_var(id: c_int) -> c_int;
        fn ls_temples_cb_set_var(id: c_int, value: c_int);
        fn ls_temples_cb_level_str(id: c_int) -> *mut c_char;
        fn ls_temples_cb_frametime() -> f32;
        fn ls_temples_cb_xstr(id: c_int) -> *mut c_char;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_localize_string_or_invalid")] fn ls_temples_cb_localize_or_invalid(p: *mut *mut c_char) -> *mut c_char;
        fn ls_temples_cb_get_flag(level: c_int, name: *const c_char) -> c_int;
        fn ls_temples_cb_set_flag(level: c_int, name: *const c_char, value: bool);
        fn ls_temples_cb_get_int(level: c_int, name: *const c_char) -> c_int;
        fn ls_temples_cb_set_int(level: c_int, name: *const c_char, value: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_game_sound_music_find_by_name")] fn ls_temples_cb_music_find_by_name(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_game_sound_music_play")] fn ls_temples_cb_music_play(index: c_int, looped: bool);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_core_game_stage_set")] fn ls_temples_cb_game_stage_set(stage: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_core_game_stage_get")] fn ls_temples_cb_game_stage_get() -> c_int;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_npc_set_disabled")] fn ls_temples_cb_npc_set_disabled(name: *const c_char, disabled: bool);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_npc_send_go")] fn ls_temples_cb_npc_send_go(name: *const c_char);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_npc_goto_label")] fn ls_temples_cb_npc_goto_label(name: *const c_char, label: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_npc_talk")] fn ls_temples_cb_npc_talk(name: *const c_char);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_npc_near_player")] fn ls_temples_cb_npc_near_player(name: *const c_char, dist: f32) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_npc_is_dead")] fn ls_temples_cb_npc_is_dead(name: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_npc_drop_loot")] fn ls_temples_cb_npc_drop_loot(name: *const c_char);
        fn ls_temples_cb_set_topic_available(speaker: *const c_char, topic: *const c_char, available: bool);
        fn ls_temples_cb_conversation_is_idle() -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_level_trigger_set_exit")] fn ls_temples_cb_trigger_set_exit(name: *const c_char, script: *const c_char);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_level_trigger_set_script_use")] fn ls_temples_cb_trigger_set_script_use(name: *const c_char, script: *const c_char);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_party_remove_member")] fn ls_temples_cb_party_remove_member(name: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_party_add_member")] fn ls_temples_cb_party_add_member(name: *const c_char) -> *mut Player;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_party_set_leader")] fn ls_temples_cb_party_set_leader(p: *mut Player);
        fn ls_temples_cb_party_member_join(name: *const c_char, level: c_int, leader: bool, place: bool, index: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_party_count_item_by_name")] fn ls_temples_cb_party_count_item_by_name(name: *const c_char) -> c_int;
        fn ls_temples_cb_camera(op: c_int);
        fn ls_temples_cb_camera_set_target(c: *mut Character);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_play_cutscene")] fn ls_temples_cb_play_cutscene(name: *const c_char, done: unsafe extern "C" fn());
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_player_near_navpoint")] fn ls_temples_cb_player_near_navpoint(name: *const c_char, dist: f32) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_party_member_say")] fn ls_temples_cb_party_member_say(name: *const c_char, text: *const c_char, time: f32);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_object_find")] fn ls_temples_cb_object_find(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_object_say")] fn ls_temples_cb_object_say(index: c_int, text: *const c_char, time: f32);
        fn ls_temples_cb_object_handle(index: c_int) -> c_int;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_core_script_object_suspend")] fn ls_temples_cb_object_suspend(index: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_core_script_object_resume_index")] fn ls_temples_cb_object_resume_index(index: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_place_party_at_starts")] fn ls_temples_cb_place_party_at_starts();
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ui_core_hud_show_message")] fn ls_temples_cb_hud_show_message(text: *const c_char);
        fn ls_temples_cb_dialogue_show_line(text: *const c_char);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_goals_doors_door_apply_saved_state")] fn ls_temples_cb_door_apply_saved_state(name: *const c_char, open: bool);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_game_misc_gameseq_set_state")] fn ls_temples_cb_gameseq_set_state(state: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_evil_joseph_destroy_effects")] fn ls_temples_cb_evil_joseph_destroy_effects();
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_fx_fx_end_owned")] fn ls_temples_cb_fx_end_owned(handle: c_int, destroy: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_character_wearing_servant_disguise")] fn ls_temples_cb_wearing_servant_disguise(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_avoid_spline_in_use")] fn ls_temples_cb_avoid_spline_in_use(key: c_int) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_free_avoid_spline")] fn ls_temples_cb_free_avoid_spline(handle: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_alloc_avoid_spline")] fn ls_temples_cb_alloc_avoid_spline(handle: c_int, target: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_guard_sees_player")] fn ls_temples_cb_guard_sees_player(c: *mut Character, cone: f32) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_level_load_script_disable_player_input")] fn ls_temples_cb_disable_player_input();
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_level_load_script_enable_player_input")] fn ls_temples_cb_enable_player_input();
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_gr2d_fade_out")] fn ls_temples_cb_gr_fade_out(ms: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_gr2d_fade_in")] fn ls_temples_cb_gr_fade_in(ms: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_gr2d_get_fade_level")] fn ls_temples_cb_gr_get_fade_level() -> f32;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_navpoint_find")] fn ls_temples_cb_navpoint_find(name: *const c_char) -> *mut navpoint;
        fn ls_temples_cb_navpoint_get(np: *mut navpoint, pos: *mut vector3, heading: *mut f32, layer: *mut c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_living_from_handle")] fn ls_temples_cb_living_from_handle(handle: c_int) -> *mut Character;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_ls_common_script_eleh_strip_party_gear")] fn ls_temples_cb_eleh_strip_party_gear(strip: bool);
        fn ls_temples_cb_tiger_rider_hp() -> f32;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_engine_misc_frand")] fn ls_temples_cb_frand() -> f32;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_mem_time_gt_invalidate")] fn ls_temples_cb_timer_invalidate(t: *mut GameTimer);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_mem_time_gt_valid")] fn ls_temples_cb_timer_valid(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_mem_time_gt_SetTimeout")] fn ls_temples_cb_timer_set_timeout(t: *mut GameTimer, ms: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_mem_time_gt_elapsed")] fn ls_temples_cb_timer_elapsed(t: *mut GameTimer) -> bool;
        fn ls_temples_cb_action_name(a: *mut dialogue_action) -> *const c_char;
        // the lists
        fn ls_temples_cb_living_sentinel() -> *mut Character;
        fn ls_temples_cb_inactive_sentinel() -> *mut Character;
        fn ls_temples_cb_live_next(c: *mut Character) -> *mut Character;
        fn ls_temples_cb_party_sentinel() -> *mut Player;
        fn ls_temples_cb_player_next(p: *mut Player) -> *mut Player;
        fn ls_temples_cb_player_handle(p: *mut Player) -> c_int;
        fn ls_temples_cb_cur_character() -> *mut Character;
        // Character fields and members
        fn ls_temples_cb_char_type(c: *mut Character) -> c_int;
        fn ls_temples_cb_char_species(c: *mut Character) -> c_int;
        fn ls_temples_cb_char_handle(c: *mut Character) -> c_int;
        fn ls_temples_cb_char_script_object(c: *mut Character) -> c_int;
        fn ls_temples_cb_char_layer(c: *mut Character) -> c_int;
        fn ls_temples_cb_char_set_layer(c: *mut Character, layer: c_int);
        fn ls_temples_cb_char_set_pos(c: *mut Character, pos: *const vector3);
        fn ls_temples_cb_char_orient_from_angles(c: *mut Character, p: f32, b: f32, h: f32);
        fn ls_temples_cb_char_start_navpoint(c: *mut Character) -> *mut navpoint;
        fn ls_temples_cb_char_name_field(c: *mut Character) -> *const c_char;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_records_get_name")] fn ls_temples_cb_char_get_name(c: *mut Character) -> *const c_char;
        fn ls_temples_cb_char_flags(c: *mut Character) -> c_int;
        fn ls_temples_cb_char_set_flags(c: *mut Character, flags: c_int);
        fn ls_temples_cb_char_ai_flags(c: *mut Character) -> c_int;
        fn ls_temples_cb_char_set_ai_flags(c: *mut Character, flags: c_int);
        fn ls_temples_cb_char_set_hp(c: *mut Character, hp: f32);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_records_say")] fn ls_temples_cb_char_say(c: *mut Character, text: *const c_char, time: f32);
        fn ls_temples_cb_char_predict_owner_position(c: *mut Character, out: *mut vector3, seconds: f32);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_motion_ai_add_goal9")] fn ls_temples_cb_char_ai_add_goal9(c: *mut Character, pos: *mut vector3, layer: c_int, priority: c_int, a: bool);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_motion_place_at_party_start")] fn ls_temples_cb_char_place_at_party_start(c: *mut Character, slot: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_records_add_xp")] fn ls_temples_cb_char_add_xp(c: *mut Character, xp: c_int, quiet: bool, from_net: bool);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_harm_resurrect")] fn ls_temples_cb_char_resurrect(c: *mut Character);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_harm_get_max_stat")] fn ls_temples_cb_char_get_max_stat(c: *mut Character, stat: c_int) -> c_int;
        fn ls_temples_cb_char_anim(c: *mut Character, op: c_int);
        fn ls_temples_cb_char_instance_process(c: *mut Character, t: f32, a: bool, b: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_motion_is_in_view")] fn ls_temples_cb_char_is_in_view(c: *mut Character, radius_scale: f32) -> bool;
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_motion_set_ai_active")] fn ls_temples_cb_char_set_ai_active(c: *mut Character, on: c_int);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_harm_summon_return_lent_max_hp")] fn ls_temples_cb_char_summon_return_lent_max_hp(c: *mut Character);
        #[cfg_attr(feature = "retired_ls_temples", link_name = "rs_char_records_deinit")] fn ls_temples_cb_char_deinit(c: *mut Character);
    }
    use crate::glue::cfmt::{printf, sprintf};

    // ---- Small helpers ----
    #[inline(always)]
    unsafe fn lvl() -> c_int {
        ls_temples_cb_get_var(V_CUR_LEVEL_INDEX)
    }
    #[inline(always)]
    unsafe fn game_flags() -> c_int {
        ls_temples_cb_get_var(V_GAME_FLAGS)
    }
    #[inline(always)]
    unsafe fn flag(name: *const c_char) -> bool {
        ls_temples_cb_get_flag(lvl(), name) != 0
    }
    #[inline(always)]
    unsafe fn set_flag(name: *const c_char) {
        ls_temples_cb_set_flag(lvl(), name, true);
    }
    #[inline(always)]
    unsafe fn stricmp_eq(a: *const c_char, b: *const c_char) -> bool {
        _stricmp(a, b) == 0
    }
    #[inline(always)]
    unsafe fn set_music(name: *const c_char) {
        let m = ls_temples_cb_music_find_by_name(name);
        ls_temples_cb_set_var(V_LEVEL_MUSIC, m);
    }
    /// `c->pos = np->pos; c->orient.set_from_angles(0, 0, np->heading); c->layer = np->layer;`
    unsafe fn place_at_navpoint(c: *mut Character, np: *mut navpoint) {
        let mut pos = vector3::default();
        let mut heading = 0.0f32;
        let mut layer = 0;
        ls_temples_cb_navpoint_get(np, &mut pos, &mut heading, &mut layer);
        ls_temples_cb_char_set_pos(c, &pos);
        ls_temples_cb_char_orient_from_angles(c, 0.0, 0.0, heading);
        ls_temples_cb_char_set_layer(c, layer);
    }
    /// The resurrection both units do: `resurrect(); hp = (float)get_max_stat(0); instance->clear_state_anims();
    /// instance->clear_action_anims(); update_locomotion_anim(); instance->process(0, 0, 0);`.
    unsafe fn revive(c: *mut Character) {
        ls_temples_cb_char_resurrect(c);
        let max = ls_temples_cb_char_get_max_stat(c, 0);
        ls_temples_cb_char_set_hp(c, max as f32);
        ls_temples_cb_char_anim(c, ANIM_CLEAR_STATE);
        ls_temples_cb_char_anim(c, ANIM_CLEAR_ACTION);
        ls_temples_cb_char_anim(c, ANIM_UPDATE_LOCOMOTION);
        ls_temples_cb_char_instance_process(c, 0.0, false, 0);
    }
    unsafe fn camera_on_cur_character() {
        ls_temples_cb_camera_set_target(ls_temples_cb_cur_character());
        ls_temples_cb_camera(CAM_SNAP_TO_TARGET_1_1);
    }

    // =========================================================================================================
    // level_script_templeint2.cpp (TempleInt2)
    // =========================================================================================================

    /// 0x4ef190 ls_templeint2_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_templeint2_init() {
        count(C_TI2_INIT);
        set_music(cs!("TempleInt2"));
        ls_temples_cb_game_stage_set(0x15);
        ls_temples_cb_trigger_set_script_use(cs!("lenele3a"), null());
        ls_templeint2_unused_9b5 = 0;
        ls_templeint2_mach_killed_done = 0;
        ls_templeint2_act4_played = 0;
        ls_templeint2_forge_entered = 0;
        ls_templeint2_end2_ready = 0;
    }

    /// 0x4ef1e0 ls_templeint2_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_templeint2_frame() {
        count(C_TI2_FRAME);
        if ls_templeint2_act4_played == 0 {
            ls_temples_cb_play_cutscene(cs!("Nar-TempleAct4"), ti2_act4_cs_end);
            ls_templeint2_act4_played = 1;
        }
        ti2_urath_killed();
        ti2_joseph_killed();
        ti2_mach_killed();
        ti2_enter_forge();
        ti2_black_knight_revive();
    }

    /// 0x4ef220 ls_templeint2_act4_cs_end.
    unsafe extern "C" fn ti2_act4_cs_end() {
        count(C_TI2_ACT4_END);
        if !flag(cs!("mach_intro")) {
            ls_temples_cb_door_apply_saved_state(cs!("T-BRoom-L0WoodDoor01"), true);
            ls_temples_cb_door_apply_saved_state(cs!("T-CRoom-L0WoodDoor01"), true);
            ls_temples_cb_door_apply_saved_state(cs!("T-CRoom-L0WoodDoor02"), true);
            ls_temples_cb_play_cutscene(cs!("Machival-intro"), ti2_machival_intro_cs_end);
            set_flag(cs!("mach_intro"));
            ls_temples_cb_set_var(V_EVENT_ACTIVE, 0);
        }
    }

    /// 0x4ef290 ls_templeint2_machival_intro_cs_end.
    unsafe extern "C" fn ti2_machival_intro_cs_end() {
        count(C_TI2_MACH_INTRO_END);
        ls_temples_cb_npc_goto_label(cs!("Machival"), 1);
        ls_temples_cb_npc_goto_label(cs!("Evil Urath"), 2);
        ls_temples_cb_set_var(V_EVIL_URATH_COMBAT, 1);
        let m = ls_temples_cb_music_find_by_name(cs!("Machival"));
        ls_temples_cb_music_play(m, true);
    }

    /// 0x4ef2d0 lsf_urath_killed.
    unsafe fn ti2_urath_killed() {
        count(C_TI2_URATH_KILLED);
        if !flag(cs!("urath_killed")) && ls_temples_cb_npc_is_dead(cs!("Evil Urath")) {
            ls_temples_cb_play_cutscene(cs!("Machival-Trans1"), ti2_machival_trans1_cs_end);
            set_flag(cs!("urath_killed"));
        }
    }

    /// 0x4ef330 ls_templeint2_machival_trans1_cs_end.
    unsafe extern "C" fn ti2_machival_trans1_cs_end() {
        count(C_TI2_TRANS1_END);
        ls_temples_cb_npc_drop_loot(cs!("Evil Urath"));
        ls_temples_cb_npc_goto_label(cs!("Evil Urath"), 1);
        ls_temples_cb_npc_goto_label(cs!("Evil Joseph"), 2);
        ls_temples_cb_set_var(V_EVIL_JOSEPH_COMBAT, 1);
    }

    /// 0x4ef360 lsf_joseph_killed.
    unsafe fn ti2_joseph_killed() {
        count(C_TI2_JOSEPH_KILLED);
        if !flag(cs!("joseph_killed")) && ls_temples_cb_npc_is_dead(cs!("Evil Joseph")) {
            ls_temples_cb_evil_joseph_destroy_effects();
            ls_temples_cb_play_cutscene(cs!("Machival-Trans2"), ti2_machival_trans2_cs_end);
            set_flag(cs!("joseph_killed"));
        }
    }

    /// 0x4ef3c0 ls_templeint2_machival_trans2_cs_end.
    unsafe extern "C" fn ti2_machival_trans2_cs_end() {
        count(C_TI2_TRANS2_END);
        ls_temples_cb_npc_drop_loot(cs!("Evil Joseph"));
        ls_temples_cb_npc_goto_label(cs!("Evil Joseph"), 1);
        ls_temples_cb_npc_goto_label(cs!("Machival"), 2);
        ls_temples_cb_set_var(V_MACHIVAL_COMBAT, 1);
    }

    /// 0x4ef3f0 lsf_mach_killed (the flag test is repeated, as in the original).
    unsafe fn ti2_mach_killed() {
        count(C_TI2_MACH_KILLED);
        if flag(cs!("mach_killed")) {
            if ls_templeint2_mach_killed_done == 0 && flag(cs!("mach_killed")) && game_flags() & GF_CUTSCENE == 0 {
                ls_templeint2_mach_killed_done = 1;
                let m = ls_temples_cb_music_find_by_name(cs!("Questions"));
                ls_temples_cb_music_play(m, true);
            }
            return;
        }
        if ls_temples_cb_npc_is_dead(cs!("Machival")) {
            ls_temples_cb_npc_set_disabled(cs!("Black Knight#1"), true);
            ls_temples_cb_npc_set_disabled(cs!("Black Knight#2"), true);
            ls_temples_cb_npc_set_disabled(cs!("Black Knight#5"), true);
            ls_temples_cb_npc_set_disabled(cs!("Black Knight#6"), true);
            ls_temples_cb_play_cutscene(cs!("Machival-Death"), ti2_machival_death_cs_end);
            set_flag(cs!("mach_killed"));
        }
    }

    /// 0x4ef4d0 ls_templeint2_machival_death_cs_end. The summon loop reads the next pointer before the body (and reads
    /// the sentinel's next once more at the end), as the original.
    unsafe extern "C" fn ti2_machival_death_cs_end() {
        count(C_TI2_DEATH_END);
        ls_temples_cb_npc_goto_label(cs!("Machival"), 1);
        ls_temples_cb_party_remove_member(cs!("Jekhar"));
        ls_temples_cb_party_remove_member(cs!("Flece"));
        ls_temples_cb_party_remove_member(cs!("Rosalind"));
        ls_temples_cb_hud_show_message(cs!(""));
        ls_temples_cb_npc_goto_label(cs!("Jekhar#npc"), 2);
        ls_temples_cb_npc_goto_label(cs!("Flece#npc"), 2);
        ls_temples_cb_npc_goto_label(cs!("Rosalind#npc"), 2);
        let sentinel = ls_temples_cb_living_sentinel();
        let mut c = ls_temples_cb_live_next(sentinel);
        let mut next = ls_temples_cb_live_next(c);
        while c != sentinel {
            if !c.is_null() && ls_temples_cb_char_flags(c) & CF_SUMMON != 0 {
                ls_temples_cb_fx_end_owned(ls_temples_cb_char_handle(c), 0);
                ls_temples_cb_char_summon_return_lent_max_hp(c);
                ls_temples_cb_char_deinit(c);
            }
            c = next;
            next = ls_temples_cb_live_next(next);
        }
        ls_temples_cb_set_var(V_LEVEL_ENTRY_POINT, 2);
        ls_templeint2_end2_ready = 1;
        ls_temples_cb_place_party_at_starts();
        camera_on_cur_character();
        ls_temples_cb_camera(CAM_SET_MODE_2);
    }

    /// 0x4ef5d0 ls_templeint2_enter_forge.
    unsafe fn ti2_enter_forge() {
        count(C_TI2_ENTER_FORGE);
        if flag(cs!("mach_killed"))
            && ls_templeint2_end2_ready != 0
            && ls_temples_cb_player_near_navpoint(cs!("$end2trig"), 5.0)
            && ls_templeint2_forge_entered == 0
        {
            ls_temples_cb_party_add_member(cs!("Jekhar"));
            ls_temples_cb_party_add_member(cs!("Flece"));
            ls_temples_cb_party_add_member(cs!("Rosalind"));
            ls_temples_cb_npc_goto_label(cs!("Jekhar#npc"), 1);
            ls_temples_cb_npc_goto_label(cs!("Flece#npc"), 1);
            ls_temples_cb_npc_goto_label(cs!("Rosalind#npc"), 1);
            ls_temples_cb_play_cutscene(cs!("End1-EnterForge"), ti2_enter_forge_cs_end);
            ls_templeint2_forge_entered = 1;
        }
    }

    /// 0x4ef680 ls_templeint2_enter_forge_cs_end.
    unsafe extern "C" fn ti2_enter_forge_cs_end() {
        count(C_TI2_FORGE_END);
        ls_templeint2_forge_entered = 1;
        ls_temples_cb_play_cutscene(cs!("End1-Montage"), rs_ls_temples_goto_credits);
    }

    /// 0x4ef6a0 goto_credits: game sequence state 9.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_goto_credits() {
        count(C_GOTO_CREDITS);
        ls_temples_cb_gameseq_set_state(9);
    }

    /// 0x4ef6b0 ls_templeint2_black_knight_revive (the last match of the walk wins).
    unsafe fn ti2_black_knight_revive() {
        count(C_TI2_REVIVE);
        let mut knight: *mut Character = null_mut();
        let sentinel = ls_temples_cb_inactive_sentinel();
        let mut c = ls_temples_cb_live_next(sentinel);
        while c != sentinel {
            if _strnicmp(ls_temples_cb_char_name_field(c), cs!("Black Knight"), 11) == 0
                && ls_temples_cb_char_is_in_view(c, 1.0)
                && maths::revive_roll(ls_temples_cb_frand(), ls_temples_cb_frametime())
            {
                knight = c;
            }
            c = ls_temples_cb_live_next(c);
        }
        if !knight.is_null() {
            revive(knight);
        }
    }

    /// 0x4ef770 ls_templeint2_use.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_templeint2_use(name: *const c_char) -> c_char {
        count(C_TI2_USE);
        if stricmp_eq(name, cs!("lenele3a")) {
            if flag(cs!("mach_killed")) {
                if ls_templeint2_forge_entered == 0 {
                    ls_temples_cb_party_add_member(cs!("Jekhar"));
                    ls_temples_cb_party_add_member(cs!("Flece"));
                    ls_temples_cb_party_add_member(cs!("Rosalind"));
                    ls_temples_cb_npc_goto_label(cs!("Jekhar#npc"), 1);
                    ls_temples_cb_npc_goto_label(cs!("Flece#npc"), 1);
                    ls_temples_cb_npc_goto_label(cs!("Rosalind#npc"), 1);
                    ls_temples_cb_play_cutscene(cs!("End2-LeaveTemple"), ti2_leave_temple_cs_end);
                    ls_templeint2_forge_entered = 1;
                    return 0;
                }
            } else {
                ls_temples_cb_party_member_say(cs!("Joseph"), ls_temples_cb_xstr(559), 5.0);
            }
        }
        0
    }

    /// 0x4ef830 ls_templeint2_leave_temple_cs_end.
    unsafe extern "C" fn ti2_leave_temple_cs_end() {
        count(C_TI2_LEAVE_END);
        ls_templeint2_forge_entered = 1;
        ls_temples_cb_play_cutscene(cs!("End2-Montage"), rs_ls_temples_goto_credits);
    }

    // =========================================================================================================
    // level_script_lpalaceint02.cpp (LPalaceInt02)
    // =========================================================================================================

    /// 0x4f2450 ls_lpalaceint02_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint02_init() {
        count(C_LP2_INIT);
        set_music(cs!("LPalaceInt02"));
        ls_temples_cb_game_stage_set(0x10);
        if !flag(cs!("got_scrolls")) {
            ls_temples_cb_party_remove_member(cs!("Joseph"));
            ls_temples_cb_party_remove_member(cs!("Flece"));
        }
        ls_temples_cb_trigger_set_exit(cs!("worldmap1"), null());
        if !flag(cs!("sornehan_dead")) {
            ls_temples_cb_trigger_set_script_use(cs!("worldmap1"), null());
        } else {
            ls_temples_cb_npc_set_disabled(cs!("Sornehan"), true);
        }
        if !flag(cs!("galienne_dead")) {
            ls_temples_cb_trigger_set_script_use(cs!("worldmap1"), null());
        } else {
            ls_temples_cb_npc_set_disabled(cs!("Galienne"), true);
        }
        if flag(cs!("bothdead")) {
            ls_lpalaceint02_sgintro_done = 1;
            ls_lpalaceint02_bothdead_done = 1;
        } else {
            ls_lpalaceint02_sgintro_done = 0;
            ls_lpalaceint02_bothdead_done = 0;
        }
    }

    /// 0x4f2550 ls_lpalaceint02_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint02_frame() {
        count(C_LP2_FRAME);
        if ls_lpalaceint02_sgintro_done == 0 && flag(cs!("sgintro")) && game_flags() & GF_CUTSCENE == 0 {
            ls_lpalaceint02_sgintro_done = 1;
            ls_temples_cb_set_var(V_EVENT_ACTIVE, 1);
            let m = ls_temples_cb_music_find_by_name(cs!("Boss"));
            ls_temples_cb_music_play(m, true);
        }
        if ls_lpalaceint02_bothdead_done == 0 && flag(cs!("bothdead")) && game_flags() & GF_CUTSCENE == 0 {
            ls_temples_cb_set_var(V_EVENT_ACTIVE, 0);
            ls_lpalaceint02_bothdead_done = 1;
            ls_temples_cb_music_play(ls_temples_cb_get_var(V_LEVEL_MUSIC), true);
        }
        if !flag(cs!("sgintro")) {
            if ls_temples_cb_npc_near_player(cs!("Sornehan"), 10.0) {
                ls_temples_cb_play_cutscene(cs!("SG-Intro"), lp2_sg_intro_cs_end);
                set_flag(cs!("sgintro"));
            }
        } else {
            if !flag(cs!("sornehan_dead")) && ls_temples_cb_npc_is_dead(cs!("Sornehan")) {
                set_flag(cs!("sornehan_dead"));
            }
            if !flag(cs!("galienne_dead")) && ls_temples_cb_npc_is_dead(cs!("Galienne")) {
                set_flag(cs!("galienne_dead"));
            }
            if !flag(cs!("got_scrolls")) && ls_temples_cb_party_count_item_by_name(cs!("Khosani Scrolls")) != 0 {
                set_flag(cs!("got_scrolls"));
            }
            if !flag(cs!("bothdead"))
                && flag(cs!("sornehan_dead"))
                && flag(cs!("galienne_dead"))
                && flag(cs!("got_scrolls"))
            {
                set_flag(cs!("bothdead"));
                ls_temples_cb_trigger_set_exit(cs!("worldmap1"), null());
            }
        }
    }

    /// 0x4f27a0 ls_lpalaceint02_sg_intro_cs_end.
    unsafe extern "C" fn lp2_sg_intro_cs_end() {
        count(C_LP2_SG_END);
        ls_temples_cb_npc_send_go(cs!("Sornehan"));
        ls_temples_cb_npc_send_go(cs!("Galienne"));
    }

    /// 0x4f27c0 ls_lpalaceint02_leave.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint02_leave() {
        count(C_LP2_LEAVE);
        if ls_temples_cb_game_stage_get() >= 0x11 {
            ls_temples_cb_party_add_member(cs!("Joseph"));
            ls_temples_cb_party_add_member(cs!("Flece"));
        }
    }

    /// 0x4f27f0 ls_lpalaceint02_use.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint02_use(name: *const c_char) -> c_char {
        count(C_LP2_USE);
        if stricmp_eq(name, cs!("worldmap1")) {
            ls_temples_cb_party_member_say(cs!("Jekhar"), ls_temples_cb_xstr(548), 5.0);
        }
        0
    }

    // =========================================================================================================
    // level_script_lpalaceint.cpp (LPalaceInt)
    // =========================================================================================================

    #[inline(always)]
    unsafe fn sneak_timer() -> *mut GameTimer {
        addr_of_mut!(ls_lpalaceint_sneak_timer) as *mut GameTimer
    }
    #[inline(always)]
    unsafe fn frame_timer() -> *mut GameTimer {
        addr_of_mut!(ls_lpalaceint_sneak_frame_timer) as *mut GameTimer
    }
    #[inline(always)]
    unsafe fn sneak_attempts() -> c_int {
        ls_temples_cb_get_int(lvl(), cs!("lpalaceint_int_sneak_attempts"))
    }

    /// 0x4f2ac0 ls_lpalaceint_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint_init() {
        count(C_LP_INIT);
        set_music(cs!("lenele palace sneak"));
        ls_lpalaceint_got_suit_done = 0;
        ls_lpalaceint_sneak_state = 0;
        if stricmp_eq(ls_temples_cb_level_str(S_SCRIPT_NAME), cs!("lpalaceint_v2")) {
            ls_temples_cb_game_stage_set(4);
            if ls_temples_cb_get_flag(LEVEL_LENELE1B, cs!("ivane_unhide_evien")) != 0 {
                ls_temples_cb_npc_set_disabled(cs!("Evien"), true);
            }
            if ls_temples_cb_game_stage_get() >= 5 {
                ls_temples_cb_npc_set_disabled(cs!("Yago"), true);
            } else {
                ls_temples_cb_npc_set_disabled(cs!("Yago#Visit2c"), true);
            }
            if ls_temples_cb_get_flag(LEVEL_IKAEMOSTOPINT, cs!("got_ring_of_stone")) != 0 {
                ls_temples_cb_set_topic_available(cs!("Yago#Visit2c"), cs!("\"We have the Ring of Stone.\""), true);
                ls_temples_cb_set_topic_available(cs!("Queen Galienne"), cs!("\"Yes, in the ruins of Ikaemos.\""), true);
            } else if ls_temples_cb_get_flag(LEVEL_KHOSANILAB, cs!("got_ring_of_fire")) != 0 {
                ls_temples_cb_set_topic_available(cs!("Yago#Visit2c"), cs!("\"We have the Ring of Fire.\""), true);
            }
        } else {
            ls_temples_cb_game_stage_set(1);
            if ls_temples_cb_game_stage_get() >= 2 {
                ls_temples_cb_npc_set_disabled(cs!("Joseph#npc"), true);
                if ls_temples_cb_game_stage_get() >= 4 {
                    ls_temples_cb_trigger_set_exit(cs!("lenele1e"), cs!("lenele1e_v2"));
                    ls_temples_cb_trigger_set_script_use(cs!("lenele1e"), cs!("lenele1e"));
                } else {
                    ls_temples_cb_trigger_set_exit(cs!("lenele1e"), cs!("lenele1e"));
                    ls_temples_cb_trigger_set_script_use(cs!("lenele1e"), cs!("lenele1e_v2"));
                }
                ls_temples_cb_npc_set_disabled(cs!("Yago"), true);
                ls_temples_cb_npc_set_disabled(cs!("King Bellias"), true);
                ls_temples_cb_npc_set_disabled(cs!("Aoqi"), true);
                ls_temples_cb_npc_send_go(cs!("Yago#2"));
            } else {
                if ls_temples_cb_party_remove_member(cs!("Joseph")) {
                    ls_temples_cb_camera(CAM_RESET_DEFAULT);
                }
                ls_temples_cb_trigger_set_script_use(cs!("lenele1e"), cs!("lenele1e"));
                ls_temples_cb_trigger_set_script_use(cs!("lenele1e"), cs!("lenele1e_v2"));
            }
            if ls_temples_cb_game_stage_get() >= 3 {
                ls_temples_cb_npc_set_disabled(cs!("Yago#2"), true);
            }
        }
        ls_lpalaceint_remark_stage = 0;
        ls_temples_cb_timer_invalidate(sneak_timer());
        ls_lpalaceint_yago_meeting_pending = 0;
        ls_lpalaceint_king_audience_pending = 0;
        ls_lpalaceint_talked_to_joe = 0;
    }

    /// 0x4f2ce0 ls_lpalaceint_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint_frame() {
        count(C_LP_FRAME);
        if ls_temples_cb_game_stage_get() >= 4 {
            if ls_lpalaceint_king_audience_pending != 0 && game_flags() & GF_CONVERSATION == 0 {
                ls_temples_cb_party_member_join(cs!("Jekhar"), 8, false, true, -1);
                ls_temples_cb_set_var(V_JEKHAR_JOINED, 1);
                ls_lpalaceint_king_audience_pending = 0;
                ls_temples_cb_play_cutscene(cs!("King-Audience-B"), lp_king_audience_b_cs_end);
            }
            if !flag(cs!("found_jekhar"))
                && flag(cs!("talked_to_yago"))
                && ls_temples_cb_conversation_is_idle()
                && ls_temples_cb_npc_near_player(cs!("King Bellias"), 8.0)
            {
                lp_talk_to_king();
                set_flag(cs!("found_jekhar"));
            }
            if ls_temples_cb_game_stage_get() < 5
                && ls_temples_cb_npc_near_player(cs!("Yago"), 10.0)
                && ls_temples_cb_conversation_is_idle()
                && !flag(cs!("talked_to_yago"))
            {
                ls_temples_cb_npc_talk(cs!("Yago"));
                set_flag(cs!("talked_to_yago"));
            }
            return;
        }
        if flag(cs!("lpalaceint_yago_found")) {
            if game_flags() & GF_CONVERSATION != 0 {
                return;
            }
            if ls_lpalaceint_yago_meeting_pending != 0 {
                ls_temples_cb_play_cutscene(cs!("Meeting-With-Yago"), lp_meeting_with_yago_cs_end);
                ls_lpalaceint_yago_meeting_pending = 0;
            }
            if ls_lpalaceint_talked_to_joe != 0 {
                ls_temples_cb_npc_talk(cs!("Yago#2"));
                ls_temples_cb_npc_set_disabled(cs!("Joseph#npc"), true);
                ls_lpalaceint_talked_to_joe = 0;
            }
            return;
        }
        if game_flags() & GF_CONVERSATION == 0
            && !flag(cs!("found_aoqi"))
            && ls_temples_cb_player_near_navpoint(cs!("$kingtrig"), 3.0)
        {
            set_flag(cs!("found_aoqi"));
            ls_temples_cb_play_cutscene(cs!("King-Meeting-Aoqi"), lp_king_meeting_aoqi_cs_end);
        }
        lp_sneak_frame();
        lp_sneak_remark();
        lp_talked_to_joe();
    }

    /// `ls_lpalaceint_guard_in_group(c, true) || ls_lpalaceint_guard_in_group(c, false)`.
    #[inline(always)]
    unsafe fn lp_any_guard(c: *mut Character) -> bool {
        guard_in_group(c, true) || guard_in_group(c, false)
    }

    /// 0x4f2f00 ls_lpalaceint_sneak_frame.
    unsafe fn lp_sneak_frame() {
        count(C_LP_SNEAK);
        let timer = frame_timer();
        match ls_lpalaceint_sneak_state {
            0 => {
                if !ls_temples_cb_conversation_is_idle() {
                    return;
                }
                if ls_temples_cb_wearing_servant_disguise(ls_temples_cb_cur_character()) {
                    if !flag(cs!("got_suit")) {
                        set_flag(cs!("got_suit"));
                    }
                    if ls_lpalaceint_got_suit_done == 0 {
                        ls_temples_cb_npc_goto_label(cs!("Palace Guard#3rdlvldoor2"), 1);
                        ls_temples_cb_npc_goto_label(cs!("Palace Guard#2stairs"), 1);
                        ls_temples_cb_npc_goto_label(cs!("Palace Guard#3a"), 2);
                        ls_temples_cb_npc_goto_label(cs!("Palace Guard#3b"), 2);
                        ls_temples_cb_npc_goto_label(cs!("Palace Guard#3stairs"), 1);
                        ls_lpalaceint_got_suit_done = 1;
                    }
                    let sentinel = ls_temples_cb_living_sentinel();
                    let mut c = ls_temples_cb_live_next(sentinel);
                    while c != sentinel {
                        if guard_in_group(c, true) {
                            if ls_temples_cb_avoid_spline_in_use(ls_temples_cb_char_handle(c)) {
                                if !ls_temples_cb_guard_sees_player(c, 0.0) {
                                    ls_temples_cb_free_avoid_spline(ls_temples_cb_char_handle(c));
                                    let so = ls_temples_cb_char_script_object(c);
                                    if so >= 0 {
                                        ls_temples_cb_object_resume_index(so);
                                    }
                                }
                            } else if ls_temples_cb_guard_sees_player(c, 0.71) {
                                let r = rand();
                                let text = ls_temples_cb_localize_or_invalid(ls_lpalaceint_guard_servant_lines[(r % 5) as usize]);
                                ls_temples_cb_char_say(c, text, 2.0);
                                ls_temples_cb_alloc_avoid_spline(
                                    ls_temples_cb_char_handle(c),
                                    ls_temples_cb_char_handle(ls_temples_cb_cur_character()),
                                );
                                let so = ls_temples_cb_char_script_object(c);
                                if so >= 0 {
                                    ls_temples_cb_object_suspend(so);
                                }
                            }
                        } else if guard_in_group(c, false) && ls_temples_cb_guard_sees_player(c, 0.71) {
                            let r = rand();
                            let text = ls_temples_cb_localize_or_invalid(ls_lpalaceint_guard_servant_line[(r % 1) as usize]);
                            ls_temples_cb_char_say(c, text, 2.0);
                        }
                        c = ls_temples_cb_live_next(c);
                    }
                    return;
                }
                let sentinel = ls_temples_cb_living_sentinel();
                let mut c = ls_temples_cb_live_next(sentinel);
                while c != sentinel {
                    if lp_any_guard(c) && ls_temples_cb_guard_sees_player(c, 0.71) {
                        break;
                    }
                    c = ls_temples_cb_live_next(c);
                }
                if c == sentinel {
                    return;
                }
                let r = rand();
                let text = ls_temples_cb_localize_or_invalid(ls_lpalaceint_guard_halt_lines[(r % 7) as usize]);
                ls_temples_cb_char_say(c, text, 2.0);
                ls_lpalaceint_caught_counts = (_stricmp(ls_temples_cb_char_get_name(c), cs!("Palace Guard#1a")) != 0) as u8;
                let mut pos = vector3::default();
                ls_temples_cb_char_predict_owner_position(ls_temples_cb_cur_character(), &mut pos, 0.5);
                let layer = ls_temples_cb_char_layer(ls_temples_cb_cur_character());
                ls_temples_cb_char_ai_add_goal9(c, &mut pos, layer, 999999, false);
                ls_temples_cb_disable_player_input();
                ls_temples_cb_timer_invalidate(timer);
                ls_lpalaceint_sneak_state = 1;
            }
            1 => {
                if !ls_temples_cb_timer_valid(timer) {
                    ls_temples_cb_timer_set_timeout(timer, 2000);
                }
                if ls_temples_cb_timer_elapsed(timer) {
                    ls_temples_cb_gr_fade_out(1000);
                    ls_temples_cb_timer_invalidate(timer);
                    ls_lpalaceint_sneak_state = 2;
                }
            }
            2 => {
                if ls_temples_cb_gr_get_fade_level() != 1.0f32 {
                    return;
                }
                if !ls_temples_cb_timer_valid(timer) {
                    ls_temples_cb_timer_set_timeout(timer, 500);
                    ls_temples_cb_char_place_at_party_start(ls_temples_cb_cur_character(), 0);
                    camera_on_cur_character();
                    ls_temples_cb_timer_set_timeout(sneak_timer(), 2000);
                    ls_lpalaceint_remark_stage = 1;
                    let sentinel = ls_temples_cb_living_sentinel();
                    let mut c = ls_temples_cb_live_next(sentinel);
                    while c != sentinel {
                        if lp_any_guard(c)
                            && (sneak_attempts() < 4 || _stricmp(ls_temples_cb_char_get_name(c), cs!("Palace Guard#1a")) != 0)
                        {
                            place_at_navpoint(c, ls_temples_cb_char_start_navpoint(c));
                        }
                        c = ls_temples_cb_live_next(c);
                    }
                }
                if ls_temples_cb_timer_elapsed(timer) {
                    ls_temples_cb_enable_player_input();
                    if ls_lpalaceint_caught_counts != 0 {
                        let n = sneak_attempts();
                        ls_temples_cb_set_int(lvl(), cs!("lpalaceint_int_sneak_attempts"), n + 1);
                    } else {
                        ls_lpalaceint_caught_remark_pending = 1;
                    }
                    if sneak_attempts() == 4 {
                        let i = ls_temples_cb_object_find(cs!("Palace Guard#1a"));
                        if i >= 0 {
                            let c = ls_temples_cb_living_from_handle(ls_temples_cb_object_handle(i));
                            if !c.is_null() {
                                let np = ls_temples_cb_navpoint_find(cs!("$Teleport001"));
                                place_at_navpoint(c, np);
                            }
                        }
                    }
                    ls_temples_cb_gr_fade_in(1000);
                    ls_lpalaceint_sneak_state = 0;
                }
            }
            _ => {}
        }
    }

    /// 0x4f34a0 ls_lpalaceint_guard_in_group: a palace guard (type 4, species 0x22) named in the upper list (4) or
    /// the lower list (7). Reads only (compared in the check build).
    unsafe fn guard_in_group(c: *mut Character, upper: bool) -> bool {
        count(C_LP_GUARD);
        if ls_temples_cb_char_type(c) == LP_GUARD_TYPE && ls_temples_cb_char_species(c) == LP_GUARD_SPECIES {
            let names: *const *const c_char =
                if upper { ls_lpalaceint_upper_guards.as_ptr() } else { ls_lpalaceint_lower_guards.as_ptr() };
            let n = if upper { 4 } else { 7 };
            for i in 0..n {
                if stricmp_eq(ls_temples_cb_char_get_name(c), *names.add(i)) {
                    return true;
                }
            }
        }
        false
    }

    /// The public entry of guard_in_group (the glue's ls_lpalaceint_guard_in_group).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint_guard_in_group(c: *mut Character, upper: bool) -> bool {
        guard_in_group(c, upper)
    }

    /// 0x4f3520 ls_lpalaceint_sneak_remark.
    unsafe fn lp_sneak_remark() {
        count(C_LP_REMARK);
        if !ls_temples_cb_timer_elapsed(sneak_timer()) {
            return;
        }
        if ls_lpalaceint_remark_stage == 1 {
            if ls_lpalaceint_caught_remark_pending != 0 {
                ls_temples_cb_object_say(ls_temples_cb_object_find(cs!("Joseph#npc")), ls_temples_cb_xstr(531), 5.0);
            } else {
                let (id, time) = match sneak_attempts() {
                    1 => (532, 4.0f32),
                    2 => (533, 3.0),
                    3 => (534, 5.0),
                    4 => (535, 5.0),
                    _ => (536, 4.0),
                };
                ls_temples_cb_object_say(ls_temples_cb_object_find(cs!("Joseph#npc")), ls_temples_cb_xstr(id), time);
            }
            ls_lpalaceint_remark_stage = 2;
            ls_temples_cb_timer_set_timeout(sneak_timer(), 5000);
        } else if ls_lpalaceint_remark_stage == 2 {
            if ls_lpalaceint_caught_remark_pending != 0 {
                ls_temples_cb_party_member_say(cs!("Flece"), ls_temples_cb_xstr(537), 5.0);
                ls_lpalaceint_caught_remark_pending = 0;
            } else {
                let (id, time) = match sneak_attempts() {
                    1 => (538, 6.0f32),
                    2 => (539, 5.0),
                    3 => (540, 5.0),
                    4 => (541, 5.0),
                    _ => (542, 3.0),
                };
                ls_temples_cb_party_member_say(cs!("Flece"), ls_temples_cb_xstr(id), time);
            }
            ls_lpalaceint_remark_stage = 0;
            ls_temples_cb_timer_invalidate(sneak_timer());
        }
    }

    /// 0x4f36c0 lsf_lpalaceint_talked_to_joe.
    unsafe fn lp_talked_to_joe() {
        count(C_LP_JOE);
        if !flag(cs!("lpalaceint_talked_to_joe")) && ls_temples_cb_conversation_is_idle() {
            set_flag(cs!("lpalaceint_talked_to_joe"));
            ls_temples_cb_npc_talk(cs!("Joseph#npc"));
        }
    }

    /// 0x4f3710 ls_lpalaceint_king_meeting_aoqi_cs_end.
    unsafe extern "C" fn lp_king_meeting_aoqi_cs_end() {
        count(C_LP_AOQI_END);
        ls_temples_cb_npc_set_disabled(cs!("Aoqi"), true);
        ls_temples_cb_npc_goto_label(cs!("King Bellias"), 1);
    }

    /// 0x4f3730 ls_lpalaceint_meeting_with_yago_cs_end.
    unsafe extern "C" fn lp_meeting_with_yago_cs_end() {
        count(C_LP_YAGO_END);
        ls_temples_cb_party_set_leader(ls_temples_cb_party_add_member(cs!("Joseph")));
        ls_temples_cb_npc_set_disabled(cs!("Yago"), true);
        ls_temples_cb_npc_set_disabled(cs!("Joseph#npc"), true);
        ls_temples_cb_npc_send_go(cs!("Yago#2"));
        ls_temples_cb_set_var(V_LEVEL_ENTRY_POINT, 3);
        ls_temples_cb_place_party_at_starts();
        camera_on_cur_character();
        let i = ls_temples_cb_object_find(cs!("Palace Guard#1a"));
        if i >= 0 {
            let c = ls_temples_cb_living_from_handle(ls_temples_cb_object_handle(i));
            if !c.is_null() {
                let np = ls_temples_cb_navpoint_find(cs!("$npc109"));
                place_at_navpoint(c, np);
            }
        }
        ls_temples_cb_trigger_set_exit(cs!("lenele1e"), null());
        ls_lpalaceint_talked_to_joe = 1;
    }

    /// 0x4f3820 ls_lpalaceint_king_audience_b_cs_end.
    unsafe extern "C" fn lp_king_audience_b_cs_end() {
        count(C_LP_AUDIENCE_END);
        ls_temples_cb_npc_goto_label(cs!("King Bellias"), 1);
        ls_temples_cb_set_var(V_LEVEL_ENTRY_POINT, 3);
        ls_temples_cb_place_party_at_starts();
        camera_on_cur_character();
        set_flag(cs!("found_jekhar"));
    }

    /// 0x4f3880 ls_lpalaceint_talk_to_king.
    unsafe fn lp_talk_to_king() {
        count(C_LP_TALK_KING);
        ls_temples_cb_npc_talk(cs!("King Bellias"));
    }

    /// `sprintf(line, fmt, ...)` into the 80-byte line, counting a line that would not fit (the original overflows).
    unsafe fn note_long(text: *const c_char) {
        if strlen(text) >= 80 {
            count(C_LINE_LONG);
        }
    }

    /// 0x4f3890 ls_lpalaceint_action.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint_action(action: *mut dialogue_action) {
        count(C_LP_ACTION);
        let mut line = [0 as c_char; 80];
        let name = ls_temples_cb_action_name(action);
        if stricmp_eq(name, cs!("StartCutscene")) {
            set_flag(cs!("lpalaceint_yago_found"));
            let t = ls_temples_cb_xstr(543);
            note_long(t);
            sprintf!(line.as_mut_ptr(), cs!("%s"), t);
            ls_temples_cb_dialogue_show_line(line.as_ptr());
            let mut xp: c_int = 500;
            if flag(cs!("got_suit")) {
                xp = 200;
            }
            if sneak_attempts() < 4 {
                xp += (4 - sneak_attempts()) * 50;
            }
            let f = ls_temples_cb_xstr(544);
            note_long(f);
            sprintf!(line.as_mut_ptr(), f, xp);
            ls_temples_cb_dialogue_show_line(line.as_ptr());
            let cur = ls_temples_cb_cur_character();
            if !cur.is_null() {
                ls_temples_cb_char_add_xp(ls_temples_cb_cur_character(), xp, false, false);
            }
            ls_lpalaceint_yago_meeting_pending = 1;
            return;
        }
        if stricmp_eq(name, cs!("GotRing")) {
            set_flag(cs!("got_ring_of_darkness"));
            let t = ls_temples_cb_xstr(545);
            note_long(t);
            sprintf!(line.as_mut_ptr(), cs!("%s"), t);
            ls_temples_cb_dialogue_show_line(line.as_ptr());
            ls_temples_cb_hud_show_message(ls_temples_cb_xstr(546));
            return;
        }
        if stricmp_eq(name, cs!("YagoGo")) {
            ls_temples_cb_npc_send_go(cs!("Yago"));
            return;
        }
        if stricmp_eq(name, cs!("Jekhar")) {
            ls_lpalaceint_king_audience_pending = 1;
        }
    }

    /// 0x4f3a40 ls_lpalaceint_use.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_lpalaceint_use(name: *const c_char) -> c_char {
        count(C_LP_USE);
        if stricmp_eq(name, cs!("lenele1e")) {
            ls_temples_cb_party_member_say(cs!("Flece"), ls_temples_cb_xstr(547), 5.0);
        }
        0
    }

    // =========================================================================================================
    // level_script_temple_inside.cpp (TempleInt)
    // =========================================================================================================

    /// 0x4f5e90 ls_templeint_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_templeint_init() {
        count(C_TI_INIT);
        set_music(cs!("TempleInt"));
        if stricmp_eq(ls_temples_cb_level_str(S_SCRIPT_NAME), cs!("templeint_v2")) {
            ls_temples_cb_game_stage_set(8);
            ls_temples_cb_trigger_set_script_use(cs!("lenele1c"), null());
            ls_temples_cb_party_remove_member(cs!("Jekhar"));
            ls_temples_cb_party_remove_member(cs!("Rosalind"));
            ls_templeint_eavesdrop_pending = 1;
        } else {
            ls_temples_cb_game_stage_set(0);
            if ls_temples_cb_get_flag(LEVEL_LPALACEINT, cs!("got_dagger_quest")) != 0 {
                ls_temples_cb_set_topic_available(cs!("Hierophant"), cs!("\"We seek the Blade of Tarun-Khor.\""), true);
            }
        }
        if flag(cs!("tiger_killed")) {
            ls_templeint_tiger_intro_done = 1;
            ls_templeint_tiger_killed_done = 1;
        } else {
            ls_templeint_tiger_intro_done = 0;
            ls_templeint_tiger_killed_done = 0;
        }
        ls_temples_cb_door_apply_saved_state(cs!("T-Hall-Gate05"), true);
    }

    /// One pending Urath story: play it and clear its flag.
    #[inline(always)]
    unsafe fn ti_story(pending: *mut u8, name: *const c_char) {
        if *pending != 0 {
            ls_temples_cb_play_cutscene(name, ti_urathmyth_cs_end);
            *pending = 0;
        }
    }

    /// 0x4f5f80 ls_templeint_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_templeint_frame() {
        count(C_TI_FRAME);
        if game_flags() & GF_CONVERSATION == 0 {
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth1a), cs!("UrathMyth1a"));
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth1b), cs!("UrathMyth1b"));
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth1c), cs!("UrathMyth1c"));
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth1d), cs!("UrathMyth1d"));
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth2a), cs!("UrathMyth2a"));
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth2b), cs!("UrathMyth2b"));
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth2c), cs!("UrathMyth2c"));
            ti_story(addr_of_mut!(ls_templeint_play_urathmyth2d), cs!("UrathMyth2d"));
        }
        if !stricmp_eq(ls_temples_cb_level_str(S_SCRIPT_NAME), cs!("templeint_v2")) {
            return;
        }
        if ls_templeint_tiger_intro_done == 0 && flag(cs!("tiger_intro_played")) && game_flags() & GF_CUTSCENE == 0 {
            ls_templeint_tiger_intro_done = 1;
            let m = ls_temples_cb_music_find_by_name(cs!("Boss"));
            ls_temples_cb_music_play(m, true);
        }
        if ls_templeint_tiger_killed_done == 0 && flag(cs!("tiger_killed")) && game_flags() & GF_CUTSCENE == 0 {
            ls_templeint_tiger_killed_done = 1;
            ls_temples_cb_music_play(ls_temples_cb_get_var(V_LEVEL_MUSIC), true);
        }
        if ls_templeint_eavesdrop_pending != 0 && !flag(cs!("sornehan_played")) {
            ls_temples_cb_play_cutscene(cs!("Eavesdropping"), ti_eavesdropping_cs_end);
            ls_templeint_eavesdrop_pending = 0;
            set_flag(cs!("sornehan_played"));
        }
        if !flag(cs!("tiger_intro_played")) && ls_temples_cb_player_near_navpoint(cs!("$tigertrigger"), 5.0) {
            ls_temples_cb_play_cutscene(cs!("Tiger-Intro"), ti_tiger_intro_cs_end);
            set_flag(cs!("tiger_intro_played"));
        }
        if !flag(cs!("tiger_dismount_played")) && ls_temples_cb_get_var(V_TIGER_DISMOUNT_REACHED) == 1 {
            ls_temples_cb_play_cutscene(cs!("Tiger-Dismount"), ti_tiger_dismount_cs_end);
            set_flag(cs!("tiger_dismount_played"));
        }
        if !flag(cs!("tiger_killed")) && ls_temples_cb_tiger_rider_hp() <= 0.0f32 {
            ls_temples_cb_play_cutscene(cs!("Tiger-Escape"), ti_tiger_escape_cs_end);
            set_flag(cs!("tiger_killed"));
        }
    }

    /// 0x4f6290 ls_templeint_urathmyth_cs_end.
    unsafe extern "C" fn ti_urathmyth_cs_end() {
        count(C_TI_MYTH_END);
        ls_temples_cb_npc_goto_label(cs!("Hierophant"), 1);
        ls_temples_cb_npc_talk(cs!("Hierophant"));
    }

    /// 0x4f62b0 ls_templeint_tiger_intro_cs_end.
    unsafe extern "C" fn ti_tiger_intro_cs_end() {
        count(C_TI_TIGER_INTRO_END);
        ls_temples_cb_set_var(V_TIGER_COMBAT, 1);
        ls_temples_cb_set_var(V_EVENT_ACTIVE, 1);
    }

    /// 0x4f62c0 ls_templeint_tiger_dismount_cs_end.
    unsafe extern "C" fn ti_tiger_dismount_cs_end() {
        count(C_TI_DISMOUNT_END);
        ls_temples_cb_set_var(V_TIGER_STAGE_TRIGGER, 1);
    }

    /// 0x4f62d0 ls_templeint_tiger_escape_cs_end.
    unsafe extern "C" fn ti_tiger_escape_cs_end() {
        count(C_TI_ESCAPE_END);
        if !flag(cs!("act2_done")) {
            ls_temples_cb_npc_set_disabled(cs!("Tiger Rider"), true);
            ls_temples_cb_npc_set_disabled(cs!("WarHorse1#1"), true);
            ls_temples_cb_play_cutscene(cs!("Act2-Outro"), ti_act2_outro_cs_end);
            set_flag(cs!("act2_done"));
            ls_temples_cb_set_var(V_EVENT_ACTIVE, 0);
        }
    }

    /// 0x4f6340 ls_templeint_act2_outro_cs_end.
    unsafe extern "C" fn ti_act2_outro_cs_end() {
        count(C_TI_OUTRO_END);
        strcpy(ls_temples_cb_level_str(S_PREV_FILENAME), ls_temples_cb_level_str(S_FILENAME));
        strcpy(ls_temples_cb_level_str(S_FILENAME), cs!("eleh"));
        strcpy(ls_temples_cb_level_str(S_SCRIPT_NAME), cs!("eleh"));
        ls_temples_cb_set_var(V_LEVEL_ENTRY_POINT, 1);
        ls_temples_cb_eleh_strip_party_gear(true);
        ls_temples_cb_party_remove_member(cs!("Joseph"));
        let sentinel = ls_temples_cb_party_sentinel();
        let mut p = ls_temples_cb_player_next(sentinel);
        while p != sentinel {
            printf!(cs!("Switching char.\n"));
            ls_temples_cb_party_set_leader(p);
            let c = ls_temples_cb_living_from_handle(ls_temples_cb_player_handle(p));
            if !c.is_null() {
                revive(c);
                ls_temples_cb_char_set_ai_active(c, 1);
                let f = ls_temples_cb_char_ai_flags(c);
                ls_temples_cb_char_set_ai_flags(c, (f & !0x42) | AI_FLAG_PLAYER_CONTROL);
                let cf = ls_temples_cb_char_flags(c);
                ls_temples_cb_char_set_flags(c, cf & !0x20);
            } else {
                printf!(cs!("No character!\n"));
            }
            p = ls_temples_cb_player_next(p);
        }
        ls_temples_cb_gameseq_set_state(4);
    }

    /// 0x4f64b0 ls_templeint_eavesdropping_cs_end ("Heirophant": the binary's spelling).
    unsafe extern "C" fn ti_eavesdropping_cs_end() {
        count(C_TI_EAVES_END);
        ls_temples_cb_npc_set_disabled(cs!("Heirophant"), true);
        ls_temples_cb_npc_set_disabled(cs!("Sornehan"), true);
        ls_temples_cb_npc_set_disabled(cs!("Pijian"), true);
        ls_temples_cb_npc_set_disabled(cs!("Sornehan's Knight"), true);
    }

    /// 0x4f64f0 ls_templeint_action (the literal is _stricmp's first argument). Writes only the eight story bools
    /// (compared in the check build).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_templeint_action(action: *mut dialogue_action) {
        count(C_TI_ACTION);
        let name = ls_temples_cb_action_name(action);
        if stricmp_eq(cs!("WindowCutscene1"), name) {
            ls_templeint_play_urathmyth1a = 1;
        } else if stricmp_eq(cs!("WindowCutscene2"), name) {
            ls_templeint_play_urathmyth1b = 1;
        } else if stricmp_eq(cs!("WindowCutscene3"), name) {
            ls_templeint_play_urathmyth1c = 1;
        } else if stricmp_eq(cs!("WindowCutscene4"), name) {
            ls_templeint_play_urathmyth1d = 1;
        } else if stricmp_eq(cs!("MosaicCutscene1"), name) {
            ls_templeint_play_urathmyth2a = 1;
        } else if stricmp_eq(cs!("MosaicCutscene2"), name) {
            ls_templeint_play_urathmyth2b = 1;
        } else if stricmp_eq(cs!("MosaicCutscene3"), name) {
            ls_templeint_play_urathmyth2c = 1;
        } else if stricmp_eq(cs!("MosaicCutscene4"), name) {
            ls_templeint_play_urathmyth2d = 1;
        }
    }

    /// 0x4f65e0 ls_templeint_use.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ls_temples_templeint_use(name: *const c_char) -> c_char {
        count(C_TI_USE);
        if stricmp_eq(name, cs!("lenele1c")) {
            ls_temples_cb_party_member_say(cs!("Joseph"), ls_temples_cb_xstr(558), 5.0);
        }
        0
    }
}
