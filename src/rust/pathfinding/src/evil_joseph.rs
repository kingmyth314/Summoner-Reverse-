//! Round 4 of the parallel Rust port (2026-12-15): two units of Sum.exe, one module `evil_joseph`:
//! - the Evil Joseph boss ("dark Joseph", species 0xc9; game/unnamed_evil_joseph_0x4c3470.cpp, 0x4c3470-0x4c4167) and
//!   his four helpers, with the two functions other bosses share (`boss_target_list_find`, `boss_resurrect_full`);
//! - the camera sequences (game/unnamed_cutscene_camera_0x493e50.cpp, 0x493e50-0x494696): `camera_sequence::get_state`,
//!   the cutscene camera shot's `read_track` and `sample`, the blend sequence's `time_left` and `advance`, and
//!   `cutscene_camera_tracks_clear`.
//!
//! Each export `rs_evil_joseph_<name>` behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined). The float expressions of more than one
//! operation are evaluated in f64 and rounded where the C++ rounds, as read in the clang x64 objects (2026-12-15):
//! - evil_joseph_set_attack_timer: `(double)frand() * (double)(max - min)`, truncated (cvttsd2si);
//! - evil_joseph_filter_target: `fov_range * 0.9f > dist` in f64 (the constant widened from the float 0.9f);
//! - evil_joseph_pick_helper_summon: `dd = dx * dx` in f32 (a float local), `(float)sqrt(dd + dz * dz)` with the sum
//!   in f64 (clang compares the unrounded root against 4 - 2^-23, which is the same test); the midpoint and the
//!   scattered point are vector3 operators (one f32 operation per component);
//! - cutscene_camera_sequence::read_track: `(int)(d * 4800.0f)`, `(short)(q * 16383.0f)`, `(signed char)(f * 127.0f)`
//!   and `(signed char)(f * 2.54f)` are cvttsd2si of the f64 product, then the low bits; `fov = f * 1.6949153f` is one
//!   f32 product;
//! - cutscene_camera_sequence::sample (FIXED_BUILD G3 form): `(float)(unsigned)(clock - start) * 0.001f + offset` in
//!   f64 after the u32 -> f32 conversion, rounded once; the clamps are selects (a NaN keeps t); `(int)(t * 4800.0f)`;
//! - camera_blend_sequence::time_left: `blend_out + blend_in + hold - elapsed` in f64; advance: the total in f64, the
//!   `up` sum in f32, the ramp-down `1 - (elapsed - up) / blend_out` in f64, the angle unwraps compared in f64 against
//!   the widened 3.1415927f, the three angle mixes in f64 rounded at set_from_angles' arguments, the position mix per
//!   component in f32.
//!
//! All data stays C++'s: `evil_joseph` (the boss's state object), its nine move pointers, the four loose words,
//! `evil_joseph_loaded`, the four key pools of the camera shots and their counts. Character, ai_state, char_info,
//! navpoint, effect_object, the camera shot and the blend are read through byte offsets (the same numbers are
//! static_asserts in src/decomp/include/engine/rust/evil_joseph_rust.h); the state object and the small boss records
//! are `#[repr(C)]` mirrors with compile-time asserts. The anim_track key pointers are PTR32 in the 64-bit build
//! (4-byte fields, zero-extended): stored and read as u32 here, as the C++ does. Every call out of the units goes
//! through an `extern "C"` shim `rs_evil_joseph_cb_*` (src/decomp/modern/rust_evil_joseph.cpp); calls between the
//! units' own functions are plain Rust calls.
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the units that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::{cvtt, sqrt_f64};
    /// evil_joseph_set_attack_timer: `min + (int)(frand() * (max - min))` (the product in f64, the int sums wrapping).
    #[inline]
    pub fn random_timeout(min: i32, max: i32, frand: f32) -> i32 {
        min.wrapping_add(cvtt(frand as f64 * max.wrapping_sub(min) as f64))
    }
    /// evil_joseph_filter_target: `fov_range * 0.9f > dist` in f64.
    #[inline]
    pub fn in_filter_range(fov_range: f32, dist: f32) -> bool {
        fov_range as f64 * (0.9f32 as f64) > dist as f64
    }
    /// evil_joseph_pick_helper_summon: `(float)sqrt(dx * dx + dz * dz) < 4.0f` with dx * dx rounded to f32 first.
    #[inline]
    pub fn summon_too_close(dx: f32, dz: f32) -> bool {
        let dd = dx * dx;
        (sqrt_f64(dd as f64 + dz as f64 * dz as f64) as f32) < 4.0
    }
    /// read_track: `(int)(d * 4800.0f)` (the f64 product truncated).
    #[inline]
    pub fn ticks(d: f32) -> i32 {
        cvtt(d as f64 * 4800.0)
    }
    /// read_track: `(short)(q * 16383.0f)`.
    #[inline]
    pub fn quat_short(q: f32) -> i16 {
        cvtt(q as f64 * 16383.0) as i16
    }
    /// read_track: `(signed char)(f * 127.0f)`.
    #[inline]
    pub fn tangent_byte(f: f32) -> i8 {
        cvtt(f as f64 * 127.0) as i8
    }
    /// read_track: `(signed char)(f * 2.54f)` (2.54f widened).
    #[inline]
    pub fn ease_byte(f: f32) -> i8 {
        cvtt(f as f64 * (2.54f32 as f64)) as i8
    }
    /// sample (FIXED_BUILD G3): `(float)(unsigned)(now - start) * 0.001f + offset`, rounded once.
    #[inline]
    pub fn shot_time(now: u32, start: u32, offset: f32) -> f32 {
        let e = now.wrapping_sub(start) as f32;
        (e as f64 * (0.001f32 as f64) + offset as f64) as f32
    }
    /// sample (shipped form, Inferred from the source: not built for the 64-bit player build):
    /// `((float)now - start) * 0.001f + offset`.
    #[inline]
    pub fn shot_time_shipped(now: u32, start: u32, offset: f32) -> f32 {
        ((now as f32 as f64 - start as f32 as f64) * (0.001f32 as f64) + offset as f64) as f32
    }
    /// camera_blend_sequence::time_left: `blend_out + blend_in + hold - elapsed` in f64.
    #[inline]
    pub fn time_left(elapsed: f32, hold: f32, blend_in: f32, blend_out: f32) -> f32 {
        (((blend_out as f64 + blend_in as f64) + hold as f64) - elapsed as f64) as f32
    }
    /// advance: the total `hold + blend_in + blend_out` in f64, rounded.
    #[inline]
    pub fn blend_total(hold: f32, blend_in: f32, blend_out: f32) -> f32 {
        ((hold as f64 + blend_in as f64) + blend_out as f64) as f32
    }
    /// advance: the ramp-down `1 - (elapsed - up) / blend_out` in f64, rounded.
    #[inline]
    pub fn ramp_down(elapsed: f32, up: f32, blend_out: f32) -> f32 {
        (1.0 - (elapsed as f64 - up as f64) / blend_out as f64) as f32
    }
    /// advance: `a - b > 3.1415927f` in f64.
    #[inline]
    pub fn beyond_pi(a: f32, b: f32) -> bool {
        a as f64 - b as f64 > (3.1415927f32 as f64)
    }
    /// advance: `a * u + b * w` in f64, rounded at the argument.
    #[inline]
    pub fn mix(a: f32, u: f32, b: f32, w: f32) -> f32 {
        (a as f64 * u as f64 + b as f64 * w as f64) as f32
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
    pub struct quaternion {
        pub x: f32,
        pub y: f32,
        pub z: f32,
        pub w: f32,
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
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct boss_offense_point {
        pub tag: i32,
        pub dir: vector3,
        pub pos: vector3,
    }
    /// Opaque: a Character (read through the CH_* offsets).
    #[repr(C)]
    pub struct Character {
        _opaque: [u8; 0],
    }
    /// Opaque: the ai_state sub-object (Character +0x348).
    #[repr(C)]
    pub struct ai_state {
        _opaque: [u8; 0],
    }
    /// Opaque: a File (vsdk/vfile/file.h), read through the shims only.
    #[repr(C)]
    pub struct File {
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
    /// The Evil Joseph's fight state `evil_joseph` (engine/ai/boss_ai.h, D10504; 0x358 bytes in the 64-bit build).
    #[repr(C)]
    pub struct evil_joseph_boss {
        pub combat_enabled: u8,
        pub _pad001: [u8; 3],
        pub threat: [boss_threat; 5],
        pub num_offense_points: i32,
        pub offense_points: [boss_offense_point; 10],
        pub moves: [[boss_attack; 10]; 1],
        pub current_move: *mut boss_attack,
        pub _unk2dc: i32,
        pub target_handle: i32,
        pub attack_timer: GameTimer,
        pub attack_move_id: i32,
        pub summon_handle: i32,
        pub helpers: [i32; 4],
        pub summon_pos: vector3,
        pub resurrect_count: i32,
        pub helper_index: i32,
        pub teleport_index: i32,
        pub _unk318: [i32; 3],
        pub teleports: [*mut u8; 5],
        pub _unk338: i32,
        pub _unk33c: i32,
    }
    const _: () = {
        assert!(size_of::<boss_attack>() == 0x20 && size_of::<boss_threat>() == 0x18);
        assert!(size_of::<boss_target>() == 0x18 && offset_of!(boss_target, dist) == 8 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<boss_offense_point>() == 0x1c);
        assert!(size_of::<evil_joseph_boss>() == 0x358);
        assert!(offset_of!(evil_joseph_boss, threat) == 4 && offset_of!(evil_joseph_boss, num_offense_points) == 0x7c);
        assert!(offset_of!(evil_joseph_boss, offense_points) == 0x80 && offset_of!(evil_joseph_boss, moves) == 0x198);
        assert!(offset_of!(evil_joseph_boss, current_move) == 0x2d8 && offset_of!(evil_joseph_boss, target_handle) == 0x2e4);
        assert!(offset_of!(evil_joseph_boss, attack_timer) == 0x2e8 && offset_of!(evil_joseph_boss, attack_move_id) == 0x2ec);
        assert!(offset_of!(evil_joseph_boss, summon_handle) == 0x2f0 && offset_of!(evil_joseph_boss, helpers) == 0x2f4);
        assert!(offset_of!(evil_joseph_boss, summon_pos) == 0x304 && offset_of!(evil_joseph_boss, resurrect_count) == 0x310);
        assert!(offset_of!(evil_joseph_boss, helper_index) == 0x314 && offset_of!(evil_joseph_boss, teleport_index) == 0x318);
        assert!(offset_of!(evil_joseph_boss, teleports) == 0x328 && offset_of!(evil_joseph_boss, _unk338) == 0x350);
        assert!(offset_of!(evil_joseph_boss, _unk33c) == 0x354);
        assert!(size_of::<quaternion>() == 16);
    };

    // Byte offsets of the C++ records the units read (64-bit build; asserted in evil_joseph_rust.h).
    const CH_POS: usize = 0x1c;
    const CH_ORIENT: usize = 0x48;
    const CH_FVEC: usize = 0x60; // orient.fvec
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_INSTANCE: usize = 0x328;
    const CH_FLAGS: usize = 0x340;
    const CH_COMBAT_TARGET: usize = 0x5a8 + 8;
    const CH_COMBAT_STATE: usize = 0x5a8 + 0x20;
    const CH_HP: usize = 0x65c;
    const CH_LAYER: usize = 0x6f0;
    const CH_INFO: usize = 0x788;
    const CH_NUM_ATTACHMENTS: usize = 0x798;
    const CH_ATTACH0_SLOT: usize = 0x79c;
    const CH_ATTACH0_ITEM: usize = 0x7a0;
    const AI_SUBMODE: usize = 4;
    const AI_OWNER: usize = 0x50;
    const CI_SIZE: usize = 0xe4;
    const CI_FOV_RANGE: usize = 0x2c0;
    const NAV_POS: usize = 0x14;
    const NAV_LAYER: usize = 0x20;
    const FX_HANDLE: usize = 0x90;
    const FX_NEXT: usize = 0xa8;
    const FX_INSTANCE: usize = 0xb8;
    const FX_KIND: usize = 0xc0;
    const FX_OWNER: usize = 0xd0;
    // The cutscene camera shot (0x78 bytes) and its anim_track (+0x18).
    const SH_FOV: usize = 0xc;
    const SH_START: usize = 0x10;
    const SH_END: usize = 0x14;
    const SH_TRACK: usize = 0x18;
    const TR_NUM_POS: usize = SH_TRACK;
    const TR_NUM_ROT: usize = SH_TRACK + 2;
    const TR_POS_KEYS: usize = SH_TRACK + 8;
    const TR_ROT_KEYS: usize = SH_TRACK + 0xc;
    const TR_POS_AUX_A: usize = SH_TRACK + 0x14;
    const TR_POS_AUX_B: usize = SH_TRACK + 0x18;
    const TR_ROT_AUX_A: usize = SH_TRACK + 0x1c;
    const TR_ROT_AUX_B: usize = SH_TRACK + 0x20;
    const SH_POS: usize = 0x44;
    const SH_ORIENT: usize = 0x50;
    const POS_KEY_SIZE: u32 = 0x28;
    const ROT_KEY_SIZE: u32 = 0x14;
    // The blend sequence (0x88 bytes) and the camera.
    const BL_STATE: usize = 8;
    const BL_ELAPSED: usize = 0xc;
    const BL_HOLD: usize = 0x10;
    const BL_IN: usize = 0x14;
    const BL_OUT: usize = 0x18;
    const BL_POS: usize = 0x1c;
    const BL_ORIENT: usize = 0x28;
    const BL_CAM: usize = 0x50;
    const BL_TARGET_POS: usize = 0x58;
    const BL_TARGET_ORIENT: usize = 0x64;
    const CAM_EYE_POS: usize = 0x1b4;
    const CAM_VIEW_ORIENT: usize = 0x294;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const AI_STATE_COMBAT: i32 = 3;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_GET_FAR: i32 = 0x17;
    const AIS_FOLLOW_PATH: i32 = 0x20;
    const SPECIES: [i32; 4] = [0xc0, 0xca, 0xcb, 0xb0];
    const TELEPORT_NUMBERS: [i32; 5] = [2, 3, 1, 5, 6];
    const POS_POOL: i32 = 250; // CUTSCENE_CAM_POS_KEYS
    const ROT_POOL: i32 = 250; // CUTSCENE_CAM_ROT_KEYS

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

    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    unsafe fn ch_pos(c: *mut Character) -> *mut vector3 {
        (c as *mut u8).add(CH_POS) as *mut vector3
    }
    unsafe fn ch_flags(c: *mut Character) -> u32 {
        fld!(c, CH_FLAGS, u32)
    }
    unsafe fn ch_info(c: *mut Character) -> *mut u8 {
        fld!(c, CH_INFO, *mut u8)
    }
    /// The 64-bit build's PTR32 field: the low 32 bits of the address, read back zero-extended.
    fn ptr32(p: *mut u8) -> u32 {
        p as usize as u32
    }
    fn from32(v: u32) -> *mut u8 {
        v as usize as *mut u8
    }
    /// One summon spell of a helper: 0x5c, 0x5e, 0x5f or 0x60 (EJ_IS_SUMMON_SPELL).
    fn is_summon_spell(s: i32) -> bool {
        s == 0x5c || (s > 0x5d && s <= 0x60)
    }

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        static mut evil_joseph: evil_joseph_boss;
        static mut evil_joseph_move_0: *mut boss_attack;
        static mut evil_joseph_move_1: *mut boss_attack;
        static mut evil_joseph_move_2: *mut boss_attack;
        static mut evil_joseph_move_3: *mut boss_attack;
        static mut evil_joseph_move_4: *mut boss_attack;
        static mut evil_joseph_move_5: *mut boss_attack;
        static mut evil_joseph_move_6: *mut boss_attack;
        static mut evil_joseph_move_7: *mut boss_attack;
        static mut evil_joseph_move_8: *mut boss_attack;
        static mut evil_joseph_248b9a8: i32;
        static mut evil_joseph_248b9ac: i32;
        static mut evil_joseph_248b9b0: i32;
        static mut evil_joseph_loaded: u8;
        static mut cur_character: *mut Character;
        static mut fx_active_list: u8; // the effect list's sentinel: only its address is used
        static mut cutscene_cam_keys40: u8; // anim_pos_key[250]: only the address is used
        static mut cutscene_cam_keys20: u8; // anim_rot_key[250]
        static mut cutscene_cam_keys12: u8; // vector3[500]
        static mut cutscene_cam_keys8: u8; // cquat[500]
        static mut cutscene_cam_keys40_count: i32;
        static mut cutscene_cam_keys20_count: i32;
        static mut cutscene_cam_keys12_count: i32;
        static mut cutscene_cam_keys8_count: i32;

        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_engine_misc_print_to_console")] fn rs_evil_joseph_cb_print_to_console(text: *const c_char, flags: i32);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_characterinfo_charinfo_find_by_species")] fn rs_evil_joseph_cb_charinfo_find_by_species(species: i32) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_living_entity_create")] fn rs_evil_joseph_cb_living_entity_create(type_: i32, info: i32, pos: *const vector3, orient: *const u8, a: bool,
                                                  layer: i32, level: i32, unused: i32, placed: bool) -> *mut Character;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_char_motion_set_ai_active")] fn rs_evil_joseph_cb_set_ai_active(c: *mut Character, on: i32);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_char_motion_get_current_move")] fn rs_evil_joseph_cb_get_current_move(c: *mut Character) -> *mut u8;
        fn rs_evil_joseph_cb_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_characterinfo_offense_point_name")] fn rs_evil_joseph_cb_offense_point_name(i: i32) -> *const c_char;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_item_type_find")] fn rs_evil_joseph_cb_item_type_find(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ls_common_navpoint_find")] fn rs_evil_joseph_cb_navpoint_find(name: *const c_char) -> *mut u8;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_tables_game_frame_boss_ai_parse_table")] fn rs_evil_joseph_cb_boss_ai_parse_table(name: *const c_char, stages: i32, table: *mut boss_attack, n: i32);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_living_from_handle")] fn rs_evil_joseph_cb_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_obj_from_handle")] fn rs_evil_joseph_cb_obj_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ai_enter_combat")] fn rs_evil_joseph_cb_ai_enter_combat(s: *mut ai_state);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ai_go_idle")] fn rs_evil_joseph_cb_ai_go_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ac_combat_approach")] fn rs_evil_joseph_cb_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ai_path_find_new")] fn rs_evil_joseph_cb_ai_path_find_new(s: *mut ai_state, from: *mut vector3, from_layer: i32, to: *mut vector3,
                                              to_layer: i32, size: i32, f: f32) -> *mut u8;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ai_set_mode")] fn rs_evil_joseph_cb_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_am_follow_path")] fn rs_evil_joseph_cb_ai_follow_path(s: *mut ai_state, speed: f32) -> bool;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ac_combat_melee_attack")] fn rs_evil_joseph_cb_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ac_combat_close_in")] fn rs_evil_joseph_cb_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        fn rs_evil_joseph_cb_combat_is_busy(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_mem_time_gt_elapsed")] fn rs_evil_joseph_cb_timer_elapsed(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_evil_joseph_cb_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_boss_target_list_build")] fn rs_evil_joseph_cb_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_boss_target_list_pick")] fn rs_evil_joseph_cb_boss_target_list_pick(list: *mut boss_target, count: i32, table: *mut boss_threat, cur: i32,
                                                   exclude_cur: bool, mask: u32) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_char_harm_get_max_stat")] fn rs_evil_joseph_cb_get_max_stat(c: *mut Character, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rand")] fn rs_evil_joseph_cb_rand() -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_engine_misc_frand")] fn rs_evil_joseph_cb_frand() -> f32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_engine_misc_frand_range")] fn rs_evil_joseph_cb_frand_range(lo: f32, hi: f32) -> f32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_vq_v3_random_direction")] fn rs_evil_joseph_cb_random_direction(v: *mut vector3);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_vq_v3_normalize_safe")] fn rs_evil_joseph_cb_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_pf_point_is_navigable")] fn rs_evil_joseph_cb_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_char_harm_perform_spell_cast")] fn rs_evil_joseph_cb_perform_spell_cast(c: *mut Character, spell: i32, arg: bool) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_char_motion_get_move_effect")] fn rs_evil_joseph_cb_get_move_effect(c: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_vfx_get_time_left")] fn rs_evil_joseph_cb_vfx_time_left(inst: *mut u8) -> f32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_char_harm_resurrect")] fn rs_evil_joseph_cb_resurrect(c: *mut Character);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ci_clear_state_anims")] fn rs_evil_joseph_cb_clear_state_anims(inst: *mut u8);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ci_clear_action_anims")] fn rs_evil_joseph_cb_clear_action_anims(inst: *mut u8);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_char_motion_update_locomotion_anim")] fn rs_evil_joseph_cb_update_locomotion_anim(c: *mut Character);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_ci_process")] fn rs_evil_joseph_cb_instance_process(inst: *mut u8, dt: f32, culled: bool, lod: i32);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_object_life_spell_cast_execute")] fn rs_evil_joseph_cb_spell_cast_execute(caster: *mut Character, spell: i32, target: i32, pos: *mut vector3, layer: i32,
                                                a: i32, source_type: i32, b: i32);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_fx_fx_destroy")] fn rs_evil_joseph_cb_fx_destroy(handle: i32);
        // the camera shot and the blend
        fn rs_evil_joseph_cb_file_read_float(f: *mut File) -> f32;
        fn rs_evil_joseph_cb_file_read_int(f: *mut File) -> i32;
        fn rs_evil_joseph_cb_file_read_vector(f: *mut File, v: *mut vector3);
        fn rs_evil_joseph_cb_file_read_quaternion(f: *mut File, q: *mut quaternion);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_engine_misc_init_tangents")] fn rs_evil_joseph_cb_track_init_tangents(track: *mut u8, looped: bool);
        fn rs_evil_joseph_cb_track_get_position(track: *mut u8, time: i32, out: *mut vector3);
        fn rs_evil_joseph_cb_track_get_rotation(track: *mut u8, time: i32, squad: bool, out: *mut quaternion);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_vq_q_to_matrix_b")] fn rs_evil_joseph_cb_quat_to_matrix_b(q: *const quaternion, m: *mut u8);
        fn rs_evil_joseph_cb_cutscene_clock() -> u32;
        fn rs_evil_joseph_cb_cutscene_start_time() -> u32;
        fn rs_evil_joseph_cb_cutscene_time_offset() -> f32;
        fn rs_evil_joseph_cb_g3_fixed() -> bool;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_engine_misc_tcb_ease")] fn rs_evil_joseph_cb_tcb_ease(t: f32, a: f32, b: f32) -> f32;
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_matrix_extract_angles")] fn rs_evil_joseph_cb_extract_angles(m: *const u8, p: *mut f32, b: *mut f32, h: *mut f32);
        #[cfg_attr(feature = "retired_evil_joseph", link_name = "rs_matrix_set_from_angles")] fn rs_evil_joseph_cb_set_from_angles(m: *mut u8, p: f32, b: f32, h: f32);
    }

    // ---- The counters (the glue's report reads them; the order of evil_joseph_rust.h) ---------------------------------

    pub const C_CMD_DARKJO_COMBAT: usize = 0;
    pub const C_SPAWN_HELPERS: usize = 1;
    pub const C_BOSS_LOAD: usize = 2;
    pub const C_FIND_TELEPORTS: usize = 3;
    pub const C_INIT_MOVE_TABLES: usize = 4;
    pub const C_UNLOAD: usize = 5;
    pub const C_AI_IDLE: usize = 6;
    pub const C_AI_FRAME: usize = 7;
    pub const C_CAST_SPECIAL: usize = 8;
    pub const C_SELECT_ACTION: usize = 9;
    pub const C_LIST_FIND: usize = 10;
    pub const C_SET_ATTACK_TIMER: usize = 11;
    pub const C_PICK_HELPER_SUMMON: usize = 12;
    pub const C_CHECK_STAGE: usize = 13;
    pub const C_CHECK_STAGE_B: usize = 14;
    pub const C_RESURRECT_FULL: usize = 15;
    pub const C_FIRE_ATTACK: usize = 16;
    pub const C_FILTER_TARGET: usize = 17;
    pub const C_GET_ATTACK_MOVE_ID: usize = 18;
    pub const C_DESTROY_EFFECTS: usize = 19;
    pub const C_CAM_GET_STATE: usize = 20;
    pub const C_CAM_READ_TRACK: usize = 21;
    pub const C_CAM_SAMPLE: usize = 22;
    pub const C_CAM_TIME_LEFT: usize = 23;
    pub const C_CAM_ADVANCE: usize = 24;
    pub const C_CAM_TRACKS_CLEAR: usize = 25;
    pub const C_FUNCTIONS: usize = 26;
    /// Events: boss_target_list_build gave more than five candidates (the C++'s list[5] overflows its stack).
    pub const EV_LIST6: usize = C_FUNCTIONS;
    /// read_track handed out a position key past its pools (the C++ writes past them as well: same addresses here).
    pub const EV_POS_POOL: usize = C_FUNCTIONS + 1;
    /// The same for a rotation key.
    pub const EV_ROT_POOL: usize = C_FUNCTIONS + 2;
    pub const C_COUNT: usize = C_FUNCTIONS + 3;
    rs_counters!(rs_evil_joseph_counters, EjCounters, C_COUNT);

    // =================================================================================================================
    // Evil Joseph (game/unnamed_evil_joseph_0x4c3470.cpp)
    // =================================================================================================================

    unsafe fn ej() -> *mut evil_joseph_boss {
        addr_of_mut!(evil_joseph)
    }

    /// 0x4c34e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cmd_darkjo_combat() {
        count(C_CMD_DARKJO_COMBAT);
        (*ej()).combat_enabled = 1;
        rs_evil_joseph_cb_print_to_console(cstr!("Setting dark joseph's ai state to combat\n"), 0);
    }

    /// 0x4c3500: the four helpers one unit in front of the boss, inactive and hidden; the handles packed.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_spawn_helpers(boss: *mut Character) {
        count(C_SPAWN_HELPERS);
        let mut handle = addr_of_mut!((*ej()).helpers) as *mut i32;
        for &sp in SPECIES.iter() {
            let info = rs_evil_joseph_cb_charinfo_find_by_species(sp);
            let p = *ch_pos(boss);
            let f = fld!(boss, CH_FVEC, vector3);
            let pos = vector3 { x: p.x + f.x, y: p.y + f.y, z: p.z + f.z };
            let layer = fld!(boss, CH_LAYER, i32);
            let c = rs_evil_joseph_cb_living_entity_create(5, info, &pos, (boss as *mut u8).add(CH_ORIENT), true, layer, 0, 0, false);
            if !c.is_null() {
                *handle = fld!(c, CH_HANDLE, i32);
                handle = handle.add(1);
                rs_evil_joseph_cb_set_ai_active(c, 0);
                fld!(c, CH_FLAGS, u32) |= CF_HIDDEN;
            }
        }
    }

    /// 0x4c35e0 (ai_state member): once per level.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_boss_load(self_: *mut ai_state) {
        count(C_BOSS_LOAD);
        if evil_joseph_loaded != 0 {
            return;
        }
        evil_joseph_loaded = 1;
        evil_joseph_248b9a8 = 1;
        evil_joseph_248b9ac = 1;
        let e = ej();
        (*e).target_handle = -1;
        for i in 0..5 {
            (*e).threat[i].handle = -1;
        }
        (*e).num_offense_points = 0;
        for i in 0..10 {
            let name = rs_evil_joseph_cb_offense_point_name(i);
            let tag = rs_evil_joseph_cb_find_mesh_tag(owner(self_), name);
            if tag != -1 {
                // the index is the count (at most 10, the array's size)
                let n = (*e).num_offense_points as isize;
                let p = (addr_of_mut!((*e).offense_points) as *mut boss_offense_point).offset(n);
                (*p).tag = tag;
                (*e).num_offense_points += 1;
            }
        }
        let o = owner(self_);
        fld!(o, CH_ATTACH0_ITEM, i32) = rs_evil_joseph_cb_item_type_find(cstr!("Sword of Summoners"));
        let o = owner(self_);
        fld!(o, CH_ATTACH0_SLOT, i32) = 0;
        let o = owner(self_);
        fld!(o, CH_NUM_ATTACHMENTS, i32) = 1;
        find_teleports();
        (*e).teleport_index = -1;
        init_move_tables();
        fld!(owner(self_), CH_FLAGS, u32) |= CF_COMBAT_READY;
        fld!(owner(self_), CH_FLAGS, u32) |= CF_HIDDEN;
        rs_evil_joseph_cb_boss_ai_parse_table(cstr!("darkjo_boss.tbl"), 1, addr_of_mut!((*e).moves) as *mut boss_attack,
                                              (*e).num_offense_points);
        (*e).resurrect_count = 0;
        rs_evil_joseph_spawn_helpers(owner(self_));
        (*e).helper_index = -1;
        (*e)._unk33c = -1;
        (*e)._unk338 = -1;
    }

    unsafe fn find_teleports() {
        count(C_FIND_TELEPORTS);
        let mut name = [0u8; 16];
        for (i, &n) in TELEPORT_NUMBERS.iter().enumerate() {
            // sprintf(name, "$tele_0%d", n): one digit here
            let s = b"$tele_0";
            name[..7].copy_from_slice(s);
            name[7] = b'0' + n as u8;
            name[8] = 0;
            (*ej()).teleports[i] = rs_evil_joseph_cb_navpoint_find(name.as_ptr() as *const c_char);
        }
    }
    /// 0x4c3720: the teleport navpoints ("$tele_02", 03, 01, 05, 06).
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_find_teleports() {
        find_teleports();
    }

    unsafe fn init_move_tables() {
        count(C_INIT_MOVE_TABLES);
        let m = addr_of_mut!((*ej()).moves) as *mut boss_attack;
        evil_joseph_move_0 = m;
        evil_joseph_move_1 = m.add(1);
        evil_joseph_move_2 = m.add(2);
        evil_joseph_move_3 = m.add(3);
        evil_joseph_move_4 = m.add(4);
        evil_joseph_move_5 = m.add(5);
        evil_joseph_move_6 = m.add(6);
        evil_joseph_move_7 = m.add(7);
        evil_joseph_move_8 = m.add(8);
    }
    /// 0x4c3790
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_init_move_tables() {
        init_move_tables();
    }

    /// 0x4c37f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_unload() {
        count(C_UNLOAD);
        evil_joseph_loaded = 0;
    }

    /// 0x4c3800 (ai_state member): the combat flag also makes the boss visible.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_ai_idle(self_: *mut ai_state) {
        count(C_AI_IDLE);
        if rs_evil_joseph_cb_get_current_move(owner(self_)).is_null() && fld!(owner(self_), CH_COMBAT_STATE, i32) != 0 {
            fld!(owner(self_), CH_COMBAT_STATE, i32) = 0;
            return;
        }
        let e = ej();
        if (*e).combat_enabled == 1 {
            (*e).current_move = null_mut();
            (*e)._unk33c = -1;
            (*e)._unk338 = -1;
            fld!(owner(self_), CH_FLAGS, u32) &= !CF_HIDDEN;
            rs_evil_joseph_cb_ai_enter_combat(self_);
        }
    }

    /// 0x4c3860 (ai_state member)
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_ai_frame(self_: *mut ai_state) {
        count(C_AI_FRAME);
        let result = select_action(self_);
        let e = ej();
        let mut target = rs_evil_joseph_cb_living_from_handle((*e).target_handle);
        fld!(owner(self_), CH_COMBAT_TARGET, i32) = (*e).target_handle;
        if !target.is_null() && ch_flags(target) & CF_HIDDEN != 0 {
            target = null_mut();
        }
        if target.is_null() && fld!(self_, AI_SUBMODE, i32) != AIS_FOLLOW_PATH {
            rs_evil_joseph_cb_ai_go_idle(self_);
            return;
        }
        if result == 4 {
            return;
        }
        if result == 3 {
            rs_evil_joseph_cb_ai_combat_approach(self_, target);
        } else if result == 1 {
            let o = owner(self_);
            // teleports[teleport_index] (the index is 1..4 here: select_action set it)
            let tp = (addr_of_mut!((*e).teleports) as *mut *mut u8).offset((*e).teleport_index as isize);
            let nav = *tp;
            rs_evil_joseph_cb_ai_path_find_new(self_, ch_pos(o), fld!(o, CH_LAYER, i32), nav.add(NAV_POS) as *mut vector3,
                                               fld!(nav, NAV_LAYER, i32), fld!(ch_info(o), CI_SIZE, i32), 0.0);
            rs_evil_joseph_cb_ai_set_mode(self_, AI_STATE_COMBAT, AIS_FOLLOW_PATH);
        }
        match fld!(self_, AI_SUBMODE, i32) {
            AIS_CLOSE_COMBAT => rs_evil_joseph_cb_ai_combat_melee_attack(self_, target),
            AIS_FOLLOW_PATH => {
                if !rs_evil_joseph_cb_ai_follow_path(self_, 0.0) {
                    rs_evil_joseph_cb_ai_go_idle(self_);
                }
            }
            AIS_GET_CLOSE | AIS_GET_FAR => rs_evil_joseph_cb_ai_combat_close_in(self_, target),
            _ => {}
        }
    }

    /// 0x4c3980: the helper summons are cast directly.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cast_special(c: *mut Character, _anim: i32) -> bool {
        count(C_CAST_SPECIAL);
        let m = (*ej()).current_move;
        if m.is_null() {
            return false;
        }
        let spell = (*m).spell;
        if !is_summon_spell(spell) {
            return false;
        }
        rs_evil_joseph_cb_perform_spell_cast(c, spell, false);
        true
    }

    unsafe fn list_find(list: *mut boss_target, count_: i32, handle: i32) -> i32 {
        let mut i = 0;
        while i < count_ {
            let c = (*list.offset(i as isize)).character;
            if fld!(c, CH_HANDLE, i32) == handle {
                return i;
            }
            i += 1;
        }
        -1
    }

    unsafe fn select_action(self_: *mut ai_state) -> i32 {
        count(C_SELECT_ACTION);
        if fld!(self_, AI_SUBMODE, i32) == AIS_FOLLOW_PATH {
            return 5;
        }
        let o = owner(self_);
        let moving = !rs_evil_joseph_cb_get_current_move(o).is_null();
        let mut busy = rs_evil_joseph_cb_combat_is_busy(owner(self_));
        if !moving && busy {
            busy = moving;
            fld!(owner(self_), CH_COMBAT_STATE, i32) = 0;
        }
        let e = ej();
        let mut target = rs_evil_joseph_cb_living_from_handle((*e).target_handle);
        if !target.is_null() && ch_flags(target) & CF_DEAD != 0 {
            target = null_mut();
        }
        if target.is_null() {
            (*e).current_move = null_mut();
            evil_joseph_248b9b0 = 0;
        }
        if busy {
            return if (*e).current_move.is_null() { 0 } else { 5 };
        }
        if !(*e).current_move.is_null() {
            return 5;
        }
        let timer_up = rs_evil_joseph_cb_timer_elapsed(addr_of_mut!((*e).attack_timer));
        // The C++'s list has five entries (boss_target list[BOSS_MAX_THREATS]); boss_target_list_build writes one per
        // candidate, up to six (an AI group): the Rust's has eight, and a sixth is counted.
        let mut list = [boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0 }; 8];
        let lp = list.as_mut_ptr();
        let threat = addr_of_mut!((*e).threat) as *mut boss_threat;
        let n = rs_evil_joseph_cb_boss_target_list_build(owner(self_), lp, threat);
        if n > 5 {
            count(EV_LIST6);
        }
        if timer_up || target.is_null() {
            (*e).target_handle = rs_evil_joseph_cb_boss_target_list_pick(lp, n, threat, (*e).target_handle, false, 1);
            if (*e).target_handle != -1 {
                rs_evil_joseph_cb_living_from_handle((*e).target_handle);
                set_attack_timer(20000, 30000);
            } else {
                return 0;
            }
        }
        let o = owner(self_);
        let hp = fld!(o, CH_HP, f32);
        let frac = hp / rs_evil_joseph_cb_get_max_stat(owner(self_), 0) as f32;
        let bands: [(f32, i32); 4] = [(0.2, 4), (0.4, 3), (0.6, 2), (0.8, 1)];
        for &(limit, idx) in bands.iter() {
            if frac < limit {
                if (*e).teleport_index != idx {
                    (*e).teleport_index = idx;
                    return 1;
                }
                break;
            }
        }
        let index = list_find(lp, n, (*e).target_handle);
        if index != -1 && (*lp.offset(index as isize)).flags & 1 == 0 {
            let h = rs_evil_joseph_cb_boss_target_list_pick(lp, n, threat, (*e).target_handle, false, 1);
            if h == -1 {
                return 0;
            }
            (*e).target_handle = h;
        }
        if (*e).resurrect_count == 0 {
            pick_helper_summon(owner(self_));
            if !(*e).current_move.is_null() {
                return 3;
            }
        }
        (*e).current_move = evil_joseph_move_8;
        match rs_evil_joseph_cb_rand() % 3 {
            0 => (*e).attack_move_id = 1,
            1 => (*e).attack_move_id = 2,
            2 => (*e).attack_move_id = 3,
            _ => {}
        }
        3
    }
    /// 0x4c39b0 (ai_state member): 0 no target, 1 walk to the teleport point of the HP band, 3 a new move, 5 keep it.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_ai_select_action(self_: *mut ai_state) -> i32 {
        select_action(self_)
    }

    /// 0x4c3c70: the candidate index of a handle, -1 none (the characters are not NULL-checked).
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_boss_target_list_find(list: *mut boss_target, n: i32, handle: i32) -> i32 {
        count(C_LIST_FIND);
        list_find(list, n, handle)
    }

    unsafe fn set_attack_timer(min_ms: i32, max_ms: i32) {
        count(C_SET_ATTACK_TIMER);
        let f = rs_evil_joseph_cb_frand();
        rs_evil_joseph_cb_timer_set(addr_of_mut!((*ej()).attack_timer), maths::random_timeout(min_ms, max_ms, f));
    }
    /// 0x4c3ca0
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_set_attack_timer(min_ms: i32, max_ms: i32) {
        set_attack_timer(min_ms, max_ms);
    }

    unsafe fn pick_helper_summon(boss: *mut Character) {
        count(C_PICK_HELPER_SUMMON);
        let e = ej();
        let helpers = addr_of_mut!((*e).helpers) as *mut i32;
        (*e).summon_handle = -1;
        (*e).current_move = null_mut();
        let old = (*e).helper_index;
        (*e).helper_index = old.wrapping_add(1);
        // clang compares the old index (`old + 1 < 4` without overflow): the same for every index the game makes
        if (old as i64) < 3 {
            (*e).summon_handle = *helpers.offset(old as isize + 1);
        } else {
            for _ in 0..5 {
                let i = rs_evil_joseph_cb_rand() % 4;
                let c = rs_evil_joseph_cb_living_from_handle(*helpers.offset(i as isize));
                if !c.is_null()
                    && fld!(c, CH_OBJ_FLAGS, u32) & 1 == 0
                    && ch_flags(c) & CF_DEAD == 0
                    && (*e).summon_handle != *helpers.offset(i as isize)
                {
                    (*e).summon_handle = *helpers.offset(i as isize);
                    break;
                }
            }
        }
        if (*e).summon_handle == -1 {
            return;
        }
        (*e).summon_pos = *ch_pos(boss);
        let mut t = rs_evil_joseph_cb_living_from_handle((*e).target_handle);
        if t.is_null() {
            t = cur_character;
            if t.is_null() {
                return;
            }
        }
        let b = *ch_pos(boss);
        let tp = *ch_pos(t);
        let sp = vector3 { x: (b.x + tp.x) * 0.5, y: (b.y + tp.y) * 0.5, z: (b.z + tp.z) * 0.5 };
        (*e).summon_pos = sp;
        let dx = sp.x - tp.x;
        let dz = sp.z - tp.z;
        if maths::summon_too_close(dx, dz) {
            let mut dir = vector3::default();
            let mut tries = 0;
            while tries < 10 {
                let r = rs_evil_joseph_cb_frand_range(4.0, 8.0);
                rs_evil_joseph_cb_random_direction(&mut dir);
                dir.y = 0.0;
                rs_evil_joseph_cb_normalize_safe(&mut dir);
                dir = vector3 { x: dir.x * r, y: dir.y * r, z: dir.z * r };
                let bp = *ch_pos(boss);
                dir = vector3 { x: dir.x + bp.x, y: dir.y + bp.y, z: dir.z + bp.z };
                if rs_evil_joseph_cb_pf_point_is_navigable(&dir, fld!(ch_info(t), CI_SIZE, i32), fld!(boss, CH_LAYER, i32)) {
                    break;
                }
                tries += 1;
            }
            if tries == 10 {
                return;
            }
            (*e).summon_pos = dir;
        }
        for i in 0..4 {
            if (*e).summon_handle == *helpers.add(i) {
                (*e).current_move = (addr_of_mut!((*e).moves) as *mut boss_attack).add(i);
                return;
            }
        }
    }
    /// 0x4c3cd0: the next helper in turn (the first four calls), then a random living one; the summon point halfway
    /// to the target, or a navigable point 4-8 from the boss when that is within 4 of the target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_pick_helper_summon(boss: *mut Character) {
        pick_helper_summon(boss);
    }

    /// 0x4c3f20 (ai_state member): a dead helper that is not active is revived once its death effect has ended.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_check_stage(_self: *mut ai_state) {
        count(C_CHECK_STAGE);
        let e = ej();
        for i in 0..4 {
            let c = rs_evil_joseph_cb_obj_from_handle((*e).helpers[i]) as *mut Character;
            if c.is_null() || ch_flags(c) & CF_DEAD == 0 || fld!(c, CH_OBJ_FLAGS, u32) & 1 != 0 {
                continue;
            }
            if rs_evil_joseph_cb_get_move_effect(c) != -1 {
                let fx = rs_evil_joseph_cb_obj_from_handle(rs_evil_joseph_cb_get_move_effect(c));
                if !fx.is_null() && rs_evil_joseph_cb_vfx_time_left(fld!(fx, FX_INSTANCE, *mut u8)) > 0.0001 {
                    continue;
                }
            }
            (*e).resurrect_count -= 1;
            resurrect_full(c);
        }
    }

    /// The folded second call of boss_ai_check_stage case 0xc9 (empty).
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_check_stage_b(_self: *mut ai_state) {
        count(C_CHECK_STAGE_B);
    }

    unsafe fn resurrect_full(c: *mut Character) {
        count(C_RESURRECT_FULL);
        rs_evil_joseph_cb_resurrect(c);
        fld!(c, CH_HP, f32) = rs_evil_joseph_cb_get_max_stat(c, 0) as f32;
        rs_evil_joseph_cb_clear_state_anims(fld!(c, CH_INSTANCE, *mut u8));
        rs_evil_joseph_cb_clear_action_anims(fld!(c, CH_INSTANCE, *mut u8));
        rs_evil_joseph_cb_update_locomotion_anim(c);
        rs_evil_joseph_cb_instance_process(fld!(c, CH_INSTANCE, *mut u8), 0.0, false, 0);
        rs_evil_joseph_cb_set_ai_active(c, 0);
        fld!(c, CH_FLAGS, u32) |= CF_HIDDEN;
    }
    /// 0x4c3fb0: back to life at full HP with fresh anims, inactive and hidden.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_boss_resurrect_full(c: *mut Character) {
        resurrect_full(c);
    }

    /// 0x4c4020: the summon spell on the chosen helper at the summon point.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_fire_attack(boss: *mut Character, _target: *mut Character) {
        count(C_FIRE_ATTACK);
        let e = ej();
        if (*e).current_move.is_null() || !is_summon_spell((*(*e).current_move).spell) {
            return;
        }
        (*e).resurrect_count += 1;
        rs_evil_joseph_cb_spell_cast_execute(boss, (*(*e).current_move).spell, (*e).summon_handle, addr_of_mut!((*e).summon_pos),
                                             fld!(boss, CH_LAYER, i32), 0, 0, 0);
    }

    /// 0x4c4080: flag 1 within 0.9 of the boss's fov_range.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_filter_target(boss: *mut Character, t: *mut boss_target) {
        count(C_FILTER_TARGET);
        if maths::in_filter_range(fld!(ch_info(boss), CI_FOV_RANGE, f32), (*t).dist) {
            (*t).flags |= 1;
        }
    }

    /// 0x4c40b0: the current move is not NULL-checked.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_get_attack_move_id() -> i32 {
        count(C_GET_ATTACK_MOVE_ID);
        let e = ej();
        if (*e).current_move == evil_joseph_move_8 {
            return (*e).attack_move_id;
        }
        (*(*e).current_move).variation
    }

    /// 0x4c40d0: hides and deactivates the helpers and destroys their kind-8 effects (the next pointer read first).
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_destroy_effects() {
        count(C_DESTROY_EFFECTS);
        let head = addr_of_mut!(fx_active_list);
        for i in 0..4 {
            let c = rs_evil_joseph_cb_living_from_handle((*ej()).helpers[i]);
            if c.is_null() {
                continue;
            }
            fld!(c, CH_FLAGS, u32) |= CF_HIDDEN;
            fld!(c, CH_OBJ_FLAGS, u32) &= !1;
            let mut fx = fld!(head, FX_NEXT, *mut u8);
            let mut next = fld!(fx, FX_NEXT, *mut u8);
            while fx != head {
                if fld!(fx, FX_KIND, i32) == 8 && fld!(fx, FX_OWNER, i32) == fld!(c, CH_HANDLE, i32) {
                    rs_evil_joseph_cb_fx_destroy(fld!(fx, FX_HANDLE, i32));
                }
                fx = next;
                next = fld!(next, FX_NEXT, *mut u8);
            }
        }
    }

    // =================================================================================================================
    // The camera sequences (game/unnamed_cutscene_camera_0x493e50.cpp)
    // =================================================================================================================

    /// 0x493f70 camera_sequence::get_state
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cam_get_state(self_: *mut u8) -> i32 {
        count(C_CAM_GET_STATE);
        fld!(self_, BL_STATE, i32)
    }

    /// The address of entry `index` of a pool of `size`-byte entries, as the 64-bit build forms it: the low 32 bits of
    /// the pool's address plus index * size in 32-bit arithmetic (the PTR32 field keeps only those).
    unsafe fn pool32(pool: *mut u8, index: i32, size: u32) -> u32 {
        ptr32(pool).wrapping_add((index as u32).wrapping_mul(size))
    }

    /// 0x493fd0 cutscene_camera_sequence::read_track (file, start of this shot in the cutscene).
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cam_read_track(self_: *mut u8, f: *mut File, shot_start: f32) {
        count(C_CAM_READ_TRACK);
        fld!(self_, SH_START, f32) = rs_evil_joseph_cb_file_read_float(f);
        fld!(self_, SH_END, f32) = rs_evil_joseph_cb_file_read_float(f);
        let mut base = 0i32;
        if shot_start >= 0.0 {
            let d = fld!(self_, SH_START, f32) - shot_start;
            if d >= 0.4 {
                fld!(self_, SH_START, f32) -= d;
                fld!(self_, SH_END, f32) -= d;
                base = maths::ticks(d);
            }
        }
        fld!(self_, SH_FOV, f32) = rs_evil_joseph_cb_file_read_float(f) * 1.6949153;

        fld!(self_, TR_NUM_POS, u16) = rs_evil_joseph_cb_file_read_int(f) as u16;
        let n = fld!(self_, TR_NUM_POS, u16) as i32;
        if n > 0 {
            fld!(self_, TR_POS_KEYS, u32) = pool32(addr_of_mut!(cutscene_cam_keys40), cutscene_cam_keys40_count, POS_KEY_SIZE);
            cutscene_cam_keys40_count = cutscene_cam_keys40_count.wrapping_add(n);
            fld!(self_, TR_POS_AUX_A, u32) = pool32(addr_of_mut!(cutscene_cam_keys12), cutscene_cam_keys12_count, 12);
            cutscene_cam_keys12_count = cutscene_cam_keys12_count.wrapping_add(n);
            fld!(self_, TR_POS_AUX_B, u32) = pool32(addr_of_mut!(cutscene_cam_keys12), cutscene_cam_keys12_count, 12);
            cutscene_cam_keys12_count = cutscene_cam_keys12_count.wrapping_add(n);
            if cutscene_cam_keys40_count > POS_POOL || cutscene_cam_keys12_count > 2 * POS_POOL {
                count(EV_POS_POOL);
            }
        }
        let mut k = 0i32;
        let mut off = 0u32;
        while k < fld!(self_, TR_NUM_POS, u16) as i32 {
            let key = from32(fld!(self_, TR_POS_KEYS, u32)).add(off as usize);
            let t = rs_evil_joseph_cb_file_read_int(f).wrapping_sub(base);
            fld!(key, 0, i32) = t;
            let key = from32(fld!(self_, TR_POS_KEYS, u32)).add(off as usize);
            rs_evil_joseph_cb_file_read_vector(f, key.add(4) as *mut vector3);
            let key = from32(fld!(self_, TR_POS_KEYS, u32)).add(off as usize);
            rs_evil_joseph_cb_file_read_vector(f, key.add(0x10) as *mut vector3);
            let key = from32(fld!(self_, TR_POS_KEYS, u32)).add(off as usize);
            rs_evil_joseph_cb_file_read_vector(f, key.add(0x1c) as *mut vector3);
            k += 1;
            off = off.wrapping_add(POS_KEY_SIZE);
        }

        fld!(self_, TR_NUM_ROT, u16) = rs_evil_joseph_cb_file_read_int(f) as u16;
        let n = fld!(self_, TR_NUM_ROT, u16) as i32;
        if n > 0 {
            fld!(self_, TR_ROT_KEYS, u32) = pool32(addr_of_mut!(cutscene_cam_keys20), cutscene_cam_keys20_count, ROT_KEY_SIZE);
            cutscene_cam_keys20_count = cutscene_cam_keys20_count.wrapping_add(n);
            fld!(self_, TR_ROT_AUX_A, u32) = pool32(addr_of_mut!(cutscene_cam_keys8), cutscene_cam_keys8_count, 8);
            cutscene_cam_keys8_count = cutscene_cam_keys8_count.wrapping_add(n);
            fld!(self_, TR_ROT_AUX_B, u32) = pool32(addr_of_mut!(cutscene_cam_keys8), cutscene_cam_keys8_count, 8);
            cutscene_cam_keys8_count = cutscene_cam_keys8_count.wrapping_add(n);
            if cutscene_cam_keys20_count > ROT_POOL || cutscene_cam_keys8_count > 2 * ROT_POOL {
                count(EV_ROT_POOL);
            }
        }
        let mut k = 0i32;
        let mut off = 0u32;
        while k < fld!(self_, TR_NUM_ROT, u16) as i32 {
            let t = rs_evil_joseph_cb_file_read_int(f).wrapping_sub(base);
            fld!(from32(fld!(self_, TR_ROT_KEYS, u32)).add(off as usize), 0, i32) = t;
            let mut q = quaternion::default();
            rs_evil_joseph_cb_file_read_quaternion(f, &mut q);
            let key = || from32(fld!(self_, TR_ROT_KEYS, u32)).add(off as usize);
            fld!(key(), 4, i16) = maths::quat_short(q.x);
            fld!(key(), 6, i16) = maths::quat_short(q.y);
            fld!(key(), 8, i16) = maths::quat_short(q.z);
            fld!(key(), 0xa, i16) = maths::quat_short(q.w);
            let v = maths::tangent_byte(rs_evil_joseph_cb_file_read_float(f));
            fld!(key(), 0xc, i8) = v;
            let v = maths::tangent_byte(rs_evil_joseph_cb_file_read_float(f));
            fld!(key(), 0xd, i8) = v;
            let v = maths::tangent_byte(rs_evil_joseph_cb_file_read_float(f));
            fld!(key(), 0xe, i8) = v;
            let v = maths::ease_byte(rs_evil_joseph_cb_file_read_float(f));
            fld!(key(), 0xf, i8) = v;
            let v = maths::ease_byte(rs_evil_joseph_cb_file_read_float(f));
            fld!(key(), 0x10, i8) = v;
            k += 1;
            off = off.wrapping_add(ROT_KEY_SIZE);
        }
        rs_evil_joseph_cb_track_init_tangents(self_.add(SH_TRACK), false);
    }

    /// 0x494310 cutscene_camera_sequence::sample: the view at the cutscene clock, clamped to the shot.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cam_sample(self_: *mut u8) {
        count(C_CAM_SAMPLE);
        let now = rs_evil_joseph_cb_cutscene_clock();
        let start = rs_evil_joseph_cb_cutscene_start_time();
        let offset = rs_evil_joseph_cb_cutscene_time_offset();
        let mut t = if rs_evil_joseph_cb_g3_fixed() {
            maths::shot_time(now, start, offset)
        } else {
            maths::shot_time_shipped(now, start, offset)
        };
        if t <= fld!(self_, SH_START, f32) {
            t = fld!(self_, SH_START, f32);
        }
        if t >= fld!(self_, SH_END, f32) {
            t = fld!(self_, SH_END, f32);
        }
        let time = maths::ticks(t);
        let mut p = vector3::default();
        rs_evil_joseph_cb_track_get_position(self_.add(SH_TRACK), time, &mut p);
        fld!(self_, SH_POS, vector3) = p;
        let mut q = quaternion::default();
        rs_evil_joseph_cb_track_get_rotation(self_.add(SH_TRACK), time, true, &mut q);
        rs_evil_joseph_cb_quat_to_matrix_b(&q, self_.add(SH_ORIENT));
    }

    /// 0x4943f0 camera_blend_sequence::time_left
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cam_time_left(self_: *mut u8) -> f32 {
        count(C_CAM_TIME_LEFT);
        maths::time_left(fld!(self_, BL_ELAPSED, f32), fld!(self_, BL_HOLD, f32), fld!(self_, BL_IN, f32), fld!(self_, BL_OUT, f32))
    }

    /// 0x494400 camera_blend_sequence::advance: the weight ramps 0 -> 1 over blend_in, holds, and back over blend_out.
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cam_advance(self_: *mut u8, dt: f32) {
        count(C_CAM_ADVANCE);
        fld!(self_, BL_ELAPSED, f32) += dt;
        let total = maths::blend_total(fld!(self_, BL_HOLD, f32), fld!(self_, BL_IN, f32), fld!(self_, BL_OUT, f32));
        if fld!(self_, BL_ELAPSED, f32) > total {
            fld!(self_, BL_ELAPSED, f32) = total;
        }
        let e = fld!(self_, BL_ELAPSED, f32);
        let bin = fld!(self_, BL_IN, f32);
        let t = if e < bin {
            e / bin
        } else {
            let up = fld!(self_, BL_HOLD, f32) + bin;
            if up > e {
                1.0
            } else {
                maths::ramp_down(e, up, fld!(self_, BL_OUT, f32))
            }
        };
        let w = rs_evil_joseph_cb_tcb_ease(t, 0.25, 0.25);
        let u = 1.0f32 - w;
        let (mut p0, mut b0, mut h0) = (0.0f32, 0.0f32, 0.0f32);
        let (mut p1, mut b1, mut h1) = (0.0f32, 0.0f32, 0.0f32);
        let cam = fld!(self_, BL_CAM, *mut u8);
        rs_evil_joseph_cb_extract_angles(cam.add(CAM_VIEW_ORIENT), &mut p0, &mut b0, &mut h0);
        rs_evil_joseph_cb_extract_angles(self_.add(BL_TARGET_ORIENT), &mut p1, &mut b1, &mut h1);
        const TWO_PI: f32 = 6.2831855;
        if maths::beyond_pi(p0, p1) {
            p0 -= TWO_PI;
        } else if maths::beyond_pi(p1, p0) {
            p1 -= TWO_PI;
        }
        if maths::beyond_pi(b0, b1) {
            b0 -= TWO_PI;
        } else if maths::beyond_pi(b1, b0) {
            b1 -= TWO_PI;
        }
        if maths::beyond_pi(h0, h1) {
            h0 -= TWO_PI;
        } else if maths::beyond_pi(h1, h0) {
            h1 -= TWO_PI;
        }
        rs_evil_joseph_cb_set_from_angles(self_.add(BL_ORIENT), maths::mix(p0, u, p1, w), maths::mix(b0, u, b1, w),
                                          maths::mix(h0, u, h1, w));
        let tp = fld!(self_, BL_TARGET_POS, vector3);
        let cam = fld!(self_, BL_CAM, *mut u8);
        let eye = fld!(cam, CAM_EYE_POS, vector3);
        fld!(self_, BL_POS, vector3) = vector3 { x: tp.x * w + eye.x * u, y: tp.y * w + eye.y * u, z: tp.z * w + eye.z * u };
    }

    /// 0x494680 cutscene_camera_tracks_clear: the four pool counts (cutscene::load_files, before the shots are read).
    #[no_mangle]
    pub unsafe extern "C" fn rs_evil_joseph_cam_tracks_clear() {
        count(C_CAM_TRACKS_CLEAR);
        cutscene_cam_keys40_count = 0;
        cutscene_cam_keys20_count = 0;
        cutscene_cam_keys12_count = 0;
        cutscene_cam_keys8_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn timeout_product_is_f64() {
        let f = f32::from_bits(0x3f7fffff); // 0.99999994
        assert_eq!(random_timeout(20000, 30000, f), 29999);
        assert_eq!(random_timeout(0, 1, 0.5), 0);
        // the product is not rounded to f32 first: some frand value and range show it
        let mut seen = false;
        for k in 1..200000u32 {
            let f = k as f32 / 200000.0;
            let range = 16777217i32 + (k as i32 % 1000);
            if random_timeout(0, range, f) != cvtt((f * range as f32) as f64) {
                seen = true;
                break;
            }
        }
        assert!(seen);
    }

    #[test]
    fn filter_compare_is_f64() {
        assert!(!in_filter_range(10.0, 9.0)); // 0.9f is below 0.9: 8.99999976... is not above 9
        assert!(in_filter_range(10.0, 8.9));
        // a fov whose f32 product rounds onto dist from above: the f64 test is true, the f32 one false
        let mut seen = false;
        for k in 1..100000u32 {
            let fov = k as f32 * 0.01;
            let dist = fov * 0.9f32;
            if in_filter_range(fov, dist) != (fov * 0.9f32 > dist) {
                seen = true;
                break;
            }
        }
        assert!(seen);
    }

    #[test]
    fn summon_distance() {
        assert!(summon_too_close(3.0, 0.0));
        assert!(!summon_too_close(4.0, 0.0));
        assert!(!summon_too_close(f32::NAN, 0.0));
        assert!(summon_too_close(2.0, 3.0));
    }

    #[test]
    fn key_bytes() {
        assert_eq!(quat_short(1.0), 16383);
        assert_eq!(quat_short(-1.0), -16383);
        assert_eq!(quat_short(f32::NAN), 0); // 0x80000000's low half
        assert_eq!(tangent_byte(1.0), 127);
        assert_eq!(tangent_byte(2.0), (254i32) as i8); // the low byte of 254
        assert_eq!(ease_byte(50.0), 126); // 126.99999...
        // 2.54f is 2.5399999618530273: 100 * that in f64 is 253.99999..., 253 truncated (low byte -3)
        assert_eq!(ease_byte(100.0), 253u8 as i8);
        assert_eq!(ticks(0.5), 2400);
    }

    #[test]
    fn shot_clock() {
        // 1 ms: 0.001f widened is 0.0010000000474974513, plus the offset in f64, rounded once
        let t = shot_time(1001, 1, 0.0);
        assert_eq!(t, (1000.0f64 * (0.001f32 as f64)) as f32);
        // the subtraction wraps (unsigned)
        assert_eq!(shot_time(0, 1, 0.0), (4294967295u32 as f32 as f64 * (0.001f32 as f64)) as f32);
        // the f64 sum rounded once differs from two f32 operations for some inputs
        let mut seen = false;
        for ms in 1..20000u32 {
            let off = 0.1f32;
            let two = (ms as f32) * 0.001f32 + off;
            if two != shot_time(ms, 0, off) {
                seen = true;
                break;
            }
        }
        assert!(seen);
    }

    #[test]
    fn blend_arithmetic() {
        assert_eq!(time_left(1.0, 2.0, 0.5, 0.5), 2.0);
        assert_eq!(blend_total(1.0, 0.5, 0.25), 1.75);
        assert_eq!(ramp_down(2.0, 1.5, 1.0), 0.5);
        assert!(beyond_pi(3.2, 0.0));
        assert!(!beyond_pi(3.1415927, 0.0));
        assert_eq!(mix(1.0, 0.5, 3.0, 0.5), 2.0);
        // the f64 mix differs from the f32 one somewhere
        let mut seen = false;
        for i in 1..5000 {
            let a = i as f32 * 0.0137;
            let u = 0.3f32;
            let b = -(i as f32) * 0.0071;
            let w = 0.7f32;
            if mix(a, u, b, w) != a * u + b * w {
                seen = true;
                break;
            }
        }
        assert!(seen);
    }
}
