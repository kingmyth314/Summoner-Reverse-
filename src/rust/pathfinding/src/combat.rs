//! Round 1 of the parallel Rust port (2026-12-13): the melee combat unit of Sum.exe (game/combat.cpp,
//! 0x463360-0x468c77) in Rust. The living_combat record (Character +0x558 in the original) and the unit's free
//! functions: the exchange (resolve_exchange, roll_defense), the damage formula (melee_damage, get_protection,
//! combat_position_modifier), the hit (resolve_hit, apply_melee_hit), the chain-attack window, the per-frame
//! dispatch (update and its five state machines), the triggered abilities, the blood splots and the hit effects.
//!
//! Left in C++ (src/rust/notes/combat.md has the ledger): the three console commands and their static initialisers,
//! the constructor, and `operator*(float, const vector3 &)` (a vector COMDAT with 16 callers in other units).
//!
//! Each `rs_combat_<name>` export behaves as the C++ function of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD): a float expression of more than one operation
//! is evaluated in f64 and rounded to f32 where C++ stores it (assignment, float parameter, cast, return), as in
//! pfgeom.rs and search.rs. A comparison of such an expression compares the unrounded f64. Float literals keep
//! their f32 value (`0.6f` is `0.6f32 as f64`); a constant expression of literals is folded in double
//! (`-2.0f / 3.0f` is the double -0.666..., observed in the clang assembly 2026-12-13). The four FIXED_BUILD fixes
//! of the unit are in (G13 AimedAttackSkill, K20 MetalHitEffects, G300 RobeOfRestoration, G31 BossSpellInRange);
//! they are compile-time in the C++ (no runtime [Fixes] check), so they are unconditional here.
//!
//! All data stays C++'s: the records, the characters, the item and character tables. Character, char_info, ItemType
//! and move_info are reached by their 64-bit field offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/combat_rust.h); living_combat has a full `#[repr(C)]` mirror. Every call out of
//! the unit (Character and AI members, spells, effects, sounds, the boss hooks, the matrix and vector units, the
//! CRT's rand) goes through an `extern "C"` shim `rsc_*` in src/decomp/modern/rust_combat.cpp.

//!
//! Not compiled under `cargo test`: the module is all calls into the game's C++ (94 shims and 9 globals), which a
//! unit-test binary does not link. Its test is tools/rust-combat-difftest.mjs (the C++ against the Rust over random fake
//! worlds, with the real check-mode glue) and the check build in the game.
#![cfg(not(test))]
#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

use crate::pfgeom::{cvtt, floor_i32, sqrt_f64, vector3};
use core::mem::{offset_of, size_of};
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- The 64-bit layouts -----------------------------------------------------------------------------------------

/// Opaque C++ types: reached by field offset only.
pub enum Character {}
pub enum char_info {}
pub enum ItemType {}
pub enum item_info {}
pub enum move_info {}
pub enum Player {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct matrix43 {
    pub m: [[f32; 3]; 4],
}

#[repr(C)]
pub struct living_combat {
    pub owner: *mut Character,
    pub target: i32,
    pub opponent: *mut living_combat,
    pub timer: i32,
    pub _unk10: i32,
    pub state: i32,
    pub move_variant: i32,
    pub chain_learn: bool,
    pub chain_count: i32,
    pub chain_index: i32,
    pub last_chain_skill: i32,
    pub attack_turn: bool,
    pub defense_move: *mut move_info,
    pub anim: i32,
    pub chain_skill: i32,
    pub skill: i32,
    pub hits: i32,
    pub flinch_anim: i32,
    pub pos_mod: f32,
    pub cooldown: f32,
    pub backstab_full: bool,
}

const _: () = {
    assert!(size_of::<living_combat>() == 104);
    assert!(offset_of!(living_combat, target) == 8 && offset_of!(living_combat, opponent) == 16);
    assert!(offset_of!(living_combat, state) == 32 && offset_of!(living_combat, move_variant) == 36);
    assert!(offset_of!(living_combat, chain_learn) == 40 && offset_of!(living_combat, chain_count) == 44);
    assert!(offset_of!(living_combat, chain_index) == 48 && offset_of!(living_combat, last_chain_skill) == 52);
    assert!(offset_of!(living_combat, attack_turn) == 56 && offset_of!(living_combat, defense_move) == 64);
    assert!(offset_of!(living_combat, anim) == 72 && offset_of!(living_combat, chain_skill) == 76);
    assert!(offset_of!(living_combat, skill) == 80 && offset_of!(living_combat, hits) == 84);
    assert!(offset_of!(living_combat, flinch_anim) == 88 && offset_of!(living_combat, pos_mod) == 92);
    assert!(offset_of!(living_combat, cooldown) == 96 && offset_of!(living_combat, backstab_full) == 100);
    assert!(size_of::<matrix>() == 36 && size_of::<matrix43>() == 48 && size_of::<vector3>() == 12);
};

// Character (sizeof 2088 in the 64-bit build).
pub const CH_TYPE: usize = 24;
pub const CH_POS: usize = 28;
pub const CH_ORIENT: usize = 72;
pub const CH_HANDLE: usize = 144;
pub const CH_INSTANCE: usize = 808;
pub const CH_LIVE_NEXT: usize = 816;
pub const CH_FLAGS: usize = 832;
pub const CH_AI: usize = 840;
pub const CH_COMBAT: usize = 1448;
pub const CH_HP: usize = 1628;
pub const CH_AP: usize = 1634;
pub const CH_LEVEL: usize = 1636;
pub const CH_GROUND_HIT: usize = 1760;
pub const CH_GROUND_LOBJ: usize = 1772;
pub const CH_GROUND_FACE: usize = 1774;
pub const CH_LAYER: usize = 1776;
pub const CH_LOCO_BLEND: usize = 1804;
pub const CH_CUR_MOVE: usize = 1848;
pub const CH_POS_MOD_TEXT: usize = 1880;
pub const CH_POS_MOD_TEXT_TIMER: usize = 1888;
pub const CH_INFO: usize = 1928;
pub const CH_EQUIPMENT: usize = 1992;
// ai_state, from Character + CH_AI.
pub const AI_FLAGS: usize = 88;
pub const AI_TARGET: usize = 104;
pub const AI_UNK7C: usize = 132;
pub const AI_EMERGE_MOVE: usize = 436;
// char_info.
pub const CI_SPECIES: usize = 32;
pub const CI_ATTACK_RADIUS: usize = 68;
pub const CI_DAMAGE: usize = 72;
pub const CI_SPECIAL_ABILITY: usize = 76;
pub const CI_SPECIAL_CHANCE: usize = 80;
pub const CI_REFLEX_ABILITY: usize = 84;
pub const CI_REFLEX_CHANCE: usize = 88;
pub const CI_SIZE: usize = 228;
pub const CI_UNK168: usize = 512;
pub const CI_SKIN: usize = 688;
pub const CI_FLAGS: usize = 768;
// item_info / ItemType / item_triggered_effect.
pub const II_TYPE: usize = 8;
pub const IT_KIND: usize = 8;
pub const IT_MATERIAL: usize = 12;
pub const IT_MESH: usize = 24;
pub const IT_DAMAGE: usize = 168;
pub const IT_WEAPON_SKILL: usize = 172;
pub const IT_WEAPON_CLASS: usize = 200;
pub const IT_DAMAGE_TYPE: usize = 204;
pub const IT_ELEMENTAL: usize = 208;
pub const IT_WEAPON_EFFECT: usize = 216;
pub const IT_PROTECTION: usize = 304;
pub const IT_ARMOUR_EFFECT: usize = 312;
pub const TE_SPELL: usize = 0;
pub const TE_CHANCE: usize = 4;
// material (stride 20), move_info, spell_info (stride 168), mp_player.
pub const MAT_SIZE: usize = 20;
pub const MAT_DAMAGE_MULT: usize = 4;
pub const MAT_PROTECTION_MULT: usize = 16;
pub const MV_CATEGORY: usize = 24;
pub const MV_ID: usize = 28;
pub const MV_VARIANT: usize = 32;
pub const MV_HIT_TAG: usize = 88;
pub const SPELL_SIZE: usize = 168;
pub const SPELL_FLAGS: usize = 156;
pub const MP_FLAGS: usize = 24;

/// A field of a C++ object by byte offset (a place expression: readable and assignable).
macro_rules! fld {
    ($p:expr, $off:expr, $t:ty) => {
        *(($p as *mut u8).add($off) as *mut $t)
    };
}

// ---- Constants ---------------------------------------------------------------------------------------------------

const COMBAT_IDLE: i32 = 0;
const COMBAT_ATTACKING: i32 = 1;
const COMBAT_HIT: i32 = 2;
const COMBAT_DEFENCE: i32 = 3;
const COMBAT_REACTING: i32 = 4;
const COMBAT_SPECIAL: i32 = 5;

const SKILL_PROTECTION: i32 = 0x1;
const SKILL_SPEED: i32 = 0x2;
const SKILL_AXE_WEAPONS: i32 = 0x4;
const SKILL_PARRY: i32 = 0x9;
const SKILL_COUNTER_ATTACK: i32 = 0xa;
const SKILL_DODGE: i32 = 0xb;
const SKILL_CRITICAL_HIT: i32 = 0xc;
const SKILL_DOUBLE_ATTACK: i32 = 0xd;
const SKILL_PUSH: i32 = 0xe;
const SKILL_KICK: i32 = 0xf;
const SKILL_TRIP: i32 = 0x10;
const SKILL_AIMED_ATTACK: i32 = 0x11;
const SKILL_BACKSTAB: i32 = 0x12;
const SKILL_ENERGY: i32 = 0x1e;
const SKILL_FIRE: i32 = 0x20;
const SKILL_ICE: i32 = 0x21;
const SKILL_AIMED_ATTACK_EYES: i32 = 0x35;
const SKILL_AIMED_ATTACK_ARMS: i32 = 0x36;
const SKILL_AIMED_ATTACK_LEGS: i32 = 0x37;
const SKILL_BLINDNESS_STAB: i32 = 0x38;
const SKILL_ARM_SLICE: i32 = 0x39;
const SKILL_LEG_SWIPE: i32 = 0x3a;
const SKILL_DESPERATION: i32 = 0x3b;
const SKILL_STAMINA_BURST: i32 = 0x3c;
const SKILL_ADDED_BLOW: i32 = 0x3d;
const SKILL_LIFE_LEECH: i32 = 0x3e;
const SKILL_MIND_DRAIN: i32 = 0x3f;
const SKILL_MEDEVAN_TECHNIQUE: i32 = 0x40;
const SKILL_ICY_TOUCH: i32 = 0x41;
const SKILL_BURNING_HANDS: i32 = 0x42;
const SKILL_SHOCKING_GRASP: i32 = 0x43;
const SKILL_SACRIFICE: i32 = 0x44;
const SKILL_CONFUSION: i32 = 0x45;
const SKILL_SILENCE: i32 = 0x46;
const SKILL_AXESPIN: i32 = 0x47;
const SKILL_EARTHSHAKER: i32 = 0x48;
const SKILL_MEND: i32 = 0x49;
const SKILL_STEELSKIN: i32 = 0x4a;
const SKILL_OVERPOWER: i32 = 0x4b;
const SKILL_BLESS: i32 = 0x4c;
const SKILL_REVITALIZE: i32 = 0x4d;
const SKILL_PRAYER: i32 = 0x4e;
const SKILL_MUG: i32 = 0x4f;
const SKILL_SERPENT_WHIP: i32 = 0x50;
const SKILL_SERPENT_WHIP_TRIP: i32 = 0x51;
const SKILL_SERPENT_WHIP_PUSH: i32 = 0x52;
const SKILL_SERPENT_WHIP_MULTI: i32 = 0x53;
const SKILL_NONE: i32 = 0x55;

const STATUS_BLIND: i32 = 0;
const STATUS_SILENCE: i32 = 1;
const STATUS_CURSE: i32 = 3;
const STATUS_BLESS: i32 = 4;
const STATUS_POWER: i32 = 6;
const STATUS_PARALYZE: i32 = 10;
const STATUS_CRIPPLE: i32 = 12;
const STATUS_SLOW: i32 = 13;

const AI_STATE_COMBAT: i32 = 3;
const AI_STATE_DISABLED: i32 = 8;

const SPELL_HEAL: i32 = 0x00;
const SPELL_VITALIZE: i32 = 0x04;
const SPELL_EMPOWER: i32 = 0x10;
const SPELL_BLESS: i32 = 0x13;
const SPELL_PROTECT: i32 = 0x15;
const SPELL_FAITH: i32 = 0x16;
const SPELL_FIRE_ARROW: i32 = 0x19;
const SPELL_GENERIC_ARROW: i32 = 0x37;
const SPELL_TRIP: i32 = 0x3b;
const SPELL_BENEFICIAL: u32 = 0x20;
const SPELL_HIT_ONLY: u32 = 0x80;

// ---- The C++ data and the shims ------------------------------------------------------------------------------------

extern "C" {
    static mut game_flags: i32;
    static mut cur_character: *mut Character;
    static mut mp_local_player: *mut u8;
    static mut Super_power: bool;
    static mut party_gold: i32;
    static mut reported_frametime: f32;
    static mut living_list: u8; // a Character sentinel; only its address is used
    static mut materials: u8; // material materials[]; only its address is used
    static mut spells: u8; // spell_info spells[]; only its address is used

    #[cfg_attr(feature = "retired_combat", link_name = "rand")] fn rsc_rand() -> i32;
    fn rsc_config_combat_flag() -> bool;

    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_get_skill")] fn rsc_get_skill(c: *mut Character, skill: i32) -> f32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_skill_allowed")] fn rsc_skill_allowed(c: *mut Character, skill: i32) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_has_status")] fn rsc_has_status(c: *mut Character, status: i32) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_status_value")] fn rsc_status_value(c: *mut Character, status: i32) -> f32;
    fn rsc_play_move(c: *mut Character, m: *mut move_info, speed: f32, keep: bool, clear: bool, held: bool) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_find_move")] fn rsc_find_move(c: *mut Character, category: i32, id: i32) -> *mut move_info;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_find_move_alt")] fn rsc_find_move_alt(c: *mut Character, category: i32, id: i32) -> *mut move_info;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_move_trigger_time_left")] fn rsc_move_trigger_time_left(c: *mut Character, trigger: i32) -> f32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_move_trigger_fired")] fn rsc_move_trigger_fired(c: *mut Character, trigger: i32, latch: bool) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_move_finished")] fn rsc_move_finished(c: *mut Character, anim: i32) -> bool;
    fn rsc_move_playing(c: *mut Character, anim: i32) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_add_hp")] fn rsc_add_hp(c: *mut Character, delta: f32, source: i32, a: i32, from_net: bool) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_add_ap")] fn rsc_add_ap(c: *mut Character, delta: f32);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_get_max_stat")] fn rsc_get_max_stat(c: *mut Character, stat: i32) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_get_resistance")] fn rsc_get_resistance(c: *mut Character, ty: i32) -> f32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_is_moving")] fn rsc_is_moving(c: *mut Character) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_distance_between_edges")] fn rsc_distance_between_edges(c: *mut Character, other: *mut Character, a: bool, b: i32) -> f32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_status_effect_add")] fn rsc_status_effect_add(c: *mut Character, status: i32, ms: i32, spell: i32, value: f32, source: i32, permanent: bool);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_status_effect_cure")] fn rsc_status_effect_cure(c: *mut Character, status: i32, force: bool, restore_fx: bool);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_size_radius")] fn rsc_size_radius(c: *mut Character) -> f32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_motion_get_current_move")] fn rsc_get_current_move(c: *mut Character) -> *mut move_info;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_char_harm_get_hit_by_spell")] fn rsc_get_hit_by_spell(c: *mut Character, spell: i32, source: i32, pos: *mut vector3, orient: *mut matrix,
                            source_type: i32, item: *mut ItemType, power: f32, preloaded: i32);
    fn rsc_num_bones(c: *mut Character) -> i32;
    fn rsc_get_bone_transform(c: *mut Character, out_pos: *mut vector3, out_orient: *mut matrix, bone: i32);

    fn rsc_ai_is_mode(c: *mut Character, mode: i32, sub: i32) -> bool;
    fn rsc_ai_is_attacking(c: *mut Character) -> bool;
    fn rsc_ai_is_combat_sub10(c: *mut Character) -> bool;
    fn rsc_ai_is_combat_sub11(c: *mut Character) -> bool;
    fn rsc_ai_is_disabled_any(c: *mut Character) -> bool;
    fn rsc_ai_is_combat_e_or_sneak_attack(c: *mut Character) -> bool;
    fn rsc_ai_get_mode(c: *mut Character) -> i32;
    fn rsc_ai_retaliate_on_hit(c: *mut Character, attacker: i32);
    fn rsc_ai_knock_down(c: *mut Character, ms: i32);
    fn rsc_ai_disable_2f(c: *mut Character);

    #[cfg_attr(feature = "retired_combat", link_name = "rs_character_is_not_boss")] fn rsc_character_is_not_boss(c: *mut Character) -> bool;
    fn rsc_counter_message(c: *mut Character);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_characterinfo_skill_is_combat_special")] fn rsc_skill_is_combat_special(skill: i32) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_characterinfo_charinfo_collect_moves")] fn rsc_charinfo_collect_moves(out: *mut *mut move_info, max: i32, info: *mut char_info, category: i32, exclude: i32,
                                  anim_class: i32) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_characterinfo_charinfo_find_move")] fn rsc_charinfo_find_move(info: *mut char_info, category: i32, id: i32, loaded_only: bool) -> *mut move_info;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_phoenix_select_ranged_move")] fn rsc_phoenix_select_ranged_move(c: *mut Character) -> *mut move_info;
    fn rsc_send_living_combat(a: i32, b: i32, variant: i32, defence: *mut move_info, state_arg: bool, skill: i32,
                              special: bool);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_goals_doors_character_is_locally_controlled")] fn rsc_is_locally_controlled(c: *mut Character) -> bool;
    fn rsc_print_local_combat(a: *mut Character, b: *mut Character);
    fn rsc_get_chain_skill(slot: i32) -> i32;
    fn rsc_learn_chain_skill(skill: i32, count: i32);
    fn rsc_chain_message(skill: i32);
    fn rsc_hud_counterattack();
    #[cfg_attr(feature = "retired_combat", link_name = "rs_gameplay_combat_mode_set")] fn rsc_combat_mode_set(on: bool);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_characterinfo_move_get_trigger_time")] fn rsc_move_get_trigger_time(m: *mut move_info, trigger: i32) -> f32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_characterinfo_species_is_hero")] fn rsc_species_is_hero(species: i32) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_game_sound_feedback_play")] fn rsc_feedback_play(species: i32, event: i32, pos: *const vector3);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_party_count_active")] fn rsc_party_count_active() -> i32;
    fn rsc_mug_message(gold: i32, show: bool);
    fn rsc_self_cast_mp(c: *mut Character, spell: i32);
    fn rsc_trip_mp(caster: *mut Character, target: *mut Character);
    fn rsc_trigger_cast_mp(c: *mut Character, spell: i32, target: i32, tpos: *mut vector3, layer: i32,
                           item: *mut ItemType, source_type: i32, damage: f32);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_spells_spell_play_hit_sound")] fn rsc_spell_play_hit_sound(spell: i32, pos: *const vector3);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_object_life_spell_cast_execute")] fn rsc_spell_cast_execute(c: *mut Character, spell: i32, target: i32, pos: *mut vector3, layer: i32, a: i32,
                              source_type: i32, b: i32);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_serpent_part_on_hit")] fn rsc_serpent_part_on_hit(c: *mut Character) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_fx_fx_attach_to_character")] fn rsc_fx_attach(effect: *const u8, handle: i32, tag: i32, source: i32, a: bool, b: bool) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_game_sound_surface_play_sound")] fn rsc_surface_play_sound(surface: i32, kind: i32, pos: *const vector3) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_game_sound_game_play_sound")] fn rsc_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_rand_int_range")] fn rsc_rand_int_range(lo: i32, hi: i32) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_tiger_restore_ride_anims")] fn rsc_tiger_restore_ride_anims(c: *mut Character);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_living_from_handle")] fn rsc_living_from_handle(handle: i32) -> *mut Character;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_spells_spell_fire_missile")] fn rsc_spell_fire_missile(spell: i32, missile: i32, caster: *mut Character, target: *mut Character,
                              start: *const vector3, orient: *const matrix) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_skeleton_vim_find_tag")] fn rsc_vim_find_tag(mesh: *mut u8, name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_skeleton_vim_get_tag_transform")] fn rsc_vim_get_tag_transform(mesh: *mut u8, index: i32, pos: *mut vector3, orient: *mut matrix);
    fn rsc_m43_pos_rot(out: *mut matrix43, pos: *const vector3, rot: *const matrix);
    fn rsc_m43_mul(out: *mut matrix43, a: *const matrix43, b: *const matrix43);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_matrix43_get_rotation")] fn rsc_m43_get_rotation(m: *const matrix43, out: *mut matrix);
    fn rsc_m3_mul(out: *mut matrix, a: *const matrix, b: *const matrix);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_vq_v3_normalize")] fn rsc_v3_normalize(v: *mut vector3);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_vq_v3_unrotate")] fn rsc_v3_unrotate(v: *mut vector3, m: *const matrix);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_vq_v3_normalize_safe")] fn rsc_v3_normalize_safe(v: *mut vector3);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_vq_v3_random_unit_vector")] fn rsc_v3_random_unit_vector(v: *mut vector3);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_scene_effects_decal_place")] fn rsc_decal_place(bitmap: i32, pos: *const vector3, u: *const vector3, v: *const vector3, ms: i32, lit: bool,
                       colour: i32, depth: f32) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_bitmaps_load")] fn rsc_bm_load(name: *const u8, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_game_misc_lighting_sample_stub")] fn rsc_lighting_sample(lobj: i32, face: i32, point: *const f32, r: *mut u8, g: *mut u8, b: *mut u8);
    fn rsc_rgb_to_lightened_grey(r: u8, g: u8, b: u8) -> f32;

    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_clear_current_move")] fn rsc_boss_clear_current_move(c: *mut Character);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_counter_hit_dispatch")] fn rsc_boss_counter_hit_dispatch(attacker: *mut Character, defender: *mut Character);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_move_in_range_dispatch")] fn rsc_boss_move_in_range_dispatch(boss: *mut Character, target: *mut Character) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_attack_knocks_down_dispatch")] fn rsc_boss_attack_knocks_down_dispatch(species: i32) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_attack_stuns_dispatch")] fn rsc_boss_attack_stuns_dispatch(species: i32) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_hook_dispatch_51_c1")] fn rsc_boss_hook_dispatch_51_c1(boss: *mut Character, target: *mut Character) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_attack_test_dispatch")] fn rsc_boss_attack_test_dispatch(lc: *mut living_combat) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_cast_special_dispatch")] fn rsc_boss_cast_special_dispatch(c: *mut Character, anim: i32) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_move_trigger_dispatch")] fn rsc_boss_move_trigger_dispatch(c: *mut Character) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_attack_trigger_dispatch")] fn rsc_boss_attack_trigger_dispatch(boss: *mut Character, target: *mut Character);
    #[cfg_attr(feature = "retired_combat", link_name = "rs_boss_attack_resolve_dispatch")] fn rsc_boss_attack_resolve_dispatch(lc: *mut living_combat) -> bool;
    #[cfg_attr(feature = "retired_combat", link_name = "rs_character_is_serpent_part")] fn rsc_character_is_serpent_part(c: *mut Character) -> bool;
}

// ---- Counters -----------------------------------------------------------------------------------------------------

/// The ported functions, in the order of rs_combat_counters (src/decomp/modern/rust_combat.cpp names them).
pub const F_SEND_NET: usize = 0;
pub const F_RESET: usize = 1;
pub const F_PLAY_ATTACK: usize = 2;
pub const F_PLAY_SPECIAL: usize = 3;
pub const F_PLAY_FLINCH_SECONDARY: usize = 4;
pub const F_PLAY_FLINCH: usize = 5;
pub const F_PICK_PARRY: usize = 6;
pub const F_PICK_DODGE: usize = 7;
pub const F_QUEUE_COUNTER_ATTACK: usize = 8;
pub const F_PLAY_DEFENSE: usize = 9;
pub const F_FIRE_WEAPON_MISSILE: usize = 10;
pub const F_ATTACK_RATING: usize = 11;
pub const F_WEAPON_SKILL: usize = 12;
pub const F_HAS_WEAPON_SKILL: usize = 13;
pub const F_SPEED_SHARE: usize = 14;
pub const F_AI_CHOOSE_SPECIAL: usize = 15;
pub const F_PICK_ATTACK_MOVE: usize = 16;
pub const F_BEGIN_ATTACK: usize = 17;
pub const F_BEGIN_ATTACK_THUNK: usize = 18;
pub const F_RANGED_ATTACK: usize = 19;
pub const F_TEST_DEFENSE: usize = 20;
pub const F_RESOLVE_HIT_VS: usize = 21;
pub const F_ROLL_DEFENSE: usize = 22;
pub const F_PLAY_SKILL_ATTACK: usize = 23;
pub const F_RESOLVE_EXCHANGE: usize = 24;
pub const F_DEFENSE_IN_TIME: usize = 25;
pub const F_POSITION_MODIFIER: usize = 26;
pub const F_GET_PROTECTION: usize = 27;
pub const F_MELEE_DAMAGE: usize = 28;
pub const F_APPLY_MELEE_HIT: usize = 29;
pub const F_WEAPON_TAG_POSITION: usize = 30;
pub const F_BONE_WORLD_MATRIX: usize = 31;
pub const F_SPAWN_HIT_VFX: usize = 32;
pub const F_PLAY_WEAPON_HIT_SOUND: usize = 33;
pub const F_CHAIN_CHECK_WINDOW: usize = 34;
pub const F_UPDATE_EXCHANGE: usize = 35;
pub const F_SPAWN_SPARK_VFX: usize = 36;
pub const F_UPDATE_ATTACK: usize = 37;
pub const F_UPDATE_RANGED: usize = 38;
pub const F_TRIGGER_SPECIAL_ABILITY: usize = 39;
pub const F_TRIGGER_REFLEX_ABILITY: usize = 40;
pub const F_UPDATE_SPECIAL: usize = 41;
pub const F_BREAK_PARALYSIS: usize = 42;
pub const F_RESOLVE_HIT: usize = 43;
pub const F_FLINCH_IF_IDLE: usize = 44;
pub const F_SET_OWNER: usize = 45;
pub const F_GET_TARGET: usize = 46;
pub const F_SET_TARGET: usize = 47;
pub const F_UPDATE: usize = 48;
pub const F_UPDATE_BOSS_ATTACK: usize = 49;
pub const F_APPLY_NET_EXCHANGE: usize = 50;
pub const F_IS_BUSY: usize = 51;
pub const F_SET_38: usize = 52;
pub const F_BLOOD_SPLOT_PLACE: usize = 53;
pub const F_SPAWN_BLOOD: usize = 54;
pub const F_SET_SPECIAL_SKILL: usize = 55;
pub const F_GET_SPECIAL_SKILL: usize = 56;
pub const F_SET_40: usize = 57;
pub const F_COUNT: usize = 58;

// Rust calls per function (every call, the module's internal ones included).
// 16-byte aligned: clang assumes an extern array of 16 bytes or more is, and sums it with movdqa (a crash on 2026-12-13).
rs_counters!(rs_combat_counters, CombatCounters, F_COUNT);

/// The crate feature naive_f32 (an experiment only, tools/rust-combat-difftest.mjs --features naive_f32): five of the
/// unit's float expressions in plain f32 (the "obvious" port), to show that the differential test catches the drift.
const NAIVE: bool = cfg!(feature = "naive_f32");

// ---- Small helpers ------------------------------------------------------------------------------------------------

/// Widen an f32 operand of an expression the C++ evaluates in double.
#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

#[inline(always)]
unsafe fn frand() -> f32 {
    // vsdk frand(): rand() * (1.0f / 32768.0f), one operation, so the f32 product is the C++ value.
    rsc_rand() as f32 * (1.0f32 / 32768.0)
}

#[inline(always)]
unsafe fn pos_of(c: *mut Character) -> *mut vector3 {
    (c as *mut u8).add(CH_POS) as *mut vector3
}

#[inline(always)]
unsafe fn orient_of(c: *mut Character) -> *mut matrix {
    (c as *mut u8).add(CH_ORIENT) as *mut matrix
}

#[inline(always)]
unsafe fn combat_of(c: *mut Character) -> *mut living_combat {
    (c as *mut u8).add(CH_COMBAT) as *mut living_combat
}

#[inline(always)]
unsafe fn info_of(c: *mut Character) -> *mut char_info {
    fld!(c, CH_INFO, *mut char_info)
}

#[inline(always)]
unsafe fn equip(c: *mut Character, i: usize) -> *mut item_info {
    fld!(c, CH_EQUIPMENT + 8 * i, *mut item_info)
}

#[inline(always)]
unsafe fn itype(it: *mut item_info) -> *mut ItemType {
    fld!(it, II_TYPE, *mut ItemType)
}

#[inline(always)]
unsafe fn ctype(c: *mut Character) -> i32 {
    fld!(c, CH_TYPE, i32)
}

#[inline(always)]
unsafe fn handle(c: *mut Character) -> i32 {
    fld!(c, CH_HANDLE, i32)
}

#[inline(always)]
unsafe fn level(c: *mut Character) -> i32 {
    fld!(c, CH_LEVEL, i16) as i32
}

#[inline(always)]
unsafe fn species(c: *mut Character) -> i32 {
    fld!(info_of(c), CI_SPECIES, i32)
}

#[inline(always)]
unsafe fn cur_move_variant(c: *mut Character) -> i32 {
    fld!(fld!(c, CH_CUR_MOVE, *mut move_info), MV_VARIANT, i32)
}

#[inline(always)]
unsafe fn material(i: i32) -> *mut u8 {
    (addr_of!(materials) as *mut u8).offset(i as isize * MAT_SIZE as isize)
}

#[inline(always)]
unsafe fn spell_flags(spell: i32) -> u32 {
    fld!((addr_of!(spells) as *mut u8).offset(spell as isize * SPELL_SIZE as isize), SPELL_FLAGS, u32)
}

/// MP_HOST / MP_CLIENT of game/combat.cpp.
#[inline(always)]
unsafe fn mp_host() -> bool {
    (game_flags & 2) != 0 && !mp_local_player.is_null() && (fld!(mp_local_player, MP_FLAGS, u32) & 1) != 0
}

#[inline(always)]
unsafe fn mp_client() -> bool {
    (game_flags & 2) != 0 && !mp_local_player.is_null() && (fld!(mp_local_player, MP_FLAGS, u32) & 1) == 0
}

/// vector3::len() of the 64-bit build: sqrt of the double sum, rounded to float.
#[inline(always)]
fn v3_len(v: &vector3) -> f32 {
    sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32
}

/// vector3::dot(): the double sum x, y, z, rounded at the return.
#[inline(always)]
fn v3_dot(a: &vector3, b: &vector3) -> f32 {
    (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
}

#[inline(always)]
fn zero_v3() -> vector3 {
    vector3 { x: 0.0, y: 0.0, z: 0.0 }
}

#[inline(always)]
fn zero_m3() -> matrix {
    matrix { rvec: zero_v3(), uvec: zero_v3(), fvec: zero_v3() }
}

// ---- 0x463540 - 0x463f80 ------------------------------------------------------------------------------------------

/// 0x463540 living_combat::send_net.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_send_net(this: *mut living_combat, state_arg: bool, special: bool) {
    count(F_SEND_NET);
    let t = this;
    let (a, b, variant, defence, skill_id);
    match (*t).state {
        COMBAT_ATTACKING => {
            a = handle((*t).owner);
            b = handle((*(*t).opponent).owner);
            variant = (*t).move_variant;
            defence = (*(*t).opponent).defense_move;
            skill_id = (*t).skill;
        }
        COMBAT_SPECIAL => {
            a = handle((*t).owner);
            b = handle((*(*t).opponent).owner);
            variant = 0x20;
            defence = (*(*t).opponent).defense_move;
            skill_id = (*t).skill;
        }
        _ => {
            a = handle((*(*t).opponent).owner);
            b = handle((*t).owner);
            variant = (*(*t).opponent).move_variant;
            defence = (*t).defense_move;
            skill_id = (*(*t).opponent).skill;
        }
    }
    rsc_send_living_combat(a, b, variant, defence, state_arg, skill_id, special);
}

/// 0x4635e0 living_combat::reset.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_reset(this: *mut living_combat) {
    count(F_RESET);
    let t = this;
    (*t).state = COMBAT_IDLE;
    (*t).target = -1;
    (*t).anim = 0;
    (*t).defense_move = null_mut();
    (*t).opponent = null_mut();
    (*t).move_variant = 0;
    (*t).chain_skill = SKILL_NONE;
    (*t).skill = SKILL_NONE;
    (*t).cooldown = 0.0;
    (*t).chain_learn = false;
    (*t).attack_turn = false;
    (*t).chain_count = 0;
    (*t).chain_index = 0;
    (*t).last_chain_skill = SKILL_NONE;
}

/// 0x463620 living_combat::play_attack.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_play_attack(this: *mut living_combat, m: *mut move_info) {
    count(F_PLAY_ATTACK);
    let t = this;
    (*t).anim = rsc_play_move((*t).owner, m, 1.0, false, false, false);
    (*t).state = if (*t).anim != -1 { COMBAT_ATTACKING } else { COMBAT_IDLE };
}

/// 0x463660 living_combat::play_special.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_play_special(this: *mut living_combat, m: *mut move_info) {
    count(F_PLAY_SPECIAL);
    let t = this;
    (*t).anim = rsc_play_move((*t).owner, m, 1.0, false, false, false);
    (*t).state = if (*t).anim != -1 { COMBAT_SPECIAL } else { COMBAT_IDLE };
}

/// 0x4636a0 living_combat::play_flinch_secondary.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_play_flinch_secondary(this: *mut living_combat, variant: i32) {
    count(F_PLAY_FLINCH_SECONDARY);
    let t = this;
    if rsc_ai_is_mode((*t).owner, AI_STATE_DISABLED, 0x2e) {
        (*t).state = COMBAT_IDLE;
        return;
    }
    let mut category = 4;
    if ctype((*t).owner) == 7 && (fld!((*t).owner, CH_FLAGS, u32) & 1) == 0 {
        category = 5;
    }
    let m = rsc_find_move_alt((*t).owner, category, variant);
    if m.is_null() {
        (*t).state = COMBAT_IDLE;
        return;
    }
    (*t).flinch_anim = rsc_play_move((*t).owner, m, 1.0, false, true, false);
    (*t).state = if (*t).flinch_anim == -1 { COMBAT_IDLE } else { COMBAT_REACTING };
}

/// 0x463730 living_combat::play_flinch.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_play_flinch(this: *mut living_combat, variant: i32) {
    count(F_PLAY_FLINCH);
    let t = this;
    if rsc_ai_is_mode((*t).owner, AI_STATE_DISABLED, 0x2e) {
        (*t).state = COMBAT_IDLE;
        return;
    }
    if ctype((*t).owner) == 9 && !rsc_character_is_not_boss((*t).owner) {
        return;
    }
    let mut category = 4;
    if ctype((*t).owner) == 7 && (fld!((*t).owner, CH_FLAGS, u32) & 1) == 0 {
        category = 5;
    }
    let m = rsc_find_move_alt((*t).owner, category, variant);
    if m.is_null() {
        (*t).state = COMBAT_IDLE;
        return;
    }
    (*t).anim = rsc_play_move((*t).owner, m, 1.0, false, true, false);
    (*t).state = if (*t).anim == -1 { COMBAT_IDLE } else { COMBAT_REACTING };
}

/// 0x4637d0 living_combat::pick_parry.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_pick_parry(this: *mut living_combat) {
    count(F_PICK_PARRY);
    let t = this;
    if !(*t).opponent.is_null() && !(*(*t).opponent).owner.is_null()
        && !fld!((*(*t).opponent).owner, CH_CUR_MOVE, *mut move_info).is_null()
    {
        let mut m = rsc_find_move_alt((*t).owner, 2, cur_move_variant((*(*t).opponent).owner));
        (*t).defense_move = m;
        if m.is_null() {
            m = rsc_find_move((*t).owner, 2, 0);
            (*t).defense_move = m;
        }
        if !m.is_null() {
            (*t).state = COMBAT_DEFENCE;
            return;
        }
    }
    (*t).state = COMBAT_IDLE;
}

/// 0x463830 living_combat::pick_dodge.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_pick_dodge(this: *mut living_combat) {
    count(F_PICK_DODGE);
    let t = this;
    (*t).defense_move = rsc_find_move((*t).owner, 3, 0);
    (*t).state = if (*t).defense_move.is_null() { COMBAT_IDLE } else { COMBAT_DEFENCE };
}

/// 0x463860 living_combat::queue_counter_attack (the message goes to string_buffer only).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_queue_counter_attack(this: *mut living_combat) {
    count(F_QUEUE_COUNTER_ATTACK);
    let t = this;
    if rsc_get_skill((*t).owner, SKILL_COUNTER_ATTACK) > 0.0 && frand() <= rsc_get_skill((*t).owner, SKILL_COUNTER_ATTACK) {
        (*t).chain_skill = SKILL_COUNTER_ATTACK;
        rsc_counter_message((*t).owner);
    }
}

/// 0x4638c0 living_combat::play_defense.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_play_defense(this: *mut living_combat) {
    count(F_PLAY_DEFENSE);
    let t = this;
    if !rsc_ai_is_mode((*t).owner, AI_STATE_DISABLED, 0x2e) {
        (*t).anim = rsc_play_move((*t).owner, (*t).defense_move, 1.0, false, false, false);
        if (*t).anim != -1 {
            (*t).state = COMBAT_REACTING;
            return;
        }
    }
    (*t).state = COMBAT_IDLE;
}

/// 0x463910 living_combat::fire_weapon_missile: the arrow from the weapon's "$missile" tag through the hand bone.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_fire_weapon_missile(this: *mut living_combat) -> bool {
    count(F_FIRE_WEAPON_MISSILE);
    let t = this;
    let owner = (*t).owner;
    let ofs = zero_v3();
    let weapon = equip(owner, 5);
    if weapon.is_null() {
        return false;
    }
    let bone = fld!(info_of(owner), CI_UNK168, i16) as i32;
    let mesh = fld!(itype(weapon), IT_MESH, *mut u8);
    let tag = rsc_vim_find_tag(mesh, b"$missile\0".as_ptr());
    if tag < 0 {
        return false;
    }
    let (mut tag_pos, mut bone_pos) = (zero_v3(), zero_v3());
    let (mut tag_orient, mut bone_orient, mut rot, mut orient) = (zero_m3(), zero_m3(), zero_m3(), zero_m3());
    rsc_vim_get_tag_transform(fld!(itype(equip(owner, 5)), IT_MESH, *mut u8), tag, &mut tag_pos, &mut tag_orient);
    rsc_get_bone_transform(owner, &mut bone_pos, &mut bone_orient, bone);
    let mut bone_m = matrix43 { m: [[0.0; 3]; 4] };
    let mut tag_m = matrix43 { m: [[0.0; 3]; 4] };
    let mut world = matrix43 { m: [[0.0; 3]; 4] };
    rsc_m43_pos_rot(&mut bone_m, &bone_pos, &bone_orient);
    rsc_m43_pos_rot(&mut tag_m, &tag_pos, &tag_orient);
    rsc_m43_mul(&mut world, &tag_m, &bone_m);
    rsc_m43_get_rotation(&world, &mut rot);
    let mut p = vector3 { x: world.m[3][0], y: world.m[3][1], z: world.m[3][2] };
    rsc_m3_mul(&mut orient, orient_of(owner), &rot);
    rsc_v3_unrotate(&mut p, orient_of(owner));
    let op = *pos_of(owner);
    p.x += op.x;
    p.y += op.y;
    p.z += op.z;
    p.x += ofs.x;
    p.y += ofs.y;
    p.z += ofs.z;
    let sp = if species(owner) == 0x58 { SPELL_FIRE_ARROW } else { SPELL_GENERIC_ARROW };
    rsc_spell_fire_missile(sp, -1, owner, (*(*t).opponent).owner, &p, &orient);
    true
}

/// 0x463b40 living_combat::attack_rating: weapon (or unarmed) damage + 3 x level.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_attack_rating(this: *mut living_combat) -> f32 {
    count(F_ATTACK_RATING);
    let owner = (*this).owner;
    let weapon = equip(owner, 5);
    if !weapon.is_null() {
        return (level(owner) * 3 + fld!(itype(weapon), IT_DAMAGE, u16) as i32) as f32;
    }
    (fld!(info_of(owner), CI_DAMAGE, u16) as i32 + level(owner) * 3) as f32
}

/// 0x463b90 living_combat::weapon_skill: clamped to [0, 1].
#[no_mangle]
pub unsafe extern "C" fn rs_combat_weapon_skill(this: *mut living_combat) -> f32 {
    count(F_WEAPON_SKILL);
    let owner = (*this).owner;
    let weapon = equip(owner, 5);
    let s = rsc_get_skill(owner, if !weapon.is_null() { fld!(itype(weapon), IT_WEAPON_SKILL, i32) } else { 0 });
    if s <= 0.0 {
        return 0.0;
    }
    if s >= 1.0 {
        return 1.0;
    }
    s
}

/// 0x463be0 living_combat::has_weapon_skill.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_has_weapon_skill(this: *mut living_combat) -> bool {
    count(F_HAS_WEAPON_SKILL);
    rs_combat_weapon_skill(this) > 0.0
}

/// 0x463c00 living_combat::speed_share.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_speed_share(this: *mut living_combat, other: *mut living_combat) -> f32 {
    count(F_SPEED_SHARE);
    let t = this;
    let o = other;
    let mut mine = rsc_get_skill((*t).owner, SKILL_SPEED);
    let mut theirs = rsc_get_skill((*o).owner, SKILL_SPEED);
    if mine == 0.0 && theirs == 0.0 {
        return 0.5;
    }
    if rsc_skill_allowed((*o).owner, SKILL_DOUBLE_ATTACK) {
        theirs = ((w(rsc_get_skill((*o).owner, SKILL_DOUBLE_ATTACK)) + 1.0) * w(theirs)) as f32;
    }
    if rsc_skill_allowed((*t).owner, SKILL_DOUBLE_ATTACK) {
        mine = ((w(rsc_get_skill((*t).owner, SKILL_DOUBLE_ATTACK)) + 1.0) * w(mine)) as f32;
    }
    if (*t).owner == cur_character && rsc_config_combat_flag() {
        mine *= 1.25;
    } else if (*o).owner == cur_character && rsc_config_combat_flag() {
        theirs *= 1.25;
    }
    if (*t).attack_turn && (*o).owner == cur_character && rsc_config_combat_flag() {
        return 0.0;
    }
    (w(mine) / (w(theirs) + w(mine))) as f32
}

/// 0x463d00 living_combat::ai_choose_special.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_ai_choose_special(this: *mut living_combat) {
    count(F_AI_CHOOSE_SPECIAL);
    let t = this;
    let mut list = [0i32; 0x24];
    let mut n: i32;
    if (*t).owner == cur_character {
        return;
    }
    if frand() > 0.2 {
        return;
    }
    if ctype((*t).owner) == 7 {
        if rsc_get_skill((*t).owner, SKILL_DOUBLE_ATTACK) <= 0.0 {
            return;
        }
        list[0] = SKILL_DOUBLE_ATTACK;
        n = 1;
    } else {
        n = 0;
        for i in 0..0x24 {
            if !rsc_skill_is_combat_special(i) {
                continue;
            }
            if rsc_get_skill((*t).owner, i) <= 0.0 {
                continue;
            }
            let opp = (*t).opponent;
            if i == SKILL_KICK {
                if (*opp).target != handle((*t).owner) {
                    continue;
                }
            } else if i == SKILL_TRIP {
                if rsc_ai_is_mode((*opp).owner, AI_STATE_DISABLED, 0x2d) {
                    continue;
                }
                if fld!(info_of((*opp).owner), CI_FLAGS, u32) & 0x8 != 0 {
                    continue;
                }
            } else if i == SKILL_PUSH && fld!(info_of((*opp).owner), CI_FLAGS, u32) & 0x10 != 0 {
                continue;
            }
            list[n as usize] = i;
            n += 1;
        }
        if n == 0 {
            return;
        }
    }
    (*t).chain_skill = list[(rsc_rand() % n) as usize];
}

/// 0x463e20 living_combat::pick_attack_move (the argument is not read).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_pick_attack_move(this: *mut living_combat, _allow_any: i32) -> *mut move_info {
    count(F_PICK_ATTACK_MOVE);
    let t = this;
    let prev = (*t).move_variant;
    let mut moves: [*mut move_info; 10] = [null_mut(); 10];
    let a = *pos_of((*(*t).opponent).owner);
    let b = *pos_of((*t).owner);
    let mut d = vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z };
    d.y = 0.0;
    rsc_v3_normalize(&mut d);
    if v3_dot(&d, &(*orient_of((*t).owner)).fvec) < 0.95 {
        return null_mut();
    }
    let mut cls = 0;
    let weapon = equip((*t).owner, 5);
    if (game_flags & 2) != 0 && !weapon.is_null() {
        cls = fld!(itype(weapon), IT_WEAPON_CLASS, i32);
    }
    let n = rsc_charinfo_collect_moves(moves.as_mut_ptr(), 0xa, info_of((*t).owner), 0, (*t).move_variant, cls);
    if n == 0 {
        return null_mut();
    }
    // floor(frand() * n): the product in double. frand() < 1, so the index is below n (the C++ has no bound
    // either: charinfo_collect_moves does not check its max, 10).
    let m = *moves.as_ptr().offset(floor_i32(w(frand()) * n as f64) as isize);
    if prev == 0 && n == 1 {
        (*t).move_variant = 0;
    } else {
        (*t).move_variant = fld!(m, MV_ID, i32);
    }
    m
}

/// 0x463f30 living_combat::begin_attack.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_begin_attack(this: *mut living_combat) {
    count(F_BEGIN_ATTACK);
    (*this).skill = SKILL_NONE;
    rs_combat_ai_choose_special(this);
    if (*this).chain_skill != SKILL_NONE {
        rs_combat_play_skill_attack(this);
        (*this).chain_skill = SKILL_NONE;
        return;
    }
    let m = rs_combat_pick_attack_move(this, 1);
    if !m.is_null() {
        rs_combat_play_attack(this, m);
    }
}

/// 0x463f70 living_combat::begin_attack_thunk.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_begin_attack_thunk(this: *mut living_combat) {
    count(F_BEGIN_ATTACK_THUNK);
    rs_combat_begin_attack(this);
}

/// 0x463f80 living_combat::ranged_attack.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_ranged_attack(this: *mut living_combat) {
    count(F_RANGED_ATTACK);
    let owner = (*this).owner;
    let m = if species(owner) != 0x58 {
        rsc_charinfo_find_move(info_of(owner), 0xb, 0x20, true)
    } else {
        rsc_phoenix_select_ranged_move(owner)
    };
    if !m.is_null() {
        rs_combat_play_special(this, m);
    }
}

/// 0x463fc0 living_combat_test_defense.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_test_defense(c: *mut living_combat, opp: *mut living_combat) -> bool {
    count(F_TEST_DEFENSE);
    let saved = (*c).opponent;
    (*c).opponent = opp;
    rs_combat_roll_defense(opp, c, true);
    let hits = (*c).hits;
    (*c).opponent = saved;
    hits > 0
}

/// 0x463ff0 living_combat_resolve_hit_vs.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_resolve_hit_vs(c: *mut living_combat, opp: *mut living_combat) -> bool {
    count(F_RESOLVE_HIT_VS);
    let saved = (*c).opponent;
    (*c).opponent = opp;
    let r = rs_combat_resolve_hit(c);
    (*c).opponent = saved;
    r
}

// ---- 0x464100 - 0x464cb0 ------------------------------------------------------------------------------------------

/// The status adjustments of an attacker's hit value (roll_defense's weapon and serpent-whip cases).
unsafe fn hit_status_mods(att: *mut living_combat, mut hit: f32) -> f32 {
    if rsc_has_status((*att).owner, STATUS_BLIND) {
        hit *= 0.3;
    }
    if rsc_has_status((*att).owner, 7) {
        hit += 0.2;
    }
    if rsc_has_status((*(*att).opponent).owner, 7) {
        hit += 0.1;
    }
    if rsc_has_status((*(*att).opponent).owner, 8) {
        hit *= 0.5;
    }
    if rsc_has_status((*att).owner, STATUS_CRIPPLE) {
        hit -= 0.2;
    }
    hit
}

/// 0x464100 living_combat::roll_defense: the defender (this) rolls parry and dodge against the attacker's hit value.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_roll_defense(this: *mut living_combat, att: *mut living_combat, simulate: bool) {
    count(F_ROLL_DEFENSE);
    (*att).hits = 0;
    if !simulate {
        (*this).move_variant = 0;
    }
    let owner = (*this).owner;
    let mut parry = rsc_get_skill(owner, SKILL_PARRY);
    if parry <= 0.0 {
        parry = 0.0;
    }
    let mut dodge = rsc_get_skill(owner, SKILL_DODGE);
    if dodge <= 0.0 {
        dodge = 0.0;
    }
    let mut hit: f32 = 0.0;
    let askill = (*att).skill;
    match askill {
        SKILL_AXESPIN | SKILL_EARTHSHAKER | SKILL_MEND | SKILL_STEELSKIN | SKILL_OVERPOWER | SKILL_BLESS
        | SKILL_REVITALIZE | SKILL_PRAYER => {
            hit = 1.0;
            parry = 0.0;
            dodge = 0.0;
        }
        SKILL_COUNTER_ATTACK => {
            parry = 0.0;
            dodge = 0.0;
        }
        SKILL_DOUBLE_ATTACK | SKILL_BLINDNESS_STAB | SKILL_ARM_SLICE | SKILL_LEG_SWIPE | SKILL_DESPERATION
        | SKILL_STAMINA_BURST | SKILL_ADDED_BLOW | SKILL_LIFE_LEECH | SKILL_MIND_DRAIN | SKILL_SACRIFICE
        | SKILL_CONFUSION | SKILL_SILENCE | SKILL_MUG | SKILL_NONE => {
            hit = rs_combat_weapon_skill(att);
            hit = hit_status_mods(att, hit);
            if 0.0 > hit {
                hit = 0.0;
            }
        }
        SKILL_ICY_TOUCH => hit = rsc_get_skill((*att).owner, SKILL_ICE),
        SKILL_BURNING_HANDS => hit = rsc_get_skill((*att).owner, SKILL_FIRE),
        SKILL_SHOCKING_GRASP => hit = rsc_get_skill((*att).owner, SKILL_ENERGY),
        SKILL_SERPENT_WHIP | SKILL_SERPENT_WHIP_TRIP => {
            hit = rsc_get_skill((*att).owner, askill);
            hit = hit_status_mods(att, hit);
            if hit >= 0.95 {
                hit = 0.95;
            }
        }
        SKILL_PUSH | SKILL_KICK | SKILL_TRIP | SKILL_SERPENT_WHIP_PUSH | SKILL_SERPENT_WHIP_MULTI => {
            hit = rsc_get_skill((*att).owner, askill);
            parry = 0.0;
        }
        SKILL_BACKSTAB => {
            if !rsc_ai_is_mode((*(*att).opponent).owner, AI_STATE_COMBAT, -1) {
                dodge = 0.0;
            }
            parry = 0.0;
            // float * int: the int is converted and the product rounded once (one operation). 1500 / level is C's
            // int division (a level of 0 faults in both).
            hit = rsc_get_skill((*att).owner, askill) * (1500 / level(owner)) as f32;
            if hit >= 0.95 {
                hit = 0.95;
            }
        }
        SKILL_AIMED_ATTACK_EYES | SKILL_AIMED_ATTACK_ARMS | SKILL_AIMED_ATTACK_LEGS => {
            parry = 0.0;
            dodge = 0.0;
            hit = rsc_get_skill((*att).owner, askill) * (1500 / level(owner)) as f32;
            if hit >= 0.95 {
                hit = 0.95;
            }
        }
        _ => {}
    }
    if simulate {
        parry = 0.0;
    }
    if rsc_has_status(owner, STATUS_SLOW) || rsc_ai_is_disabled_any(owner) {
        dodge -= 0.2;
        if 0.0 > dodge {
            dodge = 0.0;
        }
    }
    dodge *= 0.5;
    if fld!(owner, CH_LOCO_BLEND, f32) > 0.5 {
        dodge = 0.0;
    }
    let d = dodge;
    let total = if NAIVE { hit + d + parry } else { (w(hit) + w(d) + w(parry)) as f32 };
    let (parry_chance, dodge_chance) = if total > 0.0 { (parry / total, d / total) } else { (0.0f32, 0.0f32) };
    let mut r = frand();
    if Super_power && ctype((*att).owner) == 7 {
        r = 1.0;
    }
    if !simulate {
        if r < parry_chance {
            rs_combat_pick_parry(this);
        } else if w(r) < w(dodge_chance) + w(parry_chance) {
            rs_combat_pick_dodge(this);
        } else {
            (*this).state = COMBAT_HIT;
            (*att).hits += 1;
        }
    } else if askill == SKILL_BACKSTAB && r < hit {
        (*att).hits += 1;
    } else if r >= dodge_chance {
        (*att).hits += 1;
    }
    if (*att).skill == SKILL_DOUBLE_ATTACK && w(frand()) >= w(dodge_chance) + w(parry_chance) {
        if !simulate {
            (*this).state = COMBAT_HIT;
            (*this).defense_move = null_mut();
        }
        (*att).hits += 1;
    }
}

/// 0x4645f0 living_combat::play_skill_attack.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_play_skill_attack(this: *mut living_combat) {
    count(F_PLAY_SKILL_ATTACK);
    let owner = (*this).owner;
    let m = match (*this).chain_skill {
        SKILL_KICK => rsc_find_move(owner, 1, 0x66),
        SKILL_TRIP => rsc_find_move(owner, 1, 0x67),
        SKILL_PUSH => rsc_find_move(owner, 1, 0x68),
        SKILL_AXESPIN => rsc_find_move(owner, 0, 0x77),
        SKILL_EARTHSHAKER => rsc_find_move(owner, 0, 0x78),
        SKILL_MEND | SKILL_STEELSKIN | SKILL_OVERPOWER | SKILL_BLESS | SKILL_REVITALIZE | SKILL_PRAYER => {
            rsc_find_move(owner, 0, 0x79)
        }
        SKILL_COUNTER_ATTACK | SKILL_DOUBLE_ATTACK => rsc_find_move(owner, 1, 0x69),
        SKILL_AIMED_ATTACK_EYES | SKILL_AIMED_ATTACK_ARMS | SKILL_AIMED_ATTACK_LEGS | SKILL_BLINDNESS_STAB
        | SKILL_ARM_SLICE | SKILL_LEG_SWIPE | SKILL_DESPERATION | SKILL_STAMINA_BURST | SKILL_ADDED_BLOW
        | SKILL_LIFE_LEECH | SKILL_MIND_DRAIN | SKILL_MEDEVAN_TECHNIQUE | SKILL_ICY_TOUCH | SKILL_BURNING_HANDS
        | SKILL_SHOCKING_GRASP | SKILL_SACRIFICE | SKILL_CONFUSION | SKILL_SILENCE | SKILL_MUG => {
            rs_combat_pick_attack_move(this, 0)
        }
        _ => null_mut(),
    };
    if m.is_null() {
        (*this).state = COMBAT_IDLE;
        return;
    }
    (*this).skill = (*this).chain_skill;
    rs_combat_play_attack(this, m);
}

/// COMBAT_PICK_CHAIN: the player's chain attack from the four configured slots.
unsafe fn pick_chain(rec: *mut living_combat) {
    let c = frand();
    let mut s = if c < 0.25 {
        rsc_get_chain_skill(0)
    } else if c < 0.5 {
        rsc_get_chain_skill(1)
    } else if c < 0.75 {
        rsc_get_chain_skill(3)
    } else {
        rsc_get_chain_skill(2)
    };
    if s == SKILL_NONE {
        s = SKILL_ADDED_BLOW;
    }
    (*rec).chain_skill = s;
    rsc_learn_chain_skill(s, 0);
    rsc_chain_message(s);
}

/// combat_mp_host / combat_mp_client (the local player's role).
unsafe fn combat_mp_host() -> bool {
    let p = mp_local_player;
    !p.is_null() && (fld!(p, MP_FLAGS, u32) & 1) != 0
}

unsafe fn combat_mp_client() -> bool {
    let p = mp_local_player;
    !p.is_null() && (fld!(p, MP_FLAGS, u32) & 1) == 0
}

/// 0x464700 living_combat::resolve_exchange: one round of a melee exchange.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_resolve_exchange(this: *mut living_combat, one_sided: bool) {
    count(F_RESOLVE_EXCHANGE);
    if (game_flags & 2) != 0 {
        if combat_mp_client() {
            if !one_sided {
                if !rsc_is_locally_controlled((*this).owner) && !rsc_is_locally_controlled((*(*this).opponent).owner) {
                    return;
                }
            } else if !rsc_is_locally_controlled((*this).owner) {
                return;
            }
        } else if combat_mp_host() {
            if !(one_sided && rsc_is_locally_controlled((*this).owner))
                && (!rsc_is_locally_controlled((*this).owner) || !rsc_is_locally_controlled((*(*this).opponent).owner))
            {
                return;
            }
        } else {
            return;
        }
        rsc_print_local_combat((*this).owner, (*(*this).opponent).owner);
    }
    (*this).defense_move = null_mut();
    if !one_sided {
            (*(*this).opponent).defense_move = null_mut();
        let r = frand();
        let mut share = rs_combat_speed_share(this, (*this).opponent);
        if !rsc_config_combat_flag() {
            if (*this).chain_learn {
                (*this).chain_learn = false;
                share = 1.0;
                rsc_learn_chain_skill((*this).chain_skill, (*this).chain_count);
            } else if (*(*this).opponent).chain_learn {
                (*(*this).opponent).chain_learn = false;
                share = 0.0;
                rsc_learn_chain_skill((*(*this).opponent).chain_skill, (*(*this).opponent).chain_count);
            } else {
                (*this).last_chain_skill = SKILL_NONE;
                if (*this).owner == cur_character || (*(*this).opponent).owner == cur_character {
                    share = if (*this).attack_turn { 0.0 } else { 1.0 };
                }
            }
        }
        if (*this).chain_skill == SKILL_COUNTER_ATTACK {
            share = 1.0;
        } else if (*(*this).opponent).chain_skill == SKILL_COUNTER_ATTACK {
            share = 0.0;
        }
        let (att, def) = if r <= share { (this, (*this).opponent) } else { ((*this).opponent, this) };
        if rsc_config_combat_flag() && (*att).owner == cur_character && (*att).attack_turn {
            pick_chain(att);
        }
        if (*this).chain_skill != SKILL_COUNTER_ATTACK {
            (*att).attack_turn = true;
            (*def).attack_turn = false;
        } else if (*att).owner == cur_character {
            rsc_hud_counterattack();
        }
        (*def).last_chain_skill = SKILL_NONE;
        (*def).chain_count = 0;
        (*def).chain_index = 0;
        rs_combat_begin_attack(att);
        if (*att).state != COMBAT_IDLE {
            rs_combat_roll_defense(def, att, false);
        } else {
            rs_combat_begin_attack(def);
            if (*def).state != COMBAT_IDLE {
                rs_combat_roll_defense(att, def, false);
            }
        }
    } else {
        if !rsc_config_combat_flag() {
            if (*this).chain_learn {
                (*this).chain_learn = false;
            } else {
                (*this).last_chain_skill = SKILL_NONE;
                (*this).chain_count = 0;
                (*this).chain_index = 0;
            }
        } else if (*this).owner == cur_character && (*this).attack_turn {
            pick_chain(this);
        }
        if rsc_ai_is_attacking((*this).owner) {
            rs_combat_begin_attack_thunk(this);
        } else {
            rs_combat_ranged_attack(this);
        }
        if (*this).state != COMBAT_IDLE {
            rs_combat_roll_defense((*this).opponent, this, true);
        }
        if ctype((*(*this).opponent).owner) == 7 {
            rsc_combat_mode_set(true);
        }
    }
    if (game_flags & 2) != 0 {
        let st = (*this).state;
            let special = if st == COMBAT_ATTACKING || st == COMBAT_SPECIAL {
            st == COMBAT_SPECIAL
        } else if !(*this).opponent.is_null() && ((*(*this).opponent).state == COMBAT_ATTACKING || (*(*this).opponent).state == COMBAT_SPECIAL) {
            (*(*this).opponent).state == COMBAT_SPECIAL
        } else {
            return;
        };
        rs_combat_send_net(this, one_sided, special);
    }
}

/// 0x464cb0 living_combat::defense_in_time.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_defense_in_time(this: *mut living_combat) -> bool {
    count(F_DEFENSE_IN_TIME);
    let mine = rsc_move_get_trigger_time((*this).defense_move, 7);
    let theirs = rsc_move_trigger_time_left((*(*this).opponent).owner, 7);
    theirs < 0.0 || !(mine < theirs)
}

/// 0x464d00 combat_position_modifier.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_position_modifier(attacker: *mut Character, defender: *mut Character) -> f32 {
    count(F_POSITION_MODIFIER);
    let ap = *pos_of(attacker);
    let dp = *pos_of(defender);
    let mut m: f32 = 0.0;
    if if NAIVE { dp.y + 0.25 < ap.y } else { w(dp.y) + w(0.25) < w(ap.y) } {
        m = 0.25;
    }
    if w(dp.y) - w(0.25) > w(ap.y) {
        m -= 0.25;
    }
    let mut d = vector3 { x: dp.x - ap.x, y: dp.y - ap.y, z: dp.z - ap.z };
    rsc_v3_normalize(&mut d);
    let fv = (*orient_of(defender)).fvec;
    let fz = d.z * fv.z;
    let fy = d.y * fv.y;
    let fx = d.x * fv.x;
    let facing = (w(fz) + w(fy) + w(fx)) as f32;
    if rsc_ai_is_mode(defender, AI_STATE_DISABLED, 0x2d) {
        return m + 0.5;
    }
    if facing >= 0.0 {
        return m + 0.15;
    }
    m
}

/// 0x464de0 living_combat::get_protection.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_get_protection(this: *mut living_combat) -> f32 {
    count(F_GET_PROTECTION);
    let c = (*this).owner;
    let (e3, e4, e7, e8, e6) = (equip(c, 3), equip(c, 4), equip(c, 7), equip(c, 8), equip(c, 6));
    let lvl = w(level(c) as f32) * w(0.01);
    let prot: f32;
    if e3.is_null() && e4.is_null() && e7.is_null() && e8.is_null() && e6.is_null() {
        prot = (w(rsc_get_skill(c, SKILL_PROTECTION)) + lvl) as f32;
    } else {
        let part = |e: *mut item_info| -> f32 {
            if e.is_null() {
                0.0
            } else {
                let ty = itype(e);
                fld!(material(fld!(ty, IT_MATERIAL, i32)), MAT_PROTECTION_MULT, f32) * fld!(ty, IT_PROTECTION, f32)
            }
        };
        let (p3, p4, p7, p8, p6) = (part(e3), part(e4), part(e7), part(e8), part(equip(c, 6)));
        prot = if NAIVE {
            level(c) as f32 * 0.01 + p6 + p8 + p7 + p4 + p3
        } else {
            (lvl + w(p6) + w(p8) + w(p7) + w(p4) + w(p3)) as f32
        };
    }
    if rsc_has_status(c, STATUS_BLESS) {
        return rsc_status_value((*this).owner, STATUS_BLESS) + prot;
    }
    prot
}

/// The skills whose melee_damage changes the world (hit points, AP, gold, spells, sounds, messages): the check mode
/// runs melee_damage in C++ only for them.
#[no_mangle]
pub extern "C" fn rs_combat_melee_damage_has_effects(skill: i32) -> bool {
    matches!(
        skill,
        SKILL_LIFE_LEECH | SKILL_MIND_DRAIN | SKILL_SACRIFICE | SKILL_CONFUSION | SKILL_MUG | SKILL_AXESPIN
            | SKILL_EARTHSHAKER | SKILL_MEND | SKILL_STEELSKIN | SKILL_OVERPOWER | SKILL_BLESS | SKILL_REVITALIZE
            | SKILL_PRAYER
    )
}

/// COMBAT_SELF_CAST: through the spell request on the multiplayer host, directly otherwise.
unsafe fn self_cast(owner: *mut Character, spell: i32, direct: impl FnOnce()) {
    if mp_host() {
        rsc_self_cast_mp(owner, spell);
    } else if (game_flags & 1) != 0 {
        direct();
    }
}

/// 0x464f50 living_combat::melee_damage (the argument is not read).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_melee_damage(this: *mut living_combat, _unused: i32) -> f32 {
    count(F_MELEE_DAMAGE);
    let t = this;
    let owner = (*t).owner;
    let mut damage_type = -1;
    let mut elemental = -1;
    let n = rsc_party_count_active();
    let mut party: f32 = 0.0;
    let opp_owner = (*(*t).opponent).owner;
    if rsc_has_status(opp_owner, 8) && frand() < 0.25 {
        return 0.0;
    }
    let mut prot = rs_combat_get_protection((*t).opponent) * 0.5;
    if prot >= 0.75 {
        prot = 0.75;
    }
    let mut dmg: f32 = 0.0;
    let skill = (*t).skill;
    match skill {
        SKILL_COUNTER_ATTACK | SKILL_DOUBLE_ATTACK | SKILL_BACKSTAB | SKILL_AIMED_ATTACK_EYES
        | SKILL_AIMED_ATTACK_ARMS | SKILL_AIMED_ATTACK_LEGS | SKILL_BLINDNESS_STAB | SKILL_ARM_SLICE
        | SKILL_LEG_SWIPE | SKILL_DESPERATION | SKILL_STAMINA_BURST | SKILL_ADDED_BLOW | SKILL_LIFE_LEECH
        | SKILL_MIND_DRAIN | SKILL_ICY_TOUCH | SKILL_BURNING_HANDS | SKILL_SHOCKING_GRASP | SKILL_SACRIFICE
        | SKILL_CONFUSION | SKILL_SILENCE | SKILL_AXESPIN | SKILL_MUG | SKILL_NONE => {
            let mut base: f32;
            let mat: f32;
            let weapon = equip(owner, 5);
            if !weapon.is_null() && (fld!(info_of(owner), CI_FLAGS, u32) & 0x200) == 0 {
                let ty = itype(weapon);
                base = (fld!(ty, IT_DAMAGE, u16) as f32) * 0.1;
                mat = fld!(material(fld!(ty, IT_MATERIAL, i32)), MAT_DAMAGE_MULT, f32);
                damage_type = fld!(ty, IT_DAMAGE_TYPE, i32);
                elemental = fld!(ty, IT_ELEMENTAL, i32);
            } else {
                damage_type = 6;
                base = (fld!(info_of(owner), CI_DAMAGE, u16) as f32) * 0.1;
                if species(owner) == 0xb0 {
                    damage_type = 4;
                }
                mat = 0.0;
            }
            if rsc_has_status(owner, STATUS_POWER) {
                base += base;
            }
            dmg = ((w(level(owner) as f32) * w(0.5) + 1.0) * (w(mat) + w(base))) as f32;
            if n < 3 {
                party = 0.0;
            } else if n == 3 {
                party = 0.2;
            } else if n == 4 {
                party = 0.4;
            } else if n == 5 {
                party = 0.6;
            }
            if ctype(owner) == 7 {
                party = -party;
            }
            dmg = if NAIVE {
                (frand() - 0.5 + party) * dmg * 0.6 + dmg
            } else {
                ((w(frand()) - w(0.5) + w(party)) * w(dmg) * w(0.6) + w(dmg)) as f32
            };
            if species(owner) == 0x91 {
                dmg += dmg;
            }
            if skill == SKILL_BACKSTAB {
                if ctype(owner) == 9 || (fld!(owner, CH_FLAGS, u32) & 0x40) != 0 {
                    dmg += dmg;
                } else {
                    dmg = ((w(rsc_get_skill(owner, SKILL_BACKSTAB)) * w(10.0) + w(1.2)) * w(dmg)) as f32;
                    if (*t).backstab_full {
                        dmg *= 2.5;
                    } else {
                        dmg *= 0.5;
                    }
                }
            } else if (SKILL_AIMED_ATTACK_EYES..=SKILL_AIMED_ATTACK_LEGS).contains(&skill) {
                dmg *= 0.5;
            } else if skill == SKILL_ADDED_BLOW {
                dmg *= 0.7;
            }
        }
        SKILL_KICK => {
            damage_type = 6;
            dmg = level(owner) as f32 * 4.0;
        }
        SKILL_TRIP | SKILL_EARTHSHAKER | SKILL_MEND | SKILL_STEELSKIN | SKILL_OVERPOWER | SKILL_BLESS
        | SKILL_REVITALIZE | SKILL_PRAYER | SKILL_SERPENT_WHIP_TRIP | SKILL_SERPENT_WHIP_PUSH => dmg = 0.0,
        SKILL_PUSH => {
            dmg = 0.0;
            (*t).chain_index += 2;
        }
        SKILL_SERPENT_WHIP_MULTI => dmg = level(owner) as f32 * 8.0,
        SKILL_SERPENT_WHIP => dmg = level(owner) as f32 * 10.0,
        _ => {}
    }
    dmg = if NAIVE {
        ((*t).chain_count as f32 * 0.1 + 1.0) * ((1.0 - prot) * dmg)
    } else {
        ((w((*t).chain_count as f32) * w(0.1) + 1.0) * ((1.0 - w(prot)) * w(dmg))) as f32
    };

    match skill {
        SKILL_ICY_TOUCH => elemental = 1,
        SKILL_BURNING_HANDS => elemental = 0,
        SKILL_SHOCKING_GRASP => elemental = 2,
        SKILL_BLINDNESS_STAB | SKILL_ARM_SLICE | SKILL_LEG_SWIPE => dmg *= 0.3,
        SKILL_LIFE_LEECH => {
            dmg *= 0.5;
            if !mp_client() {
                rsc_add_hp(owner, dmg, -1, 1, false);
            }
        }
        SKILL_MIND_DRAIN => {
            if !mp_client() {
                rsc_add_ap((*(*t).opponent).owner, dmg * -0.1);
                rsc_add_ap(owner, dmg * 0.1);
            }
            dmg = 0.0;
        }
        SKILL_SACRIFICE => {
            dmg += dmg;
            if !mp_client() {
                // -2.0f / 3.0f is folded in double (the clang build's constant is the double -0.666...).
                rsc_add_hp(owner, (w(dmg) * (-2.0f64 / 3.0f64)) as f32, -1, 1, false);
            }
        }
        SKILL_SILENCE => dmg *= 0.15,
        SKILL_CONFUSION => {
            if !mp_client() {
                rsc_add_ap((*(*t).opponent).owner, dmg * -0.25);
            }
            dmg = 0.0;
        }
        SKILL_STAMINA_BURST => {
            let ap = fld!(owner, CH_AP, i16) as f32;
            dmg = (w(ap) / w(rsc_get_max_stat(owner, 1) as f32) * w(dmg)) as f32;
        }
        SKILL_DESPERATION => {
            dmg = ((w(1.3) - w(fld!(owner, CH_HP, f32)) / w(rsc_get_max_stat(owner, 0) as f32)) * w(dmg)) as f32;
        }
        SKILL_MUG => {
            dmg *= 0.5;
            let gold = cvtt(w(dmg));
            party_gold = party_gold.wrapping_add(gold);
            rsc_mug_message(gold, (game_flags & 1) != 0 || owner == cur_character);
        }
        SKILL_AXESPIN | SKILL_EARTHSHAKER => {
            if !mp_client() {
                let head = addr_of!(living_list) as *mut Character;
                let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
                while c != head {
                    if !c.is_null() && c != owner && ctype(c) != 7 {
                        let cp = *pos_of(c);
                        let op = *pos_of(owner);
                        let dx = cp.x - op.x;
                        let dy = cp.y - op.y;
                        let dz = cp.z - op.z;
                        if w(dz) * w(dz) + w(dx) * w(dx) + w(dy) * w(dy) < 25.0 {
                            if (*t).skill == SKILL_AXESPIN {
                                rsc_add_hp(c, dmg * -0.75, handle(owner), 1, false);
                            } else if (game_flags & 2) != 0 {
                                rsc_trip_mp(owner, c);
                            } else {
                                rsc_get_hit_by_spell(c, SPELL_TRIP, handle(owner), null_mut(), null_mut(), 6,
                                                     null_mut(), 0.0, 0);
                            }
                        }
                    }
                    c = fld!(c, CH_LIVE_NEXT, *mut Character);
                }
            }
            dmg = 0.0;
        }
        SKILL_MEND | SKILL_STEELSKIN | SKILL_OVERPOWER => {
            let spell = match skill {
                SKILL_MEND => SPELL_HEAL,
                SKILL_STEELSKIN => SPELL_BLESS,
                _ => SPELL_EMPOWER,
            };
            self_cast(owner, spell, || {
                rsc_get_hit_by_spell(owner, spell, handle(owner), null_mut(), null_mut(), 6, null_mut(), 0.0, 0)
            });
            rsc_spell_play_hit_sound(spell, pos_of(owner));
        }
        SKILL_BLESS | SKILL_REVITALIZE | SKILL_PRAYER => {
            let spell = match skill {
                SKILL_BLESS => SPELL_PROTECT,
                SKILL_REVITALIZE => SPELL_VITALIZE,
                _ => SPELL_FAITH,
            };
            self_cast(owner, spell, || {
                rsc_spell_cast_execute(owner, spell, handle(owner), pos_of(owner), fld!(owner, CH_LAYER, i32), 0, 6, 0)
            });
        }
        _ => {}
    }

    let opp_owner = (*(*t).opponent).owner;
    let res1 = 1.0 - rsc_get_resistance(opp_owner, damage_type);
    let res2 = 1.0 - rsc_get_resistance((*(*t).opponent).owner, elemental);
    let f = if res1 < 0.0 {
        res1
    } else if res2 < 0.0 {
        res2
    } else {
        res2 * res1
    };
    dmg *= f;
    (*t).pos_mod = rs_combat_position_modifier(owner, (*(*t).opponent).owner);
    dmg = (w((*t).pos_mod) * w(dmg) + w(dmg)) as f32;
    if rsc_has_status((*(*t).opponent).owner, STATUS_CURSE) {
        dmg = ((w(rsc_status_value((*(*t).opponent).owner, STATUS_CURSE)) + 1.0) * w(dmg)) as f32;
    }
    let mut result =
        if rsc_skill_allowed(owner, SKILL_CRITICAL_HIT) && frand() < rsc_get_skill(owner, SKILL_CRITICAL_HIT) {
            dmg + dmg
        } else {
            dmg
        };
    if Super_power && ctype(owner) == 7 {
        result = 200.0;
    }
    floor_i32(w(result)) as f32
}

// ---- 0x465df0 - 0x466e90 ------------------------------------------------------------------------------------------

/// The flinch of the opponent with the attacker's current move's location.
unsafe fn flinch_opponent(t: *mut living_combat) {
    rs_combat_play_flinch((*t).opponent, cur_move_variant((*t).owner));
}

/// The weapon sound and the hit effect, the opening of most of apply_melee_hit's cases.
unsafe fn sound_and_vfx(t: *mut living_combat) {
    rs_combat_play_weapon_hit_sound((*t).owner, (*(*t).opponent).owner);
    rs_combat_spawn_hit_vfx((*t).owner, (*(*t).opponent).owner);
}

unsafe fn fx_on_opponent(t: *mut living_combat, effect: &[u8], tag: i32) {
    rsc_fx_attach(effect.as_ptr(), handle((*(*t).opponent).owner), tag, -1, false, false);
}

/// 0x465df0 living_combat::apply_melee_hit.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_apply_melee_hit(this: *mut living_combat, flinch: bool) {
    count(F_APPLY_MELEE_HIT);
    let t = this;
    if (*t).hits == 0 {
        return;
    }
    let mut dmg: f32;
    if mp_client() {
        dmg = rs_combat_melee_damage(this, 0);
        if w(fld!((*(*t).opponent).owner, CH_HP, f32)) - w(dmg) <= 0.0 {
            return;
        }
        rs_combat_spawn_blood(this, dmg);
    } else {
        if rsc_serpent_part_on_hit((*(*t).opponent).owner) {
            return;
        }
        dmg = rs_combat_melee_damage(this, 0);
        if (*t).pos_mod != fld!((*t).owner, CH_POS_MOD_TEXT, f32) {
            fld!((*t).owner, CH_POS_MOD_TEXT, f32) = (*t).pos_mod;
            fld!((*t).owner, CH_POS_MOD_TEXT_TIMER, f32) = 2.0;
        }
        rs_combat_trigger_reflex_ability(this, dmg);
        if !rsc_add_hp((*(*t).opponent).owner, -dmg, handle((*t).owner), 1, false)
            || rsc_ai_is_mode((*(*t).opponent).owner, AI_STATE_DISABLED, -1)
        {
            rs_combat_spawn_blood(this, dmg);
            return;
        }
        rs_combat_trigger_special_ability(this, dmg);
        if (*t).hits > 1 && (*t).skill == SKILL_DOUBLE_ATTACK {
            dmg = rs_combat_melee_damage(this, 0);
            dmg *= rsc_get_skill((*t).owner, SKILL_DOUBLE_ATTACK);
            rs_combat_trigger_reflex_ability(this, dmg);
            if !rsc_add_hp((*(*t).opponent).owner, -dmg, handle((*t).owner), 1, false)
                || rsc_ai_is_mode((*(*t).opponent).owner, AI_STATE_DISABLED, -1)
            {
                rs_combat_spawn_blood(this, dmg);
                return;
            }
            rs_combat_trigger_special_ability(this, dmg);
        }
        rs_combat_spawn_blood(this, dmg);
    }
    let t = this;
    match (*t).skill {
        SKILL_COUNTER_ATTACK | SKILL_DOUBLE_ATTACK | SKILL_ADDED_BLOW | SKILL_AXESPIN | SKILL_NONE => {
            sound_and_vfx(t);
            if flinch {
                flinch_opponent(t);
            }
        }
        SKILL_BACKSTAB => {
            rsc_game_play_sound(7, 1.0, 0.0, 0, 0);
            rs_combat_spawn_hit_vfx((*t).owner, (*(*t).opponent).owner);
            rs_combat_spawn_hit_vfx((*t).owner, (*(*t).opponent).owner);
            rs_combat_spawn_hit_vfx((*t).owner, (*(*t).opponent).owner);
            if flinch {
                flinch_opponent(t);
            }
        }
        SKILL_DESPERATION | SKILL_LIFE_LEECH | SKILL_SACRIFICE => {
            sound_and_vfx(t);
            if flinch {
                flinch_opponent(t);
            }
            fx_on_opponent(t, b"generichit01.vfx\0", -1);
        }
        SKILL_STAMINA_BURST | SKILL_MIND_DRAIN | SKILL_CONFUSION => {
            sound_and_vfx(t);
            if flinch {
                flinch_opponent(t);
            }
            fx_on_opponent(t, b"generichit03.vfx\0", -1);
        }
        SKILL_ICY_TOUCH | SKILL_BURNING_HANDS | SKILL_SHOCKING_GRASP => {
            sound_and_vfx(t);
            let tag = rs_combat_weapon_tag_position((*t).owner, (*(*t).opponent).owner);
            if tag == -1 {
                return;
            }
            let effect: &[u8] = match (*t).skill {
                SKILL_ICY_TOUCH => b"spell-icicle-target.vfx\0",
                SKILL_BURNING_HANDS => b"firearrow-target.vfx\0",
                _ => b"generichit03.vfx\0",
            };
            fx_on_opponent(t, effect, tag);
            if flinch {
                flinch_opponent(t);
            }
        }
        SKILL_TRIP | SKILL_SERPENT_WHIP_TRIP => {
            rsc_ai_knock_down((*(*t).opponent).owner, rsc_rand_int_range(3000, 7000));
        }
        SKILL_PUSH => flinch_opponent(t),
        SKILL_KICK => {
            if flinch {
                rsc_ai_disable_2f((*(*t).opponent).owner);
            }
        }
        SKILL_SERPENT_WHIP_PUSH => rsc_ai_disable_2f((*(*t).opponent).owner),
        SKILL_SILENCE => {
            sound_and_vfx(t);
            if flinch {
                flinch_opponent(t);
            }
            rsc_status_effect_add((*(*t).opponent).owner, STATUS_SILENCE, 15000, -1, 0.0, handle((*t).owner), false);
            fx_on_opponent(t, b"generichit05.vfx\0", -1);
        }
        SKILL_AIMED_ATTACK_EYES | SKILL_BLINDNESS_STAB | SKILL_AIMED_ATTACK_ARMS | SKILL_ARM_SLICE
        | SKILL_AIMED_ATTACK_LEGS | SKILL_LEG_SWIPE => {
            sound_and_vfx(t);
            if flinch {
                flinch_opponent(t);
            }
            let (status, effect): (i32, &[u8]) = match (*t).skill {
                SKILL_AIMED_ATTACK_EYES | SKILL_BLINDNESS_STAB => (STATUS_BLIND, b"generichit04.vfx\0"),
                SKILL_AIMED_ATTACK_ARMS | SKILL_ARM_SLICE => (STATUS_CRIPPLE, b"generichit03.vfx\0"),
                _ => (STATUS_SLOW, b"generichit05.vfx\0"),
            };
            // FIXED_BUILD G13 (AimedAttackSkill): the attacker's aimed attack skill, not cur_character's.
            if rsc_get_skill((*t).owner, SKILL_AIMED_ATTACK) > frand() {
                rsc_status_effect_add((*(*t).opponent).owner, status, 15000, -1, 0.0, handle((*t).owner), false);
                fx_on_opponent(t, effect, -1);
            }
        }
        _ => {}
    }
}

/// 0x4665f0 combat_get_weapon_tag_position: the defender's bone nearest to the attacker's hit tag, or -1.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_weapon_tag_position(attacker: *mut Character, defender: *mut Character) -> i32 {
    count(F_WEAPON_TAG_POSITION);
    // The current move is read before the null tests, as in the C++ (and the original).
    let m = rsc_get_current_move(attacker);
    if attacker.is_null() || defender.is_null() || m.is_null() {
        return -1;
    }
    let (mut tag_pos, mut bone_pos) = (zero_v3(), zero_v3());
    let (mut tag_orient, mut bone_orient, mut rot, mut orient) = (zero_m3(), zero_m3(), zero_m3(), zero_m3());
    let mut world = matrix43 { m: [[0.0; 3]; 4] };
    let weapon = equip(attacker, 5);
    if !weapon.is_null() {
        let hit_tag = fld!(m, MV_HIT_TAG, *const u8);
        if hit_tag.is_null() {
            return -1;
        }
        let mesh = fld!(itype(weapon), IT_MESH, *mut u8);
        let tag = rsc_vim_find_tag(mesh, hit_tag);
        rsc_vim_get_tag_transform(fld!(itype(equip(attacker, 5)), IT_MESH, *mut u8), tag, &mut tag_pos, &mut tag_orient);
        let bone = fld!(info_of(attacker), CI_UNK168, i16) as i32;
        rsc_get_bone_transform(attacker, &mut bone_pos, &mut bone_orient, bone);
        let mut bone_m = matrix43 { m: [[0.0; 3]; 4] };
        let mut tag_m = matrix43 { m: [[0.0; 3]; 4] };
        rsc_m43_pos_rot(&mut bone_m, &bone_pos, &bone_orient);
        rsc_m43_pos_rot(&mut tag_m, &tag_pos, &tag_orient);
        rsc_m43_mul(&mut world, &tag_m, &bone_m);
    } else {
        let bone = fld!(info_of(attacker), CI_UNK168, i16) as i32;
        rsc_get_bone_transform(attacker, &mut bone_pos, &mut bone_orient, bone);
        rsc_m43_pos_rot(&mut world, &bone_pos, &bone_orient);
    }
    rsc_m43_get_rotation(&world, &mut rot);
    let mut p = vector3 { x: world.m[3][0], y: world.m[3][1], z: world.m[3][2] };
    // The C++ computes the (unused) world orientation too; the matrix product is an out-of-line call, kept.
    rsc_m3_mul(&mut orient, orient_of(attacker), &rot);
    rsc_v3_unrotate(&mut p, orient_of(attacker));
    let mut best = -1;
    let mut best_d: f32 = 10000000.0;
    let ap = *pos_of(attacker);
    p.x += ap.x;
    p.y += ap.y;
    p.z += ap.z;
    let n = rsc_num_bones(defender);
    let mut i = 0;
    while i < n {
        let mut bp = zero_v3();
        let mut bo = zero_m3();
        rs_combat_bone_world_matrix(defender, i, &mut bp, &mut bo);
        let dx = p.x - bp.x;
        let dy = p.y - bp.y;
        let dz = p.z - bp.z;
        let dist = (w(dz) * w(dz) + w(dy) * w(dy) + w(dx) * w(dx)) as f32;
        if dist < best_d {
            best_d = dist;
            best = i;
        }
        i += 1;
    }
    best
}

/// 0x466920 character_get_bone_world_matrix.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_bone_world_matrix(c: *mut Character, bone: i32, out_pos: *mut vector3,
                                                    out_orient: *mut matrix) {
    count(F_BONE_WORLD_MATRIX);
    rsc_get_bone_transform(c, out_pos, out_orient, bone);
    let mut prod = zero_m3();
    rsc_m3_mul(&mut prod, orient_of(c), out_orient);
    *out_orient = prod;
    rsc_v3_unrotate(out_pos, orient_of(c));
    let cp = *pos_of(c);
    (*out_pos).x = cp.x + (*out_pos).x;
    (*out_pos).y = cp.y + (*out_pos).y;
    (*out_pos).z = cp.z + (*out_pos).z;
}

/// 0x4669c0 combat_spawn_hit_vfx (with FIXED_BUILD K20 MetalHitEffects: every named skin gets an effect).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_spawn_hit_vfx(attacker: *mut Character, defender: *mut Character) {
    count(F_SPAWN_HIT_VFX);
    let skin = fld!(info_of(defender), CI_SKIN, i32);
    let named = matches!(skin, 1 | 2 | 3 | 9..=16);
    if named {
        let tag = rs_combat_weapon_tag_position(attacker, defender);
        if tag == -1 {
            return;
        }
        if skin == 1 || skin == 2 {
            rsc_fx_attach(b"blood.vfx\0".as_ptr(), handle(defender), tag, -1, false, false);
            return;
        }
        rsc_fx_attach(b"sparkhit01.vfx\0".as_ptr(), handle(defender), tag, -1, false, false);
    }
}

/// 0x466a80 combat_play_weapon_hit_sound.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_play_weapon_hit_sound(attacker: *mut Character, defender: *mut Character) {
    count(F_PLAY_WEAPON_HIT_SOUND);
    let aw = equip(attacker, 5);
    let mat = if !aw.is_null() { fld!(itype(aw), IT_MATERIAL, i32) } else { fld!(info_of(attacker), CI_SKIN, i32) };
    let dl = equip(defender, 7);
    let kind = if !dl.is_null() { fld!(itype(dl), IT_MATERIAL, i32) } else { fld!(info_of(defender), CI_SKIN, i32) };
    rsc_surface_play_sound(mat, kind, pos_of(defender));
}

/// 0x466ae0 living_combat::chain_check_window: 0 accepted, +100 not allowed, -100 no attack, else the distance.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_chain_check_window(this: *mut living_combat, skill_id: i32) -> f32 {
    count(F_CHAIN_CHECK_WINDOW);
    let t = this;
    if (*t).state != COMBAT_ATTACKING {
        return -100.0;
    }
    let owner = (*t).owner;
    // chain_window_per_speed is a const float 2.0 of the unit: one product.
    let mut window = rsc_get_skill(owner, SKILL_SPEED) * 2.0;
    for i in 0..(*t).chain_count {
        if i < (*t).chain_index {
            window *= 0.95;
        } else {
            window *= 0.9;
        }
    }
    if skill_id == SKILL_PUSH {
        window += window;
    }
    if rsc_get_skill(owner, SKILL_DOUBLE_ATTACK) > 0.0 {
        window = ((w(rsc_get_skill(owner, SKILL_DOUBLE_ATTACK)) + 1.0) * w(window)) as f32;
    }
    if skill_id == SKILL_AXESPIN {
        if rsc_find_move(owner, 0, 0x77).is_null() {
            return 100.0;
        }
        let weapon = equip(owner, 5);
        if weapon.is_null() {
            return 100.0;
        }
        if fld!(itype(weapon), IT_WEAPON_SKILL, i32) != SKILL_AXE_WEAPONS {
            return 100.0;
        }
    } else if skill_id == SKILL_EARTHSHAKER {
        if rsc_find_move(owner, 0, 0x78).is_null() {
            return 100.0;
        }
        if species(owner) != 4 {
            let weapon = equip(owner, 5);
            if weapon.is_null() {
                return 100.0;
            }
            if fld!(itype(weapon), IT_WEAPON_SKILL, i32) != 5 {
                return 100.0;
            }
        }
    }
    if rsc_move_trigger_time_left(owner, 6) <= 0.0 {
        return -100.0;
    }
    let learn = |t: *mut living_combat| -> f32 {
        (*t).chain_learn = true;
        (*t).chain_count += 1;
        if (*t).chain_count == 1 {
            (*t).chain_index = 0;
        }
        (*t).chain_skill = skill_id;
        (*t).last_chain_skill = skill_id;
        0.0
    };
    if rsc_move_trigger_time_left(owner, 7) <= 0.0 {
        let tt = -rsc_move_trigger_time_left(owner, 7);
        if tt < window {
            if skill_id == SKILL_NONE {
                return 0.0;
            }
            if skill_id == (*t).last_chain_skill {
                return 100.0;
            }
            return learn(t);
        }
        window - tt
    } else {
        let tt = rsc_move_trigger_time_left(owner, 7);
        if tt < window {
            if skill_id == SKILL_NONE {
                return 0.0;
            }
            if skill_id != (*t).last_chain_skill {
                return learn(t);
            }
            return 100.0;
        }
        -(window - tt)
    }
}

/// 0x466d20 living_combat::update_exchange: both sides attack each other.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_update_exchange(this: *mut living_combat) {
    count(F_UPDATE_EXCHANGE);
    let t = this;
    match (*t).state {
        COMBAT_IDLE => {
            if (*(*t).opponent).state == COMBAT_IDLE {
                rs_combat_resolve_exchange(this, false);
            }
            return;
        }
        COMBAT_ATTACKING => {
            if rsc_move_trigger_fired((*t).owner, 6, true) == 0 {
                if rsc_move_trigger_fired((*t).owner, 7, false) == 0 {
                    return;
                }
                if rsc_species_is_hero(species((*t).owner)) != 0 {
                    rsc_feedback_play(species((*t).owner), 1, pos_of((*t).owner));
                }
                if (*(*t).opponent).state != COMBAT_HIT {
                    if !(*(*t).opponent).defense_move.is_null() && fld!((*(*t).opponent).defense_move, MV_CATEGORY, i32) == 2 {
                        rs_combat_spawn_spark_vfx((*t).owner, (*(*t).opponent).owner);
                        rs_combat_trigger_reflex_ability(this, 0.0);
                    }
                    return;
                }
                rs_combat_apply_melee_hit(this, true);
                return;
            }
        }
        COMBAT_REACTING => {
            if rsc_move_trigger_fired((*t).owner, 6, true) != 0 {
                (*t).state = COMBAT_IDLE;
            }
            return;
        }
        COMBAT_HIT => {
            if (*(*t).opponent).state != COMBAT_IDLE {
                if (*(*t).opponent).state == COMBAT_REACTING {
                    (*t).state = COMBAT_IDLE;
                }
                return;
            }
        }
        COMBAT_DEFENCE => {
            if (*(*t).opponent).state != COMBAT_IDLE && (*(*t).opponent).state != COMBAT_REACTING {
                if !rs_combat_defense_in_time(this) {
                    return;
                }
                rs_combat_play_defense(this);
                if (*t).state == COMBAT_REACTING && fld!((*t).defense_move, MV_CATEGORY, i32) == 2 {
                    rs_combat_queue_counter_attack(this);
                }
                return;
            }
        }
        COMBAT_SPECIAL => {
            if rsc_move_trigger_fired((*t).owner, 6, true) == 0 {
                return;
            }
        }
        _ => {}
    }
    (*t).state = COMBAT_IDLE;
}

/// 0x466e90 combat_spawn_spark_vfx: metal weapons spark on a parry 80 % of the time.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_spawn_spark_vfx(attacker: *mut Character, defender: *mut Character) {
    count(F_SPAWN_SPARK_VFX);
    if frand() <= 0.8 && !equip(attacker, 5).is_null() {
        let mat = fld!(itype(equip(attacker, 5)), IT_MATERIAL, i32);
        if (10..=16).contains(&mat) {
            let tag = rs_combat_weapon_tag_position(attacker, defender);
            if tag != -1 {
                rsc_fx_attach(b"sparkhit01.vfx\0".as_ptr(), handle(defender), tag, -1, false, false);
            }
        }
    }
}

// ---- 0x466f00 - 0x467cb0 ------------------------------------------------------------------------------------------

/// 0x466f00 living_combat::update_attack: one-sided attack, at most every 3 / (10 x speed) seconds.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_update_attack(this: *mut living_combat) {
    count(F_UPDATE_ATTACK);
    let t = this;
    if (*t).cooldown > 0.0 {
        (*t).cooldown -= reported_frametime;
    }
    match (*t).state {
        COMBAT_IDLE => {
            if (*t).chain_learn || (*t).cooldown <= 0.0 || ctype((*(*t).opponent).owner) == 9 {
                (*t).cooldown = (1.0 / (w(rsc_get_skill((*t).owner, SKILL_SPEED)) * w(10.0)) * w(3.0)) as f32;
                rs_combat_resolve_exchange(this, true);
            }
            return;
        }
        COMBAT_ATTACKING => {
            if rsc_move_trigger_fired((*t).owner, 6, true) == 0 {
                let r = rsc_move_trigger_fired((*t).owner, 7, true);
                if r == 1 {
                    if rsc_species_is_hero(species((*t).owner)) != 0 {
                        rsc_feedback_play(species((*t).owner), 1, pos_of((*t).owner));
                    }
                    if (*t).hits > 0 {
                        rs_combat_resolve_hit(this);
                    }
                    return;
                }
                if r == -1 {
                    (*t).state = COMBAT_IDLE;
                }
                return;
            }
        }
        COMBAT_HIT | COMBAT_DEFENCE => {}
        _ => {
            if rsc_move_trigger_fired((*t).owner, 6, true) == 0 {
                return;
            }
        }
    }
    (*t).state = COMBAT_IDLE;
}

/// 0x467020 living_combat::update_ranged.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_update_ranged(this: *mut living_combat) {
    count(F_UPDATE_RANGED);
    let t = this;
    match (*t).state {
        COMBAT_IDLE => rs_combat_resolve_exchange(this, true),
        COMBAT_SPECIAL => {
            if rsc_move_trigger_fired((*t).owner, 7, true) == 1 {
                rs_combat_fire_weapon_missile(this);
                if species((*t).owner) == 0x57 {
                    rsc_tiger_restore_ride_anims((*t).owner);
                }
                (*t).state = COMBAT_REACTING;
            }
        }
        COMBAT_REACTING => {
            if rsc_move_finished((*t).owner, (*t).anim) {
                (*t).state = COMBAT_IDLE;
                if ctype((*t).owner) == 9 {
                    rsc_boss_clear_current_move((*t).owner);
                }
            }
        }
        _ => {
            (*t).state = COMBAT_IDLE;
            if ctype((*t).owner) == 9 {
                rsc_boss_clear_current_move((*t).owner);
            }
        }
    }
}

/// COMBAT_TRIGGER_CAST: one cast of a triggered spell by `c`.
#[allow(clippy::too_many_arguments)]
unsafe fn trigger_cast(c: *mut Character, sp: i32, tgt: i32, tpos: *mut vector3, tlayer: i32, item: *mut ItemType,
                       src: i32, hit_char: *mut Character, sp_target: i32, damage: f32) {
    if (game_flags & 2) != 0 {
        rsc_trigger_cast_mp(c, sp, tgt, tpos, tlayer, item, src, damage);
    } else if spell_flags(sp) & SPELL_HIT_ONLY != 0 {
        rsc_get_hit_by_spell(hit_char, sp, handle(c), tpos, orient_of(hit_char), src, item, damage, 0);
        rsc_spell_play_hit_sound(sp, pos_of(hit_char));
    } else {
        // (int)item: the 64-bit build passes the pointer's low 32 bits.
        rsc_spell_cast_execute(c, sp, sp_target, tpos, tlayer, item as usize as u32 as i32, src, 0);
    }
}

/// 0x4670a0 living_combat::trigger_special_ability: the attacker answers its own landed hit.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_trigger_special_ability(this: *mut living_combat, damage: f32) {
    count(F_TRIGGER_SPECIAL_ABILITY);
    let t = this;
    let owner = (*t).owner;
    let mut target_pos = *pos_of((*(*t).opponent).owner);
    target_pos.y += 1.2;
    let mut self_pos = *pos_of(owner);
    self_pos.y += 1.2;
    let info = info_of(owner);
    if fld!(info, CI_SPECIAL_ABILITY, i16) as i32 != -1 && frand() < fld!(info_of(owner), CI_SPECIAL_CHANCE, f32) {
        let spell = fld!(info_of(owner), CI_SPECIAL_ABILITY, i16) as i32;
        let oo = (*(*t).opponent).owner;
        if spell_flags(spell) & SPELL_BENEFICIAL != 0 {
            trigger_cast(owner, spell, handle(owner), &mut self_pos, fld!(owner, CH_LAYER, i32), null_mut(), 1, owner,
                         handle(owner), damage);
        } else {
            trigger_cast(owner, spell, handle(oo), &mut target_pos, fld!(oo, CH_LAYER, i32), null_mut(), 1, oo,
                         handle(oo), damage);
        }
    }
    let wpn = equip(owner, 5);
    if !wpn.is_null() {
        let effect = fld!(itype(wpn), IT_WEAPON_EFFECT, *mut u8);
        if !effect.is_null() && frand() < fld!(fld!(itype(wpn), IT_WEAPON_EFFECT, *mut u8), TE_CHANCE, f32) {
            let spell = fld!(fld!(itype(wpn), IT_WEAPON_EFFECT, *mut u8), TE_SPELL, i32);
            let item = itype(equip(owner, 5));
            let oo = (*(*t).opponent).owner;
            if spell_flags(spell) & SPELL_BENEFICIAL != 0 {
                trigger_cast(owner, spell, handle(owner), &mut self_pos, fld!(owner, CH_LAYER, i32), item, 3, owner,
                             handle(owner), damage);
            } else {
                trigger_cast(owner, spell, handle(oo), &mut target_pos, fld!(oo, CH_LAYER, i32), item, 3, oo,
                             handle(oo), damage);
            }
        }
    }
}

/// 0x467670 living_combat::trigger_reflex_ability: the defender answers a hit (FIXED_BUILD G300
/// RobeOfRestoration: a beneficial armour effect goes to the wearer).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_trigger_reflex_ability(this: *mut living_combat, damage: f32) {
    count(F_TRIGGER_REFLEX_ABILITY);
    let t = this;
    let oo = (*(*t).opponent).owner;
    let mut self_pos = *pos_of(oo);
    self_pos.y += 1.2;
    let mut attacker_pos = *pos_of((*t).owner);
    attacker_pos.y += 1.2;
    let mut spell = fld!(info_of(oo), CI_REFLEX_ABILITY, i16) as i32;
    if spell != -1 && frand() < fld!(info_of((*(*t).opponent).owner), CI_REFLEX_CHANCE, f32) {
        let oo = (*(*t).opponent).owner;
        if spell_flags(spell) & SPELL_BENEFICIAL != 0 {
            trigger_cast(oo, spell, handle(oo), &mut self_pos, fld!(oo, CH_LAYER, i32), null_mut(), 2, oo, handle(oo),
                         damage);
        } else {
            trigger_cast(oo, spell, handle((*t).owner), &mut attacker_pos, fld!((*t).owner, CH_LAYER, i32), null_mut(), 2,
                         (*t).owner, handle((*t).owner), damage);
        }
    }
    for i in 0..9 {
        let oo = (*(*t).opponent).owner;
        let it = equip(oo, i);
        if it.is_null() {
            continue;
        }
        let ty = itype(it);
        if fld!(ty, IT_KIND, i32) != 1 {
            continue;
        }
        let effect = fld!(ty, IT_ARMOUR_EFFECT, *mut u8);
        if effect.is_null() || frand() >= fld!(effect, TE_CHANCE, f32) {
            continue;
        }
        let oo = (*(*t).opponent).owner;
        spell = fld!(fld!(itype(equip(oo, i)), IT_ARMOUR_EFFECT, *mut u8), TE_SPELL, i32);
        let item = itype(equip(oo, i));
        if spell_flags(spell) & SPELL_BENEFICIAL != 0 {
            trigger_cast(oo, spell, handle(oo), &mut self_pos, fld!(oo, CH_LAYER, i32), item, 4, oo, handle(oo),
                         damage);
        } else {
            trigger_cast(oo, spell, handle((*t).owner), &mut attacker_pos, fld!((*t).owner, CH_LAYER, i32), item, 4,
                         (*t).owner, handle(oo), damage);
        }
    }
}

/// 0x467cb0 living_combat::update_special: the backstab special attack.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_update_special(this: *mut living_combat) {
    count(F_UPDATE_SPECIAL);
    let t = this;
    let owner = (*t).owner;
    match (*t).state {
        COMBAT_IDLE => {
            let m = rsc_find_move(owner, 0, 0x6c);
            if m.is_null() {
                return;
            }
            fld!(owner, CH_AI + AI_FLAGS, u32) |= 2;
            fld!(owner, CH_AI + AI_EMERGE_MOVE, i32) = rsc_play_move(owner, m, 1.0, true, true, false);
            (*t).state = COMBAT_ATTACKING;
            (*t).skill = SKILL_BACKSTAB;
            (*t).backstab_full = !rsc_ai_is_mode((*(*t).opponent).owner, AI_STATE_COMBAT, -1);
            rs_combat_roll_defense((*t).opponent, this, true);
            if (game_flags & 2) != 0 {
                rs_combat_send_net(this, true, false);
            }
        }
        COMBAT_ATTACKING => {
            if !rsc_move_playing(owner, fld!(owner, CH_AI + AI_EMERGE_MOVE, i32)) {
                (*t).state = COMBAT_IDLE;
                return;
            }
            if rsc_move_trigger_fired(owner, 6, false) != 0 {
                (*t).state = COMBAT_IDLE;
                return;
            }
            let r = rsc_move_trigger_fired(owner, 7, true);
            if r == -1 {
                (*t).state = COMBAT_IDLE;
                return;
            }
            if r == 1 {
                rs_combat_resolve_hit(this);
            }
        }
        _ => {}
    }
}

/// 0x467db0 character_break_paralysis_on_hit.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_break_paralysis(c: *mut Character) {
    count(F_BREAK_PARALYSIS);
    if !c.is_null() && rsc_has_status(c, STATUS_PARALYZE) && (fld!(c, CH_FLAGS, u32) & 0x80000) != 0 {
        rsc_status_effect_cure(c, STATUS_PARALYZE, true, false);
    }
}

/// 0x467df0 living_combat::resolve_hit (with FIXED_BUILD G31 BossSpellInRange).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_resolve_hit(this: *mut living_combat) -> bool {
    count(F_RESOLVE_HIT);
    let t = this;
    let boss = ctype((*t).owner) == 9;
    if rsc_ai_is_combat_sub10((*t).owner) {
        rsc_ai_retaliate_on_hit((*(*t).opponent).owner, handle((*t).owner));
    }
    if (*t).hits == 0 {
        return false;
    }
    let mut no_flinch = 0;
    if (*t).opponent.is_null() {
        return false;
    }
    let oo = || (*(*this).opponent).owner;
    if fld!(oo(), CH_LOCO_BLEND, f32) > 0.5 && (game_flags & 1) != 0 {
        rsc_status_effect_add(oo(), STATUS_SLOW, 5000, -1, 0.0, -1, false);
    }
    rs_combat_break_paralysis(oo());
    if !(ctype((*t).owner) == 9 && !rsc_boss_move_in_range_dispatch((*t).owner, oo())) {
        rsc_boss_counter_hit_dispatch((*t).owner, oo());
    }
    if boss {
        if !rsc_boss_move_in_range_dispatch((*t).owner, oo()) {
            return false;
        }
    } else if rsc_ai_is_attacking((*t).owner) {
        let mut reach = fld!(info_of((*t).owner), CI_ATTACK_RADIUS, f32);
        let dist = rsc_distance_between_edges((*t).owner, oo(), true, fld!((*t).owner, CH_AI + AI_UNK7C, i32));
        if rsc_is_moving(oo()) != 0 && !rsc_ai_is_mode(oo(), AI_STATE_DISABLED, 0x2f) {
            reach *= 2.25;
        }
        if dist > reach {
            return false;
        }
        if (fld!(oo(), CH_AI + AI_TARGET, i32) == handle((*t).owner)
            && rsc_ai_is_mode(oo(), AI_STATE_COMBAT, -1)
            && (fld!(oo(), CH_AI + AI_FLAGS, u32) & 0x20) != 0
            && w(reach) * w(1.2) > w(dist))
            || rsc_ai_is_mode(oo(), AI_STATE_COMBAT, 0x11)
        {
            no_flinch = 1;
        }
    }
    rs_combat_apply_melee_hit(this, false);
    if fld!(oo(), CH_HP, f32) <= 0.0 {
        return false;
    }
    let t = this;
    if boss {
        if rsc_ai_is_mode(oo(), AI_STATE_DISABLED, -1) {
            return true;
        }
        if !rsc_find_move(oo(), 9, 0x8e).is_null() && rsc_boss_attack_knocks_down_dispatch(species((*t).owner)) {
            rsc_ai_knock_down(oo(), rsc_rand_int_range(3000, 7000));
            rs_combat_play_weapon_hit_sound((*t).owner, oo());
            return true;
        }
        if !rsc_find_move(oo(), 9, 0x91).is_null() && rsc_boss_attack_stuns_dispatch(species((*t).owner)) {
            rsc_ai_disable_2f(oo());
            rs_combat_play_weapon_hit_sound((*t).owner, oo());
            return true;
        }
        if !rsc_move_playing(oo(), (*(*t).opponent).flinch_anim) || rsc_ai_is_combat_e_or_sneak_attack(oo()) {
            rs_combat_play_flinch_secondary((*t).opponent, cur_move_variant((*t).owner));
            rs_combat_play_weapon_hit_sound((*t).owner, oo());
            return true;
        }
    }
    if ctype(oo()) == 9 || rsc_ai_get_mode(oo()) == AI_STATE_DISABLED || rsc_ai_is_attacking(oo()) {
        return true;
    }
    if (*t).owner.is_null() || fld!((*t).owner, CH_CUR_MOVE, *mut move_info).is_null() || no_flinch != 0 {
        return true;
    }
    rs_combat_play_flinch((*t).opponent, cur_move_variant((*t).owner));
    rs_combat_play_weapon_hit_sound((*t).owner, oo());
    true
}

/// 0x468160 living_combat::flinch_if_idle.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_flinch_if_idle(this: *mut living_combat, variant: i32) {
    count(F_FLINCH_IF_IDLE);
    let owner = (*this).owner;
    if ctype(owner) != 9 && !rsc_ai_is_attacking(owner) && !rsc_ai_is_combat_sub10(owner)
        && rsc_ai_get_mode(owner) != AI_STATE_DISABLED
    {
        rs_combat_play_flinch(this, variant);
    }
}

// ---- 0x4681d0 - 0x468c70 ------------------------------------------------------------------------------------------

/// 0x4681d0 living_combat::set_owner.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_set_owner(this: *mut living_combat, c: *mut Character) {
    count(F_SET_OWNER);
    (*this).owner = c;
}

/// 0x4681e0 living_combat::get_target.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_get_target(this: *mut living_combat) -> *mut Character {
    count(F_GET_TARGET);
    rsc_living_from_handle((*this).target)
}

/// 0x4681f0 living_combat::set_target (the first argument is not read).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_set_target(this: *mut living_combat, _unused: i32, c: *mut Character) {
    count(F_SET_TARGET);
    rs_combat_reset(this);
    (*this).target = handle(c);
}

/// 0x468210 living_combat::update: the per-frame dispatch; true when the record is idle.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_update(this: *mut living_combat, move_id: i32) -> bool {
    count(F_UPDATE);
    let t = this;
    let tc = rsc_living_from_handle((*t).target);
    if tc.is_null() {
        rs_combat_reset(this);
        return true;
    }
    (*t).opponent = combat_of(tc);
    let facing = v3_dot(&(*orient_of((*t).owner)).fvec, &(*orient_of(tc)).fvec);
    if rsc_ai_is_attacking((*t).owner) {
        if ctype((*t).owner) == 9 {
            rs_combat_update_boss_attack(this, move_id);
        } else if ctype((*(*t).opponent).owner) == 9
            || !rsc_ai_is_attacking((*(*t).opponent).owner)
            || (*(*t).opponent).target != handle((*t).owner)
            || !(facing < -0.95)
        {
            rs_combat_update_attack(this);
        } else {
            (*(*t).opponent).opponent = this;
            rs_combat_update_exchange(this);
        }
        return (*this).state == COMBAT_IDLE;
    }
    if rsc_ai_is_combat_sub10((*t).owner) {
        rs_combat_update_ranged(this);
        return (*this).state == COMBAT_IDLE;
    }
    if rsc_ai_is_combat_sub11((*t).owner) {
        rs_combat_update_special(this);
        return (*this).state == COMBAT_IDLE;
    }
    (*t).state == COMBAT_IDLE
}

/// 0x468360 living_combat::update_boss_attack.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_update_boss_attack(this: *mut living_combat, move_id: i32) {
    count(F_UPDATE_BOSS_ATTACK);
    let t = this;
    let owner = (*t).owner;
    match (*t).state {
        COMBAT_IDLE => {
            if move_id == (*t).move_variant && !rsc_move_finished(owner, (*t).anim) {
                return;
            }
            if rsc_boss_hook_dispatch_51_c1(owner, (*(*t).opponent).owner) {
                return;
            }
            let m = rsc_find_move(owner, 0, move_id);
            let a = rsc_play_move(owner, m, 1.0, false, false, false);
            if a == -1 {
                return;
            }
            (*t).anim = a;
            (*t).state = COMBAT_ATTACKING;
            (*t).move_variant = fld!(m, MV_ID, i32);
            if !rsc_boss_attack_test_dispatch(this) {
                rs_combat_roll_defense((*this).opponent, this, true);
            }
            if (game_flags & 2) != 0 {
                rs_combat_send_net(this, true, false);
            }
            if ctype((*this).owner) == 9 && rsc_boss_cast_special_dispatch((*this).owner, a) {
                (*this).state = 6;
            }
        }
        COMBAT_ATTACKING => {
            if rsc_move_trigger_fired(owner, 6, true) != 0 {
                rsc_boss_clear_current_move(owner);
                (*t).state = COMBAT_IDLE;
                return;
            }
            let r = rsc_move_trigger_fired(owner, 7, true);
            let hook = rsc_boss_move_trigger_dispatch(owner);
            if r == 1 || (r == 0 && hook) {
                rsc_boss_attack_trigger_dispatch(owner, (*(*t).opponent).owner);
                if (*t).hits > 0 {
                    if species(owner) == 0x59 && rsc_character_is_serpent_part(owner) {
                        return;
                    }
                    if !rsc_boss_attack_resolve_dispatch(this) {
                        rs_combat_resolve_hit(this);
                    }
                }
            } else if r == -1 {
                rsc_boss_clear_current_move(owner);
                (*t).state = COMBAT_IDLE;
            }
        }
        COMBAT_HIT | COMBAT_DEFENCE => {
            rsc_boss_clear_current_move(owner);
            (*t).state = COMBAT_IDLE;
        }
        6 => {
            if rsc_move_trigger_fired(owner, 7, false) != 0 {
                rsc_boss_attack_trigger_dispatch(owner, (*(*t).opponent).owner);
            }
            if rsc_move_trigger_fired(owner, 6, true) != 0 {
                (*t).state = COMBAT_IDLE;
                rsc_boss_clear_current_move(owner);
            }
        }
        _ => {
            if rsc_move_trigger_fired(owner, 6, true) != 0 {
                (*t).state = COMBAT_IDLE;
                rsc_boss_clear_current_move(owner);
            }
        }
    }
}

/// 0x4685c0 living_combat::apply_net_exchange: replays an exchange sent by another machine.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_apply_net_exchange(this: *mut living_combat, hit: i32, mv: i32, defence: i32,
                                                     skill_id: i32, special: bool) {
    count(F_APPLY_NET_EXCHANGE);
    let tc = rsc_living_from_handle((*this).target);
    if tc.is_null() {
        return;
    }
    let t = this;
    (*t).opponent = combat_of(tc);
    match skill_id {
        SKILL_BACKSTAB => {
            (*t).chain_skill = SKILL_BACKSTAB;
            let m = rsc_find_move((*t).owner, 0, 0x6c);
            fld!((*t).owner, CH_AI + AI_EMERGE_MOVE, i32) = rsc_play_move((*t).owner, m, 1.0, true, true, false);
            if mp_host() {
                (*t).state = COMBAT_ATTACKING;
                (*t).skill = SKILL_BACKSTAB;
                (*t).backstab_full = !rsc_ai_is_mode((*(*t).opponent).owner, AI_STATE_COMBAT, -1);
                rs_combat_roll_defense((*t).opponent, this, true);
            }
        }
        SKILL_NONE => {
            (*t).skill = SKILL_NONE;
            if special {
                rs_combat_play_special(this, rsc_find_move((*t).owner, 0xb, mv));
            } else {
                rs_combat_play_attack(this, rsc_find_move((*t).owner, 0, mv));
            }
        }
        _ => {
            (*t).chain_skill = skill_id;
            rs_combat_play_skill_attack(this);
        }
    }
    let t = this;
    if hit != 0 {
        if special {
            (*t).hits = 1;
            return;
        }
        if mp_host() {
            rs_combat_roll_defense((*t).opponent, this, true);
        }
        return;
    }
    (*(*t).opponent).state = COMBAT_HIT;
    if defence != -1 {
        (*(*t).opponent).opponent = this;
        match defence {
            2 => rs_combat_pick_parry((*t).opponent),
            3 => rs_combat_pick_dodge((*t).opponent),
            _ => {}
        }
    }
    if (*(*t).opponent).state == COMBAT_HIT {
        (*t).hits = 1;
    }
}

/// 0x468740 living_combat::is_busy.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_is_busy(this: *mut living_combat) -> bool {
    count(F_IS_BUSY);
    (*this).state != COMBAT_IDLE
}

/// 0x468750 living_combat::set_38 (the chain skill).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_set_38(this: *mut living_combat, s: i32) {
    count(F_SET_38);
    (*this).chain_skill = s;
}

/// 0x468760 living_combat::blood_splot_place: a blood splot decal under the target.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_blood_splot_place(this: *mut living_combat, size: i32, grey: f32) {
    count(F_BLOOD_SPLOT_PLACE);
    let tc = rs_combat_get_target(this);
    let mut radius = rsc_size_radius(tc);
    let mut pos = *pos_of(tc);
    let mut off = zero_v3();
    rsc_v3_random_unit_vector(&mut off);
    off.x *= radius;
    off.y *= radius;
    off.z *= radius;
    off.y = 0.0;
    pos.x += off.x;
    pos.y = off.y + pos.y;
    pos.z = off.z + pos.z;
    let mut u = zero_v3();
    loop {
        rsc_v3_random_unit_vector(&mut u);
        u.y = 0.0;
        if v3_len(&u) >= 0.03 {
            break;
        }
    }
    rsc_v3_normalize_safe(&mut u);
    // u.cross(vector3(0, 1, 0)): each component one double expression, rounded by the vector3 constructor.
    let mut v = vector3 {
        x: (w(u.y) * 0.0 - w(u.z) * 1.0) as f32,
        y: (w(u.z) * 0.0 - w(u.x) * 0.0) as f32,
        z: (w(u.x) * 1.0 - w(u.y) * 0.0) as f32,
    };
    let mut bm = -1;
    let scale = |a: &mut vector3, s: f32| {
        a.x *= s;
        a.y *= s;
        a.z *= s;
    };
    match size {
        0 | 1 | 2 => {
            radius *= [0.2f32, 0.3, 0.45][size as usize];
            scale(&mut u, radius);
            scale(&mut v, radius);
            rsc_rand();
            let name: &[u8] = match size {
                0 => b"BloodSplot-small02.tga\0",
                1 => b"BloodSplot-med02.tga\0",
                _ => b"BloodSplot-large02.tga\0",
            };
            bm = rsc_bm_load(name.as_ptr(), -1, -1);
        }
        _ => {}
    }
    rsc_decal_place(bm, &pos, &u, &v, 2000, true, grey.to_bits() as i32, 0.25);
}

/// 0x468ac0 living_combat::spawn_blood: blood splots for flesh skins (1, 2).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_spawn_blood(this: *mut living_combat, damage: f32) {
    count(F_SPAWN_BLOOD);
    let skin = fld!(info_of((*(*this).opponent).owner), CI_SKIN, i32);
    if skin <= 0 || skin > 2 {
        return;
    }
    let tc = rs_combat_get_target(this);
    let (mut r, mut g, mut b) = (0u8, 0u8, 0u8);
    rsc_lighting_sample(fld!(tc, CH_GROUND_LOBJ, i16) as i32, fld!(tc, CH_GROUND_FACE, i16) as i32,
                        (tc as *mut u8).add(CH_GROUND_HIT) as *const f32, &mut r, &mut g, &mut b);
    let grey = rsc_rgb_to_lightened_grey(r, g, b);
    let size = fld!(info_of(tc), CI_SIZE, i32);
    if size <= 1 {
        if damage > 15.0 {
            rs_combat_blood_splot_place(this, 2, grey);
            return;
        }
        if damage > 5.0 {
            rsc_rand();
            rs_combat_blood_splot_place(this, 1, grey);
            return;
        }
        rs_combat_blood_splot_place(this, 0, grey);
        return;
    }
    if size >= 2 {
        if damage > 15.0 {
            rs_combat_blood_splot_place(this, 2, grey);
        }
        if damage > 5.0 {
            rs_combat_blood_splot_place(this, 1, grey);
        }
        rs_combat_blood_splot_place(this, 0, grey);
    }
}

/// 0x468c40 living_combat::set_special_skill_species89: only the serpent bosses take a special skill.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_set_special_skill(this: *mut living_combat, s: i32) {
    count(F_SET_SPECIAL_SKILL);
    let owner = (*this).owner;
    if ctype(owner) == 9 && species(owner) == 0x59 {
        (*this).skill = s;
    }
}

/// 0x468c60 living_combat::get_special_skill.
#[no_mangle]
pub unsafe extern "C" fn rs_combat_get_special_skill(this: *mut living_combat) -> i32 {
    count(F_GET_SPECIAL_SKILL);
    (*this).skill
}

/// 0x468c70 living_combat::set_40 (hits).
#[no_mangle]
pub unsafe extern "C" fn rs_combat_set_40(this: *mut living_combat, n: i32) {
    count(F_SET_40);
    (*this).hits = n;
}
