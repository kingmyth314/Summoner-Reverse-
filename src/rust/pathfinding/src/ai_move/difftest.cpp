// The differential test of the Rust port's ai_move module (2026-12-14, round 3: src/rust/notes/ai_move.md;
// tools/rust-ai_move-difftest.mjs builds and runs it). Not original code, no game files.
//
// Every one of the 17 ported functions of the AI movement unit is tested on stand-ins: each case builds a random
// world (six fake characters with their AI states, char_info records, a path-node pool, a navigation graph of cells,
// edges and points per size and layer, the 14 avoidance obstacles, three effects, the party list), random globals,
// then calls one function on the C++ reference body (game/unnamed_ai_move_0x4b1410.cpp compiled with RUST_AI_MOVE)
// and, from the same start, on the Rust export (rs_am_<name>). The game functions they call are mocks below: each
// logs its arguments (objects by name, floats by their bits) and answers from the world or from a mock generator
// that restarts at the same seed for both sides. Compared: the return value, the out-parameters, every byte of the
// world and of the globals the unit reads or writes, and the ordered call log. Exit code 0 when nothing differs.
//
// Limits: the mocks are not the game (a mock answers at random where the game would compute), so this proves that
// the Rust makes the same calls with the same arguments and writes the same state as the C++ for the same answers,
// not that the answers are the game's; that is the repeatable runs' part.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/ai_move_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/item_paging.h"
#include "engine/spells/spells.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/geom/vfx.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"

extern Character living_list;
extern float ai_path_remaining;
extern float ai_wall_hit_dist;
extern pf_edge *ai_wall_hit_edge;
extern int ai_wall_hit_layer;
extern bool ai_wall_hit_obstacle;
extern vector2 *ai_wall_hit_a;
extern vector2 *ai_wall_hit_b;
extern bool Use_turn_anims;
extern float turn_scaler;
extern int ai_mode_frame_counts[NUM_AI_STATES];

// ---- generators (xorshift): the world's and the mocks' ----
static uint64_t world_rng, mock_rng;
static uint32_t xs(uint64_t *s) { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; return (uint32_t)*s; }
static uint32_t wr_() { return xs(&world_rng); }
static int wr_in(int n) { return (int)(wr_() % (unsigned)n); }
static float wr_f(float lo, float hi) { return lo + (hi - lo) * (float)(wr_() & 0xffffff) / 16777216.0f; }
static uint32_t mr() { return xs(&mock_rng); }
static int mr_in(int n) { return (int)(mr() % (unsigned)n); }
static float mr_f(float lo, float hi) { return lo + (hi - lo) * (float)(mr() & 0xffffff) / 16777216.0f; }
static bool mr_b(int percent_true) { return mr_in(100) < percent_true; }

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
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- the fake world ----
enum { NCHAR = 6, NINFO = 3, NGROUP = 2, NPATH = 8, NCELL = 8, NEDGE = 24, NPTS = 24, NFX = 3, NPLAYER = 4, NMOVE = 4 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
struct alignas(16) fx_slot { unsigned char bytes[sizeof(effect_object)]; };
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
static char_slot chars[NCHAR];
static info_slot infos[NINFO];
static ai_group groups[NGROUP];
static ai_path paths[NPATH];
static pf_cell cells[NCELL];
static pf_edge edges[NEDGE];
static vector2 pts[NPTS];
static fx_slot fxs[NFX];
static player_slot players[NPLAYER];
static move_info moves[NMOVE];
static unsigned char instances[NCHAR][sizeof(character_instance)];
static unsigned char vfxs[NFX][64];
static item_info *fake_item = (item_info *)&moves[0];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static effect_object *fx(int i) { return (effect_object *)fxs[i].bytes; }
static Player *pl(int i) { return (Player *)players[i].bytes; }

// A pointer by name (the same on both sides), or x (a local: its address differs between the sides).
static const char *nm(const void *p)
{
    static char buf[8][32];
    static int k;
    char *b = buf[k++ & 7];
    const unsigned char *q = (const unsigned char *)p;
    if (!p)
        return "0";
    for (int i = 0; i < NCHAR; i++)
        if (q >= chars[i].bytes && q < chars[i].bytes + sizeof(Character)) {
            snprintf(b, 32, "c%d+%x", i, (unsigned)(q - chars[i].bytes));
            return b;
        }
#define NAME_IN(arr, n, tag)                                                                                            \
    for (int i = 0; i < (n); i++)                                                                                       \
        if (q >= (const unsigned char *)&arr[i] && q < (const unsigned char *)&arr[i] + sizeof arr[i]) {               \
            snprintf(b, 32, tag "%d+%x", i, (unsigned)(q - (const unsigned char *)&arr[i]));                           \
            return b;                                                                                                   \
        }
    NAME_IN(infos, NINFO, "i")
    NAME_IN(paths, NPATH, "p")
    NAME_IN(cells, NCELL, "cell")
    NAME_IN(edges, NEDGE, "e")
    NAME_IN(pts, NPTS, "pt")
    NAME_IN(fxs, NFX, "fx")
    NAME_IN(players, NPLAYER, "pl")
    NAME_IN(moves, NMOVE, "mv")
    NAME_IN(instances, NCHAR, "inst")
    NAME_IN(vfxs, NFX, "vfx")
    NAME_IN(groups, NGROUP, "g")
    if (q >= (const unsigned char *)avoid_obstacles && q < (const unsigned char *)(avoid_obstacles + AVOID_NUM_OBSTACLES)) {
        snprintf(b, 32, "ob+%x", (unsigned)(q - (const unsigned char *)avoid_obstacles));
        return b;
    }
    if (p == &living_list)
        return "L";
    return "x";
}
static const char *vs(const vector3 *v)
{
    static char buf[8][40];
    static int k;
    char *b = buf[k++ & 7];
    snprintf(b, 40, "(%08x %08x %08x)", fb(v->x), fb(v->y), fb(v->z));
    return b;
}
static const char *v2s(const vector2 *v)
{
    static char buf[8][32];
    static int k;
    char *b = buf[k++ & 7];
    snprintf(b, 32, "(%08x %08x)", fb(v->x), fb(v->y));
    return b;
}
static int ch_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i))
            return i;
    return -1;
}
static ai_path *mock_path() { return mr_b(70) ? &paths[mr_in(NPATH - 1)] : NULL; }
static void mock_vec(vector3 *v, float r) { v->x = mr_f(-r, r); v->y = mr_f(-r, r); v->z = mr_f(-r, r); }

// ---- the mocks: every game function the unit (and the glue's shims) call ----
Character *living_from_handle(int h)
{
    logf("lfh(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
obj *obj_from_handle(int h)
{
    logf("ofh(%d) ", h);
    if (h >= 200 && h < 200 + NFX)
        return (obj *)fx(h - 200);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
Player *player_from_handle(int h)
{
    logf("pfh(%d) ", h);
    for (int i = 0; i < NPLAYER; i++)
        if (pl(i)->handle == h)
            return pl(i);
    return pl(0);
}
float Character::size_radius() { logf("size_radius(%s) ", nm(this)); return mr_f(0.1f, 1.5f); }
void Character::get_forward_velocity(vector3 *out)
{
    logf("fwd_vel(%s) ", nm(this));
    mock_vec(out, mr_b(20) ? 0.1f : 3.0f);
}
float distance_squared(const vector3 *a, const vector3 *b)
{
    logf("distance_squared%s%s ", vs(a), vs(b));
    double x = a->x - b->x, y = a->y - b->y, z = a->z - b->z;
    return (float)(x * x + y * y + z * z);
}
Character *Character::get_mount()
{
    logf("get_mount(%s) ", nm(this));
    int i = ch_index(this);
    return (i >= 0 && i + 1 < NCHAR && mr_b(12)) ? ch(i + 1) : NULL;
}
Character *Character::get_rider() { logf("get_rider(%s) ", nm(this)); return mr_b(60) ? ch(mr_in(NCHAR)) : NULL; }
bool Character::is_mount() { logf("is_mount(%s) ", nm(this)); return mr_b(30); }
float Character::get_speed() { logf("get_speed(%s) ", nm(this)); return mr_f(0.0f, 4.0f); }
float Character::get_698() { logf("get_698(%s) ", nm(this)); return mr_b(30) ? 0.0f : mr_f(-0.5f, 1.0f); }
bool ai_state::is_mode(int m, int s)
{
    logf("is_mode(%s,%d,%d) ", nm(this), m, s);
    return mode == m && (s == -1 || submode == s);
}
int ai_state::set_mode(int m, int s)
{
    logf("set_mode(%s,%d,%d) ", nm(this), m, s);
    mode = m;
    submode = s;
    return 1;
}
void ai_state::go_idle() { logf("go_idle(%s) ", nm(this)); mode = 1; submode = -1; }
bool ai_state::is_attacking() { logf("is_attacking(%s) ", nm(this)); return mr_b(30); }
void ai_state::goals_remove_type9() { logf("goals_remove9(%s) ", nm(this)); }
ai_path *ai_state::path_find_new(vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    logf("path_find_new(%s,%s,%d,%s,%d,%d,%08x) ", nm(this), vs(from), fl, vs(to), tl, size, fb(bias));
    path = mock_path();
    return path;
}
int ai_state::path_to(vector3 *from, int fl, vector3 *to, int tl, int unused, int size, bool append, bool keep)
{
    logf("path_to(%s,%s,%d,%s,%d,%d,%d,%d,%d) ", nm(this), vs(from), fl, vs(to), tl, unused, size, append, keep);
    path = mock_path();
    return path != NULL;
}
void ai_state::disable_31() { logf("disable_31(%s) ", nm(this)); mode = 8; submode = 0x31; }
bool ai_state::goal_remove(int slot) { logf("goal_remove(%s,%d) ", nm(this), slot); return mr_b(50); }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    logf("goal_find(%s,%d,%d,%d,%d,%d,%s,%d,%d) ", nm(this), mask, type, a, b, c, nm(d), e, f);
    return mr_in(6) - 1;
}
float ai_state::boss_turn_rate_override() { logf("boss_rate(%s) ", nm(this)); return mr_b(40) ? 0.0f : mr_f(-0.5f, 0.5f); }
GameTimer::GameTimer() { value = -1; }
void GameTimer::reset() { logf("t_reset(%s) ", nm(this)); value = -1; }
void GameTimer::SetTimeout(int ms) { logf("t_set(%s,%d) ", nm(this), ms); value = ms; }
void GameTimer::SetRandomTimeout(int a, int b) { logf("t_setr(%s,%d,%d) ", nm(this), a, b); value = a + mr_in(b - a + 1); }
void GameTimer::invalidate() { logf("t_inv(%s) ", nm(this)); value = -1; }
bool GameTimer::elapsed() { logf("t_elapsed(%s) ", nm(this)); return mr_b(60); }
int GameTimer::GetRemainingTime() { logf("t_rem(%s) ", nm(this)); return mr_in(4000); }
int GameTimer::GetElapsedTime() { logf("t_el(%s) ", nm(this)); return mr_b(20) ? 10001 + mr_in(100) : mr_in(700); }
bool GameTimer::valid() { logf("t_valid(%s) ", nm(this)); return mr_b(60); }
void vector3::normalize()
{
    logf("normalize%s ", vs(this));
    float l = (float)sqrt((double)x * x + (double)y * y + (double)z * z);
    x /= l; y /= l; z /= l;
}
void vector3::normalize_safe()
{
    logf("normalize_safe%s ", vs(this));
    float l = (float)sqrt((double)x * x + (double)y * y + (double)z * z);
    if (l == 0.0f) { x = 1.0f; y = 0.0f; z = 0.0f; return; }
    x /= l; y /= l; z /= l;
}
float vector3::normalize_length()
{
    logf("normalize_length%s ", vs(this));
    float l = (float)sqrt((double)x * x + (double)y * y + (double)z * z);
    if (mr_b(5))
        l = 0.0f;   // the zero-length branches
    if (l != 0.0f) { x /= l; y /= l; z /= l; }
    return l;
}
float vector3::normalize_safe_length()
{
    logf("normalize_safe_length%s ", vs(this));
    float l = (float)sqrt((double)x * x + (double)y * y + (double)z * z);
    if (l == 0.0f) { x = 1.0f; y = 0.0f; z = 0.0f; return 0.0f; }
    x /= l; y /= l; z /= l;
    return l;
}
void vector3::zero() { logf("zero%s ", vs(this)); x = y = z = 0.0f; }
void vector3::random_direction() { logf("random_direction "); mock_vec(this, 1.0f); }
void vector3_rotate_about_axis(vector3 *out, const vector3 *v, float angle, const vector3 *origin, const vector3 *axis)
{
    logf("rotate(%s,%s,%08x,%s,%s) ", nm(out), vs(v), fb(angle), vs(origin), vs(axis));
    out->x = v->x * 0.75f + angle;
    out->y = v->y;
    out->z = v->z * 0.75f - angle;
}
bool pf_point_is_navigable(const vector3 *p, int size, int layer)
{
    logf("navigable%s%d,%d ", vs(p), size, layer);
    pf_cur_size = size;
    pf_cur_layer = layer;
    return mr_b(60);
}
bool pf_first_edge_crossing(const seg2d *seg, int layer, vector2 *hit, int *hit_layer)
{
    logf("first_crossing(%s%s,%d) ", v2s(seg->a), v2s(seg->b), layer);
    if (!mr_b(35))
        return false;
    hit->x = mr_f(-8, 8);
    hit->y = mr_f(-8, 8);
    *hit_layer = mr_in(3);
    seg2d_param = mr_f(0, 1);
    return true;
}
int seg2d_segment_intersect(const seg2d *a, const seg2d *b, vector2 *out)
{
    logf("seg_int(%s%s,%s%s) ", v2s(a->a), v2s(a->b), v2s(b->a), v2s(b->b));
    seg2d_denom = mr_f(-1, 1);
    if (!mr_b(45))
        return mr_in(3) - 1 == 1 ? 2 : 0;
    out->x = mr_f(-8, 8);
    out->y = mr_f(-8, 8);
    return 1;
}
bool avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin)
{
    logf("hits_prim(%s,%s,%s,%08x) ", nm(ob), v2s(a), v2s(b), fb(margin));
    return mr_b(60);
}
void seg2d_closest_point(vector2 *p, const seg2d *s, vector2 *out)
{
    logf("closest_point(%s,%s%s) ", v2s(p), v2s(s->a), v2s(s->b));
    out->x = (s->a->x + s->b->x) * 0.5f + mr_f(-1, 1);
    out->y = (s->a->y + s->b->y) * 0.5f;
    seg2d_param = mr_f(-0.5f, 1.5f);
}
void pf_select_graph(int size, int layer)
{
    logf("select_graph(%d,%d) ", size, layer);
    pf_cur_size = size;
    pf_cur_layer = layer;
    pf_cur_graph = &pf_graphs[size][layer];
}
bool pf_straight_walk_clear(const vector2 *a, int al, const vector2 *b, int bl, int flags)
{
    logf("walk_clear(%s,%d,%s,%d,%d) ", v2s(a), al, v2s(b), bl, flags);
    return mr_b(40);
}
ai_path *ai_path_pop_node(ai_path *p) { logf("pop(%s) ", nm(p)); return p->next; }
ai_path *ai_path_find(const vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    logf("path_find(%s,%d,%s,%d,%d,%08x) ", vs(from), fl, vs(to), tl, size, fb(bias));
    return mock_path();
}
void ai_path_free(ai_path *p) { logf("path_free(%s) ", nm(p)); }
ai_path *ai_path_node_create_b(vector3 pos, int layer, ai_path *next)
{
    logf("node_create(%s,%d,%s) ", vs(&pos), layer, nm(next));
    if (!mr_b(80))
        return NULL;
    ai_path *n = &paths[NPATH - 1];
    n->pos = pos;
    n->layer = layer;
    n->next = next;
    return n;
}
bool pf_check_direct_walk(const vector3 *from, const vector3 *to, int layer, int size, const float *max_len)
{
    logf("direct_walk(%s,%s,%d,%d,%08x) ", vs(from), vs(to), layer, size, fb(*max_len));
    return mr_b(10);
}
int pf_trace_edge_crossings(const vector3 *p, int layer, vector3 dest)
{
    logf("trace%s%d%s ", vs(p), layer, vs(&dest));
    return mr_in(3);
}
bool pf_find_nearest_navigable_point(vector3 *p, int size, int layer)
{
    logf("nearest_nav%s%d,%d ", vs(p), size, layer);
    p->x += mr_f(-0.5f, 0.5f);
    return mr_b(80);
}
float frand() { logf("frand "); return mr_f(0.0f, 1.0f); }
float frand_range(float lo, float hi) { logf("frand_range(%08x,%08x) ", fb(lo), fb(hi)); return mr_f(lo, hi); }
int timer_get(int scale) { logf("timer_get(%d) ", scale); return 0; }
bool Character::move_playing(int anim, float *t)
{
    logf("move_playing(%s,%d,%s) ", nm(this), anim, t ? "t" : "0");
    if (t)
        *t = mr_b(10) ? 0.0f : mr_f(0.0f, 1.0f);
    return mr_b(50);
}
move_info *Character::get_current_move() { logf("current_move(%s) ", nm(this)); return &moves[mr_in(NMOVE)]; }
move_info *Character::find_move(int cat, int id)
{
    logf("find_move(%s,%d,%d) ", nm(this), cat, id);
    return mr_b(25) ? NULL : &moves[mr_in(NMOVE)];
}
int Character::play_move(int m, float speed, bool keep, bool clear, bool held)
{
    logf("play_move(%s,%x,%08x,%d,%d,%d) ", nm(this), m, fb(speed), keep, clear, held);
    return mr_in(6) - 1;
}
void character_instance::clear_action_anims() { logf("clear_action_anims(%s) ", nm(this)); }
void character_instance::set_anim_speed(int anim, float scale) { logf("set_anim_speed(%s,%d,%08x) ", nm(this), anim, fb(scale)); }
static vector3 root_vel;
const vector3 &character_instance::get_root_velocity() { logf("get_root_velocity(%s) ", nm(this)); return root_vel; }
vector3 character_instance::sum_root_velocity()
{
    logf("sum_root_velocity(%s) ", nm(this));
    vector3 v;
    mock_vec(&v, mr_b(50) ? 0.05f : 1.0f);
    return v;
}
matrix::matrix(const matrix &m) { rvec = m.rvec; uvec = m.uvec; fvec = m.fvec; }
void matrix::orthogonalize()
{
    logf("orthogonalize(%s,%s) ", nm(this), vs(&fvec));
    rvec.y = 0.0f;
}
matrix matrix::operator*(const matrix &m) const
{
    logf("mat_mul(%s,%s%s) ", nm(this), vs(&m.rvec), vs(&m.fvec));
    matrix r;
    r.rvec = vector3(rvec.x + m.rvec.x, rvec.y * m.uvec.y, rvec.z - m.fvec.z);
    r.uvec = vector3(uvec.x, uvec.y + m.uvec.x, uvec.z);
    r.fvec = vector3(fvec.x * 0.5f + m.fvec.x, fvec.y, fvec.z + m.rvec.z);
    return r;
}
void matrix::set_from_angles(float p, float b, float h)
{
    logf("set_from_angles(%08x,%08x,%08x) ", fb(p), fb(b), fb(h));
    rvec = vector3(h, p, b);
    uvec = vector3(b, h * 2.0f, p);
    fvec = vector3(p, b, h * 3.0f);
}
void Character::set_6ac(float v) { logf("set_6ac(%s,%08x) ", nm(this), fb(v)); }
float Character::stopping_distance(vector3 *out) { logf("stopping(%s,%s) ", nm(this), nm(out)); return mr_f(0.0f, 3.0f); }
float Character::distance_to_reach_speed(float s) { logf("reach_speed(%s,%08x) ", nm(this), fb(s)); return mr_f(0.0f, 4.0f); }
float Character::distance_to_reach_blend(float b) { logf("reach_blend(%s,%08x) ", nm(this), fb(b)); return mr_f(0.0f, 6.0f); }
bool Character::has_status(int s) { logf("has_status(%s,%d) ", nm(this), s); return mr_b(25); }
void Character::ai_add_goal9(vector3 *p, int layer, int pri, bool a)
{
    logf("add_goal9(%s,%s,%d,%d,%d) ", nm(this), vs(p), layer, pri, a);
}
int Character::move_trigger_fired(int trig, bool latch) { logf("trigger(%s,%d,%d) ", nm(this), trig, latch); return mr_in(3) - 1; }
bool Character::move_finished(int m) { logf("move_finished(%s,%d) ", nm(this), m); return mr_b(40); }
int Character::perform_spell_cast(int spell, bool arg) { logf("perform_cast(%s,%d,%d) ", nm(this), spell, arg); return mr_in(5) - 1; }
void Character::status_effect_add(int status, int ms, int spell, float value, int source, bool permanent)
{
    logf("status_add(%s,%d,%d,%d,%08x,%d,%d) ", nm(this), status, ms, spell, fb(value), source, permanent);
}
void Character::clear_flag_2_4() { logf("clear_flag_2_4(%s) ", nm(this)); }
float Character::move_progress(int anim) { logf("move_progress(%s,%d) ", nm(this), anim); return mr_f(0.0f, 1.0f); }
void Character::update_locomotion_anim() { logf("update_loco(%s) ", nm(this)); }
void Character::set_speed_scale(float s, bool now) { logf("set_speed_scale(%s,%08x,%d) ", nm(this), fb(s), now); }
bool character_is_locally_controlled(Character *c) { logf("local(%s) ", nm(c)); return mr_b(60); }
void mp_send_character_walk(Character *c, bool a) { logf("mp_walk(%s,%d) ", nm(c), a); }
int summon_find_charinfo(int spell) { logf("summon_find(%d) ", spell); return mr_in(4) - 2; }
int mp_summon_try_claim() { logf("summon_claim "); return mr_in(2); }
void mp_send_cast_anim(Character *c, int spell, bool flag) { logf("mp_cast_anim(%s,%d,%d) ", nm(c), spell, flag); }
int party_toggle_hold() { logf("party_hold "); return 0; }
void player_start_skill_cooldown(Character *c, int skill) { logf("cooldown(%s,%d) ", nm(c), skill); }
int item_page_in(int type, int slot, int unused) { logf("page_in(%d,%d,%d) ", type, slot, unused); return 0; }
item_info *item_create_weapon(int type) { logf("create_weapon(%d) ", type); return fake_item; }
void character_equip_item(item_info **o1, item_info **o2, Character *c, int slot, item_info *item)
{
    logf("equip(%s,%d,%s) ", nm(c), slot, nm(item));
    *o1 = NULL;
    *o2 = NULL;
}
void spell_cast_execute(Character *c, int spell, int target, vector3 *p, int layer, int a, int st, int b)
{
    logf("cast_exec(%s,%d,%d,%s,%s,%d,%d,%d,%d) ", nm(c), spell, target, nm(p), vs(p), layer, a, st, b);
}
float vfx_instance::get_time_left() { logf("time_left(%s) ", nm(this)); return mr_b(40) ? 0.0f : mr_f(0.0f, 2.0f); }
void avoid_area_remove(int slot) { logf("aa_remove(%d) ", slot); }
// The out-of-line vector2 helpers the C++ calls (the Rust writes them out; not logged).
void vector2::from_xz(const vector3 *v) { x = v->x; y = v->z; }
vector3 vector2::to_vector3() const { return vector3(x, 0.0f, y); }

// The public names: the C++ bodies (the glue's own definitions are renamed away by the test's build).
bool ai_find_nearest_wall_hit(vector2 *from, vector2 *to, vector3 *dir, int size, int layer, bool obstacles)
{
    return cpp_ai_find_nearest_wall_hit(from, to, dir, size, layer, obstacles);
}
bool ai_probe_move_for_walls(vector3 *pos, vector3 *move, int size, int layer, bool obstacles)
{
    return cpp_ai_probe_move_for_walls(pos, move, size, layer, obstacles);
}
float closest_approach_time(vector3 *va, vector3 *vb, obj *a, obj *b) { return cpp_closest_approach_time(va, vb, a, b); }
static ai_state_am_cpp *R(ai_state *s) { return static_cast<ai_state_am_cpp *>(s); }
bool ai_state::avoid_characters() { return R(this)->cpp_avoid_characters(); }
void ai_state::steer_jitter(float dt) { R(this)->cpp_steer_jitter(dt); }
void ai_state::path_closest_point(float m) { R(this)->cpp_path_closest_point(m); }
void ai_state::wall_avoid_steer() { R(this)->cpp_wall_avoid_steer(); }
bool ai_state::turn_towards(vector3 *p, bool b) { return R(this)->cpp_turn_towards(p, b); }
bool ai_state::follow_path(float s) { return R(this)->follow_path(s); }
void ai_state::travel_steer_update() { R(this)->cpp_travel_steer_update(); }
void ai_state::mode_traveling_frame() { R(this)->cpp_mode_traveling_frame(); }
void ai_state::mode_cast_spell_frame() { R(this)->cpp_mode_cast_spell_frame(); }
void ai_state::summon_emerge_update() { R(this)->cpp_summon_emerge_update(); }
void ai_state::cast_spell_update() { R(this)->cpp_cast_spell_update(); }
void ai_state::mode_disabled_frame() { R(this)->cpp_mode_disabled_frame(); }
void ai_state::mode_hiding_frame() { R(this)->cpp_mode_hiding_frame(); }
void ai_state::mode_sneaking_frame() { R(this)->cpp_mode_sneaking_frame(); }

// ---- building a world ----
static void rand_vec(vector3 *v, float r) { v->x = wr_f(-r, r); v->y = wr_f(-r * 0.25f, r * 0.25f); v->z = wr_f(-r, r); }
static void unit_vec(vector3 *v)
{
    float a = wr_f(0.0f, 6.2831853f);
    v->x = (float)cos(a);
    v->y = 0.0f;
    v->z = (float)sin(a);
}
static int rand_handle() { return wr_in(8) == 0 ? -1 : 100 + wr_in(NCHAR + 1); }

static void build_world(int f)
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(paths, 0, sizeof paths);
    memset(cells, 0, sizeof cells);
    memset(edges, 0, sizeof edges);
    memset(fxs, 0, sizeof fxs);
    memset(players, 0, sizeof players);
    memset(instances, 0, sizeof instances);
    memset(pf_graphs, 0, sizeof pf_graphs);
    memset(avoid_obstacles, 0, sizeof avoid_obstacles);
    for (int i = 0; i < NINFO; i++) {
        char_info *ci = (char_info *)infos[i].bytes;
        static const int species[] = { 0x90, 0xce, 0xc2, 0xb5, 0xb6, 0xc3, 1 };
        ci->species = species[wr_in(7)];
        ci->size = wr_in(3);
        ci->default_weapons[0] = (short)wr_in(50);
        ci->slow_turn_rate = wr_f(0.5f, 3.0f);
        ci->fast_turn_rate = wr_f(1.0f, 6.0f);
        ci->moving_turn_rate = wr_f(0.5f, 4.0f);
        ci->head_height = wr_f(0.5f, 2.0f);
    }
    for (int i = 0; i < NMOVE; i++) {
        static const int ids[] = { 0xa5, 0xa6, 0x27, 0x90 };
        moves[i].id = ids[i];
        moves[i].anim = wr_in(5) - 1;
    }
    // the path-node pool: chains of 1..4 nodes; the last node is the spare node_create_b hands out
    for (int i = 0; i < NPATH; i++) {
        rand_vec(&paths[i].pos, 8.0f);
        unit_vec(&paths[i].dir);
        if (wr_in(3) == 0) { paths[i].dir.x = -paths[i].dir.x; }
        paths[i].layer = wr_in(3);
        paths[i].cost = wr_in(5) == 0 ? -wr_f(0.0f, 1.0f) : wr_f(0.0f, 15.0f);
        paths[i].flags = wr_in(4) == 0 ? (1 + wr_in(3)) : 0;
        paths[i].next = (i + 1 < NPATH - 1 && wr_in(4) != 0) ? &paths[i + 1] : NULL;
    }
    for (int i = 0; i < NPTS; i++) {
        pts[i].x = wr_f(-8, 8);
        pts[i].y = wr_f(-8, 8);
    }
    for (int i = 0; i < NEDGE; i++) {
        edges[i].a = &pts[wr_in(NPTS)];
        edges[i].b = &pts[wr_in(NPTS)];
        edges[i].flags = (ushort)wr_in(4);
    }
    for (int i = 0; i < NCELL; i++) {
        cells[i].num_edges = wr_in(5);
        cells[i].edges = &edges[wr_in(NEDGE - 4)];
        float x = wr_f(-8, 8), y = wr_f(-8, 8);
        cells[i].bounds.min_x = x;
        cells[i].bounds.max_x = x + wr_f(0, 10);
        cells[i].bounds.min_y = y;
        cells[i].bounds.max_y = y + wr_f(0, 10);
        cells[i].next = (wr_in(2) && i + 1 < NCELL) ? &cells[i + 1] : NULL;
    }
    for (int s = 0; s < 3; s++)
        for (int l = 0; l < 3; l++)
            pf_graphs[s][l].cells = wr_in(5) ? &cells[wr_in(NCELL)] : NULL;
    for (int k = 0; k < AVOID_NUM_OBSTACLES; k++) {
        avoid_obstacle *ob = &avoid_obstacles[k];
        ob->flags = (ushort)(wr_in(4) ? 3 : wr_in(4));
        ob->num_points = (short)wr_in(5);
        ob->size = (short)wr_in(3);
        ob->layer = (short)wr_in(3);
        for (int j = 0; j < 8; j++) {
            ob->points[j].x = wr_f(-8, 8);
            ob->points[j].y = wr_f(-8, 8);
        }
    }
    for (int k = 0; k < PF_NUM_SIZES * PF_MAX_LAYERS; k++)
        avoid_obstacle_counts[k] = (char)wr_in(4);
    Character *prev = &living_list;
    for (int i = 0; i < NCHAR; i++) {
        Character *c = ch(i);
        static const int types[] = { 7, 7, 1, 2, 3 };
        c->type = types[wr_in(5)];
        c->flags = (wr_in(6) == 0 ? 0x20u : 0u) | (wr_in(6) == 0 ? 0x2u : 0u) | (wr_in(4) == 0 ? 0x800u : 0u)
                   | (wr_in(4) == 0 ? 0x100u : 0u) | (wr_in(4) == 0 ? 0x400u : 0u);
        c->obj_flags = wr_in(4);
        rand_vec(&c->pos, 4.0f);
        rand_vec(&c->centre_offset, 0.5f);
        unit_vec(&c->orient.fvec);
        c->orient.rvec.x = c->orient.fvec.z; c->orient.rvec.y = 0.0f; c->orient.rvec.z = -c->orient.fvec.x;
        c->orient.uvec.x = 0.0f; c->orient.uvec.y = 1.0f; c->orient.uvec.z = 0.0f;
        c->handle = 100 + i;
        c->info = (char_info *)infos[wr_in(NINFO)].bytes;
        c->layer = wr_in(3);
        c->forward_speed = wr_in(3) == 0 ? 0.0f : wr_f(0.0f, 3.0f);
        c->run_speed = wr_f(1.0f, 3.0f);
        c->walk_speed = wr_f(0.3f, 1.0f);
        c->speed_scale = wr_in(5) == 0 ? c->walk_speed : wr_in(6) == 0 ? 0.0f : wr_f(0.3f, 3.0f);
        c->slowdown_rate = wr_f(0.5f, 4.0f);
        c->frametime = wr_in(4) == 0 ? 0.0f : wr_f(0.01f, 0.1f);
        c->move_fx = wr_in(3) ? 200 + wr_in(NFX + 1) : rand_handle();
        c->equipment[5] = wr_in(2) ? NULL : fake_item;
        c->skill[0x16] = (ubyte)wr_in(10);
        c->stance_blend = wr_f(0, 1);
        c->instance = (character_instance *)instances[i];
        ai_state *a = &c->ai;
        a->owner = c;
        static const int modes[] = { 1, 2, 2, 4, 8, 9, 10, 10 };
        a->mode = modes[wr_in(8)];
        int sub;
        switch (f) {
        case 10: { static const int s[] = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 0x2b, 9 }; sub = s[wr_in(11)]; break; }
        case 11: { static const int s[] = { 0x27, 0x28, 0x29, 0x28, 0 }; sub = s[wr_in(5)]; break; }
        case 14: sub = 0x2b + wr_in(8); break;
        case 15: sub = 8 + wr_in(5); break;
        case 16: sub = 0xc + wr_in(2); break;
        default: { static const int s[] = { 0, 3, 3, 5 }; sub = s[wr_in(4)]; break; }
        }
        a->submode = sub;
        a->prev_mode = wr_in(4);
        a->prev_submode = wr_in(4);
        a->pending_mode = wr_in(4);
        a->pending_submode = wr_in(4);
        a->flags = (wr_in(4) == 0 ? 0x20u : 0u) | (wr_in(3) == 0 ? 0x10000000u : 0u) | (wr_in(2) ? 0x8000000u : 0u)
                   | (wr_in(3) == 0 ? 0x4000000u : 0u) | (wr_in(3) == 0 ? 0x80000000u : 0u) | (wr_in(3) == 0 ? 2u : 0u);
        rand_vec(&a->travel_dest, 6.0f);
        a->target = rand_handle();
        rand_vec(&a->cast_point, 6.0f);
        a->cast_arg = wr_in(3);
        a->wander_radius = wr_f(0.0f, 6.0f);
        a->mode_target = wr_in(20);
        a->_unk88 = wr_in(20);
        a->emerge_move = wr_in(5) - 1;
        a->turn_move = wr_in(4) - 1;
        a->disable_ms = wr_in(600);
        a->_unk48 = wr_in(3000);
        a->group = wr_in(3) ? &groups[wr_in(NGROUP)] : NULL;
        a->path_started = wr_in(5) == 0 ? 2 : wr_in(3) == 0 ? 1 : 0;
        a->prev_path_started = wr_in(3);
        a->steer_side = wr_f(-2, 2);
        a->steer_offset = wr_f(-0.05f, 0.05f);
        a->path = wr_in(5) ? &paths[wr_in(NPATH - 1)] : NULL;
        a->avoid_handle = rand_handle();
        a->path_flags = (ubyte)((wr_in(3) == 0 ? 1 : 0) | (wr_in(3) == 0 ? 2 : 0) | (wr_in(5) == 0 ? 8 : 0) | (wr_in(6) == 0 ? 0x10 : 0));
        prev->live_next = c;
        prev = c;
    }
    prev->live_next = &living_list;
    for (int g = 0; g < NGROUP; g++)
        groups[g].leader = rand_handle();
    // the party list
    Player *pp = &party_list;
    for (int i = 0; i < NPLAYER; i++) {
        Player *p = pl(i);
        p->handle = rand_handle();
        p->flags = wr_in(4) == 0 ? 4 : 0;
        pp->next = p;
        pp = p;
    }
    pp->next = &party_list;
    // the effects
    effect_object *fp = &fx_active_list;
    for (int i = 0; i < NFX; i++) {
        effect_object *e = fx(i);
        e->instance = (vfx_instance *)vfxs[i];
        e->kind = wr_in(3) ? 8 : 3;
        e->avoid_area = wr_in(3) - 1;
        fp->fx_next = e;
        fp = e;
    }
    fp->fx_next = &fx_active_list;
    cur_character = ch(wr_in(NCHAR));
    static const int gflags[] = { 0, 0, 1, 2, 3, 0x1001 };
    game_flags = gflags[wr_in(6)];
    world_mouse_target_handle = 100 + wr_in(NCHAR + 1);
    ai_path_remaining = wr_f(0.0f, 4.0f);
    ai_move_flags = wr_in(8);
    Ai_path_wandering_enabled = wr_in(4) != 0;
    ai_path_flag_59af59 = wr_in(4) != 0;
    Use_turn_anims = wr_in(3) != 0;
    turn_scaler = wr_f(0.5f, 3.0f);
    pf_cur_size = wr_in(3);
    pf_cur_layer = wr_in(3);
    pf_cur_graph = NULL;
    seg2d_denom = seg2d_cross = seg2d_param = 0.0f;
    ai_wall_hit_dist = wr_f(0, 50);
    ai_wall_hit_edge = &edges[wr_in(NEDGE)];
    ai_wall_hit_layer = wr_in(3);
    ai_wall_hit_obstacle = wr_in(2) != 0;
    ai_wall_hit_a = &pts[wr_in(NPTS)];
    ai_wall_hit_b = &pts[wr_in(NPTS)];
    memset(ai_mode_frame_counts, 0, sizeof ai_mode_frame_counts);
}

// ---- the state compared after each side ----
struct world_state {
    char_slot c[NCHAR];
    info_slot i[NINFO];
    ai_group g[NGROUP];
    ai_path p[NPATH];
    fx_slot fx[NFX];
    player_slot pl[NPLAYER];
    unsigned char inst[NCHAR][sizeof(character_instance)];
    float remaining, hit_dist, denom, cross, param;
    pf_edge *hit_edge;
    vector2 *hit_a, *hit_b;
    pf_graph *cur_graph;
    int hit_layer, cur_size, cur_layer;
    bool hit_obstacle;
    unsigned move_flags;
    int frame_counts[NUM_AI_STATES];
    unsigned char out[96];
    long long ret;
};
static unsigned char out_buf[96];
static void save(world_state *s, long long ret)
{
    memset(s, 0, sizeof *s);
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->g, groups, sizeof groups);
    memcpy(s->p, paths, sizeof paths);
    memcpy(s->fx, fxs, sizeof fxs);
    memcpy(s->pl, players, sizeof players);
    memcpy(s->inst, instances, sizeof instances);
    s->remaining = ai_path_remaining;
    s->hit_dist = ai_wall_hit_dist;
    s->denom = seg2d_denom;
    s->cross = seg2d_cross;
    s->param = seg2d_param;
    s->hit_edge = ai_wall_hit_edge;
    s->hit_a = ai_wall_hit_a;
    s->hit_b = ai_wall_hit_b;
    s->cur_graph = pf_cur_graph;
    s->hit_layer = ai_wall_hit_layer;
    s->cur_size = pf_cur_size;
    s->cur_layer = pf_cur_layer;
    s->hit_obstacle = ai_wall_hit_obstacle;
    s->move_flags = ai_move_flags;
    memcpy(s->frame_counts, ai_mode_frame_counts, sizeof s->frame_counts);
    memcpy(s->out, out_buf, sizeof out_buf);
    s->ret = ret;
}
static void restore(const world_state *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(groups, s->g, sizeof groups);
    memcpy(paths, s->p, sizeof paths);
    memcpy(fxs, s->fx, sizeof fxs);
    memcpy(players, s->pl, sizeof players);
    memcpy(instances, s->inst, sizeof instances);
    ai_path_remaining = s->remaining;
    ai_wall_hit_dist = s->hit_dist;
    seg2d_denom = s->denom;
    seg2d_cross = s->cross;
    seg2d_param = s->param;
    ai_wall_hit_edge = s->hit_edge;
    ai_wall_hit_a = s->hit_a;
    ai_wall_hit_b = s->hit_b;
    pf_cur_graph = s->cur_graph;
    ai_wall_hit_layer = s->hit_layer;
    pf_cur_size = s->cur_size;
    pf_cur_layer = s->cur_layer;
    ai_wall_hit_obstacle = s->hit_obstacle;
    ai_move_flags = s->move_flags;
    memcpy(ai_mode_frame_counts, s->frame_counts, sizeof s->frame_counts);
    memcpy(out_buf, s->out, sizeof out_buf);
}

// ---- one call of function f, on one side ----
enum { NFUNC = 17 };
static const char *const names[NFUNC] = {
    "ai_find_nearest_wall_hit", "ai_probe_move_for_walls", "closest_approach_time", "avoid_characters", "steer_jitter",
    "path_closest_point", "wall_avoid_steer", "turn_towards", "follow_path", "travel_steer_update",
    "mode_traveling_frame", "mode_cast_spell_frame", "summon_emerge_update", "cast_spell_update",
    "mode_disabled_frame", "mode_hiding_frame", "mode_sneaking_frame",
};
struct args {
    int self, other, i1, i2;
    float f;
    bool b;
};
static long long run(int f, const args &a, bool rust)
{
    Character *me = ch(a.self), *ot = ch(a.other);
    ai_state *s = &me->ai;
    ai_state_am_cpp *cs = static_cast<ai_state_am_cpp *>(s);
    vector2 *from2 = (vector2 *)out_buf, *to2 = (vector2 *)(out_buf + 8);
    vector3 *v0 = (vector3 *)(out_buf + 16), *v1 = (vector3 *)(out_buf + 32), *v2 = (vector3 *)(out_buf + 48);
    union { float f; unsigned u; } cv;
    int size = a.i1 % 3, layer = a.i2 % 3;
    // wall_avoid_steer reads path->pos unchecked after a hit (its caller, follow_path, has a path).
    if (f == 6 && !s->path)
        s->path = &paths[0];
    switch (f) {
    case 0: return rust ? rs_am_ai_find_nearest_wall_hit(from2, to2, v0, size, layer, a.b) : cpp_ai_find_nearest_wall_hit(from2, to2, v0, size, layer, a.b);
    case 1: return rust ? rs_am_ai_probe_move_for_walls(v0, v1, size, layer, a.b) : cpp_ai_probe_move_for_walls(v0, v1, size, layer, a.b);
    case 2:
        cv.f = rust ? rs_am_closest_approach_time(v0, v1, me, ot) : cpp_closest_approach_time(v0, v1, me, ot);
        return cv.u;
    case 3: return rust ? rs_am_avoid_characters(s) : cs->cpp_avoid_characters();
    case 4: rust ? rs_am_steer_jitter(s, a.f) : cs->cpp_steer_jitter(a.f); return 0;
    case 5: rust ? rs_am_path_closest_point(s, a.f) : cs->cpp_path_closest_point(a.f); return 0;
    case 6: rust ? rs_am_wall_avoid_steer(s) : cs->cpp_wall_avoid_steer(); return 0;
    case 7: return rust ? rs_am_turn_towards(s, v2, a.b) : cs->cpp_turn_towards(v2, a.b);
    case 8: return rust ? rs_am_follow_path(s, a.i2 == 0 ? 0.0f : a.f * 0.4f) : cs->follow_path(a.i2 == 0 ? 0.0f : a.f * 0.4f);
    case 9: rust ? rs_am_travel_steer_update(s) : cs->cpp_travel_steer_update(); return 0;
    case 10: rust ? rs_am_mode_traveling_frame(s) : cs->cpp_mode_traveling_frame(); return 0;
    case 11: rust ? rs_am_mode_cast_spell_frame(s) : cs->cpp_mode_cast_spell_frame(); return 0;
    case 12: rust ? rs_am_summon_emerge_update(s) : cs->cpp_summon_emerge_update(); return 0;
    case 13: rust ? rs_am_cast_spell_update(s) : cs->cpp_cast_spell_update(); return 0;
    case 14: rust ? rs_am_mode_disabled_frame(s) : cs->cpp_mode_disabled_frame(); return 0;
    case 15: rust ? rs_am_mode_hiding_frame(s) : cs->cpp_mode_hiding_frame(); return 0;
    case 16: rust ? rs_am_mode_sneaking_frame(s) : cs->cpp_mode_sneaking_frame(); return 0;
    }
    return 0;
}

static world_state before, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    long calls[NFUNC] = { 0 }, diffs[NFUNC] = { 0 };
    long total = 0;
    const bool trace = getenv("AI_MOVE_DIFFTEST_TRACE") != NULL;   // names each case on stderr (a crash names its case)
    world_rng = seed * 0x9e3779b97f4a7c15ull + 1;
    for (long n = 0; n < cases; n++) {
        int f = (int)(n % NFUNC);
        build_world(f);
        args a;
        a.self = wr_in(NCHAR);
        a.other = wr_in(NCHAR);
        a.i1 = wr_in(9);
        a.i2 = wr_in(4);
        a.f = wr_in(8) == 0 ? 0.0f : wr_f(0.0f, 4.0f);
        a.b = wr_in(2) != 0;
        for (int k = 0; k < 96; k += 4) {
            float v = wr_f(-8.0f, 8.0f);
            memcpy(out_buf + k, &v, 4);
        }
        if (wr_in(6) == 0)   // a zero relative velocity for closest_approach_time
            memcpy(out_buf + 32, out_buf + 16, 12);
        uint64_t mseed = wr_() | ((uint64_t)wr_() << 32) | 1;
        save(&before, 0);
        if (trace)
            fprintf(stderr, "case %ld %s\n", n, names[f]);

        mock_rng = mseed;
        log_len = 0;
        long long r1 = run(f, a, false);
        save(&after_cpp, r1);
        memcpy(log_cpp, call_log, log_len);
        size_t len_cpp = log_len;

        restore(&before);
        mock_rng = mseed;
        log_len = 0;
        long long r2 = run(f, a, true);
        save(&after_rs, r2);

        calls[f]++;
        const char *what = NULL;
        if (r1 != r2)
            what = "return value";
        else if (len_cpp != log_len || memcmp(log_cpp, call_log, log_len))
            what = "call log";
        else if (memcmp(&after_cpp, &after_rs, sizeof after_cpp))
            what = "state";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 5) {
                printf("case %ld (%s): %s differs\n", n, names[f], what);
                if (!strcmp(what, "call log")) {
                    size_t k = 0;
                    while (k < len_cpp && k < log_len && log_cpp[k] == call_log[k])
                        k++;
                    size_t from = k > 200 ? k - 200 : 0;
                    log_cpp[len_cpp] = 0;
                    call_log[log_len] = 0;
                    printf("  cpp: ...%.500s\n  rs:  ...%.500s\n", log_cpp + from, call_log + from);
                } else if (!strcmp(what, "state")) {
                    const unsigned char *x = (const unsigned char *)&after_cpp, *y = (const unsigned char *)&after_rs;
                    int shown = 0;
                    for (size_t k = 0; k < sizeof after_cpp && shown < 6; k++)
                        if (x[k] != y[k]) {
                            printf("  byte %zu (char %zu +0x%zx; chars end at %zu): cpp %02x rs %02x\n", k,
                                   k / sizeof(Character), k % sizeof(Character), sizeof chars, x[k], y[k]);
                            shown++;
                        }
                } else {
                    printf("  cpp %llx rs %llx\n", r1, r2);
                }
            }
        }
        restore(&before);
    }
    printf("ai_move difftest: %ld cases, seed %llu: %ld differences\n", cases, (unsigned long long)seed, total);
    for (int f = 0; f < NFUNC; f++)
        printf("  %-26s %ld calls %ld differences\n", names[f], calls[f], diffs[f]);
    return total ? 1 : 0;
}
