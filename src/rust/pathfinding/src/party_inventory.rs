//! Round 2 of the parallel Rust port (2026-12-13): the party inventory unit of Sum.exe
//! (game/unnamed_party_inventory_0x46b460.cpp, 0x46b460-0x46c5cd): the party inventory list (adding, merging, removing,
//! sorting), the shop list helpers, equipping, unequipping and using items, the servant disguise test and the add_gold
//! console command.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), as read in the clang x64 assembly of the unit (2026-12-13):
//! - `ptr - item_types` (stride 0x148) is clang's exact division: `sar 3`, then a multiply by the inverse of 41
//!   (0x8F9C18F9C18F9C19); the Rust does the same, so even a pointer that is not a record start gives the C++'s value.
//!   Truncated to i32 where the C++ stores or passes an int; compared in 64 bits in party_inventory_find_type_index
//!   and character_wearing_servant_disguise, as the C++ compares there.
//! - `entry - party_inventory` (stride 16) is `sar 4`.
//! - character_unequip_slot's HP clamp: `max < c->hp` compares `(double)max` with `(double)hp` (cvtsi2sd, cvtss2sd,
//!   ucomisd), then stores `(float)max` (cvtsi2ss).
//! - The disposable tests are single f32 comparisons (ucomiss), IEEE in both languages (NaN fails each).
//! - spell_cast_execute's sixth argument is `(int)item->type`: the pointer truncated to 32 bits.
//! - The armour texture names are PTR32 (4-byte, zero-extended) pointers.
//!
//! All data stays C++'s: party_inventory, party_gold, party_inventory_count, servant_disguise_items (reached by their
//! plain names), and the game's item_types, num_item_types, cur_level_index and console globals. ItemType, Character,
//! char_info and item_obj are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/party_inventory_rust.h); item_info, party_inventory_entry, item_charge_effect,
//! item_stat_mod and shop_item are `#[repr(C)]` mirrors with compile-time asserts. Every call out of the unit goes
//! through an `extern "C"` shim `rs_cb_pi_*` (src/decomp/modern/rust_party_inventory.cpp), except qsort, called in the
//! C runtime directly as the C++ calls it (the comparators never return 0, so the order of equal types is whatever
//! that qsort makes of it: only the same qsort gives the same order). Calls between the unit's own functions are plain
//! Rust calls. Every external call of the C++ is made, in the same order, duplicates included (the two
//! item_is_identified calls of character_equip_item, each is_main_hero).
//!
//! Every export counts its calls in `rs_party_inventory_counters` (one slot per function, address order).
//!
//! `cargo test` builds only the pure arithmetic below (`maths`) and its tests: the game part refers to C++ globals
//! and shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    /// The multiplicative inverse of 41 modulo 2^64: clang's exact division by sizeof(ItemType) = 0x148 = 8 * 41.
    pub const INV41: u64 = 0x8F9C_18F9_C18F_9C19;
    /// `p - base` for ItemType pointers, as clang computes it (exact division: sar 3, imul by INV41).
    #[inline(always)]
    pub fn item_type_index(p: usize, base: usize) -> i64 {
        (((p as i64).wrapping_sub(base as i64)) >> 3).wrapping_mul(INV41 as i64)
    }
    /// The comparators' result: category, then type index; never 0.
    #[inline(always)]
    pub fn order(ta: i32, tb: i32, ca: i32, cb: i32) -> i32 {
        if ca == cb {
            if ta < tb {
                -1
            } else {
                1
            }
        } else if ca < cb {
            -1
        } else {
            1
        }
    }
    /// character_unequip_slot: the HP is lowered when `(double)max < (double)hp`.
    #[inline(always)]
    pub fn hp_over_max(max: i32, hp: f32) -> bool {
        (max as f64) < (hp as f64)
    }
    /// `%d` into a buffer (no allocator): the digits of v, with '-' for negatives; returns the length.
    pub fn fmt_int(v: i32, out: &mut [u8; 12]) -> usize {
        let mut digits = [0u8; 10];
        let mut n = 0;
        let mut u = (v as i64).unsigned_abs();
        loop {
            digits[n] = b'0' + (u % 10) as u8;
            n += 1;
            u /= 10;
            if u == 0 {
                break;
            }
        }
        let mut k = 0;
        if v < 0 {
            out[0] = b'-';
            k = 1;
        }
        while n > 0 {
            n -= 1;
            out[k] = digits[n];
            k += 1;
        }
        k
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::{c_char, c_void};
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
    const _: () = assert!(size_of::<item_info>() == 0x18 && offset_of!(item_info, type_) == 8 && offset_of!(item_info, charges) == 0x10);

    #[repr(C)]
    pub struct party_inventory_entry {
        pub count: i32,
        pub item: *mut item_info,
    }
    const _: () = assert!(size_of::<party_inventory_entry>() == 0x10 && offset_of!(party_inventory_entry, item) == 8);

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
    const _: () = assert!(size_of::<item_charge_effect>() == 0x18 && offset_of!(item_charge_effect, disposable) == 0x14);

    #[repr(C)]
    pub struct item_stat_mod {
        pub stat: i32,
        pub value: i32,
    }
    const _: () = assert!(size_of::<item_stat_mod>() == 8);

    #[repr(C)]
    pub struct shop_item {
        pub item_type: i32,
        pub price: i32,
    }
    const _: () = assert!(size_of::<shop_item>() == 8);

    // ItemType (0x148 bytes in the 64-bit build).
    const IT_SIZE: usize = 0x148;
    const IT_KIND: usize = 0x8;
    const IT_ANIMATION: usize = 0x20;
    const IT_SLOT: usize = 0x2c;
    const IT_STAT_MODS: usize = 0x70;
    const IT_STATUS_EFFECTS: usize = 0x80;
    const IT_CHARGE_EFFECT: usize = 0x90;
    const IT_ARMOUR_TEXTURES: usize = 0xa8; // [2][4][4] PTR32
    const IT_WEAPON_CLASS: usize = 0xc8;
    const _: () = assert!(IT_SIZE == 8 * 41);

    // Character (obj) and char_info.
    const CH_TYPE: usize = 0x18;
    const CH_HANDLE: usize = 0x90;
    const CH_FLAGS: usize = 0x340;
    const CH_HP: usize = 0x65c;
    const CH_AP: usize = 0x662;
    const CH_LEVEL: usize = 0x664;
    const CH_INFO: usize = 0x788;
    const CH_EQUIPMENT: usize = 0x7c8;
    const CI_SPECIES: usize = 0x20;

    // item_obj.
    const IO_ITEM: usize = 0xa8;
    const IO_COUNT: usize = 0xb0;
    const IO_LEVEL_ITEM: usize = 0xb4;

    const MAX_PARTY_INVENTORY: i32 = 0x209;
    const CF_ALT_ARMOUR_TEXTURE: u32 = 0x2000000;

    const SHOP_CAT_WEAPONS: i32 = 0;
    const SHOP_CAT_ARMOR: i32 = 1;
    const SHOP_CAT_MAGIC: i32 = 2;
    const SHOP_CAT_JEWELRY: i32 = 3;
    const SHOP_CAT_MISC: i32 = 4;

    const ITEM_SLOT_NECK: i32 = 0;
    const ITEM_SLOT_FINGER: i32 = 1;
    const ITEM_SLOT_HANDS: i32 = 2;
    const ITEM_SLOT_FEET: i32 = 3;
    const ITEM_SLOT_WEAPON: i32 = 4;
    const ITEM_SLOT_SHIELD: i32 = 5;
    const ITEM_SLOT_TORSO: i32 = 6;
    const ITEM_SLOT_LEGS: i32 = 7;
    const ITEM_SLOT_HEAVY: i32 = 8;
    const ITEM_SLOT_TWO_HANDED: i32 = 9;

    const SPECIES_JOSEPH: i32 = 0;
    const SPECIES_JEKHAR: i32 = 1;
    const SPECIES_FLECE: i32 = 2;
    const SPECIES_ROSALIND: i32 = 3;

    const ARG_INT: i32 = 0x08;

    // ---- The counters (address order) ------------------------------------------------------------------------------

    pub const C_FIND_NEXT_IN_CATEGORY: usize = 0;
    pub const C_SHOP_FIND_NEXT_IN_CATEGORY: usize = 1;
    pub const C_COMPARE: usize = 2;
    pub const C_SHOP_COMPARE: usize = 3;
    pub const C_FIND_FIRST_IN_CATEGORY: usize = 4;
    pub const C_SHOP_FIND_FIRST_IN_CATEGORY: usize = 5;
    pub const C_SHOP_CATEGORY: usize = 6;
    pub const C_SORT: usize = 7;
    pub const C_SHOP_SORT: usize = 8;
    pub const C_RESET: usize = 9;
    pub const C_ZERO_COUNT: usize = 10;
    pub const C_PICKUP: usize = 11;
    pub const C_ADD_ITEM: usize = 12;
    pub const C_ADD_TYPE: usize = 13;
    pub const C_ADD_BY_NAME: usize = 14;
    pub const C_REMOVE: usize = 15;
    pub const C_CLEAR: usize = 16;
    pub const C_USE_INVENTORY_ITEM: usize = 17;
    pub const C_FIND_TYPE: usize = 18;
    pub const C_HAS_EQUIPPED_TYPE: usize = 19;
    pub const C_FIND_TYPE_INDEX: usize = 20;
    pub const C_EQUIPMENT_CLEAR: usize = 21;
    pub const C_EQUIPMENT_FREE: usize = 22;
    pub const C_EQUIP_ITEM: usize = 23;
    pub const C_UNEQUIP_SLOT: usize = 24;
    pub const C_FIND_EQUIPPED_TYPE: usize = 25;
    pub const C_SAME_TYPE: usize = 26;
    pub const C_USE_EQUIPPED_ITEM: usize = 27;
    pub const C_SERVANT_DISGUISE: usize = 28;
    pub const C_CMD_ADD_GOLD: usize = 29;
    pub const C_COUNT: usize = 30;

    rs_counters!(rs_party_inventory_counters, PartyInventoryCounters, C_COUNT);

    // ---- The C++ data and the shims ----------------------------------------------------------------------------------

    extern "C" {
        static mut party_inventory: [party_inventory_entry; 521];
        static mut party_gold: i32;
        static mut party_inventory_count: i32;
        static mut servant_disguise_items: [*const c_char; 9];
        static item_types: u8; // ItemType item_types[0x209]: only its address is used
        static mut num_item_types: i32;
        static mut cur_level_index: i32;
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static mut command_argument_int: i32;
        static mut string_buffer: [c_char; 0];

        fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> i32);

        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_item_free")] fn rs_cb_pi_item_free(item: *mut item_info);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_item_create")] fn rs_cb_pi_item_create(type_: i32) -> *mut item_info;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_item_type_find")] fn rs_cb_pi_item_type_find(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_item_type_is_stackable")] fn rs_cb_pi_item_type_is_stackable(t: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_item_is_identified")] fn rs_cb_pi_item_is_identified(item: *mut item_info) -> bool;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_character_species_can_use_item")] fn rs_cb_pi_species_can_use_item(c: *mut u8, item: *mut item_info) -> bool;
        fn rs_cb_pi_level_item_name(i: i32) -> *const c_char;
        fn rs_cb_pi_level_item_remove(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_item_obj_is_gold")] fn rs_cb_pi_is_gold(it: *mut u8) -> i32;
        fn rs_cb_pi_deinit(it: *mut u8);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_object_life_spell_cast_execute")] fn rs_cb_pi_spell_cast_execute(c: *mut u8, spell: i32, target: i32, pos: *mut c_void, layer: i32, a: i32, source_type: i32, b: i32);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_engine_misc_frand")] fn rs_cb_pi_frand() -> f32;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_char_records_is_main_hero")] fn rs_cb_pi_is_main_hero(c: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_char_records_apply_hero_model")] fn rs_cb_pi_apply_hero_model(c: *mut u8, heavy: i32);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_char_records_set_underwear")] fn rs_cb_pi_set_underwear_textures(c: *mut u8, part: i32, texture: *const c_char);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_char_harm_get_max_stat")] fn rs_cb_pi_get_max_stat(c: *mut u8, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_char_harm_status_effect_add_from_item")] fn rs_cb_pi_status_effect_add_from_item(c: *mut u8, status: i32, item: *mut item_info, value: f32);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_spells_status_effect_modifier")] fn rs_cb_pi_status_effect_modifier(status: i32, level: i32) -> f32;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_characterinfo_characterinfo_load_party_anims")] fn rs_cb_pi_load_party_anims(info: *mut u8, anim_class: i32, load_sounds: bool, summon: i32);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_fx_character_equip_item_fx")] fn rs_cb_pi_equip_item_fx(handle: i32, t: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_fx_fx_stop")] fn rs_cb_pi_fx_stop(fx: i32);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_console_saves_process_command")] fn rs_cb_pi_process_command(types: i32);
        #[cfg_attr(feature = "retired_party_inventory", link_name = "rs_engine_misc_print_to_console")] fn rs_cb_pi_print_to_console(text: *const c_char, flags: i32);
    }

    // ---- Field access ------------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn rd<T: Copy>(base: *const u8, off: usize) -> T {
        (base.add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(base: *mut u8, off: usize, v: T) {
        (base.add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    fn item_types_base() -> usize {
        addr_of!(item_types) as usize
    }
    #[inline(always)]
    unsafe fn item_type_at(t: i32) -> *mut u8 {
        (addr_of!(item_types) as *mut u8).wrapping_offset(t as isize * IT_SIZE as isize)
    }
    /// `t - item_types` (64 bits, clang's exact division).
    #[inline(always)]
    fn type_index(t: *const u8) -> i64 {
        maths::item_type_index(t as usize, item_types_base())
    }
    #[inline(always)]
    unsafe fn charge_effect(t: *const u8) -> *mut item_charge_effect {
        rd(t, IT_CHARGE_EFFECT)
    }
    #[inline(always)]
    unsafe fn slot_of(t: *const u8) -> i32 {
        rd(t, IT_SLOT)
    }
    #[inline(always)]
    unsafe fn kind_of(t: *const u8) -> i32 {
        rd(t, IT_KIND)
    }
    #[inline(always)]
    unsafe fn inv(i: i32) -> *mut party_inventory_entry {
        (addr_of_mut!(party_inventory) as *mut party_inventory_entry).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn count_g() -> i32 {
        *addr_of!(party_inventory_count)
    }
    #[inline(always)]
    unsafe fn equipment(c: *mut u8, i: i32) -> *mut *mut item_info {
        (c.add(CH_EQUIPMENT) as *mut *mut item_info).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn species(c: *const u8) -> i32 {
        let info: *const u8 = rd(c, CH_INFO);
        rd(info, CI_SPECIES)
    }
    /// `e->charges = min(e->charges, m)`.
    #[inline(always)]
    unsafe fn clamp_charges(e: *mut item_info, m: i32) {
        (*e).charges = if (*e).charges < m { (*e).charges } else { m };
    }

    // ---- The list helpers ----------------------------------------------------------------------------------------------

    unsafe fn find_next_in_category(start: i32, category: i32, list: *mut party_inventory_entry, count: i32) -> i32 {
        let mut s = start.wrapping_add(1);
        while s < count {
            let t = (*(*list.wrapping_offset(s as isize)).item).type_;
            if shop_category(type_index(t) as i32) == category {
                return s;
            }
            s += 1;
        }
        -1
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_find_next_in_category(start: i32, category: i32, list: *mut party_inventory_entry, count: i32) -> i32 {
        self::count(C_FIND_NEXT_IN_CATEGORY);
        find_next_in_category(start, category, list, count)
    }

    unsafe fn shop_find_next_in_category(start: i32, category: i32, list: *mut shop_item, count: i32) -> i32 {
        let mut s = start.wrapping_add(1);
        while s < count {
            if shop_category((*list.wrapping_offset(s as isize)).item_type) == category {
                return s;
            }
            s += 1;
        }
        -1
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_shop_inventory_find_next_in_category(start: i32, category: i32, list: *mut shop_item, count: i32) -> i32 {
        self::count(C_SHOP_FIND_NEXT_IN_CATEGORY);
        shop_find_next_in_category(start, category, list, count)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_compare(pa: *const c_void, pb: *const c_void) -> i32 {
        self::count(C_COMPARE);
        let ta = type_index((*(*(pa as *const party_inventory_entry)).item).type_) as i32;
        let tb = type_index((*(*(pb as *const party_inventory_entry)).item).type_) as i32;
        let ca = shop_category(ta);
        let cb = shop_category(tb);
        maths::order(ta, tb, ca, cb)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_shop_inventory_compare(pa: *const c_void, pb: *const c_void) -> i32 {
        self::count(C_SHOP_COMPARE);
        let ta = (*(pa as *const shop_item)).item_type;
        let tb = (*(pb as *const shop_item)).item_type;
        let ca = shop_category(ta);
        let cb = shop_category(tb);
        maths::order(ta, tb, ca, cb)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_find_first_in_category(category: i32, list: *mut party_inventory_entry, count: i32) -> i32 {
        self::count(C_FIND_FIRST_IN_CATEGORY);
        rs_party_inventory_find_next_in_category(-1, category, list, count)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_shop_inventory_find_first_in_category(category: i32, list: *mut shop_item, count: i32) -> i32 {
        self::count(C_SHOP_FIND_FIRST_IN_CATEGORY);
        rs_shop_inventory_find_next_in_category(-1, category, list, count)
    }

    unsafe fn shop_category(type_: i32) -> i32 {
        self::count(C_SHOP_CATEGORY);
        if type_ < 0 || type_ >= num_item_types {
            return -1;
        }
        let t = item_type_at(type_);
        if kind_of(t) == 0 {
            return SHOP_CAT_WEAPONS;
        }
        if kind_of(t) == 1 {
            return SHOP_CAT_ARMOR;
        }
        if !charge_effect(t).is_null() {
            return SHOP_CAT_MAGIC;
        }
        if slot_of(t) == -1 {
            SHOP_CAT_MISC
        } else {
            SHOP_CAT_JEWELRY
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_item_type_shop_category(type_: i32) -> i32 {
        shop_category(type_)
    }

    unsafe fn sort(list: *mut party_inventory_entry, count: i32) {
        self::count(C_SORT);
        qsort(list as *mut c_void, count as isize as usize, size_of::<party_inventory_entry>(), rs_party_inventory_compare);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_sort(list: *mut party_inventory_entry, count: i32) {
        sort(list, count)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_shop_inventory_sort(list: *mut shop_item, count: i32) {
        self::count(C_SHOP_SORT);
        qsort(list as *mut c_void, count as isize as usize, size_of::<shop_item>(), rs_shop_inventory_compare);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_reset() {
        self::count(C_RESET);
        party_gold = 30;
        party_inventory_count = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_zero_count() {
        self::count(C_ZERO_COUNT);
        party_inventory_count = 0;
    }

    // ---- Adding and removing ------------------------------------------------------------------------------------------

    /// The merge of an item into entry i (stackable: the count; charged: the charges, capped). Shared by
    /// item_obj_pickup and party_inventory_add_item, whose C++ bodies are the same statements.
    unsafe fn merge_into(i: i32, item: *mut item_info, count: i32) {
        if rs_cb_pi_item_type_is_stackable((*item).type_) {
            (*inv(i)).count = (*inv(i)).count.wrapping_add(count);
        } else if !charge_effect((*(*inv(i)).item).type_).is_null() {
            let e0 = (*inv(i)).item;
            (*e0).charges = (*e0).charges.wrapping_add((*item).charges);
            let e = (*inv(i)).item;
            let m = (*charge_effect((*e).type_)).max_charges;
            clamp_charges(e, m);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_item_obj_pickup(it: *mut u8, sort_: i32) {
        self::count(C_PICKUP);
        if it.is_null() || rd::<i32>(it, IO_COUNT) <= 0 {
            return;
        }
        let li: i32 = rd(it, IO_LEVEL_ITEM);
        if li >= 0 {
            rs_cb_pi_level_item_remove(rs_cb_pi_level_item_name(li));
        }

        if rs_cb_pi_is_gold(it) != 0 {
            party_gold = party_gold.wrapping_add(rd::<i32>(it, IO_COUNT));
            rs_cb_pi_item_free(rd(it, IO_ITEM));
            wr::<*mut item_info>(it, IO_ITEM, null_mut());
            rs_cb_pi_deinit(it);
            return;
        }

        let mut i = 0;
        while i < count_g() {
            if same_type((*inv(i)).item, rd(it, IO_ITEM)) != 0 {
                merge_into(i, rd(it, IO_ITEM), rd(it, IO_COUNT));
                rs_cb_pi_item_free(rd(it, IO_ITEM));
                wr::<*mut item_info>(it, IO_ITEM, null_mut());
                rs_cb_pi_deinit(it);
                return;
            }
            i += 1;
        }

        if count_g() >= MAX_PARTY_INVENTORY {
            rs_cb_pi_item_free(rd(it, IO_ITEM));
        } else {
            let n = count_g();
            (*inv(n)).item = rd(it, IO_ITEM);
            (*inv(n)).count = rd(it, IO_COUNT);
            party_inventory_count = n + 1;
        }
        wr::<*mut item_info>(it, IO_ITEM, null_mut());
        rs_cb_pi_deinit(it);
        if sort_ != 0 {
            sort(addr_of_mut!(party_inventory) as *mut party_inventory_entry, count_g());
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_add_item(item: *mut item_info, count: i32, sort_: i32) {
        self::count(C_ADD_ITEM);
        if item.is_null() || count <= 0 {
            return;
        }
        let mut i = 0;
        while i < count_g() {
            if same_type((*inv(i)).item, item) != 0 {
                merge_into(i, item, count);
                rs_cb_pi_item_free(item);
                return;
            }
            i += 1;
        }
        if count_g() >= MAX_PARTY_INVENTORY {
            rs_cb_pi_item_free(item);
            return;
        }
        let n = count_g();
        (*inv(n)).item = item;
        (*inv(n)).count = count;
        party_inventory_count = n + 1;
        if sort_ != 0 {
            sort(addr_of_mut!(party_inventory) as *mut party_inventory_entry, count_g());
        }
    }

    unsafe fn add_type(type_: i32, count_in: i32, charges: i32, sort_: i32) {
        self::count(C_ADD_TYPE);
        if type_ < 0 || type_ >= num_item_types {
            return;
        }
        let t = item_type_at(type_);
        let mut count = count_in;
        if count <= 0 {
            return;
        }
        let ce = charge_effect(t);
        if !ce.is_null() && (*ce).max_charges > 1 {
            count = 1;
        }

        let mut i = 0;
        while i < count_g() {
            if (*(*inv(i)).item).type_ == t {
                if rs_cb_pi_item_type_is_stackable(t) {
                    (*inv(i)).count = (*inv(i)).count.wrapping_add(count);
                    return;
                }
                let item = (*inv(i)).item;
                let ce = charge_effect((*item).type_);
                if ce.is_null() {
                    return;
                }
                (*item).charges = (*item).charges.wrapping_add(if charges >= 0 { charges } else { (*ce).max_charges });
                let e = (*inv(i)).item;
                let m = (*charge_effect((*e).type_)).max_charges;
                clamp_charges(e, m);
                return;
            }
            i += 1;
        }

        if count_g() >= MAX_PARTY_INVENTORY {
            return;
        }
        let item = rs_cb_pi_item_create(type_);
        if item.is_null() {
            return;
        }
        let n = count_g();
        (*inv(n)).item = item;
        (*inv(n)).count = count;
        if !charge_effect((*item).type_).is_null() {
            (*(*inv(n)).item).charges = if charges >= 0 { charges } else { (*charge_effect((*item).type_)).max_charges };
            let m = (*charge_effect((*item).type_)).max_charges;
            let e = (*inv(n)).item;
            clamp_charges(e, m);
        } else {
            (*(*inv(n)).item).charges = 0;
        }
        party_inventory_count = n + 1;
        if sort_ != 0 {
            sort(addr_of_mut!(party_inventory) as *mut party_inventory_entry, count_g());
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_add_type(type_: i32, count: i32, charges: i32, sort_: i32) {
        add_type(type_, count, charges, sort_)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_add_by_name(name: *const c_char, count: i32, charges: i32, sort_: i32) {
        self::count(C_ADD_BY_NAME);
        let t = rs_cb_pi_item_type_find(name);
        if t >= 0 {
            add_type(t, count, charges, sort_);
        }
    }

    unsafe fn remove(slot: i32, free_item: bool, sort_: i32) {
        self::count(C_REMOVE);
        if free_item {
            rs_cb_pi_item_free((*inv(slot)).item);
        }
        let next = slot.wrapping_add(1);
        if count_g() > next {
            let n = count_g().wrapping_sub(next) as isize as usize;
            core::ptr::copy(inv(next), inv(slot), n);
        }
        party_inventory_count = count_g().wrapping_sub(1);
        if sort_ != 0 {
            sort(addr_of_mut!(party_inventory) as *mut party_inventory_entry, count_g());
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_remove(slot: i32, free_item: bool, sort_: i32) {
        remove(slot, free_item, sort_)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_clear() {
        self::count(C_CLEAR);
        let mut i = 0;
        while i < count_g() {
            rs_cb_pi_item_free((*inv(i)).item);
            i += 1;
        }
        party_inventory_count = 0;
    }

    // ---- Using items -------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_character_use_inventory_item(c: *mut u8, entry: *mut party_inventory_entry, target_handle: i32, point: *mut c_void, arg: i32) -> bool {
        self::count(C_USE_INVENTORY_ITEM);
        if (*(*entry).item).charges <= 0 || charge_effect((*(*entry).item).type_).is_null() {
            return false;
        }
        if !rs_cb_pi_species_can_use_item(c, (*entry).item) {
            return false;
        }

        let t = (*(*entry).item).type_;
        rs_cb_pi_spell_cast_execute(c, (*charge_effect(t)).spell, target_handle, point, arg, t as usize as u32 as i32, 5, 0);

        let ce = charge_effect((*(*entry).item).type_);
        let remove_it;
        if (*ce).disposable >= 1.0f32 {
            if rs_cb_pi_item_type_is_stackable((*(*entry).item).type_) {
                (*entry).count = (*entry).count.wrapping_sub(1);
                remove_it = (*entry).count <= 0;
            } else {
                let item = (*entry).item;
                (*item).charges = (*item).charges.wrapping_sub(1);
                remove_it = (*(*entry).item).charges <= 0;
            }
        } else {
            let mut broke = false;
            if (*ce).disposable > 0.0f32 {
                let r = rs_cb_pi_frand();
                if r < (*charge_effect((*(*entry).item).type_)).disposable {
                    broke = true;
                }
            }
            if !broke {
                let item = (*entry).item;
                (*item).charges = (*item).charges.wrapping_sub(1);
            }
            remove_it = broke;
        }
        if remove_it {
            let slot = ((entry as i64).wrapping_sub(addr_of!(party_inventory) as i64) >> 4) as i32;
            remove(slot, true, 1);
        }
        true
    }

    // ---- Lookups -----------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_find_type(t: *mut u8) -> i32 {
        self::count(C_FIND_TYPE);
        let mut i = 0;
        while i < count_g() {
            if (*(*inv(i)).item).type_ == t {
                return i;
            }
            i += 1;
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_character_has_equipped_type(c: *mut u8, t: *mut u8) -> bool {
        self::count(C_HAS_EQUIPPED_TYPE);
        for i in 0..10 {
            let e = *equipment(c, i);
            if !e.is_null() && (*e).type_ == t {
                return true;
            }
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_party_inventory_find_type_index(type_: i32) -> i32 {
        self::count(C_FIND_TYPE_INDEX);
        let mut i = 0;
        while i < count_g() {
            if type_index((*(*inv(i)).item).type_) == type_ as i64 {
                return i;
            }
            i += 1;
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_equipment_clear(eq: *mut *mut item_info) {
        self::count(C_EQUIPMENT_CLEAR);
        if !eq.is_null() {
            core::ptr::write_bytes(eq, 0, 10);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_equipment_free(eq: *mut *mut item_info) {
        self::count(C_EQUIPMENT_FREE);
        if eq.is_null() {
            return;
        }
        for i in 0..10 {
            let p = eq.add(i);
            if !(*p).is_null() {
                rs_cb_pi_item_free(*p);
                *p = null_mut();
            }
        }
    }

    // ---- Equipping ---------------------------------------------------------------------------------------------------

    /// `tex[k]` of `char *PTR32 *tex`: a 4-byte pointer, zero-extended.
    #[inline(always)]
    unsafe fn tex_at(tex: *const u32, k: usize) -> *const c_char {
        *tex.add(k) as usize as *const c_char
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_character_equip_item(out_old1: *mut *mut item_info, out_old2: *mut *mut item_info, c: *mut u8, slot: i32, item: *mut item_info) {
        self::count(C_EQUIP_ITEM);
        *out_old1 = null_mut();
        *out_old2 = null_mut();
        if item.is_null() {
            return;
        }
        if rd::<i32>(c, CH_TYPE) == 7 && (!rs_cb_pi_item_is_identified(item) || !rs_cb_pi_item_is_identified(item)) {
            return;
        }

        let body = *equipment(c, 7);
        let heavy = rs_cb_pi_is_main_hero(c) != 0 && !body.is_null() && slot_of((*body).type_) == ITEM_SLOT_HEAVY;

        let change_model = if rs_cb_pi_is_main_hero(c) != 0 {
            let s = slot_of((*item).type_);
            ((s == ITEM_SLOT_TORSO || s == ITEM_SLOT_LEGS) && heavy) || (s == ITEM_SLOT_HEAVY && !heavy)
        } else {
            false
        };

        let unequip = |s: i32| unsafe { unequip_slot(c, s, false) };
        // The case with a partner slot: the first one taken off goes in *out_old1; when it was empty the partner's
        // item does instead.
        let pair = |a: i32, b: i32| unsafe {
            *out_old1 = unequip(a);
            if !(*out_old1).is_null() {
                *out_old2 = unequip(b);
            } else {
                *out_old1 = unequip(b);
                *out_old2 = null_mut();
            }
        };
        match slot_of((*item).type_) {
            ITEM_SLOT_NECK => {
                *out_old1 = unequip(0);
                *out_old2 = null_mut();
            }
            ITEM_SLOT_HANDS => {
                *out_old1 = unequip(3);
                *out_old2 = null_mut();
            }
            ITEM_SLOT_FEET => {
                *out_old1 = unequip(4);
                *out_old2 = null_mut();
            }
            ITEM_SLOT_FINGER | ITEM_SLOT_WEAPON => {
                *out_old1 = unequip(slot);
                *out_old2 = null_mut();
            }
            ITEM_SLOT_SHIELD => {
                *out_old1 = unequip(6);
                let w = *equipment(c, 5);
                if !w.is_null() && slot_of((*w).type_) == ITEM_SLOT_TWO_HANDED {
                    if !(*out_old1).is_null() {
                        *out_old2 = unequip(5);
                    } else {
                        *out_old1 = unequip(5);
                        *out_old2 = null_mut();
                    }
                } else {
                    *out_old2 = null_mut();
                }
            }
            ITEM_SLOT_TORSO => {
                *out_old1 = unequip(7);
                *out_old2 = null_mut();
            }
            ITEM_SLOT_LEGS => {
                *out_old1 = unequip(8);
                let b = *equipment(c, 7);
                if !b.is_null() && slot_of((*b).type_) == ITEM_SLOT_HEAVY {
                    if !(*out_old1).is_null() {
                        *out_old2 = unequip(7);
                    } else {
                        *out_old1 = unequip(7);
                        *out_old2 = null_mut();
                    }
                } else {
                    *out_old2 = null_mut();
                }
            }
            ITEM_SLOT_HEAVY => pair(7, 8),
            ITEM_SLOT_TWO_HANDED => pair(5, 6),
            _ => {
                *out_old1 = null_mut();
                *out_old2 = null_mut();
                return;
            }
        }

        *equipment(c, slot) = item;

        if rs_cb_pi_is_main_hero(c) != 0 {
            if change_model {
                match species(c) {
                    SPECIES_JOSEPH | SPECIES_JEKHAR | SPECIES_FLECE => rs_cb_pi_apply_hero_model(c, (!heavy) as i32),
                    SPECIES_ROSALIND => rs_cb_pi_apply_hero_model(c, 0),
                    _ => {}
                }
            } else if kind_of((*item).type_) == 1 {
                let t = (*item).type_;
                let mut tex: *const u32 = core::ptr::null();
                let s = slot_of(t);
                // armour_textures[heavy][species]: 4 PTR32 names; the index is the int species, sign-extended.
                let row = |h: usize| -> *const u32 {
                    (t.add(IT_ARMOUR_TEXTURES) as *const u32).wrapping_offset((h as isize * 4 + species(c) as isize) * 4)
                };
                match s {
                    ITEM_SLOT_TORSO | ITEM_SLOT_LEGS | ITEM_SLOT_HEAVY => tex = row(heavy as usize),
                    ITEM_SLOT_HANDS | ITEM_SLOT_FEET => tex = row(0),
                    _ => {}
                }
                match slot_of(t) {
                    ITEM_SLOT_HEAVY => {
                        rs_cb_pi_set_underwear_textures(c, 3, tex_at(tex, 3));
                        rs_cb_pi_set_underwear_textures(c, 1, tex_at(tex, 0));
                        rs_cb_pi_set_underwear_textures(c, 0, tex_at(tex, 2));
                        rs_cb_pi_set_underwear_textures(c, 2, tex_at(tex, 1));
                    }
                    ITEM_SLOT_TORSO => {
                        rs_cb_pi_set_underwear_textures(c, 1, tex_at(tex, 0));
                        rs_cb_pi_set_underwear_textures(c, 0, tex_at(tex, 2));
                        rs_cb_pi_set_underwear_textures(c, 2, tex_at(tex, 1));
                    }
                    ITEM_SLOT_LEGS => rs_cb_pi_set_underwear_textures(c, 3, tex_at(tex, 0)),
                    ITEM_SLOT_FEET => rs_cb_pi_set_underwear_textures(c, 4, tex_at(tex, 0)),
                    ITEM_SLOT_HANDS => {
                        if rd::<u32>(c, CH_FLAGS) & CF_ALT_ARMOUR_TEXTURE != 0 {
                            if species(c) == SPECIES_JOSEPH {
                                rs_cb_pi_set_underwear_textures(c, 5, tex_at(tex, 1));
                            } else {
                                rs_cb_pi_set_underwear_textures(c, 5, tex_at(tex, 0));
                            }
                        } else {
                            rs_cb_pi_set_underwear_textures(c, 5, tex_at(tex, 0));
                        }
                    }
                    _ => {}
                }
            }
        }

        if kind_of((*item).type_) == 0 {
            rs_cb_pi_load_party_anims(rd(c, CH_INFO), rd((*item).type_, IT_WEAPON_CLASS), true, 0);
        }

        if cur_level_index != -1 && cur_level_index != 4 {
            for i in 0..9 {
                let level = rd::<i8>((*item).type_, IT_STATUS_EFFECTS + i as usize) as i32;
                if level >= 0 {
                    let m = if level == 0 {
                        rs_cb_pi_status_effect_modifier(i, rd::<i16>(c, CH_LEVEL) as i32)
                    } else {
                        rs_cb_pi_status_effect_modifier(i, level)
                    };
                    rs_cb_pi_status_effect_add_from_item(c, i, item, m);
                }
            }
        }

        let anim: *const c_char = rd((*item).type_, IT_ANIMATION);
        if !anim.is_null() && rd::<i32>(c, CH_TYPE) != 9 {
            (*item).unk0c = rs_cb_pi_equip_item_fx(rd(c, CH_HANDLE), (*item).type_);
        } else {
            (*item).unk0c = -1;
        }
    }

    unsafe fn unequip_slot(c: *mut u8, slot: i32, update_model: bool) -> *mut item_info {
        self::count(C_UNEQUIP_SLOT);
        let p = equipment(c, slot);
        let item = *p;
        *p = null_mut();
        if item.is_null() {
            return null_mut();
        }

        if update_model && rs_cb_pi_is_main_hero(c) != 0 {
            match slot_of((*item).type_) {
                ITEM_SLOT_TORSO => {
                    rs_cb_pi_set_underwear_textures(c, 1, core::ptr::null());
                    rs_cb_pi_set_underwear_textures(c, 0, core::ptr::null());
                    rs_cb_pi_set_underwear_textures(c, 2, core::ptr::null());
                }
                ITEM_SLOT_LEGS => rs_cb_pi_set_underwear_textures(c, 3, core::ptr::null()),
                ITEM_SLOT_FEET => rs_cb_pi_set_underwear_textures(c, 4, core::ptr::null()),
                ITEM_SLOT_HANDS => rs_cb_pi_set_underwear_textures(c, 5, core::ptr::null()),
                ITEM_SLOT_HEAVY => match species(c) {
                    SPECIES_JOSEPH | SPECIES_JEKHAR | SPECIES_FLECE | SPECIES_ROSALIND => rs_cb_pi_apply_hero_model(c, 0),
                    _ => {}
                },
                _ => {}
            }
        }

        for i in 0..2 {
            let m: *const item_stat_mod = rd((*item).type_, IT_STAT_MODS + i * 8);
            if !m.is_null() {
                match (*m).stat {
                    0 => {
                        let max = rs_cb_pi_get_max_stat(c, 0);
                        if maths::hp_over_max(max, rd::<f32>(c, CH_HP)) {
                            wr::<f32>(c, CH_HP, max as f32);
                        }
                    }
                    1 => {
                        let max = rs_cb_pi_get_max_stat(c, 1);
                        if rd::<i16>(c, CH_AP) as i32 > max {
                            wr::<i16>(c, CH_AP, max as i16);
                        }
                    }
                    _ => {}
                }
            }
        }

        if (*item).unk0c != -1 {
            rs_cb_pi_fx_stop((*item).unk0c);
            (*item).unk0c = -1;
        }
        item
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_unequip_slot(c: *mut u8, slot: i32, update_model: bool) -> *mut item_info {
        unequip_slot(c, slot, update_model)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_character_find_equipped_type(c: *mut u8, t: *mut u8) -> i32 {
        self::count(C_FIND_EQUIPPED_TYPE);
        for i in 0..10 {
            let e = *equipment(c, i);
            if !e.is_null() && (*e).type_ == t {
                return i;
            }
        }
        -1
    }

    unsafe fn same_type(a: *mut item_info, b: *mut item_info) -> i32 {
        self::count(C_SAME_TYPE);
        if a.is_null() || b.is_null() {
            return 0;
        }
        ((*a).type_ == (*b).type_) as i32
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_items_same_type(a: *mut item_info, b: *mut item_info) -> i32 {
        same_type(a, b)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_character_use_equipped_item(c: *mut u8, slot: i32, target_handle: i32, point: *mut c_void, arg: i32) -> bool {
        self::count(C_USE_EQUIPPED_ITEM);
        let item = *equipment(c, slot);
        if item.is_null() || (*item).charges <= 0 || charge_effect((*item).type_).is_null() {
            return false;
        }

        rs_cb_pi_spell_cast_execute(c, (*charge_effect((*item).type_)).spell, target_handle, point, arg, (*item).type_ as usize as u32 as i32, 5, 0);

        let ce = charge_effect((*item).type_);
        if (*ce).disposable >= 1.0f32 {
            (*item).charges = (*item).charges.wrapping_sub(1);
            if (*item).charges > 0 {
                return true;
            }
        } else if (*ce).disposable <= 0.0f32 || !(rs_cb_pi_frand() < (*charge_effect((*item).type_)).disposable) {
            (*item).charges = (*item).charges.wrapping_sub(1);
            return true;
        }
        rs_cb_pi_item_free(unequip_slot(c, slot, true));
        true
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_character_wearing_servant_disguise(c: *mut u8) -> bool {
        self::count(C_SERVANT_DISGUISE);
        for i in 0..9 {
            let name = *(addr_of!(servant_disguise_items) as *const *const c_char).add(i as usize);
            if !name.is_null() {
                let it = *equipment(c, i);
                if it.is_null() || type_index((*it).type_) != rs_cb_pi_item_type_find(name) as i64 {
                    return false;
                }
            }
        }
        true
    }

    // ---- The console command ---------------------------------------------------------------------------------------

    /// Copies a NUL-terminated byte string; returns the position after it (before the NUL).
    unsafe fn put(dst: *mut u8, at: usize, s: &[u8]) -> usize {
        core::ptr::copy_nonoverlapping(s.as_ptr(), dst.add(at), s.len());
        at + s.len()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_cmd_add_gold() {
        self::count(C_CMD_ADD_GOLD);
        if calling_a_command_function != 0 {
            rs_cb_pi_process_command(ARG_INT); console_stop!();
            party_gold = party_gold.wrapping_add(command_argument_int);
            // sprintf(string_buffer, "Added %d gold to party.", command_argument_int)
            let buf = addr_of_mut!(string_buffer) as *mut u8;
            let mut digits = [0u8; 12];
            let n = maths::fmt_int(command_argument_int, &mut digits);
            let mut at = put(buf, 0, b"Added ");
            at = put(buf, at, &digits[..n]);
            at = put(buf, at, b" gold to party.");
            *buf.add(at) = 0;
            rs_cb_pi_print_to_console(buf as *const c_char, 0);
        }
        if doing_help_for_comand != 0 {
            rs_cb_pi_print_to_console(b"Usage: add_gold <amount of gold>\0".as_ptr() as *const c_char, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn inverse_of_41() {
        assert_eq!(41u64.wrapping_mul(INV41), 1);
        let base = 0x1000_0000usize;
        for k in [0i64, 1, 2, 40, 520, -1] {
            assert_eq!(item_type_index((base as i64 + k * 0x148) as usize, base), k);
        }
    }

    #[test]
    fn order_never_zero() {
        assert_eq!(order(3, 3, 1, 1), 1);
        assert_eq!(order(2, 3, 1, 1), -1);
        assert_eq!(order(9, 3, 0, 1), -1);
        assert_eq!(order(1, 3, 2, 1), 1);
    }

    #[test]
    fn hp_clamp_in_double() {
        // 16777219 rounds to 16777220.0f: in f32 the test would be false, in double it is true.
        assert!(hp_over_max(16777219, 16777220.0));
        assert!(!hp_over_max(16777217, 16777216.0));
        assert!(!hp_over_max(5, f32::NAN));
    }

    #[test]
    fn fmt_int_matches_printf() {
        let mut b = [0u8; 12];
        for (v, s) in [(0, "0"), (7, "7"), (-42, "-42"), (i32::MAX, "2147483647"), (i32::MIN, "-2147483648")] {
            let n = fmt_int(v, &mut b);
            assert_eq!(&b[..n], s.as_bytes());
        }
    }
}
