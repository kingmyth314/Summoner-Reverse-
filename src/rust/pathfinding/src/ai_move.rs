//! Round 3 of the parallel Rust port (2026-12-14): the AI movement unit of Sum.exe
//! (game/unnamed_ai_move_0x4b1410.cpp, 0x4b1410-0x4b513f): the wall probes, the character avoidance, the steering
//! jitter and the path look-ahead, the wall steering, turning, path following, the steered travel, and the
//! traveling / cast / summon-emerge / disabled / hiding / sneaking mode handlers.
//!
//! Each `rs_am_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`). Float expressions of more than one operation are evaluated in f64 and rounded
//! where the C++ rounds (stores, float arguments, casts, returns); one float operation rounded once is written in
//! f32 (the same value). `acos(float)` is `acosf` (Observed in the clang x64 assembly of the unit); `sqrt` of a
//! double sum is SSE2 `sqrtsd`; `(int)` of a double is `cvttsd2si` (glue::cvtt); `min` is vsdk.h's macro
//! (`a < b ? a : b`). The vector3 operators round each component; `dot` sums x, y, z in f64 and rounds at the
//! return; `len` is `(float)sqrt(double sum)`.
//!
//! All data stays C++'s: the unit's globals (the wall-hit record, the turn speed factors, the mode frame counts,
//! Use_turn_anims, turn_scaler, ai_path_remaining) and every other unit's (characters, AI states, paths, the
//! navigation graphs, the avoidance obstacles, the effects, the party list) are reached by their plain names or
//! through byte offsets (the same numbers are static_asserts in src/decomp/include/engine/rust/ai_move_rust.h).
//! Every call out of the unit goes through an `extern "C"` shim `rs_cb_am_*` (src/decomp/modern/rust_ai_move.cpp);
//! calls between the unit's own functions are plain Rust calls. The ai_state members take the ai_state as `self_`.
//! Three trivial out-of-line helpers of other units are written here instead (they only copy floats):
//! vector2::from_xz, vector2::to_vector3 and Character::get_center (inline in the header).
//!
//! Every export counts its calls in `rs_ai_move_counters` (one slot per function, address order; two event slots).
//!
//! `cargo test` builds only the arithmetic in `maths`: the game part refers to C++ globals and shims that a host
//! test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    /// follow_path's turn speed factor index: `(int)(cos * 5.0f + 5.5f)` (the double expression, cvttsd2si).
    #[inline]
    pub fn turn_factor_index(cos: f64) -> i32 {
        crate::glue::cvtt(cos * 5.0 + 5.5)
    }
    /// The instance alpha of the hiding / sneaking handlers: `(ubyte)(int)(255.0f - t * 128.0f)`.
    #[inline]
    pub fn stance_alpha(t: f32) -> u8 {
        crate::glue::cvtt(255.0 - t as f64 * 128.0) as u8
    }
    /// steer_jitter's reflection into the band [-limit, limit] (two separate tests, as the C++).
    #[inline]
    pub fn reflect(mut s: f32, limit: f32) -> f32 {
        if s > limit {
            s = (limit as f64 - (s as f64 - limit as f64)) as f32;
        }
        if -limit > s {
            s = (-(limit as f64) - (limit as f64 + s as f64)) as f32;
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    #[test]
    fn turn_factor() {
        assert_eq!(turn_factor_index(1.0), 10);
        assert_eq!(turn_factor_index(-1.0), 0);
        assert_eq!(turn_factor_index(0.0), 5);
        assert_eq!(turn_factor_index(f64::NAN), i32::MIN);
    }
    #[test]
    fn alpha_and_reflect() {
        assert_eq!(stance_alpha(0.0), 255);
        assert_eq!(stance_alpha(1.0), 127);
        assert_eq!(reflect(0.375, 0.25), 0.125);
        assert_eq!(reflect(-0.375, 0.25), -0.125);
        assert_eq!(reflect(0.1, 0.25), 0.1);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use crate::glue::sqrt_f64;
    use core::ptr::{addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's names follow it) -------------------------------------------------

    pub const C_FIND_NEAREST_WALL_HIT: usize = 0;
    pub const C_PROBE_MOVE_FOR_WALLS: usize = 1;
    pub const C_CLOSEST_APPROACH_TIME: usize = 2;
    pub const C_AVOID_CHARACTERS: usize = 3;
    pub const C_STEER_JITTER: usize = 4;
    pub const C_PATH_CLOSEST_POINT: usize = 5;
    pub const C_WALL_AVOID_STEER: usize = 6;
    pub const C_TURN_TOWARDS: usize = 7;
    pub const C_FOLLOW_PATH: usize = 8;
    pub const C_TRAVEL_STEER_UPDATE: usize = 9;
    pub const C_MODE_TRAVELING_FRAME: usize = 10;
    pub const C_MODE_CAST_SPELL_FRAME: usize = 11;
    pub const C_SUMMON_EMERGE_UPDATE: usize = 12;
    pub const C_CAST_SPELL_UPDATE: usize = 13;
    pub const C_MODE_DISABLED_FRAME: usize = 14;
    pub const C_MODE_HIDING_FRAME: usize = 15;
    pub const C_MODE_SNEAKING_FRAME: usize = 16;
    /// Event: follow_path's turn speed factor index outside 0..10 (a NaN or zero node direction): the C++ reads
    /// out of the 11-entry table; the Rust reads the same address (see the notes, "Undefined behaviour").
    pub const E_TURN_FACTOR_INDEX: usize = 17;
    /// Event: mode_sneaking_frame's entry set the sneaking flag 0x400 but the sneak-in move did not start (no move
    /// or refused): the character stays in sneak sub-mode 0x0c with flag 0x400 (notes: the stealth crash).
    pub const E_SNEAK_NOT_STARTED: usize = 18;
    pub const C_COUNT: usize = 19;

    rs_counters!(rs_ai_move_counters, AiMoveCounters, C_COUNT);

    // ---- The C++ layouts (64-bit; static_asserts in engine/rust/ai_move_rust.h) -----------------------------------

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector2 {
        pub x: f32,
        pub y: f32,
    }
    /// A seg2d / pf_edge as the segment tests read it (a, b; the rest of the 0x18-byte pf_edge is never read).
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Seg {
        a: *mut vector2,
        b: *mut vector2,
        _rest: [u8; 8],
    }
    const _: () = assert!(core::mem::size_of::<vector3>() == 12 && core::mem::size_of::<Seg>() == 0x18);

    type Ch = *mut u8; // Character
    type Ai = *mut u8; // ai_state
    type Path = *mut u8; // ai_path

    // Character
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_ORIENT: usize = 0x48;
    const CH_RVEC: usize = 0x48;
    const CH_UVEC: usize = 0x48 + 0xc;
    const CH_FVEC: usize = 0x48 + 0x18;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_INSTANCE: usize = 0x328;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_MOVE_FX: usize = 0x670;
    const CH_FRAMETIME: usize = 0x674;
    const CH_SKILL: usize = 0x678;
    const CH_LAYER: usize = 0x6f0;
    const CH_STANCE_BLEND: usize = 0x6f8;
    const CH_FORWARD_SPEED: usize = 0x6fc;
    const CH_SLOWDOWN_RATE: usize = 0x714;
    const CH_RUN_SPEED: usize = 0x718;
    const CH_WALK_SPEED: usize = 0x71c;
    const CH_SPEED_SCALE: usize = 0x720;
    const CH_INFO: usize = 0x788;
    const CH_PROP_TAG: usize = 0x790;
    const CH_ATTACHMENTS: usize = 0x79c;
    const CH_EQUIPMENT: usize = 0x7c8;
    // ai_state
    const AI_MODE: usize = 0;
    const AI_SUBMODE: usize = 4;
    const AI_PREV_MODE: usize = 8;
    const AI_PREV_SUBMODE: usize = 0xc;
    const AI_PENDING_MODE: usize = 0x10;
    const AI_PENDING_SUBMODE: usize = 0x14;
    const AI_TIMER: usize = 0x1c;
    const AI_TIMER40: usize = 0x40;
    const AI_TIMER44: usize = 0x44;
    const AI_UNK48: usize = 0x48;
    const AI_OWNER: usize = 0x50;
    const AI_FLAGS: usize = 0x58;
    const AI_TRAVEL_DEST: usize = 0x5c;
    const AI_TARGET: usize = 0x68;
    const AI_CAST_POINT: usize = 0x70;
    const AI_CAST_ARG: usize = 0x7c;
    const AI_WANDER_RADIUS: usize = 0x80;
    const AI_MODE_TARGET: usize = 0x8c;
    const AI_UNK88: usize = 0x90;
    const AI_EMERGE_MOVE: usize = 0x1b4;
    const AI_TURN_MOVE: usize = 0x1b8;
    const AI_DISABLE_TIMER: usize = 0x1c0;
    const AI_DISABLE_MS: usize = 0x1c4;
    const AI_GROUP: usize = 0x1c8;
    const AI_PATH_STARTED: usize = 0x21c;
    const AI_PREV_PATH_STARTED: usize = 0x220;
    const AI_STEER_OFFSET: usize = 0x228;
    const AI_PERCEPTION_TIMER: usize = 0x22c;
    const AI_STEER_SIDE: usize = 0x230;
    const AI_PATH: usize = 0x238;
    const AI_PATH_START: usize = 0x240;
    const AI_AVOID_HANDLE: usize = 0x24c;
    const AI_TIMER224: usize = 0x250;
    const AI_PATH_TIMER_A: usize = 0x254;
    const AI_PATH_TIMER_B: usize = 0x258;
    const AI_PATH_FLAGS: usize = 0x25c;
    // ai_group
    const G_LEADER: usize = 0x48;
    // char_info
    const CI_SPECIES: usize = 0x20;
    const CI_SIZE: usize = 0xe4;
    const CI_DEFAULT_WEAPONS: usize = 0x16e;
    const CI_SLOW_TURN_RATE: usize = 0x2d0;
    const CI_FAST_TURN_RATE: usize = 0x2d4;
    const CI_MOVING_TURN_RATE: usize = 0x2d8;
    const CI_HEAD_HEIGHT: usize = 0x308;
    // ai_path
    const P_POS: usize = 0;
    const P_LAYER: usize = 0xc;
    const P_DIR: usize = 0x10;
    const P_COST: usize = 0x1c;
    const P_FLAGS: usize = 0x20;
    const P_NEXT: usize = 0x28;
    // pf_edge, pf_cell, pf_graph, avoid_obstacle
    const E_A: usize = 0;
    const E_B: usize = 8;
    const E_FLAGS: usize = 0x10;
    const E_SIZE: usize = 0x18;
    const CELL_NUM_EDGES: usize = 0;
    const CELL_EDGES: usize = 8;
    const CELL_MAX_Y: usize = 0x14;
    const CELL_MIN_Y: usize = 0x18;
    const CELL_MIN_X: usize = 0x1c;
    const CELL_MAX_X: usize = 0x20;
    const CELL_NEXT: usize = 0x28;
    const GRAPH_SIZE: usize = 0x80;
    const GRAPH_CELLS: usize = 0x30;
    const OB_FLAGS: usize = 0;
    const OB_NUM_POINTS: usize = 2;
    const OB_SIZE: usize = 4;
    const OB_LAYER: usize = 6;
    const OB_POINTS: usize = 0x38;
    const OB_STRIDE: usize = 0x88;
    // Player, effect_object, move_info, character_instance
    const PL_NEXT: usize = 0;
    const PL_HANDLE: usize = 0x14;
    const PL_FLAGS: usize = 0x18;
    const FX_NEXT: usize = 0xa8;
    const FX_KIND: usize = 0xc0;
    const FX_AVOID_AREA: usize = 0x11c;
    const MV_ANIM: usize = 0x10;
    const MV_ID: usize = 0x1c;
    const INST_UNKB4: usize = 0xcc;

    // Constants of the unit.
    const PF_MAX_LAYERS: i32 = 20;
    const AVOID_NUM_OBSTACLES: usize = 14;
    const AVOID_OB_USED: u16 = 1;
    const AVOID_OB_PROHIBIT: u16 = 2;
    const PF_EDGE_SIDE: u16 = 1;
    const AI_STATE_IDLE: i32 = 1;
    const AI_STATE_TRAVELING: i32 = 2;
    const AI_STATE_CAST_SPELL: i32 = 4;
    const AI_STATE_DISABLED: i32 = 8;
    const AI_STATE_HIDING: i32 = 9;
    const AI_STATE_SNEAKING: i32 = 10;
    const AIS_TRAVEL_PATH: i32 = 0x00;
    const AIS_TRAVEL_STEER: i32 = 0x01;
    const AIS_TRAVEL_TURN: i32 = 0x02;
    const AIS_TRAVEL_FOLLOW: i32 = 0x03;
    const AIS_TRAVEL_FOLLOW_SLOW: i32 = 0x04;
    const AIS_TRAVEL_WAIT: i32 = 0x05;
    const AIS_TRAVEL_GOTO: i32 = 0x06;
    const AIS_TRAVEL_ESCORT: i32 = 0x07;
    const AIS_TRAVEL_WANDER: i32 = 0x08;
    const AIS_ENTER_HIDING: i32 = 0x09;
    const AIS_HIDING: i32 = 0x0a;
    const AIS_LEAVE_HIDING: i32 = 0x0b;
    const AIS_ENTER_SNEAKING: i32 = 0x0c;
    const AIS_LEAVE_SNEAKING: i32 = 0x0d;
    const AIS_CAST_SPELL: i32 = 0x27;
    const AIS_CAST_AT_TARGET: i32 = 0x28;
    const AIS_CAST_AT_POINT: i32 = 0x29;
    const AIS_TRAVEL_ASIDE: i32 = 0x2b;
    const AIS_KNOCKED_DOWN: i32 = 0x2c;
    const AIS_KNOCKED_DOWN_HOLD: i32 = 0x2d;
    const AIS_GET_UP: i32 = 0x2e;
    const AIS_PUSHED: i32 = 0x2f;
    const AIS_STUNNED: i32 = 0x30;
    const AIS_DISABLED_TIMED: i32 = 0x31;
    const MOVE_TURN_LEFT: i32 = 0xa5;
    const MOVE_TURN_RIGHT: i32 = 0xa6;
    const MOVE_KNOCKED_DOWN: i32 = 0x8e;
    const MOVE_GET_UP: i32 = 0x90;
    const MOVE_STUNNED: i32 = 0x91;
    const MOVE_SNEAK_IN: i32 = 0x27;
    const MOVE_SNEAK_OUT: i32 = 0x28;
    const SKILL_HIDE_SNEAK: usize = 0x16;
    const AI_GOAL_HIDE: i32 = 16;
    const AI_NO_SPELL: i32 = 0x6c;
    const CF_SUMMONLIKE: u32 = 0x2;
    const CF_SUMMON: u32 = 0x100;
    const AI_WALL_NONE: f32 = 1.0e9;
    const AI_AVOID_RADIUS: f32 = 1.25;
    const AI_AVOID_SIDE: f32 = 0.8;
    const AI_TURN_DEG: f32 = 57.295776;
    const AI_TURN_ANIM_TIME: f32 = 120.0;
    const AI_TURN_ANIM_SPEED: f32 = 0.95;

    // ---- Field access -----------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        core::ptr::read_unaligned(p.add(off) as *const T)
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        core::ptr::write_unaligned(p.add(off) as *mut T, v)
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
    unsafe fn csize(c: Ch) -> i32 {
        rd::<i32>(info(c), CI_SIZE)
    }
    #[inline(always)]
    unsafe fn pos(c: Ch) -> *mut vector3 {
        at::<vector3>(c, CH_POS)
    }
    #[inline(always)]
    unsafe fn fwd(c: Ch) -> f32 {
        rd::<f32>(c, CH_FORWARD_SPEED)
    }
    #[inline(always)]
    unsafe fn sscale(c: Ch) -> f32 {
        rd::<f32>(c, CH_SPEED_SCALE)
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
    unsafe fn pflags(s: Ai) -> u8 {
        rd::<u8>(s, AI_PATH_FLAGS)
    }
    #[inline(always)]
    unsafe fn set_pflags(s: Ai, v: u8) {
        wr::<u8>(s, AI_PATH_FLAGS, v)
    }
    #[inline(always)]
    unsafe fn path(s: Ai) -> Path {
        rd::<Path>(s, AI_PATH)
    }
    #[inline(always)]
    unsafe fn set_path(s: Ai, p: Path) {
        wr::<Path>(s, AI_PATH, p)
    }
    #[inline(always)]
    unsafe fn submode(s: Ai) -> i32 {
        rd::<i32>(s, AI_SUBMODE)
    }
    #[inline(always)]
    unsafe fn timer(s: Ai, off: usize) -> *mut i32 {
        at::<i32>(s, off)
    }
    #[inline(always)]
    unsafe fn travel_dest(s: Ai) -> *mut vector3 {
        at::<vector3>(s, AI_TRAVEL_DEST)
    }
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
    /// A written-out `a.z * b.z + a.y * b.y + a.x * b.x` (the unit's own order), unrounded.
    #[inline(always)]
    fn dot_zyx(a: vector3, b: vector3) -> f64 {
        w(a.z) * w(b.z) + w(a.y) * w(b.y) + w(a.x) * w(b.x)
    }
    /// vector2::from_xz (game/unnamed_pfgeom_0x4a4ee0.cpp 0x4a4ee0): (v.x, v.z).
    #[inline(always)]
    fn xz(v: vector3) -> vector2 {
        vector2 { x: v.x, y: v.z }
    }

    // ---- The C++ globals ------------------------------------------------------------------------------------------

    extern "C" {
        // This unit's (.data / .bss).
        static mut ai_mode_frame_counts: [i32; 13];
        static mut ai_path_remaining: f32;
        static mut ai_wall_hit_dist: f32;
        static mut ai_wall_hit_edge: *mut u8;
        static mut ai_wall_hit_layer: i32;
        static mut ai_wall_hit_obstacle: bool;
        static mut ai_wall_hit_a: *mut vector2;
        static mut ai_wall_hit_b: *mut vector2;
        static mut Use_turn_anims: bool;
        static mut turn_scaler: f32;
        static mut ai_turn_speed_factors: [f32; 11];
        // Other units'.
        static mut pf_graphs: u8; // pf_graph[3][20]: only its address is used
        static mut avoid_obstacles: u8; // avoid_obstacle[14]
        static mut avoid_obstacle_counts: [i8; 60];
        static mut pf_cur_size: i32;
        static mut Ai_path_wandering_enabled: bool;
        static mut ai_path_flag_59af59: bool;
        static mut ai_move_flags: u32;
        static mut living_list: u8; // Character sentinel
        static mut party_list: u8; // Player sentinel
        static mut fx_active_list: u8; // effect_object sentinel
        static mut cur_character: Ch;
        static mut game_flags: i32;
        static mut world_mouse_target_handle: i32;
        fn acosf(x: f32) -> f32;
    }

    // ---- The shims (modern/rust_ai_move.cpp) ----------------------------------------------------------------------

    extern "C" {
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_living_from_handle")] fn rs_cb_am_living_from_handle(h: i32) -> Ch;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_obj_from_handle")] fn rs_cb_am_obj_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_player_from_handle")] fn rs_cb_am_player_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_size_radius")] fn rs_cb_am_size_radius(c: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_get_forward_velocity")] fn rs_cb_am_get_forward_velocity(c: Ch, out: *mut vector3);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_distance_squared")] fn rs_cb_am_distance_squared(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_get_mount")] fn rs_cb_am_get_mount(c: Ch) -> Ch;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_get_rider")] fn rs_cb_am_get_rider(c: Ch) -> Ch;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_is_mount")] fn rs_cb_am_is_mount(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_get_speed")] fn rs_cb_am_get_speed(c: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_get_698")] fn rs_cb_am_get_698(c: Ch) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_is_mode")] fn rs_cb_am_is_mode(s: Ai, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_set_mode")] fn rs_cb_am_set_mode(s: Ai, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_go_idle")] fn rs_cb_am_go_idle(s: Ai);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_is_attacking")] fn rs_cb_am_is_attacking(s: Ai) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_goals_doors_goals_remove_type9")] fn rs_cb_am_goals_remove_type9(s: Ai);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_path_find_new")] fn rs_cb_am_path_find_new(s: Ai, from: *mut vector3, fl: i32, to: *mut vector3, tl: i32, size: i32, bias: f32) -> Path;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_path_to")] fn rs_cb_am_path_to(s: Ai, from: *mut vector3, fl: i32, to: *mut vector3, tl: i32, unused: i32, size: i32, append: bool, keep: bool) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_disable_31")] fn rs_cb_am_disable_31(s: Ai);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_goals_doors_goal_remove")] fn rs_cb_am_goal_remove(s: Ai, slot: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_goals_doors_goal_find")] fn rs_cb_am_goal_find(s: Ai, mask: i32, ty: i32, a: i32, b: i32, c: i32, d: *mut vector3, e: i32, f: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_boss_turn_rate_override")] fn rs_cb_am_boss_turn_rate_override(s: Ai) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_am_timer_elapsed(t: *mut i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_am_timer_set(t: *mut i32, ms: i32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn rs_cb_am_timer_set_random(t: *mut i32, min_ms: i32, max_ms: i32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_mem_time_gt_valid")] fn rs_cb_am_timer_valid(t: *mut i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_mem_time_gt_invalidate")] fn rs_cb_am_timer_invalidate(t: *mut i32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_cb_am_timer_elapsed_time(t: *mut i32) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_v3_normalize_safe")] fn rs_cb_am_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_v3_normalize")] fn rs_cb_am_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_v3_normalize_length")] fn rs_cb_am_normalize_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_v3_normalize_safe_length")] fn rs_cb_am_normalize_safe_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_v3_zero")] fn rs_cb_am_zero(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_v3_random_direction")] fn rs_cb_am_random_direction(v: *mut vector3);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_vq_rotate_about_axis")] fn rs_cb_am_rotate_about_axis(out: *mut vector3, v: *const vector3, angle: f32, origin: *const vector3, axis: *const vector3);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_pf_point_is_navigable")] fn rs_cb_am_pf_point_is_navigable(p: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_pf_first_edge_crossing")] fn rs_cb_am_pf_first_edge_crossing(seg: *const Seg, layer: i32, hit: *mut vector2, hit_layer: *mut i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_seg2d_segment_intersect")] fn rs_cb_am_seg2d_segment_intersect(a: *const u8, b: *const u8, out: *mut vector2) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_avoidance_avoid_segment_hits_prim")] fn rs_cb_am_avoid_segment_hits_prim(ob: *const u8, a: *const vector2, b: *const vector2, margin: f32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_seg2d_closest_point")] fn rs_cb_am_seg2d_closest_point(p: *mut vector2, s: *const Seg, out: *mut vector2);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_pf_select_graph")] fn rs_cb_am_pf_select_graph(size: i32, layer: i32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_pf_straight_walk_clear")] fn rs_cb_am_pf_straight_walk_clear(a: *const vector2, al: i32, b: *const vector2, bl: i32, flags: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_path_pop_node")] fn rs_cb_am_ai_path_pop_node(p: Path) -> Path;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_path_find")] fn rs_cb_am_ai_path_find(from: *const vector3, fl: i32, to: *mut vector3, tl: i32, size: i32, bias: f32) -> Path;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_ai_path_free")] fn rs_cb_am_ai_path_free(p: Path);
        fn rs_cb_am_ai_path_node_create_b(pos: *const vector3, layer: i32, next: Path) -> Path;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_pf_check_direct_walk")] fn rs_cb_am_pf_check_direct_walk(from: *const vector3, to: *const vector3, layer: i32, size: i32, max_len: *const f32) -> bool;
        fn rs_cb_am_pf_trace_edge_crossings(p: *const vector3, layer: i32, dest: *const vector3) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_pf_find_nearest_navigable_point")] fn rs_cb_am_pf_find_nearest_navigable_point(p: *mut vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_engine_misc_frand")] fn rs_cb_am_frand() -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_engine_misc_frand_range")] fn rs_cb_am_frand_range(lo: f32, hi: f32) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_mem_time_timer_get")] fn rs_cb_am_timer_get(scale: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_move_playing")] fn rs_cb_am_move_playing(c: Ch, anim: i32, t: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_get_current_move")] fn rs_cb_am_get_current_move(c: Ch) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_find_move")] fn rs_cb_am_find_move(c: Ch, cat: i32, id: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_play_move")] fn rs_cb_am_play_move(c: Ch, m: i32, speed: f32, keep: bool, clear: bool, held: bool) -> i32;
        fn rs_cb_am_clear_action_anims(c: Ch);
        fn rs_cb_am_set_anim_speed(c: Ch, anim: i32, scale: f32);
        fn rs_cb_am_get_root_velocity(c: Ch);
        fn rs_cb_am_sum_root_velocity(c: Ch, out: *mut vector3);
        fn rs_cb_am_orthogonalize(c: Ch);
        fn rs_cb_am_orient_mul(c: Ch, rot: *const f32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_matrix_set_from_angles")] fn rs_cb_am_set_from_angles(m: *mut f32, p: f32, b: f32, h: f32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_set_6ac")] fn rs_cb_am_set_6ac(c: Ch, v: f32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_stopping_distance")] fn rs_cb_am_stopping_distance(c: Ch, out: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_distance_to_reach_speed")] fn rs_cb_am_distance_to_reach_speed(c: Ch, s: f32) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_distance_to_reach_blend")] fn rs_cb_am_distance_to_reach_blend(c: Ch, b: f32) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_harm_has_status")] fn rs_cb_am_has_status(c: Ch, s: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_ai_add_goal9")] fn rs_cb_am_ai_add_goal9(c: Ch, p: *mut vector3, layer: i32, pri: i32, a: bool);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_move_trigger_fired")] fn rs_cb_am_move_trigger_fired(c: Ch, trig: i32, latch: bool) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_move_finished")] fn rs_cb_am_move_finished(c: Ch, m: i32) -> bool;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_harm_perform_spell_cast")] fn rs_cb_am_perform_spell_cast(c: Ch, spell: i32, arg: bool) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_harm_status_effect_add")] fn rs_cb_am_status_effect_add(c: Ch, status: i32, ms: i32, spell: i32, value: f32, source: i32, permanent: bool);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_records_clear_flag")] fn rs_cb_am_clear_flag_2_4(c: Ch);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_move_progress")] fn rs_cb_am_move_progress(c: Ch, anim: i32) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_update_locomotion_anim")] fn rs_cb_am_update_locomotion_anim(c: Ch);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_char_motion_set_speed_scale")] fn rs_cb_am_set_speed_scale(c: Ch, s: f32, now: bool);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_goals_doors_character_is_locally_controlled")] fn rs_cb_am_is_locally_controlled(c: Ch) -> bool;
        fn rs_cb_am_mp_send_character_walk(c: Ch, walk: bool);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_characterinfo_summon_find_charinfo")] fn rs_cb_am_summon_find_charinfo(spell: i32) -> i32;
        fn rs_cb_am_mp_summon_try_claim() -> i32;
        fn rs_cb_am_mp_send_cast_anim(c: Ch, spell: i32, flag: bool);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_gameplay_party_toggle_hold")] fn rs_cb_am_party_toggle_hold() -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_player_start_skill_cooldown")] fn rs_cb_am_player_start_skill_cooldown(c: Ch, skill: i32);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_shops_item_page_in")] fn rs_cb_am_item_page_in(ty: i32, slot: i32, unused: i32) -> i32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_item_create_weapon")] fn rs_cb_am_item_create_weapon(ty: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_character_equip_item")] fn rs_cb_am_character_equip_item(o1: *mut *mut u8, o2: *mut *mut u8, c: Ch, slot: i32, item: *mut u8);
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_object_life_spell_cast_execute")] fn rs_cb_am_spell_cast_execute(c: Ch, spell: i32, target: i32, p: *mut vector3, layer: i32, a: i32, st: i32, b: i32);
        fn rs_cb_am_fx_time_left(fx: *mut u8) -> f32;
        #[cfg_attr(feature = "retired_ai_move", link_name = "rs_avoidance_avoid_area_remove")] fn rs_cb_am_avoid_area_remove(slot: i32);
        fn rs_cb_am_print_destroying_aa();
    }

    // ---- Wall probes ------------------------------------------------------------------------------------------------

    /// 0x4b15a0 ai_find_nearest_wall_hit.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_ai_find_nearest_wall_hit(from: *mut vector2, to: *mut vector2, dir: *mut vector3, size: i32,
                                                             layer: i32, obstacles: bool) -> bool {
        count(C_FIND_NEAREST_WALL_HIT);
        let mut hit = false;
        let mut pt = vector2::default();
        ai_wall_hit_edge = null_mut();
        ai_wall_hit_dist = AI_WALL_NONE;
        let mv = Seg { a: from, b: to, _rest: [0; 8] };
        let (fx, fy, tx, ty) = ((*from).x, (*from).y, (*to).x, (*to).y);
        let (min_x, max_x) = if fx < tx { (fx, tx) } else { (tx, fx) };
        let (min_y, max_y) = if fy < ty { (fy, ty) } else { (ty, fy) };
        let index = size.wrapping_mul(PF_MAX_LAYERS).wrapping_add(layer);
        let graph = (addr_of_mut!(pf_graphs) as *mut u8).offset(index as isize * GRAPH_SIZE as isize);
        let mut cell = rd::<*mut u8>(graph, GRAPH_CELLS);
        while !cell.is_null() {
            if !(min_x < rd::<f32>(cell, CELL_MAX_X)) || !(max_x > rd::<f32>(cell, CELL_MIN_X))
                || !(min_y < rd::<f32>(cell, CELL_MAX_Y)) || !(max_y > rd::<f32>(cell, CELL_MIN_Y))
            {
                cell = rd::<*mut u8>(cell, CELL_NEXT);
                continue;
            }
            let mut e = rd::<*mut u8>(cell, CELL_EDGES);
            let mut i = 0;
            while i < rd::<i32>(cell, CELL_NUM_EDGES) {
                let (a, b) = if rd::<u16>(e, E_FLAGS) & PF_EDGE_SIDE != 0 {
                    (rd::<*mut vector2>(e, E_A), rd::<*mut vector2>(e, E_B))
                } else {
                    (rd::<*mut vector2>(e, E_B), rd::<*mut vector2>(e, E_A))
                };
                let (a, b) = (*a, *b);
                if (w(a.y) - w(b.y)) * w((*dir).x) + (w(b.x) - w(a.x)) * w((*dir).z) < 0.0
                    && rs_cb_am_seg2d_segment_intersect(&mv as *const Seg as *const u8, e, &mut pt) == 1
                {
                    let dx = pt.x - (*from).x;
                    let dy = pt.y - (*from).y;
                    let d = (w(dx) * w(dx) + w(dy) * w(dy)) as f32;
                    if d < ai_wall_hit_dist {
                        ai_wall_hit_edge = e;
                        ai_wall_hit_dist = d;
                        ai_wall_hit_layer = layer;
                        ai_wall_hit_obstacle = false;
                        hit = true;
                    }
                }
                i += 1;
                e = e.add(E_SIZE);
            }
            cell = rd::<*mut u8>(cell, CELL_NEXT);
        }
        if obstacles {
            let mut n = 0i32;
            let counts = addr_of_mut!(avoid_obstacle_counts) as *mut i8;
            let obs = addr_of_mut!(avoid_obstacles) as *mut u8;
            for k in 0..AVOID_NUM_OBSTACLES {
                let ob = obs.add(k * OB_STRIDE);
                if n == *counts.offset(index as isize) as i32 {
                    break;
                }
                let fl = rd::<u16>(ob, OB_FLAGS);
                if fl & AVOID_OB_USED != 0 && fl & AVOID_OB_PROHIBIT != 0 && rd::<i16>(ob, OB_LAYER) as i32 == layer
                    && rd::<i16>(ob, OB_SIZE) as i32 == size
                {
                    n += 1;
                    if rs_cb_am_avoid_segment_hits_prim(ob, from, to, -0.1) {
                        let cnt = rd::<i16>(ob, OB_NUM_POINTS) as i32;
                        let pts = ob.add(OB_POINTS) as *mut vector2;
                        let mut prev = cnt - 1;
                        let mut j = 0;
                        while j < cnt {
                            let edge = Seg { a: pts.offset(prev as isize), b: pts.offset(j as isize), _rest: [0; 8] };
                            prev = j;
                            if rs_cb_am_seg2d_segment_intersect(&mv as *const Seg as *const u8, &edge as *const Seg as *const u8, &mut pt) == 1 {
                                let dx = pt.x - (*from).x;
                                let dy = pt.y - (*from).y;
                                let d = (w(dx) * w(dx) + w(dy) * w(dy)) as f32;
                                if d < ai_wall_hit_dist {
                                    ai_wall_hit_a = edge.a;
                                    ai_wall_hit_b = edge.b;
                                    ai_wall_hit_dist = d;
                                    ai_wall_hit_layer = layer;
                                    ai_wall_hit_obstacle = true;
                                    hit = true;
                                }
                            }
                            j += 1;
                        }
                    }
                }
            }
        }
        hit
    }

    /// 0x4b18e0 ai_probe_move_for_walls.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_ai_probe_move_for_walls(p: *mut vector3, mv: *mut vector3, size: i32, mut layer: i32,
                                                            obstacles: bool) -> bool {
        count(C_PROBE_MOVE_FOR_WALLS);
        let mut a = xz(*p);
        let end = vector3 { x: (*p).x + (*mv).x, y: (*p).y + (*mv).y, z: (*p).z + (*mv).z };
        let mut b = xz(end);
        let mut hit = vector2::default();
        let mut next_layer = 0i32;
        loop {
            let seg = Seg { a: &mut a, b: &mut b, _rest: [0; 8] };
            if !rs_cb_am_pf_first_edge_crossing(&seg, layer, &mut hit, &mut next_layer) {
                break;
            }
            if rs_am_ai_find_nearest_wall_hit(&mut a, &mut hit, mv, size, layer, obstacles) {
                return true;
            }
            a = hit;
            layer = next_layer;
        }
        rs_am_ai_find_nearest_wall_hit(&mut a, &mut b, mv, size, layer, obstacles)
    }

    /// 0x4b1a00 closest_approach_time.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_closest_approach_time(va: *mut vector3, vb: *mut vector3, a: *mut u8, b: *mut u8) -> f32 {
        count(C_CLOSEST_APPROACH_TIME);
        let dv = sub(*vb, *va);
        let xx = dv.x * dv.x;
        let yy = dv.y * dv.y;
        let zz = dv.z * dv.z;
        if w(dv.x) * w(dv.x) + w(dv.y) * w(dv.y) + w(dv.z) * w(dv.z) < w(0.0001) {
            return 0.0;
        }
        let dp = sub(v3(a, CH_POS), v3(b, CH_POS));
        ((w(dp.z) * w(dv.z) + w(dp.y) * w(dv.y) + w(dp.x) * w(dv.x)) / (w(xx) + w(yy) + w(zz))) as f32
    }

    // ---- Steering ---------------------------------------------------------------------------------------------------

    /// `(a->size_radius() + b->size_radius()) * k`, rounded (the calls in source order).
    #[inline(always)]
    unsafe fn radii(a: Ch, b: Ch, k: f32) -> f32 {
        let ra = rs_cb_am_size_radius(a);
        let rb = rs_cb_am_size_radius(b);
        ((w(ra) + w(rb)) * w(k)) as f32
    }

    /// 0x4b1aa0 ai_state::avoid_characters.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_avoid_characters(s: Ai) -> bool {
        count(C_AVOID_CHARACTERS);
        let mut blocked = false;
        let mut avoid: Ch = null_mut();
        let mut vel = vector3::default();
        let mut other_vel = vector3::default();
        if !rs_cb_am_timer_elapsed(timer(s, AI_TIMER224)) {
            return false;
        }
        let o = owner(s);
        if cflags(o) & 0x20 != 0 {
            return false;
        }
        let mut t_hit = ai_path_remaining - rs_cb_am_size_radius(o);
        if t_hit > 1.0 {
            t_hit = 1.0;
        }
        rs_cb_am_get_forward_velocity(o, &mut vel);
        let living = addr_of_mut!(living_list) as Ch;
        'steer: {
            if ctype(o) == 7 && o != cur_character {
                let d2 = rs_cb_am_distance_squared(pos(o), pos(cur_character));
                let r = radii(cur_character, o, AI_AVOID_RADIUS);
                if w(d2) < w(r) * w(r) {
                    t_hit = 0.0;
                    avoid = cur_character;
                    if !avoid.is_null() {
                        break 'steer;
                    }
                }
            }
            if w(vel.x) * w(vel.x) + w(vel.z) * w(vel.z) + w(vel.y) * w(vel.y) < w(0.05) {
                return false;
            }
            // the character avoided last time
            let c = rs_cb_am_living_from_handle(rd::<i32>(s, AI_AVOID_HANDLE));
            if !c.is_null() && cflags(c) & 0x20 == 0 {
                let d = sub(*pos(c), *pos(o));
                if dot_zyx(d, v3(o, CH_FVEC)) > 0.0 {
                    rs_cb_am_get_forward_velocity(c, &mut other_vel);
                    let t = rs_am_closest_approach_time(&mut vel, &mut other_vel, o, c);
                    if t > 0.0 && t < t_hit {
                        let mut cp = add(*pos(c), scale(other_vel, t));
                        let mut op = add(*pos(o), scale(vel, t));
                        let d2 = rs_cb_am_distance_squared(&mut op, &mut cp);
                        let r = radii(c, o, AI_AVOID_RADIUS);
                        if w(d2) < w(r) * w(r) {
                            blocked = true;
                        }
                    }
                }
            }
            // the nearest one on a collision course
            let mut c = rd::<Ch>(living, CH_LIVE_NEXT);
            while c != living {
                let next = |c: Ch| rd::<Ch>(c, CH_LIVE_NEXT);
                if cflags(c) & 0x22 != 0 {
                    c = next(c);
                    continue;
                }
                let target_handle = rd::<i32>(ai_of(o), AI_TARGET);
                let mut mount_handle = -1;
                let t = rs_cb_am_living_from_handle(target_handle);
                if !t.is_null() {
                    let m = rs_cb_am_get_mount(t);
                    if !m.is_null() {
                        mount_handle = handle(m);
                    }
                }
                if c == o || handle(c) == target_handle || handle(c) == mount_handle {
                    c = next(c);
                    continue;
                }
                if !(rs_cb_am_distance_squared(pos(o), pos(c)) < 50.0) {
                    c = next(c);
                    continue;
                }
                let d = sub(*pos(c), *pos(o));
                if !(dot_zyx(d, v3(o, CH_FVEC)) > 0.0) {
                    c = next(c);
                    continue;
                }
                rs_cb_am_get_forward_velocity(c, &mut other_vel);
                let tc = rs_am_closest_approach_time(&mut vel, &mut other_vel, o, c);
                if tc > 0.0 && tc < t_hit {
                    let mut cp = add(*pos(c), scale(other_vel, tc));
                    let mut op = add(*pos(o), scale(vel, tc));
                    let d2 = rs_cb_am_distance_squared(&mut op, &mut cp);
                    let r = radii(c, o, AI_AVOID_RADIUS);
                    if w(d2) < w(r) * w(r) {
                        avoid = c;
                        t_hit = tc;
                    }
                }
                c = next(c);
            }
            if !avoid.is_null() {
                break 'steer;
            }
            // following someone: anyone overlapping now
            if rs_cb_am_is_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW) {
                let mut c = rd::<Ch>(living, CH_LIVE_NEXT);
                while c != living {
                    if cflags(c) & 0x20 == 0 && c != o {
                        let d2 = rs_cb_am_distance_squared(pos(o), pos(c));
                        let r = radii(c, o, AI_AVOID_RADIUS);
                        if w(d2) < w(r) * w(r) {
                            t_hit = 0.0;
                            avoid = c;
                        }
                    }
                    c = rd::<Ch>(c, CH_LIVE_NEXT);
                }
                if !avoid.is_null() {
                    break 'steer;
                }
            }
            return blocked;
        }
        // steer
        wr::<i32>(s, AI_AVOID_HANDLE, handle(avoid));
        rs_cb_am_get_forward_velocity(avoid, &mut other_vel);
        blocked = false;
        let ap = add(*pos(avoid), scale(other_vel, t_hit));
        let op = add(*pos(o), scale(vel, t_hit));
        let mut diff = sub(ap, op);
        let side = radii(o, avoid, AI_AVOID_SIDE);
        let rvec = v3(o, CH_RVEC);
        let sd = dot_zyx(diff, rvec) as f32;
        let mut dest = if sd > 0.0 { sub(ap, scale(rvec, side)) } else { add(ap, scale(rvec, side)) };
        if !rs_cb_am_pf_point_is_navigable(&dest, csize(o), layer(avoid)) {
            blocked = true;
            dest = if sd > 0.0 { add(ap, scale(rvec, side)) } else { sub(ap, scale(rvec, side)) };
            if !rs_cb_am_pf_point_is_navigable(&dest, csize(o), layer(avoid)) {
                blocked = false;
            }
        }
        let dist = sqrt_f64(w(diff.z) * w(diff.z) + w(diff.y) * w(diff.y) + w(diff.x) * w(diff.x)) as f32;
        rs_cb_am_normalize_safe(&mut diff);
        let overlap = radii(avoid, o, 2.0);
        let mut gap = overlap - dist;
        if gap < 0.0 {
            gap = 0.0;
        }
        let push = vector3 { x: diff.x * gap, y: diff.y * gap, z: diff.z * gap };
        let rvec = v3(o, CH_RVEC);
        let mut steer = (-(dot_zyx(push, rvec) * w(rd::<f32>(info(o), CI_MOVING_TURN_RATE))) / w(overlap)) as f32;
        wr::<f32>(s, AI_STEER_SIDE, steer);
        if blocked {
            steer *= -1.5;
            wr::<f32>(s, AI_STEER_SIDE, steer);
        }
        let rvec = v3(o, CH_RVEC);
        if dot_zyx(diff, rvec) < 0.0 {
            *travel_dest(s) = add(*pos(o), rvec);
        } else {
            *travel_dest(s) = sub(*pos(o), rvec);
        }
        if dot(diff, v3(o, CH_FVEC)) > 0.5 && t_hit < 0.5 {
            set_pflags(s, pflags(s) | 1);
        }
        wr::<i32>(s, AI_PATH_STARTED, 2);
        true
    }

    /// 0x4b2510 ai_state::steer_jitter.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_steer_jitter(s: Ai, dt: f32) {
        count(C_STEER_JITTER);
        let limit = dt * 0.05;
        let decay = 0.025 / dt;
        let mut so = (w(rd::<f32>(s, AI_STEER_OFFSET)) * (1.0 - w(decay))) as f32;
        wr::<f32>(s, AI_STEER_OFFSET, so);
        so = rs_cb_am_frand_range(-0.015, 0.015) + so;
        so = maths::reflect(so, limit);
        wr::<f32>(s, AI_STEER_OFFSET, so);
        let o = owner(s);
        *travel_dest(s) = add(add(add(*pos(o), v3(o, CH_CENTRE)), scale(v3(o, CH_FVEC), 2.0)), scale(v3(o, CH_RVEC), so));
    }

    /// 0x4b2670 ai_state::path_closest_point.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_path_closest_point(s: Ai, max_dist: f32) {
        count(C_PATH_CLOSEST_POINT);
        let mut found = false;
        let mut n = 5;
        let mut best_d = 0.0f32;
        let mut closest = vector2::default();
        let mut best = vector2::default();
        rs_cb_am_timer_get(1000000);
        let p0 = path(s);
        if p0.is_null() {
            return;
        }
        let o = owner(s);
        let ahead = (w(fwd(o)) * 2.0 / w(sscale(o))) as f32;
        let p = add(add(*pos(o), v3(o, CH_CENTRE)), scale(v3(o, CH_FVEC), ahead));
        let mut look = xz(p);
        let q = sub(v3(p0, P_POS), scale(v3(p0, P_DIR), 50.0));
        let mut prev = xz(q);
        let mut cur = vector2::default();
        let mut node = p0;
        while !node.is_null() {
            let k = n;
            n -= 1;
            if k == 0 {
                break;
            }
            cur = xz(v3(node, P_POS));
            let seg = Seg { a: &mut prev, b: &mut cur, _rest: [0; 8] };
            rs_cb_am_seg2d_closest_point(&mut look, &seg, &mut closest);
            let dx = look.x - closest.x;
            let dy = look.y - closest.y;
            let d = (w(dx) * w(dx) + w(dy) * w(dy)) as f32;
            if !found || d < best_d {
                best_d = d;
                best = closest;
                found = true;
            }
            prev = cur;
            node = rd::<Path>(node, P_NEXT);
        }
        let _ = cur;
        if found && best_d > max_dist {
            (*travel_dest(s)).x = best.x;
            (*travel_dest(s)).z = best.y;
        }
    }

    /// 0x4b2890 ai_state::wall_avoid_steer.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_wall_avoid_steer(s: Ai) {
        count(C_WALL_AVOID_STEER);
        let o = owner(s);
        'clear: {
            if fwd(o) < 0.01 {
                break 'clear;
            }
            let sp = rs_cb_am_get_speed(o);
            let mut look = (w(sp) / w(sscale(o)) * 2.5 + w(0.1)) as f32;
            look = if look < 2.0 { look } else { 2.0 };
            let mut mv = scale(v3(o, CH_FVEC), look);
            let mut center = add(v3(o, CH_CENTRE), *pos(o));
            let hit = rs_am_ai_probe_move_for_walls(&mut center, &mut mv, csize(o), layer(o), false);
            let d2 = ai_wall_hit_dist;
            if !hit || w(ai_path_remaining) * w(ai_path_remaining) <= w(d2) {
                break 'clear;
            }
            let p = path(s);
            *travel_dest(s) = v3(p, P_POS);
            if pflags(s) & 2 == 0 {
                let d = sub(sub(v3(p, P_POS), *pos(o)), v3(o, CH_CENTRE));
                let f = v3(o, CH_FVEC);
                let side = (w(d.x) * w(f.z) - w(d.z) * w(f.x)) as f32;
                if side == 0.0 {
                    set_pflags(s, pflags(s) & !2);
                    return;
                }
                wr::<f32>(s, AI_STEER_SIDE, if side < 0.0 { -1.0 } else { 1.0 });
            }
            let mut k = (1.0 / ((w(d2) + 1.0) * (w(d2) + 1.0)) * w(rd::<f32>(info(o), CI_MOVING_TURN_RATE))) as f32;
            if rd::<f32>(s, AI_STEER_SIDE) < 0.0 {
                k = -k;
            }
            wr::<f32>(s, AI_STEER_SIDE, k);
            if d2 < 1.0 {
                set_pflags(s, pflags(s) | 1);
            }
            wr::<f32>(s, AI_STEER_OFFSET, 0.0);
            set_pflags(s, pflags(s) | 2);
            rs_cb_am_timer_set(timer(s, AI_TIMER224), 500);
            return;
        }
        set_pflags(s, pflags(s) & !2);
    }

    /// 0x4b2af0 ai_state::turn_towards.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_turn_towards(s: Ai, point: *mut vector3, boss_rate: bool) -> bool {
        count(C_TURN_TOWARDS);
        let o = owner(s);
        let mut dt = rd::<f32>(o, CH_FRAMETIME);
        if rs_cb_am_is_mount(o) && rd::<f32>(o, CH_FRAMETIME) == 0.0 {
            let rider = rs_cb_am_get_rider(o);
            if !rider.is_null() {
                dt = rd::<f32>(rider, CH_FRAMETIME);
            }
        }
        set_sflags(s, sflags(s) & !0x20);
        let mut max_turn: f32;
        'apply: {
            if rd::<i32>(s, AI_PATH_STARTED) == 2 {
                max_turn = dt * rd::<f32>(s, AI_STEER_SIDE);
                break 'apply;
            }
            let mut d = add(sub(*point, *pos(o)), v3(o, CH_CENTRE));
            d.y = 0.0;
            if rs_cb_am_normalize_length(&mut d) == 0.0 {
                return false;
            }
            let mut want = d;
            let mut fr1 = v3(o, CH_FVEC);
            let mut fr0 = v3(o, CH_RVEC);
            if boss_rate {
                let rate = rs_cb_am_boss_turn_rate_override(s);
                if rate != 0.0 {
                    let origin = vector3::default();
                    rs_cb_am_rotate_about_axis(&mut fr1, at(o, CH_FVEC), rate, &origin, at(o, CH_UVEC));
                    let origin = vector3::default();
                    rs_cb_am_rotate_about_axis(&mut fr0, at(o, CH_RVEC), rate, &origin, at(o, CH_UVEC));
                    let origin = vector3::default();
                    rs_cb_am_rotate_about_axis(&mut want, &d, -rate, &origin, at(o, CH_UVEC));
                }
            }
            let _ = fr0;
            let mut cos_a = (w(fr1.z) * w(d.z) + w(fr1.x) * w(d.x) + w(fr1.y) * w(d.y)) as f32;
            let side = dot_zyx(want, v3(o, CH_RVEC)) as f32;
            if cos_a >= 1.0 {
                cos_a = 1.0;
            } else if cos_a <= -1.0 {
                cos_a = -1.0;
            }
            let angle = acosf(cos_a);
            let mut t = 0.0f32;
            'compare: {
                if fwd(o) < 0.01 {
                    let inf = info(o);
                    max_turn = dt * rd::<f32>(inf, CI_FAST_TURN_RATE);
                    if cos_a > 0.3 {
                        max_turn = dt * rd::<f32>(inf, CI_SLOW_TURN_RATE);
                    }
                    if Use_turn_anims && cos_a < 0.707 {
                        if rs_cb_am_move_playing(o, rd::<i32>(s, AI_TURN_MOVE), null_mut()) {
                            let cm = rs_cb_am_get_current_move(o);
                            let id = rd::<i32>(cm, MV_ID);
                            if (id == MOVE_TURN_LEFT && side >= 0.0) || (id == MOVE_TURN_RIGHT && side < 0.0) {
                                rs_cb_am_clear_action_anims(o);
                                wr::<i32>(s, AI_TURN_MOVE, -1);
                            }
                        }
                        if !rs_cb_am_move_playing(o, rd::<i32>(s, AI_TURN_MOVE), &mut t) {
                            let m = if side >= 0.0 {
                                rs_cb_am_find_move(o, 9, MOVE_TURN_RIGHT)
                            } else {
                                rs_cb_am_find_move(o, 9, MOVE_TURN_LEFT)
                            };
                            if m.is_null() {
                                break 'compare;
                            }
                            let tm = rs_cb_am_play_move(o, m as usize as i32, 1.0, false, false, false);
                            wr::<i32>(s, AI_TURN_MOVE, tm);
                            rs_cb_am_move_playing(o, tm, &mut t);
                            let sc = (w(AI_TURN_ANIM_SPEED) * (w(AI_TURN_ANIM_TIME) / (w(angle) * w(AI_TURN_DEG)))) as f32;
                            rs_cb_am_set_anim_speed(o, rd::<i32>(m, MV_ANIM), sc);
                        }
                        max_turn = (w(angle) / w(t) * w(dt)) as f32;
                    }
                } else {
                    max_turn = dt * rd::<f32>(info(o), CI_MOVING_TURN_RATE);
                }
            }
            if max_turn > angle {
                wr::<vector3>(o, CH_FVEC, want);
                rs_cb_am_orthogonalize(o);
                return false;
            }
            if side < 0.0 {
                max_turn = -max_turn;
            }
        }
        if rd::<u32>(ai_of(o), AI_FLAGS) & 0x10000000 != 0 {
            max_turn = turn_scaler * max_turn;
        }
        let mut rot = [0.0f32; 9];
        rs_cb_am_set_from_angles(rot.as_mut_ptr(), 0.0, 0.0, max_turn);
        rs_cb_am_orient_mul(o, rot.as_ptr());
        rs_cb_am_orthogonalize(o);
        set_sflags(s, sflags(s) | 0x20);
        true
    }

    // ---- Path following ---------------------------------------------------------------------------------------------

    /// 0x4b3010 ai_state::follow_path.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_follow_path(s: Ai, speed: f32) -> bool {
        count(C_FOLLOW_PATH);
        let o = owner(s);
        let mount = rs_cb_am_get_mount(o);
        if !mount.is_null() {
            return rs_am_follow_path(ai_of(mount), speed);
        }
        set_pflags(s, pflags(s) & !1);
        rs_cb_am_pf_select_graph(csize(o), layer(o));

        if rs_cb_am_timer_elapsed(timer(s, AI_PATH_TIMER_A)) {
            rs_cb_am_timer_set(timer(s, AI_PATH_TIMER_A), 1000);
            let p = path(s);
            if !p.is_null() && !rd::<Path>(p, P_NEXT).is_null() && rd::<i32>(p, P_FLAGS) & 3 == 0 {
                let a = xz(*pos(o));
                let nx = rd::<Path>(p, P_NEXT);
                let b = xz(v3(nx, P_POS));
                if rs_cb_am_pf_straight_walk_clear(&a, layer(o), &b, rd::<i32>(nx, P_LAYER), 7) {
                    wr::<vector3>(s, AI_PATH_START, v3(p, P_POS));
                    let np = rs_cb_am_ai_path_pop_node(p);
                    set_path(s, np);
                    let mut dir = sub(v3(np, P_POS), *pos(o));
                    dir.y = 0.0;
                    wr::<vector3>(np, P_DIR, dir);
                    rs_cb_am_normalize_safe(at(np, P_DIR));
                }
            }
        }

        'probed: {
            if rs_cb_am_timer_elapsed(timer(s, AI_PATH_TIMER_B)) {
                rs_cb_am_timer_set(timer(s, AI_PATH_TIMER_B), if ctype(o) == 7 { 200 } else { 1000 });
                set_pflags(s, pflags(s) & !0x10);
                let p = path(s);
                if !p.is_null() {
                    let mut mv = sub(v3(p, P_POS), *pos(o));
                    let mut from = *pos(o);
                    if rs_am_ai_probe_move_for_walls(&mut from, &mut mv, pf_cur_size, layer(o), true) {
                        let node = xz(v3(p, P_POS));
                        let mut corner = if ai_wall_hit_obstacle { *ai_wall_hit_a } else { *rd::<*mut vector2>(ai_wall_hit_edge, E_A) };
                        let mut insert = rs_cb_am_pf_straight_walk_clear(&corner, ai_wall_hit_layer, &node, rd::<i32>(p, P_LAYER), 7);
                        if !insert {
                            corner = if ai_wall_hit_obstacle { *ai_wall_hit_b } else { *rd::<*mut vector2>(ai_wall_hit_edge, E_B) };
                            insert = rs_cb_am_pf_straight_walk_clear(&corner, ai_wall_hit_layer, &node, rd::<i32>(p, P_LAYER), 7);
                        }
                        if !insert {
                            if ai_wall_hit_obstacle {
                                set_pflags(s, pflags(s) | 0x10);
                            } else {
                                let mut last = p;
                                while !rd::<Path>(last, P_NEXT).is_null() {
                                    last = rd::<Path>(last, P_NEXT);
                                }
                                let np = rs_cb_am_ai_path_find(pos(o), layer(o), at(last, P_POS), rd::<i32>(last, P_LAYER), csize(o), 0.0);
                                rs_cb_am_ai_path_free(p);
                                set_path(s, np);
                            }
                            break 'probed;
                        }
                        // insert: vector2::to_vector3 is (x, 0, y)
                        let c3 = vector3 { x: corner.x, y: 0.0, z: corner.y };
                        let np = rs_cb_am_ai_path_node_create_b(&c3, ai_wall_hit_layer, p);
                        if !np.is_null() {
                            let mut d = sub(v3(np, P_POS), *pos(o));
                            d.y = 0.0;
                            wr::<vector3>(np, P_DIR, d);
                            rs_cb_am_normalize_safe(at(np, P_DIR));
                            let p = path(s);
                            let mut d = sub(v3(p, P_POS), v3(np, P_POS));
                            d.y = 0.0;
                            wr::<vector3>(p, P_DIR, d);
                            rs_cb_am_normalize_safe(at(p, P_DIR));
                            set_path(s, np);
                        }
                    }
                }
            }
        }
        // probed:
        if pflags(s) & 0x10 != 0 {
            rs_cb_am_set_6ac(o, 0.0);
            return true;
        }
        if path(s).is_null() {
            set_sflags(s, sflags(s) & !0x10000000);
            return false;
        }
        let target = v3(path(s), P_POS);
        if rd::<i32>(s, AI_PATH_STARTED) == 1 && sflags(s) & 0x10000000 == 0 {
            *travel_dest(s) = target;
            if !rs_am_turn_towards(s, travel_dest(s), false) {
                wr::<i32>(s, AI_PATH_STARTED, 0);
            }
            ai_move_flags = 6;
            return true;
        }

        let mut dir = vector3 { x: target.x - (*pos(o)).x, y: 0.0, z: target.z - (*pos(o)).z };
        let mut dist = sqrt_f64(w(dir.x) * w(dir.x) + w(dir.z) * w(dir.z)) as f32;
        if dist != 0.0 {
            rs_cb_am_normalize_safe(&mut dir);
        } else {
            dir = v3(o, CH_FVEC);
        }
        ai_path_remaining = dist + rd::<f32>(path(s), P_COST);
        wr::<i32>(s, AI_PREV_PATH_STARTED, rd::<i32>(s, AI_PATH_STARTED));
        wr::<i32>(s, AI_PATH_STARTED, 0);

        let r: bool;
        'moving: {
            'facing: {
                if sflags(s) & 0x10000000 == 0 && !(fwd(o) < 0.01) {
                    if Ai_path_wandering_enabled && pflags(s) & 8 == 0 {
                        if !ai_path_flag_59af59 || !rs_am_avoid_characters(s) {
                            *travel_dest(s) = target;
                            let mut off = ((w(ai_path_remaining) - w(0.75)) * w(0.2)) as f32;
                            if off < 0.0 {
                                off = 0.0;
                            } else if off > 1.5 {
                                off = 1.5;
                            }
                            if rs_cb_am_is_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW) {
                                off = 0.0;
                            }
                            if rs_cb_am_timer_elapsed(timer(s, AI_PERCEPTION_TIMER)) {
                                rs_cb_am_timer_set(timer(s, AI_PERCEPTION_TIMER), 25);
                                rs_am_steer_jitter(s, 0.5);
                                rs_am_path_closest_point(s, off);
                            }
                        }
                        rs_am_wall_avoid_steer(s);
                        if dot_zyx(dir, v3(o, CH_FVEC)) < 0.0 {
                            *travel_dest(s) = target;
                            set_pflags(s, pflags(s) | 1);
                        }
                        let p = path(s);
                        if !p.is_null() && rd::<Path>(p, P_NEXT).is_null() {
                            *travel_dest(s) = add(target, scale(v3(p, P_DIR), 0.5));
                        }
                        r = rs_am_turn_towards(s, travel_dest(s), false);
                    } else {
                        if !ai_path_flag_59af59 || !rs_am_avoid_characters(s) {
                            *travel_dest(s) = target;
                        }
                        let p = path(s);
                        if !p.is_null() && rd::<Path>(p, P_NEXT).is_null() {
                            *travel_dest(s) = add(target, scale(v3(p, P_DIR), 0.5));
                        }
                        rs_am_wall_avoid_steer(s);
                        r = rs_am_turn_towards(s, travel_dest(s), false);
                    }
                } else {
                    *travel_dest(s) = target;
                    if sflags(s) & 0x10000000 == 0 {
                        rs_am_wall_avoid_steer(s);
                    }
                    r = rs_am_turn_towards(s, travel_dest(s), false);
                    if !r {
                        break 'facing;
                    }
                    set_pflags(s, pflags(s) | 1);
                }
                if r {
                    if fwd(o) < 0.01 {
                        ai_move_flags = 6;
                        return true;
                    }
                    break 'moving;
                }
            }
            // facing:
            set_sflags(s, sflags(s) & !0x10000000);
        }
        // moving:
        if !rs_cb_am_is_attacking(s) {
            ai_move_flags |= 2;
        }
        rs_cb_am_get_root_velocity(o);

        // pop the nodes behind the owner
        let mut p = path(s);
        dir = vector3 { x: (*at::<vector3>(p, P_POS)).x - (*pos(o)).x, y: 0.0, z: (*at::<vector3>(p, P_POS)).z - (*pos(o)).z };
        dist = rs_cb_am_normalize_length(&mut dir);
        if dist == 0.0 {
            rs_cb_am_zero(&mut dir);
        }
        while dot_zyx(dir, v3(p, P_DIR)) < 0.0 {
            wr::<vector3>(s, AI_PATH_START, v3(p, P_POS));
            p = rs_cb_am_ai_path_pop_node(p);
            set_path(s, p);
            if p.is_null() {
                return false;
            }
            dir = vector3 { x: (*at::<vector3>(p, P_POS)).x - (*pos(o)).x, y: 0.0, z: (*at::<vector3>(p, P_POS)).z - (*pos(o)).z };
            dist = rs_cb_am_normalize_length(&mut dir);
            if dist == 0.0 {
                rs_cb_am_zero(&mut dir);
            }
        }
        let first_dist = dist;
        if !p.is_null() {
            dist += rd::<f32>(p, P_COST);
            if !(dist > 0.0) {
                rs_cb_am_ai_path_free(p);
                set_path(s, null_mut());
                return false;
            }
        }

        let stop = rs_cb_am_stopping_distance(o, null_mut());
        let mut clear = (w(stop) + w(rd::<f32>(info(o), CI_HEAD_HEIGHT)) + 2.0) as f32;
        let mut n = path(s);
        while !n.is_null() && clear > 0.0 {
            if rs_cb_am_pf_check_direct_walk(pos(o), at(n, P_POS), layer(o), csize(o), &clear) {
                rs_cb_am_ai_path_free(path(s));
                set_path(s, null_mut());
                return false;
            }
            let dn = sub(*pos(o), v3(n, P_POS));
            // D27202: x, z, then y, as the binary.
            clear -= sqrt_f64(w(dn.x) * w(dn.x) + w(dn.z) * w(dn.z) + w(dn.y) * w(dn.y)) as f32;
            n = rd::<Path>(n, P_NEXT);
        }
        let reach = if speed < 0.001 { stop } else { rs_cb_am_distance_to_reach_speed(o, speed) };
        let ss = sscale(o);
        let mut target_speed = ss;
        let brake = ((w(ss) * 2.0) * (w(ss) * 2.0) / (w(rd::<f32>(o, CH_SLOWDOWN_RATE)) * w(ss) * 2.0)) as f32;
        if speed < 0.0001 {
            if dist <= reach {
                target_speed = 0.0;
            } else if dist <= brake {
                target_speed = ss;
            }
        } else if dist <= reach {
            target_speed = speed;
        } else if dist <= brake {
            target_speed = ((w(speed) + w(ss)) * 0.5) as f32;
        }
        let mut factor = 1.0f32;
        let p = path(s);
        if !p.is_null() && !rd::<Path>(p, P_NEXT).is_null() {
            let mut nd = sub(v3(rd::<Path>(p, P_NEXT), P_POS), *pos(o));
            rs_cb_am_normalize(&mut nd);
            let idx = maths::turn_factor_index(w(nd.x) * w(dir.x) + w(nd.z) * w(dir.z) + w(nd.y) * w(dir.y));
            if !(0..=10).contains(&idx) {
                count(E_TURN_FACTOR_INDEX);
            }
            // The C++ reads the table at any index; so does this (the same address). D27235: i32::MIN (a NaN
            // direction) reads entry 0, as the original's 32-bit address arithmetic does and the C++ does under
            // MODERN_BUILD (round 7 merge).
            let idx = if idx == i32::MIN { 0 } else { idx };
            factor = core::ptr::read_volatile((addr_of_mut!(ai_turn_speed_factors) as *const f32).offset(idx as isize));
        }
        factor *= sscale(o);
        if factor < fwd(o) && rs_cb_am_distance_to_reach_blend(o, factor / rd::<f32>(o, CH_RUN_SPEED)) > first_dist {
            target_speed = 0.0;
        }
        let f = v3(o, CH_FVEC);
        let facing_speed = ((w(dir.y) * w(f.y) + w(dir.z) * w(f.z) + w(dir.x) * w(f.x) + 1.0) * w(0.5) * w(sscale(o))) as f32;
        if facing_speed < target_speed {
            target_speed = facing_speed;
        }
        if pflags(s) & 1 != 0 {
            target_speed = 0.0;
        }
        if sscale(o) > 0.0 && target_speed > sscale(o) {
            target_speed = sscale(o);
        }
        rs_cb_am_set_6ac(o, target_speed);
        true
    }

    /// 0x4b3c80 ai_state::travel_steer_update.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_travel_steer_update(s: Ai) {
        count(C_TRAVEL_STEER_UPDATE);
        let o = owner(s);
        let inf = info(o);
        let mtr = rd::<f32>(inf, CI_MOVING_TURN_RATE);
        wr::<f32>(inf, CI_MOVING_TURN_RATE, mtr + mtr);
        let dest = travel_dest(s);
        let turning = rs_am_turn_towards(s, dest, false);
        let inf = info(owner(s));
        wr::<f32>(inf, CI_MOVING_TURN_RATE, rd::<f32>(inf, CI_MOVING_TURN_RATE) * 0.5);
        let living = addr_of_mut!(living_list) as Ch;
        if game_flags & 2 == 0 {
            let mut c = rd::<Ch>(living, CH_LIVE_NEXT);
            while c != living {
                if ctype(c) == 7 && rs_cb_am_is_mode(ai_of(c), AI_STATE_TRAVELING, AIS_TRAVEL_PATH) {
                    rs_cb_am_goals_remove_type9(ai_of(c));
                }
                c = rd::<Ch>(c, CH_LIVE_NEXT);
            }
        }
        if turning {
            return;
        }
        let mut slow = false;
        let mut max_speed = 99.9f32;
        if game_flags & 2 == 0 {
            let party = addr_of_mut!(party_list) as *mut u8;
            let mut p = rd::<*mut u8>(party, PL_NEXT);
            while p != party {
                let c = rs_cb_am_living_from_handle(rd::<i32>(p, PL_HANDLE));
                let o = owner(s);
                if c.is_null() || c == o || rd::<i32>(p, PL_FLAGS) & 4 != 0 {
                    p = rd::<*mut u8>(p, PL_NEXT);
                    continue;
                }
                if cflags(c) & CF_SUMMON == 0 {
                    if sscale(c) < max_speed && !rs_cb_am_has_status(c, 0xd) {
                        max_speed = sscale(c);
                    }
                    if rd::<u32>(ai_of(c), AI_FLAGS) & 0x8000000 == 0 {
                        slow = true;
                    }
                }
                if !rs_cb_am_is_mode(ai_of(c), AI_STATE_TRAVELING, -1) {
                    p = rd::<*mut u8>(p, PL_NEXT);
                    continue;
                }
                let o = owner(s);
                let mut d = sub(sub(*pos(c), *pos(o)), v3(o, CH_CENTRE));
                let len = rs_cb_am_normalize_safe_length(&mut d);
                let f = v3(o, CH_FVEC);
                if dot_zyx(d, f) > 0.5 && len < 3.0 {
                    let r = v3(o, CH_RVEC);
                    if w(d.z) * w(f.x) - w(d.x) * w(f.z) < 0.0 {
                        d = add(f, r);
                    } else {
                        d = sub(f, r);
                    }
                    let mut dst = add(*pos(c), scale(d, 3.0));
                    let ly = rs_cb_am_pf_trace_edge_crossings(pos(c), layer(c), &dst);
                    rs_cb_am_pf_find_nearest_navigable_point(&mut dst, csize(c), ly);
                    rs_cb_am_path_find_new(ai_of(c), pos(c), layer(c), &mut dst, ly, csize(c), 0.0);
                    rs_cb_am_ai_add_goal9(c, &mut dst, ly, 5000, true);
                    rs_cb_am_set_mode(ai_of(c), AI_STATE_TRAVELING, AIS_TRAVEL_ASIDE);
                }
                p = rd::<*mut u8>(p, PL_NEXT);
            }
        }
        let o = owner(s);
        let d = vector3 { x: (*dest).x - (*pos(o)).x, y: 0.0, z: (*dest).z - (*pos(o)).z };
        let dist = sqrt_f64(w(d.z) * w(d.z) + w(d.x) * w(d.x)) as f32;
        let mut speed = dist * sscale(o);
        if dist < 0.25 {
            speed = 0.0;
        } else if speed > sscale(o) {
            speed = sscale(o);
        }
        if slow {
            max_speed *= 0.8;
        }
        if speed > max_speed {
            speed = max_speed;
        }
        if sscale(o) > 0.0 && speed > sscale(o) {
            speed = sscale(o);
        }
        rs_cb_am_set_6ac(o, speed);
    }

    // ---- The mode handlers ------------------------------------------------------------------------------------------

    /// 0x4b4100 ai_state::mode_traveling_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_mode_traveling_frame(s: Ai) {
        count(C_MODE_TRAVELING_FRAME);
        let o = owner(s);
        if handle(o) == world_mouse_target_handle {
            let p = addr_of_mut!(ai_mode_frame_counts) as *mut i32;
            *p.add(AI_STATE_TRAVELING as usize) += 1;
        }
        let mount = rs_cb_am_get_mount(o);
        if !mount.is_null() && rs_cb_am_is_mode(ai_of(mount), AI_STATE_TRAVELING, AIS_TRAVEL_PATH) {
            return;
        }
        let done: bool;
        'idle: {
            match submode(s) {
                AIS_TRAVEL_PATH => done = rs_am_follow_path(s, 0.0),
                AIS_TRAVEL_GOTO | AIS_TRAVEL_ESCORT | AIS_TRAVEL_ASIDE => {
                    rs_am_follow_path(s, 0.0);
                    return;
                }
                AIS_TRAVEL_STEER => {
                    rs_am_travel_steer_update(s);
                    return;
                }
                AIS_TRAVEL_FOLLOW | AIS_TRAVEL_FOLLOW_SLOW => {
                    let g = rd::<*mut u8>(s, AI_GROUP);
                    if g.is_null() {
                        break 'idle;
                    }
                    let leader = rs_cb_am_living_from_handle(rd::<i32>(g, G_LEADER));
                    if leader.is_null() {
                        break 'idle;
                    }
                    let mut sp = rs_cb_am_get_speed(leader);
                    if submode(s) == AIS_TRAVEL_FOLLOW_SLOW {
                        sp *= 0.5;
                    }
                    if rs_am_follow_path(s, sp) {
                        return;
                    }
                    let o = owner(s);
                    if rs_cb_am_get_698(o) < 0.0001 {
                        rs_cb_am_set_mode(s, AI_STATE_TRAVELING, AIS_TRAVEL_WAIT);
                        return;
                    }
                    *travel_dest(s) = add(*pos(o), v3(leader, CH_FVEC));
                    rs_am_turn_towards(s, travel_dest(s), false);
                    let o = owner(s);
                    let v = if sp < sscale(o) { sp } else { sscale(o) };
                    rs_cb_am_set_6ac(o, v);
                    return;
                }
                AIS_TRAVEL_WAIT => {
                    let g = rd::<*mut u8>(s, AI_GROUP);
                    if g.is_null() {
                        break 'idle;
                    }
                    let leader = rs_cb_am_living_from_handle(rd::<i32>(g, G_LEADER));
                    if leader.is_null() {
                        break 'idle;
                    }
                    let o = owner(s);
                    if ctype(o) == 7 && rd::<u8>(rs_cb_am_player_from_handle(handle(o)), PL_FLAGS) & 4 != 0 {
                        break 'idle;
                    }
                    if rs_cb_am_get_698(o) < 0.0001 {
                        *travel_dest(s) = add(*pos(leader), v3(leader, CH_CENTRE));
                        rs_am_turn_towards(s, travel_dest(s), false);
                    }
                    rs_cb_am_set_6ac(owner(s), 0.0);
                    return;
                }
                AIS_TRAVEL_WANDER => {
                    let t40 = timer(s, AI_TIMER40);
                    if rs_cb_am_timer_valid(t40) && rs_cb_am_timer_elapsed(t40) {
                        let mut p = vector3::default();
                        let mut i = 0;
                        loop {
                            let fr = rs_cb_am_frand();
                            let mut r = (w(fr) * w(rd::<f32>(s, AI_WANDER_RADIUS)) + w(0.1)) as f32;
                            if 2.0 > r {
                                r = 2.0;
                            }
                            rs_cb_am_random_direction(&mut p);
                            p.x *= r;
                            p.y = 0.0;
                            p.z *= r;
                            let cp = v3(s, AI_CAST_POINT);
                            p = add(p, cp);
                            let o = owner(s);
                            if rs_cb_am_pf_point_is_navigable(&p, csize(o), layer(o)) {
                                break;
                            }
                            i += 1;
                            if i >= 10 {
                                break 'idle;
                            }
                        }
                        let o = owner(s);
                        rs_cb_am_path_to(s, pos(o), layer(o), &mut p, layer(o), 0, csize(o), false, true);
                        let o = owner(s);
                        if game_flags & 2 != 0 && rs_cb_am_is_locally_controlled(o) {
                            rs_cb_am_mp_send_character_walk(o, sscale(o) == rd::<f32>(o, CH_WALK_SPEED));
                        }
                        rs_cb_am_timer_invalidate(t40);
                    }
                    if rs_am_follow_path(s, 0.0) {
                        return;
                    }
                    rs_cb_am_set_6ac(owner(s), 0.0);
                    if !rs_cb_am_timer_valid(t40) {
                        rs_cb_am_timer_set_random(t40, 15000, 20000);
                    }
                    return;
                }
                AIS_TRAVEL_TURN => {
                    ai_move_flags = 6;
                    done = rs_am_turn_towards(s, travel_dest(s), false);
                }
                _ => done = false,
            }
            if done {
                return;
            }
        }
        rs_cb_am_go_idle(s);
    }

    /// 0x4b4590 ai_state::mode_cast_spell_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_mode_cast_spell_frame(s: Ai) {
        count(C_MODE_CAST_SPELL_FRAME);
        let o = owner(s);
        if handle(o) == world_mouse_target_handle {
            let p = addr_of_mut!(ai_mode_frame_counts) as *mut i32;
            *p.add(AI_STATE_CAST_SPELL as usize) += 1;
        }
        match submode(s) {
            AIS_CAST_SPELL => {}
            AIS_CAST_AT_TARGET => {
                if rd::<i32>(s, AI_EMERGE_MOVE) == -1 {
                    let t = rs_cb_am_living_from_handle(rd::<i32>(s, AI_TARGET));
                    if t.is_null() {
                        rs_cb_am_set_mode(s, rd::<i32>(s, AI_PREV_MODE), rd::<i32>(s, AI_PREV_SUBMODE));
                        return;
                    }
                    if rd::<i32>(s, AI_TARGET) != handle(owner(s)) && rs_am_turn_towards(s, pos(t), false) {
                        return;
                    }
                }
            }
            AIS_CAST_AT_POINT => {
                if rs_am_turn_towards(s, at(s, AI_CAST_POINT), false) {
                    return;
                }
            }
            _ => return,
        }
        rs_am_cast_spell_update(s);
    }

    /// 0x4b4660 ai_state::summon_emerge_update.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_summon_emerge_update(s: Ai) {
        count(C_SUMMON_EMERGE_UPDATE);
        let o = owner(s);
        let species = rd::<i32>(info(o), CI_SPECIES);
        if species == 0x90 {
            if rs_cb_am_move_trigger_fired(o, 7, true) == 1 && rd::<*mut u8>(owner(s), CH_EQUIPMENT + 5 * 8).is_null() {
                let mut old1: *mut u8 = null_mut();
                let mut old2: *mut u8 = null_mut();
                rs_cb_am_item_page_in(rd::<i16>(info(owner(s)), CI_DEFAULT_WEAPONS) as i32, 8, 0);
                let o = owner(s);
                let item = rs_cb_am_item_create_weapon(rd::<i16>(info(o), CI_DEFAULT_WEAPONS) as i32);
                rs_cb_am_character_equip_item(&mut old2, &mut old1, o, 5, item);
            }
        } else if species == 0xce {
            if rs_cb_am_move_trigger_fired(o, 2, true) == 1 {
                wr::<i32>(owner(s), CH_ATTACHMENTS, 1);
            }
            if rs_cb_am_move_trigger_fired(owner(s), 3, true) == 1 {
                wr::<i32>(owner(s), CH_PROP_TAG, 0);
            }
        } else if cflags(o) & 0x800 != 0 {
            let fx = rs_cb_am_obj_from_handle(rd::<i32>(o, CH_MOVE_FX));
            if fx.is_null() || rs_cb_am_fx_time_left(fx) < 0.0001 {
                let o = owner(s);
                wr::<u32>(o, CH_OBJ_FLAGS, rd::<u32>(o, CH_OBJ_FLAGS) & !1);
                wr::<u32>(o, CH_OBJ_FLAGS, rd::<u32>(o, CH_OBJ_FLAGS) | 4);
                let spell = match rd::<i32>(info(o), CI_SPECIES) {
                    0xc2 => 0x68,
                    0xb5 => 0x69,
                    0xb6 => 0x6a,
                    0xc3 => 0x6b,
                    _ => return,
                };
                rs_cb_am_spell_cast_execute(o, spell, -1, pos(o), layer(o), 0, 0, 0);
            }
            return;
        }
        let o = owner(s);
        if rs_cb_am_move_finished(o, rd::<i32>(s, AI_EMERGE_MOVE)) || rs_cb_am_move_trigger_fired(owner(s), 6, true) == 1 {
            let list = addr_of_mut!(fx_active_list) as *mut u8;
            let mut fx = rd::<*mut u8>(list, FX_NEXT);
            while fx != list {
                if rd::<i32>(fx, FX_KIND) == 8 && rd::<i32>(fx, FX_AVOID_AREA) >= 0 {
                    rs_cb_am_print_destroying_aa();
                    rs_cb_am_avoid_area_remove(rd::<i32>(fx, FX_AVOID_AREA));
                    wr::<i32>(fx, FX_AVOID_AREA, -1);
                    break;
                }
                fx = rd::<*mut u8>(fx, FX_NEXT);
            }
            let o = owner(s);
            wr::<u32>(o, CH_FLAGS, cflags(o) & !CF_SUMMONLIKE);
            rs_cb_am_set_mode(s, AI_STATE_IDLE, -1);
        }
        ai_move_flags |= 4;
    }

    /// 0x4b4920 ai_state::cast_spell_update.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_cast_spell_update(s: Ai) {
        count(C_CAST_SPELL_UPDATE);
        let summon = (rs_cb_am_summon_find_charinfo(rd::<i32>(s, AI_MODE_TARGET)) >= 0) as i32;
        if game_flags & 2 != 0 && summon != 0 && rs_cb_am_mp_summon_try_claim() == 0 {
            return;
        }
        ai_move_flags |= 4;
        rs_cb_am_set_6ac(owner(s), 0.0);
        let mut vel = vector3::default();
        rs_cb_am_sum_root_velocity(owner(s), &mut vel);
        if sqrt_f64(w(vel.x) * w(vel.x) + w(vel.y) * w(vel.y) + w(vel.z) * w(vel.z)) as f32 > 0.1 {
            return;
        }
        if rd::<i32>(s, AI_EMERGE_MOVE) < 0 {
            let flag = summon != 0;
            let em = rs_cb_am_perform_spell_cast(owner(s), rd::<i32>(s, AI_MODE_TARGET), flag);
            wr::<i32>(s, AI_EMERGE_MOVE, em);
            if em == -1 {
                wr::<i32>(s, AI_TARGET, -1);
                rs_cb_am_set_mode(s, rd::<i32>(s, AI_PREV_MODE), rd::<i32>(s, AI_PREV_SUBMODE));
                return;
            }
            if game_flags & 2 != 0 {
                rs_cb_am_mp_send_cast_anim(owner(s), rd::<i32>(s, AI_MODE_TARGET), flag);
            }
            wr::<i32>(s, AI_UNK88, rd::<i32>(s, AI_MODE_TARGET));
            set_sflags(s, sflags(s) | 0x40000002);
        }
        if !rs_cb_am_move_playing(owner(s), rd::<i32>(s, AI_EMERGE_MOVE), null_mut()) {
            set_sflags(s, sflags(s) & !2);
            wr::<i32>(s, AI_TARGET, -1);
            rs_cb_am_set_mode(s, rd::<i32>(s, AI_PREV_MODE), rd::<i32>(s, AI_PREV_SUBMODE));
            return;
        }
        if rs_cb_am_move_trigger_fired(owner(s), 7, false) != 0 {
            rs_cb_am_spell_cast_execute(owner(s), rd::<i32>(s, AI_MODE_TARGET), rd::<i32>(s, AI_TARGET), at(s, AI_CAST_POINT),
                                        rd::<i32>(s, AI_CAST_ARG), 0, 0, 1);
        }
    }

    /// One "find the move, play it held, start the disable timer" step of mode_disabled_frame. Returns None when
    /// there is no move (the caller's `break`), else Some(emerge_move).
    unsafe fn disabled_play(s: Ai, id: i32) -> Option<i32> {
        let m = rs_cb_am_find_move(owner(s), 9, id);
        if m.is_null() {
            return None;
        }
        let em = rs_cb_am_play_move(owner(s), m as usize as i32, 1.0, true, true, false);
        wr::<i32>(s, AI_EMERGE_MOVE, em);
        rs_cb_am_timer_set(timer(s, AI_DISABLE_TIMER), 0);
        Some(em)
    }

    /// 0x4b4ad0 ai_state::mode_disabled_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_mode_disabled_frame(s: Ai) {
        count(C_MODE_DISABLED_FRAME);
        let dt = timer(s, AI_DISABLE_TIMER);
        match submode(s) {
            AIS_KNOCKED_DOWN | AIS_GET_UP | AIS_PUSHED => {
                let sub = submode(s);
                if !rs_cb_am_timer_valid(dt) {
                    let id = match sub {
                        AIS_KNOCKED_DOWN => MOVE_KNOCKED_DOWN,
                        AIS_GET_UP => MOVE_GET_UP,
                        _ => MOVE_STUNNED,
                    };
                    match disabled_play(s, id) {
                        None => {}
                        Some(em) => {
                            if em == -1 {
                                rs_cb_am_go_idle(s);
                            }
                            return;
                        }
                    }
                } else {
                    match sub {
                        AIS_KNOCKED_DOWN => {
                            if rs_cb_am_move_trigger_fired(owner(s), 6, false) != 0 {
                                rs_cb_am_set_mode(s, AI_STATE_DISABLED, AIS_KNOCKED_DOWN_HOLD);
                            }
                        }
                        AIS_GET_UP => {
                            if rs_cb_am_move_trigger_fired(owner(s), 6, false) != 0 {
                                rs_cb_am_go_idle(s);
                            }
                        }
                        _ => {
                            if rs_cb_am_move_finished(owner(s), rd::<i32>(s, AI_EMERGE_MOVE)) {
                                rs_cb_am_set_mode(s, rd::<i32>(s, AI_PREV_MODE), rd::<i32>(s, AI_PREV_SUBMODE));
                            }
                        }
                    }
                    return;
                }
            }
            AIS_KNOCKED_DOWN_HOLD => {
                if rs_cb_am_timer_elapsed_time(timer(s, AI_TIMER)) > rd::<i32>(s, AI_DISABLE_MS) {
                    rs_cb_am_set_mode(s, AI_STATE_DISABLED, AIS_GET_UP);
                    rs_cb_am_timer_invalidate(dt);
                }
                return;
            }
            AIS_STUNNED => {
                if !rs_cb_am_timer_valid(dt) {
                    let m = rs_cb_am_find_move(owner(s), 9, MOVE_STUNNED);
                    if !m.is_null() {
                        let em = rs_cb_am_play_move(owner(s), m as usize as i32, 1.0, true, true, false);
                        wr::<i32>(s, AI_EMERGE_MOVE, em);
                        rs_cb_am_timer_set(dt, 0);
                        if em != -1 {
                            return;
                        }
                    }
                    rs_cb_am_disable_31(s);
                    return;
                }
                if rs_cb_am_move_finished(owner(s), rd::<i32>(s, AI_EMERGE_MOVE)) {
                    rs_cb_am_set_mode(s, rd::<i32>(s, AI_PREV_MODE), rd::<i32>(s, AI_PREV_SUBMODE));
                    rs_cb_am_status_effect_add(owner(s), 10, rd::<i32>(s, AI_UNK48), -1, 0.0, -1, false);
                }
                return;
            }
            AIS_DISABLED_TIMED => {
                if rs_cb_am_timer_elapsed_time(timer(s, AI_TIMER)) > 10000 {
                    rs_cb_am_clear_flag_2_4(owner(s));
                } else {
                    return;
                }
            }
            _ => return,
        }
        rs_cb_am_go_idle(s);
    }

    /// 0x4b4d80 ai_state::mode_hiding_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_mode_hiding_frame(s: Ai) {
        count(C_MODE_HIDING_FRAME);
        let mut t = 0.0f32;
        match submode(s) {
            AIS_ENTER_HIDING => {
                t = (rs_cb_am_timer_elapsed_time(timer(s, AI_TIMER)) as f64 * w(0.002)) as f32;
                if t >= 1.0 {
                    t = 1.0;
                    rs_cb_am_set_mode(s, AI_STATE_HIDING, AIS_HIDING);
                }
                wr::<f32>(owner(s), CH_STANCE_BLEND, 1.0 - t);
            }
            AIS_HIDING => t = 1.0,
            AIS_LEAVE_HIDING => {
                t = (rs_cb_am_timer_elapsed_time(timer(s, AI_TIMER)) as f64 * w(0.002)) as f32;
                if t >= 1.0 {
                    t = 1.0;
                    set_sflags(s, sflags(s) & !2);
                    rs_cb_am_set_mode(s, rd::<i32>(s, AI_PENDING_MODE), rd::<i32>(s, AI_PENDING_SUBMODE));
                    let g = rs_cb_am_goal_find(s, 1, AI_GOAL_HIDE, 0, 0, -1, null_mut(), 0, AI_NO_SPELL);
                    rs_cb_am_goal_remove(s, g);
                }
                wr::<f32>(owner(s), CH_STANCE_BLEND, t);
            }
            _ => {}
        }
        if submode(s) == AIS_LEAVE_HIDING || rd::<i32>(s, AI_MODE) != AI_STATE_HIDING {
            t = 1.0 - t;
        }
        let inst = rd::<*mut u8>(owner(s), CH_INSTANCE);
        wr::<u8>(inst, INST_UNKB4, maths::stance_alpha(t));
    }

    /// 0x4b4eb0 ai_state::mode_sneaking_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_am_mode_sneaking_frame(s: Ai) {
        count(C_MODE_SNEAKING_FRAME);
        let mut t = 0.0f32;
        let sub = submode(s);
        'end: {
            if rd::<i32>(s, AI_MODE) == AI_STATE_SNEAKING {
                if !rs_cb_am_timer_valid(timer(s, AI_DISABLE_TIMER)) {
                    let id;
                    if submode(s) == AIS_ENTER_SNEAKING {
                        rs_cb_am_timer_invalidate(timer(s, AI_TIMER44));
                        let o = owner(s);
                        wr::<u32>(o, CH_FLAGS, cflags(o) | 0x400);
                        id = MOVE_SNEAK_IN;
                        if game_flags & 1 != 0 && game_flags & 0x1000 == 0 {
                            rs_cb_am_party_toggle_hold();
                        } else {
                            set_sflags(s, sflags(s) | 0x4000000);
                        }
                    } else {
                        id = MOVE_SNEAK_OUT;
                    }
                    rs_cb_am_timer_set(timer(s, AI_DISABLE_TIMER), 0);
                    wr::<i32>(s, AI_EMERGE_MOVE, -1);
                    let m = rs_cb_am_find_move(owner(s), 10, id);
                    let em = rs_cb_am_play_move(owner(s), m as usize as i32, 1.0, false, false, false);
                    wr::<i32>(s, AI_EMERGE_MOVE, em);
                    if em == -1 {
                        if id == MOVE_SNEAK_IN {
                            count(E_SNEAK_NOT_STARTED);
                        }
                        return;
                    }
                    set_sflags(s, (sflags(s) & 0x7ffffffd) | 2);
                    wr::<f32>(owner(s), CH_STANCE_BLEND, if submode(s) == AIS_ENTER_SNEAKING { 1.0 } else { 0.0 });
                }
                let em = rd::<i32>(s, AI_EMERGE_MOVE);
                if em >= 0 {
                    t = rs_cb_am_move_progress(owner(s), em);
                    if t >= 0.5 && sflags(s) & 0x80000000 == 0 {
                        set_sflags(s, sflags(s) | 0x80000000);
                        wr::<f32>(owner(s), CH_STANCE_BLEND, if submode(s) == AIS_ENTER_SNEAKING { 0.0 } else { 1.0 });
                    } else if rs_cb_am_move_finished(owner(s), rd::<i32>(s, AI_EMERGE_MOVE)) {
                        set_sflags(s, sflags(s) & !2);
                        if submode(s) == AIS_ENTER_SNEAKING {
                            let o = owner(s);
                            rs_cb_am_timer_set(timer(s, AI_TIMER44), rd::<u8>(o, CH_SKILL + SKILL_HIDE_SNEAK) as i32 * 10000);
                            rs_cb_am_go_idle(s);
                        } else {
                            let o = owner(s);
                            wr::<u32>(o, CH_FLAGS, cflags(o) & !0x400);
                            if ctype(owner(s)) == 7 {
                                rs_cb_am_player_start_skill_cooldown(owner(s), SKILL_HIDE_SNEAK as i32);
                            }
                            if rs_cb_am_timer_valid(timer(s, AI_TIMER44)) {
                                rs_cb_am_set_mode(s, rd::<i32>(s, AI_PENDING_MODE), rd::<i32>(s, AI_PENDING_SUBMODE));
                            } else {
                                rs_cb_am_go_idle(s);
                            }
                            rs_cb_am_timer_invalidate(timer(s, AI_TIMER44));
                            rs_cb_am_timer_invalidate(timer(s, AI_DISABLE_TIMER));
                            rs_cb_am_update_locomotion_anim(owner(s));
                            let o = owner(s);
                            rs_cb_am_set_speed_scale(o, rd::<f32>(o, CH_RUN_SPEED), false);
                            if game_flags & 1 != 0 && sflags(s) & 0x4000000 == 0 {
                                rs_cb_am_party_toggle_hold();
                            }
                        }
                    }
                }
                break 'end;
            }
            t = 1.0;
        }
        if sub == AIS_LEAVE_SNEAKING {
            t = 1.0 - t;
        }
        let inst = rd::<*mut u8>(owner(s), CH_INSTANCE);
        wr::<u8>(inst, INST_UNKB4, maths::stance_alpha(t));
    }

    // Unused names kept for the layout table's completeness.
    #[allow(dead_code)]
    const _UNUSED: [usize; 2] = [CH_ORIENT, AI_PREV_PATH_STARTED];
}
