// The differential test of the Rust port's ai_think module (2026-12-13, round 2: src/rust/notes/ai_think.md;
// tools/rust-ai_think-difftest.mjs builds and runs it). Not original code, no game files.
//
// The unit is AI glue over C++ objects: nearly every function calls into other units (set_mode, the path finder, the
// goals, the timers). So every one of its 32 ported functions is tested here on stand-ins: each case builds a random
// world of six fake characters (zeroed Character records with random type, flags, HP, positions, orientations,
// handles, char_info records, AI fields, groups, attacker slots and goal targets, linked into living_list), random
// globals (cur_character, party_leader, game_flags, combat_mode, mp_local_player, the mouse target), then calls one
// function on the C++ reference body (cpp_<name>, game/unnamed_ai_think_0x4b5140.cpp compiled with RUST_AI_THINK)
// and, from the same start, on the Rust export (rs_<name>). The game functions they call are mocks below: each logs
// its arguments (characters by index, vectors by their bits) and answers from the world or from a mock generator that
// restarts at the same seed for both sides, so the same call sequence gets the same answers. Compared: the return
// value, the out-parameters, every byte of the six characters, their char_info records, the two groups, the fake path
// nodes, the formation globals, the AI profiler, and the ordered call log. Exit code 0 when nothing differs.
//
// Limits (src/rust/notes/ai_think.md): the mocks are not the game (a mock answers at random where the game would
// compute), so this proves that the Rust makes the same calls with the same arguments and writes the same state as
// the C++ for the same answers, not that the answers are the game's; that is the repeatable runs' part.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/ai_think_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/objects/objects.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multispell.h"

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
enum { NCHAR = 6, NINFO = 3, NGROUP = 2, NPATH = 4 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static char_slot chars[NCHAR];
static info_slot infos[NINFO];
static ai_group groups[NGROUP];
static ai_path paths[NPATH];
static unsigned char instances[NCHAR][64];
static unsigned char players[NCHAR + 1][sizeof(Player)];
static mp_player local_player, other_player;
static Character *ch(int i) { return (Character *)chars[i].bytes; }

// A pointer by name: c<i>+off (a character), i<i>+off (a char_info), g<i>, p<i> (a fake path node), inst<i>, L (the
// list), 0, or x (anything else: a local or a static, whose address differs between the two sides).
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
        if (p == &groups[i]) {
            snprintf(b, 32, "g%d", i);
            return b;
        }
    for (int i = 0; i < NPATH; i++)
        if (p == &paths[i]) {
            snprintf(b, 32, "p%d", i);
            return b;
        }
    for (int i = 0; i < NCHAR; i++)
        if (p == instances[i]) {
            snprintf(b, 32, "inst%d", i);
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
static ai_path *mock_path() { return mr_b(70) ? &paths[mr_in(NPATH)] : NULL; }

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
float distance_squared(const vector3 *a, const vector3 *b)
{
    logf("distance_squared%s%s ", vs(a), vs(b));
    double x = a->x - b->x, y = a->y - b->y, z = a->z - b->z;
    return (float)(x * x + y * y + z * z);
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
float vector3::normalize_length()
{
    logf("normalize_length%s ", vs(this));
    float l = (float)sqrt((double)x * x + (double)y * y + (double)z * z);
    x /= l; y /= l; z /= l;
    return l;
}
bool species_is_boss_b(int species) { logf("boss_b(%d) ", species); return mr_b(20); }
bool ai_state::is_mode(int m, int s)
{
    logf("is_mode(%s,%d,%d) ", nm(this), m, s);
    return mode == m && (s == -1 || submode == s);
}
bool Character::is_enemy(Character *c) { logf("is_enemy(%s,%s) ", nm(this), nm(c)); return mr_b(75); }
bool Character::has_status(int s) { logf("has_status(%s,%d) ", nm(this), s); return mr_b(25); }
float Character::status_value(int s) { logf("status_value(%s,%d) ", nm(this), s); return mr_f(-1.0f, 1.0f); }
float Character::get_skill(int s) { logf("get_skill(%s,%d) ", nm(this), s); return mr_f(0.0f, 1.0f); }
bool cutscene_script_is_active() { logf("cutscene() "); return mr_b(10); }
bool Character::has_line_of_sight_to(Character *t) { logf("los(%s,%s) ", nm(this), nm(t)); return mr_b(80); }
int ai_state::count_engaged_attackers(bool ig) { logf("engaged(%s,%d) ", nm(this), ig); return mr_in(4); }
float living_combat::attack_rating() { logf("rating(%s) ", nm(this)); return mr_f(0.25f, 2.0f); }
int ai_state::get_combat_style() { logf("style(%s) ", nm(this)); return mr_in(6); }
bool luminar_can_switch_target() { logf("luminar_switch() "); return mr_b(50); }
bool character_is_locally_controlled(Character *c) { logf("local(%s) ", nm(c)); return mr_b(60); }
int ai_state::add_attack(Character *t, int pr) { logf("add_attack(%s,%s,%d) ", nm(this), nm(t), pr); return mr_in(3) - 1; }
bool living_combat::has_weapon_skill() { logf("weapon_skill(%s) ", nm(this)); return mr_b(85); }
int Character::get_team() { logf("team(%s) ", nm(this)); return team; }
bool ai_state::path_get_destination(vector3 *out)
{
    logf("path_dest(%s) ", nm(this));
    if (!mr_b(60))
        return false;
    out->x = owner->pos.x + mr_f(-1, 1); out->y = owner->pos.y; out->z = owner->pos.z + mr_f(-1, 1);
    return true;
}
GameTimer::GameTimer() { value = -1; }
void GameTimer::reset() { logf("t_reset(%s) ", nm(this)); value = -1; }
void GameTimer::SetTimeout(int ms) { logf("t_set(%s,%d) ", nm(this), ms); value = ms; }
void GameTimer::SetRandomTimeout(int a, int b) { logf("t_setr(%s,%d,%d) ", nm(this), a, b); value = a + mr_in(b - a + 1); }
void GameTimer::invalidate() { logf("t_inv(%s) ", nm(this)); value = -1; }
bool GameTimer::elapsed() { logf("t_elapsed(%s) ", nm(this)); return mr_b(60); }
int GameTimer::GetRemainingTime() { logf("t_rem(%s) ", nm(this)); return mr_b(10) ? 0x7fffffff : mr_in(4000) - 1000; }
int GameTimer::GetElapsedTime() { logf("t_el(%s) ", nm(this)); return mr_in(400); }
bool GameTimer::valid() { logf("t_valid(%s) ", nm(this)); return mr_b(70); }
void ai_state::predict_owner_position(vector3 *out, float dt)
{
    logf("predict(%s,%08x) ", nm(this), fb(dt));
    out->x = owner->pos.x + mr_f(-3, 3); out->y = owner->pos.y + mr_f(-1, 1); out->z = owner->pos.z + mr_f(-3, 3);
}
int pf_trace_edge_crossings(const vector3 *p, int layer, vector3 dest)
{
    logf("trace%s%d%s ", vs(p), layer, vs(&dest));
    return mr_in(3);
}
float Character::size_radius() { logf("size_radius(%s) ", nm(this)); return mr_f(0.1f, 1.5f); }
ai_path *ai_state::path_find_new(vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    logf("path_find_new(%s,%s,%d,%s,%d,%d,%08x) ", nm(this), vs(from), fl, vs(to), tl, size, fb(bias));
    path = mock_path();
    return path;
}
void mp_send_character_walk(Character *c, bool a) { logf("mp_walk(%s,%d) ", nm(c), a); }
void mp_send_character_attack(Character *c) { logf("mp_attack(%s) ", nm(c)); }
void mp_send_swi_hide(Character *c) { logf("mp_hide(%s) ", nm(c)); }
void mp_send_swi_sneak(Character *c) { logf("mp_sneak(%s) ", nm(c)); }
void mp_send_summon_quick(int h) { logf("mp_summon_quick(%d) ", h); }
int ai_state::set_mode(int m, int s)
{
    logf("set_mode(%s,%d,%d) ", nm(this), m, s);
    mode = m;
    submode = s;
    return 1;
}
float Character::get_698() { logf("get_698(%s) ", nm(this)); return mr_b(30) ? 0.0f : mr_f(-0.5f, 1.0f); }
void ai_path_free(ai_path *p) { logf("path_free(%s) ", nm(p)); }
bool pf_find_nearest_navigable_point(vector3 *p, int size, int layer)
{
    logf("nearest_nav%s%d,%d ", vs(p), size, layer);
    p->x += mr_f(-0.5f, 0.5f);
    return mr_b(80);
}
ai_path *ai_path_find(const vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    logf("path_find(%s,%d,%s,%d,%d,%08x) ", vs(from), fl, vs(to), tl, size, fb(bias));
    return mock_path();
}
float Character::distance_between_edges(Character *o, bool a, int b)
{
    logf("edges(%s,%s,%d,%d) ", nm(this), nm(o), a, b);
    int k = mr_in(4);
    return k == 0 ? mr_f(0, 2.5f) : k == 1 ? mr_f(2.5f, 4) : k == 2 ? mr_f(4, 60) : mr_f(60, 120);
}
int character_target_point_count(Character *c) { logf("target_points(%s) ", nm(c)); return mr_in(3); }
int ai_state::count_attack_slots_used() { logf("slots_used(%s) ", nm(this)); return 3 + mr_in(3); }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    logf("goal_find(%s,%d,%d,%d,%d,%d,%s,%d,%d) ", nm(this), mask, type, a, b, c, nm(d), e, f);
    return mr_in(6) - 1;
}
bool ai_state::goal_remove(int slot) { logf("goal_remove(%s,%d) ", nm(this), slot); return mr_b(50); }
int ai_state::goal_add(int type, int pr, unsigned int fl, int target, vector3 *pos, int layer, int spell, float arg)
{
    logf("goal_add(%s,%d,%d,%u,%d,%s,%d,%d,%08x) ", nm(this), type, pr, fl, target, nm(pos), layer, spell, fb(arg));
    return mr_in(5);
}
void living_combat::set_target(int unused, Character *c) { logf("set_target(%s,%d,%s) ", nm(this), unused, nm(c)); }
void living_combat::set_38(int s) { logf("set_38(%s,%d) ", nm(this), s); }
void ai_state::call_for_help() { logf("call_for_help(%s) ", nm(this)); }
bool ai_state::is_combat_e_or_sneak_attack() { logf("is_combat_e(%s) ", nm(this)); return mr_b(30); }
int ai_state::set_combat_mode_goal(bool on, int pr) { logf("combat_mode_goal(%s,%d,%d) ", nm(this), on, pr); return 0; }
void ai_state::process_goals() { logf("process_goals(%s) ", nm(this)); }
void ai_state::go_idle() { logf("go_idle(%s) ", nm(this)); mode = 1; submode = -1; }
bool ai_state::combat_approach(Character *t) { logf("approach(%s,%s) ", nm(this), nm(t)); return mr_b(50); }
Character *Character::get_mount() { logf("get_mount(%s) ", nm(this)); return mr_b(25) ? ch(mr_in(NCHAR)) : NULL; }
int ai_state::path_to(vector3 *from, int fl, vector3 *to, int tl, int unused, int size, bool append, bool keep)
{
    logf("path_to(%s,%s,%d,%s,%d,%d,%d,%d,%d) ", nm(this), vs(from), fl, vs(to), tl, unused, size, append, keep);
    return mr_b(70) ? 0 : -1;
}
void character_instance::clear_action_anims() { logf("clear_action_anims(%s) ", nm(this)); }
int ai_state::add_sneak() { logf("add_sneak(%s) ", nm(this)); return 0; }
void Character::set_6ac(float v) { logf("set_6ac(%s,%08x) ", nm(this), fb(v)); }
ai_path *ai_state::set_path(vector3 *start, ai_path *p) { logf("set_path(%s,%s,%s) ", nm(this), vs(start), nm(p)); return p; }
void Character::set_speed_scale(float s, bool now) { logf("speed_scale(%s,%08x,%d) ", nm(this), fb(s), now); }
void combat_mode_set(bool on) { logf("combat_mode_set(%d) ", on); }
void item_obj_pickup(item_obj *it, int flag) { logf("pickup(%s,%d) ", nm(it), flag); }
bool ai_state::is_attacking() { logf("is_attacking(%s) ", nm(this)); return mr_b(70); }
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
bool pf_point_is_navigable(const vector3 *p, int size, int layer) { logf("navigable%s%d,%d ", vs(p), size, layer); return mr_b(70); }
bool ai_state::is_combat_sub16() { logf("sub16(%s) ", nm(this)); return mr_b(50); }
void ai_state::claim_attack_slot(Character *self, Character *attacker, int ms, int slot)
{
    logf("claim(%s,%s,%s,%d,%d) ", nm(this), nm(self), nm(attacker), ms, slot);
}
void Character::ai_add_goal9(vector3 *p, int layer, int pr, bool a) { logf("goal9(%s,%s,%d,%d,%d) ", nm(this), vs(p), layer, pr, a); }
Player *player_from_handle(int h)
{
    logf("player_from_handle(%d) ", h);
    return (Player *)players[mr_in(NCHAR + 1)];
}
void summon_dismiss(int h) { logf("summon_dismiss(%d) ", h); }
bool ai_state::is_following_leader() { logf("following_leader(%s) ", nm(this)); return mr_b(50); }
int timer_get(int scale) { logf("timer_get(%d) ", scale); return (int)mr(); }

// ---- the public names: the C++ bodies (so the C++ side runs C++ only) ----
#define REF(p) static_cast<ai_state_at_cpp *>(p)
void ai_state::group_assign_formation() { REF(this)->cpp_group_assign_formation(); }
void ai_state::formation_slot_position(vector3 *o, const vector3 *b, const vector3 *d, int s) { REF(this)->cpp_formation_slot_position(o, b, d, s); }
void ai_score_target(ai_target_query *q, bool b) { cpp_ai_score_target(q, b); }
void ai_state::retaliate_on_hit(int a) { REF(this)->cpp_retaliate_on_hit(a); }
void ai_state::pick_attack_target(int m) { REF(this)->cpp_pick_attack_target(m); }
int ai_state::follow_repath(Character *s, Character *t) { return REF(this)->cpp_follow_repath(s, t); }
int ai_state::follow_character(Character *t) { return REF(this)->cpp_follow_character(t); }
int ai_state::goal_do_attack(int t, unsigned int f) { return REF(this)->cpp_goal_do_attack(t, f); }
int ai_state::goal_do_follow(int t) { return REF(this)->cpp_goal_do_follow(t); }
int ai_state::goal_do_travel(vector3 *p, int l, int pr, unsigned int f) { return REF(this)->cpp_goal_do_travel(p, l, pr, f); }
int ai_state::goal_do_nothing() { return REF(this)->cpp_goal_do_nothing(); }
int ai_state::goal_do_approach_party(int t) { return REF(this)->cpp_goal_do_approach_party(t); }
int ai_state::goal_do_combat_mode() { return REF(this)->cpp_goal_do_combat_mode(); }
int ai_state::goal_do_cast_spell(int s) { return REF(this)->cpp_goal_do_cast_spell(s); }
int ai_state::goal_do_cast_at_target(int s, int t) { return REF(this)->cpp_goal_do_cast_at_target(s, t); }
int ai_state::goal_do_cast_at_point(int s, vector3 *p, int l) { return REF(this)->cpp_goal_do_cast_at_point(s, p, l); }
int ai_state::goal_do_move_to(vector3 *p, int l, bool w, ai_path *pa) { return REF(this)->cpp_goal_do_move_to(p, l, w, pa); }
void ai_state::goal_do_move_to_timed(vector3 *p, int l, float a, bool w) { REF(this)->cpp_goal_do_move_to_timed(p, l, a, w); }
void ai_state::goal_do_hide() { REF(this)->cpp_goal_do_hide(); }
void ai_state::goal_do_sneak() { REF(this)->cpp_goal_do_sneak(); }
void ai_state::goal_do_special_attack(int t) { REF(this)->cpp_goal_do_special_attack(t); }
void ai_state::goal_do_pickup(int t) { REF(this)->cpp_goal_do_pickup(t); }
void ai_state::party_follow_think() { REF(this)->cpp_party_follow_think(); }
void ai_state::clear_target_and_idle() { REF(this)->cpp_clear_target_and_idle(); }
float ai_choose_attack_slot(Character *a, Character *t) { return cpp_ai_choose_attack_slot(a, t); }
void ai_state::party_spread_attackers() { REF(this)->cpp_party_spread_attackers(); }
void ai_state::think_party_update() { REF(this)->cpp_think_party_update(); }
void ai_state::think_idle() { REF(this)->cpp_think_idle(); }
void ai_state::think_travel_wait() { REF(this)->cpp_think_travel_wait(); }
void ai_state::think_travel_escort() { REF(this)->cpp_think_travel_escort(); }
void ai_state::think_combat() { REF(this)->cpp_think_combat(); }
void ai_state::think() { REF(this)->cpp_think(); }

// ---- building a world ----
static void rand_vec(vector3 *v, float r) { v->x = wr_f(-r, r); v->y = wr_f(-r * 0.2f, r * 0.2f); v->z = wr_f(-r, r); }
static void unit_vec(vector3 *v)
{
    float a = wr_f(0, 6.2831853f);
    v->x = (float)cos(a); v->y = 0.0f; v->z = (float)sin(a);
}
static int rand_handle() { return wr_in(8) == 0 ? -1 : 100 + wr_in(NCHAR + 1); }   // 106: no such character

static void build_world()
{
    static const int types[] = { 7, 7, 9, 9, 5, 4, 1 };
    static const unsigned flag_bits[] = { 0x1, 0x2, 0x8, 0x80, 0x100, 0x400, 0x20000 };
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(groups, 0, sizeof groups);
    memset(paths, 0, sizeof paths);
    memset(players, 0, sizeof players);
    for (int i = 0; i < NINFO; i++) {
        char_info *in = (char_info *)infos[i].bytes;
        static const int species[] = { 0, 0x51, 0x5a, 3, 0 };
        in->species = species[wr_in(5)];
        in->attack_radius = wr_f(0.2f, 3.0f);
        in->size = wr_in(4);
        in->num_target_points = wr_in(3) == 0 ? 2 : 0;
        in->fov_range = wr_f(5.0f, 30.0f);
        in->detection_range = wr_f(1.0f, 12.0f);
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
        if (wr_in(3) == 0)
            f |= CF_COMBAT_READY;
        c->flags = f;
        c->obj_flags = wr_in(4) ? 1 : 0;
        c->hp = wr_in(6) == 0 ? -1.0f : wr_f(1.0f, 100.0f);
        rand_vec(&c->pos, 8.0f);
        rand_vec(&c->centre_offset, 0.5f);
        unit_vec(&c->orient.fvec);
        c->orient.rvec.x = c->orient.fvec.z; c->orient.rvec.y = 0.0f; c->orient.rvec.z = -c->orient.fvec.x;
        c->handle = 100 + i;
        c->team = wr_in(4);
        c->info = (char_info *)infos[wr_in(NINFO)].bytes;
        c->layer = wr_in(3);
        c->forward_speed = wr_in(3) == 0 ? 0.0f : wr_f(0.0f, 3.0f);
        c->run_speed = wr_f(1.0f, 3.0f);
        c->walk_speed = wr_f(0.3f, 1.0f);
        c->speed_scale = wr_f(0.3f, 3.0f);
        c->instance = (character_instance *)instances[i];
        ai_state *a = &c->ai;
        a->owner = c;
        static const int modes[] = { 1, 2, 2, 2, 3, 3, 4, 6, 9 };
        a->mode = modes[wr_in(9)];
        static const int subs[] = { 0, 3, 4, 5, 6, 7, 0x2b, 0x11, 0x22, 0x0f, -1 };
        a->submode = subs[wr_in(11)];
        a->flags = (wr_in(3) == 0 ? 1u : 0u) | (wr_in(4) == 0 ? 0x10u : 0u) | (wr_in(4) == 0 ? 0x40000000u : 0u) | 0x80000000u * (unsigned)wr_in(2);
        a->target = rand_handle();
        a->_unk7c = wr_in(9) - 1;
        a->priority = wr_in(1000);
        a->attack_range = wr_f(0.0f, 2.0f);
        a->formation_slot = wr_in(6);
        a->mode_target = wr_in(10);
        a->emerge_move = wr_in(5);
        for (int k = 0; k < 5; k++) {
            a->attackers[k].handle = rand_handle();
            a->goals[k].target = rand_handle();
        }
        for (int k = 0; k < 8; k++)
            a->attack_point_users[k] = rand_handle();
        a->path = wr_in(2) ? &paths[wr_in(NPATH)] : NULL;
        *(int *)&a->timer3c = wr_in(5000);
        *(int *)&c->combat.timer = wr_in(5000);
        c->combat.target = rand_handle();
        prev->live_next = c;
        prev = c;
    }
    prev->live_next = &living_list;
    for (int g = 0; g < NGROUP; g++) {
        groups[g].count = wr_in(7);
        for (int k = 0; k < 6; k++)
            groups[g].members[k] = 100 + wr_in(NCHAR);
        groups[g].leader = 100 + wr_in(NCHAR);
    }
    // Group membership: a group's members point at it; others at the other group or none.
    for (int i = 0; i < NCHAR; i++) {
        int k = wr_in(4);
        ch(i)->ai.group = k < 2 ? &groups[0] : k == 2 ? &groups[1] : NULL;
        if (ch(i)->type == 7 && !ch(i)->ai.group)   // party members are always grouped (think_party_update reads group->count)
            ch(i)->ai.group = &groups[0];
    }
    // At most five others share a group with any one character (the C++'s stack array; the notes' "Undefined
    // behaviour"): six characters in all, so that always holds.
    for (int i = 0; i < NPATH; i++) {
        rand_vec(&paths[i].pos, 8.0f);
        paths[i].cost = wr_f(0.0f, 15.0f);
    }
    for (int i = 0; i <= NCHAR; i++) {
        Player *p = (Player *)players[i];
        p->handle = 100 + wr_in(NCHAR);
        p->mp_owner = wr_in(2) ? &local_player : &other_player;
    }
    cur_character = ch(wr_in(NCHAR));
    party_leader = (Player *)players[wr_in(NCHAR + 1)];
    static const int gflags[] = { 0, 0, 0, 2, 0x1000, 0x1002 };
    game_flags = gflags[wr_in(6)];
    combat_mode = wr_in(2) != 0;
    local_player.flags = wr_in(2);
    mp_local_player = wr_in(4) ? &local_player : NULL;
    world_mouse_target_handle = 100 + wr_in(NCHAR + 1);
}

// ---- the state compared after each side ----
struct world_state {
    char_slot c[NCHAR];
    info_slot i[NINFO];
    ai_group g[NGROUP];
    ai_path p[NPATH];
    int fslot[AI_FORMATION_SLOTS];
    vector3 fmember[AI_FORMATION_SLOTS], fpos[AI_FORMATION_SLOTS];
    int fcount;
    ai_profile prof;
    unsigned char out[64];   // the out-parameters and query
    long long ret;
};
static unsigned char out_buf[64];
static void save(world_state *s, long long ret)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->g, groups, sizeof groups);
    memcpy(s->p, paths, sizeof paths);
    memcpy(s->fslot, ai_formation_slot, sizeof s->fslot);
    memcpy(s->fmember, ai_formation_member_pos, sizeof s->fmember);
    memcpy(s->fpos, ai_formation_slot_pos, sizeof s->fpos);
    s->fcount = ai_formation_count;
    memcpy(&s->prof, &ai_prof, sizeof ai_prof);
    memcpy(s->out, out_buf, sizeof out_buf);
    s->ret = ret;
}
static void restore(const world_state *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(groups, s->g, sizeof groups);
    memcpy(paths, s->p, sizeof paths);
    memcpy(ai_formation_slot, s->fslot, sizeof s->fslot);
    memcpy(ai_formation_member_pos, s->fmember, sizeof s->fmember);
    memcpy(ai_formation_slot_pos, s->fpos, sizeof s->fpos);
    ai_formation_count = s->fcount;
    memcpy(&ai_prof, &s->prof, sizeof ai_prof);
    memcpy(out_buf, s->out, sizeof out_buf);
}

// ---- one call of function f, on one side ----
enum { NFUNC = 32 };
static const char *const names[NFUNC] = {
    "group_assign_formation", "formation_slot_position", "ai_score_target", "retaliate_on_hit", "pick_attack_target",
    "follow_repath", "follow_character", "goal_do_attack", "goal_do_follow", "goal_do_travel", "goal_do_nothing",
    "goal_do_approach_party", "goal_do_combat_mode", "goal_do_cast_spell", "goal_do_cast_at_target",
    "goal_do_cast_at_point", "goal_do_move_to", "goal_do_move_to_timed", "goal_do_hide", "goal_do_sneak",
    "goal_do_special_attack", "goal_do_pickup", "party_follow_think", "clear_target_and_idle", "ai_choose_attack_slot",
    "party_spread_attackers", "think_party_update", "think_idle", "think_travel_wait", "think_travel_escort",
    "think_combat", "think",
};
struct args {
    int self, other, h, i1, i2;
    unsigned u;
    float f;
    bool b;
    int path;
};
static long long run(int f, const args &a, bool rust)
{
    Character *me = ch(a.self), *ot = ch(a.other);
    ai_state *s = &me->ai;
    ai_state_at_cpp *cs = static_cast<ai_state_at_cpp *>(s);
    vector3 *out = (vector3 *)out_buf;          // an out-parameter or point argument in out_buf
    vector3 *base = (vector3 *)(out_buf + 16);
    vector3 *dir = (vector3 *)(out_buf + 32);
    ai_target_query *q = (ai_target_query *)out_buf;
    ai_path *pa = a.path >= 0 ? &paths[a.path] : NULL;
    float fr;
    union { float f; unsigned u; } cv;
    // The formation reads owner->ai.group->leader unchecked (the game calls it for a grouped leader only).
    if ((f == 0 || f == 1) && !s->group)
        s->group = &groups[0];
    // Steering toward the deep paths, in half the cases (the same on both sides: done before each side's call).
    if ((f == 6 || f == 8 || f == 11 || f == 22) && a.i2 >= 2) {
        // follow_character's formation branch: the owner in the target's group, the target its leader.
        s->group = ot->ai.group = &groups[0];
        groups[0].leader = ot->handle;
        for (int k = 0; k < NPATH; k++)
            paths[k].cost = (float)k;
        ot->forward_speed = (a.i2 == 3) ? 0.05f : ot->forward_speed;
    }
    if ((f == 25 || f == 26) && a.i2 < 2) {
        // party_spread_attackers' slot pass: the whole group attacks one target without attack points.
        ai_group *g = cur_character->ai.group ? cur_character->ai.group : (cur_character->ai.group = &groups[0]);
        g->count = 6;
        for (int k = 0; k < 6; k++) {
            g->members[k] = 100 + k;
            ch(k)->ai.target = ot->handle;
            if (ch(k)->ai.submode == 0x22)
                ch(k)->ai.submode = 0x0f;
        }
        ((char_info *)ot->info)->num_target_points = 0;
    }
    if (f == 21 && a.i2 >= 1) {
        // goal_do_pickup: an item (type 3) or gold (0xb) near the owner.
        ot->type = (a.i2 & 1) ? 3 : 0xb;
        ot->pos.x = me->pos.x + a.f * 0.3f;
        ot->pos.y = me->pos.y;
        ot->pos.z = me->pos.z;
    }
    switch (f) {
    case 0: rust ? rs_group_assign_formation(s) : cs->cpp_group_assign_formation(); return 0;
    case 1: rust ? rs_formation_slot_position(s, out, base, dir, a.i1) : cs->cpp_formation_slot_position(out, base, dir, a.i1); return 0;
    case 2:
        q->self = me; q->candidate = ot;
        rust ? rs_ai_score_target(q, a.b) : cpp_ai_score_target(q, a.b);
        return 0;
    case 3: rust ? rs_retaliate_on_hit(s, a.h) : cs->cpp_retaliate_on_hit(a.h); return 0;
    case 4: rust ? rs_pick_attack_target(s, a.i1) : cs->cpp_pick_attack_target(a.i1); return 0;
    case 5: return rust ? rs_follow_repath(s, me, ot) : cs->cpp_follow_repath(me, ot);
    case 6: return rust ? rs_follow_character(s, a.i2 ? ot : NULL) : cs->cpp_follow_character(a.i2 ? ot : NULL);
    case 7: return rust ? rs_goal_do_attack(s, a.h, a.u) : cs->cpp_goal_do_attack(a.h, a.u);
    case 8: return rust ? rs_goal_do_follow(s, a.h) : cs->cpp_goal_do_follow(a.h);
    case 9: return rust ? rs_goal_do_travel(s, out, a.i1, a.i2, a.u) : cs->cpp_goal_do_travel(out, a.i1, a.i2, a.u);
    case 10: return rust ? rs_goal_do_nothing(s) : cs->cpp_goal_do_nothing();
    case 11: return rust ? rs_goal_do_approach_party(s, a.h) : cs->cpp_goal_do_approach_party(a.h);
    case 12: return rust ? rs_goal_do_combat_mode(s) : cs->cpp_goal_do_combat_mode();
    case 13: return rust ? rs_goal_do_cast_spell(s, a.i1) : cs->cpp_goal_do_cast_spell(a.i1);
    case 14: return rust ? rs_goal_do_cast_at_target(s, a.i1, a.h) : cs->cpp_goal_do_cast_at_target(a.i1, a.h);
    case 15: return rust ? rs_goal_do_cast_at_point(s, a.i1, out, a.i2) : cs->cpp_goal_do_cast_at_point(a.i1, out, a.i2);
    case 16: return rust ? rs_goal_do_move_to(s, out, a.i1, a.b, pa) : cs->cpp_goal_do_move_to(out, a.i1, a.b, pa);
    case 17: rust ? rs_goal_do_move_to_timed(s, out, a.i1, a.f, a.b) : cs->cpp_goal_do_move_to_timed(out, a.i1, a.f, a.b); return 0;
    case 18: rust ? rs_goal_do_hide(s) : cs->cpp_goal_do_hide(); return 0;
    case 19: rust ? rs_goal_do_sneak(s) : cs->cpp_goal_do_sneak(); return 0;
    case 20: rust ? rs_goal_do_special_attack(s, a.h) : cs->cpp_goal_do_special_attack(a.h); return 0;
    case 21: rust ? rs_goal_do_pickup(s, a.i2 >= 1 ? ot->handle : a.h) : cs->cpp_goal_do_pickup(a.i2 >= 1 ? ot->handle : a.h); return 0;
    case 22: rust ? rs_party_follow_think(s) : cs->cpp_party_follow_think(); return 0;
    case 23: rust ? rs_clear_target_and_idle(s) : cs->cpp_clear_target_and_idle(); return 0;
    case 24:
        fr = rust ? rs_ai_choose_attack_slot(me, ot) : cpp_ai_choose_attack_slot(me, ot);
        cv.f = fr;
        return cv.u;
    case 25: rust ? rs_party_spread_attackers(s) : cs->cpp_party_spread_attackers(); return 0;
    case 26: rust ? rs_think_party_update(s) : cs->cpp_think_party_update(); return 0;
    case 27: rust ? rs_think_idle(s) : cs->cpp_think_idle(); return 0;
    case 28: rust ? rs_think_travel_wait(s) : cs->cpp_think_travel_wait(); return 0;
    case 29: rust ? rs_think_travel_escort(s) : cs->cpp_think_travel_escort(); return 0;
    case 30: rust ? rs_think_combat(s) : cs->cpp_think_combat(); return 0;
    case 31: rust ? rs_think(s) : cs->cpp_think(); return 0;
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
    const bool trace = getenv("AI_THINK_DIFFTEST_TRACE") != NULL;   // names each case on stderr (a crash names its case)
    world_rng = seed * 0x9e3779b97f4a7c15ull + 1;
    for (long n = 0; n < cases; n++) {
        build_world();
        int f = (int)(n % NFUNC);
        args a;
        a.self = wr_in(NCHAR);
        a.other = wr_in(NCHAR);
        a.h = rand_handle();
        a.i1 = wr_in(9) - 2;
        a.i2 = wr_in(4);
        a.u = wr_() & 0x313;
        a.f = wr_f(0.0f, 10.0f);
        a.b = wr_in(2) != 0;
        a.path = wr_in(NPATH + 1) - 1;
        for (int k = 0; k < 64; k += 4) {
            float v = wr_f(-8.0f, 8.0f);
            memcpy(out_buf + k, &v, 4);
        }
        // ai_score_target's query: random best / rating / result / max_attackers (self and candidate set in run).
        {
            ai_target_query *q = (ai_target_query *)out_buf;
            q->max_attackers = wr_in(4);
            q->result = wr_in(2) ? ch(wr_in(NCHAR)) : NULL;
            q->best = wr_f(0.0f, 30.0f);
            q->rating = wr_f(0.25f, 2.0f);
        }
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
                    printf("  cpp: %.600s\n  rs:  %.600s\n", log_cpp, call_log);
                } else if (!strcmp(what, "state")) {
                    const unsigned char *x = (const unsigned char *)&after_cpp, *y = (const unsigned char *)&after_rs;
                    for (size_t k = 0; k < sizeof after_cpp; k++)
                        if (x[k] != y[k]) {
                            printf("  first byte %zu (chars end at %zu): cpp %02x rs %02x\n", k, sizeof chars, x[k], y[k]);
                            break;
                        }
                } else {
                    printf("  cpp %lld rs %lld\n", r1, r2);
                }
            }
        }
        restore(&before);
    }
    printf("ai_think difftest: %ld cases, seed %llu: %ld differences\n", cases, (unsigned long long)seed, total);
    for (int f = 0; f < NFUNC; f++)
        printf("  %-24s %ld calls %ld differences\n", names[f], calls[f], diffs[f]);
    return total ? 1 : 0;
}
