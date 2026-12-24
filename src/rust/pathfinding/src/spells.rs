//! Round 4 of the parallel Rust port (2026-12-15): game/spells.cpp (Sum.exe 0x479b60-0x47f857): the spell table's
//! lookups, the status effect tables, the cast parameters (spell_prepare_cast and its resist, target value and damage
//! rolls), the effects of a prepared cast (spell_cast_launch_effects), the sounds, the ground effects and their floor
//! probes, the missile slots, the summons (summon_create, summon_dismiss, cmd_summon) and the spell effect records.
//! src/rust/notes/spells.md has the pre-port check, the ledger and the traps.
//!
//! Each `rs_spells_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD), as read in the clang x64 assembly of the unit
//! (2026-12-15), with the 64-bit fixes D27208-D27212 of the round's pre-port check:
//! - a float expression of more than one operation is evaluated in double and rounded at the store, the argument,
//!   the cast or the return; an int operand is converted to double (cvtsi2sd; clang's cvtsi2ss where it can prove the
//!   value exact gives the same); `(int)` of a double is cvttsd2si (`cvtt`, i32::MIN out of range);
//! - single float operations are written in f32 (one rounding either way);
//! - the vector3 operators round each component, `cross` computes each component in double.
//! Left in C++ (the unit's other functions): spells_parse_table (a TextFile local, whose destructor closes the file),
//! spell_spawn_creature (four Character list heads: constructors and destructors), spell_cast_execute (the local
//! `spell_vec where` has a destructor, D5508), the spell_vec members and the static initialisers.
//!
//! All data stays C++'s (spells, spell_groups, spell_missiles, spell_effects, spell_string_pool, the unit's
//! constant tables), reached by plain names, as are the game's globals the unit reads. Character, char_info,
//! ItemType, effect_object, Player, ai_group, skill_info and the unit's records are read through byte offsets (the
//! same numbers are static_asserts in src/decomp/include/engine/rust/spells_rust.h). Every call out of the unit goes
//! through the `extern "C"` shims `rs_spells_cb_*` of src/decomp/modern/rust_spells.cpp, except the C runtime's
//! `_stricmp`, `strcmp`, `sprintf` and `printf`. Calls between the unit's ported functions are plain Rust calls,
//! counted; calls to the three functions left in C++ go through shims.
//!
//! `cargo test` builds only the arithmetic below (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test (no C++ data).
pub mod maths {
    use crate::glue::{cvtt, floor_i32};

    /// damage_type_to_status 0x47a8c0: the status a spell gives, -1 none.
    pub fn damage_type_to_status(spell: i32) -> i32 {
        match spell {
            0x02 => 5,                                         // STATUS_REGEN
            0x08 | 0x56 => 1,                                  // STATUS_SILENCE
            0x07 | 0x55 => 0,                                  // STATUS_BLIND
            0x13 | 0x15 => 4,                                  // STATUS_BLESS
            0x17 | 0x58 => 3,                                  // STATUS_CURSE
            0x16 => 2,                                         // STATUS_FAITH
            0x10 => 6,                                         // STATUS_POWER
            0x22 | 0x3d | 0x49 | 0x4c | 0x50 | 0x5a => 10,     // STATUS_PARALYZE
            0x21 | 0x25 | 0x43 => 9,                           // STATUS_SLEEP
            0x06 | 0x3c | 0x59 => 11,                          // STATUS_POISON
            0x24 => 0x10,
            0x0e => 7,
            0x0b => 8,
            _ => -1,
        }
    }

    /// status_effect_modifier 0x47a9c0: the products in double, rounded once at the return.
    pub fn status_effect_modifier(status: i32, level: i32) -> f32 {
        let l = level as f64;
        match status {
            2 | 3 | 4 => ((l * 4.0) * (0.01f32 as f64)) as f32,
            5 => (l * 2.0) as f32,
            11 => (-(l * 2.0)) as f32,
            0xe => (-(l * 8.0)) as f32,
            0xf => (-(l * 4.0)) as f32,
            0x10 => (l * 10.0) as f32,
            8 => {
                if level >= 50 {
                    1.0
                } else {
                    0.0
                }
            }
            _ => 0.0,
        }
    }

    /// spell_get_duration_ms 0x47aa80.
    pub fn spell_get_duration_ms(spell: i32, level: i32) -> i32 {
        match spell {
            0x02 | 0x06 | 0x13 | 0x15 | 0x16 | 0x3c | 0x59 => 120000,
            0x07 | 0x08 | 0x0e | 0x10 | 0x17 | 0x21 | 0x25 | 0x3d | 0x43 | 0x55 | 0x56 | 0x58 | 0x5a => 60000,
            0x50 => 20000,
            0x49 => 3000,
            0x22 => 30000,
            0x0b => level.wrapping_mul(3000),
            0x4c => 180000,
            _ => 0,
        }
    }

    /// status_effect_duration 0x47ab60, with spells[0x0b].loop_time passed in.
    pub fn status_effect_duration(status: i32, loop_time_0b: i16) -> i32 {
        match status {
            5 => 20000,
            11 => 10000,
            0xe | 0xf => 2000,
            0x11 => 5000,
            8 => (loop_time_0b as i32).wrapping_mul(1000),
            _ => 0,
        }
    }

    /// spell_compute_resist's resist: `1 - (1 - (magic + 0.5 - power * 0.04f)) * hit`, in double, rounded once.
    pub fn resist(magic: f32, hit: f32, power: i32) -> f32 {
        let t = (magic as f64 + 0.5) - power as f64 * (0.04f32 as f64);
        (1.0 - (1.0 - t) * hit as f64) as f32
    }

    /// The hit chance of the species 0xb6 caster: `pct = level * 2.0f` (exact), `pct * 0.01f`, both float stores.
    pub fn hit_from_level(level: i16) -> f32 {
        let pct = (level as f64 * 2.0) as f32;
        pct * 0.01f32
    }

    /// One die of spell_roll_amount: `(int)floor(frand() * die + 1.0f)` in double, converted to float for the sum.
    pub fn die_roll(r: f32, die: i32) -> f32 {
        floor_i32(r as f64 * die as f64 + 1.0) as f32
    }

    /// spell_roll_amount's tail: `(party + 1.0f) * total` in double, rounded at the return; party is 0 when the
    /// total is positive and negated (-0.0 included) for a target that is not in the party.
    pub fn party_scale(n: i32, negate: bool, total: f32) -> f32 {
        let mut party: f32 = match n {
            3 => 0.15,
            4 => 0.3,
            5 => 0.45,
            _ => 0.0,
        };
        if negate {
            party = -party;
        }
        if total > 0.0 {
            party = 0.0;
        }
        ((party as f64 + 1.0) * total as f64) as f32
    }

    /// The level of a combat-skill cast (source type 6): `(int)(bonus * (int)(level * k))`, the bonus
    /// `chain * 0.15f + 1.0f` kept in double (D27208), k = 0.33333334f, 0.25f or 0.5f.
    pub fn chain_level(chain: i32, level: i16, k: f32) -> i32 {
        let bonus = chain as f64 * (0.15f32 as f64) + 1.0;
        let base = cvtt(level as f64 * k as f64);
        cvtt(bonus * base as f64)
    }

    /// summon_create's multiplayer level `(int)(skill * 5.0f + level + 0.5f)`.
    pub fn summon_level_mp(skill: f32, level: i16) -> i32 {
        cvtt(skill as f64 * 5.0 + level as f64 + 0.5)
    }

    /// summon_create's level outside the party `(int)((skill + 0.5f) * level + 0.5f)`.
    pub fn summon_level(skill: f32, level: i16) -> i32 {
        cvtt(level as f64 * (skill as f64 + 0.5) + 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    #[test]
    fn tables() {
        assert_eq!(damage_type_to_status(0x22), 10);
        assert_eq!(damage_type_to_status(0x24), 0x10);
        assert_eq!(damage_type_to_status(0x5b), -1);
        assert_eq!(spell_get_duration_ms(0x0b, 7), 21000);
        assert_eq!(spell_get_duration_ms(0x0b, i32::MAX), i32::MAX.wrapping_mul(3000));
        assert_eq!(status_effect_duration(8, 11), 11000);
        assert_eq!(status_effect_modifier(8, 49), 0.0);
        assert_eq!(status_effect_modifier(8, 50), 1.0);
        // (10 * 4) * 0.00999999977648 = 0.399999991059, one rounding
        assert_eq!(status_effect_modifier(2, 10), (40.0f64 * 0.01f32 as f64) as f32);
    }
    #[test]
    fn chain_bonus() {
        // D27208: chain 2 gives a bonus of 1.30000001788 in double; as a float local it was 1.29999995232,
        // and (int)(1.29999995 * 10) = 12 where the binary's 53-bit value gives 13.
        assert_eq!(chain_level(2, 30, 0.33333334), 13);
        let rounded = (2.0f64 * (0.15f32 as f64) + 1.0) as f32;
        assert_eq!(crate::glue::cvtt(rounded as f64 * 10.0), 12);
    }
    #[test]
    fn rolls() {
        assert_eq!(die_roll(0.0, -6), 1.0);
        assert_eq!(die_roll(0.999969482421875, 6), 6.0);
        assert_eq!(party_scale(3, true, -10.0), ((1.0 - 0.15f32 as f64) * -10.0) as f32);
        assert_eq!(party_scale(5, false, 10.0), 10.0);
        assert_eq!(resist(0.0, 1.0, 0), 0.5);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use crate::glue::cvtt;
    use core::ffi::{c_char, c_int};
    use core::ptr::{addr_of, addr_of_mut, null, null_mut};

    // ---- The C++ layouts (64-bit) -------------------------------------------------------------------------------

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct M3 {
        pub r: V3,
        pub u: V3,
        pub f: V3,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct V2 {
        pub x: f32,
        pub y: f32,
    }
    /// spell_cast_params (0x34): the bit-field word (bit 0 never written, mode bits 1-6 signed, value bits 7-28,
    /// kind bits 29-31), then 12 slots read as int or float.
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Params {
        pub w: u32,
        pub t: [u32; 12],
    }
    impl Params {
        #[inline(always)]
        fn set_mode(&mut self, m: i32) {
            self.w = (self.w & !0x7e) | (((m as u32) & 0x3f) << 1);
        }
        #[inline(always)]
        fn mode(&self) -> i32 {
            ((self.w << 25) as i32) >> 26
        }
        #[inline(always)]
        fn set_value(&mut self, v: u32) {
            self.w = (self.w & !(0x3f_ffff << 7)) | ((v & 0x3f_ffff) << 7);
        }
        #[inline(always)]
        fn value(&self) -> u32 {
            (self.w >> 7) & 0x3f_ffff
        }
        #[inline(always)]
        fn set_kind(&mut self, k: u32) {
            self.w = (self.w & 0x1fff_ffff) | ((k & 7) << 29);
        }
        #[inline(always)]
        fn ti(&mut self, i: usize, v: i32) {
            self.t[i] = v as u32;
        }
        #[inline(always)]
        fn tf(&mut self, i: usize, v: f32) {
            self.t[i] = v.to_bits();
        }
    }
    const _: () = assert!(core::mem::size_of::<Params>() == 0x34);
    /// avoid_area_desc (0x30).
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct AvoidDesc {
        pub unk00: i32,
        pub shape: i32,
        pub cx: f32,
        pub cz: f32,
        pub ax: f32,
        pub az: f32,
        pub bx: f32,
        pub bz: f32,
        pub extent_a: f32,
        pub extent_b: f32,
        pub unk28: f32,
        pub owner: i32,
    }
    const _: () = assert!(core::mem::size_of::<AvoidDesc>() == 0x30);
    /// lobj_ray (0x4c) and lobj_hit (0x2c).
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct LobjRay {
        pub start: V3,
        pub dir: V3,
        pub unk18: f32,
        pub flags: i32,
        pub require_flags: u32,
        pub exclude_flags: u32,
        pub unk28: i32,
        pub unk2c: i32,
        pub min_radius: f32,
        pub local_start: V3,
        pub local_dir: V3,
    }
    const _: () = assert!(core::mem::size_of::<LobjRay>() == 0x4c);
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct LobjHit {
        pub num_hits: i32,
        pub t: f32,
        pub rest: [u32; 9],
    }
    const _: () = assert!(core::mem::size_of::<LobjHit>() == 0x2c);
    /// spell_hit (0x60 in the 64-bit build; the cast parameters at +0x2c, D27212).
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Hit {
        pub spell: i32,
        pub source: i32,
        pub pos: *mut V3,
        pub orient: *mut M3,
        pub source_type: i32,
        pub pad1c: u32,
        pub item: *mut u8,
        pub power: f32,
        pub params: Params,
    }
    const _: () = assert!(core::mem::size_of::<Hit>() == 0x60);

    pub type Ch = *mut u8; // Character *
    pub type Fx = *mut u8; // effect_object *

    // Character (0x828).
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
    const CH_AI_FLAGS: usize = CH_AI + 0x58;
    const CH_AI_CAST_POINT: usize = CH_AI + 0x70;
    const CH_AI_EMERGE_MOVE: usize = CH_AI + 0x1b4;
    const CH_AI_DISABLE_TIMER: usize = CH_AI + 0x1c0;
    const CH_AI_GROUP: usize = CH_AI + 0x1c8;
    const CH_CHAIN_COUNT: usize = 0x5a8 + 0x2c;
    const CH_BASE_MAX_HP: usize = 0x658;
    const CH_HP: usize = 0x65c;
    const CH_AP: usize = 0x662;
    const CH_LEVEL: usize = 0x664;
    const CH_MOVE_FX: usize = 0x670;
    const CH_LAYER: usize = 0x6f0;
    const CH_CUR_ANIM: usize = 0x730;
    const CH_INFO: usize = 0x788;
    const CH_EQUIPMENT: usize = 0x7c8;
    // char_info (0x488), skill_info (0x48), Player, ai_group, ItemType and its effects, character_instance.
    const CI_SIZE: usize = 0x488;
    const CI_SPECIES: usize = 0x20;
    const CI_SPECIAL_ARG: usize = 0x4e;
    const CI_REFLEX_ARG: usize = 0x56;
    const CI_FLAGS: usize = 0x300;
    const SK_SIZE: usize = 0x48;
    const SK_HP_SHARE: usize = 0x10;
    const SK_SPELL: usize = 0x1c;
    const SK_FLAGS: usize = 0x28;
    const PL_NEXT: usize = 0x0;
    const PL_CHAR_INFO: usize = 0x10;
    const PL_HANDLE: usize = 0x14;
    const PL_FLAGS: usize = 0x18;
    const PL_MP_OWNER: usize = 0x20;
    const PL_LENT_MAX_HP: usize = 0x190;
    const AG_NUM_ENEMIES: usize = 0x1c;
    const AG_ENEMIES: usize = 0x20;
    const IT_CHARGE_EFFECT: usize = 0x90;
    const IT_WEAPON_TRIGGERED: usize = 0xd8;
    const IT_ARMOUR_TRIGGERED: usize = 0x138;
    const TE_VALUE: usize = 0x8;
    const CE_UNK0C: usize = 0xc;
    const IT_SIZE: usize = 0x148;
    const II_TYPE: usize = 0x8; // item_info.type
    const CHI_UNKB4: usize = 0xcc;
    // effect_object (0x130).
    const FX_POS: usize = 0x1c;
    const FX_ORIENT: usize = 0x48;
    const FX_HANDLE: usize = 0x90;
    const FX_NEXT: usize = 0xa8;
    const FX_INSTANCE: usize = 0xb8;
    const FX_KIND: usize = 0xc0;
    const FX_SPELL: usize = 0xc4;
    const FX_SOURCE: usize = 0xc8;
    const FX_CASTER: usize = 0xcc;
    const FX_OWNER: usize = 0xd0;
    const FX_TIMER: usize = 0xf8;
    const FX_AVOID_AREA: usize = 0x11c;
    const FX_SPELL_EFFECT: usize = 0x128;
    // spell_info (0xa8) and its sound_ref fields (0x10: name, handle, params).
    const SP_SIZE: usize = 0xa8;
    const SP_INDEX: usize = 0x4;
    const SP_NAME: usize = 0x8;
    const SP_CAST_EFFECT: usize = 0x10;
    const SP_CAST_SOUND: usize = 0x18;
    const SP_HIT_EFFECT: usize = 0x28;
    const SP_HIT_SOUND: usize = 0x30;
    const SP_PRELOADED_HIT: usize = 0x40;
    const SP_MISC_EFFECT: usize = 0x48;
    const SP_MISC_SOUND: usize = 0x50;
    const SP_BANISH_SOUND: usize = 0x68;
    const SP_VARIATION: usize = 0x78;
    const SP_HIT_CHANCE: usize = 0x84;
    const SP_DIE: usize = 0x88;
    const SP_LOOP_TIME: usize = 0x92;
    const SP_EMERGE_TIME: usize = 0x94;
    const SP_DISTANCE: usize = 0x98;
    const SP_FLAGS: usize = 0x9c;
    const SP_DAMAGE_TYPE: usize = 0xa0;
    const SP_TARGET_RADIUS: usize = 0xa4;
    const SR_NAME: usize = 0x0;
    const SR_HANDLE: usize = 0x8;
    const SR_PARAMS: usize = 0xc;
    // spell_cast_request (0x68).
    const RQ_CASTER: usize = 0x0;
    const RQ_SPELL: usize = 0x8;
    const RQ_TARGET: usize = 0xc;
    const RQ_TARGET_POS: usize = 0x10;
    const RQ_LAYER: usize = 0x18;
    const RQ_UNK14: usize = 0x1c;
    const RQ_SOURCE_TYPE: usize = 0x20;
    const RQ_UNK1C: usize = 0x24;
    const RQ_PARAMS: usize = 0x30;
    // spell_missile (0x34): handle, orient (+4), pos (+0x28); spell_effect (0x34); spell_group (0x10).
    const MS_SIZE: usize = 0x34;
    const SE_SIZE: usize = 0x34;
    const SG_SIZE: usize = 0x10;

    const MAX_SPELLS: i32 = 108;
    const MAX_SPELL_MISSILES: i32 = 20;
    const MAX_SPELL_EFFECTS: i32 = 64;
    const NUM_SPELL_GROUPS: i32 = 8;
    const MAX_SKILLS: i32 = 84;
    const SPELL_OFFENSIVE: u32 = 0x01;
    const SPELL_TARGET_CHARACTER: u32 = 0x02;
    const GF_MULTIPLAYER: i32 = 0x2;
    const PF_SUMMON: u32 = 0x2;
    const PF_HOLD: u32 = 0x4;
    const ARG_STRING: c_int = 2;
    const CF_DEAD: u32 = 0x80;

    // ---- The counters -------------------------------------------------------------------------------------------

    pub const C_PARSE_SOUND: usize = 0;
    pub const C_FREE_STRINGS: usize = 1;
    pub const C_RESET_RUNTIME: usize = 2;
    pub const C_FIND_BY_NAME: usize = 3;
    pub const C_FIND_BY_CAST_ID: usize = 4;
    pub const C_GET_GROUP: usize = 5;
    pub const C_GET_CAST_EFFECT: usize = 6;
    pub const C_GET_EFFECT_1C: usize = 7;
    pub const C_GET_HIT_EFFECT: usize = 8;
    pub const C_DAMAGE_TYPE_TO_STATUS: usize = 9;
    pub const C_STATUS_MODIFIER: usize = 10;
    pub const C_DURATION_MS: usize = 11;
    pub const C_STATUS_DURATION: usize = 12;
    pub const C_PREPARE_CAST: usize = 13;
    pub const C_COMPUTE_RESIST: usize = 14;
    pub const C_LAUNCH_EFFECTS: usize = 15;
    pub const C_POOL_FULL: usize = 16;
    pub const C_CAST_SOUND: usize = 17;
    pub const C_HIT_SOUND: usize = 18;
    pub const C_SOUND_34: usize = 19;
    pub const C_PLACE_GROUND: usize = 20;
    pub const C_FIND_GROUND: usize = 21;
    pub const C_PROBE_GROUND: usize = 22;
    pub const C_SET_TIMER: usize = 23;
    pub const C_SPAWN_HIT_FX: usize = 24;
    pub const C_MISSILE_REMOVE: usize = 25;
    pub const C_LAUNCH_MISSILE: usize = 26;
    pub const C_FIRE_MISSILE: usize = 27;
    pub const C_SUMMON_CREATE: usize = 28;
    pub const C_SUMMON_DISMISS: usize = 29;
    pub const C_TARGET_VALUE: usize = 30;
    pub const C_ROLL_AMOUNT: usize = 31;
    pub const C_EFFECT_ADD: usize = 32;
    pub const C_EFFECT_ALLOC: usize = 33;
    pub const C_EFFECT_FREE: usize = 34;
    pub const C_CMD_SUMMON: usize = 35;
    pub const C_COUNT: usize = 36;
    rs_counters!(rs_spells_counters, SpellsCounters, C_COUNT);

    // ---- The C++ data and the C runtime -------------------------------------------------------------------------

    extern "C" {
        static mut spells: u8; // spell_info[108], stride 0xa8: only the address
        static mut spell_groups: u8; // spell_group[8], stride 0x10
        static mut spell_missiles: u8; // spell_missile[20], stride 0x34
        static mut spell_effects: u8; // spell_effect[64], stride 0x34
        static spell_group_skill: [i32; 7];
        static spell_default_hit_effect: *const c_char;
        static summon_species_values: [[u32; 2]; 4]; // {species, float value}
        static mut game_flags: i32;
        static No_resist: bool;
        static All_summons: bool;
        static mut cur_character: Ch;
        static mut cur_summon: Ch;
        static mut summon_player: *mut u8;
        static mut party_list: u8; // Player sentinel: only the address
        static mut living_list: u8; // Character sentinel
        static mut fx_active_list: u8; // effect_object sentinel
        static mut skill_table: u8; // skill_info[84], stride 0x48
        static skill_names: [*const c_char; 84];
        static mut char_infos: u8; // char_info[256], stride 0x488
        static mut item_types: u8; // ItemType[], stride 0x148
        static mut next_arg: [c_char; 256];

        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn strcmp(a: *const c_char, b: *const c_char) -> c_int;

        // The shims (modern/rust_spells.cpp). Character and the other classes' members:
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_records_is_enemy")] fn rs_spells_cb_is_enemy(c: Ch, other: Ch) -> bool;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_harm_get_skill")] fn rs_spells_cb_get_skill(c: Ch, skill: c_int) -> f32;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_harm_get_max_stat")] fn rs_spells_cb_get_max_stat(c: Ch, stat: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_harm_get_resistance")] fn rs_spells_cb_get_resistance(c: Ch, kind: c_int) -> f32;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_harm_has_status")] fn rs_spells_cb_has_status(c: Ch, status: c_int) -> bool;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_records_get_team")] fn rs_spells_cb_get_team(c: Ch) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_records_set_team")] fn rs_spells_cb_set_team(c: Ch, team: c_int);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_motion_set_ai_active")] fn rs_spells_cb_set_ai_active(c: Ch, on: c_int);
        fn rs_spells_cb_ai_class_die(c: Ch);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_char_harm_spell_apply_hit_effects")] fn rs_spells_cb_apply_hit_effects(c: Ch, h: *mut Hit);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_mem_time_gt_invalidate")] fn rs_spells_cb_timer_invalidate(t: *mut u8);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_spells_cb_timer_set(t: *mut u8, ms: c_int);
        fn rs_spells_cb_root_bone(c: Ch) -> c_int;
        fn rs_spells_cb_get_bone_transform(c: Ch, pos: *mut V3, orient: *mut M3, bone: c_int);
        fn rs_spells_cb_vfx_process(fx: Fx);
        fn rs_spells_cb_vfx_find_tag(fx: Fx, name: *const c_char) -> c_int;
        fn rs_spells_cb_vfx_get_tag_transform(fx: Fx, tag: c_int);
        fn rs_spells_cb_vfx_get_node_transform(fx: Fx, pos: *mut V3, orient: *mut M3, node: c_int);
        fn rs_spells_cb_vfx_set_node_world(fx: Fx, node: c_int, pos: *const V3, orient: *const M3);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_parse_strings_Accept")] fn rs_spells_cb_tf_accept(tf: *mut u8, s: *const c_char) -> bool;
        fn rs_spells_cb_tf_parse_string(tf: *mut u8, buf: *mut c_char, size: c_int);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_parse_strings_ParseFloat")] fn rs_spells_cb_tf_parse_float(tf: *mut u8) -> f32;
        fn rs_spells_cb_pool_add(s: *const c_char) -> *const c_char;
        fn rs_spells_cb_pool_release();
        fn rs_spells_cb_savegame_get_int(level: c_int, name: *const c_char) -> c_int;
        fn rs_spells_cb_camera_sequence(pos: *mut V3, m: *mut M3);
        fn rs_spells_cb_ghost_stage() -> c_int;
        fn rs_spells_cb_mp_local_flags() -> i64; // mp_local_player->flags, -1 when there is none
        // The vector and matrix units:
        #[cfg_attr(feature = "retired_spells", link_name = "rs_vq_distance")] fn rs_spells_cb_distance(a: *const V3, b: *const V3) -> f32;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_vq_v3_normalize_safe")] fn rs_spells_cb_normalize_safe(v: *mut V3);
        fn rs_spells_cb_unrotated(out: *mut V3, v: *const V3, m: *const M3);
        fn rs_spells_cb_rotated(out: *mut V3, v: *const V3, m: *const M3);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_vq_v2_normalize")] fn rs_spells_cb_v2_normalize(v: *mut V2) -> f32;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_object_life_matrix_ctor_ruf")] fn rs_spells_cb_matrix_ruf(m: *mut M3, r: *const V3, u: *const V3, f: *const V3);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_matrix_set_from_forward_up")] fn rs_spells_cb_set_from_forward_up(m: *mut M3, f: *const V3, u: *const V3);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_matrix_set_from_forward")] fn rs_spells_cb_set_from_forward(m: *mut M3, f: *const V3);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_matrix_set_from_axis_angle")] fn rs_spells_cb_set_from_axis_angle(m: *mut M3, axis: *const V3, angle: f32);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_gr3d_matrix43_compose")] fn rs_spells_cb_matrix43_compose(oa: *const M3, pa: *const V3, ob: *mut M3, pb: *mut V3);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_vq_angle_and_axis")] fn rs_spells_cb_angle_and_axis(a: *const V3, b: *const V3, axis: *const V3) -> f32;
        // Free functions of other units:
        #[cfg_attr(feature = "retired_spells", link_name = "rs_living_from_handle")] fn rs_spells_cb_living_from_handle(h: c_int) -> Ch;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_obj_from_handle")] fn rs_spells_cb_obj_from_handle(h: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_obj_from_handle_b")] fn rs_spells_cb_obj_from_handle_b(h: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_engine_misc_frand")] fn rs_spells_cb_frand() -> f32;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_object_life_spell_spawn_creature")] fn rs_spells_cb_spawn_creature(out: *mut Ch, caster: Ch, spell: c_int);
        fn rs_spells_cb_fx_attach(eff: *const c_char, h: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_set_target")] fn rs_spells_cb_fx_set_target(fx: c_int, target: c_int);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_create_spell_area")] fn rs_spells_cb_fx_spell_area(spell: c_int, caster: c_int, pos: *const V3, p: *mut Params) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_create_spell_effect_near")] fn rs_spells_cb_fx_effect_near(spell: c_int, caster: c_int, owner: c_int, ms: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_create_spell_effect_at")] fn rs_spells_cb_fx_effect_at(spell: c_int, caster: c_int, owner: c_int, ms: c_int, pos: *const V3,
                                     m: *const M3) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_find_spawn_point")] fn rs_spells_cb_fx_find_spawn_point(out: *mut M3, c: Ch, d: f32);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_create_ground_effect")] fn rs_spells_cb_fx_ground_effect(spell: c_int, caster: c_int, pos: *const V3, m: *const M3) -> c_int;
        fn rs_spells_cb_fx_add_effect(name: *const c_char, pos: *const V3, m: *const M3, flag: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_create_missile")] fn rs_spells_cb_fx_missile(spell: c_int, start: *const V3, m: *const M3, caster: c_int, target: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_destroy")] fn rs_spells_cb_fx_destroy(h: c_int);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_fx_summon_hook_stub")] fn rs_spells_cb_fx_summon_hook(fx: c_int, arg: c_int);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_fx_summon_spawn_effect")] fn rs_spells_cb_summon_spawn_effect(eff: *const c_char, pos: *const V3, m: *const M3, c: Ch, ms: c_int,
                                            radius: f32, layer: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_avoidance_avoid_area_add")] fn rs_spells_cb_avoid_area_add(d: *mut AvoidDesc) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_game_misc_lobj_raycast_all")] fn rs_spells_cb_lobj_raycast_all(ray: *mut LobjRay, hit: *mut LobjHit);
        fn rs_spells_cb_sound_ref_load(r: *mut u8);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_game_sound_sound_play_3d_at")] fn rs_spells_cb_sound_play_3d_at(h: c_int, pos: *const V3) -> c_int;
        fn rs_spells_cb_game_play_sound(h: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_hud_dead_clear_popups")] fn rs_spells_cb_hud_dead_clear_popups();
        #[cfg_attr(feature = "retired_spells", link_name = "rs_party_count_active")] fn rs_spells_cb_party_count_active() -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "_Z14exp_fix_opt_inPKc")] fn rs_spells_cb_exp_fix_opt_in(key: *const c_char) -> c_int;
        fn rs_spells_cb_skill_is_summon(i: c_int) -> bool;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_characterinfo_summon_find_charinfo")] fn rs_spells_cb_summon_find_charinfo(spell: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_gameplay_xp_for_level")] fn rs_spells_cb_xp_for_level(level: c_int) -> c_int;
        fn rs_spells_cb_living_entity_create(ty: c_int, ci: c_int, p: *const V3, m: *const M3, layer: c_int,
                                             level: c_int, placed: bool) -> Ch;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_characterinfo_charinfo_find_by_species")] fn rs_spells_cb_charinfo_find_by_species(sp: c_int) -> c_int;
        fn rs_spells_cb_unequip_slot(c: Ch, slot: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_item_free")] fn rs_spells_cb_item_free(item: *mut u8);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_shops_item_page_in")] fn rs_spells_cb_item_page_in(ty: c_int, slot: c_int, unused: c_int) -> c_int;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_player_alloc_slot")] fn rs_spells_cb_player_alloc_slot() -> *mut u8;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_player_from_handle")] fn rs_spells_cb_player_from_handle(h: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_spells", link_name = "rs_ai_group_add_member")] fn rs_spells_cb_ai_group_add_member(g: *mut u8, c: Ch);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_cutscene_play")] fn rs_spells_cb_cutscene_play(name: *const c_char);
        #[cfg_attr(feature = "retired_spells", link_name = "rs_render_scene_levelrender_fade_out_start")] fn rs_spells_cb_fade_out_start();
        fn rs_spells_cb_mp_broadcast_summon_handle(h: c_int);
        fn rs_spells_cb_mp_summon_map_handle(h: c_int);
        fn rs_spells_cb_mp_summon_claim_release();
        #[cfg_attr(feature = "retired_spells", link_name = "rs_console_saves_process_command")] fn rs_spells_cb_process_command(types: c_int);
        fn rs_spells_cb_console_unknown_summon(arg: *const c_char);
    }
    use crate::glue::cfmt::{printf, sprintf};

    // ---- Small readers --------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    unsafe fn sp(i: i32) -> *mut u8 {
        (addr_of_mut!(spells) as *mut u8).offset(i as isize * SP_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn sp_flags(i: i32) -> u32 {
        rd(sp(i), SP_FLAGS)
    }
    #[inline(always)]
    unsafe fn sp_die(i: i32) -> i32 {
        rd(sp(i), SP_DIE)
    }
    #[inline(always)]
    unsafe fn missile(i: i32) -> *mut u8 {
        (addr_of_mut!(spell_missiles) as *mut u8).offset(i as isize * MS_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn effect(i: i32) -> *mut u8 {
        (addr_of_mut!(spell_effects) as *mut u8).offset(i as isize * SE_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn effects_base() -> *mut u8 {
        addr_of_mut!(spell_effects) as *mut u8
    }
    #[inline(always)]
    unsafe fn skill(i: i32) -> *mut u8 {
        (addr_of_mut!(skill_table) as *mut u8).offset(i as isize * SK_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn charinfo(i: i32) -> *mut u8 {
        (addr_of_mut!(char_infos) as *mut u8).offset(i as isize * CI_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn living_head() -> Ch {
        addr_of_mut!(living_list) as Ch
    }
    #[inline(always)]
    unsafe fn party_head() -> *mut u8 {
        addr_of_mut!(party_list) as *mut u8
    }
    #[inline(always)]
    unsafe fn fx_head() -> Fx {
        addr_of_mut!(fx_active_list) as Fx
    }
    #[inline(always)]
    unsafe fn v3(p: *const u8, off: usize) -> V3 {
        rd(p, off)
    }
    #[inline(always)]
    unsafe fn pv3(p: *mut u8, off: usize) -> *mut V3 {
        p.add(off) as *mut V3
    }
    #[inline(always)]
    unsafe fn pm3(p: *mut u8, off: usize) -> *mut M3 {
        p.add(off) as *mut M3
    }
    #[inline(always)]
    unsafe fn handle(c: *const u8) -> i32 {
        rd(c, CH_HANDLE)
    }
    #[inline(always)]
    unsafe fn ctype(c: *const u8) -> i32 {
        rd(c, CH_TYPE)
    }
    #[inline(always)]
    unsafe fn cflags(c: *const u8) -> u32 {
        rd(c, CH_FLAGS)
    }
    #[inline(always)]
    unsafe fn level(c: *const u8) -> i16 {
        rd(c, CH_LEVEL)
    }
    #[inline(always)]
    unsafe fn info(c: *const u8) -> *mut u8 {
        rd(c, CH_INFO)
    }
    #[inline(always)]
    unsafe fn species(c: *const u8) -> i32 {
        rd(info(c), CI_SPECIES)
    }
    #[inline(always)]
    unsafe fn live_next(c: *const u8) -> Ch {
        rd(c, CH_LIVE_NEXT)
    }
    #[inline(always)]
    unsafe fn add(a: V3, b: V3) -> V3 {
        V3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    unsafe fn sub(a: V3, b: V3) -> V3 {
        V3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    /// vector3::cross: each component in double, rounded at the constructor.
    #[inline(always)]
    fn cross(a: V3, v: V3) -> V3 {
        let w = |x: f32| x as f64;
        V3 {
            x: (w(a.y) * w(v.z) - w(a.z) * w(v.y)) as f32,
            y: (w(a.z) * w(v.x) - w(a.x) * w(v.z)) as f32,
            z: (w(a.x) * w(v.y) - w(a.y) * w(v.x)) as f32,
        }
    }
    #[inline(always)]
    unsafe fn hit_new() -> Hit {
        // spell_hit's constructor (spell -1, source -1, the pointers NULL, 0); the parameter words follow.
        Hit { spell: -1, source: -1, pos: null_mut(), orient: null_mut(), source_type: 0, pad1c: 0, item: null_mut(),
              power: 0.0, params: Params { w: 0, t: [0; 12] } }
    }

    // ---- The functions, in address order --------------------------------------------------------------------------

    /// 0x47a6c0. The spell record argument is not read.
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spells_parse_sound(tf: *mut u8, _spell: *mut u8, r: *mut u8) {
        count(C_PARSE_SOUND);
        wr::<*const c_char>(r, SR_NAME, null());
        wr::<i32>(r, SR_HANDLE, -1);
        if rs_spells_cb_tf_accept(tf, c"$Sound:".as_ptr()) {
            let mut name = [0 as c_char; 0x80];
            rs_spells_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x80);
            wr(r, SR_NAME, rs_spells_cb_pool_add(name.as_ptr()));
            let a = rs_spells_cb_tf_parse_float(tf);
            wr::<u8>(r, SR_PARAMS, cvtt(a as f64 * 255.0) as u8);
            let b = rs_spells_cb_tf_parse_float(tf);
            wr::<u8>(r, SR_PARAMS + 1, cvtt(b as f64) as u8);
            let c = rs_spells_cb_tf_parse_float(tf);
            wr::<u8>(r, SR_PARAMS + 2, cvtt(c as f64) as u8);
        }
    }

    /// 0x47a760
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spells_free_strings() {
        count(C_FREE_STRINGS);
        rs_spells_cb_pool_release();
    }

    /// The spell_effect bit-field word: used bit 0, slot bits 1-6.
    #[inline(always)]
    unsafe fn effect_reset(e: *mut u8) {
        let w: u32 = rd(e, 0);
        wr::<u32>(e, 0, (w & !0x7f) | (0x3f << 1));
    }

    /// 0x47a770
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spells_reset_runtime() {
        count(C_RESET_RUNTIME);
        for i in 0..MAX_SPELL_MISSILES {
            wr::<i32>(missile(i), 0, -1);
        }
        for i in 0..MAX_SPELLS {
            wr::<i32>(sp(i), SP_CAST_SOUND + SR_HANDLE, -1);
            wr::<i32>(sp(i), SP_HIT_SOUND + SR_HANDLE, -1);
            wr::<i32>(sp(i), SP_MISC_SOUND + SR_HANDLE, -1);
            wr::<i32>(sp(i), SP_BANISH_SOUND + SR_HANDLE, -1);
        }
        for i in 0..MAX_SPELL_EFFECTS {
            effect_reset(effect(i));
        }
    }

    /// 0x47a7c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_find_by_name(name: *const c_char) -> i32 {
        count(C_FIND_BY_NAME);
        for i in 0..MAX_SPELLS {
            if _stricmp(name, rd::<*const c_char>(sp(i), SP_NAME)) == 0 {
                return i;
            }
        }
        -1
    }

    /// 0x47a800
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_find_by_cast_id(id: i32) -> i32 {
        count(C_FIND_BY_CAST_ID);
        for i in 0..MAX_SPELLS {
            if rd::<i32>(sp(i), SP_VARIATION) == id {
                return i;
            }
        }
        -1
    }

    /// 0x47a830
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_get_group(spell: i32) -> i32 {
        count(C_GET_GROUP);
        spell_get_group(spell)
    }
    unsafe fn spell_get_group(spell: i32) -> i32 {
        let base = addr_of_mut!(spell_groups) as *mut u8;
        for g in 0..NUM_SPELL_GROUPS {
            let rec = base.add(g as usize * SG_SIZE);
            let n: i32 = rd(rec, 0);
            let first: *mut u8 = rd(rec, 8);
            let mut i = 0;
            while i < n {
                if rd::<i32>(first.offset(i as isize * SP_SIZE as isize), SP_INDEX) == spell {
                    return g;
                }
                i += 1;
            }
        }
        -1
    }

    /// 0x47a870
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_get_cast_effect(spell: i32) -> *const c_char {
        count(C_GET_CAST_EFFECT);
        rd(sp(spell), SP_CAST_EFFECT)
    }

    /// 0x47a880
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_get_effect_1c(spell: i32) -> *const c_char {
        count(C_GET_EFFECT_1C);
        rd(sp(spell), SP_HIT_EFFECT)
    }

    /// 0x47a890
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_get_hit_effect(spell: i32) -> *const c_char {
        count(C_GET_HIT_EFFECT);
        let pre: *const c_char = rd(sp(spell), SP_PRELOADED_HIT);
        if !pre.is_null() {
            return pre;
        }
        if !rd::<*const c_char>(sp(spell), SP_HIT_EFFECT).is_null() {
            spell_default_hit_effect
        } else {
            null()
        }
    }

    /// 0x47a8c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_damage_type_to_status(spell: i32) -> i32 {
        count(C_DAMAGE_TYPE_TO_STATUS);
        maths::damage_type_to_status(spell)
    }

    /// 0x47a9c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_status_effect_modifier(status: i32, level: i32) -> f32 {
        count(C_STATUS_MODIFIER);
        maths::status_effect_modifier(status, level)
    }

    /// 0x47aa80
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_get_duration_ms(spell: i32, level: i32) -> i32 {
        count(C_DURATION_MS);
        maths::spell_get_duration_ms(spell, level)
    }

    /// 0x47ab60
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_status_effect_duration(status: i32) -> i32 {
        count(C_STATUS_DURATION);
        maths::status_effect_duration(status, rd(sp(0x0b), SP_LOOP_TIME))
    }

    // Counted wrappers for the unit's own calls.
    #[inline(always)]
    unsafe fn duration_ms(spell: i32, level: i32) -> i32 {
        rs_spells_spell_get_duration_ms(spell, level)
    }
    #[inline(always)]
    unsafe fn modifier(status: i32, level: i32) -> f32 {
        rs_spells_status_effect_modifier(status, level)
    }

    /// The duration of a status cast by the species 0xc3 / 0xb6 casters, or the spell's own.
    unsafe fn caster_duration(caster: Ch, spell: i32, lvl: i32) -> i32 {
        let s = species(caster);
        if s == 0xc3 {
            cvtt(level(caster) as f64 * 3000.0)
        } else if s == 0xb6 {
            cvtt(level(caster) as f64 * 4000.0)
        } else {
            duration_ms(spell, lvl)
        }
    }

    /// 0x47abe0. `out` is the caller's result (the C++'s return slot): the bit-field word is updated, not set, as the
    /// C++ does (bit 0 is never written).
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_prepare_cast(out: *mut Params, caster: Ch, spell: i32, target: i32,
                                                          item: *mut u8, source_type: i32, power: f32) {
        count(C_PREPARE_CAST);
        prepare_cast(&mut *out, caster, spell, target, item, source_type, power);
    }

    unsafe fn prepare_cast(p: &mut Params, caster: Ch, spell: i32, target: i32, item: *mut u8, source_type: i32,
                           power: f32) {
        let mut magic: f32 = 0.0;
        let mut resist: f32 = 0.0;
        p.set_mode(-1);
        p.set_value(0);
        p.set_kind(0);
        if caster.is_null() {
            return;
        }
        let t = rs_spells_cb_living_from_handle(target);
        if (sp_flags(spell) & SPELL_TARGET_CHARACTER) != 0 && t.is_null() {
            return;
        }
        let dist: f32 = rd(sp(spell), SP_DISTANCE);
        if dist > 0.0 && !t.is_null() && rs_spells_cb_distance(pv3(t, CH_POS), pv3(caster, CH_POS)) > dist {
            return;
        }
        let lvl: i32;
        match source_type {
            6 => {
                let chain: i32 = rd(caster, CH_CHAIN_COUNT);
                let k: f32 = if spell == 0x00 {
                    0.33333334
                } else if spell == 0x04 {
                    0.25
                } else {
                    0.5
                };
                lvl = maths::chain_level(chain, level(caster), k);
            }
            7 => lvl = 100,
            1 => {
                let v = rd::<i16>(info(caster), CI_SPECIAL_ARG) as i32;
                lvl = if v <= 0 { level(caster) as i32 } else { v };
            }
            2 => {
                let v = rd::<i16>(info(caster), CI_REFLEX_ARG) as i32;
                lvl = if v == 0 { level(caster) as i32 } else { v };
            }
            3 | 4 => {
                if item.is_null() {
                    return;
                }
                let e: *mut u8 = rd(item, if source_type == 3 { IT_WEAPON_TRIGGERED } else { IT_ARMOUR_TRIGGERED });
                if e.is_null() {
                    return;
                }
                let v: i32 = rd(e, TE_VALUE);
                lvl = if v == 0 { level(caster) as i32 } else { v };
            }
            5 => {
                if item.is_null() {
                    return;
                }
                let ce: *mut u8 = rd(item, IT_CHARGE_EFFECT);
                if ce.is_null() {
                    return;
                }
                let v: i32 = rd(ce, CE_UNK0C);
                lvl = if v <= 0 { level(caster) as i32 } else { v };
            }
            0 | 8 => lvl = level(caster) as i32,
            _ => return,
        }

        match spell {
            0x02 | 0x06 | 0x07 | 0x08 | 0x0b | 0x0e | 0x10 | 0x13 | 0x15 | 0x16 | 0x22 | 0x24 | 0x25 | 0x3c | 0x3d
            | 0x4c => {
                if (sp_flags(spell) & SPELL_TARGET_CHARACTER) != 0 && t.is_null() {
                    return;
                }
                p.set_mode(3);
                let status = rs_spells_damage_type_to_status(spell);
                p.ti(0, caster_duration(caster, spell, lvl));
                p.tf(1, modifier(status, lvl));
                if target_value(t, spell) <= 0.01 {
                    return;
                }
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                let r = rs_spells_cb_frand();
                if No_resist || (sp_flags(spell) & SPELL_OFFENSIVE) == 0 || r >= resist {
                    p.set_value(1);
                }
                if (sp_flags(spell) & SPELL_OFFENSIVE) != 0 && spell != 0x24 {
                    p.set_kind(2);
                }
            }
            0x3f | 0x3e => {
                if t.is_null() {
                    return;
                }
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                if rs_spells_cb_frand() < resist {
                    return;
                }
                p.set_mode(if spell == 0x3f { 2 } else { 1 });
                p.set_value(1);
                p.tf(0, (lvl as f64 * power as f64 * (0.05f32 as f64)) as f32);
            }
            0x01 => {
                p.set_mode(3);
                p.ti(0, 0);
                p.tf(1, 1.0);
                if lvl < 100 {
                    p.tf(1, 0.0);
                }
                if target_value(t, spell) > 0.01 {
                    p.set_value(1);
                }
            }
            0x17 => {
                for i in 0..6 {
                    p.ti(i, -1);
                }
                p.ti(6, caster_duration(caster, 0x17, lvl));
                p.tf(7, modifier(3, lvl));
                if source_type > 0 && source_type <= 4 {
                    p.ti(0, handle(t));
                    if target_value(t, 0x17) != 0.0 {
                        compute_resist(&mut magic, &mut resist, 0x17, caster, t, lvl, source_type);
                        let r = rs_spells_cb_frand();
                        if No_resist || r >= resist {
                            p.set_value(p.value() | 1);
                        }
                    }
                } else {
                    let mut n = 0usize;
                    let head = living_head();
                    let mut c = live_next(head);
                    while c != head {
                        if rs_spells_cb_is_enemy(caster, c) {
                            if rs_spells_cb_distance(pv3(caster, CH_POS), pv3(c, CH_POS)) < 5.003 {
                                p.ti(n, handle(c));
                                if target_value(c, 0x17) != 0.0 {
                                    compute_resist(&mut magic, &mut resist, 0x17, caster, c, lvl, source_type);
                                    let r = rs_spells_cb_frand();
                                    if No_resist || r >= resist {
                                        p.set_value(p.value() | (1u32 << n));
                                    }
                                }
                                n += 1;
                            }
                            if n == 6 {
                                break;
                            }
                        }
                        c = live_next(c);
                    }
                }
                p.set_mode(5);
                p.set_kind(2);
            }
            0x0c => {
                if t.is_null() {
                    return;
                }
                p.set_mode(1);
                if target_value(t, spell) == 0.0 {
                    return;
                }
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                let r = rs_spells_cb_frand();
                if !No_resist && r < resist {
                    return;
                }
                p.set_value(1);
                p.tf(0, -(rs_spells_cb_get_max_stat(t, 0) as f32));
            }
            0x40 | 0x41 | 0x42 => {
                if t.is_null() {
                    return;
                }
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                p.set_mode(1);
                p.set_value(1);
                p.set_kind(2);
                p.tf(0, roll_amount(t, spell, lvl, 0, magic));
            }
            0x65 => {
                if t.is_null() || No_resist {
                    return;
                }
                if target_value(t, 0x65) == 0.0 {
                    return;
                }
                compute_resist(&mut magic, &mut resist, 0x65, caster, t, lvl, source_type);
                if rs_spells_cb_frand() >= resist {
                    p.set_mode(1);
                    p.set_value(1);
                    p.tf(0, -(rs_spells_cb_get_max_stat(t, 0) as f32));
                } else {
                    // The C++ recurses into a temporary of its frame and copies it over p: the temporary's bit 0
                    // and the slots 0x67 does not write are stack contents there (the check compares neither).
                    let mut tmp = *p;
                    rs_spells_spell_prepare_cast(&mut tmp, caster, 0x67, target, item, source_type, 0.0);
                    *p = tmp;
                }
            }
            0x67 => {
                const STATUS_SPELLS: [i32; 5] = [0x3d, 7, 0x3c, 8, 0x17];
                const STATUSES: [i32; 5] = [0xa, 0, 0xb, 1, 3];
                p.set_mode(10);
                for i in 0..5 {
                    p.ti(i, 0);
                    p.ti(5 + i, 0);
                    if target_value(t, STATUS_SPELLS[i]) <= 0.01 {
                        continue;
                    }
                    compute_resist(&mut magic, &mut resist, STATUS_SPELLS[i], caster, t, lvl, source_type);
                    let r = rs_spells_cb_frand();
                    if !No_resist && (sp_flags(spell) & SPELL_OFFENSIVE) != 0 && r < resist {
                        continue;
                    }
                    p.ti(i, duration_ms(STATUS_SPELLS[i], lvl));
                    p.tf(5 + i, modifier(STATUSES[i], lvl));
                }
            }
            0x0f | 0x19 | 0x20 | 0x4d | 0x5b => {
                if t.is_null() {
                    return;
                }
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                let mut n = lvl;
                if source_type == 0 {
                    let g = rs_spells_spell_get_group(spell);
                    let sk = rs_spells_cb_get_skill(caster, *spell_group_skill.as_ptr().offset(g as isize));
                    n = cvtt(lvl as f64 * (sk as f64 + 1.0));
                }
                p.set_mode(1);
                p.set_value(1);
                p.set_kind(2);
                p.tf(0, roll_amount(t, spell, n, sp_die(spell).wrapping_neg(), magic));
            }
            0x1a | 0x4e => {
                if t.is_null() {
                    return;
                }
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                p.set_mode(1);
                p.set_value(1);
                p.set_kind(2);
                p.tf(0, roll_amount(t, spell, lvl, sp_die(spell).wrapping_neg(), magic));
            }
            0x00 | 0x04 => {
                if (sp_flags(spell) & SPELL_TARGET_CHARACTER) != 0 && t.is_null() {
                    return;
                }
                p.set_mode(1);
                p.set_value(1);
                p.tf(0, roll_amount(t, spell, lvl, sp_die(spell), 0.0));
            }
            0x21 => {
                if target_value(t, 0x21) == 0.0 {
                    return;
                }
                compute_resist(&mut magic, &mut resist, 0x21, caster, t, lvl, source_type);
                p.tf(0, roll_amount(t, 0x21, lvl, sp_die(spell).wrapping_neg(), magic));
                let r = rs_spells_cb_frand();
                if !No_resist && r < resist {
                    p.ti(1, 0);
                } else {
                    p.ti(1, duration_ms(0x21, lvl));
                }
                p.set_mode(6);
                p.set_value(1);
                p.set_kind(2);
            }
            0x1c | 0x1e | 0x4f | 0x64 => {
                let die = if species(caster) == 0x58 { -10 } else { sp_die(spell).wrapping_neg() };
                for i in 0..6 {
                    p.ti(i, -1);
                    p.ti(6 + i, 0);
                }
                if spell == 0x1e {
                    let mut n = 0usize;
                    let head = living_head();
                    let mut c = live_next(head);
                    while c != head {
                        if rs_spells_cb_is_enemy(caster, c) {
                            if rs_spells_cb_distance(pv3(caster, CH_POS), pv3(c, CH_POS)) < 5.003 {
                                p.ti(n, handle(c));
                                if target_value(c, 0x1e) != 0.0 {
                                    compute_resist(&mut magic, &mut resist, 0x1e, caster, c, lvl, source_type);
                                    p.set_value(p.value() | (1u32 << n));
                                    p.tf(6 + n, roll_amount(c, 0x1e, lvl, die, magic));
                                }
                                n += 1;
                            }
                            if n == 6 {
                                break;
                            }
                        }
                        c = live_next(c);
                    }
                } else {
                    let mut created: [Ch; 4] = [null_mut(); 4];
                    rs_spells_cb_spawn_creature(created.as_mut_ptr(), caster, spell);
                    for i in 0..4 {
                        let ct = rs_spells_cb_living_from_handle(handle(created[i]));
                        compute_resist(&mut magic, &mut resist, spell, caster, ct, lvl, source_type);
                        p.ti(i, handle(created[i]));
                        p.tf(6 + i, roll_amount(created[i], spell, lvl, die, magic));
                        p.set_value(p.value() | (1u32 << i));
                    }
                }
                p.set_mode(4);
                p.set_kind(2);
            }
            0x66 => {
                for i in 0..6 {
                    p.ti(i, -1);
                    p.ti(6 + i, 0);
                }
                let die = sp_die(spell).wrapping_neg();
                let mut n = 0usize;
                let head = living_head();
                let mut c = live_next(head);
                while c != head {
                    if rs_spells_cb_is_enemy(caster, c) && ctype(c) == 7 {
                        if rs_spells_cb_distance(pv3(caster, CH_POS), pv3(c, CH_POS)) < 10.003 {
                            p.ti(n, handle(c));
                            if target_value(c, 0x66) != 0.0 {
                                compute_resist(&mut magic, &mut resist, 0x66, caster, c, lvl, source_type);
                                p.set_value(p.value() | (1u32 << n));
                                p.tf(6 + n, roll_amount(c, 0x66, lvl, die, magic));
                            }
                            n += 1;
                        }
                        if n == 6 {
                            break;
                        }
                    }
                    c = live_next(c);
                }
                p.set_mode(4);
                p.set_kind(2);
            }
            0x18 => {
                p.set_mode(7);
                p.set_value(1);
                p.set_kind(2);
                if ctype(t) != 9 && (cflags(t) & 0x40) == 0 {
                    p.tf(0, -(rd::<f32>(t, CH_HP) * 0.5));
                } else {
                    compute_resist(&mut magic, &mut resist, 0x18, caster, t, lvl, source_type);
                    p.tf(0, roll_amount(t, 0x18, lvl, sp_die(spell).wrapping_neg(), magic));
                }
                p.tf(1, -(rd::<f32>(caster, CH_HP) * 0.5));
            }
            0x0d => {
                p.set_mode(8);
                if target_value(t, spell) == 0.0 {
                    return;
                }
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                let r = rs_spells_cb_frand();
                if !No_resist && r < resist {
                    return;
                }
                p.set_value(1);
            }
            0x11 => {
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                let r = rs_spells_cb_frand();
                if !No_resist && r < resist {
                    return;
                }
                let ap = rd::<i16>(t, CH_AP) as i32;
                let n = if rs_spells_cb_frand() < 0.05 {
                    ap
                } else {
                    cvtt(ap.wrapping_mul(lvl) as f64 * (0.01f32 as f64) + 0.5)
                };
                p.ti(0, if n > 0 { n } else { 0 });
                p.set_mode(9);
                p.set_value(1);
                p.set_kind(2);
            }
            0x3a | 0x3b => {
                compute_resist(&mut magic, &mut resist, spell, caster, t, lvl, source_type);
                let r = rs_spells_cb_frand();
                if !No_resist && r < resist {
                    return;
                }
                p.set_mode(0);
                p.set_value(1);
            }
            0x03 | 0x05 => {
                p.set_mode(0);
                p.set_value(1);
            }
            _ => {}
        }
    }

    /// 0x47c510
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_compute_resist(out_magic: *mut f32, out_resist: *mut f32, spell: i32,
                                                            caster: Ch, target: Ch, power: i32, source_type: i32) {
        count(C_COMPUTE_RESIST);
        let hit: f32 = if species(caster) == 0xb6 {
            maths::hit_from_level(level(caster))
        } else if spell == 0x50 && rs_spells_cb_ghost_stage() == 3 {
            0.5
        } else if source_type == 8 {
            0.3
        } else {
            rd(sp(spell), SP_HIT_CHANCE)
        };
        let magic = if !target.is_null() { rs_spells_cb_get_resistance(target, 3) } else { 0.0 };
        *out_magic = magic;
        *out_resist = maths::resist(magic, hit, power);
    }
    #[inline(always)]
    unsafe fn compute_resist(m: &mut f32, r: &mut f32, spell: i32, caster: Ch, t: Ch, power: i32, st: i32) {
        rs_spells_spell_compute_resist(m, r, spell, caster, t, power, st);
    }

    /// The hit of the request's parameters (h.params is the C++'s `*(params *)((char *)&h.power + 4)`, D27212).
    unsafe fn hit_from_request(req: *mut u8, pos: *mut V3, orient: *mut M3) -> Hit {
        let mut h = hit_new();
        h.spell = rd(req, RQ_SPELL);
        h.source = handle(rd::<Ch>(req, RQ_CASTER));
        h.pos = pos;
        h.orient = orient;
        h.source_type = rd(req, RQ_SOURCE_TYPE);
        h.item = rd::<u32>(req, RQ_UNK14) as usize as *mut u8; // ItemType *PTR32 (zero-extended)
        h.power = 0.0;
        h.params = rd(req, RQ_PARAMS);
        h
    }

    /// `o->spell_effect = spell_effect_add(&req->params)` for the effect object of handle fx (SPELL_FX_RECORD).
    unsafe fn fx_record(fx: i32, req: *mut u8) -> *mut u8 {
        let o = rs_spells_cb_obj_from_handle(fx);
        let e = rs_spells_spell_effect_add(req.add(RQ_PARAMS));
        wr(o, FX_SPELL_EFFECT, e);
        e
    }

    /// The fx of the caster's current move: the first active effect it owns whose source is its current animation.
    unsafe fn current_move_fx(caster: Ch) -> Fx {
        let head = fx_head();
        let mut o: Fx = rd(head, FX_NEXT);
        while o != head {
            if rd::<i32>(o, FX_OWNER) == handle(caster) && rd::<i32>(o, FX_SOURCE) == rd::<i32>(caster, CH_CUR_ANIM) {
                break;
            }
            o = rd(o, FX_NEXT);
        }
        o
    }

    /// 0x47d420
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_cast_launch_effects(req: *mut u8) {
        count(C_LAUNCH_EFFECTS);
        let caster: Ch = rd(req, RQ_CASTER);
        if caster.is_null() {
            return;
        }
        let spell: i32 = rd(req, RQ_SPELL);
        let target: i32 = rd(req, RQ_TARGET);
        let tpos: *mut V3 = rd(req, RQ_TARGET_POS);
        let layer: i32 = rd(req, RQ_LAYER);
        let a: i32 = rd(req, RQ_UNK14);
        let st: i32 = rd(req, RQ_SOURCE_TYPE);
        let mut played = false;
        let mut where_ = v3(caster, CH_POS);
        match spell {
            0x23 => {
                let fx = rs_spells_spell_spawn_hit_fx(handle(caster), tpos, layer, pm3(caster, CH_ORIENT));
                if fx != -1 {
                    rs_spells_cb_fx_set_target(fx, a);
                    played = true;
                    where_ = *tpos;
                }
            }
            0x17 | 0x1e => {
                if a != 0 {
                    let eff = rs_spells_spell_get_cast_effect(spell);
                    if !eff.is_null() {
                        rs_spells_cb_fx_attach(eff, handle(caster));
                    }
                }
                if rs_spells_spell_effect_pool_full() {
                    let fx = rs_spells_cb_fx_spell_area(spell, handle(caster), pv3(caster, CH_POS),
                                                        req.add(RQ_PARAMS) as *mut Params);
                    if fx != -1 {
                        rs_spells_cb_fx_set_target(fx, a);
                        fx_record(fx, req);
                        played = true;
                    }
                }
            }
            0x18 | 0x19 | 0x1a | 0x20 | 0x4d | 0x4e | 0x5b => 'case: {
                let mut bone_pos = V3::default();
                let mut bone_orient = M3::default();
                let t = rs_spells_cb_living_from_handle(target);
                if t.is_null() {
                    return;
                }
                if st == 3 || st == 4 {
                    rs_spells_cb_get_bone_transform(t, &mut bone_pos, &mut bone_orient, rs_spells_cb_root_bone(t));
                    // D27207: the sum's y rounded, then the bone height added.
                    let mut hit_pos = add(v3(t, CH_POS), v3(t, CH_CENTRE));
                    hit_pos.y += bone_pos.y;
                    let mut h = hit_from_request(req, &mut hit_pos, pm3(t, CH_ORIENT));
                    rs_spells_cb_apply_hit_effects(t, &mut h);
                    break 'case;
                }
                if !rs_spells_spell_effect_pool_full() {
                    break 'case;
                }
                let fx;
                if st == 5 {
                    rs_spells_cb_get_bone_transform(caster, &mut bone_pos, &mut bone_orient,
                                                    rs_spells_cb_root_bone(caster));
                    let mut start = add(v3(caster, CH_POS), v3(caster, CH_CENTRE));
                    start.y += bone_pos.y;
                    let mut dir = sub(add(v3(t, CH_POS), v3(t, CH_CENTRE)), add(v3(caster, CH_POS), v3(caster, CH_CENTRE)));
                    // D27209: the x sums unrounded.
                    let (tp, tc, cp, cc) = (v3(t, CH_POS), v3(t, CH_CENTRE), v3(caster, CH_POS), v3(caster, CH_CENTRE));
                    dir.x = ((tp.x as f64 + tc.x as f64) - (cp.x as f64 + cc.x as f64)) as f32;
                    rs_spells_cb_normalize_safe(&mut dir);
                    let up = V3 { x: 0.0, y: 1.0, z: 0.0 };
                    let right = cross(dir, up);
                    let mut orient = M3::default();
                    rs_spells_cb_matrix_ruf(&mut orient, &right, &up, &dir);
                    fx = fire_missile(spell, -1, caster, t, &start, &orient);
                } else {
                    let o = current_move_fx(caster);
                    if o == fx_head() {
                        break 'case;
                    }
                    fx = fire_missile(spell, rd(o, FX_HANDLE), caster, t, null(), null());
                }
                if fx != -1 {
                    rs_spells_cb_fx_set_target(fx, a);
                    fx_record(fx, req);
                    where_ = v3(t, CH_POS);
                    played = true;
                }
            }
            0x0c | 0x65 | 0x67 => {
                if rs_spells_spell_effect_pool_full() {
                    let fx = rs_spells_cb_fx_effect_at(spell, handle(caster), target, 1000, null(), null());
                    if fx != -1 {
                        rs_spells_cb_fx_set_target(fx, a);
                        fx_record(fx, req);
                        played = true;
                        where_ = v3(rs_spells_cb_living_from_handle(target), CH_POS);
                    }
                }
            }
            0x66 => {
                if rs_spells_spell_effect_pool_full() {
                    let fx = rs_spells_cb_fx_effect_at(spell, handle(caster), -1, 3350, pv3(caster, CH_POS),
                                                       pm3(caster, CH_ORIENT));
                    if fx != -1 {
                        rs_spells_cb_fx_set_target(fx, a);
                        fx_record(fx, req);
                        played = true;
                        where_ = v3(caster, CH_POS);
                    }
                }
            }
            0x1c | 0x4f | 0x64 => {
                let mut i = 0;
                let mut delay = 0;
                while delay < 2000 {
                    if !rs_spells_spell_effect_pool_full() {
                        break;
                    }
                    let h: i32 = rd(req, RQ_PARAMS + 4 + 4 * i as usize);
                    let fx = rs_spells_cb_fx_effect_near(0x1c, handle(caster), h, delay);
                    if fx != -1 {
                        rs_spells_cb_fx_set_target(fx, a);
                        let e = fx_record(fx, req);
                        if !e.is_null() {
                            let w: u32 = rd(e, 0);
                            let v = (w >> 7) & 0x3f_ffff & (1u32 << i);
                            wr::<u32>(e, 0, (w & !(0x3f_ffff << 7)) | (v << 7));
                        }
                        played = true;
                        where_ = v3(caster, CH_POS);
                    }
                    delay += 500;
                    i += 1;
                }
            }
            0x03 | 0x05 => {
                if !rs_spells_spell_effect_pool_full() {
                    return;
                }
                let t = rs_spells_cb_living_from_handle(target);
                if t.is_null() {
                    return;
                }
                let mut spawn = M3::default();
                rs_spells_cb_fx_find_spawn_point(&mut spawn, t, 4.5);
                let fx = rs_spells_cb_fx_effect_at(spell, handle(caster), target, 6250, pv3(t, CH_POS), &spawn);
                if fx != -1 {
                    rs_spells_cb_fx_set_target(fx, a);
                    fx_record(fx, req);
                    where_ = v3(t, CH_POS);
                    played = true;
                }
                if t == cur_character {
                    rs_spells_cb_hud_dead_clear_popups();
                }
            }
            0x1d | 0x1f => {
                let from: V3 = rd(req, RQ_UNK1C);
                let mut dir = sub(*tpos, from);
                if species(caster) == 0xc4 {
                    dir = cross(dir, v3(caster, CH_ORIENT + 12));
                }
                rs_spells_cb_normalize_safe(&mut dir);
                let mut m = M3::default();
                rs_spells_cb_set_from_forward_up(&mut m, &dir, pv3(caster, CH_ORIENT + 12));
                let fx = rs_spells_spell_place_ground_effect(spell, handle(caster), tpos, layer, &m);
                if fx != -1 {
                    rs_spells_cb_fx_set_target(fx, a);
                    played = true;
                    where_ = *tpos;
                }
            }
            _ => {}
        }

        match spell {
            0x00 | 0x01 | 0x02 | 0x06 | 0x07 | 0x08 | 0x0b | 0x0d | 0x0e | 0x0f | 0x10 | 0x11 | 0x13 | 0x21 | 0x22
            | 0x24 | 0x25 | 0x3a | 0x3b | 0x3c | 0x3d | 0x3e | 0x3f | 0x40 | 0x41 | 0x42 | 0x4c => {
                let t;
                if (sp_flags(spell) & SPELL_TARGET_CHARACTER) != 0 {
                    t = rs_spells_cb_living_from_handle(target);
                    if t.is_null() {
                        return;
                    }
                    if spell == 0xd && ctype(t) == 7 {
                        return;
                    }
                } else {
                    t = caster;
                }
                let mut h = hit_from_request(req, null_mut(), null_mut());
                rs_spells_cb_apply_hit_effects(t, &mut h);
            }
            0x04 | 0x15 | 0x16 => {
                let mut h = hit_from_request(req, null_mut(), null_mut());
                if ctype(caster) == 7 {
                    let head = party_head();
                    let mut pl: *mut u8 = rd(head, PL_NEXT);
                    while pl != head {
                        let c = rs_spells_cb_living_from_handle(rd(pl, PL_HANDLE));
                        if !c.is_null() && (cflags(c) & 8) == 0 {
                            rs_spells_cb_apply_hit_effects(c, &mut h);
                        }
                        pl = rd(pl, PL_NEXT);
                    }
                } else {
                    let cc = cur_character;
                    if !(cc.is_null() || rd::<*mut u8>(cc, CH_AI_GROUP).is_null()) {
                        let mut found = false;
                        let mut i = 0;
                        loop {
                            let g: *mut u8 = rd(cur_character, CH_AI_GROUP);
                            if i >= rd::<i32>(g, AG_NUM_ENEMIES) {
                                break;
                            }
                            let e = rs_spells_cb_living_from_handle(rd(g, AG_ENEMIES + 4 * i as usize));
                            if !e.is_null() {
                                if e == caster {
                                    found = true;
                                }
                                if rs_spells_cb_get_team(e) == rs_spells_cb_get_team(caster) && (cflags(e) & 8) == 0 {
                                    rs_spells_cb_apply_hit_effects(e, &mut h);
                                }
                            }
                            i += 1;
                        }
                        if !found {
                            rs_spells_cb_apply_hit_effects(caster, &mut h);
                        }
                    }
                }
            }
            0x26..=0x31 => {
                rs_spells_summon_create(caster, tpos, layer, spell, -1);
                where_ = *tpos;
                played = true;
            }
            0x36 => rs_spells_summon_dismiss(target),
            _ => {}
        }
        if played {
            rs_spells_spell_play_hit_sound(spell, &where_);
        }
    }
    /// 0x47dfc0. True when a record is free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_effect_pool_full() -> bool {
        count(C_POOL_FULL);
        for i in 0..MAX_SPELL_EFFECTS {
            if rd::<u32>(effect(i), 0) & 1 == 0 {
                return true;
            }
        }
        false
    }

    /// 0x47dfe0
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_play_cast_sound(spell: i32, c: Ch) {
        count(C_CAST_SOUND);
        rs_spells_cb_sound_ref_load(sp(spell).add(SP_CAST_SOUND));
        let h: i32 = rd(sp(spell), SP_CAST_SOUND + SR_HANDLE);
        if h != -1 {
            rs_spells_cb_sound_play_3d_at(h, pv3(c, CH_POS));
        }
    }

    unsafe fn play_sound(spell: i32, off: usize, pos: *const V3) {
        rs_spells_cb_sound_ref_load(sp(spell).add(off));
        let h: i32 = rd(sp(spell), off + SR_HANDLE);
        if h != -1 {
            if (0x32..=0x35).contains(&spell) {
                rs_spells_cb_game_play_sound(h);
                wr::<i32>(sp(spell), off + SR_HANDLE, -1);
                return;
            }
            rs_spells_cb_sound_play_3d_at(h, pos);
        }
    }

    /// 0x47e020
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_play_hit_sound(spell: i32, pos: *const V3) {
        count(C_HIT_SOUND);
        play_sound(spell, SP_HIT_SOUND, pos);
    }

    /// 0x47e090
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_play_sound_34(spell: i32, pos: *const V3) {
        count(C_SOUND_34);
        play_sound(spell, SP_MISC_SOUND, pos);
    }

    /// 0x47e100. The vector2 arithmetic is single float operations.
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_place_ground_effect(spell: i32, caster: i32, pos: *const V3, owner: i32,
                                                                 orient: *const M3) -> i32 {
        count(C_PLACE_GROUND);
        let h = rs_spells_cb_fx_ground_effect(spell, caster, pos, orient);
        if h == -1 {
            return h;
        }
        let fx = rs_spells_cb_obj_from_handle_b(h);
        if fx.is_null() {
            return -1;
        }
        rs_spells_cb_vfx_process(fx);
        let mut p1 = V3::default();
        let mut p2 = V3::default();
        rs_spells_spell_find_ground_points(&mut p1, 7, 0, fx);
        rs_spells_spell_find_ground_points(&mut p2, 8, 0xe, fx);
        let a = V2 { x: p1.x, y: p1.z };
        let b = V2 { x: p2.x, y: p2.z };
        let centre = V2 { x: 0.5 * (a.x + b.x), y: 0.5 * (a.y + b.y) };
        let mut dir = V2 { x: b.x - centre.x, y: b.y - centre.y };
        let len = rs_spells_cb_v2_normalize(&mut dir) + 1.5;
        let perp = V2 { x: -dir.y, y: dir.x };
        let mut aa = AvoidDesc {
            unk00: 0,
            shape: 0,
            cx: centre.x,
            cz: centre.y,
            ax: dir.x,
            az: dir.y,
            bx: perp.x,
            bz: perp.y,
            extent_a: len,
            extent_b: 1.5,
            unk28: 0.5,
            owner,
        };
        wr(fx, FX_AVOID_AREA, rs_spells_cb_avoid_area_add(&mut aa));
        h
    }

    /// 0x47e280 (a do-while: no entry test of first != last).
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_find_ground_points(out: *mut V3, first: i32, last: i32, fx: Fx) {
        count(C_FIND_GROUND);
        let step = if first < last { 1 } else { -1 };
        let mut failed = false;
        let mut i = first;
        let mut name = [0 as c_char; 0x40];
        *out = v3(fx, FX_POS);
        loop {
            sprintf!(name.as_mut_ptr(), c"$ground%02d".as_ptr(), i);
            let tag = rs_spells_cb_vfx_find_tag(fx, name.as_ptr());
            if !failed {
                if !rs_spells_spell_probe_ground_point(fx, tag, out) {
                    rs_spells_cb_vfx_get_tag_transform(fx, tag);
                    failed = true;
                }
            } else {
                rs_spells_cb_vfx_get_tag_transform(fx, tag);
            }
            i = i.wrapping_add(step);
            if i == last {
                break;
            }
        }
    }

    /// 0x47e330, with D27211 (the unrounded floor height for v.y).
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_probe_ground_point(fx: Fx, node: i32, point: *mut V3) -> bool {
        count(C_PROBE_GROUND);
        let mut pos = V3::default();
        let mut orient = M3::default();
        rs_spells_cb_vfx_get_node_transform(fx, &mut pos, &mut orient, node);
        let mut v = V3::default();
        rs_spells_cb_unrotated(&mut v, &pos, pm3(fx, FX_ORIENT));
        v = add(v, v3(fx, FX_POS));
        (*point).x = v.x;
        (*point).z = v.z;
        (*point).y += 1.0;
        let mut ray = LobjRay::default();
        ray.start = V3 { x: v.x, y: (*point).y, z: v.z };
        ray.dir = V3 { x: 0.0, y: -2.0, z: 0.0 };
        ray.unk18 = 0.01;
        ray.flags = 0;
        ray.require_flags = 0;
        ray.exclude_flags = 0;
        ray.min_radius = 0.0;
        let mut hit = LobjHit::default();
        rs_spells_cb_lobj_raycast_all(&mut ray, &mut hit);
        if hit.num_hits > 0 {
            let floor_y = ray.dir.y as f64 * hit.t as f64 + (*point).y as f64 - ray.unk18 as f64;
            (*point).y = floor_y as f32;
            let fp = v3(fx, FX_POS);
            v.x -= fp.x;
            v.y = (floor_y - fp.y as f64) as f32;
            v.z -= fp.z;
            rs_spells_cb_rotated(&mut pos, &v, pm3(fx, FX_ORIENT));
            rs_spells_cb_vfx_set_node_world(fx, node, &pos, &orient);
            return true;
        }
        false
    }

    /// 0x47e4d0 (set_xz is inline here).
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_effect_obj_set_timer(caster: i32, h: i32, pos: *const V3, owner: i32,
                                                                  orient: *const M3) {
        count(C_SET_TIMER);
        let fx = rs_spells_cb_obj_from_handle_b(h);
        if !fx.is_null() {
            wr::<i32>(fx, FX_KIND, 7);
            rs_spells_cb_timer_set(fx.add(FX_TIMER), 0);
            wr::<i32>(fx, FX_CASTER, caster);
            wr::<i32>(fx, FX_SPELL, 0x1a);
            let mut aa = AvoidDesc {
                unk00: 0,
                shape: 0,
                cx: (*pos).x,
                cz: (*pos).z,
                ax: (*orient).r.x,
                az: (*orient).r.z,
                bx: (*orient).f.x,
                bz: (*orient).f.z,
                extent_a: 2.0,
                extent_b: 2.0,
                unk28: 0.5,
                owner,
            };
            wr(fx, FX_AVOID_AREA, rs_spells_cb_avoid_area_add(&mut aa));
        }
    }

    /// 0x47e590
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_spawn_hit_fx(caster: i32, pos: *const V3, owner: i32,
                                                          orient: *const M3) -> i32 {
        count(C_SPAWN_HIT_FX);
        let h = rs_spells_cb_fx_add_effect(rd(sp(0x23), SP_HIT_EFFECT), pos, orient, 1);
        if h == -1 {
            return h;
        }
        let fx = rs_spells_cb_obj_from_handle_b(h);
        if fx.is_null() {
            return -1;
        }
        wr::<i32>(fx, FX_CASTER, caster);
        wr::<i32>(fx, FX_SPELL, 0x23);
        rs_spells_cb_vfx_process(fx);
        let mut aa = AvoidDesc {
            unk00: 0,
            shape: 1,
            cx: (*pos).x,
            cz: (*pos).z,
            ax: (*orient).r.x,
            az: (*orient).r.z,
            bx: (*orient).f.x,
            bz: (*orient).f.z,
            extent_a: 3.3,
            extent_b: 3.3,
            unk28: 0.5,
            owner,
        };
        wr(fx, FX_AVOID_AREA, rs_spells_cb_avoid_area_add(&mut aa));
        h
    }

    /// 0x47e680
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_missile_remove(h: i32) -> i32 {
        count(C_MISSILE_REMOVE);
        let mut i = 0;
        while i < MAX_SPELL_MISSILES {
            if rd::<i32>(missile(i), 0) == h {
                wr::<i32>(missile(i), 0, -1);
                break;
            }
            i += 1;
        }
        if i == MAX_SPELL_MISSILES {
            return -1;
        }
        i
    }

    /// 0x47e6c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_launch_missile(caster: Ch, h: i32) {
        count(C_LAUNCH_MISSILE);
        if h == -1 {
            return;
        }
        let fx = rs_spells_cb_obj_from_handle_b(h);
        if fx.is_null() {
            return;
        }
        let tag = rs_spells_cb_vfx_find_tag(fx, c"$missile".as_ptr());
        if tag < 0 {
            return;
        }
        let mut i = 0;
        while i < MAX_SPELL_MISSILES {
            if rd::<i32>(missile(i), 0) == -1 {
                break;
            }
            i += 1;
        }
        if i >= MAX_SPELL_MISSILES {
            for j in 0..MAX_SPELL_MISSILES {
                let mh: i32 = rd(missile(j), 0);
                if mh != -1 && rs_spells_cb_obj_from_handle_b(mh).is_null() {
                    wr::<i32>(missile(j), 0, -1);
                }
            }
            return;
        }
        let mut pos = V3::default();
        let mut orient = M3::default();
        rs_spells_cb_vfx_get_node_transform(fx, &mut pos, &mut orient, tag);
        rs_spells_cb_matrix43_compose(pm3(caster, CH_ORIENT), pv3(caster, CH_POS), &mut orient, &mut pos);
        let m = missile(i);
        wr::<i32>(m, 0, h);
        wr::<V3>(m, 0x28, pos);
        wr::<M3>(m, 4, orient);
    }

    /// 0x47e830
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_fire_missile(spell: i32, missile_h: i32, caster: Ch, target: Ch,
                                                          start: *const V3, orient: *const M3) -> i32 {
        count(C_FIRE_MISSILE);
        let mut h = -1;
        if !start.is_null() && !orient.is_null() && !target.is_null() {
            h = rs_spells_cb_fx_missile(spell, start, orient, handle(caster), handle(target));
            rs_spells_spell_play_sound_34(spell, start);
        }
        if missile_h == -1 {
            return h;
        }
        let i = rs_spells_spell_missile_remove(missile_h);
        if i != -1 && !target.is_null() && start.is_null() {
            let m = missile(i);
            h = rs_spells_cb_fx_missile(spell, pv3(m, 0x28), pm3(m, 4), handle(caster), handle(target));
            rs_spells_spell_play_sound_34(spell, pv3(m, 0x28));
        }
        h
    }
    #[inline(always)]
    unsafe fn fire_missile(spell: i32, m: i32, caster: Ch, t: Ch, start: *const V3, orient: *const M3) -> i32 {
        rs_spells_spell_fire_missile(spell, m, caster, t, start, orient)
    }

    /// 0x47e900
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_summon_create(caster: Ch, pos: *mut V3, layer: i32, spell: i32, existing: i32) {
        count(C_SUMMON_CREATE);
        let mut orient = M3::default();
        let fwd = sub(v3(caster, CH_POS), *pos);
        rs_spells_cb_set_from_forward(&mut orient, &fwd);
        let s: Ch;
        let ci: i32;
        if existing == -1 {
            ci = rs_spells_cb_summon_find_charinfo(spell);
            if ci == -1 {
                return;
            }
            let mut lvl: i32;
            if (game_flags & 2) != 0 {
                lvl = maths::summon_level_mp(rs_spells_cb_get_skill(caster, 0x1b), level(caster));
            } else if ctype(caster) == 7 && !All_summons {
                let spc: i32 = rd(charinfo(ci), CI_SPECIES);
                let get = |n: &core::ffi::CStr| rs_spells_cb_savegame_get_int(4, n.as_ptr());
                let scaled = |x: i32| cvtt(x as f64 * (0.7f32 as f64));
                let xp = match spc {
                    0xc0 | 0xcd => get(c"dark_ring_xp"),
                    0xcc => get(c"light_ring_xp"),
                    0xb9 => scaled(get(c"light_ring_xp")),
                    0x90 => get(c"fire_ring_xp"),
                    0xcb => scaled(get(c"fire_ring_xp")),
                    4 => get(c"stone_ring_xp"),
                    0xb0 => scaled(get(c"stone_ring_xp")),
                    0xa4 | 0xb5 => get(c"water_ring_xp"),
                    0xce | 0xb6 => get(c"wind_ring_xp"),
                    0xca | 0xc3 => get(c"forest_ring_xp"),
                    9 | 0xc2 => get(c"jade_ring_xp"),
                    _ => 0,
                };
                lvl = 2;
                while lvl < 30 {
                    if xp < rs_spells_cb_xp_for_level(lvl) {
                        break;
                    }
                    lvl += 1;
                }
                lvl -= 1;
            } else {
                lvl = maths::summon_level(rs_spells_cb_get_skill(caster, 0x1b), level(caster));
            }
            let mut p = *pos;
            let mut placed = false;
            for i in 0..4 {
                let rec = summon_species_values[i];
                if rec[0] as i32 == rd::<i32>(charinfo(ci), CI_SPECIES) {
                    let value = f32::from_bits(rec[1]);
                    let d = V3 { x: orient.f.x * value, y: orient.f.y * value, z: orient.f.z * value };
                    p = sub(p, d);
                    placed = true;
                    break;
                }
            }
            if lvl < 1 {
                lvl = 1;
            }
            s = rs_spells_cb_living_entity_create(ctype(caster), ci, &p, &orient, layer, lvl, placed);
        } else {
            s = rs_spells_cb_living_from_handle(existing);
            wr::<M3>(s, CH_ORIENT, orient);
            wr::<V3>(s, CH_POS, *pos);
            wr::<i32>(s, CH_LAYER, layer);
            wr::<u32>(s, CH_FLAGS, cflags(s) & !8);
            ci = rs_spells_cb_charinfo_find_by_species(species(s));
        }
        if s.is_null() {
            return;
        }
        wr::<u32>(s, CH_FLAGS, cflags(s) | 0x103);
        wr::<u32>(s, CH_OBJ_FLAGS, rd::<u32>(s, CH_OBJ_FLAGS) & !1);
        rs_spells_cb_set_team(s, rs_spells_cb_get_team(caster));
        if spell == 0x27 {
            rs_spells_cb_item_free(rs_spells_cb_unequip_slot(s, 5));
        } else if ctype(s) == 7 {
            let eq: *mut u8 = rd(s, CH_EQUIPMENT + 5 * 8);
            if !eq.is_null() {
                let ty: *mut u8 = rd(eq, II_TYPE);
                let base = addr_of_mut!(item_types) as *mut u8;
                let idx = (((ty as i64).wrapping_sub(base as i64)) >> 3).wrapping_mul(0x8F9C_18F9_C18F_9C19u64 as i64);
                rs_spells_cb_item_page_in(idx as i32, 8, 0);
            }
        }
        let _ = IT_SIZE;
        if spell == 0x2e {
            let inst: *mut u8 = rd(s, CH_INSTANCE);
            wr::<u8>(inst, CHI_UNKB4, 0x80);
        }
        if ctype(s) == 7 {
            summon_player = rs_spells_cb_player_alloc_slot();
            let sp_: *mut u8 = summon_player;
            wr::<i32>(sp_, PL_CHAR_INFO, ci);
            wr::<i32>(sp_, PL_HANDLE, handle(s));
            wr::<u32>(sp_, PL_FLAGS, rd::<u32>(sp_, PL_FLAGS) | PF_SUMMON);
            if (game_flags & 0x1000) != 0 {
                wr::<u32>(sp_, PL_FLAGS, rd::<u32>(sp_, PL_FLAGS) | PF_HOLD);
            }
            rs_spells_cb_ai_group_add_member(rd(caster, CH_AI_GROUP), s);
            if (game_flags & 2) != 0 {
                let owner: *mut u8 = rd(rs_spells_cb_player_from_handle(handle(caster)), PL_MP_OWNER);
                wr(summon_player, PL_MP_OWNER, owner);
            }
            cur_summon = s;
            for i in 0..MAX_SKILLS {
                if rd::<i32>(skill(i), SK_SPELL) == spell {
                    let share: f32 = rd(skill(i), SK_HP_SHARE);
                    if (rd::<u32>(skill(i), SK_FLAGS) & 0x10) != 0 {
                        let head = fx_head();
                        let mut fx: Fx = rd(head, FX_NEXT);
                        while fx != head {
                            if rd::<i32>(fx, FX_SOURCE) == rd::<i32>(caster, CH_AI_EMERGE_MOVE)
                                && rd::<i32>(fx, FX_OWNER) == handle(caster)
                            {
                                rs_spells_cb_fx_destroy(rd(fx, FX_HANDLE));
                                break;
                            }
                            fx = rd(fx, FX_NEXT);
                        }
                        wr::<u32>(cur_summon, CH_FLAGS, cflags(cur_summon) | 0x1820);
                        rs_spells_cb_cutscene_play(skill_names[i as usize]);
                        rs_spells_cb_fade_out_start();
                        let lh = living_head();
                        let mut c = live_next(lh);
                        while c != lh {
                            if ctype(c) != 7 {
                                let g: *mut u8 = rd(cur_character, CH_AI_GROUP);
                                let n: i32 = rd(g, AG_NUM_ENEMIES);
                                let mut j = 0;
                                while j < n {
                                    if handle(c) == rd::<i32>(g, AG_ENEMIES + 4 * j as usize) {
                                        break;
                                    }
                                    j += 1;
                                }
                                if j == n {
                                    wr::<u32>(c, CH_FLAGS, cflags(c) | 0x10);
                                    rs_spells_cb_set_ai_active(c, 0);
                                }
                            }
                            c = live_next(c);
                        }
                        let a = V3 { x: 0.0, y: 0.0, z: 1.0 };
                        let b = V3 { x: 0.0, y: 1.0, z: 0.0 };
                        let angle = rs_spells_cb_angle_and_axis(&a, pv3(cur_summon, CH_ORIENT + 24), &b);
                        let mut m = M3::default();
                        rs_spells_cb_set_from_axis_angle(&mut m, &b, angle);
                        rs_spells_cb_camera_sequence(pv3(cur_summon, CH_POS), &mut m);
                        let hp: f32 = rd(caster, CH_HP);
                        let cap = ((1.0 - share as f64) * rd::<f32>(caster, CH_BASE_MAX_HP) as f64) as f32;
                        wr::<f32>(caster, CH_HP, if hp < cap { hp } else { cap });
                    } else {
                        let pl = rs_spells_cb_player_from_handle(handle(caster));
                        let base: f32 = rd(caster, CH_BASE_MAX_HP);
                        wr::<f32>(pl, PL_LENT_MAX_HP, share * base);
                        // D27210: the unrounded product.
                        wr::<f32>(caster, CH_BASE_MAX_HP, (base as f64 - share as f64 * base as f64) as f32);
                        if (rs_spells_cb_get_max_stat(caster, 0) as f64) < rd::<f32>(caster, CH_HP) as f64 {
                            wr::<f32>(caster, CH_HP, rs_spells_cb_get_max_stat(caster, 0) as f32);
                        }
                    }
                    break;
                }
            }
        } else if species(caster) == 0x5a || species(caster) == 0xc9 {
            wr::<u32>(s, CH_FLAGS, cflags(s) | 0x40000);
        }
        let fx = rs_spells_cb_summon_spawn_effect(rs_spells_spell_get_effect_1c(spell), pv3(s, CH_POS),
                                                  pm3(s, CH_ORIENT), s, rd(sp(spell), SP_EMERGE_TIME),
                                                  rd(sp(spell), SP_TARGET_RADIUS), layer);
        rs_spells_cb_timer_invalidate(s.add(CH_AI_DISABLE_TIMER));
        if fx == -1 && (cflags(s) & 0x800) == 0 {
            printf!(c"no room for summon target effect!!  make summon emerge through AI code\n".as_ptr());
            rs_spells_cb_timer_set(s.add(CH_AI_DISABLE_TIMER), rd(sp(spell), SP_EMERGE_TIME));
            wr::<u32>(s, CH_AI_FLAGS, rd::<u32>(s, CH_AI_FLAGS) | 0x200);
        }
        if !cur_summon.is_null() && (cflags(cur_summon) & 0x800) != 0 {
            wr::<i32>(cur_summon, CH_MOVE_FX, fx);
        }
        let misc: *const c_char = rd(sp(spell), SP_MISC_EFFECT);
        if !misc.is_null() {
            if (cflags(s) & 0x800) != 0 {
                rs_spells_cb_fx_attach(misc, handle(s));
            } else {
                rs_spells_cb_fx_summon_hook(rs_spells_cb_fx_add_effect(misc, pv3(s, CH_POS), pm3(s, CH_ORIENT), 1),
                                            s as usize as i32);
            }
        }
        let mpf = rs_spells_cb_mp_local_flags();
        if (game_flags & 2) != 0 && mpf != -1 && (mpf & 1) != 0 {
            rs_spells_cb_mp_broadcast_summon_handle(handle(s));
        } else if (game_flags & 2) != 0 && mpf != -1 && (mpf & 1) == 0 {
            rs_spells_cb_mp_summon_map_handle(handle(s));
        }
    }

    /// 0x47f270
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_summon_dismiss(_h: i32) {
        count(C_SUMMON_DISMISS);
        if !cur_summon.is_null() {
            rs_spells_cb_ai_class_die(cur_summon);
            if (game_flags & 2) != 0 {
                rs_spells_cb_mp_summon_claim_release();
            }
        }
    }

    /// 0x47f2a0. `1 - resistance` in double, rounded at the return.
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_target_value(t: Ch, spell: i32) -> f32 {
        count(C_TARGET_VALUE);
        let not_boss = |t: Ch| if ctype(t) == 9 || (cflags(t) & 0x40) != 0 { 0.0 } else { 1.0 };
        let one_minus = |t: Ch, k: i32| (1.0 - rs_spells_cb_get_resistance(t, k) as f64) as f32;
        match spell {
            0x00 | 0x04 => {
                if rs_spells_cb_get_max_stat(t, 0) as f64 > rd::<f32>(t, CH_HP) as f64 { 1.0 } else { 0.0 }
            }
            0x01 => {
                if rs_spells_cb_has_status(t, 0) || rs_spells_cb_has_status(t, 0) || rs_spells_cb_has_status(t, 1)
                    || rs_spells_cb_has_status(t, 3) || rs_spells_cb_has_status(t, 9)
                    || rs_spells_cb_has_status(t, 10) || rs_spells_cb_has_status(t, 11)
                    || rs_spells_cb_has_status(t, 12) || rs_spells_cb_has_status(t, 13)
                {
                    1.0
                } else {
                    0.0
                }
            }
            0x03 | 0x05 => if (cflags(t) & CF_DEAD) != 0 { 0.0 } else { 1.0 },
            0x07 | 0x09 => if (rd::<u32>(info(t), CI_FLAGS) & 0x80) != 0 { 0.0 } else { 1.0 },
            0x08 => if (rd::<u32>(info(t), CI_FLAGS) & 0x100) != 0 { 0.0 } else { not_boss(t) },
            0x0c | 0x17 | 0x22 | 0x24 | 0x25 | 0x3d | 0x43 => not_boss(t),
            0x0d => if level(t) > 1 { not_boss(t) } else { 0.0 },
            0x0f => one_minus(t, 2),
            0x11 => if rd::<i16>(t, CH_AP) <= 0 { 0.0 } else { 1.0 },
            0x19 | 0x1a | 0x1c | 0x1d | 0x1e => one_minus(t, 0),
            0x20 | 0x21 | 0x23 => one_minus(t, 1),
            _ => 1.0,
        }
    }
    #[inline(always)]
    unsafe fn target_value(t: Ch, spell: i32) -> f32 {
        rs_spells_spell_target_value(t, spell)
    }

    static mut DAMAGE_DICE: i32 = -1;

    /// 0x47f4d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_roll_amount(target: Ch, spell: i32, cnt: i32, die: i32, resist: f32) -> f32 {
        count(C_ROLL_AMOUNT);
        let mut total: f32 = 0.0;
        if cnt > 0 && die == 0 {
            return cnt.wrapping_neg() as f32;
        }
        if cnt == 0 || die == 0 {
            return 0.0;
        }
        // FIXED_BUILD G15 DamageDice (opt-in): the function's own first-call flag, as the C++'s static.
        if DAMAGE_DICE < 0 {
            DAMAGE_DICE = rs_spells_cb_exp_fix_opt_in(c"DamageDice".as_ptr());
        }
        if die < 0 && DAMAGE_DICE != 0 {
            let mut i = 0;
            while i < cnt {
                total -= maths::die_roll(rs_spells_cb_frand(), die.wrapping_neg());
                i += 1;
            }
        } else {
            let mut i = 0;
            while i < cnt {
                total += maths::die_roll(rs_spells_cb_frand(), die);
                i += 1;
            }
        }
        if !No_resist && total < 0.0 {
            if !target.is_null() {
                let dt: i32 = rd(sp(spell), SP_DAMAGE_TYPE);
                total = ((1.0 - rs_spells_cb_get_resistance(target, dt) as f64) * total as f64) as f32;
            }
            if total < 0.0 && resist != 0.0 {
                total = ((1.0 - resist as f64) * total as f64) as f32;
                if total >= 0.0 {
                    total = 0.0;
                }
            }
        }
        let n = rs_spells_cb_party_count_active();
        let negate = !target.is_null() && ctype(target) != 7;
        maths::party_scale(n, negate, total)
    }
    #[inline(always)]
    unsafe fn roll_amount(t: Ch, spell: i32, n: i32, die: i32, resist: f32) -> f32 {
        rs_spells_spell_roll_amount(t, spell, n, die, resist)
    }

    /// 0x47f660
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_effect_add(rec: *const u8) -> *mut u8 {
        count(C_EFFECT_ADD);
        let e = rs_spells_spell_effect_alloc();
        if !e.is_null() {
            core::ptr::copy(rec, e, SE_SIZE);
            let w: u32 = rd(e, 0);
            wr::<u32>(e, 0, w | 1);
        }
        e
    }

    /// 0x47f690
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_effect_alloc() -> *mut u8 {
        count(C_EFFECT_ALLOC);
        for i in 0..MAX_SPELL_EFFECTS {
            let e = effect(i);
            let w: u32 = rd(e, 0);
            if w & 1 == 0 {
                wr::<u32>(e, 0, (w & !0x7f) | 1 | (0x3f << 1));
                return e;
            }
        }
        null_mut()
    }

    /// 0x47f6d0 (signed difference, no lower bound).
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_spell_effect_free(e: *mut u8) {
        count(C_EFFECT_FREE);
        let d = (e as isize).wrapping_sub(effects_base() as isize) / SE_SIZE as isize;
        if d < MAX_SPELL_EFFECTS as isize {
            let w: u32 = rd(e, 0);
            wr::<u32>(e, 0, w & !1);
        }
    }

    /// 0x47f730
    #[no_mangle]
    pub unsafe extern "C" fn rs_spells_cmd_summon() {
        count(C_CMD_SUMMON);
        let mut spell = -1;
        rs_spells_cb_process_command(ARG_STRING); console_stop!();
        let arg = addr_of!(next_arg) as *const c_char;
        if strcmp(arg, c"golem".as_ptr()) == 0 {
            spell = 0x26;
        }
        if strcmp(arg, c"blackfire".as_ptr()) == 0 {
            spell = 0x2a;
        } else if spell == -1 {
            rs_spells_cb_console_unknown_summon(arg);
            return;
        }
        let c = cur_character;
        let mut pos = v3(c, CH_POS);
        let f = v3(c, CH_ORIENT + 24);
        pos = add(pos, V3 { x: f.x * 4.0, y: f.y * 4.0, z: f.z * 4.0 });
        rs_spells_summon_create(c, &mut pos, 0, spell, -1);
    }
}
