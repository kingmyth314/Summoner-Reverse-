// engine/rust/items_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/items.md, 2026-12-14):
// the item types and item records unit (game/items.cpp) also written in Rust (src/rust/pathfinding/src/items.rs), for
// the 64-bit player build only. Not original source. Used only with RUST_ITEMS (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//
// With RUST_ITEMS 29 of the unit's 31 functions sit in a window that renames their definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_items.cpp defines (forwarding to the Rust export
// rs_<name>, or with RUST_ITEMS_CHECK running both sides for the check-mode functions). Left in C++:
// materials_parse_table and items_parse_table (a TextFile local, whose destructor closes the file), and the static
// initialisers. The unit has no member functions, so no derived class is needed.
//
// The data stays C++'s (item_types, num_item_types, item_records, item_free_list, items_num_allocated,
// items_alloc_pool and its buffer, ring_info_text, the name and localize slot tables); the Rust reaches it by its plain
// names, and also reads game_flags, resolution_index, localize_strings, skill_table, spell_display_names, living_list
// and living_list_inactive. Every call out of the unit goes through the extern "C" shims rs_cb_it_* of the glue,
// except the C runtime's string functions, _stricmp, sprintf and printf, which the Rust calls directly (the same CRT
// symbols the C++ calls). The asserts below hold the byte offsets the Rust uses (64-bit); items.rs carries the same.
#ifndef ENGINE_RUST_ITEMS_RUST_H
#define ENGINE_RUST_ITEMS_RUST_H

#include <stddef.h>
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(offsetof(Character, type) == 0x18 && offsetof(Character, flags) == 0x340
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, info) == 0x788
              && offsetof(Character, attachments[0].item_type) == 0x7a0 && offsetof(Character, equipment) == 0x7c8,
              "items_rust: Character");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, anim_class_mask) == 0x30,
              "items_rust: char_info");
static_assert(sizeof(skill_info) == 0x48 && offsetof(skill_info, name) == 0, "items_rust: skill_info");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, kind) == 0x8 && offsetof(ItemType, mesh) == 0x18
              && offsetof(ItemType, value) == 0x28 && offsetof(ItemType, slot) == 0x2c
              && offsetof(ItemType, skill_mods) == 0x30 && offsetof(ItemType, resist_mods) == 0x50
              && offsetof(ItemType, stat_mods) == 0x70 && offsetof(ItemType, status_effects) == 0x80
              && offsetof(ItemType, charge_effect) == 0x90 && offsetof(ItemType, flags) == 0x98
              && offsetof(ItemType, restricted) == 0xa3 && offsetof(ItemType, damage) == 0xa8
              && offsetof(ItemType, weapon_skill) == 0xac && offsetof(ItemType, speed) == 0xb0
              && offsetof(ItemType, weight) == 0xb8 && offsetof(ItemType, weapon_class) == 0xc8
              && offsetof(ItemType, weapon_triggered_effect) == 0xd8 && offsetof(ItemType, armour_speed) == 0x128
              && offsetof(ItemType, armour_weight) == 0x12c && offsetof(ItemType, protection) == 0x130
              && offsetof(ItemType, armour_triggered_effect) == 0x138 && offsetof(ItemType, description) == 0x140,
              "items_rust: ItemType");
static_assert(offsetof(weapon_info, flags) == 2, "items_rust: weapon_info");
static_assert(sizeof(item_info) == 0x18 && offsetof(item_info, type) == 8 && offsetof(item_info, charges) == 0x10
              && offsetof(item_info, _unk0c) == 0x14, "items_rust: item_info");
static_assert(sizeof(item_charge_effect) == 0x18 && offsetof(item_charge_effect, max_charges) == 4
              && offsetof(item_charge_effect, disposable) == 0x14 && sizeof(item_mod) == 8
              && sizeof(item_stat_mod) == 8 && offsetof(item_triggered_effect, spell) == 0,
              "items_rust: item_charge_effect / item_mod / item_stat_mod / item_triggered_effect");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it.
#define RS_IT_COUNT 29
// The counter slots: the functions, then one event (C_EV_SPLIT16 in items.rs: gr_split_str returned 16 lines).
#define RS_IT_SLOTS 30

// The C++ bodies (the unit under RUST_ITEMS).
void cpp_items_init();
void cpp_item_types_free();
void cpp_item_types_reset_identified();
void cpp_items_init_pool();
void cpp_item_free(item_info *item);
item_info *cpp_item_create(int type);
item_info *cpp_item_create_by_name(const char *name);
item_info *cpp_item_create_weapon(int type);
item_info *cpp_item_alloc();
item_info *cpp_item_create_armor(int type);
item_info *cpp_item_create_misc(int type);
item_info *cpp_item_create_misc_by_name(const char *name);
int  cpp_item_type_find(const char *name);
int  cpp_item_type_find_by_hash(int hash);
bool cpp_weapon_is_ranged(weapon_info *w);
bool cpp_item_type_is_stackable(ItemType *type);
bool cpp_character_can_equip_item(Character *c, item_info *item);
bool cpp_character_meets_item_requirements(Character *c, ItemType *type);
bool cpp_item_can_destroy(item_info *item);
bool cpp_item_is_identified(item_info *item);
bool cpp_item_type_is_identified(ItemType *type);
bool cpp_item_has_magic_info(item_info *item);
bool cpp_character_species_can_use_item(Character *c, item_info *item);
bool cpp_character_species_can_use_type(Character *c, ItemType *type);
char *cpp_ring_format_info(item_info *item);
void cpp_items_level_load();
void cpp_items_level_unload();
void cpp_item_get_display_name(char *buf, ItemType *type);
int  cpp_hero_model_index(const char *name);

// The Rust exports (src/rust/pathfinding/src/items.rs).
extern "C" {
extern unsigned long long rs_items_counters[RS_IT_SLOTS];
void rs_items_init();
void rs_item_types_free();
void rs_item_types_reset_identified();
void rs_items_init_pool();
void rs_item_free(item_info *item);
item_info *rs_item_create(int type);
item_info *rs_item_create_by_name(const char *name);
item_info *rs_item_create_weapon(int type);
item_info *rs_item_alloc();
item_info *rs_item_create_armor(int type);
item_info *rs_item_create_misc(int type);
item_info *rs_item_create_misc_by_name(const char *name);
int  rs_item_type_find(const char *name);
int  rs_item_type_find_by_hash(int hash);
bool rs_weapon_is_ranged(weapon_info *w);
bool rs_item_type_is_stackable(ItemType *type);
bool rs_character_can_equip_item(Character *c, item_info *item);
bool rs_character_meets_item_requirements(Character *c, ItemType *type);
bool rs_item_can_destroy(item_info *item);
bool rs_item_is_identified(item_info *item);
bool rs_item_type_is_identified(ItemType *type);
bool rs_item_has_magic_info(item_info *item);
bool rs_character_species_can_use_item(Character *c, item_info *item);
bool rs_character_species_can_use_type(Character *c, ItemType *type);
char *rs_ring_format_info(item_info *item);
void rs_items_level_load();
void rs_items_level_unload();
void rs_item_get_display_name(char *buf, ItemType *type);
int  rs_hero_model_index(const char *name);
}

#endif
