//! The data of game/living_entity.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
const _: () = assert!(core::mem::size_of::<vector3>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}
const _: () = assert!(core::mem::size_of::<matrix>() == 36);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct obj {
    pub _vptr_obj: *mut core::ffi::c_void,
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub type_: i32,
    pub pos: vector3,
    pub last_pos: vector3,
    pub centre_offset: vector3,
    pub start_navpoint: *mut core::ffi::c_void,
    pub orient: matrix,
    pub last_orient: matrix,
    pub handle: i32,
    pub obj_flags: u32,
    pub bound_radius: f32,
    pub net_handle: i32,
    pub _unk90: i32,
    pub _unk94: i32,
}
const _: () = assert!(core::mem::size_of::<obj>() == 168);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameTimer {
    pub value: i32,
}
const _: () = assert!(core::mem::size_of::<GameTimer>() == 4);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_2712(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_2712>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct status_effect {
    pub kind: i32,
    pub timer: GameTimer,
    pub fx: i32,
    pub source: i32,
    pub f4: anon_2712,
    pub tick_timer: GameTimer,
    pub tick_ms: i32,
    pub value: f32,
}
const _: () = assert!(core::mem::size_of::<status_effect>() == 32);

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
    pub path: *mut core::ffi::c_void,
}
const _: () = assert!(core::mem::size_of::<ai_goal>() == 56);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_5775(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_5775>() == 4);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_57de(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_57de>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ai_attacker {
    pub handle: i32,
    pub timer: GameTimer,
}
const _: () = assert!(core::mem::size_of::<ai_attacker>() == 8);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_585e(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_585e>() == 4);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_589a(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_589a>() == 4);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_58d6(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_58d6>() == 4);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_5921(pub [u8; 4]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_5921>() == 4);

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
    pub owner: *mut core::ffi::c_void,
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
    pub f32: anon_5775,
    pub timer19c: GameTimer,
    pub disable_timer: GameTimer,
    pub disable_ms: i32,
    pub group: *mut core::ffi::c_void,
    pub f37: anon_57de,
    pub attackers: [ai_attacker; 5],
    pub attack_point_users: [i32; 8],
    pub path_started: i32,
    pub f41: anon_585e,
    pub path_step: i32,
    pub f43: anon_589a,
    pub perception_timer: GameTimer,
    pub f45: anon_58d6,
    pub path: *mut core::ffi::c_void,
    pub path_start: vector3,
    pub f48: anon_5921,
    pub timer224: GameTimer,
    pub path_timer_a: GameTimer,
    pub path_timer_b: GameTimer,
    pub path_flags: u8,
    pub _pad231: [u8; 3],
}
const _: () = assert!(core::mem::size_of::<ai_state>() == 608);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct living_combat {
    pub owner: *mut core::ffi::c_void,
    pub target: i32,
    pub opponent: *mut core::ffi::c_void,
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
    pub defense_move: *mut core::ffi::c_void,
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
const _: () = assert!(core::mem::size_of::<living_combat>() == 104);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct anon_1319(pub [u8; 72]);   // C++ union: kept as bytes
const _: () = assert!(core::mem::size_of::<anon_1319>() == 72);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct anon_1761 {
    pub slot: i32,
    pub item_type: i32,
}
const _: () = assert!(core::mem::size_of::<anon_1761>() == 8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Character {
    pub base_obj: obj,
    pub team: i32,
    pub move_start_time: f32,
    pub trigger_latch: [u8; 3],
    pub _padA3: u8,
    pub death_move_sub: i32,
    pub death_move: *mut core::ffi::c_void,
    pub status: [status_effect; 18],
    pub timer2ec: GameTimer,
    pub enemy_team_mask: u32,
    pub name: [u8; 32],
    pub instance: *mut core::ffi::c_void,
    pub live_next: *mut core::ffi::c_void,
    pub live_prev: *mut core::ffi::c_void,
    pub flags: u32,
    pub ai: ai_state,
    pub combat: living_combat,
    pub f17: anon_1319,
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
    pub cur_move: *mut core::ffi::c_void,
    pub timer6d4: GameTimer,
    pub cutscene_object: i32,
    pub script_object: i32,
    pub mount_link: i32,
    pub mount_flags: u32,
    pub hp_overflow: f32,
    pub pos_mod_text: f32,
    pub hp_text_timer: f32,
    pub pos_mod_text_timer: f32,
    pub float_text: [u8; 16],
    pub float_text_nul: u8,
    pub float_text_rgb: [u8; 3],
    pub float_text_scale: f32,
    pub _unk710: i32,
    pub move_turn_angle: f32,
    pub move_turn_applied: f32,
    pub info: *mut core::ffi::c_void,
    pub prop_tag: i32,
    pub default_prop_tag: i32,
    pub num_attachments: i32,
    pub attachments: [anon_1761; 5],
    pub equipment: [*mut core::ffi::c_void; 10],
    pub anim_lod_counter: i32,
    pub light_level: f32,
    pub net_update_timer: GameTimer,
}
const _: () = assert!(core::mem::size_of::<Character>() == 2088);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct spell_cooldown {
    pub handle: i32,
    pub spell: i32,
    pub timer: GameTimer,
}
const _: () = assert!(core::mem::size_of::<spell_cooldown>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// start-up; vtable: built by Character's C++ constructor from rs_startup_living_entity (data_c)
#[export_name = "living_list"]
pub static mut living_list: Character = unsafe { core::mem::zeroed() };

// start-up; vtable: built by Character's C++ constructor from rs_startup_living_entity (data_c)
#[export_name = "living_list_inactive"]
pub static mut living_list_inactive: Character = unsafe { core::mem::zeroed() };

// start-up: the implicit spell_cooldown constructor runs GameTimer::GameTimer on each timer (-1); handle and spell stay 0: a constant start value (data_c)
#[export_name = "spell_cooldowns"]
pub static mut spell_cooldowns: Al16<[spell_cooldown; 100]> = Al16(spell_cooldowns_start());

// start-up: GameTimer::GameTimer on each (-1), a constant start value (data_c)
#[export_name = "spell_global_timers"]
pub static mut spell_global_timers: Al16<[GameTimer; 108]> = Al16([GameTimer { value: -1 }; 108]);

// BY HAND: start-up
#[export_name = "ccmd_immortal"]
pub static mut ccmd_immortal: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_health"]
pub static mut ccmd_health: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_chance_gold"]
pub static mut ccmd_chance_gold: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_kill_summon"]
pub static mut ccmd_kill_summon: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_no_resist"]
pub static mut ccmd_no_resist: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_Spell_ap"]
pub static mut ccmd_Spell_ap: console_command = unsafe { core::mem::zeroed() };


const fn spell_cooldowns_start() -> [spell_cooldown; 100] {
    [spell_cooldown { handle: 0, spell: 0, timer: GameTimer { value: -1 } }; 100]
}
