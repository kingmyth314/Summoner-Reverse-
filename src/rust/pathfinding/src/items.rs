//! Round 3 of the parallel Rust port (2026-12-14): game/items.cpp (Sum.exe 0x449d90-0x44d9ee): the item types
//! (lookups, the identified flags, freeing), the item record pool (alloc, free, create), the equip requirements,
//! the item info popup text (ring_format_info), the item paging at level load / unload, the display name and
//! hero_model_index. src/rust/notes/items.md has the pre-port check, the ledger and the traps.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), as read in the clang x64 assembly of the unit (2026-12-14):
//! - ring_format_info's speed line passes `1.0f / speed` to sprintf as the unrounded double (cvtss2sd, divsd, no
//!   cvtsd2ss): the Rust passes `1.0 / (speed as f64)`.
//! - RING_ROUND10: `x * 10 + 0.5` in double (cvtss2sd, mulsd, addsd), cvttpd2dq (i32::MIN out of range), cvtdq2ps,
//!   cvttss2si (i32::MIN again for 2^31): `cvtt(cvtt(..) as f32 as f64)`. The negative form is computed as
//!   `(-x) * 10 + 0.5`, which is the same double as `0.5 - x * 10` (negation is exact).
//! - Protection and the Heavy Arms requirement: `(int)(v * k + 0.5f)` is cvttsd2si of the double.
//! - character_meets_item_requirements: `1 << weapon_class` is `bt` (the shift count modulo 32), as wrapping_shl;
//!   the float tests are single ucomiss comparisons, IEEE in both languages.
//! - `equipment->type - item_types` (stride 0x148 = 8 * 41) is clang's exact division (sar 3, imul by the inverse of
//!   41), truncated to the int argument of item_page_in.
//!
//! All data stays C++'s (item_types, num_item_types, item_records, item_free_list, items_num_allocated,
//! items_table_checksum, items_alloc_buffer, ring_info_text, the localize slot tables of the unit), reached by plain
//! names, as are game_flags, resolution_index, localize_strings, skill_table, spell_display_names and the two
//! living lists. ItemType, Character, char_info and skill_info are read through byte offsets (the same numbers are
//! static_asserts in src/decomp/include/engine/rust/items_rust.h); item_info, item_charge_effect, item_mod and
//! item_stat_mod are `#[repr(C)]` mirrors. Calls out of the unit go through the `extern "C"` shims `rs_cb_it_*`
//! (src/decomp/modern/rust_items.cpp); the C runtime's string functions, `_stricmp`, `sprintf` and `printf` are called
//! directly (the same CRT symbols the C++ calls). Calls between the unit's functions are plain Rust calls, counted.
//!
//! `cargo test` builds only the arithmetic below (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    use crate::glue::cvtt;
    /// The multiplicative inverse of 41 modulo 2^64: clang's exact division by sizeof(ItemType) = 0x148 = 8 * 41.
    pub const INV41: u64 = 0x8F9C_18F9_C18F_9C19;
    /// `p - base` for ItemType pointers, as clang computes it (sar 3, imul by INV41).
    #[inline(always)]
    pub fn item_type_index(p: usize, base: usize) -> i64 {
        (((p as i64).wrapping_sub(base as i64)) >> 3).wrapping_mul(INV41 as i64)
    }
    /// RING_ROUND10(x): (int)(float)(int)(x * 10.0f + 0.5f) in the 64-bit build.
    #[inline(always)]
    pub fn round10(x: f32) -> i32 {
        let t = cvtt(x as f64 * 10.0 + 0.5);
        cvtt(t as f32 as f64)
    }
    /// RING_ROUND10_NEG(x): (int)(float)(int)(0.5f - x * 10.0f).
    #[inline(always)]
    pub fn round10_neg(x: f32) -> i32 {
        let t = cvtt(0.5 - x as f64 * 10.0);
        cvtt(t as f32 as f64)
    }
    /// `(int)(v * k + 0.5f)`, evaluated in double.
    #[inline(always)]
    pub fn round_scaled(v: f32, k: f64) -> i32 {
        cvtt(v as f64 * k + 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    #[test]
    fn rounding() {
        assert_eq!(round10(1.25), 13);
        assert_eq!(round10(0.05), 1);
        assert_eq!(round10_neg(-0.25), 3);
        // out of range: cvttpd2dq gives the indefinite integer, which survives the float round trip
        assert_eq!(round10(214748368.0), i32::MIN);
        assert_eq!(round10(214748352.0), 2147483520);
        // an int that rounds up to 2^31 as a float: cvttss2si gives the indefinite integer
        assert_eq!(crate::glue::cvtt(2147483600i32 as f32 as f64), i32::MIN);
        assert_eq!(round10(f32::NAN), i32::MIN);
        assert_eq!(round10_neg(f32::NAN), i32::MIN);
        assert_eq!(round_scaled(0.155, 100.0), 16);
        // the double sum: 0.0149999997f * 100 + 0.5 = 1.99999997 in double (2 in f32)
        assert_eq!(round_scaled(0.015, 100.0), 1);
    }
    #[test]
    fn index() {
        assert_eq!(item_type_index(0x1000 + 3 * 0x148, 0x1000), 3);
        assert_eq!(item_type_index(0x1000, 0x1000 + 0x148), -1);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::{c_char, c_int, c_void};
    use core::mem::{offset_of, size_of};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The C++ layouts (64-bit) -------------------------------------------------------------------------------

    #[repr(C)]
    pub struct item_info {
        pub next: *mut item_info,
        pub type_: *mut u8, // ItemType *
        pub charges: i32,
        pub unk0c: i32,
    }
    const _: () = assert!(size_of::<item_info>() == 0x18 && offset_of!(item_info, type_) == 8 && offset_of!(item_info, charges) == 0x10 && offset_of!(item_info, unk0c) == 0x14);

    #[repr(C)]
    pub struct item_charge_effect {
        pub spell: i32,
        pub max_charges: i32,
        pub unk08: i32,
        pub unk0c: i32,
        pub self_only: u8,
        pub pad11: [u8; 3],
        pub disposable: f32,
    }
    const _: () = assert!(size_of::<item_charge_effect>() == 0x18 && offset_of!(item_charge_effect, max_charges) == 4 && offset_of!(item_charge_effect, disposable) == 0x14);

    #[repr(C)]
    pub struct item_mod {
        pub id: i32,
        pub value: f32,
    }
    #[repr(C)]
    pub struct item_stat_mod {
        pub stat: i32,
        pub value: i32,
    }
    const _: () = assert!(size_of::<item_mod>() == 8 && size_of::<item_stat_mod>() == 8);

    // ItemType (0x148 bytes in the 64-bit build).
    const IT_SIZE: usize = 0x148;
    const IT_NAME: usize = 0x0;
    const IT_KIND: usize = 0x8;
    const IT_MESH: usize = 0x18;
    const IT_VALUE: usize = 0x28;
    const IT_SLOT: usize = 0x2c;
    const IT_SKILL_MODS: usize = 0x30;
    const IT_RESIST_MODS: usize = 0x50;
    const IT_STAT_MODS: usize = 0x70;
    const IT_STATUS_EFFECTS: usize = 0x80;
    const IT_CHARGE_EFFECT: usize = 0x90;
    const IT_FLAGS: usize = 0x98;
    const IT_RESTRICTED: usize = 0xa3;
    const IT_DAMAGE: usize = 0xa8;
    const IT_WEAPON_SKILL: usize = 0xac;
    const IT_SPEED: usize = 0xb0;
    const IT_WEIGHT: usize = 0xb8;
    const IT_WEAPON_CLASS: usize = 0xc8;
    const IT_WEAPON_TRIGGERED: usize = 0xd8;
    const IT_ARMOUR_SPEED: usize = 0x128;
    const IT_ARMOUR_WEIGHT: usize = 0x12c;
    const IT_PROTECTION: usize = 0x130;
    const IT_ARMOUR_TRIGGERED: usize = 0x138;
    const IT_DESCRIPTION: usize = 0x140;
    const _: () = assert!(IT_SIZE == 8 * 41);
    const WI_FLAGS: usize = 0x2; // weapon_info

    // Character and char_info, skill_info.
    const CH_TYPE: usize = 0x18;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_INFO: usize = 0x788;
    const CH_ATTACH0_ITEM_TYPE: usize = 0x7a0;
    const CH_EQUIPMENT: usize = 0x7c8;
    const CI_SPECIES: usize = 0x20;
    const CI_ANIM_CLASS_MASK: usize = 0x30;
    const SKILL_INFO_SIZE: usize = 0x48;

    const MAX_ITEM_TYPES: i32 = 0x209;
    const MAX_ITEMS: usize = 1224;
    const MAX_ITEM_PAGE_SLOTS: i32 = 19;
    const ITEM_PAGE_SLOT_TYPE: i32 = 17;
    const ITEMS_ALLOC_BYTES: i32 = 0x12000 * 2; // POOL64(0x12000)

    const ITF_NOT_IDENTIFIED: u16 = 0x01;
    const ITF_NO_DESTROY: u16 = 0x04;
    const ITF_UNIDENTIFIED_TBL: u16 = 0x08;
    const ITF_STEALTH: u16 = 0x10;
    const GF_MULTIPLAYER: i32 = 0x2;

    const ITEMS_CPP: *const c_char = c"D:\\projects\\Summoner\\pccode\\Engine\\Objects\\items.cpp".as_ptr();

    // ---- The counters -------------------------------------------------------------------------------------------

    pub const C_ITEMS_INIT: usize = 0;
    pub const C_ITEM_TYPES_FREE: usize = 1;
    pub const C_RESET_IDENTIFIED: usize = 2;
    pub const C_INIT_POOL: usize = 3;
    pub const C_ITEM_FREE: usize = 4;
    pub const C_ITEM_CREATE: usize = 5;
    pub const C_CREATE_BY_NAME: usize = 6;
    pub const C_CREATE_WEAPON: usize = 7;
    pub const C_ITEM_ALLOC: usize = 8;
    pub const C_CREATE_ARMOR: usize = 9;
    pub const C_CREATE_MISC: usize = 10;
    pub const C_CREATE_MISC_BY_NAME: usize = 11;
    pub const C_TYPE_FIND: usize = 12;
    pub const C_TYPE_FIND_BY_HASH: usize = 13;
    pub const C_WEAPON_IS_RANGED: usize = 14;
    pub const C_IS_STACKABLE: usize = 15;
    pub const C_CAN_EQUIP: usize = 16;
    pub const C_MEETS_REQUIREMENTS: usize = 17;
    pub const C_CAN_DESTROY: usize = 18;
    pub const C_IS_IDENTIFIED: usize = 19;
    pub const C_TYPE_IS_IDENTIFIED: usize = 20;
    pub const C_HAS_MAGIC_INFO: usize = 21;
    pub const C_SPECIES_CAN_USE_ITEM: usize = 22;
    pub const C_SPECIES_CAN_USE_TYPE: usize = 23;
    pub const C_RING_FORMAT_INFO: usize = 24;
    pub const C_LEVEL_LOAD: usize = 25;
    pub const C_LEVEL_UNLOAD: usize = 26;
    pub const C_DISPLAY_NAME: usize = 27;
    pub const C_HERO_MODEL_INDEX: usize = 28;
    pub const C_COUNT: usize = 29;
    /// Event: gr_split_str returned its maximum of 16 lines in ring_format_info. The C++ split may then have written
    /// `offset_array[16]`, one past its local array (where that lands in the C++'s frame is clang's choice); the
    /// Rust's arrays have a 17th slot. Expected 0 (the game's texts are a few lines).
    pub const C_EV_SPLIT16: usize = 29;
    pub const C_SLOTS: usize = 30;
    rs_counters!(rs_items_counters, ItemsCounters, C_SLOTS);

    // ---- The C++ data and the C runtime -------------------------------------------------------------------------

    extern "C" {
        static mut item_types: [u8; 0x148 * 0x209];
        static mut num_item_types: i32;
        static mut item_free_list: *mut item_info;
        static mut item_records: [item_info; MAX_ITEMS];
        static mut items_num_allocated: i32;
        static mut items_table_checksum: u32;
        static mut items_alloc_buffer: u8; // only the address
        static mut ring_info_text: [u8; 0x200];
        static mut damage_type_loc_names: [*mut *mut c_char; 7];
        static mut ring_stat_names: [*mut *mut c_char; 2];
        static mut status_effect_names: [*mut *mut c_char; 18];
        static mut game_flags: i32;
        static mut resolution_index: i32;
        static mut localize_strings: [*mut c_char; 1000];
        static mut skill_table: u8; // skill_info[MAX_SKILLS], stride 0x48: only the address
        static mut spell_display_names: [*mut *mut c_char; 108];
        static mut living_list: u8; // Character sentinels: only the address
        static mut living_list_inactive: u8;

        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strncat(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
        fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
        fn strchr(s: *const c_char, c: c_int) -> *mut c_char;

        // The shims (modern/rust_items.cpp).
        fn rs_cb_it_pool_init(buffer: *mut c_void, size: c_int);
        fn rs_cb_it_pool_reset();
        #[link_name = "rs_tables_game_frame_materials_parse_table"] fn rs_cb_it_materials_parse_table();
        #[link_name = "rs_tables_game_frame_items_parse_table"] fn rs_cb_it_items_parse_table();
        #[link_name = "rs_skeleton_vim_free"] fn rs_cb_it_vim_free(mesh: *mut c_void);
        fn rs_cb_it_savegame_get_int(level: c_int, name: *const c_char) -> c_int;
        fn rs_cb_it_savegame_get_flag(level: c_int, name: *const c_char) -> c_int;
        #[link_name = "rs_parse_strings_int_to_string_with_commas"] fn rs_cb_it_int_to_string_with_commas(dest: *mut c_char, size: c_int, value: c_int) -> *mut c_char;
        #[link_name = "rs_gr2d_split_str"] fn rs_cb_it_gr_split_str(lens: *mut c_int, offs: *mut c_int, s: *const c_char, max_w: c_int, max_lines: c_int,
                                 ignore: c_char, font: c_int) -> c_int;
        #[link_name = "rs_mem_time_DebugError"] fn rs_cb_it_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
        #[link_name = "rs_shops_items_reset_paging"] fn rs_cb_it_items_reset_paging();
        #[link_name = "rs_shops_item_page_in"] fn rs_cb_it_item_page_in(type_: c_int, slot: c_int, unused: c_int) -> c_int;
        #[link_name = "rs_shops_item_page_out_all"] fn rs_cb_it_item_page_out_all(slot: c_int);
        #[link_name = "rs_shops_find_player_slot"] fn rs_cb_it_find_player_slot(c: *mut u8, slot1: *mut c_int, slot2: *mut c_int);
    }
    #[inline(always)]
    unsafe fn rs_cb_it_name_hash_nocase(name: *const c_char) -> c_int { crate::ls_core::rs_ls_core_name_hash_nocase(name.cast()) }
    #[inline(always)]
    unsafe fn rs_cb_it_skill_allowed(c: *mut u8, skill: c_int) -> bool { crate::char_harm::stats::rs_char_harm_skill_allowed(c.cast(), skill) }
    #[inline(always)]
    unsafe fn rs_cb_it_get_skill(c: *mut u8, skill: c_int) -> f32 { crate::char_harm::stats::rs_char_harm_get_skill(c.cast(), skill) }
    #[inline(always)]
    unsafe fn rs_cb_it_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char { crate::localize::rs_localize_string_or_invalid(p.cast()).cast() }
    #[inline(always)]
    unsafe fn rs_cb_it_localize_item_name(name: *const c_char) -> *mut c_char { crate::localize::rs_localize_item_name(name.cast()).cast() }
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
    unsafe fn types_base() -> *mut u8 {
        addr_of_mut!(item_types) as *mut u8
    }
    #[inline(always)]
    unsafe fn type_at(i: i32) -> *mut u8 {
        types_base().offset(i as isize * IT_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn xstr(id: usize) -> *const c_char {
        *(addr_of!(localize_strings) as *const *mut c_char).add(id)
    }
    #[inline(always)]
    unsafe fn ring() -> *mut c_char {
        addr_of_mut!(ring_info_text) as *mut c_char
    }
    #[inline(always)]
    unsafe fn loc(p: *mut *mut c_char) -> *const c_char {
        rs_cb_it_localize_string_or_invalid(p)
    }
    #[inline(always)]
    unsafe fn type_index(t: *const u8) -> i32 {
        maths::item_type_index(t as usize, types_base() as usize) as i32
    }

    /// The place of an item type in the table (for the battle mode, round 19).
    pub unsafe fn index_of_type(t: *const u8) -> i32 {
        type_index(t)
    }

    // ---- The functions, in address order --------------------------------------------------------------------------

    /// 0x449f30
    #[no_mangle]
    pub unsafe extern "C" fn rs_items_init() {
        count(C_ITEMS_INIT);
        items_table_checksum = 0;
        rs_cb_it_pool_init(addr_of_mut!(items_alloc_buffer) as *mut c_void, ITEMS_ALLOC_BYTES);
        rs_cb_it_materials_parse_table();
        rs_cb_it_items_parse_table();
    }

    /// 0x44b200
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_types_free() {
        count(C_ITEM_TYPES_FREE);
        let mut i = 0;
        while i < num_item_types {
            let t = type_at(i);
            let mesh: *mut c_void = rd(t, IT_MESH);
            if !mesh.is_null() {
                rs_cb_it_vim_free(mesh);
                wr::<*mut c_void>(t, IT_MESH, null_mut());
            }
            i += 1;
        }
        rs_cb_it_pool_reset();
    }

    /// 0x44b250
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_types_reset_identified() {
        count(C_RESET_IDENTIFIED);
        let mut i = 0;
        while i < num_item_types {
            let t = type_at(i);
            let f: u16 = rd(t, IT_FLAGS);
            if f & ITF_UNIDENTIFIED_TBL != 0 {
                wr::<u16>(t, IT_FLAGS, f | ITF_NOT_IDENTIFIED);
            } else {
                wr::<u16>(t, IT_FLAGS, f & !ITF_NOT_IDENTIFIED);
            }
            i += 1;
        }
    }

    /// 0x44b280 (the last record ends up first in the free list)
    #[no_mangle]
    pub unsafe extern "C" fn rs_items_init_pool() {
        count(C_INIT_POOL);
        let recs = addr_of_mut!(item_records) as *mut item_info;
        let mut head: *mut item_info = null_mut();
        item_free_list = head;
        for i in 0..MAX_ITEMS {
            (*recs.add(i)).next = head;
            head = recs.add(i);
        }
        item_free_list = head;
        items_num_allocated = 0;
    }

    /// 0x44b2b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_free(item: *mut item_info) {
        count(C_ITEM_FREE);
        (*item).next = item_free_list;
        item_free_list = item;
        items_num_allocated = items_num_allocated.wrapping_sub(1);
    }

    /// 0x44b2d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_create(type_: c_int) -> *mut item_info {
        count(C_ITEM_CREATE);
        if type_ < 0 || type_ >= MAX_ITEM_TYPES {
            return null_mut();
        }
        match rd::<i32>(type_at(type_), IT_KIND) {
            0 => rs_item_create_weapon(type_),
            1 => rs_item_create_armor(type_),
            2 => rs_item_create_misc(type_),
            _ => null_mut(),
        }
    }

    /// 0x44b320
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_create_by_name(name: *const c_char) -> *mut item_info {
        count(C_CREATE_BY_NAME);
        let t = rs_item_type_find(name);
        if t == -1 {
            return null_mut();
        }
        rs_item_create(t)
    }

    /// The common body of the three item_create_* functions (0x44b340, 0x44b3b0, 0x44b3f0 are the same code).
    #[inline(always)]
    unsafe fn create_kind(type_: c_int) -> *mut item_info {
        if type_ < 0 || type_ >= num_item_types {
            return null_mut();
        }
        let item = rs_item_alloc();
        (*item).type_ = type_at(type_);
        let ce: *mut item_charge_effect = rd((*item).type_, IT_CHARGE_EFFECT);
        (*item).charges = if !ce.is_null() { (*ce).max_charges } else { 0 };
        item
    }

    /// 0x44b340
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_create_weapon(type_: c_int) -> *mut item_info {
        count(C_CREATE_WEAPON);
        create_kind(type_)
    }

    /// 0x44b380 (no test for an empty free list: a NULL head is dereferenced, as in the C++)
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_alloc() -> *mut item_info {
        count(C_ITEM_ALLOC);
        let item = item_free_list;
        item_free_list = (*item).next;
        (*item).next = null_mut();
        (*item).unk0c = -1;
        items_num_allocated = items_num_allocated.wrapping_add(1);
        item
    }

    /// 0x44b3b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_create_armor(type_: c_int) -> *mut item_info {
        count(C_CREATE_ARMOR);
        create_kind(type_)
    }

    /// 0x44b3f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_create_misc(type_: c_int) -> *mut item_info {
        count(C_CREATE_MISC);
        create_kind(type_)
    }

    /// 0x44b430
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_create_misc_by_name(name: *const c_char) -> *mut item_info {
        count(C_CREATE_MISC_BY_NAME);
        let t = rs_item_type_find(name);
        if t == -1 {
            return null_mut();
        }
        rs_item_create_misc(t)
    }

    /// 0x44b450 (num_item_types is re-read every pass)
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_type_find(name: *const c_char) -> c_int {
        count(C_TYPE_FIND);
        let mut i = 0;
        while i < num_item_types {
            if _stricmp(name, rd(type_at(i), IT_NAME)) == 0 {
                return i;
            }
            i += 1;
        }
        -1
    }

    /// 0x44b4a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_type_find_by_hash(hash: c_int) -> c_int {
        count(C_TYPE_FIND_BY_HASH);
        let mut i = 0;
        while i < num_item_types {
            if rs_cb_it_name_hash_nocase(rd(type_at(i), IT_NAME)) == hash {
                return i;
            }
            i += 1;
        }
        -1
    }

    /// 0x44b4f0 (w is &type->weapon, ItemType +0xa8 in the 64-bit build)
    #[no_mangle]
    pub unsafe extern "C" fn rs_weapon_is_ranged(w: *mut u8) -> bool {
        count(C_WEAPON_IS_RANGED);
        rd::<u16>(w, WI_FLAGS) & 1 != 0
    }

    /// 0x44b500
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_type_is_stackable(t: *mut u8) -> bool {
        count(C_IS_STACKABLE);
        let ce: *mut item_charge_effect = rd(t, IT_CHARGE_EFFECT);
        if !ce.is_null() && ((*ce).max_charges > 1 || (*ce).disposable < 1.0f32) {
            return false;
        }
        true
    }

    /// 0x44b530
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_can_equip_item(c: *mut u8, item: *mut item_info) -> bool {
        count(C_CAN_EQUIP);
        rs_character_meets_item_requirements(c, (*item).type_)
    }

    /// 0x44b550
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_meets_item_requirements(c: *mut u8, t: *mut u8) -> bool {
        count(C_MEETS_REQUIREMENTS);
        if !rs_item_type_is_identified(t) {
            return false;
        }
        if rd::<i32>(t, IT_SLOT) == -1 {
            return false;
        }
        if rd::<i32>(c, CH_TYPE) != 7 || rd::<u32>(c, CH_FLAGS) & 0x100 != 0 {
            return true;
        }
        if !rs_character_species_can_use_type(c, t) {
            return false;
        }
        match rd::<i32>(t, IT_KIND) {
            1 => {
                let w: f32 = rd(t, IT_ARMOUR_WEIGHT);
                if w > 0.0 && (!rs_cb_it_skill_allowed(c, 8) || rs_cb_it_get_skill(c, 8) < rd::<f32>(t, IT_ARMOUR_WEIGHT)) {
                    return false;
                }
            }
            0 => {
                let info: *mut u8 = rd(c, CH_INFO);
                let mask: u32 = rd(info, CI_ANIM_CLASS_MASK);
                if mask & 1u32.wrapping_shl(rd::<i32>(t, IT_WEAPON_CLASS) as u32) == 0 {
                    return false;
                }
                if rs_cb_it_get_skill(c, rd(t, IT_WEAPON_SKILL)) <= 0.0 {
                    return false;
                }
                let w: f32 = rd(t, IT_WEIGHT);
                if w > 0.0 && (!rs_cb_it_skill_allowed(c, 8) || rs_cb_it_get_skill(c, 8) < rd::<f32>(t, IT_WEIGHT)) {
                    return false;
                }
            }
            _ => {}
        }
        true
    }

    /// 0x44b670
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_can_destroy(item: *mut item_info) -> bool {
        count(C_CAN_DESTROY);
        rd::<u16>((*item).type_, IT_FLAGS) & ITF_NO_DESTROY == 0
    }

    /// 0x44b690
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_is_identified(item: *mut item_info) -> bool {
        count(C_IS_IDENTIFIED);
        if game_flags & GF_MULTIPLAYER != 0 {
            return true;
        }
        rd::<u16>((*item).type_, IT_FLAGS) & ITF_NOT_IDENTIFIED == 0
    }

    /// 0x44b6b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_type_is_identified(t: *mut u8) -> bool {
        count(C_TYPE_IS_IDENTIFIED);
        if game_flags & GF_MULTIPLAYER != 0 {
            return true;
        }
        rd::<u16>(t, IT_FLAGS) & ITF_NOT_IDENTIFIED == 0
    }

    /// 0x44b6d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_has_magic_info(item: *mut item_info) -> bool {
        count(C_HAS_MAGIC_INFO);
        if !rs_item_is_identified(item) {
            return false;
        }
        !rd::<*mut c_void>((*item).type_, IT_CHARGE_EFFECT).is_null()
    }

    /// 0x44b700
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_species_can_use_item(c: *mut u8, item: *mut item_info) -> bool {
        count(C_SPECIES_CAN_USE_ITEM);
        rs_character_species_can_use_type(c, (*item).type_)
    }

    /// 0x44b720 (species outside 0..3: true)
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_species_can_use_type(c: *mut u8, t: *mut u8) -> bool {
        count(C_SPECIES_CAN_USE_TYPE);
        let info: *mut u8 = rd(c, CH_INFO);
        let r: u8 = rd(t, IT_RESTRICTED);
        match rd::<i32>(info, CI_SPECIES) {
            0 => {
                if r & 1 == 0 {
                    return false;
                }
                let slot: i32 = rd(t, IT_SLOT);
                if rd::<u32>(c, CH_FLAGS) & 0x2000000 != 0 && (slot == 5 || slot == 9) {
                    return false;
                }
            }
            1 => {
                if r & 8 == 0 {
                    return false;
                }
            }
            2 => {
                if r & 4 == 0 {
                    return false;
                }
            }
            3 => {
                if r & 2 == 0 {
                    return false;
                }
            }
            _ => {}
        }
        true
    }

    /// The split loop of ring_format_info: gr_split_str of s into widths[resolution_index], then each line
    /// appended with "\n" (and "  " before every continuation line when `indent`).
    unsafe fn append_split(s: *const c_char, widths: &[c_int; 3], indent: bool) {
        let mut lens = [0 as c_int; 17];
        let mut offs = [0 as c_int; 17];
        if crate::text_size::on() {
            // larger text: any number of lines; the whole text is wrapped when it is complete (rs_ring_format_info)
            strcat(ring(), s);
            strcat(ring(), c"\n".as_ptr());
            return;
        }
        let w = *(widths.as_ptr().offset(resolution_index as isize));
        let n = rs_cb_it_gr_split_str(lens.as_mut_ptr(), offs.as_mut_ptr(), s, w, 16, 0, -1);
        if n >= 16 {
            count(C_EV_SPLIT16);
        }
        let mut i = 0;
        while i < n {
            strncat(ring(), s.offset(*offs.as_ptr().offset(i as isize) as isize),
                    *lens.as_ptr().offset(i as isize) as isize as usize);
            strcat(ring(), c"\n".as_ptr());
            if indent && i < n - 1 {
                strcat(ring(), c"  ".as_ptr());
            }
            i += 1;
        }
    }

    /// One summoning ring's block of ring_format_info (the seven rings differ only in the names and the test).
    unsafe fn ring_block(text: *mut c_char, num: *mut c_char, xp: *const c_char, first: usize, second: usize,
                         flag_test: bool) {
        sprintf!(text, c"%s".as_ptr(), xstr(281));
        strcat(ring(), text);
        strcat(ring(), xstr(276));
        rs_cb_it_int_to_string_with_commas(num, 0x7f, rs_cb_it_savegame_get_int(4, xp));
        strcat(ring(), num);
        strcat(ring(), c"\n".as_ptr());
        sprintf!(text, c"%s".as_ptr(), xstr(282));
        strcat(ring(), text);
        sprintf!(text, c"%s".as_ptr(), xstr(first));
        strcat(ring(), text);
        let higher = if flag_test {
            rs_cb_it_savegame_get_flag(0x22, c"got_laharah_spirit".as_ptr()) != 0
        } else {
            rs_cb_it_savegame_get_int(4, xp) >= 60000
        };
        if higher {
            sprintf!(text, c"%s".as_ptr(), xstr(second));
            strcat(ring(), text);
        }
    }

    unsafe fn value_line(num: *mut c_char, t: *mut u8) {
        strcat(ring(), xstr(274));
        rs_cb_it_int_to_string_with_commas(num, 0x7f, rd(t, IT_VALUE));
        strcat(ring(), num);
        strcat(ring(), xstr(275));
    }

    /// 0x44b7a0: the item info popup text in ring_info_text (MODERN_BUILD: RING_TEXT prints through "%s").
    #[no_mangle]
    pub unsafe extern "C" fn rs_ring_format_info(item: *mut item_info) -> *mut c_char {
        count(C_RING_FORMAT_INFO);
        let mut text = [0 as c_char; 0x100];
        let tx = text.as_mut_ptr();
        let widths: [c_int; 3] = [0x124, 0x16d, 0x1d3];
        *ring() = 0;
        let t = (*item).type_;
        let kind: i32 = rd(t, IT_KIND);
        match kind {
            2 => {
                let mut num = [0 as c_char; 0x80];
                let nm = num.as_mut_ptr();
                let name: *const c_char = rd(t, IT_NAME);
                // (ring name, xp variable, first summon, second summon, second needs the Laharah flag)
                // In the C++'s test order; any other misc item gets the value line.
                const RINGS: [(&core::ffi::CStr, &core::ffi::CStr, usize, usize, bool); 8] = [
                    (c"Ring of Darkness", c"dark_ring_xp", 283, 284, true),
                    (c"Ring of Light", c"light_ring_xp", 285, 286, false),
                    (c"Ring of Fire", c"fire_ring_xp", 287, 288, false),
                    (c"Ring of Stone", c"stone_ring_xp", 289, 290, false),
                    (c"Ring of Water", c"water_ring_xp", 291, 292, false),
                    (c"Ring of Four Winds", c"wind_ring_xp", 293, 294, false),
                    (c"Ring of Forest", c"forest_ring_xp", 295, 296, false),
                    (c"Ring of Jade", c"jade_ring_xp", 297, 298, false),
                ];
                let mut done = false;
                for r in RINGS.iter() {
                    if _stricmp(name, r.0.as_ptr()) == 0 {
                        ring_block(tx, nm, r.1.as_ptr(), r.2, r.3, r.4);
                        done = true;
                        break;
                    }
                }
                if !done {
                    value_line(nm, t);
                }
            }
            1 => {
                let mut num = [0 as c_char; 0x80];
                value_line(num.as_mut_ptr(), t);
                sprintf!(tx, xstr(280), maths::round_scaled(rd(t, IT_PROTECTION), 100.0));
                strcat(ring(), tx);
                let s: f32 = rd(t, IT_ARMOUR_SPEED);
                if s != 0.0 {
                    sprintf!(tx, xstr(278), 1.0f64 / s as f64);
                } else {
                    sprintf!(tx, c"%s".as_ptr(), xstr(279));
                }
                strcat(ring(), tx);
            }
            0 => {
                let mut num = [0 as c_char; 0x80];
                value_line(num.as_mut_ptr(), t);
                sprintf!(tx, xstr(277), rd::<u16>(t, IT_DAMAGE) as c_int);
                strcat(ring(), tx);
                let s: f32 = rd(t, IT_SPEED);
                if s != 0.0 {
                    sprintf!(tx, xstr(278), 1.0f64 / s as f64);
                } else {
                    sprintf!(tx, c"%s".as_ptr(), xstr(279));
                }
                strcat(ring(), tx);
            }
            _ => return ring(),
        }

        // Skill mods (multiplayer shows skills 0x14 / 0x15 as 0x11 / 0x1d).
        for i in 0..4 {
            let m: *mut item_mod = rd(t, IT_SKILL_MODS + 8 * i);
            if !m.is_null() {
                let mut skill = (*m).id;
                if game_flags & GF_MULTIPLAYER != 0 {
                    match skill {
                        0x14 => skill = 0x11,
                        0x15 => skill = 0x1d,
                        _ => {}
                    }
                }
                let slot = rd::<*mut *mut c_char>(addr_of_mut!(skill_table) as *mut u8,
                                                  (skill as isize * SKILL_INFO_SIZE as isize) as usize);
                if (*m).value >= 0.0 {
                    sprintf!(tx, c"%s: +%d\n".as_ptr(), loc(slot), maths::round10((*m).value));
                } else {
                    sprintf!(tx, c"%s: -%d\n".as_ptr(), loc(slot), maths::round10_neg((*m).value));
                }
                strcat(ring(), tx);
            }
        }
        for i in 0..4 {
            let m: *mut item_mod = rd(t, IT_RESIST_MODS + 8 * i);
            if !m.is_null() {
                let n;
                let fmt;
                if (*m).value >= 0.0 {
                    n = maths::round10((*m).value);
                    fmt = xstr(299);
                } else {
                    n = maths::round10_neg((*m).value);
                    fmt = xstr(300);
                }
                let slot = *(addr_of!(damage_type_loc_names) as *const *mut *mut c_char).offset((*m).id as isize);
                sprintf!(tx, fmt, loc(slot), n);
                strcat(ring(), tx);
            }
        }
        for i in 0..2 {
            let m: *mut item_stat_mod = rd(t, IT_STAT_MODS + 8 * i);
            if !m.is_null() {
                let slot = *(addr_of!(ring_stat_names) as *const *mut *mut c_char).offset((*m).stat as isize);
                if (*m).value >= 0 {
                    sprintf!(tx, c"%s: +%d\n".as_ptr(), loc(slot), (*m).value);
                } else {
                    sprintf!(tx, c"%s: -%d\n".as_ptr(), loc(slot), (*m).value.wrapping_neg());
                }
                strcat(ring(), tx);
            }
        }

        // Status line: "Status: " then the effects, ", " between them.
        {
            let mut comma = false;
            let mut first = true;
            *tx = 0;
            if rd::<u16>(t, IT_FLAGS) & ITF_STEALTH != 0 {
                strcpy(tx, xstr(301));
                first = false;
                strcat(tx, xstr(302));
                comma = true;
            }
            for i in 0..9 {
                if rd::<i8>(t, IT_STATUS_EFFECTS + i) >= 0 {
                    if first {
                        strcpy(tx, xstr(301));
                        first = false;
                    }
                    if comma {
                        strcat(tx, c", ".as_ptr());
                    }
                    comma = true;
                    strcat(tx, loc(*(addr_of!(status_effect_names) as *const *mut *mut c_char).add(i)));
                }
            }
            if *tx != 0 {
                append_split(tx, &widths, false);
            }
        }

        // Charges.
        let ce: *mut item_charge_effect = rd(t, IT_CHARGE_EFFECT);
        if !ce.is_null() {
            let fmt = xstr(303);
            let slot = *(addr_of!(spell_display_names) as *const *mut *mut c_char).offset((*ce).spell as isize);
            sprintf!(tx, fmt, loc(slot), (*item).charges, (*ce).max_charges);
            append_split(tx, &widths, false);
        }

        // Triggered effect.
        let trig_off = match kind {
            1 => Some(IT_ARMOUR_TRIGGERED),
            0 => Some(IT_WEAPON_TRIGGERED),
            _ => None,
        };
        if let Some(off) = trig_off {
            let te: *mut i32 = rd(t, off);
            if !te.is_null() {
                let fmt = xstr(304);
                let slot = *(addr_of!(spell_display_names) as *const *mut *mut c_char).offset(*te as isize);
                sprintf!(tx, fmt, loc(slot));
                strcat(ring(), tx);
            }
        }

        // Skill requirements; continuation lines are indented by two spaces.
        match kind {
            1 => {
                let w: f32 = rd(t, IT_ARMOUR_WEIGHT);
                if w > 0.0 {
                    let mut req = [0 as c_char; 0x100];
                    sprintf!(req.as_mut_ptr(), xstr(312), maths::round_scaled(w, 10.0));
                    append_split(req.as_ptr(), &widths, true);
                }
            }
            0 => {
                let mut has = false;
                let mut req = [0 as c_char; 0x100];
                let rq = req.as_mut_ptr();
                let mut comma = false;
                let id = match rd::<i32>(t, IT_WEAPON_SKILL) {
                    3 => 305,
                    4 => 306,
                    5 => 307,
                    6 => 308,
                    7 => 309,
                    _ => 0,
                };
                if id != 0 {
                    strcat(rq, xstr(id));
                    comma = true;
                    has = true;
                }
                let w: f32 = rd(t, IT_WEIGHT);
                if w > 0.0 {
                    if comma {
                        strcat(rq, c", ".as_ptr());
                    } else {
                        strcat(rq, xstr(310));
                    }
                    sprintf!(tx, xstr(311), maths::round_scaled(w, 10.0));
                    strcat(rq, tx);
                    has = true;
                }
                if has {
                    append_split(rq, &widths, true);
                }
            }
            _ => {}
        }

        // Who may equip it, unless all four heroes can.
        let r: u8 = rd(t, IT_RESTRICTED);
        if !(r & 1 != 0 && r & 4 != 0 && r & 2 != 0 && r & 8 != 0) {
            let mut cnt = 0;
            strcpy(tx, xstr(313));
            if r & 1 != 0 {
                strcat(tx, c"Joseph".as_ptr());
                cnt = 1;
            }
            if r & 8 != 0 {
                if cnt != 0 {
                    strcat(tx, c", ".as_ptr());
                }
                strcat(tx, c"Jekhar".as_ptr());
                cnt += 1;
            }
            if r & 4 != 0 {
                if cnt != 0 {
                    strcat(tx, c", ".as_ptr());
                }
                strcat(tx, c"Flece".as_ptr());
                cnt += 1;
            }
            if r & 2 != 0 {
                if cnt != 0 {
                    strcat(tx, c", ".as_ptr());
                }
                strcat(tx, c"Rosalind".as_ptr());
            }
            strcat(ring(), c"\n".as_ptr());
            append_split(tx, &widths, false);
        }

        // Description, after an empty line.
        let d: *const c_char = rd(t, IT_DESCRIPTION);
        if !d.is_null() {
            strcat(ring(), c"\n".as_ptr());
            append_split(d, &widths, false);
        }
        if crate::text_size::on() {
            crate::text_size::wrap_c(ring(), widths[resolution_index as usize]);
        }
        ring()
    }

    #[inline(always)]
    unsafe fn equip(c: *mut u8, i: usize) -> *mut item_info {
        rd(c, CH_EQUIPMENT + 8 * i)
    }
    #[inline(always)]
    unsafe fn species(c: *mut u8) -> i32 {
        rd(rd::<*mut u8>(c, CH_INFO), CI_SPECIES)
    }
    #[inline(always)]
    unsafe fn page_equip(c: *mut u8, i: usize, slot: c_int) {
        rs_cb_it_item_page_in(type_index((*equip(c, i)).type_), slot, 0);
    }

    /// 0x44d540
    #[no_mangle]
    pub unsafe extern "C" fn rs_items_level_load() {
        count(C_LEVEL_LOAD);
        printf!(c"============================== ITEM LEVEL LOAD!\n".as_ptr());
        rs_cb_it_items_reset_paging();
        const NEEDED: [(&core::ffi::CStr, c_int, &core::ffi::CStr, c_int, &core::ffi::CStr); 3] = [
            (c"Backpack", 2340, c"Cannot find backpack!", 2343, c"Cannot page backpack!"),
            (c"Leather Bag", 2347, c"Cannot find leather bag!", 2350, c"Cannot page leather bag!"),
            (c"Gold", 2354, c"Cannot find gold!", 2357, c"Cannot page gold!"),
        ];
        for n in NEEDED.iter() {
            let t = rs_item_type_find(n.0.as_ptr());
            if t < 0 {
                loop {
                    rs_cb_it_debug_error(ITEMS_CPP, n.1, n.2.as_ptr());
                }
            }
            if rs_cb_it_item_page_in(t, ITEM_PAGE_SLOT_TYPE, 0) == 0 {
                loop {
                    rs_cb_it_debug_error(ITEMS_CPP, n.3, n.4.as_ptr());
                }
            }
        }

        let head = addr_of_mut!(living_list);
        let mut c: *mut u8 = rd(head, CH_LIVE_NEXT);
        while c != head {
            if rd::<u32>(c, CH_FLAGS) & 0x100 == 0 && (species(c) < 0 || species(c) > 3) {
                for i in 0..10 {
                    if !equip(c, i).is_null() {
                        page_equip(c, i, ITEM_PAGE_SLOT_TYPE);
                    }
                }
                if species(c) == 0x57 {
                    rs_cb_it_item_page_in(rs_item_type_find(c"TigerAxe".as_ptr()), ITEM_PAGE_SLOT_TYPE, 0);
                }
            }
            c = rd(c, CH_LIVE_NEXT);
        }
        let mut c: *mut u8 = rd(head, CH_LIVE_NEXT);
        while c != head {
            if rd::<u32>(c, CH_FLAGS) & 0x100 != 0 {
                if !equip(c, 5).is_null() {
                    page_equip(c, 5, 8);
                }
                if !equip(c, 9).is_null() {
                    page_equip(c, 5, 9); // the original pages equipment[5]'s type here
                }
                if species(c) == 0xce {
                    rs_cb_it_item_page_in(rd(c, CH_ATTACH0_ITEM_TYPE), 9, 0);
                }
            } else {
                let mut s1: c_int = 0;
                let mut s2: c_int = 0;
                rs_cb_it_find_player_slot(c, &mut s1, &mut s2);
                if s1 != -1 {
                    if !equip(c, 5).is_null() {
                        page_equip(c, 5, s1);
                    }
                    if !equip(c, 6).is_null() {
                        page_equip(c, 6, s2);
                    }
                }
            }
            c = rd(c, CH_LIVE_NEXT);
        }
        let head = addr_of_mut!(living_list_inactive);
        let mut c: *mut u8 = rd(head, CH_LIVE_NEXT);
        while c != head {
            let mut s1: c_int = 0;
            let mut s2: c_int = 0;
            rs_cb_it_find_player_slot(c, &mut s1, &mut s2);
            if s1 != -1 {
                if !equip(c, 5).is_null() {
                    page_equip(c, 5, s1);
                }
                if !equip(c, 6).is_null() {
                    page_equip(c, 6, s2);
                }
            }
            c = rd(c, CH_LIVE_NEXT);
        }
    }

    /// 0x44d870
    #[no_mangle]
    pub unsafe extern "C" fn rs_items_level_unload() {
        count(C_LEVEL_UNLOAD);
        printf!(c"============================== ITEM LEVEL UNLOAD!\n".as_ptr());
        for i in 0..MAX_ITEM_PAGE_SLOTS {
            rs_cb_it_item_page_out_all(i);
        }
        rs_cb_it_items_reset_paging();
    }

    /// 0x44d8a0 ("Unknown#Known" names: the part after '#' once identified)
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_get_display_name(buf: *mut c_char, t: *mut u8) {
        count(C_DISPLAY_NAME);
        let name = rs_cb_it_localize_item_name(rd(t, IT_NAME));
        let hash = strchr(name, b'#' as c_int);
        if !hash.is_null() {
            if rs_item_type_is_identified(t) {
                strcpy(buf, hash.add(1));
                return;
            }
            let n = hash.offset_from(name);
            strncpy(buf, name, n as usize);
            *buf.offset(n) = 0;
            return;
        }
        strcpy(buf, name);
    }

    /// 0x44d940
    #[no_mangle]
    pub unsafe extern "C" fn rs_hero_model_index(name: *const c_char) -> c_int {
        count(C_HERO_MODEL_INDEX);
        const NAMES: [&core::ffi::CStr; 7] =
            [c"joseph", c"heavy joseph", c"jekhar", c"heavy jekhar", c"flece", c"heavy flece", c"rosalind"];
        for (i, n) in NAMES.iter().enumerate() {
            if _stricmp(name, n.as_ptr()) == 0 {
                return i as c_int;
            }
        }
        -1
    }
}
