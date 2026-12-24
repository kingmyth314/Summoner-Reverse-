//! The C++ side of module ls_world: the units' own globals (by their plain names), the plain C++ globals the scripts
//! read, the 64-bit layouts the Rust mirrors (static_asserts in modern/rust_ls_world.cpp), and the shims
//! `ls_world_cb_*` (modern/rust_ls_world.cpp) for every other access and call.

use core::mem::{offset_of, size_of};

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// navpoint (levelscripts/level_scripts.h): 0x30 bytes, no pointer, so the 64-bit layout is the original's.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct navpoint {
    pub name: [u8; 0x10],
    pub heading: f32,
    pub pos: vector3,
    pub layer: i32,
    pub ground_height: f32,
    pub kind: i32,
    pub level_item: i32,
}

const _: () = {
    assert!(size_of::<navpoint>() == 0x30);
    assert!(offset_of!(navpoint, heading) == 0x10 && offset_of!(navpoint, pos) == 0x14);
    assert!(offset_of!(navpoint, layer) == 0x20);
};

/// Opaque C++ objects (only passed back to the shims).
pub type Character = core::ffi::c_void;
pub type dialogue_action = core::ffi::c_void;
/// A cutscene continuation (`void (*done)()`), NULL allowed (khosanistrng passes 0).
pub type CsDone = Option<unsafe extern "C" fn()>;

pub const GF_CUTSCENE: i32 = 0x20;
pub const GF_CONVERSATION: i32 = 0x100;
/// CF_HIDDEN (engine/objects/living_entity.h), asserted in the glue.
pub const CF_HIDDEN: u32 = 0x8;
/// PHOENIX_F_REBORN (engine/ai/unnamed_phoenix_0x497ac0.h), asserted in the glue.
pub const PHOENIX_F_REBORN: i32 = 0x10;
/// ARG_* (vsdk/os/console.h), asserted in the glue.
pub const ARG_NONE: u32 = 0x01;
pub const ARG_TRUE: u32 = 0x40;
pub const ARG_FALSE: u32 = 0x80;

/// The boss fields the scripts touch (ls_world_cb_boss_get / _set; the glue's switch has the same numbers).
pub const B_SERPENT_COMBAT: i32 = 0;
pub const B_SERPENT_STAGE_TRIGGER: i32 = 1;
pub const B_SERPENT_DISMOUNT_REACHED: i32 = 2;
pub const B_PHOENIX_COMBAT: i32 = 3;
pub const B_PHOENIX_STAGE_TRIGGER: i32 = 4;
pub const B_PHOENIX_DISMOUNT_REACHED: i32 = 5;
pub const B_PHOENIX_FLAGS: i32 = 6;
pub const B_GHOST_COMBAT: i32 = 7;
pub const B_GHOST_DISMOUNT_DONE: i32 = 8;
pub const B_GHOST_DISMOUNT_REQUESTED: i32 = 9;
pub const B_PYRUL_COMBAT: i32 = 10;

/// A NUL-terminated literal as a C string.
macro_rules! c {
    ($s:expr) => {
        concat!($s, "\0").as_ptr()
    };
}
pub(crate) use c;

extern "C" {
    // game/level_script_worldmap.cpp
    pub static mut ls_worldmap1_encounter_levels: [*const u8; 12];
    pub static mut ls_worldmap1_num_encounter_levels: i32;
    pub static mut Random_encounters_enabled: u8;
    pub static mut ls_worldmap1_start: navpoint;
    // game/level_script_rand_forest01.cpp
    pub static mut ls_rand_forest01_serpent_intro_done: u8;
    pub static mut ls_rand_forest01_serpent_killed_done: u8;
    pub static mut ls_rand_forest01_exit_pending: u8;
    // game/level_script_rand_hills01.cpp
    pub static mut ls_rand_hills01_phoenix_intro_done: u8;
    pub static mut ls_rand_hills01_phoenix_killed_done: u8;
    pub static mut ls_rand_hills01_found_khosani: u8;
    // game/level_script_rand_forestnite1.cpp
    pub static mut ls_rand_forestnite1_ghost_intro_done: u8;
    pub static mut ls_rand_forestnite1_ghost_killed_done: u8;
    // game/level_script_khosanilab2.cpp
    pub static mut ls_khosanilab2_pyrulstart_done: u8;
    pub static mut ls_khosanilab2_trapped_pyrul_done: u8;
    // other units' plain globals
    pub static mut navpoints: [navpoint; 750];
    pub static mut navpoint_count: i32;
    pub static mut cur_level_index: i32;
    pub static mut game_flags: i32;
    pub static mut level_music: i32;
    pub static mut level_script_event_active: u8;

    // The shims (modern/rust_ls_world.cpp).
    pub fn ls_world_cb_get_flag(level: i32, name: *const u8) -> i32;
    pub fn ls_world_cb_set_flag(level: i32, name: *const u8, value: bool);
    pub fn ls_world_cb_get_int(level: i32, name: *const u8) -> i32;
    pub fn ls_world_cb_set_int(level: i32, name: *const u8, value: i32);
    pub fn ls_world_cb_get_float(level: i32, name: *const u8) -> f32;
    pub fn ls_world_cb_set_float(level: i32, name: *const u8, value: f32);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_core_game_stage_get")] pub fn ls_world_cb_game_stage_get() -> i32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_core_game_stage_set")] pub fn ls_world_cb_game_stage_set(stage: i32);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_level_trigger_set_exit")] pub fn ls_world_cb_trigger_set_exit(name: *const u8, script: *const u8);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_level_trigger_set_script_use")] pub fn ls_world_cb_trigger_set_script_use(name: *const u8, script: *const u8);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_goals_doors_lobjs_hide_by_prefix")] pub fn ls_world_cb_lobjs_hide_by_prefix(prefix: *const u8);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_game_sound_music_find_by_name")] pub fn ls_world_cb_music_find_by_name(name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_game_sound_music_play")] pub fn ls_world_cb_music_play(index: i32, looped: bool);
    pub fn ls_world_cb_wm_timer_set_timeout(ms: i32);
    pub fn ls_world_cb_wm_timer_elapsed() -> bool;
    pub fn ls_world_cb_cur_character() -> *mut Character;
    pub fn ls_world_cb_living_sentinel() -> *mut Character;
    pub fn ls_world_cb_char_live_next(c: *mut Character) -> *mut Character;
    pub fn ls_world_cb_char_type(c: *mut Character) -> i32;
    pub fn ls_world_cb_char_flags(c: *mut Character) -> u32;
    pub fn ls_world_cb_char_set_flags(c: *mut Character, flags: u32);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_char_motion_set_ai_active")] pub fn ls_world_cb_char_set_ai_active(c: *mut Character, on: i32);
    pub fn ls_world_cb_char_walk_speed(c: *mut Character) -> f32;
    pub fn ls_world_cb_char_run_speed(c: *mut Character) -> f32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_char_motion_set_speed_scale")] pub fn ls_world_cb_char_set_speed_scale(c: *mut Character, speed: f32, now: bool);
    pub fn ls_world_cb_char_pos(c: *mut Character, out: *mut vector3);
    pub fn ls_world_cb_char_layer(c: *mut Character) -> i32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_char_motion_get_698")] pub fn ls_world_cb_char_get_698(c: *mut Character) -> f32;
    pub fn ls_world_cb_char_extract_angles(c: *mut Character, p: *mut f32, b: *mut f32, h: *mut f32);
    pub fn ls_world_cb_char_hp(c: *mut Character) -> f32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_engine_misc_frand")] pub fn ls_world_cb_frand() -> f32;
    pub fn ls_world_cb_ai_paused() -> bool;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ui_core_hud_show_message")] pub fn ls_world_cb_hud_show_message(text: *const u8);
    pub fn ls_world_cb_xstr(id: i32) -> *const u8;
    pub fn ls_world_cb_print(text: *const u8);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_game_misc_gameseq_set_state")] pub fn ls_world_cb_gameseq_set_state(state: i32);
    pub fn ls_world_cb_level_filename() -> *mut u8;
    pub fn ls_world_cb_level_script_name() -> *mut u8;
    pub fn ls_world_cb_level_prev_filename() -> *mut u8;
    pub fn ls_world_cb_set_player_start(slot: i32, nav: *mut navpoint);
    pub fn ls_world_cb_set_level_entry_point(entry: i32);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_party_count_item_by_name")] pub fn ls_world_cb_party_count_item_by_name(name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_npc_set_disabled")] pub fn ls_world_cb_npc_set_disabled(name: *const u8, disabled: bool);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_play_cutscene")] pub fn ls_world_cb_play_cutscene(name: *const u8, done: CsDone);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_goals_doors_door_apply_saved_state")] pub fn ls_world_cb_door_apply_saved_state(name: *const u8, open: bool);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_npc_talk")] pub fn ls_world_cb_npc_talk(name: *const u8);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_npc_near_player")] pub fn ls_world_cb_npc_near_player(name: *const u8, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_check_navpoint")] pub fn ls_world_cb_check_navpoint(index: i32, nav: *const u8, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_object_find")] pub fn ls_world_cb_object_find(name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_player_near_navpoint")] pub fn ls_world_cb_player_near_navpoint(nav: *const u8, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_npc_is_dead")] pub fn ls_world_cb_npc_is_dead(name: *const u8) -> bool;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_npc_drop_loot")] pub fn ls_world_cb_npc_drop_loot(name: *const u8);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ls_common_script_npc_goto_label")] pub fn ls_world_cb_npc_goto_label(name: *const u8, label: i32);
    pub fn ls_world_cb_conv_is_idle() -> bool;
    pub fn ls_world_cb_set_topic_available(speaker: *const u8, topic: *const u8, available: bool);
    pub fn ls_world_cb_boss_get(field: i32) -> i32;
    pub fn ls_world_cb_boss_set(field: i32, value: i32);
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_serpent_get_rider")] pub fn ls_world_cb_serpent_get_rider() -> *mut Character;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_phoenix_find_rider")] pub fn ls_world_cb_phoenix_find_rider() -> *mut Character;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ghost_find_rider")] pub fn ls_world_cb_ghost_find_rider() -> *mut Character;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_ghost_minions_deactivate")] pub fn ls_world_cb_ghost_minions_deactivate();
    pub fn ls_world_cb_action_name(action: *mut dialogue_action) -> *const u8;
    pub fn ls_world_cb_console_calling() -> i32;
    pub fn ls_world_cb_console_help() -> i32;
    pub fn ls_world_cb_console_status() -> i32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_console_saves_process_command")] pub fn ls_world_cb_process_command(arg_types: i32);
    pub fn ls_world_cb_arg_type() -> u32;
    #[cfg_attr(feature = "retired_ls_world", link_name = "rs_engine_misc_print_to_console")] pub fn ls_world_cb_print_to_console(text: *const u8, flags: i32);
    pub fn ls_world_cb_string_buffer() -> *mut u8;
    pub fn ls_world_cb_fixed_build() -> bool;
}

// Short names for the commonest calls.
#[inline(always)]
pub unsafe fn get_flag(level: i32, name: *const u8) -> bool {
    ls_world_cb_get_flag(level, name) != 0
}
#[inline(always)]
pub unsafe fn set_flag(level: i32, name: *const u8, value: bool) {
    ls_world_cb_set_flag(level, name, value)
}
#[inline(always)]
pub unsafe fn stage() -> i32 {
    ls_world_cb_game_stage_get()
}
#[inline(always)]
pub unsafe fn exit(name: *const u8, script: *const u8) {
    ls_world_cb_trigger_set_exit(name, script)
}
#[inline(always)]
pub unsafe fn script_use(name: *const u8, script: *const u8) {
    ls_world_cb_trigger_set_script_use(name, script)
}
#[inline(always)]
pub unsafe fn cli() -> i32 {
    cur_level_index
}
