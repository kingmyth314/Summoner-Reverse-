//! The indexes of the layout table `tb_layout` (modern/rust_traces_b.cpp fills it, in this order, with the addresses,
//! counts, sizeof and offsetof the C++ writers use; the glue's `TB_LAYOUT` list and this one must name the same rows).
//! Each group ends with a mark `MARK + group`, checked at start: a table that does not match turns the Rust writers off
//! (logged). The data are the game's (C++ or Rust statics under the same names); the table only says where they are.
#![allow(dead_code)]

pub const MARK: i64 = 0x7b00_0000;

// group 0: the sound records
pub const SND_ADDR: usize = 0;
pub const SND_MAX: usize = 1;
pub const SND_SIZE: usize = 2;
pub const SND_NAME: usize = 3;
pub const SND_NAME_SIZE: usize = 4;
pub const M0: usize = 5;
// group 1: savegame_state
pub const SG_ADDR: usize = 6;
pub const SG_BUFFER: usize = 7;
pub const SG_USED: usize = 8;
pub const SG_HEADER: usize = 9;
pub const SG_THUMBNAIL: usize = 10;
pub const SG_VISIT: usize = 11;
pub const SG_LEVELS: usize = 12;
pub const SG_LEVEL_SIZE: usize = 13;
pub const SG_LEVEL_DATA: usize = 14;
pub const SG_LEVEL_SIZEF: usize = 15;
pub const SG_CONV: usize = 16;
pub const SG_SEC_SIZE: usize = 17;
pub const SG_SEC_DATA: usize = 18;
pub const SG_SEC_SIZEF: usize = 19;
pub const SG_NUM_LEVELS: usize = 20;
pub const SG_NUM_SLOTS: usize = 21;
pub const SG_ITEMS: usize = 22;        // then inventory, living, camera, item_objects, quest_flags, level_item_hashes,
pub const SG_SECTIONS: usize = 10;     // two_stage, map_labels, hot_buttons (10 rows from SG_ITEMS)
pub const M1: usize = 32;
// group 2: item_types
pub const IT_ADDR: usize = 33;
pub const IT_NUM: usize = 34;
pub const IT_MAX: usize = 35;
pub const IT_SIZE: usize = 36;
pub const IT_NAME: usize = 37;
pub const IT_MODEL: usize = 38;
pub const IT_MESH: usize = 39;
pub const IT_ANIMATION: usize = 40;
pub const IT_SKILL_MODS: usize = 41;
pub const IT_RESIST_MODS: usize = 42;
pub const IT_STAT_MODS: usize = 43;
pub const IT_CHARGE: usize = 44;
pub const IT_KIND: usize = 45;
pub const IT_ARMOUR: usize = 46;
pub const IT_ARMOUR_ELEM: usize = 47;
pub const IT_WEAPON_TRIG: usize = 48;
pub const IT_ARMOUR_TRIG: usize = 49;
pub const IT_DESCRIPTION: usize = 50;
pub const SZ_ITEM_MOD: usize = 51;
pub const SZ_ITEM_STAT_MOD: usize = 52;
pub const SZ_CHARGE: usize = 53;
pub const SZ_TRIG: usize = 54;
pub const M2: usize = 55;
// group 3: materials, experience, music, strings
pub const MAT_ADDR: usize = 56;
pub const MAT_MAX: usize = 57;
pub const MAT_SIZE: usize = 58;
pub const XP_ADDR: usize = 59;
pub const XP_NUM: usize = 60;
pub const XP_SIZE: usize = 61;
pub const MU_ADDR: usize = 62;
pub const MU_NUM: usize = 63;
pub const MU_MAX: usize = 64;
pub const MU_SIZE: usize = 65;
pub const MU_NAME: usize = 66;
pub const MU_FILENAME: usize = 67;
pub const LS_ADDR: usize = 68;
pub const M3: usize = 69;
// group 4: spells and sound_ref
pub const SP_ADDR: usize = 70;
pub const SP_MAX: usize = 71;
pub const SP_SIZE: usize = 72;
pub const SP_NAME: usize = 73;
pub const SP_CAST_EFFECT: usize = 74;
pub const SP_CAST_SOUND: usize = 75;
pub const SP_HIT_EFFECT: usize = 76;
pub const SP_HIT_SOUND: usize = 77;
pub const SP_PRELOADED: usize = 78;
pub const SP_MISC_EFFECT: usize = 79;
pub const SP_MISC_SOUND: usize = 80;
pub const SP_BANISH_EFFECT: usize = 81;
pub const SP_BANISH_SOUND: usize = 82;
pub const SR_NAME: usize = 83;
pub const SR_HANDLE: usize = 84;
pub const M4: usize = 85;
// group 5: char_infos and move_info
pub const CI_ADDR: usize = 86;
pub const CI_NUM: usize = 87;
pub const CI_SIZE: usize = 88;
pub const CI_NAME: usize = 89;
pub const CI_PORTRAIT: usize = 90;
pub const CI_TEXTURE_EFFECT: usize = 91;
pub const CI_VFX: usize = 92;
pub const CI_ALERT_SOUND: usize = 93;
pub const CI_PROP_TAGS: usize = 94;
pub const CI_CAST_SPELLS: usize = 95;
pub const CI_LIGHT_POS: usize = 96;
pub const CI_ALT_TEXTURES: usize = 97;
pub const CI_ALT_PARENT: usize = 98;
pub const CI_MOVES: usize = 99;
pub const CAST_BASE: usize = 100;
pub const ATS_NAME: usize = 101;
pub const MV_SIZE: usize = 102;
pub const MV_ACTION: usize = 103;
pub const MV_ANIM_FILE: usize = 104;
pub const MV_ANIM: usize = 105;
pub const MV_SOUND: usize = 106;
pub const MV_NEXT: usize = 107;
pub const MV_HIT_TAG: usize = 108;
pub const MV_EFFECT: usize = 109;
pub const M5: usize = 110;
// group 6: level_script_table
pub const LV_ADDR: usize = 111;
pub const LV_NUM: usize = 112;
pub const LV_SIZE: usize = 113;
pub const LV_NAME: usize = 114;
pub const LV_INIT: usize = 115;
pub const LV_FRAME: usize = 116;
pub const LV_LEAVE: usize = 117;
pub const LV_USE: usize = 118;
pub const LV_UNUSED14: usize = 119;
pub const LV_ACTION: usize = 120;
pub const LV_MUSIC: usize = 121;
pub const LV_FLAG_HASHES: usize = 122;
pub const LV_INT_HASHES: usize = 123;
pub const LV_FLOAT_HASHES: usize = 124;
pub const LV_NUM_FLAGS: usize = 125;
pub const LV_NUM_INTS: usize = 126;
pub const LV_NUM_FLOATS: usize = 127;
pub const M6: usize = 128;
// group 7: the start-up lists
pub const CL_HEAD: usize = 129;
pub const CL_NEXT: usize = 130;
pub const CL_PREV: usize = 131;
pub const CL_NAME: usize = 132;
pub const CL_HELP: usize = 133;
pub const CL_NAME_FOUND: usize = 134;
pub const CL_HAS_ARGUMENT: usize = 135;
pub const CC_ARRAY: usize = 136;
pub const CC_COUNT: usize = 137;
pub const CC_NAME: usize = 138;
pub const CC_DESCRIPTION: usize = 139;
pub const CC_CALLBACK: usize = 140;
pub const UW_SENTINEL: usize = 141;
pub const UW_NEXT: usize = 142;
pub const UW_PREV: usize = 143;
pub const UW_ID: usize = 144;
pub const M7: usize = 145;
// group 8: repro's game globals
pub const RP_LOADING: usize = 146;
pub const RP_PULSE: usize = 147;
pub const RP_UNPAUSED: usize = 148;
pub const RP_TICKER: usize = 149;
pub const RP_REALTIME: usize = 150;
pub const RP_MAIN_WND_ACTIVE: usize = 151;
pub const M8: usize = 152;
pub const COUNT: usize = 153;

pub const MARKS: [usize; 9] = [M0, M1, M2, M3, M4, M5, M6, M7, M8];

/// The glue's table, row `i`.
#[inline(always)]
fn table(i: usize) -> i64 {
    unsafe { core::ptr::addr_of!(super::sys::tb_layout).cast::<i64>().add(i).read() }
}
/// Row `i`: the Rust constant (layout_values.rs, round 14 stage 2: offsets, sizes, counts and marks), or for an address the
/// glue's table. `check()` has compared every constant with the table before any writer runs.
#[inline(always)]
pub fn at(i: usize) -> i64 {
    match super::layout_values::VALUES[i] {
        Some(v) => v,
        None => table(i),
    }
}
#[inline(always)]
pub fn u(i: usize) -> usize {
    at(i) as usize
}
#[inline(always)]
pub fn p(i: usize) -> *mut u8 {
    at(i) as usize as *mut u8
}

/// The marks in place and the count the glue says; else the row of the first mark that is wrong (or COUNT).
pub fn check() -> Option<usize> {
    unsafe {
        if core::ptr::addr_of!(super::sys::tb_layout_count).read() as usize != COUNT {
            return Some(COUNT);
        }
    }
    for (g, &m) in MARKS.iter().enumerate() {
        if table(m) != MARK + g as i64 {
            return Some(m);
        }
    }
    // The constants (round 14 stage 2): each must be the table's value, or the C++ changed after tools/traces-b-layout.mjs.
    for (i, v) in super::layout_values::VALUES.iter().enumerate() {
        if let Some(v) = *v {
            if table(i) != v {
                return Some(i);
            }
        }
    }
    None
}
