// The differential test of the Rust port's module char_records (round 11, 2026-12-19; src/rust/notes/char_records.md),
// built and run by tools/rust-char_records-difftest.mjs. Not original code. No game files.
//
// The C++ reference is the unit's own text: the .mjs cuts the 29 rename windows out of game/living_entity.cpp
// (char_records_extract.inc). Every case builds a random world (characters, char_infos, items, item types, players,
// speech, script objects), calls one function's C++ body (cpp_*) directly, puts the world back and calls its public
// name, which is the glue's: the Rust in the plain build of this test, the glue's check mode (both sides, the recorder)
// in the build with RUST_CHAR_RECORDS_CHECK. Compared: the result, every byte of the world, the random numbers drawn,
// and the ordered log of the calls into other code. Every callee is a mock here. The calls that change the game
// ("world") must be the same in both builds, which shows that check mode makes none twice; the pure ones are compared
// in the plain build only. In the check build a difference the glue logs ("differs") fails the case too.
//
// A pure mock answers from a hash of the case and its arguments; a world mock also from how many world calls came
// before it. frand() is the real generator over a seeded state.
//
//   difftest.exe CASES SEED [FUNCTION NUMBER]
#include "engine/rust/char_records_rust.h"
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "engine/ai/ai.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/item_paging.h"
#include "engine/objects/items.h"
#include "engine/objects/objects.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "summoner/interface/interface.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multicontainer.h"
#include "summoner/player/player.h"
#include "summoner/summoner.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/localize/localize.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "experimental/experimental.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

void rust_char_records_frame();

// ---- The world --------------------------------------------------------------------------------------------------------
#define N_CHARS 5
#define N_ITEMS 128
#define N_TYPES 40
struct world {
    alignas(16) unsigned char chars[N_CHARS][sizeof(Character)];
    alignas(16) unsigned char objs[40][sizeof(item_obj)];
    alignas(16) unsigned char boxes[3][sizeof(container)];
    alignas(16) unsigned char insts[N_CHARS][sizeof(character_instance)];
    alignas(16) unsigned char models[3][sizeof(ca_character)];
    char_info infos[4];
    alt_texture_set alts[2];
    item_info items[N_ITEMS];
    alignas(16) unsigned char players[5][sizeof(Player)];
    skill_progression prog[5][6];
    move_info moves[6];
    alignas(16) unsigned char local[sizeof(mp_player)];
    int appearance[8];
    int ring_xp[8];
    ubyte record[1024];
    char out[1024];
};
static world W;
static Character *ch(int i) { return (Character *)W.chars[i]; }
static Player *pl(int i) { return (Player *)W.players[i]; }

struct range { const char *name; void *p; size_t n; };
static range ranges[16];
static int n_ranges;
static unsigned char s0[1 << 20], s1[1 << 20];
static void add_range(const char *name, void *p, size_t n) { range r = { name, p, n }; ranges[n_ranges++] = r; }
static void copy_out(unsigned char *d) { for (int i = 0; i < n_ranges; i++) { memcpy(d, ranges[i].p, ranges[i].n); d += ranges[i].n; } }
static void copy_in(const unsigned char *s) { for (int i = 0; i < n_ranges; i++) { memcpy(ranges[i].p, s, ranges[i].n); s += ranges[i].n; } }

// ---- The log and the mocks' answers -------------------------------------------------------------------------------------
struct entry { const char *what; bool world; unsigned long long args; char text[64]; };
struct call_log { entry e[2048]; int n, worlds; };
static call_log logs[2], *L = &logs[0];
static unsigned long long case_seed;

static unsigned long long mix(unsigned long long h)
{
    h ^= h >> 33; h *= 0xff51afd7ed558ccdull; h ^= h >> 33; h *= 0xc4ceb9fe1a85ec53ull; h ^= h >> 33;
    return h;
}
struct H {
    unsigned long long h;
    H() : h(0x9e3779b97f4a7c15ull) {}
    H &i(long long v) { h = mix(h ^ (unsigned long long)v) + 0x632be59bd9b4e019ull; return *this; }
    H &f(float v) { unsigned u; memcpy(&u, &v, 4); return i(u); }
    H &v(const vector3 *p) { return f(p->x).f(p->y).f(p->z); }
    H &m(const matrix *p) { return v(&p->rvec).v(&p->uvec).v(&p->fvec); }
    H &s(const char *t) { if (!t) return i(-77); for (; *t; t++) i(*t); return i(0); }
    H &p(const void *q) { return i((long long)(size_t)q); }
};
static unsigned rec(const char *what, bool is_world, const H &h, const char *text = "")
{
    unsigned long long r = mix(h.h ^ case_seed);
    for (const char *t = what; *t; t++)
        r = mix(r ^ *t);
    if (is_world)
        r = mix(r ^ (unsigned long long)++L->worlds * 0x1234567);
    if (L->n < 2048) {
        entry *e = &L->e[L->n++];
        memset(e, 0, sizeof *e);
        e->what = what;
        e->world = is_world;
        e->args = h.h;
        strncpy(e->text, text ? text : "(null)", sizeof e->text - 1);
    }
    return (unsigned)(r >> 16);
}
#define WORLD(what, h) rec(what, true, h)
#define PURE(what, h) rec(what, false, h)
static float unit(unsigned r) { return (float)(int)(r % 20001) / 1000.0f - 10.0f; }

int mock_printf(const char *fmt, ...)
{
    char b[512];
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    rec("printf", true, H().s(b), b);
    return n;
}

static int differs;
static int cur_case, cur_fn, cur_side;
static LONG WINAPI on_crash(EXCEPTION_POINTERS *e)
{
    printf("crash: exception %08lx at %p (access %p), case %d, function %d, %s side\n", e->ExceptionRecord->ExceptionCode,
           e->ExceptionRecord->ExceptionAddress, (void *)e->ExceptionRecord->ExceptionInformation[1], cur_case, cur_fn,
           cur_side ? "public" : "C++");
    ExitProcess(3);
}
void exp_log(const char *fmt, ...)
{
    char b[2048];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    if (strstr(b, " differs (")) {
        if (++differs <= 12)
            printf("glue: %.600s\n", b);
    } else if (strstr(b, ": at exit: ") && !strstr(b, "per function")) {
        printf("glue: %.400s\n", b);
    }
}

int exp_ini_int(const char *, const char *, int def) { return def; }

static const char *const strings[] = { "Goblin", "Oni Female", "Wraith of the deep, a long one", "+Level!", "Sixteen letters.", "Seventeen letters", "", "Joseph acquired" };

// Items and loot.
static int next_item;
static item_info *make_item(unsigned r, int type)
{
    item_info *it = &W.items[64 + L->worlds % 64];   // never a record in use, as the pool
    it->type = &item_types[type];
    it->charges = (int)(r >> 20) % 5;
    return it;
}
static bool never_null;                  // species 0xce reads the item its second default weapon put on
item_info *item_create(int type) { unsigned r = WORLD("item_create", H().i(type)); return r % 8 == 0 && !never_null ? NULL : make_item(r, type); }
item_info *item_create_by_name(const char *n) { unsigned r = rec("item_create_by_name", true, H().s(n), n); return r % 9 == 0 ? NULL : make_item(r, (int)((r >> 8) % N_TYPES)); }
item_info *item_create_misc_by_name(const char *n) { unsigned r = rec("item_create_misc", true, H().s(n), n); return make_item(r, (int)((r >> 8) % N_TYPES)); }
int item_type_find(const char *n) { return (int)(PURE("item_type_find", H().s(n)) % N_TYPES); }
void item_free(item_info *it) { WORLD("item_free", H().p(it)); }
int item_page_in(int type, int slot, int unused) { WORLD("item_page_in", H().i(type).i(slot).i(unused)); return 0; }
int hero_model_index(const char *n) { return (int)(rec("hero_model_index", false, H().s(n), n) % 8) - 1; }
void equipment_clear(item_info **e) { WORLD("equipment_clear", H().p(e)); memset(e, 0, 10 * sizeof *e); }
void equipment_free(item_info **e) { H h; h.p(e); for (int i = 0; i < 10; i++) h.p(e[i]); WORLD("equipment_free", h); }
void character_equip_item(item_info **a, item_info **b, Character *c, int slot, item_info *item)
{
    unsigned r = WORLD("character_equip_item", H().p(c).i(slot).p(item));
    *a = c->equipment[slot];
    *b = r % 3 == 0 ? &W.items[r % 20] : NULL;
    c->equipment[slot] = item;
    c->base_max_hp += 1.0f;
}
item_info *character_unequip_slot(Character *c, int slot, bool update)
{
    unsigned r = WORLD("character_unequip_slot", H().p(c).i(slot).i(update).p(c->equipment[slot]).f(c->hp));
    item_info *it = c->equipment[slot];
    c->equipment[slot] = NULL;
    c->hp = (float)(r % 500);            // state the caller reads after it must come from the record in check mode
    if (r % 4 == 0)
        c->orient.rvec.x += 0.25f;
    return it;
}
static Character *loot_owner;
item_obj *item_obj_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer)
{
    unsigned r = WORLD("item_obj_spawn", H().p(item).v(pos).m(orient).i(count).i(level_item).i(layer));
    if (!item || r % 11 == 0)
        return NULL;
    item_obj *o = (item_obj *)W.objs[next_item++ % 40];
    o->item = item;
    o->pos = *pos;
    o->handle = 5000 + next_item;
    if (r % 5 == 0 && loot_owner)
        loot_owner->pos.x += 1.0f;
    rand();                              // a world call may draw: check mode must put the state back as it was
    return o;
}
int item_obj::is_gold() { return (int)(PURE("is_gold", H().p(this)) % 2); }
container *container_obj_create(const vector3 *pos, float lock)
{
    unsigned r = WORLD("container_obj_create", H().v(pos).f(lock));
    if (r % 12 == 0)
        return NULL;
    container *b = (container *)W.boxes[r % 3];
    b->num_items = 0;
    b->handle = 7000 + (int)(r % 100);
    b->pos = *pos;
    return b;
}
void container::add_item(item_obj *it) { WORLD("add_item", H().p(this).p(it)); if (num_items < 16) items[num_items++] = it; }
item_obj *container::get_item(int i) /* not logged: a getter the C++ calls once per printed float */ { return i < num_items ? items[i] : NULL; }
void container_spawn_loot(int n, item_obj **items, int handle, float lock, const vector3 *pos)
{
    H h;
    h.i(n).i(handle).f(lock).v(pos);
    for (int i = 0; i < n; i++)
        h.p(items[i]);
    WORLD("container_spawn_loot", h);
}
int party_count_item_by_name(const char *n) { return (int)(rec("party_count_item", false, H().s(n), n) % 3); }
void hud_set_timed_highlight(int h) { WORLD("highlight", H().i(h)); }
int sound_play_3d_at(int s, const vector3 *p) { return (int)WORLD("sound_play_3d_at", H().i(s).v(p)); }
void feedback_play(int s, int e, const vector3 *p) { WORLD("feedback_play", H().i(s).i(e).v(p)); rand(); }
void hud_show_message(const char *t) { rec("hud_show_message", true, H().s(t), t); }

// Experience and the save.
int exp_cheat_scale_xp(int xp) { PURE("exp_cheat_scale_xp", H().i(xp)); return case_seed % 7 == 0 ? xp * 3 : xp; }
int xp_max_level() { return case_seed % 5 == 0 ? 12 : 50; }
int xp_for_level(int l) { return (int)(PURE("xp_for_level", H().i(l)) % 100000); }
bool xp_level_reached(int level, int xp) { PURE("xp_level_reached", H().i(level).i(xp)); return xp >= (level + 1) * 2000; }
void xp_level_up_gains(int species, short *level, float *hp, short *ap, int *points, int *cap)
{
    unsigned r = PURE("xp_level_up_gains", H().i(species).i(*level).f(*hp).i(*ap));
    ++*level;
    *hp += (float)(rand() % 9);
    *ap += (short)(r % 5);
    *points = (int)(r >> 4) % 3;
    *cap = (int)(r >> 8) % 100;
}
int species_is_hero(int s) { PURE("species_is_hero", H().i(s)); return s >= 0 && s <= 3; }
bool character_is_locally_controlled(Character *c) { return PURE("locally_controlled", H().p(c)) % 3 != 0; }
void mp_broadcast_xp(Character *c, int xp) { WORLD("mp_broadcast_xp", H().p(c).i(xp)); }
static const char *const ring_keys[8] = { "dark_ring_xp", "light_ring_xp", "fire_ring_xp", "stone_ring_xp", "water_ring_xp",
                                          "wind_ring_xp", "forest_ring_xp", "jade_ring_xp" };
static int ring_of(const char *k) { for (int i = 0; i < 8; i++) if (!strcmp(k, ring_keys[i])) return i; return 0; }
int savegame::get_int(int level, const char *k) { rec("get_int", true, H().i(level).s(k), k); return W.ring_xp[ring_of(k)]; }
void savegame::set_int(int level, const char *k, int v) { rec("set_int", true, H().i(level).s(k).i(v), k); W.ring_xp[ring_of(k)] = v; }

// The party.
Player *player_from_handle(int h) { PURE("player_from_handle", H().i(h)); return h % 7 == 6 ? NULL : pl(h % 7 % 5); }
void party_remove_player(Player *p, bool d) { WORLD("party_remove_player", H().p(p).i(d)); }
void player_clear_handle_of(int h) { WORLD("player_clear_handle_of", H().i(h)); }

// The character tables, the instance, the model.
int summon_skill_from_creature_name(const char *n) { return rec("summon_skill", false, H().s(n), n) % 2 ? -1 : 5; }
char_info *characterinfo_find_multi_slot(int i) { PURE("find_multi_slot", H().i(i)); return &W.infos[i & 3]; }
character_instance *charinfo_create_character_instance(char_info *c, int summon)
{
    return (character_instance *)W.insts[WORLD("create_instance", H().p(c).i(summon)) % N_CHARS];
}
void characterinfo_load_party_anims(char_info *c, int a, bool s, int summon) { WORLD("load_party_anims", H().p(c).i(a).i(s).i(summon)); }
void living_entity_setup_head(char_info *c, character_instance *ci) { unsigned r = WORLD("setup_head", H().p(c).p(ci)); c->prop_tag = (int)(r % 5); }
void charinfo_unload_anims(char_info *c) { WORLD("unload_anims", H().p(c)); }
void multi_charinfo_slot_release(char_info *c) { WORLD("multi_slot_release", H().p(c)); }
void character_release(ca_character *c) { WORLD("character_release", H().p(c)); }
void *charinfo_get_multi_appearance(char_info *c) { return PURE("multi_appearance", H().p(c)) % 4 ? W.appearance : NULL; }
int bm_load(const char *n, int a, int b) { return (int)rec("bm_load", true, H().s(n).i(a).i(b), n); }
int bm_replace_file(int bm, const char *n, int p) { return (int)rec("bm_replace_file", true, H().i(bm).s(n).i(p), n); }
void ca_character::reload_mesh(int lod) { WORLD("reload_mesh", H().p(this).i(lod)); }
void ca_character::replace_texture(int i, const char *f) { rec("replace_texture", true, H().p(this).i(i).s(f), f); }
int ca_character::find_mesh_tag(const char *n) { return (int)(PURE("find_mesh_tag", H().p(this).s(n)) % 60); }
void character_instance::start_anim(int a, float w, bool held, float s) { WORLD("start_anim", H().p(this).i(a).f(w).i(held).f(s)); }
float character_instance::get_anim_length(int a) { return unit(PURE("get_anim_length", H().p(this).i(a))); }
void character_instance::process(float t, bool culled, int lod) { WORLD("instance_process", H().p(this).f(t).i(culled).i(lod)); }
void character_instance::get_bounding_sphere(vector3 *c, float *r)
{
    unsigned u = PURE("get_bounding_sphere", H().p(this));
    c->x = c->y = c->z = unit(u);
    *r = unit(u >> 3);
}
static void some_matrix(matrix *m, unsigned r) { float *f = &m->rvec.x; for (int i = 0; i < 9; i++) f[i] = unit(r * (unsigned)(i + 3) >> 4); }
static void some_vector(vector3 *v, unsigned r) { v->x = unit(r); v->y = unit(r >> 5); v->z = unit(r >> 9); }
void character_instance::get_bone_transform(vector3 *p, matrix *o, int bone)
{
    unsigned r = PURE("get_bone_transform", H().p(this).i(bone));
    some_vector(p, r);
    some_matrix(o, r);
}
void character_instance::get_bone_world_transform(int bone, matrix *co, vector3 *cp, matrix *o, vector3 *p)
{
    unsigned r = PURE("get_bone_world_transform", H().p(this).i(bone).m(co).v(cp));
    some_vector(p, r);
    some_matrix(o, r);
}

// The character's other functions and sub-objects (other lanes, other units).
void obj::link_new(int t) { unsigned r = WORLD("link_new", H().p(this).i(t)); type = t; handle = (int)(r % 5); obj_flags = r & 0xff; }
void obj::deinit() { WORLD("obj_deinit", H().p(this).i(type)); }
bool obj::is_dead_type() { PURE("is_dead_type", H().i(type)); return type == 6 || type == 8 || type == 10; }
void ai_state::init() { WORLD("ai_init", H().p(this)); }
void ai_state::shutdown() { WORLD("ai_shutdown", H().p(this)); }
void ai_state::set_18(int s) { WORLD("ai_set_18", H().p(this).i(s)); combat_style = s; }
int ai_state::save(ubyte *out) { unsigned r = PURE("ai_save", H().p(this)); for (int i = 0; i < 8; i++) out[i] = (ubyte)(r >> i); return 8; }
int ai_state::load(const ubyte *in) { H h; for (int i = 0; i < 8; i++) h.i(in[i]); WORLD("ai_load", h); return 8; }
void living_combat::set_owner(Character *c) { WORLD("combat_set_owner", H().p(this).p(c)); }
void Character::fill_locomotion_anims()
{
    unsigned r = WORLD("fill_locomotion_anims", H().p(this));
    anim_stand = (int)(r % 3);
    anim_ready = (int)(r >> 5) % 3;
    run_speed = unit(r);
}
void Character::update_locomotion_anim() { WORLD("update_locomotion_anim", H().p(this).i(flags).i(prop_tag)); }
void Character::find_foot_bones() { WORLD("find_foot_bones", H().p(this)); }
void Character::clear_all_effects() { WORLD("clear_all_effects", H().p(this)); }
void Character::status_set_8(int s, int fx) { WORLD("status_set_8", H().p(this).i(s).i(fx)); status[s].fx = fx; }
bool Character::has_status(int s) { return PURE("has_status", H().p(this).i(s)) % 2; }
float Character::get_skill(int s) { unsigned r = PURE("get_skill", H().p(this).i(s)); return r % 3 == 0 ? 0.0f : (float)(r % 100) * 0.0137f; }
int Character::get_max_stat(int s) { return (int)(PURE("get_max_stat", H().i(s).f(base_max_hp).i(base_max_ap)) % 70000); }
move_info *Character::find_move(int cat, int id) { unsigned r = PURE("find_move", H().p(this).i(cat).i(id)); return r % 3 ? NULL : &W.moves[(r >> 4) % 6]; }

// Effects, text, timers, vectors, the console.
int attached_light_create(const vector3 *p, float i, float n, float f, float r, float g, float b)
{
    return (int)(WORLD("light_create", H().v(p).f(i).f(n).f(f).f(r).f(g).f(b)) % 50);
}
void attached_light_free(int l) { WORLD("light_free", H().i(l)); }
int fx_attach_to_character(const char *e, int h, int t, int s, bool a, bool b)
{
    return (int)(rec("fx_attach", true, H().s(e).i(h).i(t).i(s).i(a).i(b), e) % 900);
}
void set_current_mempool(Mempool *p) { WORLD("set_current_mempool", H().i(p == &summon_mempool ? 1 : p == &level_mempool ? 2 : 0)); }
int gr_split_str(int *lens, int *offsets, const char *s, int w, int max_lines, char ignore, int font)
{
    rec("gr_split_str", false, H().s(s).i(w).i(max_lines).i(ignore).i(font), s);
    int width = w / 6, n = 0, at = 0, len = (int)strlen(s);
    while (at < len && n < max_lines) {
        offsets[n] = at;
        lens[n] = len - at < width ? len - at : width;
        at += lens[n] + (case_seed % 2);
        n++;
    }
    return n;
}
char *localize_script_name(const char *n)
{
    unsigned r = rec("localize_script_name", false, H().s(n), n);
    return r % 3 == 0 ? (char *)n : (char *)strings[r % 6];
}
void GameTimer::SetTimeout(int ms) { value = (ms + 100000) & 0x3fffffff; }
void GameTimer::invalidate() { value = -1; }
int GameTimer::GetRemainingTime() { return value < 0 ? MAX_TIME : value % 9 == 0 ? -(value % 1000) : value % 60000; }
void vector3::unrotate(const matrix &m)
{
    unsigned r = PURE("unrotate", H().v(this).m(&m));
    some_vector(this, r);
}
void vector3::zero() { x = y = z = 0.0f; }
void matrix::extract_angles(float *p, float *b, float *h) const { unsigned r = PURE("extract_angles", H().m(this)); *p = unit(r >> 2); *b = unit(r >> 4); *h = unit(r); }
void matrix::set_from_angles(float p, float b, float h) { some_matrix(this, PURE("set_from_angles", H().f(p).f(b).f(h))); }
float frand() { return rand() * (1.0f / 32768.0f); }
void process_command(int types) { command_argument_float = unit(WORLD("process_command", H().i(types))); }
void print_to_console(const char *t, int f) { rec("print_to_console", true, H().s(t).i(f), t); }

// ---- The cases ------------------------------------------------------------------------------------------------------------
static unsigned long long rng;
static unsigned rnd()
{
    rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17;
    return (unsigned)(rng >> 11);
}
static int pick(int n) { return (int)(rnd() % (unsigned)n); }

static const char *const char_names[] = { "Slave Driver#$key", "Mortankas", "Azha the Archlich", "Lord Korel", "Zane", "Cerval",
    "Haenul", "Guardian of the Shrine", "Orenian Scout#$npc002", "Goblin#12", "onif#3", "#odd", "$x", "3rd", "", "Plain name", "Onif", "Thief$b" };
static const char *const info_names[] = { "Joseph", "Rosalind", "flece", "JEKHAR", "Goblin", "Wraith" };
static const char *const type_names[] = { "Ring of Darkness", "Ring of Light", "ring of fire", "Ring of Stone", "Ring of Water",
    "Ring of Four Winds", "Ring of Forest", "Ring of Jade", "Short Sword", "Worn Katana" };
static const char *const tex_names[] = { "TexA.tga", "TexB.tga", "TexC.tga", "TexD.tga", "TexE.tga" };
static const char long_text[] = "A very long speech that goes on and on, so that it fills more than one line of any bubble, and then more "
    "lines than a bubble holds, until the text of two hundred and fifty-three characters or fewer is used up by the words in it, as here.";
static const int type_list[] = { 4, 5, 7, 7, 9, 1, 6, 8, 10 };

static struct { int fn, c, o, i[4]; float f; bool b[3]; const char *s; } A;   // the case's call

static void init_types()
{
    for (int i = 0; i < N_TYPES; i++) {
        ItemType *t = &item_types[i];
        memset(t, 0, sizeof *t);
        t->name = type_names[i % 10];
        t->kind = i % 3;
        t->slot = i % 4 == 0 ? 8 : i % 7;
        t->flags = (ushort)(i % 5 == 0 ? 0x20 << (i % 3) : 0);
        for (int k = 0; k < NUM_HERO_MODELS; k++)
            t->render_mask[k] = (ubyte)(i * 7 + k);
        if (t->kind == 2) {
            char *PTR32 *x = &t->armour_textures[0][0][0];
            for (int k = 0; k < 32; k++)
                x[k] = (i + k) % 6 == 0 ? NULL : (char *)tex_names[(i * 3 + k) % 5];
        } else {
            t->weapon_flags = (ushort)(i % 4);
            t->weapon_class = 1 + i % 9;
        }
    }
}

static void make_character(int i)
{
    Character *c = ch(i);
    c->type = type_list[pick(9)];
    c->handle = pick(35);
    if (c->type == 7 && c->handle % 7 == 6)
        c->handle--;                     // a party member has a Player
    some_vector(&c->pos, rnd());
    some_matrix(&c->orient, rnd());
    c->obj_flags = rnd();
    c->team = pick(4);
    c->enemy_team_mask = team_enemy_masks[c->team] | (pick(6) == 0 ? rnd() : 0);
    strcpy(c->name, char_names[pick(18)]);
    c->instance = (character_instance *)W.insts[i];
    c->flags = 0;
    static const unsigned bits[] = { 0x80, 0x100, 0x800, 0x40000, 0x2000000, 0x4, 0x2, 0x1 };
    for (int k = 0; k < 8; k++)
        if (pick(3) == 0)
            c->flags |= bits[k];
    c->info = &W.infos[pick(4)];
    c->level = (short)(pick(40) ? 1 + pick(14) : 0);
    c->xp = c->level * 2000 + pick(2500);
    c->hp = (float)pick(900);
    c->base_max_hp = (float)pick(900);
    c->ap = (short)pick(300);
    c->base_max_ap = (short)pick(300);
    for (int k = 0; k < (int)sizeof c->skill; k++)
        c->skill[k] = (ubyte)pick(31);
    for (int k = 0; k < NUM_STATUS_EFFECTS; k++) {
        c->status[k].kind = pick(5) - 1;
        c->status[k].spell = pick(108);
        c->status[k].timer.value = pick(5) ? pick(1 << 20) : -1;
        c->status[k].tick_timer.value = pick(5) ? pick(1 << 20) : -1;
        c->status[k].tick_ms = pick(5000);
        c->status[k].value = unit(rnd());
        if (pick(3))
            c->status[k].kind = -1;
    }
    // Weapons in 5 and 9, rings in 1 and 2, armour (kind 2) in the texture slots.
    for (int k = 0; k < 10; k++) {
        int t = k == 5 || k == 9 ? pick(N_TYPES) : k < 3 ? pick(N_TYPES) : 2 + 3 * pick(13);
        item_info *it = &W.items[i * 4 + pick(4)];
        c->equipment[k] = NULL;
        if (pick(3)) {
            it = &W.items[20 + i * 8 + k % 8];
            if (k == 9) it = &W.items[4 + i];
            if (k == 8) it = &W.items[10 + i];
            it->type = &item_types[t];
            c->equipment[k] = it;
        }
    }
    c->prop_tag = pick(4);
    c->light = pick(4) - 1;
    c->script_object = pick(3) ? pick(4) : -1;
    c->death_move_sub = pick(300);
    c->layer = pick(6);
    c->anim_lod_counter = pick(9);
}

static void make_case(int fn)
{
    memset(&W, 0, sizeof W);
    memset(script_objects, 0, 4 * sizeof script_objects[0]);
    next_item = 0;
    never_null = false;
    for (int i = 0; i < N_ITEMS; i++)
        W.items[i].type = &item_types[pick(N_TYPES)];
    for (int i = 0; i < 4; i++) {
        char_info *n = &W.infos[i];
        n->name = info_names[pick(6)];
        static const int species[] = { 0, 1, 2, 3, 0, 0x23, 0x25, 0xce, 9, 40 };
        n->species = species[pick(10)];
        n->max_hp = (short)pick(2000);
        n->hp = (short)pick(2000);
        n->max_ap = (short)pick(9000);
        n->ap = (short)pick(9000);
        n->level = pick(40) ? 1 + pick(20) : 0;
        n->team = pick(4);
        for (int k = 0; k < MAX_SKILLS; k++)
            n->skill[k] = (ubyte)pick(120);
        n->num_default_weapons = (short)pick(3);
        n->default_weapons[0] = (short)(pick(5) ? pick(N_TYPES) : -1);
        if (n->default_weapons[0] == -1)
            n->num_default_weapons = 0;
        n->default_weapons[1] = (short)pick(N_TYPES);
        if (n->species == 0xce) {        // init reads equipment[9]: the second weapon, not a shield of kind 1
            n->num_default_weapons = 2;
            n->default_weapons[0] = 0;
            n->default_weapons[1] = 3;
        }
        for (int k = 0; k < 16; k++)
            n->prop_tag_bones[k] = (short)(pick(3) ? pick(40) : -1);
        n->slowdown_rate = unit(rnd());
        n->has_light = (ubyte)pick(2);
        n->light_pos = tex_names[pick(5)];
        for (int k = 0; k < 3; k++)
            n->light_color[k] = unit(rnd());
        n->light_atten = unit(rnd());
        n->vfx = pick(2) ? tex_names[pick(5)] : NULL;
        n->alt_textures = &W.alts[i & 1];
        n->alt_parent = pick(3) ? NULL : &W.infos[0];
        n->prop_tag = pick(4);
        n->num_drops = pick(8) ? pick(6) : 17;
        n->num_mp_drops = pick(5);
        for (int k = 0; k < 17; k++) {
            n->drop_items[k] = pick(N_TYPES);
            n->mp_drop_items[k] = pick(N_TYPES);
            n->drop_chances[k] = pick(4) ? (float)pick(1000) / 1000.0f : pick(2) ? 1.0f : 0.98f;
            n->mp_drop_chances[k] = (float)pick(1000) / 1000.0f;
            n->mp_drop_levels[k] = pick(20);
        }
    }
    for (int i = 0; i < 2; i++) {
        W.alts[i].count = (ushort)pick(5);
        for (int k = 0; k < 15; k++)
            sprintf(W.alts[i].names[k], "alt%d", k);
    }
    for (int i = 0; i < N_CHARS; i++)
        ((character_instance *)W.insts[i])->character = (ca_character *)W.models[pick(3)];
    for (int i = 0; i < 5; i++) {
        Player *p = pl(i);
        p->num_progression = 6;
        p->progression = W.prog[i];
        p->skill_points = pick(4);
        for (int k = 0; k < 6; k++) {    // two entries from level 0, so the spending loop of add_xp ends
            W.prog[i][k].skill = 3 + k * 5;
            W.prog[i][k].level = k < 2 ? 0 : pick(20);
            W.prog[i][k].value = pick(40);
        }
        for (int k = 0; k < MAX_SKILLS; k++)
            p->skill_cooldown[k].value = pick(4) ? pick(1 << 20) : -1;
    }
    for (int i = 0; i < 6; i++)
        W.moves[i].anim = pick(90);
    for (int i = 0; i < 8; i++) {
        W.appearance[i] = pick(1000);
        W.ring_xp[i] = pick(3) ? 59000 + pick(1500) : pick(2) ? 60000 - pick(5) : pick(70000);
    }
    for (int i = 0; i < 4; i++) {
        script_objects[i].timer.value = pick(3) ? pick(1 << 20) : -1;
        script_objects[i].cur_action = pick(20);
        script_objects[i].suspended = (ubyte)pick(3);
    }
    memset((void *)&living_list, 0, sizeof living_list);
    memset((void *)&living_list_inactive, 0, sizeof living_list_inactive);
    living_list.live_next = living_list.live_prev = &living_list;
    living_list_inactive.live_next = living_list_inactive.live_prev = &living_list_inactive;
    for (int i = 0; i < N_CHARS; i++) {
        make_character(i);
        if (!(fn == CR_INIT && i == 0) && !(fn == CR_DEINIT && i == 0 && pick(5) == 0)) {
            Character *c = ch(i);
            live_list_append(&living_list, c);
        }
    }
    for (int i = 0; i < MAX_CHARACTER_SPEECH; i++) {
        character_speech[i].speaker = pick(4) == 0 ? -1 : 100 + i;
        character_speech[i].time_left = pick(10) ? (float)pick(2000) / 10.0f : 100.0f;
        memset(character_speech[i].text, 'z', sizeof character_speech[i].text);
        character_speech[i].text[0xff] = 0;
    }
    if (pick(4) == 0)                    // a full table
        for (int i = 0; i < MAX_CHARACTER_SPEECH; i++)
            character_speech[i].speaker = 100 + i;
    if (pick(3) == 0)
        character_speech[pick(16)].speaker = ch(0)->handle;
    for (int i = 0; i < MAX_SPELL_COOLDOWNS; i++)
        spell_cooldowns[i].handle = pick(50);
    for (int i = 0; i < MAX_SPELLS; i++)
        spell_global_timers[i].value = pick(1000);
    for (int i = 0; i < MAX_MOVE_FADES; i++)
        move_fades[i].handle = pick(50);
    game_flags = pick(4) == 0 ? GF_MULTIPLAYER : GF_SINGLE_PLAYER;
    mp_local_player = pick(5) ? (mp_player *)W.local : NULL;
    ((mp_player *)W.local)->flags = rnd();
    mp_netgame.num_players = 1 + pick(4);
    mp_netgame.difficulty = pick(3);
    Max_skills = pick(5) == 0;
    Chance_to_drop_gold = pick(3) ? 0.25f : 1.0f;
    cur_level_index = pick(2) ? 3 : 4;
    strcpy(level_script_name, pick(3) ? "Masad" : "Lenele");
    resolution_index = pick(3);
    cur_character = ch(4);
    cur_summon = ch(pick(3));
    calling_a_command_function = pick(2);
    doing_help_for_comand = pick(2);
    checking_status_for_command = pick(2);
    command_argument_float = 0.0f;
    memset(string_buffer, 0, 256);

    memset(&A, 0, sizeof A);
    A.fn = fn;
    A.o = 1 + pick(4);
    for (int i = 0; i < 4; i++)
        A.i[i] = (int)rnd();
    A.f = (float)pick(1000) / 100.0f;
    for (int i = 0; i < 3; i++)
        A.b[i] = pick(2);
    A.s = strings[pick(8)];
    loot_owner = ch(0);
    Character *c = ch(0);
    switch (fn) {
    case CR_INIT:
        A.i[0] = type_list[pick(6)];
        A.i[1] = pick(4);
        A.i[2] = pick(20) - 2;
        never_null = true;
        break;
    case CR_SET_NAME: A.s = char_names[pick(18)]; break;
    case CR_ADD_XP:
        A.i[0] = pick(5) ? pick(2500) : pick(9000);
        if (pick(2))
            c->type = 7;
        if (c->type == 7 && c->handle % 7 == 6)
            c->handle--;
        break;
    case CR_RING_ADD_XP: case CR_RING_CHECK: case CR_RINGS_ALL:
        A.s = pick(9) ? type_names[pick(8)] : "No such ring";
        A.i[0] = fn == CR_RING_CHECK ? 59990 + pick(20) : pick(3000);
        A.i[1] = fn == CR_RING_CHECK ? 59990 + pick(20) : 59000 + pick(4000);
        break;
    case CR_SET_TEAM: A.i[0] = pick(4); break;
    case CR_SET_FLAG: A.i[0] = pick(3) - 1; break;
    case CR_LOAD_STATE: {                // the record of another character of the world, at times with its type changed
        Character *from = ch(1);
        if (from->type == 7 && from->handle % 7 == 6)
            from->handle--;
        c->handle = from->handle;
        static_cast<Character_cr_cpp *>(from)->cpp_save_state(W.record);
        break;
    }
    case CR_IS_ENEMY: ch(A.o)->team = pick(10) ? pick(4) : 32 + pick(4); break;
    case CR_SAY: {
        static char text[300];
        int n = pick(5) ? pick((int)sizeof long_text) : pick(30);
        memcpy(text, long_text, sizeof long_text);
        text[n] = 0;
        A.s = text;
        break;
    }
    case CR_DISPLAY_NAME: if (pick(3) == 0) strcpy(c->name, "onif#3"); break;
    case CR_APPLY_MODEL: A.i[0] = pick(5) - 1; break;
    case CR_UNDERWEAR: A.i[0] = pick(6); A.s = pick(2) ? tex_names[pick(5)] : NULL; break;
    case CR_ALT_TEXTURE: if (pick(2)) c->info->species = 0; break;
    }
    if (fn == CR_APPLY_MODEL || fn == CR_MODEL_PREFIX || fn == CR_UNDERWEAR)
        if (pick(4))
            c->info->species = pick(4);
}

static long long run(bool cpp)
{
    Character *c = ch(0);
    Character_cr_cpp *r = static_cast<Character_cr_cpp *>(c);
#define CALL(a, b) if (cpp) { a; } else { b; } return 0
#define RET(a, b) return cpp ? (long long)(a) : (long long)(b)
    switch (A.fn) {
    case CR_SCALE_STATS: CALL(r->cpp_scale_stats_to_level(), c->scale_stats_to_level());
    case CR_INIT: CALL(r->cpp_init(A.i[0], A.i[1], &ch(1)->pos, &ch(1)->orient, A.b[0], A.i[2]),
                       c->init(A.i[0], A.i[1], &ch(1)->pos, &ch(1)->orient, A.b[0], A.i[2]));
    case CR_GET_NAME: RET(r->cpp_get_name() - c->name, c->get_name() - c->name);
    case CR_SET_NAME: CALL(r->cpp_set_name(A.s), c->set_name(A.s));
    case CR_DEINIT: CALL(r->cpp_deinit(), c->Character::deinit());
    case CR_ADD_XP: CALL(r->cpp_add_xp(A.i[0], A.b[0], A.b[1]), c->add_xp(A.i[0], A.b[0], A.b[1]));
    case CR_RING_ADD_XP: CALL(cpp_ring_add_xp(A.s, A.i[0], A.i[1]), ring_add_xp(A.s, A.i[0], A.i[1]));
    case CR_RING_CHECK: CALL(cpp_ring_check_summon_unlock(A.s, A.i[0], A.i[1]), ring_check_summon_unlock(A.s, A.i[0], A.i[1]));
    case CR_RINGS_ALL: CALL(cpp_rings_add_xp_all(A.i[0], A.i[1]), rings_add_xp_all(A.i[0], A.i[1]));
    case CR_DROP_LOOT: CALL(r->cpp_monster_drop_loot(), c->monster_drop_loot());
    case CR_SET_TEAM: CALL(r->cpp_set_team(A.i[0]), c->set_team(A.i[0]));
    case CR_SET_TEAM_MASK: CALL(r->cpp_set_team_mask(A.i[0], (unsigned)A.i[1]), c->set_team_mask(A.i[0], (unsigned)A.i[1]));
    case CR_SET_FLAG: CALL(r->cpp_set_flag_2_4(A.i[0]), c->set_flag_2_4(A.i[0]));
    case CR_CLEAR_FLAG: CALL(r->cpp_clear_flag_2_4(), c->clear_flag_2_4());
    case CR_SAVE_STATE: RET(r->cpp_save_state((ubyte *)W.out), c->save_state((ubyte *)W.out));
    case CR_STATE_SIZE: RET(cpp_character_save_state_size(), character_save_state_size());
    case CR_LOAD_STATE: RET(r->cpp_load_state(W.record), c->load_state(W.record));
    case CR_IS_ENEMY: RET(r->cpp_is_enemy(ch(A.o)), c->is_enemy(ch(A.o)));
    case CR_GET_TEAM: RET(r->cpp_get_team(), c->get_team());
    case CR_SAY: CALL(r->cpp_say(A.s, A.f), c->say(A.s, A.f));
    case CR_FLOATING_TEXT: CALL(r->cpp_set_floating_text(A.s, A.f, (ubyte)A.i[0], (ubyte)A.i[1], (ubyte)A.i[2]),
                                c->set_floating_text(A.s, A.f, (ubyte)A.i[0], (ubyte)A.i[1], (ubyte)A.i[2]));
    case CR_DISPLAY_NAME: CALL(r->cpp_get_display_name(W.out), c->get_display_name(W.out));
    case CR_IS_MAIN_HERO: RET(r->cpp_is_main_hero(), c->is_main_hero());
    case CR_APPLY_MODEL: CALL(r->cpp_apply_hero_model(A.i[0]), c->apply_hero_model(A.i[0]));
    case CR_UNDERWEAR: CALL(r->cpp_set_underwear_textures(A.i[0], A.s), c->set_underwear_textures(A.i[0], A.s));
    case CR_ALT_TEXTURE: CALL(r->cpp_set_armour_alt_texture(A.b[0], A.b[1]), c->set_armour_alt_texture(A.b[0], A.b[1]));
    case CR_RESET_TABLES: CALL(cpp_living_entity_reset_tables(), living_entity_reset_tables());
    case CR_MODEL_PREFIX: RET((size_t)r->cpp_hero_model_prefix(), (size_t)c->hero_model_prefix());
    case CR_CMD_CHANCE_GOLD: CALL(cpp_cmd_chance_gold(), cmd_chance_gold());
    }
    return 0;
}

static const char *const names[CR_COUNT] = {
    "scale_stats_to_level", "init", "get_name", "set_name", "deinit", "add_xp", "ring_add_xp", "ring_check_summon_unlock",
    "rings_add_xp_all", "monster_drop_loot", "set_team", "set_team_mask", "set_flag_2_4", "clear_flag_2_4", "save_state",
    "character_save_state_size", "load_state", "is_enemy", "get_team", "say", "set_floating_text", "get_display_name", "is_main_hero",
    "apply_hero_model", "set_underwear_textures", "set_armour_alt_texture", "living_entity_reset_tables", "hero_model_prefix",
    "cmd_chance_gold",
};

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 290000;
    rng = 0x9e3779b97f4a7c15ull ^ (unsigned long long)(argc > 2 ? atoll(argv[2]) : 1) * 0x2545f4914f6cdd1dull;
    int only = argc > 3 ? atoi(argv[3]) : -1;   // one function alone (the mutants)
#ifdef RUST_CHAR_RECORDS_CHECK
    const bool check = true;
#else
    const bool check = false;
#endif
    setvbuf(stdout, NULL, _IONBF, 0);
    SetUnhandledExceptionFilter(on_crash);
    init_types();
    for (int i = 0; i < 1000; i++)
        localize_strings[i] = (char *)strings[i % 8];
    localize_strings[321] = (char *)"%s gained level %d!";
    *(const char **)&spells[0x24].misc_effect = "coffin.vfx";
    add_range("world", &W, sizeof W);
    add_range("living_list", (void *)&living_list, sizeof living_list);
    add_range("living_list_inactive", (void *)&living_list_inactive, sizeof living_list_inactive);
    add_range("cur_summon", &cur_summon, sizeof cur_summon);
    add_range("character_speech", character_speech, sizeof character_speech);
    add_range("spell_cooldowns", spell_cooldowns, sizeof spell_cooldowns);
    add_range("spell_global_timers", spell_global_timers, sizeof spell_global_timers);
    add_range("move_fades", move_fades, sizeof move_fades);
    add_range("script_objects", script_objects, 4 * sizeof script_objects[0]);
    add_range("Chance_to_drop_gold", &Chance_to_drop_gold, 4);
    add_range("command_argument_float", &command_argument_float, 4);
    add_range("string_buffer", string_buffer, 256);
    add_range("game_flags", &game_flags, 4);
    size_t total = 0;
    for (int i = 0; i < n_ranges; i++)
        total += ranges[i].n;
    if (total > sizeof s0) {
        printf("the state buffer is too small: %zu\n", total);
        return 2;
    }
    rust_char_records_frame();

    static int calls[CR_COUNT], bad[CR_COUNT], glue_bad[CR_COUNT];
    int fails = 0;
    unsigned long long world_calls = 0, dead_loads = 0, drops = 0;
    for (int k = 0; k < cases; k++) {
        int fn = only >= 0 ? only : k % CR_COUNT;
        cur_case = k;
        cur_fn = fn;
        cur_side = 0;
        case_seed = mix(rng) | 1;
        L = &logs[0];
        L->n = L->worlds = 0;
        make_case(fn);
        unsigned seed = rnd();
        copy_out(s0);
        repro_rand_state r0, r1;
        int next0 = next_item;

        L->n = L->worlds = 0;
        srand(seed);
        repro_standin_calls = 0;
        long long v0 = run(true);
        repro_rand_get(&r0);
        copy_out(s1);
        world_calls += (unsigned)L->worlds;
        dead_loads += fn == CR_LOAD_STATE && (ch(0)->flags & CF_DEAD);
        drops += fn == CR_DROP_LOOT ? (unsigned)next_item : 0;

        copy_in(s0);
        next_item = next0;
        L = &logs[1];
        L->n = L->worlds = 0;
        srand(seed);
        repro_standin_calls = 0;
        int d0 = differs;
        cur_side = 1;
        long long v1 = run(false);
        repro_rand_get(&r1);
        calls[fn]++;

        char why[400];
        int n = 0;
        why[0] = 0;
        if (v0 != v1)
            n += snprintf(why + n, sizeof why - n, " result %lld / %lld;", v0, v1);
        if (r0.holdrand != r1.holdrand || r0.calls != r1.calls)
            n += snprintf(why + n, sizeof why - n, " rand %u / %u draws;", r0.calls, r1.calls);
        const unsigned char *p = s1;
        for (int i = 0; i < n_ranges; p += ranges[i].n, i++)
            if (memcmp(p, ranges[i].p, ranges[i].n)) {
                size_t o = 0;
                while (p[o] == ((unsigned char *)ranges[i].p)[o])
                    o++;
                n += snprintf(why + n, sizeof why - n, " %s +0x%zx;", ranges[i].name, o);
                break;
            }
        int a = 0, b = 0;
        for (;; a++, b++) {
            if (check) {                 // the world calls alone
                while (a < logs[0].n && !logs[0].e[a].world)
                    a++;
                while (b < logs[1].n && !logs[1].e[b].world)
                    b++;
            }
            bool ea = a >= logs[0].n, eb = b >= logs[1].n;
            if (ea && eb)
                break;
            if (ea || eb || strcmp(logs[0].e[a].what, logs[1].e[b].what) || logs[0].e[a].args != logs[1].e[b].args) {
                n += snprintf(why + n, sizeof why - n, " call %d %s(%s) / %s(%s);", a, ea ? "-" : logs[0].e[a].what,
                              ea ? "" : logs[0].e[a].text, eb ? "-" : logs[1].e[b].what, eb ? "" : logs[1].e[b].text);
                break;
            }
        }
        if (differs != d0)
            glue_bad[fn]++;
        if (n) {
            bad[fn]++;
            if (++fails <= 20)
                printf("case %d %s:%s\n", k, names[fn], why);
        }
    }
    printf("char_records difftest (%s): %d cases, %llu world calls, %llu loads of a dead character, %llu drops\n",
           check ? "check build" : "Rust build", cases, world_calls, dead_loads, drops);
    for (int f = 0; f < CR_COUNT; f++)
        printf("  %s %d calls %d differences %d logged by the glue\n", names[f], calls[f], bad[f], glue_bad[f]);
    printf("total: %d differences, %d logged by the glue\n", fails, differs);
    return fails || differs ? 1 : 0;
}
