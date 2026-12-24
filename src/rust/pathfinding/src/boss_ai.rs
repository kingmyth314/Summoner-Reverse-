//! Round 3 of the parallel Rust port (2026-12-14): game/boss_ai.cpp (Sum.exe 0x4a04b0-0x4a363b), the shared boss
//! code: the species switches that forward to the per-boss units (load, unload, stage check, idle and combat frame,
//! the attack hooks of living_combat, the anim remaps, the dismounts), the threat tables, the boss target list, the
//! mount handling, two random helpers, the rider sound and the level page-in.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD defined; boss_species_mounted_stage takes the
//! FIXED_BUILD G32 form, which has no runtime switch). The float expressions of more than one operation are evaluated
//! in f64 and rounded where the C++ rounds, as read in the clang x64 object (2026-12-14):
//! - boss_threat_decay: `t0 - ft * t0 * 0.1f` (0.1f widened) and `t1 - ft * t1 * (1.0f / 60.0f)`, where the constant
//!   is the double quotient 1/60, not the float one;
//! - boss_target_list_pick: `sum -= t1 + t0`, `sum * 0.1f + 2.0f`, `w - (t0 * 3.0f + t1)`, each in f64 and rounded
//!   at the store; the x1.2, the sums and the divisions are one f32 operation each;
//! - rand_int_range: `frand() * (hi - lo)` in f64 (the int converted straight to double), truncated.
//!
//! All data stays C++'s. The Rust reaches it through `rs_ba_refs` (the glue's table of addresses: most per-boss
//! variables are macros onto fields of the bosses' state objects). Character, ai_state, living_combat, char_info,
//! pf_graph, ai_group and Player are read through byte offsets (static_asserts in
//! src/decomp/include/engine/rust/boss_ai_rust.h). Every call out of the unit goes through an `extern "C"` shim
//! `rs_cb_ba_*` (src/decomp/modern/rust_boss_ai.cpp); the per-boss functions are called by their C names, never
//! another module's Rust. Calls between the unit's own functions are plain Rust calls (counted as the callee's).
//!
//! Every export counts its calls in `rs_boss_ai_counters` (one slot per function, address order), then three event
//! slots: rand_weighted_index with n > 10 (the C++ writes past its 10-float array), boss_mount_pick_flee_point with a
//! size or layer outside pf_graphs[3][20], a serpent part index of 3 or more (serpent_part_busy has 3 entries). The
//! Rust keeps the C++'s reads at those indexes (raw pointers); only the array overrun of rand_weighted_index is not
//! copied (the Rust needs no array).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test (the f64 evaluation spots listed above).
pub mod maths {
    pub use crate::glue::cvtt;
    /// boss_threat_decay, threat[0]: `t0 - ft * t0 * 0.1f` in f64, rounded.
    #[inline]
    pub fn decay0(t0: f32, ft: f32) -> f32 {
        (t0 as f64 - ft as f64 * t0 as f64 * (0.1f32 as f64)) as f32
    }
    /// boss_threat_decay, threat[1]: `t1 - ft * t1 * (1.0f / 60.0f)`; the constant folds in double.
    #[inline]
    pub fn decay1(t1: f32, ft: f32) -> f32 {
        (t1 as f64 - ft as f64 * t1 as f64 * (1.0f64 / 60.0f64)) as f32
    }
    /// boss_target_list_pick: `sum -= t1 + t0` (f64, rounded at the store).
    #[inline]
    pub fn sum_sub(sum: f32, t0: f32, t1: f32) -> f32 {
        (sum as f64 - (t1 as f64 + t0 as f64)) as f32
    }
    /// `sum * 0.1f + 2.0f` (f64, rounded: the float w).
    #[inline]
    pub fn base_weight(sum: f32) -> f32 {
        (sum as f64 * (0.1f32 as f64) + 2.0) as f32
    }
    /// `w -= t0 * 3.0f + t1` (f64, rounded).
    #[inline]
    pub fn own_weight(w: f32, t0: f32, t1: f32) -> f32 {
        (w as f64 - (t0 as f64 * 3.0 + t1 as f64)) as f32
    }
    /// rand_int_range: `lo + (int)(frand() * (hi - lo))` (f64 product, truncated; the int sums wrap).
    #[inline]
    pub fn int_range(lo: i32, hi: i32, f: f32) -> i32 {
        lo.wrapping_add(cvtt(f as f64 * hi.wrapping_sub(lo) as f64))
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    // A small generator for the inputs (xorshift).
    fn gen(n: usize) -> impl Iterator<Item = (f32, f32, f32)> {
        let mut s = 0x2545f4914f6cdd1du64;
        (0..n).map(move |_| {
            let mut f = || {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                ((s >> 40) as f32 / 16777216.0 - 0.5) * 1000.0
            };
            (f(), f().abs() / 1000.0, f())
        })
    }
    // Each expression evaluated in f32 (the trap) differs from the 64-bit build's f64 form for some inputs, so these
    // functions must stay in f64.
    #[test]
    fn decay_is_f64() {
        let (mut d0, mut d1) = (0, 0);
        for (t, ft, _) in gen(20000) {
            if decay0(t, ft) != t - ft * t * 0.1f32 {
                d0 += 1;
            }
            if decay1(t, ft) != t - ft * t * (1.0f32 / 60.0f32) {
                d1 += 1;
            }
        }
        assert!(d0 > 0 && d1 > 0, "{d0} {d1}");
    }
    #[test]
    fn weights_are_f64() {
        let (mut a, mut b, mut c) = (0, 0, 0);
        for (x, _, y) in gen(20000) {
            let z = y * 0.37;
            if sum_sub(x, y, z) != x - (z + y) {
                a += 1;
            }
            if base_weight(x) != x * 0.1f32 + 2.0 {
                b += 1;
            }
            if own_weight(x, y, z) != x - (y * 3.0 + z) {
                c += 1;
            }
        }
        assert!(a > 0 && b > 0 && c > 0, "{a} {b} {c}");
    }
    #[test]
    fn int_range_truncates_in_f64() {
        assert_eq!(int_range(3000, 7000, 0.5), 5000);
        assert_eq!(int_range(-5, 5, 0.99996948), 4);
        // hi - lo wraps as an int, then converts to double
        assert_eq!(int_range(i32::MIN, i32::MAX, 0.0), i32::MIN);
        let mut d = 0;
        for k in 0..32768 {
            let f = k as f32 / 32768.0;
            if int_range(0, 100000007, f) != (f * 100000007i32 as f32) as i32 {
                d += 1;
            }
        }
        assert!(d > 0);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::c_char;
    use core::mem::{offset_of, size_of};
    use core::ptr::null_mut;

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
    pub struct matrix {
        _opaque: [u8; 0],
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
    pub struct boss_target {
        pub character: *mut Character,
        pub dist: f32,
        pub score: f32,
        pub flags: u32,
    }
    /// ai_score_target's query (0x28 bytes on the caller's stack).
    #[repr(C)]
    pub struct ai_target_query {
        pub self_: *mut Character,
        pub candidate: *mut Character,
        pub _unk08: i32,
        pub _pad14: i32,
        pub result: *mut Character,
        pub best: f32,
        pub _pad24: i32,
    }
    /// Opaque records read through byte offsets.
    #[repr(C)]
    pub struct Character {
        _opaque: [u8; 0],
    }
    #[repr(C)]
    pub struct ai_state {
        _opaque: [u8; 0],
    }
    #[repr(C)]
    pub struct living_combat {
        _opaque: [u8; 0],
    }
    #[repr(C)]
    pub struct char_info {
        _opaque: [u8; 0],
    }
    #[repr(C)]
    pub struct Player {
        _opaque: [u8; 0],
    }
    #[repr(C)]
    pub struct pf_graph {
        _opaque: [u8; 0],
    }
    /// The glue's table of addresses (engine/rust/boss_ai_rust.h, rs_ba_refs_t; the same order).
    #[repr(C)]
    pub struct rs_ba_refs_t {
        pub living_list: *mut Character,
        pub party_list: *mut Player,
        pub cur_character: *mut *mut Character,
        pub game_flags: *mut i32,
        pub level_filename: *const c_char,
        pub num_char_infos: *mut i32,
        pub char_infos: *mut char_info,
        pub size_heights: *const f32,
        pub size_radii: *mut f32,
        pub sound_timer: *mut GameTimer,
        pub lamp_glow_bitmap: *mut i32,
        pub pf_graphs: *mut pf_graph,
        pub serpent_part_busy: *mut *mut boss_attack,
        pub serpent_part_move: *mut i32,
        pub serpent_handle: *mut i32,
        pub serpent_timer_attack: *mut GameTimer,
        pub serpent_stage: *mut i32,
        pub tiger_stage: *mut i32,
        pub phoenix_stage: *mut i32,
        pub ghost_stage: *mut i32,
        pub threat: [*mut boss_threat; 11],
        pub cur_move: [*mut *mut boss_attack; 9],
    }

    const _: () = {
        assert!(size_of::<vector3>() == 12 && size_of::<vector2>() == 8 && size_of::<GameTimer>() == 4);
        assert!(size_of::<boss_attack>() == 0x20 && size_of::<boss_threat>() == 0x18);
        assert!(size_of::<boss_target>() == 0x18 && offset_of!(boss_target, dist) == 8 && offset_of!(boss_target, flags) == 0x10);
        assert!(size_of::<ai_target_query>() == 0x28 && offset_of!(ai_target_query, _unk08) == 0x10);
        assert!(offset_of!(ai_target_query, result) == 0x18 && offset_of!(ai_target_query, best) == 0x20);
        assert!(offset_of!(rs_ba_refs_t, threat) == 20 * 8 && size_of::<rs_ba_refs_t>() == 40 * 8);
    };

    // Character (obj base included), 64-bit offsets (boss_ai_rust.h's static_asserts).
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_ORIENT: usize = 0x48;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI: usize = 0x348;
    const CH_FRAMETIME: usize = 0x674;
    const CH_LAYER: usize = 0x6f0;
    const CH_MOUNT_LINK: usize = 0x74c;
    const CH_MOUNT_FLAGS: usize = 0x750;
    const CH_INFO: usize = 0x788;
    const AI_ATTACK_RANGE: usize = 0x34;
    const AI_OWNER: usize = 0x50;
    const AI_TARGET: usize = 0x68;
    const AI_UNK7C: usize = 0x84;
    const AI_GROUP: usize = 0x1c8;
    const LC_OWNER: usize = 0;
    const CI_SIZE_OF: usize = 0x488;
    const CI_SPECIES: usize = 0x20;
    const CI_ATTACK_RADIUS: usize = 0x44;
    const CI_SIZE: usize = 0xe4;
    const CI_NUM_TARGET_POINTS: usize = 0x220;
    const CI_FOV_RANGE: usize = 0x2c0;
    const CI_ALT_TEXTURES: usize = 0x310;
    const CI_ALT_PARENT: usize = 0x320;
    const AT_BITMAPS: usize = 0x2c;
    const AT_COUNT: usize = 0x68;
    const PG_SIZE_OF: usize = 0x80;
    const PG_COUNT: usize = 0;
    const PG_POINTS: usize = 0x10;
    const PV_SIZE_OF: usize = 0x40;
    const PL_NEXT: usize = 0;
    const PL_HANDLE: usize = 0x14;
    const GRP_COUNT: usize = 0;
    const GRP_MEMBERS: usize = 4;
    const PF_NUM_SIZES: i32 = 3;
    const PF_MAX_LAYERS: i32 = 20;

    const CHAR_TYPE_BOSS: i32 = 9;
    const SPECIES_LUMINAR: i32 = 0x51;
    const SPECIES_BOSS_MOUNT: i32 = 0x55;
    const SPECIES_TIGER_RIDER: i32 = 0x57;
    const SPECIES_PHOENIX_RIDER: i32 = 0x58;
    const SPECIES_SERPENT_RIDER: i32 = 0x59;
    const SPECIES_GHOST_RIDER: i32 = 0x5a;
    const SPECIES_TENTACLE_BEAST: i32 = 0x93;
    const SPECIES_GIANT_SALAMANKA: i32 = 0xac;
    const SPECIES_EVIL_URATH: i32 = 0xb1;
    const SPECIES_MUROD: i32 = 0xb7;
    const SPECIES_MUROD_ONI: i32 = 0xb8;
    const SPECIES_TITUS: i32 = 0xc1;
    const SPECIES_PYRUL: i32 = 0xc4;
    const SPECIES_MACHIVAL: i32 = 0xc5;
    const SPECIES_EVIL_JOSEPH: i32 = 0xc9;
    const BOSS_ATTACK_SPELL_ONLY: u32 = 0x08;
    const BOSS_ATTACK_PLUS_SPELL: u32 = 0x10;
    const BOSS_MAX_THREATS: usize = 5;
    const SPELL_NIGHTMARE: i32 = 0x48;
    const SPELL_GHOST_DEATH: i32 = 0x54;
    const SKILL_SERPENT_WHIP_MULTI: i32 = 0x53;
    const GF_SINGLE_PLAYER: i32 = 0x1;
    const GF_CUTSCENE: i32 = 0x20;
    const GF_LEADER_SOUND: i32 = 0x200;
    // The order of rs_ba_refs_t's two arrays.
    const TH_GSAL: usize = 0;
    const TH_TIGER: usize = 1;
    const TH_SERPENT: usize = 2;
    const TH_PHOENIX: usize = 3;
    const TH_GHOST: usize = 4;
    const TH_TITUS: usize = 5;
    const TH_PYRUL: usize = 6;
    const TH_MUROD_ONI: usize = 7;
    const TH_MUROD: usize = 8;
    const TH_EVIL_URATH: usize = 9;
    const TH_EVIL_JOSEPH: usize = 10;
    const MV_TIGER: usize = 0;
    const MV_PHOENIX: usize = 1;
    const MV_GHOST: usize = 2;
    const MV_TITUS: usize = 3;
    const MV_PYRUL: usize = 4;
    const MV_MUROD_ONI: usize = 5;
    const MV_EVIL_URATH: usize = 6;
    const MV_EVIL_JOSEPH: usize = 7;
    const MV_MACHIVAL: usize = 8;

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

    unsafe fn refs() -> &'static rs_ba_refs_t {
        &*core::ptr::addr_of!(rs_ba_refs)
    }
    unsafe fn ch_info(c: *mut Character) -> *mut char_info {
        fld!(c, CH_INFO, *mut char_info)
    }
    unsafe fn ch_species(c: *mut Character) -> i32 {
        fld!(ch_info(c), CI_SPECIES, i32)
    }
    unsafe fn ch_type(c: *mut Character) -> i32 {
        fld!(c, CH_TYPE, i32)
    }
    unsafe fn ch_handle(c: *mut Character) -> i32 {
        fld!(c, CH_HANDLE, i32)
    }
    unsafe fn ch_ai(c: *mut Character) -> *mut ai_state {
        (c as *mut u8).add(CH_AI) as *mut ai_state
    }
    unsafe fn ch_pos(c: *mut Character) -> *mut vector3 {
        (c as *mut u8).add(CH_POS) as *mut vector3
    }
    unsafe fn owner(s: *mut ai_state) -> *mut Character {
        fld!(s, AI_OWNER, *mut Character)
    }
    unsafe fn lc_owner(lc: *mut living_combat) -> *mut Character {
        fld!(lc, LC_OWNER, *mut Character)
    }
    unsafe fn threat_table(k: usize) -> *mut boss_threat {
        refs().threat[k]
    }
    unsafe fn cur_move(k: usize) -> *mut boss_attack {
        *refs().cur_move[k]
    }
    unsafe fn set_cur_move(k: usize, m: *mut boss_attack) {
        *refs().cur_move[k] = m;
    }
    /// serpent_part_busy[i] (3 entries; a larger index is read as the C++ reads it, and counted).
    unsafe fn serpent_part_busy(i: i32) -> *mut *mut boss_attack {
        if !(0..3).contains(&i) {
            count(E_SERPENT_PART_INDEX);
        }
        refs().serpent_part_busy.offset(i as isize)
    }

    // ---- The counters -------------------------------------------------------------------------------------------

    pub const F_COUNT: usize = 57;
    /// Events: rand_weighted_index with n > 10, a flee-point graph index outside [3][20], a serpent part index >= 3.
    const E_WEIGHTED_N: usize = 57;
    const E_FLEE_INDEX: usize = 58;
    const E_SERPENT_PART_INDEX: usize = 59;
    rs_counters!(rs_boss_ai_counters, BossAiCounters, 60);

    // ---- The C++ data and the shims -----------------------------------------------------------------------------

    extern "C" {
        static rs_ba_refs: rs_ba_refs_t;

        // The engine (modern/rust_boss_ai.cpp).
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_living_from_handle")] fn rs_cb_ba_living_from_handle(h: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_char_motion_get_rider")] fn rs_cb_ba_get_rider(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_char_motion_get_mount")] fn rs_cb_ba_get_mount(c: *mut Character) -> *mut Character;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_char_motion_distance_between_edges")] fn rs_cb_ba_distance_between_edges(c: *mut Character, other: *mut Character, a: bool, b: i32) -> f32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_char_motion_get_698")] fn rs_cb_ba_get_698(c: *mut Character) -> f32;
        fn rs_cb_ba_get_hit_by_spell(c: *mut Character, spell: i32, source: i32);
        fn rs_cb_ba_fx_create_spell_effect_at(spell: i32, caster: i32, owner: i32, ms: i32) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_ba_timer_set(t: *mut GameTimer, ms: i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_mem_time_gt_SetRandomTimeout")] fn rs_cb_ba_timer_set_random(t: *mut GameTimer, lo: i32, hi: i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_ba_timer_elapsed(t: *mut GameTimer) -> bool;
        fn rs_cb_ba_stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn rs_cb_ba_living_entity_create(type_: i32, info: i32, pos: *const vector3, orient: *const matrix, a: bool, layer: i32) -> *mut Character;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ai_add_move_to_timed")] fn rs_cb_ba_add_move_to_timed(s: *mut ai_state, pos: *mut vector3, layer: i32, f: f32, walk: bool, ms: i32) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_vq_v2_len_sq")] fn rs_cb_ba_vector2_len_sq(v: *const vector2) -> f32;
        fn rs_cb_ba_get_special_skill(lc: *mut living_combat) -> i32;
        fn rs_cb_ba_set_40(lc: *mut living_combat, n: i32);
        fn rs_cb_ba_mp_is_client() -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ai_score_target")] fn rs_cb_ba_ai_score_target(q: *mut ai_target_query, boss_list: bool);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_engine_misc_frand")] fn rs_cb_ba_frand() -> f32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_game_sound_sound_play_3d_at")] fn rs_cb_ba_sound_play_3d_at(sound: i32, pos: *const vector3) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_effect_mem_effects_load_preload_rfx")] fn rs_cb_ba_effects_load_preload_rfx() -> i32;
        fn rs_cb_ba_page_in_textures(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_gr2d_page_in")] fn rs_cb_ba_gr_page_in(bm: i32, flags: i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_characterinfo_charinfo_page_in_sounds")] fn rs_cb_ba_charinfo_page_in_sounds(info: *mut char_info);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "_Z8snd_loadib")] fn rs_cb_ba_snd_load(handle: i32, streamed: bool) -> i32;

        // The per-boss units, by their C names (generated list; modern/rust_boss_ai.cpp).
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_luminar_boss_load")] fn rs_cb_ba_luminar_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_boss_load")] fn rs_cb_ba_tiger_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_boss_load")] fn rs_cb_ba_giant_salamanka_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_boss_load")] fn rs_cb_ba_serpent_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_boss_load")] fn rs_cb_ba_phoenix_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_rider_boss_load")] fn rs_cb_ba_ghost_rider_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_beast_boss_load")] fn rs_cb_ba_tentacle_beast_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_boss_load")] fn rs_cb_ba_titus_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_boss_load")] fn rs_cb_ba_pyrul_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_boss_load")] fn rs_cb_ba_murod_oni_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_boss_load")] fn rs_cb_ba_murod_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_evil_urath_boss_load")] fn rs_cb_ba_evil_urath_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_boss_load")] fn rs_cb_ba_evil_joseph_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_boss_load")] fn rs_cb_ba_machival_boss_load(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_check_stage")] fn rs_cb_ba_tiger_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_check_stage")] fn rs_cb_ba_giant_salamanka_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_check_stage")] fn rs_cb_ba_serpent_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_part_check_timeout")] fn rs_cb_ba_serpent_part_check_timeout(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_check_stage")] fn rs_cb_ba_phoenix_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_update_stage")] fn rs_cb_ba_ghost_update_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_beast_check_stage")] fn rs_cb_ba_tentacle_beast_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_check_stage")] fn rs_cb_ba_titus_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_check_stage")] fn rs_cb_ba_pyrul_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_check_stage")] fn rs_cb_ba_murod_oni_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_check_stage")] fn rs_cb_ba_murod_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_evil_urath_check_stage")] fn rs_cb_ba_evil_urath_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_evil_urath_hold_height")] fn rs_cb_ba_evil_urath_hold_height(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_check_stage")] fn rs_cb_ba_evil_joseph_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_check_stage_b")] fn rs_cb_ba_evil_joseph_check_stage_b(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_check_stage")] fn rs_cb_ba_machival_check_stage(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_luminar_ai_idle")] fn rs_cb_ba_luminar_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_ai_idle")] fn rs_cb_ba_tiger_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_ai_idle")] fn rs_cb_ba_giant_salamanka_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_ai_idle")] fn rs_cb_ba_serpent_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_ai_idle")] fn rs_cb_ba_phoenix_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_ai_idle")] fn rs_cb_ba_ghost_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_beast_ai_idle")] fn rs_cb_ba_tentacle_beast_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_ai_idle")] fn rs_cb_ba_titus_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_ai_idle")] fn rs_cb_ba_pyrul_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_ai_idle")] fn rs_cb_ba_murod_oni_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_ai_idle")] fn rs_cb_ba_murod_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_evil_urath_ai_idle")] fn rs_cb_ba_evil_urath_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_ai_idle")] fn rs_cb_ba_evil_joseph_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_ai_idle")] fn rs_cb_ba_machival_ai_idle(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_luminar_ai_frame")] fn rs_cb_ba_luminar_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_ai_frame")] fn rs_cb_ba_tiger_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_ai_frame")] fn rs_cb_ba_giant_salamanka_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_ai_frame")] fn rs_cb_ba_serpent_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_ai_frame")] fn rs_cb_ba_phoenix_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_ai_frame")] fn rs_cb_ba_ghost_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_beast_ai_frame")] fn rs_cb_ba_tentacle_beast_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_ai_frame")] fn rs_cb_ba_titus_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_ai_frame")] fn rs_cb_ba_pyrul_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_ai_frame")] fn rs_cb_ba_murod_oni_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_ai_frame")] fn rs_cb_ba_murod_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_evil_urath_ai_frame")] fn rs_cb_ba_evil_urath_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_ai_frame")] fn rs_cb_ba_evil_joseph_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_ai_frame")] fn rs_cb_ba_machival_ai_frame(s: *mut ai_state);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_seat_rider")] fn rs_cb_ba_tiger_seat_rider(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_seat_rider")] fn rs_cb_ba_serpent_seat_rider(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_seat_rider")] fn rs_cb_ba_phoenix_seat_rider(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_seat_rider")] fn rs_cb_ba_ghost_seat_rider(s: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_luminar_free_bitmap")] fn rs_cb_ba_luminar_free_bitmap();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_unload")] fn rs_cb_ba_tiger_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_free_bitmap")] fn rs_cb_ba_giant_salamanka_free_bitmap();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_unload")] fn rs_cb_ba_serpent_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_unload")] fn rs_cb_ba_ghost_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_unload")] fn rs_cb_ba_phoenix_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_beast_unload")] fn rs_cb_ba_tentacle_beast_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_unload")] fn rs_cb_ba_titus_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_unload")] fn rs_cb_ba_pyrul_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_unload")] fn rs_cb_ba_murod_oni_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_unload")] fn rs_cb_ba_murod_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_evil_urath_unload")] fn rs_cb_ba_evil_urath_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_unload")] fn rs_cb_ba_evil_joseph_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_unload")] fn rs_cb_ba_machival_unload();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_revive_minions")] fn rs_cb_ba_ghost_revive_minions();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_level_load_level_page_in_textures")] fn rs_cb_ba_level_page_in_textures();
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_cast_special")] fn rs_cb_ba_titus_cast_special(c: *mut Character, i: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_cast_special")] fn rs_cb_ba_pyrul_cast_special(c: *mut Character, i: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_cast_special")] fn rs_cb_ba_phoenix_cast_special(c: *mut Character, i: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_cast_special")] fn rs_cb_ba_ghost_cast_special(c: *mut Character, i: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_cast_special")] fn rs_cb_ba_evil_joseph_cast_special(c: *mut Character, i: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_cast_special")] fn rs_cb_ba_murod_oni_cast_special(c: *mut Character, i: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_move_has_spell")] fn rs_cb_ba_giant_salamanka_move_has_spell(a: i32, b: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_knock_down_party")] fn rs_cb_ba_titus_knock_down_party(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_fire_attack")] fn rs_cb_ba_pyrul_fire_attack(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_special_strike")] fn rs_cb_ba_phoenix_special_strike(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_fire_attack")] fn rs_cb_ba_ghost_fire_attack(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_fire_attack")] fn rs_cb_ba_evil_joseph_fire_attack(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_fire_attack")] fn rs_cb_ba_giant_salamanka_fire_attack(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_fire_attack")] fn rs_cb_ba_murod_oni_fire_attack(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_knock_down_party")] fn rs_cb_ba_machival_knock_down_party(a: *mut Character, b: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_move_in_range")] fn rs_cb_ba_tiger_move_in_range(a: *mut Character, b: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_target_in_reach")] fn rs_cb_ba_giant_salamanka_target_in_reach(a: *mut Character, b: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_move_in_range")] fn rs_cb_ba_serpent_move_in_range(a: *mut Character, b: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_target_in_reach")] fn rs_cb_ba_tentacle_target_in_reach(a: *mut Character, b: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_hold_attack")] fn rs_cb_ba_titus_hold_attack(a: *mut Character, b: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_luminar_hold_attack")] fn rs_cb_ba_luminar_hold_attack(a: *mut Character, b: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_move_is_kick")] fn rs_cb_ba_murod_oni_move_is_kick() -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_move_pushes")] fn rs_cb_ba_giant_salamanka_move_pushes() -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_move_knocks_down")] fn rs_cb_ba_giant_salamanka_move_knocks_down() -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_giant_salamanka_stage_attack_enabled")] fn rs_cb_ba_giant_salamanka_stage_attack_enabled(i: i32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_anim_remap_in")] fn rs_cb_ba_tiger_anim_remap_in(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_anim_remap_out")] fn rs_cb_ba_tiger_anim_remap_out(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_anim_remap_in")] fn rs_cb_ba_serpent_anim_remap_in(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_anim_remap_out")] fn rs_cb_ba_serpent_anim_remap_out(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_anim_remap_in")] fn rs_cb_ba_phoenix_anim_remap_in(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_anim_remap_out")] fn rs_cb_ba_phoenix_anim_remap_out(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_anim_remap_in")] fn rs_cb_ba_ghost_anim_remap_in(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_anim_remap_out")] fn rs_cb_ba_ghost_anim_remap_out(c: *mut Character, a: *mut i32);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_get_attack_move_id")] fn rs_cb_ba_evil_joseph_get_attack_move_id() -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_get_attack_kind")] fn rs_cb_ba_machival_get_attack_kind() -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_part_index")] fn rs_cb_ba_serpent_part_index(c: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_get_attack_kind")] fn rs_cb_ba_tentacle_get_attack_kind(c: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_get_attack_kind")] fn rs_cb_ba_titus_get_attack_kind(c: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_is_own_move")] fn rs_cb_ba_ghost_is_own_move(c: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_is_own_move")] fn rs_cb_ba_pyrul_is_own_move(c: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_get_attack_kind")] fn rs_cb_ba_murod_oni_get_attack_kind(c: *mut Character) -> i32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_set_ride_anims")] fn rs_cb_ba_serpent_set_ride_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_script_hook")] fn rs_cb_ba_serpent_script_hook(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_set_foot_anims")] fn rs_cb_ba_serpent_set_foot_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_dismount")] fn rs_cb_ba_serpent_dismount(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_set_ride_anims")] fn rs_cb_ba_tiger_set_ride_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_script_hook")] fn rs_cb_ba_tiger_script_hook(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_set_foot_anims")] fn rs_cb_ba_tiger_set_foot_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_dismount")] fn rs_cb_ba_tiger_dismount(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_set_ride_anims")] fn rs_cb_ba_phoenix_set_ride_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_script_hook")] fn rs_cb_ba_phoenix_script_hook(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_set_foot_anims")] fn rs_cb_ba_phoenix_set_foot_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_dismount")] fn rs_cb_ba_phoenix_dismount(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_set_ride_anims")] fn rs_cb_ba_ghost_set_ride_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_script_hook")] fn rs_cb_ba_ghost_script_hook(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_set_foot_anims")] fn rs_cb_ba_ghost_set_foot_anims(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_dismount")] fn rs_cb_ba_ghost_dismount(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_luminar_frame_hook")] fn rs_cb_ba_luminar_frame_hook(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_beast_frame_hook")] fn rs_cb_ba_tentacle_beast_frame_hook(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_luminar_delay_next_attack")] fn rs_cb_ba_luminar_delay_next_attack(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_move_done_hook")] fn rs_cb_ba_tiger_move_done_hook(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_boss_part_deactivate")] fn rs_cb_ba_boss_part_deactivate(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_whip_resolve_hit")] fn rs_cb_ba_serpent_whip_resolve_hit(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_resolve_hit")] fn rs_cb_ba_ghost_resolve_hit(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_apply_area_hits")] fn rs_cb_ba_tentacle_apply_area_hits(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_apply_area_hits")] fn rs_cb_ba_titus_apply_area_hits(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_resolve_hit")] fn rs_cb_ba_pyrul_resolve_hit(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_apply_area_hits")] fn rs_cb_ba_murod_oni_apply_area_hits(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_apply_area_hits")] fn rs_cb_ba_machival_apply_area_hits(c: *mut Character);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_get_attack_reach")] fn rs_cb_ba_titus_get_attack_reach(c: *mut Character) -> f32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_move_range")] fn rs_cb_ba_pyrul_move_range(c: *mut Character) -> f32;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_get_attack_range")] fn rs_cb_ba_tiger_get_attack_range(c: *mut Character, f: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_get_attack_range")] fn rs_cb_ba_phoenix_get_attack_range(c: *mut Character, f: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_whip_test")] fn rs_cb_ba_serpent_whip_test(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tentacle_collect_area_hits")] fn rs_cb_ba_tentacle_collect_area_hits(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_collect_area_hits")] fn rs_cb_ba_titus_collect_area_hits(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_attack_test")] fn rs_cb_ba_ghost_attack_test(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_attack_test_class0")] fn rs_cb_ba_pyrul_attack_test_class0(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_attack_test_class2")] fn rs_cb_ba_pyrul_attack_test_class2(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_collect_area_hits")] fn rs_cb_ba_murod_oni_collect_area_hits(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_attack_test")] fn rs_cb_ba_machival_attack_test(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_collect_area_hits")] fn rs_cb_ba_machival_collect_area_hits(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_tiger_move_trigger")] fn rs_cb_ba_tiger_move_trigger(c: *mut Character) -> bool;
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_titus_filter_target")] fn rs_cb_ba_titus_filter_target(t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_pyrul_target_filter")] fn rs_cb_ba_pyrul_target_filter(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_oni_evaluate_target")] fn rs_cb_ba_murod_oni_evaluate_target(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_murod_filter_target")] fn rs_cb_ba_murod_filter_target(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_late_bosses_evil_urath_filter_target")] fn rs_cb_ba_evil_urath_filter_target(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_ghost_target_flags")] fn rs_cb_ba_ghost_target_flags(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_evil_joseph_filter_target")] fn rs_cb_ba_evil_joseph_filter_target(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_pyrul_machival_machival_filter_target")] fn rs_cb_ba_machival_filter_target(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_serpent_evaluate_target")] fn rs_cb_ba_serpent_evaluate_target(b: *mut Character, t: *mut boss_target);
        #[cfg_attr(feature = "retired_boss_ai", link_name = "rs_phoenix_evaluate_target")] fn rs_cb_ba_phoenix_evaluate_target(b: *mut Character, t: *mut boss_target);
    }

    // ---- The functions, in address order --------------------------------------------------------------------------

    // 0x4a04d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_ai_unload(s: *mut ai_state) {
        count(0);
        match ch_species(owner(s)) {
            SPECIES_LUMINAR => rs_cb_ba_luminar_free_bitmap(),
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_unload(),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_free_bitmap(),
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_unload(),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_unload(),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_unload(),
            SPECIES_TENTACLE_BEAST => rs_cb_ba_tentacle_beast_unload(),
            SPECIES_TITUS => rs_cb_ba_titus_unload(),
            SPECIES_PYRUL => rs_cb_ba_pyrul_unload(),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_unload(),
            SPECIES_MUROD => rs_cb_ba_murod_unload(),
            SPECIES_EVIL_URATH => rs_cb_ba_evil_urath_unload(),
            SPECIES_EVIL_JOSEPH => rs_cb_ba_evil_joseph_unload(),
            SPECIES_MACHIVAL => rs_cb_ba_machival_unload(),
            _ => {}
        }
    }

    // 0x4a0600
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_ai_load(s: *mut ai_state) {
        count(1);
        match ch_species(owner(s)) {
            SPECIES_LUMINAR => rs_cb_ba_luminar_boss_load(s),
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_boss_load(s),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_boss_load(s),
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_boss_load(s),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_boss_load(s),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_rider_boss_load(s),
            SPECIES_TENTACLE_BEAST => rs_cb_ba_tentacle_beast_boss_load(s),
            SPECIES_TITUS => rs_cb_ba_titus_boss_load(s),
            SPECIES_PYRUL => rs_cb_ba_pyrul_boss_load(s),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_boss_load(s),
            SPECIES_MUROD => rs_cb_ba_murod_boss_load(s),
            SPECIES_EVIL_URATH => rs_cb_ba_evil_urath_boss_load(s),
            SPECIES_EVIL_JOSEPH => rs_cb_ba_evil_joseph_boss_load(s),
            SPECIES_MACHIVAL => rs_cb_ba_machival_boss_load(s),
            _ => {}
        }
    }

    // 0x4a0730: the threat decay first (this unit's, a Rust call), then the boss's stage check. No Luminar case.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_ai_check_stage(s: *mut ai_state) {
        count(2);
        threat_decay(s);
        match ch_species(owner(s)) {
            SPECIES_TIGER_RIDER => {
                rs_cb_ba_tiger_check_stage(s);
                rs_cb_ba_tiger_seat_rider(s);
            }
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_check_stage(s),
            SPECIES_SERPENT_RIDER => {
                rs_cb_ba_serpent_check_stage(s);
                rs_cb_ba_serpent_seat_rider(s);
                rs_cb_ba_serpent_part_check_timeout(s);
            }
            SPECIES_PHOENIX_RIDER => {
                rs_cb_ba_phoenix_check_stage(s);
                rs_cb_ba_phoenix_seat_rider(s);
            }
            SPECIES_GHOST_RIDER => {
                rs_cb_ba_ghost_revive_minions();
                rs_cb_ba_ghost_update_stage(s);
                rs_cb_ba_ghost_seat_rider(s);
            }
            SPECIES_TENTACLE_BEAST => rs_cb_ba_tentacle_beast_check_stage(s),
            SPECIES_TITUS => rs_cb_ba_titus_check_stage(s),
            SPECIES_PYRUL => rs_cb_ba_pyrul_check_stage(s),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_check_stage(s),
            SPECIES_MUROD => rs_cb_ba_murod_check_stage(s),
            SPECIES_EVIL_URATH => {
                rs_cb_ba_evil_urath_check_stage(s);
                rs_cb_ba_evil_urath_hold_height(s);
            }
            SPECIES_EVIL_JOSEPH => {
                rs_cb_ba_evil_joseph_check_stage(s);
                rs_cb_ba_evil_joseph_check_stage_b(s);
            }
            SPECIES_MACHIVAL => rs_cb_ba_machival_check_stage(s),
            _ => {}
        }
    }

    // 0x4a08c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_ai_idle_dispatch(s: *mut ai_state) {
        count(3);
        match ch_species(owner(s)) {
            SPECIES_LUMINAR => rs_cb_ba_luminar_ai_idle(s),
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_ai_idle(s),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_ai_idle(s),
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_ai_idle(s),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_ai_idle(s),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_ai_idle(s),
            SPECIES_TENTACLE_BEAST => rs_cb_ba_tentacle_beast_ai_idle(s),
            SPECIES_TITUS => rs_cb_ba_titus_ai_idle(s),
            SPECIES_PYRUL => rs_cb_ba_pyrul_ai_idle(s),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_ai_idle(s),
            SPECIES_MUROD => rs_cb_ba_murod_ai_idle(s),
            SPECIES_EVIL_URATH => rs_cb_ba_evil_urath_ai_idle(s),
            SPECIES_EVIL_JOSEPH => rs_cb_ba_evil_joseph_ai_idle(s),
            SPECIES_MACHIVAL => rs_cb_ba_machival_ai_idle(s),
            _ => {}
        }
    }

    // 0x4a09f0: a multiplayer client runs only Machival's.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_ai_frame(s: *mut ai_state) {
        count(4);
        if rs_cb_ba_mp_is_client() && ch_species(owner(s)) != SPECIES_MACHIVAL {
            return;
        }
        match ch_species(owner(s)) {
            SPECIES_LUMINAR => rs_cb_ba_luminar_ai_frame(s),
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_ai_frame(s),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_ai_frame(s),
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_ai_frame(s),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_ai_frame(s),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_ai_frame(s),
            SPECIES_TENTACLE_BEAST => rs_cb_ba_tentacle_beast_ai_frame(s),
            SPECIES_TITUS => rs_cb_ba_titus_ai_frame(s),
            SPECIES_PYRUL => rs_cb_ba_pyrul_ai_frame(s),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_ai_frame(s),
            SPECIES_MUROD => rs_cb_ba_murod_ai_frame(s),
            SPECIES_EVIL_URATH => rs_cb_ba_evil_urath_ai_frame(s),
            SPECIES_EVIL_JOSEPH => rs_cb_ba_evil_joseph_ai_frame(s),
            SPECIES_MACHIVAL => rs_cb_ba_machival_ai_frame(s),
            _ => {}
        }
    }

    // 0x4a0b40
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_cast_special_dispatch(c: *mut Character, anim: i32) -> bool {
        count(5);
        match ch_species(c) {
            SPECIES_TITUS => rs_cb_ba_titus_cast_special(c, anim),
            SPECIES_PYRUL => rs_cb_ba_pyrul_cast_special(c, anim),
            SPECIES_SERPENT_RIDER => {
                let m = *serpent_part_busy(rs_cb_ba_serpent_part_index(c));
                !m.is_null() && (*m).flags & BOSS_ATTACK_SPELL_ONLY != 0
            }
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_cast_special(c, anim),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_cast_special(c, anim),
            SPECIES_EVIL_JOSEPH => rs_cb_ba_evil_joseph_cast_special(c, anim),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_move_has_spell(ch_handle(c), anim),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_cast_special(c, anim),
            _ => false,
        }
    }

    // 0x4a0ca0: the serpent itself (not a copy) casts its move's spell at the target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_attack_trigger_dispatch(boss: *mut Character, target: *mut Character) {
        count(6);
        match ch_species(boss) {
            SPECIES_SERPENT_RIDER => {
                let part = rs_cb_ba_serpent_part_index(boss);
                if !is_serpent_part(boss) {
                    let m = *serpent_part_busy(part);
                    if !m.is_null() && (*m).spell != -1 {
                        rs_cb_ba_get_hit_by_spell(target, (*m).spell, ch_handle(boss));
                        if (*m).spell == SPELL_NIGHTMARE {
                            rs_cb_ba_timer_set(refs().serpent_timer_attack, 20000);
                        }
                    }
                }
            }
            SPECIES_TITUS => rs_cb_ba_titus_knock_down_party(boss, target),
            SPECIES_PYRUL => rs_cb_ba_pyrul_fire_attack(boss, target),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_special_strike(boss, target),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_fire_attack(boss, target),
            SPECIES_EVIL_JOSEPH => rs_cb_ba_evil_joseph_fire_attack(boss, target),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_fire_attack(boss, target),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_fire_attack(boss, target),
            SPECIES_MACHIVAL => rs_cb_ba_machival_knock_down_party(boss, target),
            _ => {}
        }
    }

    // 0x4a0e60: the range is read before the distance call (the C++ evaluates the ternary first).
    unsafe fn move_target_in_range(boss: *mut Character, target: *mut Character, m: *mut boss_attack) -> bool {
        count(7);
        let range = if !m.is_null() { (*m).range_max } else { fld!(ch_info(boss), CI_ATTACK_RADIUS, f32) };
        rs_cb_ba_distance_between_edges(boss, target, true, -1) < range
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_move_target_in_range(boss: *mut Character, target: *mut Character, m: *mut boss_attack) -> bool {
        move_target_in_range(boss, target, m)
    }

    // 0x4a0ea0: Evil Urath has no case.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_move_in_range_dispatch(boss: *mut Character, target: *mut Character) -> bool {
        count(8);
        match ch_species(boss) {
            SPECIES_LUMINAR | SPECIES_MUROD => {
                let r = fld!(ch_info(boss), CI_ATTACK_RADIUS, f32);
                r > rs_cb_ba_distance_between_edges(boss, target, true, -1)
            }
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_move_in_range(boss, target) != 0,
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_move_in_range(boss, target),
            SPECIES_PHOENIX_RIDER => move_target_in_range(boss, target, cur_move(MV_PHOENIX)),
            SPECIES_GHOST_RIDER => move_target_in_range(boss, target, cur_move(MV_GHOST)),
            SPECIES_TITUS => move_target_in_range(boss, target, cur_move(MV_TITUS)),
            SPECIES_PYRUL => move_target_in_range(boss, target, cur_move(MV_PYRUL)),
            SPECIES_MUROD_ONI => move_target_in_range(boss, target, cur_move(MV_MUROD_ONI)),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_target_in_reach(boss, target) != 0,
            SPECIES_TENTACLE_BEAST => rs_cb_ba_tentacle_target_in_reach(boss, target),
            SPECIES_EVIL_JOSEPH => move_target_in_range(boss, target, cur_move(MV_EVIL_JOSEPH)),
            SPECIES_MACHIVAL => move_target_in_range(boss, target, cur_move(MV_MACHIVAL)),
            _ => false,
        }
    }

    // 0x4a1090
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_attack_stuns_dispatch(species: i32) -> bool {
        count(9);
        match species {
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_move_is_kick(),
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_move_pushes(),
            _ => false,
        }
    }

    // 0x4a1150
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_attack_knocks_down_dispatch(species: i32) -> bool {
        count(10);
        match species {
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_move_knocks_down(),
            _ => false,
        }
    }

    // 0x4a1200: Luminar, the Tentacle Beast and Machival keep no table.
    unsafe fn get_threat_table(boss: *mut Character) -> *mut boss_threat {
        count(11);
        match ch_species(boss) {
            SPECIES_GIANT_SALAMANKA => threat_table(TH_GSAL),
            SPECIES_TIGER_RIDER => threat_table(TH_TIGER),
            SPECIES_SERPENT_RIDER => threat_table(TH_SERPENT),
            SPECIES_PHOENIX_RIDER => threat_table(TH_PHOENIX),
            SPECIES_GHOST_RIDER => threat_table(TH_GHOST),
            SPECIES_TITUS => threat_table(TH_TITUS),
            SPECIES_PYRUL => threat_table(TH_PYRUL),
            SPECIES_MUROD_ONI => threat_table(TH_MUROD_ONI),
            SPECIES_MUROD => threat_table(TH_MUROD),
            SPECIES_EVIL_URATH => threat_table(TH_EVIL_URATH),
            SPECIES_EVIL_JOSEPH => threat_table(TH_EVIL_JOSEPH),
            _ => null_mut(),
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_get_threat_table(boss: *mut Character) -> *mut boss_threat {
        get_threat_table(boss)
    }

    // 0x4a1310: the frame time is read again for each store (as the C++, which cannot prove the table does not alias
    // it); only the serpent itself decays the shared serpent table.
    unsafe fn threat_decay(s: *mut ai_state) {
        count(12);
        let t = get_threat_table(owner(s));
        if t.is_null() {
            return;
        }
        let o = owner(s);
        if ch_species(o) == SPECIES_SERPENT_RIDER && ch_handle(o) != *refs().serpent_handle {
            return;
        }
        for i in 0..BOSS_MAX_THREATS {
            let p = t.add(i);
            if (*p).handle != -1 {
                if !rs_cb_ba_living_from_handle((*p).handle).is_null() {
                    (*p).threat[0] = maths::decay0((*p).threat[0], fld!(owner(s), CH_FRAMETIME, f32));
                    (*p).threat[1] = maths::decay1((*p).threat[1], fld!(owner(s), CH_FRAMETIME, f32));
                } else {
                    (*p).handle = -1;
                }
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_threat_decay(s: *mut ai_state) {
        threat_decay(s)
    }

    // 0x4a13b0: the attacker's record, or the first free slot (-1 or a character that is gone); the other stale
    // slots after it are freed.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_threat_add(boss: *mut Character, amount: f32, attacker: i32, flag: i32) {
        count(13);
        let a = rs_cb_ba_living_from_handle(attacker);
        if a.is_null() {
            return;
        }
        let table = get_threat_table(boss);
        if table.is_null() {
            return;
        }
        if ch_type(a) != 7 {
            return;
        }
        for i in 0..BOSS_MAX_THREATS {
            let t = table.add(i);
            if (*t).handle == attacker {
                (*t).threat[0] += amount;
                (*t).threat[1] += amount;
                (*t).threat[3] += amount;
                if flag == 0 {
                    (*t).threat[2] += amount;
                }
                rs_cb_ba_timer_set(&mut (*t).timer, 20000);
                return;
            }
        }
        let mut placed = false;
        for i in 0..BOSS_MAX_THREATS {
            let t = table.add(i);
            let free = if (*t).handle == -1 {
                true
            } else if rs_cb_ba_living_from_handle((*t).handle).is_null() {
                if placed {
                    (*t).handle = -1;
                }
                true
            } else {
                false
            };
            if free && !placed {
                (*t).handle = attacker;
                (*t).threat[0] = amount;
                (*t).threat[1] = amount;
                (*t).threat[3] = amount;
                if flag == 0 {
                    (*t).threat[2] = amount;
                }
                rs_cb_ba_timer_set(&mut (*t).timer, 20000);
                placed = true;
            }
        }
    }

    // 0x4a14f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_species_is_boss(species: i32) -> bool {
        count(14);
        matches!(
            species,
            SPECIES_LUMINAR
                | SPECIES_TIGER_RIDER
                | SPECIES_PHOENIX_RIDER
                | SPECIES_SERPENT_RIDER
                | SPECIES_GHOST_RIDER
                | SPECIES_TENTACLE_BEAST
                | SPECIES_GIANT_SALAMANKA
                | SPECIES_EVIL_URATH
                | SPECIES_MUROD
                | SPECIES_MUROD_ONI
                | SPECIES_TITUS
                | SPECIES_PYRUL
                | SPECIES_MACHIVAL
                | SPECIES_EVIL_JOSEPH
        )
    }

    // 0x4a15a0: the size index is not bounded (the C++ reads character_size_heights[size] as it is).
    #[no_mangle]
    pub unsafe extern "C" fn rs_charinfo_boss_height(info: *mut char_info) -> f32 {
        count(15);
        match fld!(info, CI_SPECIES, i32) {
            SPECIES_LUMINAR => 5.5,
            SPECIES_GIANT_SALAMANKA => 4.0,
            SPECIES_TIGER_RIDER | SPECIES_PHOENIX_RIDER | SPECIES_SERPENT_RIDER | SPECIES_GHOST_RIDER | SPECIES_MUROD
            | SPECIES_MUROD_ONI | SPECIES_EVIL_JOSEPH => *refs().size_heights.offset(fld!(info, CI_SIZE, i32) as isize),
            SPECIES_TENTACLE_BEAST => 15.0,
            SPECIES_TITUS | SPECIES_PYRUL => 3.0,
            SPECIES_EVIL_URATH => 8.0,
            SPECIES_MACHIVAL => 5.0,
            _ => 1.0,
        }
    }

    // 0x4a16a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_charinfo_boss_radius(info: *mut char_info) -> f32 {
        count(16);
        match fld!(info, CI_SPECIES, i32) {
            SPECIES_LUMINAR => 1.35,
            SPECIES_GIANT_SALAMANKA | SPECIES_MACHIVAL => 2.0,
            SPECIES_TIGER_RIDER | SPECIES_PHOENIX_RIDER | SPECIES_SERPENT_RIDER | SPECIES_GHOST_RIDER | SPECIES_EVIL_URATH
            | SPECIES_MUROD | SPECIES_MUROD_ONI | SPECIES_EVIL_JOSEPH => {
                *refs().size_radii.offset(fld!(info, CI_SIZE, i32) as isize)
            }
            SPECIES_TENTACLE_BEAST => 5.0,
            SPECIES_TITUS => 2.5,
            SPECIES_PYRUL => 1.8,
            _ => 1.0,
        }
    }

    // 0x4a1ac0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_stage_attack_enabled_dispatch(species: i32, index: i32) -> bool {
        count(17);
        match species {
            SPECIES_GIANT_SALAMANKA => rs_cb_ba_giant_salamanka_stage_attack_enabled(index),
            _ => true,
        }
    }

    // 0x4a1b70
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_anim_remap_in(c: *mut Character, anims: *mut i32) {
        count(18);
        match ch_species(c) {
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_anim_remap_in(c, anims),
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_anim_remap_in(c, anims),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_anim_remap_in(c, anims),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_anim_remap_in(c, anims),
            _ => {}
        }
    }

    // 0x4a1be0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_anim_remap_out(c: *mut Character, anims: *mut i32) {
        count(19);
        match ch_species(c) {
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_anim_remap_out(c, anims),
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_anim_remap_out(c, anims),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_anim_remap_out(c, anims),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_anim_remap_out(c, anims),
            _ => {}
        }
    }

    // 0x4a1c50: the top rider of the stack; the target tests short-circuit in the C++'s order.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_turn_rate_override(s: *mut ai_state) -> f32 {
        count(20);
        let mut ai = s;
        let mut r = rs_cb_ba_get_rider(owner(s));
        while !r.is_null() {
            ai = ch_ai(r);
            r = rs_cb_ba_get_rider(owner(ai));
        }
        let mut rate = 0.0f32;
        let o = owner(ai);
        if ch_type(o) == CHAR_TYPE_BOSS {
            match ch_species(o) {
                SPECIES_SERPENT_RIDER => {
                    if *refs().serpent_stage == 1 {
                        let m = *serpent_part_busy(rs_cb_ba_serpent_part_index(owner(ai)));
                        if !m.is_null() && (*m).variation == 0xbb {
                            let target = rs_cb_ba_living_from_handle(fld!(ai, AI_TARGET, i32));
                            if !target.is_null()
                                && rs_cb_ba_distance_between_edges(owner(ai), target, true, fld!(ai, AI_UNK7C, i32)) < 2.0
                                && rs_cb_ba_get_698(target) < 0.2
                            {
                                rate = 0.86;
                            }
                        }
                    }
                }
                SPECIES_TIGER_RIDER => {
                    if *refs().tiger_stage == 2 {
                        let target = rs_cb_ba_living_from_handle(fld!(ai, AI_TARGET, i32));
                        if !target.is_null()
                            && rs_cb_ba_distance_between_edges(owner(ai), target, true, fld!(ai, AI_UNK7C, i32)) < 2.0
                            && rs_cb_ba_get_698(target) < 0.2
                        {
                            rate = -0.7;
                        }
                    }
                }
                _ => {}
            }
        }
        rate
    }

    // 0x4a1d90
    unsafe fn index_from_species(species: i32) -> i32 {
        count(21);
        let mut i = 0;
        while i < *refs().num_char_infos {
            if fld!((refs().char_infos as *mut u8).add(i as usize * CI_SIZE_OF), CI_SPECIES, i32) == species {
                return i;
            }
            i += 1;
        }
        -1
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_charinfo_index_from_species(species: i32) -> i32 {
        index_from_species(species)
    }

    // 0x4a1dc0: outside Liangshan and Jadetemple: the rider's own mount, a free species-0x55 one within 4 m, or a new
    // one at its position.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_ensure_mount(boss: *mut Character) -> bool {
        count(22);
        let lf = refs().level_filename;
        if rs_cb_ba_stricmp(lf, cstr!("Liangshan")) == 0 || rs_cb_ba_stricmp(lf, cstr!("Jadetemple")) == 0 {
            return false;
        }
        let mut mount = rs_cb_ba_get_mount(boss);
        if !mount.is_null() && rs_cb_ba_get_rider(mount) == boss {
            return true;
        }
        mount = null_mut();
        let list = refs().living_list;
        let mut c = fld!(list, CH_LIVE_NEXT, *mut Character);
        while c != list {
            if ch_species(c) == SPECIES_BOSS_MOUNT
                && rs_cb_ba_get_rider(c).is_null()
                && rs_cb_ba_distance_between_edges(boss, c, true, -1) < 4.0
            {
                mount = c;
                break;
            }
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        if mount.is_null() {
            let index = index_from_species(SPECIES_BOSS_MOUNT);
            if index < 0 {
                return false;
            }
            mount = rs_cb_ba_living_entity_create(
                4,
                index,
                ch_pos(boss),
                (boss as *mut u8).add(CH_ORIENT) as *const matrix,
                true,
                fld!(boss, CH_LAYER, i32),
            );
            if mount.is_null() {
                return false;
            }
        }
        fld!(mount, CH_MOUNT_LINK, i32) = ch_handle(boss);
        fld!(mount, CH_MOUNT_FLAGS, u32) |= 2;
        fld!(boss, CH_MOUNT_LINK, i32) = ch_handle(mount);
        fld!(boss, CH_MOUNT_FLAGS, u32) |= 1;
        fld!(boss, CH_FLAGS, u32) |= 0x20;
        true
    }

    // 0x4a1ef0: d is a vector2 (two f32 subtractions), its length through vector2::len_sq (out of line).
    unsafe fn mount_pick_flee_point(mount: *mut Character, out: *mut vector3) {
        count(23);
        let mut best = -f32::MAX;
        let mut best_i: i32 = -1;
        let m = vector2 { x: (*ch_pos(mount)).x, y: (*ch_pos(mount)).z };
        let size = fld!(ch_info(mount), CI_SIZE, i32);
        let layer = fld!(mount, CH_LAYER, i32);
        if !(0..PF_NUM_SIZES).contains(&size) || !(0..PF_MAX_LAYERS).contains(&layer) {
            count(E_FLEE_INDEX);
        }
        let list = (refs().pf_graphs as *mut u8)
            .offset((size as isize * PF_MAX_LAYERS as isize + layer as isize) * PG_SIZE_OF as isize);
        let mut i = 0;
        while i < fld!(list, PG_COUNT, i32) {
            let p = fld!(fld!(list, PG_POINTS, *mut u8).add(i as usize * PV_SIZE_OF), 0, *mut vector2);
            let d = vector2 { x: m.x - (*p).x, y: m.y - (*p).y };
            let len = rs_cb_ba_vector2_len_sq(&d);
            if len > best {
                best = len;
                best_i = i;
            }
            i += 1;
        }
        if best_i != -1 {
            let p = fld!(fld!(list, PG_POINTS, *mut u8).add(best_i as usize * PV_SIZE_OF), 0, *mut vector2);
            let (x, z) = ((*p).x, (*p).y);
            (*out).x = x;
            (*out).y = 0.0;
            (*out).z = z;
        } else {
            *out = *ch_pos(mount);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_mount_pick_flee_point(mount: *mut Character, out: *mut vector3) {
        mount_pick_flee_point(mount, out)
    }

    // 0x4a1fe0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_release_mount(rider: *mut Character) {
        count(24);
        let mount = rs_cb_ba_get_mount(rider);
        if !mount.is_null() {
            let mut dest = vector3::default();
            fld!(mount, CH_MOUNT_FLAGS, u32) = 0;
            fld!(mount, CH_FLAGS, u32) &= !0x20;
            fld!(mount, CH_MOUNT_LINK, i32) = -1;
            fld!(ch_ai(mount), AI_TARGET, i32) = -1;
            mount_pick_flee_point(mount, &mut dest);
            rs_cb_ba_add_move_to_timed(ch_ai(mount), &mut dest, fld!(mount, CH_LAYER, i32), 30.0, false, 5000);
            fld!(rider, CH_MOUNT_FLAGS, u32) = 0;
            fld!(rider, CH_MOUNT_LINK, i32) = -1;
        }
    }

    // 0x4a2070: the move pointers are not checked.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_get_attack_move_id(s: *mut ai_state) -> i32 {
        count(25);
        let o = owner(s);
        if ch_type(o) == CHAR_TYPE_BOSS {
            match ch_species(o) {
                SPECIES_TIGER_RIDER => return (*cur_move(MV_TIGER)).variation,
                SPECIES_PHOENIX_RIDER => return (*cur_move(MV_PHOENIX)).variation,
                SPECIES_GHOST_RIDER => return (*cur_move(MV_GHOST)).variation,
                SPECIES_TITUS => return (*cur_move(MV_TITUS)).variation,
                SPECIES_PYRUL => return (*cur_move(MV_PYRUL)).variation,
                SPECIES_MUROD_ONI => return (*cur_move(MV_MUROD_ONI)).variation,
                SPECIES_EVIL_URATH => return (*cur_move(MV_EVIL_URATH)).variation,
                SPECIES_EVIL_JOSEPH => return rs_cb_ba_evil_joseph_get_attack_move_id(),
                SPECIES_MACHIVAL => return (*cur_move(MV_MACHIVAL)).variation,
                SPECIES_SERPENT_RIDER => {
                    let i = rs_cb_ba_serpent_part_index(owner(s));
                    if !(0..3).contains(&i) {
                        count(E_SERPENT_PART_INDEX);
                    }
                    return *refs().serpent_part_move.offset(i as isize);
                }
                _ => {}
            }
        }
        0
    }

    // 0x4a21b0: num_target_points is a short.
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_target_point_count(c: *mut Character) -> i32 {
        count(26);
        if ch_type(c) == CHAR_TYPE_BOSS && fld!(ch_info(c), CI_NUM_TARGET_POINTS, i16) > 0 {
            match ch_species(c) {
                SPECIES_TIGER_RIDER => {
                    if *refs().tiger_stage == 3 {
                        return 0;
                    }
                }
                SPECIES_PHOENIX_RIDER => {
                    if *refs().phoenix_stage > 1 {
                        return 0;
                    }
                }
                SPECIES_SERPENT_RIDER => {
                    if *refs().serpent_stage > 1 {
                        return 0;
                    }
                }
                SPECIES_GHOST_RIDER => {
                    if *refs().ghost_stage > 1 {
                        return 0;
                    }
                }
                _ => {}
            }
        }
        fld!(ch_info(c), CI_NUM_TARGET_POINTS, i16) as i32
    }

    // 0x4a2230
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_counter_hit_dispatch(attacker: *mut Character, defender: *mut Character) {
        count(27);
        if ch_type(attacker) == CHAR_TYPE_BOSS {
            match ch_species(attacker) {
                SPECIES_GHOST_RIDER => {
                    let m = cur_move(MV_GHOST);
                    if !m.is_null() && (*m).flags & BOSS_ATTACK_PLUS_SPELL != 0 {
                        if (*m).spell == SPELL_GHOST_DEATH {
                            rs_cb_ba_get_hit_by_spell(defender, SPELL_GHOST_DEATH, ch_handle(attacker));
                        } else {
                            rs_cb_ba_fx_create_spell_effect_at((*m).spell, ch_handle(attacker), ch_handle(defender), 1000);
                        }
                    }
                }
                SPECIES_SERPENT_RIDER => {
                    let m = *serpent_part_busy(rs_cb_ba_serpent_part_index(attacker));
                    if !m.is_null() && (*m).flags & BOSS_ATTACK_PLUS_SPELL != 0 {
                        rs_cb_ba_get_hit_by_spell(defender, (*m).spell, ch_handle(attacker));
                    }
                }
                _ => {}
            }
        }
    }

    // 0x4a2300
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_set_ride_anims(c: *mut Character) {
        count(28);
        if ch_type(c) == CHAR_TYPE_BOSS {
            match ch_species(c) {
                SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_set_ride_anims(c),
                SPECIES_TIGER_RIDER => rs_cb_ba_tiger_set_ride_anims(c),
                SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_set_ride_anims(c),
                SPECIES_GHOST_RIDER => rs_cb_ba_ghost_set_ride_anims(c),
                _ => {}
            }
        }
    }

    // 0x4a2360
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_script_hook_stub(c: *mut Character) {
        count(29);
        if ch_type(c) == CHAR_TYPE_BOSS {
            match ch_species(c) {
                SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_script_hook(c),
                SPECIES_TIGER_RIDER => rs_cb_ba_tiger_script_hook(c),
                SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_script_hook(c),
                SPECIES_GHOST_RIDER => rs_cb_ba_ghost_script_hook(c),
                _ => {}
            }
        }
    }

    // 0x4a23c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_set_foot_anims(c: *mut Character) {
        count(30);
        if ch_type(c) == CHAR_TYPE_BOSS {
            match ch_species(c) {
                SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_set_foot_anims(c),
                SPECIES_TIGER_RIDER => rs_cb_ba_tiger_set_foot_anims(c),
                SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_set_foot_anims(c),
                SPECIES_GHOST_RIDER => rs_cb_ba_ghost_set_foot_anims(c),
                _ => {}
            }
        }
    }

    // 0x4a2420: the three rider dismounts are one folded function in Sum.exe, named apart in the C++.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_dismount_dispatch(c: *mut Character) {
        count(31);
        if ch_type(c) == CHAR_TYPE_BOSS {
            match ch_species(c) {
                SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_dismount(c),
                SPECIES_TIGER_RIDER => rs_cb_ba_tiger_dismount(c),
                SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_dismount(c),
                SPECIES_GHOST_RIDER => rs_cb_ba_ghost_dismount(c),
                _ => {}
            }
        }
    }

    // 0x4a2480: the FIXED_BUILD G32 form (each rider's own stage); the 64-bit build always has FIXED_BUILD.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_species_mounted_stage(species: i32) -> bool {
        count(32);
        match species {
            SPECIES_TIGER_RIDER => *refs().tiger_stage == 1 || *refs().tiger_stage == 2,
            SPECIES_PHOENIX_RIDER => *refs().phoenix_stage == 1,
            SPECIES_SERPENT_RIDER => *refs().serpent_stage == 1,
            SPECIES_GHOST_RIDER => *refs().ghost_stage == 1,
            _ => false,
        }
    }

    // 0x4a24c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_species_is_boss_b(species: i32) -> bool {
        count(33);
        matches!(
            species,
            SPECIES_TIGER_RIDER
                | SPECIES_PHOENIX_RIDER
                | SPECIES_GHOST_RIDER
                | SPECIES_TENTACLE_BEAST
                | SPECIES_EVIL_URATH
                | SPECIES_MUROD
                | SPECIES_MUROD_ONI
                | SPECIES_TITUS
                | SPECIES_PYRUL
                | SPECIES_MACHIVAL
                | SPECIES_EVIL_JOSEPH
        )
    }

    // 0x4a2560
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_ai_do_frame_hook(c: *mut Character) {
        count(34);
        match ch_species(c) {
            SPECIES_LUMINAR => rs_cb_ba_luminar_frame_hook(c),
            SPECIES_TENTACLE_BEAST => rs_cb_ba_tentacle_beast_frame_hook(c),
            _ => {}
        }
    }

    // 0x4a2590
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_clear_current_move(c: *mut Character) {
        count(35);
        match ch_species(c) {
            SPECIES_LUMINAR => rs_cb_ba_luminar_delay_next_attack(c),
            SPECIES_PHOENIX_RIDER => set_cur_move(MV_PHOENIX, null_mut()),
            SPECIES_GHOST_RIDER => set_cur_move(MV_GHOST, null_mut()),
            SPECIES_TITUS => set_cur_move(MV_TITUS, null_mut()),
            SPECIES_PYRUL => set_cur_move(MV_PYRUL, null_mut()),
            SPECIES_MUROD_ONI => set_cur_move(MV_MUROD_ONI, null_mut()),
            SPECIES_EVIL_URATH => set_cur_move(MV_EVIL_URATH, null_mut()),
            SPECIES_EVIL_JOSEPH => set_cur_move(MV_EVIL_JOSEPH, null_mut()),
            SPECIES_TIGER_RIDER => {
                rs_cb_ba_tiger_move_done_hook(c);
                set_cur_move(MV_TIGER, null_mut());
            }
            SPECIES_SERPENT_RIDER => *serpent_part_busy(rs_cb_ba_serpent_part_index(c)) = null_mut(),
            SPECIES_MACHIVAL => set_cur_move(MV_MACHIVAL, null_mut()),
            _ => {}
        }
    }

    // 0x4a26f0: *max first, then *min, then attack_range from *max (read back: the two may alias). Titus and Pyrul
    // only set attack_range.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_get_move_range(s: *mut ai_state, min: *mut f32, max: *mut f32) {
        count(36);
        let m = match ch_species(owner(s)) {
            SPECIES_EVIL_JOSEPH => cur_move(MV_EVIL_JOSEPH),
            SPECIES_PHOENIX_RIDER => cur_move(MV_PHOENIX),
            SPECIES_GHOST_RIDER => cur_move(MV_GHOST),
            SPECIES_SERPENT_RIDER => *serpent_part_busy(rs_cb_ba_serpent_part_index(owner(s))),
            SPECIES_TITUS => {
                fld!(s, AI_ATTACK_RANGE, f32) = rs_cb_ba_titus_get_attack_reach(owner(s));
                return;
            }
            SPECIES_PYRUL => {
                fld!(s, AI_ATTACK_RANGE, f32) = rs_cb_ba_pyrul_move_range(owner(s));
                return;
            }
            _ => return,
        };
        if !m.is_null() {
            *max = (*m).range_max;
            *min = (*m).range_min;
            fld!(s, AI_ATTACK_RANGE, f32) = *max;
        }
    }

    // 0x4a2870
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_get_attack_range(c: *mut Character, out: *mut f32) -> bool {
        count(37);
        match ch_species(c) {
            SPECIES_TIGER_RIDER => rs_cb_ba_tiger_get_attack_range(c, out),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_get_attack_range(c, out),
            _ => false,
        }
    }

    // 0x4a28b0: a hit serpent copy (not the serpent itself) is switched off.
    #[no_mangle]
    pub unsafe extern "C" fn rs_serpent_part_on_hit(c: *mut Character) -> bool {
        count(38);
        if ch_type(c) == CHAR_TYPE_BOSS && ch_species(c) == SPECIES_SERPENT_RIDER && ch_handle(c) != *refs().serpent_handle {
            rs_cb_ba_boss_part_deactivate(c);
            return true;
        }
        false
    }

    // 0x4a28f0
    unsafe fn is_serpent_part(c: *mut Character) -> bool {
        count(39);
        ch_species(c) == SPECIES_SERPENT_RIDER && rs_cb_ba_serpent_part_index(c) != 0
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_is_serpent_part(c: *mut Character) -> bool {
        is_serpent_part(c)
    }

    // 0x4a2920: Machival never returns true (the defence roll runs after its area test).
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_attack_test_dispatch(lc: *mut living_combat) -> bool {
        count(40);
        if ch_type(lc_owner(lc)) == CHAR_TYPE_BOSS {
            match ch_species(lc_owner(lc)) {
                SPECIES_SERPENT_RIDER => {
                    if rs_cb_ba_get_special_skill(lc) == SKILL_SERPENT_WHIP_MULTI {
                        if rs_cb_ba_serpent_whip_test(lc_owner(lc)) {
                            rs_cb_ba_set_40(lc, 1);
                        }
                        return true;
                    }
                }
                SPECIES_TENTACLE_BEAST => {
                    if rs_cb_ba_tentacle_get_attack_kind(lc_owner(lc)) == 0 && rs_cb_ba_tentacle_collect_area_hits(lc_owner(lc)) {
                        rs_cb_ba_set_40(lc, 1);
                        return true;
                    }
                }
                SPECIES_TITUS => {
                    if rs_cb_ba_titus_get_attack_kind(lc_owner(lc)) == 3 && rs_cb_ba_titus_collect_area_hits(lc_owner(lc)) {
                        rs_cb_ba_set_40(lc, 1);
                        return true;
                    }
                }
                SPECIES_GHOST_RIDER => {
                    if rs_cb_ba_ghost_is_own_move(lc_owner(lc)) == 4 && rs_cb_ba_ghost_attack_test(lc_owner(lc)) {
                        rs_cb_ba_set_40(lc, 1);
                        return true;
                    }
                }
                SPECIES_PYRUL => {
                    if rs_cb_ba_pyrul_is_own_move(lc_owner(lc)) == 0 {
                        if rs_cb_ba_pyrul_attack_test_class0(lc_owner(lc)) {
                            rs_cb_ba_set_40(lc, 1);
                            return true;
                        }
                    } else if rs_cb_ba_pyrul_is_own_move(lc_owner(lc)) == 2 && rs_cb_ba_pyrul_attack_test_class2(lc_owner(lc)) {
                        rs_cb_ba_set_40(lc, 1);
                        return true;
                    }
                }
                SPECIES_MUROD_ONI => {
                    if rs_cb_ba_murod_oni_get_attack_kind(lc_owner(lc)) == 4 && rs_cb_ba_murod_oni_collect_area_hits(lc_owner(lc)) {
                        rs_cb_ba_set_40(lc, 1);
                        return true;
                    }
                }
                SPECIES_MACHIVAL => {
                    if rs_cb_ba_machival_get_attack_kind() == 7 {
                        if rs_cb_ba_machival_attack_test(lc_owner(lc)) {
                            rs_cb_ba_set_40(lc, 1);
                        }
                    } else if rs_cb_ba_machival_get_attack_kind() == 3 && rs_cb_ba_machival_collect_area_hits(lc_owner(lc)) {
                        rs_cb_ba_set_40(lc, 1);
                    }
                }
                _ => {}
            }
        }
        false
    }

    // 0x4a2b80: the Ghost Rider's resolve runs, and the normal one after it (false).
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_attack_resolve_dispatch(lc: *mut living_combat) -> bool {
        count(41);
        if ch_type(lc_owner(lc)) == CHAR_TYPE_BOSS {
            match ch_species(lc_owner(lc)) {
                SPECIES_SERPENT_RIDER => {
                    if rs_cb_ba_get_special_skill(lc) == SKILL_SERPENT_WHIP_MULTI {
                        rs_cb_ba_serpent_whip_resolve_hit(lc_owner(lc));
                        return true;
                    }
                }
                SPECIES_GHOST_RIDER => {
                    if rs_cb_ba_ghost_is_own_move(lc_owner(lc)) == 4 {
                        rs_cb_ba_ghost_resolve_hit(lc_owner(lc));
                    }
                }
                SPECIES_TENTACLE_BEAST => {
                    if rs_cb_ba_tentacle_get_attack_kind(lc_owner(lc)) == 0 {
                        rs_cb_ba_tentacle_apply_area_hits(lc_owner(lc));
                        return true;
                    }
                }
                SPECIES_TITUS => {
                    if rs_cb_ba_titus_get_attack_kind(lc_owner(lc)) == 3 {
                        rs_cb_ba_titus_apply_area_hits(lc_owner(lc));
                        return true;
                    }
                }
                SPECIES_PYRUL => {
                    if rs_cb_ba_pyrul_is_own_move(lc_owner(lc)) == 0 {
                        rs_cb_ba_pyrul_resolve_hit(lc_owner(lc));
                        return true;
                    } else if rs_cb_ba_pyrul_is_own_move(lc_owner(lc)) == 2 {
                        rs_cb_ba_pyrul_resolve_hit(lc_owner(lc));
                        return true;
                    }
                }
                SPECIES_MUROD_ONI => {
                    if rs_cb_ba_murod_oni_get_attack_kind(lc_owner(lc)) == 4 {
                        rs_cb_ba_murod_oni_apply_area_hits(lc_owner(lc));
                        return true;
                    }
                }
                SPECIES_MACHIVAL => {
                    if rs_cb_ba_machival_get_attack_kind() == 7 || rs_cb_ba_machival_get_attack_kind() == 3 {
                        rs_cb_ba_machival_apply_area_hits(lc_owner(lc));
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    // 0x4a2d40
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_is_not_boss(c: *mut Character) -> bool {
        count(42);
        ch_type(c) != CHAR_TYPE_BOSS
    }

    // 0x4a2d50
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_move_trigger_dispatch(c: *mut Character) -> bool {
        count(43);
        if ch_species(c) == SPECIES_TIGER_RIDER {
            return rs_cb_ba_tiger_move_trigger(c);
        }
        false
    }

    // 0x4a2d70: Titus and Pyrul move without path finding.
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_uses_pathfinding(c: *mut Character) -> bool {
        count(44);
        !(ch_type(c) == CHAR_TYPE_BOSS && matches!(ch_species(c), SPECIES_TITUS | SPECIES_PYRUL))
    }

    // 0x4a2da0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_hook_dispatch_51_c1(boss: *mut Character, target: *mut Character) -> bool {
        count(45);
        match ch_species(boss) {
            SPECIES_LUMINAR => rs_cb_ba_luminar_hold_attack(boss, target),
            SPECIES_TITUS => rs_cb_ba_titus_hold_attack(boss, target),
            _ => false,
        }
    }

    // 0x4a2de0
    unsafe fn threat_find(handle: i32, table: *mut boss_threat) -> i32 {
        count(46);
        for i in 0..BOSS_MAX_THREATS {
            if (*table.add(i)).handle == handle {
                return i as i32;
            }
        }
        -1
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_threat_find(handle: i32, table: *mut boss_threat) -> i32 {
        threat_find(handle, table)
    }

    // 0x4a2e00
    unsafe fn target_filter(boss: *mut Character, t: *mut boss_target) {
        count(47);
        match ch_species(boss) {
            SPECIES_TITUS => rs_cb_ba_titus_filter_target(t),
            SPECIES_PYRUL => rs_cb_ba_pyrul_target_filter(boss, t),
            SPECIES_MUROD_ONI => rs_cb_ba_murod_oni_evaluate_target(boss, t),
            SPECIES_MUROD => rs_cb_ba_murod_filter_target(boss, t),
            SPECIES_EVIL_URATH => rs_cb_ba_evil_urath_filter_target(boss, t),
            SPECIES_GHOST_RIDER => rs_cb_ba_ghost_target_flags(boss, t),
            SPECIES_EVIL_JOSEPH => rs_cb_ba_evil_joseph_filter_target(boss, t),
            SPECIES_MACHIVAL => rs_cb_ba_machival_filter_target(boss, t),
            SPECIES_SERPENT_RIDER => rs_cb_ba_serpent_evaluate_target(boss, t),
            SPECIES_PHOENIX_RIDER => rs_cb_ba_phoenix_evaluate_target(boss, t),
            _ => {}
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_target_filter_dispatch(boss: *mut Character, t: *mut boss_target) {
        target_filter(boss, t)
    }

    // 0x4a2f60: one candidate (the block the C++ writes out twice). The list is not bounded (the callers' arrays).
    unsafe fn list_candidate(boss: *mut Character, c: *mut Character, list: *mut boss_target, table: *mut boss_threat, n: &mut i32) {
        let mut q = ai_target_query {
            self_: boss,
            candidate: c,
            _unk08: 10,
            _pad14: 0,
            result: null_mut(),
            best: fld!(ch_info(boss), CI_FOV_RANGE, f32),
            _pad24: 0,
        };
        rs_cb_ba_ai_score_target(&mut q, true);
        let seen = q.best < fld!(ch_info(boss), CI_FOV_RANGE, f32);
        let t = threat_find(ch_handle(c), table);
        if (t != -1 && !rs_cb_ba_timer_elapsed(&mut (*table.offset(t as isize)).timer)) || seen {
            let e = list.offset(*n as isize);
            (*e).character = c;
            (*e).dist = rs_cb_ba_distance_between_edges(boss, c, true, -1);
            (*e).flags = 0;
            target_filter(boss, e);
            *n += 1;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_target_list_build(boss: *mut Character, list: *mut boss_target, table: *mut boss_threat) -> i32 {
        count(48);
        let mut n = 0;
        if *refs().game_flags & GF_SINGLE_PLAYER != 0 {
            let g = fld!(ch_ai(*refs().cur_character), AI_GROUP, *mut u8);
            if !g.is_null() {
                let mut i = 0;
                while i < fld!(g, GRP_COUNT, i32) {
                    let c = rs_cb_ba_living_from_handle(*(g.add(GRP_MEMBERS) as *mut i32).offset(i as isize));
                    if !c.is_null() {
                        list_candidate(boss, c, list, table, &mut n);
                    }
                    i += 1;
                }
            }
        } else {
            let party = refs().party_list;
            let mut p = fld!(party, PL_NEXT, *mut Player);
            while p != party {
                let c = rs_cb_ba_living_from_handle(fld!(p, PL_HANDLE, i32));
                if !c.is_null() {
                    list_candidate(boss, c, list, table, &mut n);
                }
                p = fld!(p, PL_NEXT, *mut Player);
            }
        }
        n
    }

    // 0x4a31c0: list[pick].character is read without a test (as the C++).
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_target_list_pick(
        list: *mut boss_target,
        n: i32,
        table: *mut boss_threat,
        cur_target: i32,
        exclude_cur: bool,
        mask: u32,
    ) -> i32 {
        count(49);
        if n == 0 {
            return -1;
        }
        let at = |i: i32| list.offset(i as isize);
        if mask == 0x8000_0000 {
            let mut handle = -1;
            let mut best = 1000.0f32;
            for i in 0..n {
                let e = at(i);
                if !(*e).character.is_null() && (*e).dist < best {
                    handle = ch_handle((*e).character);
                    best = (*e).dist;
                }
            }
            return handle;
        }
        let mut total = 0.0f32;
        let mut sum = 0.0f32;
        for i in 0..n {
            let e = at(i);
            if !(*e).character.is_null() {
                let t = threat_find(ch_handle((*e).character), table);
                if t != -1 {
                    let r = table.offset(t as isize);
                    sum = maths::sum_sub(sum, (*r).threat[0], (*r).threat[1]);
                }
            }
        }
        let mut candidates = 0;
        for i in 0..n {
            let e = at(i);
            let is_cur = !(*e).character.is_null() && ch_handle((*e).character) == cur_target;
            let use_ = !(mask != 0 && (*e).flags & mask == 0);
            if !(*e).character.is_null() && use_ {
                candidates += 1;
                let mut w = maths::base_weight(sum);
                let t = threat_find(ch_handle((*e).character), table);
                if t != -1 {
                    let r = table.offset(t as isize);
                    w = maths::own_weight(w, (*r).threat[0], (*r).threat[1]);
                }
                if is_cur {
                    w *= 1.2;
                    if exclude_cur {
                        w = 0.0;
                    }
                }
                total += w;
                (*e).score = total;
            } else {
                (*e).score = total;
            }
        }
        if candidates != 0 {
            for i in 0..n {
                (*at(i)).score /= total;
            }
            let r = rs_cb_ba_frand();
            let mut pick = -1;
            for i in 0..n {
                if r <= (*at(i)).score {
                    pick = i;
                    break;
                }
            }
            if pick != -1 {
                return ch_handle((*at(pick)).character);
            }
        }
        -1
    }

    // 0x4a33b0: the mount is unlinked, loses its target and is marked for deletion (obj flags: active off, delete on).
    #[no_mangle]
    pub unsafe extern "C" fn rs_rider_unlink_mount(rider: *mut Character) {
        count(50);
        let mount = rs_cb_ba_get_mount(rider);
        if !mount.is_null() {
            fld!(mount, CH_MOUNT_FLAGS, u32) = 0;
            fld!(mount, CH_MOUNT_LINK, i32) = -1;
            fld!(ch_ai(mount), AI_TARGET, i32) = -1;
            fld!(mount, CH_FLAGS, u32) &= !0x20;
            fld!(mount, CH_OBJ_FLAGS, u32) = (fld!(mount, CH_OBJ_FLAGS, u32) & !1) | 4;
            fld!(rider, CH_MOUNT_FLAGS, u32) = 0;
            fld!(rider, CH_MOUNT_LINK, i32) = -1;
        }
    }

    // 0x4a3410
    #[no_mangle]
    pub unsafe extern "C" fn rs_rand_int_range(lo: i32, hi: i32) -> i32 {
        count(51);
        maths::int_range(lo, hi, rs_cb_ba_frand())
    }

    // 0x4a3440: the running sums are recomputed in the second pass (the same f32 additions in the same order) instead
    // of kept in an array, so n > 10 (the C++ writes past its float[10]; counted) overruns nothing here.
    #[no_mangle]
    pub unsafe extern "C" fn rs_rand_weighted_index(weights: *mut f32, n: i32) -> i32 {
        count(52);
        if n > 10 {
            count(E_WEIGHTED_N);
        }
        let mut sum = 0.0f32;
        for i in 0..n {
            sum += *weights.offset(i as isize);
        }
        let r = rs_cb_ba_frand();
        let mut run = 0.0f32;
        for i in 0..n {
            run += *weights.offset(i as isize);
            if r <= run / sum {
                return i;
            }
        }
        -1
    }

    // 0x4a34d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_rider_sound_timer_reset() {
        count(53);
        rs_cb_ba_timer_set(refs().sound_timer, 0);
    }

    // 0x4a34e0: a quarter of the time no sound; next try in 2-8 s.
    #[no_mangle]
    pub unsafe extern "C" fn rs_boss_rider_random_sound(pos: *mut vector3) {
        count(54);
        if rs_cb_ba_timer_elapsed(refs().sound_timer) {
            if *refs().game_flags & GF_CUTSCENE == 0 && *refs().game_flags & GF_LEADER_SOUND != 0 {
                let r = rs_cb_ba_frand();
                if r < 0.25 {
                    rs_cb_ba_sound_play_3d_at(8, pos);
                } else if r < 0.5 {
                    rs_cb_ba_sound_play_3d_at(9, pos);
                } else if r < 0.75 {
                    rs_cb_ba_sound_play_3d_at(10, pos);
                }
            }
            rs_cb_ba_timer_set_random(refs().sound_timer, 2000, 8000);
        }
    }

    // 0x4a3570
    #[no_mangle]
    pub unsafe extern "C" fn rs_level_preload_effects() {
        count(55);
        rs_cb_ba_effects_load_preload_rfx();
    }

    // 0x4a3580
    #[no_mangle]
    pub unsafe extern "C" fn rs_level_page_in_characters() {
        count(56);
        rs_cb_ba_level_page_in_textures();
        let list = refs().living_list;
        let mut c = fld!(list, CH_LIVE_NEXT, *mut Character);
        while c != list {
            rs_cb_ba_page_in_textures(c);
            if !ch_info(c).is_null() && !fld!(ch_info(c), CI_ALT_PARENT, *mut u8).is_null() {
                let mut i = 0i32;
                while i < fld!(fld!(ch_info(c), CI_ALT_TEXTURES, *mut u8), AT_COUNT, u16) as i32 {
                    let at = fld!(ch_info(c), CI_ALT_TEXTURES, *mut u8);
                    rs_cb_ba_gr_page_in(*(at.add(AT_BITMAPS) as *mut i32).offset(i as isize), 0);
                    i += 1;
                }
            }
            rs_cb_ba_charinfo_page_in_sounds(ch_info(c));
            c = fld!(c, CH_LIVE_NEXT, *mut Character);
        }
        if *refs().lamp_glow_bitmap != -1 {
            rs_cb_ba_gr_page_in(*refs().lamp_glow_bitmap, 0);
        }
        rs_cb_ba_snd_load(0, false);
        rs_cb_ba_snd_load(1, false);
    }
}
