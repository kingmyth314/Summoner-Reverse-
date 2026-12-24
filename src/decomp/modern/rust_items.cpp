// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/items.md, 2026-12-14): the glue of the module items
// (game/items.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_ITEMS. Not original code.
//
// --rust (RUST_ITEMS): each of the 29 ported public names forwards to the Rust export rs_<name>
// (src/rust/pathfinding/src/items.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// materials_parse_table and items_parse_table stay C++ (a TextFile local with a destructor). The Rust's call counters
// are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_ITEMS_CHECK as well):
//   - the 4 trace-only functions run the C++ only: items_init (loads materials.tbl and items.tbl into the pool),
//     item_types_free (vim_free of the meshes), items_level_load and items_level_unload (item paging: meshes, pools).
//     Their test is the frame-by-frame state trace of the --rust build against the plain build and the difftest.
//   - the 25 check-mode functions run both sides, the Rust first; only the outermost entry compares (the depth guard
//     sends nested calls straight to the C++ body, counted as C++ calls). The snapshot: the item record pool
//     (item_records, item_free_list, items_num_allocated: all that items_init_pool, item_free, item_alloc and the
//     item_create* functions write); item_types for item_types_reset_identified (170,888 bytes: RG_SNAP_BYTES raised);
//     ring_info_text for ring_format_info; for item_get_display_name the caller's buffer, as far as the C++ writes it
//     (strlen of the localised name + 1). The rest only read. Callees that run inside a snapshot, other modules'
//     included: localize_item_name, localize_string_or_invalid (lookups), Character::skill_allowed / get_skill (and
//     skill_equip_mod, player_from_handle, Player::skill_unlocked, savegame::get_flag: reads), savegame::get_int /
//     get_flag, name_hash_nocase, int_to_string_with_commas (into the function's own stack buffer), gr_split_str (into
//     its own arrays). None draws a random number or writes global state.
#if defined(RUST_ITEMS) && !defined(RUST_ITEMS_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/items.rs)

#include <string.h>
#include <stdio.h>
#include "engine/rust/items_rust.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "levelscripts/savegame.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/ca/skeleton.h"
// item_types_reset_identified's snapshot is the whole item_types table (521 x 0x148 bytes).
#define RG_SNAP_BYTES 196608
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_ITEMS_INIT, F_ITEM_TYPES_FREE, F_RESET_IDENTIFIED, F_INIT_POOL, F_ITEM_FREE, F_ITEM_CREATE, F_CREATE_BY_NAME,
    F_CREATE_WEAPON, F_ITEM_ALLOC, F_CREATE_ARMOR, F_CREATE_MISC, F_CREATE_MISC_BY_NAME, F_TYPE_FIND,
    F_TYPE_FIND_BY_HASH, F_WEAPON_IS_RANGED, F_IS_STACKABLE, F_CAN_EQUIP, F_MEETS_REQUIREMENTS, F_CAN_DESTROY,
    F_IS_IDENTIFIED, F_TYPE_IS_IDENTIFIED, F_HAS_MAGIC_INFO, F_SPECIES_CAN_USE_ITEM, F_SPECIES_CAN_USE_TYPE,
    F_RING_FORMAT_INFO, F_LEVEL_LOAD, F_LEVEL_UNLOAD, F_DISPLAY_NAME, F_HERO_MODEL_INDEX, F_COUNT
};
static_assert(F_COUNT == RS_IT_COUNT, "rust_items: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "items_init", "item_types_free", "item_types_reset_identified", "items_init_pool", "item_free", "item_create",
    "item_create_by_name", "item_create_weapon", "item_alloc", "item_create_armor", "item_create_misc",
    "item_create_misc_by_name", "item_type_find", "item_type_find_by_hash", "weapon_is_ranged",
    "item_type_is_stackable", "character_can_equip_item", "character_meets_item_requirements", "item_can_destroy",
    "item_is_identified", "item_type_is_identified", "item_has_magic_info", "character_species_can_use_item",
    "character_species_can_use_type", "ring_format_info", "items_level_load", "items_level_unload",
    "item_get_display_name", "hero_model_index",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1,
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_ITEMS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_it_pool_init(void *buffer, int size) { items_alloc_pool.Init(buffer, size); }
void rs_cb_it_pool_reset() { items_alloc_pool.Reset(); }
void rs_cb_it_materials_parse_table() { materials_parse_table(); }
void rs_cb_it_items_parse_table() { items_parse_table(); }
void rs_cb_it_vim_free(void *mesh) { vim_free((vim *)mesh); }
int rs_cb_it_name_hash_nocase(const char *name) { return name_hash_nocase(name); }
bool rs_cb_it_skill_allowed(Character *c, int skill) { return c->skill_allowed(skill); }
float rs_cb_it_get_skill(Character *c, int skill) { return c->get_skill(skill); }
int rs_cb_it_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }
int rs_cb_it_savegame_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
char *rs_cb_it_int_to_string_with_commas(char *dest, int size, int value) { return int_to_string_with_commas(dest, size, value); }
char *rs_cb_it_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
char *rs_cb_it_localize_item_name(const char *name) { return localize_item_name(name); }
int rs_cb_it_gr_split_str(int *lens, int *offs, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(lens, offs, s, max_w, max_lines, ignore, font);
}
void rs_cb_it_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
void rs_cb_it_items_reset_paging() { items_reset_paging(); }
int rs_cb_it_item_page_in(int type, int slot, int unused) { return item_page_in(type, slot, unused); }
void rs_cb_it_item_page_out_all(int slot) { item_page_out_all(slot); }
void rs_cb_it_find_player_slot(Character *c, int *slot1, int *slot2) { item_paging_find_player_slot(c, slot1, slot2); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "items", F_COUNT, fn_names, rs_items_counters, fn_checked);

#ifdef RUST_ITEMS_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
// The event slot after the functions (items.rs C_EV_SPLIT16).
static const char *report_extra()
{
    static char buf[128];
    snprintf(buf, sizeof buf, "; event: ring_format_info split a text into 16 lines %llu times (expected 0)",
             rs_items_counters[RS_IT_COUNT]);
    return buf;
}
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", report_extra()); }

void rust_items_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_COUNT; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust items: check mode (--rust-check): the items unit's %d check-mode functions run the Rust and "
                    "the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", k, F_COUNT - k);
        else
            exp_log("rust items: --rust: the items unit's %d functions run in Rust", F_COUNT);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", report_extra());
        break;
    }
}
#else
void rust_items_frame() {}
#endif // FIXED_BUILD

void rust_items_level_loaded() {}

#ifndef RUST_ITEMS_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

void items_init() { rs_items_init(); }
void item_types_free() { rs_item_types_free(); }
void item_types_reset_identified() { rs_item_types_reset_identified(); }
void items_init_pool() { rs_items_init_pool(); }
void item_free(item_info *item) { rs_item_free(item); }
item_info *item_create(int type) { return rs_item_create(type); }
item_info *item_create_by_name(const char *name) { return rs_item_create_by_name(name); }
item_info *item_create_weapon(int type) { return rs_item_create_weapon(type); }
item_info *item_alloc() { return rs_item_alloc(); }
item_info *item_create_armor(int type) { return rs_item_create_armor(type); }
item_info *item_create_misc(int type) { return rs_item_create_misc(type); }
item_info *item_create_misc_by_name(const char *name) { return rs_item_create_misc_by_name(name); }
int item_type_find(const char *name) { return rs_item_type_find(name); }
int item_type_find_by_hash(int hash) { return rs_item_type_find_by_hash(hash); }
bool weapon_is_ranged(weapon_info *w) { return rs_weapon_is_ranged(w); }
bool item_type_is_stackable(ItemType *type) { return rs_item_type_is_stackable(type); }
bool character_can_equip_item(Character *c, item_info *item) { return rs_character_can_equip_item(c, item); }
bool character_meets_item_requirements(Character *c, ItemType *type) { return rs_character_meets_item_requirements(c, type); }
bool item_can_destroy(item_info *item) { return rs_item_can_destroy(item); }
bool item_is_identified(item_info *item) { return rs_item_is_identified(item); }
bool item_type_is_identified(ItemType *type) { return rs_item_type_is_identified(type); }
bool item_has_magic_info(item_info *item) { return rs_item_has_magic_info(item); }
bool character_species_can_use_item(Character *c, item_info *item) { return rs_character_species_can_use_item(c, item); }
bool character_species_can_use_type(Character *c, ItemType *type) { return rs_character_species_can_use_type(c, type); }
char *ring_format_info(item_info *item) { return rs_ring_format_info(item); }
void items_level_load() { rs_items_level_load(); }
void items_level_unload() { rs_items_level_unload(); }
void item_get_display_name(char *buf, ItemType *type) { rs_item_get_display_name(buf, type); }
int hero_model_index(const char *name) { return rs_hero_model_index(name); }

#else // RUST_ITEMS_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
}
// What item_alloc / item_free / items_init_pool (and so every item_create*) can write.
static void add_pool_state()
{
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
unsigned long long rust_items_differences() { return rg_total_diffs(&M); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// A function returning a value, with `setup` adding the snapshot ranges it writes (nothing for the read-only ones).
#define CK_RET(F, T, ck, setup, rs_call, cpp_call)                                                                     \
    do {                                                                                                               \
        NESTED(F, cpp_call);                                                                                           \
        rg_check ck_;                                                                                                  \
        ck_begin(&ck_, F);                                                                                             \
        setup;                                                                                                         \
        ck_save();                                                                                                     \
        T r = rs_call;                                                                                                 \
        ck_mid(&ck_);                                                                                                  \
        T k = cpp_call;                                                                                                \
        ck(&ck_, "result", r, k);                                                                                      \
        ck_end(&ck_);                                                                                                  \
        return k;                                                                                                      \
    } while (0)
#define CK_PURE(F, T, ck, rs_call, cpp_call) CK_RET(F, T, ck, (void)0, rs_call, cpp_call)
#define CK_POOL(F, rs_call, cpp_call) CK_RET(F, item_info *, rg_ck_p, add_pool_state(), rs_call, cpp_call)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void items_init() { TRACE_ONLY(F_ITEMS_INIT, cpp_items_init()); }
void item_types_free() { TRACE_ONLY(F_ITEM_TYPES_FREE, cpp_item_types_free()); }
void items_level_load() { TRACE_ONLY(F_LEVEL_LOAD, cpp_items_level_load()); }
void items_level_unload() { TRACE_ONLY(F_LEVEL_UNLOAD, cpp_items_level_unload()); }

// ---- The check-mode functions that write ----------------------------------------------------------------------------

void item_types_reset_identified()
{
    NESTED(F_RESET_IDENTIFIED, cpp_item_types_reset_identified());
    rg_check c;
    ck_begin(&c, F_RESET_IDENTIFIED);
    RG_SNAP_VAR(&snap, item_types);
    ck_save();
    rs_item_types_reset_identified();
    ck_mid(&c);
    cpp_item_types_reset_identified();
    ck_end(&c);
}
void items_init_pool()
{
    NESTED(F_INIT_POOL, cpp_items_init_pool());
    rg_check c;
    ck_begin(&c, F_INIT_POOL);
    add_pool_state();
    ck_save();
    rs_items_init_pool();
    ck_mid(&c);
    cpp_items_init_pool();
    ck_end(&c);
}
void item_free(item_info *item)
{
    NESTED(F_ITEM_FREE, cpp_item_free(item));
    rg_check c;
    ck_begin(&c, F_ITEM_FREE);
    add_pool_state();
    ck_save();
    rs_item_free(item);
    ck_mid(&c);
    cpp_item_free(item);
    ck_end(&c);
}
item_info *item_create(int type) { CK_POOL(F_ITEM_CREATE, rs_item_create(type), cpp_item_create(type)); }
item_info *item_create_by_name(const char *name)
{
    CK_POOL(F_CREATE_BY_NAME, rs_item_create_by_name(name), cpp_item_create_by_name(name));
}
item_info *item_create_weapon(int type) { CK_POOL(F_CREATE_WEAPON, rs_item_create_weapon(type), cpp_item_create_weapon(type)); }
item_info *item_alloc() { CK_POOL(F_ITEM_ALLOC, rs_item_alloc(), cpp_item_alloc()); }
item_info *item_create_armor(int type) { CK_POOL(F_CREATE_ARMOR, rs_item_create_armor(type), cpp_item_create_armor(type)); }
item_info *item_create_misc(int type) { CK_POOL(F_CREATE_MISC, rs_item_create_misc(type), cpp_item_create_misc(type)); }
item_info *item_create_misc_by_name(const char *name)
{
    CK_POOL(F_CREATE_MISC_BY_NAME, rs_item_create_misc_by_name(name), cpp_item_create_misc_by_name(name));
}
char *ring_format_info(item_info *item)
{
    CK_RET(F_RING_FORMAT_INFO, char *, rg_ck_p, RG_SNAP_VAR(&snap, ring_info_text), rs_ring_format_info(item),
           cpp_ring_format_info(item));
}
void item_get_display_name(char *buf, ItemType *type)
{
    NESTED(F_DISPLAY_NAME, cpp_item_get_display_name(buf, type));
    rg_check c;
    ck_begin(&c, F_DISPLAY_NAME);
    // The C++ writes at most the whole localised name and its terminator (the strcpy without '#').
    rg_snap_add(&snap, "buf", buf, strlen(localize_item_name(type->name)) + 1);
    ck_save();
    rs_item_get_display_name(buf, type);
    ck_mid(&c);
    cpp_item_get_display_name(buf, type);
    ck_end(&c);
}

// ---- The check-mode functions: read only ----------------------------------------------------------------------------

int item_type_find(const char *name) { CK_PURE(F_TYPE_FIND, int, rg_ck_i, rs_item_type_find(name), cpp_item_type_find(name)); }
int item_type_find_by_hash(int hash)
{
    CK_PURE(F_TYPE_FIND_BY_HASH, int, rg_ck_i, rs_item_type_find_by_hash(hash), cpp_item_type_find_by_hash(hash));
}
bool weapon_is_ranged(weapon_info *w) { CK_PURE(F_WEAPON_IS_RANGED, bool, rg_ck_i, rs_weapon_is_ranged(w), cpp_weapon_is_ranged(w)); }
bool item_type_is_stackable(ItemType *type)
{
    CK_PURE(F_IS_STACKABLE, bool, rg_ck_i, rs_item_type_is_stackable(type), cpp_item_type_is_stackable(type));
}
bool character_can_equip_item(Character *c, item_info *item)
{
    CK_PURE(F_CAN_EQUIP, bool, rg_ck_i, rs_character_can_equip_item(c, item), cpp_character_can_equip_item(c, item));
}
bool character_meets_item_requirements(Character *c, ItemType *type)
{
    CK_PURE(F_MEETS_REQUIREMENTS, bool, rg_ck_i, rs_character_meets_item_requirements(c, type),
            cpp_character_meets_item_requirements(c, type));
}
bool item_can_destroy(item_info *item) { CK_PURE(F_CAN_DESTROY, bool, rg_ck_i, rs_item_can_destroy(item), cpp_item_can_destroy(item)); }
bool item_is_identified(item_info *item)
{
    CK_PURE(F_IS_IDENTIFIED, bool, rg_ck_i, rs_item_is_identified(item), cpp_item_is_identified(item));
}
bool item_type_is_identified(ItemType *type)
{
    CK_PURE(F_TYPE_IS_IDENTIFIED, bool, rg_ck_i, rs_item_type_is_identified(type), cpp_item_type_is_identified(type));
}
bool item_has_magic_info(item_info *item)
{
    CK_PURE(F_HAS_MAGIC_INFO, bool, rg_ck_i, rs_item_has_magic_info(item), cpp_item_has_magic_info(item));
}
bool character_species_can_use_item(Character *c, item_info *item)
{
    CK_PURE(F_SPECIES_CAN_USE_ITEM, bool, rg_ck_i, rs_character_species_can_use_item(c, item),
            cpp_character_species_can_use_item(c, item));
}
bool character_species_can_use_type(Character *c, ItemType *type)
{
    CK_PURE(F_SPECIES_CAN_USE_TYPE, bool, rg_ck_i, rs_character_species_can_use_type(c, type),
            cpp_character_species_can_use_type(c, type));
}
int hero_model_index(const char *name)
{
    CK_PURE(F_HERO_MODEL_INDEX, int, rg_ck_i, rs_hero_model_index(name), cpp_hero_model_index(name));
}

#endif // RUST_ITEMS_CHECK

#endif // RUST_ITEMS
