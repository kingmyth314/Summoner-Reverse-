// The differential test of the Rust port's fx module (2026-12-15, round 5: src/rust/notes/fx.md;
// tools/rust-fx-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 54 ported functions of game/unnamed_fx_0x489c40.cpp run on random fake worlds: the unit's own pool of 48 effect
// objects (about a third in use, linked into fx_active_list in random order, every kind 0-16 and a few others, the
// spells the unit tests, the flag bits, hit counts, targets, timers, sounds, radii, trail points, avoidance areas,
// spell effect records, instances or none), its 20 character links (some in use), the sky list, six characters (the
// living list holding some of them, positions, orientations, flags, layers, levels, char_info sizes and prop-tag bones,
// equipment with item types, character instances with the root-bone chain), eight vfx instances (nodes and emitters
// in rings, times, lengths, categories) over four effect bases (names, emitters, particle descriptors, node
// descriptors with lamp glows, flags), the spell table's effect names and durations, the grid cells and walls of the
// spawn-point test, the attached light slots, the camera and game_flags (bit 2, the network game, in a quarter).
// Each case calls one function on the C++ reference body (cpp_<name>, the unit compiled with RUST_FX) and, from the
// same start, on the Rust export (rs_fx_<name>). Compared: the return value, the whole fake world (the unit's data
// included) and the ordered log of every call into other C++ (the mocks below, which answer from a per-case hash and
// the call's order, or, for the ones the check-mode functions call, from their arguments). Exit code 0 when nothing
// differs. stdout is the unit's printf noise ("FAILED EFFECT CREATION!"); the results go to stderr.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <ctype.h>
#include <new>
#include "engine/rust/fx_rust.h"
#include "engine/objects/objects.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/combat/combat.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_lamp_glow_0x4c0a40.h"
#include "engine/rendering/unnamed_snow_0x4946a0.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/snd/snd.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "summoner/summoner.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_float(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log and the mocks' answers ----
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
enum { NCH = 6, NVI = 8, NB = 4, NSTR = 12, NCELL = 4, NEDGE = 6 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
struct alignas(16) blob { unsigned char bytes[2048]; };
struct alignas(16) vi_slot { unsigned char bytes[sizeof(vfx_instance)]; };
struct alignas(16) base_slot { unsigned char bytes[sizeof(vfx_base)]; };
struct alignas(16) world {
    char_slot chars[NCH];
    char_info infos[NCH];
    blob inst[NCH];                 // character_instance, character, mesh, skin (the root bone chain)
    blob chr[NCH], mesh[NCH], skin[NCH];
    item_info items[NCH][2];
    ItemType itypes[4];
    item_charge_effect ce[2];
    vi_slot vi[NVI];
    fx_rec98 nodes[NVI][3];
    fx_recb0 emits[NVI][2];
    base_slot bases[NB];
    unsigned char ndesc[NB][3][sizeof(vfx_node_desc)];
    unsigned char edesc[NB][3][sizeof(vfx_emitter_desc)];
    unsigned char d21c[NB][2][sizeof(vfx_desc21c)];
    spell_effect recs[4];
    spell_cast_params params;
    vector3 vecs[6];
    matrix mats[4];
    matrix out_m;
    float progress;
    char strings[NSTR][24];
    pf_grid_cell cells[NCELL];
    pf_edge *wallp[NCELL][3];
    pf_edge edges[NEDGE];
    vector2 pts[2 * NEDGE];
    int vi_stopped[NVI];
};
static world W;
static Character *ch(int i) { return (Character *)W.chars[i].bytes; }
static vfx_instance *vi(int i) { return (vfx_instance *)W.vi[i].bytes; }
static vfx_base *base(int i) { return (vfx_base *)W.bases[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCH; i++)
        if (p == ch(i))
            return i;
    if (p == &living_list)
        return 99;
    return p ? -2 : -1;
}
static int pool_index(const void *p)
{
    const char *c = (const char *)p;
    if (c >= (const char *)fx_pool && c < (const char *)(fx_pool + MAX_FX_OBJECTS))
        return (int)((c - (const char *)fx_pool) / sizeof(effect_object));
    if (p == &fx_active_list)
        return 99;
    return p ? -2 : -1;
}
static long ptr_id(const void *p)   // a pointer in the log: an offset into the world or the unit's data, else "other"
{
    if (!p)
        return -1;
    const char *c = (const char *)p;
    if (c >= (const char *)&W && c < (const char *)(&W + 1))
        return (long)(c - (const char *)&W);
    if (c >= (const char *)fx_pool && c < (const char *)(fx_pool + MAX_FX_OBJECTS))
        return 0x1000000 + (long)(c - (const char *)fx_pool);
    if (c >= (const char *)&fx_active_list && c < (const char *)(&fx_active_list + 1))
        return 0x2000000 + (long)(c - (const char *)&fx_active_list);
    if (c >= (const char *)&living_list && c < (const char *)&living_list + sizeof(Character))
        return 0x3000000 + (long)(c - (const char *)&living_list);
    if (c >= (const char *)&game_camera && c < (const char *)&game_camera + sizeof(camera))
        return 0x4000000 + (long)(c - (const char *)&game_camera);
    if (c >= (const char *)spells && c < (const char *)(spells + MAX_SPELLS))
        return 0x5000000 + (long)(c - (const char *)spells);
    if (c >= (const char *)shadow_blob_pixels && c < (const char *)shadow_blob_pixels + sizeof shadow_blob_pixels)
        return 0x6000000 + (long)(c - (const char *)shadow_blob_pixels);
    if (c == (const char *)shadow_blob_palette)
        return 0x6800000;
    if (c == (const char *)&vector3_zero || c == (const char *)&identity_matrix)
        return c == (const char *)&vector3_zero ? 0x6900000 : 0x6900001;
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
static const char *str_or_null(const char *s) { return s ? s : "(null)"; }

// ---- the mocks: every game function the unit (and the glue's shims) call; each logs and answers ----
obj::obj() {}
obj::~obj() {}
void obj::deinit() { logf("obj_deinit(%ld) ", ptr_id(this)); }
void obj::link_new(int t)
{
    // deterministic: the handle from the slot's index
    type = t;
    handle = 200 + pool_index(this);
    logf("link_new(%d,%d) ", pool_index(this), t);
}
obj *obj_from_handle(int h)
{
    if (h >= 1 && h <= NCH)
        return (pure(3, h) & 7) == 7 ? NULL : (obj *)ch(h - 1);
    if (h >= 200 && h < 200 + MAX_FX_OBJECTS)
        return fx_pool[h - 200].type ? &fx_pool[h - 200] : NULL;
    return NULL;
}
Character *living_from_handle(int h)
{
    if (h >= 1 && h <= NCH)
        return (pure(3, h) & 7) == 7 ? NULL : ch(h - 1);
    return NULL;
}
GameTimer::GameTimer() { value = -1; }
void GameTimer::SetTimeout(int ms) { logf("timer_set(%ld,%d) ", ptr_id(this), ms); value = ms + 7; }
void GameTimer::invalidate() { logf("timer_invalidate(%ld) ", ptr_id(this)); value = -1; }
bool GameTimer::elapsed() { return (pure(5, value, ptr_id(this)) & 3) == 0; }
bool GameTimer::valid() { return value != -1; }
int GameTimer::GetElapsedTime() { return (int)(pure(6, value) % 40000); }
vfx_instance *vfx_load(const char *name, int a)
{
    unsigned k = answer(10) % (NVI + 2);
    logf("vfx_load(%s,%d)=%u ", str_or_null(name), a, k);
    return k < NVI ? vi(k) : NULL;
}
void vfx_instance_free(vfx_instance *v) { logf("vfx_free(%ld) ", ptr_id(v)); }
bool vfx_instance::process(float frametime, const vector3 *pos, const matrix *orient)
{
    logf("process(%ld,%08x) ", ptr_id(this), fbits(frametime));
    logv("p", pos);
    logm("o", orient);
    time = time + frametime * 15.0f;
    return (answer(11) & 1) != 0;
}
float vfx_instance::get_time_left()
{
    unsigned a = pure(12, ptr_id(this), fbits(time));
    return (a & 3) == 0 ? 0.0f : (float)(a % 1000) * 0.01f;
}
void vfx_instance::stop() { logf("vfx_stop(%ld) ", ptr_id(this)); W.vi_stopped[((char *)this - (char *)W.vi) / sizeof(vi_slot)] = 1; }
bool vfx_instance::is_stopped() { return W.vi_stopped[((char *)this - (char *)W.vi) / sizeof(vi_slot)] != 0; }
void vfx_instance::reset_flags(bool a, bool b) { logf("reset_flags(%ld,%d,%d) ", ptr_id(this), a, b); }
const char *vfx_instance::get_node_name(int node)
{
    unsigned a = pure(13, ptr_id(this), node);
    return (a & 3) == 0 ? "Scene Root" : W.strings[a % NSTR];
}
bool vfx_instance::node_can_bind(int node) { return (pure(14, ptr_id(this), node) & 3) != 0; }
void vfx_instance::bind_node(int node, character_instance *ci, int tag)
{
    logf("bind_node(%ld,%d,%ld,%d) ", ptr_id(this), node, ptr_id(ci), tag);
}
vfx_base *effect_get_base(int id)
{
    // instances 0-5 have a base, 6-7 none (vfx instance k has id k, see random_world)
    if (id < 0 || (id & 7) >= 6)
        return NULL;
    return base(id % NB);
}
bool effect_is_cutscene_base(int id) { return (pure(15, id) & 3) == 0; }
int vfx_base::get_num_tags() { return (int)(pure(16, ptr_id(this)) % 6); }
int ca_character::find_mesh_tag(const char *name)
{
    unsigned a = pure(17, ptr_id(this), name ? (long)name[0] * 31 + (long)strlen(name) : 0);
    return (int)(a % 7) - 1;
}
int lamp_glow_add(const vector3 *pos, float radius)
{
    logf("glow_add(%ld,%08x) ", ptr_id(pos), fbits(radius));
    return (int)(answer(18) % 50);
}
void lamp_glow_load() { logf("glow_load "); }
void lamp_glow_forget() { logf("glow_forget "); }
void attached_lights_init_slots() { logf("lights_init "); }
void attached_lights_clear_slots() { logf("lights_clear "); }
void effects_release_level_memory() { logf("release_level_memory "); }
int bm_create(int format, int w, int h, void *data, void *palette, int a6)
{
    logf("bm_create(%d,%d,%d,%ld,%ld,%d) ", format, w, h, ptr_id(data), ptr_id(palette), a6);
    return (int)(answer(19) % 1000);
}
int bm_load(const char *name, int a, int b)
{
    logf("bm_load(%s,%d,%d) ", str_or_null(name), a, b);
    return (int)(answer(20) % 1000);
}
void sound_emitter_update_position(int e, const vector3 *pos, const vector3 *vel, float f)
{
    logf("snd_pos(%d,%ld,%ld,%08x) ", e, ptr_id(pos), ptr_id(vel), fbits(f));
    logv("sp", pos);
}
int sound_emitter_delete(int e, int ms) { logf("snd_delete(%d,%d) ", e, ms); return 0; }
int sound_create_emitter(int sound, int update_ms, int delay_ms)
{
    logf("snd_create(%d,%d,%d) ", sound, update_ms, delay_ms);
    return (int)(answer(21) % 30);
}
bool Character::has_status(int status) { return (pure(22, char_index(this), status) & 3) != 0; }
void Character::status_set_8(int status, int fx) { logf("status_set_8(%d,%d,%d) ", char_index(this), status, fx); }
void Character::spell_apply_hit_effects(spell_hit *h)
{
    logf("apply_hit(%d: %d,%d,%ld,%ld,%d,%ld,%08x [", char_index(this), h->spell, h->source, ptr_id(h->pos),
         ptr_id(h->orient), h->source_type, ptr_id(h->item), fbits(h->power));
    const unsigned *w = (const unsigned *)((const char *)&h->power + sizeof(float));
    for (int i = 0; i < 13; i++)
        logf("%x,", w[i]);
    logf("]) ");
}
void Character::get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item,
                                 float power, int b)
{
    logf("get_hit(%d: %d,%d,%ld,%ld,%d,%ld,%08x,%d) ", char_index(this), spell, source, ptr_id(pos), ptr_id(orient),
         source_type, ptr_id(item), fbits(power), b);
    logv("hp", pos);
}
void Character::status_effect_add(int status, int ms, int spell, float value, int source, bool permanent)
{
    logf("status_add(%d: %d,%d,%d,%08x,%d,%d) ", char_index(this), status, ms, spell, fbits(value), source, permanent);
}
void Character::status_effect_cure(int status, bool force, bool restore_fx)
{
    logf("cure(%d: %d,%d,%d) ", char_index(this), status, force, restore_fx);
}
bool Character::is_enemy(Character *c)
{
    unsigned a = pure(23, char_index(this), char_index(c));
    return (a & 3) != 0;
}
void ai_state::begin_emerge() { logf("begin_emerge(%ld) ", ptr_id(this)); }
bool living_combat::resolve_hit() { logf("resolve_hit(%ld) ", ptr_id(this)); return true; }
void character_instance::get_bone_transform(vector3 *out_pos, matrix *out_orient, int bone)
{
    logf("bone(%ld,%d) ", ptr_id(this), bone);
    out_pos->x = answer_f(24, -1, 1);
    out_pos->y = answer_f(25, 0, 2);
    out_pos->z = answer_f(26, -1, 1);
    memset(out_orient, 0, sizeof *out_orient);
}
int character_find_equipped_type(Character *c, ItemType *type)
{
    int s = (int)(answer(27) % 3) - 1;
    logf("find_equipped(%d,%ld)=%d ", char_index(c), ptr_id(type), s);
    return s;
}
void titus_rock_erupt_damage(const vector3 *pos, int source) { logf("titus_damage(%ld,%d) ", ptr_id(pos), source); logv("tp", pos); }
void snow_update(float frametime) { logf("snow(%08x) ", fbits(frametime)); }
bool avoid_area_contains_point(const vector3 *pos, int layer, int size, int area)
{
    logf("aa_contains(%ld,%d,%d,%d) ", ptr_id(pos), layer, size, area);
    return (answer(28) & 1) != 0;
}
int avoid_area_add(avoid_area_desc *d)
{
    logf("aa_add(%d,%d,%08x,%08x,%08x,%08x,%08x,%08x,%08x,%08x,%08x,%d) ", d->_unk00, d->shape, fbits(d->cx), fbits(d->cz),
         fbits(d->ax), fbits(d->az), fbits(d->bx), fbits(d->bz), fbits(d->extent_a), fbits(d->extent_b), fbits(d->_unk28),
         d->owner);
    return (int)(answer(29) % 14);
}
void avoid_area_remove(int slot) { logf("aa_remove(%d) ", slot); }
float status_effect_modifier(int status, int level)
{
    logf("modifier(%d,%d) ", status, level);
    return (float)(int)(pure(30, status, level) % 200) * 0.25f - 10.0f;
}
int spell_missile_remove(int h) { logf("missile_remove(%d) ", h); return (int)(answer(31) % 5) - 1; }
void spell_effect_free(spell_effect *e) { logf("effect_free(%ld) ", ptr_id(e)); }
float distance(const vector3 *a, const vector3 *b)
{
    float dx = a->x - b->x, dy = a->y - b->y, dz = a->z - b->z;
    return (float)sqrt((double)dx * dx + (double)dy * dy + (double)dz * dz);
}
void vector3::normalize()
{
    double l = sqrt((double)x * x + (double)y * y + (double)z * z);
    float r = (float)(1.0 / l);
    x *= r;
    y *= r;
    z *= r;
}
void vector3::normalize_safe()
{
    double l = sqrt((double)x * x + (double)y * y + (double)z * z);
    if (l == 0.0) {
        x = 1.0f;
        y = 0.0f;
        z = 0.0f;
        return;
    }
    x = (float)(x / l);
    y = (float)(y / l);
    z = (float)(z / l);
}
matrix::matrix(const matrix &m) { rvec = m.rvec; uvec = m.uvec; fvec = m.fvec; }
matrix::matrix(const vector3 &r, const vector3 &u, const vector3 &f) { rvec = r; uvec = u; fvec = f; }
matrix::matrix(float p, float b, float h)
{
    rvec = vector3(cosf(h), 0.0f, -sinf(h));
    uvec = vector3(p, 1.0f, b);
    fvec = vector3(sinf(h), 0.0f, cosf(h));
}
matrix matrix::operator*(const matrix &m) const
{
    matrix r;
    const float *a = (const float *)this, *b = (const float *)&m;
    float *o = (float *)&r;
    for (int i = 0; i < 3; i++)
        for (int j = 0; j < 3; j++)
            o[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j];
    return r;
}
void matrix::set_from_forward(const vector3 &f)
{
    fvec = f;
    rvec = vector3(f.z, 0.0f, -f.x);
    uvec = vector3(f.y * 0.5f, 1.0f - f.y, f.x * f.z);
}
float frand() { return (float)(answer(32) & 0x7fff) * (1.0f / 32768.0f); }
char *stristr(const char *str, const char *sub)
{
    size_t n = strlen(sub);
    for (const char *p = str; *p; p++) {
        size_t i = 0;
        while (i < n && p[i] && tolower((unsigned char)p[i]) == tolower((unsigned char)sub[i]))
            i++;
        if (i == n)
            return (char *)p;
    }
    return NULL;
}
int pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b)
{
    unsigned h = pure(33, layer * 7 + size, (long)fbits(a->x) ^ fbits(b->y) ^ fbits(b->x));
    int n = (int)(h % (NCELL + 1));
    for (int i = 0; i < n; i++)
        pf_grid_cell_results[i] = &W.cells[(h >> (4 + i * 2)) % NCELL];
    pf_grid_cell_count = n;
    return n;
}
bool seg2d_intersect(const vector2 *a, const vector2 *b, vector2 c, vector2 d)
{
    return (pure(34, (long)fbits(a->x) ^ fbits(b->x) ^ fbits(c.x), (long)fbits(b->y) ^ fbits(d.y) ^ fbits(c.y)) % 5) == 0;
}
void exp_log(const char *fmt, ...) { (void)fmt; }

// ---- the test's public names: the C++ bodies (in --check-glue the glue defines them) ----
#ifndef FX_CHECK_GLUE
effect_object *fx_alloc() { return cpp_fx_alloc(); }
obj *obj_from_handle_b(int h) { return cpp_obj_from_handle_b(h); }
int shadow_create_blob_bitmap() { return cpp_shadow_create_blob_bitmap(); }
void shadows_init() { cpp_shadows_init(); }
void fx_lists_init() { cpp_fx_lists_init(); }
void fx_shutdown() { cpp_fx_shutdown(); }
void fx_destroy_all() { cpp_fx_destroy_all(); }
void fx_level_enter() { cpp_fx_level_enter(); }
void fx_sky_list_clear() { cpp_fx_sky_list_clear(); }
void fx_level_leave() { cpp_fx_level_leave(); }
void fx_sky_list_clear_thunk() { cpp_fx_sky_list_clear_thunk(); }
void fx_level_restart() { cpp_fx_level_restart(); }
void fx_frame(float t, bool p) { cpp_fx_frame(t, p); }
void fx_bind_character_tags(vfx_instance *v, character_instance *ci, int tag) { cpp_fx_bind_character_tags(v, ci, tag); }
bool fx_update_instance(effect_object *f, float t) { return cpp_fx_update_instance(f, t); }
bool fx_update_missile(effect_object *f, float t) { return cpp_fx_update_missile(f, t); }
bool fx_missile_hit(effect_object *f, float t) { return cpp_fx_missile_hit(f, t); }
int fx_count_spells_1a_1d_4e() { return cpp_fx_count_spells_1a_1d_4e(); }
int fx_add_effect(const char *e, const vector3 *p, const matrix *o, bool fl) { return cpp_fx_add_effect(e, p, o, fl); }
effect_object *fx_create_instance(const char *e, int k, const vector3 *p, const matrix *o, bool fl)
{
    return cpp_fx_create_instance(e, k, p, o, fl);
}
int fx_attach_to_character(const char *e, int h, int tag, int s, bool a, bool b) { return cpp_fx_attach_to_character(e, h, tag, s, a, b); }
int fx_create_at_camera(const char *e, bool fl) { return cpp_fx_create_at_camera(e, fl); }
int fx_create_missile(int s, const vector3 *st, const matrix *o, int c, int t) { return cpp_fx_create_missile(s, st, o, c, t); }
effect_object *fx_new(int k) { return cpp_fx_new(k); }
int status_effect_update_fx(int h, int s) { return cpp_status_effect_update_fx(h, s); }
int fx_create_ground_effect(int s, int c, const vector3 *p, const matrix *o) { return cpp_fx_create_ground_effect(s, c, p, o); }
int fx_create_status_effect(int h) { return cpp_fx_create_status_effect(h); }
int fx_create_spell_area(int s, int c, const vector3 *p, spell_cast_params *pr) { return cpp_fx_create_spell_area(s, c, p, pr); }
int fx_create_spell_effect_near(int s, int c, int o, int ms) { return cpp_fx_create_spell_effect_near(s, c, o, ms); }
int fx_create_spell_effect_facing(int s, int c, int t) { return cpp_fx_create_spell_effect_facing(s, c, t); }
int titus_rock_erupt_fx(int h) { return cpp_titus_rock_erupt_fx(h); }
int character_equip_item_fx(int h, ItemType *t) { return cpp_character_equip_item_fx(h, t); }
int fx_create_spell_effect_at(int s, int c, int o, int ms, const vector3 *p, const matrix *m)
{
    return cpp_fx_create_spell_effect_at(s, c, o, ms, p, m);
}
int summon_spawn_effect(const char *e, const vector3 *p, const matrix *o, Character *c, int ms, float r, int l)
{
    return cpp_summon_spawn_effect(e, p, o, c, ms, r, l);
}
int fx_get_status_holder(int h) { return cpp_fx_get_status_holder(h); }
int status_stone_fx(int h) { return cpp_status_stone_fx(h); }
void fx_stop_status_effects(int h) { cpp_fx_stop_status_effects(h); }
void fx_stop_status_aura(int h) { cpp_fx_stop_status_aura(h); }
int fx_create_world(const char *e, bool fl) { return cpp_fx_create_world(e, fl); }
void fx_set_target(int f, int t) { cpp_fx_set_target(f, t); }
void fx_stop(int f) { cpp_fx_stop(f); }
void fx_destroy(int h) { cpp_fx_destroy(h); }
bool fx_is_finished(int f, float *p) { return cpp_fx_is_finished(f, p); }
bool fx_remove_missiles_from(int h) { return cpp_fx_remove_missiles_from(h); }
void fx_end_owned(int h, int d) { cpp_fx_end_owned(h, d); }
attached_light *level_light_get(int i) { return cpp_level_light_get(i); }
void fx_summon_hook_stub(int f, int a) { cpp_fx_summon_hook_stub(f, a); }
void fx_link_character_obj(effect_object *f, Character *c, bool h) { cpp_fx_link_character_obj(f, c, h); }
void fx_link_character(int f, Character *c, bool h) { cpp_fx_link_character(f, c, h); }
void fx_find_spawn_point(matrix *o, Character *c, float d) { cpp_fx_find_spawn_point(o, c, d); }
void fx_disable_by_effect_name(const char *n) { cpp_fx_disable_by_effect_name(n); }
void fx_pause_for_cutscene() { cpp_fx_pause_for_cutscene(); }
void fx_destroy_spell_effects() { cpp_fx_destroy_spell_effects(); }
void fx_resume_after_cutscene() { cpp_fx_resume_after_cutscene(); }
#endif

// ---- the random world ----
static const int spell_list[] = { -1, 0x0e, 0x17, 0x1a, 0x1d, 0x1e, 0x1f, 0x23, 0x24, 0x37, 0x4e, 0x66, 0x0b, 0x02 };
static int pick_spell() { return rnd_in(5) ? spell_list[rnd_in((int)(sizeof spell_list / sizeof spell_list[0]))] : rnd_in(0x67); }
static int pick_handle() { int k = rnd_in(10); return k < 6 ? 1 + rnd_in(NCH) : k < 9 ? 200 + rnd_in(MAX_FX_OBJECTS) : -1 - rnd_in(3); }
static int char_handle() { return 1 + rnd_in(NCH); }
static void rand_v(vector3 *v) { v->x = rnd_float(-20, 20); v->y = rnd_float(-2, 6); v->z = rnd_float(-20, 20); }
static void rand_m(matrix *m) { float *f = (float *)m; for (int i = 0; i < 9; i++) f[i] = rnd_in(10) ? rnd_float(-1, 1) : 0.0f; }
static const char *const effect_names[] = { "fire.vfx", "Sky-Night.vfx", "rain.vfx", "SKYDOME.VFX", "spark.vfx", "stone.vfx" };

static void random_world()
{
    memset(&W, 0, sizeof W);
    for (int i = 0; i < NSTR; i++)
        snprintf(W.strings[i], sizeof W.strings[i], i < 6 ? "%s" : "eff%02d.vfx", i < 6 ? effect_names[i] : "", i);
    for (int i = 0; i < 6; i++)
        snprintf(W.strings[i], sizeof W.strings[i], "%s", effect_names[i]);
    // spells: effect names and durations
    for (int s = 0; s < MAX_SPELLS; s++) {
        spells[s].hit_effect = W.strings[(s * 5) % NSTR];
        spells[s].misc_effect = W.strings[(s * 7 + 3) % NSTR];
        spells[s].duration = (short)rnd_in(60);
    }
    // item types
    for (int k = 0; k < 2; k++)
        W.ce[k]._unk0c = rnd_in(3) ? rnd_in(20) - 5 : 0;
    for (int k = 0; k < 4; k++) {
        W.itypes[k].kind = rnd_in(4) ? rnd_in(2) : 2;
        W.itypes[k].slot = rnd_in(2) ? 5 : rnd_in(6);
        W.itypes[k].animation = rnd_in(5) ? W.strings[rnd_in(NSTR)] : NULL;
        W.itypes[k].charge_effect = &W.ce[rnd_in(2)];
    }
    // characters
    living_list.live_next = &living_list;
    Character *prev = &living_list;
    for (int i = 0; i < NCH; i++) {
        Character *c = ch(i);
        static const int types[] = { 7, 5, 1, 4, 9 };
        c->type = types[rnd_in(5)];
        c->handle = i + 1;
        rand_v(&c->pos);
        rand_v(&c->centre_offset);
        rand_m(&c->orient);
        c->flags = rnd() & (CF_DEAD | 0x200000 | 0x3);
        if (rnd_in(3))
            c->flags &= ~CF_DEAD;
        c->level = (short)rnd_in(60);
        c->layer = rnd_in(3);
        c->info = &W.infos[i];
        W.infos[i].size = rnd_in(4);
        for (int b = 0; b < 16; b++)
            W.infos[i].prop_tag_bones[b] = (short)(rnd_in(8) - 2);
        c->prop_tag = rnd_in(2) ? 0 : rnd_in(4);
        for (int s = 0; s < 2; s++) {
            W.items[i][s].type = &W.itypes[rnd_in(4)];
            c->equipment[s] = rnd_in(4) ? &W.items[i][s] : NULL;
        }
        character_instance *inst = (character_instance *)W.inst[i].bytes;
        c->instance = inst;
        inst->character = (decltype(inst->character))W.chr[i].bytes;
        inst->character->mesh = (decltype(inst->character->mesh))W.mesh[i].bytes;
        inst->character->mesh->skin = (decltype(inst->character->mesh->skin))W.skin[i].bytes;
        inst->character->mesh->skin->root_bone = rnd_in(30);
        inst->_unkb4 = (ubyte)rnd();
        if (rnd_in(5)) {
            prev->live_next = c;
            prev = c;
        }
    }
    prev->live_next = &living_list;
    // vfx bases: base k serves instances k and k + 4 (instances 6 and 7 have none)
    for (int k = 0; k < NB; k++) {
        vfx_base *b = base(k);
        b->name = W.strings[rnd_in(NSTR)];
        b->num_emitters = (short)rnd_in(4);
        b->emitters = (vfx_emitter_desc *)W.edesc[k];
        for (int e = 0; e < 3; e++) {
            vfx_emitter_desc *d = (vfx_emitter_desc *)W.edesc[k][e];
            d->frames = rnd_in(6) ? rnd_in(20000) : -rnd_in(100);
            d->rate = rnd_in(4) ? rnd_float(-1.5f, 3.0f) : 0.0f;
        }
        b->num_desc21c = (short)rnd_in(3);
        b->descs21c = (vfx_desc21c *)W.d21c[k];
        for (int e = 0; e < 2; e++) {
            vfx_desc21c *d = (vfx_desc21c *)W.d21c[k][e];
            d->time_a = rnd_float(-1, 6);
            d->time_b = rnd_float(-1, 3);
        }
        b->flags = (short)(rnd() & 7);
        b->node_descs = (vfx_node_desc *)W.ndesc[k];   // never NULL: node i > 0 of a NULL table reads near address 0 in both languages
        for (int e = 0; e < 3; e++) {
            vfx_node_desc *d = (vfx_node_desc *)W.ndesc[k][e];
            d->flags = (int)(rnd() & 0xc1);
            d->glow_radius = rnd_float(0, 4);
        }
        b->_unk40 = rnd_in(4) ? (vfx_material_link *)W.strings[0] : NULL;
        b->num_frames = (short)(rnd_in(10) ? 1 + rnd_in(90) : 0);
    }
    for (int k = 0; k < NVI; k++) {
        vfx_instance *v = vi(k);
        v->id_bits = ((unsigned)k << 9) | (rnd() & 0x1ff);
        v->category = rnd_in(3);
        v->time = rnd_float(0, 60);
        v->length = rnd_float(0, 3);
        int nn = rnd_in(4);
        v->nodes = nn ? &W.nodes[k][0] : NULL;
        for (int j = 0; j < 3; j++) {
            W.nodes[k][j].next = j + 1 < nn ? &W.nodes[k][j + 1] : (rnd_in(2) ? &W.nodes[k][0] : NULL);
            W.nodes[k][j].glow = -1;
        }
        int ne = rnd_in(3);
        v->emitters = ne ? &W.emits[k][0] : NULL;
        for (int j = 0; j < 2; j++) {
            W.emits[k][j].next = j + 1 < ne ? &W.emits[k][j + 1] : (rnd_in(2) ? &W.emits[k][0] : NULL);
            W.emits[k][j].num_live = (ushort)(rnd_in(3) ? 0 : rnd_in(4));
        }
        W.vi_stopped[k] = rnd_in(2);
    }
    for (int k = 0; k < 4; k++)
        for (int j = 0; j < 13; j++)
            ((int *)&W.recs[k])[j] = rnd_in(3) ? 1 + rnd_in(NCH + 1) : (int)rnd();
    for (int j = 0; j < 6; j++)
        W.params.target[j] = rnd_in(3) ? 1 + rnd_in(NCH) : -1;
    for (int j = 0; j < 6; j++)
        rand_v(&W.vecs[j]);
    for (int j = 0; j < 4; j++)
        rand_m(&W.mats[j]);
    rand_m(&W.out_m);
    W.progress = rnd_float(-1, 2);
    // grid cells and walls
    for (int j = 0; j < 2 * NEDGE; j++)
        W.pts[j] = vector2(rnd_float(-20, 20), rnd_float(-20, 20));
    for (int j = 0; j < NEDGE; j++) {
        W.edges[j].a = &W.pts[2 * j];
        W.edges[j].b = &W.pts[2 * j + 1];
    }
    for (int j = 0; j < NCELL; j++) {
        W.cells[j].num_walls = (ushort)rnd_in(4);
        W.cells[j].walls = W.wallp[j];
        for (int k = 0; k < 3; k++)
            W.wallp[j][k] = &W.edges[rnd_in(NEDGE)];
    }
    memset(pf_grid_cell_results, 0, sizeof pf_grid_cell_results);
    pf_grid_cell_count = rnd_in(5);
    // attached light slots
    for (int j = 0; j < 8; j++)
        attached_light_slots[j].type = (char)(rnd_in(3) ? -1 : rnd_in(5));
    // the camera
    rand_v(&camera_view_pos);
    rand_m((matrix *)&camera_view_orient);
    game_flags = rnd_in(4) ? (int)(rnd() & ~2u) : (int)(rnd() | 2u);
    vfx_last_mesh_instance = &W.nodes[0][0];
    vfx_active_instance = &W;
    cpp_fx_lists_init();
    // the effect pool: the unit's own records (their constructors ran at start: vtables, timers)
    fx_active_list.fx_next = &fx_active_list;
    fx_active_list.fx_prev = &fx_active_list;
    fx_count = 0;
    int order[MAX_FX_OBJECTS];
    int used = 0;
    for (int i = 0; i < MAX_FX_OBJECTS; i++) {
        effect_object *f = &fx_pool[i];
        bool in_use = rnd_in(3) == 0 || (i == 47 && used == 0);
        f->type = in_use ? 2 : (rnd_in(8) ? 0 : 0);
        f->handle = 200 + i;
        rand_v(&f->pos);
        rand_v(&f->centre_offset);
        rand_m(&f->orient);
        f->obj_flags = rnd() & (rnd_in(3) ? 0x1 : 0x45);
        int k = rnd_in(20);
        f->kind = k <= 16 ? k : rnd_in(3) ? rnd_in(17) : 17 + rnd_in(3);
        f->spell = pick_spell();
        f->source = pick_handle();
        f->caster = rnd_in(6) ? char_handle() : pick_handle();
        f->owner = rnd_in(6) ? char_handle() : pick_handle();
        f->trail_bitmap = rnd_in(100);
        f->bits = rnd() & (rnd_in(2) ? 0xfff003bfu : 0xffffffffu);
        f->hit_count = rnd_in(7);
        f->target = rnd_in(3) ? 0 : (int)(intptr_t)&W.itypes[rnd_in(4)];
        for (int j = 0; j < 6; j++)
            f->hit_handles[j] = rnd_in(4) ? char_handle() : -1;
        f->timer.value = rnd_in(5) ? (int)(rnd() % 50000) : -1;
        f->sound = rnd_in(2) ? -1 : rnd_in(30);
        f->radius = rnd_in(4) ? rnd_float(0, 5.1f) : 5.003f - (float)rnd_in(3) * 1e-6f;
        rand_v(&f->start);
        rand_v(&f->aim);
        if (rnd_in(4) == 0)
            f->start = f->aim;
        f->avoid_area = rnd_in(2) ? -1 : rnd_in(14);
        f->spell_effect = rnd_in(4) ? &W.recs[rnd_in(4)] : NULL;
        f->instance = rnd_in(4) ? vi(rnd_in(NVI)) : NULL;
        // the kinds that read their instance without a test get one (a crash in both languages otherwise); 5 / 6
        // (fx_is_finished reads its base) one with a base; 9 and 16 own a character (the link and equipment reads)
        if (!f->instance && (f->kind == 1 || f->kind == 2 || f->kind == 10 || f->kind == 5 || f->kind == 6
                             || f->kind == 12 || f->kind == 15 || (f->kind == 4 && !(f->fx_flags & 8))))
            f->instance = vi(rnd_in(NVI));
        if (f->kind == 5 || f->kind == 6)
            f->instance = vi(rnd_in(6));
        if (f->kind == 9 || f->kind == 16)
            f->owner = char_handle();
        if ((f->kind == 12 || f->kind == 14 || (f->kind == 4 && !(f->fx_flags & 8))) && !f->spell_effect)
            f->spell_effect = &W.recs[rnd_in(4)];
        if (in_use)
            order[used++] = i;
    }
    for (int i = used - 1; i > 0; i--) {
        int j = rnd_in(i + 1);
        int t = order[i];
        order[i] = order[j];
        order[j] = t;
    }
    for (int i = 0; i < used; i++) {
        effect_object *f = &fx_pool[order[i]];
        f->fx_prev = fx_active_list.fx_prev;
        f->fx_next = &fx_active_list;
        fx_active_list.fx_prev->fx_next = f;
        fx_active_list.fx_prev = f;
        fx_count++;
    }
    // the character links: the free list (fx_lists_init, run before the pool is linked: it empties the active list),
    // some in use
    int nl = rnd_in(MAX_FX_CHAR_LINKS + 1);
    for (int i = 0; i < nl; i++) {
        fx_char_link *l = fx_char_link_free.next;
        if (l == &fx_char_link_free)
            break;
        l->prev->next = l->next;
        l->next->prev = l->prev;
        l->fx = used ? &fx_pool[order[rnd_in(used)]] : NULL;
        l->character = rnd_in(5) ? ch(rnd_in(NCH)) : NULL;
        l->_unk0c = (int)rnd();
        l->prev = fx_char_link_used.prev;
        l->next = &fx_char_link_used;
        fx_char_link_used.prev->next = l;
        fx_char_link_used.prev = l;
    }
    fx_num_sky = rnd_in(12) ? rnd_in(5) : 5;
    for (int i = 0; i < MAX_FX_SKY; i++)
        fx_sky_list[i] = rnd_in(2) ? &fx_pool[rnd_in(MAX_FX_OBJECTS)] : NULL;
    shadow_bm = rnd_in(100);
}

// ---- a world image: everything either side may write ----
struct image {
    world w;
    unsigned char pool[sizeof fx_pool];
    unsigned char head[sizeof(effect_object)];
    unsigned char links[sizeof fx_char_link_nodes];
    fx_char_link lfree, lused;
    effect_object *sky[MAX_FX_SKY];
    int num_sky, count, sbm;
    int blob_bms[NUM_SHADOW_BLOBS];
    unsigned char ll[sizeof(Character)];
    unsigned char cam[sizeof(camera)];
    pf_grid_cell *cells[100];
    int cell_count, gf;
    void *lmi, *vai;
    unsigned char lights[8 * sizeof(attached_light)];
};
static bool with_pixels;
static unsigned char pixels_a[sizeof shadow_blob_pixels], pixels_b[sizeof shadow_blob_pixels], pixels_s[sizeof shadow_blob_pixels];
static unsigned char palette_a[sizeof shadow_blob_palette], palette_b[sizeof shadow_blob_palette], palette_s[sizeof shadow_blob_palette];
static void take(image *s)
{
    memcpy(&s->w, &W, sizeof W);
    memcpy(s->pool, fx_pool, sizeof fx_pool);
    memcpy(s->head, &fx_active_list, sizeof s->head);
    memcpy(s->links, fx_char_link_nodes, sizeof s->links);
    s->lfree = fx_char_link_free;
    s->lused = fx_char_link_used;
    memcpy(s->sky, fx_sky_list, sizeof s->sky);
    s->num_sky = fx_num_sky;
    s->count = fx_count;
    s->sbm = shadow_bm;
    memcpy(s->blob_bms, shadow_blob_bms, sizeof s->blob_bms);
    memcpy(s->ll, &living_list, sizeof s->ll);
    memcpy(s->cam, &game_camera, sizeof s->cam);
    memcpy(s->cells, pf_grid_cell_results, sizeof s->cells);
    s->cell_count = pf_grid_cell_count;
    s->gf = game_flags;
    s->lmi = vfx_last_mesh_instance;
    s->vai = vfx_active_instance;
    memcpy(s->lights, attached_light_slots, sizeof s->lights);
}
static void put(const image *s)
{
    memcpy(&W, &s->w, sizeof W);
    memcpy(fx_pool, s->pool, sizeof fx_pool);
    memcpy(&fx_active_list, s->head, sizeof s->head);
    memcpy(fx_char_link_nodes, s->links, sizeof s->links);
    fx_char_link_free = s->lfree;
    fx_char_link_used = s->lused;
    memcpy(fx_sky_list, s->sky, sizeof s->sky);
    fx_num_sky = s->num_sky;
    fx_count = s->count;
    shadow_bm = s->sbm;
    memcpy(shadow_blob_bms, s->blob_bms, sizeof s->blob_bms);
    memcpy(&living_list, s->ll, sizeof s->ll);
    memcpy(&game_camera, s->cam, sizeof s->cam);
    memcpy(pf_grid_cell_results, s->cells, sizeof s->cells);
    pf_grid_cell_count = s->cell_count;
    game_flags = s->gf;
    vfx_last_mesh_instance = (fx_rec98 *)s->lmi;
    vfx_active_instance = s->vai;
    memcpy(attached_light_slots, s->lights, sizeof s->lights);
}
static bool same(const image *a, const image *b, const char **what)
{
    static char buf[96];
#define CMP(field, name)                                                                                               \
    if (memcmp(&a->field, &b->field, sizeof a->field)) {                                                               \
        const unsigned char *x = (const unsigned char *)&a->field, *y = (const unsigned char *)&b->field;              \
        size_t i = 0;                                                                                                  \
        while (x[i] == y[i])                                                                                           \
            i++;                                                                                                       \
        snprintf(buf, sizeof buf, "%s at +0x%zx", name, i);                                                            \
        *what = buf;                                                                                                   \
        return false;                                                                                                  \
    }
    CMP(w, "world");
    CMP(pool, "fx_pool");
    CMP(head, "fx_active_list");
    CMP(links, "fx_char_link_nodes");
    CMP(lfree, "fx_char_link_free");
    CMP(lused, "fx_char_link_used");
    CMP(sky, "fx_sky_list");
    CMP(num_sky, "fx_num_sky");
    CMP(count, "fx_count");
    CMP(sbm, "shadow_bm");
    CMP(blob_bms, "shadow_blob_bms");
    CMP(ll, "living_list");
    CMP(cam, "game_camera");
    CMP(cells, "pf_grid_cell_results");
    CMP(cell_count, "pf_grid_cell_count");
    CMP(gf, "game_flags");
    CMP(lmi, "vfx_last_mesh_instance");
    CMP(vai, "vfx_active_instance");
    CMP(lights, "attached_light_slots");
#undef CMP
    return true;
}

static const char *const fn_names[RS_FX_FUNCS] = {
    "fx_alloc", "obj_from_handle_b", "shadow_create_blob_bitmap", "shadows_init", "fx_lists_init", "fx_shutdown",
    "fx_destroy_all", "fx_level_enter", "fx_sky_list_clear", "fx_level_leave", "fx_sky_list_clear_thunk",
    "fx_level_restart", "fx_frame", "fx_bind_character_tags", "fx_update_instance", "fx_update_missile",
    "fx_missile_hit", "fx_count_spells_1a_1d_4e", "fx_add_effect", "fx_create_instance", "fx_attach_to_character",
    "fx_create_at_camera", "fx_create_missile", "fx_new", "status_effect_update_fx", "fx_create_ground_effect",
    "fx_create_status_effect", "fx_create_spell_area", "fx_create_spell_effect_near", "fx_create_spell_effect_facing",
    "titus_rock_erupt_fx", "character_equip_item_fx", "fx_create_spell_effect_at", "summon_spawn_effect",
    "fx_get_status_holder", "status_stone_fx", "fx_stop_status_effects", "fx_stop_status_aura", "fx_create_world",
    "fx_set_target", "fx_stop", "fx_destroy", "fx_is_finished", "fx_remove_missiles_from", "fx_end_owned",
    "level_light_get", "fx_summon_hook_stub", "fx_link_character_obj", "fx_link_character", "fx_find_spawn_point",
    "fx_disable_by_effect_name", "fx_pause_for_cutscene", "fx_destroy_spell_effects", "fx_resume_after_cutscene",
};

// One case's arguments, drawn before either side runs.
struct args {
    int spell, kind, h, h2, h3, tag, src, ms, layer, status, i;
    bool a, b, flag;
    float ft, radius, dist;
    const char *name;
    vector3 *pos;
    matrix *orient;
    effect_object *f;
    Character *c;
    ItemType *item;
    spell_cast_params *params;
    vfx_instance *v;
    character_instance *ci;
    float *progress;
};

#ifdef FX_CHECK_GLUE
unsigned long long rust_fx_differences();
#define RS(name) name
#else
#define RS(name) rs_fx_##name
#endif
static long long fres(float f) { return (long long)fbits(f); }

#define SIDE(name, ...) (rust ? RS(name)(__VA_ARGS__) : cpp_##name(__VA_ARGS__))
static long long call(int f, bool rust, const args &x)
{
    switch (f) {
    case 0: return ptr_id(SIDE(fx_alloc));
    case 1: return ptr_id(SIDE(obj_from_handle_b, x.h));
    case 2: return SIDE(shadow_create_blob_bitmap);
    case 3: SIDE(shadows_init); return 0;
    case 4: SIDE(fx_lists_init); return 0;
    case 5: SIDE(fx_shutdown); return 0;
    case 6: SIDE(fx_destroy_all); return 0;
    case 7: SIDE(fx_level_enter); return 0;
    case 8: SIDE(fx_sky_list_clear); return 0;
    case 9: SIDE(fx_level_leave); return 0;
    case 10: SIDE(fx_sky_list_clear_thunk); return 0;
    case 11: SIDE(fx_level_restart); return 0;
    case 12: SIDE(fx_frame, x.ft, x.flag); return 0;
    case 13: SIDE(fx_bind_character_tags, x.v, x.ci, x.tag); return 0;
    case 14: return SIDE(fx_update_instance, x.f, x.ft);
    case 15: return SIDE(fx_update_missile, x.f, x.ft);
    case 16: return SIDE(fx_missile_hit, x.f, x.ft);
    case 17: return SIDE(fx_count_spells_1a_1d_4e);
    case 18: return SIDE(fx_add_effect, x.name, x.pos, x.orient, x.flag);
    case 19: return ptr_id(SIDE(fx_create_instance, x.name, x.kind, x.pos, x.orient, x.flag));
    case 20: return SIDE(fx_attach_to_character, x.name, x.h, x.tag, x.src, x.a, x.b);
    case 21: return SIDE(fx_create_at_camera, x.name, x.flag);
    case 22: return SIDE(fx_create_missile, x.spell, x.pos, x.orient, x.h, x.h2);
    case 23: return ptr_id(SIDE(fx_new, x.kind));
    case 24: return SIDE(status_effect_update_fx, x.h, x.status);
    case 25: return SIDE(fx_create_ground_effect, x.spell, x.h, x.pos, x.orient);
    case 26: return SIDE(fx_create_status_effect, x.h);
    case 27: return SIDE(fx_create_spell_area, x.spell, x.h, x.pos, x.params);
    case 28: return SIDE(fx_create_spell_effect_near, x.spell, x.h, x.h2, x.ms);
    case 29: return SIDE(fx_create_spell_effect_facing, x.spell, x.h, x.h2);
    case 30: return SIDE(titus_rock_erupt_fx, x.h);
    case 31: return SIDE(character_equip_item_fx, x.h, x.item);
    case 32: return SIDE(fx_create_spell_effect_at, x.spell, x.h, x.h2, x.ms, x.pos, x.orient);
    case 33: return SIDE(summon_spawn_effect, x.name, x.pos, x.orient, x.c, x.ms, x.radius, x.layer);
    case 34: return SIDE(fx_get_status_holder, x.h);
    case 35: return SIDE(status_stone_fx, x.h);
    case 36: SIDE(fx_stop_status_effects, x.h); return 0;
    case 37: SIDE(fx_stop_status_aura, x.h); return 0;
    case 38: return SIDE(fx_create_world, x.name, x.flag);
    case 39: SIDE(fx_set_target, x.h, x.h2); return 0;
    case 40: SIDE(fx_stop, x.h); return 0;
    case 41: SIDE(fx_destroy, x.h); return 0;
    case 42: return SIDE(fx_is_finished, x.h, x.progress);
    case 43: return SIDE(fx_remove_missiles_from, x.h);
    case 44: SIDE(fx_end_owned, x.h, x.i); return 0;
    case 45: return ptr_id(SIDE(level_light_get, x.i));
    case 46: SIDE(fx_summon_hook_stub, x.h, x.i); return 0;
    case 47: SIDE(fx_link_character_obj, x.f, x.c, x.flag); return 0;
    case 48: SIDE(fx_link_character, x.h, x.c, x.flag); return 0;
    case 49: SIDE(fx_find_spawn_point, &W.out_m, x.c, x.dist); return 0;
    case 50: SIDE(fx_disable_by_effect_name, x.name); return 0;
    case 51: SIDE(fx_pause_for_cutscene); return 0;
    case 52: SIDE(fx_destroy_spell_effects); return 0;
    case 53: SIDE(fx_resume_after_cutscene); return 0;
    }
    return 0;
}

static image start, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

// A pool handle of an object in use, if any.
static int used_handle()
{
    for (int tries = 0; tries < 64; tries++) {
        int i = rnd_in(MAX_FX_OBJECTS);
        if (fx_pool[i].type)
            return 200 + i;
    }
    return 247;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    freopen("NUL", "w", stdout);   // the unit's printf noise
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long runs[RS_FX_FUNCS] = { 0 }, diffs[RS_FX_FUNCS] = { 0 }, total = 0;
    long kinds[20] = { 0 }, net_frames = 0;
    const bool trace = getenv("FX_DIFFTEST_TRACE") != NULL;   // names each case on stderr before it runs (a crash)
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = rnd_in(RS_FX_FUNCS + 12);
        if (f >= RS_FX_FUNCS)
            f = f % 3 == 0 ? 12 : f % 3 == 1 ? 15 : 16;   // fx_frame and the missiles get more cases
        if (f == 2 || f == 3)
            if (rnd_in(20))   // the blob bitmaps: 64 KB of pixels per case, so fewer cases
                f = 12;
        with_pixels = f == 2 || f == 3;
        args x;
        memset(&x, 0, sizeof x);
        x.spell = pick_spell();
        if (x.spell < 0)
            x.spell = 0x37;
        x.kind = rnd_in(18);
        x.h = rnd_in(4) ? char_handle() : pick_handle();
        x.h2 = rnd_in(4) ? char_handle() : pick_handle();
        x.tag = rnd_in(2) ? -1 : rnd_in(6);
        x.src = pick_handle();
        x.ms = rnd_in(5000);
        x.layer = rnd_in(3);
        x.status = rnd_in(18);
        x.i = rnd_in(8);
        x.a = rnd_in(2);
        x.b = rnd_in(2);
        x.flag = rnd_in(2);
        x.ft = rnd_in(10) ? rnd_float(0.0f, 0.1f) : rnd_float(0.0f, 2.0f);
        x.radius = rnd_in(3) ? 0.0f : rnd_float(0.1f, 4.0f);
        x.dist = rnd_float(1.0f, 6.0f);
        x.name = W.strings[rnd_in(NSTR)];
        x.pos = rnd_in(6) ? &W.vecs[rnd_in(6)] : NULL;
        x.orient = rnd_in(6) ? &W.mats[rnd_in(4)] : NULL;
        x.f = &fx_pool[rnd_in(MAX_FX_OBJECTS)];
        x.c = ch(rnd_in(NCH));
        x.item = rnd_in(6) ? &W.itypes[rnd_in(4)] : NULL;
        x.params = rnd_in(3) ? &W.params : NULL;
        x.v = vi(rnd_in(NVI));
        x.ci = (character_instance *)W.inst[rnd_in(NCH)].bytes;
        x.progress = rnd_in(5) ? &W.progress : NULL;
        // the arguments a function reads without a test (a crash in both languages otherwise)
        if (f == 15 || f == 16 || f == 14) {
            x.f = &fx_pool[used_handle() - 200];
            if (f == 16 && !(x.f->fx_flags & 8) && !x.f->instance)
                x.f->instance = vi(rnd_in(NVI));
            if (f == 15 && !(x.f->fx_flags & 8) && !x.f->instance)
                x.f->instance = vi(rnd_in(NVI));
            if (f == 16 && !(x.f->fx_flags & 8)) {
                x.f->owner = char_handle();
                while (!living_from_handle(x.f->owner))
                    x.f->owner = char_handle();
            }
        }
        if (f == 22 || f == 25 || f == 27 || f == 33) {   // a start, a position and an orientation that exist
            if (!x.pos)
                x.pos = &W.vecs[0];
            if (!x.orient && f == 33)
                x.orient = &W.mats[0];
        }
        if (f == 27 && !living_from_handle(x.h) && !((game_flags & 2) && x.params))
            x.h = 1;   // the enemy search reads the caster
        while (f == 27 && !living_from_handle(x.h) && !((game_flags & 2) && x.params))
            x.h = char_handle();
        if (f == 41 || f == 40 || f == 42 || f == 46)   // pool objects (a character has no vtable here)
            x.h = rnd_in(6) ? used_handle() : -1;
        if (f == 42) {   // fx_is_finished reads the instance and its base
            effect_object *o = (effect_object *)obj_from_handle(x.h);
            if (o)
                o->instance = vi(rnd_in(6));
        }
        if (f == 39)
            x.h = rnd_in(4) ? used_handle() : pick_handle();
        if (f == 1 || f == 48 || f == 43 || f == 44 || f == 34 || f == 35 || f == 36 || f == 37)
            x.h = rnd_in(2) ? pick_handle() : x.h;
        if (f == 47)
            x.f = &fx_pool[used_handle() - 200];
        if (f == 12)
            x.flag = rnd_in(8) == 0;   // paused
        case_seed = ((uint64_t)rnd() << 32) | rnd();
        unsigned rand_seed = rnd();
        log_len = 0;
        call_log[0] = 0;
        if (trace)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
        if (f == 12) {
            for (effect_object *o = fx_active_list.fx_next; o != &fx_active_list; o = o->fx_next)
                kinds[o->kind >= 0 && o->kind < 20 ? o->kind : 19]++;
            if (game_flags & 2)
                net_frames++;
        }
        take(&start);
        if (with_pixels) {
            memcpy(pixels_s, shadow_blob_pixels, sizeof pixels_s);
            memcpy(palette_s, shadow_blob_palette, sizeof palette_s);
        }

        mock_n = 0;
        srand(rand_seed);
        long long r_cpp = call(f, false, x);
        if (trace)
            fprintf(stderr, "  (C++ done)\n");
        take(&after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);
        if (with_pixels) {
            memcpy(pixels_a, shadow_blob_pixels, sizeof pixels_a);
            memcpy(palette_a, shadow_blob_palette, sizeof palette_a);
            memcpy(shadow_blob_pixels, pixels_s, sizeof pixels_s);
            memcpy(shadow_blob_palette, palette_s, sizeof palette_s);
        }

        put(&start);
        log_len = 0;
        call_log[0] = 0;
        mock_n = 0;
        srand(rand_seed);
        long long r_rs = call(f, true, x);
        if (trace)
            fprintf(stderr, "  (Rust done)\n");
        take(&after_rs);
        if (with_pixels) {
            memcpy(pixels_b, shadow_blob_pixels, sizeof pixels_b);
            memcpy(palette_b, shadow_blob_palette, sizeof palette_b);
        }

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
        else if (with_pixels && (memcmp(pixels_a, pixels_b, sizeof pixels_a) || memcmp(palette_a, palette_b, sizeof palette_a)))
            what = "blob pixels";
#ifndef FX_CHECK_GLUE
        else if (strcmp(log_cpp, call_log))
#else
        else if (false)
#endif
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                fprintf(stderr, "case %ld: %s differs: %s (cpp %lld rs %lld)\n", n, fn_names[f], what, r_cpp, r_rs);
                if (!strcmp(what, "call log")) {
                    size_t k = 0;
                    while (log_cpp[k] && log_cpp[k] == call_log[k])
                        k++;
                    size_t s = k > 200 ? k - 200 : 0;
                    fprintf(stderr, "  C++:  ...%.500s\n  Rust: ...%.500s\n", log_cpp + s, call_log + s);
                }
            }
        }
        put(&start);
        if (with_pixels) {
            memcpy(shadow_blob_pixels, pixels_s, sizeof pixels_s);
            memcpy(shadow_blob_palette, palette_s, sizeof palette_s);
        }
    }
    fprintf(stderr, "fx difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
#ifdef FX_CHECK_GLUE
    unsigned long long glue_diffs = rust_fx_differences();
    fprintf(stderr, "check-glue mode: the glue's check wrappers counted %llu differences\n", glue_diffs);
    if (glue_diffs)
        total++;
#endif
    for (int f = 0; f < RS_FX_FUNCS; f++)
        fprintf(stderr, "  %-40s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    fprintf(stderr, "fx_frame's objects by kind (0-18, 19 other):");
    for (int k = 0; k < 20; k++)
        fprintf(stderr, " %ld", kinds[k]);
    fprintf(stderr, "; frames with game_flags bit 2 (the network branches): %ld\n", net_frames);
    return total ? 1 : 0;
}
