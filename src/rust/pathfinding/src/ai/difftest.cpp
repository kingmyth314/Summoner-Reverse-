// The differential test of the Rust port's ai module (2026-12-14, round 3: src/rust/notes/ai.md;
// tools/rust-ai-difftest.mjs builds and runs it). Not original code, no game files.
//
// The unit is the AI frame and the ai_state members over C++ objects: nearly every function calls into other units
// (the goals, the timers, the path finder, the mode handlers, the character). So every one of its 80 ported functions is
// tested here on stand-ins: each case builds a random world of six fake characters (zeroed Character records with
// random type, flags, positions, orientations, handles, teams, char_info records, AI modes and fields, goals, attacker
// slots, paths, mounts), linked into living_list and obj_active_list, random globals (game_flags, the frame times,
// cur_character, mp_local_player, the mouse target, the profiler, the cast-effect tracks), then calls one function on
// the C++ reference body (cpp_<name>, game/ai.cpp compiled with RUST_AI) and, from the same start, on the Rust export
// (rs_ai_<name>). The game functions they call are mocks below: each logs its arguments (objects by index, vectors by
// their bits) and answers from the world or from a mock generator restarted at the same seed for both sides, so the same
// call sequence gets the same answers. The unit's own public names call the C++ bodies (so the C++ side runs C++ only;
// the Rust calls its own functions directly). Compared: the return value, the out-buffer, every byte of the
// characters, char_info records, paths, players, the unit's globals, and the ordered call log. Exit code 0 when nothing
// differs.
//
// Limits (src/rust/notes/ai.md): the mocks are not the game, so this proves that the Rust makes the same calls with the
// same arguments and writes the same state as the C++ for the same answers, not that the answers are the game's.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/ai_rust.h"
#include "engine/ai/boss_ai.h"
#include "engine/objects/objects.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/gr/gr.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/multi/multi.h"

extern Character living_list;
extern obj obj_active_list;

// The globals the unit reads that other units own (defined here so the test sets them).
int game_flags;
int cutscene_active_count;
float cutscene_frametime;
float reported_frametime;
Character *cur_character;
mp_player *mp_local_player;
int world_mouse_target_handle;
int ai_mode_frame_counts[NUM_AI_STATES];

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
// The unit's printf (class_die), compiled as dt_printf (-Dprintf=dt_printf for the unit and the glue).
extern "C" int dt_printf(const char *fmt, ...) { logf("printf(%s) ", fmt); return 0; }

// ---- the fake world ----
enum { NCHAR = 6, NINFO = 3, NPATH = 5, NFX = 3, NBASE = 3, NMOVE = 2 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
struct alignas(16) fx_slot { unsigned char bytes[sizeof(effect_object)]; };
struct alignas(16) base_slot { unsigned char bytes[sizeof(vfx_base)]; };
struct alignas(16) inst_slot { unsigned char bytes[sizeof(vfx_instance)]; };
static char_slot chars[NCHAR];
static info_slot infos[NINFO];
static ai_path paths[NPATH];
static player_slot players[NCHAR + 1];
static mp_player mps[2];
static fx_slot fxs[NFX];
static inst_slot insts[NFX];
static base_slot bases[NBASE];
static unsigned char moves[NMOVE][64];
static unsigned char cinst[NCHAR][64];
static const char *const char_names[NCHAR + 1] = { "joseph", "flece", "rosalind", "jekhar", "golem", "golem", "" };
static Character *ch(int i) { return (Character *)chars[i].bytes; }

// A pointer by name: c<i>+off (a character), i<i>+off, p<i>, inst<i>, mv<i>, mp<i>, fx<i>, MD (ai_move_dir), L, O, 0,
// or x (anything else: a local, whose address differs between the two sides).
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
    for (int i = 0; i < NPATH; i++)
        if (p == &paths[i]) {
            snprintf(b, 32, "p%d", i);
            return b;
        }
    for (int i = 0; i < NCHAR; i++)
        if (p == cinst[i]) {
            snprintf(b, 32, "inst%d", i);
            return b;
        }
    for (int i = 0; i < NMOVE; i++)
        if (p == moves[i]) {
            snprintf(b, 32, "mv%d", i);
            return b;
        }
    for (int i = 0; i < 2; i++)
        if (q >= (const unsigned char *)&mps[i] && q < (const unsigned char *)&mps[i + 1]) {
            snprintf(b, 32, "mp%d+%x", i, (unsigned)(q - (const unsigned char *)&mps[i]));
            return b;
        }
    for (int i = 0; i < NFX; i++)
        if (p == fxs[i].bytes) {
            snprintf(b, 32, "fx%d", i);
            return b;
        }
    if (p == &ai_move_dir)
        return "MD";
    if (p == &living_list)
        return "L";
    if (p == &obj_active_list)
        return "O";
    if (q >= (const unsigned char *)&ai_prof && q < (const unsigned char *)(&ai_prof + 1)) {
        snprintf(b, 32, "prof+%x", (unsigned)(q - (const unsigned char *)&ai_prof));
        return b;
    }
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
Player *player_from_handle(int h)
{
    logf("pfh(%d) ", h);
    return (Player *)players[mr_in(NCHAR + 1)].bytes;
}
int sound_play_3d_at(int s, const vector3 *p) { logf("sound(%d,%s) ", s, vs(p)); return 0; }
int Character::get_team() { logf("team(%s) ", nm(this)); return team; }
Character *Character::get_mount() { logf("get_mount(%s) ", nm(this)); return mr_b(20) ? ch(mr_in(NCHAR)) : NULL; }
Character *Character::get_rider() { logf("get_rider(%s) ", nm(this)); return mr_b(20) ? ch(mr_in(NCHAR)) : NULL; }
bool Character::is_enemy(Character *c) { logf("is_enemy(%s,%s) ", nm(this), nm(c)); return mr_b(75); }
float Character::distance_between_edges(Character *o, bool a, int b)
{
    logf("edges(%s,%s,%d,%d) ", nm(this), nm(o), a, b);
    int k = mr_in(3);
    return k == 0 ? mr_f(0, 2.5f) : k == 1 ? 2.0f : mr_f(2.5f, 20);
}
float distance(const vector3 *a, const vector3 *b)
{
    logf("distance%s%s ", vs(a), vs(b));
    double x = a->x - b->x, y = a->y - b->y, z = a->z - b->z;
    return (float)sqrt(x * x + y * y + z * z);
}
void Character::ai_add_goal9(vector3 *p, int layer, int pr, bool a) { logf("goal9(%s,%s,%d,%d,%d) ", nm(this), vs(p), layer, pr, a); }
void Character::set_6ac(float v) { logf("set_6ac(%s,%08x) ", nm(this), fb(v)); }
void Character::update_locomotion_anim() { logf("loco(%s) ", nm(this)); }
void Character::process_anim(float ft) { logf("process_anim(%s,%08x) ", nm(this), fb(ft)); }
move_info *Character::find_move(int cat, int id)
{
    logf("find_move(%s,%d,%d) ", nm(this), cat, id);
    return mr_b(60) ? (move_info *)moves[mr_in(NMOVE)] : NULL;
}
int Character::play_move(int m, float sp, bool a, bool b, bool c)
{
    logf("play_move(%s,%d,%08x,%d,%d,%d) ", nm(this), m, fb(sp), a, b, c);
    return mr_in(10);
}
bool Character::kill(int sub) { logf("kill(%s,%d) ", nm(this), sub); return mr_b(50); }
void Character::set_flag_2_4(int a) { logf("flag_2_4(%s,%d) ", nm(this), a); }
void Character::set_speed_scale(float s, bool now) { logf("speed_scale(%s,%08x,%d) ", nm(this), fb(s), now); }
bool Character::has_status(int s) { logf("has_status(%s,%d) ", nm(this), s); return mr_b(20); }
bool Character::ai_suspended() { logf("suspended(%s) ", nm(this)); return mr_b(15); }
int Character::ai_move_frame(int f, vector3 *d) { logf("move_frame(%s,%d,%s) ", nm(this), f, nm(d)); return 0; }
void Character::on_death() { logf("on_death(%s) ", nm(this)); }
char *Character::get_name()
{
    logf("get_name(%s) ", nm(this));
    for (int i = 0; i < NCHAR; i++)
        if (this == ch(i))
            return (char *)char_names[i];
    return (char *)"";
}
int name_hash_nocase(const char *s)
{
    logf("hash(%s) ", s);
    unsigned h = 5381;
    for (; *s; s++)
        h = h * 33 + (unsigned char)*s;
    return (int)h;
}
void living_combat::set_target(int unused, Character *c) { logf("set_target(%s,%d,%s) ", nm(this), unused, nm(c)); }
GameTimer::GameTimer() { value = -1; }
void GameTimer::reset() { logf("t_reset(%s) ", nm(this)); value = -1; }
void GameTimer::SetTimeout(int ms) { logf("t_set(%s,%d) ", nm(this), ms); value = ms; }
void GameTimer::SetRandomTimeout(int a, int b) { logf("t_setr(%s,%d,%d) ", nm(this), a, b); value = a + mr_in(b - a + 1); }
void GameTimer::invalidate() { logf("t_inv(%s) ", nm(this)); value = -1; }
bool GameTimer::elapsed() { logf("t_elapsed(%s) ", nm(this)); return mr_b(60); }
int GameTimer::GetRemainingTime() { logf("t_rem(%s) ", nm(this)); return mr_b(10) ? 0x7fffffff : mr_in(4000) - 1000; }
int GameTimer::GetElapsedTime() { logf("t_el(%s) ", nm(this)); return mr_in(4000); }
bool GameTimer::valid() { logf("t_valid(%s) ", nm(this)); return mr_b(70); }
RealtimeTimer::RealtimeTimer() { value = -1; }
void RealtimeTimer::SetTimeout(int ms) { logf("rt_set(%s,%d) ", nm(this), ms); value = ms; }
bool RealtimeTimer::elapsed() { logf("rt_elapsed(%s) ", nm(this)); return mr_b(50); }
bool RealtimeTimer::valid() { logf("rt_valid(%s) ", nm(this)); return mr_b(80); }
void handle_slot_release(int h) { logf("slot_release(%d) ", h); }
void mp_send_swi_hide(Character *c) { logf("mp_hide(%s) ", nm(c)); }
void player_start_skill_cooldown(Character *c, int s) { logf("cooldown(%s,%d) ", nm(c), s); }
float frand_range(float lo, float hi) { logf("frand_range(%08x,%08x) ", fb(lo), fb(hi)); return mr_f(lo, hi); }
void mp_send_new_path(Character *c) { logf("mp_path(%s) ", nm(c)); }
void mp_broadcast_ai_disable(Character *c, int k, int ms) { logf("mp_disable(%s,%d,%d) ", nm(c), k, ms); }
void mp_send_swi_2dir() { logf("mp_2dir() "); }
void mp_send_obj_update(Character *c, int a) { logf("mp_upd(%s,%d) ", nm(c), a); }
void mp_send_swi_ndir() { logf("mp_ndir() "); }
void ai_state::boss_ai_unload() { logf("boss_unload(%s) ", nm(this)); }
void ai_state::boss_ai_load() { logf("boss_load(%s) ", nm(this)); }
void ai_state::boss_ai_check_stage() { logf("boss_stage(%s) ", nm(this)); }
void ai_state::boss_ai_idle_dispatch() { logf("boss_idle(%s) ", nm(this)); }
bool boss_species_mounted_stage(int sp) { logf("mounted_stage(%d) ", sp); return mr_b(30); }
void boss_ai_do_frame_hook(Character *c) { logf("boss_hook(%s) ", nm(c)); }
void ai_path_free(ai_path *p) { logf("path_free(%s) ", nm(p)); }
ai_path *ai_path_find(const vector3 *from, int fl, vector3 *to, int tl, int size, float bias)
{
    logf("path_find(%s,%s,%d,%s,%s,%d,%d,%08x) ", nm(from), vs(from), fl, nm(to), vs(to), tl, size, fb(bias));
    return mock_path();
}
bool character_uses_pathfinding(Character *c) { logf("uses_pf(%s) ", nm(c)); return mr_b(60); }
void pathfinding_init() { logf("pathfinding_init() "); }
void ai_state::goals_clear() { logf("goals_clear(%s) ", nm(this)); }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    logf("goal_find(%s,%d,%d,%d,%d,%d,%s,%d,%d) ", nm(this), mask, type, a, b, c, nm(d), e, f);
    return mr_in(6) - 1;
}
bool ai_state::goal_remove(int slot) { logf("goal_remove(%s,%d) ", nm(this), slot); return mr_b(50); }
int ai_state::goal_alloc(int type, int pr, unsigned int fl, int target, vector3 *pos, int layer, int spell)
{
    logf("goal_alloc(%s,%d,%d,%u,%d,%s,%d,%d) ", nm(this), type, pr, fl, target, nm(pos), layer, spell);
    return mr_in(6) - 1;
}
int ai_state::goal_add(int type, int pr, unsigned int fl, int target, vector3 *pos, int layer, int spell, float arg)
{
    logf("goal_add(%s,%d,%d,%u,%d,%s,%d,%d,%08x) ", nm(this), type, pr, fl, target, nm(pos), layer, spell, fb(arg));
    return mr_in(6) - 1;
}
void ai_state::goals_remove_type1() { logf("goals_remove1(%s) ", nm(this)); }
void hud_show_message(const char *t) { logf("hud(%p) ", (const void *)t); }
void fx_end_owned(int h, int d) { logf("fx_end_owned(%d,%d) ", h, d); }
void ai_state::think() { logf("think(%s) ", nm(this)); }
void ai_state::mode_hiding_frame() { logf("m_hiding(%s) ", nm(this)); }
void ai_state::mode_sneaking_frame() { logf("m_sneaking(%s) ", nm(this)); }
void ai_state::mode_traveling_frame() { logf("m_traveling(%s) ", nm(this)); }
void ai_state::mode_combat_frame() { logf("m_combat(%s) ", nm(this)); }
void ai_state::mode_cast_spell_frame() { logf("m_cast(%s) ", nm(this)); }
void ai_state::summon_emerge_update() { logf("m_emerge(%s) ", nm(this)); }
void ai_state::mode_disabled_frame() { logf("m_disabled(%s) ", nm(this)); }
bool character_is_locally_controlled(Character *c) { logf("local(%s) ", nm(c)); return mr_b(60); }
int timer_get(int scale) { logf("timer_get(%d) ", scale); return (int)mr(); }
void character_instance::get_bounding_sphere(vector3 *c, float *r)
{
    logf("sphere(%s) ", nm(this));
    c->x = mr_f(-1, 1); c->y = mr_f(0, 2); c->z = mr_f(-1, 1);
    *r = mr_f(0.2f, 3.0f);
}
void vector3::unrotate(const matrix &m)
{
    logf("unrotate%s(%s) ", vs(this), nm(&m));
    float t = x; x = z * m.fvec.x + t; z = -t * m.fvec.z;
}
bool gr_cull_sphere(const vector3 *p, float r, bool f) { logf("cull%s%08x,%d ", vs(p), fb(r), f); return mr_b(50); }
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
void vector3::zero() { logf("zero(%s) ", nm(this)); x = y = z = 0.0f; }
bool cutscene_script_is_active() { logf("cutscene() "); return mr_b(20); }
void ai_groups_frame() { logf("groups_frame() "); }
obj *obj_from_handle_b(int h)
{
    logf("ofhb(%d) ", h);
    return h >= 200 && h < 200 + NFX ? (obj *)fxs[h - 200].bytes : NULL;
}
vfx_base *effect_get_base(int id)
{
    logf("effect_base(%d) ", id);
    return id % 5 == 4 ? NULL : (vfx_base *)bases[id % NBASE].bytes;   // the same answer for the same id (the C++ calls it twice)
}

// ---- the public names: the C++ bodies (so the C++ side runs C++ only) ----
#define REF(p) static_cast<ai_state_ai_cpp *>(p)
void ai_state::call_for_help() { REF(this)->cpp_call_for_help(); }
void ai_state::init() { REF(this)->cpp_init(); }
void ai_state::shutdown() { REF(this)->cpp_shutdown(); }
void ai_state::reset() { REF(this)->cpp_reset(); }
void ai_state::reset_party_member() { REF(this)->cpp_reset_party_member(); }
int ai_state::count_attack_slots_used() { return REF(this)->cpp_count_attack_slots_used(); }
void ai_state::attack_slot_direction(vector3 *o, int s) { REF(this)->cpp_attack_slot_direction(o, s); }
int ai_state::pick_attack_slot(Character *a) { return REF(this)->cpp_pick_attack_slot(a); }
void ai_state::claim_attack_slot(Character *s, Character *a, int ms, int sl) { REF(this)->cpp_claim_attack_slot(s, a, ms, sl); }
void ai_state::offset_point_sideways(const vector3 *p, const vector3 *o) { REF(this)->cpp_offset_point_sideways(p, o); }
void ai_frame(Character *c) { cpp_ai_frame(c); }
bool ai_update_perception(Character *c) { return cpp_ai_update_perception(c); }
bool ai_state::is_traveling_sub0() { return REF(this)->cpp_is_traveling_sub0(); }
bool ai_state::is_traveling_sub1() { return REF(this)->cpp_is_traveling_sub1(); }
bool ai_state::is_following_leader() { return REF(this)->cpp_is_following_leader(); }
bool ai_state::is_combat_e_or_sneak_attack() { return REF(this)->cpp_is_combat_e_or_sneak_attack(); }
bool ai_state::is_attacking() { return REF(this)->cpp_is_attacking(); }
bool ai_state::is_combat_sub10() { return REF(this)->cpp_is_combat_sub10(); }
bool ai_state::is_combat_sub16_17() { return REF(this)->cpp_is_combat_sub16_17(); }
bool ai_state::is_combat_sub16() { return REF(this)->cpp_is_combat_sub16(); }
bool ai_state::is_casting() { return REF(this)->cpp_is_casting(); }
bool ai_state::is_combat_sub11() { return REF(this)->cpp_is_combat_sub11(); }
bool ai_state::is_mode(int m, int s) { return REF(this)->cpp_is_mode(m, s); }
int ai_state::set_mode(int m, int s) { return REF(this)->cpp_set_mode(m, s); }
int ai_state::get_mode() { return REF(this)->cpp_get_mode(); }
void ai_state::set_18(int s) { REF(this)->cpp_set_18(s); }
int ai_state::get_combat_style() { return REF(this)->cpp_get_combat_style(); }
bool ai_state::path_get_destination(vector3 *o) { return REF(this)->cpp_path_get_destination(o); }
int ai_state::count_engaged_attackers(bool g) { return REF(this)->cpp_count_engaged_attackers(g); }
int ai_state::count_attackers() { return REF(this)->cpp_count_attackers(); }
bool ai_state::can_backstab_target(Character *t) { return REF(this)->cpp_can_backstab_target(t); }
void ai_state::go_inactive() { REF(this)->cpp_go_inactive(); }
void ai_state::go_idle() { REF(this)->cpp_go_idle(); }
void ai_state::go_mount_idle() { REF(this)->cpp_go_mount_idle(); }
void ai_state::begin_emerge() { REF(this)->cpp_begin_emerge(); }
void ai_state::class_die() { REF(this)->cpp_class_die(); }
void ai_state::travel_to_xyz(vector3 d) { REF(this)->cpp_travel_to_xyz(d); }
void ai_state::travel_to_point(vector3 *p, int n) { REF(this)->cpp_travel_to_point(p, n); }
void ai_state::path_begin() { REF(this)->cpp_path_begin(); }
ai_path *ai_state::set_path(vector3 *s, ai_path *p) { return REF(this)->cpp_set_path(s, p); }
ai_path *ai_state::path_find_new(vector3 *f, int fl, vector3 *t, int tl, int sz, float b) { return REF(this)->cpp_path_find_new(f, fl, t, tl, sz, b); }
ai_path *ai_state::path_find_append(vector3 *f, int fl, vector3 *t, int tl, int sz, float b) { return REF(this)->cpp_path_find_append(f, fl, t, tl, sz, b); }
int ai_state::path_to(vector3 *f, int fl, vector3 *t, int tl, int u, int sz, bool a, bool k) { return REF(this)->cpp_path_to(f, fl, t, tl, u, sz, a, k); }
int ai_state::add_travel(vector3 *p, int l, int pr, bool w) { return REF(this)->cpp_add_travel(p, l, pr, w); }
int ai_state::add_attack(Character *t, int pr) { return REF(this)->cpp_add_attack(t, pr); }
int ai_state::set_combat_mode_goal(bool on, int pr) { return REF(this)->cpp_set_combat_mode_goal(on, pr); }
int ai_state::add_cast_spell(int s, int pr) { return REF(this)->cpp_add_cast_spell(s, pr); }
int ai_state::add_cast_at_target(int s, Character *t, int pr) { return REF(this)->cpp_add_cast_at_target(s, t, pr); }
int ai_state::add_cast_at_point(int s, vector3 *p, int l, int pr) { return REF(this)->cpp_add_cast_at_point(s, p, l, pr); }
int ai_state::add_move_to(vector3 *p, int l, bool w, int pr) { return REF(this)->cpp_add_move_to(p, l, w, pr); }
int ai_state::add_move_to_timed(vector3 *p, int l, float f, bool w, int ms) { return REF(this)->cpp_add_move_to_timed(p, l, f, w, ms); }
int ai_state::add_skill_from_behind(Character *t, int pr) { return REF(this)->cpp_add_skill_from_behind(t, pr); }
int ai_state::knock_down_local(int ms) { return REF(this)->cpp_knock_down_local(ms); }
void ai_state::knock_down(int ms) { REF(this)->cpp_knock_down(ms); }
int ai_state::disable_2f_local() { return REF(this)->cpp_disable_2f_local(); }
void ai_state::disable_2f() { REF(this)->cpp_disable_2f(); }
void ai_state::disable_31() { REF(this)->cpp_disable_31(); }
int ai_state::add_hide() { return REF(this)->cpp_add_hide(); }
int ai_state::add_sneak() { return REF(this)->cpp_add_sneak(); }
void ai_state::attack_target(Character *t) { REF(this)->cpp_attack_target(t); }
void ai_state::attack_target_sub10(Character *t) { REF(this)->cpp_attack_target_sub10(t); }
void ai_state::net_attack_target(Character *t) { REF(this)->cpp_net_attack_target(t); }
void ai_state::start_travel(bool w) { REF(this)->cpp_start_travel(w); }
void ai_state::charge_target(Character *t) { REF(this)->cpp_charge_target(t); }
void ai_state::travel_to_current_dest() { REF(this)->cpp_travel_to_current_dest(); }
void ai_state::enter_sneaking() { REF(this)->cpp_enter_sneaking(); }
void ai_state::enter_hiding(int e) { REF(this)->cpp_enter_hiding(e); }
int ai_state::save(ubyte *o) { return REF(this)->cpp_save(o); }
int ai_state::load(const ubyte *i) { return REF(this)->cpp_load(i); }
void ai_global_init() { cpp_ai_global_init(); }
void ai_do_frame() { cpp_ai_do_frame(); }
void ai_state::enter_combat() { REF(this)->cpp_enter_combat(); }
bool ai_state::is_disabled_2c() { return REF(this)->cpp_is_disabled_2c(); }
bool ai_state::is_knocked_down() { return REF(this)->cpp_is_knocked_down(); }
bool ai_state::is_disabled_2e() { return REF(this)->cpp_is_disabled_2e(); }
bool ai_state::is_disabled_any() { return REF(this)->cpp_is_disabled_any(); }
bool ai_state::can_be_knocked_down() { return REF(this)->cpp_can_be_knocked_down(); }
void cast_effect_tracks_reset() { cpp_cast_effect_tracks_reset(); }
void cast_effect_track_add(int s, int h) { cpp_cast_effect_track_add(s, h); }
int cast_effect_track_count() { return cpp_cast_effect_track_count(); }

// ---- building a world ----
static void rand_vec(vector3 *v, float r) { v->x = wr_f(-r, r); v->y = wr_f(-r * 0.2f, r * 0.2f); v->z = wr_f(-r, r); }
static void unit_vec(vector3 *v)
{
    float a = wr_f(0, 6.2831853f);
    v->x = (float)cos(a); v->y = 0.0f; v->z = (float)sin(a);
}
static int rand_handle() { return wr_in(8) == 0 ? -1 : 100 + wr_in(NCHAR + 1); }   // 106: no such character
static int pick(const int *v, int n) { return v[wr_in(n)]; }

static void build_world()
{
    static const int types[] = { 7, 7, 9, 5, 5, 4, 1, 3 };
    static const unsigned flag_bits[] = { 0x1, 0x8, 0x80, 0x100, 0x400, 0x800, 0x4000, 0x100000, 0x8000000 };
    static const int modes[] = { -1, 0, 1, 1, 2, 2, 3, 3, 3, 4, 6, 8, 8, 9, 9, 10, 10, 12 };
    static const int subs[] = { -1, 0, 1, 2, 6, 8, 0x9, 0xb, 0xc, 0xd, 0xe, 0xf, 0x10, 0x11, 0x16, 0x17, 0x1f, 0x2c, 0x2d, 0x2e, 0x3f };
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(paths, 0, sizeof paths);
    memset(players, 0, sizeof players);
    memset(mps, 0, sizeof mps);
    memset(fxs, 0, sizeof fxs);
    memset(insts, 0, sizeof insts);
    memset(bases, 0, sizeof bases);
    for (int i = 0; i < NINFO; i++) {
        char_info *in = (char_info *)infos[i].bytes;
        static const int species[] = { 0, 0x51, 0x9f, 0xa3, 0x3c, 7 };
        in->species = species[wr_in(6)];
        in->size = wr_in(4);
        in->alert_sound.handle = wr_in(3) == 0 ? -1 : wr_in(20);
        in->num_target_points = wr_in(3) == 0 ? 0 : 2;
        in->detection_range = wr_f(1.0f, 12.0f);
        in->flags = (wr_in(4) == 0 ? 0x8u : 0u) | (wr_in(4) == 0 ? 0x10u : 0u) | (wr_in(4) == 0 ? 0x20u : 0u);
        in->head_height = wr_f(0.5f, 2.5f);
    }
    for (int i = 0; i < NPATH; i++) {
        rand_vec(&paths[i].pos, 8.0f);
        paths[i].layer = wr_in(3);
        paths[i].next = (i + 1 < NPATH && wr_in(2)) ? &paths[i + 1] : NULL;   // chains run forward only (acyclic)
    }
    Character *prev = &living_list;
    obj *oprev = &obj_active_list;
    for (int i = 0; i < NCHAR; i++) {
        Character *c = ch(i);
        c->type = types[wr_in(8)];
        unsigned f = 0;
        for (unsigned b : flag_bits)
            if (wr_in(4) == 0)
                f |= b;
        c->flags = f;
        c->obj_flags = wr_in(4);
        rand_vec(&c->pos, 8.0f);
        if (wr_in(4) == 0) {   // near another character (the 2 m tests, the 5 cm path start)
            c->pos = ch(wr_in(i + 1))->pos;
            c->pos.x += wr_f(-1.0f, 1.0f);
        }
        rand_vec(&c->last_pos, 8.0f);
        rand_vec(&c->centre_offset, 0.5f);
        unit_vec(&c->orient.fvec);
        c->orient.rvec.x = c->orient.fvec.z; c->orient.rvec.y = 0.0f; c->orient.rvec.z = -c->orient.fvec.x;
        c->orient.uvec.y = 1.0f;
        c->handle = 100 + i;
        c->team = wr_in(3);
        c->info = (char_info *)infos[wr_in(NINFO)].bytes;
        c->layer = wr_in(3);
        c->forward_speed = wr_in(3) == 0 ? 0.5f : wr_f(0.0f, 3.0f);
        c->run_speed = wr_f(1.0f, 3.0f);
        c->walk_speed = wr_f(0.3f, 1.0f);
        c->frametime = wr_f(0.0f, 0.1f);
        c->slowdown_rate = wr_f(0.0f, 2.0f);
        c->mount_link = wr_in(3) == 0 ? -1 : rand_handle();
        c->cutscene_object = wr_in(3) - 1;
        c->prop_tag = wr_in(9);
        c->default_prop_tag = wr_in(9);
        c->stance_blend = wr_f(0, 1);
        c->instance = (character_instance *)cinst[i];
        ai_state *a = &c->ai;
        a->owner = c;
        a->mode = pick(modes, sizeof modes / sizeof *modes);
        a->submode = pick(subs, sizeof subs / sizeof *subs);
        a->prev_mode = pick(modes, sizeof modes / sizeof *modes);
        a->prev_submode = pick(subs, sizeof subs / sizeof *subs);
        a->combat_style = wr_in(7) - 1;
        static const unsigned aflag_bits[] = { 0x1, 0x2, 0x4, 0x8, 0x10, 0x40, 0x80, 0x200, 0x10000000, 0x80000000u };
        unsigned af = 0;
        for (unsigned b : aflag_bits)
            if (wr_in(3) == 0)
                af |= b;
        a->flags = af;
        rand_vec(&a->travel_dest, 8.0f);
        a->target = rand_handle();
        a->prev_target = wr_in(3) == 0 ? -1 : rand_handle();
        a->_unk7c = wr_in(10) - 1;   // 8: one past the array (the event counter)
        a->handle_slot = wr_in(5) - 1;
        a->mode_target = wr_in(10);
        a->priority = wr_in(1000);
        a->cur_goal = wr_in(4);
        a->disable_ms = wr_in(5000);
        for (int k = 0; k < 5; k++) {
            ai_goal *g = &a->goals[k];
            g->type = wr_in(18);
            g->flags = wr_();
            g->id = wr_in(4);
            g->time = wr_f(0, 100);
            g->priority = wr_in(2000) - 1;
            rand_vec(&g->pos, 8.0f);
            g->layer = wr_in(3);
            g->spell = wr_in(0x70);
            g->target = rand_handle();
            g->arg = wr_f(0, 30);
            g->path = wr_in(2) ? &paths[wr_in(NPATH)] : NULL;
            a->attackers[k].handle = rand_handle();
            *(int *)&a->attackers[k].timer = wr_in(5000);
        }
        for (int k = 0; k < 8; k++)
            a->attack_point_users[k] = rand_handle();
        a->path = wr_in(3) ? &paths[wr_in(NPATH)] : NULL;
        a->path_start = a->path && wr_in(2) ? a->path->pos : c->pos;
        a->path_start.x += wr_in(2) ? 0.01f : wr_f(-1.0f, 1.0f);
        a->path_flags = (ubyte)wr_();
        *(int *)&a->timer = wr_in(5000);
        *(int *)&a->timer19c = wr_in(5000);
        prev->live_next = c;
        prev = c;
        oprev->next = c;
        oprev = c;
    }
    prev->live_next = &living_list;
    oprev->next = &obj_active_list;
    for (int i = 0; i <= NCHAR; i++) {
        Player *p = (Player *)players[i].bytes;
        p->mp_owner = &mps[wr_in(2)];
    }
    for (int i = 0; i < 2; i++) {
        mps[i].flags = wr_() & 0x19;
        *(int *)&mps[i].move_update_timer = wr_in(500);
    }
    for (int i = 0; i < NFX; i++) {
        effect_object *e = (effect_object *)fxs[i].bytes;
        e->instance = wr_in(4) ? (vfx_instance *)insts[i].bytes : NULL;
        ((vfx_instance *)insts[i].bytes)->id_bits = (unsigned)wr_in(8) << 9 | wr_in(512);
    }
    for (int i = 0; i < NBASE; i++)
        ((vfx_base *)bases[i].bytes)->num_frames = (short)(wr_in(4) == 0 ? 15 * wr_in(5) : wr_in(300));
    cur_character = wr_in(4) ? ch(wr_in(NCHAR)) : NULL;
    static const int gflags[] = { 0, 1, 1, 2, 3, 0x21, 0x20, 0x22 };
    game_flags = gflags[wr_in(8)];
    cutscene_active_count = wr_in(3) == 0;
    cutscene_frametime = wr_f(0.0f, 0.05f);
    reported_frametime = wr_f(0.01f, 0.05f);
    // ai_frame reads mp_local_player unchecked in multiplayer (the game sets it there).
    mp_local_player = (game_flags & 2) || wr_in(4) ? &mps[wr_in(2)] : NULL;
    world_mouse_target_handle = 100 + wr_in(NCHAR + 1);
    slowdown_scaler = wr_f(1.0f, 5.0f);
    ai_move_flags = wr_();
    rand_vec(&ai_move_dir, 1.0f);
    ai_do_frame_active = wr_in(2) != 0;
    for (int k = 0; k < MAX_CAST_EFFECT_TRACKS; k++) {
        cast_effect_tracks[k].spell = wr_in(3) == 0 ? -1 : wr_in(0x30);
        cast_effect_tracks[k].handle = 200 + wr_in(NFX);
        cast_effect_tracks[k].time = wr_f(-0.01f, 0.1f);
    }
    int *p = (int *)&ai_prof;
    for (int k = 0; k < (int)(sizeof ai_prof / 4); k++)
        p[k] = (int)wr_() >> (wr_in(2) ? 0 : 12);
    for (int k = 0; k < NUM_AI_STATES; k++)
        ai_mode_frame_counts[k] = wr_in(100);
    for (int k = 0; k < 16; k++)
        rand_vec(&ai_directions[k], 1.0f);
}

// ---- the state compared after each side ----
static unsigned char out_buf[256];
struct world_state {
    char_slot c[NCHAR];
    info_slot i[NINFO];
    ai_path p[NPATH];
    player_slot pl[NCHAR + 1];
    mp_player mp[2];
    fx_slot fx[NFX];
    cast_effect_track tracks[MAX_CAST_EFFECT_TRACKS];
    ai_profile prof;
    vector3 move_dir, dirs[16];
    unsigned move_flags;
    int mode_counts[NUM_AI_STATES];
    bool active;
    unsigned char out[256];
    long long ret;
};
static void save_state(world_state *s, long long ret)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->p, paths, sizeof paths);
    memcpy(s->pl, players, sizeof players);
    memcpy(s->mp, mps, sizeof mps);
    memcpy(s->fx, fxs, sizeof fxs);
    memcpy(s->tracks, cast_effect_tracks, sizeof cast_effect_tracks);
    memcpy(&s->prof, &ai_prof, sizeof ai_prof);
    s->move_dir = ai_move_dir;
    memcpy(s->dirs, ai_directions, sizeof ai_directions);
    s->move_flags = ai_move_flags;
    memcpy(s->mode_counts, ai_mode_frame_counts, sizeof ai_mode_frame_counts);
    s->active = ai_do_frame_active;
    memcpy(s->out, out_buf, sizeof out_buf);
    s->ret = ret;
}
static void restore_state(const world_state *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(paths, s->p, sizeof paths);
    memcpy(players, s->pl, sizeof players);
    memcpy(mps, s->mp, sizeof mps);
    memcpy(fxs, s->fx, sizeof fxs);
    memcpy(cast_effect_tracks, s->tracks, sizeof cast_effect_tracks);
    memcpy(&ai_prof, &s->prof, sizeof ai_prof);
    ai_move_dir = s->move_dir;
    memcpy(ai_directions, s->dirs, sizeof ai_directions);
    ai_move_flags = s->move_flags;
    memcpy(ai_mode_frame_counts, s->mode_counts, sizeof ai_mode_frame_counts);
    ai_do_frame_active = s->active;
    memcpy(out_buf, s->out, sizeof out_buf);
}

// ---- one call of function f, on one side ----
enum { NFUNC = RS_AI_FUNCS };
static const char *const names[NFUNC] = {
    "call_for_help", "init", "shutdown", "reset", "reset_party_member", "count_attack_slots_used", "attack_slot_direction",
    "pick_attack_slot", "claim_attack_slot", "offset_point_sideways", "ai_frame", "ai_update_perception",
    "is_traveling_sub0", "is_traveling_sub1", "is_following_leader", "is_combat_e_or_sneak_attack", "is_attacking",
    "is_combat_sub10", "is_combat_sub16_17", "is_combat_sub16", "is_casting", "is_combat_sub11", "is_mode", "set_mode",
    "get_mode", "set_18", "get_combat_style", "path_get_destination", "count_engaged_attackers", "count_attackers",
    "can_backstab_target", "go_inactive", "go_idle", "go_mount_idle", "begin_emerge", "class_die", "travel_to_xyz",
    "travel_to_point", "path_begin", "set_path", "path_find_new", "path_find_append", "path_to", "add_travel", "add_attack",
    "set_combat_mode_goal", "add_cast_spell", "add_cast_at_target", "add_cast_at_point", "add_move_to",
    "add_move_to_timed", "add_skill_from_behind", "knock_down_local", "knock_down", "disable_2f_local", "disable_2f",
    "disable_31", "add_hide", "add_sneak", "attack_target", "attack_target_sub10", "net_attack_target", "start_travel",
    "charge_target", "travel_to_current_dest", "enter_sneaking", "enter_hiding", "save", "load", "ai_global_init",
    "ai_do_frame", "enter_combat", "is_disabled_2c", "is_knocked_down", "is_disabled_2e", "is_disabled_any",
    "can_be_knocked_down", "cast_effect_tracks_reset", "cast_effect_track_add", "cast_effect_track_count",
};
struct args {
    int self, other, i1, i2, i3;
    float f;
    bool b, b2;
    int path;
};
static long long pidx(const ai_path *p)
{
    for (int i = 0; i < NPATH; i++)
        if (p == &paths[i])
            return i;
    return p ? 99 : -1;
}
static long long run(int f, const args &a, bool rust)
{
    Character *me = ch(a.self), *ot = ch(a.other);
    ai_state *s = &me->ai;
    ai_state_ai_cpp *cs = static_cast<ai_state_ai_cpp *>(s);
    vector3 *out = (vector3 *)out_buf;
    vector3 *base = (vector3 *)(out_buf + 16);
    ai_path *pa = a.path >= 0 ? &paths[a.path] : NULL;
    static const int set_modes[] = { -1, 0, 1, 2, 2, 3, 3, 3, 4, 6, 8, 9, 10, 12 };
    static const int set_subs[] = { -1, 0, 1, 6, 0xb, 0xe, 0xf, 0x10, 0x15, 0x16, 0x1a, 0x1d, 0x2c, 0x3f };
    int sm = set_modes[(unsigned)a.i3 % 14], ss = set_subs[(unsigned)(a.i3 >> 4) % 14];
    // Steering toward the deep paths, in half the cases (the same on both sides: done before each side's call).
    if (f == 0 && a.b) {
        // call_for_help's goal: a monster with a sound, other idle monsters of its team without a target, close by.
        ((char_info *)me->info)->alert_sound.handle = 3;
        for (int k = 0; k < NCHAR; k++) {
            Character *c = ch(k);
            c->type = 5;
            c->team = me->team;
            c->ai.target = (k & 1) ? -1 : c->ai.target;
            c->ai.mode = (k & 2) ? 1 : c->ai.mode;
            c->pos = me->pos;
            c->pos.x += 0.5f * (float)k;
        }
    }
    if ((f == 52 || f == 53 || f == 72 || f == 73 || f == 74 || f == 75) && a.b) {
        // The disabled sub-modes, and a second knock-down while down (knock_down_local's timer branch).
        me->ai.mode = 8;
        me->ai.submode = 0x2c + (a.i3 & 1);
        ((char_info *)me->info)->flags &= ~0x8u;
        me->ai.submode = (f == 52 || f == 53) ? 0x2d : me->ai.submode + ((a.i3 >> 1) & 1);
    }
    if (f == 11 && a.b) {
        // ai_update_perception's sphere test: an active, idle, visible monster outside multiplayer and cutscenes.
        game_flags &= ~0x22;
        me->obj_flags = 1;
        me->flags &= ~(0x8u | 0x80u);
        me->type = 5;
        me->ai.mode = 1;
        me->ai.flags |= 0x40;
    }
    switch (f) {
    case 0: rust ? rs_ai_call_for_help(s) : cs->cpp_call_for_help(); return 0;
    case 1: rust ? rs_ai_init(s) : cs->cpp_init(); return 0;
    case 2: rust ? rs_ai_shutdown(s) : cs->cpp_shutdown(); return 0;
    case 3: rust ? rs_ai_reset(s) : cs->cpp_reset(); return 0;
    case 4: rust ? rs_ai_reset_party_member(s) : cs->cpp_reset_party_member(); return 0;
    case 5: return rust ? rs_ai_count_attack_slots_used(s) : cs->cpp_count_attack_slots_used();
    case 6: rust ? rs_ai_attack_slot_direction(s, out, a.i1) : cs->cpp_attack_slot_direction(out, a.i1); return 0;
    case 7: return rust ? rs_ai_pick_attack_slot(s, ot) : cs->cpp_pick_attack_slot(ot);
    case 8:
        rust ? rs_ai_claim_attack_slot(s, ch(a.i2 % NCHAR), ot, a.i3 % 3000, a.i1)
             : cs->cpp_claim_attack_slot(ch(a.i2 % NCHAR), ot, a.i3 % 3000, a.i1);
        return 0;
    case 9: rust ? rs_ai_offset_point_sideways(s, out, base) : cs->cpp_offset_point_sideways(out, base); return 0;
    case 10: rust ? rs_ai_frame(me) : cpp_ai_frame(me); return 0;
    case 11: return rust ? rs_ai_update_perception(me) : cpp_ai_update_perception(me);
    case 12: return rust ? rs_ai_is_traveling_sub0(s) : cs->cpp_is_traveling_sub0();
    case 13: return rust ? rs_ai_is_traveling_sub1(s) : cs->cpp_is_traveling_sub1();
    case 14: return rust ? rs_ai_is_following_leader(s) : cs->cpp_is_following_leader();
    case 15: return rust ? rs_ai_is_combat_e_or_sneak_attack(s) : cs->cpp_is_combat_e_or_sneak_attack();
    case 16: return rust ? rs_ai_is_attacking(s) : cs->cpp_is_attacking();
    case 17: return rust ? rs_ai_is_combat_sub10(s) : cs->cpp_is_combat_sub10();
    case 18: return rust ? rs_ai_is_combat_sub16_17(s) : cs->cpp_is_combat_sub16_17();
    case 19: return rust ? rs_ai_is_combat_sub16(s) : cs->cpp_is_combat_sub16();
    case 20: return rust ? rs_ai_is_casting(s) : cs->cpp_is_casting();
    case 21: return rust ? rs_ai_is_combat_sub11(s) : cs->cpp_is_combat_sub11();
    case 22: return rust ? rs_ai_is_mode(s, sm, ss) : cs->cpp_is_mode(sm, ss);
    case 23: return rust ? rs_ai_set_mode(s, sm, ss) : cs->cpp_set_mode(sm, ss);
    case 24: return rust ? rs_ai_get_mode(s) : cs->cpp_get_mode();
    case 25: rust ? rs_ai_set_18(s, a.i1) : cs->cpp_set_18(a.i1); return 0;
    case 26: return rust ? rs_ai_get_combat_style(s) : cs->cpp_get_combat_style();
    case 27: return rust ? rs_ai_path_get_destination(s, out) : cs->cpp_path_get_destination(out);
    case 28: return rust ? rs_ai_count_engaged_attackers(s, a.b) : cs->cpp_count_engaged_attackers(a.b);
    case 29: return rust ? rs_ai_count_attackers(s) : cs->cpp_count_attackers();
    case 30: return rust ? rs_ai_can_backstab_target(s, ot) : cs->cpp_can_backstab_target(ot);
    case 31: rust ? rs_ai_go_inactive(s) : cs->cpp_go_inactive(); return 0;
    case 32: rust ? rs_ai_go_idle(s) : cs->cpp_go_idle(); return 0;
    case 33: rust ? rs_ai_go_mount_idle(s) : cs->cpp_go_mount_idle(); return 0;
    case 34: rust ? rs_ai_begin_emerge(s) : cs->cpp_begin_emerge(); return 0;
    case 35: rust ? rs_ai_class_die(s) : cs->cpp_class_die(); return 0;
    case 36: rust ? rs_ai_travel_to_xyz(s, out) : cs->cpp_travel_to_xyz(*out); return 0;
    case 37: rust ? rs_ai_travel_to_point(s, out, a.i3) : cs->cpp_travel_to_point(out, a.i3); return 0;
    case 38: rust ? rs_ai_path_begin(s) : cs->cpp_path_begin(); return 0;
    case 39: return pidx(rust ? rs_ai_set_path(s, base, pa) : cs->cpp_set_path(base, pa));
    case 40:
        return pidx(rust ? rs_ai_path_find_new(s, out, a.i2, base, a.i1, a.i3 & 3, a.f)
                         : cs->cpp_path_find_new(out, a.i2, base, a.i1, a.i3 & 3, a.f));
    case 41:
        return pidx(rust ? rs_ai_path_find_append(s, out, a.i2, base, a.i1, a.i3 & 3, a.f)
                         : cs->cpp_path_find_append(out, a.i2, base, a.i1, a.i3 & 3, a.f));
    case 42:
        return rust ? rs_ai_path_to(s, out, a.i1, base, a.i2, 77, a.i3 & 3, a.b, a.b2)
                    : cs->cpp_path_to(out, a.i1, base, a.i2, 77, a.i3 & 3, a.b, a.b2);
    case 43: return rust ? rs_ai_add_travel(s, out, a.i2, a.i3, a.b) : cs->cpp_add_travel(out, a.i2, a.i3, a.b);
    case 44: return rust ? rs_ai_add_attack(s, ot, a.i3) : cs->cpp_add_attack(ot, a.i3);
    case 45: return rust ? rs_ai_set_combat_mode_goal(s, a.b, a.i3) : cs->cpp_set_combat_mode_goal(a.b, a.i3);
    case 46: return rust ? rs_ai_add_cast_spell(s, a.i1, a.i3) : cs->cpp_add_cast_spell(a.i1, a.i3);
    case 47:
        return rust ? rs_ai_add_cast_at_target(s, a.i1, a.b ? ot : NULL, a.i3) : cs->cpp_add_cast_at_target(a.i1, a.b ? ot : NULL, a.i3);
    case 48: return rust ? rs_ai_add_cast_at_point(s, a.i1, out, a.i2, a.i3) : cs->cpp_add_cast_at_point(a.i1, out, a.i2, a.i3);
    case 49: return rust ? rs_ai_add_move_to(s, out, a.i2, a.b, a.i3) : cs->cpp_add_move_to(out, a.i2, a.b, a.i3);
    case 50: return rust ? rs_ai_add_move_to_timed(s, out, a.i2, a.f, a.b, a.i3) : cs->cpp_add_move_to_timed(out, a.i2, a.f, a.b, a.i3);
    case 51: return rust ? rs_ai_add_skill_from_behind(s, ot, a.i3) : cs->cpp_add_skill_from_behind(ot, a.i3);
    case 52: return rust ? rs_ai_knock_down_local(s, a.i3 % 5000) : cs->cpp_knock_down_local(a.i3 % 5000);
    case 53: rust ? rs_ai_knock_down(s, a.i3 % 5000) : cs->cpp_knock_down(a.i3 % 5000); return 0;
    case 54: return rust ? rs_ai_disable_2f_local(s) : cs->cpp_disable_2f_local();
    case 55: rust ? rs_ai_disable_2f(s) : cs->cpp_disable_2f(); return 0;
    case 56: rust ? rs_ai_disable_31(s) : cs->cpp_disable_31(); return 0;
    case 57: return rust ? rs_ai_add_hide(s) : cs->cpp_add_hide();
    case 58: return rust ? rs_ai_add_sneak(s) : cs->cpp_add_sneak();
    case 59: rust ? rs_ai_attack_target(s, ot) : cs->cpp_attack_target(ot); return 0;
    case 60: rust ? rs_ai_attack_target_sub10(s, ot) : cs->cpp_attack_target_sub10(ot); return 0;
    case 61: rust ? rs_ai_net_attack_target(s, a.b ? ot : NULL) : cs->cpp_net_attack_target(a.b ? ot : NULL); return 0;
    case 62: rust ? rs_ai_start_travel(s, a.b) : cs->cpp_start_travel(a.b); return 0;
    case 63: rust ? rs_ai_charge_target(s, ot) : cs->cpp_charge_target(ot); return 0;
    case 64: rust ? rs_ai_travel_to_current_dest(s) : cs->cpp_travel_to_current_dest(); return 0;
    case 65: rust ? rs_ai_enter_sneaking(s) : cs->cpp_enter_sneaking(); return 0;
    case 66: rust ? rs_ai_enter_hiding(s, a.i1) : cs->cpp_enter_hiding(a.i1); return 0;
    case 67: return rust ? rs_ai_save(s, out_buf + 1) : cs->cpp_save(out_buf + 1);   // unaligned, as a chunk may be
    case 68: return rust ? rs_ai_load(s, out_buf + 3) : cs->cpp_load(out_buf + 3);
    case 69: rust ? rs_ai_global_init() : cpp_ai_global_init(); return 0;
    case 70: rust ? rs_ai_do_frame() : cpp_ai_do_frame(); return 0;
    case 71: rust ? rs_ai_enter_combat(s) : cs->cpp_enter_combat(); return 0;
    case 72: return rust ? rs_ai_is_disabled_2c(s) : cs->cpp_is_disabled_2c();
    case 73: return rust ? rs_ai_is_knocked_down(s) : cs->cpp_is_knocked_down();
    case 74: return rust ? rs_ai_is_disabled_2e(s) : cs->cpp_is_disabled_2e();
    case 75: return rust ? rs_ai_is_disabled_any(s) : cs->cpp_is_disabled_any();
    case 76: return rust ? rs_ai_can_be_knocked_down(s) : cs->cpp_can_be_knocked_down();
    case 77: rust ? rs_ai_cast_effect_tracks_reset() : cpp_cast_effect_tracks_reset(); return 0;
    case 78: rust ? rs_ai_cast_effect_track_add(a.i1 * 7, 199 + a.i2) : cpp_cast_effect_track_add(a.i1 * 7, 199 + a.i2); return 0;
    case 79: return rust ? rs_ai_cast_effect_track_count() : cpp_cast_effect_track_count();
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
    const bool trace = getenv("AI_DIFFTEST_TRACE") != NULL;   // names each case on stderr (a crash names its case)
    world_rng = seed * 0x9e3779b97f4a7c15ull + 1;
    for (long n = 0; n < cases; n++) {
        build_world();
        int f = (int)(n % NFUNC);
        args a;
        a.self = wr_in(NCHAR);
        a.other = wr_in(NCHAR);
        a.i1 = wr_in(8) - 2;
        a.i2 = wr_in(4) - 1;
        a.i3 = (int)(wr_() & 0x7fffffff);
        a.f = wr_f(0.0f, 10.0f);
        a.b = wr_in(2) != 0;
        a.b2 = wr_in(2) != 0;
        a.path = wr_in(NPATH + 1) - 1;
        for (int k = 0; k < 256; k += 4) {
            float v = wr_f(-8.0f, 8.0f);
            memcpy(out_buf + k, &v, 4);
        }
        if (f == 68) {
            // load's record: the goal targets as name hashes, some of them a character's.
            for (int g = 0; g < 5; g++) {
                static const char *const hn[] = { "joseph", "golem", "", "nobody" };
                const char *s = hn[wr_in(4)];
                unsigned h = 5381;
                for (; *s; s++)
                    h = h * 33 + (unsigned char)*s;
                memcpy(out_buf + 3 + 4 + g * 48 + 40, &h, 4);
            }
        }
        uint64_t mseed = wr_() | ((uint64_t)wr_() << 32) | 1;
        save_state(&before, 0);
        if (trace)
            fprintf(stderr, "case %ld %s\n", n, names[f]);

        mock_rng = mseed;
        log_len = 0;
        long long r1 = run(f, a, false);
        save_state(&after_cpp, r1);
        memcpy(log_cpp, call_log, log_len);
        size_t len_cpp = log_len;

        restore_state(&before);
        mock_rng = mseed;
        log_len = 0;
        long long r2 = run(f, a, true);
        save_state(&after_rs, r2);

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
                    printf("  cpp: ...%.500s\n  rs:  ...%.500s\n", log_cpp + from, call_log + from);
                } else if (!strcmp(what, "state")) {
                    const unsigned char *x = (const unsigned char *)&after_cpp, *y = (const unsigned char *)&after_rs;
                    for (size_t k = 0; k < sizeof after_cpp; k++)
                        if (x[k] != y[k]) {
                            printf("  first byte %zu (chars end at %zu, a char is %zu): cpp %02x rs %02x\n", k, sizeof chars,
                                   sizeof(Character), x[k], y[k]);
                            break;
                        }
                } else {
                    printf("  cpp %lld rs %lld\n", r1, r2);
                }
            }
        }
        restore_state(&before);
    }
    printf("ai difftest: %ld cases, seed %llu: %ld differences\n", cases, (unsigned long long)seed, total);
    for (int f = 0; f < NFUNC; f++)
        printf("  %-28s %ld calls %ld differences\n", names[f], calls[f], diffs[f]);
    return total ? 1 : 0;
}
