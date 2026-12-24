//! Round 5 of the parallel Rust port (2026-12-15): game/characterinfo.cpp (Sum.exe 0x4425b0-0x449d88): the character
//! records and their moves, the `<species>.tbl` parser, the move and skill lookups, the multiplayer record slots, the
//! anim-class markers and the town remap, the chain attacks (savegame counters) and the two console toggles.
//! src/rust/notes/characterinfo.md has the pre-port check, the ledger and the traps; characterinfo-design.md the data.
//!
//! **Rust owns the unit's mutable tables** (characterinfo-design.md): `char_infos`, `num_char_infos`, `move_infos`,
//! `move_info_free_list`, `multi_charinfo_slots`, `charinfo_cast_spells` and `charinfo_cast_spells_used` are
//! `#[no_mangle]` statics under their C names, zero-initialised (`.bss`). The C++ declarations
//! (engine/characterinfo/characterinfo.h) resolve to them; characterinfo.cpp defines them only without
//! RUST_CHARACTERINFO. The skill and chain-skill tables, the name tables, the pools and the console objects stay C++'s
//! and are read by their C names.
//!
//! Each `rs_characterinfo_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD), as read in the clang x64 assembly of the unit
//! (2026-12-15): a float expression of more than one operation is evaluated in double and rounded at the store or the
//! argument; `(int)` / `(ubyte)` of a float or double is cvttss2si / cvttsd2si (`cvtt`) and its low bits. The records
//! are read and written through byte offsets on raw pointers with wrapping arithmetic and no bounds check, so an index
//! the C++ does not check reaches the byte the C++ reaches (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/characterinfo_rust.h). Calls out of the unit go through the `extern "C"` shims
//! `rs_characterinfo_cb_*` of src/decomp/modern/rust_characterinfo.cpp, except the C runtime's `_stricmp`,
//! `_strnicmp`, `tolower`, `strchr`, `strtok`, `atoi`, `sprintf` and `printf`; calls between the unit's ported
//! functions are plain Rust calls, counted.
//!
//! `cargo test` builds the statics, the layout record and the pure helpers (`maths`) with their tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, static_mut_refs)]

use core::ptr::null_mut;

// ---- The layouts (64-bit; characterinfo_rust.h asserts the same numbers) -------------------------------------------

pub const MAX_CHARACTER_INFO: usize = 256;
pub const MAX_TOTAL_MOVES: usize = 3250;
pub const NUM_CAST_SPELLS: usize = 250;
pub const NUM_MULTI_SLOTS: usize = 4;
pub const CI_SIZE: usize = 1160; // sizeof(char_info), align 8
pub const MV_SIZE: usize = 104; // sizeof(move_info), align 8
pub const SLOT_SIZE: usize = 1192; // sizeof(multi_charinfo_slot_t)

/// char_info offsets.
pub mod ci {
    pub const NAME: usize = 0;
    pub const PORTRAIT: usize = 8;
    pub const TEXTURE_EFFECT: usize = 16;
    pub const VFX: usize = 24;
    pub const SPECIES: usize = 32;
    pub const CHECKSUM: usize = 36;
    pub const ANIM_FOLDER: usize = 40;
    pub const ANIM_CLASS: usize = 44;
    pub const ANIM_CLASS_MASK: usize = 48;
    pub const MAX_HP: usize = 52;
    pub const HP: usize = 54;
    pub const MAX_AP: usize = 56;
    pub const AP: usize = 58;
    pub const XP_GAINED: usize = 60;
    pub const LEVEL: usize = 64;
    pub const ATTACK_RADIUS: usize = 68;
    pub const DAMAGE: usize = 72;
    pub const SPECIAL_ABILITY: usize = 76;
    pub const SPECIAL_ARG: usize = 78;
    pub const SPECIAL_CHANCE: usize = 80;
    pub const REFLEX_ABILITY: usize = 84;
    pub const REFLEX_ARG: usize = 86;
    pub const REFLEX_CHANCE: usize = 88;
    pub const MOVES: usize = 96;
    pub const TEAM: usize = 224;
    pub const SIZE: usize = 228;
    pub const SKILL: usize = 232;
    pub const UP_SKILL: usize = 316;
    pub const DOWN_SKILL: usize = 317;
    pub const RIGHT_SKILL: usize = 318;
    pub const LEFT_SKILL: usize = 319;
    pub const ALERT_SOUND: usize = 320;
    pub const RESISTANCE: usize = 336;
    pub const NUM_DEFAULT_WEAPONS: usize = 364;
    pub const DEFAULT_WEAPONS: usize = 366;
    pub const DEFAULT_WEAPON_MATERIALS: usize = 372;
    pub const PROP_TAG: usize = 380;
    pub const PROP_TAGS: usize = 384;
    pub const PROP_TAG_BONES: usize = 512;
    pub const NUM_TARGET_POINTS: usize = 544;
    pub const TARGET_POINTS: usize = 546;
    pub const NUM_FOOTSTEP_SETS: usize = 562;
    pub const NUM_CAST_SPELLS: usize = 564;
    pub const FOOTSTEP_A: usize = 568;
    pub const FOOTSTEP_B: usize = 628;
    pub const SKIN: usize = 688;
    pub const CAST_SPELLS: usize = 696;
    pub const FOV_RANGE: usize = 704;
    pub const DETECTION_RANGE: usize = 708;
    pub const SPEEDUP_RATE: usize = 712;
    pub const SLOWDOWN_RATE: usize = 716;
    pub const SLOW_TURN_RATE: usize = 720;
    pub const FAST_TURN_RATE: usize = 724;
    pub const MOVING_TURN_RATE: usize = 728;
    pub const INTELLIGENCE: usize = 732;
    pub const HAS_LIGHT: usize = 736;
    pub const LIGHT_POS: usize = 744;
    pub const LIGHT_COLOR: usize = 752;
    pub const LIGHT_ATTEN: usize = 764;
    pub const FLAGS: usize = 768;
    pub const HEAD_BONE: usize = 772;
    pub const HEAD_HEIGHT: usize = 776;
    pub const ICON_HEIGHT: usize = 780;
    pub const ALT_TEXTURES: usize = 784;
    pub const ALT_INDEX: usize = 792;
    pub const ALT_PARENT: usize = 800;
    pub const NUM_DROPS: usize = 808;
    pub const DROP_ITEMS: usize = 812;
    pub const DROP_CHANCES: usize = 880;
    pub const NUM_MP_DROPS: usize = 948;
    pub const MP_DROP_ITEMS: usize = 952;
    pub const MP_DROP_CHANCES: usize = 1020;
    pub const MP_DROP_LEVELS: usize = 1088;
}
/// move_info offsets.
pub mod mv {
    pub const ACTION: usize = 0;
    pub const ANIM_FILE: usize = 8;
    pub const ANIM: usize = 16;
    pub const ANIM_CLASS: usize = 20;
    pub const CATEGORY: usize = 24;
    pub const ID: usize = 28;
    pub const VARIANT: usize = 32;
    pub const TRIGGERS: usize = 36; // { int id; float time; } [3]
    pub const SOUND: usize = 64;
    pub const NEXT: usize = 80;
    pub const HIT_TAG: usize = 88;
    pub const EFFECT: usize = 96;
}
/// sound_ref (16 bytes): name +0, handle +8, params[3] +12.
pub const SR_NAME: usize = 0;
pub const SR_HANDLE: usize = 8;
pub const SR_PARAMS: usize = 12;
pub const SR_SIZE: usize = 16;
/// multi_charinfo_slot_t: used +0, info +8, textures[6] +1168.
pub const SLOT_USED: usize = 0;
pub const SLOT_INFO: usize = 8;
pub const SLOT_TEXTURES: usize = 1168;
/// skill_info (72 bytes): ap_cost +8, spell +28, display_name +32, flags +40.
pub const SK_SIZE: usize = 72;
pub const SK_AP_COST: usize = 8;
pub const SK_SPELL: usize = 28;
pub const SK_DISPLAY_NAME: usize = 32;
pub const SK_FLAGS: usize = 40;
/// chain_skill (24 bytes): name +0, species +8, skill +12, slot +16, points +20 (a byte).
pub const CH_SIZE: usize = 24;
pub const CH_NAME: usize = 0;
pub const CH_SPECIES: usize = 8;
pub const CH_SKILL: usize = 12;
pub const CH_SLOT: usize = 16;
pub const CH_POINTS: usize = 20;
pub const NUM_CHAIN_SKILLS: usize = 40;
/// species_info (16 bytes): name +0, species +8, load +12.
pub const SP_SIZE: usize = 16;
pub const SP_NAME: usize = 0;
pub const SP_SPECIES: usize = 8;
pub const SP_LOAD: usize = 12;
pub const NUM_SPECIES_TABLE: usize = 223;
/// Mempool: size +8, offset +12.
pub const MP_OFFSET: usize = 12;
/// Character: instance +808, flags +832, ap +1634 (short), level +1636 (short), cur_anim +1840, info +1928,
/// default_prop_tag +1940. Player: char_info +16, handle +20, default_chain +412.
pub const CH_INSTANCE: usize = 808;
pub const CH_AP: usize = 1634;
pub const CH_LEVEL: usize = 1636;
pub const CH_CUR_ANIM: usize = 1840;
pub const CH_INFO: usize = 1928;
pub const CH_DEFAULT_PROP_TAG: usize = 1940;
pub const CH_LIVE_NEXT: usize = 816;
pub const CH_ANIM_STATSCREEN: usize = 1620;
pub const PL_NEXT: usize = 0;
pub const PL_CHAR_INFO: usize = 16;
pub const PL_HANDLE: usize = 20;
pub const PL_DEFAULT_CHAIN: usize = 412;
/// character_instance: character +64. ca_character: name +0, num_anims +72.
pub const INST_CHARACTER: usize = 64;
pub const CA_NUM_ANIMS: usize = 72;

pub const MAX_SKILLS: i32 = 0x54;
pub const SKILL_NONE: i32 = 0x55;
pub const NUM_MOVE_TYPES: usize = 16;
pub const MOVE_TYPE_CAST: usize = 7;
pub const MOVE_TYPE_STATE: usize = 14;
pub const MOVE_TYPE_SCRIPT: usize = 15;
pub const CIF_NO_SHADOW: u32 = 0x1;
pub const CIF_EDGED: u32 = 0x2;
pub const CIF_ELONGATED: u32 = 0x4;
pub const CIF_NO_TRIP: u32 = 0x8;
pub const CIF_NO_PUSH: u32 = 0x10;
pub const CIF_NO_BACKSTAB: u32 = 0x20;
pub const CIF_NO_AIMED_ATTACK: u32 = 0x40;
pub const CIF_NO_BLIND: u32 = 0x80;
pub const CIF_NO_SILENCE: u32 = 0x100;
pub const CIF_USE_MONSTER_DAMAGE: u32 = 0x200;
pub const CIF_HEAD_SET_UP: u32 = 0x400;
pub const CIF_FLYING: u32 = 0x800;
pub const CIF_SHORT_DIALOGUE_CAMERA: u32 = 0x1000;
pub const CIF_REALLY_SHORT_DIALOGUE_CAMERA: u32 = 0x2000;
pub const CIF_TALL_DIALOGUE_CAMERA: u32 = 0x4000;
pub const CIF_NO_DRAW: u32 = 0x8000;
pub const CIF_MULTI_SLOT: u32 = 0x10000;

// ---- The data Rust owns ----------------------------------------------------------------------------------------------

#[repr(C, align(16))]
pub struct CharInfos(pub [u8; CI_SIZE * MAX_CHARACTER_INFO]);
#[repr(C, align(16))]
pub struct MoveInfos(pub [u8; MV_SIZE * MAX_TOTAL_MOVES]);
#[repr(C, align(16))]
pub struct MultiSlots(pub [u8; SLOT_SIZE * NUM_MULTI_SLOTS]);
#[repr(C, align(16))]
pub struct CastSpells(pub [i32; NUM_CAST_SPELLS]);

#[no_mangle]
pub static mut char_infos: CharInfos = CharInfos([0; CI_SIZE * MAX_CHARACTER_INFO]);
#[no_mangle]
pub static mut num_char_infos: i32 = 0;
#[no_mangle]
pub static mut move_infos: MoveInfos = MoveInfos([0; MV_SIZE * MAX_TOTAL_MOVES]);
#[no_mangle]
pub static mut move_info_free_list: *mut u8 = null_mut();
#[no_mangle]
pub static mut multi_charinfo_slots: MultiSlots = MultiSlots([0; SLOT_SIZE * NUM_MULTI_SLOTS]);
#[no_mangle]
pub static mut charinfo_cast_spells: CastSpells = CastSpells([0; NUM_CAST_SPELLS]);
#[no_mangle]
pub static mut charinfo_cast_spells_used: i32 = 0;

const _: () = assert!(core::mem::size_of::<CharInfos>() == 296_960 && core::mem::align_of::<CharInfos>() == 16);
const _: () = assert!(core::mem::size_of::<MoveInfos>() == 338_000 && core::mem::align_of::<MoveInfos>() == 16);
const _: () = assert!(core::mem::size_of::<MultiSlots>() == 4_768 && core::mem::align_of::<MultiSlots>() == 16);
const _: () = assert!(core::mem::size_of::<CastSpells>() == 1_008 && core::mem::align_of::<CastSpells>() == 16);

/// The Rust's sizes of what it owns, for the glue's first-frame check against the C++ declarations: char_infos,
/// move_infos, multi_charinfo_slots, charinfo_cast_spells (bytes in use), sizeof(char_info), sizeof(move_info),
/// sizeof(multi_charinfo_slot_t), and the offsets char_info.flags, move_info.next, slot.info.
#[repr(C, align(16))]
pub struct CharacterinfoLayout(pub [i64; 10]);
#[no_mangle]
pub static rs_characterinfo_layout: CharacterinfoLayout = CharacterinfoLayout([
    (CI_SIZE * MAX_CHARACTER_INFO) as i64,
    (MV_SIZE * MAX_TOTAL_MOVES) as i64,
    (SLOT_SIZE * NUM_MULTI_SLOTS) as i64,
    (4 * NUM_CAST_SPELLS) as i64,
    CI_SIZE as i64,
    MV_SIZE as i64,
    SLOT_SIZE as i64,
    ci::FLAGS as i64,
    mv::NEXT as i64,
    SLOT_INFO as i64,
]);

// ---- The counters --------------------------------------------------------------------------------------------------

pub const F_MOVE_SKIP_ON_LEVEL: usize = 0;
pub const F_LOAD_PARTY: usize = 1;
pub const F_PARSE_TABLE: usize = 2;
pub const F_ADD_MOVE: usize = 3;
pub const F_MOVE_INFO_FREE: usize = 4;
pub const F_SOUND_REF_PARSE: usize = 5;
pub const F_PARSE_NAME: usize = 6;
pub const F_PARSE_RESISTANCES: usize = 7;
pub const F_SETUP_HEAD: usize = 8;
pub const F_FIND_BY_NAME: usize = 9;
pub const F_FIND_BY_SPECIES: usize = 10;
pub const F_SUMMON_FIND_CHARINFO: usize = 11;
pub const F_SUMMON_CREATURE_NAME: usize = 12;
pub const F_FIND_MOVE_ANY: usize = 13;
pub const F_FIND_MOVE: usize = 14;
pub const F_FIND_MOVE_ALT: usize = 15;
pub const F_COLLECT_MOVES: usize = 16;
pub const F_MULTI_SLOT: usize = 17;
pub const F_TRIGGER_TIME: usize = 18;
pub const F_SKILL_IS_SUMMON: usize = 19;
pub const F_CAN_USE_SUMMON: usize = 20;
pub const F_SKILL_HAS_FLAG8: usize = 21;
pub const F_COMBAT_SPECIAL: usize = 22;
pub const F_LOAD_MOVE_ANIM: usize = 23;
pub const F_REMAP_TOWN_MOVES: usize = 24;
pub const F_STR_HASH: usize = 25;
pub const F_MARK_LOADED: usize = 26;
pub const F_REINIT_ANIMS: usize = 27;
pub const F_FREE_MOVES: usize = 28;
pub const F_MARK_UNLOADED: usize = 29;
pub const F_UNLOAD_ANIMS: usize = 30;
pub const F_PAGE_IN_SOUNDS: usize = 31;
pub const F_OFFENSE_POINT_NAME: usize = 32;
pub const F_LEVEL_UNLOAD: usize = 33;
pub const F_RESIST_MULT: usize = 34;
pub const F_SKILL_FROM_CREATURE: usize = 35;
pub const F_SKILL_BY_DISPLAY_NAME: usize = 36;
pub const F_FIND_ANIM: usize = 37;
pub const F_SELECT_MEMPOOL: usize = 38;
pub const F_CHAIN_CONFIG_SET: usize = 39;
pub const F_CHAIN_CONFIG_GET: usize = 40;
pub const F_CHAIN_POINTS_SET: usize = 41;
pub const F_CHAIN_POINTS_GET: usize = 42;
pub const F_CHAIN_RESET_DEFAULTS: usize = 43;
pub const F_SET_CHAIN_SKILL: usize = 44;
pub const F_GET_CHAIN_SKILL: usize = 45;
pub const F_CYCLE_DEFAULT_CHAIN: usize = 46;
pub const F_LEARN_CHAIN_SKILL: usize = 47;
pub const F_COUNT_UNLOCKED: usize = 48;
pub const F_GET_UNLOCKED: usize = 49;
pub const F_CONFIG_FIND_SKILL: usize = 50;
pub const F_SKILL_GET_POINTS: usize = 51;
pub const F_SKILL_SET_POINTS: usize = 52;
pub const F_SPECIES_IS_HERO: usize = 53;
pub const F_FIND_MULTI_SLOT: usize = 54;
pub const F_SLOT_RELEASE: usize = 55;
pub const F_SLOTS_CLEAR: usize = 56;
pub const F_MULTI_APPEARANCE: usize = 57;
pub const F_CMD_ALL_SUMMONS: usize = 58;
pub const F_CMD_QUICK_COMBO: usize = 59;
pub const F_LOAD_PARTY_ANIMS: usize = 60;
pub const F_LEVEL_LOAD_PRELOAD: usize = 61;
pub const F_ALLOC_LEVEL_BUFFERS: usize = 62;
pub const F_STATSCREEN_LOAD: usize = 63;
pub const F_STATSCREEN_UNLOAD: usize = 64;
pub const F_FUNCS: usize = 65;
/// Events after the functions (the original's unchecked indexes, characterinfo-design.md section 6).
pub const E_CHARINFO_FULL: usize = 65; // parse_table / +Alternate character: at num_char_infos >= 256
pub const E_NO_HERO_RECORD: usize = 66; // chain_config_reset_defaults: charinfo_find_by_species gave -1
pub const E_DEFAULT_WEAPONS: usize = 67; // a third $Default Weapon: (past the two slots)
pub const E_TRIGGERS: usize = 68; // a fourth $Trigger: (past the three slots)
pub const E_UNKNOWN_SKILL: usize = 69; // $Skill: with an unknown name (writes skill[84] = up_skill)
pub const E_CAST_SPELLS_FULL: usize = 70; // load_party: a cast spell past charinfo_cast_spells[250]
pub const E_SHORT_HASH: usize = 71; // level_load_preload: a name hash of fewer than 4 digits (reads before its buffer)
pub const C_COUNT: usize = 72;

rs_counters!(rs_characterinfo_counters, CharacterinfoCounters, C_COUNT);

/// The arithmetic and string helpers that are worth a host test (no C++ data).
pub mod maths {
    /// resistance_level_damage_mult 0x448c80: 1 - the multiplier (one float subtraction).
    pub fn resistance_level_damage_mult(level: i32) -> f32 {
        let mult: f32 = match level {
            0 => 2.0,
            1 => 1.5,
            3 => 0.5,
            4 => 0.0,
            5 => -0.5,
            _ => 1.0,
        };
        1.0f32 - mult
    }
    /// species_is_hero 0x449a20: no lower bound.
    pub fn species_is_hero(species: i32) -> bool {
        species <= 3
    }
    /// skill_is_combat_special 0x4473f0.
    pub fn skill_is_combat_special(skill: i32) -> bool {
        (0xc..=0x11).contains(&skill)
    }
    /// character_cycle_default_chain 0x449510: 0 -> 3 -> 1 -> 2 -> 0, others unchanged.
    pub fn next_default_chain(c: i32) -> i32 {
        match c {
            0 => 3,
            3 => 1,
            1 => 2,
            2 => 0,
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    use super::*;
    #[test]
    fn the_data_has_the_cpp_sizes() {
        assert_eq!(rs_characterinfo_layout.0, [296_960, 338_000, 4_768, 1_000, 1160, 104, 1192, 768, 80, 8]);
        assert_eq!(core::mem::align_of::<CharacterinfoLayout>(), 16);
    }
    #[test]
    fn resistance_multipliers() {
        assert_eq!(resistance_level_damage_mult(0), -1.0);
        assert_eq!(resistance_level_damage_mult(1), -0.5);
        assert_eq!(resistance_level_damage_mult(2), 0.0);
        assert_eq!(resistance_level_damage_mult(3), 0.5);
        assert_eq!(resistance_level_damage_mult(4), 1.0);
        assert_eq!(resistance_level_damage_mult(5), 1.5);
        assert_eq!(resistance_level_damage_mult(-7), 0.0);
    }
    #[test]
    fn chain_order() {
        assert_eq!(next_default_chain(0), 3);
        assert_eq!(next_default_chain(2), 0);
        assert_eq!(next_default_chain(7), 7);
        assert!(species_is_hero(-5) && species_is_hero(3) && !species_is_hero(4));
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use super::*;
    use crate::glue::{cvtt, floor_i32};
    use core::ffi::{c_char, c_int};
    use core::ptr::{addr_of, addr_of_mut, copy_nonoverlapping};

    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.wrapping_add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.wrapping_add(off) as *mut T).write_unaligned(v)
    }
    /// &char_infos[i] (wrapping: the C++ indexes without a check).
    #[inline(always)]
    unsafe fn info_at(i: i32) -> *mut u8 {
        (addr_of_mut!(char_infos) as *mut u8).wrapping_offset(i as isize * CI_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn slot_at(i: usize) -> *mut u8 {
        (addr_of_mut!(multi_charinfo_slots) as *mut u8).wrapping_add(i * SLOT_SIZE)
    }
    #[inline(always)]
    unsafe fn skill_at(skill: i32) -> *mut u8 {
        (addr_of_mut!(skill_table) as *mut u8).wrapping_offset(skill as isize * SK_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn chain_at(i: usize) -> *mut u8 {
        (addr_of_mut!(chain_skill_table) as *mut u8).wrapping_add(i * CH_SIZE)
    }
    #[inline(always)]
    unsafe fn moves_head(info: *mut u8, cat: isize) -> *mut u8 {
        rd::<*mut u8>(info, (ci::MOVES as isize + cat * 8) as usize)
    }
    #[inline(always)]
    unsafe fn set_moves_head(info: *mut u8, cat: isize, m: *mut u8) {
        wr::<*mut u8>(info, (ci::MOVES as isize + cat * 8) as usize, m)
    }
    #[inline(always)]
    unsafe fn next(m: *mut u8) -> *mut u8 {
        rd::<*mut u8>(m, mv::NEXT)
    }
    /// Table entry `i` of a C++ `const char *names[]`.
    #[inline(always)]
    unsafe fn name_at(table: *const *const c_char, i: isize) -> *const c_char {
        *table.wrapping_offset(i)
    }
    /// A string literal as a C string.
    macro_rules! c {
        ($s:expr) => {
            concat!($s, "\0").as_ptr() as *const c_char
        };
    }
    unsafe fn stricmp_lit(a: *const c_char, b: *const c_char) -> bool {
        _stricmp(a, b) == 0
    }

    #[repr(C)]
    pub struct PartyPool {
        pub pool: *mut u8,
        pub buffer: *mut u8,
        pub size: c_int,
        pub name: *const c_char,
    }

    extern "C" {
        // C++ data (plain names)
        static mut game_flags: i32;
        static mut level_is_town: u8;
        static mut skill_table: u8;
        static mut chain_skill_table: u8;
        static summon_creature_names: [*const c_char; 16];
        static species_table: u8;
        static offense_point_names: [*const c_char; 10];
        static variation_names: [*const c_char; 194];
        static hurt_variation_names: [*const c_char; 10];
        static num_hurt_variation_names: i32;
        static size_names: [*const c_char; 4];
        static team_names: [*const c_char; 4];
        static move_type_names: [*const c_char; 16];
        static location_names: [*const c_char; 4];
        static anim_event_names: [*const c_char; 14];
        static prop_tag_names: [*const c_char; 16];
        static skill_names: [*const c_char; 84];
        static default_footstep_sounds_left: [*const c_char; 5];
        static default_footstep_sounds_right: [*const c_char; 5];
        static resistance_level_type_names: [*const c_char; 6];
        static damage_type_names: [*const c_char; 7];
        static material_names: [*const c_char; 17];
        static anim_class_names: [*const c_char; 9];
        static attack_point_names: [*const c_char; 8];
        static mut All_summons: u8;
        static mut Quick_combo: u8;
        static mut charinfo_party_loaded: u8;
        static mut summon_mempool: u8;
        static mut level_mempool: u8;
        static mut player_instance_mempool: u8;
        static mut localize_strings: [*mut c_char; 0];
        static mut calling_a_command_function: c_int;
        static mut doing_help_for_comand: c_int;
        static mut checking_status_for_command: c_int;
        static mut arg_type: u32;
        static mut string_buffer: [c_char; 0];
        // the glue's table of the nine pools characterinfo_load_party copies (pool, buffer, sizeof, name)
        static rs_characterinfo_party_pools: [PartyPool; 9];
        static mut joseph_anim_mempool: u8;
        static mut jekhar_anim_mempool: u8;
        static mut flece_anim_mempool: u8;
        static mut rosalind_anim_mempool: u8;
        static mut statscreen_mempool: u8;
        static mut joseph_anim_buffer: *mut u8;
        static mut jekhar_anim_buffer: *mut u8;
        static mut flece_anim_buffer: *mut u8;
        static mut rosalind_anim_buffer: *mut u8;
        static mut summon_anim_buffer: *mut u8;
        static mut statscreen_anim_buffer: *mut u8;
        static mut joseph_anim_buffer_size: i32;
        static mut jekhar_anim_buffer_size: i32;
        static mut flece_anim_buffer_size: i32;
        static mut rosalind_anim_buffer_size: i32;
        static mut summon_anim_buffer_size: i32;
        static mut statscreen_anim_buffer_size: i32;
        static mut charinfo_level_mem_used: i32;
        static mut charinfo_anim_mem_total: i32;
        static mut ca_preload_loaded: i32;
        static mut living_list: u8;
        static mut living_list_inactive: u8;
        static mut party_list: u8;
        static mut player_list_other: u8;
        fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
        fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strlen(s: *const c_char) -> usize;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_allocators_set_current_mempool")] fn rs_characterinfo_cb_set_current_mempool(pool: *mut u8);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_path_assets_ca_load_preload_index")] fn rs_characterinfo_cb_ca_load_preload_index(name: *const c_char);
        fn rs_characterinfo_cb_vfx_preload(name: *const c_char);
        fn rs_characterinfo_cb_reset_anims(c: *mut u8);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_allocators_new")] fn rs_characterinfo_cb_operator_new(size: u64) -> *mut u8;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_object_life_charinfo_create_character_instance")] fn rs_characterinfo_cb_create_character_instance(info: *mut u8, summon: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_char_records_apply_hero_model")] fn rs_characterinfo_cb_apply_hero_model(c: *mut u8, heavy: c_int);
        fn rs_characterinfo_cb_heavy_armour(c: *mut u8) -> bool;
        fn rs_characterinfo_cb_weapon_class(c: *mut u8) -> c_int;
        fn rs_characterinfo_cb_rewind_anim(c: *mut u8, anim: c_int);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_skeleton_free_skeleton")] fn rs_characterinfo_cb_ca_free_skeleton(ca: *mut u8, anim: c_int);

        // the C runtime
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
        fn tolower(c: c_int) -> c_int;
        fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
        fn strtok(s: *mut c_char, delim: *const c_char) -> *mut c_char;

        // the shims (modern/rust_characterinfo.cpp)
        fn rs_characterinfo_cb_error(line: c_int, msg: *const c_char) -> !;
        fn rs_characterinfo_cb_level_filename() -> *const c_char;
        fn rs_characterinfo_cb_level_script_name() -> *const c_char;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_species_is_boss")] fn rs_characterinfo_cb_species_is_boss(species: c_int) -> bool;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_engine_misc_frand")] fn rs_characterinfo_cb_frand() -> f32;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_localize_string_or_invalid")] fn rs_characterinfo_cb_localize_or_invalid(slot: *mut *mut c_char) -> *const c_char;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_ls_common_party_count_item_by_name")] fn rs_characterinfo_cb_party_count_item(name: *const c_char) -> c_int;
        fn rs_characterinfo_cb_savegame_get_flag(level: c_int, name: *const c_char) -> c_int;
        fn rs_characterinfo_cb_savegame_get_int(level: c_int, name: *const c_char) -> c_int;
        fn rs_characterinfo_cb_savegame_set_int(level: c_int, name: *const c_char, value: c_int);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_living_from_handle")] fn rs_characterinfo_cb_living_from_handle(handle: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_ui_core_hud_show_message")] fn rs_characterinfo_cb_hud_show_message(text: *const c_char);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_char_harm_add_ap")] fn rs_characterinfo_cb_add_ap(c: *mut u8, ap: f32);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_char_records_display_name")] fn rs_characterinfo_cb_get_display_name(c: *mut u8, out: *mut c_char);
        fn rs_characterinfo_cb_message_box(title: *const c_char, text: *const c_char, buttons: *mut *mut c_char);
        fn rs_characterinfo_cb_tf_open(tf: *mut u8, name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_Close")] fn rs_characterinfo_cb_tf_close(tf: *mut u8);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_Expect")] fn rs_characterinfo_cb_tf_expect(tf: *mut u8, s: *const c_char);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_Accept")] fn rs_characterinfo_cb_tf_accept(tf: *mut u8, s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_Peek")] fn rs_characterinfo_cb_tf_peek(tf: *mut u8, s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_file_objects_TextFile_Checksum")] fn rs_characterinfo_cb_tf_checksum(tf: *mut u8) -> u32;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_ParseTypeString")] fn rs_characterinfo_cb_tf_parse_type_string(tf: *mut u8, names: *const *const c_char, n: c_int) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_ParseInt")] fn rs_characterinfo_cb_tf_parse_int(tf: *mut u8) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_ParseFloat")] fn rs_characterinfo_cb_tf_parse_float(tf: *mut u8) -> f32;
        fn rs_characterinfo_cb_tf_parse_string(tf: *mut u8, buf: *mut c_char, size: c_int);
        fn rs_characterinfo_cb_tf_read_line(tf: *mut u8, buf: *mut c_char, size: c_int);
        fn rs_characterinfo_cb_tf_parse_float_list(tf: *mut u8, out: *mut f32, n: c_int);
        fn rs_characterinfo_cb_pool_add_unique_quoted(tf: *mut u8) -> *const c_char;
        fn rs_characterinfo_cb_pool_add_unique(s: *const c_char) -> *const c_char;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_parse_strings_is_blank")] fn rs_characterinfo_cb_is_blank(s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_item_type_find")] fn rs_characterinfo_cb_item_type_find(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_spells_spell_find_by_name")] fn rs_characterinfo_cb_spell_find_by_name(name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_spells_spell_find_by_cast_id")] fn rs_characterinfo_cb_spell_find_by_cast_id(id: c_int) -> c_int;
        fn rs_characterinfo_cb_snd_get_handle(name: *const c_char, a: f32, b: f32, c: f32) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_vfile_file_add_path")] fn rs_characterinfo_cb_file_add_path(path: *const c_char, ext: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_level_load_alt_textures_find")] fn rs_characterinfo_cb_alt_textures_find(name: *const c_char, count: *mut c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_level_load_alt_textures_find_entry")] fn rs_characterinfo_cb_alt_textures_find_entry(base: *const c_char, name: *const c_char) -> *mut u8;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_allocators_Mempool_Copy")] fn rs_characterinfo_cb_mempool_copy(pool: *mut u8, buf: *mut u8, size: c_int, name: *const c_char);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_skeleton_ca_find_character")] fn rs_characterinfo_cb_ca_find_character(name: *const c_char) -> *mut u8;
        fn rs_characterinfo_cb_ca_add_skeleton(ca: *mut u8, file: *const c_char, name: *const c_char, is_state: bool,
                                                folder: c_int) -> c_int;
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_skeleton_add_skeleton_trigger")] fn rs_characterinfo_cb_ca_add_skeleton_trigger(ca: *mut u8, anim: c_int, name: *const c_char, frame: f32);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_skeleton_free_skeletons")] fn rs_characterinfo_cb_ca_free_skeletons(ca: *mut u8);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_skeleton_unlock_skeleton_count")] fn rs_characterinfo_cb_ca_unlock_skeleton_count(ca: *mut u8);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_skeleton_find_mesh_tag")] fn rs_characterinfo_cb_ca_find_mesh_tag(ca: *mut u8, name: *const c_char) -> c_int;
        fn rs_characterinfo_cb_head_height(ci: *mut u8, tag: c_int) -> f32;
        fn rs_characterinfo_cb_sound_ref_load(r: *mut u8);
        fn rs_characterinfo_cb_snd_load(handle: c_int);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_skeleton_character_release_all")] fn rs_characterinfo_cb_character_release_all();
        fn rs_characterinfo_cb_reinit_instance(c: *mut u8);
        #[cfg_attr(feature = "retired_characterinfo", link_name = "rs_console_saves_process_command")] fn rs_characterinfo_cb_process_command(types: c_int);
        fn rs_characterinfo_cb_print_to_console(text: *const c_char);
        /// The public characterinfo_parse_table (the glue's frame: File + TextFile, then the body).
        fn rs_characterinfo_cb_parse_table(filename: *const c_char) -> *mut u8;
    }
    use crate::glue::cfmt::{atoi, printf, sprintf};

    #[inline(always)]
    unsafe fn error(line: c_int, msg: *const c_char) -> ! {
        rs_characterinfo_cb_error(line, msg)
    }
    #[inline(always)]
    unsafe fn tf_accept(tf: *mut u8, s: *const c_char) -> bool {
        rs_characterinfo_cb_tf_accept(tf, s)
    }
    #[inline(always)]
    unsafe fn tf_expect(tf: *mut u8, s: *const c_char) {
        rs_characterinfo_cb_tf_expect(tf, s)
    }
    #[inline(always)]
    unsafe fn tf_float(tf: *mut u8) -> f32 {
        rs_characterinfo_cb_tf_parse_float(tf)
    }
    #[inline(always)]
    unsafe fn tf_int(tf: *mut u8) -> c_int {
        rs_characterinfo_cb_tf_parse_int(tf)
    }
    #[inline(always)]
    unsafe fn tf_type(tf: *mut u8, names: *const *const c_char, n: c_int) -> c_int {
        rs_characterinfo_cb_tf_parse_type_string(tf, names, n)
    }
    #[inline(always)]
    unsafe fn level_filename_is(s: *const c_char) -> bool {
        _stricmp(rs_characterinfo_cb_level_filename(), s) == 0
    }
    /// `!_stricmp(level_filename, "masad") && _stricmp(level_script_name, "masad_v2")`.
    unsafe fn on_masad_v1() -> bool {
        level_filename_is(c!("masad")) && _stricmp(rs_characterinfo_cb_level_script_name(), c!("masad_v2")) != 0
    }
    /// `int x * 0.01f` as clang computes it: in double, rounded to float at the store.
    #[inline(always)]
    fn percent(chance: c_int) -> f32 {
        (chance as f64 * 0.01f32 as f64) as f32
    }
    /// `localize_strings[id]` (an XSTR).
    #[inline(always)]
    unsafe fn xstr(id: usize) -> *mut c_char {
        *(addr_of_mut!(localize_strings) as *mut *mut c_char).add(id)
    }

    // ---- 0x444bb0 move_skip_on_level ------------------------------------------------------------------------------

    unsafe fn town_skip(m: *mut u8) -> bool {
        let c: i32 = rd(m, mv::CATEGORY);
        if matches!(c, 0 | 1 | 2 | 3 | 4 | 6 | 7 | 0xa | 0xb | 0xc | 0xd | 9) {
            return true;
        }
        if c == 0xe {
            let id: i32 = rd(m, mv::ID);
            if matches!(id, 0x6f | 0x95 | 0xa0 | 0x27 | 0x28 | 0xa1 | 0xa2) {
                return true;
            }
        }
        false
    }
    unsafe fn file_starts(m: *mut u8, prefix: *const c_char, n: usize) -> bool {
        _strnicmp(rd::<*const c_char>(m, mv::ANIM_FILE), prefix, n) == 0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_move_skip_on_level(info: *mut u8, m: *mut u8, full_set: bool) -> c_int {
        count(F_MOVE_SKIP_ON_LEVEL);
        let cat: i32 = rd(m, mv::CATEGORY);
        let var: i32 = rd(m, mv::VARIANT);
        let id: i32 = rd(m, mv::ID);
        if (cat == 4 || cat == 2) && var == 1 {
            return 1;
        }
        if cat == 4 && var == 2 {
            return 1;
        }
        if cat == 2 && var == 3 {
            return 1;
        }
        if cat == 4 && id == 0x81 {
            return 1;
        }
        if cat == 4 && id == 0x82 {
            return 1;
        }
        if cat == 5 {
            return 1;
        }
        if (game_flags & 2) != 0 && rs_characterinfo_species_is_hero(rd(info, ci::SPECIES)) != 0 {
            if cat == 0xe && id == 0x92 {
                return 1;
            }
            if id == 0x94 || id == 0x9c || id == 0x9d {
                return 1;
            }
            if cat == 0xa && id == 0x23 {
                return 1;
            }
            if id == 0x24 || id == 0x25 || id == 0x26 {
                return 1;
            }
            return 0;
        }
        if level_is_town != 0 && town_skip(m) {
            return 1;
        }
        if on_masad_v1() {
            wr::<i32>(m, mv::ANIM, 1);
            if file_starts(m, c!("serp_stage1"), 11) {
                if rd::<i32>(m, mv::CATEGORY) != 0xe {
                    return 1;
                }
            } else if file_starts(m, c!("serp"), 4) {
                return 1;
            } else if file_starts(m, c!("ghrd_stage1"), 11) {
                if rd::<i32>(m, mv::CATEGORY) != 0xe {
                    return 1;
                }
            } else if file_starts(m, c!("ghrd"), 4) {
                return 1;
            } else if file_starts(m, c!("tigr_horse_"), 11) {
                if rd::<i32>(m, mv::CATEGORY) != 0xe {
                    return 1;
                }
            } else if file_starts(m, c!("tigr"), 4) {
                return 1;
            } else if file_starts(m, c!("tigr_stage3"), 11) {
                return 1;
            } else if file_starts(m, c!("phnx_stage1"), 11) {
                if rd::<i32>(m, mv::CATEGORY) != 0xe {
                    return 1;
                }
            } else if file_starts(m, c!("phnx"), 4) {
                return 1;
            }
        }
        if level_filename_is(c!("templeint")) && !full_set && town_skip(m) {
            return 1;
        }
        if level_filename_is(c!("Liangshan")) || level_filename_is(c!("JadeTemple")) {
            wr::<i32>(m, mv::ANIM, 1);
            for p in [
                c!("serp_stage1"),
                c!("serp_stage2"),
                c!("ghrd_stage1"),
                c!("tigr_horse_"),
                c!("tigr_stage1"),
                c!("tigr_stage2"),
                c!("phnx_stage1"),
                c!("phnx_stage2"),
            ] {
                if file_starts(m, p, 11) {
                    return 1;
                }
            }
        }
        0
    }

    // ---- 0x4450c0 characterinfo_load_party -------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_load_party(_path_id: c_int) {
        count(F_LOAD_PARTY);
        if charinfo_party_loaded != 0 {
            return;
        }
        for p in rs_characterinfo_party_pools.iter() {
            rs_characterinfo_cb_mempool_copy(p.pool, p.buffer, p.size, p.name);
        }
        num_char_infos = 0;
        let base = addr_of_mut!(move_infos) as *mut u8;
        let mut prev: *mut u8 = null_mut();
        for i in 0..MAX_TOTAL_MOVES {
            let m = base.add(i * MV_SIZE);
            wr::<*mut u8>(m, mv::NEXT, prev);
            prev = m;
        }
        move_info_free_list = prev;
        charinfo_cast_spells_used = 0;
        let mut filename = [0 as c_char; 0x100];
        for i in 0..NUM_SPECIES_TABLE {
            let s = (addr_of!(species_table) as *const u8).add(i * SP_SIZE);
            if rd::<u8>(s, SP_LOAD) == 1 {
                sprintf!(filename.as_mut_ptr(), c!("%s.tbl"), rd::<*const c_char>(s, SP_NAME));
                let mut p = filename.as_mut_ptr();
                while *p != 0 {
                    *p = tolower(*p as c_int) as c_char;
                    p = p.add(1);
                }
                rs_characterinfo_cb_parse_table(filename.as_ptr()); // the public name: the glue's frame
            }
        }
        let spells = addr_of_mut!(charinfo_cast_spells) as *mut i32;
        let mut i = 0;
        while i < num_char_infos {
            let info = info_at(i);
            let cast = spells.wrapping_offset(charinfo_cast_spells_used as isize);
            wr::<*mut i32>(info, ci::CAST_SPELLS, cast);
            wr::<i16>(info, ci::NUM_CAST_SPELLS, 0);
            let sp: i32 = rd(info_at(i), ci::SPECIES);
            if rs_characterinfo_species_is_hero(sp) != 0 || rs_characterinfo_cb_species_is_boss(sp) {
                i += 1;
                continue;
            }
            let mut m = moves_head(info, MOVE_TYPE_CAST as isize);
            while !m.is_null() {
                let spell = rs_characterinfo_cb_spell_find_by_cast_id(rd(m, mv::ID));
                if spell != -1 {
                    let n: i16 = rd(info, ci::NUM_CAST_SPELLS);
                    let list: *mut i32 = rd(info, ci::CAST_SPELLS);
                    if charinfo_cast_spells_used as usize >= NUM_CAST_SPELLS {
                        count(E_CAST_SPELLS_FULL);
                    }
                    *list.wrapping_offset(n as isize) = spell;
                    wr::<i16>(info, ci::NUM_CAST_SPELLS, n.wrapping_add(1));
                    charinfo_cast_spells_used += 1;
                }
                m = next(m);
            }
            i += 1;
        }
        charinfo_party_loaded = 1;
    }

    // ---- 0x4452f0 characterinfo_parse_table (the body; the frame with its File and TextFile is the glue's) ----------

    /// The parse into a TextFile the caller constructed (and destroys after the Close).
    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_parse_table(tf: *mut u8, filename: *const c_char) -> *mut u8 {
        count(F_PARSE_TABLE);
        if rs_characterinfo_cb_tf_open(tf, filename) != 0 {
            let mut msg = [0 as c_char; 0x100];
            sprintf!(msg.as_mut_ptr(), c!("Couldn't open %s for parsing"), filename);
            error(0x661, msg.as_ptr());
        }
        tf_expect(tf, c!("#Character Info"));
        if num_char_infos as usize >= MAX_CHARACTER_INFO {
            count(E_CHARINFO_FULL);
        }
        let info = info_at(num_char_infos);
        num_char_infos += 1;
        wr::<u32>(info, ci::CHECKSUM, rs_characterinfo_cb_tf_checksum(tf));
        while !tf_accept(tf, c!("#End")) {
            parse_record(tf, info);
        }
        rs_characterinfo_cb_tf_close(tf);
        info
    }


    /// One skill name: the index of the first match in skill_names, MAX_SKILLS if none.
    unsafe fn skill_by_name(buf: *const c_char) -> i32 {
        let mut i = 0;
        while i < MAX_SKILLS {
            if _stricmp(name_at(skill_names.as_ptr(), i as isize), buf) == 0 {
                break;
            }
            i += 1;
        }
        i
    }
    unsafe fn parse_chain_skill(tf: *mut u8, info: *mut u8, key: *const c_char, off: usize) {
        if tf_accept(tf, key) {
            let mut buf = [0 as c_char; 0x40];
            rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x40);
            wr::<u8>(info, off, skill_by_name(buf.as_ptr()) as u8);
        } else {
            wr::<u8>(info, off, SKILL_NONE as u8);
        }
    }
    unsafe fn parse_ability(tf: *mut u8, info: *mut u8, key: *const c_char, ability: usize, arg: usize, chance: usize) {
        if tf_accept(tf, key) {
            let mut buf = [0 as c_char; 0x40];
            rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x40);
            wr::<i16>(info, ability, rs_characterinfo_cb_spell_find_by_name(buf.as_ptr()) as i16);
            let ch = tf_int(tf);
            wr::<i16>(info, arg, 0);
            wr::<f32>(info, chance, percent(ch));
            rs_characterinfo_cb_tf_read_line(tf, buf.as_mut_ptr(), 0x40);
            if !rs_characterinfo_cb_is_blank(buf.as_ptr()) {
                wr::<i16>(info, arg, atoi(buf.as_ptr()) as i16);
            }
        } else {
            wr::<i16>(info, ability, -1);
        }
    }

    const FLAG_LINES: [(&[u8], u32); 15] = [
        (b"+No Shadow\0", CIF_NO_SHADOW),
        (b"+No draw\0", CIF_NO_DRAW),
        (b"+Edged\0", CIF_EDGED),
        (b"+Elongated\0", CIF_ELONGATED),
        (b"+Notrip\0", CIF_NO_TRIP),
        (b"+Nopush\0", CIF_NO_PUSH),
        (b"+Nobackstab\0", CIF_NO_BACKSTAB),
        (b"+Noaimedattack\0", CIF_NO_AIMED_ATTACK),
        (b"+Noblind\0", CIF_NO_BLIND),
        (b"+Nosilence\0", CIF_NO_SILENCE),
        (b"+UseMonsterDamage\0", CIF_USE_MONSTER_DAMAGE),
        (b"+Flying\0", CIF_FLYING),
        (b"+ShortDialogueCamera\0", CIF_SHORT_DIALOGUE_CAMERA),
        (b"+ReallyShortDialogueCamera\0", CIF_REALLY_SHORT_DIALOGUE_CAMERA),
        (b"+TallDialogueCamera\0", CIF_TALL_DIALOGUE_CAMERA),
    ];

    /// One "$Character:" record of the parse loop, into `info`.
    unsafe fn parse_record(tf: *mut u8, info: *mut u8) {
        let pool_q = |tf: *mut u8| rs_characterinfo_cb_pool_add_unique_quoted(tf);
        tf_expect(tf, c!("$Character:"));
        rs_characterinfo_characterinfo_parse_name(tf, info);
        wr::<u32>(info, ci::FLAGS, 0);
        wr::<i32>(info, ci::ANIM_CLASS, 0);
        wr::<*const c_char>(info, ci::PORTRAIT, core::ptr::null());
        if tf_accept(tf, c!("+Portrait Filename:")) {
            wr(info, ci::PORTRAIT, pool_q(tf));
        }
        wr::<*const c_char>(info, ci::TEXTURE_EFFECT, core::ptr::null());
        if tf_accept(tf, c!("+Texture Effect:")) {
            wr(info, ci::TEXTURE_EFFECT, pool_q(tf));
        }
        'flags: loop {
            for (s, f) in FLAG_LINES.iter() {
                if tf_accept(tf, s.as_ptr() as *const c_char) {
                    wr::<u32>(info, ci::FLAGS, rd::<u32>(info, ci::FLAGS) | f);
                    tf_accept(tf, c!(":"));
                    continue 'flags;
                }
            }
            break;
        }
        wr::<*const c_char>(info, ci::VFX, core::ptr::null());
        if tf_accept(tf, c!("+Vfx:")) {
            wr(info, ci::VFX, pool_q(tf));
        }
        tf_expect(tf, c!("$Size:"));
        wr::<i32>(info, ci::SIZE, tf_type(tf, size_names.as_ptr(), 4));
        tf_expect(tf, c!("$Team:"));
        wr::<i32>(info, ci::TEAM, tf_type(tf, team_names.as_ptr(), 4));
        tf_expect(tf, c!("$Max Hit Points:"));
        wr::<i16>(info, ci::MAX_HP, tf_int(tf) as i16);
        tf_expect(tf, c!("$Hit Points:"));
        wr::<i16>(info, ci::HP, tf_int(tf) as i16);
        tf_expect(tf, c!("$Max Ability Points:"));
        wr::<i16>(info, ci::MAX_AP, tf_int(tf) as i16);
        tf_expect(tf, c!("$Ability Points:"));
        wr::<i16>(info, ci::AP, tf_int(tf) as i16);
        tf_expect(tf, c!("$Aggressiveness:"));
        tf_float(tf);
        tf_expect(tf, c!("$Teamwork:"));
        tf_float(tf);
        tf_expect(tf, c!("$Conservation:"));
        tf_float(tf);
        wr::<f32>(info, ci::INTELLIGENCE, 0.5);
        if tf_accept(tf, c!("+Intelligence:")) {
            wr::<f32>(info, ci::INTELLIGENCE, (tf_float(tf) as f64 * 0.01f32 as f64) as f32);
        }
        wr::<i32>(info, ci::XP_GAINED, 0);
        if tf_accept(tf, c!("$Experience Gained:")) {
            wr::<i32>(info, ci::XP_GAINED, tf_int(tf));
        }
        wr::<i32>(info, ci::LEVEL, 1);
        if tf_accept(tf, c!("$Level:")) {
            wr::<i32>(info, ci::LEVEL, tf_int(tf));
        }
        tf_expect(tf, c!("$Attack Radius:"));
        wr::<f32>(info, ci::ATTACK_RADIUS, tf_float(tf));

        wr::<i16>(info, ci::NUM_DEFAULT_WEAPONS, 0);
        wr::<i32>(info, ci::DEFAULT_WEAPONS, -1); // both slots, one dword store
        while tf_accept(tf, c!("$Default Weapon:")) {
            let mut name = [0 as c_char; 0x100];
            rs_characterinfo_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x100);
            let n = rd::<i16>(info, ci::NUM_DEFAULT_WEAPONS) as isize;
            if n >= 2 {
                count(E_DEFAULT_WEAPONS);
            }
            let wslot = (ci::DEFAULT_WEAPONS as isize + n * 2) as usize;
            wr::<i16>(info, wslot, rs_characterinfo_cb_item_type_find(name.as_ptr()) as i16);
            let n = rd::<i16>(info, ci::NUM_DEFAULT_WEAPONS) as isize;
            if rd::<i16>(info, (ci::DEFAULT_WEAPONS as isize + n * 2) as usize) == -1 {
                let mut msg = [0 as c_char; 0x100];
                sprintf!(msg.as_mut_ptr(), c!("Unable to locate default weapon %s for character %s"), name.as_ptr(),
                        rd::<*const c_char>(info, ci::NAME));
                error(0x703, msg.as_ptr());
            }
            let v = if tf_accept(tf, c!("made of")) { tf_type(tf, material_names.as_ptr(), 17) } else { 0 };
            let n = rd::<i16>(info, ci::NUM_DEFAULT_WEAPONS) as isize;
            wr::<i32>(info, (ci::DEFAULT_WEAPON_MATERIALS as isize + n * 4) as usize, v);
            wr::<i16>(info, ci::NUM_DEFAULT_WEAPONS, (n as i16).wrapping_add(1));
        }
        if tf_accept(tf, c!("$Damage:")) {
            wr::<u16>(info, ci::DAMAGE, tf_int(tf) as u16);
        }
        parse_ability(tf, info, c!("+Special ability:"), ci::SPECIAL_ABILITY, ci::SPECIAL_ARG, ci::SPECIAL_CHANCE);
        parse_ability(tf, info, c!("+Reflex ability:"), ci::REFLEX_ABILITY, ci::REFLEX_ARG, ci::REFLEX_CHANCE);
        tf_expect(tf, c!("$Field of view range:"));
        wr::<f32>(info, ci::FOV_RANGE, tf_float(tf));
        tf_expect(tf, c!("$Detection range:"));
        wr::<f32>(info, ci::DETECTION_RANGE, tf_float(tf));
        tf_expect(tf, c!("$Speedup rate:"));
        wr::<f32>(info, ci::SPEEDUP_RATE, tf_float(tf) * 0.5);
        tf_expect(tf, c!("$Slowdown rate:"));
        wr::<f32>(info, ci::SLOWDOWN_RATE, tf_float(tf) * 0.5);
        tf_expect(tf, c!("$Slow turn rate:"));
        wr::<f32>(info, ci::SLOW_TURN_RATE, tf_float(tf));
        tf_expect(tf, c!("$Fast turn rate:"));
        wr::<f32>(info, ci::FAST_TURN_RATE, tf_float(tf));
        tf_expect(tf, c!("$Moving turn rate:"));
        wr::<f32>(info, ci::MOVING_TURN_RATE, tf_float(tf));
        wr::<f32>(info, ci::ICON_HEIGHT, 2.0);
        if tf_accept(tf, c!("$Icon Height:")) {
            wr::<f32>(info, ci::ICON_HEIGHT, tf_float(tf));
        }

        for i in 0..16 {
            wr::<i16>(info, ci::PROP_TAG_BONES + i * 2, -1);
            wr::<*const c_char>(info, ci::PROP_TAGS + i * 8, core::ptr::null());
        }
        wr::<i32>(info, ci::PROP_TAG, 0x11);
        loop {
            let is_default = if tf_accept(tf, c!("$Default Prop Tag:")) {
                true
            } else if !tf_accept(tf, c!("$Prop Tag:")) {
                break;
            } else {
                false
            };
            let tag = tf_type(tf, prop_tag_names.as_ptr(), 0x10);
            tf_accept(tf, c!("is"));
            wr(info, (ci::PROP_TAGS as isize + tag as isize * 8) as usize, pool_q(tf));
            if is_default {
                wr::<i32>(info, ci::PROP_TAG, tag);
            }
        }
        rs_characterinfo_characterinfo_parse_resistances(tf, info);

        core::ptr::write_bytes(info.add(ci::SKILL), 0, 0x54);
        wr::<u8>(info, ci::SKILL + 2, 10); // SKILL_SPEED
        parse_chain_skill(tf, info, c!("$Up Skill:"), ci::UP_SKILL);
        parse_chain_skill(tf, info, c!("$Down Skill:"), ci::DOWN_SKILL);
        parse_chain_skill(tf, info, c!("$Left Skill:"), ci::LEFT_SKILL);
        parse_chain_skill(tf, info, c!("$Right Skill:"), ci::RIGHT_SKILL);
        while tf_accept(tf, c!("$Skill:")) {
            let mut buf = [0 as c_char; 0x40];
            rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x40);
            let n = skill_by_name(buf.as_ptr());
            if n == MAX_SKILLS {
                count(E_UNKNOWN_SKILL);
            }
            wr::<u8>(info, ci::SKILL + n as usize, tf_int(tf) as u8);
        }

        if rs_characterinfo_cb_tf_peek(tf, c!("+Footstep sounds:")) {
            wr::<i16>(info, ci::NUM_FOOTSTEP_SETS, 0);
            while tf_accept(tf, c!("+Footstep sounds:")) {
                let mut buf = [0 as c_char; 0x100];
                let p1 = tf_float(tf);
                let p2 = tf_float(tf);
                let p3 = tf_float(tf);
                for i in 0..5usize {
                    rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100);
                    let set = rd::<i16>(info, ci::NUM_FOOTSTEP_SETS) as isize;
                    let h = rs_characterinfo_cb_snd_get_handle(buf.as_ptr(), p1, p2, p3);
                    wr::<i32>(info, (ci::FOOTSTEP_A as isize + set * 20 + i as isize * 4) as usize, h);
                }
                for i in 0..5usize {
                    rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100);
                    let set = rd::<i16>(info, ci::NUM_FOOTSTEP_SETS) as isize;
                    let h = rs_characterinfo_cb_snd_get_handle(buf.as_ptr(), p1, p2, p3);
                    wr::<i32>(info, (ci::FOOTSTEP_B as isize + set * 20 + i as isize * 4) as usize, h);
                }
                wr::<i16>(info, ci::NUM_FOOTSTEP_SETS, rd::<i16>(info, ci::NUM_FOOTSTEP_SETS).wrapping_add(1));
            }
        } else {
            wr::<i16>(info, ci::NUM_FOOTSTEP_SETS, 1);
            for i in 0..5usize {
                let a = rs_characterinfo_cb_snd_get_handle(default_footstep_sounds_left[i], 5.0, 0.9, 1.0);
                wr::<i32>(info, ci::FOOTSTEP_A + i * 4, a);
                let b = rs_characterinfo_cb_snd_get_handle(default_footstep_sounds_right[i], 5.0, 0.9, 1.0);
                wr::<i32>(info, ci::FOOTSTEP_B + i * 4, b);
            }
        }
        if tf_accept(tf, c!("+Skin:")) {
            wr::<i32>(info, ci::SKIN, tf_type(tf, material_names.as_ptr(), 17));
        } else {
            wr::<i32>(info, ci::SKIN, 1);
        }

        for i in 0..NUM_MOVE_TYPES {
            set_moves_head(info, i as isize, null_mut());
        }
        if tf_accept(tf, c!("+Allowed weapon classes:")) {
            let mut line = [0 as c_char; 0x100];
            rs_characterinfo_cb_tf_read_line(tf, line.as_mut_ptr(), 0x100);
            let mut tok = strtok(line.as_mut_ptr(), c!("\t\""));
            while !tok.is_null() {
                if !rs_characterinfo_cb_is_blank(tok) {
                    let mut i = 0i32;
                    while i < 9 {
                        if _stricmp(tok, name_at(anim_class_names.as_ptr(), i as isize)) == 0 {
                            break;
                        }
                        i += 1;
                    }
                    let mask: u32 = rd(info, ci::ANIM_CLASS_MASK);
                    wr::<u32>(info, ci::ANIM_CLASS_MASK, mask | 1u32.wrapping_shl(i as u32));
                }
                tok = strtok(null_mut(), c!("\t\""));
            }
        } else {
            wr::<u32>(info, ci::ANIM_CLASS_MASK, 0xffffffff);
        }
        {
            let mut path = [0 as c_char; 0x104];
            if tf_accept(tf, c!("+Anim Folder:")) {
                let mut folder = [0 as c_char; 0x104];
                rs_characterinfo_cb_tf_parse_string(tf, folder.as_mut_ptr(), 0x104);
                sprintf!(path.as_mut_ptr(), c!("data%cca%c%s"), b'\\' as c_int, b'\\' as c_int, folder.as_ptr());
            } else {
                sprintf!(path.as_mut_ptr(), c!("data%cca%c%s"), b'\\' as c_int, b'\\' as c_int,
                        rd::<*const c_char>(info, ci::NAME));
            }
            wr::<i32>(info, ci::ANIM_FOLDER, rs_characterinfo_cb_file_add_path(path.as_ptr(), c!(".mvf")));
        }
        let mut sound_folder_buf = [0 as c_char; 0x104];
        let mut sound_folder: *const c_char = core::ptr::null();
        if tf_accept(tf, c!("+Sound Folder:")) {
            rs_characterinfo_cb_tf_parse_string(tf, sound_folder_buf.as_mut_ptr(), 0x104);
            sound_folder = sound_folder_buf.as_ptr();
        }

        while tf_accept(tf, c!("+Move:")) {
            parse_move(tf, info, sound_folder);
        }
        if rs_characterinfo_charinfo_find_move(info, 0xe, 0x8f, false).is_null() {
            wr::<u32>(info, ci::FLAGS, rd::<u32>(info, ci::FLAGS) | CIF_NO_TRIP);
        }
        if rs_characterinfo_charinfo_find_move(info, 9, 0x91, false).is_null() {
            wr::<u32>(info, ci::FLAGS, rd::<u32>(info, ci::FLAGS) | CIF_NO_PUSH);
        }

        wr::<i32>(info, ci::NUM_DROPS, 0);
        while tf_accept(tf, c!("+Drop:")) {
            let mut buf = [0 as c_char; 0x100];
            rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff);
            let chance = tf_int(tf);
            let n: i32 = rd(info, ci::NUM_DROPS);
            if n < 5 {
                wr::<i32>(info, ci::DROP_ITEMS + n as usize * 4, rs_characterinfo_cb_item_type_find(buf.as_ptr()));
                wr::<f32>(info, ci::DROP_CHANCES + n as usize * 4, percent(chance));
                wr::<i32>(info, ci::NUM_DROPS, n + 1);
            }
        }
        wr::<i32>(info, ci::NUM_MP_DROPS, 0);
        while tf_accept(tf, c!("+Multiplayer Drop:")) {
            let mut buf = [0 as c_char; 0x100];
            rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0xff);
            let chance = tf_int(tf);
            let level = tf_int(tf);
            let n: i32 = rd(info, ci::NUM_MP_DROPS);
            if n < 0x11 {
                wr::<i32>(info, ci::MP_DROP_ITEMS + n as usize * 4, rs_characterinfo_cb_item_type_find(buf.as_ptr()));
                wr::<f32>(info, ci::MP_DROP_CHANCES + n as usize * 4, percent(chance));
                wr::<i32>(info, ci::MP_DROP_LEVELS + n as usize * 4, level);
                wr::<i32>(info, ci::NUM_MP_DROPS, n + 1);
            }
        }
        if tf_accept(tf, c!("+Alert:")) {
            rs_characterinfo_sound_ref_parse(tf, info, info.add(ci::ALERT_SOUND), sound_folder);
        }
        if tf_accept(tf, c!("+CharacterLightPos:")) {
            wr::<u8>(info, ci::HAS_LIGHT, 1);
            wr(info, ci::LIGHT_POS, pool_q(tf));
            tf_expect(tf, c!("+LightColor:"));
            rs_characterinfo_cb_tf_parse_float_list(tf, info.add(ci::LIGHT_COLOR) as *mut f32, 3);
            tf_expect(tf, c!("+LightAtten:"));
            wr::<f32>(info, ci::LIGHT_ATTEN, tf_float(tf));
        }
        let alt_tex = rs_characterinfo_cb_alt_textures_find(rd(info, ci::NAME), info.add(ci::ALT_INDEX) as *mut c_int);
        wr(info, ci::ALT_TEXTURES, alt_tex);
        wr::<*mut u8>(info, ci::ALT_PARENT, null_mut());
        while tf_accept(tf, c!("+Alternate character:")) {
            if num_char_infos as usize == MAX_CHARACTER_INFO {
                error(0x923, c!("Character_info array is full.  Need to increase MAX_CHARACTER_INFO."));
            }
            if num_char_infos as usize > MAX_CHARACTER_INFO {
                count(E_CHARINFO_FULL);
            }
            let alt = info_at(num_char_infos);
            num_char_infos += 1;
            copy_nonoverlapping(info as *const u8, alt, CI_SIZE);
            rs_characterinfo_characterinfo_parse_name(tf, alt);
            rs_characterinfo_characterinfo_parse_resistances(tf, alt);
            wr::<i32>(alt, ci::ALT_INDEX, 1);
            let e = rs_characterinfo_cb_alt_textures_find_entry(rd(info, ci::NAME), rd(alt, ci::NAME));
            wr(alt, ci::ALT_TEXTURES, e);
            wr::<*mut u8>(alt, ci::ALT_PARENT, info);
        }
    }

    /// One "+Move:" entry of a record.
    unsafe fn parse_move(tf: *mut u8, info: *mut u8, sound_folder: *const c_char) {
        let pool_q = |tf: *mut u8| rs_characterinfo_cb_pool_add_unique_quoted(tf);
        let mut buf = [0 as c_char; 0x100];
        let m = rs_characterinfo_characterinfo_add_move();
        let ty = tf_type(tf, move_type_names.as_ptr(), NUM_MOVE_TYPES as c_int);
        wr::<*mut u8>(m, mv::NEXT, moves_head(info, ty as isize));
        wr::<i32>(m, mv::CATEGORY, ty);
        set_moves_head(info, ty as isize, m);
        tf_expect(tf, c!("$Animation:"));
        rs_characterinfo_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100);
        wr(m, mv::ANIM_FILE, rs_characterinfo_cb_pool_add_unique(buf.as_ptr()));
        tf_accept(tf, c!("+Turning"));
        if tf_accept(tf, c!("+Animation class:")) {
            loop {
                let k = tf_type(tf, anim_class_names.as_ptr(), 9);
                wr::<i32>(m, mv::ANIM_CLASS, rd::<i32>(m, mv::ANIM_CLASS) | 1i32.wrapping_shl(k as u32));
                if rs_characterinfo_cb_tf_peek(tf, c!("$Action:")) {
                    break;
                }
            }
        } else {
            wr::<i32>(m, mv::ANIM_CLASS, 1);
        }
        tf_expect(tf, c!("$Action:"));
        wr(m, mv::ACTION, pool_q(tf));
        wr::<i32>(m, mv::ANIM, -1);
        rs_characterinfo_sound_ref_parse(tf, info, m.add(mv::SOUND), sound_folder);
        wr::<*const c_char>(m, mv::EFFECT, core::ptr::null());
        if tf_accept(tf, c!("$Effect:")) {
            wr(m, mv::EFFECT, pool_q(tf));
        }
        wr::<i32>(m, mv::ID, 0);
        wr::<i32>(m, mv::VARIANT, 0);
        loop {
            if tf_accept(tf, c!("$Location:")) {
                wr::<i32>(m, mv::VARIANT, tf_type(tf, location_names.as_ptr(), 4));
            } else if tf_accept(tf, c!("$Variation:")) {
                wr::<i32>(m, mv::ID, tf_type(tf, variation_names.as_ptr(), 0xc2));
            } else {
                break;
            }
        }
        wr::<*const c_char>(m, mv::HIT_TAG, core::ptr::null());
        if tf_accept(tf, c!("$Contact tag:")) {
            wr(m, mv::HIT_TAG, pool_q(tf));
            if !tf_accept(tf, c!("on primary prop")) {
                tf_accept(tf, c!("on secondary prop"));
            }
        }
        for i in 0..3 {
            wr::<i32>(m, mv::TRIGGERS + i * 8, 0);
        }
        if tf_accept(tf, c!("$Trigger:")) {
            let mut n = 0usize;
            loop {
                if n >= 3 {
                    count(E_TRIGGERS);
                }
                let id = tf_type(tf, anim_event_names.as_ptr(), 0xe);
                wr::<i32>(m, mv::TRIGGERS + n * 8, id);
                // 0x3d088888 (0.03333333f, one ulp below 1 / 30): the product in double, rounded at the store.
                wr::<f32>(m, mv::TRIGGERS + n * 8 + 4, (tf_float(tf) as f64 * 0.03333333f32 as f64) as f32);
                n += 1;
                if !tf_accept(tf, c!("$Trigger:")) {
                    break;
                }
            }
        }
        if !rs_characterinfo_cb_species_is_boss(rd(info, ci::SPECIES)) {
            let mut i = 0;
            while i < num_hurt_variation_names {
                let id: i32 = rd(m, mv::ID);
                if _stricmp(name_at(variation_names.as_ptr(), id as isize), name_at(hurt_variation_names.as_ptr(), i as isize)) == 0 {
                    let cat: i32 = rd(m, mv::CATEGORY);
                    set_moves_head(info, cat as isize, next(m));
                    rs_characterinfo_move_info_free(m);
                }
                i += 1;
            }
        }
    }

    // ---- 0x446740 .. 0x446930: the move pool and the parse helpers ---------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_add_move() -> *mut u8 {
        count(F_ADD_MOVE);
        if move_info_free_list.is_null() {
            error(0x57e, c!("Move_info array is full.  Need to increase MAX_TOTAL_MOVES."));
        }
        let m = move_info_free_list;
        move_info_free_list = next(m);
        m
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_move_info_free(m: *mut u8) {
        count(F_MOVE_INFO_FREE);
        wr::<*mut u8>(m, mv::NEXT, move_info_free_list);
        move_info_free_list = m;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_sound_ref_parse(tf: *mut u8, info: *mut u8, r: *mut u8, folder: *const c_char) {
        count(F_SOUND_REF_PARSE);
        let mut name = [0 as c_char; 0x80];
        let mut path = [0 as c_char; 0x100];
        wr::<*const c_char>(r, SR_NAME, core::ptr::null());
        wr::<i32>(r, SR_HANDLE, -1);
        if !tf_accept(tf, c!("$Sound:")) {
            return;
        }
        rs_characterinfo_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x80);
        if strchr(name.as_ptr(), b'\\' as c_int).is_null() {
            let base = if folder.is_null() { rd::<*const c_char>(info, ci::NAME) } else { folder };
            sprintf!(path.as_mut_ptr(), c!("%s%c%s"), base, b'\\' as c_int, name.as_ptr());
            wr(r, SR_NAME, rs_characterinfo_cb_pool_add_unique(path.as_ptr()));
        } else {
            wr(r, SR_NAME, rs_characterinfo_cb_pool_add_unique(name.as_ptr()));
        }
        wr::<u8>(r, SR_PARAMS, cvtt(tf_float(tf) as f64 * 255.0) as u8);
        wr::<u8>(r, SR_PARAMS + 1, cvtt(tf_float(tf) as f64) as u8);
        wr::<u8>(r, SR_PARAMS + 2, cvtt(tf_float(tf) as f64) as u8);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_parse_name(tf: *mut u8, info: *mut u8) {
        count(F_PARSE_NAME);
        let name = rs_characterinfo_cb_pool_add_unique_quoted(tf);
        wr(info, ci::NAME, name);
        let mut i = 0;
        while i < NUM_SPECIES_TABLE {
            let s = (addr_of!(species_table) as *const u8).add(i * SP_SIZE);
            if _stricmp(rd(info, ci::NAME), rd(s, SP_NAME)) == 0 {
                wr::<i32>(info, ci::SPECIES, rd(s, SP_SPECIES));
                break;
            }
            i += 1;
        }
        if i == NUM_SPECIES_TABLE {
            let mut msg = [0 as c_char; 0x100];
            sprintf!(msg.as_mut_ptr(),
                    c!("Character type %s doesn't have a species type. Please add one to CharacterInfo.cpp.\n"),
                    rd::<*const c_char>(info, ci::NAME));
            error(0x60b, msg.as_ptr());
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_parse_resistances(tf: *mut u8, info: *mut u8) {
        count(F_PARSE_RESISTANCES);
        for i in 0..7 {
            wr::<i32>(info, ci::RESISTANCE + i * 4, 2);
        }
        if !tf_accept(tf, c!("+Resistances:")) {
            return;
        }
        while !rs_characterinfo_cb_tf_peek(tf, c!("#Resistances End")) {
            let ty = tf_type(tf, damage_type_names.as_ptr(), 7);
            let lv = tf_type(tf, resistance_level_type_names.as_ptr(), 6);
            wr::<i32>(info, (ci::RESISTANCE as isize + ty as isize * 4) as usize, lv);
        }
        tf_expect(tf, c!("#Resistances End"));
    }

    // ---- 0x4469c0 living_entity_setup_head ----------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_living_entity_setup_head(info: *mut u8, inst: *mut u8) {
        count(F_SETUP_HEAD);
        let ca: *mut u8 = rd(inst, INST_CHARACTER);
        if rd::<u32>(info, ci::FLAGS) & CIF_HEAD_SET_UP != 0 {
            return;
        }
        for i in 0..16usize {
            let tag: *const c_char = rd(info, ci::PROP_TAGS + i * 8);
            if rd::<i16>(info, ci::PROP_TAG_BONES + i * 2) == -1 && !tag.is_null() {
                wr::<i16>(info, ci::PROP_TAG_BONES + i * 2, rs_characterinfo_cb_ca_find_mesh_tag(ca, tag) as i16);
            }
        }
        wr::<i16>(info, ci::NUM_TARGET_POINTS, 0);
        for i in 0..8usize {
            let tag = rs_characterinfo_cb_ca_find_mesh_tag(ca, attack_point_names[i]);
            if tag != -1 {
                let n: i16 = rd(info, ci::NUM_TARGET_POINTS);
                wr::<i16>(info, (ci::TARGET_POINTS as isize + n as isize * 2) as usize, tag as i16);
                wr::<i16>(info, ci::NUM_TARGET_POINTS, n.wrapping_add(1));
            }
        }
        if rd::<u32>(info, ci::FLAGS) & CIF_ELONGATED != 0 {
            wr::<f32>(info, ci::HEAD_HEIGHT, 0.0);
            let tag = rs_characterinfo_cb_ca_find_mesh_tag(ca, c!("$head"));
            wr::<i32>(info, ci::HEAD_BONE, tag);
            if tag != -1 {
                // The bone's world position for an instance at the origin with the identity orientation; its length
                // (vector3::len) + 0.1f, in double, rounded at the store.
                let len = rs_characterinfo_cb_head_height(inst, tag);
                wr::<f32>(info, ci::HEAD_HEIGHT, (len as f64 + 0.1f32 as f64) as f32);
            }
        }
        wr::<u32>(info, ci::FLAGS, rd::<u32>(info, ci::FLAGS) | CIF_HEAD_SET_UP);
    }

    // ---- 0x446b80 .. 0x446e20: lookups -------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_find_by_name(name: *const c_char) -> c_int {
        count(F_FIND_BY_NAME);
        let mut i = 0;
        while i < num_char_infos {
            if _stricmp(name, rd(info_at(i), ci::NAME)) == 0 {
                return i;
            }
            i += 1;
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_find_by_species(species: c_int) -> c_int {
        count(F_FIND_BY_SPECIES);
        let mut i = 0;
        while i < num_char_infos {
            if species == rd::<i32>(info_at(i), ci::SPECIES) {
                return i;
            }
            i += 1;
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_summon_find_charinfo(spell: c_int) -> c_int {
        count(F_SUMMON_FIND_CHARINFO);
        for i in 0..MAX_SKILLS {
            let s = skill_at(i);
            if rd::<u32>(s, SK_FLAGS) & 4 != 0 && rd::<i32>(s, SK_SPELL) == spell {
                return rs_characterinfo_charinfo_find_by_name(rs_characterinfo_summon_skill_creature_name(i));
            }
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_summon_skill_creature_name(skill: c_int) -> *const c_char {
        count(F_SUMMON_CREATURE_NAME);
        if (0x24..=0x33).contains(&skill) {
            return summon_creature_names[(skill - 0x24) as usize];
        }
        c!("")
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_find_move_any(info: *mut u8, anim: c_int, _loaded_only: bool) -> *mut u8 {
        count(F_FIND_MOVE_ANY);
        for i in 0..NUM_MOVE_TYPES {
            let mut m = moves_head(info, i as isize);
            while !m.is_null() {
                let cat: i32 = rd(m, mv::CATEGORY);
                if !((cat == 2 || cat == 4) && rd::<i32>(m, mv::VARIANT) == 1) && rd::<i32>(m, mv::ANIM) == anim {
                    return m;
                }
                m = next(m);
            }
        }
        null_mut()
    }

    unsafe fn find_move_by(info: *mut u8, category: c_int, field: usize, value: c_int, loaded_only: bool) -> *mut u8 {
        let mut m = moves_head(info, category as isize);
        while !m.is_null() {
            if rd::<i32>(m, field) == value {
                if rs_characterinfo_species_is_hero(rd(info, ci::SPECIES)) == 0 {
                    return m;
                }
                if rd::<i32>(m, mv::ANIM) != -1 && (rd::<i32>(m, mv::ANIM_CLASS) & rd::<i32>(info, ci::ANIM_CLASS)) != 0 {
                    return m;
                }
                if !loaded_only {
                    return m;
                }
            }
            m = next(m);
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_find_move(info: *mut u8, category: c_int, id: c_int, loaded_only: bool) -> *mut u8 {
        count(F_FIND_MOVE);
        find_move_by(info, category, mv::ID, id, loaded_only)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_find_move_alt(info: *mut u8, category: c_int, variant: c_int,
                                                                     loaded_only: bool) -> *mut u8 {
        count(F_FIND_MOVE_ALT);
        find_move_by(info, category, mv::VARIANT, variant, loaded_only)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_collect_moves(out: *mut *mut u8, _max: c_int, info: *mut u8,
                                                                     category: c_int, exclude: c_int, anim_class: c_int) -> c_int {
        count(F_COLLECT_MOVES);
        let mask: u32 = if (game_flags & 2) != 0 && !rs_characterinfo_multi_charinfo_slot(info).is_null() {
            1u32.wrapping_shl(anim_class as u32)
        } else {
            rd(info, ci::ANIM_CLASS)
        };
        let mut o = out;
        let mut n = 0;
        let mut m = moves_head(info, category as isize);
        while !m.is_null() {
            let id: i32 = rd(m, mv::ID);
            if id != exclude && (1..=5).contains(&id) && (rd::<u32>(m, mv::ANIM_CLASS) & mask) != 0 {
                *o = m;
                o = o.wrapping_add(1);
                n += 1;
            }
            m = next(m);
        }
        n
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_multi_charinfo_slot(info: *mut u8) -> *mut u8 {
        count(F_MULTI_SLOT);
        for i in 0..NUM_MULTI_SLOTS {
            if slot_at(i).add(SLOT_INFO) == info {
                return slot_at(i);
            }
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_move_get_trigger_time(m: *mut u8, trigger: c_int) -> f32 {
        count(F_TRIGGER_TIME);
        if m.is_null() {
            return 0.0;
        }
        for i in 0..3 {
            if rd::<i32>(m, mv::TRIGGERS + i * 8) == trigger {
                return rd::<f32>(m, mv::TRIGGERS + i * 8 + 4);
            }
        }
        error(0xd61, c!("Trigger not found."));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_skill_is_summon(skill: c_int) -> bool {
        count(F_SKILL_IS_SUMMON);
        (rd::<u32>(skill_at(skill), SK_FLAGS) >> 2) & 1 != 0
    }

    // ---- 0x446e90 character_can_use_summon ----------------------------------------------------------------------

    /// The FIXED_BUILD K100 RingSixtyThousand form (`>= 60000`; the original's `> 60000`).
    #[inline(always)]
    fn ring_xp_reached(xp: c_int) -> bool {
        xp >= 60000
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_character_can_use_summon(skill: c_int, c: *mut u8) -> bool {
        count(F_CAN_USE_SUMMON);
        if All_summons != 0 {
            return true;
        }
        if (game_flags & 2) != 0 {
            if rd::<i32>(rd::<*mut u8>(c, CH_INFO), ci::SPECIES) != 0 {
                return false;
            }
            let level = rd::<i16>(c, CH_LEVEL) as i32;
            let need = match skill {
                0x28 => 1,
                0x2b => 4,
                0x27 => 8,
                0x25 => 12,
                0x24 => 16,
                0x2f => 20,
                0x2a => 24,
                0x2d => 28,
                0x26 => 32,
                0x29 => 36,
                0x2c => 40,
                0x2e => 44,
                _ => return false,
            };
            return level >= need;
        }
        let is = |n: *const c_char| _stricmp(rs_characterinfo_summon_skill_creature_name(skill), n) == 0;
        if level_filename_is(c!("templeint2")) {
            if is(c!("Blackfire Elemental")) || is(c!("Poison Elemental")) || is(c!("Blade of Urath")) || is(c!("Blood Elemental")) {
                return false;
            }
        }
        let has = |n: *const c_char| rs_characterinfo_cb_party_count_item(n) != 0;
        let flag = |l: c_int, n: *const c_char| rs_characterinfo_cb_savegame_get_flag(l, n) != 0;
        let ring_xp = |ring: *const c_char, var: *const c_char| has(ring) && ring_xp_reached(rs_characterinfo_cb_savegame_get_int(4, var));
        if is(c!("Blackfire Elemental")) {
            if has(c!("Ring of Darkness")) {
                return true;
            }
        } else if is(c!("Mist Elemental")) {
            if has(c!("Ring of Light")) {
                return true;
            }
        } else if is(c!("Red Minotaur")) {
            if has(c!("Ring of Fire")) {
                return true;
            }
        } else if is(c!("Golem")) {
            if has(c!("Ring of Stone")) {
                return true;
            }
        } else if is(c!("Blue Imp")) {
            if flag(0x10, c!("got_ring_of_water")) || has(c!("Ring of Water")) {
                return true;
            }
        } else if is(c!("Poison Elemental")) {
            if flag(0x14, c!("got_ring_of_forest")) || has(c!("Ring of Forest")) {
                return true;
            }
        } else if is(c!("Jade Golem")) {
            if flag(0x22, c!("got_ring_of_jade")) || has(c!("Ring of Jade")) {
                return true;
            }
        } else if is(c!("Celestial Samurai")) {
            if flag(0x1c, c!("got_ring_of_wind")) || has(c!("Ring of Four Winds")) {
                return true;
            }
        } else if is(c!("Spirit of Laharah")) {
            if flag(0x22, c!("got_laharah_spirit")) {
                return true;
            }
        } else if is(c!("Wraith")) {
            if ring_xp(c!("Ring of Light"), c!("light_ring_xp")) {
                return true;
            }
        } else if is(c!("Blood Elemental")) {
            if ring_xp(c!("Ring of Fire"), c!("fire_ring_xp")) {
                return true;
            }
        } else if is(c!("Blade of Urath")) {
            if ring_xp(c!("Ring of Stone"), c!("stone_ring_xp")) {
                return true;
            }
        } else if is(c!("Water Dragon")) {
            if ring_xp(c!("Ring of Water"), c!("water_ring_xp")) {
                return true;
            }
        } else if is(c!("Four Winds Dragon")) {
            if ring_xp(c!("Ring of Four Winds"), c!("wind_ring_xp")) {
                return true;
            }
        } else if is(c!("Forest Dragon")) {
            if ring_xp(c!("Ring of Forest"), c!("forest_ring_xp")) {
                return true;
            }
        } else if is(c!("Jade Dragon")) {
            if ring_xp(c!("Ring of Jade"), c!("jade_ring_xp")) {
                return true;
            }
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_skill_has_flag8(skill: c_int) -> bool {
        count(F_SKILL_HAS_FLAG8);
        (rd::<u32>(skill_at(skill), SK_FLAGS) >> 3) & 1 != 0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_skill_is_combat_special(skill: c_int) -> bool {
        count(F_COMBAT_SPECIAL);
        maths::skill_is_combat_special(skill)
    }

    // ---- 0x447780 .. 0x447850: one move's anim, the town remap ----------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_load_move_anim(info: *mut u8, ca: *mut u8, m: *mut u8, load_sounds: bool,
                                                                      anim_folder: c_int, full_set: bool) {
        count(F_LOAD_MOVE_ANIM);
        if rs_characterinfo_move_skip_on_level(info, m, full_set) != 0 {
            return;
        }
        let state = rd::<i32>(m, mv::CATEGORY) == MOVE_TYPE_STATE as i32;
        let anim = rs_characterinfo_cb_ca_add_skeleton(ca, rd(m, mv::ANIM_FILE), rd(m, mv::ACTION), state, anim_folder);
        wr::<i32>(m, mv::ANIM, anim);
        let id: i32 = rd(m, mv::ID);
        if load_sounds && id != 0x92 && id != 0x93 && id != 0x94 && id != 0x95 {
            rs_characterinfo_cb_sound_ref_load(m.add(mv::SOUND));
        }
        if rd::<i32>(m, mv::CATEGORY) == MOVE_TYPE_STATE as i32 {
            for i in 0..3 {
                let t: i32 = rd(m, mv::TRIGGERS + i * 8);
                if t != 0 {
                    // time * 30.000002f (0x5818f4): in double, rounded at the argument.
                    let frame = (rd::<f32>(m, mv::TRIGGERS + i * 8 + 4) as f64 * 30.000002f32 as f64) as f32;
                    rs_characterinfo_cb_ca_add_skeleton_trigger(ca, rd(m, mv::ANIM), name_at(anim_event_names.as_ptr(), t as isize), frame);
                }
            }
        }
    }

    unsafe fn copy_sound(dst: *mut u8, src: *mut u8) {
        // a struct copy; `src` can be the move itself (a list-4 source with id 0x81 / 0x82), so a memmove
        core::ptr::copy(src.add(mv::SOUND) as *const u8, dst.add(mv::SOUND), SR_SIZE);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_remap_town_moves(info: *mut u8, full_set: bool) {
        count(F_REMAP_TOWN_MOVES);
        if level_is_town != 0 || (level_filename_is(c!("templeint")) && !full_set) {
            let src = rs_characterinfo_charinfo_find_move(info, 8, 1, true);
            if src.is_null() {
                return;
            }
            for list in [0isize, 1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 13, 9] {
                let mut m = moves_head(info, list);
                while !m.is_null() {
                    wr::<i32>(m, mv::ANIM, rd(src, mv::ANIM));
                    m = next(m);
                }
            }
            let mut m = moves_head(info, MOVE_TYPE_STATE as isize);
            let src = rs_characterinfo_charinfo_find_move(info, MOVE_TYPE_STATE as c_int, 0x92, true);
            while !m.is_null() {
                let id: i32 = rd(m, mv::ID);
                if matches!(id, 0x6f | 0x95 | 0xa0 | 0x27 | 0x28 | 0xa1 | 0xa2) {
                    wr::<i32>(m, mv::ANIM, rd(src, mv::ANIM)); // src not checked for NULL, as the C++
                }
                m = next(m);
            }
            return;
        }
        let src = rs_characterinfo_charinfo_find_move_alt(info, 4, 3, true);
        let src2 = rs_characterinfo_charinfo_find_move_alt(info, 2, 2, true);
        if !src.is_null() {
            let mut m = moves_head(info, 4);
            while !m.is_null() {
                let v: i32 = rd(m, mv::VARIANT);
                let id: i32 = rd(m, mv::ID);
                if (v == 1 || v == 2 || id == 0x81 || id == 0x82) && (rd::<i32>(m, mv::ANIM_CLASS) & rd::<i32>(info, ci::ANIM_CLASS)) != 0 {
                    wr::<i32>(m, mv::ANIM, rd(src, mv::ANIM));
                    copy_sound(m, src);
                }
                m = next(m);
            }
            let mut m = moves_head(info, 5);
            while !m.is_null() {
                wr::<i32>(m, mv::ANIM, rd(src, mv::ANIM));
                copy_sound(m, src);
                m = next(m);
            }
        }
        if !src2.is_null() {
            let mut m = moves_head(info, 2);
            while !m.is_null() {
                let v: i32 = rd(m, mv::VARIANT);
                if (v == 1 || v == 3) && (rd::<i32>(m, mv::ANIM_CLASS) & rd::<i32>(info, ci::ANIM_CLASS)) != 0 {
                    wr::<i32>(m, mv::ANIM, rd(src2, mv::ANIM));
                    copy_sound(m, src2);
                }
                m = next(m);
            }
        }
    }

    // ---- 0x447e80 .. 0x447f20 --------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_str_hash_nocase_rol6(s: *const c_char) -> u32 {
        count(F_STR_HASH);
        if s.is_null() {
            return 0xffffffff;
        }
        let mut h: u32 = 0;
        let mut p = s;
        while *p != 0 {
            h = h.rotate_left(6) ^ (tolower(*p as c_int) as u32); // *p sign-extended, as movsbl
            p = p.add(1);
        }
        h
    }

    unsafe fn mark_anims(info: *mut u8, value: i32) {
        let mut i = 0;
        while i < num_char_infos {
            if rd::<*mut u8>(info_at(i), ci::ALT_PARENT) == info {
                wr::<i32>(info_at(i), ci::ANIM_CLASS, value);
            }
            i += 1;
        }
        if (game_flags & 2) != 0 {
            for i in 0..NUM_MULTI_SLOTS {
                let si = slot_at(i).add(SLOT_INFO);
                if rd::<i32>(si, ci::SPECIES) == rd::<i32>(info, ci::SPECIES) {
                    wr::<i32>(si, ci::ANIM_CLASS, value);
                }
            }
        }
        wr::<i32>(info, ci::ANIM_CLASS, value);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_mark_anims_loaded(info: *mut u8) {
        count(F_MARK_LOADED);
        mark_anims(info, -1);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_character_reinit_anims(c: *mut u8, anim_class: c_int) {
        count(F_REINIT_ANIMS);
        // instance->reset_anims(true), fill_locomotion_anims(), instance->clear_state_anims(), clear_action_anims()
        rs_characterinfo_cb_reinit_instance(c);
        wr::<i32>(c, CH_CUR_ANIM, -1);
        let tag = match anim_class {
            0 => 10,
            1 => 2,
            2 => 4,
            3 => 3,
            4 => 5,
            5 => 6,
            6 => 7,
            7 => 8,
            8 => 9,
            _ => return,
        };
        wr::<i32>(c, CH_DEFAULT_PROP_TAG, tag);
    }

    // ---- 0x4484a0 .. 0x4487f0 --------------------------------------------------------------------------------------

    unsafe fn find_ca(info: *mut u8) -> *mut u8 {
        let parent: *mut u8 = rd(info, ci::ALT_PARENT);
        if parent.is_null() {
            rs_characterinfo_cb_ca_find_character(rd(info, ci::NAME))
        } else {
            rs_characterinfo_cb_ca_find_character(rd(parent, ci::NAME))
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_free_moves(info: *mut u8) {
        count(F_FREE_MOVES);
        let mut m = moves_head(info, MOVE_TYPE_SCRIPT as isize);
        while !m.is_null() {
            let n = next(m);
            rs_characterinfo_move_info_free(m);
            m = n;
        }
        set_moves_head(info, MOVE_TYPE_SCRIPT as isize, null_mut());
        if (game_flags & 0x80) == 0 {
            let ca = find_ca(info);
            if !ca.is_null() {
                rs_characterinfo_cb_ca_unlock_skeleton_count(ca);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_mark_anims_unloaded(info: *mut u8) {
        count(F_MARK_UNLOADED);
        mark_anims(info, 0);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_unload_anims(info: *mut u8) {
        count(F_UNLOAD_ANIMS);
        let ca = find_ca(info);
        if !ca.is_null() && rd::<i32>(ca, CA_NUM_ANIMS) > 0 {
            rs_characterinfo_cb_ca_free_skeletons(ca);
        }
        for i in 0..NUM_MOVE_TYPES {
            let mut m = moves_head(info, i as isize);
            while !m.is_null() {
                wr::<i32>(m, mv::ANIM, -1);
                wr::<i32>(m, mv::SOUND + SR_HANDLE, -1);
                m = next(m);
            }
        }
        let parent: *mut u8 = rd(info, ci::ALT_PARENT);
        if !parent.is_null() {
            rs_characterinfo_charinfo_mark_anims_unloaded(parent);
        } else {
            rs_characterinfo_charinfo_mark_anims_unloaded(info);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_page_in_sounds(info: *mut u8) {
        count(F_PAGE_IN_SOUNDS);
        let mut set: i32 = 0;
        while set < rd::<i16>(info, ci::NUM_FOOTSTEP_SETS) as i32 {
            for i in 0..5usize {
                let a: i32 = rd(info, (ci::FOOTSTEP_A as isize + set as isize * 20 + i as isize * 4) as usize);
                if a >= 0 {
                    rs_characterinfo_cb_snd_load(a);
                }
                let b: i32 = rd(info, (ci::FOOTSTEP_B as isize + set as isize * 20 + i as isize * 4) as usize);
                if b >= 0 {
                    rs_characterinfo_cb_snd_load(b);
                }
            }
            set += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_offense_point_name(i: c_int) -> *const c_char {
        count(F_OFFENSE_POINT_NAME);
        *offense_point_names.as_ptr().wrapping_offset(i as isize)
    }

    // ---- 0x448c10 .. 0x448f20 --------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_level_unload(reset_player_pool: bool) {
        count(F_LEVEL_UNLOAD);
        rs_characterinfo_cb_character_release_all();
        let mut i = 0;
        while i < num_char_infos {
            wr::<i32>(info_at(i), ci::ANIM_CLASS, 0);
            i += 1;
        }
        if (game_flags & 2) != 0 {
            for i in 0..NUM_MULTI_SLOTS {
                wr::<i32>(slot_at(i).add(SLOT_INFO), ci::ANIM_CLASS, 0);
            }
        }
        if reset_player_pool {
            let p = &rs_characterinfo_party_pools[8]; // player_instance_mempool, "Player instance"
            rs_characterinfo_cb_mempool_copy(p.pool, p.buffer, p.size, p.name);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_resistance_level_damage_mult(level: c_int) -> f32 {
        count(F_RESIST_MULT);
        maths::resistance_level_damage_mult(level)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_summon_skill_from_creature_name(name: *const c_char) -> c_int {
        count(F_SKILL_FROM_CREATURE);
        for i in 0..MAX_SKILLS {
            if rd::<u32>(skill_at(i), SK_FLAGS) & 4 != 0 && _stricmp(name, rs_characterinfo_summon_skill_creature_name(i)) == 0 {
                return i;
            }
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_skill_find_by_display_name(name: *const c_char) -> c_int {
        count(F_SKILL_BY_DISPLAY_NAME);
        for i in 0..MAX_SKILLS {
            let s = skill_at(i);
            if rd::<u32>(s, SK_FLAGS) & 4 != 0
                && _stricmp(name, rs_characterinfo_cb_localize_or_invalid(rd(s, SK_DISPLAY_NAME))) == 0
            {
                return i;
            }
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_find_anim(info: *mut u8, name: *const c_char) -> c_int {
        count(F_FIND_ANIM);
        let mut m = moves_head(info, MOVE_TYPE_STATE as isize);
        while !m.is_null() {
            if _stricmp(rd(m, mv::ACTION), name) == 0 && (rd::<i32>(info, ci::ANIM_CLASS) & rd::<i32>(m, mv::ANIM_CLASS)) != 0 {
                return rd(m, mv::ANIM);
            }
            m = next(m);
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_select_mempool(species: c_int, summon: c_int) -> *mut u8 {
        count(F_SELECT_MEMPOOL);
        if (0..=3).contains(&species) {
            return addr_of_mut!(player_instance_mempool);
        }
        if summon != 0 {
            wr::<u32>(addr_of_mut!(summon_mempool), MP_OFFSET, 0);
            return addr_of_mut!(summon_mempool);
        }
        addr_of_mut!(level_mempool)
    }

    // ---- 0x449200 .. 0x449b80: chain attacks, the multiplayer slots ----------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_config_set(species: c_int, slot: c_int, skill: c_int) {
        count(F_CHAIN_CONFIG_SET);
        let mut name = [0 as c_char; 0x14];
        sprintf!(name.as_mut_ptr(), c!("chainconfig%d%d"), species, slot);
        rs_characterinfo_cb_savegame_set_int(4, name.as_ptr(), skill);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_config_get(species: c_int, slot: c_int) -> c_int {
        count(F_CHAIN_CONFIG_GET);
        let mut name = [0 as c_char; 0x14];
        sprintf!(name.as_mut_ptr(), c!("chainconfig%d%d"), species, slot);
        let mut skill = rs_characterinfo_cb_savegame_get_int(4, name.as_ptr());
        if skill == 0 {
            rs_characterinfo_chain_config_reset_defaults();
            skill = rs_characterinfo_cb_savegame_get_int(4, name.as_ptr());
        }
        skill
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_points_set(species: c_int, slot: c_int, points: c_int) {
        count(F_CHAIN_POINTS_SET);
        let mut name = [0 as c_char; 0x14];
        sprintf!(name.as_mut_ptr(), c!("chainpts%d%d"), species, slot);
        rs_characterinfo_cb_savegame_set_int(4, name.as_ptr(), points);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_points_get(species: c_int, slot: c_int) -> c_int {
        count(F_CHAIN_POINTS_GET);
        let mut name = [0 as c_char; 0x14];
        sprintf!(name.as_mut_ptr(), c!("chainpts%d%d"), species, slot);
        rs_characterinfo_cb_savegame_get_int(4, name.as_ptr())
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_config_reset_defaults() {
        count(F_CHAIN_RESET_DEFAULTS);
        for species in 0..4 {
            for (slot, off) in [(0, ci::UP_SKILL), (1, ci::DOWN_SKILL), (2, ci::LEFT_SKILL), (3, ci::RIGHT_SKILL)] {
                let i = rs_characterinfo_charinfo_find_by_species(species);
                if i < 0 {
                    count(E_NO_HERO_RECORD);
                }
                rs_characterinfo_chain_config_set(species, slot, rd::<u8>(info_at(i), off) as c_int);
            }
            for slot in 0..4 {
                rs_characterinfo_chain_points_set(species, slot, 0);
            }
        }
    }

    #[inline(always)]
    unsafe fn player_species(p: *mut u8) -> i32 {
        rd(info_at(rd(p, PL_CHAR_INFO)), ci::SPECIES)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_character_set_chain_skill(p: *mut u8, slot: c_int, skill: c_int) {
        count(F_SET_CHAIN_SKILL);
        let species = player_species(p);
        if species >= 4 {
            return;
        }
        for i in 0..4 {
            if rs_characterinfo_chain_config_get(species, i) == skill {
                rs_characterinfo_chain_config_set(species, i, SKILL_NONE);
            }
        }
        rs_characterinfo_chain_config_set(species, slot, skill);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_character_get_chain_skill(p: *mut u8, slot: c_int) -> c_int {
        count(F_GET_CHAIN_SKILL);
        let info = info_at(rd(p, PL_CHAR_INFO));
        let skill: c_int = if rd::<i32>(info, ci::SPECIES) >= 4 {
            match slot {
                0 => rd::<u8>(info, ci::UP_SKILL) as c_int,
                1 => rd::<u8>(info, ci::DOWN_SKILL) as c_int,
                2 => rd::<u8>(info, ci::LEFT_SKILL) as c_int,
                3 => rd::<u8>(info, ci::RIGHT_SKILL) as c_int,
                _ => {
                    rs_characterinfo_cb_hud_show_message(xstr(210));
                    SKILL_NONE
                }
            }
        } else {
            rs_characterinfo_chain_config_get(rd(info, ci::SPECIES), slot)
        };
        let c = rs_characterinfo_cb_living_from_handle(rd(p, PL_HANDLE));
        if !c.is_null() && rd::<i16>(c, CH_AP) >= 1 {
            return skill;
        }
        rs_characterinfo_cb_hud_show_message(xstr(211));
        SKILL_NONE
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_character_cycle_default_chain(p: *mut u8) {
        count(F_CYCLE_DEFAULT_CHAIN);
        let c: i32 = rd(p, PL_DEFAULT_CHAIN);
        let n = maths::next_default_chain(c);
        if n != c {
            wr::<i32>(p, PL_DEFAULT_CHAIN, n);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_character_learn_chain_skill(p: *mut u8, skill: c_int, count_: c_int) {
        count(F_LEARN_CHAIN_SKILL);
        let species = player_species(p);
        let c = rs_characterinfo_cb_living_from_handle(rd(p, PL_HANDLE));
        if !c.is_null() {
            let cost = rd::<i32>(skill_at(skill), SK_AP_COST) as f32; // cvtsi2ss
            if (rs_characterinfo_cb_frand() as f64) < cost as f64 * 0.23f32 as f64 {
                let x = floor_i32(count_ as f64 * cost as f64 * 0.2f32 as f64);
                rs_characterinfo_cb_add_ap(c, (!x) as f32); // -(x + 1), as clang's not
            }
        }
        if species >= 4 {
            return;
        }
        let mut slot: *mut i32 = null_mut();
        for i in 0..NUM_CHAIN_SKILLS {
            let e = chain_at(i);
            if rd::<i32>(e, CH_SPECIES) == species && rd::<i32>(e, CH_SKILL) == skill {
                slot = e.add(CH_SLOT) as *mut i32;
            }
        }
        if slot.is_null() {
            return;
        }
        if Quick_combo == 0 && !(rs_characterinfo_cb_frand() <= 0.13f32) {
            return;
        }
        let points = rs_characterinfo_chain_points_get(species, *slot);
        if points >= 100 {
            return;
        }
        let new_points = if Quick_combo != 0 { points + 10 } else { points + 1 };
        rs_characterinfo_chain_points_set(species, *slot, new_points);
        for i in 0..NUM_CHAIN_SKILLS {
            let e = chain_at(i);
            let thr = rd::<u8>(e, CH_POINTS) as i32;
            if rd::<i32>(e, CH_SPECIES) == species && rd::<i32>(e, CH_SLOT) == *slot && points < thr && new_points >= thr {
                let mut who = [0 as c_char; 0x40];
                let mut msg = [0 as c_char; 0x50];
                rs_characterinfo_cb_get_display_name(c, who.as_mut_ptr());
                sprintf!(msg.as_mut_ptr(), xstr(212), who.as_ptr(),
                        rs_characterinfo_cb_localize_or_invalid(rd(e, CH_NAME)));
                let mut ok: [*mut c_char; 1] = [xstr(213)];
                rs_characterinfo_cb_message_box(xstr(214), msg.as_ptr(), ok.as_mut_ptr());
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_count_unlocked_skills(p: *mut u8) -> c_int {
        count(F_COUNT_UNLOCKED);
        let species = player_species(p);
        if species >= 4 {
            return 0;
        }
        let mut n = 0;
        for i in 0..NUM_CHAIN_SKILLS {
            let e = chain_at(i);
            if rd::<i32>(e, CH_SPECIES) == species
                && rs_characterinfo_chain_points_get(species, rd(e, CH_SLOT)) >= rd::<u8>(e, CH_POINTS) as i32
            {
                n += 1;
            }
        }
        n
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_get_unlocked_skill(p: *mut u8, n: c_int) -> c_int {
        count(F_GET_UNLOCKED);
        let species = player_species(p);
        if species < 4 {
            let mut k = 0;
            for i in 0..NUM_CHAIN_SKILLS {
                let e = chain_at(i);
                if rd::<i32>(e, CH_SPECIES) == species
                    && rs_characterinfo_chain_points_get(species, rd(e, CH_SLOT)) >= rd::<u8>(e, CH_POINTS) as i32
                {
                    if k == n {
                        return rd(e, CH_SKILL);
                    }
                    k += 1;
                }
            }
        }
        SKILL_NONE
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_config_find_skill(p: *mut u8, skill: c_int) -> c_int {
        count(F_CONFIG_FIND_SKILL);
        let species = player_species(p);
        if species < 4 {
            for i in 0..4 {
                if rs_characterinfo_chain_config_get(species, i) == skill {
                    return i;
                }
            }
        }
        -1
    }

    unsafe fn chain_find(species: i32, skill: i32) -> usize {
        let mut i = 0;
        while i < NUM_CHAIN_SKILLS {
            let e = chain_at(i);
            if rd::<i32>(e, CH_SPECIES) == species && rd::<i32>(e, CH_SKILL) == skill {
                break;
            }
            i += 1;
        }
        i
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_skill_get_points(p: *mut u8, skill: c_int) -> c_int {
        count(F_SKILL_GET_POINTS);
        let species = player_species(p);
        let i = chain_find(species, skill);
        if i >= NUM_CHAIN_SKILLS {
            return 0;
        }
        rs_characterinfo_chain_points_get(species, rd(chain_at(i), CH_SLOT))
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_chain_skill_set_points(p: *mut u8, skill: c_int, points: c_int) {
        count(F_SKILL_SET_POINTS);
        let species = player_species(p);
        let i = chain_find(species, skill);
        if i < NUM_CHAIN_SKILLS {
            rs_characterinfo_chain_points_set(species, rd(chain_at(i), CH_SLOT), points);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_species_is_hero(species: c_int) -> c_int {
        count(F_SPECIES_IS_HERO);
        maths::species_is_hero(species) as c_int
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_find_multi_slot(index: c_int) -> *mut u8 {
        count(F_FIND_MULTI_SLOT);
        if (game_flags & 2) != 0 && rs_characterinfo_species_is_hero(rd(info_at(index), ci::SPECIES)) != 0 {
            let mut info: *mut u8 = null_mut();
            let mut i = 0;
            while i < NUM_MULTI_SLOTS {
                let s = slot_at(i);
                if rd::<i32>(s, SLOT_USED) == 0 {
                    info = s.add(SLOT_INFO);
                    copy_nonoverlapping(info_at(index) as *const u8, info, CI_SIZE);
                    wr::<i32>(s, SLOT_USED, 1);
                    wr::<u32>(info, ci::FLAGS, rd::<u32>(info, ci::FLAGS) | CIF_MULTI_SLOT);
                    break;
                }
                i += 1;
            }
            if i == NUM_MULTI_SLOTS {
                loop {
                    error(0x14be, c!("Unable to find multiplayer character info slot"));
                }
            }
            return info;
        }
        info_at(index)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_multi_charinfo_slot_release(info: *mut u8) {
        count(F_SLOT_RELEASE);
        if (game_flags & 1) != 0 {
            return;
        }
        if rs_characterinfo_species_is_hero(rd(info, ci::SPECIES)) == 0 {
            return;
        }
        for i in 0..NUM_MULTI_SLOTS {
            let s = slot_at(i);
            if rd::<i32>(s, SLOT_USED) != 0 && s.add(SLOT_INFO) == info {
                wr::<i32>(s, SLOT_USED, 0);
                return;
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_multi_charinfo_slots_clear() {
        count(F_SLOTS_CLEAR);
        for i in 0..NUM_MULTI_SLOTS {
            wr::<i32>(slot_at(i), SLOT_USED, 0);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_charinfo_get_multi_appearance(info: *mut u8) -> *mut u8 {
        count(F_MULTI_APPEARANCE);
        let s = rs_characterinfo_multi_charinfo_slot(info);
        if s.is_null() {
            return null_mut();
        }
        s.add(SLOT_TEXTURES)
    }

    // ---- 0x447410 / 0x447b10: the anim loads of a record -----------------------------------------------------------


    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_load_party_anims(info: *mut u8, anim_class: c_int, load_sounds: bool,
                                                                             summon: c_int) {
        count(F_LOAD_PARTY_ANIMS);
        let mut mask: u32 = 1u32.wrapping_shl(anim_class as u32);
        let mut full_set = false;
        let ca = find_ca(info);
        if mask & rd::<u32>(info, ci::ANIM_CLASS) != 0 {
            return;
        }
        rs_characterinfo_charinfo_unload_anims(info);
        let species: i32 = rd(info, ci::SPECIES);
        if rs_characterinfo_species_is_hero(species) == 0 {
            rs_characterinfo_level_load_preload(info, load_sounds, summon, null_mut());
            return;
        }
        if (game_flags & 2) == 0 && on_masad_v1() && rd::<i32>(info, ci::SPECIES) != 0 {
            printf!(c!("Trying to load animations for a non joseph character in masad!\n"));
            return;
        }
        let pool: *mut u8 = match rd::<i32>(info, ci::SPECIES) {
            0 => {
                rs_characterinfo_cb_mempool_copy(addr_of_mut!(joseph_anim_mempool), joseph_anim_buffer, joseph_anim_buffer_size, c!("Joseph Anims"));
                full_set = true;
                addr_of_mut!(joseph_anim_mempool)
            }
            1 => {
                rs_characterinfo_cb_mempool_copy(addr_of_mut!(jekhar_anim_mempool), jekhar_anim_buffer, jekhar_anim_buffer_size, c!("Jekhar Anims"));
                addr_of_mut!(jekhar_anim_mempool)
            }
            3 => {
                rs_characterinfo_cb_mempool_copy(addr_of_mut!(rosalind_anim_mempool), rosalind_anim_buffer, rosalind_anim_buffer_size,
                                                 c!("Rosalind Anims"));
                addr_of_mut!(rosalind_anim_mempool)
            }
            2 => {
                rs_characterinfo_cb_mempool_copy(addr_of_mut!(flece_anim_mempool), flece_anim_buffer, flece_anim_buffer_size, c!("Flece Anims"));
                full_set = true;
                addr_of_mut!(flece_anim_mempool)
            }
            _ => {
                printf!(c!("What the heehaw -- we have %s in the level\n"), rd::<*const c_char>(info, ci::NAME));
                addr_of_mut!(level_mempool)
            }
        };
        rs_characterinfo_cb_set_current_mempool(pool);
        if (game_flags & 2) != 0 {
            full_set = true;
            rs_characterinfo_level_load_preload(info, load_sounds, summon, pool);
        } else {
            mask |= 1;
            for i in 0..NUM_MOVE_TYPES {
                let mut m = moves_head(info, i as isize);
                while !m.is_null() {
                    let id: i32 = rd(m, mv::ID);
                    if id != 0x9e && id != 0x9f && (rd::<u32>(m, mv::ANIM_CLASS) & mask) != 0 {
                        rs_characterinfo_charinfo_load_move_anim(info, ca, m, load_sounds, rd(info, ci::ANIM_FOLDER), full_set);
                    }
                    m = next(m);
                }
            }
        }
        rs_characterinfo_cb_set_current_mempool(addr_of_mut!(player_instance_mempool));
        let sb = addr_of_mut!(string_buffer) as *mut c_char;
        match rd::<i32>(info, ci::SPECIES) {
            0 => { sprintf!(sb, c!("Usage in Joseph's pool is %d\n"), rd::<u32>(addr_of_mut!(joseph_anim_mempool), MP_OFFSET)); }
            1 => { sprintf!(sb, c!("Usage in Jekhar's pool is %d\n"), rd::<u32>(addr_of_mut!(jekhar_anim_mempool), MP_OFFSET)); }
            3 => { sprintf!(sb, c!("Usage in Rosalind's pool is %d\n"), rd::<u32>(addr_of_mut!(rosalind_anim_mempool), MP_OFFSET)); }
            2 => { sprintf!(sb, c!("Usage in Flece's pool is %d\n"), rd::<u32>(addr_of_mut!(flece_anim_mempool), MP_OFFSET)); }
            _ => {}
        }
        wr::<u32>(info, ci::ANIM_CLASS, mask);
        rs_characterinfo_charinfo_remap_town_moves(info, full_set);
        for head in [addr_of_mut!(living_list), addr_of_mut!(living_list_inactive)] {
            let mut c: *mut u8 = rd(head, CH_LIVE_NEXT);
            while c != head {
                if rd::<*mut u8>(c, CH_INFO) == info {
                    rs_characterinfo_character_reinit_anims(c, anim_class);
                }
                c = rd(c, CH_LIVE_NEXT);
            }
        }
        let other = addr_of_mut!(player_list_other);
        let mut p: *mut u8 = rd(other, PL_NEXT);
        while p != other {
            let c = rs_characterinfo_cb_living_from_handle(rd(p, PL_HANDLE));
            if !c.is_null() && rd::<*mut u8>(c, CH_INFO) == info {
                rs_characterinfo_character_reinit_anims(c, anim_class);
            }
            p = rd(p, PL_NEXT);
        }
        rs_characterinfo_cb_set_current_mempool(null_mut());
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_level_load_preload(info: *mut u8, load_sounds: bool, summon: c_int, pool: *mut u8) {
        count(F_LEVEL_LOAD_PRELOAD);
        let mut full_set = false;
        let mp: *mut u8 = if pool.is_null() {
            if summon == 0 {
                addr_of_mut!(level_mempool)
            } else {
                full_set = true;
                addr_of_mut!(summon_mempool)
            }
        } else {
            pool
        };
        if _stricmp(rd(info, ci::NAME), c!("Tiger Rider")) == 0 {
            full_set = true;
        }
        if (game_flags & 2) != 0 {
            full_set = true;
        }
        rs_characterinfo_cb_set_current_mempool(mp);
        let start: u32 = rd(mp, MP_OFFSET);
        let ca = find_ca(info);
        ca_preload_loaded = 0;
        let mut name = [0 as c_char; 0x20];
        let mut hash = [0 as c_char; 0x20];
        strncpy(name.as_mut_ptr(), ca as *const c_char, 4);
        name[4] = 0;
        sprintf!(hash.as_mut_ptr(), c!("%d"), rs_characterinfo_str_hash_nocase_rol6(ca as *const c_char));
        let len = strlen(hash.as_ptr());
        if len < 4 {
            count(E_SHORT_HASH);
        }
        strcat(name.as_mut_ptr(), hash.as_ptr().wrapping_add(len).wrapping_sub(4));
        strcat(name.as_mut_ptr(), c!(".svf"));
        rs_characterinfo_cb_ca_load_preload_index(name.as_ptr());
        for i in 0..NUM_MOVE_TYPES {
            let mut m = moves_head(info, i as isize);
            while !m.is_null() {
                rs_characterinfo_charinfo_load_move_anim(info, ca, m, load_sounds, rd(info, ci::ANIM_FOLDER), full_set);
                m = next(m);
            }
        }
        ca_preload_loaded = 0;
        let parent: *mut u8 = rd(info, ci::ALT_PARENT);
        rs_characterinfo_charinfo_mark_anims_loaded(if parent.is_null() { info } else { parent });
        rs_characterinfo_charinfo_remap_town_moves(info, full_set);
        let head = addr_of_mut!(living_list);
        let mut c: *mut u8 = rd(head, CH_LIVE_NEXT);
        while c != head {
            if rd::<*mut u8>(c, CH_INFO) == info {
                rs_characterinfo_cb_reset_anims(c);
            }
            c = rd(c, CH_LIVE_NEXT);
        }
        rs_characterinfo_cb_set_current_mempool(null_mut());
        charinfo_level_mem_used = charinfo_level_mem_used.wrapping_add(rd::<u32>(mp, MP_OFFSET).wrapping_sub(start) as i32);
        rs_characterinfo_cb_set_current_mempool(addr_of_mut!(level_mempool));
        let sp: i32 = rd(info, ci::SPECIES);
        if sp == 0xc4 || sp == 0xc1 || sp == 0xb7 || sp == 0x5a {
            for i in 0..NUM_MOVE_TYPES {
                let mut m = moves_head(info, i as isize);
                while !m.is_null() {
                    let e: *const c_char = rd(m, mv::EFFECT);
                    if !e.is_null() {
                        rs_characterinfo_cb_vfx_preload(e);
                    }
                    m = next(m);
                }
            }
        }
        if level_filename_is(c!("templeint2")) {
            let sp: i32 = rd(info, ci::SPECIES);
            if sp == 0xc5 {
                for n in [c!("Mach-MeteorStorm.vfx"), c!("Mach-DarkVoid-Source.vfx"), c!("mach-scream-source.vfx"),
                          c!("mach-teleport-in.vfx"), c!("mach-teleport-out.vfx"), c!("mach-quake.vfx")] {
                    rs_characterinfo_cb_vfx_preload(n);
                }
            } else if sp == 0xb1 {
                for n in [c!("urath-Blind-source.vfx"), c!("urath-silence-source.vfx"), c!("urath-death-source.vfx"),
                          c!("urath-curse-source.vfx"), c!("urath-poison-source.vfx"), c!("urath-paralyze-source.vfx"),
                          c!("urath-darkspear-source.vfx")] {
                    rs_characterinfo_cb_vfx_preload(n);
                }
            }
            for n in [c!("spell-sleep-target.vfx"), c!("spell-silence-target.vfx"), c!("spell-blind-target.vfx")] {
                rs_characterinfo_cb_vfx_preload(n);
            }
        }
        rs_characterinfo_cb_set_current_mempool(null_mut());
    }

    // ---- 0x448800 characterinfo_alloc_level_buffers -------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_characterinfo_alloc_level_buffers() {
        count(F_ALLOC_LEVEL_BUFFERS);
        rs_characterinfo_cb_set_current_mempool(addr_of_mut!(level_mempool));
        charinfo_level_mem_used = 0;
        charinfo_anim_mem_total = 0;
        if (game_flags & 2) == 0 {
            if level_is_town != 0 {
                rosalind_anim_buffer_size = 0x25800;
                joseph_anim_buffer_size = 0x19000;
                jekhar_anim_buffer_size = 0x19000;
                flece_anim_buffer_size = 0x19000;
                summon_anim_buffer_size = 0xfa000;
            } else {
                if level_filename_is(c!("templeint")) {
                    jekhar_anim_buffer_size = 0x19000;
                    rosalind_anim_buffer_size = 0x25800;
                } else {
                    jekhar_anim_buffer_size = 0x46c00;
                    rosalind_anim_buffer_size = 0x70800;
                }
                joseph_anim_buffer_size = 0x4f800;
                flece_anim_buffer_size = 0x57800;
                summon_anim_buffer_size = 0xfa000;
                if on_masad_v1() {
                    joseph_anim_buffer_size = 0x4f800;
                    flece_anim_buffer_size = 300;
                    jekhar_anim_buffer_size = 300;
                    rosalind_anim_buffer_size = 300;
                    summon_anim_buffer_size = 0xfa000;
                }
            }
        } else {
            joseph_anim_buffer_size = 0x7e400;
            flece_anim_buffer_size = 0x8ac00;
            jekhar_anim_buffer_size = 0x69c00;
            rosalind_anim_buffer_size = 0xa1800;
            summon_anim_buffer_size = 0xfa000;
        }
        joseph_anim_buffer = rs_characterinfo_cb_operator_new(joseph_anim_buffer_size as i64 as u64);
        jekhar_anim_buffer = rs_characterinfo_cb_operator_new(jekhar_anim_buffer_size as i64 as u64);
        rosalind_anim_buffer = rs_characterinfo_cb_operator_new(rosalind_anim_buffer_size as i64 as u64);
        flece_anim_buffer = rs_characterinfo_cb_operator_new(flece_anim_buffer_size as i64 as u64);
        summon_anim_buffer = rs_characterinfo_cb_operator_new(summon_anim_buffer_size as i64 as u64);
        rs_characterinfo_cb_mempool_copy(addr_of_mut!(summon_mempool), summon_anim_buffer, summon_anim_buffer_size, c!("Summon"));
        statscreen_anim_buffer_size = 0x7800;
        charinfo_anim_mem_total = joseph_anim_buffer_size.wrapping_add(jekhar_anim_buffer_size).wrapping_add(flece_anim_buffer_size)
            .wrapping_add(rosalind_anim_buffer_size);
        statscreen_anim_buffer = rs_characterinfo_cb_operator_new(0x7800);
        rs_characterinfo_cb_set_current_mempool(null_mut());
        let p8 = &rs_characterinfo_party_pools[8];
        rs_characterinfo_cb_mempool_copy(p8.pool, p8.buffer, p8.size, p8.name);
        let party = addr_of_mut!(party_list);
        let mut p: *mut u8 = rd(party, PL_NEXT);
        while p != party {
            let c = rs_characterinfo_cb_living_from_handle(rd(p, PL_HANDLE));
            if !c.is_null() {
                rs_characterinfo_charinfo_unload_anims(rd(c, CH_INFO));
            }
            p = rd(p, PL_NEXT);
        }
        let mut p: *mut u8 = rd(party, PL_NEXT);
        while p != party {
            let c = rs_characterinfo_cb_living_from_handle(rd(p, PL_HANDLE));
            if !c.is_null() {
                if (game_flags & 2) == 0 && on_masad_v1() && rd::<i32>(rd::<*mut u8>(c, CH_INFO), ci::SPECIES) != 0 {
                    printf!(c!("Cannot load any non joseph characters in masad!!\n"));
                } else {
                    wr::<*mut u8>(c, CH_INSTANCE, rs_characterinfo_cb_create_character_instance(rd(c, CH_INFO), 0));
                    if (game_flags & 2) != 0 {
                        rs_characterinfo_cb_apply_hero_model(c, rs_characterinfo_cb_heavy_armour(c) as c_int);
                    }
                    rs_characterinfo_characterinfo_load_party_anims(rd(c, CH_INFO), rs_characterinfo_cb_weapon_class(c), true, 0);
                }
            }
            p = rd(p, PL_NEXT);
        }
        if (game_flags & 1) != 0 {
            let other = addr_of_mut!(player_list_other);
            let mut p: *mut u8 = rd(other, PL_NEXT);
            while p != other {
                let c = rs_characterinfo_cb_living_from_handle(rd(p, PL_HANDLE));
                if !c.is_null() {
                    if on_masad_v1() && rd::<i32>(rd::<*mut u8>(c, CH_INFO), ci::SPECIES) != 0 {
                        printf!(c!("Cannot load any non joseph characters in masad!!\n"));
                    } else {
                        rs_characterinfo_charinfo_unload_anims(rd(c, CH_INFO));
                        wr::<*mut u8>(c, CH_INSTANCE, rs_characterinfo_cb_create_character_instance(rd(c, CH_INFO), 0));
                        rs_characterinfo_characterinfo_load_party_anims(rd(c, CH_INFO), rs_characterinfo_cb_weapon_class(c), true, 0);
                    }
                }
                p = rd(p, PL_NEXT);
            }
        }
    }

    // ---- 0x448f60 / 0x449100: the stat screen anim --------------------------------------------------------------------

    /// `p->char_info == c->info - char_infos` (the pointer difference in records, as an int).
    unsafe fn party_member_of(c: *mut u8) -> *mut u8 {
        // clang's exact division by 1160: an arithmetic shift by 3, then a 64-bit multiply by the inverse of 145; the
        // compare is with the sign-extended int (a multiplayer slot's record gives a value no player holds).
        let diff = (rd::<*mut u8>(c, CH_INFO) as i64).wrapping_sub(addr_of_mut!(char_infos) as i64);
        let idx = (diff >> 3).wrapping_mul(0x70fe3c070fe3c071u64 as i64);
        let party = addr_of_mut!(party_list);
        let mut p: *mut u8 = rd(party, PL_NEXT);
        while p != party {
            if rd::<i32>(p, PL_CHAR_INFO) as i64 == idx {
                let lc = rs_characterinfo_cb_living_from_handle(rd(p, PL_HANDLE));
                if !lc.is_null() {
                    return lc;
                }
            }
            p = rd(p, PL_NEXT);
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_statscreen_load_anim(c: *mut u8, heavy: c_int) {
        count(F_STATSCREEN_LOAD);
        let info: *mut u8 = rd(c, CH_INFO);
        if rs_characterinfo_species_is_hero(rd(info, ci::SPECIES)) == 0 {
            return;
        }
        if (game_flags & 2) != 0 {
            let m = rs_characterinfo_charinfo_find_move(info, MOVE_TYPE_STATE as c_int, if heavy == 0 { 0x9e } else { 0x9f }, false);
            let anim: i32 = rd(m, mv::ANIM); // NULL not checked, as the C++
            wr::<i32>(c, CH_ANIM_STATSCREEN, anim);
            rs_characterinfo_cb_rewind_anim(c, anim);
            return;
        }
        rs_characterinfo_cb_mempool_copy(addr_of_mut!(statscreen_mempool), statscreen_anim_buffer, 0x7800, c!("statscreen"));
        rs_characterinfo_cb_set_current_mempool(addr_of_mut!(statscreen_mempool));
        let ca = rs_characterinfo_cb_ca_find_character(rd(info, ci::NAME));
        let mut m = moves_head(info, MOVE_TYPE_STATE as isize);
        while !m.is_null() {
            let id: i32 = rd(m, mv::ID);
            if heavy == 0 {
                if id == 0x9e {
                    printf!(c!("Loading light armor version for %s\n"), rd::<*const c_char>(info, ci::NAME));
                    rs_characterinfo_charinfo_load_move_anim(info, ca, m, true, rd(info, ci::ANIM_FOLDER), false);
                    break;
                }
            } else if id == 0x9f {
                printf!(c!("Loading heavy armor version for %s\n"), rd::<*const c_char>(info, ci::NAME));
                rs_characterinfo_charinfo_load_move_anim(info, ca, m, true, rd(info, ci::ANIM_FOLDER), false);
                break;
            }
            m = next(m);
        }
        rs_characterinfo_cb_set_current_mempool(null_mut());
        let lc = party_member_of(c);
        if !lc.is_null() {
            let anim: i32 = rd(m, mv::ANIM); // m is NULL when the record has no such move: not checked, as the C++
            wr::<i32>(lc, CH_ANIM_STATSCREEN, anim);
            rs_characterinfo_cb_rewind_anim(lc, anim);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_statscreen_unload_anim(c: *mut u8) {
        count(F_STATSCREEN_UNLOAD);
        let info: *mut u8 = rd(c, CH_INFO);
        if rs_characterinfo_species_is_hero(rd(info, ci::SPECIES)) == 0 {
            return;
        }
        if (game_flags & 2) != 0 {
            wr::<i32>(c, CH_ANIM_STATSCREEN, -1);
            return;
        }
        printf!(c!("Unloading stat screen animation for %s\n"), rd::<*const c_char>(info, ci::NAME));
        let mut m = rs_characterinfo_charinfo_find_move(info, MOVE_TYPE_STATE as c_int, 0x9e, true);
        if m.is_null() {
            m = rs_characterinfo_charinfo_find_move(info, MOVE_TYPE_STATE as c_int, 0x9f, true);
        }
        let anim: i32 = rd(m, mv::ANIM);
        let ch = rs_characterinfo_cb_ca_find_character(rd(info, ci::NAME));
        rs_characterinfo_cb_ca_free_skeleton(ch, anim);
        let lc = party_member_of(c);
        if !lc.is_null() {
            wr::<i32>(lc, CH_ANIM_STATSCREEN, -1);
        }
    }

    // ---- the console toggles (0x444a50, 0x449590) -------------------------------------------------------------------

    unsafe fn bool_command(var: *mut u8, name: *const c_char) {
        const ARG_NONE: u32 = 0x01;
        const ARG_TRUE: u32 = 0x40;
        const ARG_FALSE: u32 = 0x80;
        if calling_a_command_function != 0 {
            rs_characterinfo_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as c_int); console_stop!();
            if arg_type & ARG_TRUE != 0 {
                *var = 1;
            } else if arg_type & ARG_FALSE != 0 {
                *var = 0;
            } else if arg_type & ARG_NONE != 0 {
                *var ^= 1;
            }
        }
        let buf = addr_of_mut!(string_buffer) as *mut c_char;
        if doing_help_for_comand != 0 {
            sprintf!(buf, c!("Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n"), name, name);
            rs_characterinfo_cb_print_to_console(buf);
        }
        if checking_status_for_command != 0 {
            sprintf!(buf, c!("%s is %s\n"), name, if *var != 0 { c!("TRUE") } else { c!("FALSE") });
            rs_characterinfo_cb_print_to_console(buf);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_cmd_All_summons() {
        count(F_CMD_ALL_SUMMONS);
        bool_command(addr_of_mut!(All_summons), c!("All_summons"));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_characterinfo_cmd_Quick_combo() {
        count(F_CMD_QUICK_COMBO);
        bool_command(addr_of_mut!(Quick_combo), c!("Quick_combo"));
    }

    #[allow(dead_code)]
    unsafe fn unused() {
        let _ = stricmp_lit;
    }
}
