//! Round 4 of the parallel Rust port (2026-12-15): the three late boss units of Sum.exe, one module:
//! - Evil Urath (species 0xb1; game/unnamed_evil_urath_0x4c4170.cpp, 0x4c4170-0x4c513b): spells, and leaps between the
//!   temple floor and two balconies by HP band;
//! - Luminar of Iona (species 0x51; game/unnamed_luminar_0x4c8d10.cpp, 0x4c8d10-0x4ca6f3): melee, the grab and throw,
//!   the beam, teleports; and ai_state::predict_owner_position, which ends that unit;
//! - Titus (species 0xc1; game/unnamed_titus_0x4c20e0.cpp, 0x4c20e0-0x4c3467): three stages of moves, the knock-downs,
//!   the rock eruption.
//!
//! Each `rs_late_bosses_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined, MODERN_BUILD's D27206 in
//! luminar_boss_load). Float expressions of more than one operation are evaluated in f64 and rounded where the C++
//! rounds (stores, float locals, arguments, casts, returns); the vector3 operators round each component (they build
//! a vector3 from floats); vector3::dot and len are inline (f64 sums rounded at the return); vector2::len, distance,
//! distance_squared, normalize and normalize_length are out of line (the vector unit) and called through shims. The
//! spots (src/rust/notes/late_bosses.md, "Float semantics") are in `maths`, with host tests.
//!
//! All data stays C++'s: the three units' globals, Titus's state object `titus`. Character, ai_state, living_combat,
//! char_info, move_info, spell_info, character_instance, navpoint, ai_group, Player, pf_grid_cell, lobj_ray / lobj_hit
//! are read through byte offsets (the same numbers are static_asserts in src/decomp/include/engine/rust/
//! late_bosses_rust.h); `titus` and the small boss records are `#[repr(C)]` mirrors with compile-time asserts. Every
//! call out of the units goes through an `extern "C"` shim `rs_late_bosses_cb_*` (src/decomp/modern/
//! rust_late_bosses.cpp); calls between the units' own functions are plain Rust calls. The ai_state members take the
//! ai_state as `self_`.
//!
//! `cargo test` builds only `maths` and its tests: the game part refers to C++ globals and shims a host test does not
//! link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic worth a host test: the f64 evaluation spots of the three units.
pub mod maths {
    pub use crate::glue::{cvtt, sqrt_f64};
    /// The attack-timer helpers: `min + (int)(frand() * (max - min))` (the product in f64, the int sums wrapping).
    #[inline]
    pub fn random_timeout(min: i32, max: i32, frand: f32) -> i32 {
        min.wrapping_add(cvtt(frand as f64 * max.wrapping_sub(min) as f64))
    }
    /// `reported_frametime + reported_frametime + h` (the leap height), f64, rounded.
    #[inline]
    pub fn rise(ft: f32, h: f32) -> f32 {
        ((ft as f64 + ft as f64) + h as f64) as f32
    }
    /// `h - (reported_frametime + reported_frametime)` (the landing), f64, rounded.
    #[inline]
    pub fn sink(ft: f32, h: f32) -> f32 {
        (h as f64 - (ft as f64 + ft as f64)) as f32
    }
    /// `a - b * c` in f64, rounded (the leap's fall, the throw's vertical speed).
    #[inline]
    pub fn sub_mul(a: f32, b: f32, c: f32) -> f32 {
        (a as f64 - b as f64 * c as f64) as f32
    }
    /// `a * b + c` in f64, rounded (the throw's gravity: `reported_frametime * 9.8f + gravity`).
    #[inline]
    pub fn mul_add(a: f32, b: f32, c: f32) -> f32 {
        (a as f64 * b as f64 + c as f64) as f32
    }
    /// evil_urath_ai_leap_rise going up: `(dist - 3) / ((top - h) * 0.5)`, f64, rounded.
    #[inline]
    pub fn rise_speed(dist: f32, top: f32, h: f32) -> f32 {
        ((dist as f64 - 3.0) / ((top as f64 - h as f64) * 0.5)) as f32
    }
    /// evil_urath_ai_leap_rise coming down: `peak * (1.0f / 3.0f)` (the constant folded in double), rounded.
    #[inline]
    pub fn third(peak: f32) -> f32 {
        (peak as f64 * (1.0f64 / 3.0)) as f32
    }
    /// `(y - (ty + 2)) * 0.5`, f64, rounded.
    #[inline]
    pub fn half_drop(y: f32, ty: f32) -> f32 {
        ((y as f64 - (ty as f64 + 2.0)) * 0.5) as f32
    }
    /// `a / b + a / b`, f64, rounded.
    #[inline]
    pub fn twice_ratio(a: f32, b: f32) -> f32 {
        let q = a as f64 / b as f64;
        (q + q) as f32
    }
    /// `(x*x + y*y) + z*z` in f64 (vector3 sums, len and dot).
    #[inline]
    pub fn sum3(x: f32, y: f32, z: f32) -> f64 {
        let (x, y, z) = (x as f64, y as f64, z as f64);
        (x * x + y * y) + z * z
    }
    /// `(a*b + c*d) + e*f` in f64 (vector3::dot), rounded at its return.
    #[inline]
    pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64) + a[2] as f64 * b[2] as f64) as f32
    }
    /// `(float)sqrt(x*x + y*y + z*z) > 3.5f` (evil_urath_filter_target).
    #[inline]
    pub fn farther_than(x: f32, y: f32, z: f32, r: f32) -> bool {
        (sqrt_f64(sum3(x, y, z)) as f32) > r
    }
    /// `a / b > c` on the f64 quotient, unrounded.
    #[inline]
    pub fn quotient(a: f32, b: f32) -> f64 {
        a as f64 / b as f64
    }
    /// luminar_boss_load (D27206): `(float)(sqrt(z*z + x*x) + 0.02f)`.
    #[inline]
    pub fn pickup_reach(x: f32, z: f32) -> f32 {
        let (x, z) = (x as f64, z as f64);
        (sqrt_f64(z * z + x * x) + 0.02f32 as f64) as f32
    }
    /// luminar_boss_load (D27206): `(float)((sqrt(|back|^2) + sqrt(|swing|^2)) * 0.5f)`.
    #[inline]
    pub fn melee_reach(b: [f32; 3], s: [f32; 3]) -> f32 {
        ((sqrt_f64(sum3(b[0], b[1], b[2])) + sqrt_f64(sum3(s[0], s[1], s[2]))) * 0.5) as f32
    }
    /// `1.0f - ft * 0.75f`, f64, rounded.
    #[inline]
    pub fn damp(ft: f32) -> f32 {
        (1.0 - ft as f64 * 0.75) as f32
    }
    /// luminar_choose_melee_move: `v.x*v.x + v.z*v.z < 0.15f` in f64.
    #[inline]
    pub fn at_bite(x: f32, z: f32) -> bool {
        (x as f64 * x as f64 + z as f64 * z as f64) < 0.15f32 as f64
    }
    /// `(int)(frand() * count)`.
    #[inline]
    pub fn pick(frand: f32, count: i32) -> i32 {
        cvtt(frand as f64 * count as f64)
    }
    /// luminar_ai_melee: `edge > radius + 0.19f` (the sum unrounded).
    #[inline]
    pub fn out_of_reach(edge: f32, radius: f32) -> bool {
        edge as f64 > radius as f64 + 0.19f32 as f64
    }
    /// luminar_teleport_in: the tint, `(t - 73) * (1.0f / 12.0f)` with the constant folded in double, rounded,
    /// clamped to 0..1.
    #[inline]
    pub fn tint(t: f32) -> f32 {
        let k = ((t as f64 - 73.0) * (1.0f64 / 12.0)) as f32;
        if k < 0.0 {
            0.0
        } else if k > 1.0 {
            1.0
        } else {
            k
        }
    }
    /// luminar_teleport_in: the alpha byte, `255 - (int)((t - 85) * 25.5f)` clamped, as clang compiled the clamp
    /// (Observed in the object, 2026-12-15: `a = 255 - x; a = min(a, 255); x < 256 ? a : 0`), so cvttsd2si's
    /// 0x80000000 gives 0xff.
    #[inline]
    pub fn alpha(t: f32) -> u8 {
        let x = cvtt((t as f64 - 85.0) * 25.5);
        let mut a = 255i32.wrapping_sub(x);
        if a >= 255 {
            a = 255;
        }
        if x < 256 {
            a as u8
        } else {
            0
        }
    }
    /// `(int)(t * 1000.0f)`.
    #[inline]
    pub fn ms(t: f32) -> i32 {
        cvtt(t as f64 * 1000.0)
    }
    /// `(frand() * 0.6f + 0.7f) * 120.0f`, f64, rounded (titus_rock_erupt_damage).
    #[inline]
    pub fn erupt_damage(frand: f32) -> f32 {
        ((frand as f64 * 0.6f32 as f64 + 0.7f32 as f64) * 120.0) as f32
    }
    /// `dz*dz + dx*dx < r2` in f64.
    #[inline]
    pub fn hnear(dx: f32, dz: f32, r2: f32) -> bool {
        (dz as f64 * dz as f64 + dx as f64 * dx as f64) < r2 as f64
    }
    /// titus_knock_down_party: `(d.y*d.y + d.x*d.x) + d.z*d.z < 36.0f` in f64.
    #[inline]
    pub fn near3(dx: f32, dy: f32, dz: f32) -> bool {
        let (x, y, z) = (dx as f64, dy as f64, dz as f64);
        (y * y + x * x) + z * z < 36.0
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
    pub struct vector2 {
        pub x: f32,
        pub y: f32,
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
    /// Titus's fight state `titus` (engine/ai/boss_ai.h, D8100; 0x5c0 bytes in the 64-bit build).
    #[repr(C)]
    pub struct titus_boss {
        pub stage: i32,
        pub forced_stage: i32,
        pub flags: u32,
        pub combat_enabled: u8,
        pub _pad00d: [u8; 3],
        pub threat: [boss_threat; 5],
        pub num_offense_points: i32,
        pub offense_points: [boss_offense_point; 10],
        pub moves: [[boss_attack; 10]; 3],
        pub current_move: *mut boss_attack,
        pub action_timer: GameTimer,
        pub turn_lock: u8,
        pub _pad575: [u8; 3],
        pub target_handle: i32,
        pub attack_timer: GameTimer,
        pub move10_timer: GameTimer,
        pub move13_timer: GameTimer,
        pub stage_timer_a: GameTimer,
        pub stage_timer_b: GameTimer,
        pub pending_mode: i32,
        pub area_hit_count: i32,
        pub area_hits: [i32; 5],
        pub rock_erupt_move: *mut u8,
        pub _unk950: i32,
        pub rock_erupt_fx_handle: i32,
    }
    /// lobj_ray (0x4c bytes; engine/rendering/levelrender.h).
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
        pub rest: [u8; 0x24],
    }

    // The same numbers as engine/rust/late_bosses_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<vector2>() == 8 && size_of::<matrix>() == 0x24);
        assert!(size_of::<boss_attack>() == 0x20 && size_of::<boss_threat>() == 0x18 && size_of::<boss_offense_point>() == 0x1c);
        assert!(size_of::<boss_target>() == 0x18 && offset_of!(boss_target, dist) == 8 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<titus_boss>() == 0x5c0 && offset_of!(titus_boss, threat) == 0x10);
        assert!(offset_of!(titus_boss, num_offense_points) == 0x88 && offset_of!(titus_boss, offense_points) == 0x8c);
        assert!(offset_of!(titus_boss, moves) == 0x1a4 && offset_of!(titus_boss, current_move) == 0x568);
        assert!(offset_of!(titus_boss, action_timer) == 0x570 && offset_of!(titus_boss, turn_lock) == 0x574);
        assert!(offset_of!(titus_boss, target_handle) == 0x578 && offset_of!(titus_boss, attack_timer) == 0x57c);
        assert!(offset_of!(titus_boss, move10_timer) == 0x580 && offset_of!(titus_boss, move13_timer) == 0x584);
        assert!(offset_of!(titus_boss, stage_timer_a) == 0x588 && offset_of!(titus_boss, stage_timer_b) == 0x58c);
        assert!(offset_of!(titus_boss, pending_mode) == 0x590 && offset_of!(titus_boss, area_hit_count) == 0x594);
        assert!(offset_of!(titus_boss, area_hits) == 0x598 && offset_of!(titus_boss, rock_erupt_move) == 0x5b0);
        assert!(offset_of!(titus_boss, rock_erupt_fx_handle) == 0x5bc);
        assert!(size_of::<lobj_ray>() == 0x4c && offset_of!(lobj_ray, _unk18) == 0x18 && offset_of!(lobj_ray, min_radius) == 0x30);
        assert!(size_of::<lobj_hit>() == 0x2c);
    };

    // Character (obj base included), 64-bit offsets.
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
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
    const CH_AP: usize = 0x662;
    const CH_LAYER: usize = 0x6f0;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_CUR_MOVE: usize = 0x738;
    const CH_INFO: usize = 0x788;
    // ai_state, living_combat, char_info, move_info, spell_info, character_instance, navpoint, ai_group, Player.
    const AI_MODE: usize = 0;
    const AI_SUBMODE: usize = 4;
    const AI_ATTACK_RANGE: usize = 0x34;
    const AI_PRIORITY: usize = 0x38;
    const AI_OWNER: usize = 0x50;
    const AI_TRAVEL_DEST: usize = 0x5c;
    const AI_TARGET: usize = 0x68;
    const AI_DISABLE_TIMER: usize = 0x1c0;
    const AI_GROUP: usize = 0x1c8;
    const AI_PATH: usize = 0x238;
    const CB_OWNER: usize = 0;
    const CB_TARGET: usize = 8;
    const CB_OPPONENT: usize = 0x10;
    const CB_STATE: usize = 0x20;
    const CI_SPECIES: usize = 0x20;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const CI_SIZE: usize = 0xe4;
    const MV_ANIM: usize = 0x10;
    const MV_ID: usize = 0x1c;
    const SPELL_SIZE: usize = 0xa8;
    const SPELL_VARIATION: usize = 0x78;
    const INST_UNKB4: usize = 0xcc;
    const NAV_HEADING: usize = 0x10;
    const NAV_POS: usize = 0x14;
    const NAV_LAYER: usize = 0x20;
    const GRP_COUNT: usize = 0;
    const GRP_MEMBERS: usize = 4;
    const PL_NEXT: usize = 0;
    const PL_HANDLE: usize = 0x14;
    const CELL_NUM_WALLS: usize = 4;
    const CELL_WALLS: usize = 8;
    const SEG_A: usize = 0;
    const SEG_B: usize = 8;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_ON_GROUND: u32 = 0x100000;
    const CF_URATH_LEAPING: u32 = 0x1008;
    const CF_LUMINAR_HELD: u32 = 0x1028;
    const GF_SINGLE_PLAYER: i32 = 0x1;
    const GF_MULTIPLAYER: i32 = 0x2;
    const GF_CUTSCENE: i32 = 0x20;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_DISABLED: i32 = 8;
    const COMBAT_IDLE: i32 = 0;
    const COMBAT_ATTACKING: i32 = 1;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_GET_FAR: i32 = 0x17;
    const AIS_URATH_LEAP_START: i32 = 0x23;
    const AIS_URATH_LEAP_RISE: i32 = 0x24;
    const AIS_URATH_LEAP_TRAVEL: i32 = 0x25;
    const AIS_URATH_LEAP_LAND: i32 = 0x26;
    const AIS_LUMINAR_BEAM: i32 = 0x32;
    const AIS_LUMINAR_TELEPORT: i32 = 0x33;
    const AIS_LUMINAR_ARRIVE: i32 = 0x34;
    const AIS_LUMINAR_GRAB: i32 = 0x35;
    const AIS_LUMINAR_GRAB_APPROACH: i32 = 0x36;
    const AIS_LUMINAR_RELEASE: i32 = 0x37;
    const AIS_TITUS_ROCK_ERUPT: i32 = 0x3c;
    const AIS_TITUS_ERUPT_NEXT: i32 = 0x3d;
    const AIS_TITUS_ERUPT_WAIT: i32 = 0x3e;
    const URATH_ON_FLOOR: u32 = 0x1;
    const URATH_ON_BALCONY: u32 = 0x2;
    const URATH_COMING_DOWN: u32 = 0x4;
    const URATH_GOING_UP: u32 = 0x8;
    const STATUS_BLIND: i32 = 0;
    const STATUS_SILENCE: i32 = 1;
    const STATUS_CURSE: i32 = 3;
    const STATUS_PARALYZE: i32 = 10;
    const STATUS_POISON: i32 = 11;
    const SPELL_KNOCKDOWN_MOVE: i32 = 0x3b;
    const SPELL_TITUS_CAST: i32 = 0x4c;
    const BOSS_MAX_THREATS: usize = 5;
    const ARG_INT: u32 = 0x08;
    const FLT_MAX: f32 = 3.4028235e+38;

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
    unsafe fn ch_orient(c: *mut Character) -> *mut matrix {
        (c as *mut u8).add(CH_ORIENT) as *mut matrix
    }
    unsafe fn ch_instance(c: *mut Character) -> *mut u8 {
        fld!(c, CH_INSTANCE, *mut u8)
    }
    unsafe fn ch_flags(c: *mut Character) -> *mut u32 {
        (c as *mut u8).add(CH_FLAGS) as *mut u32
    }
    unsafe fn ch_handle(c: *mut Character) -> i32 {
        fld!(c, CH_HANDLE, i32)
    }
    unsafe fn ch_hp(c: *mut Character) -> f32 {
        fld!(c, CH_HP, f32)
    }
    unsafe fn hidden(c: *mut Character) -> bool {
        fld!(c, CH_FLAGS, u32) & CF_HIDDEN != 0
    }
    unsafe fn nav_pos(n: *mut u8) -> *mut vector3 {
        n.add(NAV_POS) as *mut vector3
    }
    fn add3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    fn sub3(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    fn scale3(a: vector3, s: f32) -> vector3 {
        vector3 { x: a.x * s, y: a.y * s, z: a.z * s }
    }
    fn dot3(a: vector3, b: vector3) -> f32 {
        maths::dot([a.x, a.y, a.z], [b.x, b.y, b.z])
    }
    /// A pointer passed as play_move's int (the 64-bit build truncates it to its low 32 bits, as the C++ cast).
    fn move_as_int(m: *mut u8) -> i32 {
        m as usize as u32 as i32
    }
    unsafe fn mp_is_client() -> bool {
        rs_late_bosses_cb_mp_is_client()
    }
    unsafe fn mp_is_host() -> bool {
        rs_late_bosses_cb_mp_is_host()
    }

    // ---- The C++ globals and the shims ----------------------------------------------------------------------------

    extern "C" {
        // Evil Urath
        static mut evil_urath_248bd00: i32;
        static mut evil_urath_248bd04: i32;
        static mut evil_urath_leap_flags: u32;
        static mut evil_urath_combat_enabled: u8;
        static mut evil_urath_threat_table: [boss_threat; 5];
        static mut evil_urath_current_move: *mut boss_attack;
        static mut evil_urath_pending_mode: i32;
        static mut evil_urath_target_handle: i32;
        static mut evil_urath_attack_timer: GameTimer;
        static mut evil_urath_leap_target: *mut u8;
        static mut evil_urath_teleports_a: [*mut u8; 3];
        static mut evil_urath_teleports_b: [*mut u8; 3];
        static mut evil_urath_teleports_c: [*mut u8; 3];
        static mut evil_urath_leap_rise_speed: f32;
        static mut evil_urath_leap_fall_speed: f32;
        static mut evil_urath_leap_height: f32;
        static mut evil_urath_leap_start_y: f32;
        static mut evil_urath_leap_peak_y: f32;
        static mut evil_urath_casting_spell: i32;
        static mut evil_urath_cast_anim: i32;
        // Luminar
        static mut luminar_beam_bm: i32;
        static mut luminar_move_anim: i32;
        static mut luminar_stage: i32;
        static mut luminar_forced_stage: i32;
        static mut luminar_bite_tag_pos: vector3;
        static mut luminar_pickup_tag_pos: vector3;
        static mut luminar_melee_reach: f32;
        static mut luminar_pickup_reach: f32;
        static mut luminar_grabbed_handle: i32;
        static mut luminar_thrown_handle: i32;
        static mut luminar_release_timer: GameTimer;
        static mut luminar_teleport_timer: GameTimer;
        static mut luminar_beam_timer: GameTimer;
        static mut luminar_throw_velocity: vector3;
        static mut luminar_grab_release_health: f32;
        static mut luminar_throw_gravity: f32;
        static mut luminar_grab_cooldown: f32;
        static mut luminar_beam_hit_done: u8;
        static mut luminar_beam_fx_variant: u8;
        static mut luminar_teleport_dest: vector3;
        static mut luminar_teleport_dir: vector3;
        static mut luminar_retarget_timer: GameTimer;
        static mut luminar_attack_timer: GameTimer;
        // Titus
        static mut titus_move_0: *mut boss_attack;
        static mut titus_move_12: *mut boss_attack;
        static mut titus_move_21: *mut boss_attack;
        static mut titus_move_2: *mut boss_attack;
        static mut titus_move_1: *mut boss_attack;
        static mut titus_move_13: *mut boss_attack;
        static mut titus_move_11: *mut boss_attack;
        static mut titus_move_23: *mut boss_attack;
        static mut titus_move_10: *mut boss_attack;
        static mut titus_move_22: *mut boss_attack;
        static mut titus_move_20: *mut boss_attack;
        static mut titus: titus_boss;
        // the game's
        static mut living_list: u8; // a Character (the list's sentinel): only its address is used
        static mut party_list: u8; // a Player (the list's sentinel): only its address is used
        static mut spells: u8; // spell_info[]: read through SPELL_SIZE / SPELL_VARIATION
        static mut cur_character: *mut Character;
        static mut game_flags: i32;
        static mut ai_move_flags: u32;
        static mut reported_frametime: f32;
        static mut level_light_scale: f32;
        static mut levelrender_fx_char: *mut Character;
        static mut levelrender_fx_char_tint_r: f32;
        static mut levelrender_fx_char_tint_g: f32;
        static mut levelrender_fx_char_tint_b: f32;
        static mut arg_type: u32;
        static mut command_argument_int: i32;
        static mut pf_grid_cell_results: [*mut u8; 100];

        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_living_from_handle")] fn rs_late_bosses_cb_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_engine_misc_print_to_console")] fn rs_late_bosses_cb_print_to_console(text: *const c_char, flags: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_console_saves_process_command")] fn rs_late_bosses_cb_process_command(types: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_engine_misc_frand")] fn rs_late_bosses_cb_frand() -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rand")] fn rs_late_bosses_cb_rand() -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_late_bosses_cb_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_mem_time_gt_elapsed")] fn rs_late_bosses_cb_timer_elapsed(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_mem_time_gt_GetRemainingTime")] fn rs_late_bosses_cb_timer_remaining(t: *mut GameTimer) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_late_bosses_cb_timer_elapsed_ms(t: *mut GameTimer) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_mem_time_gt_valid")] fn rs_late_bosses_cb_timer_valid(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_mem_time_gt_invalidate")] fn rs_late_bosses_cb_timer_invalidate(t: *mut GameTimer);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_mem_time_gt_reset")] fn rs_late_bosses_cb_timer_reset(t: *mut GameTimer);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_set_mode")] fn rs_late_bosses_cb_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_go_idle")] fn rs_late_bosses_cb_ai_go_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_enter_combat")] fn rs_late_bosses_cb_ai_enter_combat(s: *mut ai_state);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_add_cast_at_target")] fn rs_late_bosses_cb_ai_add_cast_at_target(s: *mut ai_state, spell: i32, target: *mut Character, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_am_turn_towards")] fn rs_late_bosses_cb_ai_turn_towards(s: *mut ai_state, point: *mut vector3, boss_rate: bool) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ac_combat_close_in")] fn rs_late_bosses_cb_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ac_combat_melee_attack")] fn rs_late_bosses_cb_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ac_combat_approach")] fn rs_late_bosses_cb_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ac_combat_face_target")] fn rs_late_bosses_cb_ai_combat_face_target(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_claim_attack_slot")] fn rs_late_bosses_cb_ai_claim_attack_slot(s: *mut ai_state, self_c: *mut Character, attacker: *mut Character, ms: i32, slot: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ac_alert_guards_of_target")] fn rs_late_bosses_cb_ai_alert_guards(s: *mut ai_state, attacker: *mut Character);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ac_chase_target_until_in_range")] fn rs_late_bosses_cb_ai_chase_target(s: *mut ai_state, t: *mut Character, range: f32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_offset_point_sideways")] fn rs_late_bosses_cb_ai_offset_point_sideways(s: *mut ai_state, pos: *const vector3, offset: *const vector3);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_is_mode")] fn rs_late_bosses_cb_ai_is_mode(s: *mut ai_state, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_is_disabled_any")] fn rs_late_bosses_cb_ai_is_disabled_any(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_is_combat_e_or_sneak_attack")] fn rs_late_bosses_cb_ai_is_combat_e_or_sneak_attack(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_can_be_knocked_down")] fn rs_late_bosses_cb_ai_can_be_knocked_down(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_knock_down")] fn rs_late_bosses_cb_ai_knock_down(s: *mut ai_state, ms: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ai_path_free")] fn rs_late_bosses_cb_ai_path_free(path: *mut u8);
        fn rs_late_bosses_cb_combat_is_busy(c: *mut Character) -> bool;
        fn rs_late_bosses_cb_combat_update(c: *mut Character, move_id: i32) -> bool;
        fn rs_late_bosses_cb_combat_set_owner(c: *mut Character, o: *mut Character);
        fn rs_late_bosses_cb_combat_play_flinch(c: *mut Character, variant: i32);
        fn rs_late_bosses_cb_combat_test_defense(a: *mut u8, b: *mut u8) -> bool;
        fn rs_late_bosses_cb_combat_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_harm_has_status")] fn rs_late_bosses_cb_has_status(c: *mut Character, status: i32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_get_current_move")] fn rs_late_bosses_cb_get_current_move(c: *mut Character) -> *mut u8;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_find_move")] fn rs_late_bosses_cb_find_move(c: *mut Character, category: i32, id: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_play_move")] fn rs_late_bosses_cb_play_move(c: *mut Character, mv: i32, speed: f32, keep: bool, clear_actions: bool, held: bool) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_move_finished")] fn rs_late_bosses_cb_move_finished(c: *mut Character, mv: i32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_move_trigger_fired")] fn rs_late_bosses_cb_move_trigger_fired(c: *mut Character, trigger: i32, latch: bool) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_move_playing")] fn rs_late_bosses_cb_move_playing(c: *mut Character, anim: i32, t: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_move_trigger_time_left")] fn rs_late_bosses_cb_move_trigger_time_left(c: *mut Character, trigger: i32) -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_set_6ac")] fn rs_late_bosses_cb_set_6ac(c: *mut Character, v: f32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_find_ground")] fn rs_late_bosses_cb_find_ground(c: *mut Character);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_harm_get_max_stat")] fn rs_late_bosses_cb_get_max_stat(c: *mut Character, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_distance_between_edges")] fn rs_late_bosses_cb_distance_between_edges(c: *mut Character, other: *mut Character, a: bool, b: i32) -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_harm_add_hp")] fn rs_late_bosses_cb_add_hp(c: *mut Character, delta: f32, source: i32, a: i32, from_net: bool) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_records_set_flag")] fn rs_late_bosses_cb_set_flag_2_4(c: *mut Character, v: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_records_clear_flag")] fn rs_late_bosses_cb_clear_flag_2_4(c: *mut Character);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_update_locomotion_anim")] fn rs_late_bosses_cb_update_locomotion_anim(c: *mut Character);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_motion_get_698")] fn rs_late_bosses_cb_get_698(c: *mut Character) -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_char_harm_perform_spell_cast")] fn rs_late_bosses_cb_perform_spell_cast(c: *mut Character, spell: i32, arg: bool) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ci_get_anim_elapsed")] fn rs_late_bosses_cb_get_anim_elapsed(instance: *mut u8, anim: i32) -> f32;
        fn rs_late_bosses_cb_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        fn rs_late_bosses_cb_bone_world_transform(c: *mut Character, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3,
                                                  out_orient: *mut matrix, out_pos: *mut vector3);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ci_clear_state_anims")] fn rs_late_bosses_cb_clear_state_anims(instance: *mut u8);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ci_set_state_weight")] fn rs_late_bosses_cb_set_state_weight(instance: *mut u8, anim: i32, weight: f32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ci_ca_noop_2arg")] fn rs_late_bosses_cb_ca_noop_2arg(instance: *mut u8, a: i32, b: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_matrix_set_from_angles")] fn rs_late_bosses_cb_set_from_angles(m: *mut matrix, p: f32, b: f32, h: f32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_matrix_set_from_forward")] fn rs_late_bosses_cb_set_from_forward(m: *mut matrix, fwd: *const vector3);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_matrix_set_from_forward_up")] fn rs_late_bosses_cb_set_from_forward_up(m: *mut matrix, fwd: *const vector3, up: *const vector3);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_matrix_make_identity")] fn rs_late_bosses_cb_make_identity(m: *mut matrix);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_vq_v3_zero")] fn rs_late_bosses_cb_v3_zero(v: *mut vector3);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_vq_v3_normalize")] fn rs_late_bosses_cb_v3_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_vq_v3_normalize_length")] fn rs_late_bosses_cb_v3_normalize_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_vq_v2_len")] fn rs_late_bosses_cb_v2_len(v: *const vector2) -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_vq_distance")] fn rs_late_bosses_cb_distance(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_vq_distance_squared")] fn rs_late_bosses_cb_distance_squared(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_pf_point_is_navigable")] fn rs_late_bosses_cb_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_pf_find_nearest_navigable_point")] fn rs_late_bosses_cb_pf_find_nearest_navigable_point(pos: *mut vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_pf_cells_along_segment")] fn rs_late_bosses_cb_pf_cells_along_segment(layer: i32, size: i32, a: *const vector2, b: *const vector2) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_seg2d_intersect_params")] fn rs_late_bosses_cb_seg2d_intersect_params(a: *const vector2, b: *const vector2, c: *const vector2, d: *const vector2,
                                                    t: *mut f32, u: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_boss_target_list_build")] fn rs_late_bosses_cb_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_boss_target_list_pick")] fn rs_late_bosses_cb_boss_target_list_pick(list: *mut boss_target, count: i32, table: *mut boss_threat, cur: i32,
                                                   exclude_cur: bool, mask: u32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_rand_weighted_index")] fn rs_late_bosses_cb_rand_weighted_index(weights: *mut f32, n: i32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_rand_int_range")] fn rs_late_bosses_cb_rand_int_range(lo: i32, hi: i32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_characterinfo_offense_point_name")] fn rs_late_bosses_cb_offense_point_name(i: i32) -> *const c_char;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_tables_game_frame_boss_ai_parse_table")] fn rs_late_bosses_cb_boss_ai_parse_table(name: *const c_char, stages: i32, table: *mut [boss_attack; 10], n: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_ls_common_navpoint_find")] fn rs_late_bosses_cb_navpoint_find(name: *const c_char) -> *mut u8;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_bitmaps_load")] fn rs_late_bosses_cb_bm_load(name: *const c_char, a: i32, b: i32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_bitmaps_release")] fn rs_late_bosses_cb_bm_release(bm: i32);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_fx_fx_attach_to_character")] fn rs_late_bosses_cb_fx_attach_to_character(name: *const c_char, handle: i32, tag: i32, source: i32, a: bool, b: bool) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_fx_fx_add_effect")] fn rs_late_bosses_cb_fx_add_effect(name: *const c_char, pos: *const vector3, orient: *const matrix, flag: bool) -> i32;
        fn rs_late_bosses_cb_fx_is_finished(fx: i32) -> bool;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_fx_titus_rock_erupt_fx")] fn rs_late_bosses_cb_titus_rock_erupt_fx(handle: i32) -> i32;
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_game_misc_lobj_raycast_all")] fn rs_late_bosses_cb_lobj_raycast_all(ray: *mut lobj_ray, hit: *mut lobj_hit);
        fn rs_late_bosses_cb_mp_is_host() -> bool;
        fn rs_late_bosses_cb_mp_is_client() -> bool;
        fn rs_late_bosses_cb_mp_send_swi_boss(c: *mut Character, mode: i32, sub: i32);
        fn rs_late_bosses_cb_mp_send_obj_update(c: *mut Character, a: i32);
        fn rs_late_bosses_cb_spell_cast_execute(caster: *mut Character, spell: i32, target: i32);
        fn rs_late_bosses_cb_camera_set_target(c: *mut Character);
        #[cfg_attr(feature = "retired_late_bosses", link_name = "rs_characterinfo_charinfo_find_move")] fn rs_late_bosses_cb_charinfo_find_move(info: *mut u8, category: i32, id: i32, loaded_only: bool) -> *mut u8;
    }

    unsafe fn lfh(h: i32) -> *mut Character {
        rs_late_bosses_cb_living_from_handle(h)
    }
    unsafe fn frand() -> f32 {
        rs_late_bosses_cb_frand()
    }
    unsafe fn rand() -> i32 {
        rs_late_bosses_cb_rand()
    }
    unsafe fn timer_set(t: *mut GameTimer, ms: i32) {
        rs_late_bosses_cb_timer_set(t, ms)
    }
    unsafe fn timer_elapsed(t: *mut GameTimer) -> bool {
        rs_late_bosses_cb_timer_elapsed(t)
    }
    unsafe fn set_mode(s: *mut ai_state, mode: i32, sub: i32) {
        rs_late_bosses_cb_ai_set_mode(s, mode, sub);
    }
    unsafe fn go_idle(s: *mut ai_state) {
        rs_late_bosses_cb_ai_go_idle(s)
    }
    unsafe fn ty() -> *mut titus_boss {
        addr_of_mut!(titus)
    }
    unsafe fn living_list_head() -> *mut Character {
        addr_of_mut!(living_list) as *mut Character
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    // Evil Urath (0-19)
    pub const C_CMD_URATH_COMBAT: usize = 0;
    pub const C_URATH_LEAP_CHECK_PATH: usize = 1;
    pub const C_URATH_PICK_TELEPORT_POINT: usize = 2;
    pub const C_URATH_CAST_SPELL: usize = 3;
    pub const C_URATH_FILTER_TARGET: usize = 4;
    pub const C_LIST_FIND_B: usize = 5;
    pub const C_URATH_LOAD_HOOK: usize = 6;
    pub const C_URATH_UNLOAD: usize = 7;
    pub const C_URATH_BOSS_LOAD: usize = 8;
    pub const C_URATH_FIND_TELEPORTS: usize = 9;
    pub const C_URATH_HOLD_HEIGHT: usize = 10;
    pub const C_URATH_AI_IDLE: usize = 11;
    pub const C_URATH_AI_FRAME: usize = 12;
    pub const C_URATH_CHECK_STAGE: usize = 13;
    pub const C_URATH_LEAP_START: usize = 14;
    pub const C_URATH_LEAP_RISE: usize = 15;
    pub const C_URATH_LEAP_TRAVEL: usize = 16;
    pub const C_URATH_LEAP_LAND: usize = 17;
    pub const C_URATH_SELECT_ACTION: usize = 18;
    pub const C_URATH_SET_ATTACK_TIMER: usize = 19;
    // Luminar (20-42)
    pub const C_CMD_STAGE: usize = 20;
    pub const C_LUM_BOSS_LOAD: usize = 21;
    pub const C_LUM_FREE_BITMAP: usize = 22;
    pub const C_LUM_FRAME_HOOK: usize = 23;
    pub const C_LUM_SELECT_ACTION: usize = 24;
    pub const C_LUM_AI_IDLE: usize = 25;
    pub const C_LUM_AI_FRAME: usize = 26;
    pub const C_LUM_CHOOSE_MELEE_MOVE: usize = 27;
    pub const C_LUM_AI_MELEE: usize = 28;
    pub const C_LUM_TRY_START_GRAB: usize = 29;
    pub const C_LUM_GRAB_APPROACH: usize = 30;
    pub const C_LUM_AI_GRAB: usize = 31;
    pub const C_LUM_START_RELEASE: usize = 32;
    pub const C_LUM_AI_RELEASE: usize = 33;
    pub const C_LUM_TELEPORT_OUT: usize = 34;
    pub const C_LUM_TELEPORT_IN: usize = 35;
    pub const C_LUM_BEAM_MOVE_END: usize = 36;
    pub const C_LUM_BEAM_START: usize = 37;
    pub const C_LUM_BEAM_HIT: usize = 38;
    pub const C_LUM_HOLD_ATTACK: usize = 39;
    pub const C_LUM_CAN_SWITCH_TARGET: usize = 40;
    pub const C_LUM_DELAY_NEXT_ATTACK: usize = 41;
    pub const C_PREDICT_OWNER_POSITION: usize = 42;
    // Titus (43-71)
    pub const C_CMD_TITUS_STAGE: usize = 43;
    pub const C_CMD_TITUS_COMBAT: usize = 44;
    pub const C_TITUS_FILTER_TARGET: usize = 45;
    pub const C_TITUS_ANY_WITHIN: usize = 46;
    pub const C_TITUS_UPDATE_TURN_LOCK: usize = 47;
    pub const C_TITUS_RESET_ATTACK_TIMERS: usize = 48;
    pub const C_TITUS_RESET_STAGE_TIMERS: usize = 49;
    pub const C_TITUS_STAGE1_RESET: usize = 50;
    pub const C_TITUS_UNLOAD: usize = 51;
    pub const C_TITUS_BOSS_LOAD: usize = 52;
    pub const C_TITUS_INIT_MOVE_TABLES: usize = 53;
    pub const C_TITUS_CHECK_STAGE: usize = 54;
    pub const C_TITUS_END_ATTACK: usize = 55;
    pub const C_TITUS_AI_FRAME: usize = 56;
    pub const C_TITUS_SELECT_ACTION: usize = 57;
    pub const C_TITUS_SET_ATTACK_TIMER: usize = 58;
    pub const C_TITUS_UPDATE_OFFENSE_POINTS: usize = 59;
    pub const C_TITUS_AI_IDLE: usize = 60;
    pub const C_TITUS_GET_ATTACK_REACH: usize = 61;
    pub const C_TITUS_KNOCK_DOWN_PARTY: usize = 62;
    pub const C_TITUS_GET_ATTACK_KIND: usize = 63;
    pub const C_TITUS_HOLD_ATTACK: usize = 64;
    pub const C_TITUS_COLLECT_AREA_HITS: usize = 65;
    pub const C_TITUS_APPLY_AREA_HITS: usize = 66;
    pub const C_TITUS_AI_ROCK_ERUPT: usize = 67;
    pub const C_TITUS_START_ROCK_ERUPT: usize = 68;
    pub const C_TITUS_WAIT_ROCK_ERUPT_FX: usize = 69;
    pub const C_TITUS_CAST_SPECIAL: usize = 70;
    pub const C_TITUS_ROCK_ERUPT_DAMAGE: usize = 71;
    pub const C_FUNCTIONS: usize = 72;
    // Events: the original's undefined or out-of-range accesses (late_bosses.md).
    pub const EV_URATH_LIST: usize = 72;
    pub const EV_TITUS_LIST: usize = 73;
    pub const EV_TITUS_AREA_HITS: usize = 74;
    pub const EV_MELEE_NO_MOVE: usize = 75;
    pub const C_COUNT: usize = 76;

    rs_counters!(rs_late_bosses_counters, LbCounters, C_COUNT);

    // =================================================================================================================
    // Evil Urath (game/unnamed_evil_urath_0x4c4170.cpp)
    // =================================================================================================================

    /// 0x4c41e0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_cmd_urath_combat() {
        count(C_CMD_URATH_COMBAT);
        evil_urath_combat_enabled = 1;
        rs_late_bosses_cb_print_to_console(cstr!("Setting urath' ai state to combat\n"), 0);
    }

    /// 0x4c4200. A nav wall of the boss's size class crosses the line to the leap target; *dist is the last crossing's
    /// distance (not the nearest: the original keeps the nearest in a local it never reads).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_leap_check_path(boss: *mut Character, layer: i32, dist: *mut f32) -> bool {
        count(C_URATH_LEAP_CHECK_PATH);
        *dist = FLT_MAX;
        let bp = *ch_pos(boss);
        let start = vector2 { x: bp.x, y: bp.z };
        let tp = *nav_pos(evil_urath_leap_target);
        let end = vector2 { x: tp.x, y: tp.z };
        let cells = rs_late_bosses_cb_pf_cells_along_segment(layer, fld!(ch_info(boss), CI_SIZE, i32), &start, &end);
        let mut k = 0;
        while k < cells {
            let cell = *(addr_of_mut!(pf_grid_cell_results) as *mut *mut u8).offset(k as isize);
            let n = fld!(cell, CELL_NUM_WALLS, u16) as i32;
            let walls = fld!(cell, CELL_WALLS, *mut *mut u8);
            let mut i = 0;
            while i < n {
                let wall = *walls.offset(i as isize);
                let mut t: f32 = 0.0;
                let mut u: f32 = 0.0;
                if rs_late_bosses_cb_seg2d_intersect_params(&start, &end, fld!(wall, SEG_A, *const vector2),
                                                            fld!(wall, SEG_B, *const vector2), &mut t, &mut u)
                    && !(t < 0.0 || t > 1.0 || u < 0.0 || u > 1.0)
                {
                    let d = vector2 { x: end.x - start.x, y: end.y - start.y };
                    let len = rs_late_bosses_cb_v2_len(&d) * t;
                    *dist = len;
                }
                i += 1;
            }
            k += 1;
        }
        *dist < FLT_MAX
    }

    /// 0x4c4380. Going up: balcony 1 or 2 (frand above 0.5: balcony 1); coming down: the temple.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_pick_teleport_point() {
        count(C_URATH_PICK_TELEPORT_POINT);
        if evil_urath_leap_flags & URATH_GOING_UP != 0 {
            if frand() > 0.5 {
                evil_urath_leap_target = *(addr_of_mut!(evil_urath_teleports_a) as *mut *mut u8).offset((rand() % 3) as isize);
            } else {
                evil_urath_leap_target = *(addr_of_mut!(evil_urath_teleports_c) as *mut *mut u8).offset((rand() % 3) as isize);
            }
        }
        if evil_urath_leap_flags & URATH_COMING_DOWN != 0 {
            evil_urath_leap_target = *(addr_of_mut!(evil_urath_teleports_b) as *mut *mut u8).offset((rand() % 3) as isize);
        }
    }

    /// 0x4c43f0. A spell of category 7 at the target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_cast_spell(self_: *mut ai_state, spell: i32, target: *mut Character) {
        count(C_URATH_CAST_SPELL);
        let c = owner(self_);
        let variation = fld!(addr_of_mut!(spells).offset(spell as isize * SPELL_SIZE as isize), SPELL_VARIATION, i32);
        let mv = rs_late_bosses_cb_find_move(c, 7, variation);
        if mv.is_null() {
            return;
        }
        let a = rs_late_bosses_cb_play_move(owner(self_), move_as_int(mv), 1.0, true, true, false);
        fld!(owner(self_), CH_CUR_ANIM, i32) = a;
        if fld!(owner(self_), CH_CUR_ANIM, i32) == -1 {
            return;
        }
        rs_late_bosses_cb_ai_add_cast_at_target(self_, spell, target, 5000);
        evil_urath_cast_anim = fld!(owner(self_), CH_CUR_ANIM, i32);
        evil_urath_casting_spell = spell;
    }

    /// 0x4c4470. boss_target_filter_dispatch case 0xb1. The threat search reads the candidate's handle before the
    /// NULL test, as the C++ (a NULL candidate crashes both).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_filter_target(boss: *mut Character, t: *mut boss_target) {
        count(C_URATH_FILTER_TARGET);
        let mut threat: *mut boss_threat = null_mut();
        let table = addr_of_mut!(evil_urath_threat_table) as *mut boss_threat;
        for i in 0..BOSS_MAX_THREATS {
            if (*table.add(i)).handle == ch_handle((*t).character) {
                threat = table.add(i);
                break;
            }
        }
        let c = (*t).character;
        if c.is_null() {
            return;
        }
        if rs_late_bosses_cb_has_status((*t).character, STATUS_PARALYZE) {
            (*t).flags |= 0x20;
        }
        if rs_late_bosses_cb_has_status((*t).character, STATUS_POISON) {
            (*t).flags |= 0x10;
        }
        if rs_late_bosses_cb_has_status((*t).character, STATUS_BLIND) {
            (*t).flags |= 2;
        }
        if rs_late_bosses_cb_has_status((*t).character, STATUS_SILENCE) {
            (*t).flags |= 4;
        }
        if rs_late_bosses_cb_has_status((*t).character, STATUS_CURSE) {
            (*t).flags |= 8;
        }
        let d = sub3(*ch_pos((*t).character), *ch_pos(boss));
        if maths::farther_than(d.x, d.y, d.z, 3.5) {
            (*t).flags |= 0x40;
        }
        if !threat.is_null() && maths::quotient((*threat).threat[2], (*threat).threat[3]) > 0.25 {
            (*t).flags |= 1;
        }
    }

    /// 0x4c4580. The unit's own copy of boss_target_list_find.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_boss_target_list_find_b(list: *mut boss_target, n: i32, handle: i32) -> i32 {
        count(C_LIST_FIND_B);
        let mut i = 0;
        while i < n {
            if ch_handle((*list.offset(i as isize)).character) == handle {
                return i;
            }
            i += 1;
        }
        -1
    }

    /// Folded (0x40acc0): the empty call of evil_urath_boss_load.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_load_hook() {
        count(C_URATH_LOAD_HOOK);
    }

    /// Folded (0x4f13e0): boss_ai_unload case 0xb1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_unload() {
        count(C_URATH_UNLOAD);
    }

    /// 0x4c45b0. No table file, no offense points; AP 10000.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_boss_load(self_: *mut ai_state) {
        count(C_URATH_BOSS_LOAD);
        evil_urath_248bd00 = 1;
        evil_urath_248bd04 = 0;
        *ch_flags(owner(self_)) |= CF_COMBAT_READY;
        fld!(owner(self_), CH_AP, i16) = 10000;
        evil_urath_target_handle = -1;
        let table = addr_of_mut!(evil_urath_threat_table) as *mut boss_threat;
        for i in 0..BOSS_MAX_THREATS {
            (*table.add(i)).handle = -1;
        }
        rs_late_bosses_evil_urath_find_teleports();
        evil_urath_leap_target = null_mut();
        evil_urath_leap_flags = URATH_ON_FLOOR;
        rs_late_bosses_evil_urath_load_hook();
        evil_urath_leap_height = 0.0;
        evil_urath_cast_anim = -1;
        evil_urath_casting_spell = -1;
    }

    /// One "<prefix><i+1>" name (the C++'s sprintf "%d" of 1..3).
    fn teleport_name(prefix: &[u8; 9], i: usize, buf: &mut [u8; 16]) {
        buf[..9].copy_from_slice(prefix);
        buf[9] = b'1' + i as u8;
        buf[10] = 0;
    }

    /// 0x4c4640. The three navpoints of each group.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_find_teleports() {
        count(C_URATH_FIND_TELEPORTS);
        let mut name = [0u8; 16];
        for i in 0..3 {
            teleport_name(b"$balc01_0", i, &mut name);
            (*addr_of_mut!(evil_urath_teleports_a))[i] = rs_late_bosses_cb_navpoint_find(name.as_ptr() as *const c_char);
        }
        for i in 0..3 {
            teleport_name(b"$temple_0", i, &mut name);
            (*addr_of_mut!(evil_urath_teleports_b))[i] = rs_late_bosses_cb_navpoint_find(name.as_ptr() as *const c_char);
        }
        for i in 0..3 {
            teleport_name(b"$balc02_0", i, &mut name);
            (*addr_of_mut!(evil_urath_teleports_c))[i] = rs_late_bosses_cb_navpoint_find(name.as_ptr() as *const c_char);
        }
    }

    /// 0x4c46f0. During the leap the height is the script's.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_hold_height(self_: *mut ai_state) {
        count(C_URATH_HOLD_HEIGHT);
        let s = submode(self_);
        if s == AIS_URATH_LEAP_RISE || s == AIS_URATH_LEAP_TRAVEL || s == AIS_URATH_LEAP_LAND {
            (*ch_pos(owner(self_))).y = evil_urath_leap_height;
        }
    }

    /// 0x4c4710. boss_ai_idle_dispatch case 0xb1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_ai_idle(self_: *mut ai_state) {
        count(C_URATH_AI_IDLE);
        if rs_late_bosses_cb_get_current_move(owner(self_)).is_null() && fld!(ch_combat(owner(self_)), CB_STATE, i32) != COMBAT_IDLE {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = COMBAT_IDLE;
            return;
        }
        if evil_urath_combat_enabled == 1 {
            evil_urath_current_move = null_mut();
            *ch_flags(owner(self_)) &= !0x1000;
            rs_late_bosses_cb_ai_enter_combat(self_);
        }
    }

    /// 0x4c4760. The choice, then the leap's sub-mode.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_ai_frame(self_: *mut ai_state) {
        count(C_URATH_AI_FRAME);
        let result = rs_late_bosses_evil_urath_ai_select_action(self_);
        if result == 1 {
            if evil_urath_pending_mode == AIS_URATH_LEAP_START {
                set_mode(self_, AI_STATE_COMBAT, AIS_URATH_LEAP_START);
                evil_urath_pending_mode = -1;
            }
        } else if result == 0 {
            go_idle(self_);
            return;
        }
        match submode(self_) {
            AIS_URATH_LEAP_START => rs_late_bosses_evil_urath_ai_leap_start(self_),
            AIS_URATH_LEAP_RISE => rs_late_bosses_evil_urath_ai_leap_rise(self_),
            AIS_URATH_LEAP_TRAVEL => rs_late_bosses_evil_urath_ai_leap_travel(self_),
            AIS_URATH_LEAP_LAND => rs_late_bosses_evil_urath_ai_leap_land(self_),
            _ => {}
        }
    }

    /// 0x4c47e0. The end of a cast.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_check_stage(self_: *mut ai_state) {
        count(C_URATH_CHECK_STAGE);
        if evil_urath_casting_spell != -1 && rs_late_bosses_cb_move_finished(owner(self_), evil_urath_cast_anim) {
            evil_urath_casting_spell = -1;
        }
    }

    /// 0x4c4810. From the floor up, from a balcony down.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_ai_leap_start(self_: *mut ai_state) {
        count(C_URATH_LEAP_START);
        *ch_flags(owner(self_)) |= CF_URATH_LEAPING;
        let mut f = evil_urath_leap_flags;
        if f & URATH_ON_FLOOR != 0 {
            f = (f & !URATH_ON_FLOOR) | URATH_GOING_UP;
            evil_urath_leap_flags = f;
        }
        if f & URATH_ON_BALCONY != 0 {
            f = (f & !URATH_ON_BALCONY) | URATH_COMING_DOWN;
            evil_urath_leap_flags = f;
            evil_urath_leap_start_y = (*ch_pos(owner(self_))).y;
        }
        evil_urath_leap_height = (*ch_pos(owner(self_))).y;
        rs_late_bosses_evil_urath_pick_teleport_point();
        set_mode(self_, AI_STATE_COMBAT, AIS_URATH_LEAP_RISE);
    }

    /// 0x4c4870. Rise and turn; then the horizontal (and, coming down, the fall) speed.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_ai_leap_rise(self_: *mut ai_state) {
        count(C_URATH_LEAP_RISE);
        if evil_urath_leap_flags & URATH_GOING_UP != 0 {
            let top = (*nav_pos(evil_urath_leap_target)).y + 2.0;
            evil_urath_leap_height = maths::rise(reported_frametime, evil_urath_leap_height);
            if evil_urath_leap_height > top {
                evil_urath_leap_height = top;
            }
            if rs_late_bosses_cb_ai_turn_towards(self_, nav_pos(evil_urath_leap_target), false) {
                return;
            }
            let mut dist: f32 = 0.0;
            if rs_late_bosses_evil_urath_leap_check_path(owner(self_), fld!(evil_urath_leap_target, NAV_LAYER, i32), &mut dist) {
                let speed = maths::rise_speed(dist, top, evil_urath_leap_height);
                if speed < 3.0 {
                    evil_urath_leap_rise_speed = speed;
                } else {
                    evil_urath_leap_rise_speed = 3.0;
                }
            } else {
                evil_urath_leap_rise_speed = 1.5;
            }
            set_mode(self_, AI_STATE_COMBAT, AIS_URATH_LEAP_TRAVEL);
        } else {
            let top = evil_urath_leap_start_y + 2.0;
            let mut reached = false;
            evil_urath_leap_height = maths::rise(reported_frametime, evil_urath_leap_height);
            if evil_urath_leap_height > top {
                evil_urath_leap_height = top;
                reached = true;
            }
            if rs_late_bosses_cb_ai_turn_towards(self_, nav_pos(evil_urath_leap_target), false) {
                return;
            }
            if !reached {
                return;
            }
            let mut dist: f32 = 0.0;
            if rs_late_bosses_evil_urath_leap_check_path(owner(self_), fld!(owner(self_), CH_LAYER, i32), &mut dist) {
                dist += 3.0;
                let tp = *nav_pos(evil_urath_leap_target);
                let op = *ch_pos(owner(self_));
                let d = vector2 { x: tp.x - op.x, y: tp.z - op.z };
                evil_urath_leap_peak_y = rs_late_bosses_cb_v2_len(&d) - dist;
                let a = maths::third(evil_urath_leap_peak_y);
                let b = maths::half_drop((*ch_pos(owner(self_))).y, (*nav_pos(evil_urath_leap_target)).y);
                if b > a {
                    evil_urath_leap_rise_speed = 3.0;
                    evil_urath_leap_fall_speed = maths::twice_ratio(a, b);
                } else {
                    evil_urath_leap_rise_speed = 3.0;
                    evil_urath_leap_fall_speed = 2.0;
                }
            } else {
                evil_urath_leap_rise_speed = 3.0;
                evil_urath_leap_fall_speed = 1.0;
            }
            set_mode(self_, AI_STATE_COMBAT, AIS_URATH_LEAP_TRAVEL);
        }
    }

    /// `owner->pos += owner->orient.fvec * (rise_speed * reported_frametime)`.
    unsafe fn urath_step(o: *mut Character) {
        let step = evil_urath_leap_rise_speed * reported_frametime;
        let f = scale3((*ch_orient(o)).fvec, step);
        let p = ch_pos(o);
        *p = add3(*p, f);
    }

    /// `(leap_target->pos - owner->pos).dot(owner->orient.fvec) < 0`.
    unsafe fn urath_past_target(o: *mut Character) -> bool {
        dot3(sub3(*nav_pos(evil_urath_leap_target), *ch_pos(o)), (*ch_orient(o)).fvec) < 0.0
    }

    /// 0x4c4ad0. Forward at the horizontal speed; going up the height rises to its top, coming down it falls once the
    /// remaining distance is under leap_peak_y; past the target the landing starts.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_ai_leap_travel(self_: *mut ai_state) {
        count(C_URATH_LEAP_TRAVEL);
        if evil_urath_leap_flags & URATH_GOING_UP != 0 {
            let top = (*nav_pos(evil_urath_leap_target)).y + 2.0;
            evil_urath_leap_height = maths::rise(reported_frametime, evil_urath_leap_height);
            if evil_urath_leap_height > top {
                evil_urath_leap_height = top;
            }
            urath_step(owner(self_));
            if urath_past_target(owner(self_)) {
                set_mode(self_, AI_STATE_COMBAT, AIS_URATH_LEAP_LAND);
            }
        } else {
            let tp = *nav_pos(evil_urath_leap_target);
            let op = *ch_pos(owner(self_));
            let d = vector2 { x: tp.x - op.x, y: tp.z - op.z };
            let left = rs_late_bosses_cb_v2_len(&d);
            urath_step(owner(self_));
            if left < evil_urath_leap_peak_y {
                let top = (*nav_pos(evil_urath_leap_target)).y + 2.0;
                evil_urath_leap_height = maths::sub_mul(evil_urath_leap_height, evil_urath_leap_fall_speed, reported_frametime);
                if evil_urath_leap_height < top {
                    evil_urath_leap_height = top;
                }
                if urath_past_target(owner(self_)) {
                    set_mode(self_, AI_STATE_COMBAT, AIS_URATH_LEAP_LAND);
                }
            }
        }
    }

    /// 0x4c4ca0. Sinks to the target's height while turning to the navpoint's heading; then on the floor or a
    /// balcony again.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_ai_leap_land(self_: *mut ai_state) {
        count(C_URATH_LEAP_LAND);
        let mut reached = true;
        let floor_y = (*nav_pos(evil_urath_leap_target)).y;
        let mut m = matrix::default();
        evil_urath_leap_height = maths::sink(reported_frametime, evil_urath_leap_height);
        if evil_urath_leap_height < floor_y {
            evil_urath_leap_height = floor_y;
        } else {
            reached = false;
        }
        rs_late_bosses_cb_set_from_angles(&mut m, 0.0, 0.0, fld!(evil_urath_leap_target, NAV_HEADING, f32));
        let mut facing = add3(m.fvec, *nav_pos(evil_urath_leap_target));
        if rs_late_bosses_cb_ai_turn_towards(self_, &mut facing, false) {
            return;
        }
        if !reached {
            return;
        }
        *ch_flags(owner(self_)) &= !CF_URATH_LEAPING;
        fld!(owner(self_), CH_LAYER, i32) = fld!(evil_urath_leap_target, NAV_LAYER, i32);
        evil_urath_leap_height = 0.0;
        rs_late_bosses_cb_find_ground(owner(self_));
        if evil_urath_leap_flags & URATH_COMING_DOWN != 0 {
            evil_urath_leap_flags = (evil_urath_leap_flags & !URATH_COMING_DOWN) | URATH_ON_FLOOR;
        } else {
            evil_urath_leap_flags = (evil_urath_leap_flags & !URATH_GOING_UP) | URATH_ON_BALCONY;
        }
        evil_urath_leap_target = null_mut();
        set_mode(self_, AI_STATE_COMBAT, -1);
    }

    /// 0x4c4db0. The HP band leaps, then a spell at a target within 15 and 7 in height. 0 no target, 1 a spell or a
    /// leap, 4 nothing this think, 5 busy.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_ai_select_action(self_: *mut ai_state) -> i32 {
        count(C_URATH_SELECT_ACTION);
        // The C++'s `boss_target list[5]` against boss_target_list_build, which writes one entry per AI-group member
        // (up to six): six here, the event counted.
        let mut list: [boss_target; 6] = [boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0 }; 6];
        let mut weights = [0f32; 7];
        let s = submode(self_);
        if evil_urath_casting_spell != -1 || s == AIS_URATH_LEAP_START || s == AIS_URATH_LEAP_RISE || s == AIS_URATH_LEAP_TRAVEL
            || s == AIS_URATH_LEAP_LAND
        {
            return 5;
        }
        let mut spell = -1;
        let mut target = lfh(evil_urath_target_handle);
        if !target.is_null() && hidden(target) {
            target = null_mut();
        }
        let timer_up = timer_elapsed(addr_of_mut!(evil_urath_attack_timer));
        let n = rs_late_bosses_cb_boss_target_list_build(owner(self_), list.as_mut_ptr(), addr_of_mut!(evil_urath_threat_table) as *mut boss_threat);
        if n > 5 {
            count(EV_URATH_LIST);
        }
        if timer_up || target.is_null() {
            evil_urath_target_handle = rs_late_bosses_cb_boss_target_list_pick(list.as_mut_ptr(), n, addr_of_mut!(evil_urath_threat_table) as *mut boss_threat,
                                                                              evil_urath_target_handle, false, 0);
            if evil_urath_target_handle == -1 {
                return 0;
            }
            lfh(evil_urath_target_handle);
            rs_late_bosses_evil_urath_set_attack_timer(5000, 15000);
        }
        let o = owner(self_);
        let frac = ch_hp(o) / rs_late_bosses_cb_get_max_stat(o, 0) as f32;
        let f = evil_urath_leap_flags;
        if frac < 0.2 {
            if f & URATH_ON_FLOOR == 0 {
                evil_urath_pending_mode = AIS_URATH_LEAP_START;
                return 1;
            }
        } else if frac < 0.4 {
            if f & URATH_ON_BALCONY == 0 {
                evil_urath_pending_mode = AIS_URATH_LEAP_START;
                return 1;
            }
        } else if frac < 0.6 {
            if f & URATH_ON_FLOOR == 0 {
                evil_urath_pending_mode = AIS_URATH_LEAP_START;
                return 1;
            }
        } else if frac < 0.8 && f & URATH_ON_BALCONY == 0 {
            evil_urath_pending_mode = AIS_URATH_LEAP_START;
            return 1;
        }
        let index = rs_late_bosses_boss_target_list_find_b(list.as_mut_ptr(), n, evil_urath_target_handle);
        if index == -1 {
            return 4;
        }
        let lp = list.as_mut_ptr().offset(index as isize);
        if (*lp).dist > 15.0 {
            return 4;
        }
        let t = lfh(evil_urath_target_handle);
        if t.is_null() || hidden(t) {
            return 0;
        }
        if ((*ch_pos(owner(self_))).y - (*ch_pos(t)).y).abs() > 7.0 {
            return 4;
        }
        let ef = (*lp).flags;
        let seventh = (1.0f64 / 7.0) as f32;
        weights[0] = seventh;
        if ef & 2 != 0 {
            weights[0] = 0.1;
        }
        weights[1] = seventh;
        if ef & 4 != 0 {
            weights[1] = 0.2;
        } else if ef & 1 != 0 {
            weights[1] = 0.8571429;
        }
        weights[2] = seventh;
        weights[3] = seventh;
        if ef & 8 != 0 {
            weights[3] = 0.2;
        }
        weights[4] = seventh;
        if ef & 0x10 != 0 {
            weights[4] = 0.2;
        }
        weights[5] = seventh;
        if ef & 0x20 != 0 {
            weights[5] = 0.2;
        }
        weights[6] = seventh;
        if ef & 0x40 != 0 {
            weights[6] = 1.0;
        }
        let mut index = rs_late_bosses_cb_rand_weighted_index(weights.as_mut_ptr(), 7);
        if index == -1 {
            index = rand() % 6;
        }
        if (0..=6).contains(&index) {
            spell = 0x55 + index;
        }
        rs_late_bosses_evil_urath_cast_spell(self_, spell, t);
        1
    }

    /// 0x4c5110.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_evil_urath_set_attack_timer(min_ms: i32, max_ms: i32) {
        count(C_URATH_SET_ATTACK_TIMER);
        let ms = maths::random_timeout(min_ms, max_ms, frand());
        timer_set(addr_of_mut!(evil_urath_attack_timer), ms);
    }

    // =================================================================================================================
    // Luminar (game/unnamed_luminar_0x4c8d10.cpp)
    // =================================================================================================================

    /// 0x4c8d90. 1-3 only, no message.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_cmd_stage() {
        count(C_CMD_STAGE);
        rs_late_bosses_cb_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 && command_argument_int > 0 && command_argument_int < 4 {
            luminar_forced_stage = command_argument_int;
        }
    }

    /// 0x4c8dc0. Object type 9; the bite and pickup tags in object space; the reaches (D27206: one rounding each).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_boss_load(self_: *mut ai_state) {
        count(C_LUM_BOSS_LOAD);
        let mut zero = vector3::default();
        let mut identity = matrix::default();
        let mut out = matrix::default();
        let mut back = vector3::default();
        let mut swing = vector3::default();
        luminar_stage = 1;
        luminar_forced_stage = 0;
        rs_late_bosses_cb_v3_zero(&mut zero);
        rs_late_bosses_cb_make_identity(&mut identity);
        luminar_thrown_handle = -1;
        luminar_grabbed_handle = -1;
        timer_set(addr_of_mut!(luminar_release_timer), 0);
        timer_set(addr_of_mut!(luminar_teleport_timer), 0);
        fld!(owner(self_), CH_TYPE, i32) = 9;
        *ch_flags(owner(self_)) |= CF_COMBAT_READY;
        let o = owner(self_);
        let tag = rs_late_bosses_cb_find_mesh_tag(o, cstr!("$tag-30-bite"));
        rs_late_bosses_cb_bone_world_transform(owner(self_), tag, &mut identity, &mut zero, &mut out, addr_of_mut!(luminar_bite_tag_pos));
        let tag = rs_late_bosses_cb_find_mesh_tag(o, cstr!("$tag-22-pickup"));
        rs_late_bosses_cb_bone_world_transform(owner(self_), tag, &mut identity, &mut zero, &mut out, addr_of_mut!(luminar_pickup_tag_pos));
        luminar_pickup_reach = maths::pickup_reach(luminar_pickup_tag_pos.x, luminar_pickup_tag_pos.z);
        let tag = rs_late_bosses_cb_find_mesh_tag(o, cstr!("$tag-28-backswing-l"));
        rs_late_bosses_cb_bone_world_transform(owner(self_), tag, &mut identity, &mut zero, &mut out, &mut back);
        let tag = rs_late_bosses_cb_find_mesh_tag(o, cstr!("$tag-24-swing-r"));
        rs_late_bosses_cb_bone_world_transform(owner(self_), tag, &mut identity, &mut zero, &mut out, &mut swing);
        swing.y = 0.0;
        back.y = 0.0;
        luminar_melee_reach = maths::melee_reach([back.x, back.y, back.z], [swing.x, swing.y, swing.z]);
        if luminar_beam_bm < 0 {
            luminar_beam_bm = rs_late_bosses_cb_bm_load(cstr!("GlowLuminarSkin02.vbm"), -1, -1);
        }
        rs_late_bosses_cb_combat_set_owner(owner(self_), owner(self_));
        timer_set(addr_of_mut!(luminar_retarget_timer), 0);
        timer_set(addr_of_mut!(luminar_attack_timer), 0);
        go_idle(self_);
    }

    /// 0x4c8fd0. boss_ai_unload case 0x51: the skin and the level's light scale.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_free_bitmap() {
        count(C_LUM_FREE_BITMAP);
        if luminar_beam_bm >= 0 {
            rs_late_bosses_cb_bm_release(luminar_beam_bm);
            luminar_beam_bm = -1;
        }
        level_light_scale = 1.0;
    }

    /// 0x4c9000. The carried character follows the grab bone and its velocity is measured; a thrown one flies until
    /// the level ray hits or it leaves the navigable area, then lands.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_frame_hook(c: *mut Character) {
        count(C_LUM_FRAME_HOOK);
        let t = lfh(luminar_grabbed_handle);
        if !t.is_null() {
            let tag = rs_late_bosses_cb_find_mesh_tag(c, cstr!("$tag-grab-point"));
            let mut p = vector3::default();
            rs_late_bosses_cb_bone_world_transform(c, tag, ch_orient(c), ch_pos(c), ch_orient(t), &mut p);
            p = sub3(p, scale3((*ch_orient(t)).uvec, luminar_pickup_tag_pos.y));
            let d = sub3(p, *ch_pos(t));
            luminar_throw_gravity = 0.0;
            let ft = reported_frametime;
            luminar_throw_velocity = vector3 { x: d.x / ft, y: d.y / ft, z: d.z / ft };
            *ch_pos(t) = p;
        }
        let h = lfh(luminar_thrown_handle);
        if !h.is_null() {
            let mut landed = false;
            let mut ray = lobj_ray {
                start: *ch_pos(h),
                dir: scale3(luminar_throw_velocity, reported_frametime),
                _unk18: 0.01,
                flags: 0,
                require_flags: 0,
                exclude_flags: 0,
                _unk28: 0,
                _unk2c: 0,
                min_radius: 0.0,
                local_start: vector3::default(),
                local_dir: vector3::default(),
            };
            let mut hit = lobj_hit { num_hits: 0, t: 0.0, rest: [0; 0x24] };
            rs_late_bosses_cb_lobj_raycast_all(&mut ray, &mut hit);
            if hit.num_hits != 0 {
                let step = scale3(ray.dir, hit.t);
                *ch_pos(h) = add3(step, *ch_pos(h));
                (*ch_pos(h)).y += 0.5;
                landed = true;
            } else {
                let hp = ch_pos(h);
                (*hp).x += ray.dir.x;
                (*hp).y += ray.dir.y;
                (*hp).z += ray.dir.z;
            }
            if !rs_late_bosses_cb_pf_point_is_navigable(ch_pos(h), fld!(ch_info(h), CI_SIZE, i32), fld!(h, CH_LAYER, i32)) {
                rs_late_bosses_cb_pf_find_nearest_navigable_point(ch_pos(h), fld!(ch_info(h), CI_SIZE, i32), fld!(h, CH_LAYER, i32));
                landed = true;
            }
            let damp = maths::damp(reported_frametime);
            luminar_throw_velocity.x *= damp;
            luminar_throw_velocity.z *= damp;
            luminar_throw_velocity.y = maths::sub_mul(luminar_throw_velocity.y, luminar_throw_gravity, reported_frametime);
            luminar_throw_gravity = maths::mul_add(reported_frametime, 9.8, luminar_throw_gravity);
            if landed {
                *ch_flags(h) &= !CF_LUMINAR_HELD;
                go_idle(ch_ai(h));
                let mut fwd = (*ch_orient(h)).fvec;
                fwd.y = 0.0;
                let up = vector3 { x: 0.0, y: 1.0, z: 0.0 };
                rs_late_bosses_cb_set_from_forward_up(ch_orient(h), &fwd, &up);
                rs_late_bosses_cb_find_ground(h);
                luminar_thrown_handle = -1;
                let m = rs_late_bosses_cb_find_move(h, 8, 1);
                if !m.is_null() {
                    let a = rs_late_bosses_cb_play_move(h, move_as_int(m), 1.0, false, false, false);
                    rs_late_bosses_cb_set_flag_2_4(h, a);
                } else {
                    rs_late_bosses_cb_clear_flag_2_4(h);
                }
            }
        }
    }

    /// 0x4c9410. The stage from HP (and the level's light); the grab, the teleport, the beam, the release.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_select_action(self_: *mut ai_state, t: *mut Character) {
        count(C_LUM_SELECT_ACTION);
        let o = owner(self_);
        let frac = ch_hp(o) / rs_late_bosses_cb_get_max_stat(o, 0) as f32;
        level_light_scale = frac;
        if frac < 0.3333 {
            luminar_stage = 3;
        } else {
            luminar_stage = 2;
            if !(frac < 0.6667) {
                luminar_stage = 1;
            }
        }
        luminar_grab_cooldown -= reported_frametime;
        if luminar_forced_stage != 0 {
            luminar_stage = luminar_forced_stage;
        }
        if lfh(luminar_grabbed_handle).is_null() {
            if lfh(luminar_thrown_handle).is_null() && !t.is_null() && luminar_stage == 2 {
                let s = submode(self_);
                if s != AIS_LUMINAR_GRAB_APPROACH && s != AIS_LUMINAR_GRAB {
                    rs_late_bosses_luminar_try_start_grab(self_, t);
                    luminar_grab_cooldown = 30.0;
                    return;
                }
            } else if luminar_stage == 3 && timer_elapsed(addr_of_mut!(luminar_teleport_timer)) && rs_late_bosses_luminar_teleport_out(self_) {
                return;
            }
            if timer_elapsed(addr_of_mut!(luminar_beam_timer)) && !t.is_null() && rs_late_bosses_luminar_beam_start(self_, t) {
                return;
            }
        } else if lfh(luminar_thrown_handle).is_null()
            && (luminar_stage != 2 || ch_hp(owner(self_)) <= luminar_grab_release_health || luminar_grab_cooldown < 0.0)
        {
            rs_late_bosses_luminar_start_release(self_);
            return;
        }
        let o = owner(self_);
        if ch_hp(o) <= 0.0 && game_flags & GF_CUTSCENE != 0 && !hidden(o) {
            go_idle(self_);
            *ch_flags(owner(self_)) |= CF_HIDDEN;
        }
    }

    /// 0x4c95d0. boss_ai_idle_dispatch case 0x51.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_idle(self_: *mut ai_state) {
        count(C_LUM_AI_IDLE);
        if !mp_is_client() {
            rs_late_bosses_luminar_ai_select_action(self_, null_mut());
        }
    }

    /// 0x4c95f0. The sub-modes; melee and the approach tell the frame whether to choose afterwards.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_frame(self_: *mut ai_state) {
        count(C_LUM_AI_FRAME);
        let mut choose = true;
        let mut t = lfh(fld!(self_, AI_TARGET, i32));
        if !t.is_null() && hidden(t) {
            t = null_mut();
        }
        match submode(self_) {
            AIS_CLOSE_COMBAT => {
                if luminar_stage != 3 {
                    timer_set(addr_of_mut!(luminar_beam_timer), 6000);
                }
                fld!(self_, AI_ATTACK_RANGE, f32) = fld!(ch_info(owner(self_)), CI_ATTACK_RADIUS, f32);
                choose = rs_late_bosses_luminar_ai_melee(self_, t);
            }
            AIS_GET_CLOSE => {
                if lfh(luminar_grabbed_handle).is_null() && luminar_stage != 3 {
                    if !t.is_null() {
                        let o = owner(self_);
                        let d = rs_late_bosses_cb_distance(ch_pos(o), ch_pos(t));
                        let off = d - rs_late_bosses_cb_distance_between_edges(owner(self_), t, false, -1);
                        fld!(self_, AI_ATTACK_RANGE, f32) = luminar_melee_reach - off;
                    }
                    rs_late_bosses_cb_ai_combat_close_in(self_, t);
                } else if !t.is_null() && !(rs_late_bosses_cb_distance_between_edges(owner(self_), t, true, -1) > fld!(self_, AI_ATTACK_RANGE, f32)) {
                    set_mode(self_, fld!(self_, AI_MODE, i32), AIS_CLOSE_COMBAT);
                }
            }
            AIS_LUMINAR_GRAB_APPROACH => choose = rs_late_bosses_luminar_ai_grab_approach(self_, t),
            AIS_LUMINAR_GRAB => {
                rs_late_bosses_luminar_ai_grab(self_, t);
                choose = false;
            }
            AIS_LUMINAR_RELEASE => {
                rs_late_bosses_luminar_ai_release(self_);
                choose = false;
            }
            AIS_LUMINAR_TELEPORT => {
                rs_late_bosses_luminar_teleport_in(self_);
                choose = false;
            }
            AIS_LUMINAR_ARRIVE => {
                rs_late_bosses_luminar_ai_beam_move_end(self_);
                choose = false;
            }
            AIS_LUMINAR_BEAM => {
                rs_late_bosses_luminar_beam_hit(self_, t);
                choose = false;
            }
            _ => {}
        }
        if !mp_is_client() && choose {
            rs_late_bosses_luminar_ai_select_action(self_, t);
        }
    }

    /// 0x4c97b0. Carrying: 0x88; else 0x84 inside the melee reach, 0x85 not more than 0.5 inside it, 0x83 at the bite
    /// tag; one of them at random.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_choose_melee_move(self_: *mut ai_state, t: *mut Character) -> i32 {
        count(C_LUM_CHOOSE_MELEE_MOVE);
        // moves[0] is never written when the distance is NaN (no move listed): 0 here, the event counted (the C++
        // reads its stack there).
        let mut moves = [0i32; 3];
        let mut n: i32 = 0;
        if !lfh(luminar_grabbed_handle).is_null() {
            return 0x88;
        }
        let d = rs_late_bosses_cb_distance(ch_pos(owner(self_)), ch_pos(t)) - luminar_melee_reach;
        if d < 0.0 {
            moves[0] = 0x84;
            n = 1;
        }
        if d > -0.5 {
            moves[n as usize] = 0x85;
            n += 1;
        }
        let v = sub3(sub3(*ch_pos(t), *ch_pos(owner(self_))), luminar_bite_tag_pos);
        if maths::at_bite(v.x, v.z) {
            moves[n as usize] = 0x83;
            n += 1;
        }
        if n == 0 {
            count(EV_MELEE_NO_MOVE);
        }
        let i = maths::pick(frand(), n);
        *moves.as_ptr().offset(i as isize)
    }

    /// 0x4c98a0. Sub-mode AIS_CLOSE_COMBAT: out of reach back to closing in; facing, the combat update with the chosen
    /// move (its result returned), both attack slots and the guards.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_melee(self_: *mut ai_state, t: *mut Character) -> bool {
        count(C_LUM_AI_MELEE);
        if t.is_null() {
            go_idle(self_);
            return true;
        }
        let edge = rs_late_bosses_cb_distance_between_edges(owner(self_), t, true, -1);
        if maths::out_of_reach(edge, fld!(ch_info(owner(self_)), CI_ATTACK_RADIUS, f32)) {
            set_mode(self_, AI_STATE_COMBAT, AIS_GET_CLOSE);
            return false;
        }
        if !rs_late_bosses_cb_ai_combat_face_target(self_, t) {
            return true;
        }
        ai_move_flags |= 4;
        let mv = rs_late_bosses_luminar_choose_melee_move(self_, t);
        let result = rs_late_bosses_cb_combat_update(owner(self_), mv);
        if !rs_late_bosses_cb_get_current_move(owner(self_)).is_null() {
            let mut progress: f32 = 0.0;
            rs_late_bosses_cb_move_playing(owner(self_), fld!(owner(self_), CH_CUR_ANIM, i32), &mut progress);
        }
        rs_late_bosses_cb_ai_claim_attack_slot(ch_ai(t), t, owner(self_), 0, -1);
        rs_late_bosses_cb_ai_claim_attack_slot(self_, owner(self_), t, 0, -1);
        rs_late_bosses_cb_ai_alert_guards(ch_ai(t), owner(self_));
        result
    }

    /// 0x4c9990. Only party-type targets (with game flag 8: any but species 4 and Character flag 0x100).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_try_start_grab(self_: *mut ai_state, t: *mut Character) -> bool {
        count(C_LUM_TRY_START_GRAB);
        if t.is_null() {
            return false;
        }
        if game_flags & 0x8 == 0 {
            if fld!(t, CH_TYPE, i32) != 7 {
                return false;
            }
        } else {
            if fld!(ch_info(t), CI_SPECIES, i32) == 4 {
                return false;
            }
            if *ch_flags(t) & 0x100 != 0 {
                return false;
            }
        }
        rs_late_bosses_cb_ai_path_free(fld!(self_, AI_PATH, *mut u8));
        fld!(self_, AI_PATH, *mut u8) = null_mut();
        set_mode(self_, AI_STATE_COMBAT, AIS_LUMINAR_GRAB_APPROACH);
        fld!(self_, AI_PRIORITY, i32) = 99999;
        if mp_is_host() {
            rs_late_bosses_cb_mp_send_swi_boss(owner(self_), AI_STATE_COMBAT, AIS_LUMINAR_GRAB_APPROACH);
        }
        true
    }

    /// 0x4c9a40. Sub-mode AIS_LUMINAR_GRAB_APPROACH.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_grab_approach(self_: *mut ai_state, t: *mut Character) -> bool {
        count(C_LUM_GRAB_APPROACH);
        if t.is_null() {
            go_idle(self_);
            return true;
        }
        let r = rs_late_bosses_cb_ai_chase_target(self_, t, luminar_pickup_reach);
        if r < 0 {
            go_idle(self_);
            return true;
        }
        if r == 0 {
            return true;
        }
        rs_late_bosses_cb_ai_offset_point_sideways(self_, ch_pos(t), addr_of_mut!(luminar_pickup_tag_pos));
        if !rs_late_bosses_cb_ai_turn_towards(self_, (self_ as *mut u8).add(AI_TRAVEL_DEST) as *mut vector3, false)
            && rs_late_bosses_cb_get_current_move(owner(self_)).is_null()
        {
            let m = rs_late_bosses_cb_find_move(owner(self_), 0, 0x86);
            luminar_move_anim = rs_late_bosses_cb_play_move(owner(self_), move_as_int(m), 1.0, false, false, false);
            set_mode(self_, AI_STATE_COMBAT, AIS_LUMINAR_GRAB);
            fld!(self_, AI_PRIORITY, i32) = 99999;
            ai_move_flags |= 4;
        }
        false
    }

    /// 0x4c9b00. Sub-mode AIS_LUMINAR_GRAB: at trigger 7 the target takes 96 HP and is carried.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_grab(self_: *mut ai_state, t: *mut Character) {
        count(C_LUM_AI_GRAB);
        ai_move_flags |= 4;
        if rs_late_bosses_cb_move_finished(owner(self_), luminar_move_anim) {
            go_idle(self_);
            return;
        }
        if rs_late_bosses_cb_move_trigger_fired(owner(self_), 7, false) == 0 || t.is_null() {
            return;
        }
        rs_late_bosses_cb_add_hp(t, -96.0, ch_handle(owner(self_)), 1, false);
        let m = rs_late_bosses_cb_charinfo_find_move(ch_info(t), 0xe, 0x8c, true);
        if m.is_null() {
            return;
        }
        let anim = fld!(m, MV_ANIM, i32);
        if anim == -1 {
            return;
        }
        rs_late_bosses_cb_clear_state_anims(ch_instance(t));
        rs_late_bosses_cb_set_state_weight(ch_instance(t), anim, 1.0);
        luminar_grabbed_handle = ch_handle(t);
        luminar_grab_release_health = ch_hp(owner(self_)) - 250.0;
        rs_late_bosses_cb_set_flag_2_4(t, -1);
        *ch_flags(t) |= CF_LUMINAR_HELD;
        let m = rs_late_bosses_cb_charinfo_find_move(ch_info(owner(self_)), 0xe, 0x8d, true);
        fld!(owner(self_), CH_ANIM_READY, i32) = fld!(m, MV_ANIM, i32);
        fld!(owner(self_), CH_ANIM_READY_HURT, i32) = fld!(m, MV_ANIM, i32);
        rs_late_bosses_cb_update_locomotion_anim(owner(self_));
    }

    /// 0x4c9c40. The release move and sub-mode AIS_LUMINAR_RELEASE.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_start_release(self_: *mut ai_state) {
        count(C_LUM_START_RELEASE);
        let m = rs_late_bosses_cb_find_move(owner(self_), 0, 0x87);
        luminar_move_anim = rs_late_bosses_cb_play_move(owner(self_), move_as_int(m), 1.0, true, false, false);
        set_mode(self_, AI_STATE_COMBAT, AIS_LUMINAR_RELEASE);
        fld!(self_, AI_PRIORITY, i32) = 99999;
        ai_move_flags |= 4;
        if mp_is_host() {
            rs_late_bosses_cb_mp_send_obj_update(owner(self_), 0);
            rs_late_bosses_cb_mp_send_swi_boss(owner(self_), AI_STATE_COMBAT, AIS_LUMINAR_RELEASE);
        }
    }

    /// 0x4c9cd0. Sub-mode AIS_LUMINAR_RELEASE: at trigger 8 the carried character is thrown.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_release(self_: *mut ai_state) {
        count(C_LUM_AI_RELEASE);
        ai_move_flags |= 4;
        if rs_late_bosses_cb_move_finished(owner(self_), luminar_move_anim) {
            go_idle(self_);
            return;
        }
        if rs_late_bosses_cb_move_trigger_fired(owner(self_), 8, false) == 0 {
            return;
        }
        luminar_thrown_handle = luminar_grabbed_handle;
        luminar_grabbed_handle = -1;
        timer_set(addr_of_mut!(luminar_release_timer), 10000);
        let m = rs_late_bosses_cb_charinfo_find_move(ch_info(owner(self_)), 0xe, 0x93, true);
        fld!(owner(self_), CH_ANIM_READY, i32) = fld!(m, MV_ANIM, i32);
        fld!(owner(self_), CH_ANIM_READY_HURT, i32) = fld!(m, MV_ANIM, i32);
        rs_late_bosses_cb_update_locomotion_anim(owner(self_));
        let h = lfh(luminar_thrown_handle);
        if h == cur_character {
            rs_late_bosses_cb_camera_set_target(h);
        }
    }

    /// 0x4c9da0. Five tries: a navigable point 14 from a random party-type entity (FIXED_BUILD G253: not dead or
    /// dying); then the vanish move and sub-mode AIS_LUMINAR_TELEPORT.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_teleport_out(self_: *mut ai_state) -> bool {
        count(C_LUM_TELEPORT_OUT);
        let mut list: [*mut Character; 8] = [null_mut(); 8];
        let mut n: i32 = 0;
        let head = living_list_head();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if (fld!(c, CH_TYPE, i32) == 7 || game_flags & 0x8 != 0) && *ch_flags(c) & (CF_DEAD | CF_HIDDEN) == 0 {
                list[n as usize] = c;
                n += 1;
                if n >= 8 {
                    break;
                }
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        let mut ok = false;
        let mut busy = false;
        let mut t: *mut Character = null_mut();
        let mut d = vector3::default();
        if n != 0 {
            if !rs_late_bosses_cb_get_current_move(owner(self_)).is_null() {
                busy = true;
            } else {
                let mut tries = 4;
                loop {
                    let mut i;
                    loop {
                        i = rand() & 7;
                        if i < n {
                            break;
                        }
                    }
                    t = list[i as usize];
                    let z = frand() - 0.5;
                    d.x = frand() - 0.5;
                    d.y = 0.0;
                    d.z = z;
                    if rs_late_bosses_cb_v3_normalize_length(&mut d) != 0.0 {
                        d.x *= 14.0;
                        d.y *= 14.0;
                        d.z *= 14.0;
                        let tp = *ch_pos(t);
                        d.x += tp.x;
                        d.y += tp.y;
                        d.z += tp.z;
                        if rs_late_bosses_cb_pf_point_is_navigable(&d, fld!(ch_info(t), CI_SIZE, i32), fld!(t, CH_LAYER, i32)) {
                            ok = true;
                            break;
                        }
                    }
                    let more = tries != 0;
                    tries -= 1;
                    if !more {
                        break;
                    }
                }
            }
        }
        if !ok {
            if !busy {
                timer_set(addr_of_mut!(luminar_teleport_timer), 500);
            }
            return false;
        }
        luminar_teleport_dest = d;
        luminar_teleport_dir = sub3(*ch_pos(t), d);
        let m = rs_late_bosses_cb_find_move(owner(self_), 8, 0x8a);
        luminar_move_anim = rs_late_bosses_cb_play_move(owner(self_), move_as_int(m), 1.0, false, false, false);
        rs_late_bosses_cb_fx_attach_to_character(cstr!("LuminarTeleportOut.vfx"), ch_handle(owner(self_)), -1, -1, false, false);
        set_mode(self_, AI_STATE_COMBAT, AIS_LUMINAR_TELEPORT);
        fld!(self_, AI_PRIORITY, i32) = 99999;
        fld!(self_, AI_TARGET, i32) = ch_handle(t);
        timer_set(addr_of_mut!(luminar_teleport_timer), 20000);
        rs_late_bosses_cb_set_6ac(owner(self_), 0.0);
        ai_move_flags |= 4;
        if mp_is_host() {
            rs_late_bosses_cb_mp_send_swi_boss(owner(self_), AI_STATE_COMBAT, AIS_LUMINAR_TELEPORT);
        }
        true
    }

    /// 0x4ca000. Sub-mode AIS_LUMINAR_TELEPORT: at the end of the vanish move the boss appears at the destination;
    /// until then the tint and alpha fade from frame 73.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_teleport_in(self_: *mut ai_state) {
        count(C_LUM_TELEPORT_IN);
        ai_move_flags |= 4;
        if rs_late_bosses_cb_move_finished(owner(self_), luminar_move_anim) {
            let o = owner(self_);
            *ch_pos(o) = luminar_teleport_dest;
            *ch_flags(owner(self_)) &= !CF_ON_GROUND;
            rs_late_bosses_cb_find_ground(owner(self_));
            rs_late_bosses_cb_set_from_forward(ch_orient(owner(self_)), addr_of_mut!(luminar_teleport_dir));
            fld!(owner(self_), CH_OBJ_FLAGS, u32) |= 1;
            fld!(ch_instance(owner(self_)), INST_UNKB4, u8) = 0xff;
            let m = rs_late_bosses_cb_find_move(owner(self_), 8, 0x8b);
            luminar_move_anim = rs_late_bosses_cb_play_move(owner(self_), move_as_int(m), 1.0, false, false, false);
            rs_late_bosses_cb_fx_attach_to_character(cstr!("LuminarTeleportIn.vfx"), ch_handle(owner(self_)), -1, -1, false, false);
            set_mode(self_, AI_STATE_COMBAT, AIS_LUMINAR_ARRIVE);
            fld!(self_, AI_PRIORITY, i32) = 99999;
            return;
        }
        rs_late_bosses_cb_move_trigger_fired(owner(self_), 6, false);
        let o = owner(self_);
        let t = rs_late_bosses_cb_get_anim_elapsed(ch_instance(o), fld!(fld!(o, CH_CUR_MOVE, *mut u8), MV_ANIM, i32));
        if t < 73.0 {
            return;
        }
        let o = owner(self_);
        levelrender_fx_char = o;
        let k = maths::tint(t);
        levelrender_fx_char_tint_b = k;
        levelrender_fx_char_tint_g = k;
        levelrender_fx_char_tint_r = k;
        fld!(ch_instance(o), INST_UNKB4, u8) = maths::alpha(t);
    }

    /// 0x4ca1d0. Sub-mode AIS_LUMINAR_ARRIVE: after the arrival move, stage 3 beams at once at a visible target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_ai_beam_move_end(self_: *mut ai_state) {
        count(C_LUM_BEAM_MOVE_END);
        ai_move_flags |= 4;
        if !rs_late_bosses_cb_move_finished(owner(self_), luminar_move_anim) {
            return;
        }
        if luminar_stage == 3 {
            let t = lfh(fld!(self_, AI_TARGET, i32));
            if !t.is_null() && !hidden(t) && rs_late_bosses_luminar_beam_start(self_, t) {
                return;
            }
        }
        go_idle(self_);
    }

    /// 0x4ca230. Range 5-20 (a multiplayer client skips the test); the beam move and its source effect.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_beam_start(self_: *mut ai_state, t: *mut Character) -> bool {
        count(C_LUM_BEAM_START);
        let d2 = rs_late_bosses_cb_distance_squared(ch_pos(owner(self_)), ch_pos(t));
        if !mp_is_client() && (d2 < 25.0 || d2 > 400.0) {
            return false;
        }
        let m = rs_late_bosses_cb_find_move(owner(self_), 0, 0x89);
        if mp_is_client() {
            luminar_move_anim = rs_late_bosses_cb_play_move(owner(self_), move_as_int(m), 1.0, true, false, false);
        } else {
            luminar_move_anim = rs_late_bosses_cb_play_move(owner(self_), move_as_int(m), 1.0, false, false, false);
        }
        if ((*ch_pos(owner(self_))).y - (*ch_pos(t)).y).abs() > 2.0 {
            rs_late_bosses_cb_fx_attach_to_character(cstr!("spell-lbolt-source.vfx"), ch_handle(owner(self_)), -1, -1, false, false);
            luminar_beam_fx_variant = 1;
        } else {
            rs_late_bosses_cb_fx_attach_to_character(cstr!("LuminarBeam-source.vfx"), ch_handle(owner(self_)), -1, -1, false, false);
            luminar_beam_fx_variant = 0;
        }
        set_mode(self_, AI_STATE_COMBAT, AIS_LUMINAR_BEAM);
        fld!(self_, AI_PRIORITY, i32) = 99999;
        rs_late_bosses_cb_timer_reset(addr_of_mut!(luminar_beam_timer));
        luminar_beam_hit_done = 0;
        rs_late_bosses_cb_set_6ac(owner(self_), 0.0);
        ai_move_flags |= 4;
        if mp_is_host() {
            rs_late_bosses_cb_mp_send_swi_boss(owner(self_), AI_STATE_COMBAT, AIS_LUMINAR_BEAM);
        }
        true
    }

    /// 0x4ca3a0. Sub-mode AIS_LUMINAR_BEAM: the boss turns to a point 1.05 to the side of the target; trigger 7 hits
    /// once for 125 HP (FIXED_BUILD C250: not through a NULL target).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_beam_hit(self_: *mut ai_state, t: *mut Character) {
        count(C_LUM_BEAM_HIT);
        ai_move_flags |= 4;
        if !t.is_null() && luminar_beam_hit_done == 0 {
            let mut d = sub3(*ch_pos(t), *ch_pos(owner(self_)));
            rs_late_bosses_cb_v3_normalize(&mut d);
            let side = scale3(vector3 { x: -d.z, y: 0.0, z: d.x }, 1.05);
            let dest = (self_ as *mut u8).add(AI_TRAVEL_DEST) as *mut vector3;
            *dest = add3(side, *ch_pos(t));
            rs_late_bosses_cb_ai_turn_towards(self_, dest, false);
        }
        if rs_late_bosses_cb_move_finished(owner(self_), luminar_move_anim) {
            luminar_beam_hit_done = 0;
            if luminar_stage == 3 {
                timer_set(addr_of_mut!(luminar_beam_timer), 20000);
                go_idle(self_);
            }
            go_idle(self_);
            return;
        }
        if rs_late_bosses_cb_move_trigger_fired(owner(self_), 11, false) != 0 {
            rs_late_bosses_cb_ca_noop_2arg(ch_instance(owner(self_)), luminar_beam_bm, 0x3fe66666);
        }
        if rs_late_bosses_cb_move_trigger_fired(owner(self_), 7, false) == 0 {
            return;
        }
        luminar_beam_hit_done = 1;
        if t.is_null() || !rs_late_bosses_cb_add_hp(t, -125.0, ch_handle(owner(self_)), 1, false) {
            return;
        }
        rs_late_bosses_cb_combat_play_flinch(t, 2);
        if luminar_beam_fx_variant != 0 {
            rs_late_bosses_cb_fx_attach_to_character(cstr!("spell-lbolt-target.vfx"), ch_handle(t), -1, -1, false, false);
        } else {
            let mut m = matrix::default();
            let f = (*ch_orient(owner(self_))).fvec;
            let back = vector3 { x: -f.x, y: -f.y, z: -f.z };
            rs_late_bosses_cb_set_from_forward_up(&mut m, &back, &(*ch_orient(owner(self_))).uvec);
            rs_late_bosses_cb_fx_add_effect(cstr!("LuminarBeam-target.vfx"), ch_pos(t), &m, true);
        }
    }

    /// 0x4ca5a0. Hold while a move plays or the attack timer runs.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_hold_attack(boss: *mut Character, _target: *mut Character) -> bool {
        count(C_LUM_HOLD_ATTACK);
        if !rs_late_bosses_cb_get_current_move(boss).is_null() {
            return true;
        }
        !timer_elapsed(addr_of_mut!(luminar_attack_timer))
    }

    /// 0x4ca5c0. At most one switch every 5 s.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_can_switch_target() -> bool {
        count(C_LUM_CAN_SWITCH_TARGET);
        if timer_elapsed(addr_of_mut!(luminar_retarget_timer)) {
            timer_set(addr_of_mut!(luminar_retarget_timer), 5000);
            return true;
        }
        false
    }

    /// 0x4ca5f0. The next attack waits at least the rest of the current move + 100 ms.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_luminar_delay_next_attack(c: *mut Character) {
        count(C_LUM_DELAY_NEXT_ATTACK);
        let mut ms: i32 = 0;
        let mut t: f32 = 0.0;
        if !rs_late_bosses_cb_get_current_move(c).is_null() && rs_late_bosses_cb_move_playing(c, fld!(c, CH_CUR_ANIM, i32), &mut t) {
            ms = maths::ms(t);
        }
        ms = ms.wrapping_add(100);
        let mut left = rs_late_bosses_cb_timer_remaining(addr_of_mut!(luminar_attack_timer));
        if left <= ms {
            left = ms;
        }
        timer_set(addr_of_mut!(luminar_attack_timer), left);
    }

    /// 0x4ca650. The owner's position after the given seconds at its forward speed, moved onto the navigation mesh
    /// when it leaves it.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_predict_owner_position(self_: *mut ai_state, out: *mut vector3, seconds: f32) {
        count(C_PREDICT_OWNER_POSITION);
        let s = rs_late_bosses_cb_get_698(owner(self_)) * seconds;
        let o = owner(self_);
        *out = add3(scale3((*ch_orient(o)).fvec, s), *ch_pos(o));
        let o = owner(self_);
        if !rs_late_bosses_cb_pf_point_is_navigable(out, fld!(ch_info(o), CI_SIZE, i32), fld!(o, CH_LAYER, i32)) {
            let o = owner(self_);
            rs_late_bosses_cb_pf_find_nearest_navigable_point(out, fld!(ch_info(o), CI_SIZE, i32), fld!(o, CH_LAYER, i32));
        }
    }

    // =================================================================================================================
    // Titus (game/unnamed_titus_0x4c20e0.cpp)
    // =================================================================================================================

    /// 0x4c2180.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_cmd_titus_stage() {
        count(C_CMD_TITUS_STAGE);
        rs_late_bosses_cb_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 {
            if command_argument_int >= 0 && command_argument_int <= 3 {
                (*ty()).forced_stage = command_argument_int;
            } else {
                rs_late_bosses_cb_print_to_console(cstr!("Invalid stage for titus rider\n"), 0);
            }
        }
    }

    /// 0x4c21f0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_cmd_titus_combat() {
        count(C_CMD_TITUS_COMBAT);
        (*ty()).combat_enabled = 1;
        rs_late_bosses_cb_print_to_console(cstr!("Setting titus' ai state to combat\n"), 0);
    }

    /// 0x4c2210. boss_target_filter_dispatch case 0xc1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_filter_target(t: *mut boss_target) {
        count(C_TITUS_FILTER_TARGET);
        if (*t).dist < 10.0 {
            (*t).flags |= 1;
        }
        let stage = (*ty()).stage;
        if stage == 2 || stage == 3 {
            if rs_late_bosses_cb_ai_is_mode(ch_ai((*t).character), AI_STATE_DISABLED, 0x2c)
                || rs_late_bosses_cb_ai_is_mode(ch_ai((*t).character), AI_STATE_DISABLED, 0x2d)
            {
                (*t).flags |= 2;
            } else {
                (*t).flags |= 4;
            }
            if (*ty()).stage == 3 && !rs_late_bosses_cb_has_status((*t).character, STATUS_PARALYZE) {
                (*t).flags |= 8;
            }
        }
    }

    /// 0x4c22a0. Any candidate nearer than range.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_target_list_any_within(list: *mut boss_target, n: i32, range: f32) -> bool {
        count(C_TITUS_ANY_WITHIN);
        let mut i = 0;
        while i < n {
            let e = list.offset(i as isize);
            if !(*e).character.is_null() && (*e).dist < range {
                return true;
            }
            i += 1;
        }
        false
    }

    /// 0x4c22e0. While move 11 or 23 plays a move with id 5 past its trigger 1, the boss does not turn.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_update_turn_lock(c: *mut Character) {
        count(C_TITUS_UPDATE_TURN_LOCK);
        let cur = (*ty()).current_move;
        let cm = fld!(c, CH_CUR_MOVE, *mut u8);
        if (cur == titus_move_11 || cur == titus_move_23) && !cm.is_null() && fld!(cm, MV_ID, i32) == 5
            && rs_late_bosses_cb_move_trigger_time_left(c, 1) < 0.0001
        {
            (*ty()).turn_lock = 1;
        } else {
            (*ty()).turn_lock = 0;
        }
    }

    /// 0x4c2330. Stage 2 entry.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_reset_attack_timers(_c: *mut Character) {
        count(C_TITUS_RESET_ATTACK_TIMERS);
        timer_set(addr_of_mut!((*ty()).attack_timer), 10000);
        timer_set(addr_of_mut!((*ty()).move10_timer), 20000);
        rs_late_bosses_cb_timer_invalidate(addr_of_mut!((*ty()).move13_timer));
    }

    /// 0x4c2360. Stage 3 entry.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_reset_stage_timers(_c: *mut Character) {
        count(C_TITUS_RESET_STAGE_TIMERS);
        timer_set(addr_of_mut!((*ty()).stage_timer_a), 0);
        timer_set(addr_of_mut!((*ty()).stage_timer_b), 25000);
    }

    /// Folded (0x4f13e0): stage 1 entry.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_stage1_reset(_c: *mut Character) {
        count(C_TITUS_STAGE1_RESET);
    }

    /// Folded (0x4f13e0): boss_ai_unload case 0xc1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_unload() {
        count(C_TITUS_UNLOAD);
    }

    /// 0x4c2380. The offense points packed, the table "titus_boss.tbl", the eruption move.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_boss_load(self_: *mut ai_state) {
        count(C_TITUS_BOSS_LOAD);
        let b = ty();
        (*b).stage = 1;
        (*b).forced_stage = 0;
        rs_late_bosses_titus_stage1_reset(owner(self_));
        (*b).target_handle = -1;
        for i in 0..BOSS_MAX_THREATS {
            (*b).threat[i].handle = -1;
        }
        (*b).num_offense_points = 0;
        for i in 0..10 {
            let tag = rs_late_bosses_cb_find_mesh_tag(owner(self_), rs_late_bosses_cb_offense_point_name(i));
            if tag != -1 {
                let k = (*b).num_offense_points;
                (*(addr_of_mut!((*b).offense_points) as *mut boss_offense_point).offset(k as isize)).tag = tag;
                (*b).num_offense_points = k + 1;
            }
        }
        rs_late_bosses_cb_boss_ai_parse_table(cstr!("titus_boss.tbl"), 3, addr_of_mut!((*b).moves) as *mut [boss_attack; 10],
                                             (*b).num_offense_points);
        rs_late_bosses_titus_init_move_tables();
        (*b).rock_erupt_move = rs_late_bosses_cb_find_move(owner(self_), 9, 1);
    }

    unsafe fn titus_move(s: usize, i: usize) -> *mut boss_attack {
        addr_of_mut!((*ty()).moves[s][i])
    }

    /// 0x4c2450. In the binary's store order.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_init_move_tables() {
        count(C_TITUS_INIT_MOVE_TABLES);
        titus_move_0 = titus_move(0, 0);
        titus_move_1 = titus_move(0, 1);
        titus_move_2 = titus_move(0, 2);
        titus_move_10 = titus_move(1, 0);
        titus_move_11 = titus_move(1, 1);
        titus_move_12 = titus_move(1, 2);
        titus_move_13 = titus_move(1, 3);
        titus_move_20 = titus_move(2, 0);
        titus_move_21 = titus_move(2, 1);
        titus_move_22 = titus_move(2, 2);
        titus_move_23 = titus_move(2, 3);
    }

    /// Stage 1, 2, 3 entries of titus_check_stage.
    unsafe fn titus_enter_stage(self_: *mut ai_state, stage: i32) {
        match stage {
            3 => rs_late_bosses_titus_reset_stage_timers(owner(self_)),
            2 => rs_late_bosses_titus_reset_attack_timers(owner(self_)),
            _ => rs_late_bosses_titus_stage1_reset(owner(self_)),
        }
        (*ty()).stage = stage;
    }

    /// 0x4c24c0. HP below 30 % is stage 3, below 66 % stage 2; the forced stage overrides. At HP <= 0 in a cutscene,
    /// idle and CF_HIDDEN.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_check_stage(self_: *mut ai_state) {
        count(C_TITUS_CHECK_STAGE);
        let b = ty();
        if (*b).forced_stage != 0 {
            if (*b).stage != (*b).forced_stage {
                match (*b).forced_stage {
                    3 => titus_enter_stage(self_, 3),
                    2 => titus_enter_stage(self_, 2),
                    1 => titus_enter_stage(self_, 1),
                    _ => (*b).forced_stage = 0,
                }
            }
        } else {
            let o = owner(self_);
            let frac = ch_hp(o) / rs_late_bosses_cb_get_max_stat(o, 0) as f32;
            if frac < 0.3 {
                if (*b).stage != 3 {
                    titus_enter_stage(self_, 3);
                }
            } else if frac < 0.66 {
                if (*b).stage != 2 {
                    titus_enter_stage(self_, 2);
                }
            } else if (*b).stage != 1 {
                titus_enter_stage(self_, 1);
            }
        }
        let o = owner(self_);
        if ch_hp(o) <= 0.0 && game_flags & GF_CUTSCENE != 0 && !hidden(o) {
            go_idle(self_);
            *ch_flags(owner(self_)) |= CF_HIDDEN;
        }
    }

    /// 0x4c2610.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_end_attack(c: *mut Character) {
        count(C_TITUS_END_ATTACK);
        (*ty()).current_move = null_mut();
        go_idle(ch_ai(c));
    }

    /// 0x4c2630. The choice, then the sub-modes; the eruption (move 21) goes on without a target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_ai_frame(self_: *mut ai_state) {
        count(C_TITUS_AI_FRAME);
        let b = ty();
        let result = rs_late_bosses_titus_ai_select_action(self_);
        match result {
            0 => {
                rs_late_bosses_titus_end_attack(owner(self_));
                go_idle(self_);
                return;
            }
            1 => {
                if (*b).pending_mode == AIS_TITUS_ROCK_ERUPT {
                    rs_late_bosses_cb_timer_invalidate((self_ as *mut u8).add(AI_DISABLE_TIMER) as *mut GameTimer);
                    set_mode(self_, AI_STATE_COMBAT, AIS_TITUS_ROCK_ERUPT);
                }
            }
            _ => {}
        }
        let mut target = lfh((*b).target_handle);
        fld!(ch_combat(owner(self_)), CB_TARGET, i32) = (*b).target_handle;
        if !target.is_null() && hidden(target) {
            target = null_mut();
        }
        if target.is_null() && (*b).current_move != titus_move_21 {
            go_idle(self_);
            return;
        }
        if result == 3 {
            rs_late_bosses_cb_ai_combat_approach(self_, target);
        }
        rs_late_bosses_titus_update_turn_lock(owner(self_));
        match submode(self_) {
            -1 => {}
            AIS_CLOSE_COMBAT => rs_late_bosses_cb_ai_combat_melee_attack(self_, target),
            AIS_GET_CLOSE | AIS_GET_FAR => rs_late_bosses_cb_ai_combat_close_in(self_, target),
            AIS_TITUS_ROCK_ERUPT => rs_late_bosses_titus_ai_rock_erupt(self_),
            AIS_TITUS_ERUPT_NEXT => rs_late_bosses_titus_start_rock_erupt(self_),
            AIS_TITUS_ERUPT_WAIT => rs_late_bosses_titus_ai_wait_rock_erupt_fx(self_),
            _ => {}
        }
    }

    /// The retarget code of each stage block: a fresh pick (mask 0) or, when the move timed out, a pick of another
    /// target (mask 0x80000000). None: the pick failed (return 0); Some(handle).
    unsafe fn titus_retarget(list: *mut boss_target, n: i32, fresh: bool, retarget: bool, handle: i32) -> Option<i32> {
        let b = ty();
        let table = addr_of_mut!((*b).threat) as *mut boss_threat;
        if fresh {
            let h = rs_late_bosses_cb_boss_target_list_pick(list, n, table, handle, false, 0);
            if h == -1 {
                return None;
            }
            (*b).target_handle = h;
            rs_late_bosses_titus_set_attack_timer(20000, 30000);
            Some(h)
        } else if retarget {
            let h = rs_late_bosses_cb_boss_target_list_pick(list, n, table, handle, false, 0x80000000);
            if h == -1 {
                return None;
            }
            (*b).target_handle = h;
            rs_late_bosses_titus_set_attack_timer(20000, 30000);
            Some(h)
        } else {
            Some(handle)
        }
    }

    /// 0x4c2790. Stage 1: moves 0 / 1 / 2 (0.4 / 0.4 / 0.2). Stage 2: move 10, then move 11 at a standing target or 12 /
    /// 13 at a disabled one; the move 10 / 13 timers alternate. Stage 3: move 20 every 50 s, the eruption (move 21)
    /// every 50 s when a candidate is within 5, else 22 / 23 (0.4 / 0.6). 0 no target, 1 the eruption, 3 a new move,
    /// 5 keep the current one.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_ai_select_action(self_: *mut ai_state) -> i32 {
        count(C_TITUS_SELECT_ACTION);
        let b = ty();
        // `boss_target list[5]` in the C++ against a builder that writes up to six: six here, the event counted.
        let mut list: [boss_target; 6] = [boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0 }; 6];
        let mut weights = [0f32; 3];
        let mut target = lfh((*b).target_handle);
        if !target.is_null() && *ch_flags(target) & (CF_HIDDEN | CF_DEAD) != 0 {
            target = null_mut();
        }
        if (*b).current_move == titus_move_21 {
            return 5;
        }
        let moving = !rs_late_bosses_cb_get_current_move(owner(self_)).is_null();
        let mut busy = rs_late_bosses_cb_combat_is_busy(owner(self_));
        if !moving && busy {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = COMBAT_IDLE;
            busy = false;
        }
        if target.is_null() {
            (*b).flags = 0;
            (*b).current_move = null_mut();
        }
        if busy {
            return if (*b).current_move.is_null() { 0 } else { 5 };
        }
        let mut retarget = false;
        if !(*b).current_move.is_null()
            && rs_late_bosses_cb_timer_elapsed_ms(addr_of_mut!((*b).action_timer)) > 8000
            && submode(self_) != AIS_CLOSE_COMBAT
        {
            retarget = true;
            (*b).current_move = null_mut();
        }
        if !(*b).current_move.is_null() {
            return 5;
        }
        let mut timer_up = timer_elapsed(addr_of_mut!((*b).attack_timer));
        rs_late_bosses_titus_update_offense_points(owner(self_));
        let n = rs_late_bosses_cb_boss_target_list_build(owner(self_), list.as_mut_ptr(), addr_of_mut!((*b).threat) as *mut boss_threat);
        if n > 5 {
            count(EV_TITUS_LIST);
        }
        let lp = list.as_mut_ptr();
        let table = addr_of_mut!((*b).threat) as *mut boss_threat;
        match (*b).stage {
            1 => {
                let fresh = timer_up || target.is_null();
                if titus_retarget(lp, n, fresh, retarget, (*b).target_handle).is_none() {
                    return 0;
                }
                weights[0] = 0.4;
                weights[1] = 0.4;
                weights[2] = 0.2;
                let index = rs_late_bosses_cb_rand_weighted_index(weights.as_mut_ptr(), 3);
                if index == -1 || index == 0 {
                    (*b).current_move = titus_move_0;
                } else if index == 1 {
                    (*b).current_move = titus_move_1;
                } else {
                    (*b).current_move = titus_move_2;
                }
            }
            2 => {
                if (*b).flags & 1 != 0 {
                    timer_up = false;
                }
                let fresh = target.is_null() || timer_up;
                if fresh {
                    (*b).flags = 0;
                }
                if titus_retarget(lp, n, fresh, retarget, (*b).target_handle).is_none() {
                    return 0;
                }
                let t = lfh((*b).target_handle);
                if t.is_null() {
                    return 0;
                }
                if (*b).flags & 1 != 0 {
                    if rs_late_bosses_cb_ai_is_disabled_any(ch_ai(t)) {
                        if frand() > 0.5 {
                            (*b).current_move = titus_move_12;
                        } else {
                            (*b).current_move = titus_move_13;
                        }
                    } else {
                        (*b).current_move = titus_move_11;
                        (*b).flags &= !1;
                        timer_set(addr_of_mut!((*b).attack_timer), 0);
                    }
                } else {
                    let valid10 = rs_late_bosses_cb_timer_valid(addr_of_mut!((*b).move10_timer));
                    let valid13 = rs_late_bosses_cb_timer_valid(addr_of_mut!((*b).move13_timer));
                    let mut move12_13 = false;
                    if valid10 {
                        if valid13 == valid10 {
                            rs_late_bosses_cb_timer_invalidate(addr_of_mut!((*b).move13_timer));
                        }
                    } else if !valid13 {
                        timer_set(addr_of_mut!((*b).move10_timer), 20000);
                    } else {
                        move12_13 = true;
                    }
                    if !move12_13 {
                        (*b).current_move = titus_move_10;
                        (*b).flags |= 1;
                        if timer_elapsed(addr_of_mut!((*b).move10_timer)) {
                            rs_late_bosses_cb_timer_invalidate(addr_of_mut!((*b).move10_timer));
                            timer_set(addr_of_mut!((*b).move13_timer), 20000);
                        }
                    } else {
                        weights[0] = 0.5;
                        weights[1] = 0.5;
                        let index = rs_late_bosses_cb_rand_weighted_index(weights.as_mut_ptr(), 2);
                        if index == -1 || index == 0 {
                            (*b).current_move = titus_move_12;
                        } else {
                            (*b).current_move = titus_move_13;
                        }
                        if timer_elapsed(addr_of_mut!((*b).move13_timer)) {
                            rs_late_bosses_cb_timer_invalidate(addr_of_mut!((*b).move13_timer));
                            timer_set(addr_of_mut!((*b).move10_timer), 20000);
                        }
                    }
                }
            }
            3 => {
                let fresh = timer_up || target.is_null();
                let mut handle = match titus_retarget(lp, n, fresh, retarget, (*b).target_handle) {
                    None => return 0,
                    Some(h) => h,
                };
                let t = lfh((*b).target_handle);
                if t.is_null() {
                    return 0;
                }
                if timer_elapsed(addr_of_mut!((*b).stage_timer_a)) {
                    handle = (*b).target_handle;
                    if rs_late_bosses_cb_has_status(t, STATUS_PARALYZE) {
                        handle = rs_late_bosses_cb_boss_target_list_pick(lp, n, table, (*b).target_handle, false, 8);
                    }
                    if handle != -1 {
                        timer_set(addr_of_mut!((*b).stage_timer_a), 50000);
                        (*b).target_handle = handle;
                        (*b).current_move = titus_move_20;
                        timer_set(addr_of_mut!((*b).action_timer), 0);
                        return 3;
                    }
                    timer_set(addr_of_mut!((*b).stage_timer_a), 15000);
                }
                if timer_elapsed(addr_of_mut!((*b).stage_timer_b)) && rs_late_bosses_titus_target_list_any_within(lp, n, 5.0) {
                    timer_set(addr_of_mut!((*b).stage_timer_b), 50000);
                    (*b).target_handle = handle;
                    (*b).current_move = titus_move_21;
                    (*b).pending_mode = AIS_TITUS_ROCK_ERUPT;
                    return 1;
                }
                weights[0] = 0.4;
                weights[1] = 0.6;
                let index = rs_late_bosses_cb_rand_weighted_index(weights.as_mut_ptr(), 2);
                if (index == -1 || index == 1) && !rs_late_bosses_cb_has_status(t, STATUS_PARALYZE) {
                    (*b).target_handle = handle;
                    (*b).current_move = titus_move_23;
                } else {
                    (*b).target_handle = handle;
                    (*b).current_move = titus_move_22;
                }
            }
            _ => return 0,
        }
        timer_set(addr_of_mut!((*b).action_timer), 0);
        3
    }

    /// 0x4c2d90.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_set_attack_timer(min_ms: i32, max_ms: i32) {
        count(C_TITUS_SET_ATTACK_TIMER);
        let ms = maths::random_timeout(min_ms, max_ms, frand());
        timer_set(addr_of_mut!((*ty()).attack_timer), ms);
    }

    /// 0x4c2dc0. The offense points in world space.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_update_offense_points(c: *mut Character) {
        count(C_TITUS_UPDATE_OFFENSE_POINTS);
        let b = ty();
        let mut i = 0;
        while i < (*b).num_offense_points {
            let pt = (addr_of_mut!((*b).offense_points) as *mut boss_offense_point).offset(i as isize);
            let mut orient = matrix::default();
            let mut pos = vector3::default();
            rs_late_bosses_cb_bone_world_transform(c, (*pt).tag, ch_orient(c), ch_pos(c), &mut orient, &mut pos);
            (*pt).dir = orient.uvec;
            (*pt).pos = add3(pos, *((c as *mut u8).add(CH_CENTRE) as *mut vector3));
            i += 1;
        }
    }

    /// 0x4c2e60. boss_ai_idle_dispatch case 0xc1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_ai_idle(self_: *mut ai_state) {
        count(C_TITUS_AI_IDLE);
        if rs_late_bosses_cb_get_current_move(owner(self_)).is_null() && fld!(ch_combat(owner(self_)), CB_STATE, i32) != COMBAT_IDLE {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = COMBAT_IDLE;
            return;
        }
        if (*ty()).combat_enabled == 1 {
            (*ty()).current_move = null_mut();
            rs_late_bosses_cb_ai_enter_combat(self_);
        }
    }

    /// 0x4c2ea0. 10 while turn-locked in an attack and for move 20, else the attack radius.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_get_attack_reach(c: *mut Character) -> f32 {
        count(C_TITUS_GET_ATTACK_REACH);
        if (*ty()).turn_lock == 1 && fld!(ch_combat(c), CB_STATE, i32) == COMBAT_ATTACKING {
            return 10.0;
        }
        if (*ty()).current_move == titus_move_20 {
            return 10.0;
        }
        fld!(ch_info(c), CI_ATTACK_RADIUS, f32)
    }

    /// 0x4c2ef0. Spell 0x4c casts at the target; spell 0x3b: moves 10 / 22 knock down the party within 6 (chance 0.8,
    /// the target always), moves 11 / 23 the target alone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_knock_down_party(boss: *mut Character, target: *mut Character) {
        count(C_TITUS_KNOCK_DOWN_PARTY);
        let cur = (*ty()).current_move;
        if cur.is_null() || (*cur).spell == -1 {
            return;
        }
        if (*cur).spell != SPELL_KNOCKDOWN_MOVE {
            if (*cur).spell == SPELL_TITUS_CAST {
                rs_late_bosses_cb_spell_cast_execute(boss, SPELL_TITUS_CAST, ch_handle(target));
            }
        } else if cur != titus_move_10 && cur != titus_move_22 {
            if (cur == titus_move_11 || cur == titus_move_23) && rs_late_bosses_cb_ai_can_be_knocked_down(ch_ai(target)) {
                let ms = rs_late_bosses_cb_rand_int_range(6000, 9000);
                rs_late_bosses_cb_ai_knock_down(ch_ai(target), ms);
            }
        } else {
            let head = addr_of_mut!(party_list);
            let mut p = fld!(head, PL_NEXT, *mut u8);
            while p != head {
                let c = lfh(fld!(p, PL_HANDLE, i32));
                if !c.is_null() {
                    let cp = *ch_pos(c);
                    let bp = *ch_pos(boss);
                    let d = vector3 { x: cp.x - bp.x, y: cp.y - bp.y, z: cp.z - bp.z };
                    if maths::near3(d.x, d.y, d.z) && (frand() < 0.8 || c == target) && rs_late_bosses_cb_ai_can_be_knocked_down(ch_ai(c)) {
                        let ms = rs_late_bosses_cb_rand_int_range(2000, 3000);
                        rs_late_bosses_cb_ai_knock_down(ch_ai(c), ms);
                    }
                }
                p = fld!(p, PL_NEXT, *mut u8);
            }
        }
    }

    /// 0x4c3060. 0 moves 0 / 12, 1 moves 1 / 13, 2 move 2, 3 moves 10 / 22, 4 moves 11 / 23, 5 move 20, -1 none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_get_attack_kind(_c: *mut Character) -> i32 {
        count(C_TITUS_GET_ATTACK_KIND);
        let cur = (*ty()).current_move;
        if cur.is_null() {
            return -1;
        }
        if cur == titus_move_0 || cur == titus_move_12 {
            return 0;
        }
        if cur == titus_move_1 || cur == titus_move_13 {
            return 1;
        }
        if cur == titus_move_2 {
            return 2;
        }
        if cur == titus_move_10 || cur == titus_move_22 {
            return 3;
        }
        if cur == titus_move_11 || cur == titus_move_23 {
            return 4;
        }
        if cur == titus_move_20 {
            5
        } else {
            -1
        }
    }

    /// 0x4c30e0. Hold while a move plays, or for a grab while the target is disabled or in sub-mode 0xe / sneak attack.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_hold_attack(boss: *mut Character, target: *mut Character) -> bool {
        count(C_TITUS_HOLD_ATTACK);
        if !rs_late_bosses_cb_get_current_move(boss).is_null() {
            return true;
        }
        if rs_late_bosses_titus_get_attack_kind(boss) == 4 {
            if rs_late_bosses_cb_ai_is_disabled_any(ch_ai(target)) {
                return true;
            }
            if rs_late_bosses_cb_ai_is_combat_e_or_sneak_attack(ch_ai(target)) {
                return true;
            }
        }
        false
    }

    /// 0x4c3130. The members of cur_character's group within 6 of the boss whose defence fails. titus_area_hits has
    /// five entries; a sixth hit writes past it (the same address here, the event counted).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_collect_area_hits(c: *mut Character) -> bool {
        count(C_TITUS_COLLECT_AREA_HITS);
        let b = ty();
        (*b).area_hit_count = 0;
        let group = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
        if !group.is_null() {
            let mut i = 0;
            while i < fld!(group, GRP_COUNT, i32) {
                let members = group.add(GRP_MEMBERS) as *mut i32;
                let t = lfh(*members.offset(i as isize));
                if !t.is_null() {
                    let dx = (*ch_pos(t)).x - (*ch_pos(c)).x;
                    let dz = (*ch_pos(t)).z - (*ch_pos(c)).z;
                    if maths::hnear(dx, dz, 36.0) && rs_late_bosses_cb_combat_test_defense(ch_combat(c), ch_combat(t)) {
                        let k = (*b).area_hit_count;
                        if k >= 5 {
                            count(EV_TITUS_AREA_HITS);
                        }
                        *(addr_of_mut!((*b).area_hits) as *mut i32).offset(k as isize) = *members.offset(i as isize);
                        (*b).area_hit_count = k + 1;
                    }
                }
                i += 1;
            }
        }
        (*b).area_hit_count > 0
    }

    /// 0x4c31f0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_apply_area_hits(c: *mut Character) {
        count(C_TITUS_APPLY_AREA_HITS);
        let b = ty();
        let mut i = 0;
        while i < (*b).area_hit_count {
            let t = lfh(*(addr_of_mut!((*b).area_hits) as *mut i32).offset(i as isize));
            if !t.is_null() {
                rs_late_bosses_cb_combat_resolve_hit_vs(ch_combat(c), ch_combat(t));
            }
            i += 1;
        }
    }

    /// 0x4c3240. Sub-mode AIS_TITUS_ROCK_ERUPT: the eruption move and its effect; either failing ends the attack.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_ai_rock_erupt(self_: *mut ai_state) {
        count(C_TITUS_AI_ROCK_ERUPT);
        let b = ty();
        if rs_late_bosses_cb_play_move(owner(self_), move_as_int((*b).rock_erupt_move), 1.0, true, true, false) != -1 {
            (*b).rock_erupt_fx_handle = rs_late_bosses_cb_titus_rock_erupt_fx(ch_handle(owner(self_)));
            if (*b).rock_erupt_fx_handle != -1 {
                set_mode(self_, AI_STATE_COMBAT, AIS_TITUS_ERUPT_NEXT);
                return;
            }
        }
        rs_late_bosses_titus_end_attack(owner(self_));
    }

    /// 0x4c32a0. Sub-mode AIS_TITUS_ERUPT_NEXT.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_start_rock_erupt(self_: *mut ai_state) {
        count(C_TITUS_START_ROCK_ERUPT);
        set_mode(self_, AI_STATE_COMBAT, AIS_TITUS_ERUPT_WAIT);
    }

    /// 0x4c32b0. Sub-mode AIS_TITUS_ERUPT_WAIT.
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_ai_wait_rock_erupt_fx(self_: *mut ai_state) {
        count(C_TITUS_WAIT_ROCK_ERUPT_FX);
        if rs_late_bosses_cb_fx_is_finished((*ty()).rock_erupt_fx_handle) {
            rs_late_bosses_titus_end_attack(owner(self_));
        }
    }

    /// 0x4c32e0. boss_cast_special_dispatch case 0xc1: spell 0x4c is cast (a goal in multiplayer). The current move is
    /// not NULL-checked (as the C++).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_cast_special(c: *mut Character, _anim: i32) -> bool {
        count(C_TITUS_CAST_SPECIAL);
        let spell = (*(*ty()).current_move).spell;
        if spell == -1 || spell == SPELL_KNOCKDOWN_MOVE || spell != SPELL_TITUS_CAST {
            return false;
        }
        if game_flags & GF_MULTIPLAYER != 0 {
            let opp = fld!(ch_combat(c), CB_OPPONENT, *mut u8);
            rs_late_bosses_cb_ai_add_cast_at_target(ch_ai(c), SPELL_TITUS_CAST, fld!(opp, CB_OWNER, *mut Character), 999999);
            return true;
        }
        rs_late_bosses_cb_perform_spell_cast(c, SPELL_TITUS_CAST, false);
        true
    }

    unsafe fn erupt_hit(c: *mut Character, pos: *const vector3, source: i32) {
        let dx = (*ch_pos(c)).x - (*pos).x;
        let dz = (*ch_pos(c)).z - (*pos).z;
        if maths::hnear(dx, dz, 64.0) {
            let damage = maths::erupt_damage(frand());
            rs_late_bosses_cb_add_hp(c, -damage, source, 1, false);
        }
    }

    /// 0x4c3340. Called by fx_frame for the eruption: the party within 8 loses (0.7 + frand() * 0.6) * 120 HP. The
    /// living_from_handle results are not NULL-checked (as the C++).
    #[no_mangle]
    pub unsafe extern "C" fn rs_late_bosses_titus_rock_erupt_damage(pos: *const vector3, source: i32) {
        count(C_TITUS_ROCK_ERUPT_DAMAGE);
        if game_flags & GF_SINGLE_PLAYER != 0 {
            let group = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
            if group.is_null() {
                return;
            }
            let mut i = 0;
            while i < fld!(group, GRP_COUNT, i32) {
                let c = lfh(*(group.add(GRP_MEMBERS) as *mut i32).offset(i as isize));
                erupt_hit(c, pos, source);
                i += 1;
            }
        } else {
            let head = addr_of_mut!(party_list);
            let mut p = fld!(head, PL_NEXT, *mut u8);
            while p != head {
                let c = lfh(fld!(p, PL_HANDLE, i32));
                erupt_hit(c, pos, source);
                p = fld!(p, PL_NEXT, *mut u8);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    // Each width test fails if its expression were evaluated in f32 (values found by search, 2026-12-15).
    fn find<F: Fn(f32) -> bool>(f: F) -> bool {
        let mut x: u32 = 0x3f80_0001;
        for _ in 0..200_000 {
            let v = (x % 4_000_000) as f32 / 1_000_000.0 + f32::from_bits(0x3400_0000 | (x >> 9 & 0x7f_ffff));
            if f(v) {
                return true;
            }
            x = x.wrapping_mul(1664525).wrapping_add(1013904223) & 0x47ff_ffff;
        }
        false
    }

    #[test]
    fn widths() {
        // (the leap's rise `(ft + ft) + h` has no width: the doubling is exact, so one rounding either way)
        assert!(rise(0.0167, 1.25) == (0.0167f32 + 0.0167f32) + 1.25);
        // the rise speed
        assert!(find(|d| rise_speed(d, 12.5, 0.1) != (d - 3.0) / ((12.5f32 - 0.1f32) * 0.5)));
        // a third with the double constant
        assert!(find(|p| third(p) != p * (1.0f32 / 3.0)));
        // the fall: h - fall * ft
        assert!(find(|h| sub_mul(h, 1.7, 0.0167) != h - 1.7f32 * 0.0167f32));
        // the gravity
        assert!(find(|g| mul_add(0.0167, 9.8, g) != 0.0167f32 * 9.8f32 + g));
        // the erupt damage
        assert!(find(|f| erupt_damage(f.fract()) != ((f.fract() * 0.6f32 + 0.7f32) * 120.0)));
        // D27206: one rounding
        assert!(find(|x| pickup_reach(x, 0.75) != (((0.75f32 * 0.75f32 + x * x) as f64).sqrt() as f32 + 0.02f32)));
    }

    #[test]
    fn alpha_and_tint() {
        assert_eq!(alpha(f32::NAN), 0xff);
        assert_eq!(alpha(80.0), 255);
        assert_eq!(alpha(100.0), 0);
        assert_eq!(alpha(90.0), (255 - 127) as u8);
        assert_eq!(tint(73.0), 0.0);
        assert_eq!(tint(200.0), 1.0);
        assert_eq!(tint(79.0), ((6.0f64) * (1.0f64 / 12.0)) as f32);
    }

    #[test]
    fn timer_and_pick() {
        assert_eq!(random_timeout(5000, 15000, 0.5), 10000);
        assert_eq!(random_timeout(20000, 30000, 0.99996948), 29999);
        assert_eq!(pick(0.999, 3), 2);
        assert_eq!(pick(0.5, 0), 0);
        assert_eq!(ms(0.25), 250);
        assert!(at_bite(0.2, 0.3));
        assert!(!at_bite(0.3, 0.3));
        assert!(out_of_reach(2.2, 2.0));
        assert!(!near3(6.0, 0.0, 0.0));
        assert!(hnear(5.9, 0.0, 36.0));
    }
}
