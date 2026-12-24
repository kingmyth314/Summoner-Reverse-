//! Module char_harm: the constants, the records beside layout.rs, the counters, the C++ data and the shims of
//! modern/rust_char_harm.cpp, and the small helpers. See char_harm.rs.

use super::layout::*;
use core::ffi::{c_char, c_int};
use core::ptr::{addr_of, addr_of_mut, null_mut};

pub type Ch = *mut Character;

// ---- Constants ---------------------------------------------------------------------------------------------------------
pub const CF_SUMMONLIKE: u32 = 0x2;
pub const CF_HIDDEN: u32 = 0x8;
pub const CF_DEAD: u32 = 0x80;
pub const CF_SUMMON: u32 = 0x100;
pub const CF_HURT: u32 = 0x4000;
pub const GF_SINGLE_PLAYER: i32 = 0x1;
pub const GF_MULTIPLAYER: i32 = 0x2;
pub const GF_CUTSCENE: i32 = 0x20;
pub const SPELL_OFFENSIVE: u32 = 1;
pub const SPELL_FADE_PROPS: u32 = 0x10;

pub const ST_BLIND: i32 = 0;
pub const ST_SILENCE: i32 = 1;
pub const ST_FAITH: i32 = 2;
pub const ST_CURSE: i32 = 3;
pub const ST_BLESS: i32 = 4;
pub const ST_REGEN: i32 = 5;
pub const ST_POWER: i32 = 6;
pub const ST_LIGHT: i32 = 7;
pub const ST_INVISIBLE: i32 = 8;
pub const ST_SLEEP: i32 = 9;
pub const ST_PARALYZE: i32 = 10;
pub const ST_POISON: i32 = 11;
pub const ST_CRIPPLE: i32 = 12;
pub const ST_SLOW: i32 = 13;
pub const ST_FIREWALL: i32 = 14;
pub const ST_BLIZZARD: i32 = 15;
pub const ST_ICE_COFFIN: i32 = 16;
pub const ST_DARK_WALL: i32 = 17;
pub const NUM_STATUS: i32 = 18;

pub const SKILL_SPEED: i32 = 2;
pub const SKILL_SWORD_WEAPONS: i32 = 3;
pub const SKILL_AIMED_ATTACK: i32 = 0x11;
pub const SKILL_APPRAISE: i32 = 0x14;
pub const SKILL_PICK_LOCK: i32 = 0x15;
pub const SKILL_SUMMON: i32 = 0x1b;
pub const SKILL_DARK: i32 = 0x1d;
pub const SKILL_ENERGY: i32 = 0x1e;
pub const SKILL_FIRE: i32 = 0x20;
pub const SKILL_ICE: i32 = 0x21;
pub const SKILL_MAGIC_RESIST: i32 = 0x23;
pub const SKILL_SUMMON_GOLEM: i32 = 0x24;
pub const SKILL_BANISH_SUMMON: i32 = 0x34;

pub const MAX_SPELLS: i32 = 108;
pub const MAX_SPELL_COOLDOWNS: usize = 100;

// ---- The records beside layout.rs -----------------------------------------------------------------------------------------
/// spell_info (0xa8; the offsets are asserted in char_harm_rust.h too).
#[repr(C)]
pub struct SpellInfo {
    _a: [u8; 0x28],
    pub hit_effect: *const c_char,
    _b: [u8; 0x78 - 0x30],
    pub variation: i32,
    pub cost: f32,
    pub skill: f32,
    pub hit_chance: f32,
    pub die: i32,
    pub duration: i16,
    pub recovery_time: i16,
    pub ai_recovery_time: i16,
    pub loop_time: i16,
    pub emerge_time: i32,
    pub distance: f32,
    pub flags: u32,
    pub damage_type: i32,
    pub target_radius: f32,
}
const _: () = assert!(size_of::<SpellInfo>() == 0xa8 && core::mem::offset_of!(SpellInfo, distance) == 0x98);
/// item_mod (skill_mods, resist_mods).
#[repr(C)]
pub struct ItemMod {
    pub id: i32,
    pub value: f32,
}
/// item_stat_mod.
#[repr(C)]
pub struct ItemStatMod {
    pub stat: i32,
    pub value: i32,
}
/// spell_hit (0x60): the bit-field word and the union after it, read by the members below.
#[repr(C)]
pub struct SpellHit {
    pub spell: i32,
    pub source: i32,
    pub pos: *mut vector3,
    pub orient: *mut matrix,
    pub source_type: i32,
    pub item: *mut ItemType,
    pub power: f32,
    pub bits: u32,
    pub u: [i32; 12],
}
const _: () = assert!(size_of::<SpellHit>() == 0x60 && core::mem::offset_of!(SpellHit, u) == 0x30);
// effect_object.
pub const FX_ORIENT: usize = 0x48;
pub const FX_NEXT: usize = 0xa8;
pub const FX_INSTANCE: usize = 0xb8;
pub const FX_KIND: usize = 0xc0;
pub const FX_SPELL: usize = 0xc4;
pub const FX_OWNER: usize = 0xd0;
pub const FX_BITS: usize = 0xd8;
#[inline(always)]
pub unsafe fn at<T>(p: *mut u8, off: usize) -> *mut T {
    p.add(off) as *mut T
}

// ---- The counters (the order of the enum in char_harm_rust.h) ---------------------------------------------------------
pub const C_SPELL_COOLDOWN_START: usize = 0;
pub const C_START_SPELL_RECOVERY: usize = 1;
pub const C_SPELL_ON_COOLDOWN: usize = 2;
pub const C_ADD_HP: usize = 3;
pub const C_ADD_AP: usize = 4;
pub const C_KILL: usize = 5;
pub const C_SUMMON_RETURN: usize = 6;
pub const C_ON_DEATH: usize = 7;
pub const C_RESURRECT: usize = 8;
pub const C_STATUS_ADD: usize = 9;
pub const C_STATUS_ADD_ITEM: usize = 10;
pub const C_STATUS_CURE: usize = 11;
pub const C_HAS_STATUS: usize = 12;
pub const C_STATUS_ACTIVE: usize = 13;
pub const C_STATUS_TIME_LEFT: usize = 14;
pub const C_STATUS_VALUE: usize = 15;
pub const C_STATUS_SET_1C: usize = 16;
pub const C_STATUS_SET_8: usize = 17;
pub const C_CLEAR_ALL: usize = 18;
pub const C_REFRESH_ITEMS: usize = 19;
pub const C_UPDATE_STATUS: usize = 20;
pub const C_UPDATE_REGEN: usize = 21;
pub const C_CAN_CAST: usize = 22;
pub const C_PERFORM_CAST: usize = 23;
pub const C_PLAY_FLINCH: usize = 24;
pub const C_GET_HIT: usize = 25;
pub const C_APPLY_HIT: usize = 26;
pub const C_BADLY_HURT: usize = 27;
pub const C_SKILL_ALLOWED: usize = 28;
pub const C_GET_SKILL: usize = 29;
pub const C_SKILL_EQUIP_MOD: usize = 30;
pub const C_RESIST_EQUIP: usize = 31;
pub const C_GET_RESISTANCE: usize = 32;
pub const C_EQUIP_BONUS: usize = 33;
pub const C_AP_REGEN: usize = 34;
pub const C_GET_MAX_STAT: usize = 35;
pub const C_CMD_IMMORTAL: usize = 36;
pub const C_CMD_HEALTH: usize = 37;
pub const C_CMD_KILL_SUMMON: usize = 38;
pub const C_CMD_NO_RESIST: usize = 39;
pub const C_CMD_SPELL_AP: usize = 40;
pub const C_COUNT: usize = 41;
rs_counters!(rs_char_harm_counters, CharHarmCounters, C_COUNT);
#[inline(always)]
pub unsafe fn hit(i: usize) {
    count(i)
}

// ---- The C++ data, the C runtime and the shims ------------------------------------------------------------------------
extern "C" {
    static mut spells: [SpellInfo; 108];
    pub static mut skill_table: u8; // skill_info[84], stride 0x48
    pub static mut spell_cooldowns: [spell_cooldown; 100];
    pub static mut spell_global_timers: [GameTimer; 108];
    pub static spell_group_skill: [i32; 7];
    pub static mut game_flags: i32;
    pub static mut cur_level_index: i32;
    static mut mp_local_player: *mut u8;
    pub static mut Debug_death: u8;
    pub static mut Players_immortal: u8;
    pub static mut No_resist: u8;
    pub static mut Use_spell_ap: u8;
    pub static mut Max_skills: u8;
    pub static mut char_infos: [char_info; 256];
    pub static mut party_list: Player;
    pub static mut player_list_other: Player;
    pub static mut party_leader: *mut Player;
    pub static mut summon_player: *mut Player;
    pub static mut cur_summon: Ch;
    pub static mut cur_character: Ch;
    pub static mut living_list: Character;
    pub static mut living_list_inactive: Character;
    pub static mut reported_frametime: f32;
    static mut localize_strings: [*mut c_char; 1000];
    pub static mut string_buffer: [c_char; 0x200];
    pub static mut calling_a_command_function: i32;
    pub static mut doing_help_for_comand: i32;
    pub static mut checking_status_for_command: i32;
    pub static mut arg_type: u32;
    pub static mut command_argument_float: f32;
    pub static mut world_mouse_target_handle: i32;


    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_records_set_floating_text")] pub fn char_harm_w_set_floating_text(c: Ch, text: *const c_char, seconds: f32, r: u8, g: u8, b: u8);
    pub fn char_harm_w_play_move(c: Ch, m: i32, speed: f32, keep: u8, clear: u8, held: u8) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_motion_update_locomotion_anim")] pub fn char_harm_w_update_locomotion_anim(c: Ch);
    pub fn char_harm_w_set_speed_scale(c: Ch, speed: f32, now: u8);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_records_monster_drop_loot")] pub fn char_harm_w_monster_drop_loot(c: Ch);
    pub fn char_harm_w_add_xp(c: Ch, xp: i32, quiet: u8, from_net: u8);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_records_set_team")] pub fn char_harm_w_set_team(c: Ch, team: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_records_clear_flag")] pub fn char_harm_w_clear_flag_2_4(c: Ch);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_records_set_flag")] pub fn char_harm_w_set_flag_2_4(c: Ch, arg: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_records_scale_stats")] pub fn char_harm_w_scale_stats_to_level(c: Ch);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_object_life_process_anim")] pub fn char_harm_w_process_anim(c: Ch, ft: f32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_motion_find_move")] pub fn char_harm_w_find_move(c: Ch, category: i32, id: i32) -> *mut move_info;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_motion_get_mount")] pub fn char_harm_w_get_mount(c: Ch) -> Ch;
    pub fn char_harm_w_move_has_trigger(c: Ch, t: i32) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_motion_move_trigger_time_left")] pub fn char_harm_w_move_trigger_time_left(c: Ch, t: i32) -> f32;
    pub fn char_harm_w_move_playing(c: Ch, anim: i32) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_go_idle")] pub fn char_harm_w_ai_go_idle(a: *mut ai_state);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_go_inactive")] pub fn char_harm_w_ai_go_inactive(a: *mut ai_state);
    pub fn char_harm_w_ai_is_mode(a: *mut ai_state, mode: i32, sub: i32) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_add_sneak")] pub fn char_harm_w_ai_add_sneak(a: *mut ai_state) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_disable_2f")] pub fn char_harm_w_ai_disable_2f(a: *mut ai_state);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_knock_down")] pub fn char_harm_w_ai_knock_down(a: *mut ai_state, ms: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_retaliate_on_hit")] pub fn char_harm_w_ai_retaliate_on_hit(a: *mut ai_state, attacker: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_combat_flinch_if_idle")] pub fn char_harm_w_flinch_if_idle(lc: *mut living_combat, variant: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ci_clear_action_anims")] pub fn char_harm_w_inst_clear_action_anims(ci: *mut u8);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ci_clear_state_anims")] pub fn char_harm_w_inst_clear_state_anims(ci: *mut u8);
    pub fn char_harm_w_inst_process(ci: *mut u8, ft: f32, culled: u8, lod: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ci_set_tint")] pub fn char_harm_w_inst_set_tint(ci: *mut u8, r: u8, g: u8, b: u8);
    pub fn char_harm_w_inst_set_b4(ci: *mut u8, v: u8);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_living_from_handle")] pub fn char_harm_w_living_from_handle(h: i32) -> Ch;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_player_from_handle")] pub fn char_harm_w_player_from_handle(h: i32) -> *mut Player;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_obj_from_handle")] pub fn char_harm_w_obj_from_handle(h: i32) -> *mut u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_obj_from_handle_b")] pub fn char_harm_w_obj_from_handle_b(h: i32) -> *mut u8;
    pub fn char_harm_w_fx_active_list() -> *mut u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_boss_threat_add")] pub fn char_harm_w_boss_threat_add(c: Ch, amount: f32, attacker: i32, flag: i32);
    pub fn char_harm_w_mp_broadcast_hp(c: Ch, source: i32);
    pub fn char_harm_w_mp_broadcast_ap(c: Ch, ap: i16);
    pub fn char_harm_w_mp_broadcast_status_add(c: Ch, status: i32, ms: i32, spell: i32, value: f32, source: i32);
    pub fn char_harm_w_mp_broadcast_status_cure(c: Ch, status: i32, restore_fx: u8);
    pub fn char_harm_w_hot_buttons_clear_member(member: i32);
    pub fn char_harm_w_fx_remove_missiles_from(h: i32) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_fx_end_owned")] pub fn char_harm_w_fx_end_owned(h: i32, destroy: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_group_remove_member")] pub fn char_harm_w_ai_group_remove_member(c: Ch);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_group_create")] pub fn char_harm_w_ai_group_create(c: Ch) -> *mut u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_group_add_member")] pub fn char_harm_w_ai_group_add_member(g: *mut u8, c: Ch);
    pub fn char_harm_w_party_remove_player(p: *mut Player, delete_obj: u8);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_game_sound_feedback_play")] pub fn char_harm_w_feedback_play(species: i32, event: i32, pos: *const vector3);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ui_core_interface_get_screen")] pub fn char_harm_w_interface_get_screen() -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ui_core_hud_show_message")] pub fn char_harm_w_hud_show_message(text: *const c_char);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_hud_mode_reset")] pub fn char_harm_w_hud_mode_reset();
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_player_start_skill_cooldown")] pub fn char_harm_w_player_start_skill_cooldown(c: Ch, skill: i32);
    pub fn char_harm_w_mp_summon_claim_release();
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_fx_create_status_effect")] pub fn char_harm_w_fx_create_status_effect(h: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_status_effect_update_fx")] pub fn char_harm_w_status_effect_update_fx(h: i32, status: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_fx_stop_status_effects")] pub fn char_harm_w_fx_stop_status_effects(h: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_fx_stop_status_aura")] pub fn char_harm_w_fx_stop_status_aura(h: i32);
    pub fn char_harm_w_fx_attach_to_character(e: *const c_char, h: i32, tag: i32, source: i32, a: u8, b: u8) -> i32;
    pub fn char_harm_w_fx_add_effect(e: *const c_char, pos: *const vector3, orient: *const matrix, flag: u8) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_fx_stop")] pub fn char_harm_w_fx_stop(fx: i32);
    pub fn char_harm_w_fx_is_finished(fx: i32, progress: *mut f32) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_status_stone_fx")] pub fn char_harm_w_status_stone_fx(h: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_fx_get_status_holder")] pub fn char_harm_w_fx_get_status_holder(h: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_fx_fx_create_spell_effect_facing")] pub fn char_harm_w_fx_create_spell_effect_facing(spell: i32, caster: i32, target: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_object_life_spell_cast_execute")] pub fn char_harm_w_spell_cast_execute(c: Ch, spell: i32, target: i32, pos: *mut vector3, layer: i32, a: i32, st: i32, b: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_play_cast_sound")] pub fn char_harm_w_spell_play_cast_sound(spell: i32, c: Ch);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_play_hit_sound")] pub fn char_harm_w_spell_play_hit_sound(spell: i32, pos: *const vector3);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_launch_missile")] pub fn char_harm_w_spell_launch_missile(c: Ch, fx: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_effect_obj_set_timer")] pub fn char_harm_w_spell_effect_obj_set_timer(caster: i32, h: i32, pos: *const vector3, owner: i32, orient: *const matrix);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_target_value")] pub fn char_harm_w_spell_target_value(c: Ch, spell: i32) -> f32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_roll_amount")] pub fn char_harm_w_spell_roll_amount(c: Ch, spell: i32, count: i32, die: i32, resist: f32) -> f32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_effect_mem_effect_get_base")] pub fn char_harm_w_effect_get_base(id: i32) -> *mut u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_ai_cast_effect_track_add")] pub fn char_harm_w_cast_effect_track_add(spell: i32, fx: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_motion_start_move_fade")] pub fn char_harm_w_start_move_fade(c: Ch, m: i32);
    pub fn char_harm_w_serpent_part_on_hit(c: Ch) -> u8;
    pub fn char_harm_w_combat_mode_set(on: u8);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_engine_misc_frand")] pub fn char_harm_w_frand() -> f32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_rand_int_range")] pub fn char_harm_w_rand_int_range(lo: i32, hi: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_pyrul_machival_random_stun_duration")] pub fn char_harm_w_random_stun_duration() -> i32;
    pub fn char_harm_w_character_unequip_slot(c: Ch, slot: i32, update_model: u8) -> *mut item_info;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_item_free")] pub fn char_harm_w_item_free(it: *mut item_info);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_game_misc_lighting_sample_stub")] pub fn char_harm_w_lighting_sample(lobj: i32, face: i32, point: *const f32, r: *mut u8, g: *mut u8, b: *mut u8);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_console_saves_process_command")] pub fn char_harm_w_process_command(types: i32);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_engine_misc_print_to_console")] pub fn char_harm_w_print_to_console(text: *const c_char, flags: i32);
    pub fn char_harm_w_print(text: *const c_char);

    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_mem_time_gt_SetTimeout")] pub fn char_harm_p_timer_set(t: *mut GameTimer, ms: i32);
    pub fn char_harm_p_timer_elapsed(t: *mut GameTimer) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_mem_time_gt_GetRemainingTime")] pub fn char_harm_p_timer_remaining(t: *mut GameTimer) -> i32;
    pub fn char_harm_p_skill_unlocked(p: *mut Player, skill: i32) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_player_skill_unlocked_at_level")] pub fn char_harm_p_skill_unlocked_at_level(p: *mut Player, skill: i32) -> i32;
    pub fn char_harm_p_skill_is_summon(skill: i32) -> u8;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_characterinfo_resistance_level_damage_mult")] pub fn char_harm_p_resistance_level_damage_mult(level: i32) -> f32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_characterinfo_species_is_hero")] pub fn char_harm_p_species_is_hero(species: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_char_records_get_team")] pub fn char_harm_p_get_team(c: Ch) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_damage_type_to_status")] pub fn char_harm_p_damage_type_to_status(spell: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_status_effect_modifier")] pub fn char_harm_p_status_effect_modifier(status: i32, level: i32) -> f32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_status_effect_duration")] pub fn char_harm_p_status_effect_duration(status: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_get_duration_ms")] pub fn char_harm_p_spell_get_duration_ms(spell: i32, level: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_get_group")] pub fn char_harm_p_spell_get_group(spell: i32) -> i32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_get_cast_effect")] pub fn char_harm_p_spell_get_cast_effect(spell: i32) -> *const c_char;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_spells_spell_get_hit_effect")] pub fn char_harm_p_spell_get_hit_effect(spell: i32) -> *const c_char;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_vq_distance")] pub fn char_harm_p_distance(a: *const vector3, b: *const vector3) -> f32;
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_vq_v3_normalize")] pub fn char_harm_p_normalize(v: *mut vector3);
    #[cfg_attr(feature = "retired_char_harm", link_name = "rs_matrix_set_from_forward")] pub fn char_harm_p_set_from_forward(m: *mut matrix, f: *const vector3);
    pub fn char_harm_p_num_players() -> i32;
    pub fn char_harm_p_ghost_stage() -> i32;
    pub fn char_harm_p_num_lobjs() -> i32;
    pub fn char_harm_p_pyrul_missile_bone() -> i32;
    pub fn char_harm_p_base_num_frames(b: *mut u8) -> i32;
    pub fn char_harm_p_vfx_id_bits(v: *mut u8) -> u32;
}
pub(crate) use crate::glue::cfmt::sprintf;

// ---- Small things --------------------------------------------------------------------------------------------------------
#[inline(always)]
pub fn w(x: f32) -> f64 {
    x as f64
}
/// spells[spell], unchecked as in the C++.
#[inline(always)]
pub unsafe fn sp(spell: i32) -> *mut SpellInfo {
    (addr_of_mut!(spells) as *mut SpellInfo).offset(spell as isize)
}
/// status[id], unchecked as in the C++.
#[inline(always)]
pub unsafe fn st(c: Ch, id: i32) -> *mut status_effect {
    (addr_of_mut!((*c).status) as *mut status_effect).offset(id as isize)
}
/// equipment[i].
#[inline(always)]
pub unsafe fn eq(c: Ch, i: usize) -> *mut item_info {
    *(addr_of!((*c).equipment) as *const *mut item_info).add(i)
}
/// XSTR: localize_strings[id].
#[inline(always)]
pub unsafe fn xstr(id: usize) -> *const c_char {
    *(addr_of!(localize_strings) as *const *const c_char).add(id)
}
/// GameTimer::valid.
#[inline(always)]
pub unsafe fn valid(t: *const GameTimer) -> bool {
    (*t).value >= 0
}
#[inline(always)]
pub unsafe fn mp_is_host() -> bool {
    game_flags & 2 != 0 && !mp_local_player.is_null() && *at::<u32>(mp_local_player, 0x18) & 1 != 0
}
#[inline(always)]
pub unsafe fn mp_is_client() -> bool {
    game_flags & 2 != 0 && !mp_local_player.is_null() && *at::<u32>(mp_local_player, 0x18) & 1 == 0
}
/// live_list_remove.
pub unsafe fn live_remove(e: Ch) {
    (*(*e).live_prev).live_next = (*e).live_next;
    (*(*e).live_next).live_prev = (*e).live_prev;
    (*e).live_next = null_mut();
    (*e).live_prev = null_mut();
}
/// live_list_append.
pub unsafe fn live_append(head: Ch, e: Ch) {
    (*e).live_prev = (*head).live_prev;
    (*e).live_next = head;
    (*(*head).live_prev).live_next = e;
    (*head).live_prev = e;
}
/// fx_attach_to_character(effect, handle, -1, -1, 0, 1): a hit effect on the character.
#[inline(always)]
pub unsafe fn attach(effect: *const c_char, c: Ch) -> i32 {
    char_harm_w_fx_attach_to_character(effect, (*c).handle, -1, -1, 0, 1)
}
#[inline(always)]
pub unsafe fn ai_of(c: Ch) -> *mut ai_state {
    addr_of_mut!((*c).ai)
}
