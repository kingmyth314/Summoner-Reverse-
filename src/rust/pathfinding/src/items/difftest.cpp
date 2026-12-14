// The differential test of the Rust port's items module (2026-12-14, round 3: src/rust/notes/items.md;
// tools/rust-items-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 29 ported functions of game/items.cpp run on random fake worlds: a random item type table (every kind and an
// invalid one, slots, flags, charge effects, skill / resist / stat mods with negative, zero, NaN and extreme values,
// status effects, restricted masks, weapon and armour fields with zero, NaN and negative speeds and weights, weapon
// classes past 31, triggered effects, descriptions, "Unknown#Known" names, the summoning rings, Backpack / Leather
// Bag / Gold / TigerAxe, the hero model names in mixed case, meshes), the item record pool with some records
// allocated, four fake characters (type, flags 0x100 / 0x2000000, species 0-3, others, 0x57 and 0xce, the anim class
// mask, the skill answers of skill_allowed / get_skill including NaN and -999999, equipment, attachment 0), both
// living lists, game_flags (multiplayer bit), resolution_index 0-2, the localize slot tables. Each case calls one
// function on the C++ reference body (cpp_<name>, the unit compiled with RUST_ITEMS) and, from the same start, on the
// Rust export (rs_<name>). Compared: the return value, item_types (the whole table when it is full, else the first
// 72 records), num_item_types, the item pool, ring_info_text, materials, items_table_checksum, the characters, the
// caller's name buffer, and the ordered log of every call into other C++ (the mocks below). Exit code 0 when nothing
// differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <setjmp.h>
#include "engine/rust/items_rust.h"
#include "engine/objects/item_paging.h"
#include "engine/spells/spells.h"
#include "levelscripts/savegame.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/os/debug.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/ca/skeleton.h"
#include "summoner/summoner.h"

// ---- The game data the unit reads that is not the unit's own (items.cpp defines its own data) ----
int game_flags;
int resolution_index;
char *localize_strings[1000];
skill_info skill_table[MAX_SKILLS];
char **spell_display_names[MAX_SPELLS];
// living_list, living_list_inactive (Character sentinels) and savegame_state are left to the generated data stubs
// (64 KB of zeros each): only their bytes are used here.

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_float(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log ----
static char call_log[1 << 16];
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

// ---- the fake world ----
enum { NCHAR = 4, NMOD = 24, NSMOD = 8, NCE = 8, NTE = 6 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i))
            return i;
    return p ? -2 : -1;
}
static unsigned char *sentinel(int k) { return k ? (unsigned char *)&living_list_inactive : (unsigned char *)&living_list; }
static void set_next(unsigned char *c, unsigned char *next) { memcpy(c + offsetof(Character, live_next), &next, sizeof next); }

static item_mod mod_pool[NMOD];
static item_stat_mod smod_pool[NSMOD];
static item_charge_effect ce_pool[NCE];
static item_triggered_effect te_pool[NTE];
static char type_names[MAX_ITEM_TYPES][40];
static char descriptions[8][160];
static char loc_text[1000][24];
static char *loc_slots[64];              // the targets of the char ** tables (skills, spells, damage, stats, status)
static char loc_slot_text[64][16];
static int skill_ok[NCHAR][64];
static float skill_val[NCHAR][64];
static int savegame_seed, page_fail_type, slot_mode;
static char name_buf[256];
static unsigned tf_counter;

static const char *const ring_names[8] = {
    "Ring of Darkness", "Ring of Light", "Ring of Fire", "Ring of Stone", "Ring of Water", "Ring of Four Winds",
    "Ring of Forest", "Ring of Jade",
};
static const char *const special_names[8] = { "Backpack", "Leather Bag", "Gold", "TigerAxe", "backpack", "GOLD",
                                               "leather bag", "Tigeraxe" };
static const char *const hero_names[10] = { "joseph", "Heavy Joseph", "JEKHAR", "heavy jekhar", "Flece",
                                            "heavy flece", "Rosalind", "rosalind ", "heavy rosalind", "" };

// ---- the mocks: every game function the unit (and the glue's shims) call; each logs and answers from the state ----
TextFile::TextFile() { logf("tf() "); }
TextFile::~TextFile() { logf("~tf() "); }
int TextFile::Open(const char *name, int path_id) { logf("tf_open(%s,%x) ", name, path_id); return 0; }
unsigned int TextFile::Checksum() { logf("tf_checksum "); return 0x1234567u + tf_counter++; }
void TextFile::Expect(const char *str) { logf("expect(%s) ", str); }
float TextFile::ParseFloat() { tf_counter++; logf("pfloat "); return (float)(tf_counter % 9) * 0.375f - 1.0f; }
bool TextFile::Accept(const char *str) { logf("accept(%s) ", str); return true; }
void TextFile::Close() { logf("tf_close "); }
void TextFile::Rewind() { logf("rewind "); }
bool TextFile::SkipTo(const char *str, const char *stop) { logf("skipto(%s) ", str); return true; }
char *localize_get_language_name() { logf("lang "); return (char *)"English"; }
void NoRlsAllocPool::Init(void *buffer, int size)
{
    logf("pool_init(%lld,%d) ", (long long)((char *)buffer - items_alloc_buffer), size);
}
void NoRlsAllocPool::Reset() { logf("pool_reset "); }
void vim_free(vim *mesh) { logf("vim_free(%llx) ", (unsigned long long)(uintptr_t)mesh); }
int name_hash_nocase(const char *name)
{
    unsigned h = 0;
    for (const char *p = name; *p; p++)
        h = h * 31 + (unsigned)(*p | 0x20);
    logf("hash(%s) ", name);
    return (int)h;
}
bool Character::skill_allowed(int skill)
{
    int i = char_index(this);
    logf("skill_allowed(%d,%d) ", i, skill);
    return skill_ok[i][skill & 63] != 0;
}
float Character::get_skill(int skill)
{
    int i = char_index(this);
    logf("get_skill(%d,%d) ", i, skill);
    return skill_val[i][skill & 63];
}
int savegame::get_int(int level, const char *name)
{
    logf("get_int(%d,%s) ", level, name);
    static const int vals[] = { 0, 59999, 60000, 1234567, -5, 2147483647, -2147483647 - 1, 100 };
    return vals[(savegame_seed + strlen(name)) % 8];
}
int savegame::get_flag(int level, const char *name)
{
    logf("get_flag(%d,%s) ", level, name);
    return savegame_seed & 1;
}
char *int_to_string_with_commas(char *dest, int size, int value)
{
    logf("commas(%d,%d) ", size, value);
    char b[32];
    snprintf(b, sizeof b, "%d", value);
    int len = (int)strlen(b), o = 0;
    for (int i = 0; i < len; i++) {
        dest[o++] = b[i];
        int left = len - i - 1;
        if (left > 0 && left % 3 == 0 && b[i] != '-')
            dest[o++] = ',';
    }
    dest[o] = 0;
    return dest;
}
char *localize_string_or_invalid(char **p)
{
    bool ok = (p >= loc_slots && p < loc_slots + 64) || (p >= localize_strings && p < localize_strings + 1000);
    if (!ok) {
        fprintf(stderr, "localize_string_or_invalid: slot %p outside the tables, called from %p (main at %p)\n",
                (void *)p, __builtin_return_address(0), (void *)&rec_index);
        fprintf(stderr, "  calls so far: %s\n", call_log);
        exit(3);
    }
    logf("loc(%s) ", *p ? *p : "-");
    return *p ? *p : (char *)"INVALID";
}
char *localize_item_name(const char *name)
{
    logf("loc_item(%s) ", name);
    return (char *)name;
}
// A splitter by characters: a line holds max_w / 40 characters (7, 9 or 11) or ends at '\n'; at most max_lines.
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    logf("split(%d,%d,%d,%d) ", max_w, max_lines, ignore_char, font);
    int per = max_w / 40, n = 0, i = 0, len = (int)strlen(s);
    if (per < 1)
        per = 1;
    while (i < len && n < max_lines) {
        if (s[i] == ' ') {
            i++;
            continue;
        }
        int start = i, k = 0;
        while (i < len && s[i] != '\n' && k < per) {
            i++;
            k++;
        }
        offset_array[n] = start;
        len_array[n] = i - start;
        n++;
        if (i < len && s[i] == '\n')
            i++;
    }
    return n;
}
// The C runtime's setjmp / longjmp (they restore the callee-saved XMM registers; __builtin_longjmp does not on Win64,
// which corrupted a vectorised loop's constants in main after a DebugError jump: observed 2026-12-14).
static jmp_buf debug_jmp;
void DebugError(const char *file, int line, const char *msg)
{
    logf("DebugError(%s,%d,%s) ", strrchr(file, '\\') ? strrchr(file, '\\') + 1 : file, line, msg);
    longjmp(debug_jmp, 1);
}
void items_reset_paging() { logf("reset_paging "); }
int item_page_in(int type, int slot, int unused)
{
    logf("page_in(%d,%d,%d) ", type, slot, unused);
    return type == page_fail_type ? 0 : 1;
}
void item_page_out_all(int slot) { logf("page_out_all(%d) ", slot); }
void item_paging_find_player_slot(Character *character, int *slot1, int *slot2)
{
    int i = char_index(character);
    logf("find_slot(%d) ", i);
    int sp = character->info->species;
    if (slot_mode == 0 || sp < 0 || sp > 3) {
        *slot1 = -1;
        *slot2 = -1;
    } else {
        *slot1 = sp * 2;
        *slot2 = sp * 2 + 1;
    }
}

// ---- the public names: in the plain test the C++ bodies call the C++ (the Rust calls its own functions) ----
#ifndef IT_CHECK_GLUE
void items_init() { cpp_items_init(); }
void item_types_free() { cpp_item_types_free(); }
void item_types_reset_identified() { cpp_item_types_reset_identified(); }
void items_init_pool() { cpp_items_init_pool(); }
void item_free(item_info *item) { cpp_item_free(item); }
item_info *item_create(int type) { return cpp_item_create(type); }
item_info *item_create_by_name(const char *name) { return cpp_item_create_by_name(name); }
item_info *item_create_weapon(int type) { return cpp_item_create_weapon(type); }
item_info *item_alloc() { return cpp_item_alloc(); }
item_info *item_create_armor(int type) { return cpp_item_create_armor(type); }
item_info *item_create_misc(int type) { return cpp_item_create_misc(type); }
item_info *item_create_misc_by_name(const char *name) { return cpp_item_create_misc_by_name(name); }
int item_type_find(const char *name) { return cpp_item_type_find(name); }
int item_type_find_by_hash(int hash) { return cpp_item_type_find_by_hash(hash); }
bool weapon_is_ranged(weapon_info *w) { return cpp_weapon_is_ranged(w); }
bool item_type_is_stackable(ItemType *type) { return cpp_item_type_is_stackable(type); }
bool character_can_equip_item(Character *c, item_info *item) { return cpp_character_can_equip_item(c, item); }
bool character_meets_item_requirements(Character *c, ItemType *type) { return cpp_character_meets_item_requirements(c, type); }
bool item_can_destroy(item_info *item) { return cpp_item_can_destroy(item); }
bool item_is_identified(item_info *item) { return cpp_item_is_identified(item); }
bool item_type_is_identified(ItemType *type) { return cpp_item_type_is_identified(type); }
bool item_has_magic_info(item_info *item) { return cpp_item_has_magic_info(item); }
bool character_species_can_use_item(Character *c, item_info *item) { return cpp_character_species_can_use_item(c, item); }
bool character_species_can_use_type(Character *c, ItemType *type) { return cpp_character_species_can_use_type(c, type); }
char *ring_format_info(item_info *item) { return cpp_ring_format_info(item); }
void items_level_load() { cpp_items_level_load(); }
void items_level_unload() { cpp_items_level_unload(); }
void item_get_display_name(char *buf, ItemType *type) { cpp_item_get_display_name(buf, type); }
int hero_model_index(const char *name) { return cpp_hero_model_index(name); }
#endif

// ---- the random world ----
static item_mod *rnd_mod(bool resist)
{
    if (rnd_in(3))
        return NULL;
    // separate halves for the two kinds: a resist mod's id indexes the 7 damage type names
    item_mod *m = &mod_pool[rnd_in(NMOD / 2) + (resist ? NMOD / 2 : 0)];
    m->id = resist ? rnd_in(7) : rnd_in(4) ? rnd_in(36) : 0x14 + rnd_in(2);
    static const float special[] = { 0.0f, -0.0f, 0.05f, -0.05f, 0.25f, -1.0f, 0.15f, 0.35f, 1e6f, -1e6f, 3e9f };
    m->value = rnd_in(4) ? special[rnd_in(11)] : rnd_in(20) == 0 ? NAN : rnd_float(-2.0f, 2.0f);
    return m;
}
static item_info *alloc_record(int type)
{
    item_info *it = item_free_list;
    item_free_list = it->next;
    it->next = NULL;
    it->_unk0c = -1;
    items_num_allocated++;
    it->type = &item_types[type];
    it->charges = rnd_in(6) - 1;
    return it;
}
static void random_world()
{
    memset(item_types, 0, sizeof item_types);
    num_item_types = rnd_in(16) == 0 ? MAX_ITEM_TYPES : 4 + rnd_in(60);
    for (int i = 0; i < NCE; i++) {
        static const float disp[] = { 0.0f, 0.3f, 1.0f, 2.0f, -0.5f, NAN };
        ce_pool[i].spell = rnd_in(MAX_SPELLS);
        ce_pool[i].max_charges = rnd_in(6) - 1;
        ce_pool[i].disposable = disp[rnd_in(6)];
    }
    for (int i = 0; i < NSMOD; i++) {
        static const int vals[] = { 0, 5, -5, 100, -2147483647 - 1, 2147483647 };
        smod_pool[i].stat = rnd_in(2);
        smod_pool[i].value = vals[rnd_in(6)];
    }
    for (int i = 0; i < NTE; i++)
        te_pool[i].spell = rnd_in(MAX_SPELLS);
    for (int i = 0; i < 8; i++) {
        int len = i < 6 ? rnd_in(40) : 100 + rnd_in(50);   // the last two are long (16 split lines)
        for (int k = 0; k < len; k++)
            descriptions[i][k] = rnd_in(9) == 0 ? ' ' : rnd_in(30) == 0 ? '\n' : (char)('a' + rnd_in(26));
        descriptions[i][len] = 0;
    }
    for (int i = 0; i < num_item_types; i++) {
        ItemType *t = &item_types[i];
        int k = rnd_in(12);
        if (k == 0)
            snprintf(type_names[i], sizeof type_names[i], "%s", ring_names[rnd_in(8)]);
        else if (k == 1)
            snprintf(type_names[i], sizeof type_names[i], "%s", special_names[rnd_in(8)]);
        else if (k == 2)
            snprintf(type_names[i], sizeof type_names[i], "Unknown %d#Known %d", i, i);
        else if (k == 3)
            snprintf(type_names[i], sizeof type_names[i], "#Hash %d", i);
        else
            snprintf(type_names[i], sizeof type_names[i], "Item %d", i % 50);   // duplicates past 50
        t->name = type_names[i];
        t->kind = rnd_in(10) == 0 ? 3 : rnd_in(3);
        t->value = rnd_in(4) ? rnd_in(100000) : (int)rnd();
        t->slot = rnd_in(11) - 1;
        t->flags = (ushort)(rnd() & 0x1f);
        t->restricted = rnd_in(2) ? 0xf : (ubyte)rnd_in(16);
        t->mesh = rnd_in(3) ? NULL : (vim *)(uintptr_t)(0x10000 + 16 * i);
        t->charge_effect = rnd_in(3) ? NULL : &ce_pool[rnd_in(NCE)];
        bool long_desc = rnd_in(10) == 0;
        for (int j = 0; j < 4; j++) {
            t->skill_mods[j] = long_desc ? NULL : rnd_mod(false);
            t->resist_mods[j] = long_desc ? NULL : rnd_mod(true);
        }
        for (int j = 0; j < 2; j++)
            t->stat_mods[j] = long_desc || rnd_in(3) ? NULL : &smod_pool[rnd_in(NSMOD)];
        for (int j = 0; j < 9; j++)
            t->status_effects[j] = long_desc || rnd_in(4) ? -1 : (signed char)rnd_in(5);
        if (long_desc)
            t->flags &= ~ITF_STEALTH;
        static const float speeds[] = { 0.0f, 1.0f, 0.5f, 1.25f, -2.0f, 0.001f, 1000.0f };
        if (t->kind == 1) {
            t->armour_speed = rnd_in(10) == 0 ? NAN : speeds[rnd_in(7)];
            t->armour_weight = rnd_in(3) ? 0.0f : rnd_in(8) == 0 ? NAN : rnd_float(-0.5f, 3.0f);
            t->protection = rnd_in(8) == 0 ? -0.25f : rnd_float(0.0f, 1.0f);
            t->armour_triggered_effect = rnd_in(3) ? NULL : &te_pool[rnd_in(NTE)];
        } else {
            t->damage = (ushort)rnd();
            t->weapon_flags = (ushort)rnd_in(16);
            t->weapon_skill = rnd_in(12);
            t->speed = rnd_in(10) == 0 ? NAN : speeds[rnd_in(7)];
            t->weight = rnd_in(3) ? 0.0f : rnd_in(8) == 0 ? NAN : rnd_float(-0.5f, 3.0f);
            t->weapon_class = rnd_in(8) == 0 ? 32 + rnd_in(8) : rnd_in(9);
            t->weapon_triggered_effect = rnd_in(3) ? NULL : &te_pool[rnd_in(NTE)];
        }
        t->description = rnd_in(3) ? NULL : long_desc ? descriptions[6 + rnd_in(2)] : descriptions[rnd_in(6)];
        if (long_desc)
            t->charge_effect = NULL;
    }
    // Backpack, Leather Bag and Gold exist (else items_level_load loops in DebugError, as the game would).
    if (rnd_in(8)) {
        for (int k = 0; k < 3; k++) {
            int i = rnd_in(num_item_types);
            snprintf(type_names[i], sizeof type_names[i], "%s", special_names[k]);
        }
    }
    // the localize strings: short, with the formats the unit's sprintf calls expect
    for (int i = 0; i < 1000; i++) {
        snprintf(loc_text[i], sizeof loc_text[i], "x%d", i % 100);
        localize_strings[i] = loc_text[i];
    }
    static const struct { int id; const char *s; } fmts[] = {
        { 280, "P%d\n" }, { 278, "S%3.2f\n" }, { 277, "D%d\n" }, { 299, "R%s+%d\n" }, { 300, "R%s-%d\n" },
        { 303, "C%s(%d/%d)" }, { 304, "E%s\n" }, { 312, "H%d\n" }, { 311, "H%d" }, { 281, "Ring%\n" },
        { 282, "Av\n" }, { 275, "gp\n" }, { 279, "S1\n" }, { 301, "St:" }, { 313, "By " },
    };
    for (auto &f : fmts)
        snprintf(loc_text[f.id], sizeof loc_text[f.id], "%s", f.s);
    for (int i = 0; i < 64; i++) {
        snprintf(loc_slot_text[i], sizeof loc_slot_text[i], "n%d", i);
        loc_slots[i] = rnd_in(20) ? loc_slot_text[i] : NULL;
    }
    for (int i = 0; i < MAX_SKILLS; i++)
        skill_table[i].name = &loc_slots[i % 64];
    for (int i = 0; i < MAX_SPELLS; i++)
        spell_display_names[i] = &loc_slots[(i * 7) % 64];
    // the item pool, as items_init_pool, then some records allocated
    memset(item_records, 0x5a, sizeof item_records);
    item_free_list = NULL;
    for (int i = 0; i < MAX_ITEMS; i++) {
        item_records[i].next = item_free_list;
        item_free_list = &item_records[i];
    }
    items_num_allocated = rnd_in(5);
    int nalloc = rnd_in(40);
    for (int i = 0; i < nalloc; i++)
        alloc_record(rnd_in(num_item_types));
    // the characters and the two living lists
    memset(sentinel(0), 0, sizeof(Character));
    memset(sentinel(1), 0, sizeof(Character));
    unsigned char *last[2] = { sentinel(0), sentinel(1) };
    for (int i = 0; i < NCHAR; i++) {
        memset(chars[i].bytes, 0, sizeof chars[i].bytes);
        memset(infos[i].bytes, 0, sizeof infos[i].bytes);
        Character *c = ch(i);
        static const int types[] = { 7, 7, 9, 1 };
        c->type = types[rnd_in(4)];
        c->handle = (int)(rnd() & 0xffff);
        c->flags = rnd() & 0x2000100u;
        c->info = (char_info *)infos[i].bytes;
        static const int species[] = { 0, 1, 2, 3, 0, 1, 2, 3, -1, 5, 0x57, 0xce };
        c->info->species = species[rnd_in(12)];
        c->info->anim_class_mask = rnd();
        for (int k = 0; k < 10; k++)
            c->equipment[k] = rnd_in(2) ? NULL : alloc_record(rnd_in(num_item_types));
        c->attachments[0].item_type = rnd_in(num_item_types + 2) - 1;
        for (int k = 0; k < 64; k++) {
            static const float vals[] = { 0.0f, -999999.0f, 0.05f, 0.5f, 1.0f, 2.5f, -0.25f, NAN };
            skill_ok[i][k] = rnd_in(4) != 0;
            skill_val[i][k] = rnd_in(3) ? vals[rnd_in(8)] : rnd_float(-1.0f, 3.0f);
        }
        // the C++ dereferences equipment[5] when [9] is set (items_level_load, an original quirk): keep it set then
        if (c->equipment[9] && !c->equipment[5])
            c->equipment[5] = alloc_record(rnd_in(num_item_types));
        int list = rnd_in(3);
        if (list < 2) {
            set_next(last[list], chars[i].bytes);
            last[list] = chars[i].bytes;
        }
    }
    set_next(last[0], sentinel(0));
    set_next(last[1], sentinel(1));
    game_flags = rnd_in(4) == 0 ? 2 : (int)(rnd() & ~2u);
    resolution_index = rnd_in(3);
    savegame_seed = rnd_in(16);
    page_fail_type = rnd_in(20) == 0 ? rnd_in(num_item_types) : -100;
    slot_mode = rnd_in(2);
    memset(ring_info_text, 0x33, sizeof ring_info_text);
    memset(materials, 0x44, sizeof materials);
    items_table_checksum = rnd();
    memset(name_buf, 0x66, sizeof name_buf);
    tf_counter = 0;
}

// ---- the state image ----
struct image {
    ItemType types[MAX_ITEM_TYPES];
    int ntypes, nalloc;
    item_info recs[MAX_ITEMS];
    item_info *free_list;
    char ring[sizeof ring_info_text];
    material mats[MAX_MATERIALS];
    unsigned checksum;
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    unsigned char lists[2][sizeof(Character)];
    char buf[sizeof name_buf];
};
static void take(image *s)
{
    memcpy(s->types, item_types, sizeof s->types);
    s->ntypes = num_item_types;
    s->nalloc = items_num_allocated;
    memcpy(s->recs, item_records, sizeof s->recs);
    s->free_list = item_free_list;
    memcpy(s->ring, ring_info_text, sizeof s->ring);
    memcpy(s->mats, materials, sizeof s->mats);
    s->checksum = items_table_checksum;
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->lists[0], sentinel(0), sizeof(Character));
    memcpy(s->lists[1], sentinel(1), sizeof(Character));
    memcpy(s->buf, name_buf, sizeof s->buf);
}
static void put(const image *s)
{
    memcpy(item_types, s->types, sizeof s->types);
    num_item_types = s->ntypes;
    items_num_allocated = s->nalloc;
    memcpy(item_records, s->recs, sizeof s->recs);
    item_free_list = s->free_list;
    memcpy(ring_info_text, s->ring, sizeof s->ring);
    memcpy(materials, s->mats, sizeof s->mats);
    items_table_checksum = s->checksum;
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(sentinel(0), s->lists[0], sizeof(Character));
    memcpy(sentinel(1), s->lists[1], sizeof(Character));
    memcpy(name_buf, s->buf, sizeof s->buf);
}
static bool same(const image *a, const image *b, const char **what)
{
    size_t nt = a->ntypes >= MAX_ITEM_TYPES ? MAX_ITEM_TYPES : 72;
    if (memcmp(a->types, b->types, nt * sizeof(ItemType)) || a->ntypes != b->ntypes) { *what = "item types"; return false; }
    if (memcmp(a->recs, b->recs, sizeof a->recs) || a->free_list != b->free_list || a->nalloc != b->nalloc) { *what = "item pool"; return false; }
    if (memcmp(a->ring, b->ring, sizeof a->ring)) { *what = "ring_info_text"; return false; }
    if (memcmp(a->mats, b->mats, sizeof a->mats) || a->checksum != b->checksum) { *what = "materials / checksum"; return false; }
    if (memcmp(a->c, b->c, sizeof a->c) || memcmp(a->i, b->i, sizeof a->i)) { *what = "characters"; return false; }
    if (memcmp(a->lists, b->lists, sizeof a->lists)) { *what = "living lists"; return false; }
    if (memcmp(a->buf, b->buf, sizeof a->buf)) { *what = "name buffer"; return false; }
    return true;
}
static const char *const fn_names[RS_IT_COUNT] = {
    "items_init", "item_types_free", "item_types_reset_identified", "items_init_pool", "item_free", "item_create",
    "item_create_by_name", "item_create_weapon", "item_alloc", "item_create_armor", "item_create_misc",
    "item_create_misc_by_name", "item_type_find", "item_type_find_by_hash", "weapon_is_ranged",
    "item_type_is_stackable", "character_can_equip_item", "character_meets_item_requirements", "item_can_destroy",
    "item_is_identified", "item_type_is_identified", "item_has_magic_info", "character_species_can_use_item",
    "character_species_can_use_type", "ring_format_info", "items_level_load", "items_level_unload",
    "item_get_display_name", "hero_model_index",
};
// One case's arguments, drawn before either side runs.
struct args {
    int type, hash;
    const char *name;
    item_info *item;
    ItemType *t;
    Character *c;
};

// --check-glue (IT_CHECK_GLUE): the glue is compiled with RUST_ITEMS_CHECK and keeps its public names, and the "Rust
// side" of a case calls them: the check wrapper runs the Rust and the C++ (or the C++ alone for a trace-only
// function) and must leave the C++'s result and state, with no difference counted. The call log is not compared.
#ifdef IT_CHECK_GLUE
unsigned long long rust_items_differences();
#define rs_items_init items_init
#define rs_item_types_free item_types_free
#define rs_item_types_reset_identified item_types_reset_identified
#define rs_items_init_pool items_init_pool
#define rs_item_free item_free
#define rs_item_create item_create
#define rs_item_create_by_name item_create_by_name
#define rs_item_create_weapon item_create_weapon
#define rs_item_alloc item_alloc
#define rs_item_create_armor item_create_armor
#define rs_item_create_misc item_create_misc
#define rs_item_create_misc_by_name item_create_misc_by_name
#define rs_item_type_find item_type_find
#define rs_item_type_find_by_hash item_type_find_by_hash
#define rs_weapon_is_ranged weapon_is_ranged
#define rs_item_type_is_stackable item_type_is_stackable
#define rs_character_can_equip_item character_can_equip_item
#define rs_character_meets_item_requirements character_meets_item_requirements
#define rs_item_can_destroy item_can_destroy
#define rs_item_is_identified item_is_identified
#define rs_item_type_is_identified item_type_is_identified
#define rs_item_has_magic_info item_has_magic_info
#define rs_character_species_can_use_item character_species_can_use_item
#define rs_character_species_can_use_type character_species_can_use_type
#define rs_ring_format_info ring_format_info
#define rs_items_level_load items_level_load
#define rs_items_level_unload items_level_unload
#define rs_item_get_display_name item_get_display_name
#define rs_hero_model_index hero_model_index
#endif

#define SIDE(rs, cpp) (rust ? (rs) : (cpp))
static long long call(int f, bool rust, const args &x)
{
    switch (f) {
    case 0: SIDE(rs_items_init(), cpp_items_init()); return 0;
    case 1: SIDE(rs_item_types_free(), cpp_item_types_free()); return 0;
    case 2: SIDE(rs_item_types_reset_identified(), cpp_item_types_reset_identified()); return 0;
    case 3: SIDE(rs_items_init_pool(), cpp_items_init_pool()); return 0;
    case 4: SIDE(rs_item_free(x.item), cpp_item_free(x.item)); return 0;
    case 5: return rec_index(SIDE(rs_item_create(x.type), cpp_item_create(x.type)));
    case 6: return rec_index(SIDE(rs_item_create_by_name(x.name), cpp_item_create_by_name(x.name)));
    case 7: return rec_index(SIDE(rs_item_create_weapon(x.type), cpp_item_create_weapon(x.type)));
    case 8: return rec_index(SIDE(rs_item_alloc(), cpp_item_alloc()));
    case 9: return rec_index(SIDE(rs_item_create_armor(x.type), cpp_item_create_armor(x.type)));
    case 10: return rec_index(SIDE(rs_item_create_misc(x.type), cpp_item_create_misc(x.type)));
    case 11: return rec_index(SIDE(rs_item_create_misc_by_name(x.name), cpp_item_create_misc_by_name(x.name)));
    case 12: return SIDE(rs_item_type_find(x.name), cpp_item_type_find(x.name));
    case 13: return SIDE(rs_item_type_find_by_hash(x.hash), cpp_item_type_find_by_hash(x.hash));
    case 14: return SIDE(rs_weapon_is_ranged(&x.t->weapon), cpp_weapon_is_ranged(&x.t->weapon));
    case 15: return SIDE(rs_item_type_is_stackable(x.t), cpp_item_type_is_stackable(x.t));
    case 16: return SIDE(rs_character_can_equip_item(x.c, x.item), cpp_character_can_equip_item(x.c, x.item));
    case 17: return SIDE(rs_character_meets_item_requirements(x.c, x.t), cpp_character_meets_item_requirements(x.c, x.t));
    case 18: return SIDE(rs_item_can_destroy(x.item), cpp_item_can_destroy(x.item));
    case 19: return SIDE(rs_item_is_identified(x.item), cpp_item_is_identified(x.item));
    case 20: return SIDE(rs_item_type_is_identified(x.t), cpp_item_type_is_identified(x.t));
    case 21: return SIDE(rs_item_has_magic_info(x.item), cpp_item_has_magic_info(x.item));
    case 22: return SIDE(rs_character_species_can_use_item(x.c, x.item), cpp_character_species_can_use_item(x.c, x.item));
    case 23: return SIDE(rs_character_species_can_use_type(x.c, x.t), cpp_character_species_can_use_type(x.c, x.t));
    case 24: {
        char *p = SIDE(rs_ring_format_info(x.item), cpp_ring_format_info(x.item));
        return p == ring_info_text ? 1 : p ? 2 : 0;
    }
    case 25: SIDE(rs_items_level_load(), cpp_items_level_load()); return 0;
    case 26: SIDE(rs_items_level_unload(), cpp_items_level_unload()); return 0;
    case 27: SIDE(rs_item_get_display_name(name_buf, x.t), cpp_item_get_display_name(name_buf, x.t)); return 0;
    case 28: return SIDE(rs_hero_model_index(x.name), cpp_hero_model_index(x.name));
    }
    return 0;
}
// One side of a case; a DebugError (items_level_load with a missing or unpageable item) jumps back here.
static long long run_side(int f, bool rust, const args &x)
{
    if (setjmp(debug_jmp))
        return -1000;
    return call(f, rust, x);
}

static item_info *pick_item()
{
    int k = rnd_in(3);
    if (k == 0) {
        item_info *e = ch(rnd_in(NCHAR))->equipment[rnd_in(10)];
        if (e)
            return e;
    }
    return alloc_record(rnd_in(num_item_types));
}
static const char *pick_name()
{
    int k = rnd_in(6);
    if (k == 0)
        return "No Such Item";
    if (k == 1)
        return special_names[rnd_in(8)];
    if (k == 2)
        return ring_names[rnd_in(8)];
    if (k == 3)
        return hero_names[rnd_in(10)];
    return item_types[rnd_in(num_item_types)].name;
}

static image start, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long runs[RS_IT_COUNT] = { 0 }, diffs[RS_IT_COUNT] = { 0 }, total = 0, overflow = 0, longjmps = 0;
    const bool trace = getenv("IT_DIFFTEST_TRACE") != NULL;   // names each case on stderr before it runs (a crash)
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = rnd_in(RS_IT_COUNT);
        args x;
        memset(&x, 0, sizeof x);
        x.type = rnd_in(8) == 0 ? (rnd_in(2) ? MAX_ITEM_TYPES - 1 + rnd_in(3) : -1 - rnd_in(2)) : rnd_in(num_item_types + 2);
        x.name = pick_name();
        x.hash = rnd_in(4) ? name_hash_nocase(item_types[rnd_in(num_item_types)].name) : (int)rnd();
        x.t = &item_types[rnd_in(num_item_types)];
        x.c = ch(rnd_in(NCHAR));
        x.item = pick_item();
        if ((f == 16 || f == 17) && rnd_in(2)) {
            // what a party member could really try: an identified, equippable type for its species and weapon class,
            // so the skill tests are reached
            ItemType *t = f == 16 ? x.item->type : x.t;
            t->restricted = 0xf;
            if (t->slot == -1)
                t->slot = 4;
            if (rnd_in(4))
                t->flags &= ~ITF_NOT_IDENTIFIED;
            if (rnd_in(4)) {
                x.c->type = 7;
                x.c->flags &= ~0x100u;
            }
            if (rnd_in(4) && t->kind == 0)
                x.c->info->anim_class_mask |= 1u << (t->weapon_class & 31);
        }
        log_len = 0;
        call_log[0] = 0;
        if (trace)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
        if (trace && f == 24) {
            ItemType *t = x.item->type;
            fprintf(stderr, "  type %ld kind %d", (long)(t - item_types), t->kind);
            for (int j = 0; j < 4; j++)
                fprintf(stderr, " s%d r%d", t->skill_mods[j] ? t->skill_mods[j]->id : -9, t->resist_mods[j] ? t->resist_mods[j]->id : -9);
            for (int j = 0; j < 2; j++)
                fprintf(stderr, " st%d", t->stat_mods[j] ? t->stat_mods[j]->stat : -9);
            fprintf(stderr, " ce%d\n", t->charge_effect ? t->charge_effect->spell : -9);
        }
        take(&start);

        tf_counter = 0;
        long long r_cpp = run_side(f, false, x);
        take(&after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);
        if (r_cpp == -1000)
            longjmps++;
        if (trace)
            fprintf(stderr, "  C++ side done (ring_info_text %zu bytes)\n", strnlen(ring_info_text, sizeof ring_info_text));

        put(&start);
        log_len = 0;
        call_log[0] = 0;
        tf_counter = 0;
        long long r_rs = run_side(f, true, x);
        take(&after_rs);
        if (f == 24 && strnlen(ring_info_text, sizeof ring_info_text) >= sizeof ring_info_text - 1)
            overflow++;

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
#ifndef IT_CHECK_GLUE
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
                    printf("  C++:  %.600s\n  Rust: %.600s\n", log_cpp, call_log);
                if (!strcmp(what, "ring_info_text"))
                    printf("  C++:  %.512s\n  Rust: %.512s\n", after_cpp.ring, after_rs.ring);
            }
        }
        put(&start);
    }
    printf("items difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    printf("  (DebugError jumps %ld; ring_info_text filled to its end %ld times; split-16 events %llu)\n", longjmps,
           overflow, rs_items_counters[RS_IT_COUNT]);
#ifdef IT_CHECK_GLUE
    unsigned long long glue_diffs = rust_items_differences();
    printf("check-glue mode: the glue's check wrappers counted %llu differences\n", glue_diffs);
    if (glue_diffs)
        total++;
#endif
    if (overflow)
        total++;
    for (int f = 0; f < RS_IT_COUNT; f++)
        printf("  %-40s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
