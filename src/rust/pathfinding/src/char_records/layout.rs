//! The 64-bit layout of a character (`Character`, 2,088 bytes) and of the records its functions read, as clang lays
//! them out for the experimental x64 build (round 11 of the Rust port, 2026-12-19, module char_records). Written from
//! clang's record dump (`-Xclang -fdump-record-layouts-complete`), one field per C++ field, every size and offset
//! asserted below; the same numbers are asserted on the C++ structures in `engine/rust/char_layout_rust.h`.
//!
//! The modules char_harm and char_motion keep a copy of this file (no module uses another's Rust). Rules:
//! - Raw pointers only: the C++ writes these records behind every call, so make no `&` / `&mut` to one that lives
//!   across a call. Read and write with place expressions: `(*c).hp = x`, `addr_of_mut!((*c).pos)`.
//! - A C++ `bool` is a `u8` here (any non-zero byte is true to the C++ code that tests it).
//! - Of a union only the member the characters use is named: `status_effect.spell` is also the 32-bit pointer `item`
//!   when kind is 1; `Character.loco_anims` is the array behind `anim_stand` (index `LOCO_*`); `ItemType` from
//!   `armour_textures` (32-bit pointers) is also the weapon block, read through `weapon()`.
#![allow(non_camel_case_types)]
#![allow(dead_code)]

use core::mem::{align_of, offset_of, size_of};

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct GameTimer {
    pub value: i32,
}
/// `Character.attachments` (an unnamed struct in the C++).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct attachment {
    pub slot: i32,
    pub item_type: i32,
}
/// `char_info.prop_tags`' neighbours and the weapon half of `ItemType`'s union (`weapon_info` in items.h).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct weapon_info {
    pub damage: u16,
    pub flags: u16,
    pub skill: i32,
    pub speed: f32,
    pub attack_radius: f32,
    pub weight: f32,
    pub drop_tag1: i32,
    pub drop_tag2: i32,
    pub render_distance: f32,
    pub weapon_class: i32,
    pub damage_type: i32,
    pub elemental_damage: i32,
    pub triggered_effect: *mut u8,
}
impl ItemType {
    #[inline(always)]
    pub unsafe fn weapon(this: *mut ItemType) -> *mut weapon_info {
        core::ptr::addr_of_mut!((*this).armour_textures) as *mut weapon_info
    }
}
const _: () = assert!(size_of::<weapon_info>() == 56 && offset_of!(weapon_info, triggered_effect) == 48);
const _: () = assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 36 && size_of::<GameTimer>() == 4);

// Indices of Character.loco_anims (locomotion_anim_names).
pub const LOCO_STAND: usize = 0;
pub const LOCO_NORM_WALK: usize = 1;
pub const LOCO_NORM_RUN: usize = 2;
pub const LOCO_READY: usize = 3;
pub const LOCO_WALK: usize = 4;
pub const LOCO_RUN: usize = 5;
pub const LOCO_STAND_HURT: usize = 6;
pub const LOCO_NORM_WALK_HURT: usize = 7;
pub const LOCO_NORM_RUN_HURT: usize = 8;
pub const LOCO_READY_HURT: usize = 9;
pub const LOCO_WALK_HURT: usize = 10;
pub const LOCO_RUN_HURT: usize = 11;
pub const LOCO_SNEAK_READY: usize = 12;
pub const LOCO_HIDE_READY: usize = 13;
pub const LOCO_TRIPPED_LIEDOWN: usize = 14;
pub const LOCO_CLOAKED_READY: usize = 15;
pub const LOCO_CLOAKED_SNEAK: usize = 16;
pub const LOCO_STATSCREEN: usize = 17;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct status_effect {
    pub kind: i32,
    pub timer: GameTimer,
    pub fx: i32,
    pub source: i32,
    pub spell: i32,
    pub tick_timer: GameTimer,
    pub tick_ms: i32,
    pub value: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ai_goal {
    pub type_: i32,
    pub flags: u32,
    pub id: i32,
    pub time: f32,
    pub priority: i32,
    pub pos: vector3,
    pub layer: i32,
    pub spell: i32,
    pub target: i32,
    pub arg: f32,
    pub path: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ai_attacker {
    pub handle: i32,
    pub timer: GameTimer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ai_state {
    pub mode: i32,
    pub submode: i32,
    pub prev_mode: i32,
    pub prev_submode: i32,
    pub pending_mode: i32,
    pub pending_submode: i32,
    pub combat_style: i32,
    pub timer: GameTimer,
    pub approach_pos: vector3,
    pub approach_layer: i32,
    pub timer30: GameTimer,
    pub attack_range: f32,
    pub priority: i32,
    pub timer3c: GameTimer,
    pub timer40: GameTimer,
    pub timer44: GameTimer,
    pub _unk48: i32,
    pub owner: *mut Character,
    pub flags: u32,
    pub travel_dest: vector3,
    pub target: i32,
    pub prev_target: i32,
    pub cast_point: vector3,
    pub cast_arg: i32,
    pub wander_radius: f32,
    pub _unk7c: i32,
    pub handle_slot: i32,
    pub mode_target: i32,
    pub _unk88: i32,
    pub goals: [ai_goal; 5],
    pub cur_goal: i32,
    pub emerge_move: i32,
    pub turn_move: i32,
    pub timer19c: GameTimer,
    pub disable_timer: GameTimer,
    pub disable_ms: i32,
    pub group: *mut u8,
    pub formation_slot: i32,
    pub attackers: [ai_attacker; 5],
    pub attack_point_users: [i32; 8],
    pub path_started: i32,
    pub prev_path_started: i32,
    pub path_step: i32,
    pub steer_offset: f32,
    pub perception_timer: GameTimer,
    pub steer_side: f32,
    pub path: *mut u8,
    pub path_start: vector3,
    pub avoid_handle: i32,
    pub timer224: GameTimer,
    pub path_timer_a: GameTimer,
    pub path_timer_b: GameTimer,
    pub path_flags: u8,
    pub _pad231: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct living_combat {
    pub owner: *mut Character,
    pub target: i32,
    pub opponent: *mut living_combat,
    pub timer: i32,
    pub _unk10: i32,
    pub state: i32,
    pub move_variant: i32,
    pub chain_learn: u8,
    pub _pad1d: [u8; 3],
    pub chain_count: i32,
    pub chain_index: i32,
    pub last_chain_skill: i32,
    pub attack_turn: u8,
    pub _pad2d: [u8; 3],
    pub defense_move: *mut move_info,
    pub anim: i32,
    pub chain_skill: i32,
    pub skill: i32,
    pub hits: i32,
    pub flinch_anim: i32,
    pub pos_mod: f32,
    pub cooldown: f32,
    pub backstab_full: u8,
    pub _pad51: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Character {
    pub vtable: *mut u8,
    pub next: *mut u8,
    pub prev: *mut u8,
    pub type_: i32,
    pub pos: vector3,
    pub last_pos: vector3,
    pub centre_offset: vector3,
    pub start_navpoint: *mut u8,
    pub orient: matrix,
    pub last_orient: matrix,
    pub handle: i32,
    pub obj_flags: u32,
    pub bound_radius: f32,
    pub net_handle: i32,
    pub _unk90: i32,
    pub _unk94: i32,
    pub team: i32,
    pub move_start_time: f32,
    pub trigger_latch: [u8; 3],
    pub _padA3: u8,
    pub death_move_sub: i32,
    pub death_move: *mut move_info,
    pub status: [status_effect; 18],
    pub timer2ec: GameTimer,
    pub enemy_team_mask: u32,
    pub name: [i8; 32],
    pub instance: *mut u8,
    pub live_next: *mut Character,
    pub live_prev: *mut Character,
    pub flags: u32,
    pub ai: ai_state,
    pub combat: living_combat,
    pub loco_anims: [i32; 18],
    pub base_max_hp: f32,
    pub hp: f32,
    pub base_max_ap: i16,
    pub ap: i16,
    pub level: i16,
    pub _pad602: i16,
    pub xp: i32,
    pub hit_by_party: u8,
    pub _pad609: [u8; 3],
    pub move_fx: i32,
    pub frametime: f32,
    pub skill: [u8; 92],
    pub light: i32,
    pub move_sound: i32,
    pub foot_tag_l: i16,
    pub foot_tag_r: i16,
    pub ground_hit: [f32; 3],
    pub ground_lobj: i16,
    pub ground_face: i16,
    pub layer: i32,
    pub _unk690: i16,
    pub _pad692: i16,
    pub stance_blend: f32,
    pub forward_speed: f32,
    pub velocity: vector3,
    pub loco_blend: f32,
    pub target_speed: f32,
    pub slowdown_rate: f32,
    pub run_speed: f32,
    pub walk_speed: f32,
    pub speed_scale: f32,
    pub _vec6c0: vector3,
    pub cur_anim: i32,
    pub cur_move: *mut move_info,
    pub timer6d4: GameTimer,
    pub cutscene_object: i32,
    pub script_object: i32,
    pub mount_link: i32,
    pub mount_flags: u32,
    pub hp_overflow: f32,
    pub pos_mod_text: f32,
    pub hp_text_timer: f32,
    pub pos_mod_text_timer: f32,
    pub float_text: [i8; 16],
    pub float_text_nul: i8,
    pub float_text_rgb: [u8; 3],
    pub float_text_scale: f32,
    pub _unk710: i32,
    pub move_turn_angle: f32,
    pub move_turn_applied: f32,
    pub info: *mut char_info,
    pub prop_tag: i32,
    pub default_prop_tag: i32,
    pub num_attachments: i32,
    pub attachments: [attachment; 5],
    pub equipment: [*mut item_info; 10],
    pub anim_lod_counter: i32,
    pub light_level: f32,
    pub net_update_timer: GameTimer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sound_ref {
    pub name: *mut i8,
    pub handle: i32,
    pub params: [u8; 3],
    pub _pad0b: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_info {
    pub action: *mut i8,
    pub anim_file: *mut i8,
    pub anim: i32,
    pub anim_class: i32,
    pub category: i32,
    pub id: i32,
    pub variant: i32,
    pub triggers: [u8; 28],
    pub sound: sound_ref,
    pub next: *mut move_info,
    pub hit_tag: *mut i8,
    pub effect: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct char_info {
    pub name: *mut i8,
    pub portrait: *mut i8,
    pub texture_effect: *mut i8,
    pub vfx: *mut i8,
    pub species: i32,
    pub checksum: u32,
    pub anim_folder: i32,
    pub anim_class: i32,
    pub anim_class_mask: u32,
    pub max_hp: i16,
    pub hp: i16,
    pub max_ap: i16,
    pub ap: i16,
    pub xp_gained: i32,
    pub level: i32,
    pub attack_radius: f32,
    pub damage: u16,
    pub _unk3a: [u8; 2],
    pub special_ability: i16,
    pub special_arg: i16,
    pub special_chance: f32,
    pub reflex_ability: i16,
    pub reflex_arg: i16,
    pub reflex_chance: f32,
    pub moves: [*mut u8; 16],
    pub team: i32,
    pub size: i32,
    pub skill: [u8; 84],
    pub up_skill: u8,
    pub down_skill: u8,
    pub right_skill: u8,
    pub left_skill: u8,
    pub alert_sound: sound_ref,
    pub resistance: [i32; 7],
    pub num_default_weapons: i16,
    pub default_weapons: [i16; 2],
    pub _pad11a: [u8; 2],
    pub default_weapon_materials: [i32; 2],
    pub prop_tag: i32,
    pub prop_tags: [*mut i8; 16],
    pub prop_tag_bones: [i16; 16],
    pub num_target_points: i16,
    pub target_points: [i16; 8],
    pub num_footstep_sets: i16,
    pub num_cast_spells: i16,
    pub _pad19e: [u8; 2],
    pub footstep_sounds_a: [[i32; 5]; 3],
    pub footstep_sounds_b: [[i32; 5]; 3],
    pub skin: i32,
    pub cast_spells: *mut u8,
    pub fov_range: f32,
    pub detection_range: f32,
    pub speedup_rate: f32,
    pub slowdown_rate: f32,
    pub slow_turn_rate: f32,
    pub fast_turn_rate: f32,
    pub moving_turn_rate: f32,
    pub intelligence: f32,
    pub has_light: u8,
    pub _pad241: [u8; 3],
    pub light_pos: *mut i8,
    pub light_color: [f32; 3],
    pub light_atten: f32,
    pub flags: u32,
    pub head_bone: i32,
    pub head_height: f32,
    pub icon_height: f32,
    pub alt_textures: *mut alt_texture_set,
    pub alt_index: i32,
    pub alt_parent: *mut char_info,
    pub num_drops: i32,
    pub drop_items: [i32; 17],
    pub drop_chances: [f32; 17],
    pub num_mp_drops: i32,
    pub mp_drop_items: [i32; 17],
    pub mp_drop_chances: [f32; 17],
    pub mp_drop_levels: [i32; 17],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ItemType {
    pub name: *mut i8,
    pub kind: i32,
    pub material: i32,
    pub model: *mut i8,
    pub mesh: *mut u8,
    pub animation: *mut i8,
    pub value: i32,
    pub slot: i32,
    pub skill_mods: [*mut u8; 4],
    pub resist_mods: [*mut u8; 4],
    pub stat_mods: [*mut u8; 2],
    pub status_effects: [i8; 9],
    pub _pad51: [u8; 3],
    pub ap_regen: f32,
    pub charge_effect: *mut u8,
    pub flags: u16,
    pub bitmap: i16,
    pub render_mask: [u8; 7],
    pub restricted: u8,
    pub _rpad_a4: [u8; 4],
    pub armour_textures: [[[u32; 4]; 4]; 2],
    pub armour_speed: f32,
    pub armour_weight: f32,
    pub protection: f32,
    pub _unkf4: u32,
    pub armour_triggered_effect: *mut u8,
    pub description: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct item_info {
    pub next: *mut item_info,
    pub type_: *mut ItemType,
    pub charges: i32,
    pub _unk0c: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Player {
    pub next: *mut Player,
    pub prev: *mut Player,
    pub char_info: i32,
    pub handle: i32,
    pub flags: u32,
    pub mp_owner: *mut u8,
    pub _unk18: i32,
    pub _unk1c: i32,
    pub num_progression: i32,
    pub progression: *mut u8,
    pub skill_cooldown: [GameTimer; 84],
    pub lent_max_hp: f32,
    pub skill_points: i32,
    pub skill_cap: i32,
    pub default_chain: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct script_object {
    pub end_mode: i32,
    pub _rpad_4: [u8; 4],
    pub actions: [u8; 1728],
    pub path: *mut u8,
    pub timer: GameTimer,
    pub num_actions: i32,
    pub cur_action: i32,
    pub handle: i32,
    pub suspended: u8,
    pub hidden: u8,
    pub _pad52a: [u8; 2],
    pub trigger_level: i32,
    pub trigger: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct item_obj {
    pub vtable: *mut u8,
    pub next: *mut u8,
    pub prev: *mut u8,
    pub type_: i32,
    pub pos: vector3,
    pub last_pos: vector3,
    pub centre_offset: vector3,
    pub start_navpoint: *mut u8,
    pub orient: matrix,
    pub last_orient: matrix,
    pub handle: i32,
    pub obj_flags: u32,
    pub bound_radius: f32,
    pub net_handle: i32,
    pub _unk90: i32,
    pub _unk94: i32,
    pub item: *mut item_info,
    pub count: i32,
    pub level_item: i32,
    pub in_container: *mut container,
    pub ground_face: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container {
    pub vtable: *mut u8,
    pub next: *mut u8,
    pub prev: *mut u8,
    pub type_: i32,
    pub pos: vector3,
    pub last_pos: vector3,
    pub centre_offset: vector3,
    pub start_navpoint: *mut u8,
    pub orient: matrix,
    pub last_orient: matrix,
    pub handle: i32,
    pub obj_flags: u32,
    pub bound_radius: f32,
    pub net_handle: i32,
    pub _unk90: i32,
    pub _unk94: i32,
    pub items: [*mut item_obj; 16],
    pub num_items: i32,
    pub user: i32,
    pub mesh_item_type: i32,
    pub lock: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct character_speech_record {
    pub text: [i8; 256],
    pub speaker: i32,
    pub time_left: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct spell_cooldown {
    pub handle: i32,
    pub spell: i32,
    pub timer: GameTimer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_fade {
    pub handle: i32,
    pub move_: i32,
    pub rate: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct alt_texture_set {
    pub name: [i8; 40],
    pub _unk28: [u8; 4],
    pub bitmaps: [i32; 15],
    pub count: u16,
    pub names: [[i8; 41]; 15],
}

const _: () = {
    assert!(size_of::<status_effect>() == 32 && align_of::<status_effect>() == 4);
    assert!(offset_of!(status_effect, kind) == 0);
    assert!(offset_of!(status_effect, timer) == 4);
    assert!(offset_of!(status_effect, fx) == 8);
    assert!(offset_of!(status_effect, source) == 12);
    assert!(offset_of!(status_effect, spell) == 16);
    assert!(offset_of!(status_effect, tick_timer) == 20);
    assert!(offset_of!(status_effect, tick_ms) == 24);
    assert!(offset_of!(status_effect, value) == 28);
    assert!(size_of::<ai_goal>() == 56 && align_of::<ai_goal>() == 8);
    assert!(offset_of!(ai_goal, type_) == 0);
    assert!(offset_of!(ai_goal, flags) == 4);
    assert!(offset_of!(ai_goal, id) == 8);
    assert!(offset_of!(ai_goal, time) == 12);
    assert!(offset_of!(ai_goal, priority) == 16);
    assert!(offset_of!(ai_goal, pos) == 20);
    assert!(offset_of!(ai_goal, layer) == 32);
    assert!(offset_of!(ai_goal, spell) == 36);
    assert!(offset_of!(ai_goal, target) == 40);
    assert!(offset_of!(ai_goal, arg) == 44);
    assert!(offset_of!(ai_goal, path) == 48);
    assert!(size_of::<ai_attacker>() == 8 && align_of::<ai_attacker>() == 4);
    assert!(offset_of!(ai_attacker, handle) == 0);
    assert!(offset_of!(ai_attacker, timer) == 4);
    assert!(size_of::<ai_state>() == 608 && align_of::<ai_state>() == 8);
    assert!(offset_of!(ai_state, mode) == 0);
    assert!(offset_of!(ai_state, submode) == 4);
    assert!(offset_of!(ai_state, prev_mode) == 8);
    assert!(offset_of!(ai_state, prev_submode) == 12);
    assert!(offset_of!(ai_state, pending_mode) == 16);
    assert!(offset_of!(ai_state, pending_submode) == 20);
    assert!(offset_of!(ai_state, combat_style) == 24);
    assert!(offset_of!(ai_state, timer) == 28);
    assert!(offset_of!(ai_state, approach_pos) == 32);
    assert!(offset_of!(ai_state, approach_layer) == 44);
    assert!(offset_of!(ai_state, timer30) == 48);
    assert!(offset_of!(ai_state, attack_range) == 52);
    assert!(offset_of!(ai_state, priority) == 56);
    assert!(offset_of!(ai_state, timer3c) == 60);
    assert!(offset_of!(ai_state, timer40) == 64);
    assert!(offset_of!(ai_state, timer44) == 68);
    assert!(offset_of!(ai_state, _unk48) == 72);
    assert!(offset_of!(ai_state, owner) == 80);
    assert!(offset_of!(ai_state, flags) == 88);
    assert!(offset_of!(ai_state, travel_dest) == 92);
    assert!(offset_of!(ai_state, target) == 104);
    assert!(offset_of!(ai_state, prev_target) == 108);
    assert!(offset_of!(ai_state, cast_point) == 112);
    assert!(offset_of!(ai_state, cast_arg) == 124);
    assert!(offset_of!(ai_state, wander_radius) == 128);
    assert!(offset_of!(ai_state, _unk7c) == 132);
    assert!(offset_of!(ai_state, handle_slot) == 136);
    assert!(offset_of!(ai_state, mode_target) == 140);
    assert!(offset_of!(ai_state, _unk88) == 144);
    assert!(offset_of!(ai_state, goals) == 152);
    assert!(offset_of!(ai_state, cur_goal) == 432);
    assert!(offset_of!(ai_state, emerge_move) == 436);
    assert!(offset_of!(ai_state, turn_move) == 440);
    assert!(offset_of!(ai_state, timer19c) == 444);
    assert!(offset_of!(ai_state, disable_timer) == 448);
    assert!(offset_of!(ai_state, disable_ms) == 452);
    assert!(offset_of!(ai_state, group) == 456);
    assert!(offset_of!(ai_state, formation_slot) == 464);
    assert!(offset_of!(ai_state, attackers) == 468);
    assert!(offset_of!(ai_state, attack_point_users) == 508);
    assert!(offset_of!(ai_state, path_started) == 540);
    assert!(offset_of!(ai_state, prev_path_started) == 544);
    assert!(offset_of!(ai_state, path_step) == 548);
    assert!(offset_of!(ai_state, steer_offset) == 552);
    assert!(offset_of!(ai_state, perception_timer) == 556);
    assert!(offset_of!(ai_state, steer_side) == 560);
    assert!(offset_of!(ai_state, path) == 568);
    assert!(offset_of!(ai_state, path_start) == 576);
    assert!(offset_of!(ai_state, avoid_handle) == 588);
    assert!(offset_of!(ai_state, timer224) == 592);
    assert!(offset_of!(ai_state, path_timer_a) == 596);
    assert!(offset_of!(ai_state, path_timer_b) == 600);
    assert!(offset_of!(ai_state, path_flags) == 604);
    assert!(offset_of!(ai_state, _pad231) == 605);
    assert!(size_of::<living_combat>() == 104 && align_of::<living_combat>() == 8);
    assert!(offset_of!(living_combat, owner) == 0);
    assert!(offset_of!(living_combat, target) == 8);
    assert!(offset_of!(living_combat, opponent) == 16);
    assert!(offset_of!(living_combat, timer) == 24);
    assert!(offset_of!(living_combat, _unk10) == 28);
    assert!(offset_of!(living_combat, state) == 32);
    assert!(offset_of!(living_combat, move_variant) == 36);
    assert!(offset_of!(living_combat, chain_learn) == 40);
    assert!(offset_of!(living_combat, _pad1d) == 41);
    assert!(offset_of!(living_combat, chain_count) == 44);
    assert!(offset_of!(living_combat, chain_index) == 48);
    assert!(offset_of!(living_combat, last_chain_skill) == 52);
    assert!(offset_of!(living_combat, attack_turn) == 56);
    assert!(offset_of!(living_combat, _pad2d) == 57);
    assert!(offset_of!(living_combat, defense_move) == 64);
    assert!(offset_of!(living_combat, anim) == 72);
    assert!(offset_of!(living_combat, chain_skill) == 76);
    assert!(offset_of!(living_combat, skill) == 80);
    assert!(offset_of!(living_combat, hits) == 84);
    assert!(offset_of!(living_combat, flinch_anim) == 88);
    assert!(offset_of!(living_combat, pos_mod) == 92);
    assert!(offset_of!(living_combat, cooldown) == 96);
    assert!(offset_of!(living_combat, backstab_full) == 100);
    assert!(offset_of!(living_combat, _pad51) == 101);
    assert!(size_of::<Character>() == 2088 && align_of::<Character>() == 8);
    assert!(offset_of!(Character, vtable) == 0);
    assert!(offset_of!(Character, next) == 8);
    assert!(offset_of!(Character, prev) == 16);
    assert!(offset_of!(Character, type_) == 24);
    assert!(offset_of!(Character, pos) == 28);
    assert!(offset_of!(Character, last_pos) == 40);
    assert!(offset_of!(Character, centre_offset) == 52);
    assert!(offset_of!(Character, start_navpoint) == 64);
    assert!(offset_of!(Character, orient) == 72);
    assert!(offset_of!(Character, last_orient) == 108);
    assert!(offset_of!(Character, handle) == 144);
    assert!(offset_of!(Character, obj_flags) == 148);
    assert!(offset_of!(Character, bound_radius) == 152);
    assert!(offset_of!(Character, net_handle) == 156);
    assert!(offset_of!(Character, _unk90) == 160);
    assert!(offset_of!(Character, _unk94) == 164);
    assert!(offset_of!(Character, team) == 168);
    assert!(offset_of!(Character, move_start_time) == 172);
    assert!(offset_of!(Character, trigger_latch) == 176);
    assert!(offset_of!(Character, _padA3) == 179);
    assert!(offset_of!(Character, death_move_sub) == 180);
    assert!(offset_of!(Character, death_move) == 184);
    assert!(offset_of!(Character, status) == 192);
    assert!(offset_of!(Character, timer2ec) == 768);
    assert!(offset_of!(Character, enemy_team_mask) == 772);
    assert!(offset_of!(Character, name) == 776);
    assert!(offset_of!(Character, instance) == 808);
    assert!(offset_of!(Character, live_next) == 816);
    assert!(offset_of!(Character, live_prev) == 824);
    assert!(offset_of!(Character, flags) == 832);
    assert!(offset_of!(Character, ai) == 840);
    assert!(offset_of!(Character, combat) == 1448);
    assert!(offset_of!(Character, loco_anims) == 1552);
    assert!(offset_of!(Character, base_max_hp) == 1624);
    assert!(offset_of!(Character, hp) == 1628);
    assert!(offset_of!(Character, base_max_ap) == 1632);
    assert!(offset_of!(Character, ap) == 1634);
    assert!(offset_of!(Character, level) == 1636);
    assert!(offset_of!(Character, _pad602) == 1638);
    assert!(offset_of!(Character, xp) == 1640);
    assert!(offset_of!(Character, hit_by_party) == 1644);
    assert!(offset_of!(Character, _pad609) == 1645);
    assert!(offset_of!(Character, move_fx) == 1648);
    assert!(offset_of!(Character, frametime) == 1652);
    assert!(offset_of!(Character, skill) == 1656);
    assert!(offset_of!(Character, light) == 1748);
    assert!(offset_of!(Character, move_sound) == 1752);
    assert!(offset_of!(Character, foot_tag_l) == 1756);
    assert!(offset_of!(Character, foot_tag_r) == 1758);
    assert!(offset_of!(Character, ground_hit) == 1760);
    assert!(offset_of!(Character, ground_lobj) == 1772);
    assert!(offset_of!(Character, ground_face) == 1774);
    assert!(offset_of!(Character, layer) == 1776);
    assert!(offset_of!(Character, _unk690) == 1780);
    assert!(offset_of!(Character, _pad692) == 1782);
    assert!(offset_of!(Character, stance_blend) == 1784);
    assert!(offset_of!(Character, forward_speed) == 1788);
    assert!(offset_of!(Character, velocity) == 1792);
    assert!(offset_of!(Character, loco_blend) == 1804);
    assert!(offset_of!(Character, target_speed) == 1808);
    assert!(offset_of!(Character, slowdown_rate) == 1812);
    assert!(offset_of!(Character, run_speed) == 1816);
    assert!(offset_of!(Character, walk_speed) == 1820);
    assert!(offset_of!(Character, speed_scale) == 1824);
    assert!(offset_of!(Character, _vec6c0) == 1828);
    assert!(offset_of!(Character, cur_anim) == 1840);
    assert!(offset_of!(Character, cur_move) == 1848);
    assert!(offset_of!(Character, timer6d4) == 1856);
    assert!(offset_of!(Character, cutscene_object) == 1860);
    assert!(offset_of!(Character, script_object) == 1864);
    assert!(offset_of!(Character, mount_link) == 1868);
    assert!(offset_of!(Character, mount_flags) == 1872);
    assert!(offset_of!(Character, hp_overflow) == 1876);
    assert!(offset_of!(Character, pos_mod_text) == 1880);
    assert!(offset_of!(Character, hp_text_timer) == 1884);
    assert!(offset_of!(Character, pos_mod_text_timer) == 1888);
    assert!(offset_of!(Character, float_text) == 1892);
    assert!(offset_of!(Character, float_text_nul) == 1908);
    assert!(offset_of!(Character, float_text_rgb) == 1909);
    assert!(offset_of!(Character, float_text_scale) == 1912);
    assert!(offset_of!(Character, _unk710) == 1916);
    assert!(offset_of!(Character, move_turn_angle) == 1920);
    assert!(offset_of!(Character, move_turn_applied) == 1924);
    assert!(offset_of!(Character, info) == 1928);
    assert!(offset_of!(Character, prop_tag) == 1936);
    assert!(offset_of!(Character, default_prop_tag) == 1940);
    assert!(offset_of!(Character, num_attachments) == 1944);
    assert!(offset_of!(Character, attachments) == 1948);
    assert!(offset_of!(Character, equipment) == 1992);
    assert!(offset_of!(Character, anim_lod_counter) == 2072);
    assert!(offset_of!(Character, light_level) == 2076);
    assert!(offset_of!(Character, net_update_timer) == 2080);
    assert!(size_of::<sound_ref>() == 16 && align_of::<sound_ref>() == 8);
    assert!(offset_of!(sound_ref, name) == 0);
    assert!(offset_of!(sound_ref, handle) == 8);
    assert!(offset_of!(sound_ref, params) == 12);
    assert!(offset_of!(sound_ref, _pad0b) == 15);
    assert!(size_of::<move_info>() == 104 && align_of::<move_info>() == 8);
    assert!(offset_of!(move_info, action) == 0);
    assert!(offset_of!(move_info, anim_file) == 8);
    assert!(offset_of!(move_info, anim) == 16);
    assert!(offset_of!(move_info, anim_class) == 20);
    assert!(offset_of!(move_info, category) == 24);
    assert!(offset_of!(move_info, id) == 28);
    assert!(offset_of!(move_info, variant) == 32);
    assert!(offset_of!(move_info, triggers) == 36);
    assert!(offset_of!(move_info, sound) == 64);
    assert!(offset_of!(move_info, next) == 80);
    assert!(offset_of!(move_info, hit_tag) == 88);
    assert!(offset_of!(move_info, effect) == 96);
    assert!(size_of::<char_info>() == 1160 && align_of::<char_info>() == 8);
    assert!(offset_of!(char_info, name) == 0);
    assert!(offset_of!(char_info, portrait) == 8);
    assert!(offset_of!(char_info, texture_effect) == 16);
    assert!(offset_of!(char_info, vfx) == 24);
    assert!(offset_of!(char_info, species) == 32);
    assert!(offset_of!(char_info, checksum) == 36);
    assert!(offset_of!(char_info, anim_folder) == 40);
    assert!(offset_of!(char_info, anim_class) == 44);
    assert!(offset_of!(char_info, anim_class_mask) == 48);
    assert!(offset_of!(char_info, max_hp) == 52);
    assert!(offset_of!(char_info, hp) == 54);
    assert!(offset_of!(char_info, max_ap) == 56);
    assert!(offset_of!(char_info, ap) == 58);
    assert!(offset_of!(char_info, xp_gained) == 60);
    assert!(offset_of!(char_info, level) == 64);
    assert!(offset_of!(char_info, attack_radius) == 68);
    assert!(offset_of!(char_info, damage) == 72);
    assert!(offset_of!(char_info, _unk3a) == 74);
    assert!(offset_of!(char_info, special_ability) == 76);
    assert!(offset_of!(char_info, special_arg) == 78);
    assert!(offset_of!(char_info, special_chance) == 80);
    assert!(offset_of!(char_info, reflex_ability) == 84);
    assert!(offset_of!(char_info, reflex_arg) == 86);
    assert!(offset_of!(char_info, reflex_chance) == 88);
    assert!(offset_of!(char_info, moves) == 96);
    assert!(offset_of!(char_info, team) == 224);
    assert!(offset_of!(char_info, size) == 228);
    assert!(offset_of!(char_info, skill) == 232);
    assert!(offset_of!(char_info, up_skill) == 316);
    assert!(offset_of!(char_info, down_skill) == 317);
    assert!(offset_of!(char_info, right_skill) == 318);
    assert!(offset_of!(char_info, left_skill) == 319);
    assert!(offset_of!(char_info, alert_sound) == 320);
    assert!(offset_of!(char_info, resistance) == 336);
    assert!(offset_of!(char_info, num_default_weapons) == 364);
    assert!(offset_of!(char_info, default_weapons) == 366);
    assert!(offset_of!(char_info, _pad11a) == 370);
    assert!(offset_of!(char_info, default_weapon_materials) == 372);
    assert!(offset_of!(char_info, prop_tag) == 380);
    assert!(offset_of!(char_info, prop_tags) == 384);
    assert!(offset_of!(char_info, prop_tag_bones) == 512);
    assert!(offset_of!(char_info, num_target_points) == 544);
    assert!(offset_of!(char_info, target_points) == 546);
    assert!(offset_of!(char_info, num_footstep_sets) == 562);
    assert!(offset_of!(char_info, num_cast_spells) == 564);
    assert!(offset_of!(char_info, _pad19e) == 566);
    assert!(offset_of!(char_info, footstep_sounds_a) == 568);
    assert!(offset_of!(char_info, footstep_sounds_b) == 628);
    assert!(offset_of!(char_info, skin) == 688);
    assert!(offset_of!(char_info, cast_spells) == 696);
    assert!(offset_of!(char_info, fov_range) == 704);
    assert!(offset_of!(char_info, detection_range) == 708);
    assert!(offset_of!(char_info, speedup_rate) == 712);
    assert!(offset_of!(char_info, slowdown_rate) == 716);
    assert!(offset_of!(char_info, slow_turn_rate) == 720);
    assert!(offset_of!(char_info, fast_turn_rate) == 724);
    assert!(offset_of!(char_info, moving_turn_rate) == 728);
    assert!(offset_of!(char_info, intelligence) == 732);
    assert!(offset_of!(char_info, has_light) == 736);
    assert!(offset_of!(char_info, _pad241) == 737);
    assert!(offset_of!(char_info, light_pos) == 744);
    assert!(offset_of!(char_info, light_color) == 752);
    assert!(offset_of!(char_info, light_atten) == 764);
    assert!(offset_of!(char_info, flags) == 768);
    assert!(offset_of!(char_info, head_bone) == 772);
    assert!(offset_of!(char_info, head_height) == 776);
    assert!(offset_of!(char_info, icon_height) == 780);
    assert!(offset_of!(char_info, alt_textures) == 784);
    assert!(offset_of!(char_info, alt_index) == 792);
    assert!(offset_of!(char_info, alt_parent) == 800);
    assert!(offset_of!(char_info, num_drops) == 808);
    assert!(offset_of!(char_info, drop_items) == 812);
    assert!(offset_of!(char_info, drop_chances) == 880);
    assert!(offset_of!(char_info, num_mp_drops) == 948);
    assert!(offset_of!(char_info, mp_drop_items) == 952);
    assert!(offset_of!(char_info, mp_drop_chances) == 1020);
    assert!(offset_of!(char_info, mp_drop_levels) == 1088);
    assert!(size_of::<ItemType>() == 328 && align_of::<ItemType>() == 8);
    assert!(offset_of!(ItemType, name) == 0);
    assert!(offset_of!(ItemType, kind) == 8);
    assert!(offset_of!(ItemType, material) == 12);
    assert!(offset_of!(ItemType, model) == 16);
    assert!(offset_of!(ItemType, mesh) == 24);
    assert!(offset_of!(ItemType, animation) == 32);
    assert!(offset_of!(ItemType, value) == 40);
    assert!(offset_of!(ItemType, slot) == 44);
    assert!(offset_of!(ItemType, skill_mods) == 48);
    assert!(offset_of!(ItemType, resist_mods) == 80);
    assert!(offset_of!(ItemType, stat_mods) == 112);
    assert!(offset_of!(ItemType, status_effects) == 128);
    assert!(offset_of!(ItemType, _pad51) == 137);
    assert!(offset_of!(ItemType, ap_regen) == 140);
    assert!(offset_of!(ItemType, charge_effect) == 144);
    assert!(offset_of!(ItemType, flags) == 152);
    assert!(offset_of!(ItemType, bitmap) == 154);
    assert!(offset_of!(ItemType, render_mask) == 156);
    assert!(offset_of!(ItemType, restricted) == 163);
    assert!(offset_of!(ItemType, _rpad_a4) == 164);
    assert!(offset_of!(ItemType, armour_textures) == 168);
    assert!(offset_of!(ItemType, armour_speed) == 296);
    assert!(offset_of!(ItemType, armour_weight) == 300);
    assert!(offset_of!(ItemType, protection) == 304);
    assert!(offset_of!(ItemType, _unkf4) == 308);
    assert!(offset_of!(ItemType, armour_triggered_effect) == 312);
    assert!(offset_of!(ItemType, description) == 320);
    assert!(size_of::<item_info>() == 24 && align_of::<item_info>() == 8);
    assert!(offset_of!(item_info, next) == 0);
    assert!(offset_of!(item_info, type_) == 8);
    assert!(offset_of!(item_info, charges) == 16);
    assert!(offset_of!(item_info, _unk0c) == 20);
    assert!(size_of::<Player>() == 416 && align_of::<Player>() == 8);
    assert!(offset_of!(Player, next) == 0);
    assert!(offset_of!(Player, prev) == 8);
    assert!(offset_of!(Player, char_info) == 16);
    assert!(offset_of!(Player, handle) == 20);
    assert!(offset_of!(Player, flags) == 24);
    assert!(offset_of!(Player, mp_owner) == 32);
    assert!(offset_of!(Player, _unk18) == 40);
    assert!(offset_of!(Player, _unk1c) == 44);
    assert!(offset_of!(Player, num_progression) == 48);
    assert!(offset_of!(Player, progression) == 56);
    assert!(offset_of!(Player, skill_cooldown) == 64);
    assert!(offset_of!(Player, lent_max_hp) == 400);
    assert!(offset_of!(Player, skill_points) == 404);
    assert!(offset_of!(Player, skill_cap) == 408);
    assert!(offset_of!(Player, default_chain) == 412);
    assert!(size_of::<script_object>() == 1800 && align_of::<script_object>() == 8);
    assert!(offset_of!(script_object, end_mode) == 0);
    assert!(offset_of!(script_object, _rpad_4) == 4);
    assert!(offset_of!(script_object, actions) == 8);
    assert!(offset_of!(script_object, path) == 1736);
    assert!(offset_of!(script_object, timer) == 1744);
    assert!(offset_of!(script_object, num_actions) == 1748);
    assert!(offset_of!(script_object, cur_action) == 1752);
    assert!(offset_of!(script_object, handle) == 1756);
    assert!(offset_of!(script_object, suspended) == 1760);
    assert!(offset_of!(script_object, hidden) == 1761);
    assert!(offset_of!(script_object, _pad52a) == 1762);
    assert!(offset_of!(script_object, trigger_level) == 1764);
    assert!(offset_of!(script_object, trigger) == 1768);
    assert!(size_of::<item_obj>() == 200 && align_of::<item_obj>() == 8);
    assert!(offset_of!(item_obj, vtable) == 0);
    assert!(offset_of!(item_obj, next) == 8);
    assert!(offset_of!(item_obj, prev) == 16);
    assert!(offset_of!(item_obj, type_) == 24);
    assert!(offset_of!(item_obj, pos) == 28);
    assert!(offset_of!(item_obj, last_pos) == 40);
    assert!(offset_of!(item_obj, centre_offset) == 52);
    assert!(offset_of!(item_obj, start_navpoint) == 64);
    assert!(offset_of!(item_obj, orient) == 72);
    assert!(offset_of!(item_obj, last_orient) == 108);
    assert!(offset_of!(item_obj, handle) == 144);
    assert!(offset_of!(item_obj, obj_flags) == 148);
    assert!(offset_of!(item_obj, bound_radius) == 152);
    assert!(offset_of!(item_obj, net_handle) == 156);
    assert!(offset_of!(item_obj, _unk90) == 160);
    assert!(offset_of!(item_obj, _unk94) == 164);
    assert!(offset_of!(item_obj, item) == 168);
    assert!(offset_of!(item_obj, count) == 176);
    assert!(offset_of!(item_obj, level_item) == 180);
    assert!(offset_of!(item_obj, in_container) == 184);
    assert!(offset_of!(item_obj, ground_face) == 192);
    assert!(size_of::<container>() == 312 && align_of::<container>() == 8);
    assert!(offset_of!(container, vtable) == 0);
    assert!(offset_of!(container, next) == 8);
    assert!(offset_of!(container, prev) == 16);
    assert!(offset_of!(container, type_) == 24);
    assert!(offset_of!(container, pos) == 28);
    assert!(offset_of!(container, last_pos) == 40);
    assert!(offset_of!(container, centre_offset) == 52);
    assert!(offset_of!(container, start_navpoint) == 64);
    assert!(offset_of!(container, orient) == 72);
    assert!(offset_of!(container, last_orient) == 108);
    assert!(offset_of!(container, handle) == 144);
    assert!(offset_of!(container, obj_flags) == 148);
    assert!(offset_of!(container, bound_radius) == 152);
    assert!(offset_of!(container, net_handle) == 156);
    assert!(offset_of!(container, _unk90) == 160);
    assert!(offset_of!(container, _unk94) == 164);
    assert!(offset_of!(container, items) == 168);
    assert!(offset_of!(container, num_items) == 296);
    assert!(offset_of!(container, user) == 300);
    assert!(offset_of!(container, mesh_item_type) == 304);
    assert!(offset_of!(container, lock) == 308);
    assert!(size_of::<character_speech_record>() == 264 && align_of::<character_speech_record>() == 4);
    assert!(offset_of!(character_speech_record, text) == 0);
    assert!(offset_of!(character_speech_record, speaker) == 256);
    assert!(offset_of!(character_speech_record, time_left) == 260);
    assert!(size_of::<spell_cooldown>() == 12 && align_of::<spell_cooldown>() == 4);
    assert!(offset_of!(spell_cooldown, handle) == 0);
    assert!(offset_of!(spell_cooldown, spell) == 4);
    assert!(offset_of!(spell_cooldown, timer) == 8);
    assert!(size_of::<move_fade>() == 12 && align_of::<move_fade>() == 4);
    assert!(offset_of!(move_fade, handle) == 0);
    assert!(offset_of!(move_fade, move_) == 4);
    assert!(offset_of!(move_fade, rate) == 8);
    assert!(size_of::<alt_texture_set>() == 724 && align_of::<alt_texture_set>() == 4);
    assert!(offset_of!(alt_texture_set, name) == 0);
    assert!(offset_of!(alt_texture_set, _unk28) == 40);
    assert!(offset_of!(alt_texture_set, bitmaps) == 44);
    assert!(offset_of!(alt_texture_set, count) == 104);
    assert!(offset_of!(alt_texture_set, names) == 106);
};
