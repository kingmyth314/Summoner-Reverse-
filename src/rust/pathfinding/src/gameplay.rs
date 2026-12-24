//! Round 4 of the parallel Rust port (2026-12-15): the game-state unit of Sum.exe (game/gameplay.cpp,
//! 0x437660-0x43a32f: the cheat console commands, the level load and unload, game state 4's enter and leave, party
//! control, the loading screen and the help screen of state 5) and the experience table
//! (game/unnamed_experience_0x489930.cpp, 0x489930-0x489c3f). Notes: src/rust/notes/gameplay.md.
//!
//! Each `rs_gameplay_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), as read in the clang x64 assembly of the units (2026-12-15):
//! - xp_level_up_gains: `++*level` is a 16-bit increment (wraps), the level index the sign-extended short capped at
//!   20 (a negative one indexes before the table, as in the C++); a random gain is
//!   `(float)(int)floor((double)frand() * value + 1.0)` (cvttsd2si: i32::MIN out of range), at least 3; the HP sum is
//!   a float add, the AP sum `(short)(int)((double)*max_ap + gain)`, the fixed AP gain a 16-bit add.
//! - xp_for_level: 32-bit wrapping sums and the `* 5` of a network game; a negative level indexes before the table.
//! - LoadingScreenDraw: `done = (float)((double)(float)step / steps)`, the bar width `(int)((double)w * done)`.
//! - The bool parameters and globals are 0 or 1: tests are byte tests against 0, `X ^= 1` the xor of the byte.
//! - Indexes and pointers the C++ uses without a check are used the same way (wrapping pointer arithmetic), with one
//!   exception: cmd_character with an empty name writes `name[-1]` in the C++ (a byte of its stack frame below the
//!   buffer); the Rust's frame is not the C++'s, so it skips that write and counts it (C_EV_NAME_UNDERRUN).
//!
//! The data stays C++'s, reached by its plain names; records are read through byte offsets (the same numbers are
//! static_asserts in src/decomp/include/engine/rust/gameplay_rust.h). Every call out of the units goes through an
//! `extern "C"` shim `rs_gameplay_cb_*` (src/decomp/modern/rust_gameplay.cpp), except sprintf, strcat, strlen and
//! _stricmp, called in the C runtime directly. Calls between the units' own ported functions are plain Rust calls
//! (counted); every external call of the C++ is made in the same order with the same arguments.
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals
//! and shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the units that is worth a host test.
pub mod maths {
    /// xp_for_level above the table: level 19's value plus 50000 + (i - 20) * 10000 for i = 20..=level (wrapping, as
    /// the C++'s 32-bit adds), times 5 in a network game.
    pub fn xp_above_table(base: i32, level: i32, network: bool) -> i32 {
        let mut xp = base;
        let mut i: i32 = 20;
        while i <= level {
            xp = xp.wrapping_add(50000i32.wrapping_add(i.wrapping_sub(20).wrapping_mul(10000)));
            if i == i32::MAX {
                break;
            }
            i += 1;
        }
        if network {
            xp = xp.wrapping_mul(5);
        }
        xp
    }
    /// A random level-up gain: (float)(int)floor((double)r * value + 1.0), at least 3.0.
    pub fn random_gain(r: f32, value: u8) -> f32 {
        let t = crate::glue::floor_i32((r as f64) * (value as f64) + 1.0);
        let g = t as f32;
        if 3.0f32 > g {
            3.0
        } else {
            g
        }
    }
    /// LoadingScreenDraw's bar fraction: (float)step / steps in double, rounded to float, at most 1.
    pub fn bar_fraction(step: i32, steps: i32) -> f32 {
        let mut done = ((step as f32) as f64 / steps as f64) as f32;
        if done >= 1.0 {
            done = 1.0;
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    #[test]
    fn xp_steps() {
        assert_eq!(xp_above_table(100, 19, false), 100);
        assert_eq!(xp_above_table(100, 20, false), 50100);
        assert_eq!(xp_above_table(100, 21, false), 50100 + 60000);
        assert_eq!(xp_above_table(100, 21, true), (50100 + 60000) * 5);
        // 32-bit wrap: many levels
        let mut x: i32 = 7;
        for i in 20..=2000i32 {
            x = x.wrapping_add(50000 + (i - 20).wrapping_mul(10000));
        }
        assert_eq!(xp_above_table(7, 2000, false), x);
    }
    #[test]
    fn gains() {
        assert_eq!(random_gain(0.0, 10), 3.0);
        assert_eq!(random_gain(0.5, 10), 6.0);
        assert_eq!(random_gain(0.999, 10), 10.0);
        assert_eq!(random_gain(0.15, 10), 3.0);
    }
    #[test]
    fn fraction() {
        assert_eq!(bar_fraction(5, 10), 0.5);
        assert_eq!(bar_fraction(12, 10), 1.0);
        assert!(bar_fraction(0, 0).is_nan());
        assert_eq!(bar_fraction(3, 0), 1.0);
        assert_eq!(bar_fraction(1, 3), (1.0f64 / 3.0) as f32);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use crate::glue::cvtt;
    use core::ffi::{c_char, c_int};
    use core::ptr::{addr_of, addr_of_mut, null, null_mut};

    // ---- The counters (address order; the glue's fn_names follow it) ----
    pub const C_CMD_FULL_PARTY: usize = 0;
    pub const C_CMD_DUMP_SOUND_USAGE: usize = 1;
    pub const C_CMD_ADD_XP: usize = 2;
    pub const C_LOADING_SCREEN_LOAD_BITMAP: usize = 3;
    pub const C_LOADING_SCREEN_DRAW: usize = 4;
    pub const C_LEVEL_LOAD_REPORT: usize = 5;
    pub const C_LEVEL_UNLOAD: usize = 6;
    pub const C_PARTY_LEVEL_RESET: usize = 7;
    pub const C_CMD_GIVE_ALL_ITEMS: usize = 8;
    pub const C_STATE_GAME_ENTER: usize = 9;
    pub const C_LEVEL_LOAD_FILES: usize = 10;
    pub const C_LEVEL_LOAD_LAYERS: usize = 11;
    pub const C_LEVEL_RESTORE_DOORS: usize = 12;
    pub const C_LEVEL_SPAWN_PARTY: usize = 13;
    pub const C_STATE_GAME_LEAVE: usize = 14;
    pub const C_UPDATE_CURSOR: usize = 15;
    pub const C_PARTY_CHECK_ALL_DEAD: usize = 16;
    pub const C_CAMERA_RESET_TO_PLAYER: usize = 17;
    pub const C_COMBAT_MODE_SET: usize = 18;
    pub const C_PARTY_TOGGLE_HOLD: usize = 19;
    pub const C_PARTY_SELECT_MEMBER: usize = 20;
    pub const C_PARTY_TELEPORT_TO: usize = 21;
    pub const C_ITEMS_RESET_FOR_NEW_GAME: usize = 22;
    pub const C_CMD_RENDER_3D_OBSTACLES: usize = 23;
    pub const C_CMD_CHARACTER: usize = 24;
    pub const C_PARTY_MEMBER_JOIN: usize = 25;
    pub const C_CMD_FLECE: usize = 26;
    pub const C_CMD_JEKHAR: usize = 27;
    pub const C_CMD_ROSALIND: usize = 28;
    pub const C_HELP_CONTROLS_WINDOW_DRAW: usize = 29;
    pub const C_HELP_DRAW_PAGE: usize = 30;
    pub const C_STATE_HELP_KEY_HANDLER: usize = 31;
    pub const C_STATE_HELP_ENTER: usize = 32;
    pub const C_STATE_HELP_FRAME: usize = 33;
    pub const C_STATE_HELP_LEAVE: usize = 34;
    pub const C_EXPERIENCE_PARSE_LEVEL: usize = 35;
    pub const C_EXPERIENCE_PARSE_STAT_GAIN: usize = 36;
    pub const C_XP_FOR_LEVEL: usize = 37;
    pub const C_XP_LEVEL_REACHED: usize = 38;
    pub const C_XP_LEVEL_UP_GAINS: usize = 39;
    pub const C_XP_LEVEL_SKILL_CAP: usize = 40;
    pub const C_XP_MAX_LEVEL: usize = 41;
    pub const C_COUNT: usize = 42;
    /// Events after the functions: cmd_character's skipped `name[-1] = 0` (an empty name).
    pub const C_EV_NAME_UNDERRUN: usize = 42;
    pub const C_SLOTS: usize = 43;
    rs_counters!(rs_gameplay_counters, GameplayCounters, C_SLOTS);

    // ---- Offsets (64-bit; gameplay_rust.h asserts them) ----
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_ORIENT: usize = 0x48;
    const CH_HANDLE: usize = 0x90;
    const CH_FLAGS: usize = 0x340;
    const CH_AI_GROUP: usize = 0x348 + 0x1c8;
    const CH_HP: usize = 0x65c;
    const CH_AP: usize = 0x662;
    const CH_SKILL: usize = 0x678;
    const CH_LAYER: usize = 0x6f0;
    const CH_PROP_TAG: usize = 0x790;
    const OBJ_NEXT: usize = 0x8;
    const PL_NEXT: usize = 0;
    const PL_CHAR_INFO: usize = 0x10;
    const PL_HANDLE: usize = 0x14;
    const PL_FLAGS: usize = 0x18;
    const PL_MP_OWNER: usize = 0x20;
    const PL_NUM_PROGRESSION: usize = 0x30;
    const PL_PROGRESSION: usize = 0x38;
    const SP_SIZE: usize = 12;
    const SP_LEVEL: usize = 4;
    const MP_NEXT: usize = 0;
    const MP_FLAGS: usize = 0x18;
    const MP_ID: usize = 0x24;
    const MP_OBJECT: usize = 0x30;
    const MP_CHAR_INFO: usize = 0x38;
    const MP_NAME: usize = 0x40;
    const LOBJ_SIZE: usize = 0x90;
    const LOBJ_FLAGS: usize = 0x10;
    const VIS_SIZE: usize = 0x18;
    const VIS_NAME: usize = 0;
    const VIS_COUNT: usize = 8;
    const VIS_INDICES: usize = 0x10;
    const S3D_NUM_MESHES: usize = 0x38;
    const S3D_MESHES: usize = 0x40;
    const S3D_NUM_VIS: usize = 0x88;
    const S3D_VIS: usize = 0x90;
    const CAM_NUM_SAVED: usize = 0x10;
    const CAM_YAW: usize = 0x190;
    const CAM_ZOOM: usize = 0x194;
    const ITEM_TYPE: usize = 8;
    const ITYPE_FLAGS: usize = 0x98;
    const LSI_SIZE: usize = 0x78;
    const LI_SCRIPT_NAME: usize = 0x20;
    const LI_SESSION_TIME: usize = 0x60;
    const XP_SIZE: usize = 0x18;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_SUMMONLIKE: u32 = 0x2;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_SUMMON: u32 = 0x100;
    const PF_HOLD: u32 = 0x4;
    const OBJ_TYPE_PARTY: i32 = 7;
    const AI_DIRECT_PRIORITY: i32 = 999999;
    const LEVEL_INDEX_WORLDMAP: usize = 4;
    const GF_SINGLE_PLAYER: i32 = 0x1;
    const GF_MULTIPLAYER: i32 = 0x2;
    const GF_ESCAPE_CUTSCENE: i32 = 0x10;
    const GF_CONVERSATION: i32 = 0x100;
    const GF_LEADER_SOUND: i32 = 0x200;
    const GF_SOLO_MODE: i32 = 0x1000;
    const GF_PARTY_DEAD: i32 = 0x40000;
    const ARG_NONE: u32 = 0x01;
    const ARG_STRING: c_int = 0x02;
    const ARG_INT: c_int = 0x08;
    const ARG_TRUE: u32 = 0x40;
    const ARG_FALSE: u32 = 0x80;
    const KEY_ESC: i32 = 0x01;
    const KEY_PAD4: i32 = 0x4b;
    const KEY_PAD6: i32 = 0x4d;
    const KEY_LEFT: i32 = 0xcb;
    const KEY_RIGHT: i32 = 0xcd;
    const GR_CENTER_X: i32 = 0x8000;
    const NUM_HELP_PAGES: i32 = 1;

    extern "C" {
        // the units' data (C++)
        static mut Full_party: u8;
        static mut Dump_sound_usage: u8;
        static mut Give_all_items: u8;
        static mut Render_3d_obstacles: u8;
        static mut loading_bar_size: [[i32; 2]; 3];
        static mut loading_bar_pos: [[i32; 2]; 3];
        static mut loading_screen_bm: i32;
        static mut loading_screen_start_time: i32;
        static mut state_game_load_failed: u8;
        static mut level_load_num_steps: i32;
        static mut level_load_start_time: i32;
        static mut loading_screen_active: u8;
        static mut level_load_time_609fe8: i32;
        static mut level_load_time_s3d: i32;
        static mut level_load_time_s3d_done: i32;
        static mut level_load_time_render: i32;
        static mut level_load_time_render_done: i32;
        static mut level_load_time_surfaces: i32;
        static mut level_load_time_surfaces_done: i32;
        static mut level_load_time_pathfinding: i32;
        static mut level_load_time_pathfinding_done: i32;
        static mut level_load_time_script: i32;
        static mut level_load_time_script_done: i32;
        static mut level_load_time_page_in: i32;
        static mut level_load_time_page_in_done: i32;
        static mut level_load_time_end: i32;
        static mut level_info: [u8; 0];
        static mut level_is_town: u8;
        static mut level_time: f32;
        static mut state_help_return_state: i32;
        static mut state_help_page: i32;
        static mut state_help_active: i32;
        static mut game_camera: [u8; 0];
        static mut help_mouse_controls: [*const c_char; 8];
        static mut help_num_mouse_controls: i32;
        static mut help_keyboard_controls: [*const c_char; 6];
        static mut help_num_keyboard_controls: i32;
        static mut help_camera_controls: [*const c_char; 2];
        static mut help_num_camera_controls: i32;
        static mut help_page_draw_funcs: [Option<unsafe extern "C" fn(c_int)>; 1];
        static mut xp_level_table: [u8; 0];
        // the game's data
        static mut game_flags: i32;
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static mut checking_status_for_command: i32;
        static mut arg_type: u32;
        static mut command_argument_int: i32;
        static mut next_arg: [c_char; 256];
        static mut string_buffer: [c_char; 0];
        static mut resolution_index: i32;
        static mut font_main: i32;
        static mut font_bones_small: i32;
        static mut flece_joined: u8;
        static mut jekhar_joined: u8;
        static mut rosalind_joined: u8;
        static mut obj_active_list: [u8; 0];
        static mut cur_character: *mut u8;
        static mut cur_summon: *mut u8;
        static mut summon_player: *mut u8;
        static mut party_leader: *mut u8;
        static mut party_list: [u8; 0];
        static mut player_list_other: [u8; 0];
        static mut mp_player_list: [u8; 0];
        static mut mp_local_player: *mut u8;
        static mut level_script_table: [u8; 0];
        static mut level_s3d: [u8; 0];
        static mut level_layer_ground: [*mut u8; 20];
        static mut combat_mode: u8;
        static mut hud_target_mode: i32;
        static mut world_hover_portrait_character: *mut u8;
        static mut cursor_walk_bm: i32;
        static mut cursor_target_bm: i32;
        static mut cursor_hover_bm: i32;
        static mut cursor_spot_walkto_bm: i32;
        static mut cur_level_index: i32;
        static mut cursor_visible: u8;
        static mut frame_debug_flag_5fc01e: u8;
        static mut US_open_demo: u8;
        static mut cheat_gold_5fbf19: u8;
        static mut party_gold: i32;
        static mut party_inventory_count: i32;
        static mut Max_skills: u8;
        static mut vector3_zero: [u8; 0];
        static mut identity_matrix: [u8; 0];

        // the C runtime
        fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
        fn strlen(s: *const c_char) -> usize;
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;

        // the shims (modern/rust_gameplay.cpp)
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_console_saves_process_command")] fn rs_gameplay_cb_process_command(types: c_int);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_engine_misc_print_to_console")] fn rs_gameplay_cb_print_to_console(text: *const c_char, flags: c_int);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_living_from_handle")] fn rs_gameplay_cb_living_from_handle(handle: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_player_from_handle")] fn rs_gameplay_cb_player_from_handle(handle: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_records_add_xp")] fn rs_gameplay_cb_add_xp(c: *mut u8, xp: i32, quiet: bool, from_net: bool);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_harm_clear_all_effects")] fn rs_gameplay_cb_clear_all_effects(c: *mut u8);
        fn rs_gameplay_cb_ai_reset_party_member(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_harm_summon_return_lent_max_hp")] fn rs_gameplay_cb_summon_return_lent_max_hp(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_harm_resurrect")] fn rs_gameplay_cb_resurrect(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_harm_get_max_stat")] fn rs_gameplay_cb_get_max_stat(c: *mut u8, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_motion_place_at_party_start")] fn rs_gameplay_cb_place_at_party_start(c: *mut u8, slot: i32);
        fn rs_gameplay_cb_ai_set_combat_mode_goal(c: *mut u8, on: bool, priority: i32);
        fn rs_gameplay_cb_ai_process_goals(c: *mut u8);
        fn rs_gameplay_cb_ai_is_mode(c: *mut u8, mode: i32, sub: i32) -> bool;
        fn rs_gameplay_cb_ai_go_idle(c: *mut u8);
        fn rs_gameplay_cb_ai_reset(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_records_deinit")] fn rs_gameplay_cb_char_deinit(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_motion_find_ground")] fn rs_gameplay_cb_find_ground(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_motion_update_layer")] fn rs_gameplay_cb_update_layer(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_char_records_get_name")] fn rs_gameplay_cb_get_name(c: *mut u8) -> *const c_char;
        fn rs_gameplay_cb_main_character_name() -> *const c_char;
        fn rs_gameplay_cb_obj_deinit(o: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_party_remove_all")] fn rs_gameplay_cb_party_remove_all();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_party_set_leader")] fn rs_gameplay_cb_party_set_leader(p: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_player_make_leader")] fn rs_gameplay_cb_player_make_leader(p: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_player_drop_leader")] fn rs_gameplay_cb_player_drop_leader(p: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_player_is_leader")] fn rs_gameplay_cb_player_is_leader(p: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_player_create")] fn rs_gameplay_cb_player_create(p: *mut u8, pos: *const u8, orient: *const u8, name: *const c_char, leader: bool) -> *mut u8;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_player_alloc_slot")] fn rs_gameplay_cb_player_alloc_slot() -> *mut u8;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_party_sort_by_species")] fn rs_gameplay_cb_party_sort_by_species();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_characterinfo_charinfo_find_by_name")] fn rs_gameplay_cb_charinfo_find_by_name(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ai_group_remove_member")] fn rs_gameplay_cb_ai_group_remove_member(c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ai_group_add_member")] fn rs_gameplay_cb_ai_group_add_member(g: *mut u8, c: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_tables_levels_level_script_read_town_characters")] fn rs_gameplay_cb_level_script_read_town_characters(script: *const c_char, is_town: *mut u8, num_characters: *mut i32, num_models: *mut i32);
        fn rs_gameplay_cb_mp_player_file_load(c: *mut u8, name: *const c_char);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_vfile_file_change_ext")] fn rs_gameplay_cb_file_change_ext(out: *mut c_char, name: *const c_char, ext: *const c_char);
        fn rs_gameplay_cb_xstr_joined() -> *const c_char;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ui_core_hud_show_message")] fn rs_gameplay_cb_hud_show_message(text: *const c_char);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_game_sound_game_play_sound")] fn rs_gameplay_cb_game_play_sound(handle: i32, volume: f32, pan: f32, a: i32, b: i32) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_tcache_flush")] fn rs_gameplay_cb_gr_tcache_flush();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_bitmaps_load")] fn rs_gameplay_cb_bm_load(name: *const c_char, a: i32, b: i32) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_page_in")] fn rs_gameplay_cb_gr_page_in(bm: i32, flags: i32);
        fn rs_gameplay_cb_progress_set_callback(loading_screen: bool, num_steps: i32, abortable: bool) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_mem_time_timer_get")] fn rs_gameplay_cb_timer_get(scale: i32) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_clear")] fn rs_gameplay_cb_gr_clear();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_set_color")] fn rs_gameplay_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
        fn rs_gameplay_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32);
        fn rs_gameplay_cb_gr_set_color_loading_bar();
        fn rs_gameplay_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, z: f32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_flip")] fn rs_gameplay_cb_gr_flip();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_mem_time_FrameDone")] fn rs_gameplay_cb_frame_done();
        #[cfg_attr(feature = "retired_gameplay", link_name = "_Z12snd_do_framev")] fn rs_gameplay_cb_snd_do_frame();
        fn rs_gameplay_cb_multi_do_frame();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_render_scene_levelrender_level_unload")] fn rs_gameplay_cb_levelrender_level_unload();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_path_assets_pathfinding_free_graph")] fn rs_gameplay_cb_pathfinding_free_graph();
        fn rs_gameplay_cb_level_free_s3d();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_effect_mem_effects_release_level_memory")] fn rs_gameplay_cb_effects_release_level_memory();
        fn rs_gameplay_cb_printf_releasing();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_bitmaps_release_from_mark")] fn rs_gameplay_cb_bm_release_from_mark();
        #[cfg_attr(feature = "retired_gameplay", link_name = "_Z17snd_level_releasev")] fn rs_gameplay_cb_snd_level_release();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ls_core_navpoints_reset")] fn rs_gameplay_cb_navpoints_reset();
        fn rs_gameplay_cb_level_load_s3d(name: *const c_char, size: i32) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_render_scene_level_vis_load")] fn rs_gameplay_cb_level_vis_load(name: *const c_char) -> i32;
        fn rs_gameplay_cb_levelrender_level_load();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_tables_game_frame_surfaces_parse_table")] fn rs_gameplay_cb_surfaces_parse_table(name: *const c_char);
        fn rs_gameplay_cb_pathfinding_load_graph(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ui_gadget_progress_update")] fn rs_gameplay_cb_progress_update(flags: i32) -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_characterinfo_characterinfo_alloc_level_buffers")] fn rs_gameplay_cb_characterinfo_alloc_level_buffers();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_preload_effects")] fn rs_gameplay_cb_level_preload_effects();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ls_core_level_script_select")] fn rs_gameplay_cb_level_script_select();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_camera_level_reset")] fn rs_gameplay_cb_camera_level_reset();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_page_in_characters")] fn rs_gameplay_cb_level_page_in_characters();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_goals_doors_get_layer_n")] fn rs_gameplay_cb_lobj_get_layer_n(l: *mut u8, n: i32) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_goals_doors_set_layer_n")] fn rs_gameplay_cb_lobj_set_layer_n(l: *mut u8, n: i32, layer: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_goals_doors_door_find_floor_point")] fn rs_gameplay_cb_door_find_floor_point(l: *mut u8);
        fn rs_gameplay_cb_door_set_open(l: *mut u8, t: f32, a: i32, b: i32);
        fn rs_gameplay_cb_two_stage_get(open: *mut u8, locked: *mut u8, l: *mut u8);
        fn rs_gameplay_cb_two_stage_set(open: bool, locked: bool, l: *mut u8);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_game_misc_gameseq_get_prev_state")] fn rs_gameplay_cb_gameseq_get_prev_state() -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_game_misc_gameseq_get_next_state")] fn rs_gameplay_cb_gameseq_get_next_state() -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_game_misc_gameseq_set_state")] fn rs_gameplay_cb_gameseq_set_state(state: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ai_groups_reset")] fn rs_gameplay_cb_ai_groups_reset();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_party_inventory_clear")] fn rs_gameplay_cb_party_inventory_clear();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_load_cursor_set_type")] fn rs_gameplay_cb_cursor_set_type(bm: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_scene_effects_move_target_set_bitmap")] fn rs_gameplay_cb_move_target_set_bitmap(bm: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_vfile_vfile_raise_access_level")] fn rs_gameplay_cb_vfile_raise_access_level();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_vfile_vfile_lower_access_level")] fn rs_gameplay_cb_vfile_lower_access_level();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_living_entity_level_start")] fn rs_gameplay_cb_living_entity_level_start();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_game_misc_containers_reset")] fn rs_gameplay_cb_containers_reset();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_fx_fx_level_enter")] fn rs_gameplay_cb_fx_level_enter();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_spells_spells_reset_runtime")] fn rs_gameplay_cb_spells_reset_runtime();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ai_groups_restart_timers")] fn rs_gameplay_cb_ai_groups_restart_timers();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_boss_rider_sound_timer_reset")] fn rs_gameplay_cb_boss_rider_sound_timer_reset();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_main_loop_level_load")] fn rs_gameplay_cb_level_load() -> bool;
        fn rs_gameplay_cb_mp_player_disconnected(reason: i32, quit: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_load_input_flush")] fn rs_gameplay_cb_input_flush();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_automap_find_map_corners")] fn rs_gameplay_cb_automap_find_map_corners();
        fn rs_gameplay_cb_pending_load_length() -> i32;
        fn rs_gameplay_cb_load_pending() -> i32;
        fn rs_gameplay_cb_read_automap_labels();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ls_common_level_script_init")] fn rs_gameplay_cb_level_script_init(fresh: bool);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_party_inventory_add_by_name")] fn rs_gameplay_cb_party_inventory_add_by_name(name: *const c_char, count: i32, charges: i32, sort: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_item_create_by_name")] fn rs_gameplay_cb_item_create_by_name(name: *const c_char) -> *mut u8;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_party_inventory_add_item")] fn rs_gameplay_cb_party_inventory_add_item(item: *mut u8, count: i32, sort: i32);
        fn rs_gameplay_cb_set_flag(level: i32, name: *const c_char, value: bool);
        fn rs_gameplay_cb_set_int(level: i32, name: *const c_char, value: i32);
        fn rs_gameplay_cb_inc_visit_count(level: i32);
        fn rs_gameplay_cb_conversation_reset_state();
        fn rs_gameplay_cb_conversation_load_for_level(level: *const c_char, script: *const c_char);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ls_core_level_script_event_flag_clear")] fn rs_gameplay_cb_level_script_event_flag_clear();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_items_level_load")] fn rs_gameplay_cb_items_level_load();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_load_game_pause_count_dec")] fn rs_gameplay_cb_game_pause_count_dec();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_load_game_pause_count_inc")] fn rs_gameplay_cb_game_pause_count_inc();
        fn rs_gameplay_cb_mp_level_start();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_cutscene_play_escape")] fn rs_gameplay_cb_cutscene_play_escape();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ui_core_interface_load_all")] fn rs_gameplay_cb_interface_load_all();
        fn rs_gameplay_cb_mp_set_local_status(status: i32);
        fn rs_gameplay_cb_multi_process_client_status(p: *mut u8, status: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_game_misc_handle_slots_reset")] fn rs_gameplay_cb_handle_slots_reset();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_game_misc_containers_free_all")] fn rs_gameplay_cb_containers_free_all();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_items_level_unload")] fn rs_gameplay_cb_items_level_unload();
        fn rs_gameplay_cb_conversation_db_save_state();
        #[cfg_attr(feature = "retired_gameplay", link_name = "_Z12snd_stop_allv")] fn rs_gameplay_cb_snd_stop_all();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ls_common_level_script_leave")] fn rs_gameplay_cb_level_script_leave();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_party_inventory_zero_count")] fn rs_gameplay_cb_party_inventory_zero_count();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_characterinfo_characterinfo_level_unload")] fn rs_gameplay_cb_characterinfo_level_unload(leaving_game: bool);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_camera_leave_level")] fn rs_gameplay_cb_camera_leave_level();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_load_game_is_paused")] fn rs_gameplay_cb_game_is_paused() -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_level_load_game_unpause")] fn rs_gameplay_cb_game_unpause();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_fx_fx_level_leave")] fn rs_gameplay_cb_fx_level_leave();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ui_core_interface_mouse_over_panel")] fn rs_gameplay_cb_interface_mouse_over_panel() -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_ui_core_interface_get_screen")] fn rs_gameplay_cb_interface_get_screen() -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_render_scene_hover_tint_active")] fn rs_gameplay_cb_hover_tint_active() -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_fade_in")] fn rs_gameplay_cb_gr_fade_in(ms: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_hud_mode_set_5")] fn rs_gameplay_cb_hud_mode_set_5();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_hud_party_dead")] fn rs_gameplay_cb_hud_party_dead();
        fn rs_gameplay_cb_camera_reset_default();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_render_scene_level_set_current_layer")] fn rs_gameplay_cb_level_set_current_layer(layer: i32);
        fn rs_gameplay_cb_camera_set_target(c: *mut u8);
        fn rs_gameplay_cb_camera_resume_follow();
        fn rs_gameplay_cb_camera_sync_yaw_to_target();
        fn rs_gameplay_cb_camera_snap_to_target(a: i32, b: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_console_saves_savegame_build_layout")] fn rs_gameplay_cb_savegame_build_layout();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_item_types_reset_identified")] fn rs_gameplay_cb_item_types_reset_identified();
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_get_font_height")] fn rs_gameplay_cb_gr_get_font_height(font: i32) -> i32;
        fn rs_gameplay_cb_gr_string(x: i32, y: i32, text: *const c_char, font: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_get_string_size")] fn rs_gameplay_cb_gr_get_string_size(w: *mut i32, h: *mut i32, text: *const c_char, len: i32, font: i32);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_gr2d_reset_clip")] fn rs_gameplay_cb_gr_reset_clip();
        fn rs_gameplay_cb_ui_poll_and_process_help(flag: bool);
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_parse_strings_ParseInt")] fn rs_gameplay_cb_tf_parse_int(tf: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_parse_strings_Accept")] fn rs_gameplay_cb_tf_accept(tf: *mut u8, s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_gameplay", link_name = "rs_engine_misc_frand")] fn rs_gameplay_cb_frand() -> f32;
    }
    use crate::glue::cfmt::sprintf;

    // ---- Small helpers ----
    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.wrapping_add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.wrapping_add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    fn cs(s: &'static [u8]) -> *const c_char {
        s.as_ptr() as *const c_char
    }
    unsafe fn sb() -> *mut c_char {
        addr_of_mut!(string_buffer) as *mut c_char
    }
    unsafe fn level_filename() -> *const c_char {
        addr_of!(level_info) as *const c_char
    }
    unsafe fn level_script_name() -> *const c_char {
        (addr_of!(level_info) as *const u8).wrapping_add(LI_SCRIPT_NAME) as *const c_char
    }
    unsafe fn party_head() -> *mut u8 {
        addr_of_mut!(party_list) as *mut u8
    }
    unsafe fn next_of(p: *mut u8) -> *mut u8 {
        rd::<*mut u8>(p, PL_NEXT)
    }
    unsafe fn s3d() -> *mut u8 {
        addr_of_mut!(level_s3d) as *mut u8
    }
    unsafe fn lobj_at(i: i32) -> *mut u8 {
        rd::<*mut u8>(s3d(), S3D_MESHES).wrapping_offset(i as isize * LOBJ_SIZE as isize)
    }
    unsafe fn xp_entry(i: i32) -> *mut u8 {
        (addr_of_mut!(xp_level_table) as *mut u8).wrapping_offset(i as isize * XP_SIZE as isize)
    }

    // The console's bool command macro (cmd_full_party, cmd_dump_sound_usage, cmd_Give_all_items,
    // cmd_render_3d_obstacles).
    unsafe fn bool_command(var: *mut u8, cmd: &'static [u8], name: &'static [u8]) {
        if calling_a_command_function != 0 {
            rs_gameplay_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as c_int); console_stop!();
            if arg_type & ARG_TRUE != 0 {
                *var = 1;
            } else if arg_type & ARG_FALSE != 0 {
                *var = 0;
            } else if arg_type & ARG_NONE != 0 {
                *var ^= 1;
            }
        }
        if doing_help_for_comand != 0 {
            sprintf!(sb(), cs(b"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n\0"), cs(cmd), cs(name));
            rs_gameplay_cb_print_to_console(sb(), 0);
        }
        if checking_status_for_command != 0 {
            let v = if *var != 0 { cs(b"TRUE\0") } else { cs(b"FALSE\0") };
            sprintf!(sb(), cs(b"%s is %s\n\0"), cs(cmd), v);
            rs_gameplay_cb_print_to_console(sb(), 0);
        }
    }

    // ---- 0x437800 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_full_party() {
        count(C_CMD_FULL_PARTY);
        bool_command(addr_of_mut!(Full_party), b"full_party\0", b"Full_party\0");
    }

    // ---- 0x4378f0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_dump_sound_usage() {
        count(C_CMD_DUMP_SOUND_USAGE);
        bool_command(addr_of_mut!(Dump_sound_usage), b"dump_sound_usage\0", b"Dump_sound_usage\0");
    }

    // ---- 0x4379e0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_add_xp() {
        count(C_CMD_ADD_XP);
        if calling_a_command_function != 0 {
            rs_gameplay_cb_process_command(ARG_INT); console_stop!();
            if !cur_character.is_null() {
                rs_gameplay_cb_add_xp(cur_character, command_argument_int, false, false);
            } else {
                rs_gameplay_cb_print_to_console(cs(b"Can't add xp!\0"), 0);
            }
        }
        if doing_help_for_comand != 0 {
            rs_gameplay_cb_print_to_console(cs(b"Usage: add_xp <xp to add>\0"), 0);
        }
    }

    // ---- 0x437c20 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_loading_screen_load_bitmap(_num_models: i32, _unused: i32) {
        count(C_LOADING_SCREEN_LOAD_BITMAP);
        loading_screen_active = 1;
        rs_gameplay_cb_gr_tcache_flush();
        if resolution_index == 2 {
            loading_screen_bm = rs_gameplay_cb_bm_load(cs(b"Loading-Bkgrnd1024.tga\0"), -1, -1);
        } else {
            loading_screen_bm = rs_gameplay_cb_bm_load(cs(b"Loading-Bkgrnd640.tga\0"), -1, -1);
        }
        rs_gameplay_cb_gr_page_in(loading_screen_bm, 0);
        rs_gameplay_cb_progress_set_callback(true, level_load_num_steps, false);
        loading_screen_start_time = rs_gameplay_cb_timer_get(1000);
    }

    // ---- 0x437c80 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_loading_screen_draw(step: i32, flags: i32) {
        count(C_LOADING_SCREEN_DRAW);
        loading_screen_draw(step, flags);
    }
    unsafe fn loading_screen_draw(step: i32, flags: i32) {
        if step < 0 || flags != 0 {
            return;
        }
        rs_gameplay_cb_gr_clear();
        if loading_screen_bm != -1 {
            rs_gameplay_cb_gr_set_color(255, 255, 255, 255);
            rs_gameplay_cb_ui_bitmap_scaled(loading_screen_bm, 0, 0);
        }
        let done = maths::bar_fraction(step, level_load_num_steps);
        rs_gameplay_cb_gr_set_color_loading_bar();
        let r = resolution_index as isize;
        let pos = (addr_of!(loading_bar_pos) as *const [i32; 2]).wrapping_offset(r).read();
        let size = (addr_of!(loading_bar_size) as *const [i32; 2]).wrapping_offset(r).read();
        rs_gameplay_cb_gr_rect(pos[0], pos[1], cvtt(size[0] as f64 * done as f64), size[1], 1.0);
        rs_gameplay_cb_gr_flip();
        rs_gameplay_cb_frame_done();
        rs_gameplay_cb_snd_do_frame();
        if game_flags & GF_MULTIPLAYER != 0 {
            rs_gameplay_cb_multi_do_frame();
        }
    }

    // ---- 0x437d70 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_level_load_report() {
        count(C_LEVEL_LOAD_REPORT);
        level_load_report();
    }
    unsafe fn level_load_report() {
        count(C_LOADING_SCREEN_DRAW);
        loading_screen_draw(level_load_num_steps, 0);
        let ms = rs_gameplay_cb_timer_get(1000).wrapping_sub(loading_screen_start_time);
        let real_count = rs_gameplay_cb_progress_set_callback(false, -1, false);
        sprintf!(sb(), cs(b"========== ENDING LOAD OF %s =======\n\0"), level_filename());
        sprintf!(sb(), cs(b"Real count = %d Estimated count = %d\n\0"), real_count, level_load_num_steps);
        sprintf!(sb(), cs(b"Time took: %d\n\0"), ms);
        loading_screen_active = 0;
        loading_screen_bm = -1;
    }

    // ---- 0x437e00 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_level_unload(leaving_game: bool) {
        count(C_LEVEL_UNLOAD);
        level_unload(leaving_game);
    }
    unsafe fn level_unload(leaving_game: bool) {
        rs_gameplay_cb_levelrender_level_unload();
        rs_gameplay_cb_pathfinding_free_graph();
        count(C_PARTY_LEVEL_RESET);
        party_level_reset(leaving_game);
        rs_gameplay_cb_level_free_s3d();
        rs_gameplay_cb_effects_release_level_memory();
        rs_gameplay_cb_printf_releasing();
        rs_gameplay_cb_bm_release_from_mark();
        rs_gameplay_cb_gr_tcache_flush();
        rs_gameplay_cb_snd_level_release();
    }

    // ---- 0x437e50 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_party_level_reset(leaving_game: bool) {
        count(C_PARTY_LEVEL_RESET);
        party_level_reset(leaving_game);
    }
    unsafe fn party_level_reset(leaving_game: bool) {
        let head = addr_of_mut!(obj_active_list) as *mut u8;
        if leaving_game {
            rs_gameplay_cb_party_remove_all();
            flece_joined = 0;
            jekhar_joined = 0;
            rosalind_joined = 0;
            loop {
                let o = rd::<*mut u8>(head, OBJ_NEXT);
                if o == head {
                    break;
                }
                rs_gameplay_cb_obj_deinit(o);
            }
            cur_character = null_mut();
        } else {
            let mut o = rd::<*mut u8>(head, OBJ_NEXT);
            let mut next = rd::<*mut u8>(o, OBJ_NEXT);
            while o != head {
                let mut c = rs_gameplay_cb_living_from_handle(rd::<i32>(o, CH_HANDLE));
                let mut skip = false;
                if rd::<i32>(o, CH_TYPE) == OBJ_TYPE_PARTY {
                    c = rs_gameplay_cb_living_from_handle(rd::<i32>(o, CH_HANDLE));
                    rs_gameplay_cb_clear_all_effects(c);
                    if rd::<u32>(c, CH_FLAGS) & CF_SUMMON == 0 {
                        rs_gameplay_cb_ai_reset_party_member(c);
                        skip = true;
                    }
                }
                if !skip {
                    if !c.is_null() && rd::<u32>(c, CH_FLAGS) & CF_SUMMON != 0 {
                        if game_flags & GF_MULTIPLAYER != 0 && c == cur_character {
                            rs_gameplay_cb_party_set_leader(rd::<*mut u8>(mp_local_player, MP_OBJECT));
                        }
                        rs_gameplay_cb_summon_return_lent_max_hp(c);
                    }
                    rs_gameplay_cb_obj_deinit(o);
                }
                o = next;
                next = rd::<*mut u8>(next, OBJ_NEXT);
            }

            let mut is_town: u8 = 0;
            let mut num_characters: i32 = 0;
            let mut num_models: i32 = 0;
            rs_gameplay_cb_level_script_read_town_characters(level_script_name(), &mut is_town, &mut num_characters, &mut num_models);
            if is_town == 0 {
                let wm = rd::<*const c_char>(addr_of!(level_script_table) as *const u8, LEVEL_INDEX_WORLDMAP * LSI_SIZE);
                if _stricmp(level_filename(), wm) == 0 {
                    is_town = 1;
                }
            }
            if is_town != 0 {
                let ph = party_head();
                let mut p = next_of(ph);
                while p != ph {
                    let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                    if rd::<u32>(c, CH_FLAGS) & CF_DEAD != 0 {
                        rs_gameplay_cb_resurrect(c);
                    }
                    wr::<f32>(c, CH_HP, rs_gameplay_cb_get_max_stat(c, 0) as f32);
                    wr::<i16>(c, CH_AP, rs_gameplay_cb_get_max_stat(c, 1) as i16);
                    wr::<u32>(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) & !(CF_SUMMONLIKE | 0x400));
                    rs_gameplay_cb_clear_all_effects(c);
                    p = next_of(p);
                }
            }
        }
        cur_summon = null_mut();
        summon_player = null_mut();
    }

    // ---- 0x438070 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_give_all_items() {
        count(C_CMD_GIVE_ALL_ITEMS);
        bool_command(addr_of_mut!(Give_all_items), b"Give_all_items\0", b"Give_all_items\0");
    }

    // ---- 0x438130 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_state_game_enter() {
        count(C_STATE_GAME_ENTER);
        state_game_load_failed = 0;
        let new_game: bool;
        match rs_gameplay_cb_gameseq_get_prev_state() {
            2 | 14 => {
                new_game = true;
                rs_gameplay_cb_ai_groups_reset();
                rs_gameplay_cb_party_inventory_clear();
                level_time = 0.0;
            }
            5 | 6 => return,
            _ => new_game = false,
        }
        cursor_visible = 0;
        rs_gameplay_cb_cursor_set_type(cursor_walk_bm);
        rs_gameplay_cb_move_target_set_bitmap(cursor_spot_walkto_bm);
        rs_gameplay_cb_vfile_raise_access_level();
        rs_gameplay_cb_living_entity_level_start();
        rs_gameplay_cb_containers_reset();
        rs_gameplay_cb_fx_level_enter();
        rs_gameplay_cb_spells_reset_runtime();
        rs_gameplay_cb_ai_groups_restart_timers();
        rs_gameplay_cb_boss_rider_sound_timer_reset();
        if !rs_gameplay_cb_level_load() {
            if game_flags & GF_MULTIPLAYER != 0 {
                rs_gameplay_cb_mp_player_disconnected(4, 0);
            } else {
                rs_gameplay_cb_gameseq_set_state(1);
            }
            state_game_load_failed = 1;
            rs_gameplay_cb_vfile_lower_access_level();
            rs_gameplay_cb_input_flush();
            return;
        }
        rs_gameplay_cb_automap_find_map_corners();
        wr::<f32>(addr_of_mut!(level_info) as *mut u8, LI_SESSION_TIME, 0.0);
        combat_mode = 0;
        let mut loaded_save = false;
        if rs_gameplay_cb_pending_load_length() != 0 {
            if rs_gameplay_cb_load_pending() == 0 {
                rs_gameplay_cb_gameseq_set_state(1);
                state_game_load_failed = 1;
                rs_gameplay_cb_vfile_lower_access_level();
                rs_gameplay_cb_input_flush();
                return;
            }
            loaded_save = true;
        } else {
            rs_gameplay_cb_read_automap_labels();
        }
        rs_gameplay_cb_level_script_init(!loaded_save);
        if !loaded_save {
            if game_flags & GF_MULTIPLAYER != 0 {
                let mh = addr_of_mut!(mp_player_list) as *mut u8;
                let mut p = rd::<*mut u8>(mh, MP_NEXT);
                while p != mh {
                    let c = rs_gameplay_cb_living_from_handle(rd::<i32>(rd::<*mut u8>(p, MP_OBJECT), PL_HANDLE));
                    rs_gameplay_cb_place_at_party_start(c, rd::<i32>(p, MP_ID));
                    p = rd::<*mut u8>(p, MP_NEXT);
                }
            } else {
                let mut slot: i32 = 0;
                let ph = party_head();
                let mut p = next_of(ph);
                while p != ph {
                    let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                    rs_gameplay_cb_place_at_party_start(c, slot);
                    slot = slot.wrapping_add(1);
                    p = next_of(p);
                }
            }
            if game_flags & GF_SINGLE_PLAYER != 0 && party_inventory_count <= 0 {
                rs_gameplay_cb_party_inventory_add_by_name(cs(b"Health Tonic\0"), 3, -1, 1);
                if cheat_gold_5fbf19 != 0 {
                    party_gold = 9999900;
                }
            }
        }
        if US_open_demo != 0 {
            party_gold = 100;
            let add = |name: &'static [u8]| {
                let item = rs_gameplay_cb_item_create_by_name(cs(name));
                rs_gameplay_cb_party_inventory_add_item(item, 1, 1);
                item
            };
            add(b"katana\0");
            add(b"wakasashi\0");
            let item = add(b"icy dagger\0");
            identify(item);
            let item = add(b"sword of spirits\0");
            identify(item);
            add(b"heavy boots\0");
            add(b"steel gauntlets\0");
            add(b"studded boots\0");
            add(b"studded leather\0");
            add(b"studded pants\0");
            add(b"Ring of Fire\0");
            add(b"Ring of Darkness\0");
            rs_gameplay_cb_set_flag(0x18, cs(b"got_ring_of_darkness\0"), true);
            rs_gameplay_cb_set_int(4, cs(b"fire_ring_xp\0"), 80000);
        }
        rs_gameplay_cb_conversation_reset_state();
        if cur_level_index != -1 {
            rs_gameplay_cb_conversation_load_for_level(level_filename(), level_script_name());
        }
        rs_gameplay_cb_level_script_event_flag_clear();
        rs_gameplay_cb_items_level_load();
        if !loaded_save && !cur_character.is_null() {
            count(C_CAMERA_RESET_TO_PLAYER);
            camera_reset_to_player(new_game);
        }
        rs_gameplay_cb_game_pause_count_dec();
        if game_flags & GF_MULTIPLAYER != 0 {
            rs_gameplay_cb_mp_level_start();
        }
        if game_flags & GF_ESCAPE_CUTSCENE != 0 {
            rs_gameplay_cb_cutscene_play_escape();
        }
        rs_gameplay_cb_player_make_leader(party_leader);
        rs_gameplay_cb_vfile_lower_access_level();
        rs_gameplay_cb_input_flush();
        game_flags = (game_flags & !GF_PARTY_DEAD) | GF_LEADER_SOUND;
        if !loaded_save && cur_level_index != -1 {
            rs_gameplay_cb_inc_visit_count(cur_level_index);
        }
        rs_gameplay_cb_interface_load_all();
        count(C_LEVEL_LOAD_REPORT);
        level_load_report();
        if game_flags & GF_MULTIPLAYER != 0 {
            rs_gameplay_cb_mp_set_local_status(5);
            if game_flags & GF_MULTIPLAYER != 0 && !mp_local_player.is_null() && rd::<u32>(mp_local_player, MP_FLAGS) & 1 == 0 {
                rs_gameplay_cb_multi_process_client_status(mp_local_player, 1);
            }
        }
    }
    /// `item->type->flags &= ~ITF_NOT_IDENTIFIED` (a 16-bit and).
    unsafe fn identify(item: *mut u8) {
        let t = rd::<*mut u8>(item, ITEM_TYPE);
        wr::<u16>(t, ITYPE_FLAGS, rd::<u16>(t, ITYPE_FLAGS) & !1u16);
    }

    // ---- 0x4386c0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_level_load_files() -> bool {
        count(C_LEVEL_LOAD_FILES);
        let mut filename = [0 as c_char; 64];
        level_load_start_time = rs_gameplay_cb_timer_get(1000);
        rs_gameplay_cb_navpoints_reset();
        level_load_time_609fe8 = 0;
        rs_gameplay_cb_file_change_ext(filename.as_mut_ptr(), level_filename(), cs(b".s3d\0"));
        level_load_time_s3d = rs_gameplay_cb_timer_get(1000);
        if rs_gameplay_cb_level_load_s3d(filename.as_ptr(), 0x2d000) != 0 {
            return false;
        }
        if rs_gameplay_cb_level_vis_load(level_filename()) != 0 {
            return false;
        }
        count(C_LEVEL_LOAD_LAYERS);
        level_load_layers();
        level_load_time_s3d_done = rs_gameplay_cb_timer_get(1000);
        level_load_time_render = rs_gameplay_cb_timer_get(1000);
        rs_gameplay_cb_levelrender_level_load();
        wr::<u32>(addr_of_mut!(game_camera) as *mut u8, CAM_NUM_SAVED, 0);
        level_load_time_render_done = rs_gameplay_cb_timer_get(1000);
        level_load_time_surfaces = rs_gameplay_cb_timer_get(1000);
        rs_gameplay_cb_surfaces_parse_table(level_filename());
        level_load_time_surfaces_done = rs_gameplay_cb_timer_get(1000);
        level_load_time_pathfinding = rs_gameplay_cb_timer_get(1000);
        if rs_gameplay_cb_pathfinding_load_graph(level_filename()) != 0 {
            return false;
        }
        level_load_time_pathfinding_done = rs_gameplay_cb_timer_get(1000);
        if rs_gameplay_cb_progress_update(0) {
            return false;
        }
        rs_gameplay_cb_characterinfo_alloc_level_buffers();
        count(C_LEVEL_SPAWN_PARTY);
        level_spawn_party();
        rs_gameplay_cb_level_preload_effects();
        level_load_time_script = rs_gameplay_cb_timer_get(1000);
        rs_gameplay_cb_level_script_select();
        level_load_time_script_done = rs_gameplay_cb_timer_get(1000);
        if rs_gameplay_cb_progress_update(0) {
            return false;
        }
        count(C_LEVEL_RESTORE_DOORS);
        level_restore_doors();
        rs_gameplay_cb_camera_level_reset();
        level_load_time_page_in = rs_gameplay_cb_timer_get(1000);
        rs_gameplay_cb_level_page_in_characters();
        level_load_time_page_in_done = rs_gameplay_cb_timer_get(1000);
        level_load_time_end = rs_gameplay_cb_timer_get(1000);
        true
    }

    // ---- 0x438880 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_level_load_layers() {
        count(C_LEVEL_LOAD_LAYERS);
        level_load_layers();
    }
    unsafe fn level_load_layers() {
        let mut name = [0 as c_char; 32];
        let lg = addr_of_mut!(level_layer_ground) as *mut *mut u8;
        for i in 0..20i32 {
            *lg.add(i as usize) = null_mut();
            sprintf!(name.as_mut_ptr(), cs(b"$layer%02d\0"), i + 1);
            let mut j: i32 = 0;
            while j < rd::<i32>(s3d(), S3D_NUM_VIS) {
                let rec = rd::<*mut u8>(s3d(), S3D_VIS).wrapping_offset(j as isize * VIS_SIZE as isize);
                if _stricmp(name.as_ptr(), rd::<*const c_char>(rec, VIS_NAME)) == 0 {
                    *lg.add(i as usize) = rec;
                    break;
                }
                j += 1;
            }
        }
        let mut found = false;
        for i in 0..20i32 {
            let set = *lg.add(i as usize);
            if set.is_null() {
                continue;
            }
            found = true;
            let cnt = rd::<u16>(set, VIS_COUNT) as i32;
            for j in 0..cnt {
                let k = rd::<*const i32>(set, VIS_INDICES).wrapping_offset(j as isize).read();
                let l = lobj_at(k);
                wr::<u32>(l, LOBJ_FLAGS, rd::<u32>(l, LOBJ_FLAGS) | 0x40);
                let layer = rs_gameplay_cb_lobj_get_layer_n(lobj_at(k), 0);
                rs_gameplay_cb_lobj_get_layer_n(lobj_at(k), 1);
                if i != layer {
                    rs_gameplay_cb_lobj_set_layer_n(lobj_at(k), 1, i);
                }
            }
        }
        if !found {
            let n = rd::<i32>(s3d(), S3D_NUM_MESHES);
            for i in 0..n {
                let l = lobj_at(i);
                wr::<u32>(l, LOBJ_FLAGS, rd::<u32>(l, LOBJ_FLAGS) | 0x40);
                rs_gameplay_cb_lobj_set_layer_n(lobj_at(i), 0, 0);
            }
        }
    }

    // ---- 0x4389f0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_level_restore_doors() {
        count(C_LEVEL_RESTORE_DOORS);
        level_restore_doors();
    }
    unsafe fn level_restore_doors() {
        let mut i: i32 = 0;
        while i < rd::<i32>(s3d(), S3D_NUM_MESHES) {
            let l = lobj_at(i);
            if rd::<u32>(l, LOBJ_FLAGS) & 0x100 != 0 {
                rs_gameplay_cb_door_find_floor_point(l);
                if game_flags & GF_MULTIPLAYER != 0 {
                    let mut open: u8 = 0;
                    let mut locked: u8 = 0;
                    rs_gameplay_cb_door_set_open(lobj_at(i), -1.0, 1, 0);
                    rs_gameplay_cb_two_stage_get(&mut open, &mut locked, lobj_at(i));
                    rs_gameplay_cb_two_stage_set(true, true, lobj_at(i));
                }
            }
            i += 1;
        }
    }

    // ---- 0x438a90 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_level_spawn_party() {
        count(C_LEVEL_SPAWN_PARTY);
        level_spawn_party();
    }
    unsafe fn level_spawn_party() {
        let mut plr_name = [0 as c_char; 64];
        let prev = rs_gameplay_cb_gameseq_get_prev_state();
        if game_flags & GF_SINGLE_PLAYER != 0 {
            if prev == 2 && rs_gameplay_cb_pending_load_length() == 0 {
                join(cs(b"Joseph\0"), 1, true, false, -1);
                if _stricmp(level_filename(), cs(b"masad\0")) == 0 {
                    Full_party = 0;
                    return;
                }
                if Full_party != 0 {
                    join(cs(b"Rosalind\0"), 1, false, false, -1);
                    join(cs(b"Jekhar\0"), 1, false, false, -1);
                    join(cs(b"Flece\0"), 1, false, false, -1);
                }
            }
            return;
        }
        let mh = addr_of_mut!(mp_player_list) as *mut u8;
        let mut mp = rd::<*mut u8>(mh, MP_NEXT);
        while mp != mh {
            let c: *mut u8;
            let p: *mut u8;
            if prev == 2 {
                c = join(
                    mp.wrapping_add(MP_NAME) as *const c_char,
                    1,
                    mp == mp_local_player,
                    false,
                    rd::<i32>(mp, MP_CHAR_INFO),
                );
                if c.is_null() {
                    return;
                }
                p = rs_gameplay_cb_player_from_handle(rd::<i32>(c, CH_HANDLE));
                if p.is_null() {
                    return;
                }
                wr::<*mut u8>(p, PL_MP_OWNER, mp);
                wr::<*mut u8>(mp, MP_OBJECT, p);
                if mp == mp_local_player {
                    rs_gameplay_cb_file_change_ext(plr_name.as_mut_ptr(), mp.wrapping_add(MP_NAME) as *const c_char, cs(b".plr\0"));
                    rs_gameplay_cb_mp_player_file_load(c, plr_name.as_ptr());
                    wr::<u32>(mp_local_player, MP_FLAGS, rd::<u32>(mp_local_player, MP_FLAGS) | 4);
                    if Max_skills != 0 {
                        let mut i: i32 = 0;
                        while i < rd::<i32>(p, PL_NUM_PROGRESSION) {
                            let e = rd::<*mut u8>(p, PL_PROGRESSION).wrapping_offset(i as isize * SP_SIZE as isize);
                            let skill = rd::<i32>(e, 0);
                            wr::<u8>(c, (CH_SKILL as isize).wrapping_add(skill as isize) as usize, 100);
                            let e = rd::<*mut u8>(p, PL_PROGRESSION).wrapping_offset(i as isize * SP_SIZE as isize);
                            wr::<i32>(e, SP_LEVEL, 1);
                            i += 1;
                        }
                    }
                }
            } else {
                p = rd::<*mut u8>(mp, MP_OBJECT);
                c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                if p.is_null() || c.is_null() {
                    return;
                }
            }
            wr::<i32>(c, CH_PROP_TAG, 0);
            wr::<u32>(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) | CF_COMBAT_READY);
            mp = rd::<*mut u8>(mp, MP_NEXT);
        }
        combat_mode = 1;
    }

    // ---- 0x438c80 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_state_game_leave() {
        count(C_STATE_GAME_LEAVE);
        rs_gameplay_cb_handle_slots_reset();
        cursor_visible = 0;
        frame_debug_flag_5fc01e = 0;
        let next = rs_gameplay_cb_gameseq_get_next_state();
        if next == 5 || next == 6 {
            return;
        }
        rs_gameplay_cb_containers_free_all();
        rs_gameplay_cb_items_level_unload();
        if state_game_load_failed == 0 {
            rs_gameplay_cb_conversation_db_save_state();
        }
        rs_gameplay_cb_snd_stop_all();
        rs_gameplay_cb_level_script_leave();
        let leaving_game = next != 4;
        count(C_LEVEL_UNLOAD);
        level_unload(leaving_game);
        if leaving_game {
            rs_gameplay_cb_party_inventory_zero_count();
        }
        rs_gameplay_cb_characterinfo_level_unload(leaving_game);
        rs_gameplay_cb_camera_leave_level();
        if game_flags & GF_MULTIPLAYER != 0 {
            if next != 4 && rs_gameplay_cb_game_is_paused() {
                rs_gameplay_cb_game_unpause();
            }
        } else if rs_gameplay_cb_game_is_paused() {
            rs_gameplay_cb_game_unpause();
        }
        if state_game_load_failed == 0 {
            rs_gameplay_cb_game_pause_count_inc();
        }
        rs_gameplay_cb_fx_level_leave();
        game_flags &= !(GF_PARTY_DEAD | GF_LEADER_SOUND | GF_CONVERSATION);
        if game_flags & GF_SOLO_MODE != 0 {
            count(C_PARTY_TOGGLE_HOLD);
            party_toggle_hold();
        }
    }

    // ---- 0x439370 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_update_cursor() {
        count(C_UPDATE_CURSOR);
        if rs_gameplay_cb_interface_mouse_over_panel() {
            match rs_gameplay_cb_interface_get_screen() {
                0 | 3 | 5 | 6 | 19 => {
                    if hud_target_mode == 0 && !world_hover_portrait_character.is_null() {
                        rs_gameplay_cb_cursor_set_type(cursor_target_bm);
                        return;
                    }
                    rs_gameplay_cb_cursor_set_type(cursor_walk_bm);
                    return;
                }
                _ => {
                    rs_gameplay_cb_cursor_set_type(cursor_walk_bm);
                    return;
                }
            }
        }
        if cur_level_index == LEVEL_INDEX_WORLDMAP as i32 {
            rs_gameplay_cb_cursor_set_type(cursor_walk_bm);
            return;
        }
        if hud_target_mode >= 0 && hud_target_mode <= 1 {
            rs_gameplay_cb_cursor_set_type(cursor_target_bm);
            return;
        }
        let mut bm = cursor_walk_bm;
        if rs_gameplay_cb_hover_tint_active() {
            bm = cursor_hover_bm;
        }
        rs_gameplay_cb_cursor_set_type(bm);
    }

    // ---- 0x439450 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_party_check_all_dead() {
        count(C_PARTY_CHECK_ALL_DEAD);
        let mut leader_dead = false;
        let c = rs_gameplay_cb_living_from_handle(rd::<i32>(party_leader, PL_HANDLE));
        if c.is_null() || rd::<u32>(c, CH_FLAGS) & CF_DEAD != 0 {
            leader_dead = true;
        }
        let mut alive: *mut u8 = null_mut();
        let ph = party_head();
        let mut p = next_of(ph);
        while p != ph {
            let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
            if alive.is_null() && !c.is_null() && rd::<u32>(c, CH_FLAGS) & CF_DEAD == 0 {
                alive = p;
            }
            p = next_of(p);
        }
        if !leader_dead {
            return;
        }
        if game_flags & GF_SINGLE_PLAYER != 0 {
            if !alive.is_null() {
                rs_gameplay_cb_gr_fade_in(0);
                count(C_PARTY_SELECT_MEMBER);
                party_select_member(alive);
                return;
            }
            game_flags |= GF_PARTY_DEAD;
            if rs_gameplay_cb_game_is_paused() {
                rs_gameplay_cb_game_unpause();
            }
            rs_gameplay_cb_hud_mode_set_5();
            return;
        }
        rs_gameplay_cb_hud_party_dead();
    }

    // ---- 0x439510 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_camera_reset_to_player(snap: bool) {
        count(C_CAMERA_RESET_TO_PLAYER);
        camera_reset_to_player(snap);
    }
    unsafe fn camera_reset_to_player(snap: bool) {
        if snap {
            let cam = addr_of_mut!(game_camera) as *mut u8;
            wr::<f32>(cam, CAM_YAW, 0.0);
            wr::<f32>(cam, CAM_ZOOM, 1.1);
            rs_gameplay_cb_camera_reset_default();
        }
        rs_gameplay_cb_level_set_current_layer(rd::<i32>(cur_character, CH_LAYER));
        rs_gameplay_cb_camera_set_target(cur_character);
        rs_gameplay_cb_camera_resume_follow();
        rs_gameplay_cb_camera_sync_yaw_to_target();
        rs_gameplay_cb_camera_snap_to_target(1, 1);
    }

    // ---- 0x439580 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_combat_mode_set(on: bool) {
        count(C_COMBAT_MODE_SET);
        if level_is_town != 0 {
            combat_mode = 0;
            return;
        }
        if combat_mode == on as u8 {
            return;
        }
        combat_mode = on as u8;
        if game_flags & GF_SINGLE_PLAYER != 0 {
            let ph = party_head();
            let mut p = next_of(ph);
            while p != ph {
                let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                if !c.is_null() {
                    rs_gameplay_cb_ai_set_combat_mode_goal(c, on, AI_DIRECT_PRIORITY);
                    rs_gameplay_cb_ai_process_goals(c);
                }
                p = next_of(p);
            }
        } else {
            rs_gameplay_cb_ai_set_combat_mode_goal(cur_character, on, AI_DIRECT_PRIORITY);
        }
    }

    // ---- 0x439620 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_party_toggle_hold() -> i32 {
        count(C_PARTY_TOGGLE_HOLD);
        party_toggle_hold()
    }
    unsafe fn party_toggle_hold() -> i32 {
        if level_is_town != 0 {
            game_flags &= !GF_SOLO_MODE;
            return 0;
        }
        game_flags ^= GF_SOLO_MODE;
        let ph = party_head();
        let mut p = next_of(ph);
        while p != ph {
            if game_flags & GF_SOLO_MODE != 0 && !rs_gameplay_cb_player_is_leader(p) {
                wr::<u32>(p, PL_FLAGS, rd::<u32>(p, PL_FLAGS) | PF_HOLD);
                let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                if !c.is_null() && !rs_gameplay_cb_ai_is_mode(c, 6, -1) {
                    rs_gameplay_cb_ai_go_idle(c);
                }
            } else {
                wr::<u32>(p, PL_FLAGS, rd::<u32>(p, PL_FLAGS) & !PF_HOLD);
            }
            p = next_of(p);
        }
        game_flags & GF_SOLO_MODE
    }

    // ---- 0x4396d0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_party_select_member(p: *mut u8) {
        count(C_PARTY_SELECT_MEMBER);
        party_select_member(p);
    }
    unsafe fn party_select_member(p: *mut u8) {
        let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
        if !c.is_null() && rd::<u32>(c, CH_FLAGS) & (CF_DEAD | CF_HIDDEN) == 0 {
            let ph = party_head();
            let mut q = next_of(ph);
            while q != ph {
                rs_gameplay_cb_player_drop_leader(q);
                q = next_of(q);
            }
            rs_gameplay_cb_party_set_leader(p);
            rs_gameplay_cb_game_play_sound(0x23, 1.0, 0.0, 0, 0);
            return;
        }
        rs_gameplay_cb_game_play_sound(0x24, 1.0, 0.0, 0, 0);
    }

    // ---- 0x439750 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_party_teleport_to(pos: *mut u8, layer: i32) {
        count(C_PARTY_TELEPORT_TO);
        let mut p = rd::<[f32; 3]>(pos, 0);
        wr::<[f32; 3]>(cur_character, CH_POS, p);
        wr::<i32>(cur_character, CH_LAYER, layer);
        if game_flags & GF_SINGLE_PLAYER != 0 {
            let ph = party_head();
            let mut pl = next_of(ph);
            while pl != ph {
                let c = rs_gameplay_cb_living_from_handle(rd::<i32>(pl, PL_HANDLE));
                if !c.is_null() && c != cur_character {
                    p[0] = (p[0] as f64 + 0.75) as f32;
                    wr::<[f32; 3]>(c, CH_POS, p);
                    wr::<i32>(c, CH_LAYER, layer);
                }
                pl = next_of(pl);
            }
        }
        count(C_CAMERA_RESET_TO_PLAYER);
        camera_reset_to_player(false);
    }

    // ---- 0x439800 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_items_reset_for_new_game() {
        count(C_ITEMS_RESET_FOR_NEW_GAME);
        rs_gameplay_cb_savegame_build_layout();
        rs_gameplay_cb_item_types_reset_identified();
    }

    // ---- 0x439840 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_render_3d_obstacles() {
        count(C_CMD_RENDER_3D_OBSTACLES);
        bool_command(addr_of_mut!(Render_3d_obstacles), b"render_3d_obstacles\0", b"Render_3d_obstacles\0");
    }

    // ---- 0x439930 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_character() {
        count(C_CMD_CHARACTER);
        let mut name = [0 as c_char; 128];
        if calling_a_command_function != 0 {
            rs_gameplay_cb_process_command(ARG_STRING); console_stop!();
            name[0] = 0;
            while arg_type & ARG_NONE == 0 {
                strcat(name.as_mut_ptr(), addr_of!(next_arg) as *const c_char);
                strcat(name.as_mut_ptr(), cs(b" \0"));
                rs_gameplay_cb_process_command(ARG_STRING | ARG_NONE as c_int); console_stop!();
            }
            let n = strlen(name.as_ptr());
            if n == 0 {
                // The C++ writes name[-1] (its stack frame); not reproducible here: counted (gameplay.md).
                count(C_EV_NAME_UNDERRUN);
            } else {
                *name.as_mut_ptr().add(n - 1) = 0;
            }
            let index = rs_gameplay_cb_charinfo_find_by_name(name.as_ptr());
            if index == -1 {
                sprintf!(sb(), cs(b"Unable to find character %s in character table\n\0"), name.as_ptr());
                rs_gameplay_cb_print_to_console(sb(), 0);
                return;
            }
            let ph = party_head();
            let mut p = next_of(ph);
            while p != ph {
                let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                if !c.is_null() {
                    rs_gameplay_cb_ai_group_remove_member(c);
                }
                p = next_of(p);
            }
            let pos = rd::<[u8; 0xc]>(cur_character, CH_POS);
            let orient = rd::<[u8; 0x24]>(cur_character, CH_ORIENT);
            rs_gameplay_cb_char_deinit(cur_character);
            wr::<i32>(party_leader, PL_CHAR_INFO, index);
            rs_gameplay_cb_player_create(party_leader, pos.as_ptr(), orient.as_ptr(), null(), true);
            rs_gameplay_cb_ai_reset(cur_character);
            rs_gameplay_cb_find_ground(cur_character);
            rs_gameplay_cb_update_layer(cur_character);
            rs_gameplay_cb_camera_set_target(cur_character);
            let mut p = next_of(ph);
            while p != ph {
                if p != party_leader {
                    let g = rd::<*mut u8>(cur_character, CH_AI_GROUP);
                    let c = rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                    rs_gameplay_cb_ai_group_add_member(g, c);
                }
                p = next_of(p);
            }
        }
        if checking_status_for_command != 0 {
            sprintf!(sb(), cs(b"Main character: %s\n\0"), rs_gameplay_cb_main_character_name());
            rs_gameplay_cb_print_to_console(sb(), 0);
        }
        if doing_help_for_comand != 0 {
            rs_gameplay_cb_print_to_console(cs(b"Usage: character <string>\n\0"), 0);
        }
    }

    // ---- 0x439ba0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_party_member_join(
        name: *const c_char,
        level: i32,
        leader: bool,
        place_at_start: bool,
        char_index: i32,
    ) -> *mut u8 {
        join(name, level, leader, place_at_start, char_index)
    }
    unsafe fn join(name: *const c_char, level: i32, leader: bool, place_at_start: bool, mut char_index: i32) -> *mut u8 {
        count(C_PARTY_MEMBER_JOIN);
        let mut text = [0 as c_char; 256];
        let mut known: i32 = 0;
        if rs_gameplay_cb_pending_load_length() != 0 {
            return null_mut();
        }
        if char_index < 0 {
            char_index = rs_gameplay_cb_charinfo_find_by_name(name);
            if char_index < 0 {
                return null_mut();
            }
        }
        if game_flags & GF_SINGLE_PLAYER != 0 {
            for head in [party_head(), addr_of_mut!(player_list_other) as *mut u8] {
                let mut p = next_of(head);
                while p != head {
                    if rd::<i32>(p, PL_CHAR_INFO) == char_index {
                        return rs_gameplay_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                    }
                    p = next_of(p);
                    known = known.wrapping_add(1);
                }
            }
            if known >= 5 {
                return null_mut();
            }
        }
        let slot = rs_gameplay_cb_player_alloc_slot();
        wr::<i32>(slot, PL_CHAR_INFO, char_index);
        if char_index < 0 {
            return null_mut();
        }
        let c = rs_gameplay_cb_player_create(
            slot,
            addr_of!(vector3_zero) as *const u8,
            addr_of!(identity_matrix) as *const u8,
            name,
            leader,
        );
        if c.is_null() {
            return null_mut();
        }
        if leader {
            party_leader = slot;
        }
        if level > 1 {
            count(C_XP_FOR_LEVEL);
            rs_gameplay_cb_add_xp(c, xp_for_level(level), true, false);
        }
        rs_gameplay_cb_ai_reset(c);
        if place_at_start {
            rs_gameplay_cb_place_at_party_start(c, known);
        }
        rs_gameplay_cb_party_sort_by_species();
        let fmt = rs_gameplay_cb_xstr_joined();
        sprintf!(text.as_mut_ptr(), fmt, rs_gameplay_cb_get_name(c));
        rs_gameplay_cb_hud_show_message(text.as_ptr());
        c
    }

    // ---- 0x439d80, 0x439dd0, 0x439e20 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_flece() {
        count(C_CMD_FLECE);
        join(cs(b"Flece\0"), 1, false, true, -1);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_jekhar() {
        count(C_CMD_JEKHAR);
        join(cs(b"Jekhar\0"), 1, false, true, -1);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_cmd_rosalind() {
        count(C_CMD_ROSALIND);
        join(cs(b"Rosalind\0"), 1, false, true, -1);
    }

    // ---- 0x439e80 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_help_controls_window_draw(y: i32) {
        count(C_HELP_CONTROLS_WINDOW_DRAW);
        let mut y = y;
        let mut w: i32 = 0;
        let mut h: i32 = 0;
        let line_h = rs_gameplay_cb_gr_get_font_height(font_main);
        let table = |y: &mut i32, w: &mut i32, h: &mut i32, t: *const *const c_char, n: *const i32| {
            let mut i: i32 = 0;
            while i < *n {
                rs_gameplay_cb_gr_get_string_size(w, h, *t.wrapping_offset(i as isize + 1), -1, font_main);
                rs_gameplay_cb_gr_string(10, *y, *t.wrapping_offset(i as isize), font_main);
                rs_gameplay_cb_gr_string(630i32.wrapping_sub(*w), *y, *t.wrapping_offset(i as isize + 1), font_main);
                *y = y.wrapping_add(line_h.wrapping_add(2));
                i += 2;
            }
        };
        rs_gameplay_cb_gr_string(GR_CENTER_X, y, cs(b"Mouse Controls\0"), font_main);
        y = y.wrapping_add(line_h.wrapping_mul(3) / 2);
        table(&mut y, &mut w, &mut h, addr_of!(help_mouse_controls) as *const *const c_char, addr_of!(help_num_mouse_controls));
        y = y.wrapping_add(line_h.wrapping_mul(3));
        rs_gameplay_cb_gr_string(GR_CENTER_X, y, cs(b"Keyboard Controls\0"), font_main);
        y = y.wrapping_add(line_h.wrapping_mul(2));
        table(&mut y, &mut w, &mut h, addr_of!(help_keyboard_controls) as *const *const c_char, addr_of!(help_num_keyboard_controls));
        y = y.wrapping_add(line_h.wrapping_mul(3));
        rs_gameplay_cb_gr_string(GR_CENTER_X, y, cs(b"Camera Controls\0"), font_main);
        y = y.wrapping_add(line_h.wrapping_mul(2));
        table(&mut y, &mut w, &mut h, addr_of!(help_camera_controls) as *const *const c_char, addr_of!(help_num_camera_controls));
    }

    // ---- 0x43a0a0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_help_draw_page() {
        count(C_HELP_DRAW_PAGE);
        help_draw_page();
    }
    unsafe fn help_draw_page() {
        rs_gameplay_cb_gr_reset_clip();
        rs_gameplay_cb_gr_clear();
        let line_h = rs_gameplay_cb_gr_get_font_height(font_main);
        rs_gameplay_cb_gr_set_color(0, 255, 0, 128);
        rs_gameplay_cb_gr_string(GR_CENTER_X, 20, cs(b"Summoner Help\0"), font_bones_small);
        let y = rs_gameplay_cb_gr_get_font_height(font_bones_small).wrapping_add(line_h).wrapping_add(20);
        sprintf!(sb(), cs(b"Page %d of %d\0"), state_help_page.wrapping_add(1), NUM_HELP_PAGES);
        rs_gameplay_cb_gr_string(GR_CENTER_X, y, sb(), font_main);
        // The table's index is not bounded, as in the C++.
        let f = (addr_of!(help_page_draw_funcs) as *const Option<unsafe extern "C" fn(c_int)>)
            .wrapping_offset(state_help_page as isize)
            .read();
        match f {
            Some(f) => f(76),
            // The C++ calls through a null pointer, an access violation; so does this (a read of address 0).
            None => {
                core::ptr::read_volatile(null::<u8>());
            }
        }
        rs_gameplay_cb_gr_string(GR_CENTER_X, 160i32.wrapping_sub(line_h).wrapping_mul(3), cs(b"ESC to exit this screen\0"), font_main);
    }

    // ---- 0x43a170 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_state_help_key_handler(key: i32) {
        count(C_STATE_HELP_KEY_HANDLER);
        match key {
            KEY_ESC => rs_gameplay_cb_gameseq_set_state(state_help_return_state),
            KEY_PAD4 | KEY_LEFT => {
                state_help_page = state_help_page.wrapping_sub(1);
                if state_help_page < 0 {
                    state_help_page = 0;
                }
            }
            KEY_PAD6 | KEY_RIGHT => {
                state_help_page = state_help_page.wrapping_add(1);
                if state_help_page == NUM_HELP_PAGES {
                    state_help_page = 0;
                }
            }
            _ => {}
        }
    }

    // ---- 0x43a2b0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_state_help_enter() {
        count(C_STATE_HELP_ENTER);
        state_help_page = 0;
        state_help_return_state = rs_gameplay_cb_gameseq_get_prev_state();
        if state_help_return_state == 4 {
            rs_gameplay_cb_game_pause_count_inc();
        }
        state_help_active = 1;
        rs_gameplay_cb_input_flush();
    }

    // ---- 0x43a2e0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_state_help_frame() {
        count(C_STATE_HELP_FRAME);
        cursor_visible = 0;
        count(C_HELP_DRAW_PAGE);
        help_draw_page();
        rs_gameplay_cb_ui_poll_and_process_help(true);
    }

    // ---- 0x43a300 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_state_help_leave() {
        count(C_STATE_HELP_LEAVE);
        state_help_active = 0;
        rs_gameplay_cb_gr_clear();
        rs_gameplay_cb_gr_flip();
        rs_gameplay_cb_gr_clear();
        rs_gameplay_cb_gr_flip();
        if state_help_return_state == 4 {
            rs_gameplay_cb_game_pause_count_dec();
        }
    }

    // ---- 0x4899d0 (the experience unit) ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_experience_parse_level(tf: *mut u8, level: *mut u8) {
        count(C_EXPERIENCE_PARSE_LEVEL);
        wr::<i32>(level, 0, rs_gameplay_cb_tf_parse_int(tf));
        wr::<u8>(level, 4, rs_gameplay_cb_tf_parse_int(tf) as u8);
        wr::<u8>(level, 5, rs_gameplay_cb_tf_parse_int(tf) as u8);
        let mut g = level.wrapping_add(6);
        for _ in 0..4 {
            count(C_EXPERIENCE_PARSE_STAT_GAIN);
            parse_stat_gain(tf, g, g.wrapping_add(2));
            count(C_EXPERIENCE_PARSE_STAT_GAIN);
            parse_stat_gain(tf, g.wrapping_add(1), g.wrapping_add(3));
            g = g.wrapping_add(4);
        }
    }

    // ---- 0x489a30 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_experience_parse_stat_gain(tf: *mut u8, value: *mut u8, random: *mut u8) {
        count(C_EXPERIENCE_PARSE_STAT_GAIN);
        parse_stat_gain(tf, value, random);
    }
    unsafe fn parse_stat_gain(tf: *mut u8, value: *mut u8, random: *mut u8) {
        *random = rs_gameplay_cb_tf_accept(tf, cs(b"D\0")) as u8;
        *value = rs_gameplay_cb_tf_parse_int(tf) as u8;
    }

    // ---- 0x489a60 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_xp_for_level(level: i32) -> i32 {
        count(C_XP_FOR_LEVEL);
        xp_for_level(level)
    }
    unsafe fn xp_for_level(level: i32) -> i32 {
        let network = game_flags & GF_MULTIPLAYER != 0;
        if level < 20 {
            let xp = rd::<i32>(xp_entry(level), 0);
            if network {
                xp.wrapping_mul(5)
            } else {
                xp
            }
        } else {
            maths::xp_above_table(rd::<i32>(xp_entry(19), 0), level, network)
        }
    }

    // ---- 0x489aa0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_xp_level_reached(level: i32, xp: i32) -> bool {
        count(C_XP_LEVEL_REACHED);
        count(C_XP_FOR_LEVEL);
        xp >= xp_for_level(level.wrapping_add(1))
    }

    // ---- 0x489ac0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_xp_level_up_gains(
        species: i32,
        level: *mut i16,
        max_hp: *mut f32,
        max_ap: *mut i16,
        points: *mut i32,
        cap: *mut i32,
    ) {
        count(C_XP_LEVEL_UP_GAINS);
        let l = (*level).wrapping_add(1);
        *level = l;
        let mut i = l as i32;
        if i > 20 {
            i = 20;
        }
        let lv = xp_entry(i);
        *points = rd::<u8>(lv, 4) as i32;
        *cap = rd::<u8>(lv, 5) as i32;
        let g = lv.wrapping_offset(6 + (species as isize) * 4);
        let gain = if rd::<u8>(g, 2) != 0 {
            maths::random_gain(rs_gameplay_cb_frand(), rd::<u8>(g, 0))
        } else {
            rd::<u8>(g, 0) as f32
        };
        *max_hp = (*max_hp as f64 + gain as f64) as f32;
        if rd::<u8>(g, 3) != 0 {
            let gain = maths::random_gain(rs_gameplay_cb_frand(), rd::<u8>(g, 1));
            *max_ap = cvtt(*max_ap as f64 + gain as f64) as i16;
        } else {
            *max_ap = (*max_ap).wrapping_add(rd::<u8>(g, 1) as i16);
        }
    }

    // ---- 0x489bf0 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_xp_level_skill_cap(level: i32) -> f32 {
        count(C_XP_LEVEL_SKILL_CAP);
        if level <= 0 {
            return 1.0;
        }
        if level > 20 {
            return 10.0;
        }
        rd::<u8>(xp_entry(level), 5) as f32
    }

    // ---- 0x489c20 ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_gameplay_xp_max_level() -> i32 {
        count(C_XP_MAX_LEVEL);
        if game_flags & GF_MULTIPLAYER != 0 {
            75
        } else {
            50
        }
    }
}
