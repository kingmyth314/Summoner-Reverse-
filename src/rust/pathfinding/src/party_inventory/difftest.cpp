// The differential test of the Rust port's party_inventory module (2026-12-13, round 2: src/rust/notes/party_inventory.md;
// tools/rust-party_inventory-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 30 ported functions run on random fake worlds: a random item type table (kinds, slots, charge effects with
// random maxima and disposable values including NaN, stat mods, status effects, animations, PTR32 armour texture
// names, and the four servant disguise names at random places), the item pool (item_records with its free list), a
// random party inventory (duplicate types included, so the comparators' ties happen), the gold, four fake characters
// (equipment, HP including values where a float compare would differ from the double one, AP, level, species, flags,
// type) and four fake item objects (with a planted vtable whose deinit slot is a logging mock), a shop list, and the
// console globals. Each case calls one function on the C++ reference body (cpp_<name>, the unit compiled with
// RUST_PARTY_INVENTORY) and, from the same start, on the Rust export (rs_<name>). Compared: the return value, every
// byte of the inventory, count, gold, item pool, characters, char_info records, item objects, shop list, console
// buffer and argument, the out-parameters, and the ordered log of the calls into other C++ (the mocks below, each
// logging its arguments). Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/party_inventory_rust.h"
#include "levelscripts/savegame.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "vsdk/os/console.h"
#include "vsdk/math/vector.h"

// ---- The game data the unit and the Rust read (defined here at full size; items.cpp etc. are not linked) ----
ItemType item_types[MAX_ITEM_TYPES];
int num_item_types;
item_info *item_free_list;
item_info item_records[MAX_ITEMS];
int items_num_allocated;
level_item_rec level_items[MAX_LEVEL_ITEMS];
int cur_level_index;
int calling_a_command_function;
int doing_help_for_comand;
int command_argument_int;
char string_buffer[4096];

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }

// ---- the call log ----
static char call_log[1 << 17];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}
static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static long rec_index(const item_info *p) { return p ? (long)(p - item_records) : -1; }
static long type_idx(const ItemType *t) { return t ? (long)(t - item_types) : -1; }

// ---- the fake world ----
enum { NCHAR = 4, NOBJ = 4, MAXSHOP = 40, NCE = 8, NSM = 4 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) iobj_slot { unsigned char bytes[sizeof(item_obj)]; };
static iobj_slot objs[NOBJ];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static item_obj *ob(int i) { return (item_obj *)objs[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i))
            return i;
    return p ? -2 : -1;
}
static int obj_index(const void *p)
{
    for (int i = 0; i < NOBJ; i++)
        if (p == ob(i))
            return i;
    return p ? -2 : -1;
}
static item_charge_effect ce_pool[NCE];
static item_stat_mod sm_pool[NSM];
static shop_item shop[MAXSHOP];
static int shop_count;
static int max_stat[NCHAR][2];      // what get_max_stat answers
static char type_names[MAX_ITEM_TYPES][24];
static const char *const disguise_names[4] = { "Servant's Gloves", "Servant's Boots", "Servant's Blouse", "Servant's Leggings" };
static uint32_t frand_state, frand_start;
static int next_cmd_arg;

// The item_obj vtable (Itanium ABI: the vptr points at slot 0; obj has one virtual function, deinit).
static void fake_deinit(item_obj *self) { logf("deinit(%d) ", obj_index(self)); }
static void *fake_vtbl[1] = { (void *)&fake_deinit };

// ---- the mocks: every game function the unit (and the glue's shims) call; each logs and answers from the state ----
void item_free(item_info *item)
{
    logf("item_free(%ld) ", rec_index(item));
    item->next = item_free_list;
    item_free_list = item;
    items_num_allocated--;
}
static item_info *pool_alloc()
{
    item_info *item = item_free_list;
    item_free_list = item->next;
    item->next = NULL;
    item->_unk0c = -1;
    items_num_allocated++;
    return item;
}
static item_info *pool_create(int type)
{
    if (type < 0 || type >= num_item_types)
        return NULL;
    item_info *item = pool_alloc();
    item->type = &item_types[type];
    item->charges = item->type->charge_effect ? item->type->charge_effect->max_charges : 0;
    return item;
}
item_info *item_create(int type)
{
    logf("item_create(%d) ", type);
    if (type < 0 || type >= MAX_ITEM_TYPES)
        return NULL;
    if (item_types[type].kind < 0 || item_types[type].kind > 2)
        return NULL;
    return pool_create(type);
}
int item_type_find(const char *name)
{
    logf("item_type_find(%s) ", name);
    for (int i = 0; i < num_item_types; i++)
        if (!_stricmp(name, item_types[i].name))
            return i;
    return -1;
}
bool item_type_is_stackable(ItemType *type)
{
    logf("stackable(%ld) ", type_idx(type));
    item_charge_effect *ce = type->charge_effect;
    if (ce && (ce->max_charges > 1 || ce->disposable < 1.0f))
        return false;
    return true;
}
bool item_is_identified(item_info *item)
{
    logf("identified(%ld) ", rec_index(item));
    return !(item->type->flags & ITF_NOT_IDENTIFIED);
}
bool character_species_can_use_item(Character *c, item_info *item)
{
    logf("can_use(%d,%ld) ", char_index(c), rec_index(item));
    return ((c->handle + type_idx(item->type)) % 5) != 0;
}
int savegame::level_item_remove(const char *name)
{
    logf("level_item_remove(%s) ", name);
    return 1;
}
int item_obj::is_gold()
{
    logf("is_gold(%d) ", obj_index(this));
    return item->type->kind == 2 && type_idx(item->type) % 4 == 0;
}
void spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    logf("spell_cast(%d,%d,%d,%p,%d,%08x,%d,%d) ", char_index(caster), spell, target, (void *)pos, layer, (unsigned)a,
         source_type, b);
}
float frand()
{
    frand_state = frand_state * 1103515245u + 12345u;
    float r = (float)((frand_state >> 9) & 0x7fff) * (1.0f / 32768.0f);
    logf("frand=%08x ", fbits(r));
    return r;
}
int Character::is_main_hero()
{
    logf("is_main_hero(%d) ", char_index(this));
    return handle & 1;
}
void Character::apply_hero_model(int heavy) { logf("apply_hero_model(%d,%d) ", char_index(this), heavy); }
void Character::set_underwear_textures(int part, const char *texture)
{
    logf("underwear(%d,%d,%llx) ", char_index(this), part, (unsigned long long)(uintptr_t)texture);
}
int Character::get_max_stat(int stat)
{
    int i = char_index(this);
    logf("get_max_stat(%d,%d) ", i, stat);
    return max_stat[i][stat & 1];
}
void Character::status_effect_add_from_item(int status, item_info *item, float value)
{
    logf("status_add(%d,%d,%ld,%08x) ", char_index(this), status, rec_index(item), fbits(value));
}
float status_effect_modifier(int status, int level)
{
    logf("status_mod(%d,%d) ", status, level);
    return (float)status * 0.37f + (float)level * 1.25f;
}
void characterinfo_load_party_anims(char_info *info, int anim_class, bool load_sounds, int summon)
{
    logf("load_anims(%d,%d,%d,%d) ", (int)(((info_slot *)info) - infos), anim_class, (int)load_sounds, summon);
}
int character_equip_item_fx(int handle, ItemType *type)
{
    logf("equip_fx(%d,%ld) ", handle, type_idx(type));
    return handle * 3 + (int)type_idx(type);
}
void fx_stop(int fx) { logf("fx_stop(%d) ", fx); }
void process_command(int types)
{
    logf("process_command(%d) ", types);
    command_argument_int = next_cmd_arg;
}
void print_to_console(const char *text, int flags) { logf("print(%s,%d) ", text, flags); }

#ifndef PI_CHECK_GLUE
// ---- The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust.
// Here they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-party_inventory-difftest.mjs
// renames the glue object's other functions, so these win; the glue still provides the Rust's shims rs_cb_pi_*). ----
int party_inventory_find_next_in_category(int s, int c, party_inventory_entry *l, int n) { return cpp_party_inventory_find_next_in_category(s, c, l, n); }
int shop_inventory_find_next_in_category(int s, int c, shop_item *l, int n) { return cpp_shop_inventory_find_next_in_category(s, c, l, n); }
int party_inventory_compare(const void *a, const void *b) { return cpp_party_inventory_compare(a, b); }
int shop_inventory_compare(const void *a, const void *b) { return cpp_shop_inventory_compare(a, b); }
int party_inventory_find_first_in_category(int c, party_inventory_entry *l, int n) { return cpp_party_inventory_find_first_in_category(c, l, n); }
int shop_inventory_find_first_in_category(int c, shop_item *l, int n) { return cpp_shop_inventory_find_first_in_category(c, l, n); }
int item_type_shop_category(int t) { return cpp_item_type_shop_category(t); }
void party_inventory_sort(party_inventory_entry *l, int n) { cpp_party_inventory_sort(l, n); }
void shop_inventory_sort(shop_item *l, int n) { cpp_shop_inventory_sort(l, n); }
void party_inventory_reset() { cpp_party_inventory_reset(); }
void party_inventory_zero_count() { cpp_party_inventory_zero_count(); }
void item_obj_pickup(item_obj *it, int s) { cpp_item_obj_pickup(it, s); }
void party_inventory_add_item(item_info *i, int n, int s) { cpp_party_inventory_add_item(i, n, s); }
void party_inventory_add_type(int t, int n, int c, int s) { cpp_party_inventory_add_type(t, n, c, s); }
void party_inventory_add_by_name(const char *nm, int n, int c, int s) { cpp_party_inventory_add_by_name(nm, n, c, s); }
void party_inventory_remove(int sl, bool f, int s) { cpp_party_inventory_remove(sl, f, s); }
void party_inventory_clear() { cpp_party_inventory_clear(); }
bool character_use_inventory_item(Character *c, party_inventory_entry *e, int t, void *p, int a) { return cpp_character_use_inventory_item(c, e, t, p, a); }
int party_inventory_find_type(ItemType *t) { return cpp_party_inventory_find_type(t); }
bool character_has_equipped_type(Character *c, ItemType *t) { return cpp_character_has_equipped_type(c, t); }
int party_inventory_find_type_index(int t) { return cpp_party_inventory_find_type_index(t); }
void equipment_clear(item_info **e) { cpp_equipment_clear(e); }
void equipment_free(item_info **e) { cpp_equipment_free(e); }
void character_equip_item(item_info **o1, item_info **o2, Character *c, int s, item_info *i) { cpp_character_equip_item(o1, o2, c, s, i); }
item_info *character_unequip_slot(Character *c, int s, bool u) { return cpp_character_unequip_slot(c, s, u); }
int character_find_equipped_type(Character *c, ItemType *t) { return cpp_character_find_equipped_type(c, t); }
int items_same_type(item_info *a, item_info *b) { return cpp_items_same_type(a, b); }
bool character_use_equipped_item(Character *c, int s, int t, void *p, int a) { return cpp_character_use_equipped_item(c, s, t, p, a); }
bool character_wearing_servant_disguise(Character *c) { return cpp_character_wearing_servant_disguise(c); }
void cmd_add_gold() { cpp_cmd_add_gold(); }
#endif // PI_CHECK_GLUE

// ---- the random world ----
static float rnd_disposable()
{
    static const float v[] = { 0.0f, 0.0f, 0.3f, 0.75f, 1.0f, 1.0f, 2.0f, -0.5f };
    int k = rnd_in(9);
    return k == 8 ? NAN : v[k];
}
static item_info *alloc_random(int ntypes)
{
    item_info *it = pool_create(rnd_in(ntypes));
    it->charges = rnd_in(8) - 2;
    it->_unk0c = rnd_in(3) ? -1 : rnd_in(100);
    return it;
}
static void random_world()
{
    memset(item_types, 0, sizeof item_types);
    num_item_types = 8 + rnd_in(40);
    for (int k = 0; k < NCE; k++) {
        ce_pool[k].spell = rnd_in(100);
        ce_pool[k].max_charges = rnd_in(6);
        ce_pool[k].disposable = rnd_disposable();
    }
    for (int k = 0; k < NSM; k++) {
        sm_pool[k].stat = rnd_in(3);
        sm_pool[k].value = rnd_in(50);
    }
    for (int i = 0; i < num_item_types; i++) {
        ItemType *t = &item_types[i];
        snprintf(type_names[i], sizeof type_names[i], "Item %d", i);
        t->name = type_names[i];
        t->kind = rnd_in(10) ? rnd_in(3) : 3;
        t->slot = rnd_in(12) - 1;
        t->charge_effect = rnd_in(2) ? &ce_pool[rnd_in(NCE)] : NULL;
        for (int k = 0; k < 2; k++)
            t->stat_mods[k] = rnd_in(3) ? NULL : &sm_pool[rnd_in(NSM)];
        for (int k = 0; k < 9; k++)
            t->status_effects[k] = (signed char)(rnd_in(4) ? -1 : rnd_in(5) - 1);
        t->animation = rnd_in(2) ? "anim" : NULL;
        t->flags = (ushort)rnd_in(4);
        uint32_t tex[32];
        for (int k = 0; k < 32; k++)
            tex[k] = rnd_in(5) ? 0x10000u + rnd() % 0x7fff0000u : 0;
        memcpy((char *)t + offsetof(ItemType, armour_textures), tex, sizeof tex);
    }
    for (int k = 0; k < 4; k++)
        if (rnd_in(3))
            item_types[rnd_in(num_item_types)].name = disguise_names[k];

    // the item pool, as items_init_pool
    memset(item_records, 0, sizeof item_records);
    item_free_list = NULL;
    for (int i = 0; i < MAX_ITEMS; i++) {
        item_records[i].next = item_free_list;
        item_free_list = &item_records[i];
    }
    items_num_allocated = 0;

    // the inventory (duplicate types possible)
    memset(party_inventory, 0, sizeof party_inventory);
    int n = rnd_in(8) == 0 ? 0 : rnd_in(4) == 0 ? 500 + rnd_in(22) : rnd_in(30);
    for (int i = 0; i < n; i++) {
        party_inventory[i].item = alloc_random(num_item_types);
        party_inventory[i].count = rnd_in(6) - 1;
    }
    party_inventory_count = n;
    party_gold = (int)rnd() >> rnd_in(31);

    for (int i = 0; i < NCHAR; i++) {
        memset(chars[i].bytes, 0, sizeof chars[i].bytes);
        memset(infos[i].bytes, 0, sizeof infos[i].bytes);
        Character *c = ch(i);
        static const int types[] = { 7, 7, 9, 1 };
        c->type = types[rnd_in(4)];
        c->handle = (int)(rnd() & 0xffff);
        c->flags = rnd() & 0x3000003u;
        c->info = (char_info *)infos[i].bytes;
        c->info->species = rnd_in(5);
        c->level = (short)(rnd_in(12) - 1);
        int big = rnd_in(4) == 0;
        max_stat[i][0] = big ? 16777219 : rnd_in(200);
        max_stat[i][1] = rnd_in(200) - 10;
        c->hp = big ? 16777220.0f : rnd_in(6) == 0 ? NAN : (float)rnd_in(300) + 0.5f;
        c->ap = (short)(rnd_in(300) - 20);
        for (int k = 0; k < 10; k++)
            c->equipment[k] = rnd_in(2) ? NULL : alloc_random(num_item_types);
        // the disguise: often the right types in 3, 4, 7, 8
        if (rnd_in(2)) {
            static const int slots[4] = { 3, 4, 7, 8 };
            for (int k = 0; k < 4; k++) {
                int t = -1;
                for (int j = 0; j < num_item_types; j++)
                    if (item_types[j].name == disguise_names[k])
                        t = j;
                if (t >= 0 && rnd_in(6)) {
                    item_info *it = pool_create(t);
                    c->equipment[slots[k]] = it;
                }
            }
        }
    }
    for (int i = 0; i < NOBJ; i++) {
        memset(objs[i].bytes, 0, sizeof objs[i].bytes);
        void *vp = fake_vtbl;
        memcpy(objs[i].bytes, &vp, sizeof vp);
        item_obj *o = ob(i);
        o->item = alloc_random(num_item_types);
        o->count = rnd_in(6) - 1;
        o->level_item = rnd_in(5) - 1;
    }
    for (int i = 0; i < MAX_LEVEL_ITEMS; i++)
        snprintf(level_items[i].name, sizeof level_items[i].name, "level item %d", i);
    shop_count = rnd_in(MAXSHOP + 1);
    for (int i = 0; i < MAXSHOP; i++) {
        shop[i].item_type = rnd_in(num_item_types + 4) - 2;
        shop[i].price = rnd_in(1000);
    }
    static const int levels[] = { -1, 4, 0, 7, 12 };
    cur_level_index = levels[rnd_in(5)];
    calling_a_command_function = rnd_in(2);
    doing_help_for_comand = rnd_in(2);
    static const int args[] = { 0, 1, -1, 1000, -2147483647 - 1, 2147483647 };
    next_cmd_arg = rnd_in(2) ? args[rnd_in(6)] : (int)rnd();
    command_argument_int = rnd_in(10);
    memset(string_buffer, 0x55, 128);
    frand_start = rnd();
}

// ---- the state image ----
struct image {
    party_inventory_entry inv[521];
    int count, gold, nalloc, arg_int;
    item_info recs[MAX_ITEMS];
    item_info *free_list;
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    iobj_slot o[NOBJ];
    shop_item shop[MAXSHOP];
    char strbuf[128];
};
static void take(image *s)
{
    memcpy(s->inv, party_inventory, sizeof s->inv);
    s->count = party_inventory_count;
    s->gold = party_gold;
    s->nalloc = items_num_allocated;
    s->arg_int = command_argument_int;
    memcpy(s->recs, item_records, sizeof s->recs);
    s->free_list = item_free_list;
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->o, objs, sizeof objs);
    memcpy(s->shop, shop, sizeof shop);
    memcpy(s->strbuf, string_buffer, sizeof s->strbuf);
}
static void put(const image *s)
{
    memcpy(party_inventory, s->inv, sizeof s->inv);
    party_inventory_count = s->count;
    party_gold = s->gold;
    items_num_allocated = s->nalloc;
    command_argument_int = s->arg_int;
    memcpy(item_records, s->recs, sizeof s->recs);
    item_free_list = s->free_list;
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(objs, s->o, sizeof objs);
    memcpy(shop, s->shop, sizeof shop);
    memcpy(string_buffer, s->strbuf, sizeof s->strbuf);
}
static bool same(const image *a, const image *b, const char **what)
{
    if (memcmp(a->inv, b->inv, sizeof a->inv) || a->count != b->count) { *what = "inventory"; return false; }
    if (a->gold != b->gold) { *what = "gold"; return false; }
    if (memcmp(a->recs, b->recs, sizeof a->recs) || a->free_list != b->free_list || a->nalloc != b->nalloc) { *what = "item pool"; return false; }
    if (memcmp(a->c, b->c, sizeof a->c)) { *what = "characters"; return false; }
    if (memcmp(a->i, b->i, sizeof a->i)) { *what = "char_info"; return false; }
    if (memcmp(a->o, b->o, sizeof a->o)) { *what = "item objects"; return false; }
    if (memcmp(a->shop, b->shop, sizeof a->shop)) { *what = "shop list"; return false; }
    if (memcmp(a->strbuf, b->strbuf, sizeof a->strbuf) || a->arg_int != b->arg_int) { *what = "console"; return false; }
    return true;
}

static const char *const fn_names[RS_PI_COUNT] = {
    "party_inventory_find_next_in_category", "shop_inventory_find_next_in_category", "party_inventory_compare",
    "shop_inventory_compare", "party_inventory_find_first_in_category", "shop_inventory_find_first_in_category",
    "item_type_shop_category", "party_inventory_sort", "shop_inventory_sort", "party_inventory_reset",
    "party_inventory_zero_count", "item_obj_pickup", "party_inventory_add_item", "party_inventory_add_type",
    "party_inventory_add_by_name", "party_inventory_remove", "party_inventory_clear", "character_use_inventory_item",
    "party_inventory_find_type", "character_has_equipped_type", "party_inventory_find_type_index", "equipment_clear",
    "equipment_free", "character_equip_item", "character_unequip_slot", "character_find_equipped_type",
    "items_same_type", "character_use_equipped_item", "character_wearing_servant_disguise", "cmd_add_gold",
};

// One case's arguments, drawn before either side runs.
struct args {
    int a, b, c, d;
    bool flag;
    Character *ch;
    item_info *item, *item2;
    ItemType *type;
    item_obj *obj;
    const char *name;
    party_inventory_entry *entry;
    item_info **eq;
    vector3 *point;
};
static vector3 point_store;

// --check-glue (PI_CHECK_GLUE): the glue is compiled with RUST_PARTY_INVENTORY_CHECK and keeps its public names, and the
// "Rust side" of a case calls them: the check wrapper runs the Rust and the C++ (or the C++ alone for a trace-only
// function) and must leave the C++'s result and state, with no difference counted. The C++ bodies' own calls of the
// unit's functions go through the wrappers too, so the call log is not compared in this mode.
#ifdef PI_CHECK_GLUE
unsigned long long rust_party_inventory_differences();
#define rs_party_inventory_find_next_in_category party_inventory_find_next_in_category
#define rs_shop_inventory_find_next_in_category shop_inventory_find_next_in_category
#define rs_party_inventory_compare party_inventory_compare
#define rs_shop_inventory_compare shop_inventory_compare
#define rs_party_inventory_find_first_in_category party_inventory_find_first_in_category
#define rs_shop_inventory_find_first_in_category shop_inventory_find_first_in_category
#define rs_item_type_shop_category item_type_shop_category
#define rs_party_inventory_sort party_inventory_sort
#define rs_shop_inventory_sort shop_inventory_sort
#define rs_party_inventory_reset party_inventory_reset
#define rs_party_inventory_zero_count party_inventory_zero_count
#define rs_item_obj_pickup item_obj_pickup
#define rs_party_inventory_add_item party_inventory_add_item
#define rs_party_inventory_add_type party_inventory_add_type
#define rs_party_inventory_add_by_name party_inventory_add_by_name
#define rs_party_inventory_remove party_inventory_remove
#define rs_party_inventory_clear party_inventory_clear
#define rs_character_use_inventory_item character_use_inventory_item
#define rs_party_inventory_find_type party_inventory_find_type
#define rs_character_has_equipped_type character_has_equipped_type
#define rs_party_inventory_find_type_index party_inventory_find_type_index
#define rs_equipment_clear equipment_clear
#define rs_equipment_free equipment_free
#define rs_character_equip_item character_equip_item
#define rs_character_unequip_slot character_unequip_slot
#define rs_character_find_equipped_type character_find_equipped_type
#define rs_items_same_type items_same_type
#define rs_character_use_equipped_item character_use_equipped_item
#define rs_character_wearing_servant_disguise character_wearing_servant_disguise
#define rs_cmd_add_gold cmd_add_gold
#endif

static long long call(int f, bool rust, const args &x, item_info **o1, item_info **o2)
{
    party_inventory_entry *inv = party_inventory;
    switch (f) {
    case 0: return rust ? rs_party_inventory_find_next_in_category(x.a, x.b, inv, party_inventory_count)
                        : cpp_party_inventory_find_next_in_category(x.a, x.b, inv, party_inventory_count);
    case 1: return rust ? rs_shop_inventory_find_next_in_category(x.a, x.b, shop, shop_count)
                        : cpp_shop_inventory_find_next_in_category(x.a, x.b, shop, shop_count);
    case 2: return rust ? rs_party_inventory_compare(&inv[x.a], &inv[x.b]) : cpp_party_inventory_compare(&inv[x.a], &inv[x.b]);
    case 3: return rust ? rs_shop_inventory_compare(&shop[x.a], &shop[x.b]) : cpp_shop_inventory_compare(&shop[x.a], &shop[x.b]);
    case 4: return rust ? rs_party_inventory_find_first_in_category(x.b, inv, party_inventory_count)
                        : cpp_party_inventory_find_first_in_category(x.b, inv, party_inventory_count);
    case 5: return rust ? rs_shop_inventory_find_first_in_category(x.b, shop, shop_count)
                        : cpp_shop_inventory_find_first_in_category(x.b, shop, shop_count);
    case 6: return rust ? rs_item_type_shop_category(x.a) : cpp_item_type_shop_category(x.a);
    case 7: rust ? rs_party_inventory_sort(inv, party_inventory_count) : cpp_party_inventory_sort(inv, party_inventory_count); return 0;
    case 8: rust ? rs_shop_inventory_sort(shop, shop_count) : cpp_shop_inventory_sort(shop, shop_count); return 0;
    case 9: rust ? rs_party_inventory_reset() : cpp_party_inventory_reset(); return 0;
    case 10: rust ? rs_party_inventory_zero_count() : cpp_party_inventory_zero_count(); return 0;
    case 11: rust ? rs_item_obj_pickup(x.obj, x.c) : cpp_item_obj_pickup(x.obj, x.c); return 0;
    case 12: rust ? rs_party_inventory_add_item(x.item, x.b, x.c) : cpp_party_inventory_add_item(x.item, x.b, x.c); return 0;
    case 13: rust ? rs_party_inventory_add_type(x.a, x.b, x.d, x.c) : cpp_party_inventory_add_type(x.a, x.b, x.d, x.c); return 0;
    case 14: rust ? rs_party_inventory_add_by_name(x.name, x.b, x.d, x.c) : cpp_party_inventory_add_by_name(x.name, x.b, x.d, x.c); return 0;
    case 15: rust ? rs_party_inventory_remove(x.a, x.flag, x.c) : cpp_party_inventory_remove(x.a, x.flag, x.c); return 0;
    case 16: rust ? rs_party_inventory_clear() : cpp_party_inventory_clear(); return 0;
    case 17: return rust ? rs_character_use_inventory_item(x.ch, x.entry, x.b, x.point, x.d)
                         : cpp_character_use_inventory_item(x.ch, x.entry, x.b, x.point, x.d);
    case 18: return rust ? rs_party_inventory_find_type(x.type) : cpp_party_inventory_find_type(x.type);
    case 19: return rust ? rs_character_has_equipped_type(x.ch, x.type) : cpp_character_has_equipped_type(x.ch, x.type);
    case 20: return rust ? rs_party_inventory_find_type_index(x.a) : cpp_party_inventory_find_type_index(x.a);
    case 21: rust ? rs_equipment_clear(x.eq) : cpp_equipment_clear(x.eq); return 0;
    case 22: rust ? rs_equipment_free(x.eq) : cpp_equipment_free(x.eq); return 0;
    case 23: rust ? rs_character_equip_item(o1, o2, x.ch, x.a, x.item) : cpp_character_equip_item(o1, o2, x.ch, x.a, x.item); return 0;
    case 24: return rec_index(rust ? rs_character_unequip_slot(x.ch, x.a, x.flag) : cpp_character_unequip_slot(x.ch, x.a, x.flag));
    case 25: return rust ? rs_character_find_equipped_type(x.ch, x.type) : cpp_character_find_equipped_type(x.ch, x.type);
    case 26: return rust ? rs_items_same_type(x.item, x.item2) : cpp_items_same_type(x.item, x.item2);
    case 27: return rust ? rs_character_use_equipped_item(x.ch, x.a, x.b, x.point, x.d)
                         : cpp_character_use_equipped_item(x.ch, x.a, x.b, x.point, x.d);
    case 28: return rust ? rs_character_wearing_servant_disguise(x.ch) : cpp_character_wearing_servant_disguise(x.ch);
    case 29: rust ? rs_cmd_add_gold() : cpp_cmd_add_gold(); return 0;
    }
    return 0;
}

// A random item for an argument: from the inventory, a character's equipment, a fresh one, or NULL.
static item_info *pick_item(bool fresh_ok)
{
    int k = rnd_in(4);
    if (k == 0 && party_inventory_count > 0)
        return party_inventory[rnd_in(party_inventory_count)].item;
    if (k == 1)
        return ch(rnd_in(NCHAR))->equipment[rnd_in(10)];
    if (k == 2 && fresh_ok)
        return alloc_random(num_item_types);
    return rnd_in(6) ? alloc_random(num_item_types) : NULL;
}

static image start, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long runs[RS_PI_COUNT] = { 0 }, diffs[RS_PI_COUNT] = { 0 }, total = 0;
    const bool trace = getenv("PI_DIFFTEST_TRACE") != NULL;   // names each case on stderr before it runs (a crash)
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = rnd_in(RS_PI_COUNT);
        args x;
        memset(&x, 0, sizeof x);
        int cnt = party_inventory_count;
        x.a = rnd_in(cnt + 3) - 1;   // a start index: -1 (from the first) or an entry; past the end is harmless, below -1 reads before the list
        x.b = rnd_in(7) - 1;
        x.c = rnd_in(2);
        x.d = rnd_in(9) - 2;
        x.flag = rnd_in(2) != 0;
        x.ch = ch(rnd_in(NCHAR));
        x.point = rnd_in(2) ? &point_store : NULL;
        switch (f) {
        case 2:
            if (cnt == 0) { f = 6; x.a = rnd_in(num_item_types + 4) - 2; break; }
            x.a = rnd_in(cnt);
            x.b = rnd_in(4) ? rnd_in(cnt) : x.a;
            break;
        case 3:
            if (shop_count == 0) { f = 6; x.a = rnd_in(num_item_types + 4) - 2; break; }
            x.a = rnd_in(shop_count);
            x.b = rnd_in(shop_count);
            break;
        case 1: case 5:
            x.a = rnd_in(shop_count + 3) - 1;
            break;
        case 6: case 20:
            x.a = rnd_in(num_item_types + 4) - 2;
            break;
        case 11:
            x.obj = ob(rnd_in(NOBJ));
            break;
        case 12:
            x.item = rnd_in(8) ? alloc_random(num_item_types) : NULL;
            if (rnd_in(3) == 0 && cnt > 0 && x.item)   // a type already in the list
                x.item->type = party_inventory[rnd_in(cnt)].item->type;
            break;
        case 13: case 14:
            x.a = rnd_in(4) == 0 && cnt > 0 ? (int)(party_inventory[rnd_in(cnt)].item->type - item_types)
                                            : rnd_in(num_item_types + 4) - 2;
            x.name = x.a >= 0 && x.a < num_item_types ? item_types[x.a].name : "No Such Item";
            break;
        case 15: case 17:
            if (cnt == 0) {
                party_inventory[0].item = alloc_random(num_item_types);
                party_inventory[0].count = rnd_in(4);
                party_inventory_count = cnt = 1;
            }
            x.a = rnd_in(cnt);
            x.entry = &party_inventory[x.a];
            break;
        case 18: case 19: case 25:
            x.type = rnd_in(5) ? &item_types[rnd_in(num_item_types)] : NULL;
            if (rnd_in(3) == 0) {   // an equipped type
                item_info *e = x.ch->equipment[rnd_in(10)];
                if (e)
                    x.type = e->type;
            }
            break;
        case 21: case 22:
            x.eq = rnd_in(8) ? x.ch->equipment : NULL;
            break;
        case 23:
            x.a = rnd_in(10);
            x.item = pick_item(true);
            break;
        case 24: case 27:
            x.a = rnd_in(10);
            break;
        case 26:
            x.item = pick_item(false);
            x.item2 = rnd_in(3) == 0 ? x.item : pick_item(false);
            break;
        }
        if (trace)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
        take(&start);

        item_info *o1 = (item_info *)&point_store, *o2 = (item_info *)&point_store;
        log_len = 0;
        call_log[0] = 0;
        frand_state = frand_start;
        long long r_cpp = call(f, false, x, &o1, &o2);
        take(&after_cpp);
        item_info *o1_cpp = o1, *o2_cpp = o2;
        memcpy(log_cpp, call_log, log_len + 1);

        put(&start);
        o1 = o2 = (item_info *)&point_store;
        log_len = 0;
        call_log[0] = 0;
        frand_state = frand_start;
        long long r_rs = call(f, true, x, &o1, &o2);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
        else if (o1_cpp != o1 || o2_cpp != o2)
            what = "out-parameters";
#ifndef PI_CHECK_GLUE
        else if (strcmp(log_cpp, call_log))
#else
        else if (false)
#endif
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s (cpp %lld rs %lld)\n", n, fn_names[f], what, r_cpp, r_rs);
                if (!strcmp(what, "call log"))
                    printf("  C++:  %.400s\n  Rust: %.400s\n", log_cpp, call_log);
            }
        }
        put(&start);
    }
    printf("party_inventory difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
#ifdef PI_CHECK_GLUE
    unsigned long long glue_diffs = rust_party_inventory_differences();
    printf("check-glue mode: the glue's check wrappers counted %llu differences\n", glue_diffs);
    if (glue_diffs)
        total++;
#endif
    for (int f = 0; f < RS_PI_COUNT; f++)
        printf("  %-40s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
