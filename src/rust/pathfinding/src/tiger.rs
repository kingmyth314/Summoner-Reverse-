//! Round 3 of the parallel Rust port (2026-12-14): the Tiger Rider unit of Sum.exe (game/unnamed_tiger_0x499e50.cpp,
//! 0x499e50-0x49c83a): the boss's three weapon stages (spear, axe, on foot), the target choice, the mounted charge
//! (sub-mode 0x1f), the reposition and wander moves (0x20 / 0x21), the weapon move (0xe), the animation sets, the
//! mount handling, the four console commands and boss_dismount (the dismount Sum.exe shares for all three riders).
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined; the unit has no FIXED_BUILD or
//! EXPERIMENTAL_BUILD branch). The float expressions of more than one operation are evaluated in f64 and rounded where
//! the C++ rounds (the `maths` module below, each with a host test):
//! - vector3::len() (inline): `(float)sqrt(x*x + y*y + z*z)`, the sum in f64;
//! - tiger_pick_wander_point: the dot product `dir.x*to.x + to.z*dir.z + to.y*dir.y` in f64, rounded at the store;
//! - tiger_pick_target: `base - (t0 * 3.0f + t1)` in f64, rounded at the store;
//! - tiger_combat_update: the closing-speed arithmetic (disc, coast, accel_time, reach, vmax, w), each statement in
//!   f64 and rounded at its store; `coast * 0.1f > trigger_time` compared in f64, unrounded (0.1f widened).
//! Everything else is one f32 operation per stored value (one f32 operation done in f64 and rounded is the f32
//! operation).
//!
//! All data stays C++'s: the fight state `tiger` (one object, D3403), `tiger_mount`, `tiger_wander_misses`, the
//! characters. Character, ai_state, living_combat, char_info, move_info, item_info, ItemType, ai_group, ai_path and
//! spell_info are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/tiger_rust.h); `tiger_boss` and the small boss records are `#[repr(C)]` mirrors with
//! compile-time asserts. Every call out of the unit goes through an `extern "C"` shim `rs_cb_tg_*`
//! (src/decomp/modern/rust_tiger.cpp); calls between the unit's own functions are plain Rust calls. The twelve
//! ai_state members take the ai_state as `self_`.
//!
//! The order of the calls that draw random numbers (frand, frand_range, rand, random_direction, SetRandomTimeout,
//! tiger_pick_target) and of the short-circuit tests around them is the C++'s.
//!
//! Every export counts its calls in `rs_tiger_counters` (one slot per function, address order; slot 50 an event).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::sqrt_f64;
    /// vector3::len(): `(float)sqrt(x * x + y * y + z * z)`, the products and sums in f64.
    #[inline]
    pub fn len3(x: f32, y: f32, z: f32) -> f32 {
        let (x, y, z) = (x as f64, y as f64, z as f64);
        sqrt_f64(x * x + y * y + z * z) as f32
    }
    /// tiger_pick_wander_point: `dir.x * to.x + to.z * dir.z + to.y * dir.y` in f64, rounded (the float `dot`).
    #[inline]
    pub fn wander_dot(d: [f32; 3], t: [f32; 3]) -> f32 {
        (d[0] as f64 * t[0] as f64 + t[2] as f64 * d[2] as f64 + t[1] as f64 * d[1] as f64) as f32
    }
    /// tiger_pick_target: `base - (t0 * 3.0f + t1)` in f64, rounded.
    #[inline]
    pub fn pick_weight(base: f32, t0: f32, t1: f32) -> f32 {
        (base as f64 - (t0 as f64 * 3.0 + t1 as f64)) as f32
    }
    /// tiger_combat_update: how far the mount gets in the time left to the charge move's trigger (`trigger`), from its
    /// speed `v`, its acceleration `accel` and the distance `dist` to the target (the speed cap is 10, so 100 = 10^2).
    /// Each statement of the C++ in f64, rounded to f32 at its float store.
    #[inline]
    pub fn charge_reach(dist: f32, trigger: f32, accel: f32, v: f32) -> f32 {
        let (d, tt, a, vv) = (dist as f64, trigger as f64, accel as f64, v as f64);
        let disc = (vv * vv + a * d * 2.0) as f32;
        if disc > 100.0 {
            let coast = (d - (100.0 - vv * vv) / (a * 2.0)) as f32;
            if coast as f64 * (0.1f32 as f64) > tt {
                trigger * 10.0
            } else {
                let at = (tt - coast as f64 * (0.1f32 as f64)) as f32;
                let at = at as f64;
                (((10.0 - a * at) + 10.0) * at * 0.5 + coast as f64) as f32
            }
        } else {
            let vmax = sqrt_f64(disc as f64) as f32;
            let w = (vmax as f64 - tt * a) as f32;
            let (vm, w) = (vmax as f64, w as f64);
            ((vm * vm - w * w) / (a * 2.0)) as f32
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::c_char;
    use core::mem::{offset_of, size_of};
    use core::ptr::{addr_of_mut, null_mut};

    // ---- The C++ layouts (64-bit) -------------------------------------------------------------------------------

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct matrix {
        pub rvec: vector3,
        pub uvec: vector3,
        pub fvec: vector3,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct GameTimer {
        pub value: i32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct boss_attack {
        pub offense_point: i32,
        pub range_min: f32,
        pub range_max: f32,
        pub cos_max_angle: f32,
        pub enabled: i32,
        pub spell: i32,
        pub variation: i32,
        pub flags: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct boss_threat {
        pub handle: i32,
        pub threat: [f32; 4],
        pub timer: GameTimer,
    }
    /// Opaque: a Character (0x828 bytes in the 64-bit build), read through the CH_* offsets.
    #[repr(C)]
    pub struct Character {
        _opaque: [u8; 0],
    }
    /// Opaque: the ai_state sub-object (Character +0x348), read through the AI_* offsets.
    #[repr(C)]
    pub struct ai_state {
        _opaque: [u8; 0],
    }
    /// ai_score_target's query (engine/ai/ai.h).
    #[repr(C)]
    pub struct ai_target_query {
        pub self_: *mut Character,
        pub candidate: *mut Character,
        pub max_attackers: i32,
        pub result: *mut Character,
        pub best: f32,
        pub rating: f32,
    }
    /// The fight state at 0x2452a90 (engine/ai/unnamed_tiger_0x499e50.h). The bools are u8 here (the C++ keeps them
    /// 0 or 1; read as `!= 0` or `== 1` where the C++ compares with true).
    #[repr(C)]
    pub struct tiger_boss {
        pub stage: i32,
        pub target_stage: i32,
        pub dismount_stage_reached: u8,
        pub stage_trigger: u8,
        pub combat: u8,
        pub has_rider: u8,
        pub anim_remap_count: i32,
        pub remap_slot: [i32; 2],
        pub remap_weight: [f32; 2],
        pub weapon: *mut u8,
        pub axe: *mut u8,
        pub spear_uses_left: i32,
        pub weapon_ready: u8,
        pub _pad035: [u8; 3],
        pub threat: [boss_threat; 5],
        pub wander_point: vector3,
        pub _unk0bc: [u8; 0xc],
        pub wander_state: i32,
        pub state_b54: i32,
        pub reposition_state: i32,
        pub reposition_timer: GameTimer,
        pub wander_failures: i32,
        pub reposition_failures: i32,
        pub charge_state: i32,
        pub charge_trigger_time: f32,
        pub charging: u8,
        pub charge_fired: u8,
        pub move_trigger_pending: u8,
        pub _pad0eb: u8,
        pub cached_move: *mut u8,
        pub move_b78: *mut u8,
        pub pending_submode: i32,
        pub moves: [boss_attack; 6],
        pub cur_move: *mut boss_attack,
        pub target_timer: GameTimer,
        pub target: i32,
        pub flinch_status: [*mut u8; 3],
        pub flinch_area: [*mut u8; 3],
        pub anim_ride_stand: i32,
        pub anim_ride_ready: i32,
        pub anim_ride_walk: i32,
        pub anim_stage1_walk: i32,
        pub anim_ride_run: i32,
        pub anim_stage1_run: i32,
        pub anim_ride_ready_axe: i32,
        pub anim_stage2_walk: i32,
        pub anim_stage2_run: i32,
        pub anim_ready: i32,
        pub anim_ready_hurt: i32,
        pub anim_walk: i32,
        pub anim_run: i32,
    }

    // The same numbers as engine/rust/tiger_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 0x24 && size_of::<GameTimer>() == 4);
        assert!(size_of::<boss_attack>() == 0x20 && offset_of!(boss_attack, variation) == 0x18 && size_of::<boss_threat>() == 0x18);
        assert!(size_of::<ai_target_query>() == 0x28 && offset_of!(ai_target_query, max_attackers) == 0x10);
        assert!(offset_of!(ai_target_query, result) == 0x18 && offset_of!(ai_target_query, best) == 0x20);
        assert!(size_of::<tiger_boss>() == 0x240 && offset_of!(tiger_boss, anim_remap_count) == 0xc);
        assert!(offset_of!(tiger_boss, remap_slot) == 0x10 && offset_of!(tiger_boss, remap_weight) == 0x18);
        assert!(offset_of!(tiger_boss, weapon) == 0x20 && offset_of!(tiger_boss, axe) == 0x28);
        assert!(offset_of!(tiger_boss, spear_uses_left) == 0x30 && offset_of!(tiger_boss, weapon_ready) == 0x34);
        assert!(offset_of!(tiger_boss, threat) == 0x38 && offset_of!(tiger_boss, wander_point) == 0xb0);
        assert!(offset_of!(tiger_boss, wander_state) == 0xc8 && offset_of!(tiger_boss, reposition_timer) == 0xd4);
        assert!(offset_of!(tiger_boss, charge_state) == 0xe0 && offset_of!(tiger_boss, charging) == 0xe8);
        assert!(offset_of!(tiger_boss, cached_move) == 0xf0 && offset_of!(tiger_boss, pending_submode) == 0x100);
        assert!(offset_of!(tiger_boss, moves) == 0x104 && offset_of!(tiger_boss, cur_move) == 0x1c8);
        assert!(offset_of!(tiger_boss, target_timer) == 0x1d0 && offset_of!(tiger_boss, target) == 0x1d4);
        assert!(offset_of!(tiger_boss, flinch_status) == 0x1d8 && offset_of!(tiger_boss, flinch_area) == 0x1f0);
        assert!(offset_of!(tiger_boss, anim_ride_stand) == 0x208 && offset_of!(tiger_boss, anim_run) == 0x238);
    };

    // Character (obj base included), 64-bit offsets.
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_ORIENT: usize = 0x48;
    const CH_HANDLE: usize = 0x90;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_COMBAT: usize = 0x5a8;
    const CH_LOCO_ANIMS: usize = 0x610;
    const CH_ANIM_STAND: usize = 0x610;
    const CH_ANIM_NORM_WALK: usize = 0x614;
    const CH_ANIM_NORM_RUN: usize = 0x618;
    const CH_ANIM_READY: usize = 0x61c;
    const CH_ANIM_WALK: usize = 0x620;
    const CH_ANIM_RUN: usize = 0x624;
    const CH_ANIM_STAND_HURT: usize = 0x628;
    const CH_ANIM_NORM_WALK_HURT: usize = 0x62c;
    const CH_ANIM_NORM_RUN_HURT: usize = 0x630;
    const CH_ANIM_READY_HURT: usize = 0x634;
    const CH_ANIM_WALK_HURT: usize = 0x638;
    const CH_ANIM_RUN_HURT: usize = 0x63c;
    const CH_HP: usize = 0x65c;
    const CH_LAYER: usize = 0x6f0;
    const CH_STANCE_BLEND: usize = 0x6f8;
    const CH_VELOCITY: usize = 0x700;
    const CH_SPEED_SCALE: usize = 0x720;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_MOUNT_LINK: usize = 0x74c;
    const CH_MOUNT_FLAGS: usize = 0x750;
    const CH_INFO: usize = 0x788;
    const CH_PROP_TAG: usize = 0x790;
    const CH_NUM_ATTACHMENTS: usize = 0x798;
    const CH_ATTACHMENTS: usize = 0x79c; // { int slot; int item_type; } [5], 8 bytes each
    // ai_state, living_combat, char_info, move_info, item_info, ItemType, ai_group, ai_path, spell_info.
    const AI_SUBMODE: usize = 4;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TARGET: usize = 0x68;
    const AI_EMERGE_MOVE: usize = 0x1b4;
    const AI_DISABLE_TIMER: usize = 0x1c0;
    const AI_GROUP: usize = 0x1c8;
    const AI_PATH: usize = 0x238;
    const AI_PATH_FLAGS: usize = 0x25c;
    const CB_TARGET: usize = 8;
    const CB_STATE: usize = 0x20;
    const CI_SPECIES: usize = 0x20;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const CI_MOVES: usize = 0x60;
    const CI_SIZE: usize = 0xe4;
    const CI_FOV_RANGE: usize = 0x2c0;
    const CI_SPEEDUP_RATE: usize = 0x2c8;
    const MV_ACTION: usize = 0;
    const MV_ID: usize = 0x1c;
    const MV_TRIGGERS: usize = 0x24;
    const MV_NEXT: usize = 0x50;
    const IT_TYPE: usize = 8;
    const TY_ATTACK_RADIUS: usize = 0xb4;
    const GR_COUNT: usize = 0;
    const GR_MEMBERS: usize = 4;
    const PATH_POS: usize = 0;
    const PATH_NEXT: usize = 0x28;
    const SPELL_SIZE: usize = 0xa8;
    const SPELL_DISTANCE: usize = 0x98;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_MOUNT_TRAVEL: i32 = 11;
    const SPECIES_TIGER_RIDER: i32 = 0x57;
    const SPELL_TIGER_ROAR: i32 = 0x49;
    const TIGER_CHARGE_MOVE: i32 = 0xb8;
    const TIGER_NUM_MOVES: isize = 6;
    const BOSS_MAX_THREATS: usize = 5;
    const ARG_INT: u32 = 0x08;

    /// A field of a C++ object by byte offset (a place expression).
    macro_rules! fld {
        ($p:expr, $off:expr, $t:ty) => {
            *(($p as *mut u8).add($off) as *mut $t)
        };
    }
    macro_rules! cstr {
        ($s:literal) => {
            concat!($s, "\0").as_ptr() as *const c_char
        };
    }

    unsafe fn ch_ai(c: *mut Character) -> *mut ai_state {
        (c as *mut u8).add(CH_AI) as *mut ai_state
    }
    unsafe fn ch_info(c: *mut Character) -> *mut u8 {
        fld!(c, CH_INFO, *mut u8)
    }
    unsafe fn ch_pos(c: *mut Character) -> *mut vector3 {
        (c as *mut u8).add(CH_POS) as *mut vector3
    }
    unsafe fn ch_orient(c: *mut Character) -> *mut matrix {
        (c as *mut u8).add(CH_ORIENT) as *mut matrix
    }
    unsafe fn ch_size(c: *mut Character) -> i32 {
        fld!(ch_info(c), CI_SIZE, i32)
    }
    unsafe fn ch_layer(c: *mut Character) -> i32 {
        fld!(c, CH_LAYER, i32)
    }
    unsafe fn ch_species(c: *mut Character) -> i32 {
        fld!(ch_info(c), CI_SPECIES, i32)
    }
    unsafe fn ch_hidden(c: *mut Character) -> bool {
        fld!(c, CH_FLAGS, u32) & CF_HIDDEN != 0
    }
    /// The slot field of attachment `i` (not bounded, as in the C++: a raw offset from attachments[0]).
    unsafe fn att_slot(c: *mut Character, i: isize) -> *mut i32 {
        ((c as *mut u8).add(CH_ATTACHMENTS) as *mut i32).offset(2 * i)
    }
    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    fn sub3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    fn add3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    fn scale3(a: vector3, s: f32) -> vector3 {
        vector3 { x: a.x * s, y: a.y * s, z: a.z * s }
    }
    fn len(v: vector3) -> f32 {
        maths::len3(v.x, v.y, v.z)
    }

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        static mut tiger: tiger_boss;
        static mut tiger_mount: *mut Character;
        static mut tiger_wander_misses: i32;
        static mut living_list: u8; // a Character (the list's sentinel): only its address is used
        static mut spells: u8; // spell_info[MAX_SPELLS]: read through SPELL_SIZE / SPELL_DISTANCE
        static mut cur_character: *mut Character;
        static mut arg_type: u32;
        static mut command_argument_int: i32;
        static mut ai_move_flags: u32;

        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> i32;

        #[cfg_attr(feature = "retired_tiger", link_name = "rs_console_saves_process_command")] fn rs_cb_tg_process_command(types: i32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_engine_misc_print_to_console")] fn rs_cb_tg_print_to_console(text: *const c_char, flags: i32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_living_from_handle")] fn rs_cb_tg_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_get_mount")] fn rs_cb_tg_get_mount(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_get_rider")] fn rs_cb_tg_get_rider(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_rider_unlink_mount")] fn rs_cb_tg_rider_unlink_mount(c: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_boss_ensure_mount")] fn rs_cb_tg_boss_ensure_mount(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_boss_release_mount")] fn rs_cb_tg_boss_release_mount(c: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_item_type_find")] fn rs_cb_tg_item_type_find(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_item_create_weapon")] fn rs_cb_tg_item_create_weapon(kind: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_character_equip_item")] fn rs_cb_tg_character_equip_item(old1: *mut *mut u8, old2: *mut *mut u8, c: *mut Character, slot: i32, item: *mut u8);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_item_free")] fn rs_cb_tg_item_free(item: *mut u8);
        fn rs_cb_tg_clear_state_anims(c: *mut Character);
        fn rs_cb_tg_clear_action_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_update_locomotion_anim")] fn rs_cb_tg_update_locomotion_anim(c: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_characterinfo_charinfo_find_anim")] fn rs_cb_tg_charinfo_find_anim(info: *mut u8, name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_characterinfo_charinfo_find_move")] fn rs_cb_tg_charinfo_find_move(info: *mut u8, category: i32, id: i32, loaded_only: bool) -> *mut u8;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_tg_get_max_stat(c: *mut Character, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_move_finished")] fn rs_cb_tg_move_finished(c: *mut Character, mv: i32) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_vq_v3_random_direction")] fn rs_cb_tg_random_direction(v: *mut vector3);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_vq_v3_normalize_safe")] fn rs_cb_tg_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_vq_v3_normalize_safe_length")] fn rs_cb_tg_normalize_safe_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_vq_v3_normalize")] fn rs_cb_tg_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_engine_misc_frand")] fn rs_cb_tg_frand() -> f32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_engine_misc_frand_range")] fn rs_cb_tg_frand_range(lo: f32, hi: f32) -> f32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rand")] fn rs_cb_tg_rand() -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_pf_point_is_navigable")] fn rs_cb_tg_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ai_path_find_new")] fn rs_cb_tg_ai_path_find_new(s: *mut ai_state, from: *mut vector3, from_layer: i32, to: *mut vector3, to_layer: i32,
                                     size: i32, cost_bias: f32) -> *mut u8;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ai_set_mode")] fn rs_cb_tg_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ai_go_idle")] fn rs_cb_tg_ai_go_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ai_go_mount_idle")] fn rs_cb_tg_ai_go_mount_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_am_follow_path")] fn rs_cb_tg_ai_follow_path(s: *mut ai_state, speed: f32) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ai_enter_combat")] fn rs_cb_tg_ai_enter_combat(s: *mut ai_state);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ac_combat_approach")] fn rs_cb_tg_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ac_combat_melee_attack")] fn rs_cb_tg_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ac_combat_close_in")] fn rs_cb_tg_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ac_combat_ranged_attack")] fn rs_cb_tg_ai_combat_ranged_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ai_claim_attack_slot")] fn rs_cb_tg_ai_claim_attack_slot(s: *mut ai_state, self_: *mut Character, attacker: *mut Character, ms: i32, slot: i32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ac_alert_guards_of_target")] fn rs_cb_tg_ai_alert_guards_of_target(s: *mut ai_state, attacker: *mut Character);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_am_turn_towards")] fn rs_cb_tg_ai_turn_towards(s: *mut ai_state, point: *mut vector3, boss_rate: bool) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_ai_score_target")] fn rs_cb_tg_ai_score_target(q: *mut ai_target_query, boss_list: bool);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_find_move")] fn rs_cb_tg_find_move(c: *mut Character, category: i32, id: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_tg_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn rs_cb_tg_timer_set_random(t: *mut GameTimer, lo: i32, hi: i32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_mem_time_gt_invalidate")] fn rs_cb_tg_timer_invalidate(t: *mut GameTimer);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_mem_time_gt_valid")] fn rs_cb_tg_timer_valid(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_tg_timer_elapsed(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_mem_time_gt_GetRemainingTime")] fn rs_cb_tg_timer_remaining(t: *mut GameTimer) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_cb_tg_timer_elapsed_time(t: *mut GameTimer) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_boss_rider_random_sound")] fn rs_cb_tg_boss_rider_random_sound(pos: *mut vector3);
        fn rs_cb_tg_get_set_time(c: *mut Character, t: *mut f32, set: bool);
        fn rs_cb_tg_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        fn rs_cb_tg_bone_world_transform(c: *mut Character, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3,
                                         out_orient: *mut matrix, out_pos: *mut vector3);
        fn rs_cb_tg_level_filename() -> *const c_char;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_get_current_move")] fn rs_cb_tg_get_current_move(c: *mut Character) -> *mut u8;
        fn rs_cb_tg_combat_is_busy(c: *mut Character) -> bool;
        fn rs_cb_tg_combat_update(c: *mut Character, move_id: i32) -> bool;
        fn rs_cb_tg_get_hit_by_spell(c: *mut Character, spell: i32, source: i32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_engine_misc_ix_point_linesegment")] fn rs_cb_tg_ix_point_linesegment(p: *const vector3, a: *const vector3, b: *const vector3, closest: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_distance_between_edges")] fn rs_cb_tg_distance_between_edges(c: *mut Character, other: *mut Character, flat: bool, point: i32) -> f32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_play_move")] fn rs_cb_tg_play_move(c: *mut Character, mv: i32, speed: f32, keep: bool, clear_actions: bool, held: bool) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_move_trigger_fired")] fn rs_cb_tg_move_trigger_fired(c: *mut Character, trigger: i32, latch: bool) -> i32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_move_progress")] fn rs_cb_tg_move_progress(c: *mut Character, anim: i32) -> f32;
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_move_trigger_mark")] fn rs_cb_tg_move_trigger_mark(c: *mut Character, trigger: i32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_object_life_process_anim")] fn rs_cb_tg_process_anim(c: *mut Character, frametime: f32);
        #[cfg_attr(feature = "retired_tiger", link_name = "rs_char_motion_find_ground")] fn rs_cb_tg_find_ground(c: *mut Character);
    }
    use crate::glue::cfmt::atoi;

    unsafe fn g() -> *mut tiger_boss {
        addr_of_mut!(tiger)
    }
    unsafe fn move_ptr(i: isize) -> *mut boss_attack {
        (addr_of_mut!((*g()).moves) as *mut boss_attack).offset(i)
    }
    unsafe fn living_list_head() -> *mut Character {
        addr_of_mut!(living_list) as *mut Character
    }
    unsafe fn level_is(name: *const c_char) -> bool {
        _stricmp(rs_cb_tg_level_filename(), name) == 0
    }
    unsafe fn repos_timer() -> *mut GameTimer {
        addr_of_mut!((*g()).reposition_timer)
    }
    unsafe fn target_timer() -> *mut GameTimer {
        addr_of_mut!((*g()).target_timer)
    }
    /// path_find_new for the owner from its position to `dest` on its own layer (the C++'s free-standing call inside
    /// an ai_state member: `this->path_find_new`).
    unsafe fn path_to(s: *mut ai_state, dest: *mut vector3) -> bool {
        let o = owner(s);
        !rs_cb_tg_ai_path_find_new(s, ch_pos(o), ch_layer(o), dest, ch_layer(o), ch_size(o), 0.0).is_null()
    }
    /// The three weapons (spear in hand, the axe) into the hand: character_equip_item and the freed old items.
    unsafe fn equip(c: *mut Character, item: *mut u8) {
        let mut old1: *mut u8 = null_mut();
        let mut old2: *mut u8 = null_mut();
        rs_cb_tg_character_equip_item(&mut old1, &mut old2, c, 5, item);
        if !old1.is_null() {
            rs_cb_tg_item_free(old1);
        }
        if !old2.is_null() {
            rs_cb_tg_item_free(old2);
        }
    }
    /// The axe in hand (when not handed over yet), the four spear tags emptied (slot 0x11), the axe tag in `axe_slot`.
    unsafe fn axe_in_hand(c: *mut Character, axe_slot: i32) {
        let gb = g();
        if !(*gb).axe.is_null() {
            let axe = (*gb).axe;
            let mut old1: *mut u8 = null_mut();
            let mut old2: *mut u8 = null_mut();
            rs_cb_tg_character_equip_item(&mut old1, &mut old2, c, 5, axe);
            (*gb).axe = null_mut();
            if !old1.is_null() {
                rs_cb_tg_item_free(old1);
            }
            if !old2.is_null() {
                rs_cb_tg_item_free(old2);
            }
        }
        *att_slot(c, 4) = axe_slot;
        for i in 0..4 {
            *att_slot(c, i) = 0x11;
        }
        fld!(c, CH_NUM_ATTACHMENTS, i32) = 5;
        (*gb).spear_uses_left = 0;
    }
    /// The stand / walk / run groups of a set: each anim other than -1 fills its group's slots.
    unsafe fn set_stand4(c: *mut Character, anim: i32) {
        if anim != -1 {
            fld!(c, CH_ANIM_STAND, i32) = anim;
            fld!(c, CH_ANIM_READY, i32) = anim;
            fld!(c, CH_ANIM_STAND_HURT, i32) = anim;
            fld!(c, CH_ANIM_READY_HURT, i32) = anim;
        }
    }
    unsafe fn set_walk4(c: *mut Character, anim: i32) {
        if anim != -1 {
            fld!(c, CH_ANIM_NORM_WALK, i32) = anim;
            fld!(c, CH_ANIM_WALK, i32) = anim;
            fld!(c, CH_ANIM_NORM_WALK_HURT, i32) = anim;
            fld!(c, CH_ANIM_WALK_HURT, i32) = anim;
        }
    }
    unsafe fn set_run4(c: *mut Character, anim: i32) {
        if anim != -1 {
            fld!(c, CH_ANIM_NORM_RUN, i32) = anim;
            fld!(c, CH_ANIM_RUN, i32) = anim;
            fld!(c, CH_ANIM_NORM_RUN_HURT, i32) = anim;
            fld!(c, CH_ANIM_RUN_HURT, i32) = anim;
        }
    }
    /// The on-foot stand set: ready into ready / stand, ready_hurt into the two hurt slots.
    unsafe fn set_foot_stand(c: *mut Character, ready: i32, ready_hurt: i32) {
        if ready != -1 {
            fld!(c, CH_ANIM_READY, i32) = ready;
            fld!(c, CH_ANIM_STAND, i32) = ready;
        }
        if ready_hurt != -1 {
            fld!(c, CH_ANIM_STAND_HURT, i32) = ready_hurt;
            fld!(c, CH_ANIM_READY_HURT, i32) = ready_hurt;
        }
    }
    unsafe fn refresh_anims(c: *mut Character) {
        rs_cb_tg_clear_state_anims(c);
        rs_cb_tg_clear_action_anims(c);
        rs_cb_tg_update_locomotion_anim(c);
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    pub const C_CMD_STAGE: usize = 0;
    pub const C_CMD_UNLINK: usize = 1;
    pub const C_CMD_COMBAT: usize = 2;
    pub const C_FIND_RIDER: usize = 3;
    pub const C_CMD_SOLO: usize = 4;
    pub const C_CUR_MOVE_INDEX: usize = 5;
    pub const C_RIDE_STAND_ANIMS: usize = 6;
    pub const C_STAGE1_ANIMS: usize = 7;
    pub const C_STAGE2_ANIMS: usize = 8;
    pub const C_SET_FLINCH: usize = 9;
    pub const C_EQUIP_WEAPON: usize = 10;
    pub const C_SWAP_WEAPON: usize = 11;
    pub const C_SETUP_ANIMS: usize = 12;
    pub const C_RIDE_ANIMS: usize = 13;
    pub const C_CHECK_STAGE: usize = 14;
    pub const C_PICK_WANDER_POINT: usize = 15;
    pub const C_WANDER_START: usize = 16;
    pub const C_INIT_MOVE_TABLE: usize = 17;
    pub const C_LOAD_ANIMS: usize = 18;
    pub const C_RESET_B58: usize = 19;
    pub const C_RESET_B50: usize = 20;
    pub const C_RESET_B54: usize = 21;
    pub const C_RESET_MOVE_STATE: usize = 22;
    pub const C_CACHE_MOVE_B8: usize = 23;
    pub const C_BOSS_LOAD: usize = 24;
    pub const C_UNLOAD: usize = 25;
    pub const C_SEAT_RIDER: usize = 26;
    pub const C_AI_IDLE: usize = 27;
    pub const C_THREAT_FIND: usize = 28;
    pub const C_PICK_TARGET: usize = 29;
    pub const C_CHOOSE_ATTACK: usize = 30;
    pub const C_PATH_TO_TARGET: usize = 31;
    pub const C_COMBAT_UPDATE: usize = 32;
    pub const C_APPROACH_TARGET: usize = 33;
    pub const C_WANDER_UPDATE: usize = 34;
    pub const C_REPOSITION_UPDATE: usize = 35;
    pub const C_AI_FRAME: usize = 36;
    pub const C_REMAP_IN: usize = 37;
    pub const C_REMAP_OUT: usize = 38;
    pub const C_STAGE_MOVE_UPDATE: usize = 39;
    pub const C_FOOT_ANIMS: usize = 40;
    pub const C_BOSS_DISMOUNT: usize = 41;
    pub const C_DISMOUNT: usize = 42;
    pub const C_SCRIPT_HOOK: usize = 43;
    pub const C_MOVE_DONE_HOOK: usize = 44;
    pub const C_MOVE_IN_RANGE: usize = 45;
    pub const C_ATTACK_RANGE: usize = 46;
    pub const C_RESTORE_RIDE_ANIMS: usize = 47;
    pub const C_MOVE_TRIGGER: usize = 48;
    pub const C_SET_SOLO: usize = 49;
    /// Event: tiger_pick_target saw an AI group of more than five members (the C++'s cand[5] would be written past).
    pub const C_EV_GROUP_OVER_5: usize = 50;
    pub const C_COUNT: usize = 51;

    rs_counters!(rs_tiger_counters, TgCounters, C_COUNT);

    // ---- The console commands ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_tiger_stage() {
        count(C_CMD_STAGE);
        rs_cb_tg_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 {
            if command_argument_int >= 0 && command_argument_int <= 3 {
                (*g()).target_stage = command_argument_int;
            } else {
                rs_cb_tg_print_to_console(cstr!("Invalid stage for tiger rider\n"), 0);
            }
        }
    }

    /// Unlinks rider and mount (both sides' link fields): the mount first, as the C++ stores them.
    unsafe fn unlink_pair(rider: *mut Character, mount: *mut Character) {
        fld!(mount, CH_MOUNT_FLAGS, u32) = 0;
        fld!(mount, CH_MOUNT_LINK, i32) = -1;
        fld!(mount, CH_AI + AI_TARGET, i32) = -1;
        fld!(mount, CH_FLAGS, u32) &= !0x20;
        fld!(rider, CH_MOUNT_FLAGS, u32) = 0;
        fld!(rider, CH_MOUNT_LINK, i32) = -1;
        fld!(rider, CH_FLAGS, u32) |= CF_COMBAT_READY;
    }

    /// The last living entity of species 0x57, NULL when none.
    unsafe fn last_tiger_rider() -> *mut Character {
        let head = living_list_head();
        let mut found: *mut Character = null_mut();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if ch_species(c) == SPECIES_TIGER_RIDER {
                found = c;
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        found
    }

    /// The last tiger rider of the living list is unlinked from its mount.
    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_tiger_unlink() {
        count(C_CMD_UNLINK);
        let rider = last_tiger_rider();
        if rider.is_null() {
            return;
        }
        let m = rs_cb_tg_get_mount(rider);
        if m.is_null() {
            return;
        }
        unlink_pair(rider, m);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_tiger_combat() {
        count(C_CMD_COMBAT);
        (*g()).combat = 1;
        rs_cb_tg_print_to_console(cstr!("Setting tiger's ai state to combat\n"), 0);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_find_rider() -> *mut Character {
        count(C_FIND_RIDER);
        last_tiger_rider()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_tiger_solo() {
        count(C_CMD_SOLO);
        let c = rs_tiger_find_rider();
        if !c.is_null() {
            rs_tiger_set_solo(c);
        }
    }

    // ---- Moves and animation sets ----------------------------------------------------------------------------------

    /// The index of tiger_cur_move in the move table, -1 when none or outside (a pointer difference in records).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_current_move_index() -> i32 {
        count(C_CUR_MOVE_INDEX);
        let cur = (*g()).cur_move;
        if !cur.is_null() {
            // the C++'s pointer subtraction: the byte difference shifted right by 5 (clang's exact division by the
            // record size, 0x20: sar, so a misaligned pointer rounds down as in the C++)
            let d = (cur as isize).wrapping_sub(move_ptr(0) as isize) >> 5;
            let i = d as i32;
            if i >= 0 && (i as isize) < TIGER_NUM_MOVES {
                return i;
            }
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_set_ride_stand_anims(c: *mut Character) {
        count(C_RIDE_STAND_ANIMS);
        let gb = g();
        let stand = (*gb).anim_ride_stand;
        fld!(c, CH_ANIM_READY, i32) = stand;
        fld!(c, CH_ANIM_READY_HURT, i32) = stand;
        let walk = (*gb).anim_ride_walk;
        fld!(c, CH_ANIM_WALK, i32) = walk;
        fld!(c, CH_ANIM_WALK_HURT, i32) = walk;
        let run = (*gb).anim_ride_run;
        fld!(c, CH_ANIM_RUN, i32) = run;
        fld!(c, CH_ANIM_RUN_HURT, i32) = run;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_set_stage1_anims(c: *mut Character) {
        count(C_STAGE1_ANIMS);
        let gb = g();
        let ready = (*gb).anim_ride_ready;
        fld!(c, CH_ANIM_READY, i32) = ready;
        fld!(c, CH_ANIM_READY_HURT, i32) = ready;
        let walk = (*gb).anim_stage1_walk;
        fld!(c, CH_ANIM_WALK, i32) = walk;
        fld!(c, CH_ANIM_WALK_HURT, i32) = walk;
        let run = (*gb).anim_stage1_run;
        fld!(c, CH_ANIM_RUN, i32) = run;
        fld!(c, CH_ANIM_RUN_HURT, i32) = run;
    }

    /// The stand slots get stage2_walk too (as the C++: ride_horse_ready_axe is loaded, never used).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_set_stage2_anims(c: *mut Character) {
        count(C_STAGE2_ANIMS);
        let gb = g();
        let stand = (*gb).anim_stage2_walk;
        fld!(c, CH_ANIM_STAND, i32) = stand;
        fld!(c, CH_ANIM_READY, i32) = stand;
        fld!(c, CH_ANIM_STAND_HURT, i32) = stand;
        fld!(c, CH_ANIM_READY_HURT, i32) = stand;
        let walk = (*gb).anim_stage2_walk;
        fld!(c, CH_ANIM_NORM_WALK, i32) = walk;
        fld!(c, CH_ANIM_WALK, i32) = walk;
        fld!(c, CH_ANIM_NORM_WALK_HURT, i32) = walk;
        fld!(c, CH_ANIM_WALK_HURT, i32) = walk;
        let run = (*gb).anim_stage2_run;
        fld!(c, CH_ANIM_NORM_RUN, i32) = run;
        fld!(c, CH_ANIM_RUN, i32) = run;
        fld!(c, CH_ANIM_NORM_RUN_HURT, i32) = run;
        fld!(c, CH_ANIM_RUN_HURT, i32) = run;
    }

    /// The "stageN_flinch_area" / "stageN_flinch_status" moves into the per-stage slots (the index is not bounded, as
    /// in the C++); stage 1 copies stage 2's. The C++'s message for a bad $Action goes to a local buffer nothing reads
    /// (a dead sprintf), so the Rust does not format it.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_rider_set_flinch(moves: *mut u8) {
        count(C_SET_FLINCH);
        let gb = g();
        let area = addr_of_mut!((*gb).flinch_area) as *mut *mut u8;
        let status = addr_of_mut!((*gb).flinch_status) as *mut *mut u8;
        let mut m = moves;
        while !m.is_null() {
            let mut p = fld!(m, MV_ACTION, *const c_char);
            if !p.is_null() && _strnicmp(p, cstr!("stage"), 5) == 0 {
                p = p.add(5);
                let num: [c_char; 2] = [*p, 0];
                let stage = atoi(num.as_ptr()) - 1;
                p = p.add(9);
                if _stricmp(p, cstr!("area")) == 0 {
                    *area.offset(stage as isize) = m;
                } else if _stricmp(p, cstr!("status")) == 0 {
                    *status.offset(stage as isize) = m;
                }
            }
            m = fld!(m, MV_NEXT, *mut u8);
        }
        (*gb).flinch_area[0] = (*gb).flinch_area[1];
        (*gb).flinch_status[0] = (*gb).flinch_status[1];
    }

    /// Stage 1: mounted (unless on_foot), the spear on four tags and the axe on the fifth, four spear moves left.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_equip_weapon(c: *mut Character, on_foot: bool) {
        count(C_EQUIP_WEAPON);
        let gb = g();
        if !on_foot {
            rs_cb_tg_boss_ensure_mount(c);
            set_stand4(c, (*gb).anim_ride_stand);
            set_walk4(c, (*gb).anim_ride_walk);
            set_run4(c, (*gb).anim_ride_run);
        }
        let spear = rs_cb_tg_item_type_find(cstr!("TigerSpear"));
        let weapon = rs_cb_tg_item_create_weapon(spear);
        (*gb).weapon = weapon;
        let axe = rs_cb_tg_item_type_find(cstr!("TigerAxe"));
        (*gb).axe = rs_cb_tg_item_create_weapon(axe);
        equip(c, weapon);
        for i in 0..4 {
            *att_slot(c, i).add(1) = spear;
        }
        *att_slot(c, 0) = 0xb;
        *att_slot(c, 1) = 0xc;
        *att_slot(c, 2) = 0xd;
        *att_slot(c, 3) = 0xe;
        *att_slot(c, 4).add(1) = axe;
        *att_slot(c, 4) = 4;
        fld!(c, CH_NUM_ATTACHMENTS, i32) = 5;
        (*gb).spear_uses_left = 4;
        (*gb).target = -1;
    }

    /// Stage 2: the axe in hand, the four spear tags emptied (slot 0x11).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_swap_weapon(c: *mut Character) {
        count(C_SWAP_WEAPON);
        axe_in_hand(c, 4);
    }

    /// Stage 3, on foot: the walking animations, the axe in hand (slot 0), off the mount.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_setup_anims(c: *mut Character) {
        count(C_SETUP_ANIMS);
        let gb = g();
        set_foot_stand(c, (*gb).anim_ready, (*gb).anim_ready_hurt);
        set_walk4(c, (*gb).anim_walk);
        set_run4(c, (*gb).anim_run);
        axe_in_hand(c, 0);
        rs_cb_tg_boss_release_mount(c);
        refresh_anims(c);
    }

    /// boss_set_ride_anims: back on the mount, stage 2.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_set_ride_anims(c: *mut Character) {
        count(C_RIDE_ANIMS);
        set_stand4(c, rs_cb_tg_charinfo_find_anim(ch_info(c), cstr!("ride_horse_stand")));
        set_walk4(c, rs_cb_tg_charinfo_find_anim(ch_info(c), cstr!("ride_horse_walk")));
        set_run4(c, rs_cb_tg_charinfo_find_anim(ch_info(c), cstr!("ride_horse_run")));
        rs_cb_tg_boss_ensure_mount(c);
        let gb = g();
        (*gb).target_stage = 2;
        (*gb).stage = 2;
        refresh_anims(c);
        (*gb).has_rider = 1;
    }

    /// A forced stage, else below 50 % HP stage 3 (after the current move and the level script's answer), above 50 %
    /// with the spear used up stage 2, else stage 1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_check_stage(self_: *mut ai_state) {
        count(C_CHECK_STAGE);
        let gb = g();
        if (*gb).target_stage != 0 {
            if (*gb).stage == (*gb).target_stage {
                return;
            }
            match (*gb).target_stage {
                3 => {
                    rs_tiger_setup_anims(owner(self_));
                    (*gb).stage = 3;
                }
                2 => {
                    rs_tiger_swap_weapon(owner(self_));
                    (*gb).stage = 2;
                }
                1 => {
                    rs_tiger_equip_weapon(owner(self_), false);
                    (*gb).stage = 1;
                }
                _ => {
                    (*gb).target_stage = 0;
                }
            }
            return;
        }
        let c = owner(self_);
        let max = rs_cb_tg_get_max_stat(c, 0);
        let frac = fld!(c, CH_HP, f32) / max as f32;
        if frac < 0.5 {
            if (*gb).stage == 3 {
                return;
            }
            let o = owner(self_);
            if !rs_cb_tg_move_finished(o, fld!(o, CH_CUR_ANIM, i32)) {
                return;
            }
            if (*gb).dismount_stage_reached == 0 {
                (*gb).dismount_stage_reached = 1;
                (*gb).stage_trigger = 0;
                return;
            }
            if (*gb).stage_trigger != 0 {
                rs_tiger_setup_anims(owner(self_));
                (*gb).stage = 3;
            }
            return;
        }
        if frac > 0.5 && (*gb).spear_uses_left == 0 {
            if (*gb).stage != 2 {
                rs_tiger_swap_weapon(owner(self_));
                (*gb).stage = 2;
            }
            return;
        }
        if (*gb).stage != 1 {
            rs_tiger_equip_weapon(owner(self_), false);
            (*gb).stage = 1;
        }
    }

    /// A random horizontal direction whose dot product with (target - self) lies in [dot_min, dot_max], at
    /// rmin..rmax from the target, more than min_dist from self and navigable: into tiger_wander_point.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_pick_wander_point(self_: *mut Character, target: *mut Character, tries: i32, rmin: f32,
                                                        rmax: f32, dot_min: f32, dot_max: f32, min_dist: f32) -> bool {
        count(C_PICK_WANDER_POINT);
        let to = sub3(*ch_pos(target), *ch_pos(self_));
        let mut tries = tries;
        loop {
            let t = tries;
            tries = tries.wrapping_sub(1);
            if t == 0 {
                break;
            }
            let mut dir = vector3::default();
            rs_cb_tg_random_direction(&mut dir);
            dir.y = 0.0;
            rs_cb_tg_normalize_safe(&mut dir);
            let dot = maths::wander_dot([dir.x, dir.y, dir.z], [to.x, to.y, to.z]);
            if dot < dot_min {
                continue;
            }
            if dot > dot_max {
                continue;
            }
            let s = rs_cb_tg_frand_range(rmin, rmax);
            dir = scale3(dir, s);
            dir = add3(dir, *ch_pos(target));
            if len(sub3(dir, *ch_pos(self_))) <= min_dist {
                continue;
            }
            if rs_cb_tg_pf_point_is_navigable(&dir, ch_size(self_), ch_layer(self_)) {
                (*g()).wander_point = dir;
                return true;
            }
        }
        false
    }

    /// Three tries at a wander point behind and beside the tiger relative to the target, 8-12 m from it (the direction
    /// to the target is computed and normalised but not used, as in the C++).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_wander_start(self_: *mut ai_state, target_handle: i32) -> bool {
        count(C_WANDER_START);
        let t = rs_cb_tg_living_from_handle(target_handle);
        if t.is_null() {
            return false;
        }
        if (*g()).stage == 3 {
            return false;
        }
        let mut dir = sub3(*ch_pos(t), *ch_pos(owner(self_)));
        rs_cb_tg_normalize_safe_length(&mut dir);
        for _ in 0..3 {
            if rs_tiger_pick_wander_point(owner(self_), t, 10, 8.0, 12.0, -0.707, -0.1, 5.0)
                && path_to(self_, addr_of_mut!((*g()).wander_point))
            {
                let m = rs_cb_tg_get_mount(owner(self_));
                if !m.is_null() {
                    rs_cb_tg_ai_set_mode(ch_ai(m), AI_STATE_MOUNT_TRAVEL, -1);
                }
                return true;
            }
        }
        false
    }

    /// The six move records hold only their variation.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_init_move_table() {
        count(C_INIT_MOVE_TABLE);
        let v = [0xb6, 0xb8, 0xb9, 3, 2, 1];
        for (i, &x) in v.iter().enumerate() {
            (*move_ptr(i as isize)).variation = x;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_load_anims(c: *mut Character) {
        count(C_LOAD_ANIMS);
        let gb = g();
        let f = |name: *const c_char| rs_cb_tg_charinfo_find_anim(ch_info(c), name);
        (*gb).anim_ride_stand = f(cstr!("ride_horse_stand"));
        (*gb).anim_ride_ready = f(cstr!("ride_horse_ready"));
        (*gb).anim_ride_walk = f(cstr!("ride_horse_walk"));
        (*gb).anim_stage1_walk = f(cstr!("tigr_stage1_walk"));
        (*gb).anim_ride_run = f(cstr!("ride_horse_run"));
        (*gb).anim_stage1_run = f(cstr!("tigr_stage1_run"));
        (*gb).anim_ride_ready_axe = f(cstr!("ride_horse_ready_axe"));
        (*gb).anim_stage2_walk = f(cstr!("tigr_stage2_walk"));
        (*gb).anim_stage2_run = f(cstr!("tigr_stage2_run"));
        (*gb).anim_ready = f(cstr!("ready"));
        (*gb).anim_ready_hurt = f(cstr!("ready_hurt"));
        (*gb).anim_walk = f(cstr!("walk"));
        (*gb).anim_run = f(cstr!("run"));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_reset_b58() {
        count(C_RESET_B58);
        (*g()).reposition_state = -1;
        (*g()).reposition_failures = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_reset_b50() {
        count(C_RESET_B50);
        (*g()).wander_state = -1;
        (*g()).wander_failures = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_reset_b54() {
        count(C_RESET_B54);
        (*g()).state_b54 = -1;
    }

    /// The charge is next.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_reset_move_state() {
        count(C_RESET_MOVE_STATE);
        let gb = g();
        (*gb).charge_state = -1;
        (*gb).cur_move = move_ptr(1);
        (*gb).charging = 0;
        (*gb).move_trigger_pending = 0;
        (*gb).charge_fired = 0;
    }

    /// The charge move and the time of its trigger 7 (0.4 s without one).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_cache_move_b8(c: *mut Character) {
        count(C_CACHE_MOVE_B8);
        let mut t: f32 = 0.4;
        let m = rs_cb_tg_find_move(c, 0, TIGER_CHARGE_MOVE);
        (*g()).cached_move = m;
        if !m.is_null() {
            for i in 0..3 {
                if fld!(m, MV_TRIGGERS + 8 * i, i32) == 7 {
                    t = fld!(m, MV_TRIGGERS + 8 * i + 4, f32);
                    break;
                }
            }
        }
        (*g()).charge_trigger_time = t;
    }

    // ---- Setup -------------------------------------------------------------------------------------------------------

    /// Every load: the stage (on foot, stage 3 in Liangshan / Jadetemple), the move table, the animations, the
    /// weapons, the flinch moves, the timers and move state.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_boss_load(self_: *mut ai_state) {
        count(C_BOSS_LOAD);
        let gb = g();
        if level_is(cstr!("Liangshan")) || level_is(cstr!("Jadetemple")) {
            (*gb).stage = 3;
            (*gb).dismount_stage_reached = 0;
            (*gb).stage_trigger = 0;
            (*gb).target_stage = 3;
            (*gb).has_rider = 0;
        } else {
            (*gb).stage = 1;
            (*gb).dismount_stage_reached = 0;
            (*gb).stage_trigger = 0;
            (*gb).target_stage = 0;
            (*gb).has_rider = 1;
        }
        for i in 0..BOSS_MAX_THREATS {
            (*gb).threat[i].handle = -1;
        }
        rs_tiger_init_move_table();
        (*gb).move_b78 = rs_cb_tg_charinfo_find_move(ch_info(owner(self_)), 0xb, 0x20, true);
        rs_tiger_cache_move_b8(owner(self_));
        rs_tiger_load_anims(owner(self_));
        if !level_is(cstr!("Liangshan")) && !level_is(cstr!("Jadetemple")) {
            rs_tiger_equip_weapon(owner(self_), false);
        } else {
            rs_tiger_equip_weapon(owner(self_), true);
            rs_tiger_setup_anims(owner(self_));
        }
        rs_tiger_rider_set_flinch(fld!(ch_info(owner(self_)), CI_MOVES + 4 * 8, *mut u8));
        rs_cb_tg_timer_set(target_timer(), 0);
        (*gb).combat = 0;
        (*gb).cur_move = null_mut();
        (*gb).weapon_ready = 0;
        rs_tiger_reset_b58();
        rs_tiger_reset_b50();
        rs_tiger_reset_b54();
        rs_tiger_reset_move_state();
        tiger_mount = rs_cb_tg_get_mount(owner(self_));
    }

    /// ai_state_shutdown: the axe not handed over yet (the pointer is kept).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_unload() {
        count(C_UNLOAD);
        if !(*g()).axe.is_null() {
            rs_cb_tg_item_free((*g()).axe);
        }
    }

    /// The rider onto the mount's "$sit" tag (else the mount's origin); the mount's animation time is read and written
    /// to the rider.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_seat_rider(self_: *mut ai_state) -> bool {
        count(C_SEAT_RIDER);
        if !tiger_mount.is_null() {
            rs_cb_tg_boss_rider_random_sound(ch_pos(tiger_mount));
        }
        if (*g()).has_rider != 0 {
            let o = owner(self_);
            let m = rs_cb_tg_get_mount(o);
            if !m.is_null() {
                fld!(m, CH_AI + AI_TARGET, i32) = fld!(self_, AI_TARGET, i32);
                let mut t: f32 = 0.0;
                rs_cb_tg_get_set_time(m, &mut t, false);
                rs_cb_tg_get_set_time(o, &mut t, true);
                let tag = rs_cb_tg_find_mesh_tag(m, cstr!("$sit"));
                if tag != -1 {
                    let mut pos = vector3::default();
                    let mut orient = matrix::default();
                    rs_cb_tg_bone_world_transform(m, tag, ch_orient(m), ch_pos(m), &mut orient, &mut pos);
                    *ch_pos(o) = pos;
                    *ch_orient(o) = orient;
                    return true;
                }
                *ch_pos(o) = *ch_pos(m);
                *ch_orient(o) = *ch_orient(m);
                return true;
            }
        }
        false
    }

    // ---- Target and attack choice ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_ai_idle(self_: *mut ai_state) {
        count(C_AI_IDLE);
        let o = owner(self_);
        if rs_cb_tg_get_current_move(o).is_null() || fld!(o, CH_COMBAT + CB_STATE, i32) == 0 {
            fld!(o, CH_COMBAT + CB_STATE, i32) = 0;
            if (*g()).combat == 1 {
                rs_cb_tg_ai_enter_combat(self_);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_threat_find(handle: i32) -> i32 {
        count(C_THREAT_FIND);
        for i in 0..BOSS_MAX_THREATS {
            if (*g()).threat[i].handle == handle {
                return i as i32;
            }
        }
        -1
    }

    #[derive(Clone, Copy)]
    struct Cand {
        c: *mut Character,
        ok: bool,
        score: f32,
    }

    /// A party member the tiger sees or that hurt it recently (a threat timer still running), weighted by its threat
    /// (the only one when there is one). The group is cur_character's (the party's). The C++'s candidate array has
    /// five entries; an AI group holds at most six members (ai_group.members[6]), so a sixth would be written past it
    /// in the C++: the Rust's array has room for 16 and counts the event (C_EV_GROUP_OVER_5); a count above 16 is
    /// treated as 16 (an ai_group never has one).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_pick_target(boss: *mut Character) -> i32 {
        count(C_PICK_TARGET);
        let mut cand = [Cand { c: null_mut(), ok: false, score: 0.0 }; 16];
        let grp = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
        let mut count_ok = 0;
        if grp.is_null() {
            return -1;
        }
        let gcount = fld!(grp, GR_COUNT, i32);
        if gcount > 5 {
            count(C_EV_GROUP_OVER_5);
        }
        let n = if gcount > 16 { 16 } else { gcount };
        let gb = g();
        let mut i = 0;
        while i < n {
            let c = rs_cb_tg_living_from_handle(fld!(grp, GR_MEMBERS + 4 * i as usize, i32));
            cand[i as usize].c = c;
            cand[i as usize].ok = false;
            if !c.is_null() {
                let fov = fld!(ch_info(boss), CI_FOV_RANGE, f32);
                let mut q = ai_target_query { self_: boss, candidate: c, max_attackers: 2, result: null_mut(), best: fov, rating: 0.0 };
                rs_cb_tg_ai_score_target(&mut q, true);
                let seen = q.best < fld!(ch_info(boss), CI_FOV_RANGE, f32);
                let k = rs_tiger_threat_find(fld!(c, CH_HANDLE, i32));
                if (k != -1 && !rs_cb_tg_timer_elapsed(addr_of_mut!((*gb).threat[k as usize].timer))) || seen {
                    cand[i as usize].ok = true;
                    count_ok += 1;
                }
            }
            i += 1;
        }
        if count_ok == 0 {
            return -1;
        }
        if count_ok == 1 {
            for i in 0..n as usize {
                if cand[i].ok {
                    return fld!(cand[i].c, CH_HANDLE, i32);
                }
            }
            return -1;
        }
        let mut base_threat: f32 = 10.0;
        for i in 0..n as usize {
            if cand[i].ok {
                let k = rs_tiger_threat_find(fld!(cand[i].c, CH_HANDLE, i32));
                if k != -1 {
                    let t = &(*gb).threat[k as usize];
                    let mut s = t.threat[1];
                    s += t.threat[0];
                    base_threat = -s;
                }
            }
        }
        let mut total: f32 = 0.0;
        for i in 0..n as usize {
            let mut w: f32 = 0.0;
            if cand[i].ok {
                let mut base = base_threat * 0.1;
                base += 10.0;
                let k = rs_tiger_threat_find(fld!(cand[i].c, CH_HANDLE, i32));
                if k != -1 {
                    let t = &(*gb).threat[k as usize];
                    w = maths::pick_weight(base, t.threat[0], t.threat[1]);
                } else {
                    w = base;
                }
            }
            total += w;
            cand[i].score = total;
        }
        for i in 0..n as usize {
            cand[i].score /= total;
        }
        let r = rs_cb_tg_frand();
        for i in 0..n as usize {
            if r < cand[i].score {
                return fld!(cand[i].c, CH_HANDLE, i32);
            }
        }
        -1
    }

    /// 5 while a move of the table or a special sub-mode runs, else the next move: stage 1 the spear (0), stage 2 the
    /// charge (1) or the axe (2), stage 3 one of 3-5 at random; 0 in other stages.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_choose_attack(self_: *mut ai_state) -> i32 {
        count(C_CHOOSE_ATTACK);
        let gb = g();
        if fld!(self_, AI_SUBMODE, i32) == -1 {
            if (*gb).target == -1 {
                (*gb).target = rs_tiger_pick_target(owner(self_));
            }
            fld!(owner(self_), CH_COMBAT + CB_STATE, i32) = 0;
            (*gb).cur_move = null_mut();
        }
        if rs_cb_tg_combat_is_busy(owner(self_)) {
            return if (*gb).cur_move.is_null() { 0 } else { 5 };
        }
        let sub = fld!(self_, AI_SUBMODE, i32);
        if sub == 0x20 || (sub == 0x21 && (*gb).wander_state != -1) || sub == 0x1f || sub == 0x1e {
            return 5;
        }
        if rs_tiger_current_move_index() != -1 {
            return 5;
        }
        if (*gb).stage == 1 {
            let p = rs_tiger_pick_target(owner(self_));
            if p != -1 {
                (*gb).target = p;
            }
            (*gb).cur_move = move_ptr(0);
            return 3;
        }
        if (*gb).stage == 2 {
            let mut repick = true;
            if rs_cb_tg_frand() > 0.7 {
                (*gb).cur_move = move_ptr(1);
            } else {
                (*gb).cur_move = move_ptr(2);
                repick = rs_cb_tg_frand() > 0.8;
            }
            if repick {
                let p = rs_tiger_pick_target(owner(self_));
                if p != -1 {
                    (*gb).target = p;
                }
            }
            return 3;
        }
        if (*gb).stage == 3 {
            if rs_cb_tg_timer_elapsed(target_timer()) {
                let p = rs_tiger_pick_target(owner(self_));
                if p != -1 {
                    (*gb).target = p;
                    rs_cb_tg_timer_set_random(target_timer(), 10000, 15000);
                } else {
                    rs_cb_tg_timer_set(target_timer(), 300);
                }
            }
            match rs_cb_tg_rand() % 3 {
                0 => (*gb).cur_move = move_ptr(3),
                1 => (*gb).cur_move = move_ptr(4),
                2 => (*gb).cur_move = move_ptr(5),
                _ => {}
            }
            return 3;
        }
        0
    }

    /// A path for self to a point 3.5 m past the point 0.75 m beside the target; NULL when the target is closer than
    /// 3 m.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_path_to_target(self_: *mut Character, t: *mut Character) -> *mut u8 {
        count(C_PATH_TO_TARGET);
        let mut d = sub3(*ch_pos(t), *ch_pos(self_));
        d.y = 0.0;
        if rs_cb_tg_normalize_safe_length(&mut d) < 3.0 {
            return null_mut();
        }
        let mut side = vector3 { x: -d.z, y: 0.0, z: d.x };
        side = add3(scale3(side, 0.75), *ch_pos(t));
        let mut dir = sub3(side, *ch_pos(self_));
        dir.y = 0.0;
        rs_cb_tg_normalize(&mut dir);
        let mut goal = add3(scale3(dir, 3.5), side);
        rs_cb_tg_ai_path_find_new(ch_ai(self_), ch_pos(self_), ch_layer(self_), &mut goal, ch_layer(t), ch_size(self_), 0.0)
    }

    /// Sub-mode 0x1f, the mounted charge: the roar at the start, the mount follows its path, the strike when the target
    /// is close enough for the time left to the move's trigger, then the melee update and the attack slots of both
    /// sides.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_combat_update(self_: *mut ai_state, t: *mut Character) {
        count(C_COMBAT_UPDATE);
        let gb = g();
        if (*gb).charge_state == 4 {
            rs_cb_tg_ai_go_idle(self_);
        }
        let m = rs_cb_tg_get_mount(owner(self_));
        if !m.is_null() {
            if (*gb).charge_state == -1 {
                rs_cb_tg_get_hit_by_spell(t, SPELL_TIGER_ROAR, fld!(owner(self_), CH_HANDLE, i32));
                (*gb).charge_state = 2;
            }
            if (*gb).charge_state == 2 {
                if !rs_cb_tg_ai_follow_path(self_, 0.0) {
                    if (*gb).charging == 1
                        && rs_cb_tg_get_current_move(owner(self_)) == (*gb).cached_move
                        && fld!(owner(self_), CH_COMBAT + CB_STATE, i32) != 0
                    {
                        rs_cb_tg_combat_update(owner(self_), TIGER_CHARGE_MOVE);
                        rs_cb_tg_ai_go_mount_idle(ch_ai(m));
                        return;
                    }
                } else {
                    let mut fire = false;
                    let mut strike = false;
                    if (*gb).charging == 0 || ((*gb).charging == 1 && (*gb).charge_fired == 0) {
                        let mut selfp = *ch_pos(owner(self_));
                        selfp.y = 0.0;
                        let path = fld!(m, CH_AI + AI_PATH, *mut u8);
                        let mut dest = fld!(path, PATH_POS, vector3);
                        let mut closest = vector3::default();
                        dest.y = 0.0;
                        let dist = rs_cb_tg_ix_point_linesegment(ch_pos(t), &selfp, &dest, &mut closest);
                        let trigger_time = (*gb).charge_trigger_time;
                        let accel = fld!(ch_info(m), CI_SPEEDUP_RATE, f32) * fld!(m, CH_SPEED_SCALE, f32);
                        let v = len(fld!(m, CH_VELOCITY, vector3));
                        let reach = maths::charge_reach(dist, trigger_time, accel, v);
                        if (*gb).charging == 0 {
                            if reach < dist {
                                return;
                            }
                            (*gb).charging = 1;
                            strike = true;
                        } else if (*gb).charge_fired == 0 && dist <= 0.01 {
                            fire = true;
                        }
                    }
                    if !strike && (*gb).charge_fired == 0 && fire {
                        (*gb).charge_fired = fire as u8;
                        (*gb).move_trigger_pending = fire as u8;
                    }
                    ai_move_flags |= 4;
                    rs_cb_tg_combat_update(owner(self_), TIGER_CHARGE_MOVE);
                    rs_cb_tg_ai_claim_attack_slot(self_, owner(self_), t, 0, -1);
                    rs_cb_tg_ai_claim_attack_slot(ch_ai(t), t, owner(self_), 0, -1);
                    rs_cb_tg_ai_alert_guards_of_target(ch_ai(t), owner(self_));
                    return;
                }
            }
        }
        rs_cb_tg_ai_go_idle(self_);
    }

    /// Sub-mode 0x1e: a charge (sub-mode 0x1f, the mount travels) when the target is more than 4 m away and a direct
    /// path exists, else the axe move and the normal approach.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_approach_target(self_: *mut ai_state, t: *mut Character) {
        count(C_APPROACH_TARGET);
        if rs_cb_tg_distance_between_edges(owner(self_), t, false, -1) > 4.0 {
            let p = rs_tiger_path_to_target(owner(self_), t);
            if !p.is_null() && fld!(p, PATH_NEXT, *mut u8).is_null() {
                let m = rs_cb_tg_get_mount(owner(self_));
                if !m.is_null() {
                    fld!(m, CH_AI + AI_PATH_FLAGS, u8) |= 8;
                    rs_cb_tg_ai_set_mode(ch_ai(m), AI_STATE_MOUNT_TRAVEL, -1);
                }
                rs_tiger_reset_move_state();
                rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x1f);
                return;
            }
        }
        (*g()).cur_move = move_ptr(2);
        rs_cb_tg_ai_combat_approach(self_, t);
    }

    /// Sub-mode 0x21 steps: start, pick a wander point (three failures end it), travel, roar, turn to the target,
    /// attack. Cases 0 and 3 fall through into 1 and 4, as in the C++.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_wander_update(self_: *mut ai_state) {
        count(C_WANDER_UPDATE);
        let gb = g();
        if (*gb).stage == 3 {
            rs_cb_tg_ai_go_idle(self_);
        }
        let t = rs_cb_tg_living_from_handle(fld!(self_, AI_TARGET, i32));
        let mut state = (*gb).wander_state;
        if state == 0 {
            (*gb).wander_state = 1;
            rs_cb_tg_timer_set(repos_timer(), 0);
            state = 1;
        }
        if state == 3 {
            rs_cb_tg_get_hit_by_spell(t, SPELL_TIGER_ROAR, fld!(owner(self_), CH_HANDLE, i32));
            (*gb).wander_state = 4;
            rs_cb_tg_timer_set(repos_timer(), 0);
            state = 4;
        }
        match state {
            1 => {
                if rs_cb_tg_timer_elapsed(repos_timer()) {
                    if !rs_tiger_wander_start(self_, fld!(self_, AI_TARGET, i32)) {
                        rs_cb_tg_timer_set(repos_timer(), 300);
                        (*gb).wander_failures += 1;
                        if (*gb).wander_failures >= 3 {
                            rs_cb_tg_ai_go_idle(self_);
                        }
                    } else {
                        (*gb).wander_state = 2;
                        rs_cb_tg_timer_set(repos_timer(), 0);
                    }
                }
            }
            2 => {
                if !rs_cb_tg_ai_follow_path(self_, 0.0) {
                    let m = rs_cb_tg_get_mount(owner(self_));
                    if !m.is_null() {
                        rs_cb_tg_ai_go_mount_idle(ch_ai(m));
                    }
                    if len(sub3((*gb).wander_point, *ch_pos(owner(self_)))) > 1.5 {
                        tiger_wander_misses += 1;
                    }
                    if rs_cb_tg_timer_elapsed_time(repos_timer()) > 3000 {
                        tiger_wander_misses += 1;
                    }
                    rs_cb_tg_timer_set(repos_timer(), 0);
                    (*gb).wander_state = 3;
                }
            }
            4 => {
                let mut centre = add3(fld!(t, CH_CENTRE, vector3), *ch_pos(t));
                let m = rs_cb_tg_get_mount(owner(self_));
                let turning = if !m.is_null() {
                    rs_cb_tg_ai_turn_towards(ch_ai(m), &mut centre, true)
                } else {
                    rs_cb_tg_ai_turn_towards(self_, &mut centre, true)
                };
                if !turning {
                    (*gb).wander_state = 5;
                    rs_cb_tg_timer_set(repos_timer(), 0);
                }
            }
            5 => {
                if (*gb).stage != 1 {
                    return;
                }
                if (*gb).weapon_ready == 0 {
                    rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0xe);
                    (*gb).wander_state = 6;
                    return;
                }
                (*gb).wander_state = 6;
                if !rs_cb_tg_ai_combat_approach(self_, t) {
                    rs_cb_tg_ai_go_idle(self_);
                }
            }
            -1 => {
                rs_cb_tg_ai_go_idle(self_);
            }
            _ => {}
        }
    }

    /// Sub-mode 0x20: a wander point (three tries), the travel, then the next move (the weapon move 0xe when the weapon
    /// is not in hand, the charge approach for move 1, else the normal approach); after three failed reposition rounds
    /// the wander sub-mode 0x21.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_reposition_update(self_: *mut ai_state, t: *mut Character) {
        count(C_REPOSITION_UPDATE);
        let gb = g();
        let s = (*gb).reposition_state;
        if s == 2 {
            (*gb).cur_move = null_mut();
            return;
        }
        if s == -1 {
            (*gb).reposition_state = 0;
        }
        if s == -1 || s == 0 {
            let mut picked = false;
            for _ in 0..3 {
                if rs_tiger_pick_wander_point(owner(self_), t, 10, 8.0, 12.0, -0.707, -0.1, 5.0)
                    && path_to(self_, addr_of_mut!((*gb).wander_point))
                {
                    let m = rs_cb_tg_get_mount(owner(self_));
                    if !m.is_null() {
                        rs_cb_tg_ai_set_mode(ch_ai(m), AI_STATE_MOUNT_TRAVEL, -1);
                    }
                    (*gb).reposition_state = 1;
                    picked = true;
                    break;
                }
            }
            if !picked {
                (*gb).reposition_failures += 1;
            }
        }
        let idx = rs_tiger_current_move_index();
        if (*gb).reposition_state == 0 {
            if (*gb).reposition_failures < 3 {
                return;
            }
            if idx == 0 {
                (*gb).wander_failures = idx;
                rs_cb_tg_timer_set(repos_timer(), idx);
                (*gb).wander_state = idx;
                rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x21);
                return;
            }
            if (*gb).weapon_ready == 0 {
                rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0xe);
                return;
            }
            if idx == 1 {
                rs_tiger_reset_b54();
                rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x1e);
                return;
            }
            rs_cb_tg_ai_combat_approach(self_, t);
            return;
        }
        if (*gb).reposition_state == 1 {
            if rs_cb_tg_ai_follow_path(self_, 0.0) {
                return;
            }
            let m = rs_cb_tg_get_mount(owner(self_));
            if !m.is_null() {
                rs_cb_tg_ai_go_mount_idle(ch_ai(m));
            }
            if idx != 0 {
                if (*gb).weapon_ready == 0 {
                    rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0xe);
                    (*gb).reposition_state = 2;
                    return;
                }
                if idx == 1 {
                    rs_tiger_reset_b54();
                    rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x1e);
                    (*gb).reposition_state = 2;
                    return;
                }
            }
            rs_cb_tg_ai_combat_approach(self_, t);
            (*gb).reposition_state = 2;
        }
    }

    /// The wander start of tiger_ai_frame (its label `wander`).
    unsafe fn start_wander(self_: *mut ai_state) {
        let gb = g();
        (*gb).wander_failures = 0;
        rs_cb_tg_timer_set(repos_timer(), 0);
        (*gb).wander_state = 0;
        rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x21);
    }

    /// The tiger's own target (re-picked every 0.3 s while it has none), the move choice, the sub-mode, and after the
    /// weapon move the next one.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_ai_frame(self_: *mut ai_state) {
        count(C_AI_FRAME);
        let gb = g();
        let mut t = rs_cb_tg_living_from_handle((*gb).target);
        if t.is_null() || ch_hidden(t) {
            if rs_cb_tg_timer_remaining(target_timer()) > 300 {
                rs_cb_tg_timer_set(target_timer(), 0);
            }
            if rs_cb_tg_timer_elapsed(target_timer()) {
                rs_cb_tg_timer_set(target_timer(), 300);
                (*gb).target = rs_tiger_pick_target(owner(self_));
                t = rs_cb_tg_living_from_handle((*gb).target);
            }
        }
        if t.is_null() || ch_hidden(t) {
            rs_cb_tg_ai_go_idle(self_);
            return;
        }
        match rs_tiger_choose_attack(self_) {
            0 => {
                rs_cb_tg_ai_go_idle(self_);
                return;
            }
            3 => {
                let idx = rs_tiger_current_move_index();
                if idx == 0 {
                    start_wander(self_);
                } else if idx == 1 {
                    rs_tiger_reset_b58();
                    rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x20);
                } else if idx == 2 && (*gb).weapon_ready == 0 {
                    rs_tiger_reset_b58();
                    rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x20);
                } else {
                    rs_cb_tg_ai_combat_approach(self_, t);
                }
            }
            1 => {
                if (*gb).pending_submode == 0x21 {
                    start_wander(self_);
                } else if (*gb).pending_submode == 0xe {
                    rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0xe);
                }
            }
            _ => {}
        }
        if (*gb).target == -1 {
            (*gb).target = fld!(self_, AI_TARGET, i32);
        }
        fld!(self_, AI_TARGET, i32) = (*gb).target;
        fld!(self_, AI_TARGET, i32) = (*gb).target;
        fld!(owner(self_), CH_COMBAT + CB_TARGET, i32) = fld!(self_, AI_TARGET, i32);
        t = rs_cb_tg_living_from_handle(fld!(self_, AI_TARGET, i32));
        if t.is_null() || ch_hidden(t) {
            rs_cb_tg_ai_go_idle(self_);
            return;
        }
        let mut done = false;
        match fld!(self_, AI_SUBMODE, i32) {
            14 => done = rs_tiger_stage_move_update(self_),
            15 => rs_cb_tg_ai_combat_melee_attack(self_, t),
            22 | 23 => rs_cb_tg_ai_combat_close_in(self_, t),
            16 => rs_cb_tg_ai_combat_ranged_attack(self_, t),
            0x1f => rs_tiger_combat_update(self_, t),
            0x1e => rs_tiger_approach_target(self_, t),
            0x21 => rs_tiger_wander_update(self_),
            0x20 => rs_tiger_reposition_update(self_, t),
            -1 => return,
            _ => {}
        }
        if fld!(self_, AI_SUBMODE, i32) == 14 && done {
            let idx = rs_tiger_current_move_index();
            if idx == 0 || idx == 2 {
                if !rs_cb_tg_ai_combat_approach(self_, t) {
                    rs_cb_tg_ai_go_idle(self_);
                }
                return;
            }
            if idx == 1 {
                rs_tiger_reset_b54();
                rs_cb_tg_ai_set_mode(self_, AI_STATE_COMBAT, 0x1e);
                return;
            }
            rs_cb_tg_ai_go_idle(self_);
        }
    }

    /// As serpent_anim_remap_in: the mount's stand / walk / run of the blend set to the rider's slots 0 or 3 (ready),
    /// 4, 5, with their weights (the index runs to set->count, reread each pass, and is not bounded by the two slots,
    /// as in the C++).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_anim_remap_in(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_IN);
        let set = anims;
        let mount = rs_cb_tg_get_mount(c);
        if mount.is_null() {
            return;
        }
        let mut ready: u32 = 0;
        let r = rs_cb_tg_get_rider(mount);
        if !r.is_null() {
            ready = fld!(r, CH_FLAGS, u32) & CF_COMBAT_READY;
        }
        let gb = g();
        (*gb).anim_remap_count = *set;
        let slot = addr_of_mut!((*gb).remap_slot) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        let mut i: isize = 0;
        while (i as i32) < *set {
            let a = *set.offset(1 + i);
            let w = set.offset(3 + i) as *mut f32; // read only in the matching branches, as the C++
            if a == fld!(mount, CH_ANIM_STAND, i32) {
                *slot.offset(i) = if ready != 0 { 3 } else { 0 };
                *weight.offset(i) = *w;
            } else if a == fld!(mount, CH_ANIM_WALK, i32) {
                *slot.offset(i) = 4;
                *weight.offset(i) = *w;
            } else if a == fld!(mount, CH_ANIM_RUN, i32) {
                *slot.offset(i) = 5;
                *weight.offset(i) = *w;
            }
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_anim_remap_out(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_OUT);
        let set = anims;
        let mount = rs_cb_tg_get_mount(c);
        if mount.is_null() {
            return;
        }
        let gb = g();
        let slot = addr_of_mut!((*gb).remap_slot) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        let loco = (c as *mut u8).add(CH_LOCO_ANIMS) as *mut i32;
        let mut i: isize = 0;
        while (i as i32) < (*gb).anim_remap_count {
            *set.offset(1 + i) = *loco.offset(*slot.offset(i) as isize);
            *(set.offset(3 + i) as *mut f32) = *weight.offset(i);
            i += 1;
        }
    }

    /// Sub-mode 0xe: the move that puts the next weapon in hand (type 10, id 0xb2 / 0xb3 / 0xb4 / 0xb5 / 0xb7 by spear
    /// uses left 4..0); at its trigger or end the stage's ready animations; true when it ended.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_stage_move_update(self_: *mut ai_state) -> bool {
        count(C_STAGE_MOVE_UPDATE);
        let gb = g();
        ai_move_flags |= 4;
        let id = match (*gb).spear_uses_left {
            4 => 0xb2,
            3 => 0xb3,
            2 => 0xb4,
            1 => 0xb5,
            0 => 0xb7,
            _ => return true,
        };
        let timer = (self_ as *mut u8).add(AI_DISABLE_TIMER) as *mut GameTimer;
        if !rs_cb_tg_timer_valid(timer) {
            if rs_cb_tg_find_move(owner(self_), 10, id).is_null() {
                return false;
            }
            rs_cb_tg_timer_set(timer, 0);
            let m = rs_cb_tg_find_move(owner(self_), 10, id);
            fld!(self_, AI_EMERGE_MOVE, i32) = -1;
            if !m.is_null() {
                // play_move takes the move record's address in an int (the C++'s (int)m: its low 32 bits)
                let e = rs_cb_tg_play_move(owner(self_), m as usize as u32 as i32, 1.0, false, false, false);
                fld!(self_, AI_EMERGE_MOVE, i32) = e;
                if e == -1 {
                    return false;
                }
                if fld!(owner(self_), CH_FLAGS, u32) & CF_COMBAT_READY != 0 {
                    fld!(owner(self_), CH_STANCE_BLEND, f32) = 0.0;
                } else {
                    fld!(owner(self_), CH_STANCE_BLEND, f32) = 1.0;
                }
            }
            fld!(self_, AI_FLAGS, u32) = (fld!(self_, AI_FLAGS, u32) & 0x7ffffffd) | 2;
        }
        if fld!(self_, AI_EMERGE_MOVE, i32) >= 0 {
            if rs_cb_tg_move_finished(owner(self_), fld!(self_, AI_EMERGE_MOVE, i32)) {
                if fld!(owner(self_), CH_FLAGS, u32) & CF_COMBAT_READY != 0 {
                    fld!(owner(self_), CH_PROP_TAG, i32) = 0;
                    *att_slot(owner(self_), 4 - (*gb).spear_uses_left as isize) = 0;
                    if (*gb).stage == 1 {
                        rs_tiger_set_stage1_anims(owner(self_));
                    } else {
                        rs_tiger_set_stage2_anims(owner(self_));
                    }
                    (*gb).weapon_ready = 1;
                }
                fld!(self_, AI_FLAGS, u32) &= !2;
                rs_cb_tg_timer_invalidate(timer);
                return true;
            }
            if rs_cb_tg_move_trigger_fired(owner(self_), 10, true) != 0 {
                if (*gb).stage == 1 {
                    rs_tiger_set_stage1_anims(owner(self_));
                } else {
                    rs_tiger_set_stage2_anims(owner(self_));
                }
                (*gb).weapon_ready = 1;
                let cur = rs_cb_tg_get_current_move(owner(self_));
                if fld!(cur, MV_ID, i32) == id {
                    fld!(owner(self_), CH_PROP_TAG, i32) = 0;
                    *att_slot(owner(self_), 4 - (*gb).spear_uses_left as isize) = 0;
                }
            }
            if rs_cb_tg_move_progress(owner(self_), fld!(self_, AI_EMERGE_MOVE, i32)) >= 0.5
                && fld!(self_, AI_FLAGS, u32) & 0x80000000 == 0
            {
                fld!(self_, AI_FLAGS, u32) |= 0x80000000;
                fld!(owner(self_), CH_FLAGS, u32) |= CF_COMBAT_READY;
                if fld!(owner(self_), CH_FLAGS, u32) & CF_COMBAT_READY != 0 {
                    fld!(owner(self_), CH_STANCE_BLEND, f32) = 0.0;
                    return false;
                }
                fld!(owner(self_), CH_STANCE_BLEND, f32) = 1.0;
            }
        }
        false
    }

    /// boss_set_foot_anims: stage 3 on foot, the axe in hand.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_set_foot_anims(c: *mut Character) {
        count(C_FOOT_ANIMS);
        let gb = g();
        (*gb).has_rider = 0;
        let ready = rs_cb_tg_charinfo_find_anim(ch_info(c), cstr!("ready"));
        if ready != -1 {
            fld!(c, CH_ANIM_READY, i32) = ready;
            fld!(c, CH_ANIM_STAND, i32) = ready;
        }
        let hurt = rs_cb_tg_charinfo_find_anim(ch_info(c), cstr!("ready_hurt"));
        if hurt != -1 {
            fld!(c, CH_ANIM_STAND_HURT, i32) = hurt;
            fld!(c, CH_ANIM_READY_HURT, i32) = hurt;
        }
        set_walk4(c, rs_cb_tg_charinfo_find_anim(ch_info(c), cstr!("walk")));
        set_run4(c, rs_cb_tg_charinfo_find_anim(ch_info(c), cstr!("run")));
        refresh_anims(c);
        axe_in_hand(c, 0);
        (*gb).stage = 3;
        (*gb).target_stage = 3;
    }

    /// boss_dismount_dispatch for the three riders in Sum.exe (no caller in the source: the dispatcher calls the
    /// per-rider names).
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_dismount(c: *mut Character) {
        count(C_BOSS_DISMOUNT);
        let m = rs_cb_tg_get_mount(c);
        if m.is_null() {
            return;
        }
        unlink_pair(c, m);
    }

    /// The tiger's dismount (folded into boss_dismount in Sum.exe).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_dismount(c: *mut Character) {
        count(C_DISMOUNT);
        let m = rs_cb_tg_get_mount(c);
        if m.is_null() {
            return;
        }
        unlink_pair(c, m);
    }

    /// boss_script_hook_stub case 0x57: empty (folded into empty_function in Sum.exe).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_script_hook(_c: *mut Character) {
        count(C_SCRIPT_HOOK);
    }

    /// After a spear move (move 0): one use less, the weapon to be drawn again.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_move_done_hook(_c: *mut Character) {
        count(C_MOVE_DONE_HOOK);
        if rs_tiger_current_move_index() == 0 {
            (*g()).spear_uses_left -= 1;
            (*g()).weapon_ready = 0;
        }
    }

    /// boss_move_in_range_dispatch: the spear reaches spell 0x37's distance, the other moves twice the attack radius.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_move_in_range(boss: *mut Character, target: *mut Character) -> i32 {
        count(C_MOVE_IN_RANGE);
        let d = rs_cb_tg_distance_between_edges(boss, target, true, -1);
        let reach: f32 = match rs_tiger_current_move_index() {
            0 => fld!(addr_of_mut!(spells), SPELL_SIZE * 0x37 + SPELL_DISTANCE, f32),
            1..=5 => fld!(ch_info(boss), CI_ATTACK_RADIUS, f32) * 2.0,
            _ => 0.0,
        };
        if d < reach {
            1
        } else {
            0
        }
    }

    /// boss_get_attack_range: the spear's attack radius in stage 1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_get_attack_range(_c: *mut Character, out: *mut f32) -> bool {
        count(C_ATTACK_RANGE);
        if (*g()).stage == 1 && rs_tiger_current_move_index() == 0 {
            let ty = fld!((*g()).weapon, IT_TYPE, *mut u8);
            *out = fld!(ty, TY_ATTACK_RADIUS, f32);
            return true;
        }
        false
    }

    /// The cutscene / level script reset: the ride animations and the next spear tag shown again (the index is not
    /// bounded, as in the C++).
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_restore_ride_anims(rider: *mut Character) {
        count(C_RESTORE_RIDE_ANIMS);
        rs_tiger_set_ride_stand_anims(rider);
        *att_slot(rider, 4 - (*g()).spear_uses_left as isize) = 0x11;
    }

    /// boss_move_trigger_dispatch: trigger 7 of the charge once it struck.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_move_trigger(c: *mut Character) -> bool {
        count(C_MOVE_TRIGGER);
        if ch_species(c) == SPECIES_TIGER_RIDER && rs_tiger_current_move_index() == 1 && (*g()).move_trigger_pending == 1 {
            (*g()).move_trigger_pending = 0;
            rs_cb_tg_move_trigger_mark(c, 7);
            return true;
        }
        false
    }

    /// cmd_tiger_solo and the level scripts: on foot in stage 3, combat on.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tiger_set_solo(rider: *mut Character) {
        count(C_SET_SOLO);
        rs_cb_tg_rider_unlink_mount(rider);
        fld!(rider, CH_FLAGS, u32) |= CF_COMBAT_READY;
        rs_tiger_setup_anims(rider);
        rs_cb_tg_process_anim(rider, 0.0);
        rs_cb_tg_find_ground(rider);
        *att_slot(rider, 4) = 0;
        for i in 0..4 {
            *att_slot(rider, i) = 0x11;
        }
        fld!(rider, CH_NUM_ATTACHMENTS, i32) = 5;
        let gb = g();
        (*gb).stage = 3;
        (*gb).target_stage = 3;
        (*gb).combat = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn len_in_f64() {
        assert_eq!(len3(3.0, 4.0, 0.0), 5.0);
        // some vector whose f32 sum of squares would round differently
        let found = (1..20000).any(|i| {
            let (x, y, z) = (i as f32 * 0.37, i as f32 * 1.013, 1.0e-3 * i as f32);
            len3(x, y, z) != (x * x + y * y + z * z).sqrt()
        });
        assert!(found, "the f32 form never differs: the test does not see the evaluation width");
    }

    #[test]
    fn wander_dot_in_f64() {
        assert_eq!(wander_dot([1.0, 0.0, 0.0], [2.0, 5.0, 3.0]), 2.0);
        let found = (1..20000).any(|i| {
            let d = [0.6f32, 0.0, 0.8];
            let t = [i as f32 * 1.37, i as f32 * 0.01, -(i as f32) * 0.931];
            wander_dot(d, t) != d[0] * t[0] + t[2] * d[2] + t[1] * d[1]
        });
        assert!(found, "the f32 form never differs: the test does not see the evaluation width");
    }

    #[test]
    fn pick_weight_in_f64() {
        assert_eq!(pick_weight(10.0, 1.0, 1.0), 6.0);
        let found = (1..20000).any(|i| {
            let (t0, t1) = (i as f32 * 0.37, i as f32 * 0.011);
            pick_weight(2.0, t0, t1) != 2.0 - (t0 * 3.0 + t1)
        });
        assert!(found, "the f32 form never differs: the test does not see the evaluation width");
    }

    #[test]
    fn charge_reach_branches() {
        // disc <= 100: from rest, accel 5, 4 m: disc 40, vmax sqrt(40), w = vmax - 0.4 * 5
        let r = charge_reach(4.0, 0.4, 5.0, 0.0);
        let vmax = (40.0f64.sqrt()) as f32;
        let w = (vmax as f64 - 0.4f32 as f64 * 5.0) as f32;
        assert_eq!(r, ((vmax as f64 * vmax as f64 - w as f64 * w as f64) / 10.0) as f32);
        // disc > 100, coast * 0.1 > trigger: reach = trigger * 10
        assert_eq!(charge_reach(100.0, 0.4, 5.0, 9.0), 4.0);
        // disc > 100, coast * 0.1 <= trigger
        let r = charge_reach(12.0, 2.0, 5.0, 9.0);
        assert!(r > 0.0 && r.is_finite());
        // the f32 form of the whole computation differs somewhere
        let f32form = |dist: f32, tt: f32, a: f32, v: f32| -> f32 {
            let disc = v * v + a * dist * 2.0;
            if disc > 100.0 {
                let coast = dist - (100.0 - v * v) / (a * 2.0);
                if coast * 0.1 > tt {
                    tt * 10.0
                } else {
                    let at = tt - coast * 0.1;
                    ((10.0 - a * at) + 10.0) * at * 0.5 + coast
                }
            } else {
                let vmax = disc.sqrt();
                let w = vmax - tt * a;
                (vmax * vmax - w * w) / (a * 2.0)
            }
        };
        let found = (1..20000).any(|i| {
            let (d, tt, a, v) = (i as f32 * 0.0137, 0.4f32, 3.7f32 + (i % 7) as f32 * 0.3, (i % 13) as f32 * 0.77);
            charge_reach(d, tt, a, v) != f32form(d, tt, a, v)
        });
        assert!(found, "the f32 form never differs: the test does not see the evaluation width");
    }
}
