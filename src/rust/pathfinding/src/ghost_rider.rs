//! Round 1 of the parallel Rust port (2026-12-13): the Ghost (Undead) Rider unit of Sum.exe
//! (game/unnamed_ghost_rider_0x4b9e70.cpp, 0x4b9e70-0x4bbe77): the boss's AI (stages, target and move choice,
//! wandering, the minion summons), its animation sets, the mount handling and the four console commands.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`). The few float expressions of more than one operation are evaluated in f64 and
//! rounded where the C++ rounds, as read in the clang x64 object (2026-12-13):
//! - the two timer helpers: `(double)frand() * (double)(max - min)`, truncated with cvttsd2si;
//! - ghost_find_floor_below: `hit.t * ray.dir.y + start.y` in f64, rounded to f32 at the store, compared in f32;
//! - ghost_wander_start: the inline `len_sq` of `d` (y cleared) is compared in f64, unrounded, against 49.0;
//! - ghost_point_in_attack_cone: the dot product in f64, compared unrounded against the widened cos_max_angle.
//! Everything else is one f32 operation per stored value (the vector operators round each component).
//!
//! All data stays C++'s: the fight state `ghost` (one object, D6511), the nine move pointers, `ghost_mount`,
//! `ghost_loaded`, the characters. Character, ai_state, living_combat, char_info and character_instance are read
//! through byte offsets (the same numbers are static_asserts in src/decomp/include/engine/rust/ghost_rider_rust.h);
//! `ghost_boss` and the small boss records are `#[repr(C)]` mirrors with compile-time asserts. Every call out of the
//! unit goes through an `extern "C"` shim `rs_cb_gr_*` (src/decomp/modern/rust_ghost_rider.cpp); calls between the
//! unit's own functions are plain Rust calls. The eight ai_state members take the ai_state as `self_`.
//!
//! The order of the calls that draw random numbers (frand, frand_range, random_direction, SetRandomTimeout,
//! boss_target_list_pick, living_combat_test_defense) and of the short-circuit tests around them is the C++'s: the
//! lead's test is a frame-by-frame state trace against the C++ build (docs/future/repeatable-runs.md).
//!
//! Every export counts its calls in `rs_ghost_rider_counters` (one slot per function, address order).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals
//! and shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    /// x86 cvttsd2si: truncation, i32::MIN when out of range or NaN (Rust's `as` saturates instead). The shared
    /// helper (glue.rs) since 2026-12-13.
    pub use crate::glue::cvtt;
    /// ghost_timer_set_random / ghost_timer2_set_random: `min + (int)(frand() * (max - min))` (the product in f64).
    #[inline]
    pub fn random_timeout(min_ms: i32, max_ms: i32, frand: f32) -> i32 {
        min_ms.wrapping_add(cvtt(frand as f64 * max_ms.wrapping_sub(min_ms) as f64))
    }
    /// ghost_find_floor_below: the hit height `t * dir_y + start_y`, f64 then rounded to f32.
    #[inline]
    pub fn hit_height(t: f32, dir_y: f32, start_y: f32) -> f32 {
        (t as f64 * dir_y as f64 + start_y as f64) as f32
    }
    /// ghost_wander_start: `d.len_sq() > 49.0f` with d.y = 0, inline: (x*x + 0*0) + z*z in f64, unrounded.
    #[inline]
    pub fn far_enough(dx: f32, dz: f32) -> bool {
        let l = (dx as f64 * dx as f64 + 0.0) + dz as f64 * dz as f64;
        l > 49.0
    }
    /// ghost_point_in_attack_cone's angle test: false when `dot < cos` (f64, unrounded); NaN passes.
    #[inline]
    pub fn in_angle(d: [f32; 3], dir: [f32; 3], cos_max_angle: f32) -> bool {
        let dot = d[0] as f64 * dir[0] as f64 + d[1] as f64 * dir[1] as f64 + d[2] as f64 * dir[2] as f64;
        !(dot < cos_max_angle as f64)
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::c_char;
    use core::mem::{offset_of, size_of, zeroed};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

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
    pub struct boss_offense_point {
        pub tag: i32,
        pub dir: vector3,
        pub pos: vector3,
    }
    #[repr(C)]
    pub struct loco_blend_set {
        pub count: i32,
        pub anim: [i32; 2],
        pub weight: [f32; 2],
    }
    #[repr(C)]
    pub struct ghost_boss {
        pub stage: i32,
        pub target_stage: i32,
        pub dismount_requested: bool,
        pub dismount_done: bool,
        pub combat_enabled: bool,
        pub mounted: bool,
        pub _unk00c: i32,
        pub remap_count: i32,
        pub remap_kind: [i32; 2],
        pub remap_weight: [f32; 2],
        pub num_offense_points: i32,
        pub offense_points: [boss_offense_point; 10],
        pub attacks: [[boss_attack; 10]; 3],
        pub cur_move: *mut boss_attack,
        pub pending_submode: i32,
        pub _unk508: i32,
        pub threat: [boss_threat; 5],
        pub target: i32,
        pub target_timer: GameTimer,
        pub think_timer: GameTimer,
        pub wander_timer: GameTimer,
        pub fear_timer: GameTimer,
        pub summon_timer: GameTimer,
        pub saved_trip_anim: i32,
        pub bone_servants: [i32; 2],
        pub bone_mages: [i32; 2],
        pub undead: [i32; 2],
        pub minions_raised: i32,
        pub summon_minion: i32,
        pub summon_pos: vector3,
        pub num_hits: i32,
        pub hits: [i32; 12],
    }
    /// lobj_ray (0x4c bytes): the constructor clears min_radius; the rest is set before each cast.
    #[repr(C)]
    pub struct lobj_ray {
        pub start: vector3,
        pub dir: vector3,
        pub _unk18: f32,
        pub flags: i32,
        pub require_flags: u32,
        pub exclude_flags: u32,
        pub _unk28: i32,
        pub _unk2c: u32,
        pub min_radius: f32,
        pub local_start: vector3,
        pub local_dir: vector3,
    }
    #[repr(C)]
    pub struct lobj_hit {
        pub num_hits: i32,
        pub t: f32,
        pub pos: vector3,
        pub normal: vector3,
        pub _unk20: i32,
        pub face: i32,
        pub _unk28: i32,
    }

    // The same numbers as engine/rust/ghost_rider_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 0x24 && offset_of!(matrix, uvec) == 0xc);
        assert!(size_of::<boss_attack>() == 0x20 && size_of::<boss_threat>() == 0x18 && size_of::<boss_offense_point>() == 0x1c);
        assert!(size_of::<boss_target>() == 0x18 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<loco_blend_set>() == 0x14 && size_of::<GameTimer>() == 4);
        assert!(size_of::<ghost_boss>() == 0x608 && offset_of!(ghost_boss, offense_points) == 0x28);
        assert!(offset_of!(ghost_boss, attacks) == 0x140 && offset_of!(ghost_boss, cur_move) == 0x500);
        assert!(offset_of!(ghost_boss, threat) == 0x510 && offset_of!(ghost_boss, target) == 0x588);
        assert!(offset_of!(ghost_boss, target_timer) == 0x58c && offset_of!(ghost_boss, summon_timer) == 0x59c);
        assert!(offset_of!(ghost_boss, bone_servants) == 0x5a4 && offset_of!(ghost_boss, summon_pos) == 0x5c4);
        assert!(offset_of!(ghost_boss, hits) == 0x5d4);
        assert!(size_of::<lobj_ray>() == 0x4c && offset_of!(lobj_ray, min_radius) == 0x30 && offset_of!(lobj_ray, require_flags) == 0x20);
        assert!(size_of::<lobj_hit>() == 0x2c && offset_of!(lobj_hit, t) == 4);
    };

    // Character (obj base included), 64-bit offsets.
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_ORIENT: usize = 0x48;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_COMBAT: usize = 0x5a8;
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
    const CH_MOUNT_LINK: usize = 0x74c;
    const CH_MOUNT_FLAGS: usize = 0x750;
    const CH_INFO: usize = 0x788;
    const CH_NUM_ATTACHMENTS: usize = 0x798;
    const CH_ATT0_SLOT: usize = 0x79c;
    const CH_ATT0_ITEM_TYPE: usize = 0x7a0;
    // ai_state, living_combat, ai_group, char_info.
    const AI_SUBMODE: usize = 4;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TARGET: usize = 0x68;
    const AI_GROUP: usize = 0x1c8;
    const CB_TARGET: usize = 8;
    const CB_STATE: usize = 0x20;
    const GRP_COUNT: usize = 0;
    const GRP_MEMBERS: usize = 4;
    const CI_SPECIES: usize = 0x20;
    const CI_SIZE: usize = 0xe4;
    const CI_DEFAULT_WEAPON0: usize = 0x16e;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const COMBAT_IDLE: i32 = 0;
    const STATUS_PARALYZE: i32 = 10;
    const STATUS_SILENCE: i32 = 1;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_MOUNT_TRAVEL: i32 = 11;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_RANGED_COMBAT: i32 = 0x10;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_GET_FAR: i32 = 0x17;
    const AIS_SAFETY: i32 = 0x20;
    const SPECIES_GHOST_RIDER: i32 = 0x5a;
    const SPECIES_BONE_SERVANT: i32 = 0x43;
    const SPECIES_BONE_MAGE: i32 = 0x45;
    const SPECIES_UNDEAD: i32 = 0x9c;
    const SPELL_GHOST_PARALYZING_FEAR: i32 = 0x50;
    const SPELL_GHOST_SUMMON_BONE_SERVANT: i32 = 0x51;
    const SPELL_GHOST_SUMMON_BONE_MAGE: i32 = 0x52;
    const SPELL_GHOST_SUMMON_UNDEAD: i32 = 0x53;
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
    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    fn add3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        static mut ghost: ghost_boss;
        static mut ghost_move_1_0: *mut boss_attack;
        static mut ghost_move_1_1: *mut boss_attack;
        static mut ghost_move_1_2: *mut boss_attack;
        static mut ghost_move_2_0: *mut boss_attack;
        static mut ghost_move_2_1: *mut boss_attack;
        static mut ghost_move_2_2: *mut boss_attack;
        static mut ghost_move_3_0: *mut boss_attack;
        static mut ghost_move_3_1: *mut boss_attack;
        static mut ghost_move_3_2: *mut boss_attack;
        static mut ghost_mount: *mut Character;
        static mut ghost_loaded: bool;
        static mut living_list: u8; // a Character (the list's sentinel): only its address is used
        static mut cur_character: *mut Character;
        static mut arg_type: u32;
        static mut command_argument_int: i32;

        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;

        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_living_from_handle")] fn rs_cb_gr_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_obj_from_handle")] fn rs_cb_gr_obj_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_motion_get_mount")] fn rs_cb_gr_get_mount(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_motion_get_rider")] fn rs_cb_gr_get_rider(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_harm_has_status")] fn rs_cb_gr_has_status(c: *mut Character, id: i32) -> bool;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_motion_get_current_move")] fn rs_cb_gr_get_current_move(c: *mut Character) -> *mut u8;
        fn rs_cb_gr_combat_is_busy(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_motion_set_ai_active")] fn rs_cb_gr_set_ai_active(c: *mut Character, on: i32);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_harm_perform_spell_cast")] fn rs_cb_gr_perform_spell_cast(c: *mut Character, spell: i32, arg: bool) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_object_life_process_anim")] fn rs_cb_gr_process_anim(c: *mut Character, frametime: f32);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_motion_find_ground")] fn rs_cb_gr_find_ground(c: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_motion_update_locomotion_anim")] fn rs_cb_gr_update_locomotion_anim(c: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_gr_get_max_stat(c: *mut Character, stat: i32) -> i32;
        fn rs_cb_gr_clear_state_anims(c: *mut Character);
        fn rs_cb_gr_clear_action_anims(c: *mut Character);
        fn rs_cb_gr_get_set_time(c: *mut Character, t: *mut f32, set: bool);
        fn rs_cb_gr_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        fn rs_cb_gr_bone_world_transform(c: *mut Character, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3,
                                         out_orient: *mut matrix, out_pos: *mut vector3);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_vq_v3_normalize_safe_length")] fn rs_cb_gr_normalize_safe_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_vq_v3_random_direction")] fn rs_cb_gr_random_direction(v: *mut vector3);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_vq_distance")] fn rs_cb_gr_distance(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_engine_misc_frand")] fn rs_cb_gr_frand() -> f32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_engine_misc_frand_range")] fn rs_cb_gr_frand_range(lo: f32, hi: f32) -> f32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_characterinfo_charinfo_find_anim")] fn rs_cb_gr_charinfo_find_anim(info: *mut u8, name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_characterinfo_charinfo_find_by_species")] fn rs_cb_gr_charinfo_find_by_species(species: i32) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_characterinfo_offense_point_name")] fn rs_cb_gr_offense_point_name(i: i32) -> *const c_char;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_boss_ensure_mount")] fn rs_cb_gr_boss_ensure_mount(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_boss_release_mount")] fn rs_cb_gr_boss_release_mount(c: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_boss_rider_random_sound")] fn rs_cb_gr_boss_rider_random_sound(pos: *mut vector3);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_tables_game_frame_boss_ai_parse_table")] fn rs_cb_gr_boss_ai_parse_table(name: *const c_char, stages: i32, table: *mut [boss_attack; 10], n: i32);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_boss_target_list_build")] fn rs_cb_gr_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_boss_target_list_pick")] fn rs_cb_gr_boss_target_list_pick(list: *mut boss_target, count: i32, table: *mut boss_threat, cur: i32,
                                          exclude_cur: bool, mask: u32) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_evil_joseph_boss_resurrect_full")] fn rs_cb_gr_boss_resurrect_full(c: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_rider_unlink_mount")] fn rs_cb_gr_rider_unlink_mount(c: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_living_entity_create")] fn rs_cb_gr_living_entity_create(kind: i32, info: i32, pos: *const vector3, orient: *const matrix, a: bool,
                                         layer: i32, level: i32, unused: i32, placed: bool) -> *mut Character;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_item_create_weapon")] fn rs_cb_gr_item_create_weapon(kind: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_character_equip_item")] fn rs_cb_gr_character_equip_item(old1: *mut *mut u8, old2: *mut *mut u8, c: *mut Character, slot: i32, item: *mut u8);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_item_free")] fn rs_cb_gr_item_free(item: *mut u8);
        fn rs_cb_gr_level_filename() -> *const c_char;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_object_life_spell_cast_execute")] fn rs_cb_gr_spell_cast_execute(caster: *mut Character, spell: i32, target: i32, pos: *mut vector3, layer: i32,
                                       a: i32, source_type: i32, b: i32);
        fn rs_cb_gr_test_defense(c: *mut Character, t: *mut Character) -> bool;
        fn rs_cb_gr_resolve_hit_vs(c: *mut Character, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_pf_point_is_navigable")] fn rs_cb_gr_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool;
        fn rs_cb_gr_layer_ground(layer: i32) -> *mut u8;
        fn rs_cb_gr_layer_list_count(list: *mut u8) -> i32;
        fn rs_cb_gr_layer_list_index(list: *mut u8, i: i32) -> i32;
        fn rs_cb_gr_num_lobjs() -> i32;
        fn rs_cb_gr_lobj_layer_n(i: i32, n: i32) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_game_misc_lobj_raycast")] fn rs_cb_gr_lobj_raycast(index: i32, ray: *mut lobj_ray, hit: *mut lobj_hit, clear: bool);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_gr_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn rs_cb_gr_timer_set_random(t: *mut GameTimer, min_ms: i32, max_ms: i32);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_mem_time_gt_invalidate")] fn rs_cb_gr_timer_invalidate(t: *mut GameTimer);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_gr_timer_elapsed(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ai_enter_combat")] fn rs_cb_gr_ai_enter_combat(s: *mut ai_state);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ai_set_mode")] fn rs_cb_gr_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_am_follow_path")] fn rs_cb_gr_ai_follow_path(s: *mut ai_state, speed: f32) -> bool;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ai_go_idle")] fn rs_cb_gr_ai_go_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ac_combat_approach")] fn rs_cb_gr_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ac_combat_melee_attack")] fn rs_cb_gr_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ac_combat_close_in")] fn rs_cb_gr_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ac_combat_ranged_attack")] fn rs_cb_gr_ai_combat_ranged_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ai_count_attackers")] fn rs_cb_gr_ai_count_attackers(s: *mut ai_state) -> i32;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_ai_path_find_new")] fn rs_cb_gr_ai_path_find_new(s: *mut ai_state, from: *mut vector3, from_layer: i32, to: *mut vector3, to_layer: i32,
                                     size: i32, cost_bias: f32) -> *mut u8;
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_console_saves_process_command")] fn rs_cb_gr_process_command(types: i32);
        #[cfg_attr(feature = "retired_ghost_rider", link_name = "rs_engine_misc_print_to_console")] fn rs_cb_gr_print_to_console(text: *const c_char, flags: i32);
    }

    unsafe fn g() -> *mut ghost_boss {
        addr_of_mut!(ghost)
    }
    unsafe fn living_list_head() -> *mut Character {
        addr_of_mut!(living_list) as *mut Character
    }
    unsafe fn level_is(name: *const c_char) -> bool {
        _stricmp(rs_cb_gr_level_filename(), name) == 0
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    pub const C_CMD_STAGE: usize = 0;
    pub const C_CMD_UNLINK: usize = 1;
    pub const C_CMD_COMBAT: usize = 2;
    pub const C_FIND_RIDER: usize = 3;
    pub const C_CMD_SOLO: usize = 4;
    pub const C_FLOOR_BELOW: usize = 5;
    pub const C_BOSS_LOAD: usize = 6;
    pub const C_TIMER_SET_RANDOM: usize = 7;
    pub const C_STAGE1_ANIMS: usize = 8;
    pub const C_ANIMS_UNMOUNTED: usize = 9;
    pub const C_SETUP_ANIMS: usize = 10;
    pub const C_INIT_MOVE_PTRS: usize = 11;
    pub const C_UNLOAD: usize = 12;
    pub const C_SCRIPT_HOOK: usize = 13;
    pub const C_SEAT_RIDER: usize = 14;
    pub const C_AI_IDLE: usize = 15;
    pub const C_WANDER_UPDATE: usize = 16;
    pub const C_WANDER_START: usize = 17;
    pub const C_CHOOSE_ATTACK: usize = 18;
    pub const C_TIMER2_SET_RANDOM: usize = 19;
    pub const C_UPDATE_ATTACK_POINTS: usize = 20;
    pub const C_CHOOSE_MOVE_TARGET: usize = 21;
    pub const C_AI_FRAME: usize = 22;
    pub const C_UPDATE_STAGE: usize = 23;
    pub const C_REMAP_IN: usize = 24;
    pub const C_REMAP_OUT: usize = 25;
    pub const C_FOOT_ANIMS: usize = 26;
    pub const C_DISMOUNT: usize = 27;
    pub const C_RIDE_ANIMS: usize = 28;
    pub const C_CAST_SPECIAL: usize = 29;
    pub const C_FIRE_ATTACK: usize = 30;
    pub const C_TARGET_FLAGS: usize = 31;
    pub const C_IS_OWN_MOVE: usize = 32;
    pub const C_ATTACK_TEST: usize = 33;
    pub const C_IN_ATTACK_CONE: usize = 34;
    pub const C_RESOLVE_HIT: usize = 35;
    pub const C_REVIVE_MINIONS: usize = 36;
    pub const C_SET_SOLO: usize = 37;
    pub const C_MINIONS_DEACTIVATE: usize = 38;
    pub const C_COUNT: usize = 39;

    // 16-byte aligned: clang assumes an extern array of 16 bytes or more is, and sums it with movdqa (a crash on 2026-12-13).
    rs_counters!(rs_ghost_rider_counters, GrCounters, C_COUNT);

    // ---- The console commands ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_ghost_stage() {
        count(C_CMD_STAGE);
        rs_cb_gr_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 && command_argument_int >= 0 && command_argument_int <= 3 {
            (*g()).target_stage = command_argument_int;
        }
    }

    /// Unlinks rider and mount (both sides' link fields), as ghost_dismount without the attachment slot.
    unsafe fn unlink_pair(rider: *mut Character, mount: *mut Character) {
        fld!(mount, CH_MOUNT_FLAGS, u32) = 0;
        fld!(mount, CH_MOUNT_LINK, i32) = -1;
        fld!(mount, CH_AI + AI_TARGET, i32) = -1;
        fld!(mount, CH_FLAGS, u32) &= !0x20;
        fld!(rider, CH_MOUNT_FLAGS, u32) = 0;
        fld!(rider, CH_MOUNT_LINK, i32) = -1;
        fld!(rider, CH_FLAGS, u32) |= CF_COMBAT_READY;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_ghost_unlink() {
        count(C_CMD_UNLINK);
        let head = living_list_head();
        let mut rider: *mut Character = null_mut();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if fld!(ch_info(c), CI_SPECIES, i32) == SPECIES_GHOST_RIDER {
                rider = c;
                break;
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        if !rider.is_null() {
            let mount = rs_cb_gr_get_mount(rider);
            if !mount.is_null() {
                unlink_pair(rider, mount);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_ghost_combat() {
        count(C_CMD_COMBAT);
        (*g()).combat_enabled = true;
        rs_cb_gr_print_to_console(cstr!("Setting ghost's ai state to combat\n"), 0);
    }

    /// The last living entity of species 0x5a, NULL when none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_find_rider() -> *mut Character {
        count(C_FIND_RIDER);
        let head = living_list_head();
        let mut rider: *mut Character = null_mut();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if fld!(ch_info(c), CI_SPECIES, i32) == SPECIES_GHOST_RIDER {
                rider = c;
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        rider
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_ghost_solo() {
        count(C_CMD_SOLO);
        let rider = rs_ghost_find_rider();
        if !rider.is_null() {
            rs_ghost_set_solo(rider);
        }
    }

    // ---- Load, timers, animation sets ----------------------------------------------------------------------------

    /// A 40-long ray down from 20 above the point against the level objects of the layer; the point moves to the
    /// highest hit above pos->y - 20.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_find_floor_below(_unused: *mut Character, layer: i32, pos: *mut vector3) {
        count(C_FLOOR_BELOW);
        let mut ray: lobj_ray = zeroed(); // the C++ local's constructor clears min_radius; the rest is set or unread
        ray.min_radius = 0.0;
        let mut hit: lobj_hit = zeroed();
        let mut best = (*pos).y - 20.0;
        let mut found = false;
        hit.num_hits = 0;
        let list = rs_cb_gr_layer_ground(layer);
        let count_ = if !list.is_null() { rs_cb_gr_layer_list_count(list) } else { rs_cb_gr_num_lobjs() };
        let mut i = 0;
        while i < count_ {
            let index;
            if !list.is_null() {
                index = rs_cb_gr_layer_list_index(list, i);
            } else {
                index = i;
                if rs_cb_gr_lobj_layer_n(i, 0) != layer && rs_cb_gr_lobj_layer_n(i, 1) != layer {
                    i += 1;
                    continue;
                }
            }
            let start = vector3 { x: (*pos).x, y: (*pos).y + 20.0, z: (*pos).z };
            ray.require_flags = 0;
            ray.exclude_flags = 0;
            ray.flags = 0;
            ray._unk18 = 0.0;
            ray.start = start;
            ray.dir = vector3 { x: 0.0, y: -40.0, z: 0.0 };
            rs_cb_gr_lobj_raycast(index, &mut ray, &mut hit, true);
            if hit.num_hits > 0 {
                let y = maths::hit_height(hit.t, ray.dir.y, start.y);
                if y > best {
                    best = y;
                    found = true;
                }
            }
            i += 1;
        }
        if found {
            (*pos).y = best;
        }
    }

    unsafe fn create_minions(o: *mut Character, info: i32, slots: *mut [i32; 2]) {
        for i in 0..2 {
            let pos = add3(*ch_pos(o), (*ch_orient(o)).fvec);
            let c = rs_cb_gr_living_entity_create(5, info, &pos, ch_orient(o), true, fld!(o, CH_LAYER, i32), 0, 0, false);
            if !c.is_null() {
                (*slots)[i] = fld!(c, CH_HANDLE, i32);
                rs_cb_gr_set_ai_active(c, 0);
                fld!(c, CH_FLAGS, u32) |= CF_HIDDEN;
            }
        }
    }

    /// Runs once per level (ghost_loaded): the stage by level, the offense points and the attack table, the timers,
    /// the weapon, the six hidden minions.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_rider_boss_load(self_: *mut ai_state) {
        count(C_BOSS_LOAD);
        let gb = g();
        let o = owner(self_);
        (*gb).dismount_requested = false;
        (*gb).dismount_done = false;
        if ghost_loaded {
            return;
        }
        ghost_loaded = true;
        if level_is(cstr!("Liangshan")) || level_is(cstr!("Jadetemple")) {
            (*gb).stage = 3;
            (*gb).target_stage = 3;
            rs_ghost_setup_anims_unmounted(o);
            (*gb).mounted = false;
        } else {
            (*gb).stage = 1;
            (*gb).target_stage = 0;
            rs_ghost_set_stage1_anims(o);
            (*gb).mounted = true;
        }
        (*gb).target = -1;
        for i in 0..BOSS_MAX_THREATS {
            (*gb).threat[i].handle = -1;
        }
        (*gb).num_offense_points = 0;
        for i in 0..10 {
            let name = rs_cb_gr_offense_point_name(i);
            let tag = rs_cb_gr_find_mesh_tag(o, name);
            if tag != -1 {
                let n = (*gb).num_offense_points as isize;
                (*(addr_of_mut!((*gb).offense_points) as *mut boss_offense_point).offset(n)).tag = tag;
                (*gb).num_offense_points += 1;
            }
        }
        rs_cb_gr_boss_ai_parse_table(cstr!("ghost_rider_boss.tbl"), 3, addr_of_mut!((*gb).attacks) as *mut [boss_attack; 10],
                                     (*gb).num_offense_points);
        rs_ghost_init_move_ptrs();
        rs_cb_gr_timer_set(addr_of_mut!((*gb).target_timer), 0);
        rs_cb_gr_timer_set(addr_of_mut!((*gb).summon_timer), 0);
        rs_cb_gr_timer_invalidate(addr_of_mut!((*gb).wander_timer));
        rs_cb_gr_timer_set(addr_of_mut!((*gb).fear_timer), 0);
        rs_ghost_timer_set_random(5000, 10000);
        if (*gb).stage == 1 {
            rs_ghost_seat_rider(self_);
        }

        let weapon = fld!(ch_info(o), CI_DEFAULT_WEAPON0, i16) as i32;
        let mut old_a: *mut u8 = null_mut();
        let mut old_b: *mut u8 = null_mut();
        let item = rs_cb_gr_item_create_weapon(weapon);
        rs_cb_gr_character_equip_item(&mut old_a, &mut old_b, o, 5, item);
        if !old_a.is_null() {
            rs_cb_gr_item_free(old_a);
        }
        if !old_b.is_null() {
            rs_cb_gr_item_free(old_b);
        }
        fld!(o, CH_ATT0_ITEM_TYPE, i32) = weapon;
        fld!(o, CH_ATT0_SLOT, i32) = 0x11;
        fld!(o, CH_NUM_ATTACHMENTS, i32) = 1;
        (*gb).minions_raised = 0;

        if level_is(cstr!("masad")) {
            return;
        }
        let info = rs_cb_gr_charinfo_find_by_species(SPECIES_BONE_SERVANT);
        create_minions(o, info, addr_of_mut!((*gb).bone_servants));
        if level_is(cstr!("jadetemple")) {
            for i in 0..2 {
                (*gb).bone_mages[i] = (*gb).bone_servants[i];
                (*gb).undead[i] = (*gb).bone_servants[i];
            }
        } else {
            let info = rs_cb_gr_charinfo_find_by_species(SPECIES_BONE_MAGE);
            create_minions(o, info, addr_of_mut!((*gb).bone_mages));
            let info = rs_cb_gr_charinfo_find_by_species(SPECIES_UNDEAD);
            create_minions(o, info, addr_of_mut!((*gb).undead));
        }
        ghost_mount = rs_cb_gr_get_mount(o);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_timer_set_random(min_ms: i32, max_ms: i32) {
        count(C_TIMER_SET_RANDOM);
        let f = rs_cb_gr_frand();
        rs_cb_gr_timer_set(addr_of_mut!((*g()).think_timer), maths::random_timeout(min_ms, max_ms, f));
    }

    /// The four locomotion groups of an anim set (stand / walk / run): each found anim fills the normal, ready and
    /// hurt slots of its group.
    unsafe fn set_loco(c: *mut Character, stand: *const c_char, walk: *const c_char, run: *const c_char) {
        let info = ch_info(c);
        let anim = rs_cb_gr_charinfo_find_anim(info, stand);
        if anim != -1 {
            fld!(c, CH_ANIM_STAND, i32) = anim;
            fld!(c, CH_ANIM_READY, i32) = anim;
            fld!(c, CH_ANIM_STAND_HURT, i32) = anim;
            fld!(c, CH_ANIM_READY_HURT, i32) = anim;
        }
        let anim = rs_cb_gr_charinfo_find_anim(info, walk);
        if anim != -1 {
            fld!(c, CH_ANIM_NORM_WALK, i32) = anim;
            fld!(c, CH_ANIM_WALK, i32) = anim;
            fld!(c, CH_ANIM_NORM_WALK_HURT, i32) = anim;
            fld!(c, CH_ANIM_WALK_HURT, i32) = anim;
        }
        let anim = rs_cb_gr_charinfo_find_anim(info, run);
        if anim != -1 {
            fld!(c, CH_ANIM_NORM_RUN, i32) = anim;
            fld!(c, CH_ANIM_RUN, i32) = anim;
            fld!(c, CH_ANIM_NORM_RUN_HURT, i32) = anim;
            fld!(c, CH_ANIM_RUN_HURT, i32) = anim;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_set_stage1_anims(c: *mut Character) {
        count(C_STAGE1_ANIMS);
        rs_cb_gr_boss_ensure_mount(c);
        (*g()).saved_trip_anim = fld!(c, CH_ANIM_TRIPPED, i32);
        fld!(c, CH_ANIM_TRIPPED, i32) = -1;
        set_loco(c, cstr!("stage1_stand"), cstr!("stage1_walk"), cstr!("stage1_run"));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_setup_anims_unmounted(c: *mut Character) {
        count(C_ANIMS_UNMOUNTED);
        rs_ghost_setup_anims(c);
        fld!(c, CH_ATT0_SLOT, i32) = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_setup_anims(c: *mut Character) {
        count(C_SETUP_ANIMS);
        set_loco(c, cstr!("stand"), cstr!("walk"), cstr!("run"));
        fld!(c, CH_ANIM_TRIPPED, i32) = rs_cb_gr_charinfo_find_anim(ch_info(c), cstr!("tripped_liedown"));
        rs_cb_gr_boss_release_mount(c);
        fld!(c, CH_ATT0_SLOT, i32) = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_init_move_ptrs() {
        count(C_INIT_MOVE_PTRS);
        let t = addr_of_mut!((*g()).attacks);
        ghost_move_1_0 = addr_of_mut!((*t)[0][0]);
        ghost_move_1_1 = addr_of_mut!((*t)[0][1]);
        ghost_move_1_2 = addr_of_mut!((*t)[0][2]);
        ghost_move_2_0 = addr_of_mut!((*t)[1][0]);
        ghost_move_2_1 = addr_of_mut!((*t)[1][1]);
        ghost_move_2_2 = addr_of_mut!((*t)[1][2]);
        ghost_move_3_0 = addr_of_mut!((*t)[2][0]);
        ghost_move_3_1 = addr_of_mut!((*t)[2][1]);
        ghost_move_3_2 = addr_of_mut!((*t)[2][2]);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_unload() {
        count(C_UNLOAD);
        ghost_loaded = false;
    }

    /// boss_script_hook_stub case 0x5a: empty (folded into empty_function 0x4f13e0 in Sum.exe).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_script_hook(_c: *mut Character) {
        count(C_SCRIPT_HOOK);
    }

    /// The rider sound at the load-time mount; while mounted the rider goes onto the mount's "$sit" bone (or its
    /// origin) and the mount gets the rider's target. The animation time is read and written back unchanged.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_seat_rider(self_: *mut ai_state) -> bool {
        count(C_SEAT_RIDER);
        if !ghost_mount.is_null() {
            rs_cb_gr_boss_rider_random_sound(ch_pos(ghost_mount));
        }
        if (*g()).mounted {
            let o = owner(self_);
            let mount = rs_cb_gr_get_mount(o);
            if !mount.is_null() {
                fld!(mount, CH_AI + AI_TARGET, i32) = fld!(self_, AI_TARGET, i32);
                let mut t: f32 = 0.0;
                rs_cb_gr_get_set_time(mount, &mut t, false);
                rs_cb_gr_get_set_time(mount, &mut t, true);
                let bone = rs_cb_gr_find_mesh_tag(mount, cstr!("$sit"));
                if bone != -1 {
                    let mut orient: matrix = zeroed();
                    let mut pos = vector3::default();
                    rs_cb_gr_bone_world_transform(mount, bone, ch_orient(mount), ch_pos(mount), &mut orient, &mut pos);
                    *ch_pos(o) = pos;
                    *ch_orient(o) = orient;
                    return true;
                }
                *ch_pos(o) = *ch_pos(mount);
                *ch_orient(o) = *ch_orient(mount);
                return true;
            }
        }
        false
    }

    // ---- The AI ----------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_ai_idle(self_: *mut ai_state) {
        count(C_AI_IDLE);
        let o = owner(self_);
        if rs_cb_gr_get_current_move(o).is_null() && fld!(o, CH_COMBAT + CB_STATE, i32) != COMBAT_IDLE {
            fld!(o, CH_COMBAT + CB_STATE, i32) = COMBAT_IDLE;
            return;
        }
        if (*g()).combat_enabled {
            (*g()).cur_move = null_mut();
            rs_cb_gr_ai_enter_combat(self_);
        }
    }

    /// Sub-mode AIS_SAFETY: wander along the path; when it fails or the 5 s are up, back to closing in.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_wander_update(self_: *mut ai_state) {
        count(C_WANDER_UPDATE);
        if !rs_cb_gr_ai_follow_path(self_, 0.0) || rs_cb_gr_timer_elapsed(addr_of_mut!((*g()).wander_timer)) {
            rs_ghost_timer_set_random(5000, 10000);
            rs_cb_gr_ai_set_mode(self_, AI_STATE_COMBAT, AIS_GET_CLOSE);
        }
    }

    /// A navigable point 10 away in a random direction, more than 7 away horizontally, with a path (8 tries); the
    /// mount travels.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_wander_start(self_: *mut ai_state) -> bool {
        count(C_WANDER_START);
        let o = owner(self_);
        let mut tries = 8;
        while tries != 0 {
            tries -= 1;
            let mut p = vector3::default();
            rs_cb_gr_random_direction(&mut p);
            p.x *= 10.0;
            p.y *= 10.0;
            p.z *= 10.0;
            p = add3(p, *ch_pos(o));
            let size = fld!(ch_info(o), CI_SIZE, i32);
            let layer = fld!(o, CH_LAYER, i32);
            if rs_cb_gr_pf_point_is_navigable(&p, size, layer) {
                let op = *ch_pos(o);
                let dx = p.x - op.x;
                let dz = p.z - op.z;
                if maths::far_enough(dx, dz)
                    && !rs_cb_gr_ai_path_find_new(self_, ch_pos(o), fld!(o, CH_LAYER, i32), &mut p, fld!(o, CH_LAYER, i32),
                                                  fld!(ch_info(o), CI_SIZE, i32), 0.0)
                        .is_null()
                {
                    let mount = rs_cb_gr_get_mount(o);
                    if !mount.is_null() {
                        rs_cb_gr_ai_set_mode(ch_ai(mount), AI_STATE_MOUNT_TRAVEL, -1);
                        rs_cb_gr_timer_set(addr_of_mut!((*g()).wander_timer), 5000);
                        return true;
                    }
                }
            }
        }
        rs_cb_gr_timer_set(addr_of_mut!((*g()).think_timer), 500);
        false
    }

    /// 0 (no target), 1 (stage 1, more than one attacker: wander), 3 (new move) or 5 (the current move goes on).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_choose_attack(self_: *mut ai_state) -> i32 {
        count(C_CHOOSE_ATTACK);
        let gb = g();
        let o = owner(self_);
        // Six entries where the C++ has five: boss_target_list_build writes one per member of cur_character's AI
        // group (up to 6); the C++ stack array would overflow there (src/rust/notes/ghost_rider.md).
        let mut list: [boss_target; BOSS_MAX_THREATS + 1] = zeroed();
        let list_p = list.as_mut_ptr();
        let threat = addr_of_mut!((*gb).threat) as *mut boss_threat;

        let mut target = rs_cb_gr_living_from_handle((*gb).target);
        if !target.is_null() && fld!(target, CH_FLAGS, u32) & CF_HIDDEN != 0 {
            target = null_mut();
        }
        let moving = !rs_cb_gr_get_current_move(o).is_null();
        let mut busy = rs_cb_gr_combat_is_busy(o);
        if !moving && busy {
            fld!(o, CH_COMBAT + CB_STATE, i32) = COMBAT_IDLE;
            busy = false;
        }
        if target.is_null() {
            (*gb)._unk508 = 0;
            (*gb).cur_move = null_mut();
        }
        if busy {
            return if !(*gb).cur_move.is_null() { 5 } else { 0 };
        }
        if !(*gb).cur_move.is_null() {
            return 5;
        }

        let timer_up = rs_cb_gr_timer_elapsed(addr_of_mut!((*gb).target_timer));
        rs_ghost_update_attack_points(o);
        let count_ = rs_cb_gr_boss_target_list_build(o, list_p, threat);

        if (*gb).stage == 1 {
            if timer_up || target.is_null() {
                let handle = rs_cb_gr_boss_target_list_pick(list_p, count_, threat, (*gb).target, false, 0);
                (*gb).target = handle;
                target = rs_cb_gr_living_from_handle(handle);
                if handle == -1 {
                    return 0;
                }
                rs_ghost_timer2_set_random(20000, 30000);
            }
            if rs_cb_gr_timer_elapsed(addr_of_mut!((*gb).think_timer)) {
                if rs_cb_gr_ai_count_attackers(self_) > 1 {
                    (*gb).pending_submode = AIS_SAFETY;
                    return 1;
                }
                rs_ghost_timer_set_random(5000, 10000);
            }
            if (*gb).minions_raised < 2 && rs_cb_gr_timer_elapsed(addr_of_mut!((*gb).summon_timer)) {
                rs_ghost_choose_move_target(o);
                if !(*gb).cur_move.is_null() {
                    rs_cb_gr_timer_set_random(addr_of_mut!((*gb).summon_timer), 20000, 40000);
                    return 3;
                }
            }
            if rs_cb_gr_timer_elapsed(addr_of_mut!((*gb).fear_timer)) {
                let mut handle = (*gb).target;
                if !target.is_null() && rs_cb_gr_has_status(target, STATUS_PARALYZE) {
                    handle = rs_cb_gr_boss_target_list_pick(list_p, count_, threat, (*gb).target, true, 1);
                }
                if handle != -1 {
                    rs_cb_gr_timer_set(addr_of_mut!((*gb).fear_timer), 45000);
                    (*gb).target = handle;
                    (*gb).cur_move = ghost_move_1_1;
                    return 3;
                }
            }
            (*gb).cur_move = ghost_move_1_2;
            3
        } else if (*gb).stage == 2 {
            if timer_up || target.is_null() {
                let handle = rs_cb_gr_boss_target_list_pick(list_p, count_, threat, (*gb).target, false, 0);
                (*gb).target = handle;
                if handle == -1 {
                    return 0;
                }
                rs_ghost_timer2_set_random(20000, 30000);
            }
            if (*gb).minions_raised < 2 && rs_cb_gr_timer_elapsed(addr_of_mut!((*gb).summon_timer)) {
                rs_ghost_choose_move_target(o);
                if !(*gb).cur_move.is_null() {
                    rs_cb_gr_timer_set_random(addr_of_mut!((*gb).summon_timer), 20000, 40000);
                    return 3;
                }
            }
            if rs_cb_gr_frand() < 0.7 {
                (*gb).cur_move = ghost_move_2_2;
                return 3;
            }
            (*gb).cur_move = ghost_move_2_1;
            3
        } else {
            if timer_up || target.is_null() {
                let handle = rs_cb_gr_boss_target_list_pick(list_p, count_, threat, (*gb).target, false, 0);
                (*gb).target = handle;
                if handle != -1 {
                    rs_ghost_timer2_set_random(20000, 30000);
                } else {
                    return 0;
                }
            }
            // `target` is not refreshed after the pick in stages 2 and 3 (as in the C++).
            if rs_cb_gr_frand() > 0.7 && rs_cb_gr_timer_elapsed(addr_of_mut!((*gb).fear_timer)) {
                let mut handle = (*gb).target;
                if !target.is_null() && rs_cb_gr_has_status(target, STATUS_PARALYZE) {
                    handle = rs_cb_gr_boss_target_list_pick(list_p, count_, threat, (*gb).target, true, 1);
                }
                if handle != -1 {
                    rs_cb_gr_timer_set(addr_of_mut!((*gb).fear_timer), 30000);
                    (*gb).target = handle;
                    (*gb).cur_move = ghost_move_3_1;
                    return 3;
                }
            }
            (*gb).cur_move = ghost_move_3_2;
            3
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_timer2_set_random(min_ms: i32, max_ms: i32) {
        count(C_TIMER2_SET_RANDOM);
        let f = rs_cb_gr_frand();
        rs_cb_gr_timer_set(addr_of_mut!((*g()).target_timer), maths::random_timeout(min_ms, max_ms, f));
    }

    /// Each offense point's direction (the bone's up row) and position (+ the centre offset) this frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_update_attack_points(c: *mut Character) {
        count(C_UPDATE_ATTACK_POINTS);
        let gb = g();
        let pts = addr_of_mut!((*gb).offense_points) as *mut boss_offense_point;
        let mut i = 0;
        while i < (*gb).num_offense_points {
            let pt = pts.offset(i as isize);
            let mut orient: matrix = zeroed();
            let mut pos = vector3::default();
            rs_cb_gr_bone_world_transform(c, (*pt).tag, ch_orient(c), ch_pos(c), &mut orient, &mut pos);
            (*pt).dir = orient.uvec;
            (*pt).pos = add3(pos, *((c as *mut u8).add(CH_CENTRE) as *mut vector3));
            i += 1;
        }
    }

    /// The summon move of the stage and its minion; the summon point is halfway to the target, or a navigable
    /// point 4-8 from the boss dropped onto the floor when that is nearer than 4 to the target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_choose_move_target(boss: *mut Character) {
        count(C_CHOOSE_MOVE_TARGET);
        let gb = g();
        (*gb).summon_minion = -1;
        (*gb).cur_move = null_mut();
        let mv: *mut boss_attack;
        let slots: *mut i32;
        if (*gb).stage == 1 {
            mv = ghost_move_1_0;
            slots = addr_of_mut!((*gb).bone_servants) as *mut i32;
        } else if (*gb).stage == 2 {
            mv = ghost_move_2_0;
            slots = addr_of_mut!((*gb).bone_mages) as *mut i32;
        } else {
            let f = rs_cb_gr_frand();
            if f < 0.33 {
                mv = ghost_move_1_0;
                slots = addr_of_mut!((*gb).bone_servants) as *mut i32;
            } else if f < 0.66 {
                mv = ghost_move_2_0;
                slots = addr_of_mut!((*gb).bone_mages) as *mut i32;
            } else {
                mv = ghost_move_3_0;
                slots = addr_of_mut!((*gb).undead) as *mut i32;
            }
        }
        for i in 0..2 {
            let c = rs_cb_gr_living_from_handle(*slots.add(i));
            if c.is_null() {
                return;
            }
            if fld!(c, CH_OBJ_FLAGS, u32) & 1 == 0 && fld!(c, CH_FLAGS, u32) & CF_DEAD == 0 {
                (*gb).summon_minion = *slots.add(i);
                (*gb).cur_move = mv;
                break;
            }
        }
        if (*gb).summon_minion == -1 {
            return;
        }
        (*gb).summon_pos = *ch_pos(boss);
        let mut t = rs_cb_gr_living_from_handle((*gb).target);
        if t.is_null() {
            t = cur_character;
            if t.is_null() {
                return;
            }
        }
        let s = add3(*ch_pos(t), *ch_pos(boss));
        (*gb).summon_pos = vector3 { x: s.x * 0.5, y: s.y * 0.5, z: s.z * 0.5 };
        if rs_cb_gr_distance(addr_of!((*gb).summon_pos), ch_pos(t)) < 4.0 {
            let mut p = vector3::default();
            let mut i = 0;
            while i < 10 {
                let r = rs_cb_gr_frand_range(4.0, 8.0);
                rs_cb_gr_random_direction(&mut p);
                p.y = 0.0;
                p.x *= r;
                p.y *= r;
                p.z *= r;
                p = add3(p, *ch_pos(boss));
                if rs_cb_gr_pf_point_is_navigable(&p, fld!(ch_info(t), CI_SIZE, i32), fld!(boss, CH_LAYER, i32)) {
                    break;
                }
                i += 1;
            }
            if i == 10 {
                return;
            }
            rs_ghost_find_floor_below(t, fld!(boss, CH_LAYER, i32), &mut p);
            (*gb).summon_pos = p;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_ai_frame(self_: *mut ai_state) {
        count(C_AI_FRAME);
        let gb = g();
        let mut t = rs_cb_gr_living_from_handle(fld!(self_, AI_TARGET, i32));
        if !t.is_null() && fld!(t, CH_FLAGS, u32) & CF_HIDDEN != 0 {
            t = null_mut();
        }
        let result = rs_ghost_choose_attack(self_);
        match result {
            0 => {
                rs_cb_gr_ai_go_idle(self_);
                return;
            }
            1 => {
                if (*gb).pending_submode == AIS_SAFETY {
                    if !rs_ghost_wander_start(self_) {
                        return;
                    }
                    rs_ghost_timer_set_random(5000, 10000);
                    rs_cb_gr_ai_set_mode(self_, AI_STATE_COMBAT, AIS_SAFETY);
                }
            }
            _ => {}
        }
        let h = (*gb).target;
        if h != fld!(self_, AI_TARGET, i32) {
            fld!(self_, AI_TARGET, i32) = h;
            fld!(owner(self_), CH_COMBAT + CB_TARGET, i32) = h;
            fld!(self_, AI_FLAGS, u32) |= 0x10;
            t = rs_cb_gr_living_from_handle(fld!(self_, AI_TARGET, i32));
        }
        if t.is_null() {
            rs_cb_gr_ai_go_idle(self_);
            return;
        }
        if result == 3 {
            rs_cb_gr_ai_combat_approach(self_, t);
        }
        match fld!(self_, AI_SUBMODE, i32) {
            -1 => {}
            AIS_CLOSE_COMBAT => rs_cb_gr_ai_combat_melee_attack(self_, t),
            AIS_GET_CLOSE | AIS_GET_FAR => rs_cb_gr_ai_combat_close_in(self_, t),
            AIS_SAFETY => rs_ghost_wander_update(self_),
            AIS_RANGED_COMBAT => rs_cb_gr_ai_combat_ranged_attack(self_, t),
            _ => {}
        }
    }

    /// The forced stage (ghost_stage command, the level scripts) or the stage by HP; the step to stage 2 waits for
    /// the level script's dismount cutscene.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_update_stage(self_: *mut ai_state) {
        count(C_UPDATE_STAGE);
        let gb = g();
        let o = owner(self_);
        if (*gb).target_stage != 0 {
            if (*gb).stage == (*gb).target_stage {
                return;
            }
            match (*gb).target_stage {
                3 => {
                    rs_ghost_setup_anims_unmounted(o);
                    (*gb).stage = 3;
                }
                2 => {
                    rs_ghost_setup_anims(o);
                    (*gb).stage = 2;
                }
                1 => {
                    rs_ghost_set_stage1_anims(o);
                    (*gb).stage = 1;
                }
                _ => (*gb).target_stage = 0,
            }
            return;
        }
        let frac = fld!(o, CH_HP, f32) / rs_cb_gr_get_max_stat(o, 0) as f32;
        if frac < 0.3 {
            if (*gb).stage != 3 {
                rs_ghost_setup_anims_unmounted(o);
                (*gb).stage = 3;
            }
        } else if frac < 0.66 {
            if (*gb).stage != 2 {
                if !(*gb).dismount_requested {
                    (*gb).dismount_requested = true;
                    (*gb).dismount_done = false;
                } else if (*gb).dismount_done {
                    rs_ghost_setup_anims(o);
                    (*gb).stage = 2;
                }
            }
        } else if (*gb).stage != 1 {
            rs_ghost_set_stage1_anims(o);
            (*gb).stage = 1;
        }
    }

    /// The mount's stand (ready when its rider is in the ready stance), walk and run anims of the blend become
    /// locomotion indices 0 / 3, 4 and 5, with their weights. The index is not bounded by the two slots, as in
    /// the C++ (the blend set has two entries).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_anim_remap_in(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_IN);
        let set = anims as *mut loco_blend_set;
        let mount = rs_cb_gr_get_mount(c);
        if mount.is_null() {
            return;
        }
        let mut ready = 0u32;
        let rider = rs_cb_gr_get_rider(mount);
        if !rider.is_null() {
            ready = fld!(rider, CH_FLAGS, u32) & CF_COMBAT_READY;
        }
        let gb = g();
        (*gb).remap_count = (*set).count;
        let kind = addr_of_mut!((*gb).remap_kind) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        let sa = addr_of_mut!((*set).anim) as *mut i32;
        let sw = addr_of_mut!((*set).weight) as *mut f32;
        let mut i = 0isize;
        while (i as i32) < (*set).count {
            let a = *sa.offset(i);
            if a == fld!(mount, CH_ANIM_STAND, i32) {
                *kind.offset(i) = if ready != 0 { 3 } else { 0 };
                *weight.offset(i) = *sw.offset(i);
            } else if a == fld!(mount, CH_ANIM_WALK, i32) {
                *kind.offset(i) = 4;
                *weight.offset(i) = *sw.offset(i);
            } else if a == fld!(mount, CH_ANIM_RUN, i32) {
                *kind.offset(i) = 5;
                *weight.offset(i) = *sw.offset(i);
            }
            i += 1;
        }
    }

    /// The rider's own anims of the remembered kinds back into the blend (the count is not restored).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_anim_remap_out(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_OUT);
        let set = anims as *mut loco_blend_set;
        if rs_cb_gr_get_mount(c).is_null() {
            return;
        }
        let gb = g();
        let kind = addr_of_mut!((*gb).remap_kind) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        let sa = addr_of_mut!((*set).anim) as *mut i32;
        let sw = addr_of_mut!((*set).weight) as *mut f32;
        let loco = (c as *mut u8).add(CH_ANIM_STAND) as *mut i32;
        let mut i = 0isize;
        while (i as i32) < (*gb).remap_count {
            *sa.offset(i) = *loco.offset(*kind.offset(i) as isize);
            *sw.offset(i) = *weight.offset(i);
            i += 1;
        }
    }

    /// boss_set_foot_anims case 0x5a: on foot, stage 2 forced.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_set_foot_anims(c: *mut Character) {
        count(C_FOOT_ANIMS);
        let gb = g();
        (*gb).mounted = false;
        set_loco(c, cstr!("stand"), cstr!("walk"), cstr!("run"));
        fld!(c, CH_ANIM_TRIPPED, i32) = rs_cb_gr_charinfo_find_anim(ch_info(c), cstr!("tripped_liedown"));
        rs_cb_gr_clear_state_anims(c);
        rs_cb_gr_clear_action_anims(c);
        rs_cb_gr_update_locomotion_anim(c);
        (*gb).stage = 2;
        (*gb).target_stage = 2;
    }

    /// boss_dismount_dispatch case 0x5a: as cmd_ghost_unlink, plus the attachment slot.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_dismount(c: *mut Character) {
        count(C_DISMOUNT);
        let mount = rs_cb_gr_get_mount(c);
        if !mount.is_null() {
            unlink_pair(c, mount);
            fld!(c, CH_ATT0_SLOT, i32) = 0;
        }
    }

    /// boss_set_ride_anims case 0x5a: mounted again, stage 1 forced.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_set_ride_anims(c: *mut Character) {
        count(C_RIDE_ANIMS);
        let gb = g();
        (*gb).saved_trip_anim = fld!(c, CH_ANIM_TRIPPED, i32);
        fld!(c, CH_ANIM_TRIPPED, i32) = -1;
        set_loco(c, cstr!("stage1_stand"), cstr!("stage1_walk"), cstr!("stage1_run"));
        rs_cb_gr_boss_ensure_mount(c);
        (*gb).target_stage = 1;
        (*gb).stage = 1;
        rs_cb_gr_clear_state_anims(c);
        rs_cb_gr_clear_action_anims(c);
        rs_cb_gr_update_locomotion_anim(c);
        fld!(c, CH_ATT0_SLOT, i32) = 0x11;
        (*gb).mounted = true;
    }

    /// Spells 0x50-0x53 (fear and the three summons) are cast as moves.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_cast_special(c: *mut Character, _anim: i32) -> bool {
        count(C_CAST_SPECIAL);
        let mv = (*g()).cur_move;
        if !mv.is_null() && (*mv).spell >= SPELL_GHOST_PARALYZING_FEAR && (*mv).spell <= SPELL_GHOST_SUMMON_UNDEAD {
            rs_cb_gr_perform_spell_cast(c, (*mv).spell, false);
            return true;
        }
        false
    }

    /// The summons count up minions_raised and cast at the chosen minion and point; fear goes at the target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_fire_attack(boss: *mut Character, _target: *mut Character) {
        count(C_FIRE_ATTACK);
        let gb = g();
        let mv = (*gb).cur_move;
        if mv.is_null() {
            return;
        }
        match (*mv).spell {
            SPELL_GHOST_SUMMON_BONE_SERVANT | SPELL_GHOST_SUMMON_BONE_MAGE | SPELL_GHOST_SUMMON_UNDEAD => {
                (*gb).minions_raised += 1;
                rs_cb_gr_spell_cast_execute(boss, (*mv).spell, (*gb).summon_minion, addr_of_mut!((*gb).summon_pos),
                                            fld!(boss, CH_LAYER, i32), 0, 0, 0);
            }
            SPELL_GHOST_PARALYZING_FEAR => {
                rs_cb_gr_spell_cast_execute(boss, SPELL_GHOST_PARALYZING_FEAR, (*gb).target, null_mut(), 0, 0, 0, 0);
            }
            _ => {}
        }
    }

    /// Flag 1: not paralysed (fear target), 2: not silenced.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_target_flags(_boss: *mut Character, t: *mut boss_target) {
        count(C_TARGET_FLAGS);
        if !rs_cb_gr_has_status((*t).character, STATUS_PARALYZE) {
            (*t).flags |= 1;
        }
        if !rs_cb_gr_has_status((*t).character, STATUS_SILENCE) {
            (*t).flags |= 2;
        }
    }

    /// 0 / 3 / 5 the summons of stages 1 / 2 / 3, 1 stage 1 fear, 2 the third move of each stage, 4 the second
    /// moves of stages 2 and 3, -1 none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_is_own_move(_c: *mut Character) -> i32 {
        count(C_IS_OWN_MOVE);
        let m = (*g()).cur_move;
        if m.is_null() {
            return -1;
        }
        if m == ghost_move_1_0 {
            return 0;
        }
        if m == ghost_move_2_0 {
            return 3;
        }
        if m == ghost_move_3_0 {
            return 5;
        }
        if m == ghost_move_1_1 {
            return 1;
        }
        if m == ghost_move_1_2 || m == ghost_move_2_2 || m == ghost_move_3_2 {
            return 2;
        }
        if m == ghost_move_2_1 || m == ghost_move_3_1 {
            return 4;
        }
        -1
    }

    /// cur_character's AI group members in the move's cone whose simulated defence roll lets the hit through.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_attack_test(c: *mut Character) -> bool {
        count(C_ATTACK_TEST);
        let gb = g();
        (*gb).num_hits = 0;
        let group = fld!(cur_character, CH_AI + AI_GROUP, *mut u8);
        if !group.is_null() {
            let members = group.add(GRP_MEMBERS) as *mut i32;
            let hits = addr_of_mut!((*gb).hits) as *mut i32;
            let mut i = 0;
            while i < fld!(group, GRP_COUNT, i32) {
                let t = rs_cb_gr_living_from_handle(*members.offset(i as isize));
                if !t.is_null() && rs_ghost_point_in_attack_cone(t, (*gb).cur_move) && rs_cb_gr_test_defense(c, t) {
                    *hits.offset((*gb).num_hits as isize) = *members.offset(i as isize);
                    (*gb).num_hits += 1;
                }
                i += 1;
            }
        }
        (*gb).num_hits > 0
    }

    /// The horizontal distance from the move's offense point within range_max, and the direction within the cone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_point_in_attack_cone(c: *mut Character, mv: *mut boss_attack) -> bool {
        count(C_IN_ATTACK_CONE);
        let pts = addr_of_mut!((*g()).offense_points) as *mut boss_offense_point;
        let pt = pts.offset((*mv).offense_point as isize);
        let cp = *ch_pos(c);
        let mut d = vector3 { x: cp.x - (*pt).pos.x, y: 0.0, z: cp.z - (*pt).pos.z };
        if rs_cb_gr_normalize_safe_length(&mut d) > (*mv).range_max {
            return false;
        }
        maths::in_angle([d.x, d.y, d.z], [(*pt).dir.x, (*pt).dir.y, (*pt).dir.z], (*mv).cos_max_angle)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_resolve_hit(c: *mut Character) {
        count(C_RESOLVE_HIT);
        let gb = g();
        let hits = addr_of_mut!((*gb).hits) as *mut i32;
        let mut i = 0;
        while i < (*gb).num_hits {
            let t = rs_cb_gr_living_from_handle(*hits.offset(i as isize));
            if !t.is_null() {
                rs_cb_gr_resolve_hit_vs(c, t);
            }
            i += 1;
        }
    }

    unsafe fn revive_pair(slots: *mut [i32; 2]) {
        for i in 0..2 {
            let c = rs_cb_gr_obj_from_handle((*slots)[i]);
            if !c.is_null() && fld!(c, CH_FLAGS, u32) & CF_DEAD != 0 && fld!(c, CH_OBJ_FLAGS, u32) & 1 == 0 {
                (*g()).minions_raised -= 1;
                rs_cb_gr_boss_resurrect_full(c);
            }
        }
    }

    /// Every dead, inactive minion is reset and counts one summon back; when the count drops to 0 the think and
    /// summon timers fire at once.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_revive_minions() {
        count(C_REVIVE_MINIONS);
        let gb = g();
        let before = (*gb).minions_raised;
        revive_pair(addr_of_mut!((*gb).bone_servants));
        revive_pair(addr_of_mut!((*gb).bone_mages));
        revive_pair(addr_of_mut!((*gb).undead));
        if before != 0 && (*gb).minions_raised == 0 {
            rs_cb_gr_timer_set(addr_of_mut!((*gb).think_timer), 0);
            rs_cb_gr_timer_set(addr_of_mut!((*gb).summon_timer), 0);
        }
    }

    /// The level scripts' and cmd_ghost_solo's dismount: stage 3, combat on.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_set_solo(rider: *mut Character) {
        count(C_SET_SOLO);
        rs_cb_gr_rider_unlink_mount(rider);
        fld!(rider, CH_FLAGS, u32) |= CF_COMBAT_READY;
        rs_ghost_setup_anims_unmounted(rider);
        rs_cb_gr_process_anim(rider, 0.0);
        rs_cb_gr_find_ground(rider);
        let gb = g();
        (*gb).combat_enabled = true;
        (*gb).stage = 3;
        (*gb).target_stage = 3;
    }

    /// Hides every minion and takes it off the active object list (undead, mages, servants per pair index).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ghost_minions_deactivate() {
        count(C_MINIONS_DEACTIVATE);
        let gb = g();
        for i in 0..2 {
            for h in [(*gb).undead[i], (*gb).bone_mages[i], (*gb).bone_servants[i]] {
                let c = rs_cb_gr_living_from_handle(h);
                if !c.is_null() {
                    fld!(c, CH_FLAGS, u32) |= CF_HIDDEN;
                    fld!(c, CH_OBJ_FLAGS, u32) &= !1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn timeout_product_in_f64() {
        // frand() = k / 32768; with a 20000 range the f32 product would round before the truncation.
        let k = 32767.0f32 / 32768.0;
        assert_eq!(random_timeout(20000, 40000, k), 20000 + (k as f64 * 20000.0) as i32);
        assert_eq!(random_timeout(5000, 10000, 0.0), 5000);
        // a case where the f32 product rounds up across an integer and the f64 one does not
        let mut found = false;
        for k in 0..32768u32 {
            let f = k as f32 / 32768.0;
            let wide = random_timeout(0, 40000, f);
            let narrow = (f * 40000.0f32) as i32;
            if wide != narrow {
                found = true;
                break;
            }
        }
        assert!(found, "the f32 product never differs: the test does not see the evaluation width");
        assert_eq!(cvtt(f64::NAN), i32::MIN);
        assert_eq!(cvtt(3e9), i32::MIN);
        assert_eq!(cvtt(-2.9), -2);
    }

    #[test]
    fn floor_and_distance() {
        assert_eq!(hit_height(0.5, -40.0, 20.0), 0.0);
        assert_eq!(hit_height(0.25, -40.0, 21.5), 11.5);
        assert!(!far_enough(7.0, 0.0));
        assert!(far_enough(7.0, 0.001));
        assert!(far_enough(4.95, 4.95));
    }

    #[test]
    fn cone_angle_in_f64() {
        assert!(in_angle([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.5));
        assert!(!in_angle([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 0.5));
        assert!(in_angle([f32::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], 0.5)); // !(NaN < cos): passes, as in the C++
        // equal at f32 precision but not in f64: the unrounded dot decides
        let a = 0.1f32;
        let b = 0.3f32;
        let dot64 = a as f64 * b as f64;
        let c = (dot64 as f32) as f64;
        assert_eq!(in_angle([a, 0.0, 0.0], [b, 0.0, 0.0], dot64 as f32), !(dot64 < c));
    }
}
