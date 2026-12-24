//! Round 3 of the parallel Rust port (2026-12-14): the AI unit of Sum.exe (game/ai.cpp, 0x471ff0-0x475178): the
//! per-entity AI frame (`ai_frame`, `ai_do_frame`, `ai_update_perception`), the `ai_state` members (modes, attack
//! slots, paths, goal wrappers, disabling, direct orders, the savegame record) and the tracked cast effects.
//!
//! Each `rs_ai_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), as read in the clang x64 assembly of the unit (2026-12-14; src/rust/notes/ai.md,
//! "Floats"):
//! - nearly every float operation here is a single operation on two floats (the vector operators round each
//!   component, `x += y`, `x *= y`), which equals the f32 operation; those are written in f32;
//! - `vector3::dot` is `(x*vx + y*vy) + z*vz` in f64, rounded at its return;
//! - path_begin's `dz * dz + dx * dx < 0.0025000002f` is compared unrounded in f64;
//! - cast_effect_track_add: `n * (float)(1/15)` in f64, times 1.5, one rounding (D27201, round 3);
//! - ai_global_init: clang folds the whole cos / sin loop into constants (no call, and no atexit: the handler is
//!   empty); the Rust stores the same 48 floats (`maths::AI_DIRECTIONS`, the bits of the clang object);
//! - ai_do_frame's `acc * 1000 / 500` is folded by clang into `acc * 2` (wrapping), so the Rust does that.
//!
//! All data stays C++'s (ai_prof, cast_effect_tracks, ai_move_flags, ai_move_dir, ai_directions, the characters and
//! their ai_state records). Character, ai_state, ai_goal, char_info, ai_path, obj, Player, mp_player, effect_object,
//! vfx_instance and vfx_base are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/ai_rust.h). Every call out of the unit goes through an `extern "C"` shim
//! `rs_cb_ai_*` (src/decomp/modern/rust_ai.cpp); calls between the unit's own functions are plain Rust calls. The
//! ai_state members take the ai_state as `s`.
//!
//! `cargo test` builds only `maths` and its tests: the game part refers to C++ globals and shims a host test does
//! not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    /// attack_slot_direction's five unit vectors, 72 degrees apart (x, z; y is 0). Any other slot writes nothing.
    pub const SLOT_DIRS: [(f32, f32); 5] = [
        (1.0, 0.0),
        (0.3090169, 0.9510565),
        (-0.8090169, 0.5877852),
        (-0.8090169, -0.5877852),
        (0.3090169, -0.9510565),
    ];

    /// ai_global_init's 16 directions as the clang x64 build stores them (the folded cos / sin loop; bits read from
    /// the unit's object, 2026-12-14).
    pub const AI_DIRECTIONS: [u32; 48] = [
        0x3f800000, 0x00000000, 0x00000000, 0x3f6c835e, 0x00000000, 0x3ec3ef16, 0x3f3504f3, 0x00000000, 0x3f3504f3,
        0x3ec3ef15, 0x00000000, 0x3f6c835e, 0xb33bbd2e, 0x00000000, 0x3f800000, 0xbec3ef18, 0x00000000, 0x3f6c835e,
        0xbf3504f3, 0x00000000, 0x3f3504f3, 0xbf6c835e, 0x00000000, 0x3ec3ef17, 0xbf800000, 0x00000000, 0x34222169,
        0xbf6c8360, 0x00000000, 0xbec3ef0e, 0xbf3504f7, 0x00000000, 0xbf3504f0, 0xbec3ef1a, 0x00000000, 0xbf6c835e,
        0x324cde2e, 0x00000000, 0xbf800000, 0x3ec3ef1b, 0x00000000, 0xbf6c835d, 0x3f3504f7, 0x00000000, 0xbf3504ef,
        0x3f6c8362, 0x00000000, 0xbec3ef06,
    ];

    /// vector3::dot: `x * v.x + y * v.y + z * v.z` evaluated in f64, rounded at the return.
    #[inline(always)]
    pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64) + a[2] as f64 * b[2] as f64) as f32
    }

    /// cast_effect_track_add's time: frames * (float)(1/15) * 1.5, one rounding (D27201).
    #[inline(always)]
    pub fn cast_time(frames: i16) -> f32 {
        ((frames as f64 * (1.0f32 / 15.0f32) as f64) * 1.5) as f32
    }

    /// path_begin's drop test: `dz * dz + dx * dx < 0.0025000002f` in f64.
    #[inline(always)]
    pub fn near_start(dx: f32, dz: f32) -> bool {
        (dz as f64 * dz as f64 + dx as f64 * dx as f64) < 0.0025000002f32 as f64
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn directions_are_the_unit_circle() {
            for i in 0..16 {
                let x = f32::from_bits(AI_DIRECTIONS[i * 3]) as f64;
                let y = f32::from_bits(AI_DIRECTIONS[i * 3 + 1]);
                let z = f32::from_bits(AI_DIRECTIONS[i * 3 + 2]) as f64;
                assert_eq!(y, 0.0);
                let a = i as f64 * core::f64::consts::PI / 8.0;
                assert!((x - a.cos()).abs() < 1e-5 && (z - a.sin()).abs() < 1e-5, "direction {}", i);
            }
        }

        #[test]
        fn slot_dirs_72_degrees() {
            for (i, &(x, z)) in SLOT_DIRS.iter().enumerate() {
                let a = i as f64 * 72.0f64.to_radians();
                assert!((x as f64 - a.cos()).abs() < 1e-6 && (z as f64 - a.sin()).abs() < 1e-6);
            }
        }

        #[test]
        fn cast_time_one_rounding() {
            // The original's value for 15 frames: 15 * 0x3d888889 * 1.5 rounded once (1.5000001f), where two
            // roundings (the old clang form) give 1.5f.
            assert_eq!(cast_time(15).to_bits(), 0x3fc00001);
            assert_eq!(cast_time(0), 0.0);
            let two = (((15.0f64 * (1.0f64 / 15.0)) as f32) as f64 * 1.5) as f32;
            assert_ne!(two.to_bits(), cast_time(15).to_bits());
        }

        #[test]
        fn dot_order() {
            assert_eq!(dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
            assert!(near_start(0.03, 0.03));
            assert!(!near_start(0.06, 0.0));
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use crate::glue::cvtt;
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's names follow it) -------------------------------------------------

    pub const C_CALL_FOR_HELP: usize = 0;
    pub const C_INIT: usize = 1;
    pub const C_SHUTDOWN: usize = 2;
    pub const C_RESET: usize = 3;
    pub const C_RESET_PARTY_MEMBER: usize = 4;
    pub const C_COUNT_ATTACK_SLOTS_USED: usize = 5;
    pub const C_ATTACK_SLOT_DIRECTION: usize = 6;
    pub const C_PICK_ATTACK_SLOT: usize = 7;
    pub const C_CLAIM_ATTACK_SLOT: usize = 8;
    pub const C_OFFSET_POINT_SIDEWAYS: usize = 9;
    pub const C_AI_FRAME: usize = 10;
    pub const C_UPDATE_PERCEPTION: usize = 11;
    pub const C_IS_TRAVELING_SUB0: usize = 12;
    pub const C_IS_TRAVELING_SUB1: usize = 13;
    pub const C_IS_FOLLOWING_LEADER: usize = 14;
    pub const C_IS_COMBAT_E_OR_SNEAK_ATTACK: usize = 15;
    pub const C_IS_ATTACKING: usize = 16;
    pub const C_IS_COMBAT_SUB10: usize = 17;
    pub const C_IS_COMBAT_SUB16_17: usize = 18;
    pub const C_IS_COMBAT_SUB16: usize = 19;
    pub const C_IS_CASTING: usize = 20;
    pub const C_IS_COMBAT_SUB11: usize = 21;
    pub const C_IS_MODE: usize = 22;
    pub const C_SET_MODE: usize = 23;
    pub const C_GET_MODE: usize = 24;
    pub const C_SET_18: usize = 25;
    pub const C_GET_COMBAT_STYLE: usize = 26;
    pub const C_PATH_GET_DESTINATION: usize = 27;
    pub const C_COUNT_ENGAGED_ATTACKERS: usize = 28;
    pub const C_COUNT_ATTACKERS: usize = 29;
    pub const C_CAN_BACKSTAB_TARGET: usize = 30;
    pub const C_GO_INACTIVE: usize = 31;
    pub const C_GO_IDLE: usize = 32;
    pub const C_GO_MOUNT_IDLE: usize = 33;
    pub const C_BEGIN_EMERGE: usize = 34;
    pub const C_CLASS_DIE: usize = 35;
    pub const C_TRAVEL_TO_XYZ: usize = 36;
    pub const C_TRAVEL_TO_POINT: usize = 37;
    pub const C_PATH_BEGIN: usize = 38;
    pub const C_SET_PATH: usize = 39;
    pub const C_PATH_FIND_NEW: usize = 40;
    pub const C_PATH_FIND_APPEND: usize = 41;
    pub const C_PATH_TO: usize = 42;
    pub const C_ADD_TRAVEL: usize = 43;
    pub const C_ADD_ATTACK: usize = 44;
    pub const C_SET_COMBAT_MODE_GOAL: usize = 45;
    pub const C_ADD_CAST_SPELL: usize = 46;
    pub const C_ADD_CAST_AT_TARGET: usize = 47;
    pub const C_ADD_CAST_AT_POINT: usize = 48;
    pub const C_ADD_MOVE_TO: usize = 49;
    pub const C_ADD_MOVE_TO_TIMED: usize = 50;
    pub const C_ADD_SKILL_FROM_BEHIND: usize = 51;
    pub const C_KNOCK_DOWN_LOCAL: usize = 52;
    pub const C_KNOCK_DOWN: usize = 53;
    pub const C_DISABLE_2F_LOCAL: usize = 54;
    pub const C_DISABLE_2F: usize = 55;
    pub const C_DISABLE_31: usize = 56;
    pub const C_ADD_HIDE: usize = 57;
    pub const C_ADD_SNEAK: usize = 58;
    pub const C_ATTACK_TARGET: usize = 59;
    pub const C_ATTACK_TARGET_SUB10: usize = 60;
    pub const C_NET_ATTACK_TARGET: usize = 61;
    pub const C_START_TRAVEL: usize = 62;
    pub const C_CHARGE_TARGET: usize = 63;
    pub const C_TRAVEL_TO_CURRENT_DEST: usize = 64;
    pub const C_ENTER_SNEAKING: usize = 65;
    pub const C_ENTER_HIDING: usize = 66;
    pub const C_SAVE: usize = 67;
    pub const C_LOAD: usize = 68;
    pub const C_GLOBAL_INIT: usize = 69;
    pub const C_DO_FRAME: usize = 70;
    pub const C_ENTER_COMBAT: usize = 71;
    pub const C_IS_DISABLED_2C: usize = 72;
    pub const C_IS_KNOCKED_DOWN: usize = 73;
    pub const C_IS_DISABLED_2E: usize = 74;
    pub const C_IS_DISABLED_ANY: usize = 75;
    pub const C_CAN_BE_KNOCKED_DOWN: usize = 76;
    pub const C_CAST_TRACKS_RESET: usize = 77;
    pub const C_CAST_TRACK_ADD: usize = 78;
    pub const C_CAST_TRACK_COUNT: usize = 79;
    /// Event: set_mode cleared `t->ai.attack_point_users[_unk7c]` with `_unk7c` outside 0..7 (the C++ writes out of
    /// the array there; the Rust writes the same address and counts it).
    pub const E_ATTACK_POINT_OUT_OF_RANGE: usize = 80;
    pub const C_COUNT: usize = 81;

    rs_counters!(rs_ai_counters, AiCounters, C_COUNT);

    // ---- The C++ layouts (64-bit; static_asserts in engine/rust/ai_rust.h) -----------------------------------------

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
    type P = *mut u8; // anything else

    // Character (obj first)
    const OBJ_NEXT: usize = 0x8;
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_LAST_POS: usize = 0x28;
    const CH_CENTRE: usize = 0x34;
    const CH_START_NAVPOINT: usize = 0x40;
    const CH_ORIENT: usize = 0x48;
    const CH_FVEC: usize = 0x48 + 0x18;
    const CH_LAST_ORIENT: usize = 0x6c;
    const MATRIX_SIZE: usize = 0x24;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_FRAMETIME: usize = 0x674;
    const CH_GROUND_LOBJ: usize = 0x6ec;
    const CH_GROUND_FACE: usize = 0x6ee;
    const CH_LAYER: usize = 0x6f0;
    const CH_STANCE_BLEND: usize = 0x6f8;
    const CH_FORWARD_SPEED: usize = 0x6fc;
    const CH_VELOCITY: usize = 0x700;
    const CH_LOCO_BLEND: usize = 0x70c;
    const CH_TARGET_SPEED: usize = 0x710;
    const CH_SLOWDOWN_RATE: usize = 0x714;
    const CH_RUN_SPEED: usize = 0x718;
    const CH_WALK_SPEED: usize = 0x71c;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_CUR_MOVE: usize = 0x738;
    const CH_CUTSCENE_OBJECT: usize = 0x744;
    const CH_MOUNT_LINK: usize = 0x74c;
    const CH_INFO: usize = 0x788;
    const CH_PROP_TAG: usize = 0x790;
    const CH_DEFAULT_PROP_TAG: usize = 0x794;
    // char_info
    const CI_SPECIES: usize = 0x20;
    const CI_SIZE: usize = 0xe4;
    const CI_ALERT_HANDLE: usize = 0x148; // alert_sound.handle
    const CI_NUM_TARGET_POINTS: usize = 0x220; // short
    const CI_DETECTION_RANGE: usize = 0x2c4;
    const CI_FLAGS: usize = 0x300;
    const CI_HEAD_HEIGHT: usize = 0x308;
    // ai_state
    const AI_MODE: usize = 0;
    const AI_SUBMODE: usize = 4;
    const AI_PREV_MODE: usize = 8;
    const AI_PREV_SUBMODE: usize = 0xc;
    const AI_PENDING_MODE: usize = 0x10;
    const AI_PENDING_SUBMODE: usize = 0x14;
    const AI_COMBAT_STYLE: usize = 0x18;
    const AI_TIMER: usize = 0x1c;
    const AI_PRIORITY: usize = 0x38;
    const AI_TIMER3C: usize = 0x3c;
    const AI_TIMER44: usize = 0x44;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TRAVEL_DEST: usize = 0x5c;
    const AI_TARGET: usize = 0x68;
    const AI_PREV_TARGET: usize = 0x6c;
    const AI_UNK7C: usize = 0x84;
    const AI_HANDLE_SLOT: usize = 0x88;
    const AI_MODE_TARGET: usize = 0x8c;
    const AI_UNK88: usize = 0x90;
    const AI_GOALS: usize = 0x98;
    const GOAL_SIZE: usize = 0x38;
    const AI_CUR_GOAL: usize = 0x1b0;
    const AI_EMERGE_MOVE: usize = 0x1b4;
    const AI_UNK198: usize = 0x1b8;
    const AI_TIMER19C: usize = 0x1bc;
    const AI_DISABLE_TIMER: usize = 0x1c0;
    const AI_DISABLE_MS: usize = 0x1c4;
    const AI_GROUP: usize = 0x1c8;
    const AI_UNK1AC: usize = 0x1d0;
    const AI_ATTACKERS: usize = 0x1d4; // 5 x { handle, GameTimer }
    const AI_ATTACK_POINT_USERS: usize = 0x1fc;
    const AI_PATH_STARTED: usize = 0x21c;
    const AI_PATH_STEP: usize = 0x224;
    const AI_UNK204: usize = 0x228;
    const AI_PERCEPTION_TIMER: usize = 0x22c;
    const AI_PATH: usize = 0x238;
    const AI_PATH_START: usize = 0x240;
    const AI_UNK220: usize = 0x24c;
    const AI_TIMER224: usize = 0x250;
    const AI_PATH_TIMER_A: usize = 0x254;
    const AI_PATH_TIMER_B: usize = 0x258;
    const AI_PATH_FLAGS: usize = 0x25c; // ubyte
    // ai_goal
    const G_TYPE: usize = 0;
    const G_FLAGS: usize = 4;
    const G_ID: usize = 8;
    const G_TIME: usize = 0xc;
    const G_PRIORITY: usize = 0x10;
    const G_POS: usize = 0x14;
    const G_LAYER: usize = 0x20;
    const G_SPELL: usize = 0x24;
    const G_TARGET: usize = 0x28;
    const G_ARG: usize = 0x2c;
    const G_PATH: usize = 0x30;
    // ai_path
    const PATH_POS: usize = 0;
    const PATH_LAYER: usize = 0xc;
    const PATH_NEXT: usize = 0x28;
    // Player, mp_player
    const PL_MP_OWNER: usize = 0x20;
    const MP_FLAGS: usize = 0x18;
    const MP_MOVE_UPDATE_TIMER: usize = 0x70;
    // effect_object, vfx_instance, vfx_base
    const FX_INSTANCE: usize = 0xb8;
    const VI_ID_BITS: usize = 0;
    const VB_NUM_FRAMES: usize = 0x12; // short
    // ai_profile (ai_prof)
    const PROF_AVG: usize = 0x4;
    const PROF_TIMER: usize = 0x28;
    const PROF_ACC: usize = 0x2c;
    // ai_prof_counters fields (ints)
    const PC_PATH: usize = 0;
    const PC_DO_FRAME: usize = 4;
    const PC_FRAME: usize = 8;
    const PC_FRAME_B: usize = 0xc;
    const PC_FRAME_C: usize = 0x10;
    const PC_THINK_A: usize = 0x14;
    const PC_THINK_B: usize = 0x18;
    const PC_THINK_C: usize = 0x1c;
    const PC_THINK_D: usize = 0x20;

    // Constants of the unit.
    const CHAR_TYPE_NPC: i32 = 4;
    const CHAR_TYPE_MONSTER: i32 = 5;
    const CHAR_TYPE_PARTY: i32 = 7;
    const CHAR_TYPE_BOSS: i32 = 9;
    const AI_STATE_INACTIVE: i32 = 0;
    const AI_STATE_IDLE: i32 = 1;
    const AI_STATE_TRAVELING: i32 = 2;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_CAST_SPELL: i32 = 4;
    const AI_STATE_SUMMONING: i32 = 6;
    const AI_STATE_DISABLED: i32 = 8;
    const AI_STATE_HIDING: i32 = 9;
    const AI_STATE_SNEAKING: i32 = 10;
    const AI_STATE_MOUNT_IDLE: i32 = 12;
    const AIS_ENTER_HIDING: i32 = 0x09;
    const AIS_LEAVE_HIDING: i32 = 0x0b;
    const AIS_ENTER_SNEAKING: i32 = 0x0c;
    const AIS_LEAVE_SNEAKING: i32 = 0x0d;
    const AIS_TRANSITION: i32 = 0x0e;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_RANGED_COMBAT: i32 = 0x10;
    const AIS_BACKSTAB: i32 = 0x11;
    const AIS_CHOOSE_SPELL: i32 = 0x15;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_GET_FAR: i32 = 0x17;
    const AIS_HIDE_UNTIL_VULNERABLE: i32 = 0x1d;
    const AIS_TRIPPED_FALL: i32 = 0x2c;
    const AIS_TRIPPED_DOWN: i32 = 0x2d;
    const AIS_TRIPPED_UP: i32 = 0x2e;
    const AIS_PUSHED: i32 = 0x2f;
    const AIS_STUNNED: i32 = 0x31;
    const AIS_CHARGE: i32 = 0x3f;
    const AI_DIRECT_PRIORITY: i32 = 999999;
    const AI_NO_SPELL: i32 = 0x6c;
    const AI_GOAL_ATTACK: i32 = 1;
    const AI_GOAL_FOLLOW: i32 = 2;
    const AI_GOAL_CAST_SPELL: i32 = 3;
    const AI_GOAL_CAST_TARGETED: i32 = 4;
    const AI_GOAL_CAST_LOCATION: i32 = 5;
    const AI_GOAL_SWITCH_COMBAT: i32 = 6;
    const AI_GOAL_PATHFIND: i32 = 9;
    const AI_GOAL_GOTO_NAVPOINT: i32 = 12;
    const AI_GOAL_WANDER: i32 = 13;
    const AI_GOAL_BACKSTAB: i32 = 14;
    const AI_GOAL_SNEAK: i32 = 15;
    const AI_GOAL_HIDE: i32 = 16;
    const AI_FLAG_PLAYER_CONTROL: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_SUMMON: u32 = 0x100;
    const CIF_NO_TRIP: u32 = 0x8;
    const CIF_NO_PUSH: u32 = 0x10;
    const CIF_NO_BACKSTAB: u32 = 0x20;
    const STATUS_PARALYZE: i32 = 10;
    const SPECIES_LUMINAR: i32 = 0x51;
    const GF_SINGLE_PLAYER: i32 = 0x1;
    const GF_MULTIPLAYER: i32 = 0x2;
    const GF_CUTSCENE: i32 = 0x20;
    const MP_PF_TRAVELING: u32 = 0x8;
    const MP_PF_WAS_TRAVELING: u32 = 0x10;
    const MAX_CAST_EFFECT_TRACKS: usize = 5;
    const AI_PROF_PERIOD: i32 = 500;
    const NUM_AI_STATES: usize = 13;

    // ---- The C++ globals ------------------------------------------------------------------------------------------

    extern "C" {
        static mut game_flags: i32;
        static mut cutscene_active_count: i32;
        static mut cutscene_frametime: f32;
        static mut reported_frametime: f32;
        static mut ai_move_flags: u32;
        static mut ai_move_dir: vector3;
        static mut slowdown_scaler: f32;
        static mut living_list: u8; // the sentinel Character (only its address and live_next are used)
        static mut cur_character: Ch;
        static mut mp_local_player: P;
        static mut world_mouse_target_handle: i32;
        static mut ai_prof: u8; // ai_profile (0x50 bytes)
        static mut ai_do_frame_active: bool;
        static mut cast_effect_tracks: [CastTrack; MAX_CAST_EFFECT_TRACKS];
        static mut obj_active_list: u8; // the sentinel obj
        static mut num_ai_species_styles: i32;
        static mut ai_species_styles: [SpeciesStyle; 14];
        static mut ai_directions: [vector3; 16];
        static mut ai_mode_frame_counts: [i32; NUM_AI_STATES];
    }

    #[repr(C)]
    pub struct CastTrack {
        spell: i32,
        handle: i32,
        time: f32,
    }
    const _: () = assert!(core::mem::size_of::<CastTrack>() == 0xc);
    #[repr(C)]
    pub struct SpeciesStyle {
        species: i32,
        style: i32,
    }

    // ---- The shims (modern/rust_ai.cpp) ----------------------------------------------------------------------------

    extern "C" {
        #[cfg_attr(feature = "retired_ai", link_name = "rs_living_from_handle")] fn rs_cb_ai_living_from_handle(h: i32) -> Ch;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_player_from_handle")] fn rs_cb_ai_player_from_handle(h: i32) -> P;
        fn rs_cb_ai_sound_play_3d_at(sound: i32, pos: *const vector3);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_records_get_team")] fn rs_cb_ai_get_team(c: Ch) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_get_mount")] fn rs_cb_ai_get_mount(c: Ch) -> Ch;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_get_rider")] fn rs_cb_ai_get_rider(c: Ch) -> Ch;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_records_is_enemy")] fn rs_cb_ai_is_enemy(c: Ch, t: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_distance_between_edges")] fn rs_cb_ai_distance_between_edges(c: Ch, t: Ch, a: bool, b: i32) -> f32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_vq_distance")] fn rs_cb_ai_distance(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_ai_add_goal9")] fn rs_cb_ai_add_goal9(c: Ch, pos: *mut vector3, layer: i32, priority: i32, a: bool);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_set_6ac")] fn rs_cb_ai_set_6ac(c: Ch, v: f32);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_update_locomotion_anim")] fn rs_cb_ai_update_locomotion_anim(c: Ch);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_object_life_process_anim")] fn rs_cb_ai_process_anim(c: Ch, ft: f32);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_find_move")] fn rs_cb_ai_find_move(c: Ch, category: i32, id: i32) -> P;
        fn rs_cb_ai_play_move_emerge(c: Ch, m: P) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_harm_kill")] fn rs_cb_ai_kill(c: Ch, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_records_set_flag")] fn rs_cb_ai_set_flag_2_4(c: Ch, arg: i32);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_set_speed_scale")] fn rs_cb_ai_set_speed_scale(c: Ch, speed: f32, now: bool);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_harm_has_status")] fn rs_cb_ai_has_status(c: Ch, id: i32) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_ai_suspended")] fn rs_cb_ai_suspended(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_motion_ai_move_frame")] fn rs_cb_ai_move_frame(c: Ch, flags: i32, dir: *mut vector3) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_harm_on_death")] fn rs_cb_ai_on_death(c: Ch);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_char_records_get_name")] fn rs_cb_ai_get_name(c: Ch) -> *const u8;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_ls_core_name_hash_nocase")] fn rs_cb_ai_name_hash_nocase(name: *const u8) -> i32;
        fn rs_cb_ai_combat_set_target(owner: Ch, t: Ch);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_ai_timer_set(t: P, ms: i32);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn rs_cb_ai_timer_set_random(t: P, min_ms: i32, max_ms: i32);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_ai_timer_elapsed(t: P) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_gt_GetRemainingTime")] fn rs_cb_ai_timer_remaining(t: P) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_cb_ai_timer_elapsed_time(t: P) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_gt_invalidate")] fn rs_cb_ai_timer_invalidate(t: P);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_gt_reset")] fn rs_cb_ai_timer_reset(t: P);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_rt_valid")] fn rs_cb_ai_rtimer_valid(t: P) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_rt_elapsed")] fn rs_cb_ai_rtimer_elapsed(t: P) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_rt_SetTimeout")] fn rs_cb_ai_rtimer_set(t: P, ms: i32);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_game_misc_handle_slot_release")] fn rs_cb_ai_handle_slot_release(h: i32);
        fn rs_cb_ai_mp_send_swi_hide(c: Ch);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_player_start_skill_cooldown")] fn rs_cb_ai_player_start_skill_cooldown(c: Ch, skill: i32);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_engine_misc_frand_range")] fn rs_cb_ai_frand_range(lo: f32, hi: f32) -> f32;
        fn rs_cb_ai_mp_send_new_path(c: Ch);
        fn rs_cb_ai_mp_broadcast_ai_disable(c: Ch, kind: i32, ms: i32);
        fn rs_cb_ai_mp_send_swi_2dir();
        fn rs_cb_ai_mp_send_obj_update(c: Ch, a: i32);
        fn rs_cb_ai_mp_send_swi_ndir();
        #[cfg_attr(feature = "retired_ai", link_name = "rs_boss_ai_unload")] fn rs_cb_ai_boss_ai_unload(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_boss_ai_load")] fn rs_cb_ai_boss_ai_load(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_boss_ai_check_stage")] fn rs_cb_ai_boss_ai_check_stage(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_boss_ai_idle_dispatch")] fn rs_cb_ai_boss_ai_idle_dispatch(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_boss_species_mounted_stage")] fn rs_cb_ai_boss_species_mounted_stage(species: i32) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_boss_ai_do_frame_hook")] fn rs_cb_ai_boss_ai_do_frame_hook(c: Ch);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_ai_path_free")] fn rs_cb_ai_path_free(p: P);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_ai_path_find")] fn rs_cb_ai_path_find(from: *const vector3, fl: i32, to: *mut vector3, tl: i32, size: i32, bias: f32) -> P;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_character_uses_pathfinding")] fn rs_cb_ai_uses_pathfinding(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_path_assets_pathfinding_init")] fn rs_cb_ai_pathfinding_init();
        #[cfg_attr(feature = "retired_ai", link_name = "rs_goals_doors_goals_clear")] fn rs_cb_ai_goals_clear(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_goals_doors_goal_find")] fn rs_cb_ai_goal_find(s: Ai, mask: i32, ty: i32, a: i32, b: i32, c: i32, d: *mut vector3, e: i32, f: i32) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_goals_doors_goal_remove")] fn rs_cb_ai_goal_remove(s: Ai, slot: i32) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_goals_doors_goal_alloc")] fn rs_cb_ai_goal_alloc(s: Ai, ty: i32, pr: i32, fl: u32, t: i32, pos: *mut vector3, layer: i32, spell: i32) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_goals_doors_goal_add")] fn rs_cb_ai_goal_add(s: Ai, ty: i32, pr: i32, fl: u32, t: i32, pos: *mut vector3, layer: i32, spell: i32, arg: f32) -> i32;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_goals_doors_goals_remove_type1")] fn rs_cb_ai_goals_remove_type1(s: Ai);
        fn rs_cb_ai_hud_knocked_down();
        #[cfg_attr(feature = "retired_ai", link_name = "rs_fx_fx_end_owned")] fn rs_cb_ai_fx_end_owned(h: i32, destroy: i32);
        fn rs_cb_ai_print_class_die(dies: bool);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_think")] fn rs_cb_ai_think(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_am_mode_hiding_frame")] fn rs_cb_ai_mode_hiding_frame(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_am_mode_sneaking_frame")] fn rs_cb_ai_mode_sneaking_frame(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_am_mode_traveling_frame")] fn rs_cb_ai_mode_traveling_frame(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_ac_mode_combat_frame")] fn rs_cb_ai_mode_combat_frame(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_am_mode_cast_spell_frame")] fn rs_cb_ai_mode_cast_spell_frame(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_am_summon_emerge_update")] fn rs_cb_ai_summon_emerge_update(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_am_mode_disabled_frame")] fn rs_cb_ai_mode_disabled_frame(s: Ai);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_goals_doors_character_is_locally_controlled")] fn rs_cb_ai_is_locally_controlled(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_mem_time_timer_get")] fn rs_cb_ai_timer_get(scale: i32) -> i32;
        fn rs_cb_ai_get_bounding_sphere(c: Ch, centre: *mut vector3, radius: *mut f32);
        fn rs_cb_ai_unrotate(v: *mut vector3, c: Ch);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_gr3d_cull_sphere")] fn rs_cb_ai_gr_cull_sphere(centre: *const vector3, radius: f32, ignore_far: bool) -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_vq_v3_normalize")] fn rs_cb_ai_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_vq_v3_normalize_safe")] fn rs_cb_ai_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_vq_v3_zero")] fn rs_cb_ai_zero(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai", link_name = "rs_game_misc_cutscene_script_is_active")] fn rs_cb_ai_cutscene_script_is_active() -> bool;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_ai_groups_frame")] fn rs_cb_ai_groups_frame();
        #[cfg_attr(feature = "retired_ai", link_name = "rs_fx_obj_from_handle_b")] fn rs_cb_ai_obj_from_handle_b(h: i32) -> P;
        #[cfg_attr(feature = "retired_ai", link_name = "rs_effect_mem_effect_get_base")] fn rs_cb_ai_effect_get_base(index: i32) -> P;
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
    unsafe fn v3(p: *const u8, off: usize) -> vector3 {
        rd::<vector3>(p, off)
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
    unsafe fn pos(c: Ch) -> *mut vector3 {
        at::<vector3>(c, CH_POS)
    }
    #[inline(always)]
    unsafe fn live_next(c: Ch) -> Ch {
        rd::<Ch>(c, CH_LIVE_NEXT)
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
    unsafe fn mode(s: Ai) -> i32 {
        rd::<i32>(s, AI_MODE)
    }
    #[inline(always)]
    unsafe fn submode(s: Ai) -> i32 {
        rd::<i32>(s, AI_SUBMODE)
    }
    #[inline(always)]
    unsafe fn timer(s: Ai, off: usize) -> P {
        s.add(off)
    }
    #[inline(always)]
    unsafe fn path(s: Ai) -> P {
        rd::<P>(s, AI_PATH)
    }
    #[inline(always)]
    unsafe fn set_path_field(s: Ai, p: P) {
        wr::<P>(s, AI_PATH, p)
    }
    #[inline(always)]
    unsafe fn path_flags_and(s: Ai, m: u8) {
        wr::<u8>(s, AI_PATH_FLAGS, rd::<u8>(s, AI_PATH_FLAGS) & m)
    }
    #[inline(always)]
    unsafe fn path_flags_or(s: Ai, m: u8) {
        wr::<u8>(s, AI_PATH_FLAGS, rd::<u8>(s, AI_PATH_FLAGS) | m)
    }
    #[inline(always)]
    unsafe fn living_head() -> Ch {
        addr_of_mut!(living_list)
    }
    #[inline(always)]
    unsafe fn prof_acc(off: usize) -> *mut i32 {
        at::<i32>(addr_of_mut!(ai_prof), PROF_ACC + off)
    }
    #[inline(always)]
    unsafe fn prof_add(off: usize, v: i32) {
        let p = prof_acc(off);
        *p = (*p).wrapping_add(v);
    }
    #[inline(always)]
    unsafe fn mp_is_host() -> bool {
        (game_flags & 2) != 0 && !mp_local_player.is_null() && (rd::<u32>(mp_local_player, MP_FLAGS) & 1) != 0
    }
    #[inline(always)]
    fn vsub(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    #[inline(always)]
    fn vadd(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    fn vmul(a: vector3, s: f32) -> vector3 {
        vector3 { x: a.x * s, y: a.y * s, z: a.z * s }
    }
    #[inline(always)]
    fn vdot(a: vector3, b: vector3) -> f32 {
        maths::dot([a.x, a.y, a.z], [b.x, b.y, b.z])
    }
    /// Character::get_center (inline: each component one rounded add).
    #[inline(always)]
    unsafe fn get_center(c: Ch) -> vector3 {
        vadd(v3(c, CH_POS), v3(c, CH_CENTRE))
    }
    #[inline(always)]
    unsafe fn goal(s: Ai, i: i32) -> *mut u8 {
        s.add(AI_GOALS).offset(i as isize * GOAL_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn attacker(s: Ai, i: i32) -> *mut u8 {
        s.add(AI_ATTACKERS).offset(i as isize * 8)
    }

    // ---- ai_state ---------------------------------------------------------------------------------------------------

    /// 0x472200 ai_state::call_for_help.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_call_for_help(s: Ai) {
        count(C_CALL_FOR_HELP);
        let o = owner(s);
        let snd = rd::<i32>(info(o), CI_ALERT_HANDLE);
        if snd == -1 {
            return;
        }
        rs_cb_ai_sound_play_3d_at(snd, pos(owner(s)));
        if ctype(owner(s)) != CHAR_TYPE_MONSTER {
            return;
        }
        let team = rs_cb_ai_get_team(owner(s));
        let head = living_head();
        let mut c = live_next(head);
        while c != head {
            if c != owner(s) {
                // `(get_team() == team) & (type == 5)`: both sides evaluated.
                let same = rs_cb_ai_get_team(c) == team;
                if same & (ctype(c) == CHAR_TYPE_MONSTER) {
                    let ca = ai_of(c);
                    if !rs_ai_is_mode(ca, AI_STATE_COMBAT, -1) && rd::<i32>(ca, AI_TARGET) == -1 {
                        let o = owner(s);
                        let d = rs_cb_ai_distance(pos(o), pos(c));
                        if d < rd::<f32>(info(owner(s)), CI_DETECTION_RANGE) {
                            let o = owner(s);
                            rs_cb_ai_add_goal9(c, pos(o), layer(o), 1000, true);
                        }
                    }
                }
            }
            c = live_next(c);
        }
    }

    /// 0x472380 ai_state::init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_init(s: Ai) {
        count(C_INIT);
        wr::<Ch>(s, AI_OWNER, null_mut());
        rs_ai_set_mode(s, -1, -1);
        wr::<i32>(s, AI_COMBAT_STYLE, -1);
        rs_cb_ai_timer_set(timer(s, AI_TIMER3C), 0);
        rs_cb_ai_timer_set_random(timer(s, AI_PERCEPTION_TIMER), 0, 50);
        rs_cb_ai_timer_set(timer(s, AI_TIMER224), 0);
        set_path_field(s, null_mut());
        wr::<i32>(s, AI_UNK220, -1);
        set_sflags(s, 0);
        for i in 0..5 {
            let g = goal(s, i);
            wr::<i32>(g, G_TYPE, 0);
            wr::<i32>(g, G_PRIORITY, -1);
            wr::<u32>(g, G_FLAGS, 0);
            wr::<P>(g, G_PATH, null_mut());
        }
        wr::<i32>(s, AI_HANDLE_SLOT, -1);
        wr::<P>(s, AI_GROUP, null_mut());
        wr::<i32>(s, AI_UNK1AC, 0);
        wr::<i32>(s, AI_UNK7C, -1);
        for i in 0..5 {
            wr::<i32>(attacker(s, i), 0, -1);
        }
        for i in 0..8 {
            wr::<i32>(s, AI_ATTACK_POINT_USERS + 4 * i, -1);
        }
    }

    /// 0x472420 ai_state::shutdown.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_shutdown(s: Ai) {
        count(C_SHUTDOWN);
        rs_cb_ai_path_free(path(s));
        if !owner(s).is_null() {
            rs_cb_ai_boss_ai_unload(s);
        }
    }

    /// 0x472450 ai_state::reset.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_reset(s: Ai) {
        count(C_RESET);
        if ctype(owner(s)) == CHAR_TYPE_BOSS || rd::<i32>(info(owner(s)), CI_SPECIES) == SPECIES_LUMINAR {
            rs_cb_ai_boss_ai_load(s);
        }
        rs_ai_go_idle(s);
        rs_cb_ai_goals_clear(s);
        let styles = addr_of!(ai_species_styles) as *const SpeciesStyle;
        let mut i = 0;
        while i < num_ai_species_styles {
            let st = &*styles.offset(i as isize);
            if rd::<i32>(info(owner(s)), CI_SPECIES) == st.species {
                wr::<i32>(s, AI_COMBAT_STYLE, st.style);
                break;
            }
            i += 1;
        }
        for i in 0..5 {
            wr::<i32>(attacker(s, i), 0, -1);
            rs_cb_ai_timer_reset(attacker(s, i).add(4));
        }
        for i in 0..8 {
            wr::<i32>(s, AI_ATTACK_POINT_USERS + 4 * i, -1);
        }
        rs_cb_ai_path_free(path(s));
        set_path_field(s, null_mut());
        wr::<i32>(s, AI_UNK204, 0);
        let o = owner(s);
        wr::<f32>(o, CH_LOCO_BLEND, 0.0);
        wr::<f32>(o, CH_TARGET_SPEED, 0.0);
        wr::<vector3>(o, CH_LAST_POS, v3(o, CH_POS));
        core::ptr::copy(o.add(CH_ORIENT), o.add(CH_LAST_ORIENT), MATRIX_SIZE);
        wr::<f32>(o, CH_FORWARD_SPEED, 0.0);
        rs_cb_ai_zero(at::<vector3>(o, CH_VELOCITY));
        let o = owner(s);
        wr::<f32>(o, CH_FRAMETIME, 0.0);
        wr::<P>(o, CH_CUR_MOVE, null_mut());
        wr::<i32>(o, CH_CUR_ANIM, -1);
        wr::<f32>(o, CH_STANCE_BLEND, 1.0);
        rs_cb_ai_update_locomotion_anim(o);
        wr::<i32>(s, AI_CUR_GOAL, 0);
        wr::<i32>(s, AI_TARGET, -1);
        wr::<i32>(s, AI_PREV_TARGET, -1);
        wr::<i32>(s, AI_UNK198, -1);
        wr::<i32>(s, AI_UNK88, -1);
        rs_cb_ai_timer_set(timer(s, AI_TIMER19C), 0);
    }

    /// 0x4725e0 ai_state::reset_party_member.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_reset_party_member(s: Ai) {
        count(C_RESET_PARTY_MEMBER);
        if ctype(owner(s)) != CHAR_TYPE_PARTY {
            return;
        }
        rs_cb_ai_path_free(path(s));
        set_path_field(s, null_mut());
        wr::<i32>(s, AI_CUR_GOAL, 0);
        rs_cb_ai_goals_clear(s);
        rs_ai_reset(s);
        let o = owner(s);
        wr::<P>(o, CH_START_NAVPOINT, null_mut());
        wr::<f32>(o, CH_STANCE_BLEND, 1.0);
        wr::<i32>(o, CH_PROP_TAG, rd::<i32>(o, CH_DEFAULT_PROP_TAG));
        set_cflags(o, cflags(o) & !0x1);
        set_cflags(o, cflags(o) & !0x100000);
        set_cflags(o, cflags(o) & !0x400);
        wr::<i16>(o, CH_GROUND_FACE, -1);
        wr::<i16>(o, CH_GROUND_LOBJ, -1);
    }

    /// 0x4726a0 ai_state::count_attack_slots_used.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_count_attack_slots_used(s: Ai) -> i32 {
        count(C_COUNT_ATTACK_SLOTS_USED);
        let mut n = 0;
        for i in 0..5 {
            if !rs_cb_ai_living_from_handle(rd::<i32>(attacker(s, i), 0)).is_null() {
                n += 1;
            }
        }
        n
    }

    unsafe fn slot_direction(out: *mut vector3, slot: i32) {
        if (0..5).contains(&slot) {
            let (x, z) = maths::SLOT_DIRS[slot as usize];
            (*out).x = x;
            (*out).y = 0.0;
            (*out).z = z;
        }
    }

    /// 0x4726d0 ai_state::attack_slot_direction (this unused; another slot writes nothing).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_attack_slot_direction(_s: Ai, out: *mut vector3, slot: i32) {
        count(C_ATTACK_SLOT_DIRECTION);
        slot_direction(out, slot);
    }

    /// 0x472780 ai_state::pick_attack_slot.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_pick_attack_slot(s: Ai, attacker_c: Ch) -> i32 {
        count(C_PICK_ATTACK_SLOT);
        let me = get_center(owner(s));
        let him = get_center(attacker_c);
        let dir = vsub(him, me);
        let mut best = -999.9f32;
        let mut best_slot = 0;
        let mut sd = vector3::default();
        for i in 0..5 {
            count(C_ATTACK_SLOT_DIRECTION);
            slot_direction(&mut sd, i);
            let d = vdot(sd, dir);
            if d > best {
                best = d;
                best_slot = i;
            }
        }
        best_slot
    }

    /// 0x472840 ai_state::claim_attack_slot.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_claim_attack_slot(s: Ai, self_c: Ch, attacker_c: Ch, ms_in: i32, slot_in: i32) {
        count(C_CLAIM_ATTACK_SLOT);
        let mut ms = ms_in;
        let mut slot = slot_in;
        if !rs_cb_ai_get_rider(attacker_c).is_null() {
            return;
        }
        for i in 0..5 {
            let a = attacker(s, i);
            if rd::<i32>(a, 0) == handle(attacker_c) {
                wr::<i32>(a, 0, -1);
                let rem = rs_cb_ai_timer_remaining(a.add(4));
                if rem >= 0 && rem < ms {
                    ms = rem;
                }
            }
        }
        if slot == -1 {
            let mut best_slot = -1;
            let mut best = -999.9f32;
            let me = get_center(self_c);
            let him = get_center(attacker_c);
            let dir = vsub(him, me);
            let mut sd = vector3::default();
            for i in 0..5 {
                count(C_ATTACK_SLOT_DIRECTION);
                slot_direction(&mut sd, i);
                let d = vdot(sd, dir);
                if d > best {
                    best = d;
                    best_slot = i;
                }
            }
            slot = best_slot;
        }
        if !(0..5).contains(&slot) {
            return;
        }
        let a = attacker(s, slot);
        if !rs_cb_ai_living_from_handle(rd::<i32>(a, 0)).is_null() && rs_cb_ai_timer_remaining(a.add(4)) <= ms {
            return;
        }
        wr::<i32>(a, 0, handle(attacker_c));
        rs_cb_ai_timer_set(a.add(4), ms);
    }

    /// 0x4729b0 ai_state::offset_point_sideways: travel_dest.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_offset_point_sideways(s: Ai, p: *const vector3, offset: *const vector3) {
        count(C_OFFSET_POINT_SIDEWAYS);
        let mut d = vsub(*p, v3(owner(s), CH_POS));
        d.y = 0.0;
        rs_cb_ai_normalize(&mut d);
        let side = vmul(vector3 { x: d.z, y: 0.0, z: -d.x }, (*offset).x);
        let dest = vsub(vadd(v3(owner(s), CH_POS), vmul(d, (*offset).z)), side);
        wr::<vector3>(s, AI_TRAVEL_DEST, dest);
    }

    // ---- The per-entity frame -----------------------------------------------------------------------------------------

    /// 0x472a90 ai_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_frame(c: Ch) {
        count(C_AI_FRAME);
        // profile_label: an empty object (vsdk/os/profile.h), nothing to port.
        let p = rs_cb_ai_player_from_handle(handle(c));
        if (game_flags & GF_MULTIPLAYER) != 0 && ctype(c) == CHAR_TYPE_PARTY {
            let m = rd::<P>(p, PL_MP_OWNER);
            let f = rd::<u32>(m, MP_FLAGS);
            if f & MP_PF_TRAVELING != 0 {
                wr::<u32>(m, MP_FLAGS, f | MP_PF_WAS_TRAVELING);
            } else {
                wr::<u32>(m, MP_FLAGS, f & !MP_PF_WAS_TRAVELING);
            }
            let m = rd::<P>(p, PL_MP_OWNER);
            wr::<u32>(m, MP_FLAGS, rd::<u32>(m, MP_FLAGS) & !MP_PF_TRAVELING);
        }
        let t_start = rs_cb_ai_timer_get(1000000);
        let h = handle(c);
        let ai = ai_of(c);
        ai_move_flags = 0;
        if rs_cb_ai_suspended(c) {
            return;
        }
        let ft = if cutscene_active_count != 0 && (cflags(c) & 0x800) == 0 { cutscene_frametime } else { reported_frametime };
        wr::<f32>(c, CH_FRAMETIME, rd::<f32>(c, CH_FRAMETIME) + ft);
        if rs_ai_update_perception(c) {
            return;
        }
        if (cflags(owner(ai)) & 0x400) != 0 && rs_cb_ai_timer_elapsed(timer(ai, AI_TIMER44)) {
            rs_ai_add_sneak(ai);
        }
        if (cflags(c) & CF_HIDDEN) != 0 && ctype(c) != CHAR_TYPE_BOSS {
            rs_ai_go_idle(ai);
            rs_ai_go_inactive(ai);
        }
        if (game_flags & GF_SINGLE_PLAYER) != 0 || rs_cb_ai_is_locally_controlled(c) {
            rs_cb_ai_think(ai);
        }
        let md = rs_ai_get_mode(ai);
        if ctype(c) == CHAR_TYPE_BOSS {
            rs_cb_ai_boss_ai_check_stage(ai);
        }
        let ml = rd::<i32>(c, CH_MOUNT_LINK);
        if ml != -1 && rs_cb_ai_living_from_handle(ml).is_null() {
            wr::<i32>(c, CH_MOUNT_LINK, -1);
        }
        match md {
            AI_STATE_IDLE | AI_STATE_INACTIVE | AI_STATE_MOUNT_IDLE => {
                if md == AI_STATE_IDLE {
                    if ctype(c) == CHAR_TYPE_BOSS {
                        rs_cb_ai_boss_ai_idle_dispatch(ai);
                    } else if (cflags(c) & CF_SUMMON) != 0
                        && (sflags(ai) & 0x200) != 0
                        && rs_cb_ai_timer_elapsed(timer(ai, AI_DISABLE_TIMER))
                    {
                        rs_ai_begin_emerge(ai);
                        rs_cb_ai_timer_invalidate(timer(ai, AI_DISABLE_TIMER));
                        set_sflags(ai, sflags(ai) & !0x200);
                    }
                }
                if rs_cb_ai_is_locally_controlled(c) {
                    rs_cb_ai_set_6ac(c, 0.0);
                }
            }
            AI_STATE_HIDING => rs_cb_ai_mode_hiding_frame(ai),
            AI_STATE_SNEAKING => rs_cb_ai_mode_sneaking_frame(ai),
            AI_STATE_TRAVELING => rs_cb_ai_mode_traveling_frame(ai),
            AI_STATE_COMBAT => rs_cb_ai_mode_combat_frame(ai),
            AI_STATE_CAST_SPELL => rs_cb_ai_mode_cast_spell_frame(ai),
            AI_STATE_SUMMONING => rs_cb_ai_summon_emerge_update(ai),
            AI_STATE_DISABLED => rs_cb_ai_mode_disabled_frame(ai),
            _ => {}
        }
        if (cflags(c) & 0x400) != 0 && !rs_ai_is_mode(ai, AI_STATE_SNEAKING, -1) {
            rs_cb_ai_mode_sneaking_frame(ai);
        }
        let t0 = rs_cb_ai_timer_get(1000000);
        if (sflags(ai) & 0x10000000) != 0 {
            wr::<f32>(c, CH_SLOWDOWN_RATE, rd::<f32>(c, CH_SLOWDOWN_RATE) * slowdown_scaler);
            rs_cb_ai_move_frame(c, ai_move_flags as i32, addr_of_mut!(ai_move_dir));
        } else {
            rs_cb_ai_move_frame(c, ai_move_flags as i32, null_mut());
        }
        let t1 = rs_cb_ai_timer_get(1000000);
        if (game_flags & GF_MULTIPLAYER) != 0 && ctype(c) == CHAR_TYPE_PARTY {
            let m = rd::<P>(p, PL_MP_OWNER);
            if rs_ai_is_traveling_sub1(ai) {
                wr::<u32>(m, MP_FLAGS, rd::<u32>(m, MP_FLAGS) | MP_PF_TRAVELING);
            } else {
                wr::<u32>(m, MP_FLAGS, rd::<u32>(m, MP_FLAGS) & !MP_PF_TRAVELING);
            }
            if c == cur_character {
                let lp = mp_local_player;
                if rd::<u32>(lp, MP_FLAGS) & MP_PF_TRAVELING != 0 {
                    if rd::<u32>(mp_local_player, MP_FLAGS) & MP_PF_WAS_TRAVELING == 0 {
                        rs_cb_ai_mp_send_swi_2dir();
                        rs_cb_ai_timer_set(mp_local_player.add(MP_MOVE_UPDATE_TIMER), 100);
                    }
                    if rs_cb_ai_timer_elapsed(mp_local_player.add(MP_MOVE_UPDATE_TIMER)) {
                        rs_cb_ai_mp_send_obj_update(cur_character, 0);
                        rs_cb_ai_timer_set(mp_local_player.add(MP_MOVE_UPDATE_TIMER), 100);
                    }
                } else if rd::<u32>(lp, MP_FLAGS) & MP_PF_WAS_TRAVELING != 0 {
                    rs_cb_ai_mp_send_swi_ndir();
                }
            }
        }
        rs_cb_ai_on_death(c);
        let t2 = rs_cb_ai_timer_get(1000000);
        prof_add(PC_FRAME, t1.wrapping_sub(t0));
        if h == world_mouse_target_handle {
            prof_add(PC_FRAME_B, t2.wrapping_sub(t_start));
            prof_add(PC_FRAME_C, t1.wrapping_sub(t0));
        }
    }

    /// 0x472e80 ai_update_perception: true skips the rest of the character's AI this frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_update_perception(c: Ch) -> bool {
        count(C_UPDATE_PERCEPTION);
        let ai = ai_of(c);
        set_sflags(ai, sflags(ai) | 8);
        let f = sflags(ai);
        let skip = || {
            set_sflags(ai, sflags(ai) & !8);
            set_cflags(c, cflags(c) & !0x18000000);
            true
        };
        if (game_flags & GF_MULTIPLAYER) != 0 && !mp_local_player.is_null() && (rd::<u32>(mp_local_player, MP_FLAGS) & 1) != 0 {
            if ctype(c) == CHAR_TYPE_PARTY {
                wr::<f32>(c, CH_FRAMETIME, reported_frametime);
                return false;
            }
            if !rs_ai_is_mode(ai, AI_STATE_IDLE, -1) {
                wr::<f32>(c, CH_FRAMETIME, reported_frametime);
                return false;
            }
            if sflags(ai) & 0x40 == 0 {
                wr::<f32>(c, CH_FRAMETIME, reported_frametime);
                return false;
            }
            if !rs_cb_ai_timer_elapsed(timer(ai, AI_TIMER19C)) {
                return skip();
            }
            rs_cb_ai_timer_set_random(timer(ai, AI_TIMER19C), 500, 750);
            wr::<f32>(c, CH_FRAMETIME, reported_frametime);
            return false;
        }
        if (game_flags & GF_CUTSCENE) != 0 && rd::<i32>(c, CH_CUTSCENE_OBJECT) >= 0 {
            return false;
        }
        if rd::<u32>(c, CH_OBJ_FLAGS) & 2 != 0 {
            if f & 0x40 != 0 {
                set_sflags(ai, f & !0x40);
                wr::<f32>(c, CH_FRAMETIME, reported_frametime);
            }
            return false;
        }
        if rs_ai_is_mode(ai, AI_STATE_COMBAT, -1) {
            return false;
        }
        if rd::<u32>(c, CH_OBJ_FLAGS) & 1 == 0 && cflags(c) & CF_SUMMON == 0 {
            return true;
        }
        if ctype(c) == CHAR_TYPE_PARTY {
            return false;
        }
        if !rs_cb_ai_get_mount(c).is_null() {
            return false;
        }
        if rs_ai_is_combat_e_or_sneak_attack(ai) {
            return false;
        }
        if cflags(c) & CF_DEAD != 0 {
            return false;
        }
        if cflags(c) & CF_HIDDEN != 0 {
            return true;
        }
        if ctype(c) == CHAR_TYPE_BOSS {
            return false;
        }
        if !rs_cb_ai_timer_elapsed(timer(ai, AI_TIMER19C)) {
            return skip();
        }
        rs_cb_ai_timer_set_random(timer(ai, AI_TIMER19C), 500, 750);
        if sflags(ai) & 0x40 == 0 {
            return false;
        }
        let mut centre = vector3::default();
        let mut radius = 0.0f32;
        rs_cb_ai_get_bounding_sphere(c, &mut centre, &mut radius);
        rs_cb_ai_unrotate(&mut centre, c);
        centre.x += rd::<f32>(c, CH_POS);
        centre.y += rd::<f32>(c, CH_POS + 4);
        centre.z += rd::<f32>(c, CH_POS + 8);
        radius *= 5.0;
        let culled = rs_cb_ai_gr_cull_sphere(&centre, radius, false);
        if culled {
            set_sflags(ai, sflags(ai) & !8);
            return true;
        }
        set_sflags(ai, sflags(ai) & !0x40);
        wr::<f32>(c, CH_FRAMETIME, reported_frametime);
        false
    }

    // ---- Mode tests ---------------------------------------------------------------------------------------------------

    /// 0x4730c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_traveling_sub0(s: Ai) -> bool {
        count(C_IS_TRAVELING_SUB0);
        mode(s) == AI_STATE_TRAVELING && submode(s) == 0
    }
    /// 0x4730e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_traveling_sub1(s: Ai) -> bool {
        count(C_IS_TRAVELING_SUB1);
        mode(s) == AI_STATE_TRAVELING && submode(s) == 1
    }
    /// 0x473100
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_following_leader(s: Ai) -> bool {
        count(C_IS_FOLLOWING_LEADER);
        rd::<i32>(goal(s, 0), G_TYPE) == AI_GOAL_FOLLOW && rd::<i32>(goal(s, 0), G_ID) == rd::<i32>(s, AI_CUR_GOAL)
    }
    /// 0x473120
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_combat_e_or_sneak_attack(s: Ai) -> bool {
        count(C_IS_COMBAT_E_OR_SNEAK_ATTACK);
        if mode(s) == AI_STATE_COMBAT && submode(s) == AIS_TRANSITION {
            return true;
        }
        mode(s) == AI_STATE_SNEAKING && (submode(s) == AIS_ENTER_SNEAKING || submode(s) == AIS_LEAVE_SNEAKING)
    }
    /// 0x473150
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_attacking(s: Ai) -> bool {
        count(C_IS_ATTACKING);
        mode(s) == AI_STATE_COMBAT && (submode(s) == AIS_CHARGE || submode(s) == AIS_CLOSE_COMBAT || submode(s) == 0x1f)
    }
    /// 0x473170
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_combat_sub10(s: Ai) -> bool {
        count(C_IS_COMBAT_SUB10);
        mode(s) == AI_STATE_COMBAT && submode(s) == AIS_RANGED_COMBAT
    }
    /// 0x473190
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_combat_sub16_17(s: Ai) -> bool {
        count(C_IS_COMBAT_SUB16_17);
        mode(s) == AI_STATE_COMBAT && (submode(s) == AIS_GET_CLOSE || submode(s) == AIS_GET_FAR)
    }
    /// 0x4731b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_combat_sub16(s: Ai) -> bool {
        count(C_IS_COMBAT_SUB16);
        mode(s) == AI_STATE_COMBAT && submode(s) == AIS_GET_CLOSE
    }
    /// 0x4731d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_casting(s: Ai) -> bool {
        count(C_IS_CASTING);
        mode(s) == AI_STATE_CAST_SPELL
    }
    /// 0x4731e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_combat_sub11(s: Ai) -> bool {
        count(C_IS_COMBAT_SUB11);
        mode(s) == AI_STATE_COMBAT && submode(s) == AIS_BACKSTAB
    }
    /// 0x473200 ai_state::is_mode (sub -1 = any).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_mode(s: Ai, m: i32, sub: i32) -> bool {
        count(C_IS_MODE);
        mode(s) == m && (sub == -1 || submode(s) == sub)
    }

    /// 0x473320 ai_state::set_mode: 0 when refused or unchanged, else 1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_set_mode(s: Ai, new_mode: i32, new_sub: i32) -> i32 {
        count(C_SET_MODE);
        if mode(s) == new_mode && submode(s) == new_sub {
            return 0;
        }
        if new_mode == AI_STATE_DISABLED && (rs_ai_is_casting(s) || rs_ai_is_combat_e_or_sneak_attack(s)) {
            return 0;
        }
        wr::<i32>(s, AI_PREV_MODE, mode(s));
        wr::<i32>(s, AI_PREV_SUBMODE, submode(s));
        if mode(s) == AI_STATE_CAST_SPELL && new_mode != mode(s) {
            wr::<i32>(s, AI_MODE_TARGET, -1);
        }
        rs_cb_ai_handle_slot_release(rd::<i32>(s, AI_HANDLE_SLOT));
        wr::<i32>(s, AI_HANDLE_SLOT, -1);
        wr::<i32>(s, AI_MODE, new_mode);
        wr::<i32>(s, AI_SUBMODE, new_sub);
        rs_cb_ai_timer_set(timer(s, AI_TIMER), 0);
        if new_mode == -1 {
            return 1;
        }
        let t = rs_cb_ai_living_from_handle(rd::<i32>(s, AI_TARGET));
        let prev_mode = rd::<i32>(s, AI_PREV_MODE);
        if prev_mode == AI_STATE_HIDING && rd::<i32>(s, AI_PREV_SUBMODE) != AIS_LEAVE_HIDING && new_mode != AI_STATE_HIDING {
            wr::<i32>(s, AI_PENDING_SUBMODE, new_sub);
            wr::<i32>(s, AI_PENDING_MODE, new_mode);
            wr::<i32>(s, AI_MODE, AI_STATE_HIDING);
            wr::<i32>(s, AI_SUBMODE, AIS_LEAVE_HIDING);
            set_sflags(s, sflags(s) | 2);
            if (game_flags & GF_MULTIPLAYER) != 0 {
                rs_cb_ai_mp_send_swi_hide(owner(s));
            }
            if ctype(owner(s)) == CHAR_TYPE_PARTY {
                rs_cb_ai_player_start_skill_cooldown(owner(s), 0x17);
            }
            return 1;
        }
        if (cflags(owner(s)) & 0x400) != 0
            && new_mode != AI_STATE_TRAVELING
            && new_mode != AI_STATE_SNEAKING
            && new_mode != AI_STATE_IDLE
        {
            rs_ai_add_sneak(s);
            return 1;
        }
        if new_mode == AI_STATE_DISABLED || rs_ai_is_mode(s, AI_STATE_COMBAT, AIS_TRANSITION) {
            set_sflags(s, sflags(s) | 2);
        } else {
            set_sflags(s, sflags(s) & !2);
        }
        if rd::<i32>(s, AI_PREV_MODE) == AI_STATE_COMBAT && new_mode != AI_STATE_COMBAT {
            if !t.is_null() && rd::<i32>(s, AI_UNK7C) != -1 {
                if rd::<i16>(info(t), CI_NUM_TARGET_POINTS) != 0 {
                    let k = rd::<i32>(s, AI_UNK7C);
                    if !(0..8).contains(&k) {
                        count(E_ATTACK_POINT_OUT_OF_RANGE);
                    }
                    // The C++ writes there whatever the index: kept (no index check).
                    let users = ai_of(t).add(AI_ATTACK_POINT_USERS) as *mut i32;
                    *users.offset(k as isize) = -1;
                }
                wr::<i32>(s, AI_UNK7C, -1);
            }
            set_sflags(s, sflags(s) & !0x90);
        }
        if new_mode == AI_STATE_IDLE {
            wr::<i32>(s, AI_TARGET, -1);
            wr::<i32>(s, AI_MODE_TARGET, -1);
            wr::<i32>(s, AI_PRIORITY, 0);
        } else if new_mode == AI_STATE_COMBAT {
            if rd::<i32>(s, AI_PREV_MODE) != new_mode && rd::<i32>(s, AI_PREV_TARGET) != -1 {
                wr::<i32>(s, AI_TARGET, rd::<i32>(s, AI_PREV_TARGET));
                wr::<i32>(s, AI_PREV_TARGET, -1);
            }
            let mount = rs_cb_ai_get_mount(owner(s));
            match new_sub {
                AIS_GET_CLOSE | AIS_GET_FAR | 0x18 | 0x19 | 0x1a | 0x1b | 0x1c | AIS_HIDE_UNTIL_VULNERABLE => {
                    set_sflags(s, sflags(s) | 4);
                }
                AIS_CLOSE_COMBAT | AIS_RANGED_COMBAT => {
                    rs_cb_ai_set_6ac(owner(s), 0.0);
                    set_sflags(s, sflags(s) & !4);
                    if !mount.is_null() {
                        rs_ai_go_mount_idle(ai_of(mount));
                    }
                    if !t.is_null() {
                        rs_cb_ai_combat_set_target(owner(s), t);
                    }
                }
                AIS_CHOOSE_SPELL => {
                    set_sflags(s, sflags(s) & !4);
                    let r = rs_cb_ai_frand_range(500.0, 1500.0);
                    rs_cb_ai_timer_set(timer(s, AI_TIMER), cvtt(r as f64));
                }
                _ => {
                    set_sflags(s, sflags(s) & !4);
                }
            }
        } else if new_mode == AI_STATE_TRAVELING && new_sub == 6 {
            wr::<i32>(s, AI_TARGET, -1);
        }
        wr::<i32>(s, AI_PATH_STARTED, 0);
        path_flags_and(s, !2);
        1
    }

    /// 0x473600
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_get_mode(s: Ai) -> i32 {
        count(C_GET_MODE);
        mode(s)
    }
    /// 0x473610
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_set_18(s: Ai, style: i32) {
        count(C_SET_18);
        wr::<i32>(s, AI_COMBAT_STYLE, style);
    }
    /// 0x473620: a melee fighter against a boss in its mounted stage fights as "Range" (2).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_get_combat_style(s: Ai) -> i32 {
        count(C_GET_COMBAT_STYLE);
        if rd::<i32>(s, AI_COMBAT_STYLE) == 0 {
            let t = rs_cb_ai_living_from_handle(rd::<i32>(s, AI_TARGET));
            if !t.is_null() && rs_cb_ai_boss_species_mounted_stage(rd::<i32>(info(t), CI_SPECIES)) {
                return 2;
            }
        }
        rd::<i32>(s, AI_COMBAT_STYLE)
    }
    /// 0x473660
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_path_get_destination(s: Ai, out: *mut vector3) -> bool {
        count(C_PATH_GET_DESTINATION);
        let mut n = path(s);
        if n.is_null() {
            return false;
        }
        while !rd::<P>(n, PATH_NEXT).is_null() {
            n = rd::<P>(n, PATH_NEXT);
        }
        *out = v3(n, PATH_POS);
        true
    }
    /// 0x4736a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_count_engaged_attackers(s: Ai, ignore_goals: bool) -> i32 {
        count(C_COUNT_ENGAGED_ATTACKERS);
        let head = living_head();
        let mut c = live_next(head);
        let mut n = 0;
        while c != head {
            let ca = ai_of(c);
            if (rd::<i32>(ca, AI_TARGET) == handle(owner(s))
                && (rs_ai_is_attacking(ca) || rs_ai_is_combat_sub10(ca) || rs_ai_is_combat_sub16_17(ca)))
                || (!ignore_goals
                    && rs_cb_ai_goal_find(ca, 4, AI_GOAL_ATTACK, 0, 0, handle(owner(s)), null_mut(), 0, AI_NO_SPELL) != -1)
            {
                n += 1;
            }
            c = live_next(c);
        }
        n
    }
    /// 0x473750
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_count_attackers(s: Ai) -> i32 {
        count(C_COUNT_ATTACKERS);
        let head = living_head();
        let mut c = live_next(head);
        let mut n = 0;
        while c != head {
            if rd::<i32>(ai_of(c), AI_TARGET) == handle(owner(s)) && rs_ai_is_attacking(ai_of(c)) {
                n += 1;
            }
            c = live_next(c);
        }
        n
    }

    /// The owner behind t: `d = owner->pos - t->pos; d.normalize(); d.dot(-t->orient.fvec) > 0.707f`.
    unsafe fn behind(s: Ai, t: Ch) -> bool {
        let mut d = vsub(v3(owner(s), CH_POS), v3(t, CH_POS));
        rs_cb_ai_normalize(&mut d);
        let f = v3(t, CH_FVEC);
        let back = vector3 { x: -f.x, y: -f.y, z: -f.z };
        vdot(d, back) > 0.707f32
    }

    /// 0x4737a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_can_backstab_target(s: Ai, t: Ch) -> bool {
        count(C_CAN_BACKSTAB_TARGET);
        if !rs_cb_ai_is_enemy(owner(s), t) {
            return false;
        }
        if rd::<u32>(info(t), CI_FLAGS) & CIF_NO_BACKSTAB != 0 {
            return false;
        }
        if !(rs_cb_ai_distance_between_edges(owner(s), t, false, -1) <= 2.0) {
            return false;
        }
        behind(s, t)
    }

    /// 0x473880
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_go_inactive(s: Ai) {
        count(C_GO_INACTIVE);
        set_sflags(s, sflags(s) & !0x10000000);
        rs_ai_set_mode(s, AI_STATE_INACTIVE, -1);
        let m = rs_cb_ai_get_mount(owner(s));
        if !m.is_null() {
            rs_ai_go_idle(ai_of(m));
        }
    }
    /// 0x4738c0 (the mount chain as a loop, as the binary's tail recursion).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_go_idle(s0: Ai) {
        let mut s = s0;
        loop {
            count(C_GO_IDLE);
            rs_cb_ai_set_6ac(owner(s), 0.0);
            rs_ai_set_mode(s, AI_STATE_IDLE, -1);
            wr::<i32>(s, AI_PRIORITY, 0);
            set_sflags(s, sflags(s) & !0x10000010);
            let m = rs_cb_ai_get_mount(owner(s));
            if m.is_null() {
                return;
            }
            s = ai_of(m);
        }
    }
    /// 0x473940
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_go_mount_idle(s: Ai) {
        count(C_GO_MOUNT_IDLE);
        rs_cb_ai_set_6ac(owner(s), 0.0);
        rs_ai_set_mode(s, AI_STATE_MOUNT_IDLE, -1);
        wr::<i32>(s, AI_PRIORITY, 0);
        set_sflags(s, sflags(s) & !0x10000000);
    }
    /// 0x473970
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_begin_emerge(s: Ai) {
        count(C_BEGIN_EMERGE);
        rs_ai_set_mode(s, AI_STATE_SUMMONING, -1);
        rs_cb_ai_process_anim(owner(s), reported_frametime);
        let o = owner(s);
        wr::<u32>(o, CH_OBJ_FLAGS, rd::<u32>(o, CH_OBJ_FLAGS) | 1);
        let m = rs_cb_ai_find_move(owner(s), 0xc, 0);
        if !m.is_null() {
            let r = rs_cb_ai_play_move_emerge(owner(s), m);
            wr::<i32>(s, AI_EMERGE_MOVE, r);
        } else {
            wr::<i32>(s, AI_EMERGE_MOVE, -1);
        }
    }
    /// 0x4739e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_class_die(s: Ai) {
        count(C_CLASS_DIE);
        if !rs_cb_ai_find_move(owner(s), 6, 0x22).is_null() {
            rs_cb_ai_print_class_die(true);
            rs_cb_ai_kill(owner(s), 0x22);
        } else {
            rs_cb_ai_print_class_die(false);
            rs_cb_ai_fx_end_owned(handle(owner(s)), 0);
            let o = owner(s);
            wr::<u32>(o, CH_OBJ_FLAGS, rd::<u32>(o, CH_OBJ_FLAGS) | 4);
        }
    }
    /// 0x473a40 (the point by value: the glue passes its address).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_travel_to_xyz(s: Ai, dest: *const vector3) {
        count(C_TRAVEL_TO_XYZ);
        wr::<vector3>(s, AI_TRAVEL_DEST, *dest);
        wr::<i32>(s, AI_PRIORITY, AI_DIRECT_PRIORITY);
        if !rs_ai_is_traveling_sub1(s) {
            rs_ai_set_mode(s, AI_STATE_TRAVELING, 1);
            rs_cb_ai_goals_clear(s);
        }
        set_sflags(s, sflags(s) & !0x10000000);
    }
    /// 0x473a90
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_travel_to_point(s: Ai, p: *const vector3, n: i32) {
        count(C_TRAVEL_TO_POINT);
        wr::<vector3>(s, AI_TRAVEL_DEST, *p);
        wr::<i32>(s, AI_PRIORITY, n);
        rs_ai_set_mode(s, AI_STATE_TRAVELING, 2);
    }

    // ---- Paths ----------------------------------------------------------------------------------------------------------

    /// 0x473ac0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_path_begin(s: Ai) {
        count(C_PATH_BEGIN);
        let p = path(s);
        if !p.is_null() && rd::<P>(p, PATH_NEXT).is_null() {
            let dx = rd::<f32>(s, AI_PATH_START) - rd::<f32>(p, PATH_POS);
            let dz = rd::<f32>(s, AI_PATH_START + 8) - rd::<f32>(p, PATH_POS + 8);
            if maths::near_start(dx, dz) && submode(s) != 8 {
                rs_cb_ai_path_free(path(s));
                set_path_field(s, null_mut());
            }
        }
        if path(s).is_null() {
            return;
        }
        wr::<i32>(s, AI_PATH_STEP, 0);
        wr::<i32>(s, AI_PATH_STARTED, 1);
        if !(rd::<f32>(owner(s), CH_FORWARD_SPEED) > 1.0) {
            return;
        }
        if ctype(owner(s)) == CHAR_TYPE_MONSTER && rs_ai_is_mode(s, AI_STATE_COMBAT, -1) {
            return;
        }
        ai_move_dir = vsub(v3(owner(s), CH_POS), v3(path(s), PATH_POS));
        rs_cb_ai_normalize_safe(addr_of_mut!(ai_move_dir));
        set_sflags(s, sflags(s) | 0x10000000);
    }
    /// 0x473bc0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_set_path(s: Ai, start: *const vector3, p: P) -> P {
        count(C_SET_PATH);
        rs_cb_ai_path_free(path(s));
        set_path_field(s, p);
        wr::<vector3>(s, AI_PATH_START, *start);
        rs_ai_path_begin(s);
        if (game_flags & GF_MULTIPLAYER) != 0 && rs_cb_ai_is_locally_controlled(owner(s)) && !path(s).is_null() {
            rs_cb_ai_mp_send_new_path(owner(s));
        }
        path(s)
    }
    /// 0x473c40: from the bottom of the mount chain.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_path_find_new(
        s: Ai,
        from_in: *mut vector3,
        from_layer_in: i32,
        to: *mut vector3,
        to_layer: i32,
        size_in: i32,
        cost_bias_in: f32,
    ) -> P {
        count(C_PATH_FIND_NEW);
        let mut ai = s;
        let mut from = from_in;
        let mut from_layer = from_layer_in;
        let mut size = size_in;
        let mut m = rs_cb_ai_get_mount(owner(s));
        while !m.is_null() {
            size = rd::<i32>(info(m), CI_SIZE);
            from_layer = layer(m);
            ai = ai_of(m);
            from = pos(m);
            m = rs_cb_ai_get_mount(owner(ai));
        }
        rs_cb_ai_path_free(path(ai));
        set_path_field(ai, null_mut());
        let cost_bias = cost_bias_in + rd::<f32>(info(owner(ai)), CI_HEAD_HEIGHT);
        let p = rs_cb_ai_path_find(from, from_layer, to, to_layer, size, cost_bias);
        set_path_field(ai, p);
        wr::<vector3>(ai, AI_PATH_START, *from);
        rs_cb_ai_timer_set(timer(ai, AI_PATH_TIMER_A), 1000);
        rs_cb_ai_timer_set(timer(ai, AI_PATH_TIMER_B), 1000);
        if !rs_cb_ai_uses_pathfinding(owner(ai)) {
            path_flags_or(ai, 8);
        }
        if rs_ai_is_mode(ai, AI_STATE_COMBAT, -1) {
            path_flags_or(ai, 8);
        }
        rs_ai_path_begin(ai);
        if (game_flags & GF_MULTIPLAYER) != 0 && rs_cb_ai_is_locally_controlled(owner(ai)) && !path(ai).is_null() {
            rs_cb_ai_mp_send_new_path(owner(ai));
        }
        path(ai)
    }
    /// 0x473d80
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_path_find_append(
        s: Ai,
        from: *mut vector3,
        from_layer: i32,
        to: *mut vector3,
        to_layer: i32,
        size: i32,
        cost_bias: f32,
    ) -> P {
        count(C_PATH_FIND_APPEND);
        let mut n = path(s);
        while !n.is_null() && !rd::<P>(n, PATH_NEXT).is_null() {
            n = rd::<P>(n, PATH_NEXT);
        }
        let piece;
        if !n.is_null() {
            piece = rs_cb_ai_path_find(at::<vector3>(n, PATH_POS), rd::<i32>(n, PATH_LAYER), to, to_layer, size, cost_bias);
            wr::<P>(n, PATH_NEXT, piece);
        } else {
            piece = rs_cb_ai_path_find(from, from_layer, to, to_layer, size, cost_bias);
            set_path_field(s, piece);
            wr::<vector3>(s, AI_PATH_START, *from);
        }
        if (game_flags & GF_MULTIPLAYER) != 0 && rs_cb_ai_is_locally_controlled(owner(s)) && !path(s).is_null() {
            rs_cb_ai_mp_send_new_path(owner(s));
        }
        piece
    }
    /// 0x473e50
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_path_to(
        s: Ai,
        from: *mut vector3,
        from_layer: i32,
        to: *mut vector3,
        to_layer: i32,
        _unused: i32,
        size: i32,
        append: bool,
        keep_flag: bool,
    ) -> i32 {
        count(C_PATH_TO);
        if from_layer < 0 {
            rs_cb_ai_path_free(path(s));
            set_path_field(s, null_mut());
            return -1;
        }
        let t0 = rs_cb_ai_timer_get(1000000);
        if append {
            rs_ai_path_find_append(s, from, from_layer, to, to_layer, size, 0.0);
        } else {
            rs_ai_path_find_new(s, from, from_layer, to, to_layer, size, 0.0);
        }
        let t1 = rs_cb_ai_timer_get(1000000);
        if !ai_do_frame_active {
            prof_add(PC_PATH, t1.wrapping_sub(t0));
        }
        if path(s).is_null() {
            return -1;
        }
        if !keep_flag {
            path_flags_or(s, 8);
        } else {
            path_flags_and(s, !8);
        }
        0
    }

    // ---- Goals ----------------------------------------------------------------------------------------------------------

    unsafe fn goal_add(s: Ai, ty: i32, pr: i32, fl: u32, t: i32, p: *mut vector3, layer: i32, spell: i32, arg: f32) -> i32 {
        rs_cb_ai_goal_add(s, ty, pr, fl, t, p, layer, spell, arg)
    }

    /// 0x473f40
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_travel(s: Ai, p: *mut vector3, layer: i32, priority: i32, walk: bool) -> i32 {
        count(C_ADD_TRAVEL);
        let f = if !walk { 0x200 } else { 0 };
        goal_add(s, AI_GOAL_PATHFIND, priority, f, -1, p, layer, AI_NO_SPELL, 0.0)
    }
    /// 0x473f70
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_attack(s: Ai, t: Ch, priority: i32) -> i32 {
        count(C_ADD_ATTACK);
        if cflags(t) & CF_HIDDEN != 0 {
            return -1;
        }
        if !rs_cb_ai_is_enemy(owner(s), t) {
            return -1;
        }
        if sflags(s) & AI_FLAG_PLAYER_CONTROL != 0 {
            rs_cb_ai_goals_remove_type1(s);
        }
        goal_add(s, AI_GOAL_ATTACK, priority, 0, handle(t), null_mut(), 0, AI_NO_SPELL, 0.0)
    }
    /// 0x473fd0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_set_combat_mode_goal(s: Ai, on: bool, priority: i32) -> i32 {
        count(C_SET_COMBAT_MODE_GOAL);
        let mut want = if cflags(owner(s)) & 1 != 0 { !on } else { on };
        let pending = rs_cb_ai_goal_find(s, 3, AI_GOAL_SWITCH_COMBAT, 0, 8, -1, null_mut(), 0, AI_NO_SPELL);
        if (rs_ai_is_combat_e_or_sneak_attack(s) || pending != -1) && (sflags(s) & 0x80000000) == 0 {
            want = !want;
        }
        if !want {
            let g = rs_cb_ai_goal_find(s, 0x41, AI_GOAL_SWITCH_COMBAT, priority, 0, -1, null_mut(), 0, AI_NO_SPELL);
            if g >= 0 && rd::<i32>(goal(s, g), G_ID) != rd::<i32>(s, AI_CUR_GOAL) && g != pending {
                rs_cb_ai_goal_remove(s, g);
            }
            return -1;
        }
        if ctype(owner(s)) != CHAR_TYPE_PARTY
            && rs_cb_ai_goal_find(s, 1, AI_GOAL_SWITCH_COMBAT, 0, 0, -1, null_mut(), 0, AI_NO_SPELL) != -1
        {
            return 0;
        }
        rs_cb_ai_goal_alloc(s, AI_GOAL_SWITCH_COMBAT, priority, 0, -1, null_mut(), 0, AI_NO_SPELL)
    }
    /// 0x4740c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_cast_spell(s: Ai, spell: i32, priority: i32) -> i32 {
        count(C_ADD_CAST_SPELL);
        goal_add(s, AI_GOAL_CAST_SPELL, priority, 0, -1, null_mut(), 0, spell, 0.0)
    }
    /// 0x4740e0: hidden targets only for spells 3 and 5.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_cast_at_target(s: Ai, spell: i32, t: Ch, priority: i32) -> i32 {
        count(C_ADD_CAST_AT_TARGET);
        if t.is_null() {
            return -1;
        }
        if cflags(t) & CF_HIDDEN != 0 && spell != 5 && spell != 3 {
            return -1;
        }
        goal_add(s, AI_GOAL_CAST_TARGETED, priority, 0, handle(t), null_mut(), 0, spell, 0.0)
    }
    /// 0x474130
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_cast_at_point(s: Ai, spell: i32, p: *mut vector3, layer: i32, priority: i32) -> i32 {
        count(C_ADD_CAST_AT_POINT);
        goal_add(s, AI_GOAL_CAST_LOCATION, priority, 0, -1, p, layer, spell, 0.0)
    }
    /// 0x474160
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_move_to(s: Ai, p: *mut vector3, layer: i32, walk: bool, priority: i32) -> i32 {
        count(C_ADD_MOVE_TO);
        let f = if walk { 0x10 } else { 0 };
        goal_add(s, AI_GOAL_GOTO_NAVPOINT, priority, f, -1, p, layer, AI_NO_SPELL, 0.0)
    }
    /// 0x474190 (the last argument is the priority).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_move_to_timed(s: Ai, p: *mut vector3, layer: i32, f: f32, walk: bool, ms: i32) -> i32 {
        count(C_ADD_MOVE_TO_TIMED);
        let fl = if walk { 0x10 } else { 0 };
        goal_add(s, AI_GOAL_WANDER, ms, fl, -1, p, layer, AI_NO_SPELL, f)
    }
    /// 0x4741d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_skill_from_behind(s: Ai, t: Ch, priority: i32) -> i32 {
        count(C_ADD_SKILL_FROM_BEHIND);
        if rs_cb_ai_distance_between_edges(owner(s), t, true, -1) <= 2.0 && behind(s, t) {
            return goal_add(s, AI_GOAL_BACKSTAB, priority, 0, handle(t), null_mut(), 0, AI_NO_SPELL, 0.0);
        }
        -1
    }

    // ---- Disabling --------------------------------------------------------------------------------------------------------

    /// 0x4742b0 (FIXED_BUILD K80: the message only when set_mode took effect; the 64-bit player build has it).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_knock_down_local(s: Ai, ms: i32) -> i32 {
        count(C_KNOCK_DOWN_LOCAL);
        if !rs_ai_can_be_knocked_down(s) {
            return 0;
        }
        if rs_ai_is_knocked_down(s) {
            let el = rs_cb_ai_timer_elapsed_time(timer(s, AI_TIMER));
            if ms > rd::<i32>(s, AI_DISABLE_MS).wrapping_sub(el) {
                rs_cb_ai_timer_set(timer(s, AI_TIMER), 0);
            }
        } else {
            wr::<i32>(s, AI_DISABLE_MS, ms);
            rs_cb_ai_timer_invalidate(timer(s, AI_DISABLE_TIMER));
            if rs_ai_set_mode(s, AI_STATE_DISABLED, AIS_TRIPPED_FALL) != 0 && owner(s) == cur_character {
                rs_cb_ai_hud_knocked_down();
            }
        }
        1
    }
    /// 0x474350
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_knock_down(s: Ai, ms: i32) {
        count(C_KNOCK_DOWN);
        if rs_ai_knock_down_local(s, ms) != 0 && (game_flags & GF_MULTIPLAYER) != 0 {
            rs_cb_ai_mp_broadcast_ai_disable(owner(s), 0, rd::<i32>(s, AI_DISABLE_MS));
        }
    }
    /// 0x474390
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_disable_2f_local(s: Ai) -> i32 {
        count(C_DISABLE_2F_LOCAL);
        if rd::<u32>(info(owner(s)), CI_FLAGS) & CIF_NO_PUSH != 0 {
            return 0;
        }
        if !rs_cb_ai_get_mount(owner(s)).is_null() {
            return 0;
        }
        rs_cb_ai_timer_invalidate(timer(s, AI_DISABLE_TIMER));
        rs_ai_set_mode(s, AI_STATE_DISABLED, AIS_PUSHED);
        1
    }
    /// 0x4743e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_disable_2f(s: Ai) {
        count(C_DISABLE_2F);
        if rs_ai_disable_2f_local(s) != 0 && (game_flags & GF_MULTIPLAYER) != 0 {
            rs_cb_ai_mp_broadcast_ai_disable(owner(s), 1, 0);
        }
    }
    /// 0x474410
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_disable_31(s: Ai) {
        count(C_DISABLE_31);
        rs_cb_ai_timer_invalidate(timer(s, AI_DISABLE_TIMER));
        rs_cb_ai_set_flag_2_4(owner(s), -1);
        rs_ai_set_mode(s, AI_STATE_DISABLED, AIS_STUNNED);
    }
    /// 0x474440
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_hide(s: Ai) -> i32 {
        count(C_ADD_HIDE);
        if rs_ai_is_mode(s, AI_STATE_HIDING, -1) {
            rs_ai_go_idle(s);
            return 0;
        }
        goal_add(s, AI_GOAL_HIDE, AI_DIRECT_PRIORITY, 0, -1, null_mut(), 0, AI_NO_SPELL, 0.0)
    }
    /// 0x474480
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_add_sneak(s: Ai) -> i32 {
        count(C_ADD_SNEAK);
        goal_add(s, AI_GOAL_SNEAK, AI_DIRECT_PRIORITY, 0, -1, null_mut(), 0, AI_NO_SPELL, 0.0)
    }

    // ---- Direct orders ----------------------------------------------------------------------------------------------------

    unsafe fn order_attack(s: Ai, t: Ch, sub: i32) {
        rs_ai_set_mode(s, AI_STATE_COMBAT, sub);
        wr::<i32>(s, AI_PRIORITY, AI_DIRECT_PRIORITY);
        rs_cb_ai_combat_set_target(owner(s), t);
        wr::<i32>(s, AI_TARGET, handle(t));
    }
    /// 0x4744a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_attack_target(s: Ai, t: Ch) {
        count(C_ATTACK_TARGET);
        order_attack(s, t, AIS_CLOSE_COMBAT);
    }
    /// 0x4744e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_attack_target_sub10(s: Ai, t: Ch) {
        count(C_ATTACK_TARGET_SUB10);
        order_attack(s, t, AIS_RANGED_COMBAT);
    }
    /// 0x474520
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_net_attack_target(s: Ai, t: Ch) {
        count(C_NET_ATTACK_TARGET);
        if t.is_null() {
            return;
        }
        order_attack(s, t, if mp_is_host() { AIS_BACKSTAB } else { AIS_CLOSE_COMBAT });
    }
    /// 0x474580
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_start_travel(s: Ai, walk: bool) {
        count(C_START_TRAVEL);
        wr::<i32>(s, AI_PRIORITY, AI_DIRECT_PRIORITY);
        rs_ai_set_mode(s, AI_STATE_TRAVELING, 0);
        wr::<i32>(s, AI_PATH_STEP, 0);
        let o = owner(s);
        let v = if walk { rd::<f32>(o, CH_WALK_SPEED) } else { rd::<f32>(o, CH_RUN_SPEED) };
        rs_cb_ai_set_speed_scale(o, v, false);
    }
    /// 0x4745d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_charge_target(s: Ai, t: Ch) {
        count(C_CHARGE_TARGET);
        wr::<vector3>(s, AI_TRAVEL_DEST, v3(t, CH_POS));
        wr::<i32>(s, AI_TARGET, handle(t));
        rs_cb_ai_combat_set_target(owner(s), t);
        wr::<i32>(s, AI_PRIORITY, AI_DIRECT_PRIORITY);
        rs_ai_set_mode(s, AI_STATE_COMBAT, AIS_CHARGE);
    }
    /// 0x474620
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_travel_to_current_dest(s: Ai) {
        count(C_TRAVEL_TO_CURRENT_DEST);
        wr::<i32>(s, AI_PRIORITY, AI_DIRECT_PRIORITY);
        rs_ai_set_mode(s, AI_STATE_TRAVELING, 1);
        set_sflags(s, sflags(s) & !0x10000000);
        rs_cb_ai_goals_clear(s);
    }
    /// 0x474650
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_enter_sneaking(s: Ai) {
        count(C_ENTER_SNEAKING);
        rs_cb_ai_timer_invalidate(timer(s, AI_DISABLE_TIMER));
        if cflags(owner(s)) & 0x400 != 0 {
            rs_cb_ai_timer_invalidate(timer(s, AI_TIMER44));
            rs_ai_set_mode(s, AI_STATE_SNEAKING, AIS_LEAVE_SNEAKING);
        } else {
            rs_ai_set_mode(s, AI_STATE_SNEAKING, AIS_ENTER_SNEAKING);
        }
    }
    /// 0x474690 (0 = leave)
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_enter_hiding(s: Ai, enter: i32) {
        count(C_ENTER_HIDING);
        rs_cb_ai_timer_invalidate(timer(s, AI_DISABLE_TIMER));
        rs_ai_set_mode(s, AI_STATE_HIDING, if enter != 0 { AIS_ENTER_HIDING } else { AIS_LEAVE_HIDING });
    }

    // ---- The savegame record ----------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn put(out: *mut u8, n: &mut usize, v: u32) {
        core::ptr::write_unaligned(out.add(*n) as *mut u32, v);
        *n += 4;
    }
    #[inline(always)]
    unsafe fn get(inp: *const u8, n: &mut usize) -> u32 {
        let v = core::ptr::read_unaligned(inp.add(*n) as *const u32);
        *n += 4;
        v
    }

    /// 0x4746d0 ai_state::save: bytes written.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_save(s: Ai, out: *mut u8) -> i32 {
        count(C_SAVE);
        let mut n = 4usize;
        core::ptr::write_unaligned(out as *mut i32, rd::<i32>(s, AI_COMBAT_STYLE));
        let ty = ctype(owner(s));
        if ty == CHAR_TYPE_MONSTER || ty == CHAR_TYPE_NPC {
            for i in 0..5 {
                let g = goal(s, i);
                for off in [G_TYPE, G_FLAGS, G_ID, G_TIME, G_PRIORITY, G_POS, G_POS + 4, G_POS + 8, G_LAYER, G_SPELL] {
                    put(out, &mut n, rd::<u32>(g, off));
                }
                let t = rs_cb_ai_living_from_handle(rd::<i32>(g, G_TARGET));
                let h = if !t.is_null() {
                    rs_cb_ai_name_hash_nocase(rs_cb_ai_get_name(t))
                } else {
                    rs_cb_ai_name_hash_nocase(b"\0".as_ptr())
                };
                put(out, &mut n, h as u32);
                put(out, &mut n, rd::<u32>(g, G_ARG));
            }
        }
        n as i32
    }

    /// 0x4747e0 ai_state::load: bytes read. Goal targets by the name hash: the first living entity with it.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_load(s: Ai, inp: *const u8) -> i32 {
        count(C_LOAD);
        let mut n = 4usize;
        wr::<i32>(s, AI_COMBAT_STYLE, core::ptr::read_unaligned(inp as *const i32));
        let ty = ctype(owner(s));
        if ty == CHAR_TYPE_MONSTER || ty == CHAR_TYPE_NPC {
            for i in 0..5 {
                let g = goal(s, i);
                for off in [G_TYPE, G_FLAGS, G_ID, G_TIME, G_PRIORITY, G_POS, G_POS + 4, G_POS + 8, G_LAYER, G_SPELL] {
                    let v = get(inp, &mut n);
                    wr::<u32>(g, off, v);
                }
                let hash = get(inp, &mut n) as i32;
                let head = living_head();
                let mut c = live_next(head);
                while c != head {
                    if rs_cb_ai_name_hash_nocase(rs_cb_ai_get_name(c)) == hash {
                        break;
                    }
                    c = live_next(c);
                }
                wr::<i32>(g, G_TARGET, if c != head { handle(c) } else { -1 });
                let v = get(inp, &mut n);
                wr::<u32>(g, G_ARG, v);
            }
        }
        n as i32
    }

    // ---- Global ---------------------------------------------------------------------------------------------------------

    /// 0x474900 ai_global_init: the 16 directions as the clang build folds them (no atexit there: see the top).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_global_init() {
        count(C_GLOBAL_INIT);
        rs_cb_ai_pathfinding_init();
        let d = addr_of_mut!(ai_directions) as *mut u32;
        for (i, &b) in maths::AI_DIRECTIONS.iter().enumerate() {
            *d.add(i) = b;
        }
    }

    #[inline(always)]
    unsafe fn is_char_type(t: i32) -> bool {
        matches!(t, 4 | 5 | 7 | 9)
    }

    /// 0x474950 ai_do_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_do_frame() {
        count(C_DO_FRAME);
        ai_do_frame_active = true;
        let prof = addr_of_mut!(ai_prof);
        let ptimer = prof.add(PROF_TIMER);
        if !rs_cb_ai_rtimer_valid(ptimer) || rs_cb_ai_rtimer_elapsed(ptimer) {
            // acc * 1000 / 500, folded by clang into acc * 2 (wrapping), in the C++'s order.
            for off in [PC_THINK_D, PC_THINK_C, PC_FRAME, PC_FRAME_B, PC_FRAME_C, PC_DO_FRAME, PC_THINK_B, PC_THINK_A, PC_PATH] {
                let a = rd::<i32>(prof, PROF_ACC + off);
                wr::<i32>(prof, PROF_AVG + off, a.wrapping_mul(1000 / AI_PROF_PERIOD));
            }
            rs_cb_ai_rtimer_set(ptimer, AI_PROF_PERIOD);
            for off in [PC_THINK_D, PC_THINK_C, PC_FRAME, PC_FRAME_B, PC_FRAME_C, PC_DO_FRAME, PC_THINK_B, PC_THINK_A, PC_PATH] {
                wr::<i32>(prof, PROF_ACC + off, 0);
            }
        }
        let t0 = rs_cb_ai_timer_get(1000000);
        let counts = addr_of_mut!(ai_mode_frame_counts) as *mut i32;
        for i in 0..NUM_AI_STATES {
            *counts.add(i) = 0;
        }
        let tracks = addr_of_mut!(cast_effect_tracks) as *mut CastTrack;
        for i in 0..MAX_CAST_EFFECT_TRACKS {
            let t = &mut *tracks.add(i);
            if t.spell != -1 {
                t.time -= reported_frametime;
                if t.time <= 0.0 {
                    t.spell = -1;
                }
            }
        }
        if !rs_cb_ai_cutscene_script_is_active() {
            rs_cb_ai_groups_frame();
        }
        let head = addr_of_mut!(obj_active_list);
        let mut o = rd::<P>(head, OBJ_NEXT);
        while o != head {
            if is_char_type(rd::<i32>(o, CH_TYPE)) {
                set_cflags(o, cflags(o) & !0x4000);
            }
            o = rd::<P>(o, OBJ_NEXT);
        }
        let mut o = rd::<P>(head, OBJ_NEXT);
        while o != head {
            let next = rd::<P>(o, OBJ_NEXT);
            if is_char_type(rd::<i32>(o, CH_TYPE)) {
                let c = o;
                if ctype(c) == 4 || cflags(c) & CF_DEAD == 0 {
                    wr::<vector3>(c, CH_LAST_POS, v3(c, CH_POS));
                    core::ptr::copy(c.add(CH_ORIENT), c.add(CH_LAST_ORIENT), MATRIX_SIZE);
                    rs_ai_frame(c);
                }
            }
            o = next;
        }
        let mut o = rd::<P>(head, OBJ_NEXT);
        while o != head {
            if rd::<i32>(o, CH_TYPE) == CHAR_TYPE_BOSS {
                rs_cb_ai_boss_ai_do_frame_hook(o);
            }
            o = rd::<P>(o, OBJ_NEXT);
        }
        let t1 = rs_cb_ai_timer_get(1000000);
        prof_add(PC_DO_FRAME, t1.wrapping_sub(t0));
        prof_add(PC_PATH, t1.wrapping_sub(t0));
        ai_do_frame_active = false;
    }

    // ---- Small mode helpers -----------------------------------------------------------------------------------------------

    /// 0x474fc0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_enter_combat(s: Ai) {
        count(C_ENTER_COMBAT);
        rs_ai_set_mode(s, AI_STATE_COMBAT, -1);
    }
    /// 0x474fd0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_disabled_2c(s: Ai) -> bool {
        count(C_IS_DISABLED_2C);
        rs_ai_is_mode(s, AI_STATE_DISABLED, AIS_TRIPPED_FALL)
    }
    /// 0x474fe0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_knocked_down(s: Ai) -> bool {
        count(C_IS_KNOCKED_DOWN);
        rs_ai_is_mode(s, AI_STATE_DISABLED, AIS_TRIPPED_DOWN)
    }
    /// 0x474ff0
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_disabled_2e(s: Ai) -> bool {
        count(C_IS_DISABLED_2E);
        rs_ai_is_mode(s, AI_STATE_DISABLED, AIS_TRIPPED_UP)
    }
    /// 0x475000
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_is_disabled_any(s: Ai) -> bool {
        count(C_IS_DISABLED_ANY);
        rs_ai_is_disabled_2c(s) || rs_ai_is_knocked_down(s) || rs_ai_is_disabled_2e(s)
    }
    /// 0x475030
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_can_be_knocked_down(s: Ai) -> bool {
        count(C_CAN_BE_KNOCKED_DOWN);
        if rd::<u32>(info(owner(s)), CI_FLAGS) & CIF_NO_TRIP != 0
            || rs_ai_is_combat_e_or_sneak_attack(s)
            || rs_cb_ai_has_status(owner(s), STATUS_PARALYZE)
            || !rs_cb_ai_get_mount(owner(s)).is_null()
            || rs_ai_is_knocked_down(s)
            || rs_ai_is_disabled_2e(s)
        {
            return false;
        }
        true
    }

    // ---- Tracked cast effects ---------------------------------------------------------------------------------------------

    /// 0x475090
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_cast_effect_tracks_reset() {
        count(C_CAST_TRACKS_RESET);
        let tracks = addr_of_mut!(cast_effect_tracks) as *mut CastTrack;
        for i in 0..MAX_CAST_EFFECT_TRACKS {
            (*tracks.add(i)).spell = -1;
        }
    }
    /// 0x4750b0: the effect of a spell below 0x26 for its animation's length * 1.5 (15 frames per second).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_cast_effect_track_add(spell: i32, h: i32) {
        count(C_CAST_TRACK_ADD);
        let fx = rs_cb_ai_obj_from_handle_b(h);
        if fx.is_null() {
            return;
        }
        let inst = rd::<P>(fx, FX_INSTANCE);
        if inst.is_null() || rs_cb_ai_effect_get_base((rd::<u32>(inst, VI_ID_BITS) >> 9) as i32).is_null() {
            return;
        }
        if spell >= 0x26 {
            return;
        }
        let tracks = addr_of_mut!(cast_effect_tracks) as *mut CastTrack;
        let mut i = 0;
        while i < MAX_CAST_EFFECT_TRACKS {
            if (*tracks.add(i)).spell == -1 {
                break;
            }
            i += 1;
        }
        if i == MAX_CAST_EFFECT_TRACKS {
            return;
        }
        let t = &mut *tracks.add(i);
        t.spell = spell;
        t.handle = h;
        let inst = rd::<P>(fx, FX_INSTANCE);
        let base = rs_cb_ai_effect_get_base((rd::<u32>(inst, VI_ID_BITS) >> 9) as i32);
        t.time = maths::cast_time(rd::<i16>(base, VB_NUM_FRAMES));
    }
    /// 0x475160
    #[no_mangle]
    pub unsafe extern "C" fn rs_ai_cast_effect_track_count() -> i32 {
        count(C_CAST_TRACK_COUNT);
        let tracks = addr_of!(cast_effect_tracks) as *const CastTrack;
        let mut n = 0;
        for i in 0..MAX_CAST_EFFECT_TRACKS {
            if (*tracks.add(i)).spell != -1 {
                n += 1;
            }
        }
        n
    }
}
