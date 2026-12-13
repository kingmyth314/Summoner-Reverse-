// The Rust port round 1, combat module (2026-12-13): the differential test of game/combat.cpp against
// src/rust/pathfinding/src/combat.rs, outside the game (tools/rust-combat-difftest.mjs builds and runs it).
//
// Linked with the real game/combat.cpp and modern/rust_combat.cpp under RUST_COMBAT_CHECK (the check build's hooks and
// comparison) and the Rust library. Everything else the unit calls is a stub here, over a random world of fake
// characters, character records, items and moves allocated in one arena:
//   - the "pure" stubs (skills, statuses, moves, triggers, resistances, AI modes, bones, matrices) answer from
//     per-character tables, deterministically;
//   - the stubs that change the world (moves played, hit points, statuses, effects, sounds, spells, decals, messages,
//     net sends) append a line to a call log (name and arguments, floats as bits) and change the fake world.
// One case: a random world and a random call of one of the 58 ported functions with random arguments.
//   1. the arena is saved; srand(seed); the public C++ function runs (in the check build: the compared functions run
//      both sides inside the glue and report there; the trace-only ones run their C++ body);
//   2. the arena and the call log are kept, the arena is restored, srand(seed) again;
//   3. the Rust export rs_combat_<name> runs directly;
//   4. result, arena (every byte of the fake world) and call log are compared.
// So the trace-only functions are compared too: by their effects on the fake world, in order.
//
// Usage: combat-difftest.exe CASES SEED [FIRST]. Exit code 0 when no case differed and the glue logged no difference.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/combat_rust.h"
#include "engine/effects/fx.h"
#include "engine/ai/boss_ai.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/objects.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/frametime.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "experimental/experimental.h"

// ---- The arena, the world and its tables ------------------------------------------------------------------------------

static unsigned char arena[2 << 20] __attribute__((aligned(64)));
static size_t arena_used;
static unsigned char arena_s0[sizeof arena], arena_cpp[sizeof arena];
static void *alloc(size_t n)
{
    size_t a = (arena_used + 15) & ~(size_t)15;
    if (a + n > sizeof arena) { fprintf(stderr, "arena full\n"); exit(3); }
    arena_used = a + n;
    memset(arena + a, 0, n);
    return arena + a;
}

#define NCH 6
#define NMOVES 24
struct fake_tables {               // per character, in the arena (so a side's changes are part of the comparison)
    float skill[0x60];
    bool allowed[0x60];
    bool status[NUM_STATUS_EFFECTS];
    float status_value[NUM_STATUS_EFFECTS];
    float trig_left[12];
    int trig_fired[12];
    float resist[8];
    int max_stat[2];
    unsigned int ai_bits;          // hashed with (mode, sub) for ai.is_mode
    int ai_mode;
    bool attacking, sub10, sub11, disabled_any, e_or_sneak, moving, local, playing, finished;
    float radius, edge_dist;
    int anim_serial;
};
struct world {
    Character *ch[NCH];
    fake_tables *tab[NCH];
    move_info *moves[NMOVES];
    int party_count;
    unsigned int hash_salt;
};
static world *W;

static uint64_t rng_state;
static uint32_t rnd() { rng_state = rng_state * 6364136223846793005ull + 1442695040888963407ull; return (uint32_t)(rng_state >> 33); }
static float rndf(float lo, float hi) { return lo + (hi - lo) * (rnd() / 2147483648.0f); }
static int rndi(int lo, int hi) { return lo + (int)(rnd() % (uint32_t)(hi - lo + 1)); }
static bool chance(int pct) { return (int)(rnd() % 100) < pct; }

static unsigned int mix(unsigned int a, unsigned int b) { unsigned int h = a * 0x9e3779b1u ^ (b + 0x7f4a7c15u + (a << 6) + (a >> 2)); h ^= h >> 15; h *= 0x2c1b3c6du; h ^= h >> 12; return h; }
static int idx_of(const Character *c) { for (int i = 0; i < NCH; i++) if (W->ch[i] == c) return i; return -1; }
static fake_tables *T(const Character *c) { int i = idx_of(c); return i >= 0 ? W->tab[i] : W->tab[0]; }
static unsigned int hc(const void *p) { return mix((unsigned int)(uintptr_t)p, W->hash_salt); }

// ---- The call log -----------------------------------------------------------------------------------------------------

static char logbuf[1 << 16];
static size_t logn;
static void logc(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(logbuf + logn, sizeof logbuf - logn, fmt, ap);
    va_end(ap);
    if (n > 0) logn += (size_t)n < sizeof logbuf - logn ? (size_t)n : sizeof logbuf - logn - 1;
}
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- Stubs: Character -------------------------------------------------------------------------------------------------

float Character::get_skill(int s) { return (s >= 0 && s < 0x60) ? T(this)->skill[s] : 0.0f; }
bool Character::skill_allowed(int s) { return (s >= 0 && s < 0x60) ? T(this)->allowed[s] : false; }
bool Character::has_status(int s) { return (s >= 0 && s < NUM_STATUS_EFFECTS) ? T(this)->status[s] : false; }
float Character::status_value(int s) { return (s >= 0 && s < NUM_STATUS_EFFECTS) ? T(this)->status_value[s] : 0.0f; }
int Character::play_move(int m, float speed, bool keep, bool clear_actions, bool held)
{
    logc("play_move %d %d %08x %d %d %d\n", idx_of(this), m ? 1 : 0, fb(speed), keep, clear_actions, held);
    if (m == 0) return -1;
    if (mix((unsigned)m, W->hash_salt) % 7 == 0) return -1;
    return ++T(this)->anim_serial;
}
move_info *Character::find_move(int category, int id)
{
    unsigned h = mix(mix(hc(this), category), id);
    return h % 5 == 0 ? NULL : W->moves[h % NMOVES];
}
move_info *Character::find_move_alt(int category, int id)
{
    unsigned h = mix(mix(hc(this), category + 100), id);
    return h % 4 == 0 ? NULL : W->moves[h % NMOVES];
}
float Character::move_trigger_time_left(int t) { return T(this)->trig_left[t & 7]; }
int Character::move_trigger_fired(int t, bool latch) { return T(this)->trig_fired[(t & 7) + (latch ? 4 : 0) & 11]; }
bool Character::move_finished(int anim) { return T(this)->finished ^ (anim & 1); }
bool Character::move_playing(int anim, float *t) { return T(this)->playing ^ ((anim >> 1) & 1); }
bool Character::add_hp(float d, int src, int a, bool net)
{
    logc("add_hp %d %08x %d %d %d\n", idx_of(this), fb(d), src, a, net);
    hp += d;
    return hp > 0.0f;
}
void Character::add_ap(float d) { logc("add_ap %d %08x\n", idx_of(this), fb(d)); }
int Character::get_max_stat(int s) { return T(this)->max_stat[s & 1]; }
float Character::get_resistance(int type) { return T(this)->resist[(type + 1) & 7]; }
int Character::is_moving() { return T(this)->moving; }
float Character::distance_between_edges(Character *o, bool a, int b) { return T(this)->edge_dist + (b & 3) * 0.25f; }
void Character::status_effect_add(int st, int ms, int sp, float v, int src, bool perm)
{
    logc("status_add %d %d %d %d %08x %d %d\n", idx_of(this), st, ms, sp, fb(v), src, perm);
}
void Character::status_effect_cure(int st, bool force, bool fx) { logc("status_cure %d %d %d %d\n", idx_of(this), st, force, fx); }
float Character::size_radius() { return T(this)->radius; }
move_info *Character::get_current_move() { return cur_move; }
void Character::get_hit_by_spell(int sp, int src, vector3 *pos, matrix *o, int st, ItemType *it, float pw, int pre)
{
    logc("hit_by_spell %d %d %d %d %d %d %08x %d\n", idx_of(this), sp, src, pos ? 1 : 0, st, it ? 1 : 0, fb(pw), pre);
}
char *Character::get_name() { return (char *)"name"; }

// ---- Stubs: AI --------------------------------------------------------------------------------------------------------

static Character *ai_owner(ai_state *a) { return (Character *)((char *)a - offsetof(Character, ai)); }
bool ai_state::is_mode(int m, int sub) { return (mix(mix(T(ai_owner(this))->ai_bits, m), sub) & 3) == 0; }
bool ai_state::is_attacking() { return T(ai_owner(this))->attacking; }
bool ai_state::is_combat_sub10() { return T(ai_owner(this))->sub10; }
bool ai_state::is_combat_sub11() { return T(ai_owner(this))->sub11; }
bool ai_state::is_disabled_any() { return T(ai_owner(this))->disabled_any; }
bool ai_state::is_combat_e_or_sneak_attack() { return T(ai_owner(this))->e_or_sneak; }
int ai_state::get_mode() { return T(ai_owner(this))->ai_mode; }
void ai_state::retaliate_on_hit(int a) { logc("retaliate %d %d\n", idx_of(ai_owner(this)), a); }
void ai_state::knock_down(int ms) { logc("knock_down %d %d\n", idx_of(ai_owner(this)), ms); }
void ai_state::disable_2f() { logc("disable_2f %d\n", idx_of(ai_owner(this))); }

// ---- Stubs: the rest --------------------------------------------------------------------------------------------------

bool character_is_not_boss(Character *c) { return c->type != 9; }
bool skill_is_combat_special(int s) { return s >= 0xc && s <= 0x11; }
int charinfo_collect_moves(move_info **out, int max, char_info *info, int category, int exclude, int anim_class)
{
    int n = 0;
    unsigned h = mix(hc(info), category + anim_class * 7);
    for (int i = 0; i < NMOVES && n < 6; i++)
        if (mix(h, i) % 3 == 0 && W->moves[i]->id != exclude && W->moves[i]->id >= 1 && W->moves[i]->id <= 5)
            out[n++] = W->moves[i];
    return n;
}
move_info *charinfo_find_move(char_info *info, int category, int id, bool loaded)
{
    unsigned h = mix(mix(hc(info), category), id);
    return h % 4 == 0 ? NULL : W->moves[h % NMOVES];
}
move_info *phoenix_select_ranged_move(Character *c) { unsigned h = hc(c) + 3; return h % 3 == 0 ? NULL : W->moves[h % NMOVES]; }
float move_get_trigger_time(move_info *m, int t) { return m ? m->triggers[t % 3].time : 0.0f; }
int species_is_hero(int s) { return s >= 1 && s <= 3; }
void feedback_play(int s, int e, const vector3 *p) { logc("feedback %d %d\n", s, e); }
int party_count_active() { return W->party_count; }
int mp_handle_to_net(int h) { logc("handle_to_net %d\n", h); return h + 100; }
void mp_send_living_combat(int a, int b, ubyte v, move_info *d, ubyte hit, ubyte skill, bool special)
{
    logc("send_living_combat %d %d %d %d %d %d %d\n", a, b, v, d ? 1 : 0, hit, skill, special);
}
bool character_is_locally_controlled(Character *c) { return T(c)->local; }
int character_get_chain_skill(Player *p, int slot) { int k = (int)(mix(W->hash_salt, slot) % 12); return k == 0 ? SKILL_NONE : 0x35 + k; }
void character_learn_chain_skill(Player *p, int s, int n) { logc("learn_chain %d %d\n", s, n); }
char *localize_string_or_invalid(char **p) { return p && *p ? *p : (char *)"INVALID"; }
void hud_show_message(const char *t) { logc("hud %s\n", t); }
void combat_mode_set(bool on) { logc("combat_mode_set %d\n", on); }
spell_cast_params spell_prepare_cast(Character *c, int sp, int tgt, ItemType *it, int st, float pw)
{
    logc("prepare_cast %d %d %d %d %d %08x\n", idx_of(c), sp, tgt, it ? 1 : 0, st, fb(pw));
    spell_cast_params r;
    memset(&r, 0, sizeof r);
    return r;
}
void mp_spell_cast_sync(spell_cast_request *r) { logc("cast_sync %d %d\n", r->spell, r->target); }
void spell_cast_launch_effects(spell_cast_request *r) { logc("launch_effects %d\n", r->spell); }
void spell_play_hit_sound(int sp, const vector3 *p) { logc("hit_sound %d %08x\n", sp, p ? fb(p->x) : 0); }
void spell_cast_execute(Character *c, int sp, int tgt, vector3 *pos, int layer, int a, int st, int b)
{
    logc("cast_execute %d %d %d %08x %08x %d %d %d %d\n", idx_of(c), sp, tgt, pos ? fb(pos->x) : 0, pos ? fb(pos->y) : 0, layer, a, st, b);
}
bool serpent_part_on_hit(Character *c) { return hc(c) % 9 == 0; }
int fx_attach_to_character(const char *e, int h, int tag, int src, bool a, bool b) { logc("fx %s %d %d %d %d %d\n", e, h, tag, src, a, b); return 1; }
int surface_play_sound(int s, int k, const vector3 *p) { logc("surface_sound %d %d %08x\n", s, k, fb(p->x)); return 0; }
int game_play_sound(int h, float v, float pan, int u, int g) { logc("game_sound %d %08x %08x %d %d\n", h, fb(v), fb(pan), u, g); return 0; }
int rand_int_range(int lo, int hi) { return lo + (int)(rand() * (1.0f / 32768.0f) * (hi - lo)); }
void tiger_restore_ride_anims(Character *c) { logc("tiger %d\n", idx_of(c)); }
Character *living_from_handle(int h) { return (h >= 0 && h < NCH) ? W->ch[h] : NULL; }
int spell_fire_missile(int sp, int mi, Character *c, Character *t, const vector3 *s, const matrix *o)
{
    logc("fire_missile %d %d %d %d %08x %08x %08x %08x\n", sp, mi, idx_of(c), idx_of(t), fb(s->x), fb(s->y), fb(s->z), fb(o->fvec.x));
    return 0;
}
int vim_find_tag(vim *mesh, const char *name) { return (int)(mix((unsigned)(uintptr_t)mesh, name ? (unsigned char)name[0] : 0) % 5) - 1; }
void vim_get_tag_transform(vim *mesh, int idx, vector3 *pos, matrix *o)
{
    unsigned h = mix((unsigned)(uintptr_t)mesh, idx);
    pos->x = (h % 100) * 0.01f; pos->y = ((h >> 8) % 100) * 0.02f; pos->z = ((h >> 16) % 100) * -0.01f;
    o->rvec.x = 1; o->rvec.y = 0; o->rvec.z = 0; o->uvec.x = 0; o->uvec.y = 1; o->uvec.z = 0; o->fvec.x = 0; o->fvec.y = 0; o->fvec.z = 1;
}
void character_instance::get_bone_transform(vector3 *p, matrix *o, int bone)
{
    unsigned h = mix((unsigned)(uintptr_t)this, bone);
    p->x = (h % 1000) * 0.001f - 0.5f; p->y = ((h >> 10) % 1000) * 0.002f; p->z = ((h >> 20) % 1000) * 0.001f - 0.5f;
    float a = (h % 628) * 0.01f, s = sinf(a), c = cosf(a);
    o->rvec.x = c; o->rvec.y = 0; o->rvec.z = -s; o->uvec.x = 0; o->uvec.y = 1; o->uvec.z = 0; o->fvec.x = s; o->fvec.y = 0; o->fvec.z = c;
}
// The matrix and vector units: any deterministic arithmetic does (both sides call the same functions).
matrix43::matrix43(const vector3 &pos, const matrix &rot)
{
    m[0][0] = rot.rvec.x; m[0][1] = rot.rvec.y; m[0][2] = rot.rvec.z;
    m[1][0] = rot.uvec.x; m[1][1] = rot.uvec.y; m[1][2] = rot.uvec.z;
    m[2][0] = rot.fvec.x; m[2][1] = rot.fvec.y; m[2][2] = rot.fvec.z;
    m[3][0] = pos.x; m[3][1] = pos.y; m[3][2] = pos.z;
}
matrix43 matrix43::operator*(const matrix43 &b) const
{
    matrix43 r;
    for (int i = 0; i < 4; i++)
        for (int j = 0; j < 3; j++)
            r.m[i][j] = m[i][0] * b.m[0][j] + m[i][1] * b.m[1][j] + m[i][2] * b.m[2][j] + (i == 3 ? b.m[3][j] : 0.0f);
    return r;
}
void matrix43::get_rotation(matrix *o) const
{
    o->rvec.x = m[0][0]; o->rvec.y = m[0][1]; o->rvec.z = m[0][2];
    o->uvec.x = m[1][0]; o->uvec.y = m[1][1]; o->uvec.z = m[1][2];
    o->fvec.x = m[2][0]; o->fvec.y = m[2][1]; o->fvec.z = m[2][2];
}
matrix::matrix(const matrix &m) { rvec = m.rvec; uvec = m.uvec; fvec = m.fvec; }
matrix matrix::operator*(const matrix &b) const
{
    matrix r;
    const vector3 *A[3] = { &rvec, &uvec, &fvec }, *B[3] = { &b.rvec, &b.uvec, &b.fvec };
    vector3 *R[3] = { &r.rvec, &r.uvec, &r.fvec };
    for (int i = 0; i < 3; i++) {
        R[i]->x = A[i]->x * B[0]->x + A[i]->y * B[1]->x + A[i]->z * B[2]->x;
        R[i]->y = A[i]->x * B[0]->y + A[i]->y * B[1]->y + A[i]->z * B[2]->y;
        R[i]->z = A[i]->x * B[0]->z + A[i]->y * B[1]->z + A[i]->z * B[2]->z;
    }
    return r;
}
void vector3::normalize() { float l = sqrtf(x * x + y * y + z * z); x /= l; y /= l; z /= l; }
void vector3::normalize_safe() { float l = sqrtf(x * x + y * y + z * z); if (l == 0.0f) { x = 1; y = 0; z = 0; return; } x /= l; y /= l; z /= l; }
void vector3::unrotate(const matrix &m)
{
    float a = x, b = y, c = z;
    x = a * m.rvec.x + b * m.uvec.x + c * m.fvec.x;
    y = a * m.rvec.y + b * m.uvec.y + c * m.fvec.y;
    z = a * m.rvec.z + b * m.uvec.z + c * m.fvec.z;
}
void vector3::zero() { x = y = z = 0.0f; }
void vector3::random_unit_vector() { x = rand() / 16384.0f - 1.0f; y = rand() / 16384.0f - 1.0f; z = rand() / 16384.0f - 1.0f; normalize_safe(); }
int decal_place(int bm, const vector3 *p, const vector3 *u, const vector3 *v, int ms, bool lit, int col, float depth)
{
    logc("decal %d %08x %08x %08x %08x %08x %08x %08x %08x %08x %d %d %08x %08x\n", bm, fb(p->x), fb(p->y), fb(p->z), fb(u->x), fb(u->y),
         fb(u->z), fb(v->x), fb(v->y), fb(v->z), ms, lit, (unsigned)col, fb(depth));
    return 0;
}
int bm_load(const char *name, int a, int b) { logc("bm_load %s %d %d\n", name, a, b); return (int)strlen(name); }
void lighting_sample_stub(int lobj, int face, const float *pt, ubyte *r, ubyte *g, ubyte *b) { *r = (ubyte)(lobj * 7); *g = (ubyte)(face * 3); *b = (ubyte)fb(pt[0]); }
float rgb_to_lightened_grey(float r, float g, float b) { float a = (r + g + b) / 3.0f; return (a + (255.0f - a) * 0.6f) / 255.0f; }
bool boss_attack_knocks_down_dispatch(int s) { return mix(s, 1) % 2; }
bool boss_attack_stuns_dispatch(int s) { return mix(s, 2) % 2; }
bool boss_attack_resolve_dispatch(living_combat *lc) { return hc(lc) % 3 == 0; }
bool boss_attack_test_dispatch(living_combat *lc) { return hc(lc) % 3 == 1; }
void boss_attack_trigger_dispatch(Character *b, Character *t) { logc("boss_attack_trigger %d %d\n", idx_of(b), idx_of(t)); }
bool boss_cast_special_dispatch(Character *c, int anim) { return mix(hc(c), anim) % 3 == 0; }
void boss_clear_current_move(Character *c) { logc("boss_clear %d\n", idx_of(c)); }
void boss_counter_hit_dispatch(Character *a, Character *d) { logc("boss_counter_hit %d %d\n", idx_of(a), idx_of(d)); }
bool boss_hook_dispatch_51_c1(Character *b, Character *t) { return hc(b) % 4 == 0; }
bool boss_move_in_range_dispatch(Character *b, Character *t) { return hc(t) % 3 != 0; }
bool boss_move_trigger_dispatch(Character *c) { return hc(c) % 2 == 0; }
bool character_is_serpent_part(Character *c) { return hc(c) % 5 == 0; }
// Console and constructors of the unit's statics.
console_command::console_command(const char *, const char *, void (*)()) {}
void process_command(int) {}
void print_to_console(const char *, int) {}
GameTimer::GameTimer() {}

// exp_log: counts the glue's difference reports.
static int glue_diffs;
void exp_log(const char *fmt, ...)
{
    char b[2048];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    if (strstr(b, " differs ")) {
        glue_diffs++;
        if (glue_diffs <= 20)
            printf("glue: %s\n", b);
    }
}

// ---- The world ------------------------------------------------------------------------------------------------------

static const int species_pool[] = { 1, 2, 3, 4, 10, 0x57, 0x58, 0x59, 0x91, 0xb0 };

static ItemType *make_itemtype(bool weapon)
{
    ItemType *t = (ItemType *)alloc(sizeof(ItemType));
    t->kind = weapon ? 0 : (chance(80) ? 1 : 2);
    t->material = rndi(0, MAX_MATERIALS - 1);
    t->mesh = (vim *)alloc(64);
    t->damage = (ushort)rndi(0, 60);
    t->weapon_skill = rndi(0, 8);
    t->weapon_class = rndi(0, 5);
    t->damage_type = rndi(-1, 6);
    t->elemental_damage = rndi(-1, 3);
    t->protection = rndf(0.0f, 0.6f);
    if (chance(30)) {
        item_triggered_effect *e = (item_triggered_effect *)alloc(sizeof(item_triggered_effect));
        e->spell = rndi(0, MAX_SPELLS - 1);
        e->chance = rndf(0.0f, 1.0f);
        if (weapon) t->weapon_triggered_effect = e; else t->armour_triggered_effect = e;
    }
    return t;
}

static void make_world(uint64_t seed)
{
    rng_state = seed * 0x9e3779b97f4a7c15ull + 12345;
    arena_used = 0;
    W = (world *)alloc(sizeof(world));
    W->hash_salt = rnd();
    W->party_count = rndi(1, 6);
    static const char *tags[] = { "$hit", "$blade", NULL, "$tip" };
    for (int i = 0; i < NMOVES; i++) {
        move_info *m = (move_info *)alloc(sizeof(move_info));
        m->category = rndi(0, 11);
        m->id = rndi(0, 8);
        m->variant = rndi(0, 3);
        for (int k = 0; k < 3; k++) m->triggers[k].time = rndf(-0.5f, 1.5f);
        m->hit_tag = tags[rndi(0, 3)];
        W->moves[i] = m;
    }
    for (int i = 0; i < NCH; i++) {
        Character *c = (Character *)alloc(sizeof(Character));
        fake_tables *t = (fake_tables *)alloc(sizeof(fake_tables));
        W->ch[i] = c;
        W->tab[i] = t;
        c->type = chance(40) ? 7 : chance(20) ? 9 : 3;
        c->handle = i;
        c->pos.x = rndf(-6, 6); c->pos.y = rndf(-1, 1); c->pos.z = rndf(-6, 6);
        float a = rndf(0, 6.283f);
        c->orient.rvec.x = cosf(a); c->orient.rvec.y = 0; c->orient.rvec.z = -sinf(a);
        c->orient.uvec.x = 0; c->orient.uvec.y = 1; c->orient.uvec.z = 0;
        c->orient.fvec.x = sinf(a); c->orient.fvec.y = 0; c->orient.fvec.z = cosf(a);
        c->flags = (chance(50) ? 1 : 0) | (chance(20) ? 0x40 : 0) | (chance(30) ? 0x80000 : 0);
        c->hp = rndf(-5, 200);
        c->ap = (short)rndi(0, 100);
        c->level = (short)rndi(1, 50);
        c->layer = rndi(0, 3);
        c->loco_blend = rndf(0, 1);
        c->cur_move = W->moves[rndi(0, NMOVES - 1)];
        c->pos_mod_text = chance(50) ? 0.0f : 0.25f;
        char_info *ci = (char_info *)alloc(sizeof(char_info));
        ci->name = "fake";
        ci->species = species_pool[rndi(0, 9)];
        ci->attack_radius = rndf(0.5f, 3.0f);
        ci->damage = (ushort)rndi(0, 40);
        ci->special_ability = (short)(chance(50) ? -1 : rndi(0, MAX_SPELLS - 1));
        ci->special_chance = rndf(0, 1);
        ci->reflex_ability = (short)(chance(50) ? -1 : rndi(0, MAX_SPELLS - 1));
        ci->reflex_chance = rndf(0, 1);
        ci->size = rndi(0, 3);
        ci->_unk168[0] = (short)rndi(0, 20);
        ci->skin = rndi(0, 17);
        ci->flags = (chance(30) ? 8 : 0) | (chance(30) ? 0x10 : 0) | (chance(20) ? 0x200 : 0);
        c->info = ci;
        for (int e = 0; e < 9; e++)
            if (chance(e == 5 ? 70 : 35)) {
                item_info *it = (item_info *)alloc(sizeof(item_info));
                it->type = make_itemtype(e == 5);
                c->equipment[e] = it;
            }
        character_instance *inst = (character_instance *)alloc(sizeof(character_instance));
        ca_character *cc = (ca_character *)alloc(sizeof(ca_character));
        ca_mesh *mesh = (ca_mesh *)alloc(sizeof(ca_mesh));
        ca_skin *skin = (ca_skin *)alloc(sizeof(ca_skin));
        skin->num_bones = rndi(0, 12);
        mesh->skin = skin;
        cc->mesh = mesh;
        inst->character = cc;
        c->instance = inst;
        c->ai.flags = chance(50) ? 0x20 : 0;
        c->ai._unk7c = rndi(-1, 3);
        c->ai.emerge_move = rndi(-1, 5);
        for (int s = 0; s < 0x60; s++) {
            t->skill[s] = chance(30) ? 0.0f : rndf(-0.2f, 1.3f);
            t->allowed[s] = chance(60);
        }
        for (int s = 0; s < NUM_STATUS_EFFECTS; s++) { t->status[s] = chance(15); t->status_value[s] = rndf(0, 0.5f); }
        for (int k = 0; k < 12; k++) { t->trig_left[k] = rndf(-1, 1); t->trig_fired[k] = rndi(-1, 1); }
        for (int k = 0; k < 8; k++) t->resist[k] = rndf(-0.5f, 1.5f);
        t->max_stat[0] = rndi(0, 300); t->max_stat[1] = rndi(0, 120);
        t->ai_bits = rnd();
        t->ai_mode = rndi(0, 12);
        t->attacking = chance(60); t->sub10 = chance(20); t->sub11 = chance(20); t->disabled_any = chance(15);
        t->e_or_sneak = chance(20); t->moving = chance(40); t->local = chance(70); t->playing = chance(50); t->finished = chance(50);
        t->radius = rndf(0.1f, 1.5f);
        t->edge_dist = rndf(0, 4);
        t->anim_serial = rndi(0, 1000);
    }
    // The records: each character's opponent is another's record; targets are handles (some invalid).
    for (int i = 0; i < NCH; i++) {
        Character *c = W->ch[i];
        living_combat *r = &c->combat;
        int o = (i + 1 + rndi(0, NCH - 2)) % NCH;
        r->owner = c;
        r->target = chance(90) ? o : rndi(-1, NCH + 2);
        r->opponent = &W->ch[o]->combat;
        r->state = chance(85) ? rndi(0, 5) : 6;
        r->move_variant = rndi(0, 5);
        r->chain_learn = chance(30);
        r->chain_count = rndi(0, 6);
        r->chain_index = rndi(0, 6);
        r->last_chain_skill = chance(50) ? SKILL_NONE : rndi(0, 0x55);
        r->attack_turn = chance(50);
        r->defense_move = chance(70) ? W->moves[rndi(0, NMOVES - 1)] : NULL;
        r->anim = rndi(-1, 30);
        static const int skills[] = { 0xa, 0xd, 0xe, 0xf, 0x10, 0x12, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e,
                                      0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d,
                                      0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x55, 0x55, 0x55, 0x55, 0x2, 0x20 };
        r->chain_skill = chance(50) ? SKILL_NONE : skills[rndi(0, sizeof skills / sizeof skills[0] - 1)];
        r->skill = skills[rndi(0, sizeof skills / sizeof skills[0] - 1)];
        r->hits = rndi(0, 2);
        r->flinch_anim = rndi(-1, 30);
        r->pos_mod = 0.0f;
        r->cooldown = rndf(-0.2f, 1.0f);
        r->backstab_full = chance(50);
    }
    // The living list, the globals.
    Character *head = &living_list;
    head->live_next = W->ch[0];
    for (int i = 0; i < NCH; i++) W->ch[i]->live_next = i + 1 < NCH ? W->ch[i + 1] : head;
    for (int m = 0; m < MAX_MATERIALS; m++) { materials[m].damage_mult = rndf(0, 2); materials[m].protection_mult = rndf(0, 2); }
    for (int s = 0; s < MAX_SPELLS; s++) spells[s].flags = (chance(40) ? SPELL_BENEFICIAL : 0) | (chance(30) ? SPELL_HIT_ONLY : 0);
    cur_character = chance(70) ? W->ch[rndi(0, NCH - 1)] : NULL;
    Summoner_options.combat_flag = chance(50);
    game_flags = chance(75) ? 1 : chance(50) ? 3 : 0;
    if (chance(50)) {
        mp_player *p = (mp_player *)alloc(sizeof(mp_player));
        p->flags = chance(50) ? 1 : 0;
        mp_local_player = p;
    } else
        mp_local_player = NULL;
    party_leader = (Player *)alloc(64);
    party_gold = rndi(0, 1000);
    localize_strings[215] = (char *)"Chain ";
    localize_strings[216] = (char *)"Counterattack!";
    localize_strings[217] = (char *)"Stole %d gold!";
    reported_frametime = rndf(0.01f, 0.05f);
    Super_power = chance(5);
}

// ---- The calls --------------------------------------------------------------------------------------------------------

struct args_t { living_combat *r, *o; Character *a, *b; int i1, i2, i3, i4; bool b1, b2; float f1; vector3 *vp; matrix *mp; };
static uint64_t call(int f, const args_t &x, bool rust)
{
    living_combat *r = x.r, *o = x.o;
    uint64_t v = 0;
    float fl;
#define F32(e) (fl = (e), memcpy(&v, &fl, 4), v)
    switch (f) {
    case RC_SEND_NET: rust ? rs_combat_send_net(r, x.b1, x.b2) : r->send_net(x.b1, x.b2); break;
    case RC_RESET: rust ? rs_combat_reset(r) : r->reset(); break;
    case RC_PLAY_ATTACK: rust ? rs_combat_play_attack(r, W->moves[x.i1]) : r->play_attack(W->moves[x.i1]); break;
    case RC_PLAY_SPECIAL: rust ? rs_combat_play_special(r, x.b1 ? NULL : W->moves[x.i1]) : r->play_special(x.b1 ? NULL : W->moves[x.i1]); break;
    case RC_PLAY_FLINCH_SECONDARY: rust ? rs_combat_play_flinch_secondary(r, x.i2) : r->play_flinch_secondary(x.i2); break;
    case RC_PLAY_FLINCH: rust ? rs_combat_play_flinch(r, x.i2) : r->play_flinch(x.i2); break;
    case RC_PICK_PARRY: rust ? rs_combat_pick_parry(r) : r->pick_parry(); break;
    case RC_PICK_DODGE: rust ? rs_combat_pick_dodge(r) : r->pick_dodge(); break;
    case RC_QUEUE_COUNTER_ATTACK: rust ? rs_combat_queue_counter_attack(r) : r->queue_counter_attack(); break;
    case RC_PLAY_DEFENSE: rust ? rs_combat_play_defense(r) : r->play_defense(); break;
    case RC_FIRE_WEAPON_MISSILE: v = rust ? rs_combat_fire_weapon_missile(r) : r->fire_weapon_missile(); break;
    case RC_ATTACK_RATING: F32(rust ? rs_combat_attack_rating(r) : r->attack_rating()); break;
    case RC_WEAPON_SKILL: F32(rust ? rs_combat_weapon_skill(r) : r->weapon_skill()); break;
    case RC_HAS_WEAPON_SKILL: v = rust ? rs_combat_has_weapon_skill(r) : r->has_weapon_skill(); break;
    case RC_SPEED_SHARE: F32(rust ? rs_combat_speed_share(r, o) : r->speed_share(o)); break;
    case RC_AI_CHOOSE_SPECIAL: rust ? rs_combat_ai_choose_special(r) : r->ai_choose_special(); break;
    case RC_PICK_ATTACK_MOVE: v = (uint64_t)(uintptr_t)(rust ? rs_combat_pick_attack_move(r, x.i1) : r->pick_attack_move(x.i1)); break;
    case RC_BEGIN_ATTACK: rust ? rs_combat_begin_attack(r) : r->begin_attack(); break;
    case RC_BEGIN_ATTACK_THUNK: rust ? rs_combat_begin_attack_thunk(r) : r->begin_attack_thunk(); break;
    case RC_RANGED_ATTACK: rust ? rs_combat_ranged_attack(r) : r->ranged_attack(); break;
    case RC_TEST_DEFENSE: v = rust ? rs_combat_test_defense(r, o) : living_combat_test_defense(r, o); break;
    case RC_RESOLVE_HIT_VS: v = rust ? rs_combat_resolve_hit_vs(r, o) : living_combat_resolve_hit_vs(r, o); break;
    case RC_ROLL_DEFENSE: rust ? rs_combat_roll_defense(r, o, x.b1) : r->roll_defense(o, x.b1); break;
    case RC_PLAY_SKILL_ATTACK: rust ? rs_combat_play_skill_attack(r) : r->play_skill_attack(); break;
    case RC_RESOLVE_EXCHANGE: rust ? rs_combat_resolve_exchange(r, x.b1) : r->resolve_exchange(x.b1); break;
    case RC_DEFENSE_IN_TIME: v = rust ? rs_combat_defense_in_time(r) : r->defense_in_time(); break;
    case RC_POSITION_MODIFIER: F32(rust ? rs_combat_position_modifier(x.a, x.b) : combat_position_modifier(x.a, x.b)); break;
    case RC_GET_PROTECTION: F32(rust ? rs_combat_get_protection(r) : r->get_protection()); break;
    case RC_MELEE_DAMAGE: F32(rust ? rs_combat_melee_damage(r, 0) : r->melee_damage(0)); break;
    case RC_APPLY_MELEE_HIT: rust ? rs_combat_apply_melee_hit(r, x.b1) : r->apply_melee_hit(x.b1); break;
    case RC_WEAPON_TAG_POSITION: v = (uint32_t)(rust ? rs_combat_weapon_tag_position(x.a, x.b) : combat_get_weapon_tag_position(x.a, x.b)); break;
    case RC_BONE_WORLD_MATRIX: rust ? rs_combat_bone_world_matrix(x.a, x.i1, x.vp, x.mp) : character_get_bone_world_matrix(x.a, x.i1, x.vp, x.mp); break;
    case RC_SPAWN_HIT_VFX: rust ? rs_combat_spawn_hit_vfx(x.a, x.b) : combat_spawn_hit_vfx(x.a, x.b); break;
    case RC_PLAY_WEAPON_HIT_SOUND: rust ? rs_combat_play_weapon_hit_sound(x.a, x.b) : combat_play_weapon_hit_sound(x.a, x.b); break;
    case RC_CHAIN_CHECK_WINDOW: F32(rust ? rs_combat_chain_check_window(r, x.i3) : r->chain_check_window(x.i3)); break;
    case RC_UPDATE_EXCHANGE: rust ? rs_combat_update_exchange(r) : r->update_exchange(); break;
    case RC_SPAWN_SPARK_VFX: rust ? rs_combat_spawn_spark_vfx(x.a, x.b) : combat_spawn_spark_vfx(x.a, x.b); break;
    case RC_UPDATE_ATTACK: rust ? rs_combat_update_attack(r) : r->update_attack(); break;
    case RC_UPDATE_RANGED: rust ? rs_combat_update_ranged(r) : r->update_ranged(); break;
    case RC_TRIGGER_SPECIAL_ABILITY: rust ? rs_combat_trigger_special_ability(r, x.f1) : r->trigger_special_ability(x.f1); break;
    case RC_TRIGGER_REFLEX_ABILITY: rust ? rs_combat_trigger_reflex_ability(r, x.f1) : r->trigger_reflex_ability(x.f1); break;
    case RC_UPDATE_SPECIAL: rust ? rs_combat_update_special(r) : r->update_special(); break;
    case RC_BREAK_PARALYSIS: rust ? rs_combat_break_paralysis(x.b1 ? NULL : x.a) : character_break_paralysis_on_hit(x.b1 ? NULL : x.a); break;
    case RC_RESOLVE_HIT: v = rust ? rs_combat_resolve_hit(r) : r->resolve_hit(); break;
    case RC_FLINCH_IF_IDLE: rust ? rs_combat_flinch_if_idle(r, x.i2) : r->flinch_if_idle(x.i2); break;
    case RC_SET_OWNER: rust ? rs_combat_set_owner(r, x.a) : r->set_owner(x.a); break;
    case RC_GET_TARGET: v = (uint64_t)(uintptr_t)(rust ? rs_combat_get_target(r) : r->get_target()); break;
    case RC_SET_TARGET: rust ? rs_combat_set_target(r, x.i1, x.a) : r->set_target(x.i1, x.a); break;
    case RC_UPDATE: v = rust ? rs_combat_update(r, x.i4) : r->update(x.i4); break;
    case RC_UPDATE_BOSS_ATTACK: rust ? rs_combat_update_boss_attack(r, x.i4) : r->update_boss_attack(x.i4); break;
    case RC_APPLY_NET_EXCHANGE: rust ? rs_combat_apply_net_exchange(r, x.i1 & 1, x.i4, x.i2 - 1, x.i3, x.b1) : r->apply_net_exchange(x.i1 & 1, x.i4, x.i2 - 1, x.i3, x.b1); break;
    case RC_IS_BUSY: v = rust ? rs_combat_is_busy(r) : r->is_busy(); break;
    case RC_SET_38: rust ? rs_combat_set_38(r, x.i3) : r->set_38(x.i3); break;
    case RC_BLOOD_SPLOT_PLACE: rust ? rs_combat_blood_splot_place(r, x.i2 - 1, x.f1) : r->blood_splot_place(x.i2 - 1, x.f1); break;
    case RC_SPAWN_BLOOD: rust ? rs_combat_spawn_blood(r, x.f1) : r->spawn_blood(x.f1); break;
    case RC_SET_SPECIAL_SKILL: rust ? rs_combat_set_special_skill(r, x.i3) : r->set_special_skill_species89(x.i3); break;
    case RC_GET_SPECIAL_SKILL: v = (uint32_t)(rust ? rs_combat_get_special_skill(r) : r->get_special_skill()); break;
    case RC_SET_40: rust ? rs_combat_set_40(r, x.i1) : r->set_40(x.i1); break;
    }
    return v;
}

static const char *const names[RC_COUNT] = {
    "send_net", "reset", "play_attack", "play_special", "play_flinch_secondary", "play_flinch", "pick_parry",
    "pick_dodge", "queue_counter_attack", "play_defense", "fire_weapon_missile", "attack_rating", "weapon_skill",
    "has_weapon_skill", "speed_share", "ai_choose_special", "pick_attack_move", "begin_attack", "begin_attack_thunk",
    "ranged_attack", "test_defense", "resolve_hit_vs", "roll_defense", "play_skill_attack", "resolve_exchange",
    "defense_in_time", "position_modifier", "get_protection", "melee_damage", "apply_melee_hit", "weapon_tag_position",
    "bone_world_matrix", "spawn_hit_vfx", "play_weapon_hit_sound", "chain_check_window", "update_exchange",
    "spawn_spark_vfx", "update_attack", "update_ranged", "trigger_special_ability", "trigger_reflex_ability",
    "update_special", "break_paralysis", "resolve_hit", "flinch_if_idle", "set_owner", "get_target", "set_target",
    "update", "update_boss_attack", "apply_net_exchange", "is_busy", "set_38", "blood_splot_place", "spawn_blood",
    "set_special_skill", "get_special_skill", "set_40",
};

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    bool trace = getenv("COMBAT_DIFFTEST_TRACE") != NULL;   // print each case before it runs (to find a crash)
    static long calls[RC_COUNT], diffs[RC_COUNT];
    static char log_cpp[sizeof logbuf];
    long total_diffs = 0;
    long first = argc > 3 ? atol(argv[3]) : 0;   // the first case (to replay one)
    for (long k = first; k < first + cases; k++) {
        make_world(seed * 1000003ull + (uint64_t)k);
        int f = (int)(rnd() % RC_COUNT);
        args_t x;
        int a = rndi(0, NCH - 1), b = rndi(0, NCH - 1);
        x.r = &W->ch[a]->combat;
        x.o = chance(80) ? x.r->opponent : &W->ch[b]->combat;
        x.a = W->ch[a];
        x.b = W->ch[b];
        x.i1 = rndi(0, NMOVES - 1);
        x.i2 = rndi(0, 4);
        x.i3 = rndi(0, 0x55);
        if (chance(30)) x.i3 = SKILL_NONE;
        x.i4 = rndi(0, 8);
        x.b1 = chance(50);
        x.b2 = chance(50);
        x.f1 = chance(20) ? 0.0f : rndf(0.0f, 30.0f);
        x.vp = (vector3 *)alloc(sizeof(vector3));
        x.mp = (matrix *)alloc(sizeof(matrix));
        x.vp->x = rndf(-1, 1);
        // The record's target is its opponent's character, as in the game (spawn_blood and blood_splot_place, reached
        // from the hit, dereference get_target() unchecked, in the C++ as in the original). Only the functions that
        // test the handle (update, get_target, apply_net_exchange) keep the world's sometimes invalid targets.
        if (f != RC_UPDATE && f != RC_GET_TARGET && f != RC_APPLY_NET_EXCHANGE)
            for (int i = 0; i < NCH; i++)
                W->ch[i]->combat.target = idx_of(W->ch[i]->combat.opponent->owner);
        unsigned int crt = rnd();
        if (trace) {
            printf("case %ld %s\n", k, names[f]);
            fflush(stdout);
        }
        memcpy(arena_s0, arena, arena_used);
        Character *cc0 = (Character *)cur_character;
        int gold0 = party_gold;
        srand(crt);
        logn = 0;
        uint64_t rc = call(f, x, false);
        memcpy(arena_cpp, arena, arena_used);
        memcpy(log_cpp, logbuf, logn + 1);
        size_t logn_cpp = logn;
        int gold_cpp = party_gold;
        memcpy(arena, arena_s0, arena_used);
        cur_character = cc0;
        party_gold = gold0;
        srand(crt);
        logn = 0;
        uint64_t rr = call(f, x, true);
        srand(crt);
        calls[f]++;
        bool d = rc != rr || memcmp(arena, arena_cpp, arena_used) || logn != logn_cpp || memcmp(logbuf, log_cpp, logn) || gold_cpp != party_gold;
        if (d) {
            diffs[f]++;
            total_diffs++;
            if (total_diffs <= 20) {
                size_t off = 0;
                while (off < arena_used && arena[off] == arena_cpp[off]) off++;
                printf("case %ld %s differs: result %llx / %llx, arena byte %zu%s, log %s, gold %d / %d\n", k, names[f],
                       (unsigned long long)rc, (unsigned long long)rr, off, off < arena_used ? "" : " (none)",
                       logn != logn_cpp || memcmp(logbuf, log_cpp, logn) ? "differs" : "same", gold_cpp, party_gold);
                if (logn != logn_cpp || memcmp(logbuf, log_cpp, logn))
                    printf("  C++ log:\n%.600s  Rust log:\n%.600s", log_cpp, logbuf);
            }
        }
    }
    printf("%ld cases (seed %llu): %ld differences; glue (check mode) differences: %d\n", cases, (unsigned long long)seed,
           total_diffs, glue_diffs);
    int never = 0;
    for (int f = 0; f < RC_COUNT; f++) {
        printf("  %-24s %7ld calls %5ld differences\n", names[f], calls[f], diffs[f]);
        never += calls[f] == 0;
    }
    if (never)
        printf("%d functions never called\n", never);
    return total_diffs || glue_diffs ? 1 : 0;
}
