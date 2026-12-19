// The differential test of the Rust port's char_motion module (2026-12-19, round 11: src/rust/notes/char_motion.md;
// tools/rust-char_motion-difftest.mjs builds and runs it). Not original code, no game files.
//
// Each case is a random small world (six characters around one another on the living list, with their char_infos,
// animation instances, moves, weapons; level objects with faces and layers; layer lists; navpoints; move fades) and
// one call of one of the 60 functions, made on the C++ body (cpp_<name>, the unit compiled with RUST_CHAR_MOTION) and,
// from the same start, on the Rust export. Compared: the result, every byte of the world and of the globals, the rand
// state, and the ordered log of the calls into other code with their arguments.
//
// Every game function the module calls is a mock below. A mock's answer is a hash of the case, its name and its
// arguments, so the same question always has the same answer (as the game's getters), on either side and in the check
// wrappers, which run both. The answers favour the values the code compares with: 0.0001, 0.01, 0.1, 1 and their
// neighbours by one unit in the last place.
//
// With CM_CHECK_GLUE the glue's --rust-check wrappers are linked under the public names and called instead of the Rust
// side: each must leave the C++ result and world, and count no difference (the call log is not compared then).
#include "engine/rust/char_motion_rust.h"
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/effects/fx.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/boss_ai.h"
#include "engine/gamesound/gamesound.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/frametime.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "experimental/experimental.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

extern "C" int cm_mutant;
int cm_mutant = -1;                     // the planted change of the C++ copy that is on (--mutant N)
unsigned long long rust_char_motion_differences();

// ---- numbers ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)(rng_state >> 8); }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static float bitsf(unsigned u) { float f; memcpy(&f, &u, 4); return f; }
static float ulps(float f, int n) { return bitsf(fbits(f) + n); }
// A float made from 64 random bits: a threshold or its neighbour, a small number, or anything in -10..10.
static float float_of(uint64_t h)
{
    static const float at[] = { 0.0f, 1.0f, 0.0001f, 0.01f, 0.1f, 0.5f, 0.001f, 0.0005f, 2.0f, -1.0f, 0.25f, 0.05f, 0.3f };
    const int kind = (int)(h & 7);
    const uint32_t r = (uint32_t)(h >> 16);
    if (kind == 0)
        return at[(h >> 3) % 13];
    if (kind == 1)
        return ulps(at[1 + (h >> 3) % 12], (int)((h >> 8) % 5) - 2);
    const float u = (float)(r & 0xffffff) / 16777216.0f;
    if (kind == 2)
        return u * 0.001f;
    if (kind <= 5)
        return u * 2.0f - 1.0f;
    return u * 20.0f - 10.0f;
}
static float unit_of(uint64_t h) { return (float)((h >> 20) & 0xffffff) / 16777216.0f; }
static uint64_t mix64(uint64_t h) { h ^= h >> 33; h *= 0xff51afd7ed558ccdull; h ^= h >> 33; h *= 0xc4ceb9fe1a85ec53ull; return h ^ (h >> 33); }
// A vector: free, or of a length right at 0.01, 0.1 or sqrt(0.1) (the module's three length tests).
static vector3 vec_of(uint64_t h)
{
    vector3 v(float_of(mix64(h + 1)), float_of(mix64(h + 2)), float_of(mix64(h + 3)));
    const int kind = (int)(h % 8);
    if (kind == 0)
        return vector3(0.0f, 0.0f, 0.0f);
    if (kind <= 3) {
        static const float len[] = { 0.01f, 0.1f, 0.31622776f };
        const double l = sqrt((double)v.x * v.x + (double)v.y * v.y + (double)v.z * v.z);
        if (l > 1e-6) {
            const double s = len[kind - 1] / l * (1.0 + ((double)(h >> 40 & 15) - 8.0) * 2e-8);
            v = vector3((float)(v.x * s), (float)(v.y * s), (float)(v.z * s));
        }
    }
    return v;
}
static float rf() { uint64_t h = rnd(); return float_of(h << 32 | rnd()); }
static float ru() { return (float)(rnd() & 0xffffff) / 16777216.0f; }
static vector3 rv(float r) { return vector3((ru() * 2 - 1) * r, (ru() * 2 - 1) * r, (ru() * 2 - 1) * r); }

// ---- the world (below 2 GB: the moves and the faces are addressed with 32 bits) ----
enum { NCHAR = 6, NINFO = 4, NMOVE = 12, NLOBJ = 7, NFACE = 8, NLIST = 3, NNAV = 4, NITEM = 3 };
template <class T> struct alignas(16) raw { unsigned char b[sizeof(T)]; T *p() { return (T *)b; } };
struct world {
    raw<Character> ch[NCHAR];
    raw<char_info> info[NINFO];
    raw<character_instance> inst[NCHAR];
    int times[NCHAR][CI_MAX_ANIMS];
    float weights[NCHAR][CI_MAX_ANIMS];
    raw<ca_character> ca;
    raw<move_info> mv[NMOVE];
    raw<lobj> lobj_before;              // index -1
    raw<lobj> lo[NLOBJ];
    raw<s3d_geometry> geo[NLOBJ];
    s3d_face faces[NLOBJ][NFACE];
    raw<s3d_vis_set> lists[NLIST];
    int list_index[NLIST][NLOBJ];
    raw<navpoint> nav[NNAV];
    raw<ItemType> itype[NITEM];
    raw<item_info> item[NITEM];
    raw<effect_object> fx;
    vector3 arg_v, arg_n;               // the by-pointer arguments
    float arg_f, arg_f2;
    short arg_s, arg_s2;
    loco_blend_set arg_mix;
    char names[4][16];
    // the globals of the game a call can write
    move_fade fades[MAX_MOVE_FADES];
    int serial;
};
static world *W;
static world start, after_cpp;
static Character *ch(int i) { return W->ch[i].p(); }
static void globals_out() { memcpy(W->fades, move_fades, sizeof move_fades); W->serial = move_play_serial; }
static void globals_in() { memcpy(move_fades, W->fades, sizeof move_fades); move_play_serial = W->serial; }

// ---- the call log and the mocks' answers ----
static char call_log[1 << 18];
static size_t log_len;
static uint64_t case_seed;
static void logs(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}
// One mocked call: logs its name and arguments, and answers from their hash.
struct A {
    uint64_t h;
    A(const char *name) { h = case_seed; for (const char *s = name; *s; s++) h = h * 1099511628211ull + (unsigned char)*s; logs("\n%s", name); }
    void in(uint64_t x) { h = mix64(h ^ (x + 0x9e3779b97f4a7c15ull)); }
    A &i(long long x) { in((uint64_t)x); logs(" %lld", x); return *this; }
    A &f(float x) { in(x != x ? 0x7fc00000u : fbits(x)); if (x != x) logs(" nan"); else logs(" %08x", fbits(x)); return *this; }
    A &v(const vector3 &x) { return f(x.x).f(x.y).f(x.z); }
    A &m(const matrix &x) { return v(x.rvec).v(x.uvec).v(x.fvec); }
    A &s(const char *x) { if (!x) return i(0); for (const char *c = x; *c; c++) in((unsigned char)*c); logs(" \"%s\"", x); return *this; }
    // A pointer into the world by its place there; the living list's head; any other is the caller's stack.
    A &p(const void *x)
    {
        const size_t o = (size_t)((const char *)x - (const char *)W);
        if (!x) return i(0);
        if (o < sizeof(world)) { in(o); logs(" @%zx", o); return *this; }
        logs(x == (const void *)&living_list ? " list" : " local");
        return *this;
    }
    uint64_t r(int k = 0) { return mix64(h + 77 * (uint64_t)k); }
    int ri(int n) { return (int)(r(1) % (unsigned)n); }
    bool rb(int one_in) { return r(2) % (unsigned)one_in == 0; }
    float rf() { return float_of(r(3)); }
    vector3 rv() { return vec_of(r(4)); }
    matrix rm()
    {
        matrix m;
        m.rvec = vec_of(r(5) | 4); m.uvec = vec_of(r(6) | 4); m.fvec = vec_of(r(7) | 4);
        return m;
    }
};

// animation instances
void character_instance::get_bounding_sphere(vector3 *c, float *r) { A a("bounding_sphere"); a.p(this); *c = a.rv(); *r = unit_of(a.r()) * 3.0f; }
void character_instance::start_anim(int anim, float weight, bool held, float speed) { A("start_anim").p(this).i(anim).f(weight).i(held).f(speed); }
void character_instance::process(float dt, bool culled, int l) { A("process").p(this).f(dt).i(culled).i(l); }
float character_instance::get_anim_time_left(int anim) { A a("time_left"); a.p(this).i(anim); return a.rb(4) ? ulps(0.0001f, a.ri(5) - 2) : fabsf(a.rf()); }
float character_instance::get_anim_length(int anim) { A a("length"); a.p(this).i(anim); return unit_of(a.r()) * 4.0f + (a.rb(9) ? 0.0f : 0.1f); }
void character_instance::get_bone_world_transform(int bone, matrix *o, vector3 *p, matrix *om, vector3 *op)
{
    A a("bone_world");
    a.p(this).i(bone).p(o).m(*o).p(p).v(*p);
    *om = a.rm();
    *op = a.rv();
}
void character_instance::clear_state_anims() { A("clear_state_anims").p(this); for (int i = 0; i < CI_MAX_ANIMS; i += 2) weights[i] = 0.0f; }
void character_instance::clear_action_anims() { A("clear_action_anims").p(this); for (int i = 1; i < CI_MAX_ANIMS; i += 2) weights[i] = 0.0f; }
void character_instance::set_state_weight(int anim, float w) { A("set_state_weight").p(this).i(anim).f(w); if (anim >= 0 && anim < CI_MAX_ANIMS) weights[anim] = w; }
float character_instance::get_anim_root_speed(int anim) { A a("root_speed"); a.p(this).i(anim); return a.rb(5) ? 0.0f : unit_of(a.r()) * 6.0f; }
static vector3 root_v[NCHAR];
const vector3 &character_instance::get_root_velocity()
{
    A a("root_velocity");
    a.p(this);
    int i = (int)(((char *)this - (char *)W->inst) / sizeof W->inst[0]);
    root_v[i] = a.rv();
    return root_v[i];
}
vector3 character_instance::sum_root_velocity() { A a("sum_root_velocity"); a.p(this); float s = 0; for (int i = 0; i < 20; i++) s += weights[i]; a.f(s); return a.rv(); }
vector3 character_instance::get_motion_delta(float dt) { A a("motion_delta"); a.p(this).f(dt); return a.rv(); }
quaternion character_instance::take_turn_delta(float dt) { A a("turn_delta"); a.p(this).f(dt); return quaternion(a.rf(), 1.0f, 2.0f, float_of(a.r(9))); }
vector3 character_instance::get_root_offset(float dt) { A a("root_offset"); a.p(this).f(dt); return a.rv(); }
void character_instance::get_tag_pos(vector3 *out, int *value, int tag) { A a("tag_pos"); a.p(this).i(tag); *out = a.rv(); *value = a.ri(9); }
bool character_instance::anim_trigger_hit(const char *name) { A a("trigger_hit"); a.p(this).s(name); return a.rb(3); }
int ca_character::find_mesh_tag(const char *name) { A a("find_mesh_tag"); a.p(this).s(name); return a.rb(3) ? -1 : a.ri(70000); }
// vectors and matrices (the vector tests are the real ones; a rotation may be anything that depends on its input)
void vector3::unrotate(const matrix &m)
{
    A a("unrotate");
    a.v(*this).m(m);
    if (!a.rb(3))            // often left alone, so that the interesting lengths reach the tests after it
        *this = a.rv();
}
int vector3::is_zero() const { return x == 0.0f && y == 0.0f && z == 0.0f; }
void vector3::zero() { x = y = z = 0.0f; }
int lobj::get_layer_n(int n) { return layers[n]; }
void vector3::normalize() { A a("normalize"); a.v(*this); *this = vec_of(a.r() | 4); }
void vector3::normalize_safe() { A a("normalize_safe"); a.v(*this); *this = a.rv(); }
float distance(const vector3 *a, const vector3 *b)
{
    A("distance").v(*a).v(*b);
    const double x = a->x - b->x, y = a->y - b->y, z = a->z - b->z;
    return (float)sqrt(x * x + y * y + z * z);
}
float atan2_fast(float y, float x) { A a("atan2"); a.f(y).f(x); return a.rb(4) ? ulps(1.5707964f, a.ri(5) - 2) * (a.r() & 64 ? 1 : -1) : a.rf(); }
void matrix::set_from_angles(float p, float b, float h) { A a("set_from_angles"); a.f(p).f(b).f(h); *this = a.rm(); }
void matrix::extract_angles(float *p, float *b, float *h) const { A a("extract_angles"); a.m(*this); *p = a.rf(); *b = float_of(a.r(8)); *h = float_of(a.r(9)); }
void matrix::set_from_axis_angle(const vector3 &axis, float angle) { A a("set_from_axis_angle"); a.v(axis).f(angle); *this = a.rm(); }
matrix matrix::operator*(const matrix &m) const { A a("matrix_mul"); a.m(*this).m(m); return a.rm(); }
matrix::matrix(const matrix &m) { memcpy((void *)this, &m, sizeof m); }
// the AI
void ai_state::formation_slot_position(vector3 *out, const vector3 *base, const vector3 *dir, int slot) { A a("formation"); a.p(this).p(out).v(*base).v(*dir).i(slot); *out = a.rv(); }
void ai_state::travel_to_xyz(vector3 d) { A("travel_to_xyz").p(this).v(d); }
void ai_state::travel_to_point(vector3 *p, int pr) { A("travel_to_point").p(this).v(*p).i(pr); }
int ai_state::add_travel(vector3 *p, int l, int pr, bool w) { A("add_travel").p(this).p(p).v(*p).i(l).i(pr).i(w); return 1; }
bool ai_state::is_traveling_sub0() { A a("is_traveling_sub0"); a.p(this); return a.rb(4); }
bool ai_state::is_traveling_sub1() { A a("is_traveling_sub1"); a.p(this); return a.rb(4); }
void ai_state::go_idle() { A("go_idle").p(this).i(owner ? 1 : 0); }
void ai_state::go_inactive() { A("go_inactive").p(this); }
bool ai_state::is_mode(int m, int s) { A a("is_mode"); a.p(this).i(m).i(s); return a.rb(m == 8 ? 12 : 3); }
bool ai_state::is_combat_e_or_sneak_attack() { A a("is_combat_e"); a.p(this); return a.rb(2); }
int ai_state::get_combat_style() { A a("combat_style"); a.p(this); return a.ri(6); }
int ai_state::goal_find(int mask, int type, int a1, int b, int c, vector3 *d, int e, int f)
{
    A a("goal_find");
    a.p(this).i(mask).i(type).i(a1).i(b).i(c).p(d).i(e).i(f);
    return a.rb(4) ? 2 : -1;
}
bool conversation_controller::is_idle() { A a("conversation_is_idle"); return !a.rb(3); }
bool character_is_locally_controlled(Character *c) { A a("locally_controlled"); a.p(c); return a.rb(2); }
// bosses
float charinfo_boss_radius(char_info *i) { A a("boss_radius"); a.p(i); return unit_of(a.r()) * 3.0f; }
float charinfo_boss_height(char_info *i) { A a("boss_height"); a.p(i); return unit_of(a.r()) * 9.0f; }
static void remap(const char *name, Character *c, int *anims)
{
    loco_blend_set *s = (loco_blend_set *)anims;
    A a(name);
    a.p(c).i(s->count);
    for (int i = 0; i < s->count && i < 2; i++)
        a.i(s->anim[i]).f(s->weight[i]);
    for (int i = 0; i < s->count && i < 2; i++) {
        s->anim[i] = (int)(a.r(20 + i) % 40);
        s->weight[i] = float_of(a.r(30 + i));
    }
}
void boss_anim_remap_in(Character *c, int *anims) { remap("remap_in", c, anims); }
void boss_anim_remap_out(Character *c, int *anims) { remap("remap_out", c, anims); }
bool boss_get_attack_range(Character *c, float *out) { A a("boss_attack_range"); a.p(c); if (a.rb(2)) return false; *out = a.rf(); return true; }
// the level, the navigation mesh
float char_fog_get_far() { A a("fog_far"); return a.rb(3) ? 0.0f : unit_of(a.r()) * 8.0f; }
bool gr_cull_sphere(const vector3 *p, float r, bool ignore) { A a("cull_sphere"); a.v(*p).f(r).i(ignore); return a.rb(2); }
static void cast_ray(A &a, int index, lobj_ray *ray, lobj_hit *hit, bool clear)
{
    a.i(index).v(ray->start).v(ray->dir).f(ray->_unk18).i(ray->flags).i(ray->require_flags).i(ray->exclude_flags).f(ray->min_radius).i(clear);
    if (ray->flags & 2)
        a.i(ray->_unk2c);
    hit->num_hits = 0;
    if (a.rb(3))
        return;
    const int k = index < 0 || index >= NLOBJ ? a.ri(NLOBJ) : index;
    hit->num_hits = 1 + a.ri(2);
    hit->t = unit_of(a.r(11));
    hit->pos = a.rv();
    hit->face = k;
    hit->_unk28 = (int)(uintptr_t)&W->faces[k][a.r(12) % NFACE];
}
void lobj_raycast(int index, lobj_ray *ray, lobj_hit *hit, bool clear) { A a("raycast"); cast_ray(a, index, ray, hit, clear); }
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit) { A a("raycast_all"); cast_ray(a, -1, ray, hit, false); }
int lobj_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked, bool attach)
{
    A a("raycast_draw_lists");
    a.i(*index).i(*blocked).i(attach);
    cast_ray(a, -1, ray, hit, false);
    return hit->num_hits;
}
int lobj_get_layer(int i) { A a("get_layer"); a.i(i); return a.ri(4); }
int lobj_face_get_surface(int i, int f) { A a("surface"); a.i(i).i(f); return a.ri(5); }
bool pf_point_is_navigable(const vector3 *p, int s, int l) { A a("navigable"); a.v(*p).i(s).i(l); return a.rb(2); }
bool pf_slide_move(const vector3 *from, const vector3 *to, vector3 *out, int s, int l)
{
    A a("slide");
    a.v(*from).v(*to).i(s).i(l);
    if (a.rb(2))
        return false;
    vector3 d = a.rv();             // a short way from the start, so the move lengths stay interesting
    out->x = from->x + d.x; out->y = from->y + d.y; out->z = from->z + d.z;
    return true;
}
bool pf_find_nearest_navigable_point(vector3 *p, int s, int l) { A a("nearest"); a.v(*p).i(s).i(l); if (a.rb(2)) return false; *p = a.rv(); return true; }
int pf_trace_edge_crossings(const vector3 *p, int l, vector3 d) { A a("trace"); a.v(*p).i(l).v(d); return a.ri(4); }
// objects, effects, sounds
Character *living_from_handle(int handle)
{
    A a("living_from_handle");
    a.i(handle);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == handle && handle % 7)
            return ch(i);
    return NULL;
}
obj *obj_from_handle(int h) { A a("obj_from_handle"); a.i(h); return a.rb(4) ? NULL : (obj *)W->fx.p(); }
float vfx_instance::get_time_left() { A a("fx_time_left"); return a.rb(2) ? ulps(0.0001f, a.ri(5) - 2) : a.rf(); }
bool fx_remove_missiles_from(int h) { A("remove_missiles").i(h); return true; }
int fx_add_effect(const char *e, const vector3 *p, const matrix *o, bool f) { A a("fx_add"); a.s(e).v(*p).m(*o).i(f); return a.rb(5) ? -1 : a.ri(99); }
int fx_attach_to_character(const char *e, int h, int tag, int src, bool x, bool y) { A a("fx_attach"); a.s(e).i(h).i(tag).i(src).i(x).i(y); return a.rb(5) ? -1 : a.ri(99); }
bool fx_is_finished(int fx, float *p) { A a("fx_is_finished"); a.i(fx).p(p); return a.rb(2); }
bool snd_is_playing(int s) { A a("snd_is_playing"); a.i(s); return a.rb(2); }
void snd_stop_fade(int s, int ms) { A("snd_stop_fade").i(s).i(ms); }
int sound_play_3d_at(int s, const vector3 *p) { A a("play_3d"); a.i(s).v(*p); return a.rb(4) ? -1 : a.ri(50); }
int snd_get_frequency(int s, unsigned int *out) { A a("get_frequency"); a.i(s); if (a.rb(4)) return -1; *out = (unsigned)a.r(); return 0; }
void snd_set_frequency(int s, int f) { A("set_frequency").i(s).i(f); }
float frand_range(float lo, float hi) { A a("frand_range"); a.f(lo).f(hi); return lo + unit_of(a.r()) * (hi - lo); }
// the character functions of the other lanes (their definitions are cut from the unit's copy)
bool Character::is_badly_hurt() { A a("is_badly_hurt"); a.p(this); return a.rb(2); }
bool Character::has_status(int s) { A a("has_status"); a.p(this).i(s); return a.rb(4); }
int Character::get_max_stat(int s) { A a("max_stat"); a.p(this).i(s); return a.rb(8) ? 16777217 : 1 + a.ri(200); }
void Character::update_regen_and_status() { A("regen").p(this).v(pos).f(hp).i(flags); hp += 1.0f; }
void Character::process_anim(float dt) { A("process_anim").p(this).f(dt); }
// the rest
move_info *charinfo_find_move(char_info *i, int c, int id, bool l) { A a("find_move"); a.p(i).i(c).i(id).i(l); return W->mv[a.ri(NMOVE)].p(); }
move_info *charinfo_find_move_alt(char_info *i, int c, int id, bool l) { A a("find_move_alt"); a.p(i).i(c).i(id).i(l); return W->mv[a.ri(NMOVE)].p(); }
bool weapon_is_ranged(weapon_info *w) { A a("is_ranged"); a.p(w); return a.rb(2); }
extern const float character_size_heights[4] = { 0.9f, 1.8f, 2.5f, 99.9f };   // characterinfo.cpp's
static int boss_height_key;             // the same for the whole run: both sides read it once
int exp_ini_int(const char *, const char *, int) { return boss_height_key; }
void exp_log(const char *fmt, ...)
{
    static int lines;
    if (!strstr(fmt, "differs") || lines++ >= 12)
        return;
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}
extern "C" int difftest_printf(const char *fmt, ...)
{
    char t[300];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(t, sizeof t, fmt, ap);
    va_end(ap);
    A("printf").s(t);
    return 0;
}
void DebugError(const char *, int line, const char *msg)
{
    printf("DebugError(%d, %s): the test's worlds have no object without a layer\n", line, msg);
    fflush(stdout);
    _exit(3);
}

// ---- the public names the C++ bodies call: the C++ bodies (with CM_CHECK_GLUE the glue defines them) ----
#ifndef CM_CHECK_GLUE
#define C static_cast<Character_cm_cpp *>(this)
bool Character::is_in_view(float s) { return C->cpp_is_in_view(s); }
void Character::place_at_party_start(int s) { C->cpp_place_at_party_start(s); }
void Character::place_at_marker(navpoint *m) { C->cpp_place_at_marker(m); }
bool Character::has_line_of_sight_to_point(vector3 *p) { return C->cpp_has_line_of_sight_to_point(p); }
bool Character::has_line_of_sight_to(Character *t) { return C->cpp_has_line_of_sight_to(t); }
void Character::update_head_look() { C->cpp_update_head_look(); }
float Character::size_radius() { return C->cpp_size_radius(); }
float Character::size_height() { return C->cpp_size_height(); }
float Character::shown_height() { return C->cpp_shown_height(); }
float Character::distance_between_edges(Character *o, bool f, int p) { return C->cpp_distance_between_edges(o, f, p); }
void Character::ai_travel_offset(vector3 o) { C->cpp_ai_travel_offset(o); }
void Character::walk_to_point(vector3 p, int pr) { C->cpp_walk_to_point(p, pr); }
void Character::ai_add_goal9(vector3 *p, int l, int pr, bool a) { C->cpp_ai_add_goal9(p, l, pr, a); }
void Character::find_ground() { C->cpp_find_ground(); }
void Character::update_layer() { C->cpp_update_layer(); }
bool Character::find_overlap(vector3 *m, int u, bool r) { return C->cpp_find_overlap(m, u, r); }
float Character::anim_speed_at_blend(float b) { return C->cpp_anim_speed_at_blend(b); }
float Character::get_698() { return C->cpp_get_698(); }
void Character::get_forward_velocity(vector3 *o) { C->cpp_get_forward_velocity(o); }
float Character::get_speed() { return C->cpp_get_speed(); }
void Character::set_6ac(float v) { C->cpp_set_6ac(v); }
void Character::boss_anim_remap_in(int *a) { C->cpp_boss_anim_remap_in(a); }
void Character::boss_anim_remap_out(int *a) { C->cpp_boss_anim_remap_out(a); }
void Character::update_locomotion_anim() { C->cpp_update_locomotion_anim(); }
void Character::set_locomotion_speed(float s) { C->cpp_set_locomotion_speed(s); }
float Character::stopping_distance(vector3 *o) { return C->cpp_stopping_distance(o); }
float Character::distance_to_reach_blend(float b) { return C->cpp_distance_to_reach_blend(b); }
float Character::distance_to_reach_speed(float s) { return C->cpp_distance_to_reach_speed(s); }
bool Character::clip_move_to_navmesh(vector3 *m) { return C->cpp_clip_move_to_navmesh(m); }
int Character::ai_move_frame(int u, vector3 *n) { return C->cpp_ai_move_frame(u, n); }
void Character::move_frame() { C->cpp_move_frame(); }
void Character::find_foot_bones() { C->cpp_find_foot_bones(); }
void Character::play_footstep(vector3 *a, bool l) { C->cpp_play_footstep(a, l); }
void Character::update_footsteps() { C->cpp_update_footsteps(); }
bool Character::get_attack_range(float *o) { return C->cpp_get_attack_range(o); }
int Character::play_move(int m, float s, bool k, bool c, bool h) { return C->cpp_play_move(m, s, k, c, h); }
move_info *Character::find_move(int c, int i) { return C->cpp_find_move(c, i); }
move_info *Character::find_move_alt(int c, int i) { return C->cpp_find_move_alt(c, i); }
float Character::move_progress(int a) { return C->cpp_move_progress(a); }
bool Character::move_playing(int a, float *t) { return C->cpp_move_playing(a, t); }
bool Character::move_finished(int a) { return C->cpp_move_finished(a); }
move_info *Character::get_current_move() { return C->cpp_get_current_move(); }
int Character::pick_talk_move() { return C->cpp_pick_talk_move(); }
bool Character::move_has_trigger(int t) { return C->cpp_move_has_trigger(t); }
float Character::move_trigger_time_left(int t) { return C->cpp_move_trigger_time_left(t); }
void Character::move_trigger_mark(int t) { C->cpp_move_trigger_mark(t); }
int Character::move_trigger_fired(int t, bool l) { return C->cpp_move_trigger_fired(t, l); }
int Character::get_move_effect() { return C->cpp_get_move_effect(); }
void Character::set_ai_active(int on) { C->cpp_set_ai_active(on); }
void Character::set_speed_scale(float s, bool w) { C->cpp_set_speed_scale(s, w); }
ubyte Character::get_move_fade_alpha() { return C->cpp_get_move_fade_alpha(); }
Character *Character::get_mount() { return C->cpp_get_mount(); }
Character *Character::get_rider() { return C->cpp_get_rider(); }
bool Character::is_mount() { return C->cpp_is_mount(); }
bool Character::is_rider() { return C->cpp_is_rider(); }
bool Character::ai_suspended() { return C->cpp_ai_suspended(); }
int Character::is_moving() { return C->cpp_is_moving(); }
#undef C
bool character_probe_lobj_ground(unsigned int f, int l, vector3 *p, float *b, short *fa, short *lo, vector3 *h, bool u)
{
    return cpp_character_probe_lobj_ground(f, l, p, b, fa, lo, h, u);
}
void character_update_render_flag(Character *c) { cpp_character_update_render_flag(c); }
void character_start_move_fade(Character *c, int m) { cpp_character_start_move_fade(c, m); }
unsigned long long rust_char_motion_differences() { return 0; }
#endif

// ---- one call of each function ----
struct args {
    Character *c, *other;
    int i, j, k;
    float f;
    bool a, b, d;
    vector3 v;
    bool null_out;
};
static uint64_t R(float f) { return f != f ? 0x7fc00000u : fbits(f); }
static uint64_t R(const void *p) { return (uint64_t)(uintptr_t)p; }
static uint64_t R(int i) { return (uint64_t)(int64_t)i; }
static uint64_t R(bool b) { return b; }
static uint64_t R(ubyte b) { return b; }
// K(name, the C++ member call, the Rust export's arguments after the character)
#define CPPM(x) static_cast<Character_cm_cpp *>(x)
#define V_OUT (g.null_out ? NULL : &W->arg_v)
#define F_OUT (g.null_out ? NULL : &W->arg_f)
#define PROBE (unsigned)g.k, g.i, &W->arg_v, &W->arg_f, &W->arg_s, &W->arg_s2, &W->arg_n, g.a
#define FUNCTIONS(K, KV)                                                                                                 \
    K(is_in_view, (g.f))                                                                                                 \
    KV(place_at_party_start, (g.i % 8))                                                                                  \
    KV(place_at_marker, (W->nav[g.i & 3].p()))                                                                           \
    K(has_line_of_sight_to_point, (&W->arg_v))                                                                           \
    K(has_line_of_sight_to, (g.other))                                                                                   \
    KV(update_head_look, ())                                                                                             \
    K(size_radius, ())                                                                                                   \
    K(size_height, ())                                                                                                   \
    K(shown_height, ())                                                                                                  \
    K(distance_between_edges, (g.null_out ? NULL : g.other, g.a, g.b ? -1 : g.i & 7))                                    \
    KV(ai_travel_offset, (VAL(g.v)))                                                                                     \
    KV(walk_to_point, (VAL(g.v), g.i))                                                                                   \
    KV(ai_add_goal9, (&W->arg_v, g.i, g.j, g.a))                                                                         \
    KV(find_ground, ())                                                                                                  \
    KV(update_layer, ())                                                                                                 \
    K(find_overlap, (&W->arg_v, g.i, g.a))                                                                               \
    K(anim_speed_at_blend, (g.b ? g.c->loco_blend : g.f))                                                                \
    K(get_698, ())                                                                                                       \
    KV(get_forward_velocity, (&W->arg_v))                                                                                \
    K(get_speed, ())                                                                                                     \
    KV(set_6ac, (g.f))                                                                                                   \
    KV(boss_anim_remap_in, ((int *)&W->arg_mix))                                                                         \
    KV(boss_anim_remap_out, ((int *)&W->arg_mix))                                                                        \
    KV(update_locomotion_anim, ())                                                                                       \
    KV(set_locomotion_speed, (g.b ? g.c->run_speed - 0.01f : g.f))                                                       \
    K(stopping_distance, (V_OUT))                                                                                        \
    K(distance_to_reach_blend, (g.b ? g.c->loco_blend : g.f))                                                            \
    K(distance_to_reach_speed, (g.f))                                                                                    \
    K(clip_move_to_navmesh, (&W->arg_v))                                                                                 \
    K(ai_move_frame, (g.i, g.b ? &W->arg_n : NULL))                                                                      \
    KV(move_frame, ())                                                                                                   \
    KV(find_foot_bones, ())                                                                                              \
    KV(play_footstep, (&W->arg_v, g.a))                                                                                  \
    KV(update_footsteps, ())                                                                                             \
    K(get_attack_range, (&W->arg_f))                                                                                     \
    K(play_move, (g.d && g.a && g.b ? 0 : (int)(uintptr_t)W->mv[g.i % NMOVE].p(), g.f, g.a, g.b, g.d))                   \
    K(find_move, (g.a ? 4 : g.j, g.i))                                                                                   \
    K(find_move_alt, (g.a ? 4 : g.j, g.i))                                                                               \
    K(move_progress, (g.a ? g.c->cur_anim : g.j))                                                                        \
    K(move_playing, (g.a ? g.c->cur_anim : g.j, F_OUT))                                                                  \
    K(move_finished, (g.a ? g.c->cur_anim : g.j))                                                                        \
    K(get_current_move, ())                                                                                              \
    K(pick_talk_move, ())                                                                                                \
    K(move_has_trigger, (g.j))                                                                                           \
    K(move_trigger_time_left, (g.j))                                                                                     \
    KV(move_trigger_mark, (g.j))                                                                                         \
    K(move_trigger_fired, (g.j, g.a))                                                                                    \
    K(get_move_effect, ())                                                                                               \
    KV(set_ai_active, (g.a ? g.i * 256 : 0))                                                                             \
    KV(set_speed_scale, (g.f, g.a))                                                                                      \
    K(get_move_fade_alpha, ())                                                                                           \
    K(get_mount, ())                                                                                                     \
    K(get_rider, ())                                                                                                     \
    K(is_mount, ())                                                                                                      \
    K(is_rider, ())                                                                                                      \
    K(ai_suspended, ())                                                                                                  \
    K(is_moving, ())
// The three free functions follow.
enum {
#define E(n, a) F_##n,
    FUNCTIONS(E, E)
#undef E
    F_character_probe_lobj_ground, F_character_update_render_flag, F_character_start_move_fade, F_COUNT
};
static_assert(F_COUNT == RS_CM_FUNCTIONS, "difftest: one entry per ported function");
static const char *const fn_names[F_COUNT] = {
#define E(n, a) #n,
    FUNCTIONS(E, E)
#undef E
    "character_probe_lobj_ground", "character_update_render_flag", "character_start_move_fade",
};
// rs(f, c)(args...) calls f(c, args...): the Rust export with the character first.
template <class F> struct rs_call {
    F f;
    Character *c;
    template <class... X> auto operator()(X... x) { return f(c, x...); }
};
template <class F> static rs_call<F> rs(F f, Character *c) { return { f, c }; }

static uint64_t call_cpp(int f, args &g)
{
#define VAL(x) x
    switch (f) {
#define K_(n, a) case F_##n: return R(CPPM(g.c)->cpp_##n a);
#define KV_(n, a) case F_##n: CPPM(g.c)->cpp_##n a; return 0;
        FUNCTIONS(K_, KV_)
    case F_character_probe_lobj_ground: return R(cpp_character_probe_lobj_ground(PROBE));
    case F_character_update_render_flag: cpp_character_update_render_flag(g.c); return 0;
    case F_character_start_move_fade: cpp_character_start_move_fade(g.c, g.i); return 0;
    }
#undef VAL
    return 0;
}
#ifndef CM_CHECK_GLUE
static uint64_t call_rust(int f, args &g)
{
#define VAL(x) &x
    switch (f) {
#define KR(n, a) case F_##n: return R(rs(rs_char_motion_##n, g.c) a);
#define KVR(n, a) case F_##n: rs(rs_char_motion_##n, g.c) a; return 0;
        FUNCTIONS(KR, KVR)
    case F_character_probe_lobj_ground: return R(rs_char_motion_probe_lobj_ground(PROBE));
    case F_character_update_render_flag: rs_char_motion_update_render_flag(g.c); return 0;
    case F_character_start_move_fade: rs_char_motion_start_move_fade(g.c, g.i); return 0;
    }
#undef VAL
    return 0;
}
#else
static uint64_t call_rust(int f, args &g)      // the check wrappers, under the public names
{
#define VAL(x) x
    switch (f) {
#define K_P(n, a) case F_##n: return R(g.c->n a);
#define KV_P(n, a) case F_##n: g.c->n a; return 0;
        FUNCTIONS(K_P, KV_P)
    case F_character_probe_lobj_ground: return R(character_probe_lobj_ground(PROBE));
    case F_character_update_render_flag: character_update_render_flag(g.c); return 0;
    case F_character_start_move_fade: character_start_move_fade(g.c, g.i); return 0;
    }
#undef VAL
    return 0;
}
#endif

// ---- a random world ----
static void random_world(args &g, int f)
{
    memset((void *)W, 0, sizeof *W);
    static const char *const names[] = { "talk1", "Talking", "stand", "TALKATIVE" };
    for (int i = 0; i < 4; i++)
        strcpy(W->names[i], names[i]);
    // the sentinel and the ring
    memset((void *)&living_list, 0, sizeof living_list);
    Character *prev = &living_list;
    for (int i = 0; i < NMOVE; i++) {
        move_info *m = W->mv[i].p();
        m->action = W->names[rnd_in(4)];
        m->anim = rnd_in(12) ? rnd_in(30) : -1;
        m->category = rnd_in(2) ? 6 : rnd_in(9);
        for (int t = 0; t < 3; t++) {
            m->triggers[t].id = rnd_in(4) ? 7 + rnd_in(4) : -1;
            m->triggers[t].time = rf();
        }
        m->sound.handle = rnd_in(2) ? -1 : rnd_in(40);
        m->effect = rnd_in(3) ? W->names[rnd_in(4)] : NULL;
        m->next = i + 1 < NMOVE && rnd_in(5) ? W->mv[i + 1].p() : NULL;
    }
    static const int species[] = { 0x58, 0x5a, 0x57, 0x59, 0x79, 0xce, 0x9f, 0xbd, 0xbe, 0xcc, 0x4, 0x8, 0x9, 0x45, 0x90, 0x95, 0xa4,
                                   0xb0, 0xb9, 0xba, 0xc0, 0xca, 0xcb, 0xcd, 0x5b, 0x56, 0, 3, 0xbf };
    for (int i = 0; i < NINFO; i++) {
        char_info *n = W->info[i].p();
        n->species = species[rnd_in(sizeof species / sizeof *species)];
        n->size = rnd_in(4);
        n->flags = rnd() & 7;
        n->head_bone = rnd_in(4) ? rnd_in(20) : -1;
        n->speedup_rate = ru() * 20.0f;
        n->slowdown_rate = ru() * 20.0f;
        for (int k = 0; k < 8; k++)
            n->target_points[k] = (short)rnd_in(40);
        n->num_footstep_sets = (short)rnd_in(4);
        for (int a = 0; a < 3; a++)
            for (int b = 0; b < 5; b++) {
                n->footstep_sounds_a[a][b] = rnd_in(40) - 4;
                n->footstep_sounds_b[a][b] = rnd_in(40) - 4;
            }
        n->moves[8] = rnd_in(6) ? (void *)W->mv[rnd_in(NMOVE)].p() : NULL;
    }
    for (int i = 0; i < NITEM; i++) {
        W->itype[i].p()->kind = rnd_in(3) ? 0 : 1;
        W->itype[i].p()->weapon.attack_radius = ru() * 9.0f;
        W->item[i].p()->type = W->itype[i].p();
    }
    for (int i = 0; i < NCHAR; i++) {
        character_instance *n = W->inst[i].p();
        n->character = W->ca.p();
        n->times = W->times[i];
        n->weights = W->weights[i];
        n->_unkb4 = (ubyte)rnd();
        for (int k = 0; k < 20; k++)
            W->weights[i][k] = ru();
        Character *c = ch(i);
        static const int types[] = { 7, 7, 4, 5, 9, 9, 8, 6 };
        c->type = types[rnd_in(8)];
        c->handle = 10 + i * 3;
        c->pos = rv(1.5f);
        c->pos.y *= 0.5f;
        c->last_pos = rv(2.0f);
        c->centre_offset = rnd_in(2) ? rv(0.3f) : vector3(0, 0, 0);
        c->start_navpoint = rnd_in(3) ? NULL : W->nav[rnd_in(NNAV)].p();
        c->orient.rvec = rv(1); c->orient.uvec = rv(1); c->orient.fvec = rv(1);
        c->last_orient.rvec = rv(1); c->last_orient.uvec = rv(1); c->last_orient.fvec = rv(1);
        c->obj_flags = rnd() & 15;
        c->team = rnd_in(3);
        c->move_start_time = rf();
        for (int k = 0; k < 3; k++)
            c->trigger_latch[k] = (ubyte)(rnd_in(3) == 0);
        c->death_move_sub = rnd_in(5);
        c->death_move = rnd_in(4) ? W->mv[rnd_in(NMOVE)].p() : NULL;
        strcpy(c->name, names[rnd_in(4)]);
        c->instance = n;
        static const unsigned bits[] = { 1, 2, 8, 0x20, 0x80, 0x400, 0x1000, 0x8000, 0x40000, 0x100000, 0x4000000, 0x80000000u, 0x200 };
        static const int rare[] = { 2, 6, 8, 8, 3, 6, 8, 2, 3, 2, 8, 12, 2 };
        for (int k = 0; k < 13; k++)
            if (rnd_in(rare[k]) == 0)
                c->flags |= bits[k];
        c->ai.owner = c;
        c->ai.flags = (rnd_in(3) == 0 ? 1 : 0) | (rnd_in(3) == 0 ? 8 : 0) | (rnd_in(5) == 0 ? 0x80 : 0);
        c->ai.emerge_move = rnd_in(4) ? -1 : 3;
        for (int k = 0; k < NUM_LOCO_ANIMS; k++)
            c->loco_anims[k] = rnd_in(5) ? rnd_in(30) : -1;
        if (rnd_in(3) == 0)
            c->anim_stand = c->anim_ready;
        c->hp = ru() * 100.0f;
        c->ap = (short)rnd_in(60);
        c->move_fx = rnd_in(3) ? rnd_in(99) : -1;
        c->frametime = rnd_in(12) ? 0.005f + ru() * 0.1f : 0.0f;
        c->move_sound = rnd_in(50);
        c->foot_tag_l = (short)(rnd_in(3) ? rnd_in(30) : -1);
        c->foot_tag_r = (short)(rnd_in(3) ? rnd_in(30) : -1);
        c->ground_lobj = (short)rnd_in(NLOBJ);
        c->ground_face = (short)(rnd_in(3) ? rnd_in(NFACE) : -1);
        c->layer = rnd_in(5) - 1;
        c->stance_blend = ru();
        c->forward_speed = rnd_in(4) ? ru() * 6.0f : rf();
        c->velocity = vec_of((uint64_t)rnd() << 32 | rnd());
        c->walk_speed = rnd_in(8) ? ru() * 3.0f : 0.0f;
        c->run_speed = rnd_in(4) ? c->walk_speed + ru() * 4.0f : c->walk_speed + (rnd_in(2) ? 0.01f : 0.0f);
        c->loco_blend = rnd_in(3) ? ru() * 1.1f : rf();
        c->target_speed = rnd_in(6) ? ru() * 7.0f : 0.0f;
        c->slowdown_rate = ru() * 20.0f;
        c->speed_scale = rnd_in(6) ? ru() * 2.0f : 0.0f;
        c->cur_anim = rnd_in(5) ? 40 + i : -1;
        c->cur_move = W->mv[rnd_in(NMOVE)].p();
        c->mount_link = 10 + rnd_in(NCHAR + 1) * 3;
        c->mount_flags = rnd() & 3;
        c->hp_text_timer = rf();
        c->pos_mod_text_timer = rf();
        c->float_text_scale = rf();
        c->move_turn_angle = rf();
        c->move_turn_applied = rnd_in(2) ? rf() : c->move_turn_angle;
        c->info = W->info[rnd_in(NINFO)].p();
        c->equipment[5] = rnd_in(4) ? W->item[rnd_in(NITEM)].p() : NULL;
        c->live_prev = prev;
        prev->live_next = c;
        prev = c;
    }
    prev->live_next = &living_list;
    living_list.live_prev = prev;
    // the level
    for (int i = -1; i < NLOBJ; i++) {
        lobj *l = i < 0 ? W->lobj_before.p() : W->lo[i].p();
        s3d_geometry *q = W->geo[i < 0 ? 0 : i].p();
        l->mesh = q;
        l->flags = rnd_in(2) ? 0x40 : 0;
        l->layers[0] = (signed char)(rnd_in(5) - 1);
        l->layers[1] = (signed char)(rnd_in(5) - 1);
        q->faces = W->faces[i < 0 ? 0 : i];
    }
    memset((void *)&level_s3d, 0, sizeof level_s3d);
    num_lobjs = rnd_in(6) ? NLOBJ : rnd_in(NLOBJ + 1);
    lobjs = W->lo[0].p();
    for (int i = 0; i < NLIST; i++) {
        s3d_vis_set *s = W->lists[i].p();
        s->count = (ushort)rnd_in(NLOBJ);
        s->indices = W->list_index[i];
        for (int k = 0; k < NLOBJ; k++)
            W->list_index[i][k] = rnd_in(NLOBJ);
    }
    for (int i = 0; i < 20; i++)
        level_layer_ground[i] = rnd_in(2) ? W->lists[rnd_in(NLIST)].p() : NULL;
    for (int i = 0; i < NNAV; i++) {
        navpoint *n = W->nav[i].p();
        n->heading = rf();
        n->pos = rv(5);
        n->layer = rnd_in(4);
        level_player_starts[i] = W->nav[rnd_in(NNAV)].p();
    }
    // the globals
    game_flags = (rnd_in(3) == 0 ? GF_CUTSCENE : 0) | (int)(rnd() & 1);
    level_session_time = rf();
    camera_view_pos = rv(5.0f);
    cur_character = ch(rnd_in(NCHAR));
    Character_los_enabled = rnd_in(5) != 0;
    reported_frametime = 0.005f + ru() * 0.1f;
    Ai_paused = rnd_in(6) == 0;
    exp_repro_virtual = rnd_in(2);
    static const float radii[] = { 0.15f, 0.47f, 1.0f, 2.5f };
    for (int i = 0; i < 4; i++)
        character_size_radii[i] = radii[i];
    // the call
    g.c = ch(rnd_in(NCHAR));
    if (rnd_in(3) == 0)
        level_session_time = g.c->move_start_time;      // the trigger times are then the times left
    g.other = ch(rnd_in(NCHAR));
    g.i = rnd_in(40);
    g.j = 6 + rnd_in(6);
    if (f == F_find_move || f == F_find_move_alt)
        g.j = rnd_in(10);
    g.k = (int)(rnd_in(2) ? 0x100000u : 0u);
    g.f = rf();
    g.a = rnd_in(2);
    g.b = rnd_in(2);
    g.d = rnd_in(2);
    g.null_out = rnd_in(5) == 0;
    g.v = rv(3);
    if (f == F_walk_to_point && rnd_in(3) == 0) {          // the raw dot product is 1 (or next to it)
        g.c->orient.fvec = vector3(1.0f, 0.0f, 0.0f);
        g.c->pos = vector3(0.0f, 0.0f, 0.0f);
        g.v = vector3(ulps(1.0f, rnd_in(3) - 1), ru(), ru());
    }
    if (f == F_character_probe_lobj_ground) {
        g.i = rnd_in(NLOBJ);
        W->arg_s = (short)rnd_in(NFACE);
        W->arg_f = rnd_in(2) ? -10000.0f : rf();
    }
    W->arg_v = f == F_find_overlap && !g.a ? rv(1.5f) : vec_of((uint64_t)rnd() << 32 | rnd());
    W->arg_n = rv(1);
    W->arg_mix.count = rnd_in(3);
    for (int i = 0; i < 2; i++) {
        W->arg_mix.anim[i] = rnd_in(30);
        W->arg_mix.weight[i] = ru();
    }
    for (int i = 0; i < MAX_MOVE_FADES; i++) {
        W->fades[i].handle = rnd_in(4) == 0 ? -1 : rnd_in(2) ? g.c->handle : 10 + 3 * rnd_in(NCHAR);
        W->fades[i].move = rnd_in(4) ? g.c->cur_anim : 3;
        W->fades[i].rate = rnd_in(8) ? ru() * 0.6f : rf();
    }
    // Not 0x7fffffff: the C++'s signed overflow is undefined there (notes, "Undefined behaviour").
    W->serial = rnd_in(4) ? rnd_in(1000) : rnd_in(2) ? -5 : 0x7ffffffe;
    // A fade is started while a move runs (get_current_move's answer is dereferenced).
    if (f == F_character_start_move_fade && cpp_character_probe_lobj_ground != NULL) {
        log_len = 0;
        world keep = *W;
        bool ok = false;
        for (int i = 0; i < NCHAR && !ok; i++) {
            ok = CPPM(ch(i))->cpp_move_playing(ch(i)->cur_anim, NULL);
            if (ok)
                g.c = ch(i);
        }
        *W = keep;
        if (!ok)
            for (int i = 0; i < MAX_MOVE_FADES; i++)
                W->fades[i].handle = 5;
    }
}

// ---- comparing ----
static bool is_nan_word(unsigned w) { return (w & 0x7f800000u) == 0x7f800000u && (w & 0x7fffffu); }
static long first_difference(const void *a, const void *b, size_t n)
{
    const unsigned *x = (const unsigned *)a, *y = (const unsigned *)b;
    for (size_t i = 0; i < n / 4; i++)
        if (x[i] != y[i] && !(is_nan_word(x[i]) && is_nan_word(y[i])))
            return (long)(i * 4);
    return -1;
}

int main(int argc, char **argv)
{
    const int cases = argc > 1 ? atoi(argv[1]) : 100000;
    const unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    cm_mutant = argc > 3 ? atoi(argv[3]) : -1;
    const char *only = argc > 4 ? argv[4] : NULL;
    boss_height_key = seed & 1;
    W = (world *)VirtualAlloc((void *)0x20000000, sizeof(world), MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!W) {
        printf("no memory at 0x20000000\n");
        return 2;
    }
    static unsigned long long calls[F_COUNT], diffs[F_COUNT];
    static char cpp_log[sizeof call_log];
    int shown = 0;
    unsigned long long total = 0;
    for (int n = 0; n < cases; n++) {
        const int f = n % F_COUNT;
        if (only && strcmp(only, fn_names[f]))
            continue;
        rng_state = ((uint64_t)seed << 32 | (unsigned)n) * 0x9e3779b97f4a7c15ull + 1;
        for (int i = 0; i < 4; i++)
            rnd();
        args g;
        case_seed = (uint64_t)rnd() << 32 | rnd();
        random_world(g, f);
        const args g0 = g;
        memcpy((void *)&start, (void *)W, sizeof start);
        globals_in();
        srand(n);
        log_len = 0;
        call_log[0] = 0;
        const uint64_t rc = call_cpp(f, g);
        globals_out();
        repro_rand_state sc, sr;
        repro_rand_get(&sc);
        memcpy((void *)&after_cpp, (void *)W, sizeof after_cpp);
        memcpy(cpp_log, call_log, log_len + 1);
        const size_t cpp_len = log_len;

        memcpy((void *)W, (void *)&start, sizeof start);
        globals_in();
        srand(n);
        log_len = 0;
        call_log[0] = 0;
        g = g0;
        const unsigned long long d0 = rust_char_motion_differences();
        const uint64_t rr = call_rust(f, g);
        const bool glue_differs = rust_char_motion_differences() != d0;
        globals_out();
        repro_rand_get(&sr);
        sr.calls = sc.calls;            // counts over the whole run
        calls[f]++;
        const long at = first_difference(&after_cpp, (void *)W, sizeof after_cpp);
#ifdef CM_CHECK_GLUE
        const bool log_differs = false;
#else
        const bool log_differs = cpp_len != log_len || memcmp(cpp_log, call_log, log_len);
#endif
        if (rc != rr || at >= 0 || log_differs || glue_differs || sc.holdrand != sr.holdrand) {
            diffs[f]++;
            total++;
            if (shown++ < 6 && cm_mutant < 0) {
                printf("case %d %s: result cpp %llx rust %llx", n, fn_names[f], (unsigned long long)rc, (unsigned long long)rr);
                if (at >= 0) {
                    const size_t in_ch = (size_t)at / sizeof W->ch[0];
                    printf("; world +0x%lx (%s %zu +%zu) cpp %08x rust %08x", at, in_ch < NCHAR ? "character" : "past the characters",
                           in_ch, (size_t)at % sizeof W->ch[0], *(unsigned *)((char *)&after_cpp + at), *(unsigned *)((char *)W + at));
                }
                if (glue_differs)
                    printf("; the check wrapper counted a difference");
                if (log_differs) {
                    size_t k = 0;
                    while (k < cpp_len && k < log_len && cpp_log[k] == call_log[k])
                        k++;
                    while (k && cpp_log[k - 1] != '\n')
                        k--;
                    printf("\n  calls differ at: cpp \"%.160s\"\n                  rust \"%.160s\"", cpp_log + k, call_log + k);
                }
                printf("\n");
            }
        }
    }
    for (int f = 0; f < F_COUNT; f++)
        if (cm_mutant < 0 ? diffs[f] != 0 : diffs[f] != 0)
            printf("  %s %llu calls %llu differences\n", fn_names[f], calls[f], diffs[f]);
    printf("char_motion difftest: %d cases, seed %u, %llu differences\n", cases, seed, total);
    fflush(stdout);
    _exit(total ? 1 : 0);
}
