// engine/rust/party_inventory_rust.h - the Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/party_inventory.md,
// 2026-12-13): the party inventory unit (game/unnamed_party_inventory_0x46b460.cpp) also written in Rust
// (src/rust/pathfinding/src/party_inventory.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_PARTY_INVENTORY (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_PARTY_INVENTORY each of the unit's 30 functions (all but the static initialiser pair of ccmd_add_gold)
// sits in a window that renames its definition to cpp_<name>; the calls inside the bodies keep the public names, which
// modern/rust_party_inventory.cpp defines (forwarding to the Rust export rs_<name>, or with RUST_PARTY_INVENTORY_CHECK
// running both sides for the check-mode functions). The unit has no member functions, so no derived class is needed.
//
// The data stays C++'s (party_inventory, party_gold, party_inventory_count, servant_disguise_items, the two unread
// category tables); the Rust reaches it by its plain names, and also reads item_types, num_item_types, cur_level_index
// and the console globals. Every call out of the unit goes through the extern "C" shims rs_cb_pi_* of the glue, except
// qsort, which the Rust calls in the C runtime directly (the same qsort as the C++, so ties sort the same). The Rust
// reads ItemType, Character, char_info and item_obj through byte offsets; the asserts below hold those numbers (64-bit),
// and party_inventory.rs carries the same ones. item_info, party_inventory_entry, item_charge_effect, item_stat_mod and
// shop_item are #[repr(C)] mirrors there.
#ifndef ENGINE_RUST_PARTY_INVENTORY_RUST_H
#define ENGINE_RUST_PARTY_INVENTORY_RUST_H

#include <stddef.h>
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "levelscripts/level_scripts.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(offsetof(Character, type) == 0x18 && offsetof(Character, handle) == 0x90
              && offsetof(Character, flags) == 0x340 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, ap) == 0x662 && offsetof(Character, level) == 0x664
              && offsetof(Character, info) == 0x788 && offsetof(Character, equipment) == 0x7c8,
              "party_inventory_rust: Character");
static_assert(offsetof(char_info, species) == 0x20, "party_inventory_rust: char_info");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, kind) == 0x8 && offsetof(ItemType, animation) == 0x20
              && offsetof(ItemType, slot) == 0x2c && offsetof(ItemType, stat_mods) == 0x70
              && offsetof(ItemType, status_effects) == 0x80 && offsetof(ItemType, charge_effect) == 0x90
              && offsetof(ItemType, armour_textures) == 0xa8 && offsetof(ItemType, weapon_class) == 0xc8
              && sizeof(item_types[0].armour_textures[0][0][0]) == 4,
              "party_inventory_rust: ItemType");
static_assert(sizeof(item_info) == 0x18 && offsetof(item_info, type) == 8 && offsetof(item_info, charges) == 0x10
              && offsetof(item_info, _unk0c) == 0x14, "party_inventory_rust: item_info");
static_assert(sizeof(party_inventory_entry) == 0x10 && offsetof(party_inventory_entry, item) == 8,
              "party_inventory_rust: party_inventory_entry");
static_assert(sizeof(item_charge_effect) == 0x18 && offsetof(item_charge_effect, max_charges) == 4
              && offsetof(item_charge_effect, disposable) == 0x14 && sizeof(item_stat_mod) == 8,
              "party_inventory_rust: item_charge_effect / item_stat_mod");
static_assert(sizeof(shop_item) == 8, "party_inventory_rust: shop_item");
static_assert(offsetof(item_obj, item) == 0xa8 && offsetof(item_obj, count) == 0xb0
              && offsetof(item_obj, level_item) == 0xb4, "party_inventory_rust: item_obj");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it.
#define RS_PI_COUNT 30

// The C++ bodies (the unit under RUST_PARTY_INVENTORY).
int  cpp_party_inventory_find_next_in_category(int start, int category, party_inventory_entry *list, int count);
int  cpp_shop_inventory_find_next_in_category(int start, int category, shop_item *list, int count);
int  cpp_party_inventory_compare(const void *a, const void *b);
int  cpp_shop_inventory_compare(const void *a, const void *b);
int  cpp_party_inventory_find_first_in_category(int category, party_inventory_entry *list, int count);
int  cpp_shop_inventory_find_first_in_category(int category, shop_item *list, int count);
int  cpp_item_type_shop_category(int type);
void cpp_party_inventory_sort(party_inventory_entry *inv, int count);
void cpp_shop_inventory_sort(shop_item *list, int count);
void cpp_party_inventory_reset();
void cpp_party_inventory_zero_count();
void cpp_item_obj_pickup(item_obj *it, int sort);
void cpp_party_inventory_add_item(item_info *item, int count, int sort);
void cpp_party_inventory_add_type(int type, int count, int charges, int sort);
void cpp_party_inventory_add_by_name(const char *name, int count, int charges, int sort);
void cpp_party_inventory_remove(int slot, bool free_item, int sort);
void cpp_party_inventory_clear();
bool cpp_character_use_inventory_item(Character *c, party_inventory_entry *entry, int target_handle, void *point, int arg);
int  cpp_party_inventory_find_type(ItemType *type);
bool cpp_character_has_equipped_type(Character *c, ItemType *type);
int  cpp_party_inventory_find_type_index(int type);
void cpp_equipment_clear(item_info **equipment);
void cpp_equipment_free(item_info **equipment);
void cpp_character_equip_item(item_info **out_old1, item_info **out_old2, Character *c, int slot, item_info *item);
item_info *cpp_character_unequip_slot(Character *c, int slot, bool update_model);
int  cpp_character_find_equipped_type(Character *c, ItemType *type);
int  cpp_items_same_type(item_info *a, item_info *b);
bool cpp_character_use_equipped_item(Character *c, int slot, int target_handle, void *point, int arg);
bool cpp_character_wearing_servant_disguise(Character *c);
void cpp_cmd_add_gold();

// The Rust exports (src/rust/pathfinding/src/party_inventory.rs).
extern "C" {
extern unsigned long long rs_party_inventory_counters[RS_PI_COUNT];
int  rs_party_inventory_find_next_in_category(int start, int category, party_inventory_entry *list, int count);
int  rs_shop_inventory_find_next_in_category(int start, int category, shop_item *list, int count);
int  rs_party_inventory_compare(const void *a, const void *b);
int  rs_shop_inventory_compare(const void *a, const void *b);
int  rs_party_inventory_find_first_in_category(int category, party_inventory_entry *list, int count);
int  rs_shop_inventory_find_first_in_category(int category, shop_item *list, int count);
int  rs_item_type_shop_category(int type);
void rs_party_inventory_sort(party_inventory_entry *inv, int count);
void rs_shop_inventory_sort(shop_item *list, int count);
void rs_party_inventory_reset();
void rs_party_inventory_zero_count();
void rs_item_obj_pickup(item_obj *it, int sort);
void rs_party_inventory_add_item(item_info *item, int count, int sort);
void rs_party_inventory_add_type(int type, int count, int charges, int sort);
void rs_party_inventory_add_by_name(const char *name, int count, int charges, int sort);
void rs_party_inventory_remove(int slot, bool free_item, int sort);
void rs_party_inventory_clear();
bool rs_character_use_inventory_item(Character *c, party_inventory_entry *entry, int target_handle, void *point, int arg);
int  rs_party_inventory_find_type(ItemType *type);
bool rs_character_has_equipped_type(Character *c, ItemType *type);
int  rs_party_inventory_find_type_index(int type);
void rs_equipment_clear(item_info **equipment);
void rs_equipment_free(item_info **equipment);
void rs_character_equip_item(item_info **out_old1, item_info **out_old2, Character *c, int slot, item_info *item);
item_info *rs_character_unequip_slot(Character *c, int slot, bool update_model);
int  rs_character_find_equipped_type(Character *c, ItemType *type);
int  rs_items_same_type(item_info *a, item_info *b);
bool rs_character_use_equipped_item(Character *c, int slot, int target_handle, void *point, int arg);
bool rs_character_wearing_servant_disguise(Character *c);
void rs_cmd_add_gold();
}

#endif
