//! Round 4 of the parallel Rust port (2026-12-15): the bosses Pyrul and Machival, one module:
//! - Pyrul (species 0xc4; game/unnamed_pyrul_0x4b87c0.cpp, 0x4b87c0-0x4b9e62): three HP stages, fire missiles, a wall of
//!   fire and meteor storms, two console commands;
//! - Machival (species 0xc5; game/unnamed_machival_0x4c0c40.cpp, 0x4c0c40-0x4c20d8): one stage of moves, timed spells,
//!   a knock-down, the teleport between six navpoints, one console command.
//!
//! Each `rs_pyrul_machival_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined). The float expressions of more than one
//! operation are evaluated in f64 and rounded where the C++ rounds, as read in the clang x64 objects (2026-12-15):
//! - pyrul_point_in_attack_cone, machival_offense_point_reaches: the dot `(d.x*dir.x + d.y*dir.y) + d.z*dir.z` in f64,
//!   compared unrounded against the widened cos (ucomisd);
//! - machival_count_targets_in_reach: the dot `(dir.y*d.y + dir.x*d.x) + d.z*dir.z` in f64, rounded to f32 (the local
//!   `dot`), compared in f32;
//! - machival_knock_down_party: `len_sq()` `(x*x + y*y) + z*z` in f64, rounded at its return, `< 64.0f` (clang compares
//!   the double against 64 - 2^-19, the same thing);
//! - machival_collect_area_hits: `dz*dz + dx*dx < 64.0f` in f64, unrounded;
//! - pyrul_fire_attack: the cross product's components `a*b - c*d` in f64, rounded at the vector3 constructor;
//! - the timer helpers: `(double)frand() * (double)(max - min)`, truncated (cvttsd2si);
//! - the weights `n * 0.1f` / `n * 0.5f`: the int converted straight to double (cvtsi2sd), times the widened float,
//!   rounded at the store.
//! Everything else is one f32 operation per stored value (pyrul_check_stage's `hp / (float)max` is a divss).
//!
//! All data stays C++'s: the state objects `pyrul` and `machival` and their move pointers. Character, ai_state,
//! living_combat, char_info, move_info, spell_info, character_instance, navpoint, ai_group, Player and effect_object are
//! read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/pyrul_machival_rust.h); the two state objects and the small boss records are
//! `#[repr(C)]` mirrors with compile-time asserts. Every call out of the units goes through an `extern "C"` shim
//! `pyrul_machival_cb_*` (src/decomp/modern/rust_pyrul_machival.cpp); calls between the units' own functions are plain
//! Rust calls. The 16 ai_state members take the ai_state as `self_`.
//!
//! The original's out-of-range accesses (src/rust/notes/pyrul_machival.md, "Undefined behaviour") are kept where the
//! C++ writes or reads static data (the same address through a raw pointer: the offense point -1 of every retail move,
//! the sixth area hit) and counted in event slots after the function counters; where the C++ overflows a stack array
//! the Rust array is larger and the event is counted.
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the units that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::cvtt;
    /// The timer helpers: `min + (int)(frand() * (max - min))` (the product in f64, the int sums wrapping).
    #[inline]
    pub fn random_timeout(min: i32, max: i32, frand: f32) -> i32 {
        min.wrapping_add(cvtt(frand as f64 * max.wrapping_sub(min) as f64))
    }
    /// The cone dot of pyrul_point_in_attack_cone / machival_offense_point_reaches, f64, unrounded.
    #[inline]
    pub fn cone_dot(d: [f32; 3], dir: [f32; 3]) -> f64 {
        (d[0] as f64 * dir[0] as f64 + d[1] as f64 * dir[1] as f64) + d[2] as f64 * dir[2] as f64
    }
    /// machival_count_targets_in_reach's dot `(dir.y*d.y + dir.x*d.x) + d.z*dir.z`, rounded to f32.
    #[inline]
    pub fn reach_dot(dir: [f32; 3], d: [f32; 3]) -> f32 {
        ((dir[1] as f64 * d[1] as f64 + dir[0] as f64 * d[0] as f64) + d[2] as f64 * dir[2] as f64) as f32
    }
    /// vector3::len_sq `(x*x + y*y) + z*z`, rounded at its return.
    #[inline]
    pub fn len_sq(v: [f32; 3]) -> f32 {
        let (x, y, z) = (v[0] as f64, v[1] as f64, v[2] as f64);
        ((x * x + y * y) + z * z) as f32
    }
    /// machival_collect_area_hits: `dz*dz + dx*dx` in f64, unrounded.
    #[inline]
    pub fn hsq(dx: f32, dz: f32) -> f64 {
        let (x, z) = (dx as f64, dz as f64);
        z * z + x * x
    }
    /// `a*b - c*d` in f64, rounded (one component of pyrul_fire_attack's cross product).
    #[inline]
    pub fn cross1(a: f32, b: f32, c: f32, d: f32) -> f32 {
        (a as f64 * b as f64 - c as f64 * d as f64) as f32
    }
    /// `n * w` for an int count and a float weight: the int straight to double, rounded at the store.
    #[inline]
    pub fn weight(n: i32, w: f32) -> f32 {
        (n as f64 * w as f64) as f32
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
    const EMPTY_TARGET: boss_target = boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0 };
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct boss_offense_point {
        pub tag: i32,
        pub dir: vector3,
        pub pos: vector3,
    }
    /// The Pyrul's state `pyrul` (engine/ai/boss_ai.h; 0x5b0 bytes in the 64-bit build, the last 4 padding).
    #[repr(C)]
    pub struct pyrul_boss {
        pub stage: i32,
        pub target_stage: i32,
        pub _unk30: i32,
        pub missile_bone: i32,
        pub combat_enabled: u8,
        pub _pad39: [u8; 3],
        pub threat: [boss_threat; 5],
        pub num_offense_points: i32,
        pub offense_points: [boss_offense_point; 10],
        pub attacks: [[boss_attack; 10]; 3],
        pub cur_move: *mut boss_attack,
        pub move_timer: GameTimer,
        pub target: i32,
        pub target_timer: GameTimer,
        pub timer_a: GameTimer,
        pub timer_b: GameTimer,
        pub ground_fx: i32,
        pub _unk2ac: i32,
        pub _unk2b0: i32,
        pub _unk2b4: i32,
        pub num_hits: i32,
        pub hits: [i32; 5],
    }
    /// The Machival's state `machival` (engine/ai/boss_ai.h; 0x370 bytes in the 64-bit build).
    #[repr(C)]
    pub struct machival_boss {
        pub _unk030: i32,
        pub combat_enabled: u8,
        pub timers_started: u8,
        pub _pad036: [u8; 2],
        pub threat: [boss_threat; 5],
        pub num_offense_points: i32,
        pub offense_points: [boss_offense_point; 10],
        pub attacks: [[boss_attack; 10]; 1],
        pub current_move: *mut boss_attack,
        pub timer_310: GameTimer,
        pub target_handle: i32,
        pub attack_timer: GameTimer,
        pub teleport_timer: GameTimer,
        pub spell100_timer: GameTimer,
        pub spell101_timer: GameTimer,
        pub spell102_timer: GameTimer,
        pub cast_anim: i32,
        pub casting_spell: i32,
        pub party_spell_timer: GameTimer,
        pub area_hit_count: i32,
        pub area_hits: [i32; 5],
        pub teleports: [*mut u8; 6],
        pub teleport_navpoint: *mut u8,
        pub teleport_pos: vector3,
    }

    // The same numbers as engine/rust/pyrul_machival_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 0x24 && offset_of!(matrix, uvec) == 0xc);
        assert!(offset_of!(matrix, fvec) == 0x18);
        assert!(size_of::<boss_attack>() == 0x20 && size_of::<boss_threat>() == 0x18 && size_of::<boss_offense_point>() == 0x1c);
        assert!(size_of::<boss_target>() == 0x18 && offset_of!(boss_target, dist) == 8 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<pyrul_boss>() == 0x5b0 && offset_of!(pyrul_boss, threat) == 0x14);
        assert!(offset_of!(pyrul_boss, num_offense_points) == 0x8c && offset_of!(pyrul_boss, offense_points) == 0x90);
        assert!(offset_of!(pyrul_boss, attacks) == 0x1a8 && offset_of!(pyrul_boss, cur_move) == 0x568);
        assert!(offset_of!(pyrul_boss, move_timer) == 0x570 && offset_of!(pyrul_boss, target) == 0x574);
        assert!(offset_of!(pyrul_boss, target_timer) == 0x578 && offset_of!(pyrul_boss, timer_a) == 0x57c);
        assert!(offset_of!(pyrul_boss, timer_b) == 0x580 && offset_of!(pyrul_boss, ground_fx) == 0x584);
        assert!(offset_of!(pyrul_boss, _unk2ac) == 0x588 && offset_of!(pyrul_boss, num_hits) == 0x594);
        assert!(offset_of!(pyrul_boss, hits) == 0x598);
        assert!(size_of::<machival_boss>() == 0x370 && offset_of!(machival_boss, threat) == 8);
        assert!(offset_of!(machival_boss, num_offense_points) == 0x80 && offset_of!(machival_boss, offense_points) == 0x84);
        assert!(offset_of!(machival_boss, attacks) == 0x19c && offset_of!(machival_boss, current_move) == 0x2e0);
        assert!(offset_of!(machival_boss, target_handle) == 0x2ec && offset_of!(machival_boss, attack_timer) == 0x2f0);
        assert!(offset_of!(machival_boss, teleport_timer) == 0x2f4 && offset_of!(machival_boss, spell100_timer) == 0x2f8);
        assert!(offset_of!(machival_boss, spell101_timer) == 0x2fc && offset_of!(machival_boss, spell102_timer) == 0x300);
        assert!(offset_of!(machival_boss, cast_anim) == 0x304 && offset_of!(machival_boss, casting_spell) == 0x308);
        assert!(offset_of!(machival_boss, party_spell_timer) == 0x30c && offset_of!(machival_boss, area_hit_count) == 0x310);
        assert!(offset_of!(machival_boss, area_hits) == 0x314 && offset_of!(machival_boss, teleports) == 0x328);
        assert!(offset_of!(machival_boss, teleport_navpoint) == 0x358 && offset_of!(machival_boss, teleport_pos) == 0x360);
    };

    // Character (obj base included), 64-bit offsets.
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_ORIENT: usize = 0x48;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_INSTANCE: usize = 0x328;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_COMBAT: usize = 0x5a8;
    const CH_HP: usize = 0x65c;
    const CH_LAYER: usize = 0x6f0;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_CUR_MOVE: usize = 0x738;
    const CH_INFO: usize = 0x788;
    // ai_state, living_combat, char_info, move_info, spell_info, character_instance, navpoint, ai_group, Player,
    // effect_object.
    const AI_SUBMODE: usize = 4;
    const AI_PRIORITY: usize = 0x38;
    const AI_OWNER: usize = 0x50;
    const AI_TARGET: usize = 0x68;
    const AI_GROUP: usize = 0x1c8;
    const CB_OWNER: usize = 0;
    const CB_TARGET: usize = 8;
    const CB_OPPONENT: usize = 0x10;
    const CB_STATE: usize = 0x20;
    const CI_FLAGS: usize = 0x300;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const MV_ANIM: usize = 0x10;
    const SPELL_SIZE: usize = 0xa8;
    const SPELL_VARIATION: usize = 0x78;
    const INST_UNKB4: usize = 0xcc;
    const NAV_HEADING: usize = 0x10;
    const NAV_POS: usize = 0x14;
    const GRP_COUNT: usize = 0;
    const GRP_MEMBERS: usize = 4;
    const PL_NEXT: usize = 0;
    const PL_HANDLE: usize = 0x14;
    const FX_HANDLE: usize = 0x90;
    const FX_NEXT: usize = 0xa8;
    const FX_SOURCE: usize = 0xc8;
    const FX_OWNER: usize = 0xd0;

    const CF_HIDDEN: u32 = 0x8;
    const GF_SINGLE_PLAYER: i32 = 0x1;
    const GF_MULTIPLAYER: i32 = 0x2;
    const GF_CUTSCENE: i32 = 0x20;
    const AI_STATE_COMBAT: i32 = 3;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_GET_FAR: i32 = 0x17;
    const AIS_MACHIVAL_TELEPORT: i32 = 0x33;
    const AIS_MACHIVAL_ARRIVE: i32 = 0x34;
    const SPELL_METEOR_STORM: i32 = 0x1c;
    const SPELL_WALL_OF_FIRE: i32 = 0x1d;
    const SPELL_PUSHBACK: i32 = 0x3a;
    const SPELL_PYRUL_FIRE_ARROW: i32 = 0x4d;
    const SPELL_PYRUL_FIREBALL: i32 = 0x4e;
    const SPELL_PYRUL_METEOR_STORM: i32 = 0x4f;
    const SPELL_MACHIVAL_PARTY: i32 = 0x5b;
    const SPELL_MACHIVAL_AT_SELF: i32 = 0x64;
    const SPELL_MACHIVAL_TARGET: i32 = 0x65;
    const SPELL_MACHIVAL_AT_FEET: i32 = 0x66;
    const SPELL_KNOCKDOWN_MOVE: i32 = 0x3b;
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

    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    unsafe fn submode(s: *mut ai_state) -> i32 {
        fld!(s, AI_SUBMODE, i32)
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
    unsafe fn ch_centre(c: *mut Character) -> *mut vector3 {
        (c as *mut u8).add(CH_CENTRE) as *mut vector3
    }
    unsafe fn ch_orient(c: *mut Character) -> *mut matrix {
        (c as *mut u8).add(CH_ORIENT) as *mut matrix
    }
    unsafe fn ch_instance(c: *mut Character) -> *mut u8 {
        fld!(c, CH_INSTANCE, *mut u8)
    }
    unsafe fn handle(c: *mut Character) -> i32 {
        fld!(c, CH_HANDLE, i32)
    }
    unsafe fn hidden(c: *mut Character) -> bool {
        fld!(c, CH_FLAGS, u32) & CF_HIDDEN != 0
    }
    fn add3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    fn sub3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    /// A pointer passed as play_move's int (the 64-bit build truncates it to its low 32 bits, as the C++ cast).
    fn move_as_int(m: *mut u8) -> i32 {
        m as usize as u32 as i32
    }

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        static mut pyrul: pyrul_boss;
        static mut pyrul_move_1_0: *mut boss_attack;
        static mut pyrul_move_1_1: *mut boss_attack;
        static mut pyrul_move_1_2: *mut boss_attack;
        static mut pyrul_move_2_0: *mut boss_attack;
        static mut pyrul_move_2_1: *mut boss_attack;
        static mut pyrul_move_2_2: *mut boss_attack;
        static mut pyrul_move_2_3: *mut boss_attack;
        static mut pyrul_move_3_0: *mut boss_attack;
        static mut pyrul_move_3_1: *mut boss_attack;
        static mut pyrul_move_3_2: *mut boss_attack;
        static mut pyrul_move_3_3: *mut boss_attack;
        static mut machival: machival_boss;
        static mut machival_move_melee: *mut boss_attack;
        static mut machival_move_1: *mut boss_attack;
        static mut machival_move_2: *mut boss_attack;
        static mut machival_move_3: *mut boss_attack;
        static mut machival_move_4: *mut boss_attack;
        static mut machival_move_5: *mut boss_attack;
        // the game's
        static mut party_list: u8; // a Player (the list's sentinel): only its address is used
        static mut fx_active_list: u8; // an effect_object (the list's sentinel): only its address is used
        static mut spells: u8; // spell_info[]: read through SPELL_SIZE / SPELL_VARIATION
        static mut cur_character: *mut Character;
        static mut game_flags: i32;
        static mut ai_move_flags: u32;
        static mut arg_type: u32;
        static mut command_argument_int: i32;

        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_living_from_handle")] fn pyrul_machival_cb_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_console_saves_process_command")] fn pyrul_machival_cb_process_command(types: i32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_engine_misc_print_to_console")] fn pyrul_machival_cb_print_to_console(text: *const c_char, flags: i32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_engine_misc_frand")] fn pyrul_machival_cb_frand() -> f32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rand")] fn pyrul_machival_cb_rand() -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_rand_int_range")] fn pyrul_machival_cb_rand_int_range(lo: i32, hi: i32) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_rand_weighted_index")] fn pyrul_machival_cb_rand_weighted_index(weights: *mut f32, n: i32) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_mem_time_gt_SetTimeout")] fn pyrul_machival_cb_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn pyrul_machival_cb_timer_set_random(t: *mut GameTimer, lo: i32, hi: i32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_mem_time_gt_invalidate")] fn pyrul_machival_cb_timer_invalidate(t: *mut GameTimer);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_mem_time_gt_elapsed")] fn pyrul_machival_cb_timer_elapsed(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_mem_time_gt_GetElapsedTime")] fn pyrul_machival_cb_timer_get_elapsed(t: *mut GameTimer) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_set_mode")] fn pyrul_machival_cb_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_go_idle")] fn pyrul_machival_cb_ai_go_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_enter_combat")] fn pyrul_machival_cb_ai_enter_combat(s: *mut ai_state);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_count_attackers")] fn pyrul_machival_cb_ai_count_attackers(s: *mut ai_state) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ac_combat_approach")] fn pyrul_machival_cb_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ac_combat_melee_attack")] fn pyrul_machival_cb_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ac_combat_close_in")] fn pyrul_machival_cb_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ac_combat_face_target")] fn pyrul_machival_cb_ai_combat_face_target(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_boss_get_attack_move_id")] fn pyrul_machival_cb_ai_boss_get_attack_move_id(s: *mut ai_state) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_claim_attack_slot")] fn pyrul_machival_cb_ai_claim_attack_slot(s: *mut ai_state, self_c: *mut Character, attacker: *mut Character, ms: i32,
                                                  slot: i32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ac_alert_guards_of_target")] fn pyrul_machival_cb_ai_alert_guards(s: *mut ai_state, attacker: *mut Character);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_add_cast_at_target")] fn pyrul_machival_cb_ai_add_cast_at_target(s: *mut ai_state, spell: i32, target: *mut Character, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_add_cast_at_point")] fn pyrul_machival_cb_ai_add_cast_at_point(s: *mut ai_state, spell: i32, pos: *mut vector3, layer: i32, priority: i32)
            -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_is_attacking")] fn pyrul_machival_cb_ai_is_attacking(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_is_combat_sub16")] fn pyrul_machival_cb_ai_is_combat_sub16(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_is_mode")] fn pyrul_machival_cb_ai_is_mode(s: *mut ai_state, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_disable_2f")] fn pyrul_machival_cb_ai_disable_2f(s: *mut ai_state);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_can_be_knocked_down")] fn pyrul_machival_cb_ai_can_be_knocked_down(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ai_knock_down")] fn pyrul_machival_cb_ai_knock_down(s: *mut ai_state, ms: i32);
        fn pyrul_machival_cb_combat_is_busy(c: *mut Character) -> bool;
        fn pyrul_machival_cb_combat_update(c: *mut Character, move_id: i32) -> bool;
        fn pyrul_machival_cb_combat_test_defense(a: *mut u8, b: *mut u8) -> bool;
        fn pyrul_machival_cb_combat_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_motion_get_current_move")] fn pyrul_machival_cb_get_current_move(c: *mut Character) -> *mut u8;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_motion_find_move")] fn pyrul_machival_cb_find_move(c: *mut Character, category: i32, id: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_motion_play_move")] fn pyrul_machival_cb_play_move(c: *mut Character, mv: i32, speed: f32, keep: bool, clear_actions: bool, held: bool) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_motion_move_finished")] fn pyrul_machival_cb_move_finished(c: *mut Character, mv: i32) -> bool;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_motion_move_trigger_fired")] fn pyrul_machival_cb_move_trigger_fired(c: *mut Character, trigger: i32, latch: bool) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_motion_set_6ac")] fn pyrul_machival_cb_set_6ac(c: *mut Character, v: f32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_harm_get_max_stat")] fn pyrul_machival_cb_get_max_stat(c: *mut Character, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_motion_distance_between_edges")] fn pyrul_machival_cb_distance_between_edges(c: *mut Character, other: *mut Character, a: bool, b: i32) -> f32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_char_harm_perform_spell_cast")] fn pyrul_machival_cb_perform_spell_cast(c: *mut Character, spell: i32, arg: bool) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ci_get_anim_elapsed")] fn pyrul_machival_cb_get_anim_elapsed(instance: *mut u8, anim: i32) -> f32;
        fn pyrul_machival_cb_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        fn pyrul_machival_cb_bone_world_transform(c: *mut Character, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3,
                                                  out_orient: *mut matrix, out_pos: *mut vector3);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_matrix_set_from_forward")] fn pyrul_machival_cb_set_from_forward(m: *mut matrix, fwd: *const vector3);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_matrix_set_from_forward_up")] fn pyrul_machival_cb_set_from_forward_up(m: *mut matrix, fwd: *const vector3, up: *const vector3);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_matrix_set_from_angles")] fn pyrul_machival_cb_set_from_angles(m: *mut matrix, p: f32, b: f32, h: f32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_vq_v3_normalize")] fn pyrul_machival_cb_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_vq_v3_normalize_safe")] fn pyrul_machival_cb_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_vq_v3_normalize_safe_length")] fn pyrul_machival_cb_normalize_safe_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_object_life_spell_cast_execute")] fn pyrul_machival_cb_spell_cast_execute(caster: *mut Character, spell: i32, target: i32, pos: *mut vector3, layer: i32,
                                                a: i32, b: i32, c: i32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_spells_spell_fire_missile")] fn pyrul_machival_cb_spell_fire_missile(spell: i32, missile: i32, caster: *mut Character, target: *mut Character,
                                                start: *const vector3, orient: *const matrix) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_spells_spell_place_ground_effect")] fn pyrul_machival_cb_spell_place_ground_effect(spell: i32, caster: i32, pos: *const vector3, owner: i32,
                                                       orient: *const matrix) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_fx_fx_count_spells_1a_1d_4e")] fn pyrul_machival_cb_fx_count_spells_1a_1d_4e() -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_boss_target_list_build")] fn pyrul_machival_cb_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_boss_target_list_pick")] fn pyrul_machival_cb_boss_target_list_pick(list: *mut boss_target, count: i32, table: *mut boss_threat, cur: i32,
                                                   exclude_cur: bool, mask: u32) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_evil_joseph_boss_target_list_find")] fn pyrul_machival_cb_boss_target_list_find(list: *mut boss_target, count: i32, handle: i32) -> i32;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_characterinfo_offense_point_name")] fn pyrul_machival_cb_offense_point_name(i: i32) -> *const c_char;
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_tables_game_frame_boss_ai_parse_table")] fn pyrul_machival_cb_boss_ai_parse_table(name: *const c_char, stages: i32, table: *mut [boss_attack; 10], n: i32);
        #[cfg_attr(feature = "retired_pyrul_machival", link_name = "rs_ls_common_navpoint_find")] fn pyrul_machival_cb_navpoint_find(name: *const c_char) -> *mut u8;
        fn pyrul_machival_cb_mp_is_client() -> bool;
        fn pyrul_machival_cb_mp_is_host() -> bool;
        fn pyrul_machival_cb_mp_send_swi_boss(boss: *mut Character, mode: i32, submode: i32);
    }

    unsafe fn lfh(h: i32) -> *mut Character {
        pyrul_machival_cb_living_from_handle(h)
    }
    unsafe fn py() -> *mut pyrul_boss {
        addr_of_mut!(pyrul)
    }
    unsafe fn mc() -> *mut machival_boss {
        addr_of_mut!(machival)
    }
    unsafe fn spell_variation(spell: i32) -> i32 {
        fld!(addr_of_mut!(spells).offset(spell as isize * SPELL_SIZE as isize), SPELL_VARIATION, i32)
    }
    unsafe fn list_at(list: *mut boss_target, i: i32) -> *mut boss_target {
        list.offset(i as isize)
    }
    /// `pyrul_offense_points[i]`: not bounded in the C++ (every retail move has -1, which reads the threat table's last
    /// record): the same address, the event counted.
    unsafe fn pyrul_point(i: i32) -> *mut boss_offense_point {
        if !(0..10).contains(&i) {
            count(EV_PYRUL_POINT);
        }
        (addr_of_mut!((*py()).offense_points) as *mut boss_offense_point).offset(i as isize)
    }
    unsafe fn machival_point(i: i32) -> *mut boss_offense_point {
        if !(0..10).contains(&i) {
            count(EV_MACH_POINT);
        }
        (addr_of_mut!((*mc()).offense_points) as *mut boss_offense_point).offset(i as isize)
    }
    /// `pyrul_hits[pyrul_num_hits++] = h`: a sixth hit lands in the object's tail padding (64-bit build); the same
    /// address, the event counted.
    unsafe fn pyrul_add_hit(h: i32) {
        let n = (*py()).num_hits;
        (*py()).num_hits = n.wrapping_add(1);
        if !(0..5).contains(&n) {
            count(EV_PYRUL_HITS);
        }
        *(addr_of_mut!((*py()).hits) as *mut i32).offset(n as isize) = h;
    }
    /// `machival_area_hits[machival_area_hit_count++] = h`: a sixth hit lands on teleports[0]; the same address.
    unsafe fn machival_add_hit(h: i32) {
        let n = (*mc()).area_hit_count;
        (*mc()).area_hit_count = n.wrapping_add(1);
        if !(0..5).contains(&n) {
            count(EV_MACH_HITS);
        }
        *(addr_of_mut!((*mc()).area_hits) as *mut i32).offset(n as isize) = h;
    }
    unsafe fn timer_random(t: *mut GameTimer, min_ms: i32, max_ms: i32) {
        let f = pyrul_machival_cb_frand();
        pyrul_machival_cb_timer_set(t, maths::random_timeout(min_ms, max_ms, f));
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    // Pyrul
    pub const C_CMD_PYRUL_STAGE: usize = 0;
    pub const C_CMD_PYRUL_COMBAT: usize = 1;
    pub const C_PYRUL_TARGET_FILTER: usize = 2;
    pub const C_PYRUL_TIMER_A_RESET: usize = 3;
    pub const C_PYRUL_TIMER_B_RESET: usize = 4;
    pub const C_PYRUL_STAGE1_RESET: usize = 5;
    pub const C_PYRUL_UNLOAD: usize = 6;
    pub const C_PYRUL_AI_IDLE: usize = 7;
    pub const C_PYRUL_BOSS_LOAD: usize = 8;
    pub const C_PYRUL_INIT_MOVE_PTRS: usize = 9;
    pub const C_PYRUL_CHECK_STAGE: usize = 10;
    pub const C_PYRUL_AI_FRAME: usize = 11;
    pub const C_PYRUL_CHOOSE_ATTACK: usize = 12;
    pub const C_PYRUL_TIMER_SET_RANDOM: usize = 13;
    pub const C_PYRUL_UPDATE_ATTACK_POINTS: usize = 14;
    pub const C_PYRUL_CAST_SPECIAL: usize = 15;
    pub const C_PYRUL_GET_MISSILE_ORIGIN: usize = 16;
    pub const C_PYRUL_FIRE_ATTACK: usize = 17;
    pub const C_PYRUL_MOVE_RANGE: usize = 18;
    pub const C_PYRUL_IS_OWN_MOVE: usize = 19;
    pub const C_PYRUL_ATTACK_TEST_CLASS0: usize = 20;
    pub const C_PYRUL_POINT_IN_ATTACK_CONE: usize = 21;
    pub const C_PYRUL_ATTACK_TEST_CLASS2: usize = 22;
    pub const C_PYRUL_RESOLVE_HIT: usize = 23;
    pub const C_RANDOM_STUN_DURATION: usize = 24;
    // Machival
    pub const C_CMD_MACHIVAL_COMBAT: usize = 25;
    pub const C_MACH_FILTER_TARGET: usize = 26;
    pub const C_MACH_OFFENSE_POINT_REACHES: usize = 27;
    pub const C_MACH_RESET_TIMERS: usize = 28;
    pub const C_MACH_FIND_TELEPORTS: usize = 29;
    pub const C_MACH_AI_IDLE: usize = 30;
    pub const C_MACH_BOSS_LOAD: usize = 31;
    pub const C_MACH_INIT_MOVE_TABLES: usize = 32;
    pub const C_MACH_AI_FRAME: usize = 33;
    pub const C_MACH_COUNT_TARGETS_IN_REACH: usize = 34;
    pub const C_MACH_PICK_RANDOM_PARTY_MEMBER: usize = 35;
    pub const C_MACH_AI_SELECT_ACTION: usize = 36;
    pub const C_MACH_SET_ATTACK_TIMER: usize = 37;
    pub const C_MACH_UPDATE_OFFENSE_POINTS: usize = 38;
    pub const C_MACH_CAST_SPELL_AT: usize = 39;
    pub const C_MACH_CAST_SPELL: usize = 40;
    pub const C_MACH_CHECK_STAGE: usize = 41;
    pub const C_MACH_AI_MELEE: usize = 42;
    pub const C_MACH_KNOCK_DOWN_PARTY: usize = 43;
    pub const C_MACH_GET_ATTACK_KIND: usize = 44;
    pub const C_MACH_ATTACK_TEST: usize = 45;
    pub const C_MACH_COLLECT_AREA_HITS: usize = 46;
    pub const C_MACH_APPLY_AREA_HITS: usize = 47;
    pub const C_MACH_TELEPORT: usize = 48;
    pub const C_MACH_AI_SPECIAL_MOVE: usize = 49;
    pub const C_MACH_AI_WAIT_MOVE_END: usize = 50;
    pub const C_MACH_UNLOAD: usize = 51;
    pub const C_FUNCTIONS: usize = 52;
    // Events: the original's out-of-range accesses (pyrul_machival.md).
    pub const EV_PYRUL_LIST: usize = 52;
    pub const EV_PYRUL_HITS: usize = 53;
    pub const EV_PYRUL_POINT: usize = 54;
    pub const EV_MACH_LIST: usize = 55;
    pub const EV_MACH_HITS: usize = 56;
    pub const EV_MACH_PARTY: usize = 57;
    pub const EV_MACH_POINT: usize = 58;
    pub const C_COUNT: usize = 59;

    rs_counters!(rs_pyrul_machival_counters, PyrulMachivalCounters, C_COUNT);

    // =================================================================================================================
    // Pyrul (game/unnamed_pyrul_0x4b87c0.cpp)
    // =================================================================================================================

    /// 0x4b8850. The parse runs for help and status too; out-of-range values print the message.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_cmd_pyrul_stage() {
        count(C_CMD_PYRUL_STAGE);
        pyrul_machival_cb_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 {
            if command_argument_int >= 0 && command_argument_int <= 3 {
                (*py()).target_stage = command_argument_int;
            } else {
                pyrul_machival_cb_print_to_console(cstr!("Invalid stage for pyrul\n"), 0);
            }
        }
    }

    /// 0x4b88c0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_cmd_pyrul_combat() {
        count(C_CMD_PYRUL_COMBAT);
        (*py()).combat_enabled = 1;
        pyrul_machival_cb_print_to_console(cstr!("Setting pyrul's ai state to combat\n"), 0);
    }

    /// 0x4b88e0. boss_target_filter_dispatch case 0xc4.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_target_filter(boss: *mut Character, t: *mut boss_target) {
        count(C_PYRUL_TARGET_FILTER);
        if (*t).character.is_null() {
            return;
        }
        if (*py()).stage == 1
            && fld!(ch_info((*t).character), CI_FLAGS, u32) & 0x10 == 0
            && pyrul_machival_cb_ai_is_attacking(ch_ai((*t).character))
        {
            (*t).flags |= 1;
        }
        if pyrul_machival_cb_ai_is_attacking(ch_ai((*t).character)) || pyrul_machival_cb_ai_is_combat_sub16(ch_ai((*t).character)) {
            if fld!(ch_ai((*t).character), AI_TARGET, i32) == handle(boss) {
                (*t).flags |= 2;
            }
        }
        let stage = (*py()).stage;
        if stage == 2 || stage == 3 {
            if pyrul_machival_cb_distance_between_edges(boss, (*t).character, true, -1) > 3.0 && (*t).dist < 15.0 {
                (*t).flags |= 8;
            }
        }
    }

    /// 0x4b89b0. Stage 2 entry.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_timer_a_reset(_c: *mut Character) {
        count(C_PYRUL_TIMER_A_RESET);
        pyrul_machival_cb_timer_set(addr_of_mut!((*py()).timer_a), 0);
    }

    /// 0x4b89c0. Stage 3 entry.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_timer_b_reset(_c: *mut Character) {
        count(C_PYRUL_TIMER_B_RESET);
        pyrul_machival_cb_timer_set(addr_of_mut!((*py()).timer_b), 0);
    }

    /// Folded (empty_function). Stage 1 entry.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_stage1_reset(_c: *mut Character) {
        count(C_PYRUL_STAGE1_RESET);
    }

    /// Folded (empty_function). boss_ai_unload case 0xc4.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_unload() {
        count(C_PYRUL_UNLOAD);
    }

    /// 0x4b89d0. boss_ai_idle_dispatch case 0xc4.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_ai_idle(self_: *mut ai_state) {
        count(C_PYRUL_AI_IDLE);
        if pyrul_machival_cb_get_current_move(owner(self_)).is_null() && fld!(ch_combat(owner(self_)), CB_STATE, i32) != 0 {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = 0;
            return;
        }
        if (*py()).combat_enabled == 1 {
            (*py()).cur_move = null_mut();
            pyrul_machival_cb_ai_enter_combat(self_);
        }
    }

    /// 0x4b8a10.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_boss_load(self_: *mut ai_state) {
        count(C_PYRUL_BOSS_LOAD);
        let p = py();
        (*p).stage = 1;
        (*p).target_stage = 0;
        rs_pyrul_machival_pyrul_stage1_reset(owner(self_));
        (*p).target = -1;
        for i in 0..BOSS_MAX_THREATS {
            (*p).threat[i].handle = -1;
        }
        (*p).num_offense_points = 0;
        for i in 0..10 {
            let name = pyrul_machival_cb_offense_point_name(i);
            let tag = pyrul_machival_cb_find_mesh_tag(owner(self_), name);
            if tag != -1 {
                let n = (*p).num_offense_points;
                (*p).offense_points[n as usize].tag = tag;
                (*p).num_offense_points = n + 1;
            }
        }
        (*p).missile_bone = pyrul_machival_cb_find_mesh_tag(owner(self_), cstr!("$missile01"));
        (*p)._unk2b0 = 0;
        (*p)._unk2b4 = 0;
        pyrul_machival_cb_timer_invalidate(addr_of_mut!((*p).timer_a));
        pyrul_machival_cb_timer_invalidate(addr_of_mut!((*p).timer_b));
        (*p).ground_fx = -1;
        (*p)._unk2ac = -1;
        pyrul_machival_cb_boss_ai_parse_table(cstr!("pyrul_boss.tbl"), 3, addr_of_mut!((*p).attacks) as *mut [boss_attack; 10],
                                              (*p).num_offense_points);
        rs_pyrul_machival_pyrul_init_move_ptrs();
    }

    /// 0x4b8b20 (store order as in the binary).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_init_move_ptrs() {
        count(C_PYRUL_INIT_MOVE_PTRS);
        let a = addr_of_mut!((*py()).attacks) as *mut boss_attack;
        pyrul_move_1_0 = a;
        pyrul_move_1_1 = a.add(1);
        pyrul_move_1_2 = a.add(2);
        pyrul_move_2_0 = a.add(10);
        pyrul_move_2_1 = a.add(11);
        pyrul_move_2_2 = a.add(12);
        pyrul_move_2_3 = a.add(13);
        pyrul_move_3_0 = a.add(20);
        pyrul_move_3_1 = a.add(21);
        pyrul_move_3_2 = a.add(22);
        pyrul_move_3_3 = a.add(23);
    }

    /// 0x4b8b90. A forced stage once; otherwise HP / max below 0.3 is stage 3, below 0.66 stage 2. At HP <= 0 in a
    /// cutscene the boss goes idle and gets CF_HIDDEN.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_check_stage(self_: *mut ai_state) {
        count(C_PYRUL_CHECK_STAGE);
        let p = py();
        if (*p).target_stage != 0 {
            if (*p).stage != (*p).target_stage {
                match (*p).target_stage {
                    3 => {
                        rs_pyrul_machival_pyrul_timer_b_reset(owner(self_));
                        (*p).stage = 3;
                    }
                    2 => {
                        rs_pyrul_machival_pyrul_timer_a_reset(owner(self_));
                        (*p).stage = 2;
                    }
                    1 => {
                        rs_pyrul_machival_pyrul_stage1_reset(owner(self_));
                        (*p).stage = 1;
                    }
                    _ => (*p).target_stage = 0,
                }
            }
        } else {
            let o = owner(self_);
            let hp = fld!(o, CH_HP, f32);
            let frac = hp / pyrul_machival_cb_get_max_stat(o, 0) as f32;
            if frac < 0.3 {
                if (*p).stage != 3 {
                    rs_pyrul_machival_pyrul_timer_b_reset(owner(self_));
                    (*p).stage = 3;
                }
            } else if frac < 0.66 {
                if (*p).stage != 2 {
                    rs_pyrul_machival_pyrul_timer_a_reset(owner(self_));
                    (*p).stage = 2;
                }
            } else if (*p).stage != 1 {
                rs_pyrul_machival_pyrul_stage1_reset(owner(self_));
                (*p).stage = 1;
            }
        }
        let o = owner(self_);
        if fld!(o, CH_HP, f32) <= 0.0 && game_flags & GF_CUTSCENE != 0 && !hidden(o) {
            pyrul_machival_cb_ai_go_idle(self_);
            fld!(owner(self_), CH_FLAGS, u32) |= CF_HIDDEN;
        }
    }

    /// 0x4b8ce0. boss_ai_frame case 0xc4.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_ai_frame(self_: *mut ai_state) {
        count(C_PYRUL_AI_FRAME);
        let result = rs_pyrul_machival_pyrul_choose_attack(self_);
        if result != 0 {
            let mut target = lfh((*py()).target);
            fld!(ch_combat(owner(self_)), CB_TARGET, i32) = (*py()).target;
            if !target.is_null() && hidden(target) {
                target = null_mut();
            }
            if result == 3 {
                pyrul_machival_cb_ai_combat_approach(self_, target);
            }
            match submode(self_) {
                -1 => {}
                AIS_CLOSE_COMBAT => pyrul_machival_cb_ai_combat_melee_attack(self_, target),
                AIS_GET_CLOSE | AIS_GET_FAR => pyrul_machival_cb_ai_combat_close_in(self_, target),
                _ => {}
            }
        } else {
            pyrul_machival_cb_ai_go_idle(self_);
        }
    }

    /// One target pick of pyrul_choose_attack: `pyrul_target = handle; if (handle == -1) return 0; timer`, with the
    /// stage 2 / 3 form (a flag-8 pick first when nobody attacks or with chance 0.3, 5-10 s; else any, 20-30 s).
    unsafe fn pyrul_pick_far(list: *mut boss_target, n: i32, attackers: i32) -> bool {
        let p = py();
        let table = addr_of_mut!((*p).threat) as *mut boss_threat;
        let mut handle = -1;
        let mut near = false;
        if attackers == 0 || pyrul_machival_cb_frand() < 0.3 {
            handle = pyrul_machival_cb_boss_target_list_pick(list, n, table, (*p).target, false, 8);
            near = handle != -1;
        }
        let (min_ms, max_ms) = if near {
            (5000, 10000)
        } else {
            handle = pyrul_machival_cb_boss_target_list_pick(list, n, table, (*p).target, false, 0);
            (20000, 30000)
        };
        (*p).target = handle;
        if handle == -1 {
            return false;
        }
        rs_pyrul_machival_pyrul_timer_set_random(min_ms, max_ms);
        true
    }
    /// The retarget pick (mask 0x80000000, or the stage 1 pick with mask 0): false when it found nobody (return 0).
    unsafe fn pyrul_pick(list: *mut boss_target, n: i32, mask: u32) -> bool {
        let p = py();
        let h = pyrul_machival_cb_boss_target_list_pick(list, n, addr_of_mut!((*p).threat) as *mut boss_threat, (*p).target,
                                                        false, mask);
        if h == -1 {
            return false;
        }
        (*p).target = h;
        rs_pyrul_machival_pyrul_timer_set_random(20000, 30000);
        true
    }
    /// The flag-2 pick before a special move: kept only when it found someone.
    unsafe fn pyrul_pick_attacker(list: *mut boss_target, n: i32) {
        let p = py();
        let h = pyrul_machival_cb_boss_target_list_pick(list, n, addr_of_mut!((*p).threat) as *mut boss_threat, (*p).target,
                                                        false, 2);
        if h != -1 {
            (*p).target = h;
            rs_pyrul_machival_pyrul_timer_set_random(20000, 30000);
        }
    }
    /// `index = boss_target_list_find(...); index != -1 && (list[index].flags & bit)`.
    unsafe fn pyrul_target_has(list: *mut boss_target, n: i32, bit: u32) -> bool {
        let index = pyrul_machival_cb_boss_target_list_find(list, n, (*py()).target);
        index != -1 && (*list_at(list, index)).flags & bit != 0
    }

    /// 0x4b8da0. 0 no target (the caller goes idle), 3 a new move, 5 the current move goes on.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_choose_attack(self_: *mut ai_state) -> i32 {
        count(C_PYRUL_CHOOSE_ATTACK);
        let p = py();
        // `boss_target list[BOSS_MAX_THREATS]` in the C++; boss_target_list_build writes one entry per AI-group member
        // (up to six): six here, the event counted.
        let mut list: [boss_target; 6] = [EMPTY_TARGET; 6];
        let mut target = lfh((*p).target);
        if !target.is_null() && hidden(target) {
            target = null_mut();
        }
        let moving = !pyrul_machival_cb_get_current_move(owner(self_)).is_null();
        let mut busy = pyrul_machival_cb_combat_is_busy(owner(self_));
        if !moving && busy {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = 0;
            busy = false;
        }
        if target.is_null() {
            (*p)._unk30 = 0;
            (*p).cur_move = null_mut();
        }
        if busy {
            return if (*p).cur_move.is_null() { 0 } else { 5 };
        }
        let mut retarget = false;
        if !(*p).cur_move.is_null()
            && pyrul_machival_cb_timer_get_elapsed(addr_of_mut!((*p).move_timer)) > 8000
            && submode(self_) != AIS_CLOSE_COMBAT
        {
            retarget = true;
            (*p).cur_move = null_mut();
        }
        if !(*p).cur_move.is_null() {
            return 5;
        }

        let timer_up = pyrul_machival_cb_timer_elapsed(addr_of_mut!((*p).target_timer));
        rs_pyrul_machival_pyrul_update_attack_points(owner(self_));
        let n = pyrul_machival_cb_boss_target_list_build(owner(self_), list.as_mut_ptr(), addr_of_mut!((*p).threat) as *mut boss_threat);
        if n > 5 {
            count(EV_PYRUL_LIST);
        }
        let attackers = pyrul_machival_cb_ai_count_attackers(self_);
        let l = list.as_mut_ptr();

        match (*p).stage {
            1 => {
                if timer_up || target.is_null() {
                    if !pyrul_pick(l, n, 0) {
                        return 0;
                    }
                } else if retarget && !pyrul_pick(l, n, 0x8000_0000) {
                    return 0;
                }
                let flagged = pyrul_target_has(l, n, 1);
                let nw = if flagged { 3 } else { 2 };
                let mut weights: [f32; 3] = [0.4, 0.4, maths::weight(attackers, 0.1)];
                (*p).cur_move = match pyrul_machival_cb_rand_weighted_index(weights.as_mut_ptr(), nw) {
                    2 => pyrul_move_1_2,
                    1 => pyrul_move_1_1,
                    _ => pyrul_move_1_0,
                };
            }
            2 => {
                if timer_up || target.is_null() {
                    if !pyrul_pick_far(l, n, attackers) {
                        return 0;
                    }
                } else if retarget && !pyrul_pick(l, n, 0x8000_0000) {
                    return 0;
                }
                if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*p).timer_a)) {
                    if !pyrul_target_has(l, n, 2) {
                        pyrul_pick_attacker(l, n);
                    }
                    pyrul_machival_cb_timer_set(addr_of_mut!((*p).timer_a), 30000);
                    (*p).cur_move = pyrul_move_2_3;
                } else if pyrul_target_has(l, n, 8) {
                    (*p).cur_move = pyrul_move_2_2;
                } else {
                    let mut weights2: [f32; 2] = [0.4, 0.4];
                    let index = pyrul_machival_cb_rand_weighted_index(weights2.as_mut_ptr(), 2);
                    (*p).cur_move = if index == -1 || index == 0 { pyrul_move_2_0 } else { pyrul_move_2_1 };
                }
            }
            3 => {
                if timer_up || target.is_null() {
                    if !pyrul_pick_far(l, n, attackers) {
                        return 0;
                    }
                } else if retarget && !pyrul_pick(l, n, 0x8000_0000) {
                    return 0;
                }
                if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*p).timer_b)) {
                    if !pyrul_target_has(l, n, 2) {
                        pyrul_pick_attacker(l, n);
                    }
                    pyrul_machival_cb_timer_set(addr_of_mut!((*p).timer_b), 30000);
                    (*p).cur_move = pyrul_move_3_3;
                } else {
                    if pyrul_target_has(l, n, 8) {
                        // At most three fireballs / walls of fire at a time, then a near target is picked.
                        if pyrul_machival_cb_fx_count_spells_1a_1d_4e() < 3 {
                            (*p).cur_move = pyrul_move_3_2;
                            pyrul_machival_cb_timer_set(addr_of_mut!((*p).move_timer), 0);
                            return 3;
                        }
                        pyrul_pick_attacker(l, n);
                    }
                    let mut weights2: [f32; 2] = [0.5, 0.5];
                    let index = pyrul_machival_cb_rand_weighted_index(weights2.as_mut_ptr(), 2);
                    (*p).cur_move = if index == -1 || index == 0 { pyrul_move_3_0 } else { pyrul_move_3_1 };
                }
            }
            _ => return 0,
        }
        pyrul_machival_cb_timer_set(addr_of_mut!((*p).move_timer), 0);
        3
    }

    /// 0x4b93d0. pyrul_target_timer.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_timer_set_random(min_ms: i32, max_ms: i32) {
        count(C_PYRUL_TIMER_SET_RANDOM);
        timer_random(addr_of_mut!((*py()).target_timer), min_ms, max_ms);
    }

    /// The offense points' direction (the bone's up vector) and position (+ the centre offset), shared by both bosses.
    unsafe fn update_points(c: *mut Character, num: *mut i32, points: *mut boss_offense_point) {
        let mut i = 0;
        while i < *num {
            let pt = points.offset(i as isize);
            let mut orient = matrix::default();
            let mut pos = vector3::default();
            pyrul_machival_cb_bone_world_transform(c, (*pt).tag, ch_orient(c), ch_pos(c), &mut orient, &mut pos);
            (*pt).dir = orient.uvec;
            (*pt).pos = add3(pos, *ch_centre(c));
            i += 1;
        }
    }

    /// 0x4b9400.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_update_attack_points(c: *mut Character) {
        count(C_PYRUL_UPDATE_ATTACK_POINTS);
        update_points(c, addr_of_mut!((*py()).num_offense_points), addr_of_mut!((*py()).offense_points) as *mut boss_offense_point);
    }

    /// 0x4b94a0. Fire arrow / fireball / meteor storm: a cast goal in multiplayer, a direct cast otherwise; wall of fire
    /// and pushback report a special move without a cast.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_cast_special(c: *mut Character, _anim: i32) -> bool {
        count(C_PYRUL_CAST_SPECIAL);
        let m = (*py()).cur_move;
        if m.is_null() {
            return false;
        }
        match (*m).spell {
            -1 => false,
            SPELL_WALL_OF_FIRE | SPELL_PUSHBACK => true,
            s @ (SPELL_PYRUL_FIREBALL | SPELL_PYRUL_FIRE_ARROW | SPELL_PYRUL_METEOR_STORM) => {
                if game_flags & GF_MULTIPLAYER != 0 {
                    let opp = fld!(ch_combat(c), CB_OPPONENT, *mut u8);
                    pyrul_machival_cb_ai_add_cast_at_target(ch_ai(c), s, fld!(opp, CB_OWNER, *mut Character), 999999);
                    return true;
                }
                pyrul_machival_cb_perform_spell_cast(c, s, false);
                true
            }
            _ => false,
        }
    }

    /// 0x4b95f0. Without the "$missile01" tag the boss's own frame is copied, but the bone call follows anyway.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_get_missile_origin(c: *mut Character, orient: *mut matrix, pos: *mut vector3) {
        count(C_PYRUL_GET_MISSILE_ORIGIN);
        if (*py()).missile_bone == -1 {
            *orient = *ch_orient(c);
            *pos = *ch_pos(c);
        }
        pyrul_machival_cb_bone_world_transform(c, (*py()).missile_bone, ch_orient(c), ch_pos(c), orient, pos);
    }

    /// 0x4b9670. Pushback; the missiles (multiplayer: a cast; else from the missile bone, with the boss's effect of its
    /// current animation); the wall of fire 7 ahead towards the target (multiplayer falls through into the meteor storm).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_fire_attack(boss: *mut Character, target: *mut Character) {
        count(C_PYRUL_FIRE_ATTACK);
        let m = (*py()).cur_move;
        if m.is_null() {
            return;
        }
        match (*m).spell {
            SPELL_PUSHBACK => pyrul_machival_cb_ai_disable_2f(ch_ai(target)),
            s @ (SPELL_PYRUL_FIRE_ARROW | SPELL_PYRUL_FIREBALL) => {
                if game_flags & GF_MULTIPLAYER != 0 {
                    pyrul_machival_cb_spell_cast_execute(boss, s, handle(target), null_mut(), -1, 0, 0, 0);
                    return;
                }
                let mut orient = matrix::default();
                let mut start = vector3::default();
                rs_pyrul_machival_pyrul_get_missile_origin(boss, &mut orient, &mut start);
                let head = addr_of_mut!(fx_active_list);
                let mut missile = -1;
                let mut fx = fld!(head, FX_NEXT, *mut u8);
                while fx != head {
                    if fld!(fx, FX_OWNER, i32) == handle(boss) && fld!(fx, FX_SOURCE, i32) == fld!(boss, CH_CUR_ANIM, i32) {
                        missile = fld!(fx, FX_HANDLE, i32);
                        break;
                    }
                    fx = fld!(fx, FX_NEXT, *mut u8);
                }
                pyrul_machival_cb_spell_fire_missile((*(*py()).cur_move).spell, missile, boss, target, &start, &orient);
            }
            SPELL_WALL_OF_FIRE => {
                let from_centre = add3(*ch_pos(boss), *ch_centre(boss));
                let to_centre = add3(*ch_pos(target), *ch_centre(target));
                let mut dir = sub3(to_centre, from_centre);
                pyrul_machival_cb_normalize_safe(&mut dir);
                let offset = vector3 { x: dir.x * 7.0, y: dir.y * 7.0, z: dir.z * 7.0 };
                let base = add3(*ch_pos(boss), *ch_centre(boss));
                let mut pos = add3(base, offset);
                if game_flags & GF_MULTIPLAYER == 0 {
                    let u = (*ch_orient(boss)).uvec;
                    dir = vector3 {
                        x: maths::cross1(dir.y, u.z, dir.z, u.y),
                        y: maths::cross1(dir.z, u.x, dir.x, u.z),
                        z: maths::cross1(dir.x, u.y, dir.y, u.x),
                    };
                    pyrul_machival_cb_normalize(&mut dir);
                    let mut orient = matrix::default();
                    pyrul_machival_cb_set_from_forward_up(&mut orient, &dir, addr_of_mut!((*ch_orient(boss)).uvec));
                    (*py()).ground_fx = pyrul_machival_cb_spell_place_ground_effect((*(*py()).cur_move).spell, handle(boss), &pos,
                                                                                    fld!(boss, CH_LAYER, i32), &orient);
                    return;
                }
                pyrul_machival_cb_spell_cast_execute(boss, SPELL_WALL_OF_FIRE, -1, &mut pos, fld!(boss, CH_LAYER, i32), 0, 0, 0);
                // falls through into the meteor storm (no break in the original)
                pyrul_machival_cb_spell_cast_execute(boss, SPELL_METEOR_STORM, -1, null_mut(), fld!(boss, CH_LAYER, i32), 0, 0, 0);
            }
            SPELL_PYRUL_METEOR_STORM => {
                pyrul_machival_cb_spell_cast_execute(boss, SPELL_METEOR_STORM, -1, null_mut(), fld!(boss, CH_LAYER, i32), 0, 0, 0);
            }
            _ => {}
        }
    }

    /// 0x4b9a00. The reach of the current move.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_move_range(c: *mut Character) -> f32 {
        count(C_PYRUL_MOVE_RANGE);
        match rs_pyrul_machival_pyrul_is_own_move(c) {
            2 => 3.5,
            6 => 2.5,
            3 | 5 | 4 => 9.0,
            _ => fld!(ch_info(c), CI_ATTACK_RADIUS, f32),
        }
    }

    /// 0x4b9a50. 0 the first move of each stage, 2 the second, 1 / 3 / 5 the third of stages 1 / 2 / 3, 4 / 6 the
    /// stage 2 / 3 specials, -1 none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_is_own_move(_c: *mut Character) -> i32 {
        count(C_PYRUL_IS_OWN_MOVE);
        let m = (*py()).cur_move;
        if m.is_null() {
            return -1;
        }
        if m == pyrul_move_1_0 || m == pyrul_move_2_0 || m == pyrul_move_3_0 {
            return 0;
        }
        if m == pyrul_move_1_1 || m == pyrul_move_2_1 || m == pyrul_move_3_1 {
            return 2;
        }
        if m == pyrul_move_1_2 {
            return 1;
        }
        if m == pyrul_move_2_2 {
            return 3;
        }
        if m == pyrul_move_3_2 {
            return 5;
        }
        if m == pyrul_move_2_3 {
            return 4;
        }
        if m == pyrul_move_3_3 {
            6
        } else {
            -1
        }
    }

    /// pyrul_attack_test_class0 / 2 (byte for byte the same body in the original): the party members in the current
    /// move's cone whose defence roll fails; single player walks cur_character's group, multiplayer the party list.
    unsafe fn pyrul_attack_test(c: *mut Character) -> bool {
        (*py()).num_hits = 0;
        if game_flags & GF_SINGLE_PLAYER != 0 {
            let group = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
            if !group.is_null() {
                let mut i = 0;
                while i < fld!(group, GRP_COUNT, i32) {
                    let h = *(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize);
                    let t = lfh(h);
                    if !t.is_null()
                        && rs_pyrul_machival_pyrul_point_in_attack_cone(t, (*py()).cur_move)
                        && pyrul_machival_cb_combat_test_defense(ch_combat(c), ch_combat(t))
                    {
                        pyrul_add_hit(*(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize));
                    }
                    i += 1;
                }
            }
        } else {
            let head = addr_of_mut!(party_list);
            let mut p = fld!(head, PL_NEXT, *mut u8);
            while p != head {
                let t = lfh(fld!(p, PL_HANDLE, i32));
                if !t.is_null()
                    && rs_pyrul_machival_pyrul_point_in_attack_cone(t, (*py()).cur_move)
                    && pyrul_machival_cb_combat_test_defense(ch_combat(c), ch_combat(t))
                {
                    pyrul_add_hit(fld!(p, PL_HANDLE, i32));
                }
                p = fld!(p, PL_NEXT, *mut u8);
            }
        }
        (*py()).num_hits > 0
    }

    /// 0x4b9ae0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_attack_test_class0(c: *mut Character) -> bool {
        count(C_PYRUL_ATTACK_TEST_CLASS0);
        pyrul_attack_test(c)
    }

    /// The cone test of both bosses: the horizontal distance from the offense point within range_max and the direction
    /// within the cone (the dot in f64, unrounded).
    unsafe fn point_in_cone(c: *mut Character, pt: *mut boss_offense_point, mv: *mut boss_attack) -> bool {
        let pp = *ch_pos(c);
        let mut d = vector3 { x: pp.x - (*pt).pos.x, y: 0.0, z: pp.z - (*pt).pos.z };
        if pyrul_machival_cb_normalize_safe_length(&mut d) > (*mv).range_max {
            return false;
        }
        let dir = (*pt).dir;
        let dot = maths::cone_dot([d.x, d.y, d.z], [dir.x, dir.y, dir.z]);
        !(dot < (*mv).cos_max_angle as f64)
    }

    /// 0x4b9c20. The point index is not checked (every retail move has -1).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_point_in_attack_cone(c: *mut Character, mv: *mut boss_attack) -> bool {
        count(C_PYRUL_POINT_IN_ATTACK_CONE);
        point_in_cone(c, pyrul_point((*mv).offense_point), mv)
    }

    /// 0x4b9cc0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_attack_test_class2(c: *mut Character) -> bool {
        count(C_PYRUL_ATTACK_TEST_CLASS2);
        pyrul_attack_test(c)
    }

    /// 0x4b9e00.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_pyrul_resolve_hit(c: *mut Character) {
        count(C_PYRUL_RESOLVE_HIT);
        let mut i = 0;
        while i < (*py()).num_hits {
            let t = lfh(*(addr_of_mut!((*py()).hits) as *mut i32).offset(i as isize));
            if !t.is_null() {
                pyrul_machival_cb_combat_resolve_hit_vs(ch_combat(c), ch_combat(t));
            }
            i += 1;
        }
    }

    /// 0x4b9e50.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_random_stun_duration() -> i32 {
        count(C_RANDOM_STUN_DURATION);
        pyrul_machival_cb_rand_int_range(3000, 7000)
    }

    // =================================================================================================================
    // Machival (game/unnamed_machival_0x4c0c40.cpp)
    // =================================================================================================================

    /// 0x4c0cf0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_cmd_machival_combat() {
        count(C_CMD_MACHIVAL_COMBAT);
        (*mc()).combat_enabled = 1;
        pyrul_machival_cb_print_to_console(cstr!("Setting machival's ai state to combat\n"), 0);
    }

    /// 0x4c0d10. boss_target_filter_dispatch case 0xc5. 1 = in close combat with the boss and nearer than 4; 2 = in
    /// move 3's range; 4 / 8 = in the melee / move 1 cone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_filter_target(boss: *mut Character, t: *mut boss_target) {
        count(C_MACH_FILTER_TARGET);
        if (*t).character.is_null() {
            return;
        }
        let dist = pyrul_machival_cb_distance_between_edges(boss, (*t).character, true, -1);
        if fld!(ch_ai((*t).character), AI_TARGET, i32) == handle(boss)
            && pyrul_machival_cb_ai_is_mode(ch_ai((*t).character), AI_STATE_COMBAT, AIS_CLOSE_COMBAT)
            && dist < 4.0
        {
            (*t).flags |= 1;
        }
        if dist < (*machival_move_3).range_max {
            (*t).flags |= 2;
        }
        if rs_pyrul_machival_machival_offense_point_reaches((*t).character, machival_move_melee) {
            (*t).flags |= 4;
        }
        if rs_pyrul_machival_machival_offense_point_reaches((*t).character, machival_move_1) {
            (*t).flags |= 8;
        }
    }

    /// 0x4c0dd0. As pyrul_point_in_attack_cone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_offense_point_reaches(c: *mut Character, mv: *mut boss_attack) -> bool {
        count(C_MACH_OFFENSE_POINT_REACHES);
        point_in_cone(c, machival_point((*mv).offense_point), mv)
    }

    /// 0x4c0e70. Teleport after 70 s, the three spells after 0-60 s, 0-45 s and 0-30 s.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_reset_timers() {
        count(C_MACH_RESET_TIMERS);
        let m = mc();
        pyrul_machival_cb_timer_set(addr_of_mut!((*m).teleport_timer), 70000);
        let r = pyrul_machival_cb_rand();
        pyrul_machival_cb_timer_set(addr_of_mut!((*m).spell100_timer), (r % 1000).wrapping_mul(60));
        let r = pyrul_machival_cb_rand();
        pyrul_machival_cb_timer_set(addr_of_mut!((*m).spell101_timer), (r % 1000).wrapping_mul(45));
        let r = pyrul_machival_cb_rand();
        pyrul_machival_cb_timer_set(addr_of_mut!((*m).spell102_timer), (r % 1000).wrapping_mul(30));
    }

    /// 0x4c0ee0. "$tele_01" .. "$tele_06" (NULL when missing): sprintf("$tele_0%d", i + 1) into a local buffer.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_find_teleports() {
        count(C_MACH_FIND_TELEPORTS);
        let mut name: [u8; 9] = *b"$tele_00\0";
        for i in 0..6 {
            name[7] = b'1' + i as u8;
            (*mc()).teleports[i] = pyrul_machival_cb_navpoint_find(name.as_ptr() as *const c_char);
        }
    }

    /// 0x4c0f20. boss_ai_idle_dispatch case 0xc5.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_ai_idle(self_: *mut ai_state) {
        count(C_MACH_AI_IDLE);
        if pyrul_machival_cb_get_current_move(owner(self_)).is_null() && fld!(ch_combat(owner(self_)), CB_STATE, i32) != 0 {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = 0;
            return;
        }
        if (*mc()).combat_enabled == 1 {
            (*mc()).current_move = null_mut();
            pyrul_machival_cb_ai_enter_combat(self_);
        }
    }

    /// 0x4c0f60. One stage in the table.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_boss_load(self_: *mut ai_state) {
        count(C_MACH_BOSS_LOAD);
        let m = mc();
        (*m).target_handle = -1;
        for i in 0..BOSS_MAX_THREATS {
            (*m).threat[i].handle = -1;
        }
        (*m).num_offense_points = 0;
        for i in 0..10 {
            let name = pyrul_machival_cb_offense_point_name(i);
            let tag = pyrul_machival_cb_find_mesh_tag(owner(self_), name);
            if tag != -1 {
                let n = (*m).num_offense_points;
                (*m).offense_points[n as usize].tag = tag;
                (*m).num_offense_points = n + 1;
            }
        }
        (*m).timers_started = 0;
        pyrul_machival_cb_boss_ai_parse_table(cstr!("machival_boss.tbl"), 1, addr_of_mut!((*m).attacks) as *mut [boss_attack; 10],
                                              (*m).num_offense_points);
        rs_pyrul_machival_machival_init_move_tables();
        (*m).casting_spell = -1;
        (*m).cast_anim = -1;
        pyrul_machival_cb_timer_set(addr_of_mut!((*m).party_spell_timer), 0);
        rs_pyrul_machival_machival_find_teleports();
        (*m).teleport_navpoint = null_mut();
    }

    /// 0x4c1030 (store order as in the binary).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_init_move_tables() {
        count(C_MACH_INIT_MOVE_TABLES);
        let a = addr_of_mut!((*mc()).attacks) as *mut boss_attack;
        machival_move_melee = a;
        machival_move_1 = a.add(1);
        machival_move_2 = a.add(2);
        machival_move_3 = a.add(3);
        machival_move_4 = a.add(4);
        machival_move_5 = a.add(5);
    }

    /// 0x4c1070. A multiplayer client only plays the teleport sub-modes; the host and single player think first.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_ai_frame(self_: *mut ai_state) {
        count(C_MACH_AI_FRAME);
        if pyrul_machival_cb_mp_is_client() {
            match submode(self_) {
                AIS_MACHIVAL_TELEPORT => rs_pyrul_machival_machival_ai_special_move(self_),
                AIS_MACHIVAL_ARRIVE => rs_pyrul_machival_machival_ai_wait_move_end(self_),
                _ => {}
            }
            return;
        }
        let action = rs_pyrul_machival_machival_ai_select_action(self_);
        match action {
            0 => {
                pyrul_machival_cb_ai_go_idle(self_);
                return;
            }
            1 | 4 => return,
            _ => {}
        }
        if (*mc()).casting_spell != -1 {
            return;
        }
        let mut target: *mut Character = null_mut();
        let sub = submode(self_);
        if sub != AIS_MACHIVAL_TELEPORT && sub != AIS_MACHIVAL_ARRIVE {
            target = lfh((*mc()).target_handle);
            fld!(ch_combat(owner(self_)), CB_TARGET, i32) = (*mc()).target_handle;
            if target.is_null() || hidden(target) {
                pyrul_machival_cb_ai_go_idle(self_);
                return;
            }
            if action == 3 {
                fld!(self_, AI_SUBMODE, i32) = AIS_CLOSE_COMBAT;
            }
        }
        match submode(self_) {
            -1 => {}
            AIS_CLOSE_COMBAT => rs_pyrul_machival_machival_ai_melee(self_, target),
            AIS_GET_CLOSE | AIS_GET_FAR => pyrul_machival_cb_ai_combat_close_in(self_, target),
            AIS_MACHIVAL_TELEPORT => rs_pyrul_machival_machival_ai_special_move(self_),
            AIS_MACHIVAL_ARRIVE => rs_pyrul_machival_machival_ai_wait_move_end(self_),
            _ => {}
        }
    }

    /// 0x4c11c0. The candidates inside move 3's range, inside the melee cone and inside move 1's cone; the cones are
    /// measured around the direction from the boss to its current target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_count_targets_in_reach(boss: *mut Character, in_reach: *mut i32,
                                                                               in_melee: *mut i32, in_move1: *mut i32,
                                                                               list: *mut boss_target, n: i32) {
        count(C_MACH_COUNT_TARGETS_IN_REACH);
        *in_melee = 0;
        *in_move1 = 0;
        *in_reach = 0;
        let target = lfh((*mc()).target_handle);
        if target.is_null() {
            return;
        }
        let tp = *ch_pos(target);
        let bp = *ch_pos(boss);
        let mut dir = vector3 { x: tp.x - bp.x, y: 0.0, z: tp.z - bp.z };
        pyrul_machival_cb_normalize_safe(&mut dir);
        let mut e = list;
        for _ in 0..n.max(0) {
            if !(*e).character.is_null() {
                let dist = (*e).dist;
                let cp = *ch_pos((*e).character);
                let bp = *ch_pos(boss);
                let mut d = vector3 { x: cp.x - bp.x, y: 0.0, z: cp.z - bp.z };
                pyrul_machival_cb_normalize_safe(&mut d);
                if dist < (*machival_move_3).range_max {
                    *in_reach += 1;
                }
                if dist < (*machival_move_melee).range_max {
                    let dot = maths::reach_dot([dir.x, dir.y, dir.z], [d.x, d.y, d.z]);
                    if dot > (*machival_move_melee).cos_max_angle {
                        *in_melee += 1;
                    }
                }
                if dist < (*machival_move_1).range_max {
                    let dot = maths::reach_dot([dir.x, dir.y, dir.z], [d.x, d.y, d.z]);
                    if dot > (*machival_move_1).cos_max_angle {
                        *in_move1 += 1;
                    }
                }
            }
            e = e.add(1);
        }
    }

    /// 0x4c1330. A living, visible party member's handle, -1 none. `int handles[5]` in the C++ (no bound check; the
    /// party has at most 4): eight here, the event counted from the sixth.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_pick_random_party_member() -> i32 {
        count(C_MACH_PICK_RANDOM_PARTY_MEMBER);
        let mut handles = [0i32; 8];
        let mut n: i32 = 0;
        let head = addr_of_mut!(party_list);
        let mut p = fld!(head, PL_NEXT, *mut u8);
        while p != head {
            let c = lfh(fld!(p, PL_HANDLE, i32));
            if !c.is_null() && !hidden(c) {
                if n >= 5 {
                    count(EV_MACH_PARTY);
                }
                if (n as usize) < handles.len() {
                    handles[n as usize] = fld!(p, PL_HANDLE, i32);
                }
                n += 1;
            }
            p = fld!(p, PL_NEXT, *mut u8);
        }
        if n > 0 {
            let k = pyrul_machival_cb_rand() % n;
            return handles[(k as usize).min(handles.len() - 1)];
        }
        -1
    }

    /// `index = boss_target_list_find(...); index == -1 || !(list[index].flags & bit)`.
    unsafe fn machival_target_lacks(list: *mut boss_target, n: i32, bit: u32) -> bool {
        let index = pyrul_machival_cb_boss_target_list_find(list, n, (*mc()).target_handle);
        index == -1 || (*list_at(list, index)).flags & bit == 0
    }

    /// 0x4c13a0. 0 no target (go idle), 1 a spell was cast, 3 a new move, 4 nothing to do, 5 busy / keep the move.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_ai_select_action(self_: *mut ai_state) -> i32 {
        count(C_MACH_AI_SELECT_ACTION);
        let m = mc();
        let mut list: [boss_target; 6] = [EMPTY_TARGET; 6];
        let sub = submode(self_);
        if (*m).casting_spell != -1 || sub == AIS_MACHIVAL_TELEPORT || sub == AIS_MACHIVAL_ARRIVE {
            return 5;
        }
        let mut target = lfh((*m).target_handle);
        if !target.is_null() && hidden(target) {
            target = null_mut();
        }
        let moving = !pyrul_machival_cb_get_current_move(owner(self_)).is_null();
        let mut busy = pyrul_machival_cb_combat_is_busy(owner(self_));
        if !moving && busy {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = 0;
            busy = false;
        }
        if target.is_null() {
            (*m).current_move = null_mut();
            (*m)._unk030 = 0;
        }
        if busy {
            return if (*m).current_move.is_null() { 0 } else { 5 };
        }
        if !(*m).current_move.is_null() {
            return 5;
        }

        let timer_up = pyrul_machival_cb_timer_elapsed(addr_of_mut!((*m).attack_timer));
        rs_pyrul_machival_machival_update_offense_points(owner(self_));
        let n = pyrul_machival_cb_boss_target_list_build(owner(self_), list.as_mut_ptr(), addr_of_mut!((*m).threat) as *mut boss_threat);
        if n > 5 {
            count(EV_MACH_LIST);
        }
        let l = list.as_mut_ptr();
        let table = addr_of_mut!((*m).threat) as *mut boss_threat;
        let mut h = (*m).target_handle;
        if timer_up || target.is_null() {
            h = pyrul_machival_cb_boss_target_list_pick(l, n, table, h, false, 0);
            if h == -1 {
                if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*m).party_spell_timer)) {
                    pyrul_machival_cb_timer_set_random(addr_of_mut!((*m).party_spell_timer), 3000, 5000);
                    h = rs_pyrul_machival_machival_pick_random_party_member();
                    if h != -1 {
                        rs_pyrul_machival_machival_cast_spell(self_, SPELL_MACHIVAL_PARTY, lfh(h));
                        return 1;
                    }
                }
                return 0;
            }
            if (*m).timers_started == 0 {
                (*m).timers_started = 1;
                rs_pyrul_machival_machival_reset_timers();
            }
            (*m).target_handle = h;
            rs_pyrul_machival_machival_set_attack_timer(15000, 25000);
        }
        if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*m).teleport_timer)) {
            if rs_pyrul_machival_machival_teleport(self_, -1) {
                pyrul_machival_cb_timer_set(addr_of_mut!((*m).teleport_timer), 70000);
                return 5;
            }
            pyrul_machival_cb_timer_set(addr_of_mut!((*m).teleport_timer), 2000);
        }
        'spell101: {
            if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*m).spell101_timer)) {
                if machival_target_lacks(l, n, 1) {
                    h = pyrul_machival_cb_boss_target_list_pick(l, n, table, (*m).target_handle, false, 1);
                    if h == -1 {
                        break 'spell101; // goto spell102
                    }
                    (*m).target_handle = h;
                    rs_pyrul_machival_machival_set_attack_timer(15000, 25000);
                }
                pyrul_machival_cb_timer_set_random(addr_of_mut!((*m).spell101_timer), 55999, 103999);
                rs_pyrul_machival_machival_cast_spell(self_, SPELL_MACHIVAL_TARGET, lfh((*m).target_handle));
                return 1;
            }
        }
        if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*m).spell102_timer)) {
            pyrul_machival_cb_timer_set_random(addr_of_mut!((*m).spell102_timer), 55999, 103999);
            let o = owner(self_);
            rs_pyrul_machival_machival_cast_spell_at(self_, SPELL_MACHIVAL_AT_FEET, ch_pos(o), fld!(o, CH_LAYER, i32));
            return 1;
        }
        if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*m).spell100_timer)) {
            pyrul_machival_cb_timer_set_random(addr_of_mut!((*m).spell100_timer), 55999, 103999);
            let o = owner(self_);
            let mut front = add3(*ch_pos(o), (*ch_orient(o)).fvec);
            rs_pyrul_machival_machival_cast_spell_at(self_, SPELL_MACHIVAL_AT_SELF, &mut front, fld!(owner(self_), CH_LAYER, i32));
            return 1;
        }
        let (mut in_reach, mut in_melee, mut in_move1) = (0i32, 0i32, 0i32);
        rs_pyrul_machival_machival_count_targets_in_reach(owner(self_), &mut in_reach, &mut in_melee, &mut in_move1, l, n);
        let mut weights: [f32; 3] = [maths::weight(in_reach, 0.1), maths::weight(in_melee, 0.5), maths::weight(in_move1, 0.5)];
        if in_reach.wrapping_add(in_melee).wrapping_add(in_move1) == 0 {
            if pyrul_machival_cb_timer_elapsed(addr_of_mut!((*m).party_spell_timer)) {
                pyrul_machival_cb_timer_set_random(addr_of_mut!((*m).party_spell_timer), 3000, 5000);
                // the target fetched at the top (NULL when it was hidden or gone, even after a new pick)
                rs_pyrul_machival_machival_cast_spell(self_, SPELL_MACHIVAL_PARTY, target);
                return 1;
            }
            return 4;
        }
        let mut index = pyrul_machival_cb_rand_weighted_index(weights.as_mut_ptr(), 3);
        if index == -1 {
            index = 0;
        }
        match index {
            0 => (*m).current_move = machival_move_3,
            1 => (*m).current_move = machival_move_melee,
            2 => (*m).current_move = machival_move_1,
            _ => {}
        }
        3
    }

    /// 0x4c17f0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_set_attack_timer(min_ms: i32, max_ms: i32) {
        count(C_MACH_SET_ATTACK_TIMER);
        timer_random(addr_of_mut!((*mc()).attack_timer), min_ms, max_ms);
    }

    /// 0x4c1820. As pyrul_update_attack_points.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_update_offense_points(c: *mut Character) {
        count(C_MACH_UPDATE_OFFENSE_POINTS);
        update_points(c, addr_of_mut!((*mc()).num_offense_points), addr_of_mut!((*mc()).offense_points) as *mut boss_offense_point);
    }

    /// The cast move and the cast goal of machival_cast_spell_at / machival_cast_spell (`cat` the move category).
    unsafe fn machival_play_cast(self_: *mut ai_state, cat: i32, spell: i32) -> bool {
        let variation = spell_variation(spell);
        let mv = pyrul_machival_cb_find_move(owner(self_), cat, variation);
        if mv.is_null() {
            return false;
        }
        let a = pyrul_machival_cb_play_move(owner(self_), move_as_int(mv), 1.0, true, true, false);
        fld!(owner(self_), CH_CUR_ANIM, i32) = a;
        fld!(owner(self_), CH_CUR_ANIM, i32) != -1
    }

    /// 0x4c18c0. The spell's cast move (category 7), then a cast goal at the point (priority 5000).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_cast_spell_at(self_: *mut ai_state, spell: i32, pos: *mut vector3, layer: i32) {
        count(C_MACH_CAST_SPELL_AT);
        if !machival_play_cast(self_, 7, spell) {
            return;
        }
        pyrul_machival_cb_ai_add_cast_at_point(self_, spell, pos, layer, 5000);
        (*mc()).cast_anim = fld!(owner(self_), CH_CUR_ANIM, i32);
        (*mc()).casting_spell = spell;
    }

    /// 0x4c1940. Spell 0x5b uses category 0 for its move, the others 7.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_cast_spell(self_: *mut ai_state, spell: i32, target: *mut Character) {
        count(C_MACH_CAST_SPELL);
        let cat = if spell == SPELL_MACHIVAL_PARTY { 0 } else { 7 };
        if !machival_play_cast(self_, cat, spell) {
            return;
        }
        pyrul_machival_cb_ai_add_cast_at_target(self_, spell, target, 5000);
        (*mc()).cast_anim = fld!(owner(self_), CH_CUR_ANIM, i32);
        (*mc()).casting_spell = spell;
    }

    /// 0x4c19c0. boss_ai_check_stage case 0xc5: only the end of a cast.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_check_stage(self_: *mut ai_state) {
        count(C_MACH_CHECK_STAGE);
        if (*mc()).casting_spell != -1 && pyrul_machival_cb_move_finished(owner(self_), (*mc()).cast_anim) {
            (*mc()).casting_spell = -1;
        }
    }

    /// 0x4c19f0. Sub-mode AIS_CLOSE_COMBAT.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_ai_melee(self_: *mut ai_state, target: *mut Character) {
        count(C_MACH_AI_MELEE);
        if pyrul_machival_cb_ai_combat_face_target(self_, target) || pyrul_machival_cb_combat_is_busy(owner(self_)) {
            let move_id = pyrul_machival_cb_ai_boss_get_attack_move_id(self_);
            ai_move_flags |= 4;
            pyrul_machival_cb_combat_update(owner(self_), move_id);
            pyrul_machival_cb_ai_claim_attack_slot(self_, owner(self_), target, 0, -1);
            pyrul_machival_cb_ai_claim_attack_slot(ch_ai(target), target, owner(self_), 0, -1);
            pyrul_machival_cb_ai_alert_guards(ch_ai(target), owner(self_));
        }
    }

    /// 0x4c1a80. boss_attack_trigger_dispatch case 0xc5. For a move with spell 0x3b every party member within 8 of the
    /// boss is knocked down for 2-3 s with chance 0.8 (the target always).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_knock_down_party(boss: *mut Character, target: *mut Character) {
        count(C_MACH_KNOCK_DOWN_PARTY);
        let m = (*mc()).current_move;
        if m.is_null() || (*m).spell == -1 || (*m).spell != SPELL_KNOCKDOWN_MOVE {
            return;
        }
        let head = addr_of_mut!(party_list);
        let mut p = fld!(head, PL_NEXT, *mut u8);
        while p != head {
            let c = lfh(fld!(p, PL_HANDLE, i32));
            if !c.is_null() {
                let d = sub3(*ch_pos(c), *ch_pos(boss));
                if maths::len_sq([d.x, d.y, d.z]) < 64.0 {
                    let f = pyrul_machival_cb_frand();
                    if (f < 0.8 || c == target) && pyrul_machival_cb_ai_can_be_knocked_down(ch_ai(c)) {
                        let ms = pyrul_machival_cb_rand_int_range(2000, 3000);
                        pyrul_machival_cb_ai_knock_down(ch_ai(c), ms);
                    }
                }
            }
            p = fld!(p, PL_NEXT, *mut u8);
        }
    }

    /// 0x4c1b60. 7 the melee and move 1 (the cone moves), 2..5 moves 2..5, -1 none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_get_attack_kind() -> i32 {
        count(C_MACH_GET_ATTACK_KIND);
        let m = (*mc()).current_move;
        if m.is_null() {
            return -1;
        }
        if m == machival_move_melee || m == machival_move_1 {
            return 7;
        }
        if m == machival_move_2 {
            return 2;
        }
        if m == machival_move_3 {
            return 3;
        }
        if m == machival_move_4 {
            return 4;
        }
        if m == machival_move_5 {
            5
        } else {
            -1
        }
    }

    /// 0x4c1bc0. The party members in the current move's cone whose defence fails.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_attack_test(c: *mut Character) -> bool {
        count(C_MACH_ATTACK_TEST);
        rs_pyrul_machival_machival_update_offense_points(c);
        (*mc()).area_hit_count = 0;
        if game_flags & GF_SINGLE_PLAYER != 0 {
            let group = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
            if !group.is_null() {
                let mut i = 0;
                while i < fld!(group, GRP_COUNT, i32) {
                    let t = lfh(*(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize));
                    if !t.is_null()
                        && rs_pyrul_machival_machival_offense_point_reaches(t, (*mc()).current_move)
                        && pyrul_machival_cb_combat_test_defense(ch_combat(c), ch_combat(t))
                    {
                        machival_add_hit(*(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize));
                    }
                    i += 1;
                }
            }
        } else {
            let head = addr_of_mut!(party_list);
            let mut p = fld!(head, PL_NEXT, *mut u8);
            while p != head {
                let t = lfh(fld!(p, PL_HANDLE, i32));
                if !t.is_null()
                    && rs_pyrul_machival_machival_offense_point_reaches(t, (*mc()).current_move)
                    && pyrul_machival_cb_combat_test_defense(ch_combat(c), ch_combat(t))
                {
                    machival_add_hit(fld!(p, PL_HANDLE, i32));
                }
                p = fld!(p, PL_NEXT, *mut u8);
            }
        }
        (*mc()).area_hit_count > 0
    }

    /// 0x4c1d10. The members of cur_character's group within 8 of the boss (horizontally, the f64 sum) whose defence
    /// fails (no party list branch).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_collect_area_hits(c: *mut Character) -> bool {
        count(C_MACH_COLLECT_AREA_HITS);
        (*mc()).area_hit_count = 0;
        let group = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
        if !group.is_null() {
            let mut i = 0;
            while i < fld!(group, GRP_COUNT, i32) {
                let t = lfh(*(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize));
                if !t.is_null() {
                    let dx = (*ch_pos(t)).x - (*ch_pos(c)).x;
                    let dz = (*ch_pos(t)).z - (*ch_pos(c)).z;
                    if maths::hsq(dx, dz) < 64.0 && pyrul_machival_cb_combat_test_defense(ch_combat(c), ch_combat(t)) {
                        machival_add_hit(*(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize));
                    }
                }
                i += 1;
            }
        }
        (*mc()).area_hit_count > 0
    }

    /// 0x4c1dd0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_apply_area_hits(c: *mut Character) {
        count(C_MACH_APPLY_AREA_HITS);
        let mut i = 0;
        while i < (*mc()).area_hit_count {
            let t = lfh(*(addr_of_mut!((*mc()).area_hits) as *mut i32).offset(i as isize));
            if !t.is_null() {
                pyrul_machival_cb_combat_resolve_hit_vs(ch_combat(c), ch_combat(t));
            }
            i += 1;
        }
    }

    /// 0x4c1e20. A client takes the navpoint the host sent; the host / single player picks one of six at random and
    /// fails when it is the current one. Then the vanish move and sub-mode AIS_MACHIVAL_TELEPORT.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_teleport(self_: *mut ai_state, index: i32) -> bool {
        count(C_MACH_TELEPORT);
        let m = mc();
        if pyrul_machival_cb_mp_is_client() {
            let i = if (index as u32) < 6 { index } else { 0 };
            (*m).teleport_navpoint = (*m).teleports[i as usize];
        } else {
            let r = pyrul_machival_cb_rand() % 6;
            let nav = *((addr_of_mut!((*m).teleports) as *mut *mut u8).offset(r as isize));
            if nav == (*m).teleport_navpoint {
                return false;
            }
            (*m).teleport_navpoint = nav;
            let target = lfh((*m).target_handle);
            if target.is_null() {
                let mut mx = matrix::default();
                pyrul_machival_cb_set_from_angles(&mut mx, 0.0, 0.0, fld!((*m).teleport_navpoint, NAV_HEADING, f32));
                (*m).teleport_pos = mx.fvec;
            } else {
                (*m).teleport_pos = sub3(*ch_pos(target), *ch_pos(owner(self_)));
            }
        }
        let mv = pyrul_machival_cb_find_move(owner(self_), 8, 0x8a);
        (*m).cast_anim = pyrul_machival_cb_play_move(owner(self_), move_as_int(mv), 1.0, false, false, false);
        pyrul_machival_cb_ai_set_mode(self_, AI_STATE_COMBAT, AIS_MACHIVAL_TELEPORT);
        fld!(self_, AI_PRIORITY, i32) = 99999;
        pyrul_machival_cb_set_6ac(owner(self_), 0.0);
        ai_move_flags |= 4;
        if pyrul_machival_cb_mp_is_host() {
            pyrul_machival_cb_mp_send_swi_boss(owner(self_), AI_STATE_COMBAT, AIS_MACHIVAL_TELEPORT);
        }
        true
    }

    /// 0x4c1f90. Sub-mode AIS_MACHIVAL_TELEPORT: when the vanish move ends, the boss moves to the navpoint, faces
    /// machival_teleport_pos, becomes visible and plays the arrival move; until then it is hidden from frame 69 on.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_ai_special_move(self_: *mut ai_state) {
        count(C_MACH_AI_SPECIAL_MOVE);
        let m = mc();
        ai_move_flags |= 4;
        if pyrul_machival_cb_move_finished(owner(self_), (*m).cast_anim) {
            *ch_pos(owner(self_)) = *((*m).teleport_navpoint.add(NAV_POS) as *mut vector3);
            pyrul_machival_cb_set_from_forward(ch_orient(owner(self_)), addr_of_mut!((*m).teleport_pos));
            fld!(owner(self_), CH_OBJ_FLAGS, u32) |= 1;
            fld!(ch_instance(owner(self_)), INST_UNKB4, u8) = 0xff;
            let mv = pyrul_machival_cb_find_move(owner(self_), 8, 0x8b);
            (*m).cast_anim = pyrul_machival_cb_play_move(owner(self_), move_as_int(mv), 1.0, false, false, false);
            pyrul_machival_cb_ai_set_mode(self_, AI_STATE_COMBAT, AIS_MACHIVAL_ARRIVE);
            fld!(self_, AI_PRIORITY, i32) = 99999;
            return;
        }
        pyrul_machival_cb_move_trigger_fired(owner(self_), 6, false);
        let o = owner(self_);
        if pyrul_machival_cb_get_anim_elapsed(ch_instance(o), fld!(fld!(o, CH_CUR_MOVE, *mut u8), MV_ANIM, i32)) >= 69.0 {
            fld!(owner(self_), CH_OBJ_FLAGS, u32) &= !1;
        }
    }

    /// 0x4c2090. Sub-mode AIS_MACHIVAL_ARRIVE.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_ai_wait_move_end(self_: *mut ai_state) {
        count(C_MACH_AI_WAIT_MOVE_END);
        ai_move_flags |= 4;
        fld!(owner(self_), CH_OBJ_FLAGS, u32) |= 1;
        if pyrul_machival_cb_move_finished(owner(self_), (*mc()).cast_anim) {
            (*mc()).cast_anim = -1;
            pyrul_machival_cb_ai_go_idle(self_);
        }
    }

    /// Folded (empty_function). boss_ai_unload case 0xc5.
    #[no_mangle]
    pub unsafe extern "C" fn rs_pyrul_machival_machival_unload() {
        count(C_MACH_UNLOAD);
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    /// The timer helper's product is f64 and truncated, the sums wrap.
    #[test]
    fn timer() {
        assert_eq!(random_timeout(20000, 30000, 0.5), 25000);
        assert_eq!(random_timeout(5000, 10000, 0.99997), 5000 + (0.99997f32 as f64 * 5000.0) as i32);
        // an f32 product rounds 0.7 * 100000001 up to 70000000; the f64 one truncates to 69999999
        let f = 0.7f32;
        let wide = random_timeout(0, 100000001, f);
        let narrow = (f * 100000001f32) as i32;
        assert_eq!(wide, 69999999);
        assert_ne!(wide, narrow);
    }

    /// The cone dot stays f64 (not rounded before the compare).
    #[test]
    fn cone_dot_is_wide() {
        let d = [0.1f32, 0.0, 0.7];
        let dir = [0.3f32, 0.0, 0.9];
        let wide = cone_dot(d, dir);
        let narrow = (d[0] * dir[0] + d[1] * dir[1]) + d[2] * dir[2];
        assert_ne!(wide, narrow as f64);
        assert_eq!(wide as f32, ((0.1f32 as f64 * 0.3f32 as f64) + 0.7f32 as f64 * 0.9f32 as f64) as f32);
    }

    /// The reach dot is rounded once, from f64 (not from f32 partial sums).
    #[test]
    fn reach_dot_rounds_once() {
        let mut found = false;
        for k in 1..2000 {
            let a = [0.001f32 * k as f32, 0.0, 0.7];
            let b = [0.3f32, 0.0, 0.123 + 0.0001 * k as f32];
            let narrow = (a[1] * b[1] + a[0] * b[0]) + b[2] * a[2];
            if reach_dot(a, b) != narrow {
                found = true;
                break;
            }
        }
        assert!(found, "no input where the f32 form differs");
    }

    /// len_sq rounds at its return; the area test does not.
    #[test]
    fn squares() {
        // a sum just under 64 that rounds to 64 in f32: the knock-down test fails, the area test passes
        let x = 8.0f32 - 2.0f32.powi(-21);
        let mut found = false;
        for k in 2000..4000 {
            let y = k as f32 * 1e-6;
            let s = (x as f64) * (x as f64) + (y as f64) * (y as f64);
            if s < 64.0 && (s as f32) == 64.0 {
                assert!(!(len_sq([x, y, 0.0]) < 64.0));
                assert!(hsq(x, y) < 64.0);
                found = true;
                break;
            }
        }
        assert!(found, "no sum between 64 - 2^-19 and 64");
        assert_eq!(hsq(3.0, 4.0), 25.0);
        assert_eq!(len_sq([1.0, 2.0, 2.0]), 9.0);
    }

    /// The cross product's components are f64 differences, rounded once.
    #[test]
    fn cross() {
        let mut found = false;
        for k in 1..2000 {
            let (a, b, c, d) = (0.1f32 + 0.001 * k as f32, 0.7f32, 0.3f32, 0.2333f32 + 0.0007 * k as f32);
            if cross1(a, b, c, d) != a * b - c * d {
                found = true;
                break;
            }
        }
        assert!(found);
    }

    /// The weights: the int goes to double directly.
    #[test]
    fn weights() {
        assert_eq!(weight(3, 0.1), (3.0f64 * 0.1f32 as f64) as f32);
        assert_eq!(weight(16777217, 0.5), (16777217.0f64 * 0.5) as f32);
        assert_ne!(weight(16777217, 0.1), 16777217f32 * 0.1f32);
    }
}
