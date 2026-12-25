//! Round 4 of the parallel Rust port (2026-12-15): the Tentacle Beast of the sewers (species 0x93;
//! game/unnamed_tentacle_beast_0x4c6480.cpp, Sum.exe 0x4c6480-0x4c8020): four tentacles, each a character with its own
//! AI, that rise, swipe, squeeze, grab and throw party members, and dive. Notes: src/rust/notes/tentacle.md.
//!
//! Each `rs_tentacle_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined), the experimental Tentacle Beast grab
//! included (docs/future/tentacle-grab.md; `[Experimental] TentacleGrab`, `TentacleGrabChance`, `[Debug]
//! TraceTentacle`): with the switch on (exp_tentacle_state 1) the exports run the grab's forms (the `exp_*` functions
//! below, copies of the unit's 27 static helpers), with it off the original code. The float expressions of more than
//! one operation are evaluated in f64 and rounded where the C++ rounds, as read in the clang x64 object (2026-12-15):
//! - boss_load and resurface: `hp / (float)get_max_stat(0) - 0.3f` in f64, one rounding; boss_load's reach is the
//!   inline `vector3::len` of the inline `operator-` (each difference rounded to f32 by the constructor, the sum of
//!   squares in f64, sqrtsd, rounded);
//! - the grab's take (exp): `d < reach + 1.0f` compared in f64 (addsd, ucomisd);
//! - the throw: the original's `vector3 d(...)` rounds each difference to f32 and `d * (2.0f / 3.0f)` multiplies by
//!   the float 2/3 (subss, mulss); the grab's form `(swipe - pos) * (2.0f / 3.0f)` is f64 with the double 2/3
//!   (subsd, mulsd, one rounding);
//! - the throw's flight: `damp = 1 - dt * 0.75` (f64, rounded at the store), `vy - dt * gravity` and
//!   `dt * 9.8f + gravity` (f64, one rounding each); the grab's fall test `y < floor_y - 3.0f` in f64 (addsd, ucomisd);
//! - the grab's held victim: `p.x -= uvec.x * 1.5f` in f64 (one rounding per component), the original's
//!   `down = uvec * 1.5f; p -= down` two f32 operations;
//! - cmd_tentacles: `(int)floor(frand() * 4.0f)` (the double floor of the product).
//! Everything else is one operation per stored value (the f32 result is the same).
//!
//! All data stays C++'s: the records `tentacle_beast_tentacles`, the move pointers, the fight globals, and the grab's
//! five statics (external under RUST_TENTACLE). Character, ai_state, char_info, move_info, character_instance,
//! navpoint, ai_group and Player are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/tentacle_rust.h); tentacle_info, lobj_ray and lobj_hit are `#[repr(C)]` mirrors with
//! compile-time asserts. Every call out of the unit goes through an `extern "C"` shim `rs_tentacle_cb_*`
//! (src/decomp/modern/rust_tentacle.cpp); calls between the unit's own functions are plain Rust calls. The ai_state
//! members take the ai_state as `self_`.
//!
//! The original's out-of-range accesses (notes, "Undefined behaviour") are kept: the same address through a raw
//! pointer, counted in event slots after the function counters. Reads through a NULL result of living_from_handle or
//! charinfo_find_move that the C++ does not test are kept as reads (a crash in both).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The unit's arithmetic that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::{floor_i32, sqrt_f64};
    #[inline]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    /// `hp / (float)max - 0.3f` (f64, one rounding).
    #[inline]
    pub fn hp_mark(hp: f32, max: i32) -> f32 {
        (w(hp) / w(max as f32) - w(0.3f32)) as f32
    }
    /// The inline `vector3::len` of `a - b`: the differences rounded to f32, the sum of squares in f64, sqrtsd.
    #[inline]
    pub fn len_of_difference(a: [f32; 3], b: [f32; 3]) -> f32 {
        let x = w(a[0] - b[0]);
        let y = w(a[1] - b[1]);
        let z = w(a[2] - b[2]);
        sqrt_f64(x * x + y * y + z * z) as f32
    }
    /// The original throw velocity component: `(s - p)` rounded, times the float 2/3.
    #[inline]
    pub fn throw_component(s: f32, p: f32) -> f32 {
        (s - p) * (2.0f32 / 3.0)
    }
    /// The grab's throw velocity component: `(s - p) * (2.0f / 3.0f)` in f64 with the double 2/3.
    #[inline]
    pub fn exp_throw_component(s: f32, p: f32) -> f32 {
        ((w(s) - w(p)) * (2.0f64 / 3.0)) as f32
    }
    /// `1.0f - dt * 0.75f` (f64, rounded at the store).
    #[inline]
    pub fn damp(dt: f32) -> f32 {
        (1.0 - w(dt) * 0.75) as f32
    }
    /// `vy - dt * gravity` (f64, one rounding).
    #[inline]
    pub fn fall_velocity(vy: f32, dt: f32, gravity: f32) -> f32 {
        (w(vy) - w(dt) * w(gravity)) as f32
    }
    /// `dt * 9.8f + gravity` (f64, one rounding).
    #[inline]
    pub fn next_gravity(dt: f32, gravity: f32) -> f32 {
        (w(dt) * w(9.8f32) + w(gravity)) as f32
    }
    /// The grab's fall test `y < floor_y - 3.0f` (f64).
    #[inline]
    pub fn fell_below(y: f32, floor_y: f32) -> bool {
        w(y) < w(floor_y) - 3.0
    }
    /// The grab's held victim: `p -= uvec * 1.5f` per component in f64.
    #[inline]
    pub fn hang_component(p: f32, u: f32) -> f32 {
        (w(p) - w(u) * 1.5) as f32
    }
    /// cmd_tentacles: `(int)floor(frand() * 4.0f)`.
    #[inline]
    pub fn keep_index(frand: f32) -> i32 {
        floor_i32(w(frand) * 4.0)
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use super::maths::w;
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
    pub struct tentacle_slot {
        pub handle: i32,
        pub _unk04: [i32; 4],
        pub timer: GameTimer,
    }
    /// One tentacle's record (engine/ai/boss_ai.h; 0x120 bytes in the 64-bit build).
    #[repr(C)]
    pub struct tentacle_info {
        pub slots: [tentacle_slot; 5],
        pub _unk078: i32,
        pub move_: *mut u8,
        pub character: *mut Character,
        pub flags: u32,
        pub splash_fx: i32,
        pub target: i32,
        pub num_hits: i32,
        pub hits: [i32; 4],
        pub death_anim: i32,
        pub think_timer: GameTimer,
        pub pickup_pos: vector3,
        pub grab_tag: i32,
        pub victim: i32,
        pub timer_c0: GameTimer,
        pub hold_timer: GameTimer,
        pub squeeze_timer: GameTimer,
        pub thrown: i32,
        pub throw_velocity: vector3,
        pub throw_gravity: f32,
        pub release_hp: f32,
        pub reach: f32,
        pub swipe_pos: vector3,
        pub squeeze_pos: vector3,
        pub sink_timer: GameTimer,
        pub hold_time: f32,
        pub up_time: f32,
        pub hp_mark: f32,
    }
    /// engine/rendering/levelrender.h's lobj_ray (0x4c bytes).
    #[repr(C)]
    pub struct lobj_ray {
        pub start: vector3,
        pub dir: vector3,
        pub _unk18: f32,
        pub flags: i32,
        pub require_flags: u32,
        pub exclude_flags: u32,
        pub _unk28: i32,
        pub _unk2c: i32,
        pub min_radius: f32,
        pub local_start: vector3,
        pub local_dir: vector3,
    }
    /// lobj_hit (0x2c bytes).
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

    // The same numbers as engine/rust/tentacle_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 0x24 && offset_of!(matrix, uvec) == 0xc);
        assert!(offset_of!(matrix, fvec) == 0x18 && size_of::<tentacle_slot>() == 0x18);
        assert!(size_of::<tentacle_info>() == 0x120 && offset_of!(tentacle_info, move_) == 0x80);
        assert!(offset_of!(tentacle_info, character) == 0x88 && offset_of!(tentacle_info, flags) == 0x90);
        assert!(offset_of!(tentacle_info, hits) == 0xa0 && offset_of!(tentacle_info, death_anim) == 0xb0);
        assert!(offset_of!(tentacle_info, think_timer) == 0xb4 && offset_of!(tentacle_info, pickup_pos) == 0xb8);
        assert!(offset_of!(tentacle_info, victim) == 0xc8 && offset_of!(tentacle_info, squeeze_timer) == 0xd4);
        assert!(offset_of!(tentacle_info, thrown) == 0xd8 && offset_of!(tentacle_info, throw_velocity) == 0xdc);
        assert!(offset_of!(tentacle_info, reach) == 0xf0 && offset_of!(tentacle_info, swipe_pos) == 0xf4);
        assert!(offset_of!(tentacle_info, squeeze_pos) == 0x100 && offset_of!(tentacle_info, sink_timer) == 0x10c);
        assert!(offset_of!(tentacle_info, hp_mark) == 0x118);
        assert!(size_of::<lobj_ray>() == 0x4c && offset_of!(lobj_ray, dir) == 0xc && offset_of!(lobj_ray, _unk18) == 0x18);
        assert!(offset_of!(lobj_ray, require_flags) == 0x20 && offset_of!(lobj_ray, min_radius) == 0x30);
        assert!(size_of::<lobj_hit>() == 0x2c && offset_of!(lobj_hit, t) == 4);
    };

    // Character (obj base included), 64-bit offsets.
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_ORIENT: usize = 0x48;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_INSTANCE: usize = 0x328;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_COMBAT: usize = 0x5a8;
    const CH_ANIM_READY: usize = 0x61c;
    const CH_ANIM_READY_HURT: usize = 0x634;
    const CH_HP: usize = 0x65c;
    const CH_LAYER: usize = 0x6f0;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_INFO: usize = 0x788;
    // ai_state, living_combat, char_info, move_info, character_instance, navpoint, ai_group, Player.
    const AI_SUBMODE: usize = 4;
    const AI_ATTACK_RANGE: usize = 0x34;
    const AI_PRIORITY: usize = 0x38;
    const AI_OWNER: usize = 0x50;
    const AI_TARGET: usize = 0x68;
    const AI_EMERGE_MOVE: usize = 0x1b4;
    const AI_GROUP: usize = 0x1c8;
    const CB_TARGET: usize = 8;
    const CI_SIZE_OF: usize = 0x488;
    const CI_SPECIES: usize = 0x20;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const CI_SIZE: usize = 0xe4;
    const MV_ANIM: usize = 0x10;
    const MV_ID: usize = 0x1c;
    const INST_CHARACTER: usize = 0x40;
    const NAV_POS: usize = 0x14;
    const NAV_LAYER: usize = 0x20;
    const GRP_COUNT: usize = 0;
    const GRP_MEMBERS: usize = 4;
    const PL_NEXT: usize = 0;
    const PL_CHAR_INFO: usize = 0x10;
    const PL_HANDLE: usize = 0x14;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_TENTACLE_HELD: u32 = 0x1028;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_GOAL_ATTACK: i32 = 1;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_TENTACLE_GRAB: i32 = 0x35;
    const AIS_TENTACLE_RELEASE: i32 = 0x37;
    const TENTACLE_SUBMERGED: u32 = 0x1;
    const TENTACLE_RISING: u32 = 0x2;
    const TENTACLE_SINKING: u32 = 0x4;
    const NUM_TENTACLES: usize = 4;
    const SPECIES_JOSEPH: i32 = 0;
    const SPECIES_JEKHAR: i32 = 1;
    const SPECIES_FLECE: i32 = 2;
    const SPECIES_ROSALIND: i32 = 3;
    const EXP_TENTACLE_GRAB_COOLDOWN: i32 = 10000;
    const EXP_TENTACLE_FLIGHT_TIMEOUT: f32 = 3.0;

    /// A field of a C++ object by byte offset (a place expression).
    macro_rules! fld {
        ($p:expr, $off:expr, $t:ty) => {
            *(($p as *mut u8).wrapping_add($off) as *mut $t)
        };
    }
    /// rs_tentacle_cb_log with its text formatted here (glue::cfmt, at most 1,023 bytes as the glue) and handed over with "%s".
    macro_rules! grab_log {
        ($fmt:expr $(, $a:expr)* $(,)?) => {{
            let mut b = [0 as c_char; 1024];
            crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 1023, $fmt $(, $a)*);
            rs_tentacle_cb_log(c"%s".as_ptr(), b.as_ptr());
        }};
    }

    macro_rules! cstr {
        ($s:literal) => {
            concat!($s, "\0").as_ptr() as *const c_char
        };
    }

    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    fn ch_ai(c: *mut Character) -> *mut ai_state {
        (c as *mut u8).wrapping_add(CH_AI) as *mut ai_state
    }
    fn ch_combat(c: *mut Character) -> *mut u8 {
        (c as *mut u8).wrapping_add(CH_COMBAT)
    }
    fn ch_pos(c: *mut Character) -> *mut vector3 {
        (c as *mut u8).wrapping_add(CH_POS) as *mut vector3
    }
    fn ch_orient(c: *mut Character) -> *mut matrix {
        (c as *mut u8).wrapping_add(CH_ORIENT) as *mut matrix
    }
    unsafe fn ch_flags(c: *mut Character) -> *mut u32 {
        (c as *mut u8).wrapping_add(CH_FLAGS) as *mut u32
    }
    unsafe fn ch_hp(c: *mut Character) -> f32 {
        fld!(c, CH_HP, f32)
    }
    unsafe fn ch_handle(c: *mut Character) -> i32 {
        fld!(c, CH_HANDLE, i32)
    }
    unsafe fn ch_info(c: *mut Character) -> *mut u8 {
        fld!(c, CH_INFO, *mut u8)
    }
    unsafe fn ch_instance(c: *mut Character) -> *mut u8 {
        fld!(c, CH_INSTANCE, *mut u8)
    }
    unsafe fn emerge_move(s: *mut ai_state) -> *mut i32 {
        (s as *mut u8).wrapping_add(AI_EMERGE_MOVE) as *mut i32
    }
    unsafe fn mv_anim(m: *mut u8) -> i32 {
        fld!(m, MV_ANIM, i32)
    }
    /// A pointer passed as play_move's int (the 64-bit build truncates it to its low 32 bits, as the C++ cast).
    fn move_as_int(m: *mut u8) -> i32 {
        m as usize as u32 as i32
    }
    unsafe fn pl_next(p: *mut u8) -> *mut u8 {
        fld!(p, PL_NEXT, *mut u8)
    }
    unsafe fn pl_handle(p: *mut u8) -> i32 {
        fld!(p, PL_HANDLE, i32)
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

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        static mut tentacle_move_2: *mut u8;
        static mut tentacle_beast_tentacles: [tentacle_info; NUM_TENTACLES];
        static mut tentacle_beast_grab_timer: GameTimer;
        static mut tentacle_beast_battle_started: u8;
        static mut tentacle_beast_grab_ready: i32;
        static mut tentacle_beast_tentacles_lost: i32;
        static mut tentacle_move_1: *mut u8;
        static mut tentacle_beast_tentacles_up: i32;
        static mut tentacle_last_cycled: i32;
        static mut tentacle_move_87: *mut u8;
        static mut tentacle_move_86: *mut u8;
        static mut tentacle_beast_active_tentacle: *mut tentacle_info;
        static mut tentacle_beast_loaded: u8;
        static mut tentacle_test_mode: u8;
        // the experimental grab's statics (external under RUST_TENTACLE)
        static mut exp_tentacle_state: i32;
        static mut exp_tentacle_chance: f32;
        static mut exp_tentacle_trace_on: i32;
        static mut exp_tentacle_throw_start_y: [f32; NUM_TENTACLES];
        static mut exp_tentacle_flight_time: [f32; NUM_TENTACLES];
        // the game's
        static mut living_list: u8; // a Character (the list's sentinel): only its address is used
        static mut party_list: u8; // a Player (the list's sentinel): only its address is used
        static mut party_leader: *mut u8;
        static mut cur_character: *mut Character;
        static mut game_flags: i32;
        static mut reported_frametime: f32;
        static mut ai_move_flags: u32;
        static mut char_infos: u8; // char_info[256]: read through CI_SIZE_OF / CI_SPECIES

        #[link_name = "rs_engine_misc_frand"] fn rs_tentacle_cb_frand() -> f32;
        #[link_name = "_Z11exp_ini_intPKcS0_i"] fn rs_tentacle_cb_ini_int(section: *const c_char, key: *const c_char, def: i32) -> i32;
        fn rs_tentacle_cb_log(fmt: *const c_char, text: *const c_char);
        fn rs_tentacle_cb_combat_is_busy(c: *mut Character) -> bool;
        fn rs_tentacle_cb_combat_set_owner(c: *mut Character, owner: *mut Character);
        fn rs_tentacle_cb_combat_update(c: *mut Character, move_id: i32) -> bool;
        fn rs_tentacle_cb_combat_test_defense(a: *mut u8, b: *mut u8) -> bool;
        fn rs_tentacle_cb_combat_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool;
        #[link_name = "rs_ac_combat_toggle_ready_stance"] fn rs_tentacle_cb_ai_combat_toggle_ready_stance(s: *mut ai_state) -> bool;
        #[link_name = "rs_characterinfo_charinfo_find_move"] fn rs_tentacle_cb_charinfo_find_move(info: *mut u8, category: i32, id: i32, loaded_only: bool) -> *mut u8;
        #[link_name = "rs_skeleton_find_mesh_tag"] fn rs_tentacle_cb_find_mesh_tag(ca: *mut u8, name: *const c_char) -> i32;
        #[link_name = "rs_vq_v3_zero"] fn rs_tentacle_cb_vector3_zero(v: *mut vector3);
        fn rs_tentacle_cb_camera_set_target(c: *mut Character);
        fn rs_tentacle_cb_camera_snap_to_target(update_target: bool, full: bool);
        #[link_name = "rs_fx_fx_attach_to_character"] fn rs_tentacle_cb_fx_attach_to_character(effect: *const c_char, handle: i32, tag: i32, source: i32, a: bool, b: bool)
            -> i32;
        fn rs_tentacle_cb_mp_is_host() -> bool;
        fn rs_tentacle_cb_mp_send_obj_update(c: *mut Character, a: i32);
        fn rs_tentacle_cb_mp_send_swi_boss(c: *mut Character, mode: i32, sub: i32);
        #[link_name = "rs_ls_common_navpoint_find"] fn rs_tentacle_cb_navpoint_find(name: *const c_char) -> *mut u8;
    }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_living_from_handle(h: i32) -> *mut Character { crate::objects::rs_living_from_handle(h).cast() }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_timer_set(t: *mut GameTimer, ms: i32) { crate::mem_time::rs_mem_time_gt_SetTimeout(t.cast(), ms) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_timer_set_random(t: *mut GameTimer, min_ms: i32, max_ms: i32) { crate::mem_time::rs_mem_time_gt_SetRandomTimeout(t.cast(), min_ms, max_ms) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_timer_invalidate(t: *mut GameTimer) { crate::mem_time::rs_mem_time_gt_invalidate(t.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_timer_elapsed(t: *mut GameTimer) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(t.cast_const().cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_timer_valid(t: *mut GameTimer) -> bool { crate::mem_time::rs_mem_time_gt_valid(t.cast_const().cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_move_playing(c: *mut Character, anim: i32, t: *mut f32) -> bool { crate::char_motion::rs_char_motion_move_playing(c.cast(), anim, t) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_find_move(c: *mut Character, category: i32, id: i32) -> *mut u8 { crate::char_motion::rs_char_motion_find_move(c.cast(), category, id).cast() }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_play_move(c: *mut Character, mv: i32, speed: f32, keep: bool, clear_actions: bool, held: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(c.cast(), mv, speed, keep, clear_actions, held) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_move_finished(c: *mut Character, mv: i32) -> bool { crate::char_motion::rs_char_motion_move_finished(c.cast(), mv) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_move_trigger_fired(c: *mut Character, trigger: i32, latch: bool) -> i32 { crate::char_motion::rs_char_motion_move_trigger_fired(c.cast(), trigger, latch) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_get_current_move(c: *mut Character) -> *mut u8 { crate::char_motion::rs_char_motion_get_current_move(c.cast()).cast() }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_distance_between_edges(c: *mut Character, other: *mut Character, a: bool, b: i32) -> f32 { crate::char_motion::rs_char_motion_distance_between_edges(c.cast(), other.cast(), a, b) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_get_max_stat(c: *mut Character, stat: i32) -> i32 { crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), stat) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_update_locomotion_anim(c: *mut Character) { crate::char_motion::rs_char_motion_update_locomotion_anim(c.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_set_flag_2_4(c: *mut Character, arg: i32) { crate::char_records::game::rs_char_records_set_flag(c.cast(), arg) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_clear_flag_2_4(c: *mut Character) { crate::char_records::game::rs_char_records_clear_flag(c.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_find_ground(c: *mut Character) { crate::char_motion::rs_char_motion_find_ground(c.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_add_hp(c: *mut Character, delta: f32, source: i32, a: i32, from_net: bool) -> bool { crate::char_harm::life::rs_char_harm_add_hp(c.cast(), delta, source, a, from_net) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32 { crate::ai::rs_ai_set_mode(s.cast(), mode, sub) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_go_idle(s: *mut ai_state) { crate::ai::rs_ai_go_idle(s.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_is_mode(s: *mut ai_state, mode: i32, sub: i32) -> bool { crate::ai::rs_ai_is_mode(s.cast(), mode, sub) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_is_combat_e_or_sneak_attack(s: *mut ai_state) -> bool { crate::ai::rs_ai_is_combat_e_or_sneak_attack(s.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_goal_find(s: *mut ai_state, mask: i32, ty: i32, a: i32, b: i32, c: i32, d: *mut vector3, e: i32, f: i32) -> i32 { crate::goals_doors::rs_goals_doors_goal_find(s.cast(), mask, ty, a, b, c, d.cast_const().cast(), e, f) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_goal_remove(s: *mut ai_state, slot: i32) -> bool { crate::goals_doors::rs_goals_doors_goal_remove(s.cast(), slot) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_goals_clear(s: *mut ai_state) { crate::goals_doors::rs_goals_doors_goals_clear(s.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_ai_set_combat_mode_goal(s: *mut ai_state, on: bool, priority: i32) -> i32 { crate::ai::rs_ai_set_combat_mode_goal(s.cast(), on, priority) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_clear_state_anims(inst: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(inst.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_set_state_weight(inst: *mut u8, anim: i32, weight: f32) { crate::character_instance::rs_ci_set_state_weight(inst.cast(), anim, weight) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_bone_world_transform(inst: *mut u8, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3, out_orient: *mut matrix, out_pos: *mut vector3) { crate::character_instance::rs_ci_get_bone_world_transform(inst.cast(), bone, inst_orient.cast(), inst_pos.cast(), out_orient.cast(), out_pos.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_make_identity(m: *mut matrix) { crate::matrix::rs_matrix_make_identity(m.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_set_from_forward_up(m: *mut matrix, fwd: *const vector3, up: *const vector3) { crate::matrix::rs_matrix_set_from_forward_up(m.cast(), fwd.cast(), up.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_distance(a: *const vector3, b: *const vector3) -> f32 { crate::vecquat::rs_vq_distance(a.cast(), b.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_party_set_leader(p: *mut u8) { crate::player::rs_party_set_leader(p.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_lobj_raycast_all(ray: *mut lobj_ray, hit: *mut lobj_hit) { crate::game_misc::lobj::rs_game_misc_lobj_raycast_all(ray.cast(), hit.cast()) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool { crate::pfgeom::rs_pf_point_is_navigable(pos.cast(), size, layer) }
    #[inline(always)]
    unsafe fn rs_tentacle_cb_pf_find_nearest_navigable_point(pos: *mut vector3, size: i32, layer: i32) -> bool { crate::search::rs_pf_find_nearest_navigable_point(pos.cast(), size, layer) }

    unsafe fn lfh(h: i32) -> *mut Character {
        rs_tentacle_cb_living_from_handle(h)
    }
    unsafe fn living_list_head() -> *mut Character {
        addr_of_mut!(living_list) as *mut Character
    }
    unsafe fn party_head() -> *mut u8 {
        addr_of_mut!(party_list)
    }
    unsafe fn records() -> *mut tentacle_info {
        addr_of_mut!(tentacle_beast_tentacles) as *mut tentacle_info
    }
    /// The global `tentacle_beast_active_tentacle`, read where the C++ names it.
    unsafe fn act() -> *mut tentacle_info {
        tentacle_beast_active_tentacle
    }
    unsafe fn grab_timer() -> *mut GameTimer {
        addr_of_mut!(tentacle_beast_grab_timer)
    }
    /// `&t->hits[i]`, not bounded (the C++'s index).
    unsafe fn hit_slot(t: *mut tentacle_info, i: i32) -> *mut i32 {
        (addr_of_mut!((*t).hits) as *mut i32).wrapping_offset(i as isize)
    }
    unsafe fn slot_handle(t: *mut tentacle_info, i: usize) -> i32 {
        (*t).slots[i].handle
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    pub const C_SELECT_ACTION: usize = 0;
    pub const C_START_GRAB: usize = 1;
    pub const C_AI_GRAB: usize = 2;
    pub const C_START_RELEASE: usize = 3;
    pub const C_AI_RELEASE: usize = 4;
    pub const C_BEGIN_RISE: usize = 5;
    pub const C_BEGIN_SINK: usize = 6;
    pub const C_BOSS_LOAD: usize = 7;
    pub const C_UNLOAD: usize = 8;
    pub const C_AI_IDLE: usize = 9;
    pub const C_AI_FRAME: usize = 10;
    pub const C_FIND: usize = 11;
    pub const C_CHECK_STAGE: usize = 12;
    pub const C_SUBMERGE: usize = 13;
    pub const C_RESURFACE: usize = 14;
    pub const C_BATTLE_UPDATE: usize = 15;
    pub const C_CYCLE: usize = 16;
    pub const C_GET_ATTACK_KIND: usize = 17;
    pub const C_COLLECT_AREA_HITS: usize = 18;
    pub const C_APPLY_AREA_HITS: usize = 19;
    pub const C_TARGET_IN_REACH: usize = 20;
    pub const C_FRAME_HOOK: usize = 21;
    pub const C_CMD_TENTACLES: usize = 22;
    pub const C_CMD_TENTACLE_TEST: usize = 23;
    pub const C_FUNCTIONS: usize = 24;
    // Events (engine/rust/tentacle_rust.h, RS_TN_EV_*).
    pub const EV_RECORD_PAST_END: usize = 24;
    pub const EV_HITS_PAST_END: usize = 25;
    pub const EV_CYCLE_INDEX: usize = 26;
    pub const EV_GRAB_PICK: usize = 27;
    pub const EV_GRAB_TAKE: usize = 28;
    pub const EV_THROW: usize = 29;
    pub const EV_LANDING: usize = 30;
    pub const EV_DROP: usize = 31;
    pub const C_COUNT: usize = 32;
    // Each function counts in its body, so the calls from inside the unit count too (coverage.md reads them).
    rs_counters!(rs_tentacle_counters, TentacleCounters, C_COUNT);

    // ---- The experimental grab (the unit's EXPERIMENTAL_BUILD statics) --------------------------------------------

    /// exp_tentacle_on: the switches, read once.
    unsafe fn exp_on() -> bool {
        if exp_tentacle_state < 0 {
            exp_tentacle_state = (rs_tentacle_cb_ini_int(cstr!("Experimental"), cstr!("TentacleGrab"), 0) != 0) as i32;
            let mut chance = rs_tentacle_cb_ini_int(cstr!("Experimental"), cstr!("TentacleGrabChance"), 10);
            if chance < 0 {
                chance = 0;
            }
            if chance > 100 {
                chance = 100;
            }
            exp_tentacle_chance = (w(chance as f32) / 100.0) as f32;
            exp_tentacle_trace_on = (rs_tentacle_cb_ini_int(cstr!("Debug"), cstr!("TraceTentacle"), 0) != 0) as i32;
            if exp_tentacle_state != 0 {
                grab_log!(cstr!("tentacle grab on: chance %d%% per decision while a grab is allowed%s"), chance,
                                   if exp_tentacle_trace_on != 0 { cstr!(", tracing") } else { cstr!("") });
            } else {
                grab_log!(cstr!("tentacle grab off ([Experimental] TentacleGrab=0)"));
            }
        }
        exp_tentacle_state == 1
    }

    fn exp_index(t: *mut tentacle_info) -> i32 {
        unsafe { ((t as isize - records() as isize) / size_of::<tentacle_info>() as isize) as i32 }
    }
    fn exp_index_ok(i: i32) -> bool {
        i >= 0 && i < NUM_TENTACLES as i32
    }
    unsafe fn exp_arm_grab_timer() {
        rs_tentacle_cb_timer_set(grab_timer(), EXP_TENTACLE_GRAB_COOLDOWN);
    }
    unsafe fn exp_is_down(c: *mut Character) -> bool {
        (*ch_flags(c) & CF_DEAD) != 0 || ch_hp(c) <= 0.0
    }
    unsafe fn exp_grabbable(c: *mut Character) -> bool {
        if c.is_null() || (*ch_flags(c) & (CF_HIDDEN | CF_DEAD)) != 0 {
            return false;
        }
        let flail = rs_tentacle_cb_charinfo_find_move(ch_info(c), 0xe, 0x8c, true);
        if flail.is_null() || mv_anim(flail) == -1 {
            return false;
        }
        !rs_tentacle_cb_find_move(c, 8, 1).is_null()
    }
    unsafe fn exp_set_anims(tentacle: *mut Character, ready_id: i32, hurt_id: i32) {
        let ready = rs_tentacle_cb_charinfo_find_move(ch_info(tentacle), 0xe, ready_id, true);
        let hurt = rs_tentacle_cb_charinfo_find_move(ch_info(tentacle), 0xe, hurt_id, true);
        if !ready.is_null() {
            fld!(tentacle, CH_ANIM_READY, i32) = mv_anim(ready);
        }
        if !hurt.is_null() {
            fld!(tentacle, CH_ANIM_READY_HURT, i32) = mv_anim(hurt);
        }
        rs_tentacle_cb_update_locomotion_anim(tentacle);
    }
    unsafe fn exp_face_level(c: *mut Character) {
        let up = vector3 { x: 0.0, y: 1.0, z: 0.0 };
        let mut fwd = (*ch_orient(c)).fvec;
        fwd.y = 0.0;
        rs_tentacle_cb_set_from_forward_up(ch_orient(c), &fwd, &up);
    }
    unsafe fn exp_snap_to_nav(c: *mut Character, lift_y: f32) {
        if rs_tentacle_cb_pf_point_is_navigable(ch_pos(c), fld!(ch_info(c), CI_SIZE, i32), fld!(c, CH_LAYER, i32)) {
            return;
        }
        rs_tentacle_cb_pf_find_nearest_navigable_point(ch_pos(c), fld!(ch_info(c), CI_SIZE, i32), fld!(c, CH_LAYER, i32));
        if (*ch_pos(c)).y < lift_y {
            (*ch_pos(c)).y = lift_y;
        }
    }
    unsafe fn exp_put_down(c: *mut Character, lift_y: f32) {
        let alive = !exp_is_down(c);
        let dying = !alive && (*ch_flags(c) & CF_DEAD) == 0;
        *ch_flags(c) &= !(if dying { CF_TENTACLE_HELD & !CF_HIDDEN } else { CF_TENTACLE_HELD });
        if alive {
            rs_tentacle_cb_ai_go_idle(ch_ai(c));
        }
        exp_face_level(c);
        exp_snap_to_nav(c, lift_y);
        rs_tentacle_cb_find_ground(c);
        let m = if alive { rs_tentacle_cb_find_move(c, 8, 1) } else { null_mut() };
        if !m.is_null() {
            let h = rs_tentacle_cb_play_move(c, move_as_int(m), 1.0, false, false, false);
            rs_tentacle_cb_set_flag_2_4(c, h);
        } else {
            rs_tentacle_cb_clear_flag_2_4(c);
        }
    }
    unsafe fn exp_drop(t: *mut tentacle_info, why: *const c_char) {
        count(EV_DROP);
        let idx = exp_index(t);
        let handles = [(*t).victim, (*t).thrown];
        (*t).victim = -1;
        (*t).thrown = -1;
        for (i, &h) in handles.iter().enumerate() {
            if h == -1 {
                continue;
            }
            let c = lfh(h);
            grab_log!(cstr!("tentacle %d: drop %s victim 0x%x (%s), HP %.1f"), idx,
                               if i != 0 { cstr!("thrown") } else { cstr!("held") }, h, why,
                               if c.is_null() { 0.0f64 } else { w(ch_hp(c)) });
            if c.is_null() {
                continue;
            }
            let mut lift_y = (*ch_pos(c)).y;
            if i == 1 && exp_index_ok(idx) && exp_tentacle_throw_start_y[idx as usize] > lift_y {
                lift_y = exp_tentacle_throw_start_y[idx as usize];
            }
            exp_put_down(c, lift_y);
        }
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*t).squeeze_timer));
        if !(*t).character.is_null() {
            exp_set_anims((*t).character, 0x93, 0x95);
        }
        exp_arm_grab_timer();
    }
    unsafe fn exp_pickup_point(tentacle: *mut Character, t: *mut tentacle_info, out: *mut vector3) {
        let mut orient = matrix::default();
        let tag = rs_tentacle_cb_find_mesh_tag(fld!(ch_instance(tentacle), INST_CHARACTER, *mut u8), cstr!("$tag-26-pickup"));
        if tag == -1 {
            *out = (*t).pickup_pos;
            return;
        }
        rs_tentacle_cb_bone_world_transform(ch_instance(tentacle), tag, ch_orient(tentacle), ch_pos(tentacle), &mut orient, out);
    }
    unsafe fn exp_flat_distance(a: *const vector3, b: *const vector3) -> f32 {
        let mut p = *a;
        let mut q = *b;
        p.y = 0.0;
        q.y = 0.0;
        rs_tentacle_cb_distance(&p, &q)
    }
    unsafe fn exp_pick_target(tentacle: *mut Character, t: *mut tentacle_info, list: &[*mut Character; 5], count_: usize)
        -> *mut Character {
        let mut pickup = vector3::default();
        let mut best: *mut Character = null_mut();
        let mut best_d = 3.0f32;
        exp_pickup_point(tentacle, t, &mut pickup);
        for &c in &list[..count_] {
            if !exp_grabbable(c) {
                continue;
            }
            let d = exp_flat_distance(ch_pos(c), &pickup);
            if d < best_d {
                best_d = d;
                best = c;
            }
        }
        if !best.is_null() {
            return best;
        }
        for &c in &list[..count_] {
            if exp_grabbable(c) && rs_tentacle_cb_distance_between_edges(tentacle, c, true, -1) < (*t).reach {
                return c;
            }
        }
        null_mut()
    }
    unsafe fn exp_gate_watchdog() {
        if tentacle_beast_grab_ready != 0 || rs_tentacle_cb_timer_valid(grab_timer()) {
            return;
        }
        for i in 0..NUM_TENTACLES {
            let t = records().add(i);
            if (*t).victim != -1 || (*t).thrown != -1 {
                return;
            }
            if !(*t).character.is_null()
                && rs_tentacle_cb_ai_is_mode(ch_ai((*t).character), AI_STATE_COMBAT, AIS_TENTACLE_GRAB)
            {
                return;
            }
        }
        grab_log!(cstr!("tentacle: grab gate was stuck closed, timer armed"));
        exp_arm_grab_timer();
    }
    unsafe fn exp_try_grab(tentacle: *mut Character, t: *mut tentacle_info, list: &[*mut Character; 5], count_: usize)
        -> *mut Character {
        exp_gate_watchdog();
        if tentacle_beast_grab_ready == 0 || (game_flags & 2) != 0 || tentacle_move_86.is_null() {
            return null_mut();
        }
        if (*t).victim != -1 || (*t).thrown != -1 {
            return null_mut();
        }
        if !(rs_tentacle_cb_frand() < exp_tentacle_chance) {
            return null_mut();
        }
        let target = exp_pick_target(tentacle, t, list, count_);
        if target.is_null() && exp_tentacle_trace_on != 0 {
            grab_log!(cstr!("tentacle %d: grab roll passed, no grabbable candidate"), exp_index(t));
        }
        target
    }
    unsafe fn exp_select_action(ai: *mut ai_state) -> i32 {
        let ow = owner(ai);
        let t = act();
        let mut list: [*mut Character; 5] = [null_mut(); 5];
        let mut n: usize = 0;
        if rs_tentacle_cb_combat_is_busy(ow) {
            return 5;
        }
        if rs_tentacle_cb_move_playing(ow, *emerge_move(ai), null_mut()) {
            return 5;
        }
        (*t).move_ = null_mut();
        if !rs_tentacle_cb_timer_valid(addr_of_mut!((*t).think_timer)) {
            rs_tentacle_cb_timer_set_random(addr_of_mut!((*t).think_timer), 2500, 5000);
        }
        if !rs_tentacle_cb_timer_elapsed(addr_of_mut!((*t).think_timer)) {
            return 5;
        }
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*t).think_timer));
        for i in 0..5 {
            if slot_handle(t, i) == -1 {
                continue;
            }
            let c = lfh(slot_handle(t, i));
            if !c.is_null() && (*ch_flags(c) & CF_DEAD) == 0 {
                list[0] = c;
                n = 1;
                break;
            }
        }
        let head = living_list_head();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head && n < 5 {
            if !(fld!(c, CH_TYPE, i32) != 7 || (*ch_flags(c) & (CF_HIDDEN | CF_DEAD)) != 0) {
                let seen = list[..n].iter().any(|&e| e == c);
                if !seen {
                    list[n] = c;
                    n += 1;
                }
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        if n == 0 {
            return 4;
        }
        let grab = exp_try_grab(ow, t, &list, n);
        if !grab.is_null() {
            count(EV_GRAB_PICK);
            (*t).move_ = tentacle_move_86;
            (*t).target = ch_handle(grab);
            tentacle_beast_grab_ready = 0;
            grab_log!(cstr!("tentacle %d: grab pick, victim 0x%x, HP %.1f"), exp_index(t), ch_handle(grab),
                               w(ch_hp(grab)));
            return 3;
        }
        // The original ladder.
        let r = rs_tentacle_cb_frand();
        let mv = if r < 0.0 {
            tentacle_move_86
        } else if r < 0.3 {
            tentacle_move_2
        } else {
            tentacle_move_1
        };
        (*t).move_ = null_mut();
        if mv == tentacle_move_2 {
            let mut best = 1000.0f32;
            for &e in &list[..n] {
                let d = exp_flat_distance(ch_pos(e), addr_of_mut!((*t).squeeze_pos));
                if d < 3.0 && d < best {
                    best = d;
                    (*t).move_ = tentacle_move_2;
                    (*t).target = ch_handle(e);
                }
            }
            if !(*t).move_.is_null() {
                return 3;
            }
        }
        for &e in &list[..n] {
            if rs_tentacle_cb_distance_between_edges(ow, e, true, -1) < (*t).reach {
                (*t).move_ = tentacle_move_1;
                (*t).target = ch_handle(e);
                return 3;
            }
        }
        4
    }
    unsafe fn exp_move_lead_off(victim: *mut Character) {
        if cur_character != victim && !(!party_leader.is_null() && pl_handle(party_leader) == ch_handle(victim)) {
            return;
        }
        let head = party_head();
        let mut p = pl_next(head);
        while p != head {
            if pl_handle(p) != ch_handle(victim) {
                let c = lfh(pl_handle(p));
                if !c.is_null() && (*ch_flags(c) & (CF_HIDDEN | CF_DEAD)) == 0 {
                    rs_tentacle_cb_party_set_leader(p);
                    return;
                }
            }
            p = pl_next(p);
        }
    }
    unsafe fn exp_take_victim(tentacle: *mut Character, t: *mut tentacle_info, victim: *mut Character) {
        let idx = exp_index(t);
        if victim.is_null() {
            if exp_tentacle_trace_on != 0 {
                grab_log!(cstr!("tentacle %d: grab impact, no target"), idx);
            }
            return;
        }
        if (*ch_flags(victim) & (CF_HIDDEN | CF_DEAD)) != 0 {
            if exp_tentacle_trace_on != 0 {
                grab_log!(cstr!("tentacle %d: grab impact, victim 0x%x dead, dying or held (flags 0x%x)"), idx,
                                   ch_handle(victim), *ch_flags(victim));
            }
            return;
        }
        let flail = rs_tentacle_cb_charinfo_find_move(ch_info(victim), 0xe, 0x8c, true);
        if flail.is_null() || mv_anim(flail) == -1 {
            if exp_tentacle_trace_on != 0 {
                grab_log!(cstr!("tentacle %d: grab impact, victim 0x%x has no flail pose"), idx, ch_handle(victim));
            }
            return;
        }
        let d = rs_tentacle_cb_distance_between_edges(tentacle, victim, true, -1);
        if !(w(d) < w((*t).reach) + 1.0) {
            if exp_tentacle_trace_on != 0 {
                grab_log!(cstr!("tentacle %d: grab impact, victim 0x%x out of reach (%.2f, reach %.2f)"), idx,
                                   ch_handle(victim), w(d), w((*t).reach));
            }
            return;
        }
        count(EV_GRAB_TAKE);
        rs_tentacle_cb_clear_state_anims(ch_instance(victim));
        rs_tentacle_cb_set_state_weight(ch_instance(victim), mv_anim(flail), 1.0);
        (*t).victim = ch_handle(victim);
        (*t).release_hp = ch_hp(tentacle) * 0.75;
        rs_tentacle_cb_timer_set(addr_of_mut!((*t).hold_timer), 30000);
        rs_tentacle_cb_timer_set(addr_of_mut!((*t).squeeze_timer), 0);
        rs_tentacle_cb_set_flag_2_4(victim, -1);
        *ch_flags(victim) |= CF_TENTACLE_HELD;
        exp_set_anims(tentacle, 0x8d, 0x8d);
        exp_move_lead_off(victim);
        grab_log!(cstr!("tentacle %d: grab, victim 0x%x, HP %.1f, tentacle HP %.1f, release below %.1f"), idx,
                           ch_handle(victim), w(ch_hp(victim)), w(ch_hp(tentacle)), w((*t).release_hp));
    }
    unsafe fn exp_ai_grab(ai: *mut ai_state, victim: *mut Character) {
        let ow = owner(ai);
        let t = act();
        ai_move_flags |= 4;
        if rs_tentacle_cb_move_finished(ow, *emerge_move(ai)) {
            *emerge_move(ai) = -1;
            rs_tentacle_cb_ai_go_idle(ai);
            if (*t).victim == -1 && (*t).thrown == -1 {
                grab_log!(cstr!("tentacle %d: grab move ended with nothing held, gate opens in 10 s"), exp_index(t));
                exp_arm_grab_timer();
            }
            return;
        }
        if rs_tentacle_cb_move_trigger_fired(ow, 7, false) != 1 {
            return;
        }
        exp_take_victim(ow, t, victim);
    }
    unsafe fn exp_hold_tick(v: *mut Character, source: i32) {
        if !exp_on() {
            rs_tentacle_cb_add_hp(v, 3.0, source, 1, false);
            return;
        }
        let before = ch_hp(v);
        rs_tentacle_cb_add_hp(v, -3.0, source, 1, false);
        if exp_tentacle_trace_on != 0 {
            grab_log!(cstr!("tentacle %d: hold tick -3.0, victim 0x%x, HP %.1f -> %.1f"), exp_index(act()),
                               ch_handle(v), w(before), w(ch_hp(v)));
        }
    }
    unsafe fn exp_throw_victim(tentacle: *mut Character, t: *mut tentacle_info) {
        let idx = exp_index(t);
        let mut orient = matrix::default();
        let mut pos = vector3::default();
        (*t).thrown = (*t).victim;
        (*t).victim = -1;
        (*t).throw_gravity = 0.0;
        let victim = lfh((*t).thrown);
        if victim.is_null() || exp_is_down(victim) {
            grab_log!(cstr!("tentacle %d: release, victim 0x%x %s, nothing thrown"), idx, (*t).thrown,
                               if victim.is_null() { cstr!("gone") } else { cstr!("dead") });
            if !victim.is_null() {
                exp_put_down(victim, (*ch_pos(victim)).y);
            }
            (*t).thrown = -1;
            rs_tentacle_cb_timer_invalidate(addr_of_mut!((*t).squeeze_timer));
            exp_set_anims(tentacle, 0x93, 0x95);
            exp_arm_grab_timer();
            return;
        }
        count(EV_THROW);
        rs_tentacle_cb_bone_world_transform(ch_instance(tentacle), (*t).grab_tag, ch_orient(tentacle), ch_pos(tentacle),
                                            &mut orient, &mut pos);
        let vp = *ch_pos(victim);
        (*t).throw_velocity.x = maths::exp_throw_component((*t).swipe_pos.x, vp.x);
        (*t).throw_velocity.y = maths::exp_throw_component((*t).swipe_pos.y, vp.y);
        (*t).throw_velocity.z = maths::exp_throw_component((*t).swipe_pos.z, vp.z);
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*t).squeeze_timer));
        exp_set_anims(tentacle, 0x93, 0x95);
        if victim == cur_character {
            rs_tentacle_cb_camera_set_target(victim);
        }
        if exp_index_ok(idx) {
            exp_tentacle_throw_start_y[idx as usize] = (*ch_pos(victim)).y;
            exp_tentacle_flight_time[idx as usize] = 0.0;
        }
        grab_log!(cstr!("tentacle %d: throw, victim 0x%x, HP %.1f, tentacle HP %.1f, velocity (%.2f %.2f %.2f)"), idx,
                           ch_handle(victim), w(ch_hp(victim)), w(ch_hp(tentacle)), w((*t).throw_velocity.x),
                           w((*t).throw_velocity.y), w((*t).throw_velocity.z));
    }
    unsafe fn exp_ai_release(ai: *mut ai_state) {
        let ow = owner(ai);
        ai_move_flags |= 4;
        if rs_tentacle_cb_move_finished(ow, *emerge_move(ai)) {
            rs_tentacle_cb_ai_go_idle(ai);
            *emerge_move(ai) = -1;
            return;
        }
        if rs_tentacle_cb_move_trigger_fired(ow, 8, false) != 1 {
            return;
        }
        exp_throw_victim(ow, act());
    }
    unsafe fn party_stop_attacking(t: *mut tentacle_info) {
        let head = party_head();
        let mut p = pl_next(head);
        while p != head {
            let c = lfh(pl_handle(p));
            if !c.is_null() {
                let goal = rs_tentacle_cb_ai_goal_find(ch_ai(c), 4, AI_GOAL_ATTACK, 0, 0, ch_handle((*t).character), null_mut(),
                                                       0, 0x6c);
                if goal != -1 {
                    rs_tentacle_cb_ai_goal_remove(ch_ai(c), goal);
                    rs_tentacle_cb_ai_go_idle(ch_ai(c));
                }
            }
            p = pl_next(p);
        }
    }
    unsafe fn exp_begin_sink(t: *mut tentacle_info, ms: i32) {
        if (*t).character.is_null() {
            return;
        }
        if (*t).victim != -1 || (*t).thrown != -1 {
            exp_drop(t, cstr!("battle end / sink"));
        }
        rs_tentacle_cb_timer_set(addr_of_mut!((*t).sink_timer), ms);
        (*t).flags |= TENTACLE_SINKING;
        party_stop_attacking(t);
    }
    unsafe fn exp_fly(t: *mut tentacle_info, r: *mut Character) {
        let idx = exp_index(t);
        let dt = reported_frametime;
        let mut ray: lobj_ray = core::mem::zeroed();
        let mut hit: lobj_hit = core::mem::zeroed();
        let mut landed = false;
        let mut why = cstr!("floor");
        ray.start = *ch_pos(r);
        ray.dir = scale3((*t).throw_velocity, dt);
        ray._unk18 = 0.01;
        ray.flags = 0;
        ray.require_flags = 0x40;
        ray.exclude_flags = 0;
        rs_tentacle_cb_lobj_raycast_all(&mut ray, &mut hit);
        if hit.num_hits != 0 {
            *ch_pos(r) = add3(scale3(ray.dir, hit.t), ray.start);
            (*ch_pos(r)).y += 0.5;
            landed = true;
        } else {
            *ch_pos(r) = add3(*ch_pos(r), ray.dir);
        }
        let start_y = if exp_index_ok(idx) { exp_tentacle_throw_start_y[idx as usize] } else { (*ch_pos(r)).y };
        let aim_y = (*t).swipe_pos.y;
        let floor_y = if start_y < aim_y { start_y } else { aim_y };
        if !landed && maths::fell_below((*ch_pos(r)).y, floor_y) {
            landed = true;
            why = cstr!("fell below the aim point");
        }
        if exp_index_ok(idx) {
            exp_tentacle_flight_time[idx as usize] += dt;
            if !landed && exp_tentacle_flight_time[idx as usize] > EXP_TENTACLE_FLIGHT_TIMEOUT {
                landed = true;
                why = cstr!("flight timeout");
            }
        }
        let damp = maths::damp(dt);
        (*t).throw_velocity.x *= damp;
        (*t).throw_velocity.z *= damp;
        (*t).throw_velocity.y = maths::fall_velocity((*t).throw_velocity.y, dt, (*t).throw_gravity);
        (*t).throw_gravity = maths::next_gravity(dt, (*t).throw_gravity);
        if !landed {
            return;
        }
        count(EV_LANDING);
        (*t).thrown = -1;
        exp_arm_grab_timer();
        exp_put_down(r, start_y);
        let p = *ch_pos(r);
        grab_log!(cstr!("tentacle %d: landing (%s), victim 0x%x, HP %.1f, at (%.2f %.2f %.2f) after %.2f s"), idx, why,
                           ch_handle(r), w(ch_hp(r)), w(p.x), w(p.y), w(p.z),
                           if exp_index_ok(idx) { w(exp_tentacle_flight_time[idx as usize]) } else { 0.0f64 });
    }
    unsafe fn exp_frame_hook(c: *mut Character) {
        let t = find(c);
        if t.is_null() {
            return;
        }
        if (*t).victim != -1 {
            let v = lfh((*t).victim);
            if v.is_null() || exp_is_down(v) {
                exp_drop(t, if v.is_null() { cstr!("held victim gone") } else { cstr!("held victim dead") });
            } else {
                let mut p = vector3::default();
                rs_tentacle_cb_bone_world_transform(ch_instance(c), (*t).grab_tag, ch_orient(c), ch_pos(c), ch_orient(v), &mut p);
                let u = (*ch_orient(v)).uvec;
                p.x = maths::hang_component(p.x, u.x);
                p.y = maths::hang_component(p.y, u.y);
                p.z = maths::hang_component(p.z, u.z);
                *ch_pos(v) = p;
            }
        }
        if (*t).thrown == -1 {
            return;
        }
        let r = lfh((*t).thrown);
        if r.is_null() || exp_is_down(r) {
            exp_drop(t, if r.is_null() { cstr!("thrown victim gone") } else { cstr!("thrown victim dead") });
            return;
        }
        exp_fly(t, r);
    }

    // ---- The unit -------------------------------------------------------------------------------------------------

    /// 0x4c6520 ai_state::tentacle_beast_ai_select_action.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_ai_select_action(self_: *mut ai_state) -> i32 {
        select_action(self_)
    }
    unsafe fn select_action(ai: *mut ai_state) -> i32 {
        count(C_SELECT_ACTION); // here, so the calls from inside the unit count too
        if exp_on() {
            return exp_select_action(ai);
        }
        let ow = owner(ai);
        let mut list: [*mut Character; 5] = [null_mut(); 5];
        let mut n: usize = 0;
        if rs_tentacle_cb_combat_is_busy(ow) {
            return 5;
        }
        if rs_tentacle_cb_move_playing(ow, *emerge_move(ai), null_mut()) {
            return 5;
        }
        (*act()).move_ = null_mut();
        if !rs_tentacle_cb_timer_valid(addr_of_mut!((*act()).think_timer)) {
            rs_tentacle_cb_timer_set_random(addr_of_mut!((*act()).think_timer), 2500, 5000);
        }
        if !rs_tentacle_cb_timer_elapsed(addr_of_mut!((*act()).think_timer)) {
            return 5;
        }
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*act()).think_timer));
        for i in 0..5 {
            if slot_handle(act(), i) == -1 {
                continue;
            }
            // not NULL-tested in the original
            let c = lfh(slot_handle(act(), i));
            if (*ch_flags(c) & CF_DEAD) == 0 {
                list[0] = c;
                n = 1;
                break;
            }
        }
        let head = living_list_head();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if !(fld!(c, CH_TYPE, i32) != 7 || (*ch_flags(c) & CF_HIDDEN) != 0 || (*ch_flags(c) & CF_DEAD) != 0)
                && !list[..n].iter().any(|&e| e == c)
            {
                list[n] = c;
                n += 1;
                if n >= 5 {
                    break;
                }
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        if n == 0 {
            return 4;
        }
        let r = rs_tentacle_cb_frand();
        let mv = if r < 0.0 {
            tentacle_move_86
        } else if r < 0.3 {
            tentacle_move_2
        } else {
            tentacle_move_1
        };
        (*act()).move_ = null_mut();
        if mv == tentacle_move_2 {
            let mut best = 1000.0f32;
            for &e in &list[..n] {
                let mut a = *ch_pos(e);
                let mut b = (*act()).squeeze_pos;
                b.y = 0.0;
                a.y = 0.0;
                let d = rs_tentacle_cb_distance(&a, &b);
                if d < 3.0 && d < best {
                    best = d;
                    (*act()).move_ = tentacle_move_2;
                    (*act()).target = ch_handle(e);
                }
            }
            if !(*act()).move_.is_null() {
                return 3;
            }
        }
        for &e in &list[..n] {
            if rs_tentacle_cb_distance_between_edges(ow, e, true, -1) < (*act()).reach {
                (*act()).move_ = tentacle_move_1;
                (*act()).target = ch_handle(e);
                return 3;
            }
        }
        4
    }

    /// 0x4c6800 ai_state::tentacle_beast_start_grab.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_start_grab(self_: *mut ai_state) {
        start_grab(self_);
    }
    unsafe fn start_grab(ai: *mut ai_state) {
        count(C_START_GRAB); // here, so the calls from inside the unit count too
        let ow = owner(ai);
        let m = rs_tentacle_cb_find_move(ow, 0, 0x86);
        *emerge_move(ai) = rs_tentacle_cb_play_move(ow, move_as_int(m), 1.0, false, false, false);
        rs_tentacle_cb_ai_set_mode(ai, AI_STATE_COMBAT, AIS_TENTACLE_GRAB);
        tentacle_beast_grab_ready = 0;
        rs_tentacle_cb_timer_invalidate(grab_timer());
    }

    /// 0x4c6850 ai_state::tentacle_beast_ai_grab.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_ai_grab(self_: *mut ai_state, victim: *mut Character) {
        ai_grab(self_, victim);
    }
    unsafe fn ai_grab(ai: *mut ai_state, victim: *mut Character) {
        count(C_AI_GRAB); // here, so the calls from inside the unit count too
        if exp_on() {
            exp_ai_grab(ai, victim);
            return;
        }
        let ow = owner(ai);
        ai_move_flags |= 4;
        if rs_tentacle_cb_move_finished(ow, *emerge_move(ai)) {
            *emerge_move(ai) = -1;
            rs_tentacle_cb_ai_go_idle(ai);
            return;
        }
        if rs_tentacle_cb_move_trigger_fired(ow, 7, false) == 0 || victim.is_null() {
            return;
        }
        let m = rs_tentacle_cb_charinfo_find_move(ch_info(victim), 0xe, 0x8c, true);
        if m.is_null() {
            return;
        }
        let anim = mv_anim(m);
        if anim == -1 {
            return;
        }
        rs_tentacle_cb_clear_state_anims(ch_instance(victim));
        rs_tentacle_cb_set_state_weight(ch_instance(victim), anim, 1.0);
        (*act()).victim = ch_handle(victim);
        (*act()).release_hp = ch_hp(victim) * 0.75;
        rs_tentacle_cb_timer_set(addr_of_mut!((*act()).hold_timer), 30000);
        rs_tentacle_cb_timer_set(addr_of_mut!((*act()).squeeze_timer), 0);
        rs_tentacle_cb_set_flag_2_4(victim, -1);
        *ch_flags(victim) |= CF_TENTACLE_HELD;
        // not NULL-tested in the original
        let hold = rs_tentacle_cb_charinfo_find_move(ch_info(ow), 0xe, 0x8d, true);
        fld!(ow, CH_ANIM_READY, i32) = core::ptr::read_volatile(hold.wrapping_add(MV_ANIM) as *const i32);
        fld!(ow, CH_ANIM_READY_HURT, i32) = fld!(ow, CH_ANIM_READY, i32);
        rs_tentacle_cb_update_locomotion_anim(ow);
        let head = party_head();
        let mut p = pl_next(head);
        while p != head {
            if pl_handle(p) != ch_handle(victim) {
                rs_tentacle_cb_party_set_leader(p);
                return;
            }
            p = pl_next(p);
        }
    }

    /// 0x4c69e0 ai_state::tentacle_beast_start_release.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_start_release(self_: *mut ai_state) {
        start_release(self_);
    }
    unsafe fn start_release(ai: *mut ai_state) {
        count(C_START_RELEASE); // here, so the calls from inside the unit count too
        if rs_tentacle_cb_ai_is_mode(ai, AI_STATE_COMBAT, AIS_TENTACLE_RELEASE) {
            return;
        }
        let ow = owner(ai);
        if !rs_tentacle_cb_get_current_move(ow).is_null() {
            return;
        }
        let m = rs_tentacle_cb_find_move(ow, 0, 0x87);
        *emerge_move(ai) = rs_tentacle_cb_play_move(ow, move_as_int(m), 1.0, true, false, false);
        rs_tentacle_cb_ai_set_mode(ai, AI_STATE_COMBAT, AIS_TENTACLE_RELEASE);
        fld!(ai, AI_PRIORITY, i32) = 99999;
        ai_move_flags |= 4;
        if rs_tentacle_cb_mp_is_host() {
            rs_tentacle_cb_mp_send_obj_update(ow, 0);
            rs_tentacle_cb_mp_send_swi_boss(ow, AI_STATE_COMBAT, AIS_TENTACLE_RELEASE);
        }
    }

    /// 0x4c6a80 ai_state::tentacle_beast_ai_release.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_ai_release(self_: *mut ai_state) {
        ai_release(self_);
    }
    unsafe fn ai_release(ai: *mut ai_state) {
        count(C_AI_RELEASE); // here, so the calls from inside the unit count too
        if exp_on() {
            exp_ai_release(ai);
            return;
        }
        let ow = owner(ai);
        let mut orient = matrix::default();
        let mut pos = vector3::default();
        ai_move_flags |= 4;
        if rs_tentacle_cb_move_finished(ow, *emerge_move(ai)) {
            rs_tentacle_cb_ai_go_idle(ai);
            *emerge_move(ai) = -1;
            return;
        }
        if rs_tentacle_cb_move_trigger_fired(ow, 8, false) == 0 {
            return;
        }
        (*act()).thrown = (*act()).victim;
        (*act()).victim = -1;
        (*act()).throw_gravity = 0.0;
        let victim = lfh((*act()).thrown);
        rs_tentacle_cb_bone_world_transform(ch_instance(ow), (*act()).grab_tag, ch_orient(ow), ch_pos(ow), &mut orient, &mut pos);
        // the victim is not NULL-tested in the original
        let vp = core::ptr::read_volatile(ch_pos(victim));
        let s = (*act()).swipe_pos;
        let d = vector3 { x: s.x - vp.x, y: s.y - vp.y, z: s.z - vp.z };
        (*act()).throw_velocity = scale3(d, 2.0f32 / 3.0);
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*act()).squeeze_timer));
        let ready = rs_tentacle_cb_charinfo_find_move(ch_info(ow), 0xe, 0x93, true);
        fld!(ow, CH_ANIM_READY, i32) = core::ptr::read_volatile(ready.wrapping_add(MV_ANIM) as *const i32);
        let hurt = rs_tentacle_cb_charinfo_find_move(ch_info(ow), 0xe, 0x95, true);
        fld!(ow, CH_ANIM_READY_HURT, i32) = core::ptr::read_volatile(hurt.wrapping_add(MV_ANIM) as *const i32);
        rs_tentacle_cb_update_locomotion_anim(ow);
        if victim == cur_character {
            rs_tentacle_cb_camera_set_target(victim);
        }
    }

    /// 0x4c6c20 tentacle_begin_rise.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_begin_rise(t: *mut tentacle_info) {
        begin_rise(t);
    }
    unsafe fn begin_rise(t: *mut tentacle_info) {
        count(C_BEGIN_RISE); // here, so the calls from inside the unit count too
        rs_tentacle_cb_timer_set(addr_of_mut!((*t).sink_timer), 7000);
        (*t).flags |= TENTACLE_RISING;
    }

    /// 0x4c6c50 tentacle_begin_sink.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_begin_sink(t: *mut tentacle_info, ms: i32) {
        begin_sink(t, ms);
    }
    unsafe fn begin_sink(t: *mut tentacle_info, ms: i32) {
        count(C_BEGIN_SINK); // here, so the calls from inside the unit count too
        if exp_on() {
            exp_begin_sink(t, ms);
            return;
        }
        if (*t).victim != -1 {
            start_release(ch_ai((*t).character));
            return;
        }
        if (*t).thrown != -1 {
            return;
        }
        rs_tentacle_cb_timer_set(addr_of_mut!((*t).sink_timer), ms);
        (*t).flags |= TENTACLE_SINKING;
        party_stop_attacking(t);
    }

    /// 0x4c6d10 ai_state::tentacle_beast_boss_load.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_boss_load(self_: *mut ai_state) {
        boss_load(self_);
    }
    unsafe fn boss_load(ai: *mut ai_state) {
        count(C_BOSS_LOAD); // here, so the calls from inside the unit count too
        let mut zero = vector3::default();
        let mut out = matrix::default();
        let mut identity = matrix::default();
        rs_tentacle_cb_vector3_zero(&mut zero);
        rs_tentacle_cb_make_identity(&mut identity);
        if tentacle_beast_loaded == 0 {
            for i in 0..NUM_TENTACLES {
                (*records().add(i)).character = null_mut();
            }
            tentacle_beast_loaded = 1;
            tentacle_beast_battle_started = 0;
            tentacle_beast_tentacles_lost = 0;
            tentacle_beast_tentacles_up = 0;
            tentacle_beast_grab_ready = 1;
            rs_tentacle_cb_timer_set(grab_timer(), 0);
        }
        let mut i = 0usize;
        while i < NUM_TENTACLES {
            if (*records().add(i)).character.is_null() {
                break;
            }
            i += 1;
        }
        if i == NUM_TENTACLES {
            count(EV_RECORD_PAST_END); // not bounded in the original: the record past the array
        }
        let ow = owner(ai);
        tentacle_beast_active_tentacle = records().wrapping_add(i);
        (*act()).character = ow;
        let max = rs_tentacle_cb_get_max_stat(ow, 0);
        (*act()).hp_mark = maths::hp_mark(ch_hp(ow), max);
        (*act()).thrown = -1;
        (*act()).victim = -1;
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*act()).sink_timer));
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*act()).hold_timer));
        rs_tentacle_cb_timer_invalidate(addr_of_mut!((*act()).squeeze_timer));
        rs_tentacle_cb_timer_set_random(addr_of_mut!((*act()).think_timer), 2500, 5000);
        (*act()).hold_time = 0.0;
        (*act()).up_time = 0.0;
        (*act()).splash_fx = -1;
        (*act()).death_anim = -1;
        (*act()).flags = 0;
        (*act()).target = -1;
        let ca = fld!(ch_instance(ow), INST_CHARACTER, *mut u8);
        let tag = rs_tentacle_cb_find_mesh_tag(ca, cstr!("$tag-27-swipe"));
        rs_tentacle_cb_bone_world_transform(ch_instance(ow), tag, ch_orient(ow), ch_pos(ow), &mut out,
                                            addr_of_mut!((*act()).swipe_pos));
        let t = act();
        let p = *ch_pos(ow);
        let s = (*t).swipe_pos;
        (*t).reach = maths::len_of_difference([p.x, p.y, p.z], [s.x, s.y, s.z]);
        let tag = rs_tentacle_cb_find_mesh_tag(ca, cstr!("$tag-35-squeeze"));
        rs_tentacle_cb_bone_world_transform(ch_instance(ow), tag, &mut identity, &mut zero, &mut out,
                                            addr_of_mut!((*act()).squeeze_pos));
        (*act()).squeeze_pos = add3((*act()).squeeze_pos, *ch_pos(ow));
        let tag = rs_tentacle_cb_find_mesh_tag(ca, cstr!("$tag-26-pickup"));
        rs_tentacle_cb_bone_world_transform(ch_instance(ow), tag, ch_orient(ow), ch_pos(ow), &mut out,
                                            addr_of_mut!((*act()).pickup_pos));
        (*act()).grab_tag = rs_tentacle_cb_find_mesh_tag(ca, cstr!("$tag-grab-point"));
        tentacle_move_1 = rs_tentacle_cb_find_move(ow, 0, 1);
        tentacle_move_2 = rs_tentacle_cb_find_move(ow, 0, 2);
        tentacle_move_86 = rs_tentacle_cb_find_move(ow, 0, 0x86);
        tentacle_move_87 = rs_tentacle_cb_find_move(ow, 0, 0x87);
        for k in 0..5 {
            (*act()).slots[k].handle = -1;
        }
        rs_tentacle_cb_combat_set_owner(ow, ow);
        rs_tentacle_cb_ai_go_idle(ai);
        fld!(ow, CH_CUR_ANIM, i32) = -1;
        *ch_flags(ow) |= 0x20000;
    }

    /// 0x4c7050 tentacle_beast_unload.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_unload() {
        count(C_UNLOAD);
        tentacle_beast_loaded = 0;
    }

    /// 0x4c7060 ai_state::tentacle_beast_ai_idle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_ai_idle(self_: *mut ai_state) {
        count(C_AI_IDLE);
        rs_tentacle_cb_ai_set_mode(self_, AI_STATE_COMBAT, AIS_CLOSE_COMBAT);
    }

    /// 0x4c7070 ai_state::tentacle_beast_ai_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_ai_frame(self_: *mut ai_state) {
        ai_frame(self_);
    }
    unsafe fn ai_frame(ai: *mut ai_state) {
        count(C_AI_FRAME); // here, so the calls from inside the unit count too
        let ow = owner(ai);
        tentacle_beast_active_tentacle = find(ow);
        if act().is_null() {
            return;
        }
        if rs_tentacle_cb_ai_is_combat_e_or_sneak_attack(ai) {
            if rs_tentacle_cb_ai_combat_toggle_ready_stance(ai) {
                if ((*act()).flags & TENTACLE_SUBMERGED) == 0 {
                    (*act()).flags &= !TENTACLE_RISING;
                    tentacle_beast_tentacles_up += 1;
                    rs_tentacle_cb_ai_set_mode(ai, AI_STATE_COMBAT, AIS_CLOSE_COMBAT);
                } else {
                    (*act()).flags &= !TENTACLE_SINKING;
                    rs_tentacle_cb_ai_go_idle(ai);
                }
            }
            return;
        }
        if tentacle_beast_battle_started == 0 {
            return;
        }
        if ((*act()).flags & (TENTACLE_SUBMERGED | TENTACLE_RISING | TENTACLE_SINKING)) != 0 {
            return;
        }
        (*act()).up_time = reported_frametime + (*act()).up_time;
        if rs_tentacle_cb_timer_elapsed(addr_of_mut!((*act()).squeeze_timer)) {
            let v = lfh((*act()).victim);
            if !v.is_null() {
                exp_hold_tick(v, ch_handle(ow));
            }
            rs_tentacle_cb_timer_set(addr_of_mut!((*act()).squeeze_timer), 6000);
        }
        if (*act()).victim != -1 && rs_tentacle_cb_ai_is_mode(ai, AI_STATE_COMBAT, AIS_CLOSE_COMBAT) {
            if (*act()).hold_time < 7.5 {
                (*act()).hold_time = 11.25;
            }
            (*act()).hold_time = reported_frametime + (*act()).hold_time;
            return;
        }
        let mut target = lfh((*act()).target);
        let result = select_action(ai);
        match result {
            0 => rs_tentacle_cb_ai_go_idle(ai),
            3 => {
                if (*act()).target != fld!(ai, AI_TARGET, i32) {
                    let h = (*act()).target;
                    fld!(ai, AI_TARGET, i32) = h;
                    fld!(ch_combat(ow), CB_TARGET, i32) = h;
                    target = lfh(fld!(ai, AI_TARGET, i32));
                }
                (*act()).hold_time = 0.0;
            }
            4 => (*act()).hold_time = reported_frametime + (*act()).hold_time,
            _ => {}
        }
        if result == 3 && (*act()).move_ == tentacle_move_86 {
            start_grab(ai);
            return;
        }
        match fld!(ai, AI_SUBMODE, i32) {
            AIS_CLOSE_COMBAT => {
                fld!(ai, AI_ATTACK_RANGE, f32) = fld!(ch_info(ow), CI_ATTACK_RADIUS, f32);
                let m = (*act()).move_;
                if !m.is_null() {
                    rs_tentacle_cb_combat_update(ow, fld!(m, MV_ID, i32));
                }
            }
            AIS_TENTACLE_GRAB => ai_grab(ai, target),
            AIS_TENTACLE_RELEASE => ai_release(ai),
            AIS_GET_CLOSE => {
                rs_tentacle_cb_ai_set_mode(ai, AI_STATE_COMBAT, AIS_CLOSE_COMBAT);
            }
            _ => {}
        }
    }

    /// 0x4c7330 tentacle_find.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_find(c: *mut Character) -> *mut tentacle_info {
        find(c)
    }
    unsafe fn find(c: *mut Character) -> *mut tentacle_info {
        count(C_FIND); // here, so the calls from inside the unit count too
        for i in 0..NUM_TENTACLES {
            if (*records().add(i)).character == c {
                return records().add(i);
            }
        }
        null_mut()
    }

    /// 0x4c7360 ai_state::tentacle_beast_check_stage.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_check_stage(self_: *mut ai_state) {
        check_stage(self_);
    }
    unsafe fn check_stage(ai: *mut ai_state) {
        count(C_CHECK_STAGE); // here, so the calls from inside the unit count too
        let ow = owner(ai);
        let t = find(ow);
        if t.is_null() {
            return;
        }
        if rs_tentacle_cb_timer_elapsed(addr_of_mut!((*t).sink_timer)) {
            rs_tentacle_cb_timer_invalidate(addr_of_mut!((*t).sink_timer));
            if ((*t).flags & TENTACLE_SUBMERGED) != 0 {
                resurface(t);
            } else {
                submerge(t);
            }
        }
        if tentacle_beast_battle_started == 0 {
            return;
        }
        if ((*t).flags & (TENTACLE_SUBMERGED | TENTACLE_RISING | TENTACLE_SINKING)) != 0 {
            return;
        }
        if ch_hp((*t).character) <= 0.0 {
            if (*t).victim != -1 {
                start_release(ai);
                return;
            }
            if rs_tentacle_cb_get_current_move((*t).character).is_null() && (*t).death_anim == -1 {
                tentacle_beast_tentacles_lost += 1;
                tentacle_beast_tentacles_up -= 1;
                *ch_flags(ow) |= CF_HIDDEN | CF_DEAD;
                let m = rs_tentacle_cb_find_move(ow, 6, 0x22);
                (*t).death_anim = rs_tentacle_cb_play_move(ow, move_as_int(m), 1.0, true, true, false);
                return;
            }
            if (*t).death_anim != -1 && !rs_tentacle_cb_move_playing(ow, (*t).death_anim, null_mut()) {
                (*t).flags |= TENTACLE_SUBMERGED;
                fld!(ow, CH_OBJ_FLAGS, u32) &= !1;
            }
            return;
        }
        if (*t).victim == -1 || rs_tentacle_cb_ai_is_mode(ai, AI_STATE_COMBAT, AIS_TENTACLE_RELEASE) {
            return;
        }
        if ch_hp((*t).character) < (*t).release_hp || rs_tentacle_cb_timer_elapsed(addr_of_mut!((*t).hold_timer)) {
            start_release(ai);
        }
    }

    /// 0x4c74f0 tentacle_beast_tentacle_submerge.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_tentacle_submerge(t: *mut tentacle_info) {
        submerge(t);
    }
    unsafe fn submerge(t: *mut tentacle_info) {
        count(C_SUBMERGE); // here, so the calls from inside the unit count too
        rs_tentacle_cb_ai_goals_clear(ch_ai((*t).character));
        rs_tentacle_cb_ai_set_combat_mode_goal(ch_ai((*t).character), false, 1000);
        (*t).flags |= TENTACLE_SUBMERGED;
        tentacle_beast_tentacles_up -= 1;
        (*t).splash_fx = rs_tentacle_cb_fx_attach_to_character(cstr!("splash.vfx"), ch_handle((*t).character), -1, -1, false, false);
    }

    /// 0x4c7570 tentacle_beast_tentacle_resurface.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_tentacle_resurface(t: *mut tentacle_info) {
        resurface(t);
    }
    unsafe fn resurface(t: *mut tentacle_info) {
        count(C_RESURFACE); // here, so the calls from inside the unit count too
        let hp = ch_hp((*t).character);
        let mut mark = maths::hp_mark(hp, rs_tentacle_cb_get_max_stat((*t).character, 0));
        if 0.0 > mark {
            mark = 0.0;
        }
        (*t).hp_mark = mark;
        rs_tentacle_cb_ai_goals_clear(ch_ai((*t).character));
        rs_tentacle_cb_ai_set_combat_mode_goal(ch_ai((*t).character), true, 1000);
        (*t).flags &= !TENTACLE_SUBMERGED;
        (*t).up_time = 0.0;
        (*t).hold_time = 0.0;
        (*t).splash_fx = rs_tentacle_cb_fx_attach_to_character(cstr!("splash.vfx"), ch_handle((*t).character), -1, -1, false, false);
    }

    /// 0x4c7640 tentacle_beast_battle_update.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_battle_update() {
        count(C_BATTLE_UPDATE);
        if tentacle_test_mode == 1 {
            cycle();
            return;
        }
        if tentacle_beast_battle_started == 0 {
            return;
        }
        if tentacle_beast_grab_ready == 0 && rs_tentacle_cb_timer_elapsed(grab_timer()) {
            tentacle_beast_grab_ready = 1;
        }
        let mut alive = 0;
        let head = party_head();
        let mut p = pl_next(head);
        while p != head {
            // not NULL-tested in the original
            let c = lfh(pl_handle(p));
            if (*ch_flags(c) & CF_DEAD) == 0 {
                alive += 1;
            }
            p = pl_next(p);
        }
        if alive == 1 {
            tentacle_beast_grab_ready = 0;
        }
    }

    /// 0x4c76d0 tentacle_beast_cycle_tentacles.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_cycle_tentacles() {
        cycle();
    }
    unsafe fn cycle() {
        count(C_CYCLE); // here, so the calls from inside the unit count too
        let mut sinking = 0;
        let mut rising = 0;
        let mut up: i32 = -1;
        for i in 0..NUM_TENTACLES {
            let f = (*records().add(i)).flags;
            if (f & TENTACLE_RISING) != 0 {
                rising += 1;
            } else if (f & TENTACLE_SINKING) != 0 {
                sinking += 1;
            } else if (f & TENTACLE_SUBMERGED) == 0 {
                up = i as i32;
            }
        }
        if rising != 0 || sinking != 0 {
            return;
        }
        if up != -1 {
            begin_sink(records().add(up as usize), 5000);
            tentacle_last_cycled = up;
            return;
        }
        let k = tentacle_last_cycled.wrapping_add(1) % 4;
        if !(0..4).contains(&k) {
            count(EV_CYCLE_INDEX);
        }
        begin_rise(records().wrapping_offset(k as isize));
    }

    /// 0x4c7770 tentacle_get_attack_kind.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_get_attack_kind(c: *mut Character) -> i32 {
        count(C_GET_ATTACK_KIND);
        let t = find(c);
        if t.is_null() {
            return -1;
        }
        if (*t).move_ == tentacle_move_1 {
            return 0;
        }
        if (*t).move_ == tentacle_move_86 {
            return 2;
        }
        if (*t).move_ == tentacle_move_2 {
            1
        } else {
            -1
        }
    }

    /// 0x4c77c0 tentacle_collect_area_hits.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_collect_area_hits(c: *mut Character) -> bool {
        count(C_COLLECT_AREA_HITS);
        let t = find(c);
        if t.is_null() {
            return false;
        }
        if (*t).move_ != tentacle_move_1 {
            return false;
        }
        (*t).num_hits = 0;
        let group = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
        if group.is_null() {
            return false;
        }
        let mut i = 0;
        while i < fld!(group, GRP_COUNT, i32) {
            let h = *(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize);
            let m = lfh(h);
            // the members are not NULL-tested in the original
            if rs_tentacle_cb_distance_between_edges(c, m, true, -1) < (*t).reach
                && (core::ptr::read_volatile(ch_flags(m)) & CF_HIDDEN) == 0
                && rs_tentacle_cb_combat_test_defense(ch_combat(c), ch_combat(m))
            {
                if !exp_on() || (*t).num_hits < 4 {
                    if (*t).num_hits >= 4 {
                        count(EV_HITS_PAST_END); // a fifth hit writes over death_anim (G251)
                    }
                    *hit_slot(t, (*t).num_hits) = *(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize);
                    (*t).num_hits += 1;
                }
            }
            i += 1;
        }
        (*t).num_hits > 0
    }

    /// 0x4c78b0 tentacle_apply_area_hits.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_apply_area_hits(c: *mut Character) {
        count(C_APPLY_AREA_HITS);
        let t = find(c);
        if t.is_null() {
            return;
        }
        let mut i = 0;
        while i < (*t).num_hits {
            let m = lfh(*hit_slot(t, i));
            if !m.is_null() {
                rs_tentacle_cb_combat_resolve_hit_vs(ch_combat(c), ch_combat(m));
            }
            i += 1;
        }
    }

    /// 0x4c7910 tentacle_target_in_reach.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_target_in_reach(boss: *mut Character, target: *mut Character) -> bool {
        count(C_TARGET_IN_REACH);
        let t = find(boss);
        !t.is_null() && (*t).move_ == tentacle_move_1 && rs_tentacle_cb_distance_between_edges(boss, target, true, -1) < (*t).reach
    }

    /// 0x4c7960 tentacle_beast_frame_hook.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_beast_frame_hook(c: *mut Character) {
        count(C_FRAME_HOOK);
        let t = find(c);
        if t.is_null() {
            return;
        }
        if exp_on() {
            exp_frame_hook(c);
            return;
        }
        let v = lfh((*t).victim);
        if !v.is_null() {
            let mut p = vector3::default();
            rs_tentacle_cb_bone_world_transform(ch_instance(c), (*t).grab_tag, ch_orient(c), ch_pos(c), ch_orient(v), &mut p);
            let down = scale3((*ch_orient(v)).uvec, 1.5);
            p = sub3(p, down);
            *ch_pos(v) = p;
        }
        let r = lfh((*t).thrown);
        if r.is_null() {
            return;
        }
        let step = scale3((*t).throw_velocity, reported_frametime);
        let mut landed = false;
        let mut ray: lobj_ray = core::mem::zeroed();
        let mut hit: lobj_hit = core::mem::zeroed();
        ray.min_radius = 0.0;
        ray.start = *ch_pos(r);
        ray.dir = step;
        ray._unk18 = 0.01;
        ray.flags = 0;
        ray.require_flags = 0x40;
        ray.exclude_flags = 0;
        rs_tentacle_cb_lobj_raycast_all(&mut ray, &mut hit);
        if hit.num_hits != 0 {
            *ch_pos(r) = add3(scale3(ray.dir, hit.t), *ch_pos(r));
            (*ch_pos(r)).y += 0.5;
            landed = true;
        } else {
            *ch_pos(r) = add3(*ch_pos(r), ray.dir);
        }
        let damp = maths::damp(reported_frametime);
        (*t).throw_velocity.x *= damp;
        (*t).throw_velocity.z *= damp;
        (*t).throw_velocity.y = maths::fall_velocity((*t).throw_velocity.y, reported_frametime, (*t).throw_gravity);
        (*t).throw_gravity = maths::next_gravity(reported_frametime, (*t).throw_gravity);
        if !landed {
            return;
        }
        *ch_flags(r) &= !CF_TENTACLE_HELD;
        rs_tentacle_cb_ai_go_idle(ch_ai(r));
        let up = vector3 { x: 0.0, y: 1.0, z: 0.0 };
        let mut fwd = (*ch_orient(r)).fvec;
        fwd.y = 0.0;
        rs_tentacle_cb_set_from_forward_up(ch_orient(r), &fwd, &up);
        rs_tentacle_cb_find_ground(r);
        (*t).thrown = -1;
        rs_tentacle_cb_timer_set(grab_timer(), 10000);
        let m = rs_tentacle_cb_find_move(r, 8, 1);
        if !m.is_null() {
            let h = rs_tentacle_cb_play_move(r, move_as_int(m), 1.0, false, false, false);
            rs_tentacle_cb_set_flag_2_4(r, h);
        } else {
            rs_tentacle_cb_clear_flag_2_4(r);
        }
    }

    /// cmd_tentacles' and cmd_tentacle_test's shared body (the C++ writes it twice).
    unsafe fn place_party_and_dive() {
        let nav = rs_tentacle_cb_navpoint_find(cstr!("$npc034"));
        let head = party_head();
        let mut p = pl_next(head);
        while p != head {
            let info = (addr_of_mut!(char_infos) as *mut u8).wrapping_offset(fld!(p, PL_CHAR_INFO, i32) as isize * CI_SIZE_OF as isize);
            let species = fld!(info, CI_SPECIES, i32);
            if species == SPECIES_JOSEPH {
                let c = lfh(pl_handle(p));
                *ch_pos(c) = fld!(nav, NAV_POS, vector3);
                fld!(c, CH_LAYER, i32) = fld!(nav, NAV_LAYER, i32);
                rs_tentacle_cb_party_set_leader(p);
            } else if species == SPECIES_FLECE {
                let c = lfh(pl_handle(p));
                *ch_pos(c) = fld!(nav, NAV_POS, vector3);
                fld!(c, CH_LAYER, i32) = fld!(nav, NAV_LAYER, i32);
                *ch_pos(c) = sub3(*ch_pos(c), vector3 { x: 2.0, y: 2.0, z: 2.0 });
            } else if species == SPECIES_ROSALIND || species == SPECIES_JEKHAR {
                let c = lfh(pl_handle(p));
                *ch_flags(c) |= CF_HIDDEN;
            }
            p = pl_next(p);
        }
        rs_tentacle_cb_camera_set_target(cur_character);
        rs_tentacle_cb_camera_snap_to_target(true, true);
        let keep = maths::keep_index(rs_tentacle_cb_frand());
        for i in 0..NUM_TENTACLES {
            let c = (*records().add(i)).character;
            *ch_flags(c) |= CF_COMBAT_READY;
            rs_tentacle_cb_ai_go_idle(ch_ai(c));
            if i as i32 != keep {
                begin_sink(records().add(i), 7000);
            }
        }
        tentacle_beast_tentacles_up = 4;
    }

    /// 0x4c7cc0 cmd_tentacles.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_cmd_tentacles() {
        count(C_CMD_TENTACLES);
        place_party_and_dive();
        tentacle_beast_battle_started = 1;
    }

    /// 0x4c7e90 cmd_tentacle_test.
    #[no_mangle]
    pub unsafe extern "C" fn rs_tentacle_cmd_tentacle_test() {
        count(C_CMD_TENTACLE_TEST);
        tentacle_test_mode = 1;
        place_party_and_dive();
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn hp_mark_one_rounding() {
        assert_eq!(hp_mark(100.0, 100), (1.0f64 - 0.3f32 as f64) as f32);
        let found = (1..20000).any(|i| {
            let hp = i as f32 * 0.37;
            hp_mark(hp, 977) != hp / 977.0f32 - 0.3f32
        });
        assert!(found, "the f32 form never differs: the test does not see the evaluation width");
    }

    #[test]
    fn reach_and_throw() {
        assert_eq!(len_of_difference([3.0, 4.0, 12.0], [0.0, 0.0, 0.0]), 13.0);
        assert_eq!(throw_component(3.0, 0.0), 3.0f32 * (2.0f32 / 3.0));
        let found = (1..20000).any(|i| {
            let s = i as f32 * 0.731 - 5000.0;
            exp_throw_component(s, 1.25) != throw_component(s, 1.25)
        });
        assert!(found, "the two throw forms never differ: the test does not see the double 2/3");
    }

    #[test]
    fn flight() {
        assert_eq!(damp(0.0), 1.0);
        assert_eq!(next_gravity(0.0, 2.0), 2.0);
        assert!(fell_below(-4.0, 0.0));
        assert!(!fell_below(-3.0, 0.0));
        assert_eq!(hang_component(2.0, 1.0), 0.5);
        assert_eq!(keep_index(0.99997), 3);
        assert_eq!(keep_index(0.0), 0);
        let found = (1..20000).any(|i| {
            let dt = i as f32 * 0.0000371;
            fall_velocity(3.3, dt, 17.7) != 3.3f32 - dt * 17.7f32
        });
        assert!(found, "the f32 fall never differs: the test does not see the evaluation width");
    }
}
