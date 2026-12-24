//! Round 3 of the parallel Rust port (2026-12-14): the Serpent Rider unit of Sum.exe (game/unnamed_serpent_0x495290.cpp,
//! 0x495290-0x497aba): the boss's stages, the mount, the attack choice of the serpent and its two illusion copies
//! ("parts"), the illusion, the whip and the four console commands. Notes: src/rust/notes/serpent.md.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined). The float expressions of more than one
//! operation are evaluated in f64 and rounded where the C++ rounds, as read in the clang x64 object (2026-12-14):
//! - the two timer helpers: `(double)frand() * (double)(hi - lo)`, truncated (cvttsd2si);
//! - serpent_illusion_start: `(double)get_anim_length(0) * -1000.0`, truncated (cvttsd2si), not rounded to f32 first;
//! - vector3::dot and len_sq (inline, return float): the sum in f64 (`(x + y) + z`), rounded to f32 at the return, then
//!   compared in f32 (serpent_evaluate_target, serpent_place_parts, serpent_wander_start; clang folds the rounding into
//!   an f64 compare with the rounding midpoint, 6.2499997.., 49.0000019.., -0.70700004.., which is the same test);
//! - serpent_whip_test writes its dot product out: the sum in f64, compared unrounded with the f32 cos_max_angle
//!   widened (ucomisd);
//! - serpent_choose_attack: `in_whip + 1.0f` (an exact small integer).
//! Everything else is one f32 operation per stored value (the vector operators round each component).
//!
//! All data stays C++'s: the fight state `serpent` (one object, D3403), the seven move ids, `serpent_mount`,
//! `serpent_boss_needs_setup`, the characters. Character, ai_state, ai_group, living_combat, char_info, move_info and
//! character_instance are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/serpent_rust.h); `serpent_boss` and the small boss records are `#[repr(C)]` mirrors
//! with compile-time asserts. Every call out of the unit goes through an `extern "C"` shim `rs_cb_sp_*`
//! (src/decomp/modern/rust_serpent.cpp); calls between the unit's own functions are plain Rust calls. The twelve
//! ai_state members take the ai_state as `self_`.
//!
//! The order of the calls that draw random numbers (frand, rand, random_direction, rand_weighted_index,
//! boss_target_list_pick, the timer helpers) and of the short-circuit tests around them is the C++'s: the lead's test
//! is a frame-by-frame state trace against the C++ build (docs/future/repeatable-runs.md).
//!
//! Every export counts its calls in `rs_serpent_counters` (one slot per function, address order), then three event
//! counters for the original's out-of-range reads (serpent_rust.h).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::cvtt;
    /// The timer helpers: `(int)(frand() * (hi - lo)) + lo` (the product in f64, the int sums wrapping).
    #[inline]
    pub fn random_timeout(lo: i32, hi: i32, frand: f32) -> i32 {
        cvtt(frand as f64 * hi.wrapping_sub(lo) as f64).wrapping_add(lo)
    }
    /// serpent_illusion_start: `1000 - (int)(len * -1000.0f)` (the product in f64, truncated).
    #[inline]
    pub fn illusion_timeout(len: f32) -> i32 {
        1000i32.wrapping_sub(cvtt(len as f64 * -1000.0))
    }
    /// vector3::dot / len_sq: `(a.x*b.x + a.y*b.y) + a.z*b.z` in f64, rounded to f32 at the return.
    #[inline]
    pub fn dot_f32(a: [f32; 3], b: [f32; 3]) -> f32 {
        dot_f64(a, b) as f32
    }
    /// The written-out dot product of serpent_whip_test: the f64 sum, not rounded.
    #[inline]
    pub fn dot_f64(a: [f32; 3], b: [f32; 3]) -> f64 {
        (a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64) + a[2] as f64 * b[2] as f64
    }
    /// serpent_illusion_start's fade: `(rem - 1000) * 255 / 1000`, at least 1.
    #[inline]
    pub fn fade_out_alpha(rem: i32) -> i32 {
        let a = rem.wrapping_sub(1000).wrapping_mul(255) / 1000;
        if a < 1 { 1 } else { a }
    }
    /// serpent_illusion_update's fade in: `a += (rem - 300) * a / -1000`, at least 1 (base 255, a copy 230).
    #[inline]
    pub fn fade_in_alpha(rem: i32, base: i32) -> i32 {
        let a = base.wrapping_add(rem.wrapping_sub(300).wrapping_mul(base) / -1000);
        if a < 1 { 1 } else { a }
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
    /// The fight state at 0x2451d98 (engine/ai/unnamed_serpent_0x495290.h). The bools are u8 here (the C++ keeps them
    /// 0 or 1; read as `!= 0`, or `== 1` where the C++ compares with `true`).
    #[repr(C)]
    pub struct serpent_boss {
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
        pub timer_attack: GameTimer,
        pub place_timer: GameTimer,
        pub timer_508: GameTimer,
        pub illusion_timer: GameTimer,
        pub num_extra_parts: i32,
        pub handles: [i32; 3],
        pub part_pos: [vector3; 3],
        pub illusion_active_timer: GameTimer,
        pub illusion_fx_on: u8,
        pub _pad549: [u8; 3],
        pub _unk54c: i32,
        pub threat: [boss_threat; 5],
        pub whip_hit_count: i32,
        pub whip_hits: [i32; 5],
        pub part_target: [i32; 3],
        pub part_busy: [*mut boss_attack; 3],
        pub part_move: [i32; 3],
        pub part_attack_count: [i32; 3],
        pub pending_submode: i32,
        pub timer_a: GameTimer,
        pub timer_b: GameTimer,
        pub wander_timer: GameTimer,
        pub first_attack: u8,
        pub _pad631: [u8; 3],
        pub _unk624: i32,
        pub flinch_status: [*mut u8; 3],
        pub flinch_area: [*mut u8; 3],
    }

    // The same numbers as engine/rust/serpent_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 0x24 && offset_of!(matrix, uvec) == 0xc);
        assert!(size_of::<boss_attack>() == 0x20 && offset_of!(boss_attack, range_max) == 8);
        assert!(offset_of!(boss_attack, cos_max_angle) == 0xc && size_of::<boss_threat>() == 0x18);
        assert!(size_of::<offense_point>() == 0x1c && size_of::<boss_target>() == 0x18 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<serpent_boss>() == 0x668 && offset_of!(serpent_boss, anim_remap_count) == 0x10);
        assert!(offset_of!(serpent_boss, remap_slot) == 0x14 && offset_of!(serpent_boss, remap_weight) == 0x1c);
        assert!(offset_of!(serpent_boss, num_offense_points) == 0x24 && offset_of!(serpent_boss, offense_points) == 0x28);
        assert!(offset_of!(serpent_boss, attacks) == 0x140 && offset_of!(serpent_boss, timer_attack) == 0x500);
        assert!(offset_of!(serpent_boss, num_extra_parts) == 0x510 && offset_of!(serpent_boss, handles) == 0x514);
        assert!(offset_of!(serpent_boss, part_pos) == 0x520 && offset_of!(serpent_boss, illusion_active_timer) == 0x544);
        assert!(offset_of!(serpent_boss, illusion_fx_on) == 0x548 && offset_of!(serpent_boss, threat) == 0x550);
        assert!(offset_of!(serpent_boss, whip_hit_count) == 0x5c8 && offset_of!(serpent_boss, whip_hits) == 0x5cc);
        assert!(offset_of!(serpent_boss, part_target) == 0x5e0 && offset_of!(serpent_boss, part_busy) == 0x5f0);
        assert!(offset_of!(serpent_boss, part_move) == 0x608 && offset_of!(serpent_boss, part_attack_count) == 0x614);
        assert!(offset_of!(serpent_boss, pending_submode) == 0x620 && offset_of!(serpent_boss, timer_a) == 0x624);
        assert!(offset_of!(serpent_boss, first_attack) == 0x630 && offset_of!(serpent_boss, flinch_status) == 0x638);
        assert!(offset_of!(serpent_boss, flinch_area) == 0x650);
    };

    // Character (obj base included), 64-bit offsets.
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_ORIENT: usize = 0x48;
    const CH_FVEC: usize = 0x48 + 0x18;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_INSTANCE: usize = 0x328;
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
    const CH_MOUNT_LINK: usize = 0x74c;
    const CH_MOUNT_FLAGS: usize = 0x750;
    const CH_INFO: usize = 0x788;
    const CH_NUM_ATTACHMENTS: usize = 0x798;
    const CH_ATT0_SLOT: usize = 0x79c;
    const CH_ATT0_ITEM_TYPE: usize = 0x7a0;
    // ai_state, ai_group, living_combat, char_info, move_info, character_instance.
    const AI_SUBMODE: usize = 4;
    const AI_ATTACK_RANGE: usize = 0x34;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TARGET: usize = 0x68;
    const AI_GROUP: usize = 0x1c8;
    const GR_COUNT: usize = 0;
    const GR_MEMBERS: usize = 4;
    const GR_TIMER: usize = 0x50;
    const CB_TARGET: usize = 8;
    const CI_SPECIES: usize = 0x20;
    const CI_MOVES: usize = 0x60;
    const CI_SIZE: usize = 0xe4;
    const MV_ACTION: usize = 0;
    const MV_NEXT: usize = 0x50;
    const INST_ALPHA: usize = 0xcc;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_UNTARGETABLE: u32 = 0x20000;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_DISABLED: i32 = 8;
    const AI_STATE_MOUNT_TRAVEL: i32 = 11;
    const SPECIES_SERPENT_RIDER: i32 = 0x59;
    const CHAR_TYPE_BOSS: i32 = 9;
    const STATUS_BLIND: i32 = 0;
    const STATUS_SILENCE: i32 = 1;
    const STATUS_SLEEP: i32 = 9;
    const STATUS_PARALYZE: i32 = 10;
    const STATUS_POISON: i32 = 11;
    const TF_ASLEEP: u32 = 0x002;
    const TF_PARALYZED: u32 = 0x004;
    const TF_POISONED: u32 = 0x008;
    const TF_SILENCED: u32 = 0x010;
    const TF_BLIND: u32 = 0x020;
    const TF_DISABLED: u32 = 0x040;
    const TF_BEHIND: u32 = 0x080;
    const TF_WHIP: u32 = 0x100;
    const BOSS_MAX_THREATS: usize = 5;
    const SERPENT_MAX_PARTS: i32 = 3;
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
    unsafe fn ch_combat(c: *mut Character) -> *mut u8 {
        (c as *mut u8).add(CH_COMBAT)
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
    unsafe fn ch_fvec(c: *mut Character) -> vector3 {
        *((c as *mut u8).add(CH_FVEC) as *mut vector3)
    }
    unsafe fn ch_size(c: *mut Character) -> i32 {
        fld!(ch_info(c), CI_SIZE, i32)
    }
    unsafe fn ch_handle(c: *mut Character) -> i32 {
        fld!(c, CH_HANDLE, i32)
    }
    unsafe fn ch_set_alpha(c: *mut Character, a: u8) {
        fld!(fld!(c, CH_INSTANCE, *mut u8), INST_ALPHA, u8) = a;
    }
    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    unsafe fn target(s: *mut ai_state) -> i32 {
        fld!(s, AI_TARGET, i32)
    }
    fn arr(v: vector3) -> [f32; 3] {
        [v.x, v.y, v.z]
    }

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        static mut serpent: serpent_boss;
        static mut serpent_attack_anim_a: i32;
        static mut serpent_attack_anim_b: i32;
        static mut serpent_attack_anim_c: i32;
        static mut serpent_illusion_anim: i32;
        static mut serpent_attack_anim_d: i32;
        static mut serpent_attack_anim_e: i32;
        static mut serpent_attack_anim_f: i32;
        static mut serpent_mount: *mut Character;
        static mut serpent_boss_needs_setup: u8;
        static mut cur_character: *mut Character;
        static mut arg_type: u32;
        static mut command_argument_int: i32;

        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> i32;

        #[cfg_attr(feature = "retired_serpent", link_name = "rs_console_saves_process_command")] fn rs_cb_sp_process_command(types: i32);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_engine_misc_print_to_console")] fn rs_cb_sp_print_to_console(text: *const c_char, flags: i32);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_living_from_handle")] fn rs_cb_sp_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_get_mount")] fn rs_cb_sp_get_mount(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_get_rider")] fn rs_cb_sp_get_rider(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_rider_unlink_mount")] fn rs_cb_sp_rider_unlink_mount(c: *mut Character);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_set_ai_active")] fn rs_cb_sp_set_ai_active(c: *mut Character, on: i32);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_find_ground")] fn rs_cb_sp_find_ground(c: *mut Character);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_object_life_process_anim")] fn rs_cb_sp_process_anim(c: *mut Character, frametime: f32);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_update_locomotion_anim")] fn rs_cb_sp_update_locomotion_anim(c: *mut Character);
        fn rs_cb_sp_clear_state_anims(c: *mut Character);
        fn rs_cb_sp_clear_action_anims(c: *mut Character);
        fn rs_cb_sp_get_set_time(c: *mut Character, t: *mut f32, set: bool);
        fn rs_cb_sp_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        fn rs_cb_sp_bone_world_transform(c: *mut Character, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3,
                                         out_orient: *mut matrix, out_pos: *mut vector3);
        fn rs_cb_sp_get_anim_length(c: *mut Character, anim: i32) -> f32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_characterinfo_charinfo_find_anim")] fn rs_cb_sp_charinfo_find_anim(info: *mut u8, name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_charinfo_index_from_species")] fn rs_cb_sp_charinfo_index_from_species(species: i32) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_item_type_find")] fn rs_cb_sp_item_type_find(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_living_entity_create")] fn rs_cb_sp_living_entity_create(kind: i32, info: i32, pos: *const vector3, orient: *const matrix, a: bool, layer: i32,
                                         level: i32, unused: i32, placed: bool) -> *mut Character;
        fn rs_cb_sp_level_filename() -> *const c_char;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_boss_ensure_mount")] fn rs_cb_sp_boss_ensure_mount(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_boss_release_mount")] fn rs_cb_sp_boss_release_mount(c: *mut Character);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_characterinfo_offense_point_name")] fn rs_cb_sp_offense_point_name(i: i32) -> *const c_char;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_tables_game_frame_boss_ai_parse_table")] fn rs_cb_sp_boss_ai_parse_table(name: *const c_char, stages: i32, table: *mut [boss_attack; 10], n: i32);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_boss_rider_random_sound")] fn rs_cb_sp_boss_rider_random_sound(pos: *mut vector3);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_boss_target_list_build")] fn rs_cb_sp_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_late_bosses_boss_target_list_find_b")] fn rs_cb_sp_boss_target_list_find_b(list: *mut boss_target, count: i32, handle: i32) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_boss_target_list_pick")] fn rs_cb_sp_boss_target_list_pick(list: *mut boss_target, count: i32, table: *mut boss_threat, cur: i32, exclude: bool,
                                          mask: u32) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_rand_weighted_index")] fn rs_cb_sp_rand_weighted_index(weights: *mut f32, n: i32) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_boss_move_target_in_range")] fn rs_cb_sp_boss_move_target_in_range(boss: *mut Character, t: *mut Character, m: *mut boss_attack) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_character_is_serpent_part")] fn rs_cb_sp_character_is_serpent_part(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_sp_get_max_stat(c: *mut Character, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_harm_status_time_left")] fn rs_cb_sp_status_time_left(c: *mut Character, id: i32) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_distance_between_edges")] fn rs_cb_sp_distance_between_edges(c: *mut Character, other: *mut Character, a: bool, b: i32) -> f32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_find_move")] fn rs_cb_sp_find_move(c: *mut Character, category: i32, id: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_char_motion_play_move")] fn rs_cb_sp_play_move(c: *mut Character, mv: i32, speed: f32, keep: bool, clear_actions: bool, held: bool) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_fx_fx_attach_to_character")] fn rs_cb_sp_fx_attach_to_character(name: *const c_char, handle: i32, tag: i32, source: i32, a: bool, b: bool) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_sp_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_mem_time_gt_invalidate")] fn rs_cb_sp_timer_invalidate(t: *mut GameTimer);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_mem_time_gt_valid")] fn rs_cb_sp_timer_valid(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_sp_timer_elapsed(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_mem_time_gt_GetRemainingTime")] fn rs_cb_sp_timer_remaining(t: *mut GameTimer) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_engine_misc_frand")] fn rs_cb_sp_frand() -> f32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rand")] fn rs_cb_sp_rand() -> i32;
        fn rs_cb_sp_combat_is_busy(c: *mut Character) -> bool;
        fn rs_cb_sp_combat_set_special_skill(c: *mut Character, skill: i32);
        fn rs_cb_sp_test_defense(c: *mut u8, opp: *mut u8) -> bool;
        fn rs_cb_sp_resolve_hit_vs(c: *mut u8, opp: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ai_is_mode")] fn rs_cb_sp_ai_is_mode(s: *mut ai_state, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ai_set_mode")] fn rs_cb_sp_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ai_go_idle")] fn rs_cb_sp_ai_go_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ai_count_attackers")] fn rs_cb_sp_ai_count_attackers(s: *mut ai_state) -> i32;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_am_follow_path")] fn rs_cb_sp_ai_follow_path(s: *mut ai_state, speed: f32) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ai_path_find_new")] fn rs_cb_sp_ai_path_find_new(s: *mut ai_state, from: *mut vector3, from_layer: i32, to: *mut vector3, to_layer: i32,
                                     size: i32, cost_bias: f32) -> *mut u8;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_goals_doors_goals_remove_type1")] fn rs_cb_sp_ai_goals_remove_type1(s: *mut ai_state);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ac_combat_approach")] fn rs_cb_sp_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ac_combat_melee_attack")] fn rs_cb_sp_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ac_combat_close_in")] fn rs_cb_sp_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_ac_combat_ranged_attack")] fn rs_cb_sp_ai_combat_ranged_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_vq_v3_normalize_safe")] fn rs_cb_sp_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_vq_v3_random_direction")] fn rs_cb_sp_random_direction(v: *mut vector3);
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_pf_find_nearest_navigable_point")] fn rs_cb_sp_pf_find_nearest_navigable_point(pos: *mut vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_serpent", link_name = "rs_pf_point_is_navigable")] fn rs_cb_sp_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool;
    }
    use crate::glue::cfmt::atoi;

    unsafe fn g() -> *mut serpent_boss {
        addr_of_mut!(serpent)
    }
    /// serpent.handles[i], not bounded (the C++ index runs to num_extra_parts + 1).
    unsafe fn handle_at(i: i32) -> i32 {
        *(addr_of_mut!((*g()).handles) as *mut i32).offset(i as isize)
    }
    unsafe fn part_busy_at(i: i32) -> *mut *mut boss_attack {
        (addr_of_mut!((*g()).part_busy) as *mut *mut boss_attack).offset(i as isize)
    }
    unsafe fn part_i32(field: *mut [i32; 3], i: i32) -> *mut i32 {
        (field as *mut i32).offset(i as isize)
    }
    unsafe fn attack(s: usize, i: usize) -> *mut boss_attack {
        addr_of_mut!((*g()).attacks[s][i])
    }
    unsafe fn on_foot_level() -> bool {
        _stricmp(rs_cb_sp_level_filename(), cstr!("Liangshan")) == 0 || _stricmp(rs_cb_sp_level_filename(), cstr!("Jadetemple")) == 0
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    pub const C_CMD_STAGE: usize = 0;
    pub const C_CMD_UNLINK: usize = 1;
    pub const C_GET_RIDER: usize = 2;
    pub const C_CMD_SOLO: usize = 3;
    pub const C_CMD_COMBAT: usize = 4;
    pub const C_SET_FLINCH: usize = 5;
    pub const C_SPAWN_RIDER: usize = 6;
    pub const C_SETUP_ANIMS: usize = 7;
    pub const C_DEACTIVATE_PARTS: usize = 8;
    pub const C_BOSS_LOAD: usize = 9;
    pub const C_CHECK_STAGE: usize = 10;
    pub const C_UNLOAD: usize = 11;
    pub const C_REMAP_IN: usize = 12;
    pub const C_REMAP_OUT: usize = 13;
    pub const C_SEAT_RIDER: usize = 14;
    pub const C_AI_IDLE: usize = 15;
    pub const C_TARGET_WEIGHT: usize = 16;
    pub const C_PICK_TARGET: usize = 17;
    pub const C_IS_ASLEEP: usize = 18;
    pub const C_IS_BUSY: usize = 19;
    pub const C_IS_BUSY_OR_ASLEEP: usize = 20;
    pub const C_TIMER_A: usize = 21;
    pub const C_TIMER_B: usize = 22;
    pub const C_EVALUATE_TARGET: usize = 23;
    pub const C_CHOOSE_ATTACK: usize = 24;
    pub const C_WANDER_UPDATE: usize = 25;
    pub const C_FREEZE_PARTY: usize = 26;
    pub const C_ILLUSION_START: usize = 27;
    pub const C_ILLUSION_UPDATE: usize = 28;
    pub const C_PLACE_PARTS: usize = 29;
    pub const C_WANDER_START: usize = 30;
    pub const C_UPDATE_ALPHA: usize = 31;
    pub const C_AI_FRAME: usize = 32;
    pub const C_PART_INDEX: usize = 33;
    pub const C_PART_DEACTIVATE: usize = 34;
    pub const C_CHECK_TIMEOUT: usize = 35;
    pub const C_FOOT_ANIMS: usize = 36;
    pub const C_SCRIPT_HOOK: usize = 37;
    pub const C_DISMOUNT: usize = 38;
    pub const C_RIDE_ANIMS: usize = 39;
    pub const C_CUTSCENE_WALK: usize = 40;
    pub const C_WHIP_TEST: usize = 41;
    pub const C_WHIP_RESOLVE: usize = 42;
    pub const C_MOVE_IN_RANGE: usize = 43;
    pub const C_SET_SOLO: usize = 44;
    /// Events: serpent_choose_attack's stage-3 list[cur] with cur == -1 (the C++ reads the stack word before its list;
    /// the Rust reads a zeroed guard entry); a NULL candidate in serpent_pick_target (the C++ leaves its weight
    /// uninitialised; the Rust gives it 0); boss_target_list_build returning more than the C++'s list[5] holds.
    pub const E_CUR_MISSING: usize = 45;
    pub const E_NULL_CANDIDATE: usize = 46;
    pub const E_LIST_OVER: usize = 47;
    pub const C_COUNT: usize = 48;

    rs_counters!(rs_serpent_counters, SpCounters, C_COUNT);

    // ---- The console commands ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_serpent_stage() {
        count(C_CMD_STAGE);
        rs_cb_sp_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 && command_argument_int >= 0 && command_argument_int <= 3 {
            (*g()).target_stage = command_argument_int;
        }
    }

    /// Unlinks rider and mount: the mount's fields first, as the C++ stores them.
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
    pub unsafe extern "C" fn rs_cmd_serpent_unlink() {
        count(C_CMD_UNLINK);
        let c = rs_cb_sp_living_from_handle((*g()).handles[0]);
        if c.is_null() {
            return;
        }
        let m = rs_cb_sp_get_mount(c);
        if m.is_null() {
            return;
        }
        unlink_pair(c, m);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_get_rider() -> *mut Character {
        count(C_GET_RIDER);
        rs_cb_sp_living_from_handle((*g()).handles[0])
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_serpent_solo() {
        count(C_CMD_SOLO);
        let c = rs_serpent_get_rider();
        if !c.is_null() {
            rs_serpent_set_solo(c);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_serpent_combat() {
        count(C_CMD_COMBAT);
        (*g()).combat = 1;
        rs_cb_sp_print_to_console(cstr!("Setting serpent's ai state to combat\n"), 0);
    }

    // ---- Setup -------------------------------------------------------------------------------------------------------

    /// The "stageN_flinch_area" / "stageN_flinch_status" moves into the per-stage slots (the index is not bounded, as in
    /// the C++: the same address arithmetic); stage 3 copies stage 2's. The C++'s message for a bad $Action goes to a
    /// local buffer nothing reads (a dead sprintf), so the Rust does not format it.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_rider_set_flinch(moves: *mut u8) {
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

    unsafe fn set_group4(c: *mut Character, name: *const c_char, a: usize, b: usize, h1: usize, h2: usize) {
        let anim = rs_cb_sp_charinfo_find_anim(ch_info(c), name);
        if anim != -1 {
            fld!(c, a, i32) = anim;
            fld!(c, b, i32) = anim;
            fld!(c, h1, i32) = anim;
            fld!(c, h2, i32) = anim;
        }
    }
    unsafe fn set_group2(c: *mut Character, name: *const c_char, a: usize, b: usize) {
        let anim = rs_cb_sp_charinfo_find_anim(ch_info(c), name);
        if anim != -1 {
            fld!(c, a, i32) = anim;
            fld!(c, b, i32) = anim;
        }
    }
    /// The mounted animations (serpent_spawn_rider, serpent_set_ride_anims): tripped -1, then ready / walk / run.
    unsafe fn ride_anims(c: *mut Character) {
        fld!(c, CH_ANIM_TRIPPED, i32) = -1;
        set_group4(c, cstr!("ride_horse_ready"), CH_ANIM_STAND, CH_ANIM_READY, CH_ANIM_STAND_HURT, CH_ANIM_READY_HURT);
        set_group4(c, cstr!("ride_horse_walk"), CH_ANIM_NORM_WALK, CH_ANIM_WALK, CH_ANIM_NORM_WALK_HURT, CH_ANIM_WALK_HURT);
        set_group4(c, cstr!("ride_horse_run"), CH_ANIM_NORM_RUN, CH_ANIM_RUN, CH_ANIM_NORM_RUN_HURT, CH_ANIM_RUN_HURT);
    }
    /// The walking animations (serpent_setup_anims, serpent_set_foot_anims): ready, ready_hurt, walk, run, tripped.
    unsafe fn foot_anims(c: *mut Character) {
        set_group2(c, cstr!("ready"), CH_ANIM_STAND, CH_ANIM_READY);
        set_group2(c, cstr!("ready_hurt"), CH_ANIM_STAND_HURT, CH_ANIM_READY_HURT);
        set_group4(c, cstr!("walk"), CH_ANIM_NORM_WALK, CH_ANIM_WALK, CH_ANIM_NORM_WALK_HURT, CH_ANIM_WALK_HURT);
        set_group4(c, cstr!("run"), CH_ANIM_NORM_RUN, CH_ANIM_RUN, CH_ANIM_NORM_RUN_HURT, CH_ANIM_RUN_HURT);
        fld!(c, CH_ANIM_TRIPPED, i32) = rs_cb_sp_charinfo_find_anim(ch_info(c), cstr!("tripped_liedown"));
    }

    /// One illusion part at `pos` (species 0x59), inactive and hidden; its handle after the serpent's.
    unsafe fn spawn_part(c: *mut Character, info: i32, pos: &vector3) {
        let p = rs_cb_sp_living_entity_create(CHAR_TYPE_BOSS, info, pos, ch_orient(c), true, fld!(c, CH_LAYER, i32), 0, 0, false);
        if !p.is_null() {
            let gb = g();
            *(addr_of_mut!((*gb).handles) as *mut i32).offset(1 + (*gb).num_extra_parts as isize) = ch_handle(p);
            (*gb).num_extra_parts += 1;
            rs_cb_sp_set_ai_active(p, 0);
            fld!(p, CH_FLAGS, u32) |= CF_HIDDEN;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_spawn_rider(c: *mut Character) {
        count(C_SPAWN_RIDER);
        rs_cb_sp_boss_ensure_mount(c);
        ride_anims(c);
        fld!(c, CH_ATT0_ITEM_TYPE, i32) = rs_cb_sp_item_type_find(cstr!("Fangsickle"));
        fld!(c, CH_ATT0_SLOT, i32) = 10;
        fld!(c, CH_NUM_ATTACHMENTS, i32) = 1;
        let gb = g();
        rs_cb_sp_timer_set(addr_of_mut!((*gb).timer_attack), 0);
        rs_cb_sp_timer_set(addr_of_mut!((*gb).place_timer), 0);
        rs_cb_sp_timer_invalidate(addr_of_mut!((*gb).illusion_active_timer));
        rs_cb_sp_timer_invalidate(addr_of_mut!((*gb).timer_a));
        (*gb).illusion_fx_on = 0;
        (*gb).first_attack = 1;
        (*gb).num_extra_parts = 0;
        let info = rs_cb_sp_charinfo_index_from_species(SPECIES_SERPENT_RIDER);
        let pos = *ch_pos(c);
        let f = ch_fvec(c);
        let front = vector3 { x: pos.x + f.x, y: pos.y + f.y, z: pos.z + f.z };
        spawn_part(c, info, &front);
        let pos = *ch_pos(c);
        let f = ch_fvec(c);
        let back = vector3 { x: pos.x - f.x, y: pos.y - f.y, z: pos.z - f.z };
        spawn_part(c, info, &back);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_setup_anims(c: *mut Character) {
        count(C_SETUP_ANIMS);
        foot_anims(c);
        rs_cb_sp_boss_release_mount(c);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_deactivate_parts(c: *mut Character) {
        count(C_DEACTIVATE_PARTS);
        rs_serpent_setup_anims(c);
        let mut i = 1;
        while i < (*g()).num_extra_parts + 1 {
            let p = rs_cb_sp_living_from_handle(handle_at(i));
            if !p.is_null() {
                rs_boss_part_deactivate(p);
            }
            i += 1;
        }
    }

    /// The first load of a level clears the whole state (has_rider is set before the clear, so the clear leaves it
    /// false, as in the C++); Liangshan and Jadetemple start on foot in stage 3.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_boss_load(self_: *mut ai_state) {
        count(C_BOSS_LOAD);
        let gb = g();
        let o = owner(self_);
        (*gb).dismount_stage_reached = 0;
        (*gb).stage_trigger = 0;
        (*gb).has_rider = if on_foot_level() { 0 } else { 1 };
        if serpent_boss_needs_setup != 1 {
            return;
        }
        serpent_boss_needs_setup = 0;
        core::ptr::write_bytes(gb as *mut u8, 0, size_of::<serpent_boss>());
        (*gb).handles[0] = ch_handle(o);
        (*gb).num_extra_parts = 0;
        if on_foot_level() {
            (*gb).stage = 3;
            (*gb).target_stage = 3;
        } else {
            (*gb).stage = 1;
            (*gb).target_stage = 0;
        }
        serpent_attack_anim_a = 1;
        serpent_attack_anim_e = 2;
        serpent_attack_anim_b = 3;
        serpent_attack_anim_f = 4;
        serpent_attack_anim_d = 5;
        serpent_attack_anim_c = 6;
        serpent_illusion_anim = 7;
        if on_foot_level() {
            rs_serpent_deactivate_parts(o);
        } else {
            rs_serpent_spawn_rider(o);
        }
        for i in 0..BOSS_MAX_THREATS {
            (*gb).threat[i].handle = -1;
        }
        (*gb).num_offense_points = 0;
        for k in 0..10 {
            let name = rs_cb_sp_offense_point_name(k);
            let tag = rs_cb_sp_find_mesh_tag(o, name);
            if tag != -1 {
                let n = (*gb).num_offense_points as isize;
                (*(addr_of_mut!((*gb).offense_points) as *mut offense_point).offset(n)).tag = tag;
                (*gb).num_offense_points += 1;
            }
        }
        rs_cb_sp_boss_ai_parse_table(cstr!("serp_boss.tbl"), 3, addr_of_mut!((*gb).attacks) as *mut [boss_attack; 10],
                                     (*gb).num_offense_points);
        rs_serpent_rider_set_flinch(fld!(ch_info(o), CI_MOVES + 4 * 8, *mut u8));
        if !on_foot_level() {
            rs_serpent_seat_rider(self_);
        }
        serpent_mount = rs_cb_sp_get_mount(o);
    }

    /// The serpent itself only: a forced stage (serpent_stage, the escape cutscene), else by HP.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_check_stage(self_: *mut ai_state) {
        count(C_CHECK_STAGE);
        let o = owner(self_);
        let gb = g();
        if rs_serpent_part_index(o) != 0 {
            return;
        }
        if (*gb).target_stage != 0 {
            if (*gb).stage == (*gb).target_stage {
                return;
            }
            match (*gb).target_stage {
                3 => {
                    rs_serpent_deactivate_parts(o);
                    (*gb).stage = 3;
                }
                2 => {
                    rs_serpent_setup_anims(o);
                    (*gb).stage = 2;
                }
                1 => {
                    rs_serpent_spawn_rider(o);
                    (*gb).stage = 1;
                }
                _ => (*gb).target_stage = 0,
            }
            return;
        }
        let max = rs_cb_sp_get_max_stat(o, 0);
        let frac: f32 = fld!(o, CH_HP, f32) / max as f32;
        if frac < 0.25 {
            if (*gb).stage != 3 {
                rs_serpent_deactivate_parts(o);
                (*gb).stage = 3;
            }
            return;
        }
        if frac < 0.5 {
            if (*gb).stage == 2 {
                return;
            }
            if (*gb).dismount_stage_reached == 0 {
                (*gb).dismount_stage_reached = 1;
                (*gb).stage_trigger = 0;
                return;
            }
            if (*gb).stage_trigger != 0 {
                rs_serpent_setup_anims(o);
                (*gb).stage = 2;
            }
            return;
        }
        if (*gb).stage != 1 {
            rs_serpent_spawn_rider(o);
            (*gb).stage = 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_unload() {
        count(C_UNLOAD);
        serpent_boss_needs_setup = 1;
    }

    /// The rider's stand / walk / run blend entries are remapped to its own slots 0 (3 when the rider is in combat
    /// stance), 4 and 5. The index runs to the set's count (re-read each time), not bounded by the two slots, as in the
    /// C++ (the same addresses).
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_anim_remap_in(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_IN);
        let mount = rs_cb_sp_get_mount(c);
        if mount.is_null() {
            return;
        }
        let mut ready: u32 = 0;
        let r = rs_cb_sp_get_rider(mount);
        if !r.is_null() {
            ready = fld!(r, CH_FLAGS, u32) & CF_COMBAT_READY;
        }
        let gb = g();
        let slot = addr_of_mut!((*gb).remap_slot) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        (*gb).anim_remap_count = *anims;
        let mut i: i32 = 0;
        while i < *anims {
            let a = *anims.offset(1 + i as isize);
            let w = anims.offset(3 + i as isize) as *mut f32;
            if a == fld!(mount, CH_ANIM_STAND, i32) {
                *slot.offset(i as isize) = if ready != 0 { 3 } else { 0 };
                *weight.offset(i as isize) = *w;
            } else if a == fld!(mount, CH_ANIM_WALK, i32) {
                *slot.offset(i as isize) = 4;
                *weight.offset(i as isize) = *w;
            } else if a == fld!(mount, CH_ANIM_RUN, i32) {
                *slot.offset(i as isize) = 5;
                *weight.offset(i as isize) = *w;
            }
            i += 1;
        }
    }

    /// The remapped slots get the character's own loco anims (D6400); the mount is only tested for NULL.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_anim_remap_out(c: *mut Character, anims: *mut i32) {
        count(C_REMAP_OUT);
        let mount = rs_cb_sp_get_mount(c);
        if mount.is_null() {
            return;
        }
        let gb = g();
        let slot = addr_of_mut!((*gb).remap_slot) as *mut i32;
        let weight = addr_of_mut!((*gb).remap_weight) as *mut f32;
        let loco = (c as *mut u8).add(CH_LOCO_ANIMS) as *mut i32;
        let mut i: i32 = 0;
        while i < (*gb).anim_remap_count {
            *anims.offset(1 + i as isize) = *loco.offset(*slot.offset(i as isize) as isize);
            *(anims.offset(3 + i as isize) as *mut f32) = *weight.offset(i as isize);
            i += 1;
        }
    }

    /// Every frame: the mount's random sound, then the rider at the mount's "$sit" tag (or its origin); the mount gets
    /// the rider's target, and the rider's instance the mount's animation time.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_seat_rider(self_: *mut ai_state) -> bool {
        count(C_SEAT_RIDER);
        if !serpent_mount.is_null() {
            rs_cb_sp_boss_rider_random_sound(ch_pos(serpent_mount));
        }
        if (*g()).has_rider != 0 {
            let o = owner(self_);
            let m = rs_cb_sp_get_mount(o);
            if !m.is_null() {
                fld!(m, CH_AI + AI_TARGET, i32) = target(self_);
                // The C++'s `float t` has no initial value; get_set_time(&t, false) writes it.
                let mut t: f32 = 0.0;
                rs_cb_sp_get_set_time(m, &mut t, false);
                rs_cb_sp_get_set_time(o, &mut t, true);
                let tag = rs_cb_sp_find_mesh_tag(m, cstr!("$sit"));
                if tag != -1 {
                    let mut pos = vector3::default();
                    let mut orient = matrix::default();
                    rs_cb_sp_bone_world_transform(m, tag, ch_orient(m), ch_pos(m), &mut orient, &mut pos);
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

    // ---- The attack choice -----------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_ai_idle(self_: *mut ai_state) {
        count(C_AI_IDLE);
        fld!(self_, AI_FLAGS, u32) &= !0x10;
        *part_busy_at(rs_serpent_part_index(owner(self_))) = null_mut();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_target_weight(species: i32) -> f32 {
        count(C_TARGET_WEIGHT);
        match species {
            3 => 0.7,
            0 => 0.3,
            1 | 2 => 0.05,
            _ => 0.02,
        }
    }

    /// A weight per candidate by hero; rand_weighted_index picks. The C++'s weights[5] has no bound and leaves a NULL
    /// candidate's weight uninitialised: the Rust's array has ten entries (rand_weighted_index's own limit) and gives
    /// a NULL candidate 0, counted (E_NULL_CANDIDATE; the lists have characters, Inferred from boss_target_list_build).
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_pick_target(list: *mut boss_target, n: i32) -> i32 {
        count(C_PICK_TARGET);
        let mut weights = [0.0f32; 10];
        let mut i = 0;
        while i < n {
            let c = (*list.offset(i as isize)).character;
            if !c.is_null() {
                if (i as usize) < weights.len() {
                    weights[i as usize] = rs_serpent_target_weight(fld!(ch_info(c), CI_SPECIES, i32));
                }
            } else {
                count(E_NULL_CANDIDATE);
            }
            i += 1;
        }
        rs_cb_sp_rand_weighted_index(weights.as_mut_ptr(), n)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_part_is_asleep(list: *mut boss_target, i: i32) -> bool {
        count(C_IS_ASLEEP);
        if i == -1 {
            return false;
        }
        let t = list.offset(i as isize);
        (*t).flags & TF_ASLEEP != 0
            && (*t).flags & TF_POISONED == 0
            && !(*t).character.is_null()
            && rs_cb_sp_status_time_left((*t).character, STATUS_SLEEP) > 10000
    }

    /// Paralysed, asleep (the caller's flag) or in AI mode (8, 0x2d).
    unsafe fn busy_test(list: *mut boss_target, asleep: bool, i: i32) -> bool {
        if i != -1 {
            let t = list.offset(i as isize);
            let c = (*t).character;
            if (*t).flags & TF_PARALYZED != 0 || asleep {
                return true;
            }
            if !c.is_null() && rs_cb_sp_ai_is_mode(ch_ai(c), AI_STATE_DISABLED, 0x2d) {
                return true;
            }
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_part_is_busy(list: *mut boss_target, asleep: bool, i: i32) -> bool {
        count(C_IS_BUSY);
        busy_test(list, asleep, i)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_part_is_busy_or_asleep(list: *mut boss_target, i: i32) -> bool {
        count(C_IS_BUSY_OR_ASLEEP);
        let asleep = rs_serpent_part_is_asleep(list, i);
        busy_test(list, asleep, i)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_timer_a_set_random(lo: i32, hi: i32) {
        count(C_TIMER_A);
        let f = rs_cb_sp_frand();
        rs_cb_sp_timer_set(addr_of_mut!((*g()).timer_a), maths::random_timeout(lo, hi, f));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_timer_b_set_random(lo: i32, hi: i32) {
        count(C_TIMER_B);
        let f = rs_cb_sp_frand();
        rs_cb_sp_timer_set(addr_of_mut!((*g()).timer_b), maths::random_timeout(lo, hi, f));
    }

    /// The statuses, and in stage 3 the facing and whip tests (the whip is attacks[2][0]).
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_evaluate_target(boss: *mut Character, t: *mut boss_target) {
        count(C_EVALUATE_TARGET);
        let c = (*t).character;
        if c.is_null() {
            return;
        }
        if rs_cb_sp_status_time_left(c, STATUS_SLEEP) > 0 {
            (*t).flags |= TF_ASLEEP;
        }
        if rs_cb_sp_status_time_left((*t).character, STATUS_PARALYZE) > 0 {
            (*t).flags |= TF_PARALYZED;
        }
        if rs_cb_sp_status_time_left((*t).character, STATUS_POISON) > 0 {
            (*t).flags |= TF_POISONED;
        }
        if rs_cb_sp_status_time_left((*t).character, STATUS_SILENCE) > 0 {
            (*t).flags |= TF_SILENCED;
        }
        if rs_cb_sp_status_time_left((*t).character, STATUS_BLIND) > 0 {
            (*t).flags |= TF_BLIND;
        }
        if (*g()).stage != 3 {
            return;
        }
        if rs_cb_sp_ai_is_mode(ch_ai((*t).character), AI_STATE_DISABLED, 0x2d) {
            (*t).flags |= TF_DISABLED;
        }
        let tc = (*t).character;
        let a = *ch_pos(tc);
        let b = *ch_pos(boss);
        let mut dir = vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z };
        dir.y = 0.0;
        rs_cb_sp_normalize_safe(&mut dir);
        if -maths::dot_f32(arr(dir), arr(ch_fvec((*t).character))) > 0.707 && maths::dot_f32(arr(dir), arr(ch_fvec(boss))) > 0.0 {
            (*t).flags |= TF_BEHIND;
        }
        let gb = g();
        if rs_cb_sp_distance_between_edges(boss, (*t).character, true, -1) < (*gb).attacks[2][0].range_max
            && maths::dot_f32(arr(dir), arr(ch_fvec(boss))) > (*gb).attacks[2][0].cos_max_angle
        {
            (*t).flags |= TF_WHIP;
        }
    }

    /// Returns 0 out of combat, 5 while the part is busy, 1 for a wander (pending sub-mode 0x20), else 3 after choosing
    /// the move of this part and ai_set_mode(3, 0x16). FIXED_BUILD G213: after a new stage-1 target the asleep test
    /// takes the new candidate's index (the 64-bit build compiles the fix).
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_choose_attack(self_: *mut ai_state) -> i32 {
        count(C_CHOOSE_ATTACK);
        let gb = g();
        if (*gb).combat == 0 {
            return 0;
        }
        let o = owner(self_);
        let idx = rs_serpent_part_index(o);
        if rs_cb_sp_combat_is_busy(o) && !(*part_busy_at(idx)).is_null() {
            return 5;
        }
        if rs_cb_sp_ai_is_mode(ch_ai(o), AI_STATE_COMBAT, 0x38)
            || rs_cb_sp_ai_is_mode(ch_ai(o), AI_STATE_COMBAT, 0x39)
            || rs_cb_sp_ai_is_mode(ch_ai(o), AI_STATE_COMBAT, 0x20)
        {
            return 5;
        }
        let busy_slot = part_busy_at(idx);
        if !(*busy_slot).is_null() {
            return 5;
        }

        let mut i: i32 = 0;
        while i < (*gb).num_offense_points {
            let op = (addr_of_mut!((*gb).offense_points) as *mut offense_point).offset(i as isize);
            let mut tag_orient = matrix::default();
            let mut tag_pos = vector3::default();
            rs_cb_sp_bone_world_transform(o, (*op).tag, ch_orient(o), ch_pos(o), &mut tag_orient, &mut tag_pos);
            (*op).up = tag_orient.uvec;
            let co = *((o as *mut u8).add(CH_CENTRE) as *mut vector3);
            (*op).pos = vector3 { x: tag_pos.x + co.x, y: tag_pos.y + co.y, z: tag_pos.z + co.z };
            i += 1;
        }
        // The C++'s list[5]: boss_target_list_build writes one entry per AI-group member (up to six). The Rust's list
        // has a zeroed guard entry before it (the stage-3 read of list[-1], below) and seven entries.
        let zero = boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0 };
        let mut store = [zero; 8];
        let list = store.as_mut_ptr().add(1);
        let n = rs_cb_sp_boss_target_list_build(o, list, addr_of_mut!((*gb).threat) as *mut boss_threat);
        if n > 5 {
            count(E_LIST_OVER);
        }
        let mut cur = rs_cb_sp_boss_target_list_find_b(list, n, target(self_));
        if cur == -1 {
            return 0;
        }
        rs_cb_sp_combat_set_special_skill(o, 0x55);
        if !rs_cb_sp_timer_valid(addr_of_mut!((*gb).timer_a)) {
            rs_serpent_timer_a_set_random(20000, 30000);
            rs_serpent_timer_b_set_random(5000, 10000);
        }
        let a_elapsed = rs_cb_sp_timer_elapsed(addr_of_mut!((*gb).timer_a));
        let mut tc = rs_cb_sp_living_from_handle(target(self_));
        if !tc.is_null() && fld!(tc, CH_FLAGS, u32) & CF_DEAD != 0 {
            tc = null_mut();
        }
        let threat = addr_of_mut!((*gb).threat) as *mut boss_threat;
        let ptarget = part_i32(addr_of_mut!((*gb).part_target), idx);
        let pmove = part_i32(addr_of_mut!((*gb).part_move), idx);
        let pcount = part_i32(addr_of_mut!((*gb).part_attack_count), idx);
        let mut h: i32;

        if (*gb).stage == 1 {
            let mut asleep = rs_serpent_part_is_asleep(list, cur);
            let mut busy = rs_serpent_part_is_busy(list, asleep, cur);
            let special = rs_cb_sp_timer_elapsed(addr_of_mut!((*gb).timer_attack));
            let mut first = false;
            if (*gb).first_attack == 1 {
                first = true;
                (*gb).first_attack = 0;
            }
            if (special || first) && (!busy || rs_cb_sp_frand() >= 0.3 || first) {
                let k = rs_serpent_pick_target(list, n);
                h = target(self_);
                if k != -1 {
                    h = ch_handle((*list.offset(k as isize)).character);
                }
                rs_serpent_timer_a_set_random(10000, 15000);
                *ptarget = h;
                *pmove = 0xbc;
                *busy_slot = attack(0, 2);
            } else {
                if rs_cb_sp_timer_elapsed(addr_of_mut!((*gb).timer_b)) {
                    if rs_cb_sp_ai_count_attackers(self_) > 1 {
                        (*gb).pending_submode = 0x20;
                        return 1;
                    }
                    rs_serpent_timer_b_set_random(5000, 10000);
                }
                h = target(self_);
                if (a_elapsed && (!busy || rs_cb_sp_frand() >= 0.2)) || tc.is_null() {
                    let p = rs_cb_sp_boss_target_list_pick(list, n, threat, target(self_), false, 0);
                    if p != -1 {
                        h = p;
                        rs_serpent_timer_a_set_random(20000, 30000);
                        cur = rs_cb_sp_boss_target_list_find_b(list, n, p);
                        // FIXED_BUILD G213 SerpentSleepTest: the new candidate's index.
                        asleep = rs_serpent_part_is_asleep(list, cur);
                        busy = rs_serpent_part_is_busy(list, asleep, cur);
                    }
                }
                if *pcount < 2 && rs_cb_sp_frand() > 0.5 && !busy {
                    *ptarget = h;
                    *pcount += 1;
                    *pmove = 0xba;
                    *busy_slot = attack(0, 0);
                } else {
                    if asleep && n > 1 && rs_cb_sp_frand() < 0.9 {
                        let p = rs_cb_sp_boss_target_list_pick(list, n, threat, target(self_), true, 0);
                        if p != -1 {
                            h = p;
                            rs_serpent_timer_a_set_random(20000, 30000);
                        }
                    }
                    *pcount = 0;
                    *ptarget = h;
                    *pmove = 0xbb;
                    *busy_slot = attack(0, 1);
                }
            }
        } else if (*gb).stage == 2 {
            h = target(self_);
            if idx == 0 && a_elapsed {
                if !rs_serpent_part_is_busy_or_asleep(list, cur) || rs_cb_sp_frand() >= 0.85 {
                    let p = rs_cb_sp_boss_target_list_pick(list, n, threat, h, false, 0);
                    if p != -1 {
                        h = p;
                        rs_serpent_timer_a_set_random(20000, 30000);
                    }
                }
            }
            cur = rs_cb_sp_boss_target_list_find_b(list, n, h);
            *ptarget = target(self_);
            if *pcount < 2 && rs_cb_sp_frand() > 0.5 && rs_serpent_part_is_busy_or_asleep(list, cur) {
                *ptarget = h;
                *pcount += 1;
                *pmove = serpent_attack_anim_a;
                *busy_slot = attack(1, 1);
                rs_cb_sp_combat_set_special_skill(o, 0x50);
            } else {
                *pcount = 0;
                *ptarget = h;
                if rs_cb_sp_frand() < 0.2 {
                    *pmove = serpent_attack_anim_e;
                    *busy_slot = attack(1, 0);
                    rs_cb_sp_combat_set_special_skill(o, 0x50);
                } else {
                    *pmove = serpent_attack_anim_b;
                    *busy_slot = attack(1, 2);
                }
            }
        } else {
            h = target(self_);
            if a_elapsed {
                if (*list.offset(cur as isize)).flags & TF_PARALYZED == 0 || rs_cb_sp_frand() >= 0.2 {
                    let p = rs_cb_sp_boss_target_list_pick(list, n, threat, target(self_), false, 0);
                    if p != -1 {
                        h = p;
                        rs_serpent_timer_a_set_random(20000, 30000);
                    }
                }
            }
            cur = rs_cb_sp_boss_target_list_find_b(list, n, h);
            let mut in_whip: i32 = 0;
            let mut k = 0;
            while k < n {
                if (*list.offset(k as isize)).flags & TF_WHIP != 0 {
                    in_whip += 1;
                }
                k += 1;
            }
            // cur -1 (h not in the list; not seen in the game, Inferred: h is the target or a pick from the list): the
            // C++ reads the stack word before its list, the Rust the zeroed guard entry.
            if cur == -1 {
                count(E_CUR_MISSING);
            }
            let f = (*list.offset(cur as isize)).flags;
            let can_rear = f & TF_BEHIND != 0 && f & TF_DISABLED == 0;
            let can_front = f & TF_DISABLED == 0;
            let mut weights = [0.0f32; 4];
            weights[0] = 5.0;
            *ptarget = h;
            weights[1] = if can_rear { 1.0 } else { 0.0 };
            weights[2] = (in_whip as f64 + 1.0) as f32;
            weights[3] = if can_front { 2.0 } else { 0.0 };
            let mut w = rs_cb_sp_rand_weighted_index(weights.as_mut_ptr(), 4);
            if w == -1 {
                w = rs_cb_sp_rand() % 4;
            }
            match w {
                0 => {
                    *pmove = serpent_attack_anim_b;
                    *busy_slot = attack(2, 3);
                }
                1 => {
                    *pmove = serpent_attack_anim_d;
                    *busy_slot = attack(2, 2);
                    rs_cb_sp_combat_set_special_skill(o, 0x52);
                }
                2 => {
                    *pmove = serpent_attack_anim_f;
                    *busy_slot = attack(2, 0);
                    rs_cb_sp_combat_set_special_skill(o, 0x53);
                }
                3 => {
                    *pmove = serpent_attack_anim_c;
                    *busy_slot = attack(2, 1);
                    rs_cb_sp_combat_set_special_skill(o, 0x51);
                }
                _ => {}
            }
        }
        rs_cb_sp_ai_set_mode(self_, AI_STATE_COMBAT, 0x16);
        3
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_wander_update(self_: *mut ai_state) {
        count(C_WANDER_UPDATE);
        if !rs_cb_sp_ai_follow_path(self_, 0.0) || rs_cb_sp_timer_elapsed(addr_of_mut!((*g()).wander_timer)) {
            rs_serpent_timer_b_set_random(5000, 10000);
            rs_cb_sp_ai_set_mode(self_, AI_STATE_COMBAT, 0x16);
        }
    }

    // ---- The illusion ------------------------------------------------------------------------------------------------

    /// The party drops its attack goals and thinks again at once.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_illusion_freeze_party() {
        count(C_FREEZE_PARTY);
        let gr = fld!(cur_character, CH_AI + AI_GROUP, *mut u8);
        if gr.is_null() {
            return;
        }
        let members = gr.add(GR_MEMBERS) as *mut i32;
        let mut i = 0;
        while i < fld!(gr, GR_COUNT, i32) {
            let m = rs_cb_sp_living_from_handle(*members.offset(i as isize));
            if !m.is_null() {
                rs_cb_sp_ai_goals_remove_type1(ch_ai(m));
                rs_cb_sp_ai_go_idle(ch_ai(m));
            }
            i += 1;
        }
        rs_cb_sp_timer_set(gr.add(GR_TIMER) as *mut GameTimer, 0);
    }

    /// Sub-mode 0x38 (the serpent only; a part that gets here is deactivated). The loop over the old parts stops one
    /// short (i < num_extra_parts), as in the C++.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_illusion_start(self_: *mut ai_state) {
        count(C_ILLUSION_START);
        let gb = g();
        let o = owner(self_);
        if ch_handle(o) != (*gb).handles[0] {
            rs_boss_part_deactivate(o);
            return;
        }
        let at = addr_of_mut!((*gb).illusion_active_timer);
        if !rs_cb_sp_timer_valid(at) {
            let mut i = 1;
            while i < (*gb).num_extra_parts {
                let p = rs_cb_sp_living_from_handle(handle_at(i));
                if !p.is_null() {
                    rs_boss_part_deactivate(p);
                }
                i += 1;
            }
            let m = rs_cb_sp_find_move(o, 0, serpent_illusion_anim);
            // play_move's move argument is an int: the 64-bit build passes the pointer's low 32 bits.
            if !m.is_null() && rs_cb_sp_play_move(o, m as usize as u32 as i32, 1.0, true, true, false) == -1 {
                rs_cb_sp_ai_go_idle(self_);
                return;
            }
            rs_cb_sp_fx_attach_to_character(cstr!("Serp-illusion.vfx"), ch_handle(o), -1, -1, false, false);
            rs_cb_sp_timer_set(at, maths::illusion_timeout(rs_cb_sp_get_anim_length(o, 0)));
            return;
        }
        let rem = rs_cb_sp_timer_remaining(at);
        if rem > 2000 {
            return;
        }
        if rem > 0 {
            ch_set_alpha(o, maths::fade_out_alpha(rem) as u8);
            return;
        }
        ch_set_alpha(o, 0);
        rs_cb_sp_timer_invalidate(at);
        (*gb).illusion_fx_on = 0;
        let mut i = 0;
        while i < (*gb).num_extra_parts + 1 {
            let p = rs_cb_sp_living_from_handle(handle_at(i));
            if !p.is_null() {
                fld!(p, CH_FLAGS, u32) |= CF_UNTARGETABLE;
            }
            i += 1;
        }
        rs_serpent_illusion_freeze_party();
        rs_cb_sp_ai_set_mode(self_, AI_STATE_COMBAT, 0x39);
    }

    /// Sub-mode 0x39: the three at serpent_place_parts' points, invisible, fading in with the effect, then targetable.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_illusion_update(self_: *mut ai_state) {
        count(C_ILLUSION_UPDATE);
        let gb = g();
        let o = owner(self_);
        if ch_handle(o) == (*gb).handles[0] {
            let at = addr_of_mut!((*gb).illusion_active_timer);
            let parts = |gb: *mut serpent_boss| (*gb).num_extra_parts + 1;
            if !rs_cb_sp_timer_valid(at) {
                rs_cb_sp_timer_set(at, 3400);
                (*gb).illusion_fx_on = 0;
                let mut i = 0;
                while i < parts(gb) {
                    let p = rs_cb_sp_living_from_handle(handle_at(i));
                    if !p.is_null() {
                        *ch_pos(p) = *(addr_of_mut!((*gb).part_pos) as *mut vector3).offset(i as isize);
                        if i != 0 {
                            rs_cb_sp_set_ai_active(p, 1);
                        }
                        rs_cb_sp_find_ground(p);
                        ch_set_alpha(p, 0);
                    }
                    i += 1;
                }
            }
            let rem = rs_cb_sp_timer_remaining(at);
            if rem > 2000 {
                let mut i = 0;
                while i < parts(gb) {
                    let p = rs_cb_sp_living_from_handle(handle_at(i));
                    if !p.is_null() {
                        ch_set_alpha(p, 0);
                    }
                    i += 1;
                }
                return;
            }
            if rem > 300 {
                let start_fx = (*gb).illusion_fx_on == 0;
                let mut i = 0;
                while i < parts(gb) {
                    let p = rs_cb_sp_living_from_handle(handle_at(i));
                    if !p.is_null() {
                        if start_fx {
                            rs_cb_sp_fx_attach_to_character(cstr!("Serp-illusion.vfx"), ch_handle(p), -1, -1, false, false);
                        }
                        if i != 0 {
                            rs_cb_sp_set_ai_active(p, 1);
                        }
                    }
                    i += 1;
                }
                (*gb).illusion_fx_on = 1;
                let mut i = 0;
                while i < parts(gb) {
                    let p = rs_cb_sp_living_from_handle(handle_at(i));
                    if !p.is_null() {
                        if rem < 1300 {
                            let base = if i != 0 { 230 } else { 255 };
                            ch_set_alpha(p, maths::fade_in_alpha(rem, base) as u8);
                        } else {
                            ch_set_alpha(p, 1);
                        }
                    }
                    i += 1;
                }
                return;
            }
            if rem > 0 && 300 >= rem {
                let mut i = 0;
                while i < parts(gb) {
                    let p = rs_cb_sp_living_from_handle(handle_at(i));
                    if !p.is_null() {
                        ch_set_alpha(p, if i != 0 { 230 } else { 255 });
                        fld!(p, CH_FLAGS, u32) &= !(CF_UNTARGETABLE | CF_HIDDEN);
                    }
                    i += 1;
                }
                rs_cb_sp_timer_set(addr_of_mut!((*gb).illusion_timer), 8000);
                return;
            }
            let mut i = 0;
            while i < parts(gb) {
                let p = rs_cb_sp_living_from_handle(handle_at(i));
                if !p.is_null() {
                    fld!(p, CH_FLAGS, u32) &= !(CF_UNTARGETABLE | CF_HIDDEN);
                    ch_set_alpha(p, if i != 0 { 230 } else { 255 });
                }
                i += 1;
            }
            rs_cb_sp_timer_set(addr_of_mut!((*gb).illusion_timer), 8000);
            rs_cb_sp_timer_invalidate(at);
        }
        rs_cb_sp_ai_go_idle(self_);
    }

    /// Sub-mode 0x38 setup: a point within 4 m of the serpent for each of the three, at least 2.5 m from the earlier
    /// ones (four retries each).
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_place_parts(self_: *mut ai_state) -> bool {
        count(C_PLACE_PARTS);
        let gb = g();
        let o = owner(self_);
        let pos_arr = addr_of_mut!((*gb).part_pos) as *mut vector3;
        let mut ok = true;
        let mut i: i32 = 0;
        while i < (*gb).num_extra_parts + 1 {
            let mut tries = 4;
            let mut placed;
            loop {
                placed = true;
                let mut p = vector3::default();
                rs_cb_sp_random_direction(&mut p);
                p.x *= 4.0;
                p.y *= 4.0;
                p.z *= 4.0;
                let op = *ch_pos(o);
                p.x += op.x;
                p.y += op.y;
                p.z += op.z;
                rs_cb_sp_pf_find_nearest_navigable_point(&mut p, ch_size(o), fld!(o, CH_LAYER, i32));
                *pos_arr.offset(i as isize) = p;
                let mut j = i - 1;
                while j >= 0 {
                    let q = *pos_arr.offset(j as isize);
                    let d = [p.x - q.x, 0.0, p.z - q.z];
                    if maths::dot_f32(d, d) < 6.25 {
                        placed = false;
                        break;
                    }
                    j -= 1;
                }
                if placed {
                    break;
                }
                let t = tries;
                tries -= 1;
                if t == 0 {
                    break;
                }
            }
            ok &= placed;
            i += 1;
        }
        if ok {
            rs_cb_sp_timer_invalidate(addr_of_mut!((*gb).illusion_active_timer));
            rs_cb_sp_timer_set(addr_of_mut!((*gb).place_timer), 10000);
            return true;
        }
        rs_cb_sp_timer_set(addr_of_mut!((*gb).place_timer), 500);
        false
    }

    /// A navigable point 7-10 m away with a path; the mount travels it (AI mode 11). Eight tries.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_wander_start(self_: *mut ai_state) -> bool {
        count(C_WANDER_START);
        let gb = g();
        let o = owner(self_);
        let mut tries = 8;
        loop {
            let t = tries;
            tries -= 1;
            if t == 0 {
                break;
            }
            let mut p = vector3::default();
            rs_cb_sp_random_direction(&mut p);
            p.x *= 10.0;
            p.y *= 10.0;
            p.z *= 10.0;
            let op = *ch_pos(o);
            p.x += op.x;
            p.y += op.y;
            p.z += op.z;
            if rs_cb_sp_pf_point_is_navigable(&p, ch_size(o), fld!(o, CH_LAYER, i32)) {
                let op = *ch_pos(o);
                let d = [p.x - op.x, 0.0, p.z - op.z];
                if maths::dot_f32(d, d) > 49.0
                    && !rs_cb_sp_ai_path_find_new(self_, ch_pos(o), fld!(o, CH_LAYER, i32), &mut p, fld!(o, CH_LAYER, i32),
                                                  ch_size(o), 0.0)
                        .is_null()
                {
                    let m = rs_cb_sp_get_mount(o);
                    if !m.is_null() {
                        rs_cb_sp_ai_set_mode(ch_ai(m), AI_STATE_MOUNT_TRAVEL, -1);
                        rs_cb_sp_timer_set(addr_of_mut!((*gb).wander_timer), 5000);
                        return true;
                    }
                }
            }
        }
        rs_cb_sp_timer_set(addr_of_mut!((*gb).timer_b), 500);
        false
    }

    /// The copies are drawn at alpha 230, the serpent opaque, except while the serpent's illusion runs.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_part_update_alpha(c: *mut Character) {
        count(C_UPDATE_ALPHA);
        if rs_cb_sp_character_is_serpent_part(c) {
            let s = rs_cb_sp_living_from_handle((*g()).handles[0]);
            if !s.is_null()
                && (rs_cb_sp_ai_is_mode(ch_ai(s), AI_STATE_COMBAT, 0x39) || rs_cb_sp_ai_is_mode(ch_ai(s), AI_STATE_COMBAT, 0x38))
            {
                return;
            }
        }
        let a = if rs_cb_sp_character_is_serpent_part(c) { 230 } else { 255 };
        ch_set_alpha(c, a);
    }

    /// Every frame of a serpent part in combat.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_ai_frame(self_: *mut ai_state) {
        count(C_AI_FRAME);
        let gb = g();
        let o = owner(self_);
        let mut t = rs_cb_sp_living_from_handle(target(self_));
        if !t.is_null() && fld!(t, CH_FLAGS, u32) & CF_HIDDEN != 0 {
            t = null_mut();
        }
        let r = rs_serpent_choose_attack(self_);
        match r {
            0 => {
                rs_cb_sp_ai_go_idle(self_);
                return;
            }
            1 => {
                if (*gb).pending_submode == 0x38 {
                    if !rs_serpent_place_parts(self_) {
                        return;
                    }
                    rs_cb_sp_ai_set_mode(self_, AI_STATE_COMBAT, 0x38);
                } else if (*gb).pending_submode == 0x20 {
                    if !rs_serpent_wander_start(self_) {
                        return;
                    }
                    rs_serpent_timer_b_set_random(15000, 25000);
                    rs_cb_sp_ai_set_mode(self_, AI_STATE_COMBAT, 0x20);
                }
            }
            _ => {}
        }
        let part_target = *part_i32(addr_of_mut!((*gb).part_target), rs_serpent_part_index(o));
        if part_target != target(self_) {
            fld!(self_, AI_TARGET, i32) = part_target;
            fld!(o, CH_COMBAT + CB_TARGET, i32) = target(self_);
            fld!(self_, AI_FLAGS, u32) |= 0x10;
            t = rs_cb_sp_living_from_handle(target(self_));
        }
        if t.is_null() || fld!(t, CH_FLAGS, u32) & CF_HIDDEN != 0 {
            rs_cb_sp_ai_go_idle(self_);
            return;
        }
        fld!(self_, AI_ATTACK_RANGE, f32) = 1.5;
        if r == 3 {
            rs_cb_sp_ai_combat_approach(self_, t);
        }
        rs_serpent_part_update_alpha(o);
        match fld!(self_, AI_SUBMODE, i32) {
            15 => rs_cb_sp_ai_combat_melee_attack(self_, t),
            22 | 23 => rs_cb_sp_ai_combat_close_in(self_, t),
            0x20 => rs_serpent_wander_update(self_),
            16 => rs_cb_sp_ai_combat_ranged_attack(self_, t),
            0x38 => rs_serpent_illusion_start(self_),
            0x39 => rs_serpent_illusion_update(self_),
            _ => {}
        }
    }

    /// 0 for the serpent and for a character that is no part.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_part_index(c: *mut Character) -> i32 {
        count(C_PART_INDEX);
        let mut i = 0;
        while i < (*g()).num_extra_parts + 1 {
            if ch_handle(c) == handle_at(i) {
                return i;
            }
            i += 1;
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_part_deactivate(c: *mut Character) {
        count(C_PART_DEACTIVATE);
        rs_cb_sp_set_ai_active(c, 0);
        fld!(c, CH_FLAGS, u32) |= CF_UNTARGETABLE | CF_HIDDEN;
        rs_cb_sp_ai_go_idle(ch_ai(c));
    }

    /// A visible copy vanishes when the illusion timer runs out.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_part_check_timeout(self_: *mut ai_state) {
        count(C_CHECK_TIMEOUT);
        let o = owner(self_);
        let gb = g();
        if ch_handle(o) != (*gb).handles[0]
            && fld!(o, CH_FLAGS, u32) & CF_HIDDEN == 0
            && rs_cb_sp_timer_elapsed(addr_of_mut!((*gb).illusion_timer))
        {
            rs_boss_part_deactivate(o);
        }
    }

    // ---- Animation sets ------------------------------------------------------------------------------------------------

    /// The dismount (boss_set_foot_anims): stage 3.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_set_foot_anims(c: *mut Character) {
        count(C_FOOT_ANIMS);
        let gb = g();
        (*gb).has_rider = 0;
        foot_anims(c);
        rs_cb_sp_clear_state_anims(c);
        rs_cb_sp_clear_action_anims(c);
        rs_cb_sp_update_locomotion_anim(c);
        (*gb).stage = 3;
        (*gb).target_stage = 3;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_script_hook(_c: *mut Character) {
        count(C_SCRIPT_HOOK);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_dismount(c: *mut Character) {
        count(C_DISMOUNT);
        let m = rs_cb_sp_get_mount(c);
        if m.is_null() {
            return;
        }
        unlink_pair(c, m);
    }

    /// boss_set_ride_anims: back on the mount, stage 1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_set_ride_anims(c: *mut Character) {
        count(C_RIDE_ANIMS);
        ride_anims(c);
        rs_cb_sp_boss_ensure_mount(c);
        let gb = g();
        (*gb).target_stage = 1;
        (*gb).stage = 1;
        rs_cb_sp_clear_state_anims(c);
        rs_cb_sp_clear_action_anims(c);
        rs_cb_sp_update_locomotion_anim(c);
        (*gb).has_rider = 1;
    }

    /// cutscene_start_special_cases: the rider walks in its stand slots.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_set_cutscene_walk_anim() {
        count(C_CUTSCENE_WALK);
        let c = rs_cb_sp_living_from_handle((*g()).handles[0]);
        if c.is_null() {
            return;
        }
        set_group4(c, cstr!("ride_horse_walk"), CH_ANIM_STAND, CH_ANIM_READY, CH_ANIM_STAND_HURT, CH_ANIM_READY_HURT);
    }

    // ---- The whip ------------------------------------------------------------------------------------------------------

    /// The party members in the whip's reach and angle whose defence roll fails. As in the C++: the member is not
    /// NULL-checked, and whip_hits[5] is not bounded (a sixth hit writes the next field; the same address arithmetic).
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_whip_test(boss: *mut Character) -> bool {
        count(C_WHIP_TEST);
        let gb = g();
        (*gb).whip_hit_count = 0;
        let gr = fld!(cur_character, CH_AI + AI_GROUP, *mut u8);
        if !gr.is_null() {
            let members = gr.add(GR_MEMBERS) as *mut i32;
            let mut i = 0;
            while i < fld!(gr, GR_COUNT, i32) {
                let m = rs_cb_sp_living_from_handle(*members.offset(i as isize));
                let d = rs_cb_sp_distance_between_edges(boss, m, true, -1);
                let mp = *ch_pos(m);
                let bp = *ch_pos(boss);
                let mut dir = vector3 { x: mp.x - bp.x, y: 0.0, z: mp.z - bp.z };
                rs_cb_sp_normalize_safe(&mut dir);
                if d < (*gb).attacks[2][0].range_max
                    && maths::dot_f64(arr(dir), arr(ch_fvec(boss))) > (*gb).attacks[2][0].cos_max_angle as f64
                    && rs_cb_sp_test_defense(ch_combat(boss), ch_combat(m))
                {
                    let hits = addr_of_mut!((*gb).whip_hits) as *mut i32;
                    *hits.offset((*gb).whip_hit_count as isize) = *members.offset(i as isize);
                    (*gb).whip_hit_count += 1;
                }
                i += 1;
            }
        }
        (*gb).whip_hit_count > 0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_whip_resolve_hit(boss: *mut Character) {
        count(C_WHIP_RESOLVE);
        let gb = g();
        let hits = addr_of_mut!((*gb).whip_hits) as *mut i32;
        let mut i = 0;
        while i < (*gb).whip_hit_count {
            let c = rs_cb_sp_living_from_handle(*hits.offset(i as isize));
            if !c.is_null() {
                rs_cb_sp_resolve_hit_vs(ch_combat(boss), ch_combat(c));
            }
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_move_in_range(boss: *mut Character, t: *mut Character) -> bool {
        count(C_MOVE_IN_RANGE);
        let idx = rs_serpent_part_index(boss);
        if idx >= 0 && idx < SERPENT_MAX_PARTS {
            return rs_cb_sp_boss_move_target_in_range(boss, t, *part_busy_at(idx));
        }
        false
    }

    /// cmd_serpent_solo, the level scripts: on foot in stage 3, the two parts deleted, combat on.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_set_solo(rider: *mut Character) {
        count(C_SET_SOLO);
        rs_cb_sp_rider_unlink_mount(rider);
        fld!(rider, CH_FLAGS, u32) |= CF_COMBAT_READY;
        rs_serpent_set_foot_anims(rider);
        rs_cb_sp_process_anim(rider, 0.0);
        rs_cb_sp_find_ground(rider);
        for i in 0..2 {
            let p = rs_cb_sp_living_from_handle((*g()).handles[1 + i]);
            if !p.is_null() {
                fld!(p, CH_OBJ_FLAGS, u32) = (fld!(p, CH_OBJ_FLAGS, u32) & !1) | 4;
            }
        }
        let gb = g();
        (*gb).combat = 1;
        (*gb).stage = 3;
        (*gb).target_stage = 3;
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn timeout_product_in_f64() {
        assert_eq!(random_timeout(5000, 10000, 0.0), 5000);
        // some frand() value k / 32768 where an f32 product would round across an integer and the f64 one does not
        let found = (0..32768u32).any(|k| {
            let f = k as f32 / 32768.0;
            random_timeout(0, 30000, f) != (f * 30000.0f32) as i32
        });
        assert!(found, "the f32 product never differs: the test does not see the evaluation width");
    }

    #[test]
    fn illusion_timeout_in_f64() {
        assert_eq!(illusion_timeout(2.0), 3000);
        // a length whose f32 product rounds to an integer the f64 product lies below (truncation differs)
        let found = (1..200000u32).any(|k| {
            let len = k as f32 / 4096.0;
            illusion_timeout(len) != 1000 - (len * -1000.0f32) as i32
        });
        assert!(found, "the f32 product never differs: the test does not see the evaluation width");
    }

    #[test]
    fn dot_rounds_before_the_compare() {
        // len_sq just below 6.25 in f64 that rounds to 6.25 in f32: the C++ (inline len_sq returns float) says "not <".
        let x = f32::from_bits(2.5f32.to_bits() - 1);
        let found = (1..20000u32).any(|k| {
            let d = [x, 0.0, k as f32 * 1e-7];
            dot_f64(d, d) < 6.25 && !(dot_f32(d, d) < 6.25)
        });
        assert!(found, "no sliver found: the test does not see where the rounding happens");
        // and the whip's written-out sum stays f64: a value between cos and its f32 neighbour decides there
        let a = [0.6f32, 0.0, 0.8f32];
        assert_eq!(dot_f64(a, a), (0.6f32 as f64).powi(2) + (0.8f32 as f64).powi(2));
    }

    #[test]
    fn fades() {
        assert_eq!(fade_out_alpha(2000), 255);
        assert_eq!(fade_out_alpha(1000), 1);
        assert_eq!(fade_out_alpha(1), 1);
        assert_eq!(fade_in_alpha(1299, 255), 255 + (999 * 255) / -1000);
        assert_eq!(fade_in_alpha(301, 230), 230 - 0);
        assert_eq!(fade_in_alpha(-5000, 230), 230 + (-5300 * 230) / -1000);
    }
}
