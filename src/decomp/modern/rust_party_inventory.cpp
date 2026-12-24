// The Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/party_inventory.md, 2026-12-13): the glue of the
// module party_inventory (game/unnamed_party_inventory_0x46b460.cpp) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_PARTY_INVENTORY. Not original code.
//
// --rust (RUST_PARTY_INVENTORY): each of the unit's 30 public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/party_inventory.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not
// called. The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_PARTY_INVENTORY_CHECK as well):
//   - the 6 trace-only functions run the C++ only: item_obj_pickup (the item object's virtual deinit, the save's level
//     item list), the two character_use_* (spell_cast_execute, frand), character_equip_item and character_unequip_slot
//     (the hero's model and textures, animation sets, status effects, item effects), cmd_add_gold (process_command
//     consumes the console arguments). Their test is the frame-by-frame state trace of the --rust build against the
//     plain build (docs/future/repeatable-runs.md) and the module's difftest (tools/rust-party_inventory-difftest.mjs).
//   - the 24 check-mode functions run both sides, the Rust first. Only the outermost entry compares (the depth guard
//     sends nested calls, such as the comparator from the C++ sort's qsort, straight to the C++ body, counted as C++
//     calls). The snapshot: for the pool functions (adding, removing, clearing, equipment_free) the whole inventory
//     list, its count, the gold, and the item pool (item_records, item_free_list, items_num_allocated: item_free and
//     item_create write nothing else); for the sorts the caller's list; for reset / zero_count the gold and the count;
//     for equipment_clear / equipment_free the ten slots. The rest only read. None of these calls another round-2
//     module (they call items.cpp's item_free, item_create, item_type_find, item_type_is_stackable and the C runtime's
//     qsort), so no other module's code runs inside this snapshot.
#if defined(RUST_PARTY_INVENTORY) && !defined(RUST_PARTY_INVENTORY_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/party_inventory.rs)

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "engine/rust/party_inventory_rust.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "vsdk/os/console.h"
#include "vsdk/math/vector.h"
// The pool functions' snapshot: the inventory list (8,336 bytes) and the item records (29,376) together exceed the
// default 32,768.
#define RG_SNAP_BYTES 49152
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_FIND_NEXT, F_SHOP_FIND_NEXT, F_COMPARE, F_SHOP_COMPARE, F_FIND_FIRST, F_SHOP_FIND_FIRST, F_SHOP_CATEGORY, F_SORT,
    F_SHOP_SORT, F_RESET, F_ZERO_COUNT, F_PICKUP, F_ADD_ITEM, F_ADD_TYPE, F_ADD_BY_NAME, F_REMOVE, F_CLEAR,
    F_USE_INVENTORY_ITEM, F_FIND_TYPE, F_HAS_EQUIPPED_TYPE, F_FIND_TYPE_INDEX, F_EQUIPMENT_CLEAR, F_EQUIPMENT_FREE,
    F_EQUIP_ITEM, F_UNEQUIP_SLOT, F_FIND_EQUIPPED_TYPE, F_SAME_TYPE, F_USE_EQUIPPED_ITEM, F_SERVANT_DISGUISE,
    F_CMD_ADD_GOLD, F_COUNT
};
static_assert(F_COUNT == RS_PI_COUNT, "rust_party_inventory: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "party_inventory_find_next_in_category", "shop_inventory_find_next_in_category", "party_inventory_compare",
    "shop_inventory_compare", "party_inventory_find_first_in_category", "shop_inventory_find_first_in_category",
    "item_type_shop_category", "party_inventory_sort", "shop_inventory_sort", "party_inventory_reset",
    "party_inventory_zero_count", "item_obj_pickup", "party_inventory_add_item", "party_inventory_add_type",
    "party_inventory_add_by_name", "party_inventory_remove", "party_inventory_clear", "character_use_inventory_item",
    "party_inventory_find_type", "character_has_equipped_type", "party_inventory_find_type_index", "equipment_clear",
    "equipment_free", "character_equip_item", "character_unequip_slot", "character_find_equipped_type",
    "items_same_type", "character_use_equipped_item", "character_wearing_servant_disguise", "cmd_add_gold",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 0, 1, 0,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_PARTY_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_pi_item_free(item_info *item) { item_free(item); }
item_info *rs_cb_pi_item_create(int type) { return item_create(type); }
int rs_cb_pi_item_type_find(const char *name) { return item_type_find(name); }
bool rs_cb_pi_item_type_is_stackable(ItemType *t) { return item_type_is_stackable(t); }
bool rs_cb_pi_item_is_identified(item_info *item) { return item_is_identified(item); }
bool rs_cb_pi_species_can_use_item(Character *c, item_info *item) { return character_species_can_use_item(c, item); }
#endif
const char *rs_cb_pi_level_item_name(int i) { return level_items[i].name; }
#ifndef RUST_PARTY_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_pi_level_item_remove(const char *name) { return savegame_state.level_item_remove(name); }
int rs_cb_pi_is_gold(item_obj *it) { return it->is_gold(); }
#endif
void rs_cb_pi_deinit(item_obj *it) { it->deinit(); }
#ifndef RUST_PARTY_INVENTORY_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_pi_spell_cast_execute(Character *c, int spell, int target, void *pos, int layer, int a, int source_type, int b)
{
    spell_cast_execute(c, spell, target, (vector3 *)pos, layer, a, source_type, b);
}
float rs_cb_pi_frand() { return frand(); }
int rs_cb_pi_is_main_hero(Character *c) { return c->is_main_hero(); }
void rs_cb_pi_apply_hero_model(Character *c, int heavy) { c->apply_hero_model(heavy); }
void rs_cb_pi_set_underwear_textures(Character *c, int part, const char *texture) { c->set_underwear_textures(part, texture); }
int rs_cb_pi_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
void rs_cb_pi_status_effect_add_from_item(Character *c, int status, item_info *item, float value)
{
    c->status_effect_add_from_item(status, item, value);
}
float rs_cb_pi_status_effect_modifier(int status, int level) { return status_effect_modifier(status, level); }
void rs_cb_pi_load_party_anims(char_info *info, int anim_class, bool load_sounds, int summon)
{
    characterinfo_load_party_anims(info, anim_class, load_sounds, summon);
}
int rs_cb_pi_equip_item_fx(int handle, ItemType *type) { return character_equip_item_fx(handle, type); }
void rs_cb_pi_fx_stop(int fx) { fx_stop(fx); }
void rs_cb_pi_process_command(int types) { process_command(types); }
void rs_cb_pi_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "party_inventory", F_COUNT, fn_names, rs_party_inventory_counters, fn_checked);

#ifdef RUST_PARTY_INVENTORY_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", NULL); }

void rust_party_inventory_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_COUNT; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust party_inventory: check mode (--rust-check): the party inventory unit's %d check-mode functions "
                    "run the Rust and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone",
                    k, F_COUNT - k);
        else
            exp_log("rust party_inventory: --rust: the party inventory unit's %d functions run in Rust", F_COUNT);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        break;
    }
}
#else
void rust_party_inventory_frame() {}
#endif // FIXED_BUILD

void rust_party_inventory_level_loaded() {}

#ifndef RUST_PARTY_INVENTORY_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

int party_inventory_find_next_in_category(int start, int category, party_inventory_entry *list, int count)
{
    return rs_party_inventory_find_next_in_category(start, category, list, count);
}
int shop_inventory_find_next_in_category(int start, int category, shop_item *list, int count)
{
    return rs_shop_inventory_find_next_in_category(start, category, list, count);
}
int party_inventory_compare(const void *a, const void *b) { return rs_party_inventory_compare(a, b); }
int shop_inventory_compare(const void *a, const void *b) { return rs_shop_inventory_compare(a, b); }
int party_inventory_find_first_in_category(int category, party_inventory_entry *list, int count)
{
    return rs_party_inventory_find_first_in_category(category, list, count);
}
int shop_inventory_find_first_in_category(int category, shop_item *list, int count)
{
    return rs_shop_inventory_find_first_in_category(category, list, count);
}
int item_type_shop_category(int type) { return rs_item_type_shop_category(type); }
void party_inventory_sort(party_inventory_entry *inv, int count) { rs_party_inventory_sort(inv, count); }
void shop_inventory_sort(shop_item *list, int count) { rs_shop_inventory_sort(list, count); }
void party_inventory_reset() { rs_party_inventory_reset(); }
void party_inventory_zero_count() { rs_party_inventory_zero_count(); }
void item_obj_pickup(item_obj *it, int sort) { rs_item_obj_pickup(it, sort); }
void party_inventory_add_item(item_info *item, int count, int sort) { rs_party_inventory_add_item(item, count, sort); }
void party_inventory_add_type(int type, int count, int charges, int sort) { rs_party_inventory_add_type(type, count, charges, sort); }
void party_inventory_add_by_name(const char *name, int count, int charges, int sort)
{
    rs_party_inventory_add_by_name(name, count, charges, sort);
}
void party_inventory_remove(int slot, bool free_item, int sort) { rs_party_inventory_remove(slot, free_item, sort); }
void party_inventory_clear() { rs_party_inventory_clear(); }
bool character_use_inventory_item(Character *c, party_inventory_entry *entry, int target_handle, void *point, int arg)
{
    return rs_character_use_inventory_item(c, entry, target_handle, point, arg);
}
int party_inventory_find_type(ItemType *type) { return rs_party_inventory_find_type(type); }
bool character_has_equipped_type(Character *c, ItemType *type) { return rs_character_has_equipped_type(c, type); }
int party_inventory_find_type_index(int type) { return rs_party_inventory_find_type_index(type); }
void equipment_clear(item_info **equipment) { rs_equipment_clear(equipment); }
void equipment_free(item_info **equipment) { rs_equipment_free(equipment); }
void character_equip_item(item_info **out_old1, item_info **out_old2, Character *c, int slot, item_info *item)
{
    rs_character_equip_item(out_old1, out_old2, c, slot, item);
}
item_info *character_unequip_slot(Character *c, int slot, bool update_model) { return rs_character_unequip_slot(c, slot, update_model); }
int character_find_equipped_type(Character *c, ItemType *type) { return rs_character_find_equipped_type(c, type); }
int items_same_type(item_info *a, item_info *b) { return rs_items_same_type(a, b); }
bool character_use_equipped_item(Character *c, int slot, int target_handle, void *point, int arg)
{
    return rs_character_use_equipped_item(c, slot, target_handle, point, arg);
}
bool character_wearing_servant_disguise(Character *c) { return rs_character_wearing_servant_disguise(c); }
void cmd_add_gold() { rs_cmd_add_gold(); }

#else // RUST_PARTY_INVENTORY_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
}
// What adding, removing and freeing items can write: the list, its count, the gold, and the item pool.
static void add_pool_state()
{
    RG_SNAP_VAR(&snap, party_inventory);
    RG_SNAP_VAR(&snap, party_inventory_count);
    RG_SNAP_VAR(&snap, party_gold);
    RG_SNAP_VAR(&snap, item_records);
    RG_SNAP_VAR(&snap, item_free_list);
    RG_SNAP_VAR(&snap, items_num_allocated);
}
static void ck_save() { rg_snap_save(&snap); }
static void ck_mid(rg_check *c)
{
    rg_snap_mid(&snap);
    M.cpp[c->f]++;
}
static void ck_end(rg_check *c)
{
    rg_snap_compare(&snap, c, true);
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}
unsigned long long rust_party_inventory_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// A read-only function returning a value: both sides, the results compared.
#define CK_PURE(F, T, ck, rs_call, cpp_call)                                                                             \
    do {                                                                                                                 \
        NESTED(F, cpp_call);                                                                                             \
        rg_check ck_;                                                                                                    \
        ck_begin(&ck_, F);                                                                                              \
        ck_save();                                                                                                       \
        T r = rs_call;                                                                                                   \
        ck_mid(&ck_);                                                                                                   \
        T k = cpp_call;                                                                                                  \
        ck(&ck_, "result", r, k);                                                                                       \
        ck_end(&ck_);                                                                                                   \
        return k;                                                                                                        \
    } while (0)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void item_obj_pickup(item_obj *it, int sort) { TRACE_ONLY(F_PICKUP, cpp_item_obj_pickup(it, sort)); }
bool character_use_inventory_item(Character *c, party_inventory_entry *entry, int target_handle, void *point, int arg)
{
    TRACE_ONLY(F_USE_INVENTORY_ITEM, cpp_character_use_inventory_item(c, entry, target_handle, point, arg));
}
void character_equip_item(item_info **out_old1, item_info **out_old2, Character *c, int slot, item_info *item)
{
    TRACE_ONLY(F_EQUIP_ITEM, cpp_character_equip_item(out_old1, out_old2, c, slot, item));
}
item_info *character_unequip_slot(Character *c, int slot, bool update_model)
{
    TRACE_ONLY(F_UNEQUIP_SLOT, cpp_character_unequip_slot(c, slot, update_model));
}
bool character_use_equipped_item(Character *c, int slot, int target_handle, void *point, int arg)
{
    TRACE_ONLY(F_USE_EQUIPPED_ITEM, cpp_character_use_equipped_item(c, slot, target_handle, point, arg));
}
void cmd_add_gold() { TRACE_ONLY(F_CMD_ADD_GOLD, cpp_cmd_add_gold()); }

// ---- The check-mode functions: read only ----------------------------------------------------------------------------

int party_inventory_find_next_in_category(int start, int category, party_inventory_entry *list, int count)
{
    CK_PURE(F_FIND_NEXT, int, rg_ck_i, rs_party_inventory_find_next_in_category(start, category, list, count),
            cpp_party_inventory_find_next_in_category(start, category, list, count));
}
int shop_inventory_find_next_in_category(int start, int category, shop_item *list, int count)
{
    CK_PURE(F_SHOP_FIND_NEXT, int, rg_ck_i, rs_shop_inventory_find_next_in_category(start, category, list, count),
            cpp_shop_inventory_find_next_in_category(start, category, list, count));
}
int party_inventory_compare(const void *a, const void *b)
{
    CK_PURE(F_COMPARE, int, rg_ck_i, rs_party_inventory_compare(a, b), cpp_party_inventory_compare(a, b));
}
int shop_inventory_compare(const void *a, const void *b)
{
    CK_PURE(F_SHOP_COMPARE, int, rg_ck_i, rs_shop_inventory_compare(a, b), cpp_shop_inventory_compare(a, b));
}
int party_inventory_find_first_in_category(int category, party_inventory_entry *list, int count)
{
    CK_PURE(F_FIND_FIRST, int, rg_ck_i, rs_party_inventory_find_first_in_category(category, list, count),
            cpp_party_inventory_find_first_in_category(category, list, count));
}
int shop_inventory_find_first_in_category(int category, shop_item *list, int count)
{
    CK_PURE(F_SHOP_FIND_FIRST, int, rg_ck_i, rs_shop_inventory_find_first_in_category(category, list, count),
            cpp_shop_inventory_find_first_in_category(category, list, count));
}
int item_type_shop_category(int type)
{
    CK_PURE(F_SHOP_CATEGORY, int, rg_ck_i, rs_item_type_shop_category(type), cpp_item_type_shop_category(type));
}
int party_inventory_find_type(ItemType *type)
{
    CK_PURE(F_FIND_TYPE, int, rg_ck_i, rs_party_inventory_find_type(type), cpp_party_inventory_find_type(type));
}
bool character_has_equipped_type(Character *c, ItemType *type)
{
    CK_PURE(F_HAS_EQUIPPED_TYPE, bool, rg_ck_i, rs_character_has_equipped_type(c, type), cpp_character_has_equipped_type(c, type));
}
int party_inventory_find_type_index(int type)
{
    CK_PURE(F_FIND_TYPE_INDEX, int, rg_ck_i, rs_party_inventory_find_type_index(type), cpp_party_inventory_find_type_index(type));
}
int character_find_equipped_type(Character *c, ItemType *type)
{
    CK_PURE(F_FIND_EQUIPPED_TYPE, int, rg_ck_i, rs_character_find_equipped_type(c, type), cpp_character_find_equipped_type(c, type));
}
int items_same_type(item_info *a, item_info *b)
{
    CK_PURE(F_SAME_TYPE, int, rg_ck_i, rs_items_same_type(a, b), cpp_items_same_type(a, b));
}
bool character_wearing_servant_disguise(Character *c)
{
    CK_PURE(F_SERVANT_DISGUISE, bool, rg_ck_i, rs_character_wearing_servant_disguise(c), cpp_character_wearing_servant_disguise(c));
}

// ---- The check-mode functions that write ----------------------------------------------------------------------------

void party_inventory_sort(party_inventory_entry *inv, int count)
{
    NESTED(F_SORT, cpp_party_inventory_sort(inv, count));
    rg_check c;
    ck_begin(&c, F_SORT);
    if (count > 0)
        rg_snap_add(&snap, "inv", inv, (size_t)count * sizeof *inv);
    ck_save();
    rs_party_inventory_sort(inv, count);
    ck_mid(&c);
    cpp_party_inventory_sort(inv, count);
    ck_end(&c);
}
void shop_inventory_sort(shop_item *list, int count)
{
    NESTED(F_SHOP_SORT, cpp_shop_inventory_sort(list, count));
    rg_check c;
    ck_begin(&c, F_SHOP_SORT);
    if (count > 0)
        rg_snap_add(&snap, "list", list, (size_t)count * sizeof *list);
    ck_save();
    rs_shop_inventory_sort(list, count);
    ck_mid(&c);
    cpp_shop_inventory_sort(list, count);
    ck_end(&c);
}
void party_inventory_reset()
{
    NESTED(F_RESET, cpp_party_inventory_reset());
    rg_check c;
    ck_begin(&c, F_RESET);
    RG_SNAP_VAR(&snap, party_gold);
    RG_SNAP_VAR(&snap, party_inventory_count);
    ck_save();
    rs_party_inventory_reset();
    ck_mid(&c);
    cpp_party_inventory_reset();
    ck_end(&c);
}
void party_inventory_zero_count()
{
    NESTED(F_ZERO_COUNT, cpp_party_inventory_zero_count());
    rg_check c;
    ck_begin(&c, F_ZERO_COUNT);
    RG_SNAP_VAR(&snap, party_inventory_count);
    ck_save();
    rs_party_inventory_zero_count();
    ck_mid(&c);
    cpp_party_inventory_zero_count();
    ck_end(&c);
}
void party_inventory_add_item(item_info *item, int count, int sort)
{
    NESTED(F_ADD_ITEM, cpp_party_inventory_add_item(item, count, sort));
    rg_check c;
    ck_begin(&c, F_ADD_ITEM);
    add_pool_state();
    ck_save();
    rs_party_inventory_add_item(item, count, sort);
    ck_mid(&c);
    cpp_party_inventory_add_item(item, count, sort);
    ck_end(&c);
}
void party_inventory_add_type(int type, int count, int charges, int sort)
{
    NESTED(F_ADD_TYPE, cpp_party_inventory_add_type(type, count, charges, sort));
    rg_check c;
    ck_begin(&c, F_ADD_TYPE);
    add_pool_state();
    ck_save();
    rs_party_inventory_add_type(type, count, charges, sort);
    ck_mid(&c);
    cpp_party_inventory_add_type(type, count, charges, sort);
    ck_end(&c);
}
void party_inventory_add_by_name(const char *name, int count, int charges, int sort)
{
    NESTED(F_ADD_BY_NAME, cpp_party_inventory_add_by_name(name, count, charges, sort));
    rg_check c;
    ck_begin(&c, F_ADD_BY_NAME);
    add_pool_state();
    ck_save();
    rs_party_inventory_add_by_name(name, count, charges, sort);
    ck_mid(&c);
    cpp_party_inventory_add_by_name(name, count, charges, sort);
    ck_end(&c);
}
void party_inventory_remove(int slot, bool free_item, int sort)
{
    NESTED(F_REMOVE, cpp_party_inventory_remove(slot, free_item, sort));
    rg_check c;
    ck_begin(&c, F_REMOVE);
    add_pool_state();
    ck_save();
    rs_party_inventory_remove(slot, free_item, sort);
    ck_mid(&c);
    cpp_party_inventory_remove(slot, free_item, sort);
    ck_end(&c);
}
void party_inventory_clear()
{
    NESTED(F_CLEAR, cpp_party_inventory_clear());
    rg_check c;
    ck_begin(&c, F_CLEAR);
    add_pool_state();
    ck_save();
    rs_party_inventory_clear();
    ck_mid(&c);
    cpp_party_inventory_clear();
    ck_end(&c);
}
void equipment_clear(item_info **equipment)
{
    NESTED(F_EQUIPMENT_CLEAR, cpp_equipment_clear(equipment));
    rg_check c;
    ck_begin(&c, F_EQUIPMENT_CLEAR);
    rg_snap_add(&snap, "equipment", equipment, 10 * sizeof *equipment);
    ck_save();
    rs_equipment_clear(equipment);
    ck_mid(&c);
    cpp_equipment_clear(equipment);
    ck_end(&c);
}
void equipment_free(item_info **equipment)
{
    NESTED(F_EQUIPMENT_FREE, cpp_equipment_free(equipment));
    rg_check c;
    ck_begin(&c, F_EQUIPMENT_FREE);
    rg_snap_add(&snap, "equipment", equipment, 10 * sizeof *equipment);
    add_pool_state();
    ck_save();
    rs_equipment_free(equipment);
    ck_mid(&c);
    cpp_equipment_free(equipment);
    ck_end(&c);
}

#endif // RUST_PARTY_INVENTORY_CHECK

#endif // RUST_PARTY_INVENTORY
