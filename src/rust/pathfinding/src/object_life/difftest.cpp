// The differential test of the Rust port's object_life module (2026-12-20, round 12: src/rust/notes/object_life.md;
// tools/rust-object_life-difftest.mjs builds and runs it). Not original code, no game files.
//
// Each case builds a random fake world from its seed (24 characters with instances, skeleton chains, teams, flags,
// positions, orientations; the living list holding some of them in a random order; party records; an AI group;
// effect objects with character links; handle slots; item objects and containers; the spell and skill tables; the
// summon pools), runs one function on the C++ reference body (cpp_<name>, or the member of the reference class),
// rebuilds the same world at the same addresses, runs the Rust export (rs_object_life_<name>), and compares: the
// result, the whole fake world (every byte of it and the globals the functions write), the next rand() value, and
// the ordered log of every call into other C++ (the mocks below answer from the call's arguments and its place in the
// log, the same on both sides). Exit code 0 when nothing differs.
#define OL_PART_CHARACTER
#include "engine/rust/object_life_rust.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <new>
#include "engine/ai/ai.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/bmpman/bmpman.h"
#include "summoner/summoner.h"
#include "summoner/multi/multispell.h"
#include "levelscripts/level_scripts.h"
#include "engine/rust/rust_glue.h"
#include "engine/rust/object_life_ref.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "engine/rendering/unnamed_projectors_0x4c0250.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/ai/boss_ai.h"
#include "engine/combat/combat.h"
#include "levelscripts/conversation.h"
#include "vsdk/math/bezier.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/window.h"
#include "vsdk/ui/ui_container.h"
#include "vsdk/os/debug.h"
#include <windows.h>
#include "vsdk/vfile/file.h"
#include "vsdk/bmpman/targautils.h"
#include <type_traits>

extern unsigned int summon_stash_level_offset;   // characterinfo.cpp

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_float(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log ----
static uint64_t H;
static int NCALL;
static void mix(uint64_t v) { H ^= v; H *= 0x100000001b3ull; }
static void lg(const char *tag, uint64_t a = 0, uint64_t b = 0, uint64_t c = 0, uint64_t d = 0)
{
    for (const char *p = tag; *p; p++)
        mix((unsigned char)*p);
    mix(a); mix(b); mix(c); mix(d);
    NCALL++;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static void lgv(const vector3 *v) { if (v) { mix(fb(v->x)); mix(fb(v->y)); mix(fb(v->z)); } else mix(0xdead); }
static void lgm(const matrix *m) { if (m) { const float *f = &m->rvec.x; for (int i = 0; i < 9; i++) mix(fb(f[i])); } else mix(0xbeef); }
// the high bits: an FNV product carries low bits upward only, so its low bits never see the case seed
static int answer(int range) { return (int)((H >> 33) % (uint64_t)range); }

// ---- operator new: a bump arena reset with the world, so both sides get the same addresses ----
alignas(16) static unsigned char heap_store[1 << 20];
static size_t heap_used;
void *operator new(size_t n) { n = (n + 15) & ~(size_t)15; if (heap_used + n > sizeof(heap_store)) abort(); void *p = heap_store + heap_used; heap_used += n; return p; }
void *operator new[](size_t n) { return operator new(n); }
void operator delete(void *) noexcept {}
void operator delete[](void *) noexcept {}

// ---- the fake world (fixed addresses, rebuilt for each side) ----
#define NCH 24
#define NFX 6
#define NPL 4
#define NLINK 8
#define NSLOT 32
alignas(16) static unsigned char ch_store[NCH][sizeof(Character)];
alignas(16) static unsigned char inst_store[NCH][sizeof(character_instance)];
alignas(16) static unsigned char ca_store[NCH][sizeof(ca_character)];
alignas(16) static ca_mesh mesh_store[NCH];
alignas(16) static ca_skin skin_store[NCH];
alignas(16) static unsigned char pl_store[NPL][sizeof(Player)];
alignas(16) static unsigned char fx_store[NFX][sizeof(effect_object)];
alignas(16) static fx_char_link link_store[NLINK];
alignas(16) static obj_slot slot_store[NSLOT];
alignas(16) static unsigned char io_store[2][sizeof(item_obj)];
alignas(16) static unsigned char cont_store[sizeof(container)];
alignas(16) static unsigned char camseq_store[sizeof(cutscene_camera_sequence)];
alignas(16) static ai_group group_store;
alignas(16) static char_info info_store[4];
alignas(16) static move_info move_store[2];
alignas(16) static item_info eq_item;
alignas(16) static ItemType eq_type;
alignas(16) static Mempool pool_store[2];
static int teams[NCH];
static bool in_view[NCH];
static const char *loco_names[NUM_LOCO_ANIMS] = { "stand", "norm_walk", "norm_run", "ready", "walk", "run", "stand_hurt",
    "norm_walk_hurt", "norm_run_hurt", "ready_hurt", "walk_hurt", "run_hurt", "a", "b", "c", "d", "e", "f" };
static vector3 posbuf;
static matrix matbuf;
static Character *outbuf[4];

static Character *CH(int i) { return (Character *)ch_store[i]; }
static int ch_index(const void *c) { return (int)(((const unsigned char *)c - ch_store[0]) / sizeof(Character)); }
static bool is_ch(const void *c) { return c >= (const void *)ch_store[0] && c < (const void *)ch_store[NCH]; }

static void rnd_vec(vector3 *v, float r) { v->x = rnd_float(-r, r); v->y = rnd_float(-r, r); v->z = rnd_float(-r, r); }
static void rnd_mat(matrix *m) { float *f = &m->rvec.x; for (int i = 0; i < 9; i++) f[i] = rnd_float(-1.0f, 1.0f); }

static void live_append(Character *head, Character *c)
{
    c->live_prev = head->live_prev; c->live_next = head;
    head->live_prev->live_next = c; head->live_prev = c;
}

static void build_world(uint64_t seed)
{
    rng_state = seed * 0x9e3779b97f4a7c15ull + 1;
    for (int i = 0; i < 4; i++) rnd();
    memset(ch_store, 0, sizeof(ch_store)); memset(inst_store, 0, sizeof(inst_store)); memset(ca_store, 0, sizeof(ca_store));
    memset(mesh_store, 0, sizeof(mesh_store)); memset(skin_store, 0, sizeof(skin_store)); memset(pl_store, 0, sizeof(pl_store));
    memset(fx_store, 0, sizeof(fx_store)); memset(link_store, 0, sizeof(link_store)); memset(slot_store, 0, sizeof(slot_store));
    memset(io_store, 0, sizeof(io_store)); memset(cont_store, 0, sizeof(cont_store)); memset(camseq_store, 0, sizeof(camseq_store));
    memset(&group_store, 0, sizeof(group_store)); memset(info_store, 0, sizeof(info_store)); memset(move_store, 0, sizeof(move_store));
    memset(&eq_item, 0, sizeof(eq_item)); memset(&eq_type, 0, sizeof(eq_type)); memset(pool_store, 0, sizeof(pool_store));
    for (int i = 0; i < 4; i++) {
        info_store[i].species = (i == 0) ? 0 : rnd_in(3) == 0 ? 0 : 0x50 + rnd_in(0x60);
        info_store[i].vfx = rnd_in(2) ? "info.vfx" : NULL;
        info_store[i].alt_parent = rnd_in(3) == 0 ? &info_store[(i + 1) % 4] : NULL;
        info_store[i].alt_textures = (decltype(info_store[i].alt_textures))(intptr_t)rnd_in(5);
    }
    static const int types[] = { 4, 5, 7, 9, 1, 6, 5, 9 };
    for (int i = 0; i < NCH; i++) {
        Character *c = CH(i);
        memset((void *)c, 0, sizeof(Character));
        new (c) Character;
        c->type = types[rnd_in(8)];
        rnd_vec(&c->pos, 20.0f);
        if (rnd_in(4) == 0) c->pos.x = 0.0f;
        rnd_vec(&c->centre_offset, 1.0f);
        rnd_mat(&c->orient);
        c->handle = 1000 + i;
        c->obj_flags = rnd() & 0x21;
        c->flags = rnd() & (8 | 0x80 | 0x100 | 0x800 | 0x40000 | 0x200000 | 0x8000000 | 0x10000000);
        c->info = &info_store[rnd_in(4)];
        character_instance *ci = (character_instance *)inst_store[i];
        c->instance = ci;
        ci->character = (ca_character *)ca_store[i];
        ci->action_anim = rnd_in(3) == 0 ? -1 : rnd_in(4) - 1;
        ci->character->mesh = &mesh_store[i];
        mesh_store[i].skin = &skin_store[i];
        skin_store[i].root_bone = rnd_in(6);
        c->cur_anim = rnd_in(4);
        rnd_vec(&c->ai.cast_point, 15.0f);
        c->ai.group = rnd_in(3) == 0 ? NULL : &group_store;
        c->loco_blend = rnd_in(2) ? 0.0f : rnd_in(2) ? 0.0004f : 0.3f;
        c->anim_lod_counter = rnd_in(7);
        c->cur_move = rnd_in(3) ? &move_store[rnd_in(2)] : NULL;
        c->equipment[5] = rnd_in(2) ? &eq_item : NULL;
        for (int k = 0; k < NUM_LOCO_ANIMS; k++)
            c->loco_anims[k] = rnd_in(9) - 2;
        teams[i] = rnd_in(3);
        in_view[i] = rnd_in(2);
    }
    eq_item.type = &eq_type;
    eq_type.weapon_class = rnd_in(5);
    for (int m = 0; m < 2; m++) {
        move_store[m].anim = rnd_in(6);
        for (int t = 0; t < 3; t++) { move_store[m].triggers[t].id = rnd_in(5); move_store[m].triggers[t].time = rnd_float(0, 3); }
    }
    // the living list: a random subset in a random order
    living_list.live_next = living_list.live_prev = &living_list;
    living_list_inactive.live_next = living_list_inactive.live_prev = &living_list_inactive;
    int order[NCH];
    for (int i = 0; i < NCH; i++) order[i] = i;
    for (int i = NCH - 1; i > 0; i--) { int j = rnd_in(i + 1); int t = order[i]; order[i] = order[j]; order[j] = t; }
    for (int i = 0; i < NCH; i++) {
        int k = rnd_in(8);
        if (k < 5) live_append(&living_list, CH(order[i]));
        else if (k == 5) live_append(&living_list_inactive, CH(order[i]));
    }
    // obj_active_list: the characters not in the living lists are linked through next / prev
    obj_active_list.next = obj_active_list.prev = &obj_active_list;
    // party
    party_list.next = &party_list;
    party_list.prev = &party_list;
    for (int p = 0; p < NPL; p++) {
        if (rnd_in(4) == 0) continue;
        Player *pl = (Player *)pl_store[p];
        pl->handle = rnd_in(8) == 0 ? 77 : 1000 + rnd_in(NCH);
        pl->prev = party_list.prev; pl->next = &party_list; party_list.prev->next = pl; party_list.prev = pl;
    }
    group_store.num_enemies = rnd_in(11);
    for (int e = 0; e < 10; e++) group_store.enemies[e] = rnd_in(6) == 0 ? 55 : 1000 + rnd_in(NCH);
    cur_character = rnd_in(6) == 0 ? NULL : CH(rnd_in(NCH));
    cur_summon = rnd_in(3) == 0 ? NULL : CH(rnd_in(NCH));
    summon_player = rnd_in(2) ? (Player *)pl_store[0] : NULL;
    stashed_summon = rnd_in(2) ? CH(rnd_in(NCH)) : NULL;
    stashed_summon_player = rnd_in(2) ? (Player *)pl_store[1] : NULL;
    summon_stash_level_offset = rnd() & 0xffff;
    charinfo_level_mem_used = rnd() & 0xffff;
    level_mempool.offset = rnd() & 0xffff;
    summon_mempool.offset = rnd() & 0xffff;
    pool_store[0].offset = rnd() & 0xff; pool_store[1].offset = rnd() & 0xff;
    num_char_infos = rnd_in(5);
    game_flags = (rnd_in(8) == 0 ? GF_MULTIPLAYER : 0) | (rnd_in(4) == 0 ? 8 : 0) | (rnd_in(4) == 0 ? 0x20 : 0);
    level_is_town = rnd_in(2);
    for (int k = 0; k < NUM_LOCO_ANIMS; k++) locomotion_anim_names[k] = loco_names[k];
    // spells and skills
    for (int s = 0; s < MAX_SPELLS; s++) spells[s].distance = rnd_float(0.0f, 30.0f);
    for (int s = 0; s < MAX_SKILLS; s++) skill_table[s].spell = rnd_in(10) == 0 ? rnd_in(0x6c) : -1;
    // effects: the active list and the character links
    fx_active_list.fx_next = fx_active_list.fx_prev = &fx_active_list;
    for (int f = 0; f < NFX; f++) {
        effect_object *fx = (effect_object *)fx_store[f];
        fx->handle = 2000 + f;
        fx->owner = rnd_in(2) ? 1000 + rnd_in(NCH) : -1;
        fx->source = rnd_in(4);
        fx->kind = rnd_in(10);
        fx->bits = rnd();
        fx->instance = rnd_in(2) ? (vfx_instance *)(uintptr_t)(0x5000 + f) : NULL;
        fx->avoid_area = rnd_in(2) ? -1 : rnd_in(20);
        fx->spell_effect = rnd_in(2) ? (void *)(uintptr_t)(0x6000 + f) : NULL;
        fx->fx_prev = fx_active_list.fx_prev; fx->fx_next = &fx_active_list;
        fx_active_list.fx_prev->fx_next = fx; fx_active_list.fx_prev = fx;
        fx->prev = obj_active_list.prev; fx->next = &obj_active_list;
        obj_active_list.prev->next = fx; obj_active_list.prev = fx;
    }
    fx_char_link_used.next = fx_char_link_used.prev = &fx_char_link_used;
    fx_char_link_free.next = fx_char_link_free.prev = &fx_char_link_free;
    for (int l = 0; l < NLINK; l++) {
        fx_char_link *k = &link_store[l];
        k->fx = (effect_object *)fx_store[rnd_in(NFX)];
        k->character = rnd_in(4) == 0 ? NULL : CH(rnd_in(NCH));
        fx_char_link *head = rnd_in(4) ? &fx_char_link_used : &fx_char_link_free;
        k->prev = head->prev; k->next = head; head->prev->next = k; head->prev = k;
    }
    fx_count = rnd_in(100);
    // handle slots: a used list of the fx and item objects, a free list of the rest
    obj_used_list = NULL;
    obj_free_list = NULL;
    for (int s = 0; s < NSLOT; s++) {
        obj_slot *sl = &slot_store[s];
        obj_slot **head = rnd_in(2) ? &obj_used_list : &obj_free_list;
        sl->object = head == &obj_used_list ? (s < NFX ? (obj *)fx_store[s] : s < NFX + 2 ? (obj *)io_store[s - NFX] : s == NFX + 2 ? (obj *)cont_store : NULL) : NULL;
        if (*head == NULL) { sl->next = sl->prev = sl; *head = sl; }
        else { sl->prev = (*head)->prev; sl->next = *head; (*head)->prev->next = sl; (*head)->prev = sl; }
    }
    num_objects = rnd_in(500);
    for (int k = 0; k < 2; k++) {
        item_obj *io = (item_obj *)io_store[k];
        io->item = rnd_in(2) ? &eq_item : NULL;
        io->count = rnd_in(9);
        io->type = 3;
        io->handle = 3000 + k;
        io->in_container = rnd_in(2) ? (container *)cont_store : NULL;
        if (rnd_in(2)) { io->prev = obj_active_list.prev; io->next = &obj_active_list; obj_active_list.prev->next = io; obj_active_list.prev = io; }
    }
    container *ct = (container *)cont_store;
    ct->handle = 4000;
    ct->type = 11;
    ct->num_items = rnd_in(5);
    if (rnd_in(2)) { ct->prev = obj_active_list.prev; ct->next = &obj_active_list; obj_active_list.prev->next = ct; obj_active_list.prev = ct; }
    cutscene_camera_sequence *cs = (cutscene_camera_sequence *)camseq_store;
    rnd_vec(&cs->pos, 5.0f);
    rnd_vec(&posbuf, 20.0f);
    if (rnd_in(5) == 0) posbuf.x = posbuf.y = posbuf.z = 0.0f;
    rnd_mat(&matbuf);
    for (int i = 0; i < 4; i++) outbuf[i] = (Character *)(uintptr_t)(0x7000 + i);
    heap_used = 0;
    // the mocks' answers start from the case's seed (a constant start gave the first call the same answer in every case)
    H = 0xcbf29ce484222325ull ^ ((uint64_t)rnd() << 20);
    NCALL = 0;
}

// The world's bytes after a call, with the globals the functions write.
static uint64_t world_hash()
{
    uint64_t h = 0xcbf29ce484222325ull;
    auto add = [&](const void *p, size_t n) { const unsigned char *b = (const unsigned char *)p; for (size_t i = 0; i < n; i++) { h ^= b[i]; h *= 0x100000001b3ull; } };
    add(ch_store, sizeof(ch_store)); add(inst_store, sizeof(inst_store)); add(mesh_store, sizeof(mesh_store));
    add(pl_store, sizeof(pl_store)); add(fx_store, sizeof(fx_store)); add(link_store, sizeof(link_store));
    add(slot_store, sizeof(slot_store)); add(io_store, sizeof(io_store)); add(cont_store, sizeof(cont_store));
    add(move_store, sizeof(move_store)); add(pool_store, sizeof(pool_store));
    add(&living_list.live_next, 16); add(&living_list_inactive.live_next, 16); add(&obj_active_list.next, 16);
    add(&party_list.next, 16); add(&fx_active_list.fx_next, 16); add(&fx_char_link_used, 16); add(&fx_char_link_free, 16);
    add(&obj_used_list, 8); add(&obj_free_list, 8); add(&num_objects, 4); add(&fx_count, 4);
    add(&cur_summon, 8); add(&summon_player, 8); add(&stashed_summon, 8); add(&stashed_summon_player, 8);
    add(&summon_stash_level_offset, 4); add(&charinfo_level_mem_used, 4);
    add(&level_mempool.offset, 4); add(&summon_mempool.offset, 4);
    add(outbuf, sizeof(outbuf));
    return h;
}

// ---- the mocks: the game functions the module calls (logged; answers from the log) ----
Character::Character() { type = 0; }
Character::~Character() { type = 0; }
void Character::deinit() { lg("Character::deinit", ch_index(this)); }
int Character::get_team() { return is_ch(this) ? teams[ch_index(this)] : 3; }
bool Character::has_line_of_sight_to(Character *t) { return this == t || ((ch_index(this) * 7 + ch_index(t) * 3) % 5) != 0; }
void Character::get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item,
                                 float power, int preloaded)
{
    lg("get_hit_by_spell", ch_index(this), spell, source, source_type);
    lgv(pos); lgm(orient); mix((uint64_t)(uintptr_t)item); mix(fb(power)); mix(preloaded);
}
bool Character::is_in_view(float r) { lg("is_in_view", ch_index(this), fb(r)); return in_view[ch_index(this)]; }
float Character::move_trigger_time_left(int id) { lg("move_trigger_time_left", ch_index(this), id); return answer(100) * 0.01f; }
char *Character::get_name() { static char n[16]; sprintf(n, "ch%d", ch_index(this)); return n; }
bool ai_state::is_mode(int mode, int sub) { lg("ai_is_mode", mode, sub); return answer(2); }
void ai_state::begin_emerge() { lg("ai_begin_emerge"); }
void ai_state::summon_emerge_update() { lg("ai_summon_emerge_update"); }
void character_instance::get_bone_transform(vector3 *pos, matrix *orient, int bone)
{
    lg("get_bone_transform", (uint64_t)(uintptr_t)this, bone);
    pos->x = answer(50) * 0.1f; pos->y = answer(37) * 0.13f + 0.01f; pos->z = -1.5f;
    float *f = &orient->rvec.x;
    for (int i = 0; i < 9; i++) f[i] = (float)(i - 4) * 0.25f;
}
void character_instance::process(float t, bool visible, int lod) { lg("instance_process", (uint64_t)(uintptr_t)this, fb(t), visible, lod); }
float character_instance::get_anim_length(int anim) { lg("get_anim_length", anim); return 1.0f + answer(300) * 0.01f; }
void character_instance::clear_action_anims() { lg("clear_action_anims", (uint64_t)(uintptr_t)this); }
void character_instance::clear_state_anims() { lg("clear_state_anims", (uint64_t)(uintptr_t)this); }
// the public constructor: the Rust, as in --rust (the glue's shim reaches the glue's own copy, which forwards there too)
character_instance::character_instance(ca_character *ch) { rs_object_life_character_instance_ctor_ca(this, ch); }
void container::remove_item(item_obj *it) { lg("container_remove_item", (uint64_t)(uintptr_t)this, (uint64_t)(uintptr_t)it); }
void container::clear() { lg("container_clear", (uint64_t)(uintptr_t)this); num_items = 0; }
void StringPool::Reset() { lg("StringPool::Reset", (uint64_t)(uintptr_t)this); }

Character *living_from_handle(int h)
{
    if (h >= 1000 && h < 1000 + NCH) {
        Character *c = CH(h - 1000);
        return (c->type == 4 || c->type == 5 || c->type == 7 || c->type == 9) ? c : NULL;
    }
    return NULL;
}
bool skill_is_summon(int skill) { return skill % 7 == 3; }
void summon_create(Character *caster, vector3 *pos, int layer, int spell, int existing)
{
    lg("summon_create", ch_index(caster), layer, spell, existing); lgv(pos);
}
void summon_dismiss(int handle) { lg("summon_dismiss", handle); }
const char *spell_get_cast_effect(int spell) { return spell % 3 ? "cast.vfx" : NULL; }
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    lg("fx_attach", (uint64_t)(uintptr_t)effect, handle, tag * 10 + source, a * 2 + b); return answer(50);
}
void fx_set_target(int fx, int target) { lg("fx_set_target", fx, target); }
int fx_create_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *params)
{
    lg("fx_create_spell_area", spell, caster, (uint64_t)(uintptr_t)params); lgv(pos); return answer(100);
}
int spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start, const matrix *orient)
{
    lg("spell_fire_missile", spell, missile, ch_index(caster), ch_index(target)); lgv(start); lgm(orient); return answer(100);
}
int spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    lg("spell_place_ground_effect", spell, caster, owner); lgv(pos); lgm(orient); return answer(100);
}
int spell_spawn_hit_fx(int caster, const vector3 *pos, int owner, const matrix *orient)
{
    lg("spell_spawn_hit_fx", caster, owner); lgv(pos); lgm(orient); return answer(100);
}
int fx_create_spell_effect_near(int spell, int caster, int owner, int ms) { lg("fx_effect_near", spell, caster, owner, ms); return answer(100); }
int fx_create_spell_effect_facing(int spell, int caster, int target) { lg("fx_effect_facing", spell, caster, target); return answer(100); }
int fx_create_spell_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *orient)
{
    lg("fx_effect_at", spell, caster, owner, ms); lgv(pos); lgm(orient); return answer(100);
}
void fx_find_spawn_point(matrix *out, Character *c, float distance)
{
    lg("fx_find_spawn_point", ch_index(c), fb(distance));
    float *f = &out->rvec.x;
    for (int i = 0; i < 9; i++) f[i] = answer(20) * 0.05f;
}
void spell_play_hit_sound(int spell, const vector3 *pos) { lg("spell_play_hit_sound", spell); lgv(pos); }
spell_cast_params spell_prepare_cast(Character *caster, int spell, int target, ItemType *item, int source_type, float power)
{
    lg("spell_prepare_cast", ch_index(caster), spell, target, source_type); mix((uint64_t)(uintptr_t)item); mix(fb(power));
    spell_cast_params p;
    memset(&p, 0, sizeof(p));
    p.mode = answer(3) == 0 ? 10 : answer(5);
    return p;
}
static void lg_req(const char *tag, spell_cast_request *req)
{
    lg(tag);
    const unsigned char *b = (const unsigned char *)req;
    for (size_t i = 0; i < sizeof(*req); i++)
        mix(b[i]);
}
void spell_cast_launch_effects(spell_cast_request *req) { lg_req("spell_cast_launch_effects", req); }
void mp_spell_cast_sync(spell_cast_request *req) { lg_req("mp_spell_cast_sync", req); }
// the public spell_spawn_creature the C++ cast calls: the C++ body (the Rust cast calls its own)
void spell_spawn_creature(Character **out, Character *caster, int spell) { cpp_spell_spawn_creature(out, caster, spell); }
// the same for the module's other functions its C++ bodies call by their public names
void obj::deinit() { RG_CPP_REF(obj_ol_cpp, this)->cpp_deinit(); }
bool Character::anim_lod_skip() { return RG_CPP_REF(Character_ol_cpp, this)->cpp_anim_lod_skip(); }
character_instance *charinfo_create_character_instance(char_info *info, int summon)
{
    return cpp_charinfo_create_character_instance(info, summon);
}
void item_free(item_info *item) { lg("item_free", (uint64_t)(uintptr_t)item); }
void spell_effect_free(spell_effect *e) { lg("spell_effect_free", (uint64_t)(uintptr_t)e); }
void vfx_instance_free(vfx_instance *vi) { lg("vfx_instance_free", (uint64_t)(uintptr_t)vi); }
void avoid_area_remove(int slot) { lg("avoid_area_remove", slot); }
int charinfo_find_anim(char_info *info, const char *name)
{
    lg("charinfo_find_anim", (uint64_t)(uintptr_t)info, (uint64_t)(uintptr_t)name);
    return answer(4) == 0 ? -1 : answer(30) - 3;
}
void fx_destroy(int handle) { lg("fx_destroy", handle); }
void charinfo_unload_anims(char_info *info) { lg("charinfo_unload_anims", (uint64_t)(uintptr_t)info); }
void character_release(ca_character *c) { lg("character_release", (uint64_t)(uintptr_t)c); }
bool party_remove_member(const char *name) { lg("party_remove_member", name[2] * 256 + name[3]); return true; }
Player *party_add_member(const char *name) { lg("party_add_member", name[2] * 256 + name[3]); return NULL; }
void fx_end_owned(int handle, int destroy) { lg("fx_end_owned", handle, destroy); }
void charinfo_free_moves(char_info *info) { lg("charinfo_free_moves", (uint64_t)(uintptr_t)info); }
void set_current_mempool(Mempool *p) { lg("set_current_mempool", (uint64_t)(uintptr_t)p); if (p) p->offset += 0x30; }
void characterinfo_load_party_anims(char_info *info, int anim_class, bool load_sounds, int summon)
{
    lg("load_party_anims", (uint64_t)(uintptr_t)info, anim_class, load_sounds, summon);
}
Mempool *charinfo_select_mempool(int species, int summon) { lg("select_mempool", species, summon); return &pool_store[answer(2)]; }
ca_character *character_load(const char *const *names, int num_names, bool keep_loaded, int unused, char **a, char **b)
{
    lg("character_load", (uint64_t)(uintptr_t)names, num_names, keep_loaded, unused);
    mix((uint64_t)(uintptr_t)a); mix((uint64_t)(uintptr_t)b);
    return (ca_character *)ca_store[answer(NCH)];
}
int species_is_hero(int species) { return species == 0 || species == 0x58; }
multi_charinfo_slot_t *multi_charinfo_slot(char_info *info) { lg("multi_charinfo_slot", (uint64_t)(uintptr_t)info); return NULL; }
int bm_reload(int bm) { lg("bm_reload", bm); return bm + 1; }


// ---- the constructors and destructors: the C++ body (the reference class's constructor / destructor; the public
// base constructor it calls is a generated stub here, so only the body runs) against the Rust export, on a buffer
// filled with 0xAA (a field the body leaves alone must stay 0xAA on both sides); the vtable pointer of a polymorphic
// class is left out (the reference class stores its own). The skeleton's __ptr32 fields need memory below 4 GB. ----
OL_REF_CD(ai_state)
OL_REF_C(living_combat)
OL_REF_C(conversation)
OL_REF_C(conversation_controller)
OL_REF_CD(conversation_slot)
OL_REF_C(cutscene_entry)
OL_REF_CD(cutscene)
OL_REF_D(camera_sequence)
OL_REF_C(decal_record)
OL_REF_C(s3d_geom_block)
OL_REF_C(dialogue_box)
OL_REF_C(dialogue_topic_list)
OL_REF_CD(dialogue_box_base)
OL_REF_C(lobj)
OL_REF_C(projector_record)
OL_REF_C(shadow_record)
OL_REF_C(tentacle_slot)
OL_REF_CD(ca_character)
OL_REF_CHARACTER_INSTANCE
OL_REF_MATRIX
OL_REF_MATRIX43
OL_REF_SKELETON
OL_REF_C(vim)
OL_REF_SPLINE
OL_REF_C(ui_container)
OL_REF_C(ui_checkbox)
OL_REF_CD(ui_gadget)
OL_REF_CD(ui_state_bitmap)
OL_REF_C(gr_light_desc)
OL_REF_C(ui_inputbox)
OL_REF_C(ui_button)
OL_REF_CD(ui_element)
OL_REF_C(ui_slider_base)
OL_REF_D(ui_tooltip)
OL_REF_C(ui_static)
OL_REF_CD(ui_window)

extern int skeleton_count, skeleton_count_limit, skeleton_mem_used;
// the calls the bodies make (logged)
void GameTimer::invalidate() { lg("GameTimer::invalidate", (uint64_t)(uintptr_t)this); *(int *)this = -7; }
void conversation::clear() { lg("conversation::clear", (uint64_t)(uintptr_t)this); }
void conversation_slot::reset() { lg("conversation_slot::reset", (uint64_t)(uintptr_t)this); }
void s3d_geom_block::clear() { lg("s3d_geom_block::clear", (uint64_t)(uintptr_t)this); }
void projector_record::clear_planes() { lg("clear_planes", (uint64_t)(uintptr_t)this); }
void character_instance::alloc_buffers() { lg("alloc_buffers", (uint64_t)(uintptr_t)this); held_anim = 77; }
void character_instance::free_buffers(int unused) { lg("free_buffers", (uint64_t)(uintptr_t)this, unused); }
void DebugError(const char *file, int line, const char *msg) { lg("DebugError", line); }
const char *StringPool::AddUnique(const char *s) { lg("AddUnique", s[0]); return (const char *)(uintptr_t)(0x21000000 + s[0]); }
void spline::set_points(int n, const vector3 *pts) { lg("spline::set_points", n, (uint64_t)(uintptr_t)pts); }
void ui_state_bitmap::link(ui_state_bitmap *other) { lg("ui_state_bitmap::link", (uint64_t)(uintptr_t)this, (uint64_t)(uintptr_t)other); }
void ui_state_bitmap::clear() { lg("ui_state_bitmap::clear", (uint64_t)(uintptr_t)this); }
void gr_light_desc::reset() { lg("gr_light_desc::reset", (uint64_t)(uintptr_t)this); }
void ui_element::dtor() { lg("ui_element::dtor", (uint64_t)(uintptr_t)this); }
void ui_window::dtor() { lg("ui_window::dtor", (uint64_t)(uintptr_t)this); }
void obj::link_new(int type) { lg("obj::link_new", (uint64_t)(uintptr_t)this, type); }

// the public matrix constructors the other C++ here calls (the C++ bodies: matrix.cpp is compiled with the windows)
matrix::matrix(const matrix &m) { new (this) matrix_ol_cpp(static_cast<const matrix_ol_cpp &>(m)); }
matrix::matrix(const vector3 &r, const vector3 &u, const vector3 &f) { new (this) matrix_ol_cpp(r, u, f); }
matrix::matrix(float p, float b, float h) { new (this) matrix_ol_cpp(p, b, h); }
matrix43::matrix43(const vector3 &r, const vector3 &u, const vector3 &f, const vector3 &p) { new (this) matrix43_ol_cpp(r, u, f, p); }
matrix43::matrix43(const vector3 &pos, const matrix &rot) { new (this) matrix43_ol_cpp(pos, rot); }

alignas(16) static unsigned char cbuf[0x2000];
static unsigned char *low;            // 64 KB below 4 GB (VirtualAlloc at 0x20000000)
static vector3 va[4];
static matrix ma;
static float fa[3];
static int ia;
static char sname[16], sfile[16];
struct Cf { const char *name; size_t size; bool poly; void (*cpp)(void *); void (*rs)(void *); void (*prep)(void *); };
static void prep_none(void *) {}
static void prep_vec(void *)
{
    for (int i = 0; i < 4; i++) rnd_vec(&va[i], 9.0f);
    rnd_mat(&ma);
    for (int i = 0; i < 3; i++) fa[i] = rnd_float(-3.2f, 3.2f);
    ia = rnd_in(40) - 5;
}
// a skeleton below 4 GB with its arrays and list neighbours there too
static void prep_skeleton(void *p)
{
    unsigned char *s = (unsigned char *)p;
    memset(low, 0, 0x10000);
    skeleton *k = (skeleton *)s;
    uint32_t L = (uint32_t)(uintptr_t)low;
    *(uint32_t *)((char *)k + offsetof(skeleton, next)) = L + 0x100;
    *(uint32_t *)((char *)k + offsetof(skeleton, prev)) = L + 0x200;
    k->num_bones = rnd_in(30);
    k->num_rot_keys = rnd_in(30);
    k->num_pos_keys = rnd_in(30);
    k->num_morphs = rnd_in(4);
    auto setp = [&](size_t off, uint32_t v) { *(uint32_t *)((char *)k + off) = rnd_in(4) ? v : 0; };
    setp(offsetof(skeleton, bone_weights), L + 0x1000);
    setp(offsetof(skeleton, tracks), L + 0x2000);
    setp(offsetof(skeleton, rot_keys), L + 0x3000);
    setp(offsetof(skeleton, pos_keys), L + 0x4000);
    setp(offsetof(skeleton, morph_ids), L + 0x5000);
    setp(offsetof(skeleton, morphs), L + 0x6000);
    skeleton_morph *m = (skeleton_morph *)(low + 0x6000);
    for (int i = 0; i < 4; i++) { m[i].num_keys = (short)rnd_in(9); *(uint32_t *)((char *)&m[i] + offsetof(skeleton_morph, keys)) = L + 0x7000 + i * 0x100; }
    ia = rnd_in(40) - 5;
    skeleton_count = rnd_in(50);
    skeleton_count_limit = rnd_in(3) ? -1 : 1000;
    skeleton_mem_used = rnd_in(100000);
    strcpy(sname, rnd_in(2) ? "walk" : "run");
    strcpy(sfile, rnd_in(2) ? "w.ske" : "r.ske");
}
// The 5-argument skeleton constructor's reference calls skeleton::skeleton() (vsdk/skeleton.cpp, not ported: a memset of
// the object) before the body; in the game the public constructor does not. So the buffer starts zeroed for both.
static void prep_skeleton_ctor(void *p) { prep_skeleton(p); memset(p, 0, sizeof(skeleton)); }
#define CF_C(X) { #X "()", sizeof(X), std::is_polymorphic<X>::value, [](void *p) { new (p) X##_ol_cpp(); }, [](void *p) { rs_object_life_##X##_ctor(p); }, prep_none }
#define CF_D(X) { "~" #X, sizeof(X), std::is_polymorphic<X>::value, [](void *p) { ((X##_ol_cpp *)p)->X##_ol_cpp::~X##_ol_cpp(); }, [](void *p) { rs_object_life_##X##_dtor(p); }, prep_none }
static const Cf CFS[] = {
    CF_C(ai_state), CF_D(ai_state), CF_C(living_combat), CF_C(conversation), CF_C(conversation_controller),
    CF_C(conversation_slot), CF_D(conversation_slot), CF_C(cutscene_entry), CF_C(cutscene), CF_D(cutscene),
    { "~cutscene_camera_sequence", sizeof(cutscene_camera_sequence), true, [](void *p) { ((cutscene_camera_sequence_ol_cpp *)p)->cutscene_camera_sequence_ol_cpp::~cutscene_camera_sequence_ol_cpp(); }, [](void *p) { rs_object_life_cutscene_camera_sequence_dtor(p); }, prep_none },
    CF_D(camera_sequence), CF_C(decal_record), CF_C(s3d_geom_block), CF_C(dialogue_box), CF_C(dialogue_topic_list),
    CF_D(dialogue_box_base), CF_C(effect_object), CF_D(effect_object), CF_C(lobj), CF_C(projector_record),
    CF_C(shadow_record), CF_C(tentacle_slot), CF_C(ca_character), CF_D(ca_character),
    { "character_instance(ca)", sizeof(character_instance), false, [](void *p) { new (p) character_instance_ol_cpp((ca_character *)(uintptr_t)0x4444); }, [](void *p) { rs_object_life_character_instance_ctor_ca(p, (void *)(uintptr_t)0x4444); }, prep_none },
    CF_C(character_instance), CF_D(character_instance),
    { "matrix43(r,u,f,p)", sizeof(matrix43), false, [](void *p) { new (p) matrix43_ol_cpp(va[0], va[1], va[2], va[3]); }, [](void *p) { rs_object_life_matrix43_ctor_rufp(p, &va[0], &va[1], &va[2], &va[3]); }, prep_vec },
    { "matrix43(pos,rot)", sizeof(matrix43), false, [](void *p) { new (p) matrix43_ol_cpp(va[0], ma); }, [](void *p) { rs_object_life_matrix43_ctor_pos_rot(p, &va[0], &ma); }, prep_vec },
    { "matrix(r,u,f)", sizeof(matrix), false, [](void *p) { new (p) matrix_ol_cpp(va[0], va[1], va[2]); }, [](void *p) { rs_object_life_matrix_ctor_ruf(p, &va[0], &va[1], &va[2]); }, prep_vec },
    { "matrix(const matrix&)", sizeof(matrix), false, [](void *p) { new (p) matrix_ol_cpp(static_cast<const matrix_ol_cpp &>(ma)); }, [](void *p) { rs_object_life_matrix_ctor_copy(p, &ma); }, prep_vec },
    { "matrix(p,b,h)", sizeof(matrix), false, [](void *p) { new (p) matrix_ol_cpp(fa[0], fa[1], fa[2]); }, [](void *p) { rs_object_life_matrix_ctor_angles(p, fa[0], fa[1], fa[2]); }, prep_vec },
    { "skeleton(...)", sizeof(skeleton), false, [](void *p) { new (p) skeleton_ol_cpp(sfile, sname, ia & 1, ia, ia & 2); }, [](void *p) { rs_object_life_skeleton_ctor(p, sfile, sname, ia & 1, ia, ia & 2); }, prep_skeleton_ctor },
    { "~skeleton", sizeof(skeleton), false, [](void *p) { ((skeleton_ol_cpp *)p)->skeleton_ol_cpp::~skeleton_ol_cpp(); }, [](void *p) { rs_object_life_skeleton_dtor(p); }, prep_skeleton },
    CF_C(vim),
    { "spline(n,pts)", sizeof(spline), false, [](void *p) { new (p) spline_ol_cpp(ia, va); }, [](void *p) { rs_object_life_spline_ctor(p, ia, va); }, prep_vec },
    CF_C(ui_container), CF_C(ui_checkbox), CF_C(ui_gadget), CF_D(ui_gadget), CF_C(ui_state_bitmap), CF_D(ui_state_bitmap),
    CF_C(gr_light_desc), CF_C(ui_inputbox), CF_C(ui_button), CF_D(ui_element), CF_C(ui_slider_base), CF_D(ui_tooltip),
    CF_C(ui_static), CF_C(ui_window), CF_D(ui_window), CF_C(item_obj), CF_D(item_obj), CF_C(container), CF_D(container),
    CF_C(obj),
    { "obj(int)", sizeof(obj), true, [](void *p) { new (p) obj_ol_cpp(ia); }, [](void *p) { rs_object_life_obj_ctor_int(p, ia); }, prep_vec },
};

// One case: the same 0xAA buffer and the same prepared state for both sides; the bytes, the log and the globals.
static int ctor_case(const Cf &c, uint64_t seed, uint64_t *out)
{
    unsigned char a[0x2000], g[2][24];
    uint64_t h[2];
    int n[2];
    for (int side = 0; side < 2; side++) {
        rng_state = seed * 0x9e3779b97f4a7c15ull + 1;
        memset(cbuf, 0xAA, sizeof(cbuf));
        c.prep(cbuf);
        H = 0xcbf29ce484222325ull;
        NCALL = 0;
        heap_used = 0;
        (side ? c.rs : c.cpp)(cbuf);
        if (c.poly) memset(cbuf, 0, 8);
        h[side] = H;
        n[side] = NCALL;
        memcpy(g[side], &skeleton_count, 4); memcpy(g[side] + 4, &skeleton_mem_used, 4);
        memcpy(g[side] + 8, low + 0x100, 8); memcpy(g[side] + 16, low + 0x200, 8);
        if (side == 0) memcpy(a, cbuf, c.size);
    }
    *out = (uint64_t)n[0];
    return memcmp(a, cbuf, c.size) != 0 || h[0] != h[1] || n[0] != n[1] || memcmp(g[0], g[1], sizeof(g[0])) != 0;
}

// ---- gr_screenshot: the back buffer, the TGA writer and the JPEG writer are mocks (the bytes they get are logged) ----
static int shot_format, shot_w, shot_h, shot_kind, shot_path;
int gr_read_backbuffer(int x, int y, int w, int h, void *buf)
{
    lg("gr_read_backbuffer", x, y, w, h);
    unsigned char *b = (unsigned char *)buf;
    for (int i = 0; i < w * h * 4; i++) b[i] = (unsigned char)(i * 37 + (i >> 5) * 11 + shot_kind);
    return shot_format;
}
int tga_rle_encode_row(ubyte *dst, ubyte *src, int dst_bpp, int src_bpp, int row_bytes)
{
    uint64_t s = 0;
    for (int i = 0; i < row_bytes; i++) s = s * 131 + src[i];
    lg("tga_rle_encode_row", s, dst_bpp, src_bpp, row_bytes);
    for (int i = 0; i < 8; i++) dst[i] = (ubyte)(s >> (i * 8));
    return 8;
}
void jpeg_write_file(const char *name, ubyte *rgb, int w, int h)
{
    uint64_t s = 0;
    for (int i = 0; i < w * h * 3; i++) s = s * 131 + rgb[i];
    uint64_t n = 0;
    for (const char *p = name; *p; p++) n = n * 31 + (unsigned char)*p;
    lg("jpeg_write_file", n, s, w, h);
}
int File::open(const char *name, int mode, int path_id)
{
    uint64_t n = 0;
    for (const char *p = name; *p; p++) n = n * 31 + (unsigned char)*p;
    lg("File::open", n, mode, path_id);
    return 0;
}
void File::write_uint8(ubyte v) { lg("File::write_uint8", v); }
void File::write_uint16(ushort v) { lg("File::write_uint16", v); }
void File::write(const void *buf, int len) { uint64_t s = 0; for (int i = 0; i < len; i++) s = s * 131 + ((const ubyte *)buf)[i]; lg("File::write", s, len); }
int File::close() { lg("File::close"); return 0; }
bool File::find(const char *name, int path_id)
{
    uint64_t n = 0;
    for (const char *p = name; *p; p++) n = n * 31 + (unsigned char)*p;
    lg("File::find", n, path_id);
    return answer(2);
}
static const char *snd_names[] = { "wind.wav", "data\\sounds\\wind.wav", "a\\b\\", "\\x.wav", "" };
static uint64_t c_snd() { return cpp_snd_file_exists(snd_names[rnd_in(5)]); }
static uint64_t r_snd() { return rs_object_life_snd_file_exists(snd_names[rnd_in(5)]); }
static void shot_pick()
{
    static const int fmts[] = { 3, 6, 7 };
    shot_format = fmts[rnd_in(3)];
    shot_w = 1 + rnd_in(24);
    shot_h = 1 + rnd_in(16);
    shot_kind = rnd_in(256);
    shot_path = rnd_in(5);
    gr_screen.clip_width = shot_w;
    gr_screen.clip_height = shot_h;
    gr_screen.clip_left = rnd_in(9);
    gr_screen.clip_top = rnd_in(9);
}
static uint64_t c_shot() { shot_pick(); cpp_gr_screenshot(rnd_in(2) ? "screen007" : "shot", rnd_in(2) ? 0 : 1, shot_path); return 0; }
static uint64_t r_shot() { shot_pick(); rs_object_life_gr_screenshot(rnd_in(2) ? "screen007" : "shot", rnd_in(2) ? 0 : 1, shot_path); return 0; }

// ---- the cases ----
struct Fn {
    const char *name;
    uint64_t (*cpp)();
    uint64_t (*rs)();
};

static int pick_spell()
{
    static const int labels[] = { 0x04, 0x15, 0x16, 0x00, 0x01, 0x02, 0x06, 0x07, 0x08, 0x0b, 0x0f, 0x10, 0x13, 0x21, 0x22,
        0x24, 0x25, 0x50, 0x55, 0x56, 0x59, 0x5a, 0x17, 0x58, 0x18, 0x19, 0x1a, 0x20, 0x4e, 0x5b, 0x1d, 0x1f, 0x23, 0x0e,
        0x36, 0x48, 0x1c, 0x4f, 0x64, 0x11, 0x03, 0x05, 0x0c, 0x54, 0x57, 0x1e, 0x51, 0x52, 0x4c, 0x5c, 0x5d, 0x5e, 0x5f,
        0x60, 0x61, 0x62, 0x63, 0x65, 0x66, 0x0d, 0x68, 0x69, 0x6a, 0x6b, 0x09, 0x0a, 0x12, 0x14, 0x26, 0x30 };
    return labels[rnd_in((int)(sizeof(labels) / sizeof(labels[0])))];
}

// spell_cast_execute: a caster that is a friend of itself for the creature spells (the caster in the living list, not
// type 4, team 0 or 2), so created[] is written (the C++ and the Rust both crash on a NULL created[i] otherwise).
static int sc_args[8];
static void sc_pick()
{
    int spell = pick_spell();
    int ci = rnd_in(NCH);
    if (spell == 0x1c || spell == 0x4f || spell == 0x64) {
        Character *c = CH(ci);
        if (c->type == 4 || c->type == 1 || c->type == 6) c->type = 5;
        if (teams[ci] == 1) teams[ci] = 0;
        if (!c->live_next) live_append(&living_list, c);
        else if (c->live_next && rnd_in(1) == 0) {
            // in the inactive list: move it
            Character *p = living_list.live_next;
            bool found = false;
            for (; p != &living_list; p = p->live_next) if (p == c) found = true;
            if (!found) {
                c->live_prev->live_next = c->live_next; c->live_next->live_prev = c->live_prev;
                live_append(&living_list, c);
            }
        }
    }
    sc_args[0] = ci; sc_args[1] = spell;
    sc_args[2] = rnd_in(5) == 0 ? -1 : 1000 + rnd_in(NCH + 2);
    sc_args[3] = rnd_in(3);
    sc_args[4] = rnd_in(3) == 0 ? 0 : 0x1234 + rnd_in(16);
    sc_args[5] = rnd_in(9);
    sc_args[6] = rnd_in(4);
}
static uint64_t c_cast() { sc_pick(); cpp_spell_cast_execute(CH(sc_args[0]), sc_args[1], sc_args[2], &posbuf, sc_args[3], sc_args[4], sc_args[5], sc_args[6]); return 0; }
static uint64_t r_cast() { sc_pick(); rs_object_life_spell_cast_execute(CH(sc_args[0]), sc_args[1], sc_args[2], &posbuf, sc_args[3], sc_args[4], sc_args[5], sc_args[6]); return 0; }

static int sp_pick() { int s = rnd_in(4); return s == 0 ? 0x1c : s == 1 ? 0x4f : s == 2 ? 0x64 : rnd_in(0x6c); }
static uint64_t c_spawn() { int s = sp_pick(); int ci = rnd_in(NCH); cpp_spell_spawn_creature(outbuf, CH(ci), s); return 0; }
static uint64_t r_spawn() { int s = sp_pick(); int ci = rnd_in(NCH); rs_object_life_spell_spawn_creature(outbuf, CH(ci), s); return 0; }

static void quat_matrix(matrix *m)
{
    // rotations (orthonormal) half the time, random matrices otherwise; some exact diagonal cases
    int k = rnd_in(4);
    if (k == 0) {
        float a = rnd_float(-3.2f, 3.2f), b = rnd_float(-3.2f, 3.2f);
        float ca = cosf(a), sa = sinf(a), cb = cosf(b), sb = sinf(b);
        m->rvec.x = ca; m->rvec.y = sa * cb; m->rvec.z = sa * sb;
        m->uvec.x = -sa; m->uvec.y = ca * cb; m->uvec.z = ca * sb;
        m->fvec.x = 0; m->fvec.y = -sb; m->fvec.z = cb;
    } else if (k == 1) {
        memset(m, 0, sizeof(*m));
        m->rvec.x = rnd_in(2) ? 1.0f : -1.0f; m->uvec.y = rnd_in(2) ? 1.0f : -1.0f; m->fvec.z = rnd_in(2) ? 1.0f : -1.0f;
    } else
        rnd_mat(m);
}
static quaternion qbuf;
static uint64_t c_qref() { matrix m; quat_matrix(&m); qbuf = quaternion(1, 2, 3, 4); new (&qbuf) quaternion_ol_cpp(m); return fb(qbuf.x) ^ fb(qbuf.y) << 8 ^ fb(qbuf.z) << 16 ^ fb(qbuf.w) << 24; }
static uint64_t r_qref() { matrix m; quat_matrix(&m); qbuf = quaternion(1, 2, 3, 4); rs_object_life_quat_from_matrix_ref(&qbuf.x, &m.rvec.x); return fb(qbuf.x) ^ fb(qbuf.y) << 8 ^ fb(qbuf.z) << 16 ^ fb(qbuf.w) << 24; }
static uint64_t c_qptr() { matrix m; quat_matrix(&m); qbuf = quaternion(1, 2, 3, 4); new (&qbuf) quaternion_ol_cpp(&m); return fb(qbuf.x) ^ fb(qbuf.y) << 8 ^ fb(qbuf.z) << 16 ^ fb(qbuf.w) << 24; }
static uint64_t r_qptr() { matrix m; quat_matrix(&m); qbuf = quaternion(1, 2, 3, 4); rs_object_life_quat_from_matrix_ptr(&qbuf.x, &m.rvec.x); return fb(qbuf.x) ^ fb(qbuf.y) << 8 ^ fb(qbuf.z) << 16 ^ fb(qbuf.w) << 24; }

static Character *pick_ch() { return CH(rnd_in(NCH)); }
static uint64_t c_proc() { Character *c = pick_ch(); float t = rnd_float(0, 0.1f); if (!cur_character) cur_character = CH(0); RG_CPP_REF(Character_ol_cpp, c)->cpp_process_anim(t); return 0; }
static uint64_t r_proc() { Character *c = pick_ch(); float t = rnd_float(0, 0.1f); if (!cur_character) cur_character = CH(0); rs_object_life_process_anim(c, t); return 0; }
static uint64_t c_loco() { Character *c = pick_ch(); RG_CPP_REF(Character_ol_cpp, c)->cpp_fill_locomotion_anims(); return 0; }
static uint64_t r_loco() { Character *c = pick_ch(); rs_object_life_fill_locomotion_anims(c); return 0; }
static uint64_t c_lod() { Character *c = pick_ch(); return RG_CPP_REF(Character_ol_cpp, c)->cpp_anim_lod_skip(); }
static uint64_t r_lod() { Character *c = pick_ch(); return rs_object_life_anim_lod_skip(c); }

static obj *pick_obj() { int k = rnd_in(4); return k < 2 ? (obj *)fx_store[rnd_in(NFX)] : k == 2 ? (obj *)io_store[rnd_in(2)] : (obj *)cont_store; }
static uint64_t c_odeinit() { obj *o = pick_obj(); RG_CPP_REF(obj_ol_cpp, o)->cpp_deinit(); return 0; }
static uint64_t r_odeinit() { obj *o = pick_obj(); rs_object_life_obj_deinit(o); return 0; }
static uint64_t c_iodeinit() { item_obj *o = (item_obj *)io_store[rnd_in(2)]; RG_CPP_REF(item_obj_ol_cpp, o)->cpp_deinit(); return 0; }
static uint64_t r_iodeinit() { item_obj *o = (item_obj *)io_store[rnd_in(2)]; rs_object_life_item_obj_deinit(o); return 0; }
static uint64_t c_cdeinit() { RG_CPP_REF(container_ol_cpp, (container *)cont_store)->cpp_deinit(); return 0; }
static uint64_t r_cdeinit() { rs_object_life_container_deinit(cont_store); return 0; }
static uint64_t c_fxdeinit() { effect_object *f = (effect_object *)fx_store[rnd_in(NFX)]; RG_CPP_REF(effect_object_ol_cpp, f)->cpp_deinit(); return 0; }
static uint64_t r_fxdeinit() { effect_object *f = (effect_object *)fx_store[rnd_in(NFX)]; rs_object_life_effect_object_deinit(f); return 0; }

// The stash needs the summon in a list (party: through the mocks; otherwise both object and living links).
static void stash_prep()
{
    // half the cases take the emerge fast-forward (a summon not yet stashed, its move set)
    if (cur_summon && rnd_in(2)) {
        cur_summon->flags &= ~0x800u;
        cur_summon->obj_flags &= ~1u;
        if (!cur_summon->cur_move) cur_summon->cur_move = &move_store[0];
    }
    if (cur_summon && !summon_player) {
        if (!cur_summon->live_next) live_append(&living_list, cur_summon);
        if (!cur_summon->next) { cur_summon->prev = obj_active_list.prev; cur_summon->next = &obj_active_list; obj_active_list.prev->next = cur_summon; obj_active_list.prev = cur_summon; }
    }
}
static uint64_t c_stash() { stash_prep(); cpp_summon_stash_for_cutscene(); return 0; }
static uint64_t r_stash() { stash_prep(); rs_object_life_summon_stash_for_cutscene(); return 0; }
static uint64_t c_restore() { cpp_summon_restore_after_cutscene(); return 0; }
static uint64_t r_restore() { rs_object_life_summon_restore_after_cutscene(); return 0; }
static uint64_t c_inst() { char_info *i = &info_store[rnd_in(4)]; int s = rnd_in(2); return (uint64_t)(uintptr_t)cpp_charinfo_create_character_instance(i, s) & 0; }
static uint64_t r_inst() { char_info *i = &info_store[rnd_in(4)]; int s = rnd_in(2); return (uint64_t)(uintptr_t)rs_object_life_charinfo_create_character_instance(i, s) & 0; }
static uint64_t c_cpos() { return (uint64_t)(uintptr_t)RG_CPP_REF(cutscene_camera_sequence_ol_cpp, (cutscene_camera_sequence *)camseq_store)->cpp_get_pos(); }
static uint64_t r_cpos() { return (uint64_t)(uintptr_t)rs_object_life_camseq_get_pos(camseq_store); }
static uint64_t c_cori() { return (uint64_t)(uintptr_t)RG_CPP_REF(cutscene_camera_sequence_ol_cpp, (cutscene_camera_sequence *)camseq_store)->cpp_get_orient(); }
static uint64_t r_cori() { return (uint64_t)(uintptr_t)rs_object_life_camseq_get_orient(camseq_store); }
static uint64_t c_mul() { float s = rnd_float(-9, 9); vector3 v; rnd_vec(&v, 50); vector3 r = ol_ref::operator*(s, v); return fb(r.x) ^ fb(r.y) << 11 ^ fb(r.z) << 22; }
static uint64_t r_mul() { float s = rnd_float(-9, 9); vector3 v; rnd_vec(&v, 50); vector3 r; rs_object_life_op_mul_fv(&r, s, &v); return fb(r.x) ^ fb(r.y) << 11 ^ fb(r.z) << 22; }
static uint64_t c_color() { int a[4]; for (int i = 0; i < 4; i++) a[i] = (int)rnd() - 0x40000000; Color c(0, 0, 0, 0); new (&c) Color_ol_cpp(a[0], a[1], a[2], a[3]); uint32_t u; memcpy(&u, &c, 4); return u; }
static uint64_t r_color() { int a[4]; for (int i = 0; i < 4; i++) a[i] = (int)rnd() - 0x40000000; Color c(0, 0, 0, 0); rs_object_life_color_ctor(&c, a[0], a[1], a[2], a[3]); uint32_t u; memcpy(&u, &c, 4); return u; }

static const Fn FNS[] = {
    { "spell_cast_execute", c_cast, r_cast },
    { "spell_spawn_creature", c_spawn, r_spawn },
    { "quat_ref", c_qref, r_qref },
    { "quat_ptr", c_qptr, r_qptr },
    { "process_anim", c_proc, r_proc },
    { "fill_locomotion_anims", c_loco, r_loco },
    { "anim_lod_skip", c_lod, r_lod },
    { "obj_deinit", c_odeinit, r_odeinit },
    { "item_obj_deinit", c_iodeinit, r_iodeinit },
    { "container_deinit", c_cdeinit, r_cdeinit },
    { "effect_object_deinit", c_fxdeinit, r_fxdeinit },
    { "summon_stash", c_stash, r_stash },
    { "summon_restore", c_restore, r_restore },
    { "create_instance", c_inst, r_inst },
    { "camseq_pos", c_cpos, r_cpos },
    { "camseq_orient", c_cori, r_cori },
    { "op_mul", c_mul, r_mul },
    { "color", c_color, r_color },
    { "gr_screenshot", c_shot, r_shot },
    { "snd_file_exists", c_snd, r_snd },
};

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 20000;
    uint64_t seed0 = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    const char *only = argc > 3 ? argv[3] : "all";
    // the container's printf goes to a file of its own (both sides print the same line)
    freopen("NUL", "w", stdout);
    int total_diffs = 0;
    for (const Fn &f : FNS) {
        if (strcmp(only, "all") && strcmp(only, f.name))
            continue;
        int diffs = 0, first = -1, changed = 0;
        uint64_t nlog = 0;
        for (int i = 0; i < cases; i++) {
            uint64_t seed = seed0 * 1000003ull + (uint64_t)i * 7919ull + (uint64_t)(&f - FNS) * 104729ull;
            build_world(seed);
            uint64_t w0 = world_hash();
            srand((unsigned)seed);
            uint64_t rc = f.cpp();
            uint64_t hc = H, wc = world_hash(), randc = (uint64_t)rand();
            int nc = NCALL;
            build_world(seed);
            srand((unsigned)seed);
            uint64_t rr = f.rs();
            uint64_t hr = H, wr = world_hash(), randr = (uint64_t)rand();
            nlog += (uint64_t)nc;
            if (wc != w0) changed++;
            if (rc != rr || hc != hr || wc != wr || randc != randr || nc != NCALL) {
                if (first < 0) {
                    first = i;
                    fprintf(stderr, "  %s case %d: result %s, log %s (%d / %d calls), world %s, rand %s\n", f.name, i,
                            rc == rr ? "same" : "DIFFERS", hc == hr ? "same" : "DIFFERS", nc, NCALL,
                            wc == wr ? "same" : "DIFFERS", randc == randr ? "same" : "DIFFERS");
                }
                diffs++;
            }
        }
        fprintf(stderr, "%s %d cases, %d differences, %llu logged calls, %d changed the world%s\n", f.name, cases, diffs,
                (unsigned long long)nlog, changed, diffs ? " <<<" : "");
        total_diffs += diffs;
    }
    low = (unsigned char *)VirtualAlloc((void *)(uintptr_t)0x20000000, 0x10000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low) { fprintf(stderr, "VirtualAlloc below 4 GB failed\n"); return 2; }
    for (const Cf &c : CFS) {
        if (strcmp(only, "all") && strcmp(only, c.name))
            continue;
        int diffs = 0;
        uint64_t nlog = 0;
        for (int i = 0; i < cases / 10 + 1; i++) {
            uint64_t k;
            if (ctor_case(c, seed0 * 7777ull + (uint64_t)i, &k)) {
                if (!diffs) fprintf(stderr, "  %s case %d differs\n", c.name, i);
                diffs++;
            }
            nlog += k;
        }
        fprintf(stderr, "%s %d cases, %d differences, %llu logged calls%s\n", c.name, cases / 10 + 1, diffs, (unsigned long long)nlog, diffs ? " <<<" : "");
        total_diffs += diffs;
    }
    fprintf(stderr, "total differences: %d\n", total_diffs);
    return total_diffs ? 1 : 0;
}
