//! The shared part of the ls_wolong module (src/rust/pathfinding/src/ls_wolong.rs): the counter slots, the opaque
//! C++ types, the globals and shims, and the small helpers the five level files use.

pub use super::maths::vector3;
use core::ffi::{c_char, c_int, c_void};

// ---- The counters (the glue's fn_names follow this order) ------------------------------------------------------
// level_script_wolong.cpp
pub const C_WOLONG_INIT: usize = 0;
pub const C_WOLONG_FRAME: usize = 1;
pub const C_WOLONG_USE: usize = 2;
pub const C_WOLONG_ACTION: usize = 3;
// level_script_wolong2.cpp
pub const C_W2_FIGHT1_WON: usize = 4;
pub const C_W2_FIGHT2_WON: usize = 5;
pub const C_W2_FIGHT3_WON: usize = 6;
pub const C_W2_FIGHT4_WON: usize = 7;
pub const C_W2_REINFORCEMENTS: usize = 8;
pub const C_W2_FORCE_RECRUIT: usize = 9;
pub const C_W2_PIJIAN_INTRO: usize = 10;
pub const C_W2_PIJIAN_DEATH_CS_END: usize = 11;
pub const C_W2_PIJIAN_INTRO_CS_END: usize = 12;
pub const C_W2_FORCE_ALERT: usize = 13;
pub const C_W2_FORCE_ALERT_ACTION: usize = 14;
pub const C_W2_INIT: usize = 15;
pub const C_W2_FRAME: usize = 16;
pub const C_W2_ACTION: usize = 17;
pub const C_W2_USE: usize = 18;
// level_script_wolong_caverns.cpp
pub const C_WC_INIT: usize = 19;
pub const C_WC_UPDATE_TRIGGERS: usize = 20;
pub const C_WC_FRAME: usize = 21;
pub const C_WC_TRAP1_FRAME: usize = 22;
pub const C_WC_TRAP1_FIRE: usize = 23;
pub const C_WC_PTRAP_FRAME: usize = 24;
pub const C_WC_PTRAP_FIRE: usize = 25;
pub const C_WC_DEMILICH: usize = 26;
pub const C_WC_NALI_USED: usize = 27;
pub const C_WC_PLANTS_REMARK: usize = 28;
pub const C_WC_ACTION: usize = 29;
pub const C_WC_USE: usize = 30;
pub const C_WC_TRAP2_FIRE: usize = 31;
// level_script_liangshan.cpp
pub const C_LI_INIT: usize = 32;
pub const C_LI_FRAME: usize = 33;
pub const C_LI_PIT: usize = 34;
pub const C_LI_STONE: usize = 35;
pub const C_LI_VILLAGE: usize = 36;
pub const C_LI_LAIR: usize = 37;
pub const C_LI_SHRINE: usize = 38;
pub const C_LI_GRAVE: usize = 39;
pub const C_LI_NOISE: usize = 40;
pub const C_LI_BONES: usize = 41;
pub const C_LI_WAVE2: usize = 42;
pub const C_LI_WAVE3: usize = 43;
pub const C_LI_WAVE4: usize = 44;
pub const C_LI_FINISHED_QUEST: usize = 45;
pub const C_LI_POISON_CHECK: usize = 46;
pub const C_LI_SERP_PHNX_CS_END: usize = 47;
pub const C_LI_INTRO: usize = 48;
pub const C_LI_ACTION: usize = 49;
pub const C_LI_START_WAVE1: usize = 50;
pub const C_LI_USE: usize = 51;
// level_script_jadetemple.cpp
pub const C_JT_INIT: usize = 52;
pub const C_JT_FRAME: usize = 53;
pub const C_JT_TG_INTRO: usize = 54;
pub const C_JT_TIGER_GHOST_CS_END: usize = 55;
pub const C_JT_TIGER2_DEAD: usize = 56;
pub const C_JT_MUROD_INTRO: usize = 57;
pub const C_JT_MUROD_INTRO_CS_END: usize = 58;
pub const C_JT_MUROD_TRANS_CS_END: usize = 59;
pub const C_JT_MUROD_DEATH_CS_END: usize = 60;
pub const C_JT_FINISH: usize = 61;
pub const C_JT_ACTION: usize = 62;
pub const C_FN_COUNT: usize = 63;
/// Events: a lost-item block that found the item (jadetemple's LoseScales).
pub const C_EV_SCALE_LOST: usize = 63;
/// Events: a spear or mist trap fired with its timer free (the effect and the damage pass ran).
pub const C_EV_TRAP_FIRED: usize = 64;
pub const C_COUNT: usize = 65;


// ---- Opaque C++ objects (only passed back to the shims) --------------------------------------------------------
pub type Character = c_void;
pub type Player = c_void;
pub type navpoint = c_void;
pub type ItemType = c_void;
pub type dialogue_action = c_void;
/// GameTimer (vsdk/os/timestamp.h): one int, -1 = invalid. Only its address is passed to the shims.
#[repr(C)]
pub struct GameTimer {
    pub value: i32,
}

pub const GF_CUTSCENE: i32 = 0x20;
/// GF_CONVERSATION (summoner/summoner.h).
pub const GF_CONVERSATION: i32 = 0x100;
pub const STATUS_CURSE: i32 = 3;
pub const STATUS_POISON: i32 = 11;
pub const STATUS_SLOW: i32 = 13;

pub type Callback = Option<unsafe extern "C" fn()>;

extern "C" {
    // other units' globals
    pub static mut cur_level_index: i32;
    pub static mut game_flags: i32;
    pub static mut level_music: i32;
    pub static mut level_script_event_active: u8;

    // the C runtime
    pub fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    pub fn strlen(s: *const c_char) -> usize;
    pub fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;

    // the shims (modern/rust_ls_wolong.cpp)
    pub fn rs_ls_wolong_cb_xstr(id: i32) -> *const c_char;
    pub fn rs_ls_wolong_cb_get_flag(level: i32, name: *const c_char) -> i32;
    pub fn rs_ls_wolong_cb_set_flag(level: i32, name: *const c_char, value: bool);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_game_sound_music_find_by_name")] pub fn rs_ls_wolong_cb_music_find_by_name(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_game_sound_music_play")] pub fn rs_ls_wolong_cb_music_play(index: i32, looped: bool);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_core_game_stage_set")] pub fn rs_ls_wolong_cb_game_stage_set(stage: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_core_game_stage_get")] pub fn rs_ls_wolong_cb_game_stage_get() -> i32;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_party_remove_member")] pub fn rs_ls_wolong_cb_party_remove_member(name: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_party_add_member")] pub fn rs_ls_wolong_cb_party_add_member(name: *const c_char) -> *mut Player;
    pub fn rs_ls_wolong_cb_player_handle(p: *mut Player) -> i32;
    pub fn rs_ls_wolong_cb_party_first() -> *mut Player;
    pub fn rs_ls_wolong_cb_party_sentinel() -> *mut Player;
    pub fn rs_ls_wolong_cb_player_next(p: *mut Player) -> *mut Player;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_living_from_handle")] pub fn rs_ls_wolong_cb_living_from_handle(handle: i32) -> *mut Character;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_npc_set_disabled")] pub fn rs_ls_wolong_cb_npc_set_disabled(name: *const c_char, disabled: bool);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_npc_goto_label")] pub fn rs_ls_wolong_cb_npc_goto_label(name: *const c_char, label: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_npc_talk")] pub fn rs_ls_wolong_cb_npc_talk(name: *const c_char);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_npc_is_dead")] pub fn rs_ls_wolong_cb_npc_is_dead(name: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_npc_near_player")] pub fn rs_ls_wolong_cb_npc_near_player(name: *const c_char, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_npc_send_go")] pub fn rs_ls_wolong_cb_npc_send_go(name: *const c_char);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_npc_drop_loot")] pub fn rs_ls_wolong_cb_npc_drop_loot(name: *const c_char);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_player_near_navpoint")] pub fn rs_ls_wolong_cb_player_near_navpoint(name: *const c_char, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_check_navpoint")] pub fn rs_ls_wolong_cb_check_navpoint(index: i32, name: *const c_char, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_object_find")] pub fn rs_ls_wolong_cb_object_find(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_object_find_character")] pub fn rs_ls_wolong_cb_object_find_character(name: *const c_char) -> *mut Character;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_party_member_say")] pub fn rs_ls_wolong_cb_party_member_say(name: *const c_char, text: *const c_char, time: f32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_play_cutscene")] pub fn rs_ls_wolong_cb_play_cutscene(name: *const c_char, done: Callback);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_level_trigger_set_exit")] pub fn rs_ls_wolong_cb_trigger_set_exit(name: *const c_char, script: *const c_char);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_level_trigger_set_script_use")] pub fn rs_ls_wolong_cb_trigger_set_script_use(name: *const c_char, script: *const c_char);
    pub fn rs_ls_wolong_cb_set_level_entry_point(entry: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_navpoint_find")] pub fn rs_ls_wolong_cb_navpoint_find(name: *const c_char) -> *mut navpoint;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_char_motion_place_at_marker")] pub fn rs_ls_wolong_cb_place_at_marker(c: *mut Character, nav: *mut navpoint);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_party_count_item_by_name")] pub fn rs_ls_wolong_cb_party_count_item_by_name(name: *const c_char) -> i32;
    pub fn rs_ls_wolong_cb_set_topic_available(speaker: *const c_char, topic: *const c_char, available: bool);
    pub fn rs_ls_wolong_cb_conversation_is_idle() -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ui_core_hud_show_message")] pub fn rs_ls_wolong_cb_hud_show_message(text: *const c_char);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_char_harm_resurrect")] pub fn rs_ls_wolong_cb_resurrect(c: *mut Character);
    pub fn rs_ls_wolong_cb_living_sentinel() -> *mut Character;
    pub fn rs_ls_wolong_cb_living_next(c: *mut Character) -> *mut Character;
    pub fn rs_ls_wolong_cb_character_type(c: *mut Character) -> i32;
    pub fn rs_ls_wolong_cb_character_flags(c: *mut Character) -> u32;
    pub fn rs_ls_wolong_cb_character_pos(c: *mut Character, out: *mut vector3);
    pub fn rs_ls_wolong_cb_character_handle(c: *mut Character) -> i32;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_char_harm_add_hp")] pub fn rs_ls_wolong_cb_add_hp(c: *mut Character, delta: f32, source: i32, a: i32, from_net: bool) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_char_harm_play_flinch")] pub fn rs_ls_wolong_cb_play_flinch(c: *mut Character, variant: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_char_harm_status_effect_add")] pub fn rs_ls_wolong_cb_status_effect_add(c: *mut Character, status: i32, ms: i32, spell: i32, value: f32, source: i32,
                                             permanent: bool);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_char_harm_has_status")] pub fn rs_ls_wolong_cb_has_status(c: *mut Character, status: i32) -> bool;
    pub fn rs_ls_wolong_cb_get_hit_by_spell_cure(c: *mut Character, source: i32);
    pub fn rs_ls_wolong_cb_cur_character() -> *mut Character;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_mem_time_gt_invalidate")] pub fn rs_ls_wolong_cb_timer_invalidate(t: *mut GameTimer);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_mem_time_gt_elapsed")] pub fn rs_ls_wolong_cb_timer_elapsed(t: *mut GameTimer) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_mem_time_gt_valid")] pub fn rs_ls_wolong_cb_timer_valid(t: *mut GameTimer) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_mem_time_gt_SetTimeout")] pub fn rs_ls_wolong_cb_timer_set_timeout(t: *mut GameTimer, ms: i32);
    pub fn rs_ls_wolong_cb_navpoint_get_position(name: *const c_char, pos: *mut vector3) -> bool;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_fx_fx_disable_by_effect_name")] pub fn rs_ls_wolong_cb_fx_disable_by_effect_name(name: *const c_char);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_fx_fx_create_world")] pub fn rs_ls_wolong_cb_fx_create_world(name: *const c_char, flag: bool) -> i32;
    pub fn rs_ls_wolong_cb_snd_get_handle(name: *const c_char) -> i32;
    pub fn rs_ls_wolong_cb_snd_load(handle: i32);
    pub fn rs_ls_wolong_cb_snd_play(handle: i32);
    pub fn rs_ls_wolong_cb_empty_frame_hook();
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_level_load_script_disable_player_input")] pub fn rs_ls_wolong_cb_disable_player_input();
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_level_load_script_enable_player_input")] pub fn rs_ls_wolong_cb_enable_player_input();
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_gr2d_fade_out")] pub fn rs_ls_wolong_cb_gr_fade_out(ms: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_gr2d_fade_in")] pub fn rs_ls_wolong_cb_gr_fade_in(ms: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_gr2d_get_fade_level")] pub fn rs_ls_wolong_cb_gr_get_fade_level() -> f32;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_place_party_at_starts")] pub fn rs_ls_wolong_cb_place_party_at_starts();
    pub fn rs_ls_wolong_cb_camera_set_target(c: *mut Character);
    pub fn rs_ls_wolong_cb_camera_snap_to_target(update_target: bool, full: bool);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_eleh_strip_party_gear")] pub fn rs_ls_wolong_cb_eleh_strip_party_gear(strip: bool);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_goals_doors_lobjs_hide_by_prefix")] pub fn rs_ls_wolong_cb_lobjs_hide_by_prefix(prefix: *const c_char);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_goals_doors_door_apply_saved_state")] pub fn rs_ls_wolong_cb_door_apply_saved_state(name: *const c_char, open: bool);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_serpent_set_solo")] pub fn rs_ls_wolong_cb_serpent_set_solo(c: *mut Character);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_phoenix_set_solo")] pub fn rs_ls_wolong_cb_phoenix_set_solo(c: *mut Character);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_tiger_set_solo")] pub fn rs_ls_wolong_cb_tiger_set_solo(c: *mut Character);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ghost_set_solo")] pub fn rs_ls_wolong_cb_ghost_set_solo(c: *mut Character);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ghost_minions_deactivate")] pub fn rs_ls_wolong_cb_ghost_minions_deactivate();
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ui_core_interface_get_screen")] pub fn rs_ls_wolong_cb_interface_get_screen() -> i32;
    pub fn rs_ls_wolong_cb_interface_set_screen_0();
    pub fn rs_ls_wolong_cb_level_filename() -> *mut c_char;
    pub fn rs_ls_wolong_cb_level_script_name() -> *mut c_char;
    pub fn rs_ls_wolong_cb_level_prev_filename() -> *mut c_char;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_game_misc_gameseq_set_state")] pub fn rs_ls_wolong_cb_gameseq_set_state(state: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_ls_common_script_party_acquire_item")] pub fn rs_ls_wolong_cb_party_acquire_item(name: *const c_char, count: i32);
    pub fn rs_ls_wolong_cb_action_name(action: *mut dialogue_action) -> *const c_char;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_item_type_find")] pub fn rs_ls_wolong_cb_item_type_find(name: *const c_char) -> i32;
    pub fn rs_ls_wolong_cb_item_type_ptr(index: i32) -> *mut ItemType;
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_party_inventory_find_type")] pub fn rs_ls_wolong_cb_party_inventory_find_type(t: *mut ItemType) -> i32;
    pub fn rs_ls_wolong_cb_inventory_count(slot: i32) -> i32;
    pub fn rs_ls_wolong_cb_inventory_set_count(slot: i32, count: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_party_inventory_remove")] pub fn rs_ls_wolong_cb_party_inventory_remove(slot: i32, free_item: bool, sort: i32);
    #[cfg_attr(feature = "retired_ls_wolong", link_name = "rs_item_get_display_name")] pub fn rs_ls_wolong_cb_item_get_display_name(buf: *mut c_char, t: *mut ItemType);
    pub fn rs_ls_wolong_cb_sprintf_s(buf: *mut c_char, fmt: *const c_char, arg: *const c_char);
    pub fn rs_ls_wolong_cb_dialogue_show_line(text: *const c_char, kind: i32);
}

// ---- Small helpers shared by the levels ------------------------------------------------------------------------

/// `savegame_state.get_flag(cur_level_index, name)` as a test.
#[inline(always)]
pub unsafe fn flag(name: *const c_char) -> bool {
    rs_ls_wolong_cb_get_flag(cur_level_index, name) != 0
}
#[inline(always)]
pub unsafe fn set_flag(name: *const c_char, value: bool) {
    rs_ls_wolong_cb_set_flag(cur_level_index, name, value);
}
/// `!_stricmp(a, b)`.
#[inline(always)]
pub unsafe fn ieq(a: *const c_char, b: *const c_char) -> bool {
    _stricmp(a, b) == 0
}
#[inline(always)]
pub unsafe fn xstr(id: i32) -> *const c_char {
    rs_ls_wolong_cb_xstr(id)
}
/// `!(game_flags & bit)`.
#[inline(always)]
pub unsafe fn no_game_flag(bit: i32) -> bool {
    core::ptr::read_volatile(core::ptr::addr_of!(game_flags)) & bit == 0
}
#[inline(always)]
pub unsafe fn set_event_active(v: bool) {
    core::ptr::write_volatile(core::ptr::addr_of_mut!(level_script_event_active), v as u8);
}
#[inline(always)]
pub unsafe fn set_level_music(m: i32) {
    core::ptr::write_volatile(core::ptr::addr_of_mut!(level_music), m);
}
#[inline(always)]
pub unsafe fn get_level_music() -> i32 {
    core::ptr::read_volatile(core::ptr::addr_of!(level_music))
}
/// A bool global of the units (C++ `bool`, 0 or 1).
#[inline(always)]
pub unsafe fn getb(p: *const u8) -> bool {
    core::ptr::read_volatile(p) != 0
}
#[inline(always)]
pub unsafe fn setb(p: *mut u8, v: bool) {
    core::ptr::write_volatile(p, v as u8);
}
/// The character's position (read through the shim at each use, as the C++ re-reads it after each call).
#[inline(always)]
pub unsafe fn pos_of(c: *mut Character) -> vector3 {
    let mut p = vector3::default();
    rs_ls_wolong_cb_character_pos(c, &mut p);
    p
}

