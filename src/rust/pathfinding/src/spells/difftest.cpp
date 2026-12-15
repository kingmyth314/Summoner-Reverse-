// The differential test of the Rust port's spells module (2026-12-15, round 4: src/rust/notes/spells.md;
// tools/rust-spells-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 36 ported functions of game/spells.cpp run on random fake worlds: six characters (types 7, 5, 9, 4 and 1, the
// flag bits the unit tests, species 0 / 0x58 / 0x5a / 0xb6 / 0xc3 / 0xc4 / 0xc9 and others, positions, centres,
// orientations, HP, levels, AP, chain counts, layers, the current move, an AI group with enemies, the summon
// equipment), the living list holding some of them, three party records, four effect objects in the active list,
// the spell table (names, classes, flags, dice, hit chances, distances, damage types, effects, sounds, variations,
// loop times), its groups, the missile slots and the spell effect records part used, the skill table (summon and
// dragon skills), char_infos, the game's flags, No_resist, All_summons, the ghost stage and the multiplayer player.
// Each case calls one function on the C++ reference body (cpp_<name>, the unit compiled with RUST_SPELLS) and, from
// the same start, on the Rust export (rs_spells_<name>). Compared: the return value, the whole fake world and the
// ordered log of every call into other C++ (the mocks below, which answer from a per-case hash and the call's
// order). Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <new>
#include "engine/rust/spells_rust.h"
#include "engine/objects/objects.h"
#include "engine/objects/item_paging.h"
#include "engine/gamesound/gamesound.h"
#include "engine/ai/boss_ai.h"
#include "engine/camera/camera.h"
#include "engine/rendering/unnamed_render_scene_0x481680.h"
#include "levelscripts/savegame.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/console.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/geom/vfx.h"
#include "summoner/interface/new_hud.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multispell.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "experimental/experimental.h"
#include "summoner/summoner.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

// ---- The game data the test owns (the rest are the generated 64 KB data stubs: living_list, party_list,
// fx_active_list, skill_table, skill_names, game_flags, No_resist, All_summons, cur_character, cur_summon,
// summon_player, mp_local_player, ghost, next_arg, savegame_state, game_camera) ----
char_info char_infos[256];
ItemType item_types[MAX_ITEM_TYPES];

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_float(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log and the mocks' answers ----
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
static uint64_t case_seed;
static unsigned mock_n;
static unsigned answer(unsigned salt)
{
    uint64_t h = case_seed ^ (0x9e3779b97f4a7c15ull * (uint64_t)(++mock_n)) ^ ((uint64_t)salt << 32);
    h ^= h >> 31;
    h *= 0xbf58476d1ce4e5b9ull;
    h ^= h >> 29;
    return (unsigned)h;
}
// A pure answer (no call counter): the mocks the check-mode functions call answer this way, so the --check-glue run's
// two sides (the Rust, then the C++ after the snapshot's restore) see the same world.
static unsigned pure(unsigned salt, long a, long b = 0)
{
    uint64_t h = case_seed ^ ((uint64_t)salt << 40) ^ ((uint64_t)(uint32_t)a << 20) ^ (uint64_t)(uint32_t)b * 0x9e3779b97f4a7c15ull;
    h ^= h >> 31;
    h *= 0xbf58476d1ce4e5b9ull;
    h ^= h >> 29;
    return (unsigned)h;
}
static float answer_f(unsigned salt, float lo, float hi) { return lo + (hi - lo) * (float)(answer(salt) & 0xffffff) / 16777216.0f; }

// ---- the fake world ----
enum { NCH = 6, NPL = 3, NFX = 4, NBLOB = 16 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
struct alignas(16) fx_slot { unsigned char bytes[sizeof(effect_object)]; };
struct alignas(16) pl_slot { unsigned char bytes[sizeof(Player)]; };
struct alignas(16) blob { unsigned char bytes[4096]; };
struct world {
    char_slot chars[NCH];
    char_info infos[NCH];
    pl_slot players[NPL];
    fx_slot fx[NFX];
    ai_group group;
    item_info items[4];
    item_triggered_effect te[2];
    item_charge_effect ce;
    blob inst[NCH];                 // character_instance, character, mesh, skin (the root bone chain)
    blob chr[NCH], mesh[NCH], skin[NCH];
    blob vfx[NFX];
    vector3 vecs[8];
    matrix mats[4];
    spell_cast_request req;
    spell_effect rec;
    float outs[2];
    vector3 out_v;
    char strings[16][24];
    unsigned char tf[256];
    char pool_text[4096];
    int pool_used;
    int timers[NCH * 2 + NFX];
};
static world W;
static Character *ch(int i) { return (Character *)W.chars[i].bytes; }
static effect_object *fx(int i) { return (effect_object *)W.fx[i].bytes; }
static Player *pl(int i) { return (Player *)W.players[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCH; i++)
        if (p == ch(i))
            return i;
    if (p == &living_list)
        return 99;
    return p ? -2 : -1;
}
static int fx_index(const void *p)
{
    for (int i = 0; i < NFX; i++)
        if (p == fx(i) || p == W.vfx[i].bytes)
            return i;
    return p ? -2 : -1;
}
static long ptr_id(const void *p)   // a pointer in the log: an offset into the world or the unit's data, else "other"
{
    if (!p)
        return -1;
    const char *c = (const char *)p;
    if (c >= (const char *)&W && c < (const char *)(&W + 1))
        return (long)(c - (const char *)&W);
    if (c >= (const char *)spells && c < (const char *)(spells + MAX_SPELLS))
        return 0x1000000 + (long)(c - (const char *)spells);
    if (c >= (const char *)spell_missiles && c < (const char *)(spell_missiles + MAX_SPELL_MISSILES))
        return 0x2000000 + (long)(c - (const char *)spell_missiles);
    if (c >= (const char *)spell_effects && c < (const char *)(spell_effects + MAX_SPELL_EFFECTS))
        return 0x3000000 + (long)(c - (const char *)spell_effects);
    if (c >= (const char *)&living_list && c < (const char *)&living_list + sizeof(Character))
        return 0x4000000 + (long)(c - (const char *)&living_list);
    return 0x7ffffff;
}
static void logv(const char *what, const vector3 *v)
{
    if (v)
        logf("%s(%08x,%08x,%08x) ", what, fbits(v->x), fbits(v->y), fbits(v->z));
    else
        logf("%s(null) ", what);
}
static void logm(const char *what, const matrix *m)
{
    if (!m) {
        logf("%s(null) ", what);
        return;
    }
    logf("%s[", what);
    const float *f = (const float *)m;
    for (int i = 0; i < 9; i++)
        logf("%08x%s", fbits(f[i]), i < 8 ? "," : "] ");
}
static void fill_v(vector3 *v, unsigned salt)
{
    v->x = answer_f(salt, -20.0f, 20.0f);
    v->y = answer_f(salt + 1, -2.0f, 6.0f);
    v->z = answer_f(salt + 2, -20.0f, 20.0f);
}
static void fill_m(matrix *m, unsigned salt)
{
    float *f = (float *)m;
    for (int i = 0; i < 9; i++)
        f[i] = answer_f(salt + i, -1.0f, 1.0f);
}

// ---- the mocks: every game function the unit (and the glue's shims) call; each logs and answers ----
bool Character::is_enemy(Character *c)
{
    unsigned a = pure(1, char_index(this), char_index(c));
    logf("is_enemy(%d,%d)=%u ", char_index(this), char_index(c), a & 1);
    return (a & 3) != 0;
}
float Character::get_skill(int skill)
{
    static const float vals[] = { 0.0f, 0.1f, 0.33f, 0.75f, 1.0f, 1.7f, 2.5f, 0.15000001f };
    float v = vals[pure(2, char_index(this), skill) % 8];
    logf("get_skill(%d,%d) ", char_index(this), skill);
    return v;
}
int Character::get_max_stat(int stat)
{
    int v = (int)(pure(3, char_index(this), stat) % 300);
    logf("get_max_stat(%d,%d)=%d ", char_index(this), stat, v);
    return v;
}
float Character::get_resistance(int kind)
{
    static const float vals[] = { 0.0f, 0.25f, 0.5f, 0.35000002f, 1.0f, -0.5f, 0.1f, 0.99f, 0.30000001f, 0.0099999998f };
    float v = vals[pure(4, char_index(this), kind) % 10];
    logf("get_resistance(%d,%d) ", char_index(this), kind);
    return v;
}
bool Character::has_status(int status)
{
    bool v = pure(5, char_index(this), status) % 5 == 0;
    logf("has_status(%d,%d)=%d ", char_index(this), status, v);
    return v;
}
int Character::get_team()
{
    int v = (int)(pure(6, char_index(this)) % 3);
    logf("get_team(%d)=%d ", char_index(this), v);
    return v;
}
void Character::set_team(int team) { logf("set_team(%d,%d) ", char_index(this), team); }
void Character::set_ai_active(int on) { logf("set_ai_active(%d,%d) ", char_index(this), on); }
bool Character::has_line_of_sight_to(Character *c)
{
    bool v = answer(7) % 4 != 0;
    logf("los(%d,%d)=%d ", char_index(this), char_index(c), v);
    return v;
}
void Character::spell_apply_hit_effects(spell_hit *h)
{
    unsigned w[13];
    memcpy(w, (char *)&h->power + sizeof(float), sizeof w);
    logf("apply_hit(%d: %d %d %ld %ld %d %llx %08x [", char_index(this), h->spell, h->source, ptr_id(h->pos),
         ptr_id(h->orient), h->source_type, (unsigned long long)(uintptr_t)h->item, fbits(h->power));
    for (int i = 0; i < 13; i++)
        logf("%08x%s", w[i], i < 12 ? "," : "]");
    if (h->pos)
        logv(" pos", h->pos);
    logf(") ");
}
void ai_state::class_die() { logf("class_die(%ld) ", ptr_id(this)); }
void GameTimer::invalidate() { logf("timer_invalidate(%ld) ", ptr_id(this)); value = -1; }
void GameTimer::SetTimeout(int ms) { logf("timer_set(%ld,%d) ", ptr_id(this), ms); value = ms + 7; }
void character_instance::get_bone_transform(vector3 *out_pos, matrix *out_orient, int bone)
{
    logf("bone(%ld,%d) ", ptr_id(this), bone);
    fill_v(out_pos, 10);
    fill_m(out_orient, 20);
}
bool vfx_instance::process(float frametime, const vector3 *pos, const matrix *orient)
{
    logf("vfx_process(%d,%08x,%ld,%ld) ", fx_index(this), fbits(frametime), ptr_id(pos), ptr_id(orient));
    return true;
}
int vfx_instance::find_tag(const char *name)
{
    int v = answer(30) % 6 == 0 ? -1 : (int)(answer(31) % 20);
    logf("find_tag(%d,%s)=%d ", fx_index(this), name, v);
    return v;
}
void vfx_instance::get_tag_transform(int tag, bool a, bool b) { logf("tag_transform(%d,%d,%d,%d) ", fx_index(this), tag, a, b); }
void vfx_instance::get_node_transform(vector3 *pos, matrix *orient, int node)
{
    logf("node_transform(%d,%d) ", fx_index(this), node);
    fill_v(pos, 40);
    fill_m(orient, 50);
}
void vfx_instance::get_node_world_transform(int node, vector3 pos, matrix orient, int a, int b, bool c)
{
    logf("node_world(%d,%d,%d,%d,%d) ", fx_index(this), node, a, b, c);
    logv("p", &pos);
    logm("m", &orient);
}
bool TextFile::Accept(const char *str)
{
    bool v = answer(60) % 3 != 0;
    logf("accept(%s)=%d ", str, v);
    return v;
}
int TextFile::ParseString(char *dest, int size, char open_quote, char close_quote)
{
    snprintf(dest, size, "snd%u.wav", answer(61) % 100);
    logf("parse_string(%d,%c%c)=%s ", size, open_quote, close_quote, dest);
    return (int)strlen(dest);
}
float TextFile::ParseFloat()
{
    static const float vals[] = { 0.0f, 0.5f, 1.0f, 0.7f, 2.99999976f, 255.9f, -3.0f, 300.0f, 0.0039215689f, 1.5e10f };
    float v = vals[answer(62) % 10];
    logf("parse_float=%08x ", fbits(v));
    return v;
}
char *StringPool::Add(const char *s)
{
    char *p = W.pool_text + W.pool_used;
    size_t n = strlen(s) + 1;
    if (W.pool_used + (int)n < (int)sizeof W.pool_text) {
        memcpy(p, s, n);
        W.pool_used += (int)n;
    }
    logf("pool_add(%s) ", s);
    return p;
}
void StringPool::Release() { logf("pool_release "); W.pool_used = 0; }
int savegame::get_int(int level, const char *name)
{
    int v = (int)(answer(70) % 40000);
    logf("get_int(%d,%s)=%d ", level, name, v);
    return v;
}
void camera::set_sequence_transform(vector3 *origin, matrix3 *orient)
{
    logf("camera_seq(%ld) ", ptr_id(origin));
    logm("m", orient);
}
float distance(const vector3 *a, const vector3 *b)
{
    float v = (float)sqrt((double)(a->x - b->x) * (a->x - b->x) + (double)(a->z - b->z) * (a->z - b->z));
    if (pure(80, ptr_id(a), ptr_id(b)) % 8 == 0)
        v = 5.003f;
    logf("distance(%ld,%ld) ", ptr_id(a), ptr_id(b));
    return v;
}
void vector3::normalize_safe()
{
    logv("normalize_safe", this);
    float l = (float)sqrt((double)x * x + (double)y * y + (double)z * z);
    if (l == 0.0f) { x = 1.0f; y = 0.0f; z = 0.0f; return; }
    x /= l; y /= l; z /= l;
}
vector3 vector3::unrotated(const matrix &m) const
{
    logv("unrotated", this);
    return vector3(x * m.rvec.x + y * m.uvec.x + z * m.fvec.x, x * m.rvec.y + y * m.uvec.y + z * m.fvec.y,
                   x * m.rvec.z + y * m.uvec.z + z * m.fvec.z);
}
vector3 vector3::rotated(const matrix &m) const
{
    logv("rotated", this);
    return vector3(x * m.rvec.x + y * m.rvec.y + z * m.rvec.z, x * m.uvec.x + y * m.uvec.y + z * m.uvec.z,
                   x * m.fvec.x + y * m.fvec.y + z * m.fvec.z);
}
float vector2::normalize()
{
    logf("v2_normalize(%08x,%08x) ", fbits(x), fbits(y));
    float l = (float)sqrt((double)x * x + (double)y * y);
    if (l == 0.0f) { x = 1.0f; y = 0.0f; return 1.0f; }
    x /= l; y /= l;
    return l;
}
matrix::matrix(const matrix &m) { rvec = m.rvec; uvec = m.uvec; fvec = m.fvec; }
matrix::matrix(const vector3 &r, const vector3 &u, const vector3 &f)
{
    logv("ruf_r", &r); logv("u", &u); logv("f", &f);
    rvec = r; uvec = u; fvec = f;
}
void matrix::set_from_forward_up(const vector3 &f, const vector3 &u)
{
    logv("fwd_up_f", &f); logv("u", &u);
    fvec = f; uvec = u; rvec = vector3(u.y * f.z - u.z * f.y, u.z * f.x - u.x * f.z, u.x * f.y - u.y * f.x);
}
void matrix::set_from_forward(const vector3 &f)
{
    logv("fwd", &f);
    fvec = f; uvec = vector3(0.0f, 1.0f, 0.0f); rvec = vector3(f.z, 0.0f, -f.x);
}
void matrix::set_from_axis_angle(const vector3 &axis, float angle)
{
    logv("axis", &axis);
    logf("angle %08x ", fbits(angle));
    rvec = vector3(angle, 0.0f, 0.0f); uvec = axis; fvec = vector3(0.0f, 0.0f, angle);
}
void matrix43_compose(const matrix *orient_a, const vector3 *pos_a, matrix *orient_b, vector3 *pos_b)
{
    logm("compose_a", orient_a); logv("pa", pos_a);
    pos_b->x += pos_a->x; pos_b->y += pos_a->y; pos_b->z += pos_a->z;
    orient_b->rvec.x += orient_a->fvec.z;
}
float vector3_angle_and_axis(const vector3 *a, const vector3 *b, const vector3 *axis)
{
    logv("angle_axis_a", a); logv("b", b); logv("axis", axis);
    return a->z * b->x + axis->y;
}
Character *living_from_handle(int handle)
{
    Character *c = handle >= 100 && handle < 100 + NCH ? ch(handle - 100) : NULL;
    logf("lfh(%d) ", handle);
    return c;
}
obj *obj_from_handle(int handle)
{
    logf("ofh(%d) ", handle);
    return handle >= 500 && handle < 500 + NFX ? (obj *)fx(handle - 500) : NULL;
}
obj *obj_from_handle_b(int handle)
{
    logf("ofhb(%d) ", handle);
    return handle >= 500 && handle < 500 + NFX && answer(90) % 5 ? (obj *)fx(handle - 500) : NULL;
}
float frand()
{
    float v = rand() * (1.0f / 32768.0f);
    logf("frand ");
    return v;
}
static int fx_answer(unsigned salt) { return answer(salt) % 4 == 0 ? -1 : 500 + (int)(answer(salt + 1) % NFX); }
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    logf("fx_attach(%s,%d,%d,%d,%d,%d) ", effect, handle, tag, source, a, b);
    return fx_answer(100);
}
void fx_set_target(int f, int target) { logf("fx_set_target(%d,%d) ", f, target); }
int fx_create_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *params)
{
    logf("fx_area(%d,%d,%ld,%ld) ", spell, caster, ptr_id(pos), ptr_id(params));
    return fx_answer(102);
}
int fx_create_spell_effect_near(int spell, int caster, int owner, int ms)
{
    logf("fx_near(%d,%d,%d,%d) ", spell, caster, owner, ms);
    return fx_answer(104);
}
int fx_create_spell_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *orient)
{
    logf("fx_at(%d,%d,%d,%d,%ld) ", spell, caster, owner, ms, ptr_id(pos));
    logm("m", orient);
    return fx_answer(106);
}
void fx_find_spawn_point(matrix *out, Character *c, float d)
{
    logf("spawn_point(%d,%08x) ", char_index(c), fbits(d));
    fill_m(out, 110);
}
int fx_create_ground_effect(int spell, int caster, const vector3 *pos, const matrix *orient)
{
    logf("fx_ground(%d,%d) ", spell, caster);
    logv("p", pos);
    logm("m", orient);
    return fx_answer(120);
}
int fx_add_effect(const char *name, const vector3 *pos, const matrix *orient, bool flag)
{
    logf("fx_add(%s,%ld,%ld,%d) ", name ? name : "(null)", ptr_id(pos), ptr_id(orient), flag);
    return fx_answer(122);
}
int fx_create_missile(int spell, const vector3 *start, const matrix *orient, int caster, int target)
{
    logf("fx_missile(%d,%d,%d) ", spell, caster, target);
    logv("s", start);
    logm("m", orient);
    return fx_answer(124);
}
void fx_destroy(int handle) { logf("fx_destroy(%d) ", handle); }
void fx_summon_hook_stub(int f, int arg) { logf("fx_hook(%d,%x) ", f, arg); }
int summon_spawn_effect(const char *effect, const vector3 *pos, const matrix *orient, Character *c, int ms, float radius,
                        int layer)
{
    logf("summon_fx(%s,%ld,%ld,%d,%d,%08x,%d) ", effect ? effect : "(null)", ptr_id(pos), ptr_id(orient), char_index(c),
         ms, fbits(radius), layer);
    return fx_answer(126);
}
int avoid_area_add(avoid_area_desc *d)
{
    logf("avoid_area(%d,%d,%08x,%08x,%08x,%08x,%08x,%08x,%08x,%08x,%08x,%d) ", d->_unk00, d->shape, fbits(d->cx),
         fbits(d->cz), fbits(d->ax), fbits(d->az), fbits(d->bx), fbits(d->bz), fbits(d->extent_a), fbits(d->extent_b),
         fbits(d->_unk28), d->owner);
    return (int)(answer(130) % 14);
}
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit)
{
    logv("ray_s", &ray->start);
    logv("d", &ray->dir);
    logf("ray(%08x,%d,%u,%u,%08x) ", fbits(ray->_unk18), ray->flags, ray->require_flags, ray->exclude_flags,
         fbits(ray->min_radius));
    hit->num_hits = (int)(answer(140) % 2);
    hit->t = answer_f(141, 0.0f, 1.0f);
}
void sound_ref_load(sound_ref *ref, bool load)
{
    logf("sound_load(%ld,%d) ", ptr_id(ref), load);
    if (answer(150) % 3)
        ref->handle = (int)(answer(151) % 50);
}
int sound_play_3d_at(int sound, const vector3 *pos)
{
    logf("sound_3d(%d) ", sound);
    logv("p", pos);
    return 0;
}
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    logf("play_sound(%d,%08x,%08x,%d,%d) ", handle, fbits(volume), fbits(pan), unused, group);
    return 0;
}
void hud_dead_clear_popups() { logf("hud_clear "); }
int party_count_active()
{
    int v = (int)(pure(160, 0) % 7);
    logf("party_count=%d ", v);
    return v;
}
static int damage_dice_answer;
int exp_fix_opt_in(const char *key) { logf("opt_in(%s) ", key); return damage_dice_answer; }
int summon_find_charinfo(int spell)
{
    int v = answer(170) % 6 == 0 ? -1 : (int)(answer(171) % 8);
    logf("find_charinfo(%d)=%d ", spell, v);
    return v;
}
int xp_for_level(int level) { logf("xp_for_level(%d) ", level); return level * level * 50; }
Character *living_entity_create(int type, int ci, const vector3 *pos, const matrix *orient, bool a, int layer, int level,
                                int unused, bool placed)
{
    logf("create(%d,%d,%d,%d,%d,%d,%d) ", type, ci, a, layer, level, unused, placed);
    logv("p", pos);
    logm("m", orient);
    return answer(180) % 6 == 0 ? NULL : ch(5);
}
int charinfo_find_by_species(int species) { logf("find_species(%d) ", species); return (int)(answer(190) % 8); }
item_info *character_unequip_slot(Character *c, int slot, bool update_model)
{
    logf("unequip(%d,%d,%d) ", char_index(c), slot, update_model);
    return &W.items[3];
}
void item_free(item_info *item) { logf("item_free(%ld) ", ptr_id(item)); }
int item_page_in(int type, int slot, int unused) { logf("page_in(%d,%d,%d) ", type, slot, unused); return 0; }
Player *player_alloc_slot() { logf("player_alloc "); return pl(2); }
Player *player_from_handle(int handle)
{
    logf("pfh(%d) ", handle);
    return pl(answer(200) % 2);
}
void ai_group_add_member(ai_group *group, Character *c) { logf("group_add(%ld,%d) ", ptr_id(group), char_index(c)); }
void cutscene_play(const char *name) { logf("cutscene(%s) ", name ? name : "(null)"); }
void levelrender_fade_out_start() { logf("fade "); }
void mp_broadcast_summon_handle(int h) { logf("mp_broadcast(%d) ", h); }
void mp_summon_map_handle(int h) { logf("mp_map(%d) ", h); }
void mp_summon_claim_release() { logf("mp_release "); }
void process_command(int arg_types) { logf("process_command(%d) ", arg_types); }
void console_printf(const char *fmt, ...)
{
    char buf[256];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    logf("console(%s) ", buf);
}
void exp_log(const char *fmt, ...) { (void)fmt; }

// ---- The public names of the ported functions: the C++ bodies (the glue's are renamed by the test's build) ----
#ifndef SP_CHECK_GLUE
void spells_parse_sound(TextFile *tf, spell_info *spell, sound_ref *ref) { cpp_spells_parse_sound(tf, spell, ref); }
void spells_free_strings() { cpp_spells_free_strings(); }
void spells_reset_runtime() { cpp_spells_reset_runtime(); }
int spell_find_by_name(const char *name) { return cpp_spell_find_by_name(name); }
int spell_find_by_cast_id(int id) { return cpp_spell_find_by_cast_id(id); }
int spell_get_group(int spell) { return cpp_spell_get_group(spell); }
const char *spell_get_cast_effect(int spell) { return cpp_spell_get_cast_effect(spell); }
const char *spell_get_effect_1c(int spell) { return cpp_spell_get_effect_1c(spell); }
const char *spell_get_hit_effect(int spell) { return cpp_spell_get_hit_effect(spell); }
int damage_type_to_status(int spell) { return cpp_damage_type_to_status(spell); }
float status_effect_modifier(int status, int level) { return cpp_status_effect_modifier(status, level); }
int spell_get_duration_ms(int spell, int level) { return cpp_spell_get_duration_ms(spell, level); }
int status_effect_duration(int status) { return cpp_status_effect_duration(status); }
spell_cast_params spell_prepare_cast(Character *caster, int spell, int target, ItemType *item, int source_type,
                                     float power)
{
    return cpp_spell_prepare_cast(caster, spell, target, item, source_type, power);
}
void spell_compute_resist(float *m, float *r, int spell, Character *caster, Character *target, int power, int st)
{
    cpp_spell_compute_resist(m, r, spell, caster, target, power, st);
}
void spell_cast_launch_effects(spell_cast_request *req) { cpp_spell_cast_launch_effects(req); }
bool spell_effect_pool_full() { return cpp_spell_effect_pool_full(); }
void spell_play_cast_sound(int spell, Character *c) { cpp_spell_play_cast_sound(spell, c); }
void spell_play_hit_sound(int spell, const vector3 *pos) { cpp_spell_play_hit_sound(spell, pos); }
void spell_play_sound_34(int spell, const vector3 *pos) { cpp_spell_play_sound_34(spell, pos); }
int spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    return cpp_spell_place_ground_effect(spell, caster, pos, owner, orient);
}
void spell_find_ground_points(vector3 *out, int first, int last, effect_object *f) { cpp_spell_find_ground_points(out, first, last, f); }
bool spell_probe_ground_point(effect_object *f, int node, vector3 *point) { return cpp_spell_probe_ground_point(f, node, point); }
void spell_effect_obj_set_timer(int caster, int handle, const vector3 *pos, int owner, const matrix *orient)
{
    cpp_spell_effect_obj_set_timer(caster, handle, pos, owner, orient);
}
int spell_spawn_hit_fx(int caster, const vector3 *pos, int owner, const matrix *orient)
{
    return cpp_spell_spawn_hit_fx(caster, pos, owner, orient);
}
int spell_missile_remove(int handle) { return cpp_spell_missile_remove(handle); }
void spell_launch_missile(Character *caster, int handle) { cpp_spell_launch_missile(caster, handle); }
int spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start, const matrix *orient)
{
    return cpp_spell_fire_missile(spell, missile, caster, target, start, orient);
}
void summon_create(Character *caster, vector3 *pos, int layer, int spell, int existing)
{
    cpp_summon_create(caster, pos, layer, spell, existing);
}
void summon_dismiss(int handle) { cpp_summon_dismiss(handle); }
float spell_target_value(Character *target, int spell) { return cpp_spell_target_value(target, spell); }
float spell_roll_amount(Character *target, int spell, int count, int die, float resist)
{
    return cpp_spell_roll_amount(target, spell, count, die, resist);
}
spell_effect *spell_effect_add(const spell_effect *rec) { return cpp_spell_effect_add(rec); }
spell_effect *spell_effect_alloc() { return cpp_spell_effect_alloc(); }
void spell_effect_free(spell_effect *e) { cpp_spell_effect_free(e); }
void cmd_summon() { cpp_cmd_summon(); }
#endif

// ---- the random world ----
static const char *const names[8] = { "heal", "Fireball", "ICICLE", "lightning", "summon golem", "trip", "x", "" };
static void random_world()
{
    memset(&W, 0, sizeof W);
    memset(&living_list, 0, sizeof(Character));
    memset(&party_list, 0, sizeof(Player));
    memset(&fx_active_list, 0, sizeof(effect_object));
    for (int i = 0; i < 16; i++)
        snprintf(W.strings[i], sizeof W.strings[i], "eff%02d.vfx", i);
    // the spell table and its groups
    for (int i = 0; i < MAX_SPELLS; i++) {
        spell_info *s = &spells[i];
        memset(s, 0, sizeof *s);
        s->spell_class = i * 8 / MAX_SPELLS;
        s->index = rnd_in(20) ? i : rnd_in(MAX_SPELLS);
        s->name = rnd_in(8) ? names[rnd_in(8)] : W.strings[rnd_in(16)];
        s->cast_effect = rnd_in(3) ? W.strings[rnd_in(16)] : NULL;
        s->hit_effect = rnd_in(3) ? W.strings[rnd_in(16)] : NULL;
        s->preloaded_hit_effect = rnd_in(4) ? NULL : W.strings[rnd_in(16)];
        s->misc_effect = rnd_in(3) ? NULL : W.strings[rnd_in(16)];
        s->cast_sound.handle = rnd_in(3) - 1;
        s->hit_sound.handle = rnd_in(3) - 1;
        s->misc_sound.handle = rnd_in(3) - 1;
        s->banish_sound.handle = rnd_in(3) - 1;
        s->variation = rnd_in(10);
        s->hit_chance = rnd_in(3) ? 1.0f : rnd_float(0.0f, 1.0f);
        s->die = rnd_in(6) ? rnd_in(13) : -rnd_in(5);
        s->duration = (short)rnd_in(100);
        s->loop_time = (short)(rnd_in(8) ? rnd_in(30) : -rnd_in(40000));
        s->emerge_time = rnd_in(3000);
        s->distance = rnd_in(3) ? 0.0f : rnd_float(0.0f, 30.0f);
        s->flags = rnd() & 0xff;
        s->damage_type = rnd_in(8) - 1;
        s->target_radius = rnd_float(0.0f, 4.0f);
    }
    for (int g = 0; g < NUM_SPELL_GROUPS; g++) {
        int first = g * 13;
        spell_groups[g].first = &spells[first];
        spell_groups[g].count = rnd_in(14);
    }
    for (int i = 0; i < MAX_SPELL_MISSILES; i++) {
        spell_missiles[i].handle = rnd_in(3) ? -1 : 500 + rnd_in(NFX + 2);
        float *f = (float *)&spell_missiles[i].orient;
        for (int k = 0; k < 12; k++)
            f[k] = rnd_float(-5.0f, 5.0f);
    }
    int full = rnd_in(4) == 0;
    for (int i = 0; i < MAX_SPELL_EFFECTS; i++) {
        unsigned w[13];
        for (int k = 0; k < 13; k++)
            w[k] = rnd();
        w[0] = (w[0] & ~1u) | (full || rnd_in(2) ? 1u : 0u);
        memcpy(&spell_effects[i], w, sizeof w);
    }
    // skills
    for (int i = 0; i < MAX_SKILLS; i++) {
        skill_table[i].spell = rnd_in(3) ? -1 : 0x26 + rnd_in(16);
        skill_table[i].flags = rnd_in(4) ? 4 : 0x14;
        skill_table[i].hp_share = rnd_in(2) ? 0.3f : rnd_float(0.0f, 0.7f);
        skill_names[i] = W.strings[i % 16];
    }
    for (int i = 0; i < 256; i++) {
        static const int species[] = { 0xc0, 0xcd, 0xcc, 0xb9, 0x90, 0xcb, 4, 0xb0, 0xa4, 0xb5, 0xce, 0xb6, 0xca, 0xc3,
                                       9, 0xc2, 0x55, 0 };
        char_infos[i].species = species[rnd_in(18)];
    }
    // the characters
    Character *last = &living_list;
    for (int i = 0; i < NCH; i++) {
        Character *c = ch(i);
        static const int types[] = { 7, 7, 5, 9, 4, 1 };
        c->type = types[rnd_in(6)];
        c->handle = 100 + i;
        c->flags = rnd() & 0x80c48u;
        c->obj_flags = rnd() & 3;
        c->pos = vector3(rnd_float(-30, 30), rnd_float(-2, 5), rnd_float(-30, 30));
        c->centre_offset = vector3(rnd_float(-0.3f, 0.3f), rnd_float(0.5f, 1.5f), rnd_float(-0.3f, 0.3f));
        float *o = (float *)&c->orient;
        for (int k = 0; k < 9; k++)
            o[k] = rnd_float(-1, 1);
        c->hp = rnd_in(5) ? rnd_float(0, 200) : (float)rnd_in(200);
        c->base_max_hp = rnd_in(3) ? (float)(50 + rnd_in(250)) : rnd_float(10, 300);
        c->level = (short)(rnd_in(10) ? 1 + rnd_in(60) : rnd_in(200) - 50);
        c->ap = (short)(rnd_in(40) - 5);
        c->combat.chain_count = rnd_in(8);
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(6);
        c->ai.emerge_move = rnd_in(6);
        c->ai.flags = rnd() & 0x300;
        c->ai.group = rnd_in(4) ? &W.group : NULL;
        c->info = &W.infos[i];
        static const int species[] = { 0, 0, 0x58, 0x5a, 0xb6, 0xc3, 0xc4, 0xc9, 0x31 };
        c->info->species = species[rnd_in(9)];
        c->info->special_arg = (short)(rnd_in(30) - 5);
        c->info->reflex_arg = (short)(rnd_in(3) ? 0 : rnd_in(40));
        c->info->flags = rnd() & 0x180;
        character_instance *inst = (character_instance *)W.inst[i].bytes;
        c->instance = inst;
        inst->character = (decltype(inst->character))W.chr[i].bytes;
        inst->character->mesh = (decltype(inst->character->mesh))W.mesh[i].bytes;
        inst->character->mesh->skin = (decltype(inst->character->mesh->skin))W.skin[i].bytes;
        inst->character->mesh->skin->root_bone = rnd_in(30);
        c->equipment[5] = rnd_in(2) ? &W.items[rnd_in(3)] : NULL;
        if (rnd_in(3)) {
            last->live_next = c;
            c->live_prev = last;
            last = c;
        }
    }
    last->live_next = &living_list;
    living_list.live_prev = last;
    for (int k = 0; k < 4; k++)
        W.items[k].type = &item_types[rnd_in(MAX_ITEM_TYPES)];
    W.group.num_enemies = rnd_in(6);
    for (int k = 0; k < 10; k++)
        W.group.enemies[k] = 100 + rnd_in(NCH + 2);
    W.te[0].value = rnd_in(3) ? rnd_in(40) : 0;
    W.te[1].value = rnd_in(40);
    W.ce._unk0c = rnd_in(40) - 5;
    for (int k = 0; k < 8; k++)
        W.vecs[k] = vector3(rnd_float(-30, 30), rnd_float(-2, 5), rnd_float(-30, 30));
    W.vecs[7] = vector3(0, 0, 0);
    for (int k = 0; k < 4; k++) {
        float *f = (float *)&W.mats[k];
        for (int j = 0; j < 9; j++)
            f[j] = rnd_float(-1, 1);
    }
    // the party
    Player *pp = &party_list;
    for (int k = 0; k < NPL; k++) {
        Player *p = pl(k);
        p->handle = 100 + rnd_in(NCH + 1);
        p->flags = rnd() & 7;
        p->mp_owner = (mp_player *)(uintptr_t)(0x1000 + k);
        p->lent_max_hp = 0.0f;
        if (k < 2) {
            pp->next = p;
            pp = p;
        }
    }
    pp->next = &party_list;
    // the effect objects
    effect_object *pf = &fx_active_list;
    for (int k = 0; k < NFX; k++) {
        effect_object *f = fx(k);
        f->handle = 500 + k;
        f->owner = 100 + rnd_in(NCH);
        f->source = rnd_in(6);
        f->instance = (vfx_instance *)W.vfx[k].bytes;
        f->pos = vector3(rnd_float(-30, 30), rnd_float(-2, 5), rnd_float(-30, 30));
        float *o = (float *)&f->orient;
        for (int j = 0; j < 9; j++)
            o[j] = rnd_float(-1, 1);
        f->avoid_area = -1;
        if (rnd_in(4)) {
            pf->fx_next = f;
            pf = f;
        }
    }
    pf->fx_next = &fx_active_list;
    // the globals
    static const int gflags[] = { 0, 0, 2, 0x1000, 0x1002 };
    game_flags = gflags[rnd_in(5)];
    No_resist = rnd_in(6) == 0;
    All_summons = rnd_in(4) == 0;
    cur_character = rnd_in(6) ? ch(rnd_in(NCH)) : NULL;
    cur_summon = rnd_in(2) ? ch(rnd_in(NCH)) : NULL;
    summon_player = NULL;
    ghost.stage = rnd_in(5);
    static mp_player mp;
    mp.flags = rnd() & 3;
    mp_local_player = rnd_in(2) ? &mp : NULL;
    static const char *const args_[] = { "golem", "blackfire", "imp", "" };
    strcpy(next_arg, args_[rnd_in(4)]);
    damage_dice_answer = rnd_in(2);
}

// ---- the state image ----
struct image {
    world w;
    spell_info sp[MAX_SPELLS];
    spell_group sg[NUM_SPELL_GROUPS];
    spell_missile ms[MAX_SPELL_MISSILES];
    spell_effect se[MAX_SPELL_EFFECTS];
    skill_info sk[MAX_SKILLS];
    unsigned char ll[sizeof(Character)];
    unsigned char pl_[sizeof(Player)];
    unsigned char fl[sizeof(effect_object)];
    int gf;
    bool nr, as;
    Character *cc, *cs;
    Player *sp_;
    char arg[256];
};
static void take(image *s)
{
    memcpy(&s->w, &W, sizeof W);
    memcpy(s->sp, spells, sizeof s->sp);
    memcpy(s->sg, spell_groups, sizeof s->sg);
    memcpy(s->ms, spell_missiles, sizeof s->ms);
    memcpy(s->se, spell_effects, sizeof s->se);
    memcpy(s->sk, skill_table, sizeof s->sk);
    memcpy(s->ll, &living_list, sizeof s->ll);
    memcpy(s->pl_, &party_list, sizeof s->pl_);
    memcpy(s->fl, &fx_active_list, sizeof s->fl);
    s->gf = game_flags;
    s->nr = No_resist;
    s->as = All_summons;
    s->cc = cur_character;
    s->cs = cur_summon;
    s->sp_ = summon_player;
    memcpy(s->arg, next_arg, sizeof s->arg);
}
static void put(const image *s)
{
    memcpy(&W, &s->w, sizeof W);
    memcpy(spells, s->sp, sizeof s->sp);
    memcpy(spell_groups, s->sg, sizeof s->sg);
    memcpy(spell_missiles, s->ms, sizeof s->ms);
    memcpy(spell_effects, s->se, sizeof s->se);
    memcpy(skill_table, s->sk, sizeof s->sk);
    memcpy(&living_list, s->ll, sizeof s->ll);
    memcpy(&party_list, s->pl_, sizeof s->pl_);
    memcpy(&fx_active_list, s->fl, sizeof s->fl);
    game_flags = s->gf;
    No_resist = s->nr;
    All_summons = s->as;
    cur_character = s->cc;
    cur_summon = s->cs;
    summon_player = s->sp_;
    memcpy(next_arg, s->arg, sizeof s->arg);
}
static bool same(const image *a, const image *b, const char **what)
{
    if (memcmp(&a->w, &b->w, sizeof a->w)) {
        const unsigned char *x = (const unsigned char *)&a->w, *y = (const unsigned char *)&b->w;
        size_t i = 0;
        while (x[i] == y[i])
            i++;
        static char buf[64];
        snprintf(buf, sizeof buf, "world at +0x%zx", i);
        *what = buf;
        return false;
    }
    if (memcmp(a->sp, b->sp, sizeof a->sp)) { *what = "spells"; return false; }
    if (memcmp(a->sg, b->sg, sizeof a->sg)) { *what = "spell_groups"; return false; }
    if (memcmp(a->ms, b->ms, sizeof a->ms)) { *what = "spell_missiles"; return false; }
    if (memcmp(a->se, b->se, sizeof a->se)) { *what = "spell_effects"; return false; }
    if (memcmp(a->sk, b->sk, sizeof a->sk)) { *what = "skill_table"; return false; }
    if (memcmp(a->ll, b->ll, sizeof a->ll) || memcmp(a->pl_, b->pl_, sizeof a->pl_) || memcmp(a->fl, b->fl, sizeof a->fl)) {
        *what = "list heads";
        return false;
    }
    if (a->gf != b->gf || a->nr != b->nr || a->as != b->as || a->cc != b->cc || a->cs != b->cs || a->sp_ != b->sp_) {
        *what = "globals";
        return false;
    }
    if (memcmp(a->arg, b->arg, sizeof a->arg)) { *what = "next_arg"; return false; }
    return true;
}

static const char *const fn_names[RS_SPELLS_COUNT] = {
    "spells_parse_sound", "spells_free_strings", "spells_reset_runtime", "spell_find_by_name", "spell_find_by_cast_id",
    "spell_get_group", "spell_get_cast_effect", "spell_get_effect_1c", "spell_get_hit_effect", "damage_type_to_status",
    "status_effect_modifier", "spell_get_duration_ms", "status_effect_duration", "spell_prepare_cast",
    "spell_compute_resist", "spell_cast_launch_effects", "spell_effect_pool_full", "spell_play_cast_sound",
    "spell_play_hit_sound", "spell_play_sound_34", "spell_place_ground_effect", "spell_find_ground_points",
    "spell_probe_ground_point", "spell_effect_obj_set_timer", "spell_spawn_hit_fx", "spell_missile_remove",
    "spell_launch_missile", "spell_fire_missile", "summon_create", "summon_dismiss", "spell_target_value",
    "spell_roll_amount", "spell_effect_add", "spell_effect_alloc", "spell_effect_free", "cmd_summon",
};

// One case's arguments, drawn before either side runs.
struct args {
    int spell, level, status, target, st, a, b, h, count, die;
    float power, resist;
    Character *c, *t;
    ItemType *item;
    const char *name;
    vector3 *pos;
    matrix *orient;
    effect_object *f;
    spell_effect *e;
};

// --check-glue (SP_CHECK_GLUE): the glue is compiled with RUST_SPELLS_CHECK and keeps its public names, and the "Rust
// side" of a case calls them: the check wrapper runs the Rust and the C++ (or the C++ alone for a trace-only
// function) and must leave the C++'s result and state, with no difference counted. The call log is not compared.
#ifdef SP_CHECK_GLUE
unsigned long long rust_spells_differences();
#define RS(name) name
static void prepare_rs(spell_cast_params *out, Character *c, int s, int t, ItemType *it, int st, float p)
{
    new (out) spell_cast_params(spell_prepare_cast(c, s, t, it, st, p));
}
#else
#define RS(name) rs_spells_##name
static void prepare_rs(spell_cast_params *out, Character *c, int s, int t, ItemType *it, int st, float p)
{
    rs_spells_spell_prepare_cast(out, c, s, t, it, st, p);
}
#endif
static long long fres(float f) { return (long long)fbits(f); }

#define SIDE(name, ...) (rust ? RS(name)(__VA_ARGS__) : cpp_##name(__VA_ARGS__))
static long long call(int f, bool rust, const args &x)
{
    switch (f) {
    case 0: SIDE(spells_parse_sound, (TextFile *)W.tf, &spells[x.spell & 63], &spells[x.spell & 63].hit_sound); return 0;
    case 1: SIDE(spells_free_strings); return 0;
    case 2: SIDE(spells_reset_runtime); return 0;
    case 3: return SIDE(spell_find_by_name, x.name);
    case 4: return SIDE(spell_find_by_cast_id, x.a);
    case 5: return SIDE(spell_get_group, x.spell);
    case 6: return ptr_id(SIDE(spell_get_cast_effect, x.spell));
    case 7: return ptr_id(SIDE(spell_get_effect_1c, x.spell));
    case 8: { const char *p = SIDE(spell_get_hit_effect, x.spell); return p == spell_default_hit_effect ? -7 : ptr_id(p); }
    case 9: return SIDE(damage_type_to_status, x.spell);
    case 10: return fres(SIDE(status_effect_modifier, x.status, x.level));
    case 11: return SIDE(spell_get_duration_ms, x.spell, x.level);
    case 12: return SIDE(status_effect_duration, x.status);
    case 13: {
        spell_cast_params p;
        memset(&p, 0, sizeof p);
        if (rust)
            prepare_rs(&p, x.c, x.spell, x.target, x.item, x.st, x.power);
        else
            new (&p) spell_cast_params(cpp_spell_prepare_cast(x.c, x.spell, x.target, x.item, x.st, x.power));
        unsigned w[13];
        memcpy(w, &p, sizeof w);
        unsigned long long h = w[0] & ~1u;   // bit 0 is never written
        // 0x65's recursion copies a temporary of the C++'s frame: stack contents in slots 10-11 (mode 10), or in every
        // slot when the inner call returned early (mode -1)
        int words = p.mode == 10 ? 11 : x.spell == 0x65 && p.mode == -1 ? 1 : 13;
        for (int i = 1; i < words; i++)
            h = h * 0x100000001b3ull ^ w[i];
        W.outs[0] = (float)(h & 0xffff);
        return (long long)h;
    }
    case 14: SIDE(spell_compute_resist, &W.outs[0], &W.outs[1], x.spell, x.c, x.t, x.level, x.st); return 0;
    case 15: SIDE(spell_cast_launch_effects, &W.req); return 0;
    case 16: return SIDE(spell_effect_pool_full);
    case 17: SIDE(spell_play_cast_sound, x.spell, x.c); return 0;
    case 18: SIDE(spell_play_hit_sound, x.spell, x.pos); return 0;
    case 19: SIDE(spell_play_sound_34, x.spell, x.pos); return 0;
    case 20: return SIDE(spell_place_ground_effect, x.spell, x.h, x.pos, x.b, x.orient);
    case 21: SIDE(spell_find_ground_points, &W.out_v, x.a, x.b, x.f); return 0;
    case 22: return SIDE(spell_probe_ground_point, x.f, x.a, &W.out_v);
    case 23: SIDE(spell_effect_obj_set_timer, x.a, x.h, x.pos, x.b, x.orient); return 0;
    case 24: return SIDE(spell_spawn_hit_fx, x.a, x.pos, x.b, x.orient);
    case 25: return SIDE(spell_missile_remove, x.h);
    case 26: SIDE(spell_launch_missile, x.c, x.h); return 0;
    case 27: return SIDE(spell_fire_missile, x.spell, x.h, x.c, x.t, x.a ? x.pos : NULL, x.b ? x.orient : NULL);
    case 28: SIDE(summon_create, x.c, x.pos, x.b, x.spell, x.a); return 0;
    case 29: SIDE(summon_dismiss, x.h); return 0;
    case 30: return fres(SIDE(spell_target_value, x.t, x.spell));
    case 31: return fres(SIDE(spell_roll_amount, x.t, x.spell, x.count, x.die, x.resist));
    case 32: return ptr_id(SIDE(spell_effect_add, x.e));
    case 33: return ptr_id(SIDE(spell_effect_alloc));
    case 34: SIDE(spell_effect_free, x.e); return 0;
    case 35: SIDE(cmd_summon); return 0;
    }
    return 0;
}

static image start, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

// The spells a case uses: mostly the ones a function has a case for.
static int pick_spell(int f)
{
    static const int cast[] = { 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10,
                                0x11, 0x13, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22,
                                0x23, 0x24, 0x25, 0x26, 0x27, 0x2e, 0x31, 0x32, 0x35, 0x36, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e,
                                0x3f, 0x40, 0x41, 0x42, 0x43, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x5b, 0x64, 0x65, 0x66, 0x67 };
    (void)f;
    return rnd_in(5) ? cast[rnd_in((int)(sizeof cast / sizeof cast[0]))] : rnd_in(MAX_SPELLS);
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long runs[RS_SPELLS_COUNT] = { 0 }, diffs[RS_SPELLS_COUNT] = { 0 }, total = 0;
    const bool trace = getenv("SP_DIFFTEST_TRACE") != NULL;   // names each case on stderr before it runs (a crash)
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = rnd_in(RS_SPELLS_COUNT + 8);
        if (f >= RS_SPELLS_COUNT)
            f = f & 1 ? 13 : 15;   // spell_prepare_cast and spell_cast_launch_effects get three times the cases
        args x;
        memset(&x, 0, sizeof x);
        x.spell = pick_spell(f);
        x.level = rnd_in(8) ? rnd_in(120) : (int)rnd() - (int)0x7fffffff;
        x.status = rnd_in(20) - 1;
        x.c = ch(rnd_in(NCH));
        x.t = rnd_in(6) ? ch(rnd_in(NCH)) : NULL;
        x.target = rnd_in(6) ? 100 + rnd_in(NCH + 1) : -1;
        x.st = rnd_in(10);
        static ItemType it;
        memset(&it, 0, sizeof it);
        it.weapon_triggered_effect = rnd_in(3) ? &W.te[0] : NULL;
        it.armour_triggered_effect = rnd_in(3) ? &W.te[1] : NULL;
        it.charge_effect = rnd_in(3) ? &W.ce : NULL;
        x.item = rnd_in(5) ? &it : NULL;
        x.power = rnd_in(3) ? 0.0f : rnd_float(-2.0f, 50.0f);
        x.a = rnd_in(12) - 1;
        x.b = rnd_in(4);
        x.h = rnd_in(4) ? 500 + rnd_in(NFX + 1) : -1;
        x.count = rnd_in(8) ? rnd_in(12) : -rnd_in(3);
        x.die = rnd_in(6) ? rnd_in(25) - 12 : 0;
        x.resist = rnd_in(3) ? 0.0f : rnd_float(-0.5f, 1.2f);
        x.name = rnd_in(4) ? names[rnd_in(8)] : W.strings[rnd_in(16)];
        x.pos = &W.vecs[rnd_in(8)];
        x.orient = &W.mats[rnd_in(4)];
        x.f = fx(rnd_in(NFX));
        x.e = &spell_effects[rnd_in(MAX_SPELL_EFFECTS)];
        if (f == 32 && rnd_in(2))
            x.e = (spell_effect *)&W.rec;
        if (f == 21) {   // pairs that end (the do-while needs first != last on its path)
            static const int pairs[][2] = { { 7, 0 }, { 8, 0xe }, { 0, 3 }, { 3, 0 }, { 5, 6 } };
            int k = rnd_in(5);
            x.a = pairs[k][0];
            x.b = pairs[k][1];
        }
        if (f == 28) {   // summon_create: an existing summon only when its handle is a character
            x.a = rnd_in(3) ? -1 : 100 + rnd_in(NCH);
            x.spell = rnd_in(4) ? 0x26 + rnd_in(16) : pick_spell(f);
        }
        if (f == 13) {
            // The creature spells read spell_spawn_creature's four results, which it leaves unwritten when it finds
            // no friend (uninitialised locals in the C++): not tested here (notes). Every other case gets a target that
            // exists, except with the spell's target flag set (the early return): several cases read it untested.
            while (x.spell == 0x1c || x.spell == 0x4f || x.spell == 0x64)
                x.spell = pick_spell(f);
            x.target = 100 + rnd_in(NCH);
            if (rnd_in(6) == 0) {
                x.target = rnd_in(2) ? -1 : 100 + NCH;
                spells[x.spell].flags |= SPELL_TARGET_CHARACTER;
            }
        }
        if (f == 15) {   // 0x0c, 0x65 and 0x67 read the target's position untested
            if (rnd_in(4) || x.spell == 0x0c || x.spell == 0x65 || x.spell == 0x67)
                x.target = 100 + rnd_in(NCH);
        }
        if (f == 15 || f == 28 || f == 35) {   // the dragon summons and cmd_summon read cur_character untested
            cur_character = ch(rnd_in(NCH));
            cur_character->ai.group = &W.group;
        }
        if (f == 30 || f == 31 || f == 14) {
            if (f == 30 && !x.t)
                x.t = ch(0);
        }
        if (f == 15) {
            W.req.caster = rnd_in(10) ? x.c : NULL;
            W.req.spell = x.spell;
            W.req.target = x.target;
            W.req.target_pos = x.pos;
            W.req.layer = x.b;
            W.req._unk14 = rnd_in(2) ? 0 : (int)rnd();
            W.req.source_type = rnd_in(8);
            for (int k = 0; k < 3; k++)
                W.req._unk1c[k] = (int)fbits(rnd_float(-30, 30));
            unsigned w[13];
            for (int k = 0; k < 13; k++)
                w[k] = rnd();
            for (int k = 0; k < 4; k++)
                w[1 + k] = 100 + rnd_in(NCH);
            memcpy(&W.req.params, w, sizeof w);
        }
        if (f == 22 || f == 21 || f == 26) {
            // the probe's point starts somewhere
            W.out_v = vector3(rnd_float(-30, 30), rnd_float(-2, 5), rnd_float(-30, 30));
        }
        if (f == 26 && rnd_in(2)) {   // a full missile table
            for (int k = 0; k < MAX_SPELL_MISSILES; k++)
                spell_missiles[k].handle = 500 + rnd_in(NFX + 2);
        }
        case_seed = ((uint64_t)rnd() << 32) | rnd();
        unsigned rand_seed = rnd();
        log_len = 0;
        call_log[0] = 0;
        if (trace)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
        take(&start);

        mock_n = 0;
        srand(rand_seed);
        long long r_cpp = call(f, false, x);
        take(&after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);

        put(&start);
        log_len = 0;
        call_log[0] = 0;
        mock_n = 0;
        srand(rand_seed);
        long long r_rs = call(f, true, x);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
#ifndef SP_CHECK_GLUE
        else if (strcmp(log_cpp, call_log))
#else
        else if (false)
#endif
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s (spell 0x%x) differs: %s (cpp %lld rs %lld)\n", n, fn_names[f], x.spell, what, r_cpp, r_rs);
                if (!strcmp(what, "call log")) {
                    size_t k = 0;
                    while (log_cpp[k] && log_cpp[k] == call_log[k])
                        k++;
                    size_t s = k > 200 ? k - 200 : 0;
                    printf("  C++:  ...%.500s\n  Rust: ...%.500s\n", log_cpp + s, call_log + s);
                }
            }
        }
        put(&start);
    }
    printf("spells difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
#ifdef SP_CHECK_GLUE
    unsigned long long glue_diffs = rust_spells_differences();
    printf("check-glue mode: the glue's check wrappers counted %llu differences\n", glue_diffs);
    if (glue_diffs)
        total++;
#endif
    for (int f = 0; f < RS_SPELLS_COUNT; f++)
        printf("  %-40s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
