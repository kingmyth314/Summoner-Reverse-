//! Round 3 of the parallel Rust port (2026-12-14): the AI combat unit of Sum.exe (game/unnamed_ai_combat_0x4bce60.cpp,
//! 0x4bce60-0x4c0245): the approaches (random offset, attack points, attack slots), the combat decision
//! combat_approach, the ready stance, the melee / ranged / close strikes, the spell choice of casters and healers,
//! and the dispatcher ai_state::mode_combat_frame. Notes: src/rust/notes/ai_combat.md.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD). Float expressions of more than one operation
//! are evaluated in f64 and rounded where the C++ rounds (stores, float arguments, casts, returns), as read in the
//! clang x64 assembly of the unit (2026-12-14; the notes' "Floats"):
//! - compared unrounded in f64: `dist < attack_range + 0.2f` (within_attack_radius), `attack_radius + 0.2f > dist`
//!   (combat_approach);
//! - one f64 expression, rounded once: approach_attack_slot's reach and `ms` (`min(best * 0.3, 2.5) * 1000`, then
//!   cvttsd2si), the spell-score formula of rate_spell_targets (`score * weight - cost / ap * 5`, the AP converted
//!   to double, the division unrounded), `weight += r * 5.0f`, consider_poison's `total += hp / (float)max`,
//!   consider_life_drain's `total += 1.0f / (_unk690 + 1.0f) * 0.5f`, the recovery scaling
//!   `(1.0f - (float)((float)rem / (double)(rec * 1000))) * r`, ai_score_support_targets' `50 - frac * 100`;
//! - the vector operators round each component; `vector3::len` is `(float)sqrt(double sum)`; the stance blend is
//!   `(float)cos(t * pi)` of the rounded `t` (the CRT's double `cos`), then `(s + 1) * 0.5` rounded.
//!
//! All data stays C++'s (the characters, the AI states, the groups, the spell table and timers, ai_combat_aim_point).
//! Character, ai_state, char_info, ai_group, boss_target, ai_spell_choice, spell_info, ai_path, move_info and
//! mp_player are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/ai_combat_rust.h). Every call out of the unit goes through an `extern "C"` shim
//! `rs_cb_ac_*` (src/decomp/modern/rust_ai_combat.cpp); calls between the unit's own functions are plain Rust calls
//! of the exports (so they count). The ai_state members take the ai_state as `self_`.
//!
//! `cargo test` builds only the arithmetic in `maths` and its tests: the game part refers to C++ globals and shims
//! that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    /// approach_attack_slot's slot between two slots two steps apart (the jump table at 0x4bd9ac): sums 2, 4 and 6
    /// give the half, 3 gives 4, 5 gives 0, any other sum -1.
    #[inline]
    pub fn mid_slot(sum: i32) -> i32 {
        match sum {
            2 | 4 | 6 => sum / 2,
            3 => 4,
            5 => 0,
            _ => -1,
        }
    }

    /// The slot difference wrapped into -2..2 (approach_attack_slot): -3 or less gets +5, 3 or more -5.
    #[inline]
    pub fn wrap_diff(diff: i32) -> i32 {
        if diff <= -3 {
            diff + 5
        } else if diff >= 3 {
            diff - 5
        } else {
            diff
        }
    }

    /// The claim time of a slot approach: `(int)((best * 0.3f < 2.5f ? best * 0.3f : 2.5f) * 1000.0f)` in f64,
    /// truncated as cvttsd2si (out of range and NaN give i32::MIN).
    #[inline]
    pub fn slot_claim_ms(best: f32) -> i32 {
        let p = best as f64 * 0.3f32 as f64;
        let m = if p < 2.5 { p } else { 2.5 };
        crate::glue::cvtt(m * 1000.0)
    }

    /// The spell-recovery scaling of the consider functions: `(1.0f - (float)((float)rem / (double)(rec * 1000))) *
    /// r`, rounded to float.
    #[inline]
    pub fn recovery_scale(r: f32, rem: i32, rec: i16) -> f32 {
        let q = ((rem as f32) as f64 / ((rec as i32).wrapping_mul(1000)) as f64) as f32;
        ((1.0 - q as f64) * r as f64) as f32
    }

    /// rate_spell_targets' score: `score * weight - cost / (float)ap * 5.0f` in f64 (the AP converted straight to
    /// double), with `score = (value - 1) * intelligence + 1` (rounded) when value > 0.1, else 0.
    #[inline]
    pub fn spell_score(value: f32, intelligence: f32, weight: f32, cost: f32, ap: i16) -> f64 {
        let mut score = 0.0f32;
        if value > 0.1 {
            score = ((value as f64 - 1.0) * intelligence as f64 + 1.0) as f32;
        }
        score as f64 * weight as f64 - cost as f64 / ap as f64 * 5.0
    }

    /// The ready-stance blend: `((float)cos(t * 3.1415927f) + 1.0f) * 0.5f`, rounded; `cos` is passed in (the CRT's).
    #[inline]
    pub fn stance_blend(t: f32, cos: impl Fn(f64) -> f64) -> f32 {
        let c = cos(t as f64 * 3.1415927f32 as f64) as f32;
        ((c as f64 + 1.0) * 0.5) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn mid_slots() {
        // For slots 0..4 two steps apart (after the wrap) the sum is always 2..6.
        for s in 0..5 {
            for g in 0..5 {
                if wrap_diff(g - s).abs() == 2 {
                    assert!(mid_slot(s + g) >= 0, "{} {}", s, g);
                }
            }
        }
        assert_eq!(mid_slot(3), 4);
        assert_eq!(mid_slot(5), 0);
        assert_eq!(mid_slot(4), 2);
        assert_eq!(mid_slot(7), -1);
    }

    #[test]
    fn claim_ms() {
        assert_eq!(slot_claim_ms(1.0), 300);
        assert_eq!(slot_claim_ms(100.0), 2500);
        assert_eq!(slot_claim_ms(f32::NAN), 2500); // NaN < 2.5 is false: the 2.5 branch, as minsd
    }

    #[test]
    fn recovery() {
        assert_eq!(recovery_scale(1.0, 500, 1), 0.5);
        assert_eq!(recovery_scale(0.5, 0, 2), 0.5);
    }

    #[test]
    fn score() {
        assert_eq!(spell_score(0.05, 1.0, 10.0, 0.0, 1), 0.0);
        assert_eq!(spell_score(1.0, 0.5, 10.0, 2.0, 4), 10.0 - 2.5);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use crate::glue::{fabsf, sqrt_f64};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's names follow it) -------------------------------------------------

    pub const C_WITHIN_ATTACK_RADIUS: usize = 0;
    pub const C_APPROACH_RANDOM_OFFSET: usize = 1;
    pub const C_APPROACH_TARGET_POINT: usize = 2;
    pub const C_APPROACH_ATTACK_SLOT: usize = 3;
    pub const C_COMBAT_START_APPROACH: usize = 4;
    pub const C_COMBAT_APPROACH: usize = 5;
    pub const C_TOGGLE_READY_STANCE: usize = 6;
    pub const C_CHASE_TARGET: usize = 7;
    pub const C_COMBAT_CLOSE_IN: usize = 8;
    pub const C_COMBAT_FACE_TARGET: usize = 9;
    pub const C_COMBAT_MELEE_ATTACK: usize = 10;
    pub const C_COMBAT_RANGED_ATTACK: usize = 11;
    pub const C_COMBAT_FOLLOW_AND_STRIKE: usize = 12;
    pub const C_COMBAT_CLOSE_STRIKE: usize = 13;
    pub const C_SCORE_SUPPORT_TARGETS: usize = 14;
    pub const C_CHOOSE_SUPPORT_SPELL: usize = 15;
    pub const C_RATE_SPELL_TARGETS: usize = 16;
    pub const C_CONSIDER_BLIND_OR_SILENCE: usize = 17;
    pub const C_CONSIDER_AREA_SPELL: usize = 18;
    pub const C_CONSIDER_POWER_LEECH: usize = 19;
    pub const C_CONSIDER_DEATH: usize = 20;
    pub const C_CONSIDER_POISON: usize = 21;
    pub const C_CONSIDER_JADE_BEAM: usize = 22;
    pub const C_CONSIDER_LIFE_DRAIN: usize = 23;
    pub const C_CHOOSE_OFFENSIVE_SPELL: usize = 24;
    pub const C_COMBAT_CAST_FRAME: usize = 25;
    pub const C_ALERT_GUARDS: usize = 26;
    pub const C_MODE_COMBAT_FRAME: usize = 27;
    /// Event: approach_target_point without a free attack point wrote attack_point_users[-1] (the fifth attacker
    /// slot's timer), as the C++ does.
    pub const E_POINT_MINUS1: usize = 28;
    /// Event: combat_cast_frame's healer list had 10 enemies, none of them the owner, and the owner went into an 11th
    /// record (one past the C++'s array; see the notes' "Undefined behaviour").
    pub const E_HEALER_OVERRUN: usize = 29;
    pub const C_COUNT: usize = 30;

    rs_counters!(rs_ai_combat_counters, AiCombatCounters, C_COUNT);

    // ---- The C++ layouts (64-bit; static_asserts in engine/rust/ai_combat_rust.h) ---------------------------------

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    const _: () = assert!(core::mem::size_of::<vector3>() == 12);

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector2 {
        pub x: f32,
        pub y: f32,
    }

    /// boss_target (0x18 bytes in the 64-bit build).
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct boss_target {
        pub character: *mut u8,
        pub dist: f32,
        pub score: f32,
        pub flags: u32,
        pub _pad: u32,
    }
    const _: () = assert!(core::mem::size_of::<boss_target>() == 0x18);
    const _: () = assert!(core::mem::offset_of!(boss_target, dist) == 8);
    const _: () = assert!(core::mem::offset_of!(boss_target, score) == 0xc);
    const _: () = assert!(core::mem::offset_of!(boss_target, flags) == 0x10);
    const BT_ZERO: boss_target = boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0, _pad: 0 };

    /// ai_spell_choice (8 bytes).
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct ai_spell_choice {
        pub spell: i32,
        pub score: f32,
    }
    const _: () = assert!(core::mem::size_of::<ai_spell_choice>() == 8);

    type Ch = *mut u8; // Character
    type Ai = *mut u8; // ai_state

    // Character
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_ANIM_STAND: usize = 0x610;
    const CH_ANIM_READY: usize = 0x61c;
    const CH_HP: usize = 0x65c;
    const CH_AP: usize = 0x662; // short
    const CH_LEVEL: usize = 0x664; // short
    const CH_LAYER: usize = 0x6f0;
    const CH_UNK690: usize = 0x6f4; // short
    const CH_STANCE_BLEND: usize = 0x6f8;
    const CH_FORWARD_SPEED: usize = 0x6fc;
    const CH_INFO: usize = 0x788;
    const CH_PROP_TAG: usize = 0x790;
    const CH_DEFAULT_PROP_TAG: usize = 0x794;
    // ai_state
    const AI_SUBMODE: usize = 4;
    const AI_COMBAT_STYLE: usize = 0x18;
    const AI_TIMER: usize = 0x1c;
    const AI_APPROACH_POS: usize = 0x20;
    const AI_APPROACH_LAYER: usize = 0x2c;
    const AI_TIMER30: usize = 0x30;
    const AI_ATTACK_RANGE: usize = 0x34;
    const AI_PRIORITY: usize = 0x38;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TARGET: usize = 0x68;
    const AI_PREV_TARGET: usize = 0x6c;
    const AI_UNK7C: usize = 0x84;
    const AI_MODE_TARGET: usize = 0x8c;
    const AI_UNK88: usize = 0x90;
    const AI_EMERGE_MOVE: usize = 0x1b4;
    const AI_DISABLE_TIMER: usize = 0x1c0;
    const AI_GROUP: usize = 0x1c8;
    const AI_ATTACKERS: usize = 0x1d4; // 5 x { handle, GameTimer }
    const AI_ATTACK_POINT_USERS: usize = 0x1fc;
    const AI_PATH: usize = 0x238;
    // char_info
    const CI_SPECIES: usize = 0x20;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const CI_SIZE: usize = 0xe4;
    const CI_NUM_TARGET_POINTS: usize = 0x220; // short
    const CI_TARGET_POINTS: usize = 0x222; // short[8]
    const CI_FOV_RANGE: usize = 0x2c0;
    const CI_INTELLIGENCE: usize = 0x2dc;
    // ai_group
    const G_COUNT: usize = 0;
    const G_MEMBERS: usize = 4;
    const G_NUM_ENEMIES: usize = 0x1c;
    const G_ENEMIES: usize = 0x20;
    // spell_info
    const SP_COST: usize = 0x7c;
    const SP_RECOVERY: usize = 0x90; // short
    const SP_DISTANCE: usize = 0x98;
    // ai_path, move_info, mp_player
    const PATH_POS: usize = 0;
    const PATH_DIR: usize = 0x10;
    const PATH_FLAGS: usize = 0x20;
    const MOVE_ID: usize = 0x1c;
    const MP_FLAGS: usize = 0x18;

    // Constants of the unit.
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_MOUNT_TRAVEL: i32 = 11;
    const AIS_TRANSITION: i32 = 0x0e;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_RANGED_COMBAT: i32 = 0x10;
    const AIS_BACKSTAB: i32 = 0x11;
    const AIS_CHOOSE_SPELL: i32 = 0x15;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_GET_FAR: i32 = 0x17;
    const AIS_22: i32 = 0x22;
    const AIS_CHARGE: i32 = 0x3f;
    const CHAR_TYPE_PARTY: i32 = 7;
    const CHAR_TYPE_BOSS: i32 = 9;
    const AI_GOAL_ATTACK: i32 = 1;
    const AI_GOAL_CAST_SPELL: i32 = 3;
    const AI_GOAL_CAST_TARGETED: i32 = 4;
    const AI_GOAL_PROTECT: i32 = 8;
    const AI_NO_SPELL: i32 = 0x6c;
    const GF_MULTIPLAYER: i32 = 0x2;
    const GF_CUTSCENE: i32 = 0x20;
    const CF_COMBAT_READY: u32 = 0x1;
    const CF_SUMMONLIKE: u32 = 0x2;
    const CF_HIDDEN: u32 = 0x8;
    const SPECIES_TIGER_RIDER: i32 = 0x57;
    const SPECIES_TITUS: i32 = 0xc1;
    const SPECIES_POISON_ELEMENTAL: i32 = 0xca;
    const SPECIES_JADE_GOLEM: i32 = 0x09;
    const SPECIES_LIFE_DRAINER: i32 = 0xb9;
    const STATUS_BLIND: i32 = 0;
    const STATUS_SILENCE: i32 = 1;
    const STATUS_CURSE: i32 = 3;
    const STATUS_SLEEP: i32 = 9;
    const STATUS_PARALYZE: i32 = 10;
    const STATUS_POISON: i32 = 11;
    const STATUS_CRIPPLE: i32 = 12;
    const STATUS_SLOW: i32 = 13;
    const STATUS_ICE_COFFIN: i32 = 16;
    const SPELL_HEAL: i32 = 0x00;
    const SPELL_CURE: i32 = 0x01;
    const SPELL_VITALIZE: i32 = 0x04;
    const SPELL_POISON: i32 = 0x06;
    const SPELL_BLIND: i32 = 0x07;
    const SPELL_SILENCE: i32 = 0x08;
    const SPELL_DEATH: i32 = 0x0c;
    const SPELL_LIFE_DRAIN: i32 = 0x0d;
    const SPELL_LIGHTNING: i32 = 0x0f;
    const SPELL_POWER_LEECH: i32 = 0x11;
    const SPELL_JADE_BEAM: i32 = 0x18;
    const SPELL_FIRE_ARROW: i32 = 0x19;
    const SPELL_FIREBALL: i32 = 0x1a;
    const SPELL_METEOR_STORM: i32 = 0x1c;
    const SPELL_INFERNO: i32 = 0x1e;
    const SPELL_ICICLE: i32 = 0x20;
    const SPELL_ICY_SLEEP: i32 = 0x21;
    const SPELL_FREEZE: i32 = 0x22;
    const SPELL_ICE_COFFIN: i32 = 0x24;
    const SPELL_BLUE_IMP_SLEEP: i32 = 0x25;
    const AIT_HURT: u32 = 0x001;
    const AIT_CURABLE: u32 = 0x002;
    const AIT_BLIND_OK: u32 = 0x010;
    const AIT_SILENCE_OK: u32 = 0x020;
    const AIT_ASLEEP: u32 = 0x040;
    const AIT_ICE_COFFIN: u32 = 0x080;
    const AIT_PARALYZED: u32 = 0x100;
    const AIT_BLIND: u32 = 0x200;
    const AIT_SILENCED: u32 = 0x400;
    const AIT_POISONED: u32 = 0x800;

    // ---- The C++ globals (plain names) and the shims (modern/rust_ai_combat.cpp) ----------------------------------

    extern "C" {
        static mut game_flags: i32;
        static mut cur_character: Ch;
        static mut mp_local_player: *mut u8;
        static mut living_list: u8; // a Character sentinel: only its address and live_next are used
        static mut ai_move_flags: u32;
        static mut ai_follow_target: Ch;
        static mut world_mouse_target_handle: i32;
        static mut ai_combat_aim_point: vector3;

        fn cos(x: f64) -> f64;

        // Character
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_distance_between_edges")] fn rs_cb_ac_edges(c: Ch, o: Ch, a: bool, b: i32) -> f32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_get_mount")] fn rs_cb_ac_get_mount(c: Ch) -> Ch;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_size_radius")] fn rs_cb_ac_size_radius(c: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_get_attack_range")] fn rs_cb_ac_get_attack_range(c: Ch, out: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_records_get_team")] fn rs_cb_ac_get_team(c: Ch) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_harm_has_status")] fn rs_cb_ac_has_status(c: Ch, id: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_harm_status_active")] fn rs_cb_ac_status_active(c: Ch, id: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_ac_get_max_stat(c: Ch, s: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_harm_can_cast_spell")] fn rs_cb_ac_can_cast_spell(c: Ch, spell: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_harm_is_badly_hurt")] fn rs_cb_ac_is_badly_hurt(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_find_move")] fn rs_cb_ac_find_move(c: Ch, cat: i32, id: i32) -> *mut u8;
        fn rs_cb_ac_play_move(c: Ch, m: *mut u8, speed: f32, keep: bool, clear: bool, held: bool) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_move_finished")] fn rs_cb_ac_move_finished(c: Ch, m: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_move_trigger_fired")] fn rs_cb_ac_move_trigger_fired(c: Ch, trigger: i32, latch: bool) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_get_current_move")] fn rs_cb_ac_get_current_move(c: Ch) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_move_progress")] fn rs_cb_ac_move_progress(c: Ch, m: i32) -> f32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_set_6ac")] fn rs_cb_ac_set_6ac(c: Ch, v: f32);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_is_moving")] fn rs_cb_ac_is_moving(c: Ch) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_motion_is_rider")] fn rs_cb_ac_is_rider(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_char_harm_get_resistance")] fn rs_cb_ac_get_resistance(c: Ch, t: i32) -> f32;
        fn rs_cb_ac_combat_is_busy(c: Ch) -> bool;
        fn rs_cb_ac_combat_update(c: Ch, m: i32) -> bool;
        fn rs_cb_ac_attack_rating(c: Ch) -> f32;
        fn rs_cb_ac_sum_root_velocity(c: Ch, out: *mut vector3);
        fn rs_cb_ac_bone_world(c: Ch, bone: i32, out_orient: *mut f32, out_pos: *mut vector3);
        // ai_state
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_set_mode")] fn rs_cb_ac_set_mode(s: Ai, m: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_go_idle")] fn rs_cb_ac_go_idle(s: Ai);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_goals_doors_goal_find")] fn rs_cb_ac_goal_find(s: Ai, mask: i32, ty: i32, a: i32, b: i32, c: i32, d: *mut vector3, e: i32, f: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_goals_doors_goal_remove")] fn rs_cb_ac_goal_remove(s: Ai, slot: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_get_combat_style")] fn rs_cb_ac_get_combat_style(s: Ai) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_count_engaged_attackers")] fn rs_cb_ac_count_engaged_attackers(s: Ai, ignore_goals: bool) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_late_bosses_predict_owner_position")] fn rs_cb_ac_predict_owner_position(s: Ai, out: *mut vector3, dt: f32);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_attack_slot_direction")] fn rs_cb_ac_attack_slot_direction(s: Ai, out: *mut vector3, slot: i32);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_pick_attack_slot")] fn rs_cb_ac_pick_attack_slot(s: Ai, attacker: Ch) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_claim_attack_slot")] fn rs_cb_ac_claim_attack_slot(s: Ai, me: Ch, attacker: Ch, ms: i32, slot: i32);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_path_find_new")] fn rs_cb_ac_path_find_new(s: Ai, from: *mut vector3, fl: i32, to: *mut vector3, tl: i32, size: i32, bias: f32) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_am_follow_path")] fn rs_cb_ac_follow_path(s: Ai, speed: f32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_am_turn_towards")] fn rs_cb_ac_turn_towards(s: Ai, p: *mut vector3, boss_rate: bool) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_is_disabled_any")] fn rs_cb_ac_is_disabled_any(s: Ai) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_go_mount_idle")] fn rs_cb_ac_go_mount_idle(s: Ai);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_boss_get_move_range")] fn rs_cb_ac_boss_get_move_range(s: Ai, min: *mut f32, max: *mut f32);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_boss_get_attack_move_id")] fn rs_cb_ac_boss_get_attack_move_id(s: Ai) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_add_attack")] fn rs_cb_ac_add_attack(s: Ai, t: Ch, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_is_mode")] fn rs_cb_ac_is_mode(s: Ai, m: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_goals_doors_process_goals")] fn rs_cb_ac_process_goals(s: Ai);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_goal_do_cast_at_target")] fn rs_cb_ac_goal_do_cast_at_target(s: Ai, spell: i32, target: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_is_attacking")] fn rs_cb_ac_is_attacking(s: Ai) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_count_attackers")] fn rs_cb_ac_count_attackers(s: Ai) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_add_cast_spell")] fn rs_cb_ac_add_cast_spell(s: Ai, spell: i32, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_add_cast_at_target")] fn rs_cb_ac_add_cast_at_target(s: Ai, spell: i32, t: Ch, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_retaliate_on_hit")] fn rs_cb_ac_retaliate_on_hit(s: Ai, attacker: i32);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_boss_ai_frame")] fn rs_cb_ac_boss_ai_frame(s: Ai);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_goals_doors_goals_remove_type1")] fn rs_cb_ac_goals_remove_type1(s: Ai);
        // GameTimer (a 4-byte object inside the records, or spell_global_timers[])
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_ac_timer_set(t: *mut u8, ms: i32);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_ac_timer_elapsed(t: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_mem_time_gt_valid")] fn rs_cb_ac_timer_valid(t: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_cb_ac_timer_elapsed_time(t: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_mem_time_gt_GetRemainingTime")] fn rs_cb_ac_timer_remaining(t: *mut u8) -> i32;
        fn rs_cb_ac_spell_timer(spell: i32) -> *mut u8;
        fn rs_cb_ac_spell(spell: i32) -> *mut u8;
        // free functions
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_goals_doors_character_is_locally_controlled")] fn rs_cb_ac_is_locally_controlled(c: Ch) -> bool;
        fn rs_cb_ac_mp_send_character_walk(c: Ch, walk: bool);
        fn rs_cb_ac_pf_trace_edge_crossings(p: *const vector3, layer: i32, dest: *const vector3) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_character_target_point_count")] fn rs_cb_ac_target_point_count(c: Ch) -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_obj_from_handle")] fn rs_cb_ac_obj_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_living_from_handle")] fn rs_cb_ac_living_from_handle(h: i32) -> Ch;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_vq_distance")] fn rs_cb_ac_distance(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_pf_point_is_navigable")] fn rs_cb_ac_pf_point_is_navigable(p: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_vector2_from_xz")] fn rs_cb_ac_vector2_from_xz(out: *mut vector2, v: *const vector3);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_pf_straight_walk_clear")] fn rs_cb_ac_pf_straight_walk_clear(a: *const vector2, al: i32, b: *const vector2, bl: i32, flags: i32) -> bool;
        fn rs_cb_ac_ai_path_node_create_b(pos: *const vector3, layer: i32, next: *mut u8) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_vq_v3_normalize")] fn rs_cb_ac_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_vq_v3_normalize_safe")] fn rs_cb_ac_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_pf_find_nearest_navigable_point")] fn rs_cb_ac_pf_find_nearest_navigable_point(p: *mut vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_boss_stage_attack_enabled_dispatch")] fn rs_cb_ac_boss_stage_attack_enabled(species: i32, index: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_engine_misc_frand")] fn rs_cb_ac_frand() -> f32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_engine_misc_frand_range")] fn rs_cb_ac_frand_range(lo: f32, hi: f32) -> f32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_spells_spell_target_value")] fn rs_cb_ac_spell_target_value(c: Ch, spell: i32) -> f32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_fx_fx_count_spells_1a_1d_4e")] fn rs_cb_ac_fx_count_spells_1a_1d_4e() -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_ai_cast_effect_track_count")] fn rs_cb_ac_cast_effect_track_count() -> i32;
        #[cfg_attr(feature = "retired_ai_combat", link_name = "rs_species_is_boss_b")] fn rs_cb_ac_species_is_boss_b(species: i32) -> bool;
        fn rs_cb_ac_titus_turn_lock() -> bool;
        fn rs_cb_ac_combat_frames_watched_inc();
    }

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
    unsafe fn set_cflags(c: Ch, v: u32) {
        wr::<u32>(c, CH_FLAGS, v)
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
    unsafe fn species(c: Ch) -> i32 {
        rd::<i32>(info(c), CI_SPECIES)
    }
    #[inline(always)]
    unsafe fn attack_radius(c: Ch) -> f32 {
        rd::<f32>(info(c), CI_ATTACK_RADIUS)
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
    unsafe fn attack_range(s: Ai) -> f32 {
        rd::<f32>(s, AI_ATTACK_RANGE)
    }
    #[inline(always)]
    unsafe fn unk7c(s: Ai) -> i32 {
        rd::<i32>(s, AI_UNK7C)
    }
    #[inline(always)]
    unsafe fn path(s: Ai) -> *mut u8 {
        rd::<*mut u8>(s, AI_PATH)
    }
    #[inline(always)]
    unsafe fn num_target_points(c: Ch) -> i32 {
        rd::<i16>(info(c), CI_NUM_TARGET_POINTS) as i32
    }
    /// target_points[i], unchecked as the C++ (i may be any value the record holds).
    #[inline(always)]
    unsafe fn target_point(c: Ch, i: i32) -> i32 {
        rd::<i16>(info(c).offset(CI_TARGET_POINTS as isize + 2 * i as isize), 0) as i32
    }
    /// &ai.attack_point_users[i], unchecked as the C++ (-1 is the fifth attacker slot's timer).
    #[inline(always)]
    unsafe fn point_user(s: Ai, i: i32) -> *mut i32 {
        s.offset(AI_ATTACK_POINT_USERS as isize + 4 * i as isize) as *mut i32
    }
    #[inline(always)]
    unsafe fn multiplayer() -> bool {
        (game_flags & GF_MULTIPLAYER) != 0
    }
    #[inline(always)]
    unsafe fn timer(s: Ai, off: usize) -> *mut u8 {
        s.add(off)
    }
    /// vector3 operator+ / operator- / operator* (each component rounded: one f32 operation).
    #[inline(always)]
    fn add(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    fn sub(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    #[inline(always)]
    fn mul(a: vector3, s: f32) -> vector3 {
        vector3 { x: a.x * s, y: a.y * s, z: a.z * s }
    }
    #[inline(always)]
    unsafe fn v3(p: *const u8, off: usize) -> vector3 {
        rd::<vector3>(p, off)
    }
    /// The owner moves: the mount travels, multiplayer tells the others (the tail of every approach).
    unsafe fn after_path(o: Ch) {
        let mount = rs_cb_ac_get_mount(o);
        if !mount.is_null() {
            rs_cb_ac_set_mode(ai_of(mount), AI_STATE_MOUNT_TRAVEL, -1);
        }
        mp_walk(o);
    }
    unsafe fn mp_walk(o: Ch) {
        if multiplayer() && rs_cb_ac_is_locally_controlled(o) {
            rs_cb_ac_mp_send_character_walk(o, false);
        }
    }
    #[inline(always)]
    unsafe fn bt(list: *mut boss_target, i: i32) -> *mut boss_target {
        list.offset(i as isize)
    }

    // ---- 0x4bce80 within_attack_radius -------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_within_attack_radius(self_: Ai, dist: f32) -> bool {
        count(C_WITHIN_ATTACK_RADIUS);
        w(dist) < w(attack_range(self_)) + w(0.2f32)
    }

    // ---- 0x4bcea0 approach_random_offset ------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_approach_random_offset(self_: Ai, target: Ch) -> bool {
        count(C_APPROACH_RANDOM_OFFSET);
        let o = owner(self_);
        let r = rs_cb_ac_frand_range(0.5, 1.0) * attack_range(self_);
        let mut dest = *pos(target);
        let from = *pos(o);
        let tp = *pos(target);
        let mut dir = vector3 { x: tp.x - from.x, y: 0.0, z: tp.z - from.z };
        rs_cb_ac_normalize(&mut dir);
        dest = sub(dest, mul(dir, r));
        if !rs_cb_ac_path_find_new(self_, pos(o), layer(o), &mut dest, layer(target), size(o), 0.0).is_null() {
            after_path(o);
            return true;
        }
        false
    }

    // ---- 0x4bcff0 approach_target_point -------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_approach_target_point(self_: Ai, target: Ch) -> bool {
        count(C_APPROACH_TARGET_POINT);
        let o = owner(self_);
        let tai = ai_of(target);
        let mut dest;
        let mut bone_pos = vector3::default();
        let mut bone_orient = [0.0f32; 9];
        if unk7c(self_) == -1 {
            let mut best_index = -1i32;
            let mut best = -1.0f32;
            let mut best_pos = *pos(target);
            let mut i = 0i32;
            while i < num_target_points(target) {
                if *point_user(tai, i) != -1 {
                    i += 1;
                    continue;
                }
                if ctype(target) == CHAR_TYPE_BOSS && !rs_cb_ac_boss_stage_attack_enabled(species(target), i) {
                    i += 1;
                    continue;
                }
                rs_cb_ac_bone_world(target, target_point(target, i), bone_orient.as_mut_ptr(), &mut bone_pos);
                dest = add(bone_pos, v3(target, CH_CENTRE));
                let d = rs_cb_ac_distance(pos(o), &dest);
                if best < 0.0 || d < best {
                    best_index = i;
                    best = d;
                    best_pos = dest;
                }
                i += 1;
            }
            wr::<i32>(self_, AI_UNK7C, best_index);
            dest = best_pos;
        } else {
            rs_cb_ac_bone_world(target, target_point(target, unk7c(self_)), bone_orient.as_mut_ptr(), &mut bone_pos);
            dest = add(bone_pos, v3(target, CH_CENTRE));
        }
        rs_cb_ac_path_find_new(self_, pos(o), layer(o), &mut dest, layer(target), size(o), 0.0);
        if path(self_).is_null() {
            rs_cb_ac_path_find_new(self_, pos(o), layer(o), &mut dest, layer(o), size(o), 0.0);
            if path(self_).is_null() {
                return false;
            }
        }
        mp_walk(o);
        let k = unk7c(self_);
        if k == -1 {
            count(E_POINT_MINUS1);
        }
        *point_user(tai, k) = handle(o);
        true
    }

    // ---- 0x4bd2a0 approach_attack_slot --------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_approach_attack_slot(self_: Ai, target: Ch) -> bool {
        count(C_APPROACH_ATTACK_SLOT);
        let o = owner(self_);
        let tai = ai_of(target);
        let dist = rs_cb_ac_edges(o, target, true, unk7c(self_));
        if rs_ac_within_attack_radius(self_, dist) {
            return false;
        }
        let mut dest = add(*pos(target), v3(target, CH_CENTRE));
        let mut dest_layer = layer(target);
        let lead: f32 = if rd::<f32>(target, CH_FORWARD_SPEED) > 0.0 {
            if rd::<f32>(o, CH_FORWARD_SPEED) < 0.1 {
                100.0
            } else {
                dist / rd::<f32>(o, CH_FORWARD_SPEED)
            }
        } else {
            0.0
        };
        if !(dist < 5.0) && lead > 0.0 {
            rs_cb_ac_predict_owner_position(tai, &mut dest, 1.0);
            let d = dest;
            dest_layer = rs_cb_ac_pf_trace_edge_crossings(pos(target), layer(target), &d);
        }
        let owner_r = rs_cb_ac_size_radius(o);
        let target_r = rs_cb_ac_size_radius(target);
        let reach = ((w(owner_r) + w(target_r)) + w(attack_range(self_)) - w(0.2f32)) as f32;
        if rs_cb_ac_target_point_count(target) > 0 {
            let k = unk7c(self_);
            if k != -1 {
                *point_user(tai, k) = -1;
                wr::<i32>(self_, AI_UNK7C, -1);
            }
            return rs_ac_approach_target_point(self_, target);
        }

        let mut slot_pos = [vector3::default(); 5];
        let mut slot_ids = [0i32; 5];
        let mut dir = vector3::default();
        let mut mid = vector3::default();
        let mut n = 0usize;
        let mut best_index = 0usize;
        let mut best = 0.0f32;
        for i in 0..5i32 {
            let h = rd::<i32>(tai, AI_ATTACKERS + 8 * i as usize);
            if rs_cb_ac_obj_from_handle(h).is_null() || h == handle(o) {
                rs_cb_ac_attack_slot_direction(tai, &mut dir, i);
                slot_ids[n] = i;
                slot_pos[n] = add(mul(dir, reach), dest);
                n += 1;
            }
        }
        loop {
            let mut found = false;
            for i in 0..n {
                if slot_ids[i] == -1 {
                    continue;
                }
                let d = rs_cb_ac_distance(pos(o), &slot_pos[i]);
                if !found || d < best {
                    found = true;
                    best = d;
                    best_index = i;
                    dest = slot_pos[i];
                }
            }
            if !found {
                break;
            }
            let mut direct = false;
            let given = rs_cb_ac_pick_attack_slot(tai, o);
            let slot = slot_ids[best_index];
            if slot != given {
                let diff = super::maths::wrap_diff(given.wrapping_sub(slot));
                if diff.wrapping_abs() == 2 {
                    let mid_slot = super::maths::mid_slot(slot.wrapping_add(given));
                    rs_cb_ac_attack_slot_direction(tai, &mut mid, mid_slot);
                    mid = mul(mid, reach);
                    mid = add(mid, add(*pos(target), v3(target, CH_CENTRE)));
                    if rs_cb_ac_pf_point_is_navigable(&mid, size(o), dest_layer) {
                        let mut a = vector2::default();
                        let mut b = vector2::default();
                        let mut c = vector2::default();
                        rs_cb_ac_vector2_from_xz(&mut a, pos(o));
                        rs_cb_ac_vector2_from_xz(&mut b, &mid);
                        rs_cb_ac_vector2_from_xz(&mut c, &dest);
                        if rs_cb_ac_pf_straight_walk_clear(&a, layer(o), &b, dest_layer, 3)
                            && rs_cb_ac_pf_straight_walk_clear(&b, dest_layer, &c, dest_layer, 3)
                        {
                            direct = true;
                        }
                    }
                }
            }
            if !rs_cb_ac_pf_point_is_navigable(&dest, size(o), dest_layer) {
                slot_ids[best_index] = -1;
                continue;
            }
            if !rs_cb_ac_path_find_new(self_, pos(o), layer(o), &mut dest, dest_layer, size(o), 0.0).is_null() {
                if direct && rs_cb_ac_get_mount(o).is_null() {
                    let node = rs_cb_ac_ai_path_node_create_b(&mid, dest_layer, path(self_));
                    if !node.is_null() {
                        let op = *pos(o);
                        let np = v3(node, PATH_POS);
                        wr::<vector3>(node, PATH_DIR, vector3 { x: np.x - op.x, y: 0.0, z: np.z - op.z });
                        rs_cb_ac_normalize_safe(at::<vector3>(node, PATH_DIR));
                        wr::<i32>(node, PATH_FLAGS, rd::<i32>(node, PATH_FLAGS) | 2);
                        let p = path(self_);
                        let pp = v3(p, PATH_POS);
                        let np = v3(node, PATH_POS);
                        wr::<vector3>(p, PATH_DIR, vector3 { x: pp.x - np.x, y: 0.0, z: pp.z - np.z });
                        rs_cb_ac_normalize_safe(at::<vector3>(path(self_), PATH_DIR));
                        wr::<*mut u8>(self_, AI_PATH, node);
                    }
                }
                after_path(o);
            }
            // `if (found)`: always true here.
            let ms = super::maths::slot_claim_ms(best);
            rs_cb_ac_claim_attack_slot(tai, target, o, ms, slot_ids[best_index]);
            return true;
        }
        if !rs_cb_ac_pf_point_is_navigable(&dest, size(o), dest_layer) {
            rs_cb_ac_pf_find_nearest_navigable_point(&mut dest, size(o), dest_layer);
        }
        if !rs_cb_ac_path_find_new(self_, pos(o), layer(o), &mut dest, dest_layer, size(o), reach).is_null() {
            after_path(o);
        }
        rs_cb_ac_claim_attack_slot(tai, target, o, 1000, -1);
        true
    }

    // ---- 0x4bd9c0 combat_start_approach -------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_start_approach(self_: Ai, target: Ch, random_offset: bool) -> bool {
        count(C_COMBAT_START_APPROACH);
        wr::<vector3>(self_, AI_APPROACH_POS, *pos(target));
        wr::<i32>(self_, AI_APPROACH_LAYER, layer(target));
        rs_cb_ac_timer_set(timer(self_, AI_TIMER30), 500);
        if rd::<i32>(self_, AI_MODE_TARGET) == -1 && !random_offset {
            let r = rs_ac_approach_attack_slot(self_, target);
            if r {
                rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_GET_CLOSE);
            }
            return r;
        }
        let r = rs_ac_approach_random_offset(self_, target);
        if r {
            rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_GET_FAR);
        }
        r
    }

    // ---- 0x4bda50 combat_approach -------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_approach(self_: Ai, target: Ch) -> bool {
        count(C_COMBAT_APPROACH);
        if target.is_null() {
            rs_cb_ac_go_idle(self_);
            return true;
        }
        let o = owner(self_);
        let mut crowded = false;
        let mut use_reach = true;
        let style = rs_cb_ac_get_combat_style(self_);
        if multiplayer() && !rs_cb_ac_is_locally_controlled(o) {
            return false;
        }
        let dist = rs_cb_ac_edges(o, target, true, unk7c(self_));
        if ctype(o) != CHAR_TYPE_PARTY && dist > rd::<f32>(info(o), CI_FOV_RANGE) {
            let g = rs_cb_ac_goal_find(self_, 5, AI_GOAL_ATTACK, 0, 0, handle(target), null_mut(), 0, AI_NO_SPELL);
            rs_cb_ac_goal_remove(self_, g);
            rs_cb_ac_go_idle(self_);
            return true;
        }
        let mut range = 0.0f32;
        let mut min_range = 0.0f32;
        let mut max_range = 0.0f32;
        let mut ranged = rs_cb_ac_get_attack_range(o, &mut range);
        let mut ranged_approach = ranged;
        if ctype(o) != CHAR_TYPE_BOSS {
            wr::<f32>(self_, AI_ATTACK_RANGE, if ranged { range } else { attack_radius(o) });
        } else if species(o) == SPECIES_TIGER_RIDER {
            use_reach = false;
            wr::<f32>(self_, AI_ATTACK_RANGE, if ranged { range } else { attack_radius(o) });
        } else {
            wr::<f32>(self_, AI_ATTACK_RANGE, attack_radius(o));
            rs_cb_ac_boss_get_move_range(self_, &mut max_range, &mut min_range);
        }
        if dist > attack_range(self_) && rs_cb_ac_target_point_count(target) > 0 && unk7c(self_) == -1 && !ranged {
            return rs_ac_combat_start_approach(self_, target, false);
        }
        if use_reach && ranged && w(attack_radius(o)) + w(0.2f32) > w(dist) {
            if rs_cb_ac_count_engaged_attackers(ai_of(target), true) > 1 {
                crowded = ranged;
            } else {
                ranged = false;
                ranged_approach = false;
                wr::<f32>(self_, AI_ATTACK_RANGE, attack_radius(o));
            }
        }
        if rs_ac_within_attack_radius(self_, dist) && !crowded {
            let mt = rd::<i32>(self_, AI_MODE_TARGET);
            if mt != -1 {
                // cast_result_zero (D23002): 1 when the goal handler returns 0.
                return rs_cb_ac_goal_do_cast_at_target(self_, mt, rd::<i32>(self_, AI_TARGET)) == 0;
            }
            if sflags(self_) & 0x80 == 0 && (style == 4 || style == 5) {
                return rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_CHOOSE_SPELL) != 0;
            }
            if ranged {
                return rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_RANGED_COMBAT) != 0;
            }
            return rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_CLOSE_COMBAT) != 0;
        }
        rs_ac_combat_start_approach(self_, target, ranged_approach)
    }

    // ---- 0x4bdce0 combat_toggle_ready_stance --------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_toggle_ready_stance(self_: Ai) -> bool {
        count(C_TOGGLE_READY_STANCE);
        let o = owner(self_);
        if rd::<i32>(o, CH_ANIM_STAND) == rd::<i32>(o, CH_ANIM_READY) {
            set_cflags(o, cflags(o) ^ CF_COMBAT_READY);
            return true;
        }
        ai_move_flags |= 4;
        let mut v = vector3::default();
        rs_cb_ac_sum_root_velocity(o, &mut v);
        let len = sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32;
        if len > 0.1 {
            return false;
        }
        let ready_now = |o: Ch| cflags(o) & CF_COMBAT_READY != 0;
        if !rs_cb_ac_timer_valid(timer(self_, AI_DISABLE_TIMER)) {
            set_sflags(self_, sflags(self_) & !0x10000000);
            if ready_now(o) {
                set_sflags(self_, sflags(self_) & !0x100);
            } else {
                set_sflags(self_, sflags(self_) | 0x100);
            }
            let mut mv = 0i32;
            if rs_cb_ac_is_badly_hurt(o) {
                mv = if ready_now(o) { 0x26 } else { 0x25 };
                if rs_cb_ac_find_move(o, 10, mv).is_null() {
                    mv = 0;
                }
            }
            if mv == 0 {
                mv = if ready_now(o) { 0x24 } else { 0x23 };
            }
            rs_cb_ac_timer_set(timer(self_, AI_DISABLE_TIMER), 0);
            let m = rs_cb_ac_find_move(o, 10, mv);
            wr::<i32>(self_, AI_EMERGE_MOVE, -1);
            if !m.is_null() {
                let e = rs_cb_ac_play_move(o, m, 1.0, true, true, false);
                wr::<i32>(self_, AI_EMERGE_MOVE, e);
                if e == -1 {
                    return false;
                }
                wr::<f32>(o, CH_STANCE_BLEND, if ready_now(o) { 0.0 } else { 1.0 });
            }
            set_sflags(self_, (sflags(self_) & !0x80000002) | 2);
        }
        let em = rd::<i32>(self_, AI_EMERGE_MOVE);
        if em >= 0 {
            if rs_cb_ac_move_finished(o, em) {
                if sflags(self_) & 0x100 != 0 {
                    set_cflags(o, cflags(o) | CF_COMBAT_READY);
                    if rd::<i32>(o, CH_PROP_TAG) != 0 {
                        wr::<i32>(o, CH_PROP_TAG, 0);
                    }
                } else {
                    set_cflags(o, cflags(o) & !CF_COMBAT_READY);
                    if rd::<i32>(o, CH_PROP_TAG) != rd::<i32>(o, CH_DEFAULT_PROP_TAG) {
                        wr::<i32>(o, CH_PROP_TAG, rd::<i32>(o, CH_DEFAULT_PROP_TAG));
                    }
                }
                set_sflags(self_, sflags(self_) & !0x102);
                return true;
            }
            if rs_cb_ac_move_trigger_fired(o, 10, true) != 0 {
                let id = rd::<i32>(rs_cb_ac_get_current_move(o), MOVE_ID);
                if id == 0x23 || id == 0x25 {
                    wr::<i32>(o, CH_PROP_TAG, 0);
                } else if id == 0x24 || id == 0x26 {
                    wr::<i32>(o, CH_PROP_TAG, rd::<i32>(o, CH_DEFAULT_PROP_TAG));
                }
            }
            if rs_cb_ac_move_progress(o, em) >= 0.5 && sflags(self_) & 0x80000000 == 0 {
                set_sflags(self_, sflags(self_) | 0x80000000);
                set_cflags(o, cflags(o) ^ CF_COMBAT_READY);
                wr::<f32>(o, CH_STANCE_BLEND, if ready_now(o) { 0.0 } else { 1.0 });
                return false;
            }
            return false;
        }
        let t = (rs_cb_ac_timer_elapsed_time(timer(self_, AI_DISABLE_TIMER)) as f64 * w(0.002f32)) as f32;
        if t >= 0.5 && sflags(self_) & 0x80000000 == 0 {
            set_sflags(self_, sflags(self_) | 0x80000000);
            set_cflags(o, cflags(o) ^ CF_COMBAT_READY);
        }
        if t >= 1.0 {
            set_sflags(self_, sflags(self_) & !2);
            return true;
        }
        // `flip` is a volatile false in the C++ (D11104): ready is the flag, inverted once flipped half way.
        let mut ready = ready_now(o);
        if sflags(self_) & 0x80000000 != 0 {
            ready = !ready;
        }
        let s = super::maths::stance_blend(t, |x| cos(x));
        wr::<f32>(o, CH_STANCE_BLEND, if ready { 1.0 - s } else { s });
        false
    }

    // ---- 0x4be0a0 chase_target_until_in_range ---------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_chase_target_until_in_range(self_: Ai, target: Ch, range: f32) -> i32 {
        count(C_CHASE_TARGET);
        if target.is_null() {
            return -1;
        }
        let o = owner(self_);
        if rs_cb_ac_edges(o, target, false, -1) <= range {
            rs_cb_ac_set_6ac(o, 0.0);
            return 1;
        }
        if path(self_).is_null() || rs_cb_ac_timer_elapsed(timer(self_, AI_TIMER30)) {
            wr::<vector3>(self_, AI_APPROACH_POS, *pos(target));
            wr::<i32>(self_, AI_APPROACH_LAYER, layer(target));
            let mut pred = vector3::default();
            rs_cb_ac_predict_owner_position(ai_of(target), &mut pred, 1.0);
            let pv = pred;
            let mut l = rs_cb_ac_pf_trace_edge_crossings(pos(target), layer(target), &pv);
            if !rs_cb_ac_pf_point_is_navigable(&pred, size(o), l) {
                pred = *pos(target);
                l = layer(target);
            }
            rs_cb_ac_path_find_new(self_, pos(o), layer(o), &mut pred, l, size(o), range);
            if path(self_).is_null() {
                return -1;
            }
            mp_walk(o);
            rs_cb_ac_claim_attack_slot(ai_of(target), target, o, 1000, -1);
            rs_cb_ac_timer_set(timer(self_, AI_TIMER30), 500);
        }
        ai_follow_target = target;
        if !rs_cb_ac_follow_path(self_, 0.0) && rd::<f32>(o, CH_FORWARD_SPEED) < 0.01 {
            return -1;
        }
        0
    }

    // ---- 0x4be280 combat_close_in ---------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_close_in(self_: Ai, target: Ch) {
        count(C_COMBAT_CLOSE_IN);
        if target.is_null() {
            rs_cb_ac_go_idle(self_);
            return;
        }
        let o = owner(self_);
        let mount = rs_cb_ac_get_mount(o);
        if !mount.is_null() {
            if path(ai_of(mount)).is_null() {
                rs_ac_combat_approach(self_, target);
                return;
            }
        } else if path(self_).is_null() {
            rs_ac_combat_approach(self_, target);
            return;
        }
        let ranged = rs_cb_ac_get_attack_range(o, at::<f32>(self_, AI_ATTACK_RANGE));
        let mut dist = rs_cb_ac_edges(o, target, true, unk7c(self_));
        let mut min_range = if ranged { attack_range(self_) * 0.5 } else { 0.0 };
        let mut max_range = attack_range(self_);
        let dy = fabsf(rd::<f32>(o, CH_POS + 4) - rd::<f32>(target, CH_POS + 4));
        rs_cb_ac_boss_get_move_range(self_, &mut min_range, &mut max_range);
        if dist <= 0.01 {
            dist = 0.01;
        }
        if dist <= max_range && !(dist < min_range) && dy < 3.0 {
            if !ranged {
                rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_CLOSE_COMBAT);
                return;
            }
            let cs = rd::<i32>(self_, AI_COMBAT_STYLE);
            if sflags(self_) & 0x80 == 0 && (cs == 4 || cs == 5) {
                rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_CHOOSE_SPELL);
                return;
            }
            rs_cb_ac_set_mode(self_, AI_STATE_COMBAT, AIS_RANGED_COMBAT);
            return;
        }
        ai_follow_target = target;
        if !rs_cb_ac_follow_path(self_, 0.0) {
            if rs_cb_ac_is_rider(o) {
                let m = rs_cb_ac_get_mount(o);
                if !m.is_null() {
                    rs_cb_ac_go_mount_idle(ai_of(m));
                }
            }
            rs_ac_combat_approach(self_, target);
            return;
        }
        if rs_cb_ac_timer_elapsed(timer(self_, AI_TIMER30)) {
            if sflags(self_) & 0x10000000 == 0 {
                rs_ac_combat_approach(self_, target);
            }
            rs_cb_ac_timer_set(timer(self_, AI_TIMER30), 500);
        }
    }

    // ---- 0x4be470 combat_face_target ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_face_target(self_: Ai, target: Ch) -> bool {
        count(C_COMBAT_FACE_TARGET);
        set_sflags(self_, sflags(self_) & !0x10000000);
        let o = owner(self_);
        let mut centre = add(v3(target, CH_CENTRE), *pos(target));
        if rs_cb_ac_get_current_move(o).is_null() || ctype(o) == CHAR_TYPE_BOSS {
            let points = sflags(self_) & 0x20;
            if !(species(o) == SPECIES_TITUS && rs_cb_ac_titus_turn_lock()) {
                let mount = rs_cb_ac_get_mount(o);
                let r = if !mount.is_null() {
                    rs_cb_ac_turn_towards(ai_of(mount), &mut centre, true)
                } else {
                    rs_cb_ac_turn_towards(self_, &mut centre, true)
                };
                if r {
                    return false;
                }
            }
            if rs_cb_ac_is_locally_controlled(o) && points != 0 && rs_cb_ac_target_point_count(o) != 0 {
                let mut i = 0;
                while i < num_target_points(o) {
                    *point_user(self_, i) = -1;
                    i += 1;
                }
                let sentinel = addr_of_mut!(living_list);
                let mut c = rd::<Ch>(sentinel, CH_LIVE_NEXT);
                while c != sentinel {
                    let cai = ai_of(c);
                    if rd::<i32>(cai, AI_TARGET) == handle(o) {
                        wr::<i32>(cai, AI_UNK7C, -1);
                        if !rs_cb_ac_is_disabled_any(cai) && cflags(o) & 0x400 != 0 {
                            rs_ac_combat_approach(cai, o);
                        }
                    }
                    c = rd::<Ch>(c, CH_LIVE_NEXT);
                }
            }
        }
        true
    }

    // ---- 0x4be5f0 combat_melee_attack -----------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_melee_attack(self_: Ai, target: Ch) {
        count(C_COMBAT_MELEE_ATTACK);
        let o = owner(self_);
        let tai = ai_of(target);
        let mut dist;
        if sflags(tai) & 0x20 == 0 {
            dist = rs_cb_ac_edges(o, target, true, unk7c(self_));
        } else {
            dist = 0.0;
            if ctype(target) == CHAR_TYPE_BOSS {
                dist = rs_cb_ac_edges(o, target, true, -1);
                if dist < 5.0 {
                    dist = 0.0;
                }
            }
        }
        let mut range = 0.0f32;
        if rs_cb_ac_get_attack_range(o, &mut range) {
            if rs_cb_ac_count_engaged_attackers(tai, true) > 1 || dist > attack_radius(o) {
                if rs_ac_combat_approach(self_, target) {
                    return;
                }
            }
        }
        let mut min_range = 0.0f32;
        let mut max_range = 0.0f32;
        rs_cb_ac_boss_get_move_range(self_, &mut max_range, &mut min_range);
        if rs_cb_ac_is_moving(target) != 0 {
            dist *= 0.44444445;
        }
        if !rs_ac_within_attack_radius(self_, dist) {
            if rs_ac_combat_approach(self_, target) {
                return;
            }
        }
        if rs_ac_combat_face_target(self_, target) || rs_cb_ac_combat_is_busy(o) {
            let mv = rs_cb_ac_boss_get_attack_move_id(self_);
            ai_move_flags |= 4;
            rs_cb_ac_combat_update(o, mv);
            rs_cb_ac_claim_attack_slot(self_, o, target, 0, -1);
            rs_cb_ac_claim_attack_slot(tai, target, o, 0, -1);
            rs_ac_alert_guards_of_target(tai, o);
        }
    }

    // ---- 0x4be760 combat_ranged_attack ----------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_ranged_attack(self_: Ai, target: Ch) {
        count(C_COMBAT_RANGED_ATTACK);
        let o = owner(self_);
        let mut range = 0.0f32;
        if !rs_cb_ac_get_attack_range(o, &mut range) {
            rs_ac_combat_approach(self_, target);
            return;
        }
        let mut min_range = 0.0f32;
        let mut max_range = 0.0f32;
        rs_cb_ac_boss_get_move_range(self_, &mut max_range, &mut min_range);
        range = rs_cb_ac_edges(o, target, true, unk7c(self_));
        let mut too_near = attack_range(self_) * 0.5;
        if species(o) == SPECIES_TIGER_RIDER {
            too_near = 2.0;
        }
        if !rs_ac_within_attack_radius(self_, range) || range < too_near {
            if rs_ac_combat_approach(self_, target) {
                return;
            }
        }
        if rs_ac_combat_face_target(self_, target) || rs_cb_ac_combat_is_busy(o) {
            let mv = rs_cb_ac_boss_get_attack_move_id(self_);
            rs_cb_ac_combat_update(o, mv);
        }
    }

    // ---- 0x4be840 combat_follow_and_strike ------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_follow_and_strike(self_: Ai, target: Ch) {
        count(C_COMBAT_FOLLOW_AND_STRIKE);
        if !path(self_).is_null() {
            ai_follow_target = target;
            if rs_cb_ac_follow_path(self_, 0.0) {
                return;
            }
        }
        if rs_ac_combat_face_target(self_, target) || rs_cb_ac_combat_is_busy(owner(self_)) {
            rs_cb_ac_combat_update(owner(self_), 0);
        }
    }

    // ---- 0x4be8a0 combat_close_strike -----------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_close_strike(self_: Ai, target: Ch) {
        count(C_COMBAT_CLOSE_STRIKE);
        let o = owner(self_);
        if rs_cb_ac_edges(o, target, true, -1) > 2.0 {
            rs_cb_ac_go_idle(self_);
            return;
        }
        if rs_ac_combat_face_target(self_, target) && rs_cb_ac_combat_update(owner(self_), -1) {
            rs_cb_ac_go_idle(self_);
            rs_cb_ac_add_attack(self_, target, 1000);
            let tai = ai_of(target);
            if !rs_cb_ac_is_mode(tai, AI_STATE_COMBAT, -1) {
                rs_cb_ac_add_attack(tai, owner(self_), 1000);
                rs_cb_ac_process_goals(tai);
            }
        }
    }

    // ---- 0x4be940 ai_score_support_targets ------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_ai_score_support_targets(list: *mut boss_target, count_: i32, heal: i32, cure: i32) -> f32 {
        count(C_SCORE_SUPPORT_TARGETS);
        let mut total = 0.0f32;
        let mut i = 0;
        while i < count_ {
            let r = bt(list, i);
            let c = (*r).character;
            let mut score = 0.0f32;
            (*r).flags = 0;
            let hp = rd::<f32>(c, CH_HP);
            let frac = hp / rs_cb_ac_get_max_stat(c, 0) as f32;
            if heal != 0 && frac < 0.5 {
                (*r).flags |= AIT_HURT;
                score = (50.0 - w(frac) * 100.0) as f32;
            }
            if cure != 0
                && (rs_cb_ac_status_active(c, STATUS_BLIND)
                    || rs_cb_ac_status_active(c, STATUS_SILENCE)
                    || rs_cb_ac_status_active(c, STATUS_CURSE)
                    || rs_cb_ac_status_active(c, STATUS_SLEEP)
                    || rs_cb_ac_status_active(c, STATUS_PARALYZE)
                    || rs_cb_ac_status_active(c, STATUS_POISON)
                    || rs_cb_ac_status_active(c, STATUS_CRIPPLE)
                    || rs_cb_ac_status_active(c, STATUS_SLOW))
            {
                score += 10.0;
                (*r).flags |= AIT_CURABLE;
            }
            (*r).score = score;
            total += score;
            i += 1;
        }
        total
    }

    // ---- 0x4bea80 choose_support_spell (FIXED_BUILD G229, the 64-bit build's branch) ------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_choose_support_spell(self_: Ai, list: *mut boss_target, count_: i32, out: *mut *mut boss_target) -> i32 {
        count(C_CHOOSE_SUPPORT_SPELL);
        let o = owner(self_);
        let heal = rs_cb_ac_can_cast_spell(o, SPELL_HEAL) as i32;
        let cure = rs_cb_ac_can_cast_spell(o, SPELL_CURE) as i32;
        let vitalize = if ctype(o) == 5 && !rs_cb_ac_timer_elapsed(rs_cb_ac_spell_timer(SPELL_VITALIZE)) {
            0
        } else {
            rs_cb_ac_can_cast_spell(o, SPELL_VITALIZE) as i32
        };
        let total = rs_ac_ai_score_support_targets(list, count_, heal, cure);
        *out = null_mut();
        if !(total > 0.0) {
            return -1;
        }
        let mut hurt = 0;
        let mut i = 0;
        while i < count_ {
            if (*bt(list, i)).flags & AIT_HURT != 0 {
                hurt += 1;
            }
            (*bt(list, i)).score /= total;
            i += 1;
        }
        if vitalize != 0 && hurt > 2 {
            return SPELL_VITALIZE;
        }
        let r = rs_cb_ac_frand();
        let mut sum = 0.0f32;
        let mut running = -1i32;
        let mut original = -1i32;
        let mut last = -1i32;
        i = 0;
        while i < count_ {
            let sc = (*bt(list, i)).score;
            sum += sc;
            if running < 0 && r <= sum {
                running = i;
            }
            if original < 0 && r <= sc {
                original = i;
            }
            if sc > 0.0 {
                last = i;
            }
            i += 1;
        }
        if running < 0 {
            running = last;
        }
        let pick = if count_ > 0 && !(*list).character.is_null() && ctype((*list).character) == CHAR_TYPE_PARTY {
            running
        } else if original >= 0 {
            original
        } else if rs_cb_ac_frand() < 0.5 {
            running
        } else {
            -1
        };
        if pick != -1 {
            let p = bt(list, pick);
            *out = p;
            if (*p).flags & AIT_HURT != 0 {
                return SPELL_HEAL;
            }
            if (*p).flags & AIT_CURABLE != 0 {
                return SPELL_CURE;
            }
        }
        -1
    }

    // ---- 0x4beba0 rate_spell_targets ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_rate_spell_targets(
        self_: Ai,
        spell: i32,
        t: *mut boss_target,
        out: *mut ai_spell_choice,
        count_: *mut i32,
        total: *mut f32,
    ) {
        count(C_RATE_SPELL_TARGETS);
        let o = owner(self_);
        if !rs_cb_ac_can_cast_spell(o, spell) {
            return;
        }
        let mut weight = 0.0f32;
        if spell == SPELL_ICY_SLEEP || spell == SPELL_BLUE_IMP_SLEEP {
            if (*t).flags & AIT_ASLEEP != 0 {
                weight = 0.0;
            } else if rs_cb_ac_count_engaged_attackers(ai_of((*t).character), false) > 0 {
                weight = 0.0;
            } else {
                let other = rs_cb_ac_living_from_handle(rd::<i32>(ai_of((*t).character), AI_TARGET));
                weight = if !other.is_null() && rs_cb_ac_get_team(other) == rs_cb_ac_get_team(owner(self_)) { 15.0 } else { 10.0 };
            }
        } else if spell == SPELL_ICE_COFFIN {
            weight = if (*t).flags & AIT_ICE_COFFIN != 0 { 0.0 } else { 10.0 };
        } else if spell == SPELL_FREEZE {
            weight = if (*t).flags & AIT_PARALYZED != 0 { 0.0 } else { 10.0 };
        } else if spell == SPELL_FIREBALL
            && ctype(o) == CHAR_TYPE_PARTY
            && rs_cb_ac_count_engaged_attackers(ai_of((*t).character), true) > 0
        {
            let g = rd::<*mut u8>(self_, AI_GROUP);
            if !g.is_null() {
                weight = 0.0;
                let mut i = 0;
                while i < rd::<i32>(g, G_COUNT) {
                    let c = rs_cb_ac_living_from_handle(rd::<i32>(g, G_MEMBERS + 4 * i as usize));
                    if !c.is_null()
                        && rs_cb_ac_is_attacking(ai_of(c))
                        && rd::<i32>(ai_of(c), AI_TARGET) == handle((*t).character)
                    {
                        let r = rs_cb_ac_get_resistance(c, 0);
                        if !(r > 0.0) {
                            weight = 0.0;
                            break;
                        }
                        weight = (w(r) * 5.0 + w(weight)) as f32;
                    }
                    i += 1;
                }
            }
        } else {
            weight = 10.0;
        }
        if spell == rd::<i32>(self_, AI_UNK88) {
            weight *= 4.0;
        }
        let value = rs_cb_ac_spell_target_value((*t).character, spell);
        let o = owner(self_);
        let mut intelligence = rd::<f32>(info(o), CI_INTELLIGENCE);
        if ctype(o) == CHAR_TYPE_PARTY {
            intelligence = 1.0;
        }
        let sp = rs_cb_ac_spell(spell);
        let score = super::maths::spell_score(value, intelligence, weight, rd::<f32>(sp, SP_COST), rd::<i16>(o, CH_AP)) as f32;
        if score < 0.0 {
            return;
        }
        let k = *count_ as isize;
        (*out.offset(k)).spell = spell;
        *total += score;
        (*out.offset(k)).score = *total;
        *count_ += 1;
    }

    // ---- 0x4bee40 consider_blind_or_silence -----------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_consider_blind_or_silence(
        self_: Ai,
        list: *mut boss_target,
        count_: i32,
        out: *mut *mut boss_target,
    ) -> i32 {
        count(C_CONSIDER_BLIND_OR_SILENCE);
        let o = owner(self_);
        if ctype(o) == CHAR_TYPE_PARTY {
            return -1;
        }
        if rs_cb_ac_frand() < 0.7 {
            return -1;
        }
        let blind = if ctype(o) == 5 && !rs_cb_ac_timer_elapsed(rs_cb_ac_spell_timer(SPELL_BLIND)) {
            false
        } else {
            rs_cb_ac_can_cast_spell(o, SPELL_BLIND)
        };
        let silence = if ctype(o) == 5 && !rs_cb_ac_timer_elapsed(rs_cb_ac_spell_timer(SPELL_SILENCE)) {
            false
        } else {
            rs_cb_ac_can_cast_spell(o, SPELL_SILENCE)
        };
        if !blind && !silence {
            return -1;
        }
        let mut total = 0.0f32;
        let mut i = 0;
        while i < count_ {
            let r = bt(list, i);
            (*r).score = 0.0;
            if blind && (*r).flags & AIT_BLIND == 0 {
                (*r).flags |= AIT_BLIND_OK;
            }
            if silence && (*r).flags & AIT_SILENCED == 0 {
                (*r).flags |= AIT_SILENCE_OK;
            }
            if (*r).flags & (AIT_BLIND_OK | AIT_SILENCE_OK) != 0 {
                total += 10.0;
                if (*r).character == cur_character {
                    total *= 1.5;
                }
                (*r).score += total;
            }
            i += 1;
        }
        i = 0;
        while i < count_ {
            (*bt(list, i)).score /= total;
            i += 1;
        }
        let r = rs_cb_ac_frand();
        i = 0;
        while i < count_ {
            if r < (*bt(list, i)).score {
                *out = bt(list, i);
                let style = rs_cb_ac_get_combat_style(ai_of((*bt(list, i)).character));
                let p = *out;
                if (*p).flags & AIT_SILENCE_OK != 0 && ((*p).character == cur_character || style == 4 || style == 5) {
                    return SPELL_SILENCE;
                }
                if (*p).flags & AIT_BLIND_OK != 0 && style != 4 && style != 5 {
                    return SPELL_BLIND;
                }
            }
            i += 1;
        }
        -1
    }

    // ---- 0x4befe0 consider_area_spell -----------------------------------------------------------------------------------

    /// The roll of the consider functions, scaled down while the spell's global recovery runs.
    unsafe fn recovery_roll(spell: i32) -> f32 {
        let mut r = rs_cb_ac_frand();
        let tm = rs_cb_ac_spell_timer(spell);
        if !rs_cb_ac_timer_elapsed(tm) {
            let rem = rs_cb_ac_timer_remaining(tm);
            r = super::maths::recovery_scale(r, rem, rd::<i16>(rs_cb_ac_spell(spell), SP_RECOVERY));
        }
        r
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_consider_area_spell(self_: Ai, spell: i32, list: *mut boss_target, count_: i32) -> i32 {
        count(C_CONSIDER_AREA_SPELL);
        let o = owner(self_);
        if ctype(o) != CHAR_TYPE_PARTY && rs_cb_ac_can_cast_spell(o, spell) && count_ >= 2 {
            let mut num_near = 0;
            let mut i = 0;
            while i < count_ {
                if (*bt(list, i)).dist < rd::<f32>(rs_cb_ac_spell(spell), SP_DISTANCE) {
                    num_near += 1;
                }
                i += 1;
            }
            if num_near >= 2 {
                let r = recovery_roll(spell);
                if r >= 0.9 {
                    return spell;
                }
            }
        }
        -1
    }

    /// The common tail of the weighted consider functions: normalise, one roll, the first record whose share
    /// exceeds it.
    unsafe fn pick_cumulative(list: *mut boss_target, count_: i32, total: f32, spell: i32) -> i32 {
        let mut i = 0;
        while i < count_ {
            (*bt(list, i)).score /= total;
            i += 1;
        }
        let r = rs_cb_ac_frand();
        i = 0;
        while i < count_ {
            if r < (*bt(list, i)).score {
                return spell;
            }
            i += 1;
        }
        -1
    }

    // ---- 0x4bf0c0 consider_power_leech ----------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_consider_power_leech(self_: Ai, list: *mut boss_target, count_: i32, _cur: *mut boss_target) -> i32 {
        count(C_CONSIDER_POWER_LEECH);
        let o = owner(self_);
        if ctype(o) == CHAR_TYPE_PARTY {
            return -1;
        }
        if !rs_cb_ac_can_cast_spell(o, SPELL_POWER_LEECH) {
            return -1;
        }
        if recovery_roll(SPELL_POWER_LEECH) < 0.9 {
            return -1;
        }
        let mut total = 0.0f32;
        let mut i = 0;
        while i < count_ {
            total += rd::<i16>((*bt(list, i)).character, CH_AP) as f32;
            (*bt(list, i)).score = total;
            i += 1;
        }
        pick_cumulative(list, count_, total, SPELL_POWER_LEECH)
    }

    // ---- 0x4bf1d0 consider_death ----------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_consider_death(self_: Ai, list: *mut boss_target, count_: i32, _cur: *mut boss_target) -> i32 {
        count(C_CONSIDER_DEATH);
        let o = owner(self_);
        if ctype(o) == CHAR_TYPE_PARTY {
            return -1;
        }
        if !rs_cb_ac_can_cast_spell(o, SPELL_DEATH) {
            return -1;
        }
        if recovery_roll(SPELL_DEATH) < 0.95 {
            return -1;
        }
        let mut total = 0.0f32;
        let mut i = 0;
        while i < count_ {
            let c = (*bt(list, i)).character;
            let mut rating = rs_cb_ac_attack_rating(c);
            let style = rs_cb_ac_get_combat_style(ai_of(c));
            if style == 3 {
                rating = (w(rating) * 1.25) as f32;
            } else if style == 5 {
                rating *= 1.5;
            }
            total += rating;
            (*bt(list, i)).score = total;
            i += 1;
        }
        pick_cumulative(list, count_, total, SPELL_DEATH)
    }

    // ---- 0x4bf320 consider_poison ---------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_consider_poison(self_: Ai, list: *mut boss_target, count_: i32, _cur: *mut boss_target) -> i32 {
        count(C_CONSIDER_POISON);
        let o = owner(self_);
        if !rs_cb_ac_can_cast_spell(o, SPELL_POISON) {
            return -1;
        }
        if recovery_roll(SPELL_POISON) < 0.9 {
            return -1;
        }
        let mut total = 0.0f32;
        let mut i = 0;
        while i < count_ {
            let r = bt(list, i);
            if (*r).flags & AIT_POISONED == 0 {
                let c = (*r).character;
                let hp = rd::<f32>(c, CH_HP);
                let mx = rs_cb_ac_get_max_stat(c, 0) as f32;
                total = (w(total) + w(hp) / w(mx)) as f32;
                (*r).score = total;
            } else {
                (*r).score = 0.0;
            }
            i += 1;
        }
        pick_cumulative(list, count_, total, SPELL_POISON)
    }

    // ---- 0x4bf460 consider_jade_beam ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_consider_jade_beam(self_: Ai, list: *mut boss_target, count_: i32, _cur: *mut boss_target) -> i32 {
        count(C_CONSIDER_JADE_BEAM);
        let o = owner(self_);
        if !rs_cb_ac_can_cast_spell(o, SPELL_JADE_BEAM) {
            return -1;
        }
        if recovery_roll(SPELL_JADE_BEAM) < 0.95 {
            return -1;
        }
        let mut total = 0.0f32;
        let mut i = 0;
        while i < count_ {
            let r = bt(list, i);
            let c = (*r).character;
            let hp = rd::<f32>(c, CH_HP);
            let frac = hp / rs_cb_ac_get_max_stat(c, 0) as f32;
            if frac > 0.25 {
                total += frac;
                (*r).score = total;
            } else {
                (*r).score = 0.0;
            }
            i += 1;
        }
        pick_cumulative(list, count_, total, SPELL_JADE_BEAM)
    }

    // ---- 0x4bf5a0 consider_life_drain -----------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_consider_life_drain(self_: Ai, list: *mut boss_target, count_: i32, _cur: *mut boss_target) -> i32 {
        count(C_CONSIDER_LIFE_DRAIN);
        let o = owner(self_);
        if !rs_cb_ac_can_cast_spell(o, SPELL_LIFE_DRAIN) {
            return -1;
        }
        if recovery_roll(SPELL_LIFE_DRAIN) < 0.95 {
            return -1;
        }
        let mut total = 0.0f32;
        let mut i = 0;
        while i < count_ {
            let r = bt(list, i);
            let c = (*r).character;
            let u = rd::<i16>(c, CH_UNK690);
            if u < 5 && rd::<i16>(c, CH_LEVEL) > 1 && ctype(c) != CHAR_TYPE_PARTY {
                total = (1.0 / (u as f64 + 1.0) * 0.5 + w(total)) as f32;
                (*r).score += total;
            } else {
                (*r).score = 0.0;
            }
            i += 1;
        }
        if total == 0.0 {
            return -1;
        }
        pick_cumulative(list, count_, total, SPELL_LIFE_DRAIN)
    }

    // ---- 0x4bf700 choose_offensive_spell --------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_choose_offensive_spell(
        self_: Ai,
        list: *mut boss_target,
        count_: i32,
        out: *mut *mut boss_target,
    ) -> i32 {
        count(C_CHOOSE_OFFENSIVE_SPELL);
        let mut count_ = count_;
        let t = rs_cb_ac_living_from_handle(rd::<i32>(self_, AI_TARGET));
        let mut i = 0;
        while i < count_ {
            if (*bt(list, i)).character == t {
                *out = bt(list, i);
                break;
            }
            i += 1;
        }
        if (*out).is_null() && count_ < 10 {
            *out = bt(list, count_);
            (*bt(list, count_)).character = t;
            count_ += 1;
        }
        i = 0;
        while i < count_ {
            let r = bt(list, i);
            (*r).flags = 0;
            let c = (*r).character;
            if rs_cb_ac_has_status(c, STATUS_SLEEP) {
                (*r).flags |= AIT_ASLEEP;
            }
            if rs_cb_ac_has_status(c, STATUS_ICE_COFFIN) {
                (*r).flags |= AIT_ICE_COFFIN;
            }
            if rs_cb_ac_has_status(c, STATUS_PARALYZE) {
                (*r).flags |= AIT_PARALYZED;
            }
            if rs_cb_ac_has_status(c, STATUS_BLIND) {
                (*r).flags |= AIT_BLIND;
            }
            if rs_cb_ac_has_status(c, STATUS_SILENCE) {
                (*r).flags |= AIT_SILENCED;
            }
            if rs_cb_ac_has_status(c, STATUS_POISON) {
                (*r).flags |= AIT_POISONED;
            }
            i += 1;
        }
        if t.is_null() {
            return -1;
        }
        let o = owner(self_);
        let friendly;
        if rs_cb_ac_get_team(o) == 0 && rs_cb_ac_get_team(t) == 0 {
            friendly = true;
        } else {
            friendly = false;
            let s = rs_ac_consider_blind_or_silence(self_, list, count_, out);
            if s != -1 {
                return s;
            }
            let s = rs_ac_consider_area_spell(self_, SPELL_METEOR_STORM, list, count_);
            if s != -1 {
                return s;
            }
            let s = rs_ac_consider_area_spell(self_, SPELL_INFERNO, list, count_);
            if s != -1 {
                return s;
            }
            let s = rs_ac_consider_power_leech(self_, list, count_, *out);
            if s != -1 {
                return s;
            }
            let s = rs_ac_consider_death(self_, list, count_, *out);
            if s != -1 {
                return s;
            }
            let sp = species(owner(self_));
            if sp == SPECIES_POISON_ELEMENTAL {
                let s = rs_ac_consider_poison(self_, list, count_, *out);
                if s != -1 {
                    return s;
                }
            } else if sp == SPECIES_JADE_GOLEM {
                let s = rs_ac_consider_jade_beam(self_, list, count_, *out);
                if s != -1 {
                    return s;
                }
            } else if sp == SPECIES_LIFE_DRAINER {
                let s = rs_ac_consider_life_drain(self_, list, count_, *out);
                if s != -1 {
                    return s;
                }
            }
        }
        let mut choices = [ai_spell_choice { spell: 0, score: 0.0 }; 38];
        let ch = choices.as_mut_ptr();
        let mut num = 0i32;
        let mut total = 0.0f32;
        rs_ac_rate_spell_targets(self_, SPELL_ICICLE, *out, ch, &mut num, &mut total);
        rs_ac_rate_spell_targets(self_, SPELL_LIGHTNING, *out, ch, &mut num, &mut total);
        if !friendly {
            rs_ac_rate_spell_targets(self_, SPELL_ICY_SLEEP, *out, ch, &mut num, &mut total);
            rs_ac_rate_spell_targets(self_, SPELL_FREEZE, *out, ch, &mut num, &mut total);
            rs_ac_rate_spell_targets(self_, SPELL_BLUE_IMP_SLEEP, *out, ch, &mut num, &mut total);
        }
        if count_ > 1 && ctype(owner(self_)) != CHAR_TYPE_PARTY && !friendly {
            rs_ac_rate_spell_targets(self_, SPELL_ICE_COFFIN, *out, ch, &mut num, &mut total);
        }
        rs_ac_rate_spell_targets(self_, SPELL_FIRE_ARROW, *out, ch, &mut num, &mut total);
        if rs_cb_ac_fx_count_spells_1a_1d_4e() < 1 {
            rs_ac_rate_spell_targets(self_, SPELL_FIREBALL, *out, ch, &mut num, &mut total);
        }
        if num <= 0 {
            return -1;
        }
        for k in 0..num as usize {
            choices[k].score /= total;
        }
        let r = rs_cb_ac_frand();
        for k in 0..num as usize {
            if r <= choices[k].score {
                return choices[k].spell;
            }
        }
        -1
    }

    // ---- 0x4bfaa0 combat_cast_frame -------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_combat_cast_frame(self_: Ai, target: Ch) {
        count(C_COMBAT_CAST_FRAME);
        // Zeroed (the Rust builds only; the C++ leaves it uninitialised, the notes' "Undefined behaviour"), with an
        // 11th record for the healer overrun.
        let mut list = [BT_ZERO; 11];
        let lp = list.as_mut_ptr();
        let o = owner(self_);
        rs_cb_ac_set_6ac(o, 0.0);
        let elapsed = rs_cb_ac_timer_elapsed_time(timer(self_, AI_TIMER));
        if elapsed < 0 {
            return;
        }
        let give_up = |s: Ai| {
            set_sflags(s, sflags(s) | 0x80);
            rs_ac_combat_approach(s, target);
        };
        if elapsed > 7000 {
            give_up(self_);
            return;
        }
        if o == cur_character || sflags(self_) & 4 != 0 {
            give_up(self_);
            return;
        }
        let mt = rd::<i32>(self_, AI_MODE_TARGET);
        if mt != -1 {
            if rs_cb_ac_goal_find(self_, 0x10, AI_GOAL_CAST_TARGETED, 0, 0, -1, null_mut(), 0, mt) != -1 {
                return;
            }
            if rs_cb_ac_goal_find(self_, 0x10, AI_GOAL_CAST_SPELL, 0, 0, -1, null_mut(), 0, mt) != -1 {
                return;
            }
        }
        if multiplayer() && !mp_local_player.is_null() && rd::<u32>(mp_local_player, MP_FLAGS) & 1 == 0 {
            return;
        }
        if multiplayer() && !mp_local_player.is_null() && rd::<u32>(mp_local_player, MP_FLAGS) & 1 != 0 && ctype(o) == CHAR_TYPE_PARTY {
            return;
        }
        if rs_cb_ac_cast_effect_track_count() > 2 {
            return;
        }
        set_sflags(self_, sflags(self_) & !0x80);
        let attackers = rs_cb_ac_count_attackers(self_);
        if rs_cb_ac_has_status(o, STATUS_SILENCE) || attackers > 0 {
            give_up(self_);
            return;
        }
        let mut range = 0.0f32;
        if !rs_cb_ac_get_attack_range(o, &mut range) {
            give_up(self_);
            return;
        }
        if rs_cb_ac_get_combat_style(self_) == 5 && ctype(o) != CHAR_TYPE_PARTY {
            let mut n = 0i32;
            let mut self_in = false;
            if ctype(target) == CHAR_TYPE_PARTY {
                let mut i = 0;
                while i < rd::<i32>(rd::<*mut u8>(ai_of(target), AI_GROUP), G_NUM_ENEMIES) {
                    let g = rd::<*mut u8>(ai_of(target), AI_GROUP);
                    let c = rs_cb_ac_living_from_handle(rd::<i32>(g, G_ENEMIES + 4 * i as usize));
                    if c.is_null() {
                        i += 1;
                        continue;
                    }
                    if c == o {
                        self_in = true;
                    }
                    (*bt(lp, n)).character = c;
                    (*bt(lp, n)).dist = rs_cb_ac_distance(pos(o), pos(c));
                    n += 1;
                    if n == 10 {
                        break;
                    }
                    i += 1;
                }
            }
            if n == 0 || !self_in {
                if n == 10 {
                    count(E_HEALER_OVERRUN);
                }
                (*bt(lp, n)).character = o;
                (*bt(lp, n)).dist = 0.0;
                n += 1;
            }
            if n > 0 {
                let mut pick: *mut boss_target = null_mut();
                let spell = rs_ac_choose_support_spell(self_, lp, n, &mut pick);
                if spell != -1 {
                    if pick.is_null() {
                        rs_cb_ac_add_cast_spell(self_, spell, 999999);
                    } else {
                        rs_cb_ac_add_cast_at_target(self_, spell, (*pick).character, 999999);
                    }
                    rs_cb_ac_process_goals(self_);
                    wr::<i32>(self_, AI_PREV_TARGET, handle(target));
                    return;
                }
            }
        }
        let mut pick: *mut boss_target = null_mut();
        let mut n = 0i32;
        if ctype(o) == CHAR_TYPE_PARTY {
            let g = rd::<*mut u8>(self_, AI_GROUP);
            let mut i = 0;
            while i < rd::<i32>(g, G_NUM_ENEMIES) {
                let c = rs_cb_ac_living_from_handle(rd::<i32>(g, G_ENEMIES + 4 * i as usize));
                if !c.is_null() {
                    (*bt(lp, n)).character = c;
                    n += 1;
                }
                i += 1;
            }
        } else if !cur_character.is_null() && !rd::<*mut u8>(ai_of(cur_character), AI_GROUP).is_null() {
            let mut i = 0;
            while i < rd::<i32>(rd::<*mut u8>(ai_of(cur_character), AI_GROUP), G_COUNT) {
                let g = rd::<*mut u8>(ai_of(cur_character), AI_GROUP);
                let c = rs_cb_ac_living_from_handle(rd::<i32>(g, G_MEMBERS + 4 * i as usize));
                if !c.is_null() {
                    // G241 AreaSpellDistances (FIXED_BUILD): the candidate's distance from the caster.
                    (*bt(lp, n)).character = c;
                    (*bt(lp, n)).dist = rs_cb_ac_distance(pos(owner(self_)), pos(c));
                    n += 1;
                }
                i += 1;
            }
        }
        let spell = rs_ac_choose_offensive_spell(self_, lp, n, &mut pick);
        if spell == -1 {
            give_up(self_);
            return;
        }
        wr::<i32>(self_, AI_MODE_TARGET, spell);
        let d = rs_cb_ac_edges(owner(self_), target, false, -1);
        let mt = rd::<i32>(self_, AI_MODE_TARGET);
        if d > rd::<f32>(rs_cb_ac_spell(mt), SP_DISTANCE) {
            rs_ac_combat_approach(self_, target);
            return;
        }
        let mt = rd::<i32>(self_, AI_MODE_TARGET);
        if !pick.is_null() {
            rs_cb_ac_add_cast_at_target(self_, mt, (*pick).character, 999999);
        } else {
            rs_cb_ac_add_cast_spell(self_, mt, 999999);
        }
    }

    // ---- 0x4bfed0 alert_guards_of_target --------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_alert_guards_of_target(self_: Ai, attacker: Ch) {
        count(C_ALERT_GUARDS);
        let o = owner(self_);
        if ctype(o) == CHAR_TYPE_BOSS && rs_cb_ac_species_is_boss_b(species(o)) {
            return;
        }
        rs_cb_ac_retaliate_on_hit(self_, handle(attacker));
        let sentinel = addr_of_mut!(living_list);
        let mut c = rd::<Ch>(sentinel, CH_LIVE_NEXT);
        while c != sentinel {
            if rs_cb_ac_goal_find(ai_of(c), 5, AI_GOAL_PROTECT, 0, 0, handle(owner(self_)), null_mut(), 0, AI_NO_SPELL) >= 0 {
                rs_cb_ac_add_attack(ai_of(c), attacker, 2000);
            }
            c = rd::<Ch>(c, CH_LIVE_NEXT);
        }
    }

    // ---- 0x4bff60 mode_combat_frame -------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ac_mode_combat_frame(self_: Ai) {
        count(C_MODE_COMBAT_FRAME);
        let submode = |s: Ai| rd::<i32>(s, AI_SUBMODE);
        if game_flags & GF_CUTSCENE != 0 && submode(self_) != AIS_TRANSITION {
            return;
        }
        let mut stance_done = false;
        let o = owner(self_);
        if handle(o) == world_mouse_target_handle {
            rs_cb_ac_combat_frames_watched_inc();
        }
        if cflags(o) & CF_SUMMONLIKE != 0 {
            return;
        }
        if ctype(o) == CHAR_TYPE_BOSS {
            rs_cb_ac_boss_ai_frame(self_);
            return;
        }
        let t = rs_cb_ac_living_from_handle(rd::<i32>(self_, AI_TARGET));
        'idle: {
            if submode(self_) != AIS_TRANSITION && (t.is_null() || cflags(t) & CF_HIDDEN != 0) {
                break 'idle;
            }
            'check_owner: {
                if rs_cb_ac_get_team(owner(self_)) == 0 {
                    if t.is_null() {
                        break 'check_owner;
                    }
                    if rs_cb_ac_get_team(t) == 0 && !rs_cb_ac_has_status(t, STATUS_ICE_COFFIN) {
                        rs_cb_ac_go_idle(self_);
                    }
                }
                if !t.is_null() {
                    if sflags(self_) & 0x10 == 0 {
                        if rs_cb_ac_has_status(t, STATUS_SLEEP) || rs_cb_ac_has_status(t, STATUS_ICE_COFFIN) {
                            rs_cb_ac_goals_remove_type1(self_);
                            break 'idle;
                        }
                    }
                    if rd::<u32>(t, CH_OBJ_FLAGS) & 1 == 0 {
                        break 'idle;
                    }
                }
            }
            // check_owner:
            if rd::<u32>(owner(self_), CH_OBJ_FLAGS) & 1 == 0 {
                break 'idle;
            }
            if !t.is_null() {
                if unk7c(self_) != -1 && rs_cb_ac_target_point_count(t) == 0 {
                    wr::<i32>(self_, AI_UNK7C, -1);
                }
                if unk7c(self_) != -1 {
                    let mut bone_pos = vector3::default();
                    let mut bone_orient = [0.0f32; 9];
                    rs_cb_ac_bone_world(t, target_point(t, unk7c(self_)), bone_orient.as_mut_ptr(), &mut bone_pos);
                    *addr_of_mut!(ai_combat_aim_point) = add(bone_pos, v3(t, CH_CENTRE));
                } else {
                    *addr_of_mut!(ai_combat_aim_point) = *pos(t);
                }
            }
            match submode(self_) {
                AIS_TRANSITION => stance_done = rs_ac_combat_toggle_ready_stance(self_),
                AIS_CLOSE_COMBAT => rs_ac_combat_melee_attack(self_, t),
                AIS_GET_CLOSE | AIS_GET_FAR => rs_ac_combat_close_in(self_, t),
                AIS_RANGED_COMBAT => rs_ac_combat_ranged_attack(self_, t),
                AIS_BACKSTAB => rs_ac_combat_close_strike(self_, t),
                AIS_CHOOSE_SPELL => rs_ac_combat_cast_frame(self_, t),
                AIS_22 => {
                    if !rs_cb_ac_follow_path(self_, 0.0) || rs_cb_ac_timer_elapsed_time(timer(self_, AI_TIMER)) > 2500 {
                        rs_ac_combat_approach(self_, t);
                    }
                }
                AIS_CHARGE => rs_ac_combat_follow_and_strike(self_, t),
                _ => {}
            }
            if submode(self_) == AIS_TRANSITION && stance_done {
                if ctype(owner(self_)) == CHAR_TYPE_PARTY {
                    wr::<i32>(self_, AI_PRIORITY, 0);
                }
                if cflags(owner(self_)) & CF_COMBAT_READY == 0 {
                    loop {
                        let g = rs_cb_ac_goal_find(self_, 1, AI_GOAL_ATTACK, 0, 0, -1, null_mut(), 0, AI_NO_SPELL);
                        if g == -1 {
                            break 'idle;
                        }
                        rs_cb_ac_goal_remove(self_, g);
                    }
                }
                if !t.is_null() {
                    rs_ac_combat_approach(self_, t);
                    return;
                }
                break 'idle;
            }
            return;
        }
        // idle:
        rs_cb_ac_go_idle(self_);
    }

    #[allow(dead_code)]
    unsafe fn _unused() -> *const u8 {
        addr_of!(living_list)
    }
}
