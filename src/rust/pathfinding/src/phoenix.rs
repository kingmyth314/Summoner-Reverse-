//! Round 2 of the parallel Rust port (2026-12-13): the Phoenix Rider unit of Sum.exe (game/unnamed_phoenix_0x497ac0.cpp,
//! 0x497ac0-0x499e41): the boss's AI (stages and the rebirth, the attack choice per stage, the reposition and dive,
//! the special strikes), its animation sets, the mount handling and the four console commands.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined). The float expressions of more than one
//! operation are evaluated in f64 and rounded where the C++ rounds, as read in the clang x64 object (2026-12-13):
//! - the two timer helpers (and their inlined copies): `(double)frand() * (double)(hi - lo)`, truncated (cvttsd2si);
//! - phoenix_reposition_update: the scale `frand() * range + lo` in f64, rounded to f32 as operator*='s argument;
//! - phoenix_choose_attack: the ranged-repeat roll `r < 0.3f / (ranged_count * 0.25f + 1.0f)` in f64, unrounded
//!   (the float constants widened: 0.3f is 0.30000001192092896);
//! - phoenix_pick_weighted_move: `threat_sum -= t0 + t1`, `threat_sum * 0.1f + 2.0f` and `base - (t0 * 3 + t1)` each
//!   in f64 and rounded to f32 at the store;
//! - phoenix_special_strike (FIXED_BUILD G215): `dy*dy + dx*dx + dz*dz` in f64, compared unrounded with the f32 r2;
//!   the knock-down time `frand_range(5, 10) * 1000.0f` in f64, truncated.
//! Everything else is one f32 operation per stored value (the vector operators round each component; one f32
//! operation done in f64 and rounded is the same as the f32 operation).
//!
//! All data stays C++'s: the fight state `phoenix` (one object, D3403), the fifteen move pointers, `phoenix_mount`,
//! `phoenix_loaded`, the characters. Character, ai_state, living_combat, char_info, move_info, effect_object,
//! spell_info and Player are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/phoenix_rust.h); `phoenix_boss` and the small boss records are `#[repr(C)]` mirrors
//! with compile-time asserts. Every call out of the unit goes through an `extern "C"` shim `rs_cb_px_*`
//! (src/decomp/modern/rust_phoenix.cpp); calls between the unit's own functions are plain Rust calls. The twelve
//! ai_state members take the ai_state as `self_`.
//!
//! The order of the calls that draw random numbers (frand, frand_range, random_direction, the timer helpers,
//! phoenix_pick_weighted_move) and of the short-circuit tests around them is the C++'s: the lead's test is a
//! frame-by-frame state trace against the C++ build (docs/future/repeatable-runs.md).
//!
//! Every export counts its calls in `rs_phoenix_counters` (one slot per function, address order).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::cvtt;
    /// The timer helpers: `(int)(frand() * (hi - lo)) + lo` (the product in f64, the int sum wrapping).
    #[inline]
    pub fn random_timeout(lo: i32, hi: i32, frand: f32) -> i32 {
        cvtt(frand as f64 * hi.wrapping_sub(lo) as f64).wrapping_add(lo)
    }
    /// phoenix_reposition_update: `frand() * range + lo` in f64, rounded to f32 (operator*='s float argument).
    #[inline]
    pub fn repos_scale(frand: f32, range: f32, lo: f32) -> f32 {
        (frand as f64 * range as f64 + lo as f64) as f32
    }
    /// phoenix_reposition_update, one coordinate (RUST_FIX: G214): 4.5 m from the middle of the downed pair against `dir`, where the phoenix
    /// goes when the side `dir` points to has no path.
    #[inline]
    pub fn other_side(mid: f32, dir: f32) -> f32 {
        mid - dir * 4.5
    }
    /// phoenix_choose_attack: `r < 0.3f / (ranged_count * 0.25f + 1.0f)`, all in f64, unrounded.
    #[inline]
    pub fn ranged_repeat(r: f32, ranged_count: i32) -> bool {
        (r as f64) < (0.3f32 as f64) / (ranged_count as f64 * 0.25 + 1.0)
    }
    /// phoenix_pick_weighted_move: `threat_sum -= t0 + t1` (f64, rounded at the store).
    #[inline]
    pub fn threat_sub(threat_sum: f32, t0: f32, t1: f32) -> f32 {
        (threat_sum as f64 - (t0 as f64 + t1 as f64)) as f32
    }
    /// `threat_sum * 0.1f + 2.0f` (f64, rounded: the float `base`).
    #[inline]
    pub fn base_weight(threat_sum: f32) -> f32 {
        (threat_sum as f64 * (0.1f32 as f64) + 2.0) as f32
    }
    /// `base - (t0 * 3.0f + t1)` (f64, rounded).
    #[inline]
    pub fn own_weight(base: f32, t0: f32, t1: f32) -> f32 {
        (base as f64 - (t0 as f64 * 3.0 + t1 as f64)) as f32
    }
    /// The FIXED_BUILD Inferno test: `d.y*d.y + d.x*d.x + d.z*d.z < r2` in f64, unrounded.
    #[inline]
    pub fn in_blast(d: [f32; 3], r2: f32) -> bool {
        let (x, y, z) = (d[0] as f64, d[1] as f64, d[2] as f64);
        (y * y + x * x) + z * z < r2 as f64
    }
    /// The knock-down time: `(int)(frand_range(5, 10) * 1000.0f)` (f64, truncated).
    #[inline]
    pub fn knock_ms(f: f32) -> i32 {
        cvtt(f as f64 * 1000.0)
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::c_char;
    use core::mem::{offset_of, size_of, zeroed};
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
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct boss_target {
        pub character: *mut Character,
        pub dist: f32,
        pub score: f32,
        pub flags: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct offense_point {
        pub tag: i32,
        pub up: vector3,
        pub pos: vector3,
    }
    /// The fight state at 0x2452420 (engine/ai/unnamed_phoenix_0x497ac0.h). The four bools are u8 here (the C++ keeps
    /// them 0 or 1; read as `!= 0`).
    #[repr(C)]
    pub struct phoenix_boss {
        pub stage: i32,
        pub target_stage: i32,
        pub dismount_stage_reached: u8,
        pub stage_trigger: u8,
        pub combat: u8,
        pub has_rider: u8,
        pub _unk00c: i32,
        pub anim_remap_count: i32,
        pub remap_slot: [i32; 2],
        pub remap_weight: [f32; 2],
        pub num_offense_points: i32,
        pub offense_points: [offense_point; 10],
        pub attacks: [[boss_attack; 10]; 3],
        pub cur_attack: *mut boss_attack,
        pub pending_submode: i32,
        pub dive_point: vector3,
        pub flags: u32,
        pub threat: [boss_threat; 5],
        pub target_handle: i32,
        pub ranged_count: i32,
        pub _unk598: i32,
        pub ground_effect: i32,
        pub timer_c0: GameTimer,
        pub timer_c4: GameTimer,
        pub wander_timer: GameTimer,
        pub timer_cc: GameTimer,
        pub timer_d0: GameTimer,
        pub timer_d4: GameTimer,
        pub saved_move: i32,
        pub flinch_status: [*mut u8; 3],
        pub flinch_area: [*mut u8; 3],
        pub _unk5d4: i32,
    }

    // The same numbers as engine/rust/phoenix_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 0x24 && offset_of!(matrix, uvec) == 0xc);
        assert!(size_of::<boss_attack>() == 0x20 && size_of::<boss_threat>() == 0x18 && size_of::<offense_point>() == 0x1c);
        assert!(size_of::<boss_target>() == 0x18 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<phoenix_boss>() == 0x5f8 && offset_of!(phoenix_boss, offense_points) == 0x28);
        assert!(offset_of!(phoenix_boss, remap_slot) == 0x14 && offset_of!(phoenix_boss, remap_weight) == 0x1c);
        assert!(offset_of!(phoenix_boss, attacks) == 0x140 && offset_of!(phoenix_boss, cur_attack) == 0x500);
        assert!(offset_of!(phoenix_boss, pending_submode) == 0x508 && offset_of!(phoenix_boss, dive_point) == 0x50c);
        assert!(offset_of!(phoenix_boss, flags) == 0x518 && offset_of!(phoenix_boss, threat) == 0x51c);
        assert!(offset_of!(phoenix_boss, target_handle) == 0x594 && offset_of!(phoenix_boss, ground_effect) == 0x5a0);
        assert!(offset_of!(phoenix_boss, timer_c0) == 0x5a4 && offset_of!(phoenix_boss, saved_move) == 0x5bc);
        assert!(offset_of!(phoenix_boss, flinch_status) == 0x5c0 && offset_of!(phoenix_boss, flinch_area) == 0x5d8);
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
    const CH_ANIM_TRIPPED: usize = 0x648;
    const CH_HP: usize = 0x65c;
    const CH_LAYER: usize = 0x6f0;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_MOUNT_LINK: usize = 0x74c;
    const CH_MOUNT_FLAGS: usize = 0x750;
    const CH_INFO: usize = 0x788;
    const CH_NUM_ATTACHMENTS: usize = 0x798;
    const CH_ATT0_SLOT: usize = 0x79c;
    const CH_ATT0_ITEM_TYPE: usize = 0x7a0;
    // ai_state, living_combat, char_info, move_info, effect_object, spell_info, Player.
    const AI_SUBMODE: usize = 4;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TARGET: usize = 0x68;
    const AI_CAST_POINT: usize = 0x70;
    const AI_CAST_ARG: usize = 0x7c;
    const AI_EMERGE_MOVE: usize = 0x1b4;
    const AI_DISABLE_TIMER: usize = 0x1c0;
    const CB_TARGET: usize = 8;
    const CB_STATE: usize = 0x20;
    const CI_SPECIES: usize = 0x20;
    const CI_MOVES: usize = 0x60;
    const CI_SIZE: usize = 0xe4;
    const MV_ACTION: usize = 0;
    const MV_NEXT: usize = 0x50;
    const FX_HANDLE: usize = 0x90;
    const FX_NEXT: usize = 0xa8;
    const FX_SOURCE: usize = 0xc8;
    const FX_OWNER: usize = 0xd0;
    const SPELL_SIZE: usize = 0xa8;
    const SPELL_DISTANCE: usize = 0x98;
    const PL_NEXT: usize = 0;
    const PL_HANDLE: usize = 0x14;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const AI_STATE_DISABLED: i32 = 8;
    const AI_STATE_TRAVELING: i32 = 2;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_MOUNT_TRAVEL: i32 = 11;
    const SPECIES_PHOENIX_RIDER: i32 = 0x58;
    const SPELL_PHOENIX_MISSILE: i32 = 0x1a;
    const SPELL_PHOENIX_GROUND: i32 = 0x1d;
    const SPELL_PHOENIX_BLAST: i32 = 0x1e;
    const PHOENIX_F_REPOSITION: u32 = 0x01;
    const PHOENIX_F_DIVE: u32 = 0x02;
    const PHOENIX_F_REPOS_PATH: u32 = 0x04;
    const PHOENIX_F_REBIRTH: u32 = 0x08;
    const PHOENIX_F_REBORN: u32 = 0x10;
    const PHOENIX_TF_FAR: u32 = 0x01;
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
    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    fn add3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    fn half3(a: vector3) -> vector3 {
        vector3 { x: a.x * 0.5, y: a.y * 0.5, z: a.z * 0.5 }
    }

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        static mut phoenix: phoenix_boss;
        static mut phoenix_move_s1_0: *mut boss_attack;
        static mut phoenix_move_s1_1: *mut boss_attack;
        static mut phoenix_move_s1_2: *mut boss_attack;
        static mut phoenix_move_s2_0: *mut boss_attack;
        static mut phoenix_move_s2_1: *mut boss_attack;
        static mut phoenix_move_s2_2: *mut boss_attack;
        static mut phoenix_move_s2_3: *mut boss_attack;
        static mut phoenix_move_s2_4: *mut boss_attack;
        static mut phoenix_move_s3_0: *mut boss_attack;
        static mut phoenix_move_s3_1: *mut boss_attack;
        static mut phoenix_move_s3_2: *mut boss_attack;
        static mut phoenix_move_s3_3: *mut boss_attack;
        static mut phoenix_move_s3_4: *mut boss_attack;
        static mut phoenix_move_s3_5: *mut boss_attack;
        static mut phoenix_move_s3_6: *mut boss_attack;
        static mut phoenix_mount: *mut Character;
        static mut phoenix_loaded: u8;
        static mut living_list: u8; // a Character (the list's sentinel): only its address is used
        static mut party_list: u8; // a Player (the list's sentinel): only its address is used
        static mut fx_active_list: u8; // an effect_object (the list's sentinel): only its address is used
        static mut spells: u8; // spell_info[MAX_SPELLS]: read through SPELL_SIZE / SPELL_DISTANCE
        static mut cur_character: *mut Character;
        static mut arg_type: u32;
        static mut command_argument_int: i32;

        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> i32;

        #[link_name = "rs_console_saves_process_command"] fn rs_cb_px_process_command(types: i32);
        #[link_name = "rs_ai_enter_combat"] fn rs_cb_px_ai_enter_combat(s: *mut ai_state);
        #[link_name = "rs_ac_combat_melee_attack"] fn rs_cb_px_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[link_name = "rs_ac_combat_close_in"] fn rs_cb_px_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        #[link_name = "rs_ac_combat_ranged_attack"] fn rs_cb_px_ai_combat_ranged_attack(s: *mut ai_state, t: *mut Character);
        #[link_name = "rs_vq_v3_random_direction"] fn rs_cb_px_random_direction(v: *mut vector3);
        #[link_name = "rs_engine_misc_frand"] fn rs_cb_px_frand() -> f32;
        #[link_name = "rs_engine_misc_frand_range"] fn rs_cb_px_frand_range(lo: f32, hi: f32) -> f32;
        #[link_name = "rs_boss_rider_random_sound"] fn rs_cb_px_boss_rider_random_sound(pos: *mut vector3);
        fn rs_cb_px_get_set_time(c: *mut Character, t: *mut f32, set: bool);
        fn rs_cb_px_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        fn rs_cb_px_bone_world_transform(c: *mut Character, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3,
                                         out_orient: *mut matrix, out_pos: *mut vector3);
        fn rs_cb_px_level_filename() -> *const c_char;
        #[link_name = "rs_boss_ensure_mount"] fn rs_cb_px_boss_ensure_mount(c: *mut Character) -> bool;
        #[link_name = "rs_boss_release_mount"] fn rs_cb_px_boss_release_mount(c: *mut Character);
        #[link_name = "rs_characterinfo_charinfo_find_anim"] fn rs_cb_px_charinfo_find_anim(info: *mut u8, name: *const c_char) -> i32;
        #[link_name = "rs_characterinfo_charinfo_find_move"] fn rs_cb_px_charinfo_find_move(info: *mut u8, category: i32, id: i32, loaded_only: bool) -> *mut u8;
        #[link_name = "rs_characterinfo_offense_point_name"] fn rs_cb_px_offense_point_name(i: i32) -> *const c_char;
        #[link_name = "rs_item_type_find"] fn rs_cb_px_item_type_find(name: *const c_char) -> i32;
        fn rs_cb_px_combat_is_busy(c: *mut Character) -> bool;
        fn rs_cb_px_fx_is_finished(fx: i32) -> bool;
        #[link_name = "rs_boss_target_list_build"] fn rs_cb_px_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32;
        #[link_name = "rs_evil_joseph_boss_target_list_find"] fn rs_cb_px_boss_target_list_find(list: *mut boss_target, count: i32, handle: i32) -> i32;
        #[link_name = "rs_fx_fx_create_spell_effect_facing"] fn rs_cb_px_fx_create_spell_effect_facing(spell: i32, caster: i32, target: i32) -> i32;
        fn rs_cb_px_get_hit_by_spell(c: *mut Character, spell: i32, source: i32);
        #[link_name = "rs_spells_spell_place_ground_effect"] fn rs_cb_px_spell_place_ground_effect(spell: i32, caster: i32, pos: *const vector3, owner: i32, m: *const matrix) -> i32;
        fn rs_cb_px_spell_fire_missile(spell: i32, missile: i32, caster: *mut Character, target: *mut Character) -> i32;
        fn rs_cb_px_clear_state_anims(c: *mut Character);
        fn rs_cb_px_clear_action_anims(c: *mut Character);
        #[link_name = "rs_rider_unlink_mount"] fn rs_cb_px_rider_unlink_mount(c: *mut Character);
    }
    #[inline(always)]
    unsafe fn rs_cb_px_print_to_console(text: *const c_char, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast(), flags) }
    #[inline(always)]
    unsafe fn rs_cb_px_living_from_handle(h: i32) -> *mut Character { crate::objects::rs_living_from_handle(h).cast() }
    #[inline(always)]
    unsafe fn rs_cb_px_get_mount(c: *mut Character) -> *mut Character { crate::char_motion::rs_char_motion_get_mount(c.cast()).cast() }
    #[inline(always)]
    unsafe fn rs_cb_px_get_rider(c: *mut Character) -> *mut Character { crate::char_motion::rs_char_motion_get_rider(c.cast()).cast() }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_is_mode(s: *mut ai_state, mode: i32, sub: i32) -> bool { crate::ai::rs_ai_is_mode(s.cast(), mode, sub) }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32 { crate::ai::rs_ai_set_mode(s.cast(), mode, sub) }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_path_find_new(s: *mut ai_state, from: *mut vector3, from_layer: i32, to: *mut vector3, to_layer: i32, size: i32, cost_bias: f32) -> *mut u8 { crate::ai::rs_ai_path_find_new(s.cast(), from.cast(), from_layer, to.cast(), to_layer, size, cost_bias) }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_follow_path(s: *mut ai_state, speed: f32) -> bool { crate::ai_move::rs_am_follow_path(s.cast(), speed) }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_count_attackers(s: *mut ai_state) -> i32 { crate::ai::rs_ai_count_attackers(s.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_go_idle(s: *mut ai_state) { crate::ai::rs_ai_go_idle(s.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool { crate::ai_combat::rs_ac_combat_approach(s.cast(), t.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_ai_knock_down(s: *mut ai_state, ms: i32) { crate::ai::rs_ai_knock_down(s.cast(), ms) }
    #[inline(always)]
    unsafe fn rs_cb_px_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool { crate::pfgeom::rs_pf_point_is_navigable(pos.cast(), size, layer) }
    #[inline(always)]
    unsafe fn rs_cb_px_normalize(v: *mut vector3) { crate::vecquat::rs_vq_v3_normalize(v.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_set_from_forward_up(m: *mut matrix, fwd: *const vector3, up: *const vector3) { crate::matrix::rs_matrix_set_from_forward_up(m.cast(), fwd.cast(), up.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_timer_set(t: *mut GameTimer, ms: i32) { crate::mem_time::rs_mem_time_gt_SetTimeout(t.cast(), ms) }
    #[inline(always)]
    unsafe fn rs_cb_px_timer_invalidate(t: *mut GameTimer) { crate::mem_time::rs_mem_time_gt_invalidate(t.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_timer_valid(t: *mut GameTimer) -> bool { crate::mem_time::rs_mem_time_gt_valid(t.cast_const().cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_timer_elapsed(t: *mut GameTimer) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(t.cast_const().cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_boss_ai_parse_table(name: *const c_char, stages: i32, table: *mut [boss_attack; 10], n: i32) { crate::tables_game::rs_tables_game_frame_boss_ai_parse_table(name, stages, table.cast(), n) }
    #[inline(always)]
    unsafe fn rs_cb_px_item_create_weapon(kind: i32) -> *mut u8 { crate::items::rs_item_create_weapon(kind).cast() }
    #[inline(always)]
    unsafe fn rs_cb_px_character_equip_item(old1: *mut *mut u8, old2: *mut *mut u8, c: *mut Character, slot: i32, item: *mut u8) { crate::party_inventory::rs_character_equip_item(old1.cast(), old2.cast(), c.cast(), slot, item.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_item_free(item: *mut u8) { crate::items::rs_item_free(item.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_get_current_move(c: *mut Character) -> *mut u8 { crate::char_motion::rs_char_motion_get_current_move(c.cast()).cast() }
    #[inline(always)]
    unsafe fn rs_cb_px_find_move(c: *mut Character, category: i32, id: i32) -> *mut u8 { crate::char_motion::rs_char_motion_find_move(c.cast(), category, id).cast() }
    #[inline(always)]
    unsafe fn rs_cb_px_play_move(c: *mut Character, mv: i32, speed: f32, keep: bool, clear_actions: bool, held: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(c.cast(), mv, speed, keep, clear_actions, held) }
    #[inline(always)]
    unsafe fn rs_cb_px_move_finished(c: *mut Character, mv: i32) -> bool { crate::char_motion::rs_char_motion_move_finished(c.cast(), mv) }
    #[inline(always)]
    unsafe fn rs_cb_px_get_max_stat(c: *mut Character, stat: i32) -> i32 { crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), stat) }
    #[inline(always)]
    unsafe fn rs_cb_px_perform_spell_cast(c: *mut Character, spell: i32, arg: bool) -> i32 { crate::char_harm::life::rs_char_harm_perform_spell_cast(c.cast(), spell, arg) }
    #[inline(always)]
    unsafe fn rs_cb_px_update_locomotion_anim(c: *mut Character) { crate::char_motion::rs_char_motion_update_locomotion_anim(c.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_px_process_anim(c: *mut Character, frametime: f32) { crate::object_life::rs_object_life_process_anim(c.cast(), frametime) }
    #[inline(always)]
    unsafe fn rs_cb_px_find_ground(c: *mut Character) { crate::char_motion::rs_char_motion_find_ground(c.cast()) }
    use crate::glue::cfmt::atoi;

    unsafe fn g() -> *mut phoenix_boss {
        addr_of_mut!(phoenix)
    }
    unsafe fn living_list_head() -> *mut Character {
        addr_of_mut!(living_list) as *mut Character
    }
    unsafe fn party_head() -> *mut u8 {
        addr_of_mut!(party_list)
    }
    unsafe fn level_is(name: *const c_char) -> bool {
        _stricmp(rs_cb_px_level_filename(), name) == 0
    }
    unsafe fn on_foot_level() -> bool {
        level_is(cstr!("Liangshan")) || level_is(cstr!("Jadetemple"))
    }
    unsafe fn path_to(s: *mut ai_state, dest: *mut vector3) -> bool {
        let o = owner(s);
        !rs_cb_px_ai_path_find_new(s, ch_pos(o), fld!(o, CH_LAYER, i32), dest, fld!(o, CH_LAYER, i32), ch_size(o), 0.0).is_null()
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    pub const C_CMD_STAGE: usize = 0;
    pub const C_CMD_UNLINK: usize = 1;
    pub const C_FIND_RIDER: usize = 2;
    pub const C_CMD_SOLO: usize = 3;
    pub const C_CMD_COMBAT: usize = 4;
    pub const C_SET_DIVE_POINT: usize = 5;
    pub const C_REPOSITION_UPDATE: usize = 6;
    pub const C_WANDER_UPDATE: usize = 7;
    pub const C_TIMER_C4: usize = 8;
    pub const C_END_MOVE_3A: usize = 9;
    pub const C_END_MOVE_3B: usize = 10;
    pub const C_SEAT_RIDER: usize = 11;
    pub const C_BOSS_LOAD: usize = 12;
    pub const C_SET_FLINCH: usize = 13;
    pub const C_STAGE1_ANIMS: usize = 14;
    pub const C_SETUP_ANIMS_WRAPPER: usize = 15;
    pub const C_SETUP_ANIMS: usize = 16;
    pub const C_UNLOAD: usize = 17;
    pub const C_AI_IDLE: usize = 18;
    pub const C_CHOOSE_ATTACK: usize = 19;
    pub const C_TIMER_C0: usize = 20;
    pub const C_PICK_WEIGHTED: usize = 21;
    pub const C_THREAT_FIND: usize = 22;
    pub const C_AI_FRAME: usize = 23;
    pub const C_STAGE_TRANSITION: usize = 24;
    pub const C_CHECK_STAGE: usize = 25;
    pub const C_ATTACK_RANGE: usize = 26;
    pub const C_CAST_SPECIAL: usize = 27;
    pub const C_SPECIAL_STRIKE: usize = 28;
    pub const C_SELECT_RANGED: usize = 29;
    pub const C_REMAP_IN: usize = 30;
    pub const C_REMAP_OUT: usize = 31;
    pub const C_FOOT_ANIMS: usize = 32;
    pub const C_SCRIPT_HOOK: usize = 33;
    pub const C_DISMOUNT: usize = 34;
    pub const C_RIDE_ANIMS: usize = 35;
    pub const C_SET_SOLO: usize = 36;
    pub const C_EVALUATE_TARGET: usize = 37;
    pub const C_COUNT: usize = 38;

    rs_counters!(rs_phoenix_counters, PxCounters, C_COUNT);

    // ---- The console commands ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_phoenix_stage() {
        count(C_CMD_STAGE);
        rs_cb_px_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 && command_argument_int >= 0 && command_argument_int <= 3 {
            (*g()).target_stage = command_argument_int;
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

    /// The first phoenix rider of the living list is unlinked from its mount.
    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_phoenix_unlink() {
        count(C_CMD_UNLINK);
        let head = living_list_head();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if fld!(ch_info(c), CI_SPECIES, i32) == SPECIES_PHOENIX_RIDER {
                let m = rs_cb_px_get_mount(c);
                if !m.is_null() {
                    unlink_pair(c, m);
                }
                return;
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
    }

    /// The last living entity of species 0x58, NULL when none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_find_rider() -> *mut Character {
        count(C_FIND_RIDER);
        let head = living_list_head();
        let mut found: *mut Character = null_mut();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if fld!(ch_info(c), CI_SPECIES, i32) == SPECIES_PHOENIX_RIDER {
                found = c;
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        found
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_phoenix_solo() {
        count(C_CMD_SOLO);
        let c = rs_phoenix_find_rider();
        if !c.is_null() {
            rs_phoenix_set_solo(c);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_phoenix_combat() {
        count(C_CMD_COMBAT);
        (*g()).combat = 1;
        rs_cb_px_print_to_console(cstr!("Setting phoenix's ai state to combat\n"), 0);
    }

    // ---- Movement --------------------------------------------------------------------------------------------------

    /// Half way between the party leader (cur_character) and the phoenix.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_set_dive_point(self_: *mut ai_state) {
        count(C_SET_DIVE_POINT);
        (*g()).dive_point = half3(add3(*ch_pos(cur_character), *ch_pos(owner(self_))));
    }

    /// Sub-mode 0x20 setup: in stage 3 before a dive, a point beside two downed party members (else the one down, or
    /// the phoenix itself) is the dive point; then a random navigable point 15-20 m (stage 1), 5-8 m, or 3-6 m (the
    /// dive fallback) away, the mount travelling there when there is one. Eight tries.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_reposition_update(self_: *mut ai_state) -> bool {
        count(C_REPOSITION_UPDATE);
        let gb = g();
        let centre: vector3;
        let lo: f32;
        let hi: f32;
        if (*gb).flags & PHOENIX_F_DIVE != 0 && (*gb).stage == 3 {
            // The C++ array has four entries and no bound (a fifth downed member would write past it); the party
            // has at most four members (Inferred), and the Rust keeps the extra ones out of its array.
            let mut down: [*mut Character; 8] = [null_mut(); 8];
            let mut n: usize = 0;
            lo = 3.0;
            hi = 6.0;
            let head = party_head();
            let mut p = fld!(head, PL_NEXT, *mut u8);
            while p != head {
                let c = rs_cb_px_living_from_handle(fld!(p, PL_HANDLE, i32));
                if !c.is_null() && rs_cb_px_ai_is_mode(ch_ai(c), AI_STATE_DISABLED, 0x2d) {
                    if n < down.len() {
                        down[n] = c;
                    }
                    n += 1;
                }
                p = fld!(p, PL_NEXT, *mut u8);
            }
            if n > 1 {
                let a = *ch_pos(down[0]);
                let b = *ch_pos(down[1]);
                let mid = half3(add3(a, b));
                let mut dir = vector3 { x: -(a.z - mid.z), y: 0.0, z: a.x - mid.x };
                rs_cb_px_normalize(&mut dir);
                let mut dest = vector3 { x: mid.x + dir.x * 4.5, y: mid.y + dir.y * 4.5, z: mid.z + dir.z * 4.5 };
                if path_to(self_, &mut dest) {
                    rs_cb_px_ai_set_mode(self_, AI_STATE_TRAVELING, -1);
                } else {
                    // RUST_FIX: G214. The original negates the finished point (0x497f5b..0x497f8a), which mirrors it through the
                    // level origin; the other side of the pair was meant.
                    dest = vector3 { x: maths::other_side(mid.x, dir.x), y: maths::other_side(mid.y, dir.y), z: maths::other_side(mid.z, dir.z) };
                    if path_to(self_, &mut dest) {
                        rs_cb_px_ai_set_mode(self_, AI_STATE_TRAVELING, -1);
                    }
                }
                centre = mid;
            } else if n == 1 {
                centre = *ch_pos(down[0]);
            } else {
                centre = *ch_pos(owner(self_));
            }
            (*gb).dive_point = centre;
            if rs_cb_px_ai_is_mode(self_, AI_STATE_TRAVELING, -1) {
                (*gb).flags |= PHOENIX_F_REPOS_PATH;
                rs_cb_px_timer_set(addr_of_mut!((*gb).wander_timer), 5000);
                return true;
            }
        } else {
            if (*gb).stage == 1 {
                hi = 20.0;
                lo = 15.0;
            } else {
                hi = 8.0;
                lo = 5.0;
            }
            centre = *ch_pos(owner(self_));
        }
        let range = hi - lo;
        let mut tries = 7;
        loop {
            let mut p = vector3::default();
            rs_cb_px_random_direction(&mut p);
            let s = maths::repos_scale(rs_cb_px_frand(), range, lo);
            p.x *= s;
            p.y *= s;
            p.z *= s;
            p.x = centre.x + p.x;
            p.y = centre.y + p.y;
            p.z = centre.z + p.z;
            let o = owner(self_);
            if rs_cb_px_pf_point_is_navigable(&p, ch_size(o), fld!(o, CH_LAYER, i32)) && path_to(self_, &mut p) {
                let m = rs_cb_px_get_mount(owner(self_));
                if !m.is_null() {
                    rs_cb_px_ai_set_mode(ch_ai(m), AI_STATE_MOUNT_TRAVEL, -1);
                    rs_cb_px_timer_set(addr_of_mut!((*gb).wander_timer), 5000);
                    return true;
                }
                rs_cb_px_ai_set_mode(self_, AI_STATE_TRAVELING, -1);
                rs_cb_px_timer_set(addr_of_mut!((*gb).wander_timer), 5000);
                return true;
            }
            let t = tries;
            tries -= 1;
            if t == 0 {
                break;
            }
        }
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_c4), 500);
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_wander_update(self_: *mut ai_state) {
        count(C_WANDER_UPDATE);
        if !rs_cb_px_ai_follow_path(self_, 0.0) || rs_cb_px_timer_elapsed(addr_of_mut!((*g()).wander_timer)) {
            rs_phoenix_timer_c4_set_random(5000, 10000);
            rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0x16);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_timer_c4_set_random(lo: i32, hi: i32) {
        count(C_TIMER_C4);
        let f = rs_cb_px_frand();
        rs_cb_px_timer_set(addr_of_mut!((*g()).timer_c4), maths::random_timeout(lo, hi, f));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_end_move_3a(self_: *mut ai_state) {
        count(C_END_MOVE_3A);
        let gb = g();
        (*gb).cur_attack = null_mut();
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_cc), 20000);
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_c0), 0);
        (*gb)._unk598 = -1;
        rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0xf);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_end_move_3b(self_: *mut ai_state) {
        count(C_END_MOVE_3B);
        let gb = g();
        (*gb).cur_attack = null_mut();
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_d0), 10000);
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_c0), 0);
        (*gb)._unk598 = -1;
        rs_cb_px_timer_invalidate(addr_of_mut!((*gb).timer_cc));
        rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0xf);
    }

    /// The rider onto the mount's "$sit" tag (else the mount's origin); the mount's animation time is read and written
    /// back (the rider's is never set).
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_seat_rider(self_: *mut ai_state) -> bool {
        count(C_SEAT_RIDER);
        if !phoenix_mount.is_null() {
            rs_cb_px_boss_rider_random_sound(ch_pos(phoenix_mount));
        }
        if (*g()).has_rider != 0 {
            let o = owner(self_);
            let m = rs_cb_px_get_mount(o);
            if !m.is_null() {
                fld!(m, CH_AI + AI_TARGET, i32) = fld!(self_, AI_TARGET, i32);
                let mut t: f32 = 0.0;
                rs_cb_px_get_set_time(m, &mut t, false);
                rs_cb_px_get_set_time(m, &mut t, true);
                let tag = rs_cb_px_find_mesh_tag(m, cstr!("$sit"));
                if tag != -1 {
                    let mut pos = vector3::default();
                    let mut orient = matrix::default();
                    rs_cb_px_bone_world_transform(m, tag, ch_orient(m), ch_pos(m), &mut orient, &mut pos);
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

    // ---- Setup -------------------------------------------------------------------------------------------------------

    /// Once per level (until phoenix_unload): the stage (3 on foot in Liangshan / Jadetemple), the timers, the table,
    /// the named attack records, the Phoenix Bow, the flinch moves, the seat.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_boss_load(self_: *mut ai_state) {
        count(C_BOSS_LOAD);
        let gb = g();
        let o = owner(self_);
        (*gb).has_rider = 1;
        (*gb).dismount_stage_reached = 0;
        (*gb).stage_trigger = 0;
        if phoenix_loaded == 1 {
            return;
        }
        phoenix_loaded = 1;
        if on_foot_level() {
            (*gb).stage = 3;
            (*gb).target_stage = 3;
        } else {
            (*gb).stage = 1;
            (*gb).target_stage = 0;
        }
        (*gb).flags = 0;
        rs_cb_px_timer_invalidate(addr_of_mut!((*gb).timer_c0));
        rs_cb_px_timer_invalidate(addr_of_mut!((*gb).timer_c4));
        rs_cb_px_timer_invalidate(addr_of_mut!((*gb).timer_cc));
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_d0), 0);
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_d4), 0);
        (*gb).ranged_count = 0;
        (*gb)._unk598 = -1;
        (*gb).ground_effect = -1;
        fld!(o, CH_FLAGS, u32) |= CF_COMBAT_READY;
        if on_foot_level() {
            rs_phoenix_setup_anims_wrapper(o);
        } else {
            rs_phoenix_set_stage1_anims(o);
        }
        for i in 0..BOSS_MAX_THREATS {
            (*gb).threat[i].handle = -1;
        }
        (*gb).num_offense_points = 0;
        for k in 0..10 {
            let name = rs_cb_px_offense_point_name(k);
            let tag = rs_cb_px_find_mesh_tag(o, name);
            if tag != -1 {
                let n = (*gb).num_offense_points as isize;
                (*(addr_of_mut!((*gb).offense_points) as *mut offense_point).offset(n)).tag = tag;
                (*gb).num_offense_points += 1;
            }
        }
        rs_cb_px_boss_ai_parse_table(cstr!("phoenix_boss.tbl"), 3, addr_of_mut!((*gb).attacks) as *mut [boss_attack; 10],
                                     (*gb).num_offense_points);
        let at = |s: usize, i: usize| addr_of_mut!((*gb).attacks[s][i]);
        phoenix_move_s1_0 = at(0, 0);
        phoenix_move_s1_1 = at(0, 1);
        phoenix_move_s1_2 = at(0, 2);
        phoenix_move_s2_0 = at(1, 0);
        phoenix_move_s2_1 = at(1, 1);
        phoenix_move_s2_2 = at(1, 2);
        phoenix_move_s2_3 = at(1, 3);
        phoenix_move_s2_4 = at(1, 4);
        phoenix_move_s3_0 = at(2, 0);
        phoenix_move_s3_1 = at(2, 1);
        phoenix_move_s3_2 = at(2, 2);
        phoenix_move_s3_3 = at(2, 3);
        phoenix_move_s3_4 = at(2, 4);
        phoenix_move_s3_5 = at(2, 5);
        phoenix_move_s3_6 = at(2, 6);

        let kind = rs_cb_px_item_type_find(cstr!("Phoenix Bow"));
        let mut old1: *mut u8 = null_mut();
        let mut old2: *mut u8 = null_mut();
        let item = rs_cb_px_item_create_weapon(kind);
        rs_cb_px_character_equip_item(&mut old1, &mut old2, o, 5, item);
        if !old1.is_null() {
            rs_cb_px_item_free(old1);
        }
        if !old2.is_null() {
            rs_cb_px_item_free(old2);
        }
        fld!(o, CH_ATT0_ITEM_TYPE, i32) = kind;
        fld!(o, CH_ATT0_SLOT, i32) = 0;
        fld!(o, CH_NUM_ATTACHMENTS, i32) = 1;
        rs_phoenix_rider_set_flinch(fld!(ch_info(o), CI_MOVES + 4 * 8, *mut u8));
        if !on_foot_level() {
            rs_phoenix_seat_rider(self_);
        }
        phoenix_mount = rs_cb_px_get_mount(o);
    }

    /// The "stageN_flinch_area" / "stageN_flinch_status" moves into the per-stage slots (the index is not bounded,
    /// as in the C++); stage 3 copies stage 2's. The C++'s message for a bad $Action goes to a local buffer nothing
    /// reads (a dead sprintf), so the Rust does not format it.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_rider_set_flinch(moves: *mut u8) {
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
        (*gb).flinch_area[2] = (*gb).flinch_area[1];
        (*gb).flinch_status[2] = (*gb).flinch_status[1];
    }

    /// The three locomotion groups of an anim set (stand / walk / run): each found anim fills the normal, ready and
    /// hurt slots of its group.
    unsafe fn set_loco(c: *mut Character, stand: *const c_char, walk: *const c_char, run: *const c_char) {
        let anim = rs_cb_px_charinfo_find_anim(ch_info(c), stand);
        if anim != -1 {
            fld!(c, CH_ANIM_STAND, i32) = anim;
            fld!(c, CH_ANIM_READY, i32) = anim;
            fld!(c, CH_ANIM_STAND_HURT, i32) = anim;
            fld!(c, CH_ANIM_READY_HURT, i32) = anim;
        }
        set_walk_run(c, walk, run);
    }
    unsafe fn set_walk_run(c: *mut Character, walk: *const c_char, run: *const c_char) {
        let anim = rs_cb_px_charinfo_find_anim(ch_info(c), walk);
        if anim != -1 {
            fld!(c, CH_ANIM_NORM_WALK, i32) = anim;
            fld!(c, CH_ANIM_WALK, i32) = anim;
            fld!(c, CH_ANIM_NORM_WALK_HURT, i32) = anim;
            fld!(c, CH_ANIM_WALK_HURT, i32) = anim;
        }
        let anim = rs_cb_px_charinfo_find_anim(ch_info(c), run);
        if anim != -1 {
            fld!(c, CH_ANIM_NORM_RUN, i32) = anim;
            fld!(c, CH_ANIM_RUN, i32) = anim;
            fld!(c, CH_ANIM_NORM_RUN_HURT, i32) = anim;
            fld!(c, CH_ANIM_RUN_HURT, i32) = anim;
        }
    }

    /// Mounted (stage 1): the mount, the stage1_* animations.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_set_stage1_anims(c: *mut Character) {
        count(C_STAGE1_ANIMS);
        rs_cb_px_boss_ensure_mount(c);
        (*g()).saved_move = fld!(c, CH_ANIM_TRIPPED, i32);
        fld!(c, CH_ANIM_TRIPPED, i32) = -1;
        set_loco(c, cstr!("stage1_stand"), cstr!("stage1_walk"), cstr!("stage1_run"));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_setup_anims_wrapper(c: *mut Character) {
        count(C_SETUP_ANIMS_WRAPPER);
        rs_phoenix_setup_anims(c);
    }

    /// On foot: ready / walk / run, off the mount.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_setup_anims(c: *mut Character) {
        count(C_SETUP_ANIMS);
        set_loco(c, cstr!("ready"), cstr!("walk"), cstr!("run"));
        fld!(c, CH_ANIM_TRIPPED, i32) = rs_cb_px_charinfo_find_anim(ch_info(c), cstr!("tripped_liedown"));
        rs_cb_px_boss_release_mount(c);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_unload() {
        count(C_UNLOAD);
        phoenix_loaded = 0;
    }

    // ---- Attack choice -----------------------------------------------------------------------------------------------

    /// Without a move the melee record goes back to state 0 first; then, in combat, the attack is cleared and the AI
    /// enters combat.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_ai_idle(self_: *mut ai_state) {
        count(C_AI_IDLE);
        let o = owner(self_);
        if rs_cb_px_get_current_move(o).is_null() && fld!(o, CH_COMBAT + CB_STATE, i32) != 0 {
            fld!(o, CH_COMBAT + CB_STATE, i32) = 0;
            return;
        }
        if (*g()).combat == 1 {
            (*g()).cur_attack = null_mut();
            rs_cb_px_ai_enter_combat(self_);
        }
    }

    /// The stage-2 / stage-3 target re-pick: the far-only pick first when nobody attacks (stage 2: or the roll is
    /// under 0.3) and cc is not running, the excluding pick while cc runs. Returns (pick, lo, hi).
    unsafe fn repick(list: *mut boss_target, n: i32, h: i32, attackers: i32, r: f32, stage2: bool) -> (i32, i32, i32) {
        let gb = g();
        let mut lo = 20000;
        let mut hi = 30000;
        let p;
        if !rs_cb_px_timer_valid(addr_of_mut!((*gb).timer_cc)) {
            let try_far = if stage2 { attackers == 0 || r < 0.3 } else { attackers == 0 };
            let far = if try_far { rs_phoenix_pick_weighted_move(list, n, h, false, true) } else { -1 };
            if try_far && far != -1 {
                p = far;
                lo = 5000;
                hi = 10000;
            } else {
                p = rs_phoenix_pick_weighted_move(list, n, h, false, false);
            }
        } else {
            let mut q = rs_phoenix_pick_weighted_move(list, n, h, true, false);
            if q == -1 {
                q = rs_phoenix_pick_weighted_move(list, n, h, false, false);
            }
            p = q;
            lo = 3000;
            hi = 5000;
        }
        (p, lo, hi)
    }

    /// Returns 0 out of combat or without a target, 5 while an attack plays, 1 with a pending sub-mode (0x20
    /// reposition, 0x3a / 0x3b the end moves), else 3 after choosing phoenix_cur_attack.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_choose_attack(self_: *mut ai_state) -> i32 {
        count(C_CHOOSE_ATTACK);
        let gb = g();
        if (*gb).combat == 0 {
            return 0;
        }
        let o = owner(self_);
        rs_cb_px_combat_is_busy(o); // both arms of the C++'s test are the same: only the call remains
        if !(*gb).cur_attack.is_null() {
            return 5;
        }
        if rs_cb_px_ai_is_mode(self_, AI_STATE_COMBAT, 0x20) {
            return 5;
        }
        if (*gb).ground_effect != -1 && rs_cb_px_fx_is_finished((*gb).ground_effect) {
            (*gb).ground_effect = -1;
        }
        let mut i = 0;
        while i < (*gb).num_offense_points {
            let pt = (addr_of_mut!((*gb).offense_points) as *mut offense_point).offset(i as isize);
            let mut tag_orient = matrix::default();
            let mut tag_pos = vector3::default();
            let o = owner(self_);
            rs_cb_px_bone_world_transform(o, (*pt).tag, ch_orient(o), ch_pos(o), &mut tag_orient, &mut tag_pos);
            (*pt).up = tag_orient.uvec;
            (*pt).pos = add3(tag_pos, fld!(owner(self_), CH_CENTRE, vector3));
            i += 1;
        }
        let attackers = rs_cb_px_ai_count_attackers(self_);
        // Six entries: boss_target_list_build can write one per AI-group member (six), the C++'s stack array has five.
        let mut list: [boss_target; 6] = zeroed();
        let lp = list.as_mut_ptr();
        let n = rs_cb_px_boss_target_list_build(owner(self_), lp, addr_of_mut!((*gb).threat) as *mut boss_threat);
        if n == 0 {
            return 0;
        }
        let mut cur = rs_cb_px_boss_target_list_find(lp, n, fld!(self_, AI_TARGET, i32));
        if !rs_cb_px_timer_valid(addr_of_mut!((*gb).timer_c0)) {
            rs_phoenix_timer_c0_set_random(20000, 30000);
            rs_phoenix_timer_c4_set_random(5000, 10000);
        }
        let c0_elapsed = rs_cb_px_timer_elapsed(addr_of_mut!((*gb).timer_c0));

        if (*gb).stage == 1 {
            let mut h = fld!(self_, AI_TARGET, i32);
            if (*gb).flags & PHOENIX_F_REPOSITION != 0 {
                return reposition(gb);
            }
            if (*gb).flags & PHOENIX_F_DIVE != 0 {
                rs_phoenix_set_dive_point(self_);
                (*gb).cur_attack = phoenix_move_s1_2;
                return dive(gb);
            }
            if c0_elapsed || cur == -1 {
                let p = rs_phoenix_pick_weighted_move(lp, n, h, false, false);
                if p != -1 {
                    h = p;
                    rs_phoenix_timer_c0_set_random(20000, 30000);
                }
            }
            if rs_cb_px_boss_target_list_find(lp, n, h) == -1 {
                return 0;
            }
            (*gb).target_handle = h;
            if rs_cb_px_timer_elapsed(addr_of_mut!((*gb).timer_d4)) {
                let r = rs_cb_px_frand();
                if attackers >= 2 || r < 0.05 {
                    (*gb).flags |= PHOENIX_F_REPOSITION;
                    (*gb).cur_attack = phoenix_move_s1_1;
                    rs_cb_px_timer_set(addr_of_mut!((*gb).timer_d4), 50000);
                    return 3;
                }
            }
            (*gb).cur_attack = phoenix_move_s1_0;
            rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0x10);
            return 3;
        }

        if (*gb).stage == 2 {
            let mut h = fld!(self_, AI_TARGET, i32);
            if c0_elapsed || cur == -1 {
                let r = rs_cb_px_frand();
                let (p, lo, hi) = repick(lp, n, h, attackers, r, true);
                if p != -1 {
                    h = p;
                    rs_phoenix_timer_c0_set_random(lo, hi);
                }
            }
            cur = rs_cb_px_boss_target_list_find(lp, n, h);
            if cur == -1 {
                return 0;
            }
            (*gb).target_handle = h;
            if rs_cb_px_timer_valid(addr_of_mut!((*gb).timer_cc)) {
                if rs_cb_px_timer_elapsed(addr_of_mut!((*gb).timer_cc)) {
                    (*gb).cur_attack = phoenix_move_s2_3;
                    (*gb).pending_submode = 0x3b;
                    return 1;
                }
                (*gb).cur_attack = phoenix_move_s2_4;
                return 3;
            }
            if (*lp.offset(cur as isize)).flags & PHOENIX_TF_FAR != 0 {
                let r = rs_cb_px_frand();
                if maths::ranged_repeat(r, (*gb).ranged_count) {
                    (*gb).ranged_count += 1;
                    (*gb).cur_attack = phoenix_move_s2_2;
                    return 3;
                }
                (*gb).cur_attack = phoenix_move_s2_0;
                rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0x10);
                return 3;
            }
            (*gb).ranged_count = 0;
            if rs_cb_px_timer_elapsed(addr_of_mut!((*gb).timer_d0)) && rs_cb_px_frand() < 0.3 {
                (*gb).cur_attack = phoenix_move_s2_3;
                (*gb).pending_submode = 0x3a;
                return 1;
            }
            (*gb).cur_attack = phoenix_move_s2_1;
            rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0x16);
            return 3;
        }

        if (*gb).flags & PHOENIX_F_REPOSITION != 0 {
            return reposition(gb);
        }
        if (*gb).flags & PHOENIX_F_DIVE != 0 {
            (*gb).cur_attack = phoenix_move_s3_6;
            return dive(gb);
        }
        let mut h = fld!(self_, AI_TARGET, i32);
        if c0_elapsed {
            let r = rs_cb_px_frand(); // drawn and not used, as in the C++
            let (p, lo, hi) = repick(lp, n, h, attackers, r, false);
            if p != -1 {
                h = p;
                rs_phoenix_timer_c0_set_random(lo, hi);
            }
        }
        cur = rs_cb_px_boss_target_list_find(lp, n, h);
        if cur == -1 {
            return 0;
        }
        (*gb).target_handle = h;
        if rs_cb_px_timer_valid(addr_of_mut!((*gb).timer_cc)) {
            if rs_cb_px_timer_elapsed(addr_of_mut!((*gb).timer_cc)) {
                (*gb).cur_attack = phoenix_move_s3_3;
                (*gb).pending_submode = 0x3b;
                return 1;
            }
            (*gb).cur_attack = phoenix_move_s3_4;
            return 3;
        }
        if (*lp.offset(cur as isize)).flags & PHOENIX_TF_FAR != 0 {
            let mut r = rs_cb_px_frand();
            if (*gb).ground_effect != -1 {
                r = 1.0;
            }
            if maths::ranged_repeat(r, (*gb).ranged_count) {
                (*gb).ranged_count += 1;
                (*gb).cur_attack = phoenix_move_s3_2;
                return 3;
            }
            (*gb).cur_attack = phoenix_move_s3_0;
            rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0x10);
            return 3;
        }
        if rs_cb_px_timer_elapsed(addr_of_mut!((*gb).timer_d4)) {
            let r = rs_cb_px_frand();
            if attackers >= 2 || r < 0.05 {
                (*gb).cur_attack = phoenix_move_s3_5;
                (*gb).dive_point = *ch_pos(owner(self_));
                (*gb).flags |= PHOENIX_F_REPOSITION;
                rs_cb_px_timer_set(addr_of_mut!((*gb).timer_d4), 50000);
                return 3;
            }
        }
        if rs_cb_px_timer_elapsed(addr_of_mut!((*gb).timer_d0)) {
            rs_cb_px_frand(); // drawn and not used, as in the C++
            (*gb).cur_attack = phoenix_move_s3_3;
            (*gb).pending_submode = 0x3a;
            return 1;
        }
        (*gb).cur_attack = phoenix_move_s3_1;
        rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0x16);
        3
    }

    /// The C++'s `reposition:` label: the dive is next, the reposition sub-mode pending.
    unsafe fn reposition(gb: *mut phoenix_boss) -> i32 {
        (*gb).flags = ((*gb).flags & !PHOENIX_F_REPOSITION) | PHOENIX_F_DIVE;
        (*gb).pending_submode = 0x20;
        1
    }
    /// The C++'s `dive:` label.
    unsafe fn dive(gb: *mut phoenix_boss) -> i32 {
        (*gb).flags &= !PHOENIX_F_DIVE;
        rs_cb_px_timer_set(addr_of_mut!((*gb).timer_c0), 0);
        3
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_timer_c0_set_random(lo: i32, hi: i32) {
        count(C_TIMER_C0);
        let f = rs_cb_px_frand();
        rs_cb_px_timer_set(addr_of_mut!((*g()).timer_c0), maths::random_timeout(lo, hi, f));
    }

    /// Cumulative weights 2 + 0.1 * (minus the summed threat of the list) minus the candidate's own threat
    /// (3 * [0] + [1]); the current target x1.2, or 0 when excluded. The skip test is the binary's three-way OR: an
    /// entry is skipped only when far_only, it has no character, it is not far and not the current target (an entry
    /// without a character that is not skipped is read through the NULL pointer, in both languages: the list
    /// entries always have one). A weighted random handle, or -1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_pick_weighted_move(list: *mut boss_target, count_: i32, cur_target: i32,
                                                           exclude_cur: bool, far_only: bool) -> i32 {
        count(C_PICK_WEIGHTED);
        let gb = g();
        let mut total: f32 = 0.0;
        let mut threat_sum: f32 = 0.0;
        for i in 0..count_.max(0) as isize {
            let c = (*list.offset(i)).character;
            if !c.is_null() {
                let k = rs_phoenix_threat_find(fld!(c, CH_HANDLE, i32));
                if k != -1 {
                    let t = &(*gb).threat[k as usize];
                    threat_sum = maths::threat_sub(threat_sum, t.threat[0], t.threat[1]);
                }
            }
        }
        for i in 0..count_.max(0) as isize {
            let t = list.offset(i);
            let mut ok = true;
            let c = (*t).character;
            let is_cur = !c.is_null() && fld!(c, CH_HANDLE, i32) == cur_target;
            if far_only && (*t).flags & PHOENIX_TF_FAR == 0 {
                ok = false;
            }
            if c.is_null() && !ok && !is_cur {
                (*t).score = total;
                continue;
            }
            let base = maths::base_weight(threat_sum);
            let k = rs_phoenix_threat_find(fld!(c, CH_HANDLE, i32));
            let mut w = if k != -1 {
                let th = &(*gb).threat[k as usize];
                maths::own_weight(base, th.threat[0], th.threat[1])
            } else {
                base
            };
            if is_cur {
                w *= 1.2;
                if exclude_cur {
                    w = 0.0;
                }
            }
            total += w;
            (*t).score = total;
        }
        for i in 0..count_.max(0) as isize {
            (*list.offset(i)).score /= total;
        }
        let r = rs_cb_px_frand();
        for i in 0..count_.max(0) as isize {
            if r <= (*list.offset(i)).score {
                return fld!((*list.offset(i)).character, CH_HANDLE, i32);
            }
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_threat_find(handle: i32) -> i32 {
        count(C_THREAT_FIND);
        let gb = g();
        for i in 0..BOSS_MAX_THREATS {
            if (*gb).threat[i].handle == handle {
                return i as i32;
            }
        }
        -1
    }

    /// Every frame of the fight: nothing while the rebirth move plays; the choice, the pending sub-mode, the target
    /// switch, then the sub-mode's action.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_ai_frame(self_: *mut ai_state) {
        count(C_AI_FRAME);
        let gb = g();
        if (*gb).flags & PHOENIX_F_REBIRTH != 0 {
            return;
        }
        let mut t = rs_cb_px_living_from_handle(fld!(self_, AI_TARGET, i32));
        if !t.is_null() && fld!(t, CH_FLAGS, u32) & CF_HIDDEN != 0 {
            t = null_mut();
        }
        let r = rs_phoenix_choose_attack(self_);
        match r {
            0 => {
                rs_cb_px_ai_go_idle(self_);
                return;
            }
            1 => {
                let pending = (*gb).pending_submode;
                if pending == 0x20 {
                    if !rs_phoenix_reposition_update(self_) {
                        return;
                    }
                    rs_phoenix_timer_c4_set_random(15000, 25000);
                    rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, 0x20);
                } else if pending == 0x3a || pending == 0x3b {
                    rs_cb_px_ai_set_mode(self_, AI_STATE_COMBAT, pending);
                }
            }
            _ => {}
        }
        let h = (*gb).target_handle;
        if h != fld!(self_, AI_TARGET, i32) {
            fld!(self_, AI_TARGET, i32) = h;
            fld!(owner(self_), CH_COMBAT + CB_TARGET, i32) = h;
            fld!(self_, AI_FLAGS, u32) |= 0x10;
            t = rs_cb_px_living_from_handle(fld!(self_, AI_TARGET, i32));
        }
        if t.is_null() || fld!(t, CH_FLAGS, u32) & CF_HIDDEN != 0 {
            rs_cb_px_ai_go_idle(self_);
            return;
        }
        if r == 3 {
            rs_cb_px_ai_combat_approach(self_, t);
        }
        match fld!(self_, AI_SUBMODE, i32) {
            15 => rs_cb_px_ai_combat_melee_attack(self_, t),
            22 | 23 => rs_cb_px_ai_combat_close_in(self_, t),
            0x3a => rs_phoenix_end_move_3a(self_),
            0x3b => rs_phoenix_end_move_3b(self_),
            0x20 => rs_phoenix_wander_update(self_),
            16 => rs_cb_px_ai_combat_ranged_attack(self_, t),
            _ => {}
        }
    }

    // ---- Stages ------------------------------------------------------------------------------------------------------

    /// The rebirth: the move (type 9, id 1) once, hidden; when it ends, half the maximum HP and stage 3.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_stage_transition_move(self_: *mut ai_state) {
        count(C_STAGE_TRANSITION);
        let gb = g();
        let em = fld!(self_, AI_EMERGE_MOVE, i32);
        if em == -1 {
            let m = rs_cb_px_find_move(owner(self_), 9, 1);
            if m.is_null() {
                return;
            }
            // The C++ passes the move pointer as play_move's int: the 64-bit build truncates it to its low 32 bits.
            fld!(self_, AI_EMERGE_MOVE, i32) = rs_cb_px_play_move(owner(self_), m as usize as u32 as i32, 1.0, true, true, false);
            rs_cb_px_timer_set((self_ as *mut u8).add(AI_DISABLE_TIMER) as *mut GameTimer, 0);
            rs_cb_px_ai_go_idle(self_);
            (*gb).flags |= PHOENIX_F_REBIRTH;
            fld!(owner(self_), CH_FLAGS, u32) |= CF_HIDDEN;
            return;
        }
        if em >= 0 && rs_cb_px_move_finished(owner(self_), em) {
            let max = rs_cb_px_get_max_stat(owner(self_), 0);
            fld!(owner(self_), CH_HP, f32) = max as f32 * 0.5;
            (*gb).stage = 3;
            (*gb).flags = ((*gb).flags & !PHOENIX_F_REBIRTH) | PHOENIX_F_REBORN;
            fld!(owner(self_), CH_FLAGS, u32) &= !CF_HIDDEN;
        }
    }

    /// Every frame: the rebirth at 0 HP (once), a forced stage, else by HP (below 30 % or reborn stage 3, below 66 %
    /// stage 2 once the level script answered the dismount request).
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_check_stage(self_: *mut ai_state) {
        count(C_CHECK_STAGE);
        let gb = g();
        let c = owner(self_);
        let hp = fld!(c, CH_HP, f32);
        let frac = hp / rs_cb_px_get_max_stat(c, 0) as f32;
        let f = (*gb).flags as u8 as u32;
        if fld!(owner(self_), CH_HP, f32) <= 0.0 && f & PHOENIX_F_REBORN == 0 {
            if f & PHOENIX_F_REBIRTH == 0 {
                fld!(self_, AI_EMERGE_MOVE, i32) = -1;
            }
            rs_phoenix_stage_transition_move(self_);
            return;
        }
        if (*gb).target_stage != 0 {
            if (*gb).stage == (*gb).target_stage {
                return;
            }
            match (*gb).target_stage {
                3 => {
                    rs_phoenix_setup_anims_wrapper(owner(self_));
                    (*gb).stage = 3;
                }
                2 => {
                    rs_phoenix_setup_anims(owner(self_));
                    (*gb).stage = 2;
                }
                1 => {
                    rs_phoenix_set_stage1_anims(owner(self_));
                    (*gb).stage = 1;
                }
                _ => (*gb).target_stage = 0,
            }
            return;
        }
        if frac < 0.3 || f & PHOENIX_F_REBORN != 0 {
            if (*gb).stage != 3 {
                rs_phoenix_setup_anims_wrapper(owner(self_));
                (*gb).stage = 3;
            }
            return;
        }
        if frac < 0.66 {
            if (*gb).stage == 2 {
                return;
            }
            if (*gb).dismount_stage_reached == 0 {
                (*gb).dismount_stage_reached = 1;
                (*gb).stage_trigger = 0;
                return;
            }
            if (*gb).stage_trigger != 0 {
                rs_phoenix_setup_anims(owner(self_));
                (*gb).stage = 2;
            }
            return;
        }
        if (*gb).stage != 1 {
            rs_phoenix_set_stage1_anims(owner(self_));
            (*gb).stage = 1;
        }
    }

    // ---- The boss_ai.cpp hooks -------------------------------------------------------------------------------------------

    /// The three ranged moves report their range.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_get_attack_range(_c: *mut Character, out: *mut f32) -> bool {
        count(C_ATTACK_RANGE);
        let a = (*g()).cur_attack;
        if a == phoenix_move_s1_0 || a == phoenix_move_s2_0 || a == phoenix_move_s3_0 {
            *out = (*a).range_max;
            return true;
        }
        false
    }

    /// The attack's spell (the ground strike at the dive point).
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_cast_special(c: *mut Character, _anim: i32) -> bool {
        count(C_CAST_SPECIAL);
        let gb = g();
        if (*(*gb).cur_attack).spell == -1 {
            return false;
        }
        if (*(*gb).cur_attack).spell == SPELL_PHOENIX_GROUND {
            fld!(c, CH_AI + AI_CAST_POINT, vector3) = (*gb).dive_point;
        }
        rs_cb_px_perform_spell_cast(c, (*(*gb).cur_attack).spell, false);
        true
    }

    /// 0x1a fires the missile of the effect the move started, 0x1d places the ground effect facing the cast point,
    /// 0x1e (FIXED_BUILD G215, the form the 64-bit build compiles) hits and knocks down each party member within the
    /// spell's distance of the boss.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_special_strike(boss: *mut Character, target: *mut Character) {
        count(C_SPECIAL_STRIKE);
        let gb = g();
        if (*gb).cur_attack.is_null() {
            return;
        }
        match (*(*gb).cur_attack).spell {
            SPELL_PHOENIX_BLAST => {
                let d = fld!(addr_of_mut!(spells), SPELL_PHOENIX_BLAST as usize * SPELL_SIZE + SPELL_DISTANCE, f32);
                let r2 = d * d;
                let head = party_head();
                let mut p = fld!(head, PL_NEXT, *mut u8);
                while p != head {
                    let c = rs_cb_px_living_from_handle(fld!(p, PL_HANDLE, i32));
                    if !c.is_null() {
                        let cp = *ch_pos(c);
                        let bp = *ch_pos(boss);
                        if maths::in_blast([cp.x - bp.x, cp.y - bp.y, cp.z - bp.z], r2) {
                            rs_cb_px_fx_create_spell_effect_facing(SPELL_PHOENIX_BLAST, fld!(boss, CH_HANDLE, i32),
                                                                   fld!(c, CH_HANDLE, i32));
                            rs_cb_px_get_hit_by_spell(c, SPELL_PHOENIX_BLAST, fld!(boss, CH_HANDLE, i32));
                            rs_cb_px_ai_knock_down(ch_ai(c), maths::knock_ms(rs_cb_px_frand_range(5.0, 10.0)));
                        }
                    }
                    p = fld!(p, PL_NEXT, *mut u8);
                }
            }
            SPELL_PHOENIX_GROUND => {
                let cast = fld!(boss, CH_AI + AI_CAST_POINT, vector3);
                let bp = *ch_pos(boss);
                let mut dir = vector3 { x: cast.x - bp.x, y: 0.0, z: cast.z - bp.z };
                rs_cb_px_normalize(&mut dir);
                let mut m = matrix::default();
                rs_cb_px_set_from_forward_up(&mut m, &dir, &(*ch_orient(boss)).uvec);
                (*gb).ground_effect = rs_cb_px_spell_place_ground_effect(
                    (*(*gb).cur_attack).spell, fld!(boss, CH_HANDLE, i32),
                    (boss as *mut u8).add(CH_AI + AI_CAST_POINT) as *const vector3, fld!(boss, CH_AI + AI_CAST_ARG, i32), &m);
            }
            SPELL_PHOENIX_MISSILE => {
                let mut fx = -1;
                let head = addr_of_mut!(fx_active_list);
                let mut e = fld!(head, FX_NEXT, *mut u8);
                while e != head {
                    if fld!(e, FX_OWNER, i32) == fld!(boss, CH_HANDLE, i32) && fld!(e, FX_SOURCE, i32) == fld!(boss, CH_CUR_ANIM, i32) {
                        fx = fld!(e, FX_HANDLE, i32);
                        break;
                    }
                    e = fld!(e, FX_NEXT, *mut u8);
                }
                rs_cb_px_spell_fire_missile(SPELL_PHOENIX_MISSILE, fx, boss, target);
            }
            _ => {}
        }
    }

    /// The ranged move (type 0) of the stage: id 4 mounted, else 2.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_select_ranged_move(c: *mut Character) -> *mut u8 {
        count(C_SELECT_RANGED);
        let id = if (*g()).stage == 1 { 4 } else { 2 };
        rs_cb_px_charinfo_find_move(ch_info(c), 0, id, true)
    }

    /// The mount's stand / walk / run entries of a locomotion blend set become slots 3 or 0 (rider ready or not), 4,
    /// 5, with their weights. The index runs to the set's count, unbounded, as in the C++.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_anim_remap_in(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_IN);
        let mount = rs_cb_px_get_mount(c);
        if mount.is_null() {
            return;
        }
        let mut ready: u32 = 0;
        let r = rs_cb_px_get_rider(mount);
        if !r.is_null() {
            ready = fld!(r, CH_FLAGS, u32) & CF_COMBAT_READY;
        }
        let gb = g();
        let slot = addr_of_mut!((*gb).remap_slot) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        let set_anim = anims.add(1);
        let set_weight = anims.add(3) as *mut f32;
        (*gb).anim_remap_count = *anims;
        let mut i: isize = 0;
        while (i as i32) < *anims {
            let a = *set_anim.offset(i);
            if a == fld!(mount, CH_ANIM_STAND, i32) {
                *slot.offset(i) = if ready != 0 { 3 } else { 0 };
                *weight.offset(i) = *set_weight.offset(i);
            } else if a == fld!(mount, CH_ANIM_WALK, i32) {
                *slot.offset(i) = 4;
                *weight.offset(i) = *set_weight.offset(i);
            } else if a == fld!(mount, CH_ANIM_RUN, i32) {
                *slot.offset(i) = 5;
                *weight.offset(i) = *set_weight.offset(i);
            }
            i += 1;
        }
    }

    /// The slots get the character's own loco anims (D7701), with the saved weights.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_anim_remap_out(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_OUT);
        let mount = rs_cb_px_get_mount(c);
        if mount.is_null() {
            return;
        }
        let gb = g();
        let slot = addr_of_mut!((*gb).remap_slot) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        let loco = (c as *mut u8).add(CH_LOCO_ANIMS) as *mut i32;
        let set_anim = anims.add(1);
        let set_weight = anims.add(3) as *mut f32;
        let mut i: isize = 0;
        while (i as i32) < (*gb).anim_remap_count {
            *set_anim.offset(i) = *loco.offset(*slot.offset(i) as isize);
            *set_weight.offset(i) = *weight.offset(i);
            i += 1;
        }
    }

    /// boss_set_foot_anims: stage 3 (the ready_hurt lookup's result is overwritten before use, as in the binary).
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_set_foot_anims(c: *mut Character) {
        count(C_FOOT_ANIMS);
        let gb = g();
        (*gb).has_rider = 0;
        let anim = rs_cb_px_charinfo_find_anim(ch_info(c), cstr!("ready"));
        if anim != -1 {
            fld!(c, CH_ANIM_STAND, i32) = anim;
            fld!(c, CH_ANIM_READY, i32) = anim;
            fld!(c, CH_ANIM_STAND_HURT, i32) = anim;
            fld!(c, CH_ANIM_READY_HURT, i32) = anim;
        }
        rs_cb_px_charinfo_find_anim(ch_info(c), cstr!("ready_hurt"));
        set_walk_run(c, cstr!("walk"), cstr!("run"));
        fld!(c, CH_ANIM_TRIPPED, i32) = rs_cb_px_charinfo_find_anim(ch_info(c), cstr!("tripped_liedown"));
        rs_cb_px_clear_state_anims(c);
        rs_cb_px_clear_action_anims(c);
        rs_cb_px_update_locomotion_anim(c);
        (*gb).stage = 3;
        (*gb).target_stage = 3;
    }

    /// boss_script_hook_stub case 0x58: empty (folded into empty_function in Sum.exe).
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_script_hook(_c: *mut Character) {
        count(C_SCRIPT_HOOK);
    }

    /// The rider dismount (folded into boss_dismount in Sum.exe).
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_dismount(c: *mut Character) {
        count(C_DISMOUNT);
        let m = rs_cb_px_get_mount(c);
        if m.is_null() {
            return;
        }
        unlink_pair(c, m);
    }

    /// boss_set_ride_anims: stage 1 on the mount.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_set_ride_anims(c: *mut Character) {
        count(C_RIDE_ANIMS);
        let gb = g();
        (*gb).saved_move = fld!(c, CH_ANIM_TRIPPED, i32);
        fld!(c, CH_ANIM_TRIPPED, i32) = -1;
        set_loco(c, cstr!("stage1_stand"), cstr!("stage1_walk"), cstr!("stage1_run"));
        rs_cb_px_boss_ensure_mount(c);
        (*gb).target_stage = 1;
        (*gb).stage = 1;
        rs_cb_px_clear_state_anims(c);
        rs_cb_px_clear_action_anims(c);
        rs_cb_px_update_locomotion_anim(c);
        (*gb).has_rider = 1;
    }

    /// cmd_phoenix_solo and the level scripts: off the mount, stage 3, combat on.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_set_solo(rider: *mut Character) {
        count(C_SET_SOLO);
        rs_cb_px_rider_unlink_mount(rider);
        fld!(rider, CH_FLAGS, u32) |= CF_COMBAT_READY;
        rs_phoenix_setup_anims_wrapper(rider);
        rs_cb_px_process_anim(rider, 0.0);
        rs_cb_px_find_ground(rider);
        let gb = g();
        (*gb).combat = 1;
        (*gb).stage = 3;
        (*gb).target_stage = 3;
    }

    /// boss_target_filter_dispatch: an edge distance above 2.5 marks the candidate far.
    #[no_mangle]
    pub unsafe extern "C" fn rs_phoenix_evaluate_target(_boss: *mut Character, t: *mut boss_target) {
        count(C_EVALUATE_TARGET);
        if !(*t).character.is_null() && (*t).dist > 2.5 {
            (*t).flags |= PHOENIX_TF_FAR;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn timeout_product_in_f64() {
        assert_eq!(random_timeout(5000, 10000, 0.0), 5000);
        assert_eq!(cvtt(f64::NAN), i32::MIN);
        // a frand() value k / 32768 where the f32 product would round across an integer and the f64 one does not
        let found = (0..32768u32).any(|k| {
            let f = k as f32 / 32768.0;
            random_timeout(0, 30000, f) != (f * 30000.0f32) as i32
        });
        assert!(found, "the f32 product never differs: the test does not see the evaluation width");
    }

    #[test]
    fn ranged_repeat_in_f64() {
        // 0.3f widened is 0.30000001192092896; a roll equal to 0.3f passes at count 0 (0.3f < 0.3f in f32 would not).
        assert!(!ranged_repeat(0.3, 0));
        assert!(ranged_repeat(0.29999998, 0));
        // some count where a roll decides differently against the f32 quotient than against the f64 one
        let found = (1..64).any(|rc| {
            let q32 = 0.3f32 / (rc as f32 * 0.25 + 1.0);
            let below = f32::from_bits(q32.to_bits() - 1);
            let above = f32::from_bits(q32.to_bits() + 1);
            [below, q32, above].iter().any(|&r| ranged_repeat(r, rc) != (r < q32))
        });
        assert!(found, "the f32 quotient never differs: the test does not see the evaluation width");
    }

    #[test]
    fn weights_in_f64() {
        // threat_sum -= t0 + t1: the sum in f64, then one rounding (an f32 sum first would round twice)
        let (a, b) = (1.0e8f32, 3.0f32);
        let wide = threat_sub(0.0, a, b);
        assert_eq!(wide, (-(a as f64 + b as f64)) as f32);
        let base = base_weight(-10.0);
        assert_eq!(base, ((-10.0f32 as f64) * (0.1f32 as f64) + 2.0) as f32);
        // t0 * 3 + t1 in f64: 16777217 is not a float, the sum keeps it until the final rounding
        let w = own_weight(0.0, 5592405.5, 0.5);
        assert_eq!(w, (0.0 - (5592405.5f64 * 3.0 + 0.5)) as f32);
        let found = (1..20000).any(|i| {
            let t0 = i as f32 * 0.37;
            let t1 = i as f32 * 0.011;
            own_weight(2.0, t0, t1) != 2.0 - (t0 * 3.0 + t1)
        });
        assert!(found, "the f32 form never differs: the test does not see the evaluation width");
    }

    #[test]
    fn blast_distance_in_f64() {
        assert!(in_blast([1.0, 0.0, 0.0], 1.0000001));
        assert!(!in_blast([1.0, 0.0, 0.0], 1.0));
        assert!(!in_blast([f32::NAN, 0.0, 0.0], 100.0));
        assert_eq!(knock_ms(7.5), 7500);
        assert_eq!(knock_ms(9.9999995), 9999);
        assert_eq!(repos_scale(0.5, 5.0, 15.0), 17.5);
    }

    /// G214: the pair and the first point of a run beside the north wall of rand-hills01 (r18-fights.md): the second point is as far from the
    /// middle, on the other side, at the same height.
    #[test]
    fn other_side_of_the_pair() {
        let (mid, dir) = ([-5.5676355f32, 6.139236, -9.408025], [-0.09543681f32, 0.0, -0.9954355]);
        let first: [f32; 3] = core::array::from_fn(|i| mid[i] + dir[i] * 4.5);
        let second: [f32; 3] = core::array::from_fn(|i| other_side(mid[i], dir[i]));
        for i in 0..3 {
            assert!((first[i] + second[i] - 2.0 * mid[i]).abs() < 1e-5);
        }
        assert_eq!(second[1], mid[1]);
        assert!((second[0] + 5.1382).abs() < 1e-3 && (second[2] + 4.9286).abs() < 1e-3);
    }
}
