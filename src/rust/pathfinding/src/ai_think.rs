//! Round 2 of the parallel Rust port (2026-12-13): the AI think unit of Sum.exe (game/unnamed_ai_think_0x4b5140.cpp,
//! 0x4b5140-0x4b77ef): the party formation, the target scoring and the attack target choice, following a character,
//! the goal handlers, the attack-slot spreading of the party's enemies and ai_think.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`). Float expressions of more than one operation are evaluated in f64 and rounded
//! where the C++ rounds (stores, float arguments, casts, returns), as read in the clang x64 assembly of the unit
//! (2026-12-13; src/rust/notes/ai_think.md, "Floats"):
//! - compared unrounded in f64: pick_attack_target's `d < attack_radius * 1.5f + 2.0f`, retaliate_on_hit's
//!   `da * (intelligence * 4.0f) >= dt`, follow_character's explicit `to.x * fwd.x + ... < 0.0f`;
//! - `1.0f / 3000.0f` is folded in double (1/3000, not the float); `0.0005f`, `0.6f`, `0.66f` are floats widened;
//! - the vector operators round each component; `dot` and `len` return a rounded float; `len` is
//!   `(float)sqrt(double sum)`;
//! - ai_choose_attack_slot calls `asinf` (the float overload of `asin(float)`), party_spread_attackers `floorf`
//!   (here floor_i32: the same value) and the CRT's `qsort` (its comparator never returns 0, so the order of equal
//!   slots is the CRT's algorithm: the Rust calls the same qsort).
//!
//! All data stays C++'s: the formation globals, the characters, the AI states, the groups; ai_party_spread_attackers'
//! function-static timer is a C++ global of the glue in the Rust builds (`rs_ai_think_spread_timer`, as the camera
//! module's statics). Character, ai_state, ai_group, char_info, living_combat, ai_target_query, obj and ai_path are
//! read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/ai_think_rust.h). Every call out of the unit goes through an `extern "C"` shim
//! `rs_cb_at_*` (src/decomp/modern/rust_ai_think.cpp); calls between the unit's own functions are plain Rust calls.
//! The ai_state members take the ai_state as `self_`.
//!
//! Every export counts its calls in `rs_ai_think_counters` (one slot per function, address order; two event slots).
//!
//! `cargo test` builds only the arithmetic in `maths` and its tests: the game part refers to C++ globals and shims
//! that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    /// The attack goal priority / 10 by [attacker team][target team] (.rdata 0x581bb0, file-static in the C++).
    pub const TEAM_ATTACK_PRIORITY: [[i32; 4]; 4] = [[0, 0, 80, 100], [0, 0, 0, 0], [100, 60, 10, 25], [100, 80, 60, 40]];

    /// formation_slot_position's table: (side, ahead) per slot; (0, 0) for any other slot.
    #[inline]
    pub fn slot_offsets(slot: i32) -> (f32, f32) {
        match slot {
            1 => (-2.0, -2.0),
            2 => (2.0, -2.0),
            3 => (0.0, -4.0),
            4 => (4.0, -4.0),
            5 => (-4.0, -4.0),
            _ => (0.0, 0.0),
        }
    }

    /// ai_choose_attack_slot's tail: `(float)asin(s) * 0.7957747f * sign + best` in f64, rounded; +5 when negative.
    #[inline]
    pub fn slot_from_asin(asin_s: f32, sign: i32, best: i32) -> f32 {
        let mut r = (asin_s as f64 * 0.7957747f32 as f64 * sign as f64 + best as f64) as f32;
        if r < 0.0 {
            r += 5.0;
        }
        r
    }

    /// ai_choose_attack_slot's sign: 1 when the second-best slot index is above the best one, else -1.
    #[inline]
    pub fn slot_sign(best: i32, second: i32) -> i32 {
        if second.wrapping_sub(best) > 0 {
            1
        } else {
            -1
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use crate::glue::{floor_i32, sqrt_f64};
    use core::ffi::c_void;
    use core::ptr::{addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's names follow it) -------------------------------------------------

    pub const C_GROUP_ASSIGN_FORMATION: usize = 0;
    pub const C_FORMATION_SLOT_POSITION: usize = 1;
    pub const C_SCORE_TARGET: usize = 2;
    pub const C_RETALIATE_ON_HIT: usize = 3;
    pub const C_PICK_ATTACK_TARGET: usize = 4;
    pub const C_FOLLOW_REPATH: usize = 5;
    pub const C_FOLLOW_CHARACTER: usize = 6;
    pub const C_GOAL_DO_ATTACK: usize = 7;
    pub const C_GOAL_DO_FOLLOW: usize = 8;
    pub const C_GOAL_DO_TRAVEL: usize = 9;
    pub const C_GOAL_DO_NOTHING: usize = 10;
    pub const C_GOAL_DO_APPROACH_PARTY: usize = 11;
    pub const C_GOAL_DO_COMBAT_MODE: usize = 12;
    pub const C_GOAL_DO_CAST_SPELL: usize = 13;
    pub const C_GOAL_DO_CAST_AT_TARGET: usize = 14;
    pub const C_GOAL_DO_CAST_AT_POINT: usize = 15;
    pub const C_GOAL_DO_MOVE_TO: usize = 16;
    pub const C_GOAL_DO_MOVE_TO_TIMED: usize = 17;
    pub const C_GOAL_DO_HIDE: usize = 18;
    pub const C_GOAL_DO_SNEAK: usize = 19;
    pub const C_GOAL_DO_SPECIAL_ATTACK: usize = 20;
    pub const C_GOAL_DO_PICKUP: usize = 21;
    pub const C_PARTY_FOLLOW_THINK: usize = 22;
    pub const C_CLEAR_TARGET_AND_IDLE: usize = 23;
    pub const C_CHOOSE_ATTACK_SLOT: usize = 24;
    pub const C_PARTY_SPREAD_ATTACKERS: usize = 25;
    pub const C_THINK_PARTY_UPDATE: usize = 26;
    pub const C_THINK_IDLE: usize = 27;
    pub const C_THINK_TRAVEL_WAIT: usize = 28;
    pub const C_THINK_TRAVEL_ESCORT: usize = 29;
    pub const C_THINK_COMBAT: usize = 30;
    pub const C_THINK: usize = 31;
    /// Event: party_spread_attackers' move with a slot of 5 or more (attack_slot_direction writes nothing; the
    /// direction starts from zero in the Rust builds, see the notes' "Undefined behaviour").
    pub const E_SPREAD_SLOT_OUT_OF_RANGE: usize = 32;
    /// Event: ai_choose_attack_slot found no best slot (every dot NaN): attack_slot_direction(-1) writes nothing.
    pub const E_CHOOSE_NO_BEST: usize = 33;
    pub const C_COUNT: usize = 34;

    rs_counters!(rs_ai_think_counters, AiThinkCounters, C_COUNT);

    // ---- The C++ layouts (64-bit; static_asserts in engine/rust/ai_think_rust.h) -----------------------------------

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    const _: () = assert!(core::mem::size_of::<vector3>() == 12);

    type Ch = *mut u8; // Character
    type Ai = *mut u8; // ai_state

    // Character
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_RVEC: usize = 0x48; // orient.rvec
    const CH_FVEC: usize = 0x48 + 0x18; // orient.fvec
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_COMBAT: usize = 0x5a8;
    const CH_HP: usize = 0x65c;
    const CH_LAYER: usize = 0x6f0;
    const CH_FORWARD_SPEED: usize = 0x6fc;
    const CH_RUN_SPEED: usize = 0x718;
    const CH_WALK_SPEED: usize = 0x71c;
    const CH_SPEED_SCALE: usize = 0x720;
    const CH_INFO: usize = 0x788;
    // living_combat
    const LC_TARGET: usize = 8;
    const LC_TIMER: usize = 0x18;
    // ai_state
    const AI_MODE: usize = 0;
    const AI_SUBMODE: usize = 4;
    const AI_ATTACK_RANGE: usize = 0x34;
    const AI_PRIORITY: usize = 0x38;
    const AI_TIMER3C: usize = 0x3c;
    const AI_TIMER40: usize = 0x40;
    const AI_TIMER44: usize = 0x44;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TARGET: usize = 0x68;
    const AI_CAST_POINT: usize = 0x70;
    const AI_CAST_ARG: usize = 0x7c;
    const AI_WANDER_RADIUS: usize = 0x80;
    const AI_UNK7C: usize = 0x84;
    const AI_MODE_TARGET: usize = 0x8c;
    const AI_GOALS: usize = 0x98;
    const GOAL_SIZE: usize = 0x38;
    const GOAL_TARGET: usize = 0x28;
    const AI_EMERGE_MOVE: usize = 0x1b4;
    const AI_DISABLE_TIMER: usize = 0x1c0;
    const AI_GROUP: usize = 0x1c8;
    const AI_FORMATION_SLOT: usize = 0x1d0;
    const AI_ATTACKERS: usize = 0x1d4; // 5 x { handle, GameTimer }
    const AI_ATTACK_POINT_USERS: usize = 0x1fc;
    const AI_PATH_STEP: usize = 0x224;
    const AI_PATH: usize = 0x238;
    const AI_PATH_TIMER_A: usize = 0x254;
    const AI_PATH_TIMER_B: usize = 0x258;
    // ai_group
    const G_COUNT: usize = 0;
    const G_MEMBERS: usize = 4;
    const G_LEADER: usize = 0x48;
    // char_info
    const CI_SPECIES: usize = 0x20;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const CI_SIZE: usize = 0xe4;
    const CI_NUM_TARGET_POINTS: usize = 0x220; // short
    const CI_FOV_RANGE: usize = 0x2c0;
    const CI_DETECTION_RANGE: usize = 0x2c4;
    const CI_INTELLIGENCE: usize = 0x2dc;
    // ai_target_query
    const Q_SELF: usize = 0;
    const Q_CANDIDATE: usize = 8;
    const Q_MAX_ATTACKERS: usize = 0x10;
    const Q_RESULT: usize = 0x18;
    const Q_BEST: usize = 0x20;
    const Q_RATING: usize = 0x24;
    const Q_SIZE: usize = 0x28;
    // obj, ai_path
    const OBJ_TYPE: usize = 0x18;
    const OBJ_POS: usize = 0x1c;
    const PATH_POS: usize = 0;
    const PATH_COST: usize = 0x1c;

    // Constants of the unit.
    const AI_STATE_IDLE: i32 = 1;
    const AI_STATE_TRAVELING: i32 = 2;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_CAST_SPELL: i32 = 4;
    const AI_STATE_SUMMONING: i32 = 6;
    const AI_STATE_HIDING: i32 = 9;
    const AI_STATE_SNEAKING: i32 = 10;
    const AIS_TRAVEL_PATH: i32 = 0x00;
    const AIS_TRAVEL_FOLLOW: i32 = 0x03;
    const AIS_TRAVEL_FOLLOW_SLOW: i32 = 0x04;
    const AIS_TRAVEL_WAIT: i32 = 0x05;
    const AIS_TRAVEL_GOTO: i32 = 0x06;
    const AIS_TRAVEL_ESCORT: i32 = 0x07;
    const AIS_TRAVEL_WANDER: i32 = 0x08;
    const AIS_ENTER_HIDING: i32 = 0x09;
    const AIS_ENTER_SNEAKING: i32 = 0x0c;
    const AIS_LEAVE_SNEAKING: i32 = 0x0d;
    const AIS_COMBAT_ENTER: i32 = 0x0e;
    const AIS_COMBAT_MELEE: i32 = 0x0f;
    const AIS_COMBAT_BACKSTAB: i32 = 0x11;
    const AIS_COMBAT_SPREAD: i32 = 0x22;
    const AIS_CAST_SPELL: i32 = 0x27;
    const AIS_CAST_AT_TARGET: i32 = 0x28;
    const AIS_CAST_AT_POINT: i32 = 0x29;
    const AIS_TRAVEL_ASIDE: i32 = 0x2b;
    const AI_GOAL_FOLLOW: i32 = 2;
    const AI_GOAL_PROTECT: i32 = 8;
    const AI_GOAL_PATHFIND: i32 = 9;
    const AI_NO_SPELL: i32 = 0x6c;
    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_SUMMON: u32 = 0x100;
    const AI_FLAG_PLAYER_CONTROL: u32 = 0x1;
    const SPECIES_LUMINAR: i32 = 0x51;
    const SKILL_BACKSTAB: i32 = 0x12;
    const AI_FORMATION_SLOTS: usize = 5;

    // ---- Field access -----------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        core::ptr::read(p.add(off) as *const T)
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        core::ptr::write(p.add(off) as *mut T, v)
    }
    #[inline(always)]
    unsafe fn at<T>(p: *mut u8, off: usize) -> *mut T {
        p.add(off) as *mut T
    }
    #[inline(always)]
    unsafe fn v3(p: *const u8, off: usize) -> vector3 {
        rd::<vector3>(p, off)
    }
    #[inline(always)]
    fn w(x: f32) -> f64 {
        x as f64
    }
    #[inline(always)]
    unsafe fn ai_of(c: Ch) -> Ai {
        c.add(CH_AI)
    }
    #[inline(always)]
    unsafe fn owner(s: Ai) -> Ch {
        rd::<Ch>(s, AI_OWNER)
    }
    #[inline(always)]
    unsafe fn info(c: Ch) -> *mut u8 {
        rd::<*mut u8>(c, CH_INFO)
    }
    #[inline(always)]
    unsafe fn ctype(c: Ch) -> i32 {
        rd::<i32>(c, CH_TYPE)
    }
    #[inline(always)]
    unsafe fn cflags(c: Ch) -> u32 {
        rd::<u32>(c, CH_FLAGS)
    }
    #[inline(always)]
    unsafe fn handle(c: Ch) -> i32 {
        rd::<i32>(c, CH_HANDLE)
    }
    #[inline(always)]
    unsafe fn layer(c: Ch) -> i32 {
        rd::<i32>(c, CH_LAYER)
    }
    #[inline(always)]
    unsafe fn size(c: Ch) -> i32 {
        rd::<i32>(info(c), CI_SIZE)
    }
    #[inline(always)]
    unsafe fn pos(c: Ch) -> *mut vector3 {
        at::<vector3>(c, CH_POS)
    }
    #[inline(always)]
    unsafe fn sflags(s: Ai) -> u32 {
        rd::<u32>(s, AI_FLAGS)
    }
    #[inline(always)]
    unsafe fn set_sflags(s: Ai, v: u32) {
        wr::<u32>(s, AI_FLAGS, v)
    }
    #[inline(always)]
    unsafe fn group(s: Ai) -> *mut u8 {
        rd::<*mut u8>(s, AI_GROUP)
    }
    /// vector3 operator- (each component rounded: one f32 operation).
    #[inline(always)]
    fn sub(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    #[inline(always)]
    fn add(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    fn scale(a: vector3, s: f32) -> vector3 {
        vector3 { x: a.x * s, y: a.y * s, z: a.z * s }
    }
    /// vector3::dot: `x * v.x + y * v.y + z * v.z` in f64, rounded at the return.
    #[inline(always)]
    fn dot(a: vector3, b: vector3) -> f32 {
        (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
    }
    /// vector3::len: `(double)(float)sqrt(x * x + y * y + z * z)`, the sum in f64.
    #[inline(always)]
    fn len(a: vector3) -> f32 {
        sqrt_f64(w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
    }
    /// Character::get_center (inline): pos + centre_offset per component.
    #[inline(always)]
    unsafe fn center(c: Ch) -> vector3 {
        add(v3(c, CH_POS), v3(c, CH_CENTRE))
    }

    // ---- The C++ globals and the CRT ------------------------------------------------------------------------------

    extern "C" {
        static mut living_list: u8; // Character sentinel: only its address is used
        static mut cur_character: Ch;
        static mut game_flags: i32;
        static mut combat_mode: bool;
        static mut world_mouse_target_handle: i32;
        static mut ai_formation_slot: [i32; AI_FORMATION_SLOTS];
        static mut ai_formation_member_pos: [vector3; AI_FORMATION_SLOTS];
        static mut ai_formation_slot_pos: [vector3; AI_FORMATION_SLOTS];
        static mut ai_formation_count: i32;
        // ai_party_spread_attackers' function-static timer, a GameTimer of the glue in the Rust builds.
        static mut rs_ai_think_spread_timer: i32;
        fn asinf(x: f32) -> f32;
        fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> i32);
    }

    // ---- The shims (modern/rust_ai_think.cpp) ---------------------------------------------------------------------

    extern "C" {
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_living_from_handle")] fn rs_cb_at_living_from_handle(h: i32) -> Ch;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_obj_from_handle")] fn rs_cb_at_obj_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_vq_distance")] fn rs_cb_at_distance(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_vq_distance_squared")] fn rs_cb_at_distance_squared(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_vq_v3_normalize")] fn rs_cb_at_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_vq_v3_normalize_safe")] fn rs_cb_at_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_vq_v3_normalize_length")] fn rs_cb_at_normalize_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_species_is_boss_b")] fn rs_cb_at_species_is_boss_b(species: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_is_mode")] fn rs_cb_at_is_mode(s: Ai, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_records_is_enemy")] fn rs_cb_at_is_enemy(c: Ch, other: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_harm_has_status")] fn rs_cb_at_has_status(c: Ch, id: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_harm_status_value")] fn rs_cb_at_status_value(c: Ch, id: i32) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_harm_get_skill")] fn rs_cb_at_get_skill(c: Ch, id: i32) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_game_misc_cutscene_script_is_active")] fn rs_cb_at_cutscene_script_is_active() -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_motion_has_line_of_sight_to")] fn rs_cb_at_has_line_of_sight_to(c: Ch, t: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_count_engaged_attackers")] fn rs_cb_at_count_engaged_attackers(s: Ai, ignore_goals: bool) -> i32;
        fn rs_cb_at_attack_rating(c: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_get_combat_style")] fn rs_cb_at_get_combat_style(s: Ai) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_late_bosses_luminar_can_switch_target")] fn rs_cb_at_luminar_can_switch_target() -> bool;
        fn rs_cb_at_mp_is_client() -> bool;
        fn rs_cb_at_mp_is_host() -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_goals_doors_character_is_locally_controlled")] fn rs_cb_at_is_locally_controlled(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_add_attack")] fn rs_cb_at_add_attack(s: Ai, t: Ch, priority: i32) -> i32;
        fn rs_cb_at_has_weapon_skill(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_records_get_team")] fn rs_cb_at_get_team(c: Ch) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_path_get_destination")] fn rs_cb_at_path_get_destination(s: Ai, out: *mut vector3) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_GetRemainingTime")] fn rs_cb_at_timer_remaining(t: *mut i32) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_at_timer_set(t: *mut i32, ms: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn rs_cb_at_timer_set_random(t: *mut i32, min_ms: i32, max_ms: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_at_timer_elapsed(t: *mut i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_valid")] fn rs_cb_at_timer_valid(t: *mut i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_cb_at_timer_elapsed_time(t: *mut i32) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_reset")] fn rs_cb_at_timer_reset(t: *mut i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_gt_invalidate")] fn rs_cb_at_timer_invalidate(t: *mut i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_late_bosses_predict_owner_position")] fn rs_cb_at_predict_owner_position(s: Ai, out: *mut vector3, dt: f32);
        fn rs_cb_at_pf_trace_edge_crossings(pos: *const vector3, layer: i32, dest: *const vector3) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_motion_size_radius")] fn rs_cb_at_size_radius(c: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_path_find_new")] fn rs_cb_at_path_find_new(s: Ai, from: *mut vector3, fl: i32, to: *mut vector3, tl: i32, size: i32, bias: f32) -> *mut u8;
        fn rs_cb_at_mp_send_character_walk(c: Ch, walk: bool);
        fn rs_cb_at_mp_send_character_attack(c: Ch);
        fn rs_cb_at_mp_send_swi_hide(c: Ch);
        fn rs_cb_at_mp_send_swi_sneak(c: Ch);
        fn rs_cb_at_mp_send_summon_quick(h: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_set_mode")] fn rs_cb_at_set_mode(s: Ai, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_motion_get_698")] fn rs_cb_at_get_698(c: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_path_free")] fn rs_cb_at_ai_path_free(p: *mut u8);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_pf_find_nearest_navigable_point")] fn rs_cb_at_pf_find_nearest_navigable_point(p: *mut vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_path_find")] fn rs_cb_at_ai_path_find(from: *const vector3, fl: i32, to: *mut vector3, tl: i32, size: i32, bias: f32) -> *mut u8;
        fn rs_cb_at_distance_between_edges(c: Ch, other: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_character_target_point_count")] fn rs_cb_at_target_point_count(c: Ch) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_count_attack_slots_used")] fn rs_cb_at_count_attack_slots_used(s: Ai) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_goals_doors_goal_find")] fn rs_cb_at_goal_find(s: Ai, mask: i32, ty: i32, a: i32, b: i32, c: i32, d: *mut vector3, e: i32, f: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_goals_doors_goal_remove")] fn rs_cb_at_goal_remove(s: Ai, slot: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_goals_doors_goal_add")] fn rs_cb_at_goal_add(s: Ai, ty: i32, priority: i32, flags: u32, target: i32, pos: *mut vector3, layer: i32, spell: i32, arg: f32) -> i32;
        fn rs_cb_at_combat_set_target(owner: Ch, t: Ch);
        fn rs_cb_at_combat_set_38(c: Ch, skill: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_call_for_help")] fn rs_cb_at_call_for_help(s: Ai);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_is_combat_e_or_sneak_attack")] fn rs_cb_at_is_combat_e_or_sneak_attack(s: Ai) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_set_combat_mode_goal")] fn rs_cb_at_set_combat_mode_goal(s: Ai, on: bool, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_goals_doors_process_goals")] fn rs_cb_at_process_goals(s: Ai);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_go_idle")] fn rs_cb_at_go_idle(s: Ai);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ac_combat_approach")] fn rs_cb_at_combat_approach(s: Ai, t: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_motion_get_mount")] fn rs_cb_at_get_mount(c: Ch) -> Ch;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_path_to")] fn rs_cb_at_path_to(s: Ai, from: *mut vector3, fl: i32, to: *mut vector3, tl: i32, unused: i32, size: i32, append: bool, keep: bool) -> i32;
        fn rs_cb_at_clear_action_anims(c: Ch);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_add_sneak")] fn rs_cb_at_add_sneak(s: Ai) -> i32;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_motion_set_6ac")] fn rs_cb_at_set_6ac(c: Ch, v: f32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_set_path")] fn rs_cb_at_set_path(s: Ai, start: *mut vector3, p: *mut u8) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_motion_set_speed_scale")] fn rs_cb_at_set_speed_scale(c: Ch, speed: f32, now: bool);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_gameplay_combat_mode_set")] fn rs_cb_at_combat_mode_set(on: bool);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_item_obj_pickup")] fn rs_cb_at_item_obj_pickup(o: *mut u8, flag: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_is_attacking")] fn rs_cb_at_is_attacking(s: Ai) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_attack_slot_direction")] fn rs_cb_at_attack_slot_direction(s: Ai, out: *mut vector3, slot: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_pf_point_is_navigable")] fn rs_cb_at_pf_point_is_navigable(p: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_is_combat_sub16")] fn rs_cb_at_is_combat_sub16(s: Ai) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_claim_attack_slot")] fn rs_cb_at_claim_attack_slot(s: Ai, self_c: Ch, attacker: Ch, ms: i32, slot: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_char_motion_ai_add_goal9")] fn rs_cb_at_ai_add_goal9(c: Ch, p: *mut vector3, layer: i32, priority: i32, a: bool);
        fn rs_cb_at_party_leader_handle() -> i32;
        fn rs_cb_at_player_owner_is_local(h: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_spells_summon_dismiss")] fn rs_cb_at_summon_dismiss(h: i32);
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_ai_is_following_leader")] fn rs_cb_at_is_following_leader(s: Ai) -> bool;
        #[cfg_attr(feature = "retired_ai_think", link_name = "rs_mem_time_timer_get")] fn rs_cb_at_timer_get(scale: i32) -> i32;
        fn rs_cb_at_prof_think(a: i32, c: i32, mouse_target: bool);
    }

    #[inline(always)]
    unsafe fn lfh(h: i32) -> Ch {
        rs_cb_at_living_from_handle(h)
    }
    #[inline(always)]
    unsafe fn list_head() -> Ch {
        addr_of_mut!(living_list)
    }

    // ---- formation -------------------------------------------------------------------------------------------------

    unsafe fn group_assign_formation(s: Ai) {
        count(C_GROUP_ASSIGN_FORMATION);
        let mut members: [Ch; AI_FORMATION_SLOTS] = [null_mut(); AI_FORMATION_SLOTS];
        let mut free_slot = [false; AI_FORMATION_SLOTS];
        let mut slots = [vector3::default(); AI_FORMATION_SLOTS];
        let mut n: usize = 0;
        let mut best_d: f32 = 0.0;
        let o = owner(s);
        wr::<i32>(s, AI_FORMATION_SLOT, 0);
        wr::<*mut u8>(s, AI_GROUP, group(ai_of(o)));
        let mut c = rd::<Ch>(list_head(), CH_LIVE_NEXT);
        while c != list_head() {
            if c != owner(s) && group(ai_of(c)) == group(s) {
                // More than five others in one group would overrun the C++'s stack array (undefined); here the
                // index check stops the game (the notes, "Undefined behaviour").
                members[n] = c;
                n += 1;
            }
            c = rd::<Ch>(c, CH_LIVE_NEXT);
        }
        for i in 0..AI_FORMATION_SLOTS {
            free_slot[i] = i < n;
        }
        for i in 0..n {
            let o = owner(s);
            formation_slot_position(s, &mut slots[i], pos(o), at::<vector3>(o, CH_FVEC), i as i32 + 1);
        }
        for m in 0..n {
            let mut best: i32 = -1;
            for i in 0..n {
                if !free_slot[i] {
                    continue;
                }
                let d = rs_cb_at_distance_squared(pos(members[m]), &slots[i]);
                if best < 0 || d < best_d {
                    best_d = d;
                    best = i as i32;
                }
            }
            wr::<i32>(ai_of(members[m]), AI_FORMATION_SLOT, best + 1);
            free_slot[best as usize] = false;
        }
        ai_formation_count = n as i32;
        for i in 0..n {
            ai_formation_slot[i] = rd::<i32>(ai_of(members[i]), AI_FORMATION_SLOT) - 1;
            ai_formation_member_pos[i] = *pos(members[i]);
            ai_formation_slot_pos[i] = slots[i];
        }
    }

    unsafe fn formation_slot_position(s: Ai, out: *mut vector3, base: *const vector3, dir: *const vector3, slot: i32) {
        count(C_FORMATION_SLOT_POSITION);
        let mut slot = slot;
        let g = group(ai_of(owner(s)));
        rs_cb_at_living_from_handle(rd::<i32>(g, G_LEADER));
        if slot < 0 {
            slot = rd::<i32>(s, AI_FORMATION_SLOT);
        }
        let (side, ahead) = maths::slot_offsets(slot);
        *out = *base;
        (*out).x = (w((*out).x) + (w(ahead) * w((*dir).x) + w(side) * w((*dir).z))) as f32;
        (*out).z = (w((*out).z) + (w(ahead) * w((*dir).z) - w(side) * w((*dir).x))) as f32;
    }

    // ---- targets ---------------------------------------------------------------------------------------------------

    unsafe fn score_target(q: *mut u8, boss_list: bool) {
        count(C_SCORE_TARGET);
        let me: Ch = rd(q, Q_SELF);
        let cand: Ch = rd(q, Q_CANDIDATE);
        if cand == me || ctype(cand) == 4 {
            return;
        }
        if ctype(me) == 9 && !boss_list && rs_cb_at_species_is_boss_b(rd::<i32>(info(me), CI_SPECIES)) {
            return;
        }
        if cflags(cand) & 0x20000 != 0 {
            return;
        }
        if !(rd::<f32>(cand, CH_HP) > 0.0) {
            return;
        }
        if cflags(cand) & CF_HIDDEN != 0 {
            return;
        }
        if rs_cb_at_is_mode(ai_of(cand), AI_STATE_HIDING, -1) {
            return;
        }
        if !rs_cb_at_is_enemy(me, cand) {
            return;
        }
        let dist = rs_cb_at_distance(pos(me), pos(cand));
        let mut d = sub(*pos(cand), *pos(me));
        rs_cb_at_normalize(&mut d);
        let facing = dot(d, v3(me, CH_FVEC));
        let mut range: f32 = rd(info(me), CI_FOV_RANGE);
        if cflags(cand) & 0x400 != 0 {
            if rs_cb_at_has_status(cand, 8) {
                return;
            }
            if rs_cb_at_has_status(me, 0) {
                return;
            }
            range = ((1.0 - w(rs_cb_at_get_skill(cand, 0x16)) * w(0.6f32)) * w(range)) as f32;
        }
        if dist > range {
            return;
        }
        if dist > rd::<f32>(info(me), CI_DETECTION_RANGE) && facing < 0.71 {
            return;
        }
        if rs_cb_at_has_status(me, 0) && dist > rd::<f32>(info(me), CI_DETECTION_RANGE) {
            return;
        }
        if rs_cb_at_has_status(cand, 8) {
            if rs_cb_at_status_value(cand, 8) > 0.0 {
                return;
            }
            if dist > rd::<f32>(info(me), CI_DETECTION_RANGE) {
                return;
            }
        }
        if (cflags(cand) & 0x400 != 0 || rs_cb_at_is_mode(ai_of(cand), AI_STATE_COMBAT, AIS_COMBAT_BACKSTAB)) && facing < 0.71 {
            return;
        }
        if rs_cb_at_cutscene_script_is_active() && ctype(cand) == 7 {
            return;
        }
        if cflags(cand) & CF_SUMMON != 0 {
            if rs_cb_at_is_mode(ai_of(cand), AI_STATE_SUMMONING, -1) {
                return;
            }
            if rd::<u32>(cand, CH_OBJ_FLAGS) & 1 == 0 {
                return;
            }
        }
        let maxdy: f32 = if ctype(me) == 9 { 7.5 } else { 3.0 };
        if crate::glue::fabsf((*pos(cand)).y - (*pos(me)).y) > maxdy {
            return;
        }
        if !rs_cb_at_has_line_of_sight_to(me, cand) {
            return;
        }
        if rs_cb_at_count_engaged_attackers(ai_of(cand), true) >= rd::<i32>(q, Q_MAX_ATTACKERS) {
            return;
        }
        if !(dist < range) {
            return;
        }
        let mut rating = rs_cb_at_attack_rating(cand);
        let style = rs_cb_at_get_combat_style(ai_of(cand));
        if style == 4 || style == 5 || style == 3 {
            rating *= 1.25;
        }
        let mut score = dist;
        if !rd::<Ch>(q, Q_RESULT).is_null() {
            let qr: f32 = rd(q, Q_RATING);
            score = ((1.5 - w(rd::<f32>(info(me), CI_INTELLIGENCE))) * (w(dist) * w(qr) / w(rating))) as f32;
            if rs_cb_at_has_status(cand, 9) {
                score = range;
            }
        }
        if rd::<Ch>(q, Q_RESULT).is_null() || score < rd::<f32>(q, Q_BEST) {
            wr::<f32>(q, Q_BEST, score);
            wr::<Ch>(q, Q_RESULT, cand);
            wr::<f32>(q, Q_RATING, rating);
        }
    }

    unsafe fn retaliate_on_hit(s: Ai, attacker: i32) {
        count(C_RETALIATE_ON_HIT);
        let o = owner(s);
        if ctype(o) == 9 {
            if rs_cb_at_species_is_boss_b(rd::<i32>(info(o), CI_SPECIES)) {
                return;
            }
            if rd::<i32>(info(o), CI_SPECIES) == SPECIES_LUMINAR
                && rd::<i32>(s, AI_TARGET) != -1
                && !lfh(rd::<i32>(s, AI_TARGET)).is_null()
                && !rs_cb_at_luminar_can_switch_target()
            {
                return;
            }
        }
        if rs_cb_at_mp_is_client() {
            return;
        }
        if rs_cb_at_mp_is_host() && !rs_cb_at_is_locally_controlled(owner(s)) {
            return;
        }
        if sflags(s) & 0x10 != 0 {
            return;
        }
        if sflags(ai_of(owner(s))) & AI_FLAG_PLAYER_CONTROL != 0
            && !rs_cb_at_is_mode(s, AI_STATE_IDLE, -1)
            && !rs_cb_at_is_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_WAIT)
        {
            return;
        }
        if attacker == rd::<i32>(s, AI_TARGET) {
            return;
        }
        let a = lfh(attacker);
        if a.is_null() {
            return;
        }
        if !rs_cb_at_is_enemy(owner(s), a) {
            return;
        }
        if rd::<i32>(s, AI_TARGET) != -1 {
            let da = rs_cb_at_distance_squared(pos(owner(s)), pos(a));
            let t = lfh(rd::<i32>(s, AI_TARGET));
            if !t.is_null() {
                let dt = rs_cb_at_distance_squared(pos(owner(s)), pos(t));
                if w(da) * (w(rd::<f32>(info(owner(s)), CI_INTELLIGENCE)) * 4.0) >= w(dt) {
                    return;
                }
            }
        }
        rs_cb_at_add_attack(s, a, 1000);
    }

    unsafe fn pick_attack_target(s: Ai, max_attackers: i32) {
        count(C_PICK_ATTACK_TARGET);
        // profile_label: an empty object (vsdk/os/profile.h), nothing to port.
        if !rs_cb_at_has_weapon_skill(owner(s)) {
            return;
        }
        let mut t: Ch = null_mut();
        if rd::<i32>(s, AI_TARGET) != -1 {
            t = lfh(rd::<i32>(s, AI_TARGET));
            if t.is_null() || cflags(t) & CF_DEAD != 0 {
                wr::<i32>(s, AI_TARGET, -1);
            }
        }
        let cur = rd::<i32>(s, AI_TARGET);
        if cur != -1 {
            let o = owner(s);
            let d = rs_cb_at_distance(pos(o), pos(t));
            if w(d) < w(rd::<f32>(info(owner(s)), CI_ATTACK_RADIUS)) * w(1.5) + 2.0 {
                return;
            }
            if ctype(owner(s)) == 9 {
                return;
            }
            wr::<i32>(s, AI_TARGET, -1);
        }
        let mut q = [0u8; Q_SIZE];
        let qp = q.as_mut_ptr();
        wr::<Ch>(qp, Q_SELF, owner(s));
        wr::<i32>(qp, Q_MAX_ATTACKERS, max_attackers);
        wr::<f32>(qp, Q_BEST, rd::<f32>(info(owner(s)), CI_FOV_RANGE));
        wr::<Ch>(qp, Q_RESULT, null_mut());
        wr::<f32>(qp, Q_RATING, 0.0);
        if rd::<i32>(s, AI_TARGET) == -1 {
            let mut c = rd::<Ch>(list_head(), CH_LIVE_NEXT);
            while c != list_head() {
                wr::<Ch>(qp, Q_CANDIDATE, c);
                score_target(qp, false);
                c = rd::<Ch>(c, CH_LIVE_NEXT);
            }
        }
        let best: Ch = rd(qp, Q_RESULT);
        if (best.is_null() || best == lfh(cur)) && cur != -1 {
            wr::<i32>(s, AI_TARGET, cur);
            return;
        }
        if !best.is_null() && handle(best) != cur {
            let ta = rs_cb_at_get_team(owner(s));
            let tb = rs_cb_at_get_team(best);
            // Teams outside 0..3 would read past the C++'s table (undefined); the index check stops the game here.
            let p = maths::TEAM_ATTACK_PRIORITY[ta as usize][tb as usize];
            rs_cb_at_add_attack(s, best, p.wrapping_mul(10));
        }
    }

    // ---- following -------------------------------------------------------------------------------------------------

    unsafe fn follow_repath(s: Ai, me: Ch, target: Ch) -> i32 {
        count(C_FOLLOW_REPATH);
        let mut p = vector3::default();
        if rd::<i32>(s, AI_MODE) == AI_STATE_TRAVELING
            && rd::<i32>(s, AI_SUBMODE) == AIS_TRAVEL_FOLLOW
            && rs_cb_at_path_get_destination(s, &mut p)
            && rs_cb_at_distance_squared(&p, pos(target)) < 0.1
        {
            return 0;
        }
        let dt = (rs_cb_at_timer_remaining(at::<i32>(s, AI_TIMER3C)) as f64 * w(0.0005f32)) as f32;
        rs_cb_at_predict_owner_position(ai_of(target), &mut p, dt);
        let lay = rs_cb_at_pf_trace_edge_crossings(pos(target), layer(target), &p);
        let r1 = rs_cb_at_size_radius(me);
        let r2 = rs_cb_at_size_radius(target);
        let stop = (w(r1) + w(r2) + 2.0) as f32;
        rs_cb_at_path_find_new(s, pos(me), layer(me), &mut p, lay, size(me), stop);
        if rd::<*mut u8>(s, AI_PATH).is_null() {
            return -1;
        }
        if game_flags & 2 != 0 && rs_cb_at_is_locally_controlled(me) {
            rs_cb_at_mp_send_character_walk(me, false);
        }
        rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW);
        0
    }

    unsafe fn follow_character(s: Ai, t: Ch) -> i32 {
        count(C_FOLLOW_CHARACTER);
        if t.is_null() || cflags(t) & CF_HIDDEN != 0 {
            return -1;
        }
        let mut near_d2: f32 = 25.0;
        if ctype(t) != 7 {
            near_d2 = 9.0;
        }
        let g = group(s);
        if !g.is_null() && g == group(ai_of(t)) && rd::<i32>(g, G_LEADER) == handle(t) {
            let mut p = vector3::default();
            let mut slot = vector3::default();
            let dt = (rs_cb_at_timer_remaining(at::<i32>(s, AI_TIMER3C)) as f64 * (1.0f64 / 3000.0f64)) as f32;
            rs_cb_at_predict_owner_position(ai_of(t), &mut p, dt);
            if (!rs_cb_at_is_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW)
                && !rs_cb_at_is_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW_SLOW))
                || rs_cb_at_get_698(t) < 0.01
            {
                p.y = (*pos(owner(s))).y;
                if rs_cb_at_distance_squared(&p, pos(owner(s))) < near_d2 {
                    rs_cb_at_ai_path_free(rd::<*mut u8>(s, AI_PATH));
                    wr::<*mut u8>(s, AI_PATH, null_mut());
                    rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_WAIT);
                    return 0;
                }
            }
            let fwd = at::<vector3>(t, CH_FVEC);
            formation_slot_position(ai_of(owner(s)), &mut slot, &p, fwd, -1);
            slot.y = (*pos(owner(s))).y;
            let o = owner(s);
            rs_cb_at_pf_find_nearest_navigable_point(&mut slot, size(o), layer(owner(s)));
            let mut lay = rs_cb_at_pf_trace_edge_crossings(pos(t), layer(t), &slot);
            let o = owner(s);
            let pp = rs_cb_at_ai_path_find(pos(o), layer(o), &mut slot, lay, size(owner(s)), 0.0);
            let len_: f32 = if !pp.is_null() {
                (w(rs_cb_at_distance(at::<vector3>(pp, PATH_POS), &slot)) + w(rd::<f32>(pp, PATH_COST))) as f32
            } else {
                7.0
            };
            rs_cb_at_ai_path_free(pp);
            if t == cur_character && len_ < 20.0 {
                set_sflags(s, sflags(s) | 0x8000000);
            }
            if len_ < 7.0 {
                let d2 = rs_cb_at_distance_squared(&slot, pos(owner(s)));
                if rs_cb_at_get_698(t) > 0.0 {
                    let mut to = sub(slot, *pos(owner(s)));
                    rs_cb_at_normalize(&mut to);
                    let f = *fwd;
                    if w(to.x) * w(f.x) + w(to.y) * w(f.y) + w(to.z) * w(f.z) < 0.0 {
                        rs_cb_at_ai_path_free(rd::<*mut u8>(s, AI_PATH));
                        wr::<*mut u8>(s, AI_PATH, null_mut());
                        rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW_SLOW);
                        return 0;
                    }
                }
                let mut thr: f32 = 0.25;
                if rd::<f32>(t, CH_FORWARD_SPEED) < 0.1 {
                    thr = 16.0;
                }
                if d2 > thr {
                    lay = rs_cb_at_pf_trace_edge_crossings(pos(t), layer(t), &slot);
                    let o = owner(s);
                    rs_cb_at_path_find_new(s, pos(o), layer(o), &mut slot, lay, size(owner(s)), 0.0);
                    if rd::<*mut u8>(s, AI_PATH).is_null() {
                        return 1;
                    }
                    if game_flags & 2 != 0 && rs_cb_at_is_locally_controlled(owner(s)) {
                        rs_cb_at_mp_send_character_walk(owner(s), false);
                    }
                }
                rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW);
                return 0;
            }
        }
        let e = rs_cb_at_distance_between_edges(owner(s), t);
        if e > 100.0 {
            return 1;
        }
        if e > 3.0 && follow_repath(s, owner(s), t) != 0 {
            return 1;
        }
        0
    }

    // ---- goal handlers ---------------------------------------------------------------------------------------------

    unsafe fn goal_do_attack(s: Ai, target_handle: i32, goal_flags: u32) -> i32 {
        count(C_GOAL_DO_ATTACK);
        if !rs_cb_at_has_weapon_skill(owner(s)) {
            return -1;
        }
        if ctype(owner(s)) == 4 {
            return -1;
        }
        let t = lfh(target_handle);
        if t.is_null() || cflags(t) & CF_HIDDEN != 0 {
            return -1;
        }
        let d = rs_cb_at_distance_between_edges(owner(s), t);
        if rs_cb_at_target_point_count(t) > 0 && rs_cb_at_count_attack_slots_used(ai_of(t)) == 5 {
            let mut i = 0usize;
            while i < 5 {
                if rd::<i32>(ai_of(t), AI_ATTACKERS + 8 * i) == handle(owner(s)) {
                    break;
                }
                i += 1;
            }
            if i == 5 {
                return 1;
            }
        }
        if rs_cb_at_has_status(t, 8) {
            if rs_cb_at_status_value(t, 8) > 0.0 {
                return 1;
            }
            if d > rd::<f32>(info(owner(s)), CI_DETECTION_RANGE) {
                return 1;
            }
        }
        loop {
            let g = rs_cb_at_goal_find(s, 1, AI_GOAL_PATHFIND, 0, 0, -1, null_mut(), 0, AI_NO_SPELL);
            if !rs_cb_at_goal_remove(s, g) {
                break;
            }
        }
        if rd::<i32>(s, AI_TARGET) == target_handle && rd::<i32>(s, AI_MODE) == AI_STATE_COMBAT {
            return 0;
        }
        wr::<i32>(s, AI_TARGET, target_handle);
        wr::<i32>(s, AI_UNK7C, -1);
        rs_cb_at_combat_set_target(owner(s), t);
        if goal_flags & 2 != 0 {
            rs_cb_at_call_for_help(s);
        }
        if cflags(owner(s)) & CF_COMBAT_READY == 0 {
            if ctype(owner(s)) == 7 {
                if combat_mode && !rs_cb_at_is_combat_e_or_sneak_attack(s) {
                    rs_cb_at_set_combat_mode_goal(s, true, 999999);
                    rs_cb_at_process_goals(s);
                }
                return 0;
            }
            rs_cb_at_go_idle(s);
            rs_cb_at_set_combat_mode_goal(s, true, 999999);
            return 0;
        }
        if goal_flags & 0x100 != 0 || rs_cb_at_has_status(t, 9) {
            set_sflags(s, sflags(s) | 0x10);
        }
        if !rs_cb_at_combat_approach(s, t) && !rs_cb_at_is_mode(s, AI_STATE_COMBAT, -1) {
            rs_cb_at_set_mode(s, AI_STATE_COMBAT, AIS_COMBAT_MELEE);
        }
        if game_flags & 2 != 0 && rs_cb_at_is_locally_controlled(owner(s)) {
            rs_cb_at_mp_send_character_attack(owner(s));
        }
        wr::<i32>(s, AI_PATH_STEP, 0);
        0
    }

    unsafe fn goal_do_follow(s: Ai, target_handle: i32) -> i32 {
        count(C_GOAL_DO_FOLLOW);
        let t = lfh(target_handle);
        if t.is_null() {
            return -1;
        }
        if ctype(owner(s)) == 7 && t == cur_character {
            let g = group(s);
            if g.is_null() || rd::<i32>(g, G_LEADER) != handle(cur_character) {
                return 1;
            }
        }
        follow_character(s, t)
    }

    unsafe fn goal_do_travel(s: Ai, p: *mut vector3, lay: i32, _priority: i32, goal_flags: u32) -> i32 {
        count(C_GOAL_DO_TRAVEL);
        let mount = rs_cb_at_get_mount(owner(s));
        if !mount.is_null() {
            let m = ai_of(mount);
            let r = rs_cb_at_path_to(m, pos(mount), layer(mount), p, lay, 0, size(mount), false, true);
            if r == 0 {
                rs_cb_at_set_mode(m, AI_STATE_TRAVELING, AIS_TRAVEL_PATH);
                rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_PATH);
                if game_flags & 2 != 0 && rs_cb_at_is_locally_controlled(owner(s)) {
                    rs_cb_at_mp_send_character_walk(owner(s), (goal_flags >> 4) & 1 != 0);
                }
            }
            return r;
        }
        if ctype(owner(s)) == 7 {
            rs_cb_at_clear_action_anims(owner(s));
        }
        let keep = (!(goal_flags >> 9) & 1) != 0;
        let o = owner(s);
        let r = rs_cb_at_path_to(s, pos(o), layer(o), p, lay, 0, size(o), false, keep);
        if r == 0 {
            rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_PATH);
            if game_flags & 2 != 0 && rs_cb_at_is_locally_controlled(owner(s)) {
                rs_cb_at_mp_send_character_walk(owner(s), (goal_flags >> 4) & 1 != 0);
            }
        }
        r
    }

    fn goal_do_nothing() -> i32 {
        unsafe { count(C_GOAL_DO_NOTHING) };
        -1
    }

    unsafe fn goal_do_approach_party(s: Ai, target_handle: i32) -> i32 {
        count(C_GOAL_DO_APPROACH_PARTY);
        let t = lfh(target_handle);
        if t.is_null() {
            return -1;
        }
        if cflags(owner(s)) & CF_COMBAT_READY == 0 {
            return -1;
        }
        follow_character(s, t)
    }

    unsafe fn goal_do_combat_mode(s: Ai) -> i32 {
        count(C_GOAL_DO_COMBAT_MODE);
        if ctype(owner(s)) == 7 {
            if rs_cb_at_is_combat_e_or_sneak_attack(s) {
                return 1;
            }
            if cflags(owner(s)) & 0x400 != 0 {
                rs_cb_at_add_sneak(s);
                rs_cb_at_process_goals(s);
                return 1;
            }
        } else if rs_cb_at_is_combat_e_or_sneak_attack(s) {
            return 0;
        }
        rs_cb_at_set_6ac(owner(s), 0.0);
        wr::<i32>(s, AI_EMERGE_MOVE, -1);
        set_sflags(s, sflags(s) & 0x7fffffff);
        rs_cb_at_timer_reset(at::<i32>(s, AI_DISABLE_TIMER));
        rs_cb_at_set_mode(s, AI_STATE_COMBAT, AIS_COMBAT_ENTER);
        0
    }

    unsafe fn goal_do_cast_spell(s: Ai, spell: i32) -> i32 {
        count(C_GOAL_DO_CAST_SPELL);
        set_sflags(s, sflags(s) & !0x40000000);
        rs_cb_at_set_mode(s, AI_STATE_CAST_SPELL, AIS_CAST_SPELL);
        wr::<i32>(s, AI_MODE_TARGET, spell);
        wr::<i32>(s, AI_EMERGE_MOVE, -1);
        rs_cb_at_set_6ac(owner(s), 0.0);
        0
    }

    unsafe fn goal_do_cast_at_target(s: Ai, spell: i32, target_handle: i32) -> i32 {
        count(C_GOAL_DO_CAST_AT_TARGET);
        if lfh(target_handle).is_null() {
            return -1;
        }
        wr::<i32>(s, AI_TARGET, target_handle);
        set_sflags(s, sflags(s) & !0x40000000);
        rs_cb_at_set_mode(s, AI_STATE_CAST_SPELL, AIS_CAST_AT_TARGET);
        wr::<i32>(s, AI_MODE_TARGET, spell);
        wr::<i32>(s, AI_EMERGE_MOVE, -1);
        rs_cb_at_set_6ac(owner(s), 0.0);
        0
    }

    unsafe fn goal_do_cast_at_point(s: Ai, spell: i32, p: *mut vector3, lay: i32) -> i32 {
        count(C_GOAL_DO_CAST_AT_POINT);
        wr::<vector3>(s, AI_CAST_POINT, *p);
        wr::<i32>(s, AI_CAST_ARG, lay);
        set_sflags(s, sflags(s) & !0x40000000);
        rs_cb_at_set_mode(s, AI_STATE_CAST_SPELL, AIS_CAST_AT_POINT);
        wr::<i32>(s, AI_MODE_TARGET, spell);
        wr::<i32>(s, AI_EMERGE_MOVE, -1);
        rs_cb_at_set_6ac(owner(s), 0.0);
        0
    }

    unsafe fn goal_do_move_to(s: Ai, p: *mut vector3, lay: i32, walk: bool, path: *mut u8) -> i32 {
        count(C_GOAL_DO_MOVE_TO);
        let o = owner(s);
        if path.is_null() {
            rs_cb_at_path_to(s, pos(o), layer(o), p, lay, 0, size(o), false, true);
        } else {
            rs_cb_at_set_path(s, pos(o), path);
        }
        rs_cb_at_timer_set(at::<i32>(s, AI_PATH_TIMER_B), 1000);
        rs_cb_at_timer_set(at::<i32>(s, AI_PATH_TIMER_A), 1000);
        rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_GOTO);
        let o = owner(s);
        if walk {
            rs_cb_at_set_speed_scale(o, rd::<f32>(o, CH_WALK_SPEED), false);
        } else {
            rs_cb_at_set_speed_scale(o, rd::<f32>(o, CH_RUN_SPEED), false);
        }
        if game_flags & 2 != 0 && rs_cb_at_is_locally_controlled(owner(s)) {
            rs_cb_at_mp_send_character_walk(owner(s), walk);
        }
        0
    }

    unsafe fn goal_do_move_to_timed(s: Ai, p: *mut vector3, lay: i32, arg: f32, walk: bool) {
        count(C_GOAL_DO_MOVE_TO_TIMED);
        wr::<vector3>(s, AI_CAST_POINT, *p);
        wr::<i32>(s, AI_CAST_ARG, lay);
        wr::<f32>(s, AI_WANDER_RADIUS, arg);
        rs_cb_at_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_WANDER);
        let o = owner(s);
        if walk {
            rs_cb_at_set_speed_scale(o, rd::<f32>(o, CH_WALK_SPEED), false);
        } else {
            rs_cb_at_set_speed_scale(o, rd::<f32>(o, CH_RUN_SPEED), false);
        }
        rs_cb_at_timer_set(at::<i32>(s, AI_TIMER40), 0);
    }

    unsafe fn goal_do_hide(s: Ai) {
        count(C_GOAL_DO_HIDE);
        if cflags(owner(s)) & CF_COMBAT_READY == 0 {
            if ctype(owner(s)) == 7 {
                rs_cb_at_combat_mode_set(true);
                return;
            }
            rs_cb_at_set_6ac(owner(s), 0.0);
            rs_cb_at_set_combat_mode_goal(s, true, 999999);
            return;
        }
        if cflags(owner(s)) & 0x400 != 0 {
            rs_cb_at_add_sneak(s);
            return;
        }
        if !rs_cb_at_is_mode(s, AI_STATE_HIDING, -1) {
            set_sflags(s, sflags(s) | 2);
            rs_cb_at_set_mode(s, AI_STATE_HIDING, AIS_ENTER_HIDING);
            if game_flags & 2 != 0 {
                rs_cb_at_mp_send_swi_hide(owner(s));
            }
        }
    }

    unsafe fn goal_do_sneak(s: Ai) {
        count(C_GOAL_DO_SNEAK);
        if cflags(owner(s)) & CF_COMBAT_READY == 0 {
            if ctype(owner(s)) == 7 {
                rs_cb_at_combat_mode_set(true);
                return;
            }
            rs_cb_at_set_6ac(owner(s), 0.0);
            rs_cb_at_set_combat_mode_goal(s, true, 999999);
            return;
        }
        rs_cb_at_timer_invalidate(at::<i32>(s, AI_DISABLE_TIMER));
        if cflags(owner(s)) & 0x400 != 0 {
            rs_cb_at_timer_invalidate(at::<i32>(s, AI_TIMER44));
            rs_cb_at_set_mode(s, AI_STATE_SNEAKING, AIS_LEAVE_SNEAKING);
        } else {
            rs_cb_at_set_mode(s, AI_STATE_SNEAKING, AIS_ENTER_SNEAKING);
        }
        if game_flags & 2 != 0 {
            rs_cb_at_mp_send_swi_sneak(owner(s));
        }
    }

    unsafe fn goal_do_special_attack(s: Ai, target_handle: i32) {
        count(C_GOAL_DO_SPECIAL_ATTACK);
        let t = lfh(target_handle);
        if t.is_null() || cflags(t) & CF_HIDDEN != 0 {
            return;
        }
        if rs_cb_at_distance_between_edges(owner(s), t) > 2.0 {
            return;
        }
        if cflags(owner(s)) & 0x400 != 0 {
            rs_cb_at_add_sneak(s);
            return;
        }
        wr::<i32>(s, AI_TARGET, target_handle);
        set_sflags(s, sflags(s) | 0x10);
        wr::<i32>(s, AI_UNK7C, -1);
        wr::<i32>(owner(s), CH_COMBAT + LC_TARGET, -1);
        rs_cb_at_combat_set_target(owner(s), t);
        rs_cb_at_combat_set_38(owner(s), SKILL_BACKSTAB);
        rs_cb_at_set_mode(s, AI_STATE_COMBAT, AIS_COMBAT_BACKSTAB);
    }

    unsafe fn goal_do_pickup(s: Ai, target_handle: i32) {
        count(C_GOAL_DO_PICKUP);
        rs_cb_at_goal_remove(s, 0);
        let o = rs_cb_at_obj_from_handle(target_handle);
        if !o.is_null() && (rd::<i32>(o, OBJ_TYPE) == 3 || rd::<i32>(o, OBJ_TYPE) == 0xb) {
            if len(sub(v3(o, OBJ_POS), *pos(owner(s)))) <= 2.25 {
                rs_cb_at_item_obj_pickup(o, 1);
            }
        }
    }

    // ---- think helpers ---------------------------------------------------------------------------------------------

    unsafe fn party_follow_think(s: Ai) {
        count(C_PARTY_FOLLOW_THINK);
        let mut g = rs_cb_at_goal_find(s, 1, AI_GOAL_FOLLOW, 0, 0, -1, null_mut(), 0, AI_NO_SPELL);
        if g < 0 && cflags(owner(s)) & CF_COMBAT_READY != 0 {
            g = rs_cb_at_goal_find(s, 1, AI_GOAL_PROTECT, 0, 0, -1, null_mut(), 0, AI_NO_SPELL);
        }
        if g >= 0 {
            let t = lfh(rd::<i32>(s, AI_GOALS + GOAL_SIZE * g as usize + GOAL_TARGET));
            let mut idle = false;
            if ctype(owner(s)) == 7 && t == cur_character {
                let gr = group(s);
                if gr.is_null() || rd::<i32>(gr, G_LEADER) != handle(cur_character) {
                    idle = true;
                }
            } else if ctype(owner(s)) == 4 {
                if t.is_null() {
                    return;
                }
                rs_cb_at_set_speed_scale(owner(s), rd::<f32>(t, CH_SPEED_SCALE), false);
            }
            if !idle {
                if t.is_null() {
                    return;
                }
                if follow_character(s, t) >= 0 {
                    return;
                }
            }
        }
        rs_cb_at_go_idle(s);
    }

    unsafe fn clear_target_and_idle(s: Ai) {
        count(C_CLEAR_TARGET_AND_IDLE);
        wr::<i32>(s, AI_PRIORITY, -1);
        rs_cb_at_go_idle(s);
    }

    /// qsort_cmp_float_field4 (0x4b6a70): the slot field, -1 when smaller, else 1 (never 0).
    unsafe extern "C" fn cmp_slot(a: *const c_void, b: *const c_void) -> i32 {
        if *(a as *const f32).add(1) < *(b as *const f32).add(1) {
            -1
        } else {
            1
        }
    }

    unsafe fn choose_attack_slot(attacker: Ch, target: Ch) -> f32 {
        count(C_CHOOSE_ATTACK_SLOT);
        let mut best: i32 = -1;
        let mut second: i32 = -1;
        let mut best_dot: f32 = -999.9;
        let mut second_dot: f32 = -999.9;
        let tc = center(target);
        let ac = add(v3(attacker, CH_POS), v3(attacker, CH_CENTRE));
        let mut d = sub(ac, tc);
        let mut sd = vector3::default();
        rs_cb_at_normalize_safe(&mut d);
        let ta = ai_of(target);
        for i in 0..5 {
            rs_cb_at_attack_slot_direction(ta, &mut sd, i);
            let dt = dot(sd, d);
            if dt > best_dot {
                second_dot = best_dot;
                second = best;
                best_dot = dt;
                best = i;
            } else if dt > second_dot {
                second_dot = best_dot; // D17005: the binary stores best_dot, not dot
                second = i;
            }
        }
        let _ = second_dot;
        let sign = maths::slot_sign(best, second);
        if best < 0 {
            count(E_CHOOSE_NO_BEST);
        }
        // attack_slot_direction(-1) writes nothing: sd keeps slot 4's direction, as in the C++.
        rs_cb_at_attack_slot_direction(ta, &mut sd, best);
        let s = crate::glue::fabsf((w(sd.z) * w(d.x) - w(sd.x) * w(d.z)) as f32);
        maths::slot_from_asin(asinf(s), sign, best)
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct SlotEntry {
        handle: i32,
        slot: f32,
    }

    unsafe fn party_spread_attackers(_s: Ai) {
        count(C_PARTY_SPREAD_ATTACKERS);
        let timer = addr_of_mut!(rs_ai_think_spread_timer);
        let mut list = [SlotEntry { handle: 0, slot: 0.0 }; 6];
        let mut targets = [0i32; 6];
        if !rs_cb_at_timer_elapsed(timer) && rs_cb_at_timer_valid(timer) {
            return;
        }
        rs_cb_at_timer_set(timer, 2000);
        let g = group(ai_of(cur_character));
        if g.is_null() {
            return;
        }
        let mut nt: usize = 0;
        let mut i: i32 = 0;
        while i < rd::<i32>(g, G_COUNT) {
            let m = lfh(rd::<i32>(g, G_MEMBERS + 4 * i as usize));
            i += 1;
            if m.is_null() {
                continue;
            }
            if rd::<i32>(ai_of(m), AI_SUBMODE) == AIS_COMBAT_SPREAD {
                return;
            }
            if !rs_cb_at_is_attacking(ai_of(m)) {
                continue;
            }
            let mt = rd::<i32>(ai_of(m), AI_TARGET);
            let mut j = 0usize;
            while j < nt {
                if targets[j] == mt {
                    break;
                }
                j += 1;
            }
            if j < nt {
                continue;
            }
            let t = lfh(rd::<i32>(ai_of(m), AI_TARGET));
            if t.is_null() || rd::<i16>(info(t), CI_NUM_TARGET_POINTS) != 0 {
                continue;
            }
            targets[nt] = rd::<i32>(ai_of(m), AI_TARGET);
            nt += 1;
        }
        for k in 0..nt {
            let mut n: usize = 0;
            let mut i: i32 = 0;
            while i < rd::<i32>(g, G_COUNT) {
                let m = lfh(rd::<i32>(g, G_MEMBERS + 4 * i as usize));
                i += 1;
                if m.is_null() || !rs_cb_at_is_attacking(ai_of(m)) || rd::<i32>(ai_of(m), AI_TARGET) != targets[k] {
                    continue;
                }
                list[n].handle = handle(m);
                list[n].slot = choose_attack_slot(m, lfh(rd::<i32>(ai_of(m), AI_TARGET)));
                n += 1;
            }
            if n < 1 {
                continue;
            }
            qsort(list.as_mut_ptr() as *mut c_void, n, 8, cmp_slot);
            let mut found: Option<(f32, usize)> = None;
            if n == 2 {
                if !(list[1].slot - list[0].slot < 0.75) {
                    continue;
                }
                found = Some((list[0].slot + 1.0, 1));
            } else if n > 2 {
                let mut prev = list[n - 1].slot;
                for i in 0..n {
                    let mut gap = list[i].slot - prev;
                    if gap < 0.0 {
                        gap += 5.0;
                    }
                    if gap < 0.75 {
                        let mut gap2 = list[(i + 1) % n].slot - list[i].slot;
                        if gap2 < 0.0 {
                            gap2 += 5.0;
                        }
                        if gap2 >= 2.0 {
                            found = Some((list[i].slot + 1.0, i));
                            break;
                        }
                        if gap2 >= 1.5 {
                            found = Some((list[i].slot + 0.75, i));
                            break;
                        }
                        let j = if i >= 1 { i - 1 } else { i + n - 1 };
                        let jj = if i >= 2 { i - 2 } else { i + n - 2 };
                        gap2 = list[j].slot - list[jj].slot;
                        if gap2 < 0.0 {
                            gap2 += 5.0;
                        }
                        if gap2 >= 2.0 {
                            found = Some((list[j].slot - 1.0, j));
                            break;
                        }
                        if gap2 >= 1.5 {
                            found = Some((list[j].slot - 0.75, j));
                            break;
                        }
                    }
                    prev = list[i].slot;
                }
            }
            let (mut slot, pick) = match found {
                Some(f) => f,
                None => continue,
            };
            // move:
            let mut sd = vector3::default(); // the C++'s sd starts at zero too in the Rust builds (see the top)
            if slot < 0.0 {
                slot += 5.0;
            }
            let s0 = floor_i32(slot);
            let mut s1 = s0.wrapping_add(1);
            if s1 == 5 {
                s1 = 0;
            }
            let frac = slot - s0 as f32;
            let m = lfh(list[pick].handle);
            if m.is_null() {
                continue;
            }
            let t = lfh(rd::<i32>(ai_of(m), AI_TARGET));
            if t.is_null() {
                continue;
            }
            if !(0..5).contains(&s0) || !(0..5).contains(&s1) {
                count(E_SPREAD_SLOT_OUT_OF_RANGE);
            }
            rs_cb_at_attack_slot_direction(ai_of(t), &mut sd, s0);
            let mut dir = scale(sd, 1.0 - frac);
            rs_cb_at_attack_slot_direction(ai_of(t), &mut sd, s1);
            dir = add(dir, scale(sd, frac));
            rs_cb_at_normalize_safe(&mut dir);
            let rt = rs_cb_at_size_radius(t);
            let rm = rs_cb_at_size_radius(m);
            let r = ((w(rt) + w(rm) + w(rd::<f32>(ai_of(m), AI_ATTACK_RANGE))) * w(0.66f32)) as f32;
            let mut dest = add(center(t), scale(dir, r));
            if !rs_cb_at_pf_point_is_navigable(&dest, size(m), layer(m)) {
                continue;
            }
            if rs_cb_at_path_find_new(ai_of(m), pos(m), layer(m), &mut dest, layer(m), size(m), 0.0).is_null() {
                continue;
            }
            rs_cb_at_set_mode(ai_of(m), AI_STATE_COMBAT, AIS_COMBAT_SPREAD);
        }
    }

    unsafe fn think_party_update(s: Ai) {
        count(C_THINK_PARTY_UPDATE);
        // profile_label: empty (vsdk/os/profile.h).
        if ctype(owner(s)) == 4 || ctype(owner(s)) == 1 {
            return;
        }
        let g = group(s);
        if !g.is_null() && rd::<i32>(g, G_LEADER) == handle(owner(s)) {
            group_assign_formation(s);
        }
        for i in 0..5usize {
            let a = lfh(rd::<i32>(s, AI_ATTACKERS + 8 * i));
            if !a.is_null()
                && rs_cb_at_distance(pos(a), pos(owner(s))) > 2.5
                && (!rs_cb_at_is_combat_sub16(ai_of(a)) || rd::<i32>(ai_of(a), AI_TARGET) != handle(owner(s)))
            {
                wr::<i32>(s, AI_ATTACKERS + 8 * i, -1);
            }
        }
        for i in 0..8usize {
            let a = lfh(rd::<i32>(s, AI_ATTACK_POINT_USERS + 4 * i));
            if !a.is_null()
                && (rd::<i32>(ai_of(a), AI_TARGET) != handle(owner(s)) || rd::<i32>(ai_of(a), AI_UNK7C) != i as i32)
            {
                wr::<i32>(s, AI_ATTACK_POINT_USERS + 4 * i, -1);
            }
        }
        let mut c = rd::<Ch>(list_head(), CH_LIVE_NEXT);
        while c != list_head() {
            if c != owner(s) {
                let hit_timer = at::<i32>(c, CH_COMBAT + LC_TIMER);
                if rs_cb_at_timer_elapsed(hit_timer) && rs_cb_at_timer_elapsed_time(hit_timer) < 200 {
                    let mut d = sub(*pos(owner(s)), *pos(c));
                    if rs_cb_at_normalize_length(&mut d) < 3.2 && dot(d, v3(c, CH_FVEC)) < -0.5 {
                        if dot(d, v3(c, CH_RVEC)) > 0.0 {
                            d = add(*pos(owner(s)), scale(v3(c, CH_RVEC), 2.5));
                        } else {
                            d = sub(*pos(owner(s)), scale(v3(c, CH_RVEC), 2.5));
                        }
                        let o = owner(s);
                        rs_cb_at_ai_add_goal9(o, &mut d, layer(o), 5000, true);
                        rs_cb_at_process_goals(ai_of(owner(s)));
                    }
                }
                if rs_cb_at_distance(pos(c), pos(owner(s))) <= 2.5 {
                    rs_cb_at_claim_attack_slot(s, owner(s), c, 0, -1);
                    rs_cb_at_claim_attack_slot(ai_of(c), c, owner(s), 0, -1);
                }
            }
            c = rd::<Ch>(c, CH_LIVE_NEXT);
        }
        if ctype(owner(s)) == 7 {
            party_spread_attackers(s);
            if owner(s) == cur_character {
                let g = rs_cb_at_goal_find(s, 1, AI_GOAL_FOLLOW, 0, 0, -1, null_mut(), 0, AI_NO_SPELL);
                rs_cb_at_goal_remove(s, g);
            } else {
                rs_cb_at_goal_add(s, AI_GOAL_FOLLOW, 500, 1, rs_cb_at_party_leader_handle(), null_mut(), 0, AI_NO_SPELL, 0.0);
            }
            if game_flags & 0x1000 == 0
                && cflags(owner(s)) & CF_SUMMON != 0
                && (game_flags & 2 == 0 || rs_cb_at_player_owner_is_local(handle(owner(s))))
            {
                let mut i: i32 = 0;
                while i < rd::<i32>(group(s), G_COUNT) {
                    let m = lfh(rd::<i32>(group(s), G_MEMBERS + 4 * i as usize));
                    if rd::<i32>(info(m), CI_SPECIES) == 0 && rs_cb_at_distance_between_edges(owner(s), m) > 50.0 {
                        if game_flags & 2 != 0 {
                            rs_cb_at_mp_send_summon_quick(handle(owner(s)));
                        }
                        rs_cb_at_summon_dismiss(handle(owner(s)));
                        break;
                    }
                    i += 1;
                }
            }
        }
        if sflags(s) & AI_FLAG_PLAYER_CONTROL == 0 && group(s).is_null() {
            pick_attack_target(s, 2);
        }
    }

    fn think_idle() {
        unsafe { count(C_THINK_IDLE) };
    }
    fn think_travel_wait() {
        unsafe { count(C_THINK_TRAVEL_WAIT) };
    }
    fn think_travel_escort() {
        unsafe { count(C_THINK_TRAVEL_ESCORT) };
    }
    fn think_combat() {
        unsafe { count(C_THINK_COMBAT) };
    }

    unsafe fn think(s: Ai) {
        count(C_THINK);
        // profile_label: empty (vsdk/os/profile.h).
        let mut t_party: i32 = 0;
        let mut t_goals: i32 = 0;
        if cflags(owner(s)) & 0xa != 0 {
            return;
        }
        let timer3c = at::<i32>(s, AI_TIMER3C);
        if !rs_cb_at_timer_elapsed(timer3c) {
            return;
        }
        set_sflags(s, sflags(s) & !0x8000000);
        let t0 = rs_cb_at_timer_get(1000000);
        if ctype(owner(s)) == 7 {
            if rs_cb_at_is_following_leader(s) {
                rs_cb_at_timer_set(timer3c, 500);
            } else {
                rs_cb_at_timer_set_random(timer3c, 50, 100);
            }
        } else if rd::<i32>(s, AI_MODE) == AI_STATE_COMBAT {
            rs_cb_at_timer_set(timer3c, 50);
        } else {
            rs_cb_at_timer_set_random(timer3c, 250, 500);
        }
        if !rs_cb_at_mp_is_client() || rs_cb_at_is_locally_controlled(owner(s)) {
            t_party = rs_cb_at_timer_get(1000000);
            think_party_update(s);
            rs_cb_at_process_goals(s);
            t_goals = rs_cb_at_timer_get(1000000);
        }
        match rd::<i32>(s, AI_MODE) {
            AI_STATE_IDLE => think_idle(),
            AI_STATE_TRAVELING => {
                let sub = rd::<i32>(s, AI_SUBMODE);
                if sub == AIS_TRAVEL_PATH {
                    think_travel_wait();
                } else if sub == AIS_TRAVEL_FOLLOW || sub == AIS_TRAVEL_WAIT || sub == AIS_TRAVEL_FOLLOW_SLOW {
                    party_follow_think(s);
                } else if sub == AIS_TRAVEL_GOTO || sub == AIS_TRAVEL_ESCORT {
                    think_travel_escort();
                } else if sub == AIS_TRAVEL_ASIDE {
                    clear_target_and_idle(s);
                }
            }
            AI_STATE_COMBAT => think_combat(),
            _ => {}
        }
        let t1 = rs_cb_at_timer_get(1000000);
        rs_cb_at_prof_think(
            t1.wrapping_sub(t0),
            t_goals.wrapping_sub(t_party),
            handle(owner(s)) == world_mouse_target_handle,
        );
    }

    // ---- The exports -----------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_group_assign_formation(s: Ai) {
        group_assign_formation(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_formation_slot_position(s: Ai, out: *mut vector3, base: *const vector3, dir: *const vector3, slot: i32) {
        formation_slot_position(s, out, base, dir, slot)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_score_target(q: *mut u8, boss_list: bool) {
        score_target(q, boss_list)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_retaliate_on_hit(s: Ai, attacker: i32) {
        retaliate_on_hit(s, attacker)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_pick_attack_target(s: Ai, max_attackers: i32) {
        pick_attack_target(s, max_attackers)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_follow_repath(s: Ai, me: Ch, target: Ch) -> i32 {
        follow_repath(s, me, target)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_follow_character(s: Ai, t: Ch) -> i32 {
        follow_character(s, t)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_attack(s: Ai, target_handle: i32, goal_flags: u32) -> i32 {
        goal_do_attack(s, target_handle, goal_flags)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_follow(s: Ai, target_handle: i32) -> i32 {
        goal_do_follow(s, target_handle)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_travel(s: Ai, p: *mut vector3, lay: i32, priority: i32, goal_flags: u32) -> i32 {
        goal_do_travel(s, p, lay, priority, goal_flags)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_nothing(_s: Ai) -> i32 {
        goal_do_nothing()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_approach_party(s: Ai, target_handle: i32) -> i32 {
        goal_do_approach_party(s, target_handle)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_combat_mode(s: Ai) -> i32 {
        goal_do_combat_mode(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_cast_spell(s: Ai, spell: i32) -> i32 {
        goal_do_cast_spell(s, spell)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_cast_at_target(s: Ai, spell: i32, target_handle: i32) -> i32 {
        goal_do_cast_at_target(s, spell, target_handle)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_cast_at_point(s: Ai, spell: i32, p: *mut vector3, lay: i32) -> i32 {
        goal_do_cast_at_point(s, spell, p, lay)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_move_to(s: Ai, p: *mut vector3, lay: i32, walk: bool, path: *mut u8) -> i32 {
        goal_do_move_to(s, p, lay, walk, path)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_move_to_timed(s: Ai, p: *mut vector3, lay: i32, arg: f32, walk: bool) {
        goal_do_move_to_timed(s, p, lay, arg, walk)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_hide(s: Ai) {
        goal_do_hide(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_sneak(s: Ai) {
        goal_do_sneak(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_special_attack(s: Ai, target_handle: i32) {
        goal_do_special_attack(s, target_handle)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_goal_do_pickup(s: Ai, target_handle: i32) {
        goal_do_pickup(s, target_handle)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_follow_think(s: Ai) {
        party_follow_think(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_clear_target_and_idle(s: Ai) {
        clear_target_and_idle(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_choose_attack_slot(attacker: Ch, target: Ch) -> f32 {
        choose_attack_slot(attacker, target)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_spread_attackers(s: Ai) {
        party_spread_attackers(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_think_party_update(s: Ai) {
        think_party_update(s)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_think_idle(_s: Ai) {
        think_idle()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_think_travel_wait(_s: Ai) {
        think_travel_wait()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_think_travel_escort(_s: Ai) {
        think_travel_escort()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_think_combat(_s: Ai) {
        think_combat()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_think(s: Ai) {
        think(s)
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn slot_table() {
        assert_eq!(slot_offsets(1), (-2.0, -2.0));
        assert_eq!(slot_offsets(5), (-4.0, -4.0));
        assert_eq!(slot_offsets(0), (0.0, 0.0));
        assert_eq!(slot_offsets(6), (0.0, 0.0));
        assert_eq!(slot_offsets(-1), (0.0, 0.0));
    }

    #[test]
    fn slot_tail() {
        assert_eq!(slot_sign(1, 2), 1);
        assert_eq!(slot_sign(2, 1), -1);
        assert_eq!(slot_sign(0, -1), -1);
        // r < 0 wraps by 5
        assert_eq!(slot_from_asin(1.0, -1, 0), (1.0f64 * 0.7957747f32 as f64 * -1.0) as f32 + 5.0);
        assert_eq!(slot_from_asin(0.0, 1, 3), 3.0);
        assert_eq!(TEAM_ATTACK_PRIORITY[3][0], 100);
        assert_eq!(TEAM_ATTACK_PRIORITY[0][2], 80);
    }
}
