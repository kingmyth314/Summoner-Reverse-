//! Round 3 of the parallel Rust port (2026-12-14): three small boss units of Sum.exe, one module:
//! - the Murod (species 0xb7; game/unnamed_murod_0x4c5140.cpp, 0x4c5140-0x4c5c1b): a caster that leaps next to a
//!   random party member and heals or cures itself;
//! - the Murod Oni (species 0xb8; game/unnamed_murod_oni_0x4c5c20.cpp, 0x4c5c20-0x4c6470): a melee boss with one
//!   stage of moves;
//! - the Giant Salamanka of the Khosani lab (species 0xac; game/unnamed_giant_salamanka_0x4c8030.cpp,
//!   0x4c8030-0x4c8d03): three stages, the stage handshake with the lab script, two console commands.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined). The float expressions of more than one
//! operation are evaluated in f64 and rounded where the C++ rounds, as read in the clang x64 objects (2026-12-14):
//! - the two attack-timer helpers (and murod_ai_select_action's / murod_oni_ai_select_action's calls of them):
//!   `(double)frand() * (double)(max - min)`, truncated (cvttsd2si);
//! - murod_start_leap: `floor((double)frand() * (double)fcount)` (the double floor of the unrounded product);
//! - murod_ai_leap: the tint `(t - 73) * (1.0 / 12.0)` in f64 (the constant folded in double:
//!   0.083333333333333329), rounded to f32; the alpha `(t - 85) * 25.5` in f64, truncated, and its clamp as clang
//!   compiled it (see `leap_alpha`);
//! - murod_try_self_heal: `hp / last_health < 0.8f` as an f64 quotient compared unrounded (divsd, ucomisd);
//! - murod_filter_target: `threat[2] / threat[3] > 0.25f` likewise;
//! - murod_oni_offense_point_reaches: the inline `vector3::dot` in f64, rounded at its return;
//! - giant_salamanka_ai_select_action: the score `5 - (t0 * 3 + t1)` in f64, rounded at the store; the distance
//!   `(float)sqrt(dz*dz + dx*dx)` (sqrtsd of the f64 sum); the cone test `(dz*dir.z + dx*dir.x) / dist > cos` in f64,
//!   unrounded;
//! - giant_salamanka_target_in_reach: the distance as above.
//! Everything else is one f32 operation per stored value (giant_salamanka_check_stage's `hp / (float)max` is a divss).
//!
//! All data stays C++'s: the Murod's globals, the Murod Oni's state object `murod_oni` and its five move pointers, the
//! Giant Salamanka's state object `gsal` and its bitmap. Character, ai_state, living_combat, char_info, move_info,
//! spell_info, character_instance, navpoint, ai_group and Player are read through byte offsets (the same numbers are
//! static_asserts in src/decomp/include/engine/rust/small_bosses_rust.h); the two state objects and the small boss
//! records are `#[repr(C)]` mirrors with compile-time asserts. Every call out of the units goes through an `extern "C"`
//! shim `rs_cb_sb_*` (src/decomp/modern/rust_small_bosses.cpp); calls between the units' own functions are plain Rust
//! calls. The 20 ai_state members take the ai_state as `self_`.
//!
//! The original's out-of-range accesses (src/rust/notes/small_bosses.md, "Undefined behaviour") are kept where the
//! C++ writes or reads static data (the same address through a raw pointer) and counted in event slots after the
//! function counters; where the C++ overflows a stack array the Rust array is larger and the event is counted.
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the units that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::{cvtt, floor_i32, sqrt_f64};
    /// The attack-timer helpers: `min + (int)(frand() * (max - min))` (the product in f64, the int sums wrapping).
    #[inline]
    pub fn random_timeout(min: i32, max: i32, frand: f32) -> i32 {
        min.wrapping_add(cvtt(frand as f64 * max.wrapping_sub(min) as f64))
    }
    /// murod_start_leap: `(int)floor(frand() * fcount)`.
    #[inline]
    pub fn member_index(frand: f32, fcount: f32) -> i32 {
        floor_i32(frand as f64 * fcount as f64)
    }
    /// murod_ai_leap: the tint, `(t - 73) * (1.0 / 12.0)` in f64, rounded, clamped to 0..1.
    #[inline]
    pub fn leap_tint(t: f32) -> f32 {
        let k = ((t as f64 - 73.0) * (1.0f64 / 12.0)) as f32;
        if k < 0.0 {
            0.0
        } else if k > 1.0 {
            1.0
        } else {
            k
        }
    }
    /// murod_ai_leap: the alpha byte. `255 - (int)((t - 85) * 25.5)`, clamped, as clang compiled the clamp: the
    /// difference wraps, `>= 255` gives 255, and the lower clamp tests the truncated value (`x < 256`), so an
    /// out-of-range product (cvttsd2si's 0x80000000) gives 0xff, not 0.
    #[inline]
    pub fn leap_alpha(t: f32) -> u8 {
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
    /// `a / b < c` (or `>`) on the f64 quotient, unrounded.
    #[inline]
    pub fn quotient(a: f32, b: f32) -> f64 {
        a as f64 / b as f64
    }
    /// The Giant Salamanka's candidate score `5 - (t0 * 3 + t1)` (f64, rounded).
    #[inline]
    pub fn gsal_score(t0: f32, t1: f32) -> f32 {
        (5.0 - (t0 as f64 * 3.0 + t1 as f64)) as f32
    }
    /// `(float)sqrt(dz*dz + dx*dx)`.
    #[inline]
    pub fn hdist(dx: f32, dz: f32) -> f32 {
        let (x, z) = (dx as f64, dz as f64);
        sqrt_f64(z * z + x * x) as f32
    }
    /// The cone test `(dz*dir_z + dx*dir_x) / dist > cos` in f64.
    #[inline]
    pub fn in_cone(dx: f32, dz: f32, dir_x: f32, dir_z: f32, dist: f32, cos: f32) -> bool {
        (dz as f64 * dir_z as f64 + dx as f64 * dir_x as f64) / dist as f64 > cos as f64
    }
    /// vector3::dot inline: `(x*vx + y*vy) + z*vz` in f64, rounded at the return.
    #[inline]
    pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64) + a[2] as f64 * b[2] as f64) as f32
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
    pub struct boss_offense_point {
        pub tag: i32,
        pub dir: vector3,
        pub pos: vector3,
    }
    /// The Giant Salamanka's fight state `gsal` (engine/ai/unnamed_giant_salamanka_0x4c8030.h; 0x620 bytes in the
    /// 64-bit build). The bools are u8 (the C++ keeps them 0 or 1; compared as the C++ compiles them).
    #[repr(C)]
    pub struct giant_salamanka_boss {
        pub combat_enabled: u8,
        pub _pad001: [u8; 3],
        pub stage: i32,
        pub forced_stage: i32,
        pub stage2_reached: u8,
        pub stage2_ack: u8,
        pub stage3_reached: u8,
        pub stage3_ack: u8,
        pub _unk010: i32,
        pub missile_tag: i32,
        pub _unk018: i32,
        pub threat: [boss_threat; 5],
        pub attack_timer: GameTimer,
        pub num_offense_points: i32,
        pub offense_points: [boss_offense_point; 10],
        pub moves: [[boss_attack; 10]; 3],
        pub stage_move_id: [i32; 3],
        pub current_move: *mut boss_attack,
        pub target_handle: i32,
        pub _unk588: i32,
        pub flinch_status: [*mut u8; 3],
        pub flinch_area: [*mut u8; 3],
        pub flinch_right: [*mut u8; 3],
        pub flinch_left: [*mut u8; 3],
        pub flinch_front: [*mut u8; 3],
        pub stage1_attacks: [u8; 8],
        pub stage2_attacks: [u8; 8],
        pub stage3_attacks: [u8; 8],
    }
    /// The Murod Oni's state `murod_oni` (engine/ai/boss_ai.h; 0x310 bytes in the 64-bit build).
    #[repr(C)]
    pub struct murod_oni_boss {
        pub engaged: u8,
        pub _pad001: [u8; 3],
        pub threat: [boss_threat; 5],
        pub num_offense_points: i32,
        pub offense_points: [boss_offense_point; 10],
        pub moves: [[boss_attack; 10]; 1],
        pub current_move: *mut boss_attack,
        pub target_handle: i32,
        pub saved_target_handle: i32,
        pub attack_timer: GameTimer,
        pub crowd_timer: GameTimer,
        pub _unk2f0: GameTimer,
        pub timer_b: GameTimer,
        pub area_hit_count: i32,
        pub area_hits: [i32; 5],
    }

    // The same numbers as engine/rust/small_bosses_rust.h's static_asserts.
    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<matrix>() == 0x24 && offset_of!(matrix, uvec) == 0xc);
        assert!(size_of::<boss_attack>() == 0x20 && size_of::<boss_threat>() == 0x18 && size_of::<boss_offense_point>() == 0x1c);
        assert!(size_of::<boss_target>() == 0x18 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<giant_salamanka_boss>() == 0x620 && offset_of!(giant_salamanka_boss, threat) == 0x1c);
        assert!(offset_of!(giant_salamanka_boss, attack_timer) == 0x94 && offset_of!(giant_salamanka_boss, num_offense_points) == 0x98);
        assert!(offset_of!(giant_salamanka_boss, offense_points) == 0x9c && offset_of!(giant_salamanka_boss, moves) == 0x1b4);
        assert!(offset_of!(giant_salamanka_boss, stage_move_id) == 0x574 && offset_of!(giant_salamanka_boss, current_move) == 0x580);
        assert!(offset_of!(giant_salamanka_boss, target_handle) == 0x588 && offset_of!(giant_salamanka_boss, flinch_status) == 0x590);
        assert!(offset_of!(giant_salamanka_boss, flinch_area) == 0x5a8 && offset_of!(giant_salamanka_boss, flinch_right) == 0x5c0);
        assert!(offset_of!(giant_salamanka_boss, flinch_left) == 0x5d8 && offset_of!(giant_salamanka_boss, flinch_front) == 0x5f0);
        assert!(offset_of!(giant_salamanka_boss, stage1_attacks) == 0x608);
        assert!(size_of::<murod_oni_boss>() == 0x310 && offset_of!(murod_oni_boss, threat) == 4);
        assert!(offset_of!(murod_oni_boss, num_offense_points) == 0x7c && offset_of!(murod_oni_boss, offense_points) == 0x80);
        assert!(offset_of!(murod_oni_boss, moves) == 0x198 && offset_of!(murod_oni_boss, current_move) == 0x2d8);
        assert!(offset_of!(murod_oni_boss, target_handle) == 0x2e0 && offset_of!(murod_oni_boss, saved_target_handle) == 0x2e4);
        assert!(offset_of!(murod_oni_boss, attack_timer) == 0x2e8 && offset_of!(murod_oni_boss, crowd_timer) == 0x2ec);
        assert!(offset_of!(murod_oni_boss, timer_b) == 0x2f4 && offset_of!(murod_oni_boss, area_hit_count) == 0x2f8);
        assert!(offset_of!(murod_oni_boss, area_hits) == 0x2fc);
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
    const CH_ANIM_STAND: usize = 0x610;
    const CH_ANIM_NORM_WALK: usize = 0x614;
    const CH_ANIM_READY: usize = 0x61c;
    const CH_ANIM_WALK: usize = 0x620;
    const CH_ANIM_STAND_HURT: usize = 0x628;
    const CH_ANIM_NORM_WALK_HURT: usize = 0x62c;
    const CH_ANIM_READY_HURT: usize = 0x634;
    const CH_ANIM_WALK_HURT: usize = 0x638;
    const CH_HP: usize = 0x65c;
    const CH_LAYER: usize = 0x6f0;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_CUR_MOVE: usize = 0x738;
    const CH_INFO: usize = 0x788;
    // ai_state, living_combat, char_info, move_info, spell_info, character_instance, navpoint, ai_group, Player.
    const AI_SUBMODE: usize = 4;
    const AI_ATTACK_RANGE: usize = 0x34;
    const AI_PRIORITY: usize = 0x38;
    const AI_OWNER: usize = 0x50;
    const AI_TARGET: usize = 0x68;
    const AI_GROUP: usize = 0x1c8;
    const CB_TARGET: usize = 8;
    const CB_STATE: usize = 0x20;
    const CI_FLAGS: usize = 0x300;
    const CI_MOVES: usize = 0x60;
    const CI_SIZE: usize = 0xe4;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const MV_ACTION: usize = 0;
    const MV_ANIM: usize = 0x10;
    const MV_NEXT: usize = 0x50;
    const SPELL_SIZE: usize = 0xa8;
    const SPELL_VARIATION: usize = 0x78;
    const INST_UNKB4: usize = 0xcc;
    const NAV_HEADING: usize = 0x10;
    const NAV_POS: usize = 0x14;
    const GRP_COUNT: usize = 0;
    const GRP_MEMBERS: usize = 4;
    const PL_NEXT: usize = 0;
    const PL_HANDLE: usize = 0x14;

    const CF_COMBAT_READY: u32 = 0x1;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_ON_GROUND: u32 = 0x100000;
    const GF_CUTSCENE: i32 = 0x20;
    const AI_STATE_COMBAT: i32 = 3;
    const AIS_CLOSE_COMBAT: i32 = 0x0f;
    const AIS_GET_CLOSE: i32 = 0x16;
    const AIS_GET_FAR: i32 = 0x17;
    const AIS_MUROD_LEAP: i32 = 0x33;
    const AIS_MUROD_ARRIVE: i32 = 0x34;
    const SPELL_MUROD_HEAL: i32 = 0;
    const SPELL_MUROD_CURE: i32 = 1;
    const SPELL_GSAL_TIMED: i32 = 0x38;
    const STATUS_BLIND: i32 = 0;
    const STATUS_SILENCE: i32 = 1;
    const STATUS_PARALYZE: i32 = 10;
    const STATUS_FIREWALL: i32 = 14;
    const BOSS_ATTACK_TRIP: u32 = 0x01;
    const BOSS_ATTACK_PUSH: u32 = 0x02;
    const BOSS_MAX_THREATS: usize = 5;
    const BOSS_MAX_OFFENSE_POINTS: usize = 10;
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
        // Murod
        static mut murod_cure_statuses: [i32; 4];
        static mut murod_engaged: u8;
        static mut murod_threat_table: [boss_threat; 5];
        static mut murod_target_handle: i32;
        static mut murod_casting_spell: i32;
        static mut murod_action22_count: i32;
        static mut murod_last_health: f32;
        static mut murod_move_anim: i32;
        static mut murod_leap_dest: vector3;
        static mut murod_leap_dir: vector3;
        static mut murod_attack_timer: GameTimer;
        static mut murod_leap_timer: GameTimer;
        static mut murod_heal_timer: GameTimer;
        static mut murod_spell_timer: GameTimer;
        // Murod Oni
        static mut murod_oni: murod_oni_boss;
        static mut murod_oni_move_0: *mut boss_attack;
        static mut murod_oni_move_1: *mut boss_attack;
        static mut murod_oni_move_2: *mut boss_attack;
        static mut murod_oni_move_3: *mut boss_attack;
        static mut murod_oni_move_4: *mut boss_attack;
        static mut murod_oni_248c000: i32;
        // Giant Salamanka
        static mut gsal: giant_salamanka_boss;
        static mut giant_salamanka_bitmap: i32;
        // the game's
        static mut living_list: u8; // a Character (the list's sentinel): only its address is used
        static mut party_list: u8; // a Player (the list's sentinel): only its address is used
        static mut spells: u8; // spell_info[]: read through SPELL_SIZE / SPELL_VARIATION
        static mut cur_character: *mut Character;
        static mut game_flags: i32;
        static mut ai_move_flags: u32;
        static mut levelrender_fx_char: *mut Character;
        static mut levelrender_fx_char_tint_r: f32;
        static mut levelrender_fx_char_tint_g: f32;
        static mut levelrender_fx_char_tint_b: f32;
        static mut arg_type: u32;
        static mut command_argument_int: i32;

        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;

        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_living_from_handle")] fn rs_cb_sb_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_console_saves_process_command")] fn rs_cb_sb_process_command(types: i32);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_engine_misc_print_to_console")] fn rs_cb_sb_print_to_console(text: *const c_char, flags: i32);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_engine_misc_frand")] fn rs_cb_sb_frand() -> f32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rand")] fn rs_cb_sb_rand() -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_sb_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_sb_timer_elapsed(t: *mut GameTimer) -> bool;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_mem_time_gt_GetRemainingTime")] fn rs_cb_sb_timer_remaining(t: *mut GameTimer) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_set_mode")] fn rs_cb_sb_ai_set_mode(s: *mut ai_state, mode: i32, sub: i32) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_go_idle")] fn rs_cb_sb_ai_go_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_enter_combat")] fn rs_cb_sb_ai_enter_combat(s: *mut ai_state);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_count_attackers")] fn rs_cb_sb_ai_count_attackers(s: *mut ai_state) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ac_combat_approach")] fn rs_cb_sb_ai_combat_approach(s: *mut ai_state, t: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ac_combat_melee_attack")] fn rs_cb_sb_ai_combat_melee_attack(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ac_combat_close_in")] fn rs_cb_sb_ai_combat_close_in(s: *mut ai_state, t: *mut Character);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_claim_attack_slot")] fn rs_cb_sb_ai_claim_attack_slot(s: *mut ai_state, self_c: *mut Character, attacker: *mut Character, ms: i32, slot: i32);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ac_alert_guards_of_target")] fn rs_cb_sb_ai_alert_guards(s: *mut ai_state, attacker: *mut Character);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_add_cast_at_target")] fn rs_cb_sb_ai_add_cast_at_target(s: *mut ai_state, spell: i32, target: *mut Character, priority: i32) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_is_attacking")] fn rs_cb_sb_ai_is_attacking(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ai_is_combat_sub16")] fn rs_cb_sb_ai_is_combat_sub16(s: *mut ai_state) -> bool;
        fn rs_cb_sb_combat_is_busy(c: *mut Character) -> bool;
        fn rs_cb_sb_combat_update(c: *mut Character, move_id: i32) -> bool;
        fn rs_cb_sb_combat_test_defense(a: *mut u8, b: *mut u8) -> bool;
        fn rs_cb_sb_combat_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_harm_has_status")] fn rs_cb_sb_has_status(c: *mut Character, status: i32) -> bool;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_motion_get_current_move")] fn rs_cb_sb_get_current_move(c: *mut Character) -> *mut u8;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_motion_find_move")] fn rs_cb_sb_find_move(c: *mut Character, category: i32, id: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_motion_play_move")] fn rs_cb_sb_play_move(c: *mut Character, mv: i32, speed: f32, keep: bool, clear_actions: bool, held: bool) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_motion_move_finished")] fn rs_cb_sb_move_finished(c: *mut Character, mv: i32) -> bool;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_motion_set_6ac")] fn rs_cb_sb_set_6ac(c: *mut Character, v: f32);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_motion_find_ground")] fn rs_cb_sb_find_ground(c: *mut Character);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_sb_get_max_stat(c: *mut Character, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_char_motion_distance_between_edges")] fn rs_cb_sb_distance_between_edges(c: *mut Character, other: *mut Character, a: bool, b: i32) -> f32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ci_get_anim_elapsed")] fn rs_cb_sb_get_anim_elapsed(instance: *mut u8, anim: i32) -> f32;
        fn rs_cb_sb_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32;
        fn rs_cb_sb_bone_world_transform(c: *mut Character, bone: i32, inst_orient: *mut matrix, inst_pos: *mut vector3,
                                         out_orient: *mut matrix, out_pos: *mut vector3);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_matrix_set_from_forward")] fn rs_cb_sb_set_from_forward(m: *mut matrix, fwd: *const vector3);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_matrix_set_from_angles")] fn rs_cb_sb_set_from_angles(m: *mut matrix, p: f32, b: f32, h: f32);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_vq_v3_normalize_length")] fn rs_cb_sb_normalize_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_vq_v3_normalize_safe_length")] fn rs_cb_sb_normalize_safe_length(v: *mut vector3) -> f32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_pf_point_is_navigable")] fn rs_cb_sb_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_fx_fx_count_spells_1a_1d_4e")] fn rs_cb_sb_fx_count_spells_1a_1d_4e() -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_fx_fx_create_missile")] fn rs_cb_sb_fx_create_missile(spell: i32, start: *const vector3, orient: *const matrix, caster: i32, target: i32) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_boss_target_list_build")] fn rs_cb_sb_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_boss_target_list_pick")] fn rs_cb_sb_boss_target_list_pick(list: *mut boss_target, count: i32, table: *mut boss_threat, cur: i32, exclude_cur: bool,
                                          mask: u32) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_evil_joseph_boss_target_list_find")] fn rs_cb_sb_boss_target_list_find(list: *mut boss_target, count: i32, handle: i32) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_characterinfo_offense_point_name")] fn rs_cb_sb_offense_point_name(i: i32) -> *const c_char;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_tables_game_frame_boss_ai_parse_table")] fn rs_cb_sb_boss_ai_parse_table(name: *const c_char, stages: i32, table: *mut [boss_attack; 10], n: i32);
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_characterinfo_charinfo_find_anim")] fn rs_cb_sb_charinfo_find_anim(info: *mut u8, name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_ls_common_navpoint_find")] fn rs_cb_sb_navpoint_find(name: *const c_char) -> *mut u8;
        #[cfg_attr(feature = "retired_small_bosses", link_name = "rs_bitmaps_release")] fn rs_cb_sb_bm_release(bm: i32);
    }
    use crate::glue::cfmt::atoi;

    unsafe fn living_from_handle(h: i32) -> *mut Character {
        rs_cb_sb_living_from_handle(h)
    }
    unsafe fn living_list_head() -> *mut Character {
        addr_of_mut!(living_list) as *mut Character
    }
    unsafe fn oni() -> *mut murod_oni_boss {
        addr_of_mut!(murod_oni)
    }
    unsafe fn gs() -> *mut giant_salamanka_boss {
        addr_of_mut!(gsal)
    }
    unsafe fn oni_offense_point(i: i32) -> *mut boss_offense_point {
        // not bounded, as the C++'s murod_oni_offense_points[i]
        (addr_of_mut!((*oni()).offense_points) as *mut boss_offense_point).offset(i as isize)
    }
    unsafe fn gsal_offense_point(i: i32) -> *mut boss_offense_point {
        (addr_of_mut!((*gs()).offense_points) as *mut boss_offense_point).offset(i as isize)
    }
    /// `gsal.moves[giant_salamanka_stage - 1]`: the stage is not bounded in the C++ (a forced stage outside 1-3 sets
    /// it to 0); the same address, and the event counted.
    unsafe fn gsal_stage_row() -> *mut boss_attack {
        let stage = (*gs()).stage;
        if !(1..=3).contains(&stage) {
            count(EV_GSAL_STAGE);
        }
        (addr_of_mut!((*gs()).moves) as *mut boss_attack).offset((stage as isize - 1) * BOSS_MAX_OFFENSE_POINTS as isize)
    }

    // ---- The call counters ----------------------------------------------------------------------------------------

    // Murod
    pub const C_MUROD_START_LEAP: usize = 0;
    pub const C_MUROD_AI_LEAP: usize = 1;
    pub const C_MUROD_END_MOVE: usize = 2;
    pub const C_MUROD_TRY_SELF_HEAL: usize = 3;
    pub const C_MUROD_CAST_SPELL: usize = 4;
    pub const C_MUROD_AI_IDLE: usize = 5;
    pub const C_MUROD_UNLOAD: usize = 6;
    pub const C_MUROD_BOSS_LOAD: usize = 7;
    pub const C_MUROD_CHECK_STAGE: usize = 8;
    pub const C_MUROD_SELECT_ACTION: usize = 9;
    pub const C_MUROD_SET_ATTACK_TIMER: usize = 10;
    pub const C_MUROD_AI_FRAME: usize = 11;
    pub const C_MUROD_FILTER_TARGET: usize = 12;
    // Murod Oni
    pub const C_ONI_AI_IDLE: usize = 13;
    pub const C_ONI_BOSS_LOAD: usize = 14;
    pub const C_ONI_INIT_MOVE_TABLES: usize = 15;
    pub const C_ONI_INIT_TIMERS: usize = 16;
    pub const C_ONI_SELECT_ACTION: usize = 17;
    pub const C_ONI_UPDATE_OFFENSE_POINTS: usize = 18;
    pub const C_ONI_SET_ATTACK_TIMER: usize = 19;
    pub const C_ONI_AI_FRAME: usize = 20;
    pub const C_ONI_EVALUATE_TARGET: usize = 21;
    pub const C_ONI_OFFENSE_POINT_REACHES: usize = 22;
    pub const C_ONI_GET_ATTACK_KIND: usize = 23;
    pub const C_ONI_COLLECT_AREA_HITS: usize = 24;
    pub const C_ONI_APPLY_AREA_HITS: usize = 25;
    pub const C_ONI_MOVE_IS_KICK: usize = 26;
    pub const C_ONI_UNLOAD: usize = 27;
    pub const C_ONI_CHECK_STAGE: usize = 28;
    pub const C_ONI_FIRE_ATTACK: usize = 29;
    pub const C_ONI_CAST_SPECIAL: usize = 30;
    // Giant Salamanka
    pub const C_CMD_GS_STAGE: usize = 31;
    pub const C_CMD_GSAL_COMBAT: usize = 32;
    pub const C_SET_LOCOMOTION_ANIMS: usize = 33;
    pub const C_GSAL_PLACE_BOSS1: usize = 34;
    pub const C_GSAL_PLACE_BOSS2: usize = 35;
    pub const C_GSAL_PLACE_BOSS3: usize = 36;
    pub const C_GSAL_SET_FLINCH: usize = 37;
    pub const C_GSAL_BOSS_LOAD: usize = 38;
    pub const C_GSAL_FREE_BITMAP: usize = 39;
    pub const C_GSAL_CHECK_STAGE: usize = 40;
    pub const C_GSAL_AI_IDLE: usize = 41;
    pub const C_GSAL_AI_FRAME: usize = 42;
    pub const C_GSAL_SELECT_ACTION: usize = 43;
    pub const C_GSAL_GET_MISSILE_BONE: usize = 44;
    pub const C_GSAL_MOVE_HAS_SPELL: usize = 45;
    pub const C_GSAL_FIRE_ATTACK: usize = 46;
    pub const C_GSAL_MOVE_PUSHES: usize = 47;
    pub const C_GSAL_MOVE_KNOCKS_DOWN: usize = 48;
    pub const C_GSAL_TARGET_IN_REACH: usize = 49;
    pub const C_GSAL_STAGE_ATTACK_ENABLED: usize = 50;
    pub const C_FUNCTIONS: usize = 51;
    // Events: the original's out-of-range accesses (small_bosses.md).
    pub const EV_MUROD_MEMBERS: usize = 51;
    pub const EV_ONI_AREA_HITS: usize = 52;
    pub const EV_GSAL_CANDIDATES: usize = 53;
    pub const EV_GSAL_FLINCH: usize = 54;
    pub const EV_GSAL_STAGE: usize = 55;
    pub const C_COUNT: usize = 56;

    rs_counters!(rs_small_bosses_counters, SbCounters, C_COUNT);

    // =================================================================================================================
    // The Murod (game/unnamed_murod_0x4c5140.cpp)
    // =================================================================================================================

    /// 0x4c51a0. Five tries: a random living party member (FIXED_BUILD G253: not dead or dying) and a point 15 away in
    /// a random horizontal direction that is navigable for its size; then the vanish move.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_start_leap(self_: *mut ai_state) -> bool {
        count(C_MUROD_START_LEAP);
        // The C++'s `Character *members[5]` has no bound (a sixth living party record would write past it): eight
        // here, the event counted from the sixth.
        let mut members: [*mut Character; 8] = [null_mut(); 8];
        let mut n: i32 = 0;
        let head = addr_of_mut!(party_list);
        let mut p = fld!(head, PL_NEXT, *mut u8);
        while p != head {
            let c = living_from_handle(fld!(p, PL_HANDLE, i32));
            if !c.is_null() && fld!(c, CH_FLAGS, u32) & (CF_DEAD | CF_HIDDEN) == 0 {
                if n >= 5 {
                    count(EV_MUROD_MEMBERS);
                }
                if (n as usize) < members.len() {
                    members[n as usize] = c;
                }
                n += 1;
            }
            p = fld!(p, PL_NEXT, *mut u8);
        }
        let mut ok = false;
        let mut t: *mut Character = null_mut();
        let mut dir = vector3::default();
        if n != 0 {
            let fcount = n as f32;
            let mut tries = 4;
            loop {
                let idx = maths::member_index(rs_cb_sb_frand(), fcount);
                t = members[(idx as usize).min(members.len() - 1)];
                let z = rs_cb_sb_frand() - 0.5;
                dir.x = rs_cb_sb_frand() - 0.5;
                dir.y = 0.0;
                dir.z = z;
                if rs_cb_sb_normalize_length(&mut dir) != 0.0 {
                    dir.x *= 15.0;
                    dir.y *= 15.0;
                    dir.z *= 15.0;
                    dir = add3(dir, *ch_pos(t));
                    if rs_cb_sb_pf_point_is_navigable(&dir, fld!(ch_info(t), CI_SIZE, i32), fld!(t, CH_LAYER, i32)) {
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
        if !ok {
            rs_cb_sb_timer_set(addr_of_mut!(murod_leap_timer), 5000);
            return false;
        }
        murod_leap_dest = dir;
        murod_leap_dir = sub3(*ch_pos(t), dir);
        let o = owner(self_);
        let m = rs_cb_sb_find_move(o, 8, 0x8a);
        murod_move_anim = rs_cb_sb_play_move(owner(self_), move_as_int(m), 1.0, false, false, false);
        rs_cb_sb_ai_set_mode(self_, AI_STATE_COMBAT, AIS_MUROD_LEAP);
        murod_target_handle = fld!(t, CH_HANDLE, i32);
        rs_cb_sb_timer_set(addr_of_mut!(murod_leap_timer), 20000);
        rs_cb_sb_set_6ac(owner(self_), 0.0);
        true
    }

    /// 0x4c53c0. Sub-mode AIS_MUROD_LEAP: at the end of the vanish move the boss is put at the destination and plays
    /// the arrival move; before, from frame 73, the level renderer tints it and its alpha falls after frame 85.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_ai_leap(self_: *mut ai_state) {
        count(C_MUROD_AI_LEAP);
        if rs_cb_sb_move_finished(owner(self_), murod_move_anim) {
            let o = owner(self_);
            *ch_pos(o) = murod_leap_dest;
            fld!(o, CH_FLAGS, u32) &= !CF_ON_GROUND;
            rs_cb_sb_find_ground(o);
            rs_cb_sb_set_from_forward(ch_orient(owner(self_)), addr_of_mut!(murod_leap_dir));
            let o = owner(self_);
            fld!(o, CH_OBJ_FLAGS, u32) |= 1;
            fld!(ch_instance(o), INST_UNKB4, u8) = 0xff;
            let m = rs_cb_sb_find_move(o, 8, 0x8b);
            murod_move_anim = rs_cb_sb_play_move(owner(self_), move_as_int(m), 1.0, false, false, false);
            rs_cb_sb_ai_set_mode(self_, AI_STATE_COMBAT, AIS_MUROD_ARRIVE);
            fld!(self_, AI_PRIORITY, i32) = 99999;
            return;
        }
        let o = owner(self_);
        let t = rs_cb_sb_get_anim_elapsed(ch_instance(o), fld!(fld!(o, CH_CUR_MOVE, *mut u8), MV_ANIM, i32));
        if t < 73.0 {
            return;
        }
        let o = owner(self_);
        levelrender_fx_char = o;
        let k = maths::leap_tint(t);
        levelrender_fx_char_tint_b = k;
        levelrender_fx_char_tint_g = k;
        levelrender_fx_char_tint_r = k;
        fld!(ch_instance(o), INST_UNKB4, u8) = maths::leap_alpha(t);
    }

    /// 0x4c5550. Sub-mode AIS_MUROD_ARRIVE.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_end_move(self_: *mut ai_state) {
        count(C_MUROD_END_MOVE);
        if rs_cb_sb_move_finished(owner(self_), murod_move_anim) {
            rs_cb_sb_ai_go_idle(self_);
        }
    }

    /// 0x4c5570. Every 20 s: cure for blind, silence, curse or poison, else heal after losing a fifth of the HP.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_try_self_heal(self_: *mut ai_state) -> bool {
        count(C_MUROD_TRY_SELF_HEAL);
        rs_cb_sb_timer_set(addr_of_mut!(murod_heal_timer), 20000);
        for i in 0..4 {
            if rs_cb_sb_has_status(owner(self_), murod_cure_statuses[i]) {
                rs_murod_cast_spell(self_, SPELL_MUROD_CURE, owner(self_));
                return true;
            }
        }
        let o = owner(self_);
        if maths::quotient(fld!(o, CH_HP, f32), murod_last_health) < 0.8f32 as f64 {
            murod_last_health = fld!(o, CH_HP, f32);
            rs_murod_cast_spell(self_, SPELL_MUROD_HEAL, owner(self_));
            return true;
        }
        false
    }

    /// 0x4c5600 (as evil_urath_cast_spell).
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_cast_spell(self_: *mut ai_state, spell: i32, target: *mut Character) {
        count(C_MUROD_CAST_SPELL);
        let variation = fld!(addr_of_mut!(spells).offset(spell as isize * SPELL_SIZE as isize), SPELL_VARIATION, i32);
        let mv = rs_cb_sb_find_move(owner(self_), 7, variation);
        if mv.is_null() {
            return;
        }
        let a = rs_cb_sb_play_move(owner(self_), move_as_int(mv), 1.0, true, true, false);
        fld!(owner(self_), CH_CUR_ANIM, i32) = a;
        if fld!(owner(self_), CH_CUR_ANIM, i32) == -1 {
            return;
        }
        rs_cb_sb_ai_add_cast_at_target(self_, spell, target, 5000);
        murod_move_anim = fld!(owner(self_), CH_CUR_ANIM, i32);
        murod_casting_spell = spell;
    }

    /// 0x4c5680. boss_ai_idle_dispatch case 0xb7.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_ai_idle(self_: *mut ai_state) {
        count(C_MUROD_AI_IDLE);
        if rs_cb_sb_get_current_move(owner(self_)).is_null() && fld!(ch_combat(owner(self_)), CB_STATE, i32) != 0 {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = 0;
            return;
        }
        if murod_engaged == 1 {
            rs_cb_sb_ai_enter_combat(self_);
        }
    }

    /// Folded (empty_function). boss_ai_unload case 0xb7.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_unload() {
        count(C_MUROD_UNLOAD);
    }

    /// 0x4c56c0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_boss_load(self_: *mut ai_state) {
        count(C_MUROD_BOSS_LOAD);
        murod_engaged = 1;
        fld!(owner(self_), CH_FLAGS, u32) |= CF_COMBAT_READY;
        murod_target_handle = -1;
        for i in 0..BOSS_MAX_THREATS {
            murod_threat_table[i].handle = -1;
        }
        murod_last_health = fld!(owner(self_), CH_HP, f32);
        rs_cb_sb_timer_set(addr_of_mut!(murod_heal_timer), 20000);
        rs_cb_sb_timer_set(addr_of_mut!(murod_leap_timer), 20000);
        rs_cb_sb_timer_set(addr_of_mut!(murod_spell_timer), 15000);
        murod_casting_spell = -1;
        murod_action22_count = 0;
    }

    /// 0x4c5750. boss_ai_check_stage case 0xb7: the end of a cast; after the heal the HP mark moves up.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_check_stage(self_: *mut ai_state) {
        count(C_MUROD_CHECK_STAGE);
        if murod_casting_spell == -1 || !rs_cb_sb_move_finished(owner(self_), murod_move_anim) {
            return;
        }
        if murod_casting_spell == SPELL_MUROD_HEAL && fld!(owner(self_), CH_HP, f32) > murod_last_health {
            murod_last_health = fld!(owner(self_), CH_HP, f32);
        }
        murod_casting_spell = -1;
    }

    /// 0x4c57b0. 0 no target, 1 a cast or a leap, 5 busy.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_ai_select_action(self_: *mut ai_state) -> i32 {
        count(C_MUROD_SELECT_ACTION);
        // `boss_target list[BOSS_MAX_THREATS]` in the C++; boss_target_list_build writes one entry per AI-group member
        // (up to six): six here.
        let mut list: [boss_target; 6] = [boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0 }; 6];
        let sub = fld!(self_, AI_SUBMODE, i32);
        if murod_casting_spell != -1 || sub == AIS_MUROD_LEAP || sub == AIS_MUROD_ARRIVE {
            return 5;
        }
        let mut target = living_from_handle(murod_target_handle);
        if !target.is_null() && hidden(target) {
            target = null_mut();
        }
        let timer_up = rs_cb_sb_timer_elapsed(addr_of_mut!(murod_attack_timer));
        let count_l = rs_cb_sb_boss_target_list_build(owner(self_), list.as_mut_ptr(), addr_of_mut!(murod_threat_table) as *mut boss_threat);
        if rs_cb_sb_ai_count_attackers(self_) > 1 && rs_cb_sb_timer_remaining(addr_of_mut!(murod_leap_timer)) > 5000 {
            rs_cb_sb_timer_set(addr_of_mut!(murod_leap_timer), 5000);
        }
        if timer_up || target.is_null() {
            murod_target_handle = rs_cb_sb_boss_target_list_pick(list.as_mut_ptr(), count_l,
                                                                 addr_of_mut!(murod_threat_table) as *mut boss_threat,
                                                                 murod_target_handle, false, 0);
            if murod_target_handle != -1 {
                target = living_from_handle(murod_target_handle);
                rs_murod_set_attack_timer(5000, 15000);
            } else {
                return 0;
            }
        }
        if rs_cb_sb_timer_elapsed(addr_of_mut!(murod_leap_timer)) && rs_murod_start_leap(self_) {
            return 1;
        }
        if rs_cb_sb_timer_elapsed(addr_of_mut!(murod_heal_timer)) && rs_murod_try_self_heal(self_) {
            return 1;
        }
        if rs_cb_sb_timer_elapsed(addr_of_mut!(murod_spell_timer)) {
            rs_cb_sb_timer_set(addr_of_mut!(murod_spell_timer), 15000);
            let index = rs_cb_sb_boss_target_list_find(list.as_mut_ptr(), count_l, murod_target_handle);
            if index != -1 {
                let flags = (*list.as_mut_ptr().offset(index as isize)).flags;
                if flags & 1 != 0 && flags & 8 == 0 {
                    rs_murod_cast_spell(self_, 8, target);
                    return 1;
                }
                if flags & 0x10 == 0 {
                    rs_murod_cast_spell(self_, 7, target);
                    return 1;
                }
            }
        }
        let fireballs = rs_cb_sb_fx_count_spells_1a_1d_4e();
        let r = rs_cb_sb_frand();
        let spell;
        if rs_cb_sb_has_status(target, STATUS_PARALYZE) {
            spell = if fireballs == 0 && r < 0.5 { 0x1a } else { 0xf };
        } else if r < 0.6 && murod_action22_count < 2 {
            spell = 0x22;
        } else if fireballs == 0 && r < 0.6 {
            spell = 0x1a;
        } else {
            spell = 0xf;
        }
        rs_murod_cast_spell(self_, spell, target);
        if spell == 0x22 {
            murod_action22_count += 1;
        } else {
            murod_action22_count = 0;
        }
        1
    }

    /// 0x4c5a30.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_set_attack_timer(min_ms: i32, max_ms: i32) {
        count(C_MUROD_SET_ATTACK_TIMER);
        let ms = maths::random_timeout(min_ms, max_ms, rs_cb_sb_frand());
        rs_cb_sb_timer_set(addr_of_mut!(murod_attack_timer), ms);
    }

    /// 0x4c5a60.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_ai_frame(self_: *mut ai_state) {
        count(C_MUROD_AI_FRAME);
        let result = rs_murod_ai_select_action(self_);
        if result != 0 {
            let mut target = living_from_handle(murod_target_handle);
            fld!(ch_combat(owner(self_)), CB_TARGET, i32) = murod_target_handle;
            if !target.is_null() && hidden(target) {
                target = null_mut();
            }
            let sub = fld!(self_, AI_SUBMODE, i32);
            if sub == AIS_MUROD_LEAP || sub == AIS_MUROD_ARRIVE || !target.is_null() {
                if result == 3 {
                    rs_cb_sb_ai_combat_approach(self_, target);
                }
                match fld!(self_, AI_SUBMODE, i32) {
                    -1 => {}
                    AIS_CLOSE_COMBAT => rs_cb_sb_ai_combat_melee_attack(self_, target),
                    AIS_GET_CLOSE | AIS_GET_FAR => rs_cb_sb_ai_combat_close_in(self_, target),
                    AIS_MUROD_LEAP => rs_murod_ai_leap(self_),
                    AIS_MUROD_ARRIVE => rs_murod_end_move(self_),
                    _ => {}
                }
                return;
            }
        }
        rs_cb_sb_ai_go_idle(self_);
    }

    /// 0x4c5b70. boss_target_filter_dispatch case 0xb7. As in the C++ the handle is read before the NULL test.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_filter_target(_boss: *mut Character, t: *mut boss_target) {
        count(C_MUROD_FILTER_TARGET);
        let ch = (*t).character;
        let mut threat: *mut boss_threat = null_mut();
        for i in 0..BOSS_MAX_THREATS {
            if murod_threat_table[i].handle == fld!(ch, CH_HANDLE, i32) {
                threat = addr_of_mut!(murod_threat_table[i]);
                break;
            }
        }
        if ch.is_null() {
            return;
        }
        if rs_cb_sb_has_status((*t).character, STATUS_PARALYZE) {
            (*t).flags |= 2;
        }
        if rs_cb_sb_has_status((*t).character, STATUS_FIREWALL) {
            (*t).flags |= 4;
        }
        if rs_cb_sb_has_status((*t).character, STATUS_BLIND) {
            (*t).flags |= 0x10;
        }
        if rs_cb_sb_has_status((*t).character, STATUS_SILENCE) {
            (*t).flags |= 8;
        }
        if !threat.is_null() && maths::quotient((*threat).threat[2], (*threat).threat[3]) > 0.25 {
            (*t).flags |= 1;
        }
    }

    // =================================================================================================================
    // The Murod Oni (game/unnamed_murod_oni_0x4c5c20.cpp)
    // =================================================================================================================

    /// 0x4c5c80. boss_ai_idle_dispatch case 0xb8.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_ai_idle(self_: *mut ai_state) {
        count(C_ONI_AI_IDLE);
        if rs_cb_sb_get_current_move(owner(self_)).is_null() && fld!(ch_combat(owner(self_)), CB_STATE, i32) != 0 {
            fld!(ch_combat(owner(self_)), CB_STATE, i32) = 0;
            return;
        }
        if (*oni()).engaged == 1 {
            (*oni()).current_move = null_mut();
            rs_cb_sb_ai_enter_combat(self_);
        }
    }

    /// 0x4c5cc0. One stage.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_boss_load(self_: *mut ai_state) {
        count(C_ONI_BOSS_LOAD);
        let g = oni();
        (*g).engaged = 1;
        rs_murod_oni_init_timers(owner(self_));
        (*g).target_handle = -1;
        (*g).saved_target_handle = -1;
        for i in 0..BOSS_MAX_THREATS {
            (*g).threat[i].handle = -1;
        }
        (*g).num_offense_points = 0;
        for i in 0..10 {
            let name = rs_cb_sb_offense_point_name(i);
            let tag = rs_cb_sb_find_mesh_tag(owner(self_), name);
            if tag != -1 {
                (*oni_offense_point((*g).num_offense_points)).tag = tag;
                (*g).num_offense_points += 1;
            }
        }
        rs_cb_sb_boss_ai_parse_table(cstr!("murod_oni_boss.tbl"), 1, addr_of_mut!((*g).moves) as *mut [boss_attack; 10],
                                     (*g).num_offense_points);
        rs_murod_oni_init_move_tables();
    }

    /// 0x4c5d80 (the binary's store order).
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_init_move_tables() {
        count(C_ONI_INIT_MOVE_TABLES);
        let m = addr_of_mut!((*oni()).moves) as *mut boss_attack;
        murod_oni_move_0 = m;
        murod_oni_move_1 = m.add(1);
        murod_oni_move_2 = m.add(2);
        murod_oni_move_3 = m.add(3);
        murod_oni_move_4 = m.add(4);
    }

    /// 0x4c5dc0 (the owner is not read).
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_init_timers(_c: *mut Character) {
        count(C_ONI_INIT_TIMERS);
        rs_cb_sb_timer_set(addr_of_mut!((*oni()).crowd_timer), 20000);
        rs_cb_sb_timer_set(addr_of_mut!((*oni()).timer_b), 5000);
    }

    /// 0x4c5de0. 0 no target, 3 a new move, 5 keep the current move.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_ai_select_action(self_: *mut ai_state) -> i32 {
        count(C_ONI_SELECT_ACTION);
        let g = oni();
        let mut list: [boss_target; 6] = [boss_target { character: null_mut(), dist: 0.0, score: 0.0, flags: 0 }; 6];
        let mut target = living_from_handle((*g).target_handle);
        if !target.is_null() && hidden(target) {
            target = null_mut();
        }
        let busy = rs_cb_sb_combat_is_busy(owner(self_));
        if target.is_null() {
            (*g).current_move = null_mut();
            murod_oni_248c000 = 0;
        }
        if busy {
            return if (*g).current_move.is_null() { 0 } else { 5 };
        }
        if !(*g).current_move.is_null() {
            return 5;
        }
        let timer_up = rs_cb_sb_timer_elapsed(addr_of_mut!((*g).attack_timer));
        rs_murod_oni_update_offense_points(owner(self_));
        let table = addr_of_mut!((*g).threat) as *mut boss_threat;
        let n = rs_cb_sb_boss_target_list_build(owner(self_), list.as_mut_ptr(), table);
        let attackers = rs_cb_sb_ai_count_attackers(self_);
        if rs_cb_sb_timer_elapsed(addr_of_mut!((*g).crowd_timer)) && attackers > 1 {
            (*g).current_move = murod_oni_move_4;
            rs_cb_sb_timer_set(addr_of_mut!((*g).crowd_timer), 20000);
            return 3;
        }
        if rs_cb_sb_timer_elapsed(addr_of_mut!((*g).timer_b)) {
            let handle = rs_cb_sb_boss_target_list_pick(list.as_mut_ptr(), n, table, (*g).target_handle, false, 4);
            if handle != -1 && rs_cb_sb_frand() < 0.3 {
                (*g).saved_target_handle = (*g).target_handle;
                (*g).target_handle = handle;
                (*g).current_move = murod_oni_move_2;
                // FIXED_BUILD: G252 MurodBackBiteTimer (timer_b re-armed: 5 s between switches).
                rs_cb_sb_timer_set(addr_of_mut!((*g).timer_b), 5000);
                return 3;
            }
        }
        if !timer_up && !target.is_null() {
            if (*g).saved_target_handle != -1 {
                (*g).target_handle = (*g).saved_target_handle;
                (*g).saved_target_handle = -1;
            }
        } else {
            (*g).target_handle = rs_cb_sb_boss_target_list_pick(list.as_mut_ptr(), n, table, (*g).target_handle, false, 0);
            if (*g).target_handle != -1 {
                rs_murod_oni_set_attack_timer(10000, 20000);
            } else {
                return 0;
            }
        }
        let r = rs_cb_sb_frand();
        (*g).current_move = if r < 0.3 {
            murod_oni_move_1
        } else if r < 0.6 {
            murod_oni_move_3
        } else {
            murod_oni_move_0
        };
        3
    }

    /// 0x4c6010 (as pyrul_update_attack_points).
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_update_offense_points(c: *mut Character) {
        count(C_ONI_UPDATE_OFFENSE_POINTS);
        let mut i = 0;
        while i < (*oni()).num_offense_points {
            let pt = oni_offense_point(i);
            let mut orient = matrix::default();
            let mut pos = vector3::default();
            rs_cb_sb_bone_world_transform(c, (*pt).tag, ch_orient(c), ch_pos(c), &mut orient, &mut pos);
            (*pt).dir = orient.uvec;
            (*pt).pos = add3(pos, *ch_centre(c));
            i += 1;
        }
    }

    /// 0x4c60b0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_set_attack_timer(min_ms: i32, max_ms: i32) {
        count(C_ONI_SET_ATTACK_TIMER);
        let ms = maths::random_timeout(min_ms, max_ms, rs_cb_sb_frand());
        rs_cb_sb_timer_set(addr_of_mut!((*oni()).attack_timer), ms);
    }

    /// 0x4c60e0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_ai_frame(self_: *mut ai_state) {
        count(C_ONI_AI_FRAME);
        let result = rs_murod_oni_ai_select_action(self_);
        if result == 0 {
            rs_cb_sb_ai_go_idle(self_);
            return;
        }
        let target = living_from_handle((*oni()).target_handle);
        fld!(ch_combat(owner(self_)), CB_TARGET, i32) = (*oni()).target_handle;
        if target.is_null() || hidden(target) {
            rs_cb_sb_ai_go_idle(self_);
            return;
        }
        if result == 3 {
            rs_cb_sb_ai_combat_approach(self_, target);
        }
        match fld!(self_, AI_SUBMODE, i32) {
            AIS_CLOSE_COMBAT => rs_cb_sb_ai_combat_melee_attack(self_, target),
            AIS_GET_CLOSE | AIS_GET_FAR => rs_cb_sb_ai_combat_close_in(self_, target),
            _ => {}
        }
    }

    /// 0x4c6190. boss_target_filter_dispatch case 0xb8: 1 an attacker whose char_info lacks flag 0x10; 2 attacking
    /// (or sub-mode 0x16) the boss; 4 in move 2's cone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_evaluate_target(boss: *mut Character, t: *mut boss_target) {
        count(C_ONI_EVALUATE_TARGET);
        let ch = (*t).character;
        if ch.is_null() {
            return;
        }
        if fld!(ch_info(ch), CI_FLAGS, u32) & 0x10 == 0 && rs_cb_sb_ai_is_attacking(ch_ai((*t).character)) {
            (*t).flags |= 1;
        }
        if rs_cb_sb_ai_is_attacking(ch_ai((*t).character)) || rs_cb_sb_ai_is_combat_sub16(ch_ai((*t).character)) {
            if fld!((*t).character, CH_AI + AI_TARGET, i32) == fld!(boss, CH_HANDLE, i32) {
                (*t).flags |= 2;
            }
        }
        if rs_murod_oni_offense_point_reaches((*t).character, murod_oni_move_2) {
            (*t).flags |= 4;
        }
    }

    /// 0x4c6230 (as machival_offense_point_reaches).
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_offense_point_reaches(c: *mut Character, mv: *mut boss_attack) -> bool {
        count(C_ONI_OFFENSE_POINT_REACHES);
        let pt = oni_offense_point((*mv).offense_point);
        let cp = *ch_pos(c);
        let mut d = vector3 { x: cp.x - (*pt).pos.x, y: 0.0, z: cp.z - (*pt).pos.z };
        if rs_cb_sb_normalize_safe_length(&mut d) > (*mv).range_max {
            return false;
        }
        let dir = (*pt).dir;
        if maths::dot([d.x, d.y, d.z], [dir.x, dir.y, dir.z]) < (*mv).cos_max_angle {
            return false;
        }
        true
    }

    /// 0x4c62d0. The move index 0..4, -1 none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_get_attack_kind(_c: *mut Character) -> i32 {
        count(C_ONI_GET_ATTACK_KIND);
        let cur = (*oni()).current_move;
        if cur.is_null() {
            return -1;
        }
        if cur == murod_oni_move_0 {
            return 0;
        }
        if cur == murod_oni_move_1 {
            return 1;
        }
        if cur == murod_oni_move_2 {
            return 2;
        }
        if cur == murod_oni_move_3 {
            return 3;
        }
        if cur == murod_oni_move_4 {
            4
        } else {
            -1
        }
    }

    /// 0x4c6330. The members of cur_character's group within the current move's range (horizontally) whose defence
    /// fails. `area_hits[5]` is not bounded in the C++ (a group holds six): the same address, the event counted.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_collect_area_hits(c: *mut Character) -> bool {
        count(C_ONI_COLLECT_AREA_HITS);
        let g = oni();
        (*g).area_hit_count = 0;
        let group = fld!(ch_ai(cur_character), AI_GROUP, *mut u8);
        if !group.is_null() {
            let mut i = 0;
            while i < fld!(group, GRP_COUNT, i32) {
                let members = group.add(GRP_MEMBERS) as *mut i32;
                let t = living_from_handle(*members.offset(i as isize));
                if !t.is_null() {
                    let tp = *ch_pos(t);
                    let cp = *ch_pos(c);
                    let mut d = vector3 { x: tp.x - cp.x, y: 0.0, z: tp.z - cp.z };
                    if rs_cb_sb_normalize_safe_length(&mut d) <= (*(*g).current_move).range_max
                        && rs_cb_sb_combat_test_defense(ch_combat(c), ch_combat(t))
                    {
                        let k = (*g).area_hit_count;
                        if k >= 5 {
                            count(EV_ONI_AREA_HITS);
                        }
                        (*g).area_hit_count = k + 1;
                        *(addr_of_mut!((*g).area_hits) as *mut i32).offset(k as isize) = *members.offset(i as isize);
                    }
                }
                i += 1;
            }
        }
        (*g).area_hit_count > 0
    }

    /// 0x4c6410.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_apply_area_hits(c: *mut Character) {
        count(C_ONI_APPLY_AREA_HITS);
        let g = oni();
        let mut i = 0;
        while i < (*g).area_hit_count {
            let t = living_from_handle(*(addr_of_mut!((*g).area_hits) as *mut i32).offset(i as isize));
            if !t.is_null() {
                rs_cb_sb_combat_resolve_hit_vs(ch_combat(c), ch_combat(t));
            }
            i += 1;
        }
    }

    /// 0x4c6460. boss_attack_stuns_dispatch case 0xb8: move 3 stuns.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_move_is_kick() -> bool {
        count(C_ONI_MOVE_IS_KICK);
        (*oni()).current_move == murod_oni_move_3
    }

    /// Folded (empty_function). boss_ai_unload case 0xb8.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_unload() {
        count(C_ONI_UNLOAD);
    }

    /// Folded (empty_function). boss_ai_check_stage case 0xb8.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_check_stage(_self: *mut ai_state) {
        count(C_ONI_CHECK_STAGE);
    }

    /// Folded (empty_function). boss_attack_trigger_dispatch case 0xb8.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_fire_attack(_boss: *mut Character, _target: *mut Character) {
        count(C_ONI_FIRE_ATTACK);
    }

    /// Folded (ls_test_use: xor al, al). boss_cast_special_dispatch case 0xb8.
    #[no_mangle]
    pub unsafe extern "C" fn rs_murod_oni_cast_special(_c: *mut Character, _anim: i32) -> bool {
        count(C_ONI_CAST_SPECIAL);
        false
    }

    // =================================================================================================================
    // The Giant Salamanka (game/unnamed_giant_salamanka_0x4c8030.cpp)
    // =================================================================================================================

    /// 0x4c80a0. 1-3 only.
    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_gs_stage() {
        count(C_CMD_GS_STAGE);
        rs_cb_sb_process_command(ARG_INT as i32); console_stop!();
        if arg_type & ARG_INT != 0 && command_argument_int > 0 && command_argument_int < 4 {
            (*gs()).forced_stage = command_argument_int;
        }
    }

    /// 0x4c8100.
    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_gsal_combat() {
        count(C_CMD_GSAL_COMBAT);
        (*gs()).combat_enabled = 1;
        rs_cb_sb_print_to_console(cstr!("Setting gsal's ai state to combat\n"), 0);
    }

    /// 0x4c8120. The eight non-run locomotion slots get one anim.
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_set_locomotion_anims(c: *mut Character, anim: i32) {
        count(C_SET_LOCOMOTION_ANIMS);
        fld!(c, CH_ANIM_STAND, i32) = anim;
        fld!(c, CH_ANIM_NORM_WALK, i32) = anim;
        fld!(c, CH_ANIM_READY, i32) = anim;
        fld!(c, CH_ANIM_WALK, i32) = anim;
        fld!(c, CH_ANIM_STAND_HURT, i32) = anim;
        fld!(c, CH_ANIM_NORM_WALK_HURT, i32) = anim;
        fld!(c, CH_ANIM_READY_HURT, i32) = anim;
        fld!(c, CH_ANIM_WALK_HURT, i32) = anim;
    }

    /// The three placements: the stage's walk anim and its navpoint (position and heading).
    unsafe fn place_boss(c: *mut Character, anim: *const c_char, nav_name: *const c_char) {
        let a = rs_cb_sb_charinfo_find_anim(ch_info(c), anim);
        rs_character_set_locomotion_anims(c, a);
        let nav = rs_cb_sb_navpoint_find(nav_name);
        if !nav.is_null() {
            *ch_pos(c) = *(nav.add(NAV_POS) as *mut vector3);
            rs_cb_sb_set_from_angles(ch_orient(c), 0.0, 0.0, fld!(nav, NAV_HEADING, f32));
        }
    }

    /// 0x4c8160. Stage 1: "walk" and "$boss1".
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_place_boss1(c: *mut Character) {
        count(C_GSAL_PLACE_BOSS1);
        place_boss(c, cstr!("walk"), cstr!("$boss1"));
    }

    /// 0x4c81c0.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_place_boss2(c: *mut Character) {
        count(C_GSAL_PLACE_BOSS2);
        place_boss(c, cstr!("walk2"), cstr!("$boss2"));
    }

    /// 0x4c8220.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_place_boss3(c: *mut Character) {
        count(C_GSAL_PLACE_BOSS3);
        place_boss(c, cstr!("walk3"), cstr!("$boss3"));
    }

    /// 0x4c8280. For each move "stage<N>_flinch_<kind>". The C++'s `if (m->action == NULL) continue;` never advances
    /// the list (D6901, a hang in the original); clang removes that endless loop (C++ forward progress), so the 64-bit
    /// build reads through the NULL action instead: the Rust does the same read (a crash in both). The stage index is
    /// not bounded (the same address through a raw pointer; the event counted). The C++'s message for a bad kind goes
    /// into a local buffer that nothing reads: not formatted here.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_set_flinch(moves: *mut u8) {
        count(C_GSAL_SET_FLINCH);
        let mut m = moves;
        while !m.is_null() {
            let action = fld!(m, MV_ACTION, *const c_char);
            let digit: [c_char; 2] = [core::ptr::read_volatile((action as usize + 5) as *const c_char), 0];
            let stage = atoi(digit.as_ptr()) - 1;
            if !(0..3).contains(&stage) {
                count(EV_GSAL_FLINCH);
            }
            let p = action.add(14);
            let g = gs();
            let slot = if _stricmp(p, cstr!("area")) == 0 {
                addr_of_mut!((*g).flinch_area) as *mut *mut u8
            } else if _stricmp(p, cstr!("status")) == 0 {
                addr_of_mut!((*g).flinch_status) as *mut *mut u8
            } else if _stricmp(p, cstr!("left")) == 0 {
                addr_of_mut!((*g).flinch_left) as *mut *mut u8
            } else if _stricmp(p, cstr!("right")) == 0 {
                addr_of_mut!((*g).flinch_right) as *mut *mut u8
            } else if _stricmp(p, cstr!("front")) == 0 {
                addr_of_mut!((*g).flinch_front) as *mut *mut u8
            } else {
                null_mut()
            };
            if !slot.is_null() {
                *slot.offset(stage as isize) = m;
            }
            m = fld!(m, MV_NEXT, *mut u8);
        }
    }

    /// 0x4c83a0. Three stages of moves; each stage enables some of its eight moves.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_boss_load(self_: *mut ai_state) {
        count(C_GSAL_BOSS_LOAD);
        let g = gs();
        core::ptr::write_bytes(g as *mut u8, 0, size_of::<giant_salamanka_boss>());
        (*g).combat_enabled = 0;
        (*g).stage2_reached = 0;
        (*g).stage2_ack = 0;
        (*g).stage3_reached = 0;
        (*g).stage3_ack = 0;
        (*g).stage = 1;
        (*g).forced_stage = 0;
        rs_cb_sb_timer_set(addr_of_mut!((*g).attack_timer), 0);
        rs_giant_salamanka_place_boss1(owner(self_));
        for i in 0..BOSS_MAX_THREATS {
            (*g).threat[i].handle = -1;
        }
        (*g).num_offense_points = 0;
        for i in 0..10 {
            let name = rs_cb_sb_offense_point_name(i);
            let tag = rs_cb_sb_find_mesh_tag(owner(self_), name);
            if tag != -1 {
                (*gsal_offense_point((*g).num_offense_points)).tag = tag;
                (*g).num_offense_points += 1;
            }
        }
        rs_cb_sb_boss_ai_parse_table(cstr!("gsal_boss.tbl"), 3, addr_of_mut!((*g).moves) as *mut [boss_attack; 10],
                                     (*g).num_offense_points);
        (*g).stage_move_id = [0xa7, 0xac, 0xaf];
        (*g).missile_tag = rs_cb_sb_find_mesh_tag(owner(self_), cstr!("$missile"));
        let moves4 = fld!(ch_info(owner(self_)), CI_MOVES + 4 * 8, *mut u8);
        rs_giant_salamanka_set_flinch(moves4);
        for i in [6, 4, 3, 2, 1, 0] {
            (*g).stage1_attacks[i] = 1;
        }
        for i in [7, 5, 3, 2, 0] {
            (*g).stage2_attacks[i] = 1;
        }
        for i in [7, 6, 5, 2, 0] {
            (*g).stage3_attacks[i] = 1;
        }
        fld!(owner(self_), CH_FLAGS, u32) |= CF_COMBAT_READY;
    }

    /// 0x4c8540. boss_ai_unload case 0xac (nothing loads the bitmap).
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_free_bitmap() {
        count(C_GSAL_FREE_BITMAP);
        if giant_salamanka_bitmap >= 0 {
            rs_cb_sb_bm_release(giant_salamanka_bitmap);
            giant_salamanka_bitmap = -1;
        }
    }

    /// 0x4c8560. The HP thresholds 2/3 and 1/3 only arm the "reached" byte; the stage changes when the level script
    /// has acknowledged it. At HP <= 0 in a cutscene: idle and CF_HIDDEN.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_check_stage(self_: *mut ai_state) {
        count(C_GSAL_CHECK_STAGE);
        let g = gs();
        if (*g).forced_stage != 0 {
            if (*g).stage != (*g).forced_stage {
                match (*g).forced_stage {
                    1 => {
                        (*g).stage = 1;
                        rs_giant_salamanka_place_boss1(owner(self_));
                    }
                    2 => {
                        (*g).stage = 2;
                        rs_giant_salamanka_place_boss2(owner(self_));
                    }
                    3 => {
                        (*g).stage = 3;
                        rs_giant_salamanka_place_boss3(owner(self_));
                    }
                    _ => (*g).stage = 0,
                }
            }
        } else {
            let o = owner(self_);
            let hp = fld!(o, CH_HP, f32);
            let frac = hp / rs_cb_sb_get_max_stat(o, 0) as f32;
            if frac < 0.3333 {
                if (*g).stage == 2 {
                    if (*g).stage3_reached == 0 {
                        (*g).stage3_reached = 1;
                        (*g).stage3_ack = 0;
                    } else if (*g).stage3_ack == 1 {
                        (*g).stage = 3;
                        rs_giant_salamanka_place_boss3(owner(self_));
                    }
                }
            } else if frac < 0.6667 {
                if (*g).stage == 1 {
                    if (*g).stage2_reached == 0 {
                        (*g).stage2_reached = 1;
                        (*g).stage2_ack = 0;
                    } else if (*g).stage2_ack == 1 {
                        (*g).stage = 2;
                        rs_giant_salamanka_place_boss2(owner(self_));
                    }
                }
            }
        }
        let o = owner(self_);
        if fld!(o, CH_HP, f32) <= 0.0 && game_flags & GF_CUTSCENE != 0 && !hidden(o) {
            rs_cb_sb_ai_go_idle(self_);
            fld!(owner(self_), CH_FLAGS, u32) |= CF_HIDDEN;
        }
    }

    /// Folded (empty_function). boss_ai_idle_dispatch case 0xac.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_ai_idle(_self: *mut ai_state) {
        count(C_GSAL_AI_IDLE);
    }

    /// 0x4c86b0. Gated by the combat flag; the attack runs on the AI record's own target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_ai_frame(self_: *mut ai_state) {
        count(C_GSAL_AI_FRAME);
        let g = gs();
        if (*g).combat_enabled != 1 {
            return;
        }
        let mut t = living_from_handle(fld!(self_, AI_TARGET, i32));
        if !t.is_null() && hidden(t) {
            t = null_mut();
        }
        let stage = (*g).stage;
        if !(1..=3).contains(&stage) {
            count(EV_GSAL_STAGE);
        }
        let mut move_id = *(addr_of_mut!((*g).stage_move_id) as *mut i32).offset(stage as isize - 1);
        match rs_giant_salamanka_ai_select_action(self_) {
            0 => rs_cb_sb_ai_go_idle(self_),
            1 => {}
            2 | 3 => {
                if (*g).target_handle != fld!(self_, AI_TARGET, i32) {
                    fld!(self_, AI_TARGET, i32) = (*g).target_handle;
                    fld!(ch_combat(owner(self_)), CB_TARGET, i32) = fld!(self_, AI_TARGET, i32);
                    t = living_from_handle(fld!(self_, AI_TARGET, i32));
                }
                move_id = (*(*g).current_move).variation;
            }
            4 => return,
            _ => {}
        }
        match fld!(self_, AI_SUBMODE, i32) {
            AIS_CLOSE_COMBAT => {
                fld!(self_, AI_ATTACK_RANGE, f32) = fld!(ch_info(owner(self_)), CI_ATTACK_RADIUS, f32);
                if t.is_null() {
                    rs_cb_sb_ai_go_idle(self_);
                    return;
                }
                ai_move_flags |= 4;
                rs_cb_sb_combat_update(owner(self_), move_id);
                rs_cb_sb_ai_claim_attack_slot(ch_ai(t), t, owner(self_), 0, -1);
                rs_cb_sb_ai_claim_attack_slot(self_, owner(self_), t, 0, -1);
                rs_cb_sb_ai_alert_guards(ch_ai(t), owner(self_));
            }
            AIS_GET_CLOSE => {
                rs_cb_sb_ai_set_mode(self_, AI_STATE_COMBAT, AIS_CLOSE_COMBAT);
            }
            _ => {}
        }
    }

    /// 0x4c87e0. 2 a spell move, 3 a melee move, 4 nothing, 5 busy. Candidates: the living threat records scored
    /// 5 - (3 * threat[0] + threat[1]), then party-type entities scored 5 (at most five), a weighted pick; then one of
    /// the stage's enabled moves whose offense point sees the target's centre inside its cone and range.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_ai_select_action(self_: *mut ai_state) -> i32 {
        count(C_GSAL_SELECT_ACTION);
        let g = gs();
        // `cand[5]` / `cum[5]` in the C++: the living-list loop stores before its `count >= 5` test, so a sixth
        // candidate (five threat records and a party entity not among them) writes past both stack arrays. Six here,
        // the event counted.
        let mut cand_h = [0i32; 6];
        let mut cand_s = [0f32; 6];
        let mut cum = [0f32; 6];
        let mut moves = [0i32; 10];
        let o = owner(self_);
        if rs_cb_sb_combat_is_busy(o) {
            return 5;
        }
        let mut n: usize = 0;
        for i in 0..BOSS_MAX_THREATS {
            if (*g).threat[i].handle == -1 {
                continue;
            }
            if fld!(living_from_handle((*g).threat[i].handle), CH_FLAGS, u32) & CF_DEAD != 0 {
                continue;
            }
            cand_h[n] = (*g).threat[i].handle;
            cand_s[n] = maths::gsal_score((*g).threat[i].threat[0], (*g).threat[i].threat[1]);
            n += 1;
        }
        let head = living_list_head();
        let mut c = fld!(head, CH_LIVE_NEXT, *mut Character);
        while c != head {
            if fld!(c, CH_TYPE, i32) == 7 && !cand_h[..n].contains(&fld!(c, CH_HANDLE, i32)) {
                if n >= 5 {
                    count(EV_GSAL_CANDIDATES);
                }
                cand_h[n] = fld!(c, CH_HANDLE, i32);
                cand_s[n] = 5.0;
                n += 1;
                if n >= 5 {
                    break;
                }
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        if n == 0 {
            (*g).current_move = null_mut();
            return 4;
        }
        let mut sum = 0.0f32;
        for i in 0..n {
            sum += cand_s[i];
            cum[i] = sum;
        }
        for v in cum.iter_mut().take(n) {
            *v /= sum;
        }
        let r = rs_cb_sb_frand();
        let mut pick: i32 = -1;
        for (i, &v) in cum.iter().enumerate().take(n) {
            if r <= v {
                pick = i as i32;
                break;
            }
        }
        if pick == -1 {
            pick = 0;
        }
        let mut i = 0;
        while i < (*g).num_offense_points {
            let pt = gsal_offense_point(i);
            let mut orient = matrix::default();
            let mut pos = vector3::default();
            rs_cb_sb_bone_world_transform(owner(self_), (*pt).tag, ch_orient(owner(self_)), ch_pos(owner(self_)), &mut orient, &mut pos);
            (*pt).dir = orient.uvec;
            (*pt).pos = add3(pos, *ch_centre(owner(self_)));
            i += 1;
        }
        let handle = cand_h[pick as usize];
        let t = living_from_handle(handle);
        if t.is_null() {
            (*g).current_move = null_mut();
            return 4;
        }
        let mut num_moves: usize = 0;
        for k in 0..BOSS_MAX_OFFENSE_POINTS {
            let m = gsal_stage_row().add(k);
            if (*m).enabled == 0 {
                continue;
            }
            if (*m).spell == SPELL_GSAL_TIMED && !rs_cb_sb_timer_elapsed(addr_of_mut!((*g).attack_timer)) {
                continue;
            }
            let d = sub3(add3(*ch_pos(t), *ch_centre(t)), (*gsal_offense_point((*m).offense_point)).pos);
            let (dx, dz) = (d.x, d.z);
            let pt = gsal_offense_point((*m).offense_point);
            let dist = maths::hdist(dx, dz);
            if maths::in_cone(dx, dz, (*pt).dir.x, (*pt).dir.z, dist, (*m).cos_max_angle) && dist < (*m).range_max
                && dist > (*m).range_min
            {
                moves[num_moves] = k as i32;
                num_moves += 1;
            }
        }
        if num_moves == 0 {
            (*g).current_move = null_mut();
            return 4;
        }
        let pick = if num_moves == 1 { moves[0] } else { moves[(rs_cb_sb_rand() % num_moves as i32) as usize] };
        if pick >= 0 {
            (*g).target_handle = handle;
            (*g).current_move = gsal_stage_row().offset(pick as isize);
            return ((*(*g).current_move).spell == -1) as i32 + 2;
        }
        (*g).current_move = null_mut();
        4
    }

    /// 0x4c8b30. character_perform_spell_cast's missile origin for the boss.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_get_missile_bone(c: *mut Character, orient: *mut matrix, pos: *mut vector3) {
        count(C_GSAL_GET_MISSILE_BONE);
        rs_cb_sb_bone_world_transform(c, (*gs()).missile_tag, ch_orient(c), ch_pos(c), orient, pos);
    }

    /// 0x4c8b60. boss_cast_special_dispatch case 0xac (the arguments are not read).
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_move_has_spell(_handle: i32, _anim: i32) -> bool {
        count(C_GSAL_MOVE_HAS_SPELL);
        let cur = (*gs()).current_move;
        !cur.is_null() && (*cur).spell != -1
    }

    /// 0x4c8b80. boss_attack_trigger_dispatch case 0xac: the move's spell as a missile from the "$missile" bone;
    /// spell 0x38 then waits 5 s.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_fire_attack(boss: *mut Character, target: *mut Character) {
        count(C_GSAL_FIRE_ATTACK);
        let g = gs();
        if (*g).current_move.is_null() || (*(*g).current_move).spell == -1 {
            return;
        }
        let mut orient = matrix::default();
        let mut pos = vector3::default();
        rs_giant_salamanka_get_missile_bone(boss, &mut orient, &mut pos);
        rs_cb_sb_fx_create_missile((*(*g).current_move).spell, &pos, &orient, fld!(boss, CH_HANDLE, i32), fld!(target, CH_HANDLE, i32));
        if (*(*g).current_move).spell == SPELL_GSAL_TIMED {
            rs_cb_sb_timer_set(addr_of_mut!((*g).attack_timer), 5000);
        }
    }

    /// 0x4c8c00. boss_attack_stuns_dispatch case 0xac: +Push:.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_move_pushes() -> bool {
        count(C_GSAL_MOVE_PUSHES);
        let cur = (*gs()).current_move;
        !cur.is_null() && (*cur).flags & BOSS_ATTACK_PUSH != 0
    }

    /// 0x4c8c20. boss_attack_knocks_down_dispatch case 0xac: +Trip:.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_move_knocks_down() -> bool {
        count(C_GSAL_MOVE_KNOCKS_DOWN);
        let cur = (*gs()).current_move;
        !cur.is_null() && (*cur).flags & BOSS_ATTACK_TRIP != 0
    }

    /// 0x4c8c40 (an int return). The current move's range + 1 from its offense point (horizontal), or without a move
    /// the char_info attack radius by the edges.
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_target_in_reach(boss: *mut Character, target: *mut Character) -> i32 {
        count(C_GSAL_TARGET_IN_REACH);
        let cur = (*gs()).current_move;
        let reach;
        let dist;
        if !cur.is_null() {
            reach = (*cur).range_max + 1.0;
            let pt = (*gsal_offense_point((*cur).offense_point)).pos;
            let tp = *ch_pos(target);
            dist = maths::hdist(tp.x - pt.x, tp.z - pt.z);
        } else {
            reach = fld!(ch_info(boss), CI_ATTACK_RADIUS, f32);
            dist = rs_cb_sb_distance_between_edges(boss, target, true, -1);
        }
        if reach > dist {
            1
        } else {
            0
        }
    }

    /// 0x4c8cc0. boss_stage_attack_enabled_dispatch case 0xac (the index is not bounded, as in the C++).
    #[no_mangle]
    pub unsafe extern "C" fn rs_giant_salamanka_stage_attack_enabled(index: i32) -> bool {
        count(C_GSAL_STAGE_ATTACK_ENABLED);
        let g = gs();
        let row = match (*g).stage {
            1 => addr_of_mut!((*g).stage1_attacks) as *mut u8,
            2 => addr_of_mut!((*g).stage2_attacks) as *mut u8,
            3 => addr_of_mut!((*g).stage3_attacks) as *mut u8,
            _ => return false,
        };
        *row.offset(index as isize) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn timeout_product_in_f64() {
        assert_eq!(random_timeout(5000, 15000, 0.0), 5000);
        let found = (0..32768u32).any(|k| {
            let f = k as f32 / 32768.0;
            random_timeout(10000, 20000, f) != 10000 + (f * 10000.0f32) as i32
                || random_timeout(0, 30000, f) != (f * 30000.0f32) as i32
        });
        assert!(found, "the f32 product never differs: the test does not see the evaluation width");
    }

    #[test]
    fn leap_tint_and_alpha() {
        assert_eq!(leap_tint(73.0), 0.0);
        assert_eq!(leap_tint(85.0), 1.0);
        assert_eq!(leap_tint(79.0), (6.0f64 / 12.0) as f32);
        // the double constant 1/12, not the float one
        let found = (0..2000).any(|i| {
            let t = 73.0 + i as f32 * 0.0061;
            leap_tint(t) != ((t - 73.0) * (1.0f32 / 12.0)).clamp(0.0, 1.0)
        });
        assert!(found, "the f32 tint never differs: the test does not see the evaluation width");
        assert_eq!(leap_alpha(85.0), 255);
        assert_eq!(leap_alpha(86.0), 230); // 255 - (int)25.5
        assert_eq!(leap_alpha(100.0), 0);
        assert_eq!(leap_alpha(80.0), 255);
        assert_eq!(leap_alpha(f32::NAN), 0xff); // cvttsd2si's 0x80000000 through clang's clamp
    }

    #[test]
    fn quotients_unrounded() {
        // a quotient just below 0.8f in f64 that rounds to 0.8f in f32
        let found = (1..200000).any(|i| {
            let b = 1000.0 + i as f32 * 0.37;
            let a = b * 0.8;
            (quotient(a, b) < 0.8f32 as f64) != (a / b < 0.8f32)
        });
        assert!(found, "the f32 quotient never differs: the test does not see the evaluation width");
    }

    #[test]
    fn gsal_arithmetic() {
        assert_eq!(gsal_score(0.0, 0.0), 5.0);
        assert_eq!(gsal_score(-1.0, -2.0), 10.0);
        let found = (1..20000).any(|i| {
            let t0 = i as f32 * 0.37 - 3000.0;
            let t1 = i as f32 * 0.011;
            gsal_score(t0, t1) != 5.0 - (t0 * 3.0 + t1)
        });
        assert!(found, "the f32 score never differs");
        assert_eq!(hdist(3.0, 4.0), 5.0);
        assert!(in_cone(1.0, 0.0, 1.0, 0.0, 1.0, 0.5));
        assert!(!in_cone(1.0, 0.0, 1.0, 0.0, f32::NAN, 0.5));
        assert_eq!(dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
        assert_eq!(member_index(0.99997, 4.0), 3);
    }
}
