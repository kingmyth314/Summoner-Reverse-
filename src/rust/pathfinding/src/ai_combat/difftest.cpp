// The differential test of the Rust port's ai_combat module (2026-12-14, round 3: src/rust/notes/ai_combat.md;
// tools/rust-ai_combat-difftest.mjs builds and runs it). Not original code, no game files.
//
// The unit is AI glue over C++ objects: nearly every function calls into other units (set_mode, the path finder, the
// goals, the timers, the moves). So each of its 28 ported functions is tested here on stand-ins: each case builds a
// random world of six fake characters (zeroed Character records with random type, flags, HP, AP, level, positions,
// handles, char_info records, AI fields, groups, attacker slots and attack points, linked into living_list), random
// spell table entries and globals (cur_character, game_flags, mp_local_player, the mouse target, titus_turn_lock), a
// random list of boss_target records, then calls one function on the C++ reference body (cpp_<name>,
// game/unnamed_ai_combat_0x4bce60.cpp compiled with RUST_AI_COMBAT) and, from the same start, on the Rust export
// (rs_<name>). The game functions they call are mocks below: each logs its arguments (characters by index, vectors
// by their bits) and answers from the world or from a mock generator that restarts at the same seed for both sides,
// so the same call sequence gets the same answers. Compared: the return value, every byte of the six characters,
// their char_info records, the two groups, the fake path nodes, the spell table, the list and the choice buffer, the
// unit's globals (ai_combat_aim_point, ai_move_flags, ai_follow_target, the combat frame count), and the ordered call
// log. Exit code 0 when nothing differs.
//
// Limits (src/rust/notes/ai_combat.md): the mocks are not the game (a mock answers at random where the game would
// compute), so this proves that the Rust makes the same calls with the same arguments and writes the same state as
// the C++ for the same answers, not that the answers are the game's; that is the repeatable runs' part.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/ai_combat_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/objects/objects.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"

extern Character living_list;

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
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- the fake world ----
enum { NCHAR = 6, NINFO = 3, NGROUP = 2, NPATH = 4, NMOVE = 4, NLIST = 11, NCHOICE = 38 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static char_slot chars[NCHAR];
static info_slot infos[NINFO];
static ai_group groups[NGROUP];
static ai_path paths[NPATH];
static move_info moves[NMOVE];
static unsigned char instances[NCHAR][64];
static mp_player local_player;
static boss_target list_buf[NLIST];
static ai_spell_choice choice_buf[NCHOICE];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static bool allow_null_move;

// A pointer by name: c<i>+off (a character), i<i>+off (a char_info), g<i>, p<i> (a fake path node), m<i> (a fake
// move), inst<i>, l<i> (a list record), L (the list), T<i> (a spell timer), 0, or x (anything else: a local or a
// static, whose address differs between the two sides).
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
    for (int i = 0; i < NINFO; i++)
        if (q >= infos[i].bytes && q < infos[i].bytes + sizeof(char_info)) {
            snprintf(b, 32, "i%d+%x", i, (unsigned)(q - infos[i].bytes));
            return b;
        }
    for (int i = 0; i < NGROUP; i++)
        if (p == &groups[i]) { snprintf(b, 32, "g%d", i); return b; }
    for (int i = 0; i < NPATH; i++)
        if (q >= (const unsigned char *)&paths[i] && q < (const unsigned char *)&paths[i + 1]) {
            snprintf(b, 32, "p%d+%x", i, (unsigned)(q - (const unsigned char *)&paths[i]));
            return b;
        }
    for (int i = 0; i < NMOVE; i++)
        if (p == &moves[i]) { snprintf(b, 32, "m%d", i); return b; }
    for (int i = 0; i < NCHAR; i++)
        if (p == instances[i]) { snprintf(b, 32, "inst%d", i); return b; }
    for (int i = 0; i < NLIST; i++)
        if (p == &list_buf[i]) { snprintf(b, 32, "l%d", i); return b; }
    for (int i = 0; i < 108; i++)
        if (p == &spell_global_timers[i]) { snprintf(b, 32, "T%d", i); return b; }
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
static ai_path *mock_path() { return mr_b(70) ? &paths[mr_in(NPATH)] : NULL; }
static float mock_dist()
{
    int k = mr_in(5);
    return k == 0 ? mr_f(0, 0.5f) : k == 1 ? mr_f(0.5f, 2.5f) : k == 2 ? mr_f(2.5f, 6) : k == 3 ? mr_f(6, 40) : mr_f(40, 120);
}

// ---- the mocks: every game function the unit (and the glue's shims) call ----
// Character
float Character::distance_between_edges(Character *o, bool a, int b)
{
    logf("edges(%s,%s,%d,%d) ", nm(this), nm(o), a, b);
    return mock_dist();
}
Character *Character::get_mount() { logf("get_mount(%s) ", nm(this)); return mr_b(20) ? ch(mr_in(NCHAR)) : NULL; }
float Character::size_radius() { logf("size_radius(%s) ", nm(this)); return mr_f(0.1f, 1.5f); }
bool Character::get_attack_range(float *out)
{
    logf("get_attack_range(%s,%s) ", nm(this), nm(out));
    *out = mr_f(0.5f, 12.0f);
    return mr_b(45);
}
int Character::get_team() { logf("team(%s) ", nm(this)); return team; }
bool Character::has_status(int s) { logf("has_status(%s,%d) ", nm(this), s); return mr_b(15); }
bool Character::status_active(int s) { logf("status_active(%s,%d) ", nm(this), s); return mr_b(12); }
int Character::get_max_stat(int s) { logf("max_stat(%s,%d) ", nm(this), s); return 1 + mr_in(150); }
bool Character::can_cast_spell(int s) { logf("can_cast(%s,%d) ", nm(this), s); return mr_b(70); }
bool Character::is_badly_hurt() { logf("badly_hurt(%s) ", nm(this)); return mr_b(30); }
move_info *Character::find_move(int cat, int id) { logf("find_move(%s,%d,%d) ", nm(this), cat, id); return mr_b(70) ? &moves[mr_in(NMOVE)] : NULL; }
int Character::play_move(int m, float speed, bool keep, bool clear, bool held)
{
    logf("play_move(%s,%d,%08x,%d,%d,%d) ", nm(this), m, fb(speed), keep, clear, held);
    return mr_in(5) - 1;
}
bool Character::move_finished(int m) { logf("move_finished(%s,%d) ", nm(this), m); return mr_b(30); }
int Character::move_trigger_fired(int t, bool latch) { logf("trigger(%s,%d,%d) ", nm(this), t, latch); return mr_in(3) - 1; }
move_info *Character::get_current_move()
{
    logf("cur_move(%s) ", nm(this));
    return (allow_null_move && mr_b(40)) ? NULL : &moves[mr_in(NMOVE)];
}
float Character::move_progress(int m) { logf("move_progress(%s,%d) ", nm(this), m); return mr_f(0.0f, 1.0f); }
void Character::set_6ac(float v) { logf("set_6ac(%s,%08x) ", nm(this), fb(v)); }
int Character::is_moving() { logf("is_moving(%s) ", nm(this)); return mr_in(3) - 1; }
bool Character::is_rider() { logf("is_rider(%s) ", nm(this)); return mr_b(30); }
float Character::get_resistance(int t) { logf("resistance(%s,%d) ", nm(this), t); return mr_b(20) ? 0.0f : mr_f(-0.2f, 1.0f); }
bool living_combat::is_busy() { logf("busy(%s) ", nm(this)); return mr_b(40); }
bool living_combat::update(int m) { logf("combat_update(%s,%d) ", nm(this), m); return mr_b(50); }
float living_combat::attack_rating() { logf("rating(%s) ", nm(this)); return mr_f(0.25f, 40.0f); }
vector3 character_instance::sum_root_velocity()
{
    logf("root_velocity(%s) ", nm(this));
    vector3 v;
    float s = mr_b(50) ? 0.05f : 1.0f;
    v.x = mr_f(-s, s); v.y = mr_f(-s, s); v.z = mr_f(-s, s);
    return v;
}
void character_instance::get_bone_world_transform(int bone, matrix *io, vector3 *ip, matrix *oo, vector3 *op)
{
    logf("bone(%s,%d,%s,%s) ", nm(this), bone, nm(io), nm(ip));
    memset(oo, 0, sizeof *oo);
    op->x = ip->x + mr_f(-1, 1); op->y = ip->y + mr_f(0, 2); op->z = ip->z + mr_f(-1, 1);
}
// ai_state
int ai_state::set_mode(int m, int s) { logf("set_mode(%s,%d,%d) ", nm(this), m, s); mode = m; submode = s; return mr_in(2); }
void ai_state::go_idle() { logf("go_idle(%s) ", nm(this)); mode = 1; submode = -1; }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    logf("goal_find(%s,%d,%d,%d,%d,%d,%s,%d,%d) ", nm(this), mask, type, a, b, c, nm(d), e, f);
    return mr_b(55) ? -1 : mr_in(5);
}
bool ai_state::goal_remove(int slot) { logf("goal_remove(%s,%d) ", nm(this), slot); return mr_b(50); }
int ai_state::get_combat_style() { logf("style(%s) ", nm(this)); return mr_in(6); }
int ai_state::count_engaged_attackers(bool ig) { logf("engaged(%s,%d) ", nm(this), ig); return mr_in(4); }
void ai_state::predict_owner_position(vector3 *out, float dt)
{
    logf("predict(%s,%08x) ", nm(this), fb(dt));
    out->x = owner->pos.x + mr_f(-3, 3); out->y = owner->pos.y + mr_f(-1, 1); out->z = owner->pos.z + mr_f(-3, 3);
}
void ai_state::attack_slot_direction(vector3 *out, int slot)
{
    logf("slot_dir(%s,%d) ", nm(this), slot);
    switch (slot) {
    case 0: out->x = 1.0f;       out->y = 0.0f; out->z = 0.0f;       break;
    case 1: out->x = 0.3090169f; out->y = 0.0f; out->z = 0.9510565f; break;
    case 2: out->x = -0.8090169f; out->y = 0.0f; out->z = 0.5877852f; break;
    case 3: out->x = -0.8090169f; out->y = 0.0f; out->z = -0.5877852f; break;
    case 4: out->x = 0.3090169f; out->y = 0.0f; out->z = -0.9510565f; break;
    }
}
int ai_state::pick_attack_slot(Character *a) { logf("pick_slot(%s,%s) ", nm(this), nm(a)); return mr_in(5); }
void ai_state::claim_attack_slot(Character *self, Character *attacker, int ms, int slot)
{
    logf("claim(%s,%s,%s,%d,%d) ", nm(this), nm(self), nm(attacker), ms, slot);
}
ai_path *ai_state::path_find_new(vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    logf("path_find_new(%s,%s,%d,%s,%d,%d,%08x) ", nm(this), vs(from), fl, vs(to), tl, size, fb(bias));
    path = mock_path();
    return path;
}
bool ai_state::follow_path(float speed) { logf("follow_path(%s,%08x) ", nm(this), fb(speed)); return mr_b(60); }
bool ai_state::turn_towards(vector3 *p, bool r) { logf("turn(%s,%s,%d) ", nm(this), vs(p), r); return mr_b(40); }
bool ai_state::is_disabled_any() { logf("disabled(%s) ", nm(this)); return mr_b(30); }
void ai_state::go_mount_idle() { logf("mount_idle(%s) ", nm(this)); }
void ai_state::boss_get_move_range(float *mn, float *mx)
{
    logf("move_range(%s,%s,%s) ", nm(this), nm(mn), nm(mx));
    if (mr_b(50)) {
        *mx = mr_f(1.0f, 10.0f);
        *mn = mr_f(0.0f, 1.0f);
        attack_range = *mx;
    }
}
int ai_state::boss_get_attack_move_id() { logf("attack_move_id(%s) ", nm(this)); return mr_in(4) - 1; }
int ai_state::add_attack(Character *t, int pr) { logf("add_attack(%s,%s,%d) ", nm(this), nm(t), pr); return mr_in(3) - 1; }
bool ai_state::is_mode(int m, int s) { logf("is_mode(%s,%d,%d) ", nm(this), m, s); return mode == m && (s == -1 || submode == s); }
void ai_state::process_goals() { logf("process_goals(%s) ", nm(this)); }
int ai_state::goal_do_cast_at_target(int spell, int t) { logf("goal_cast(%s,%d,%d) ", nm(this), spell, t); return mr_in(3) - 1; }
bool ai_state::is_attacking() { logf("is_attacking(%s) ", nm(this)); return mr_b(70); }
int ai_state::count_attackers() { logf("count_attackers(%s) ", nm(this)); return mr_b(65) ? 0 : 1 + mr_in(3); }
int ai_state::add_cast_spell(int s, int pr) { logf("add_cast_spell(%s,%d,%d) ", nm(this), s, pr); return mr_in(5); }
int ai_state::add_cast_at_target(int s, Character *t, int pr) { logf("add_cast_at(%s,%d,%s,%d) ", nm(this), s, nm(t), pr); return mr_in(5); }
void ai_state::retaliate_on_hit(int a) { logf("retaliate(%s,%d) ", nm(this), a); }
void ai_state::boss_ai_frame() { logf("boss_ai_frame(%s) ", nm(this)); }
void ai_state::goals_remove_type1() { logf("goals_remove_type1(%s) ", nm(this)); }
// GameTimer
GameTimer::GameTimer() { value = -1; }
void GameTimer::SetTimeout(int ms) { logf("t_set(%s,%d) ", nm(this), ms); value = ms; }
bool GameTimer::elapsed() { logf("t_elapsed(%s) ", nm(this)); return mr_b(55); }
bool GameTimer::valid() { logf("t_valid(%s) ", nm(this)); return mr_b(60); }
int GameTimer::GetElapsedTime()
{
    logf("t_el(%s) ", nm(this));
    int k = mr_in(4);
    return k == 0 ? mr_in(500) : k == 1 ? 250 + mr_in(300) : k == 2 ? 400 + mr_in(800) : mr_in(9000) - 200;
}
int GameTimer::GetRemainingTime() { logf("t_rem(%s) ", nm(this)); return mr_in(4000); }
// free functions
bool character_is_locally_controlled(Character *c) { logf("local(%s) ", nm(c)); return mr_b(70); }
void mp_send_character_walk(Character *c, bool a) { logf("mp_walk(%s,%d) ", nm(c), a); }
int pf_trace_edge_crossings(const vector3 *p, int layer, vector3 dest) { logf("trace%s%d%s ", vs(p), layer, vs(&dest)); return mr_in(3); }
int character_target_point_count(Character *c) { logf("target_points(%s) ", nm(c)); return mr_b(65) ? 0 : 1 + mr_in(2); }
obj *obj_from_handle(int h)
{
    logf("ofh(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
Character *living_from_handle(int h)
{
    logf("lfh(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
float distance(const vector3 *a, const vector3 *b)
{
    logf("distance%s%s ", vs(a), vs(b));
    double x = a->x - b->x, y = a->y - b->y, z = a->z - b->z;
    return (float)sqrt(x * x + y * y + z * z);
}
bool pf_point_is_navigable(const vector3 *p, int size, int layer) { logf("navigable%s%d,%d ", vs(p), size, layer); return mr_b(70); }
void vector2::from_xz(const vector3 *v) { logf("from_xz%s ", vs(v)); x = v->x; y = v->z; }
bool pf_straight_walk_clear(const vector2 *a, int al, const vector2 *b, int bl, int flags)
{
    logf("walk(%08x %08x,%d,%08x %08x,%d,%d) ", fb(a->x), fb(a->y), al, fb(b->x), fb(b->y), bl, flags);
    return mr_b(70);
}
ai_path *ai_path_node_create_b(vector3 pos, int layer, ai_path *next)
{
    logf("node_create%s%d,%s ", vs(&pos), layer, nm(next));
    if (!mr_b(80))
        return NULL;
    ai_path *n = &paths[mr_in(NPATH)];
    n->pos = pos;
    n->layer = layer;
    n->next = next;
    return n;
}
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
bool pf_find_nearest_navigable_point(vector3 *p, int size, int layer)
{
    logf("nearest_nav%s%d,%d ", vs(p), size, layer);
    p->x += mr_f(-0.5f, 0.5f);
    return mr_b(80);
}
bool boss_stage_attack_enabled_dispatch(int species, int i) { logf("stage_attack(%d,%d) ", species, i); return mr_b(60); }
float frand() { logf("frand() "); return mr_f(0.0f, 1.0f); }
float frand_range(float lo, float hi) { logf("frand_range(%08x,%08x) ", fb(lo), fb(hi)); return lo + mr_f(0.0f, 1.0f) * (hi - lo); }
float spell_target_value(Character *c, int s) { logf("target_value(%s,%d) ", nm(c), s); return mr_b(15) ? 0.0f : mr_f(0.0f, 1.2f); }
int fx_count_spells_1a_1d_4e() { logf("fx_count() "); return mr_in(2); }
int cast_effect_track_count() { logf("cast_effects() "); return mr_b(80) ? mr_in(3) : 3; }
bool species_is_boss_b(int s) { logf("boss_b(%d) ", s); return mr_b(30); }

// ---- the public names: the C++ bodies (so the C++ side runs C++ only) ----
#define REF(p) static_cast<ai_state_ac_cpp *>(p)
bool ai_state::within_attack_radius(float d) { return REF(this)->cpp_within_attack_radius(d); }
bool ai_state::approach_random_offset(Character *t) { return REF(this)->cpp_approach_random_offset(t); }
bool ai_state::approach_target_point(Character *t) { return REF(this)->cpp_approach_target_point(t); }
bool ai_state::approach_attack_slot(Character *t) { return REF(this)->cpp_approach_attack_slot(t); }
bool ai_state::combat_start_approach(Character *t, bool r) { return REF(this)->cpp_combat_start_approach(t, r); }
bool ai_state::combat_approach(Character *t) { return REF(this)->cpp_combat_approach(t); }
bool ai_state::combat_toggle_ready_stance() { return REF(this)->cpp_combat_toggle_ready_stance(); }
int ai_state::chase_target_until_in_range(Character *t, float r) { return REF(this)->cpp_chase_target_until_in_range(t, r); }
void ai_state::combat_close_in(Character *t) { REF(this)->cpp_combat_close_in(t); }
bool ai_state::combat_face_target(Character *t) { return REF(this)->cpp_combat_face_target(t); }
void ai_state::combat_melee_attack(Character *t) { REF(this)->cpp_combat_melee_attack(t); }
void ai_state::combat_ranged_attack(Character *t) { REF(this)->cpp_combat_ranged_attack(t); }
void ai_state::combat_follow_and_strike(Character *t) { REF(this)->cpp_combat_follow_and_strike(t); }
void ai_state::combat_close_strike(Character *t) { REF(this)->cpp_combat_close_strike(t); }
float ai_score_support_targets(boss_target *l, int n, int h, int c) { return cpp_ai_score_support_targets(l, n, h, c); }
int ai_state::choose_support_spell(boss_target *l, int n, boss_target **o) { return REF(this)->cpp_choose_support_spell(l, n, o); }
void ai_state::rate_spell_targets(int s, boss_target *t, ai_spell_choice *o, int *n, float *tot) { REF(this)->cpp_rate_spell_targets(s, t, o, n, tot); }
int ai_state::consider_blind_or_silence(boss_target *l, int n, boss_target **o) { return REF(this)->cpp_consider_blind_or_silence(l, n, o); }
int ai_state::consider_area_spell(int s, boss_target *l, int n) { return REF(this)->cpp_consider_area_spell(s, l, n); }
int ai_state::consider_power_leech(boss_target *l, int n, boss_target *c) { return REF(this)->cpp_consider_power_leech(l, n, c); }
int ai_state::consider_death(boss_target *l, int n, boss_target *c) { return REF(this)->cpp_consider_death(l, n, c); }
int ai_state::consider_poison(boss_target *l, int n, boss_target *c) { return REF(this)->cpp_consider_poison(l, n, c); }
int ai_state::consider_jade_beam(boss_target *l, int n, boss_target *c) { return REF(this)->cpp_consider_jade_beam(l, n, c); }
int ai_state::consider_life_drain(boss_target *l, int n, boss_target *c) { return REF(this)->cpp_consider_life_drain(l, n, c); }
int ai_state::choose_offensive_spell(boss_target *l, int n, boss_target **o) { return REF(this)->cpp_choose_offensive_spell(l, n, o); }
void ai_state::combat_cast_frame(Character *t) { REF(this)->cpp_combat_cast_frame(t); }
void ai_state::alert_guards_of_target(Character *a) { REF(this)->cpp_alert_guards_of_target(a); }
void ai_state::mode_combat_frame() { REF(this)->cpp_mode_combat_frame(); }

// ---- building a world ----
static void rand_vec(vector3 *v, float r) { v->x = wr_f(-r, r); v->y = wr_f(-r * 0.2f, r * 0.2f); v->z = wr_f(-r, r); }
static int rand_handle() { return wr_in(8) == 0 ? -1 : 100 + wr_in(NCHAR + 1); }   // 106: no such character
static const int spells_used[] = { 0, 1, 4, 6, 7, 8, 0xc, 0xd, 0xf, 0x11, 0x18, 0x19, 0x1a, 0x1c, 0x1e, 0x20, 0x21, 0x22, 0x24, 0x25 };
static int rand_spell() { return spells_used[wr_in((int)(sizeof spells_used / sizeof spells_used[0]))]; }

static void build_world()
{
    static const int types[] = { 7, 7, 9, 5, 5, 4, 1 };
    static const unsigned flag_bits[] = { 0x1, 0x2, 0x8, 0x40, 0x80, 0x400 };
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(groups, 0, sizeof groups);
    memset(paths, 0, sizeof paths);
    memset(moves, 0, sizeof moves);
    memset(list_buf, 0, sizeof list_buf);
    memset(choice_buf, 0, sizeof choice_buf);
    static const int move_ids[] = { 0x23, 0x24, 0x25, 0x26, 5 };
    for (int i = 0; i < NMOVE; i++)
        moves[i].id = move_ids[wr_in(5)];
    for (int i = 0; i < NINFO; i++) {
        char_info *in = (char_info *)infos[i].bytes;
        static const int species[] = { 0, 0, 0x57, 0xc1, 0xca, 0x09, 0xb9 };
        in->species = species[wr_in(7)];
        in->attack_radius = wr_f(0.2f, 4.0f);
        in->size = wr_in(4);
        in->num_target_points = wr_in(3) == 0 ? (short)(1 + wr_in(3)) : 0;
        for (int k = 0; k < 8; k++)
            in->target_points[k] = (short)wr_in(30);
        in->fov_range = wr_f(5.0f, 60.0f);
        in->intelligence = wr_f(0.0f, 1.0f);
    }
    Character *prev = &living_list;
    for (int i = 0; i < NCHAR; i++) {
        Character *c = ch(i);
        c->type = types[wr_in(7)];
        unsigned f = 0;
        for (unsigned b : flag_bits)
            if (wr_in(4) == 0)
                f |= b;
        c->flags = f;
        c->obj_flags = wr_in(5) ? 1 : 0;
        c->hp = wr_f(1.0f, 150.0f);
        c->ap = (short)(wr_in(6) == 0 ? 0 : wr_in(60));
        c->level = (short)wr_in(4);
        c->_unk690 = (short)wr_in(7);
        c->anim_stand = wr_in(3);
        c->anim_ready = wr_in(3);
        c->prop_tag = wr_in(3);
        c->default_prop_tag = wr_in(3);
        c->stance_blend = wr_f(0.0f, 1.0f);
        rand_vec(&c->pos, 8.0f);
        rand_vec(&c->centre_offset, 0.5f);
        c->handle = 100 + i;
        c->team = wr_in(3);
        c->info = (char_info *)infos[wr_in(NINFO)].bytes;
        c->layer = wr_in(3);
        c->forward_speed = wr_in(3) == 0 ? 0.0f : wr_f(0.0f, 3.0f);
        c->instance = (character_instance *)instances[i];
        ai_state *a = &c->ai;
        a->owner = c;
        a->mode = 3;
        static const int subs[] = { 0x0e, 0x0f, 0x10, 0x11, 0x15, 0x16, 0x17, 0x22, 0x3f, -1 };
        a->submode = subs[wr_in(10)];
        a->combat_style = wr_in(6);
        static const unsigned aflags[] = { 2, 4, 0x10, 0x20, 0x80, 0x100, 0x10000000, 0x80000000 };
        unsigned af = 0;
        for (unsigned b : aflags)
            if (wr_in(4) == 0)
                af |= b;
        a->flags = af;
        a->target = rand_handle();
        a->prev_target = rand_handle();
        a->_unk7c = wr_in(5) - 1 < 0 ? -1 : wr_in(3);
        a->_unk88 = rand_spell();
        a->mode_target = wr_in(3) == 0 ? rand_spell() : -1;
        a->priority = wr_in(1000);
        a->attack_range = wr_f(0.0f, 4.0f);
        a->emerge_move = wr_in(5) - 1;
        for (int k = 0; k < 5; k++)
            a->attackers[k].handle = rand_handle();
        for (int k = 0; k < 8; k++)
            a->attack_point_users[k] = wr_in(2) ? -1 : rand_handle();
        a->path = wr_in(2) ? &paths[wr_in(NPATH)] : NULL;
        prev->live_next = c;
        prev = c;
    }
    prev->live_next = &living_list;
    for (int g = 0; g < NGROUP; g++) {
        groups[g].count = wr_in(7);
        for (int k = 0; k < 6; k++)
            groups[g].members[k] = 100 + wr_in(NCHAR + 1);
        groups[g].num_enemies = wr_in(11);
        for (int k = 0; k < 10; k++)
            groups[g].enemies[k] = rand_handle();
    }
    for (int i = 0; i < NCHAR; i++) {
        int k = wr_in(4);
        ch(i)->ai.group = k < 2 ? &groups[0] : k == 2 ? &groups[1] : NULL;
        if (ch(i)->type == 7 && !ch(i)->ai.group)   // party members are always grouped (combat_cast_frame reads group)
            ch(i)->ai.group = &groups[0];
    }
    for (int i = 0; i < NPATH; i++) {
        rand_vec(&paths[i].pos, 8.0f);
        rand_vec(&paths[i].dir, 1.0f);
        paths[i].flags = wr_in(4);
    }
    for (int s : spells_used) {
        spells[s].cost = wr_f(0.0f, 30.0f);
        spells[s].distance = wr_f(2.0f, 30.0f);
        spells[s].ai_recovery_time = (short)(1 + wr_in(20));
    }
    for (int i = 0; i < NLIST; i++) {
        list_buf[i].character = ch(wr_in(NCHAR));
        list_buf[i].dist = wr_f(0.0f, 30.0f);
        list_buf[i].score = wr_f(0.0f, 2.0f);
        list_buf[i].flags = wr_() & 0xfff;
    }
    cur_character = wr_in(4) ? ch(wr_in(NCHAR)) : NULL;
    static const int gflags[] = { 0, 0, 0, 0, 2, 0x20 };
    game_flags = gflags[wr_in(6)];
    local_player.flags = wr_in(2);
    mp_local_player = wr_in(4) ? &local_player : NULL;
    world_mouse_target_handle = 100 + wr_in(NCHAR + 1);
    titus_turn_lock = wr_in(2) != 0;
    ai_move_flags = wr_() & 0xff;
    ai_follow_target = NULL;
    ai_combat_frames_watched = wr_in(100);
    memset(&ai_combat_aim_point, 0, sizeof ai_combat_aim_point);
}

// ---- the state compared after each side ----
struct world_state {
    char_slot c[NCHAR];
    info_slot i[NINFO];
    ai_group g[NGROUP];
    ai_path p[NPATH];
    move_info m[NMOVE];
    spell_info sp[MAX_SPELLS];
    boss_target l[NLIST];
    ai_spell_choice ch[NCHOICE];
    boss_target *out;
    int count;
    float total;
    vector3 aim;
    unsigned move_flags;
    Character *follow;
    int frames;
    bool titus_lock;
    long long ret;
};
static boss_target *out_ptr;
static int count_v;
static float total_v;
static void save(world_state *s, long long ret)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->g, groups, sizeof groups);
    memcpy(s->p, paths, sizeof paths);
    memcpy(s->m, moves, sizeof moves);
    memcpy(s->sp, spells, sizeof s->sp);
    memcpy(s->l, list_buf, sizeof list_buf);
    memcpy(s->ch, choice_buf, sizeof choice_buf);
    s->out = out_ptr;
    s->count = count_v;
    s->total = total_v;
    s->aim = ai_combat_aim_point;
    s->move_flags = ai_move_flags;
    s->follow = ai_follow_target;
    s->frames = ai_combat_frames_watched;
    s->titus_lock = titus_turn_lock;
    s->ret = ret;
}
static void restore(const world_state *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(groups, s->g, sizeof groups);
    memcpy(paths, s->p, sizeof paths);
    memcpy(moves, s->m, sizeof moves);
    memcpy(spells, s->sp, sizeof s->sp);
    memcpy(list_buf, s->l, sizeof list_buf);
    memcpy(choice_buf, s->ch, sizeof choice_buf);
    out_ptr = s->out;
    count_v = s->count;
    total_v = s->total;
    ai_combat_aim_point = s->aim;
    ai_move_flags = s->move_flags;
    ai_follow_target = s->follow;
    ai_combat_frames_watched = s->frames;
    titus_turn_lock = s->titus_lock;
}

// ---- one call of function f, on one side ----
enum { NFUNC = 28 };
static const char *const names[NFUNC] = {
    "within_attack_radius", "approach_random_offset", "approach_target_point", "approach_attack_slot",
    "combat_start_approach", "combat_approach", "combat_toggle_ready_stance", "chase_target_until_in_range",
    "combat_close_in", "combat_face_target", "combat_melee_attack", "combat_ranged_attack", "combat_follow_and_strike",
    "combat_close_strike", "ai_score_support_targets", "choose_support_spell", "rate_spell_targets",
    "consider_blind_or_silence", "consider_area_spell", "consider_power_leech", "consider_death", "consider_poison",
    "consider_jade_beam", "consider_life_drain", "choose_offensive_spell", "combat_cast_frame", "alert_guards_of_target",
    "mode_combat_frame",
};
struct args {
    int self, other, n, k, spell, i1;
    float f;
    bool b, null_target;
};
static long long fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static long long run(int f, const args &a, bool rust)
{
    Character *me = ch(a.self), *ot = ch(a.other);
    ai_state *s = &me->ai;
    ai_state_ac_cpp *cs = static_cast<ai_state_ac_cpp *>(s);
    Character *tn = a.null_target ? NULL : ot;
    boss_target *l = list_buf;
    allow_null_move = f != 6 && f != 27;   // the stance change reads the current move after a trigger fired
    // The original's crash kept out of the test (src/rust/notes/ai_combat.md, "Undefined behaviour"): with ten records
    // and the target not among them choose_offensive_spell rates through a null record. Ten records here always hold
    // the target; the party's enemy list (combat_cast_frame) holds at most nine.
    for (int k = 0; k < NCHAR; k++)
        if (ch(k)->type == 7 && ch(k)->ai.group && ch(k)->ai.group->num_enemies > 9)
            ch(k)->ai.group->num_enemies = 9;
    if (f == 24 && a.n == 10) {
        for (int k = 0; k < NCHAR; k++)
            if (ch(k)->handle == s->target)
                l[0].character = ch(k);
        if (!living_from_handle(s->target))
            s->target = l[0].character->handle;
        log_len = 0;
    }
    if ((f == 25 || f == 27) && a.i1 == 3) {
        // The healer branch's overrun: ten live enemies of a party target's group, none of them the owner.
        ot->type = 7;
        ot->ai.group = &groups[1];
        groups[1].num_enemies = 10;
        for (int k = 0; k < 10; k++)
            groups[1].enemies[k] = ch((a.self + 1 + k % (NCHAR - 1)) % NCHAR)->handle;
        me->type = 5;
        s->target = ot->handle;
    }
    // Steering toward the deep paths, in half the cases (the same on both sides: done before each side's call).
    if (a.i1 >= 2) {
        if (f == 3) {
            // approach_attack_slot's slot pass: no attack points, some free slots.
            ((char_info *)ot->info)->num_target_points = 0;
            for (int k = 0; k < 5; k++)
                if (k & 1)
                    ot->ai.attackers[k].handle = -1;
        }
        if (f == 15 || f == 14) {
            // choose_support_spell: hurt records (HP fraction below one half needs hp small against max).
            for (int k = 0; k < a.n; k++)
                l[k].character->hp = (float)(1 + k);
        }
        if (f == 25 || f == 27) {
            // combat_cast_frame's spell branches: no give-up flags, a caster's style.
            s->flags &= ~4u;
            s->mode_target = -1;
            game_flags &= ~2;
            if (cur_character == me)
                cur_character = ot;
            if (f == 27)
                s->submode = 0x15;
        }
        if (f == 6) {
            // the stance change: different stand and ready animations.
            me->anim_ready = me->anim_stand + 1;
        }
    }
    switch (f) {
    case 0: return rust ? rs_ac_within_attack_radius(s, a.f) : cs->cpp_within_attack_radius(a.f);
    case 1: return rust ? rs_ac_approach_random_offset(s, ot) : cs->cpp_approach_random_offset(ot);
    case 2: return rust ? rs_ac_approach_target_point(s, ot) : cs->cpp_approach_target_point(ot);
    case 3: return rust ? rs_ac_approach_attack_slot(s, ot) : cs->cpp_approach_attack_slot(ot);
    case 4: return rust ? rs_ac_combat_start_approach(s, ot, a.b) : cs->cpp_combat_start_approach(ot, a.b);
    case 5: return rust ? rs_ac_combat_approach(s, tn) : cs->cpp_combat_approach(tn);
    case 6: return rust ? rs_ac_combat_toggle_ready_stance(s) : cs->cpp_combat_toggle_ready_stance();
    case 7: return rust ? rs_ac_chase_target_until_in_range(s, tn, a.f) : cs->cpp_chase_target_until_in_range(tn, a.f);
    case 8: rust ? rs_ac_combat_close_in(s, tn) : cs->cpp_combat_close_in(tn); return 0;
    case 9: return rust ? rs_ac_combat_face_target(s, ot) : cs->cpp_combat_face_target(ot);
    case 10: rust ? rs_ac_combat_melee_attack(s, ot) : cs->cpp_combat_melee_attack(ot); return 0;
    case 11: rust ? rs_ac_combat_ranged_attack(s, ot) : cs->cpp_combat_ranged_attack(ot); return 0;
    case 12: rust ? rs_ac_combat_follow_and_strike(s, ot) : cs->cpp_combat_follow_and_strike(ot); return 0;
    case 13: rust ? rs_ac_combat_close_strike(s, ot) : cs->cpp_combat_close_strike(ot); return 0;
    case 14:
        return fbits(rust ? rs_ac_ai_score_support_targets(l, a.n, a.b, a.k & 1) : cpp_ai_score_support_targets(l, a.n, a.b, a.k & 1));
    case 15: return rust ? rs_ac_choose_support_spell(s, l, a.n, &out_ptr) : cs->cpp_choose_support_spell(l, a.n, &out_ptr);
    case 16:
        count_v = a.k % 30;
        total_v = a.f;
        rust ? rs_ac_rate_spell_targets(s, a.spell, &l[a.k % NLIST], choice_buf, &count_v, &total_v)
             : cs->cpp_rate_spell_targets(a.spell, &l[a.k % NLIST], choice_buf, &count_v, &total_v);
        return 0;
    case 17: return rust ? rs_ac_consider_blind_or_silence(s, l, a.n, &out_ptr) : cs->cpp_consider_blind_or_silence(l, a.n, &out_ptr);
    case 18: return rust ? rs_ac_consider_area_spell(s, a.spell, l, a.n) : cs->cpp_consider_area_spell(a.spell, l, a.n);
    case 19: return rust ? rs_ac_consider_power_leech(s, l, a.n, l) : cs->cpp_consider_power_leech(l, a.n, l);
    case 20: return rust ? rs_ac_consider_death(s, l, a.n, l) : cs->cpp_consider_death(l, a.n, l);
    case 21: return rust ? rs_ac_consider_poison(s, l, a.n, l) : cs->cpp_consider_poison(l, a.n, l);
    case 22: return rust ? rs_ac_consider_jade_beam(s, l, a.n, l) : cs->cpp_consider_jade_beam(l, a.n, l);
    case 23: return rust ? rs_ac_consider_life_drain(s, l, a.n, l) : cs->cpp_consider_life_drain(l, a.n, l);
    case 24:
        out_ptr = NULL;
        return rust ? rs_ac_choose_offensive_spell(s, l, a.n, &out_ptr) : cs->cpp_choose_offensive_spell(l, a.n, &out_ptr);
    case 25: rust ? rs_ac_combat_cast_frame(s, ot) : cs->cpp_combat_cast_frame(ot); return 0;
    case 26: rust ? rs_ac_alert_guards_of_target(s, ot) : cs->cpp_alert_guards_of_target(ot); return 0;
    case 27: rust ? rs_ac_mode_combat_frame(s) : cs->cpp_mode_combat_frame(); return 0;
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
    const bool trace = getenv("AI_COMBAT_DIFFTEST_TRACE") != NULL;   // names each case on stderr (a crash names its case)
    world_rng = seed * 0x9e3779b97f4a7c15ull + 1;
    for (long n = 0; n < cases; n++) {
        build_world();
        int f = (int)(n % NFUNC);
        args a;
        a.self = wr_in(NCHAR);
        a.other = wr_in(NCHAR);
        a.n = wr_in(NLIST);           // at most 10 records: the eleventh is the one choose_offensive_spell may append
        a.k = wr_in(1000);
        a.spell = rand_spell();
        a.i1 = wr_in(4);
        a.f = wr_f(0.0f, 8.0f);
        a.b = wr_in(2) != 0;
        a.null_target = wr_in(10) == 0;
        out_ptr = wr_in(3) ? NULL : &list_buf[wr_in(NLIST)];
        count_v = 0;
        total_v = 0.0f;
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
                    log_cpp[len_cpp] = 0;
                    call_log[log_len] = 0;
                    size_t k = 0;
                    while (k < len_cpp && k < log_len && log_cpp[k] == call_log[k])
                        k++;
                    size_t from = k > 200 ? k - 200 : 0;
                    printf("  first difference at %zu\n  cpp: %.500s\n  rs:  %.500s\n", k, log_cpp + from, call_log + from);
                } else if (!strcmp(what, "state")) {
                    const unsigned char *x = (const unsigned char *)&after_cpp, *y = (const unsigned char *)&after_rs;
                    for (size_t k = 0; k < sizeof after_cpp; k++)
                        if (x[k] != y[k]) {
                            printf("  first byte %zu (chars end at %zu, infos at %zu): cpp %02x rs %02x\n", k, sizeof chars,
                                   sizeof chars + sizeof infos, x[k], y[k]);
                            break;
                        }
                } else {
                    printf("  cpp %lld rs %lld\n", r1, r2);
                }
            }
        }
        restore(&before);
    }
    printf("ai_combat difftest: %ld cases, seed %llu: %ld differences\n", cases, (unsigned long long)seed, total);
    for (int f = 0; f < NFUNC; f++)
        printf("  %-28s %ld calls %ld differences\n", names[f], calls[f], diffs[f]);
    return total ? 1 : 0;
}
