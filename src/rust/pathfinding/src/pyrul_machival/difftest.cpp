// The differential test of the Rust port's pyrul_machival module (2026-12-15, round 4: src/rust/notes/pyrul_machival.md;
// tools/rust-pyrul_machival-difftest.mjs builds and runs it). Not original code, no game files. Modelled on the
// small_bosses difftest of round 3.
//
// All 52 functions of the Pyrul and Machival units run on stand-ins. Each case builds a random world of six fake
// characters (zeroed Character records with random positions, orientations, flags, AI modes and targets, AI groups,
// combat states and opponents, HP, layers, current moves and char_info records, linked into living_list), up to four
// party members (party_list), a ring of fake effects (fx_active_list), random fight states (`pyrul` and `machival`
// with every stage, timer, move pointer, offense point index -1..9 and hit count; the 17 move pointers) and a random
// multiplayer state (game_flags, mp_local_player), then calls one function on the C++ reference body (cpp_<name>, the
// units compiled with RUST_PYRUL_MACHIVAL) and, from the same start, on the Rust export (rs_pyrul_machival_<name>).
// Compared: the return value (floats by bits), every byte of the six characters, their char_info and instance
// records, both state objects whole (the tail padding a sixth Pyrul hit writes and the teleport table a sixth Machival
// hit writes included), the move pointers, ai_move_flags, the console argument globals, the out-parameters, and the
// ordered log of the calls into other C++ (the mocks below, each logging its arguments, floats as bits).
//
// The mocks answer from the world's state, from per-case data and from one deterministic generator (frand and rand
// draw from it, reset to the same per-case seed before each side), so both sides get the same answers for the same
// call sequence: a call made in another order, with another argument, or one draw more or less shows up as a
// difference. Some cases put a value on a rounding boundary (the cone and reach dots, the two "< 64" tests) so that the
// width mutants of tools/rust-pyrul_machival-difftest.mjs can be caught. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/pyrul_machival_rust.h"
#include "engine/objects/objects.h"
#include "engine/effects/fx.h"
#include "levelscripts/script_internal.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"

// ---- a small generator for the worlds (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (float)(rnd() & 0xffffff) / 16777216.0f * (hi - lo); }
static uint32_t hsh(uint32_t a, uint32_t b) { uint32_t h = a * 2654435761u ^ (b + 0x9e3779b9u + (a << 6) + (a >> 2)); h ^= h >> 15; h *= 2246822519u; h ^= h >> 13; return h; }
static uint32_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint32_t salt; // per case: the mocks' hashed answers change from case to case

// ---- the game's random numbers: one LCG (as the CRT's rand), reset per side ----
static uint32_t game_rand;
static int grand() { game_rand = game_rand * 214013u + 2531011u; return (game_rand >> 16) & 0x7fff; }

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

// ---- the fake world ----
enum { NCHAR = 6, NPARTY = 4, NGROUPS = 2, NFX = 4, NNAV = 6 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[256]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
static player_slot players[NPARTY];
static move_info cur_moves[NCHAR];
static unsigned char fake_moves[4][sizeof(move_info)];
static ai_group groups[NGROUPS];
struct alignas(16) nav_slot { unsigned char bytes[sizeof(navpoint)]; };
static nav_slot navs[NNAV];
struct alignas(16) fx_slot { unsigned char bytes[sizeof(effect_object)]; };
static fx_slot fxs[NFX];
struct alignas(16) mp_slot { unsigned char bytes[sizeof(mp_player)]; };
static mp_slot mp_me;
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static Player *pl(int i) { return (Player *)players[i].bytes; }
static effect_object *fxo(int i) { return (effect_object *)fxs[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai || p == &ch(i)->combat)
            return i;
    return p ? -2 : -1;
}
static int nav_index(const void *p)
{
    for (int k = 0; k < NNAV; k++)
        if (p == navs[k].bytes)
            return k;
    return p ? -2 : -1;
}

// Per-case answers of the mocks that are not functions of their arguments.
static boss_target case_list[5];
static int case_list_n, case_attackers, case_fireballs;
static bool case_busy;
static float case_elapsed;

// The mock normalisations (the generator uses the same, to place values on rounding boundaries).
static void mock_normalize(vector3 *v, bool safe, float *len)
{
    double l = __builtin_sqrt(v->x * (double)v->x + v->y * (double)v->y + v->z * (double)v->z);
    if (!safe || l > 1e-6) {
        v->x = (float)(v->x / l);
        v->y = (float)(v->y / l);
        v->z = (float)(v->z / l);
    } else {
        v->x = 1.0f;
        v->y = 0.0f;
        v->z = 0.0f;
    }
    if (len)
        *len = (float)l;
}

// The mocks: every game function the units (and the glue's shims for them) call.
Character *living_from_handle(int h)
{
    logf("lfh(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
static int next_arg_type, next_arg_int;
void process_command(int types)
{
    logf("process_command(%d) ", types);
    arg_type = next_arg_type;
    command_argument_int = next_arg_int;
}
void print_to_console(const char *text, int flags) { logf("print(%s,%d) ", text, flags); }
float frand()
{
    float f = (float)grand() * (1.0f / 32768.0f);
    logf("frand=%08x ", fb(f));
    return f;
}
extern "C" int __cdecl rand(void)
{
    int r = grand();
    logf("rand=%d ", r);
    return r;
}
int rand_int_range(int lo, int hi)
{
    int r = lo + (int)(hsh(grand(), salt) % 1000) * (hi - lo) / 1000;
    logf("rand_int_range(%d,%d)=%d ", lo, hi, r);
    return r;
}
int rand_weighted_index(float *w, int n)
{
    logf("rwi(%d", n);
    uint32_t h = salt;
    for (int i = 0; i < n; i++) {
        logf(",%08x", fb(w[i]));
        h = hsh(h, fb(w[i]));
    }
    int r = (int)(h % (unsigned)(n + 1)) - 1;
    logf(")=%d ", r);
    return r;
}
static int timer_index(const GameTimer *t)
{
    const char *p = (const char *)t;
    if (p >= (const char *)&pyrul && p < (const char *)(&pyrul + 1))
        return (int)(p - (const char *)&pyrul);
    if (p >= (const char *)&machival && p < (const char *)(&machival + 1))
        return 0x1000 + (int)(p - (const char *)&machival);
    return -1;
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
void GameTimer::SetRandomTimeout(int lo, int hi) { logf("SetRandomTimeout(%d,%d,%d) ", timer_index(this), lo, hi); value = lo + hi * 3; }
void GameTimer::invalidate() { logf("invalidate(%d) ", timer_index(this)); value = -1; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return ((unsigned)value >> 1) % 3 != 0; }
int GameTimer::GetElapsedTime() { logf("get_elapsed(%d) ", timer_index(this)); return (int)((unsigned)value % 16000u); }
int ai_state::set_mode(int m, int sub)
{
    logf("set_mode(%d,%d,%d) ", char_index(this), m, sub);
    mode = m;
    submode = sub;
    return 1;
}
void ai_state::go_idle()
{
    logf("go_idle(%d) ", char_index(this));
    mode = 1;
    submode = -1;
}
void ai_state::enter_combat() { logf("enter_combat(%d) ", char_index(this)); }
int ai_state::count_attackers() { logf("count_attackers(%d) ", char_index(this)); return case_attackers; }
bool ai_state::combat_approach(Character *t)
{
    logf("approach(%d,%d) ", char_index(this), char_index(t));
    submode = (int[]){ -1, 0xf, 0x16, 0x17, 0x20 }[hsh(char_index(t) + 3, salt) % 5];   // changes the sub-mode the frame switches on
    return true;
}
void ai_state::combat_melee_attack(Character *t) { logf("melee(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_close_in(Character *t) { logf("close_in(%d,%d) ", char_index(this), char_index(t)); }
bool ai_state::combat_face_target(Character *t) { logf("face(%d,%d) ", char_index(this), char_index(t)); return hsh(char_index(t) + 9, salt) & 1; }
int ai_state::boss_get_attack_move_id() { logf("move_id(%d) ", char_index(this)); return 0x55; }
void ai_state::claim_attack_slot(Character *self, Character *attacker, int ms, int slot)
{
    logf("claim(%d,%d,%d,%d,%d) ", char_index(this), char_index(self), char_index(attacker), ms, slot);
}
void ai_state::alert_guards_of_target(Character *attacker) { logf("alert(%d,%d) ", char_index(this), char_index(attacker)); }
int ai_state::add_cast_at_target(int spell, Character *target, int priority)
{
    logf("add_cast(%d,%d,%d,%d) ", char_index(this), spell, char_index(target), priority);
    return 2;
}
int ai_state::add_cast_at_point(int spell, vector3 *pos, int layer, int priority)
{
    logf("add_cast_pt(%d,%d,%08x,%08x,%08x,%d,%d) ", char_index(this), spell, fb(pos->x), fb(pos->y), fb(pos->z), layer, priority);
    return 3;
}
bool ai_state::is_attacking() { logf("is_attacking(%d) ", char_index(this)); return mode == 3 && (submode == 0xf || submode == 0x17); }
bool ai_state::is_combat_sub16() { logf("is_sub16(%d) ", char_index(this)); return mode == 3 && submode == 0x16; }
bool ai_state::is_mode(int m, int sub) { logf("is_mode(%d,%d,%d) ", char_index(this), m, sub); return mode == m && (sub == -1 || submode == sub); }
void ai_state::disable_2f() { logf("disable_2f(%d) ", char_index(this)); }
bool ai_state::can_be_knocked_down() { logf("can_kd(%d) ", char_index(this)); return hsh(char_index(this) + 21, salt) % 3 != 0; }
void ai_state::knock_down(int ms) { logf("knock_down(%d,%d) ", char_index(this), ms); }
bool living_combat::is_busy() { logf("is_busy(%d) ", char_index(this)); return case_busy; }
bool living_combat::update(int move_id) { logf("combat_update(%d,%d) ", char_index(this), move_id); return true; }
bool living_combat_test_defense(living_combat *c, living_combat *opp)
{
    logf("test_defense(%d,%d) ", char_index(c), char_index(opp));
    return hsh(char_index(opp), salt) & 1;
}
bool living_combat_resolve_hit_vs(living_combat *c, living_combat *opp)
{
    logf("resolve_hit(%d,%d) ", char_index(c), char_index(opp));
    return true;
}
move_info *Character::get_current_move()
{
    logf("get_current_move(%d) ", char_index(this));
    return hsh(handle, salt ^ 77) & 1 ? (move_info *)fake_moves[0] : NULL;
}
move_info *Character::find_move(int category, int id)
{
    logf("find_move(%d,%d,%d) ", char_index(this), category, id);
    return hsh(handle * 7 + category, id ^ salt) % 4 ? (move_info *)fake_moves[1 + (id & 1)] : NULL;
}
int Character::play_move(int move, float speed, bool keep, bool clear_actions, bool held)
{
    // the move arrives as the pointer's low 32 bits: logged as its fake_moves index
    int k = -1;
    for (int i = 0; i < 4; i++)
        if ((int)(intptr_t)fake_moves[i] == move)
            k = i;
    logf("play_move(%d,%d,%08x,%d,%d,%d) ", char_index(this), k, fb(speed), keep, clear_actions, held);
    return (int)(hsh(handle, move ^ salt) % 9) - 1;
}
bool Character::move_finished(int move) { logf("move_finished(%d,%d) ", char_index(this), move); return hsh(handle, move ^ salt) & 1; }
int Character::move_trigger_fired(int trigger, bool latch) { logf("trigger(%d,%d,%d) ", char_index(this), trigger, latch); return 1; }
void Character::set_6ac(float v) { logf("set_6ac(%d,%08x) ", char_index(this), fb(v)); }
int Character::get_max_stat(int stat)
{
    logf("get_max_stat(%d,%d) ", char_index(this), stat);
    int r = (int)(hsh(handle, stat ^ salt) % 900);
    return r < 40 ? 0 : r;
}
float Character::distance_between_edges(Character *other, bool a, int b)
{
    logf("dist_edges(%d,%d,%d,%d) ", char_index(this), char_index(other), a, b);
    return (float)(hsh(handle, other->handle ^ salt) % 2000) / 100.0f;
}
int Character::perform_spell_cast(int spell, bool arg) { logf("perform_cast(%d,%d,%d) ", char_index(this), spell, arg); return 4; }
float character_instance::get_anim_elapsed(int anim)
{
    logf("anim_elapsed(%d,%d) ", (int)(((inst_slot *)this) - instances), anim);
    return case_elapsed;
}
int ca_character::find_mesh_tag(const char *name)
{
    int i = (int)((unsigned char (*)[64])this - fake_skeletons);
    unsigned h = 2166136261u;
    for (const char *p = name; *p; p++)
        h = (h ^ (unsigned char)*p) * 16777619u;
    int r = (hsh(h, i ^ salt) % 4 == 0) ? -1 : (int)(hsh(h, i + 7) % 40);
    logf("find_mesh_tag(%d,%s)=%d ", i, name, r);
    return r;
}
void character_instance::get_bone_world_transform(int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                                  vector3 *out_pos)
{
    int i = (int)(((inst_slot *)this) - instances);
    logf("bone(%d,%d,%08x,%08x) ", i, bone, fb(inst_pos->x), fb(inst_orient->fvec.z));
    uint32_t h = hsh(bone, fb(inst_pos->x));
    out_pos->x = inst_pos->x + (float)(h & 0xff) / 64.0f;
    out_pos->y = inst_pos->y + (float)((h >> 8) & 0xff) / 64.0f;
    out_pos->z = inst_pos->z - (float)((h >> 16) & 0xff) / 64.0f;
    memcpy(out_orient, inst_orient, sizeof *out_orient);
    out_orient->uvec.x = (float)((h >> 3) & 0x3ff) / 512.0f - 1.0f;
    out_orient->uvec.z = (float)((h >> 13) & 0x3ff) / 512.0f - 1.0f;
}
void matrix::set_from_forward(const vector3 &fwd)
{
    logf("set_from_forward(%08x,%08x,%08x) ", fb(fwd.x), fb(fwd.y), fb(fwd.z));
    vector3 f = fwd;
    fvec = f;
    uvec.x = 0.0f;
    uvec.y = 1.0f;
    uvec.z = 0.0f;
    rvec.x = f.z;
    rvec.y = 0.0f;
    rvec.z = -f.x;
}
void matrix::set_from_forward_up(const vector3 &fwd, const vector3 &up)
{
    logf("set_from_forward_up(%08x,%08x,%08x,%08x,%08x,%08x) ", fb(fwd.x), fb(fwd.y), fb(fwd.z), fb(up.x), fb(up.y), fb(up.z));
    vector3 f = fwd, u = up;
    fvec = f;
    uvec = u;
    rvec.x = f.y * u.z;
    rvec.y = f.z * u.x;
    rvec.z = f.x * u.y;
}
void matrix::set_from_angles(float p, float b, float h)
{
    logf("set_from_angles(%08x,%08x,%08x) ", fb(p), fb(b), fb(h));
    rvec.x = h;
    rvec.y = p;
    rvec.z = b;
    uvec.x = 0.0f;
    uvec.y = 1.0f;
    uvec.z = 0.0f;
    fvec.x = h * 0.5f;
    fvec.y = 0.25f;
    fvec.z = h - 1.0f;
}
void vector3::normalize()
{
    logf("normalize(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    mock_normalize(this, false, NULL);
}
void vector3::normalize_safe()
{
    logf("normalize_safe(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    mock_normalize(this, true, NULL);
}
float vector3::normalize_safe_length()
{
    logf("normalize_safe_length(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    float l;
    mock_normalize(this, true, &l);
    return l;
}
void spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    logf("cast_execute(%d,%d,%d,", char_index(caster), spell, target);
    if (pos)
        logf("%08x,%08x,%08x", fb(pos->x), fb(pos->y), fb(pos->z));
    else
        logf("NULL");
    logf(",%d,%d,%d,%d) ", layer, a, source_type, b);
}
int spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start, const matrix *orient)
{
    logf("missile(%d,%d,%d,%d,%08x,%08x,%08x,%08x,%08x) ", spell, missile, char_index(caster), char_index(target), fb(start->x),
         fb(start->y), fb(start->z), fb(orient->uvec.x), fb(orient->fvec.z));
    return 3;
}
int spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    logf("ground_fx(%d,%d,%08x,%08x,%08x,%d,%08x,%08x,%08x) ", spell, caster, fb(pos->x), fb(pos->y), fb(pos->z), owner,
         fb(orient->rvec.x), fb(orient->rvec.y), fb(orient->rvec.z));
    return 17;
}
int fx_count_spells_1a_1d_4e() { logf("fx_count "); return case_fireballs; }
int boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    logf("list_build(%d,%p) ", char_index(boss), (void *)table);
    for (int i = 0; i < case_list_n; i++)
        list[i] = case_list[i];
    return case_list_n;
}
int boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur_target, bool exclude_cur, unsigned int mask)
{
    logf("list_pick(%d,%p,%d,%d,%u) ", count, (void *)table, cur_target, exclude_cur, mask);
    if (count <= 0)
        return -1;
    uint32_t h = hsh(cur_target ^ mask, salt);
    if (h % 5 == 0)
        return -1;
    return list[h % (unsigned)count].character ? list[h % (unsigned)count].character->handle : -1;
}
int boss_target_list_find(boss_target *list, int count, int handle)
{
    logf("list_find(%d,%d) ", count, handle);
    for (int i = 0; i < count; i++)
        if (list[i].character && list[i].character->handle == handle)
            return i;
    return -1;
}
static const char *const offense_names[10] = { "$offense01", "$offense02", "$offense03", "$offense04", "$offense05",
                                               "$offense06", "$offense07", "$offense08", "$offense09", "$offense10" };
const char *offense_point_name(int i) { logf("offense_point_name(%d) ", i); return offense_names[i]; }
void boss_ai_parse_table(const char *filename, int num_stages, boss_attack table[][BOSS_MAX_OFFENSE_POINTS], int n)
{
    logf("parse_table(%s,%d,%p,%d) ", filename, num_stages, (void *)table, n);
    for (int s = 0; s < num_stages; s++)
        for (int k = 0; k < BOSS_MAX_OFFENSE_POINTS; k++) {
            table[s][k].variation = s * 100 + k + n;
            table[s][k].enabled = 1;
        }
}
navpoint *navpoint_find(const char *name)
{
    int k = name[7] - '1';
    logf("navpoint_find(%s) ", name);
    if (k < 0 || k >= NNAV || hsh(k, salt) % 4 == 0)
        return NULL;
    return (navpoint *)navs[k].bytes;
}
void mp_send_swi_boss(Character *boss, int mode, int submode) { logf("swi_boss(%d,%d,%d) ", char_index(boss), mode, submode); }

// The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust; here
// they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-pyrul_machival-difftest.mjs renames
// the glue object's other functions, so these win; the glue still provides the Rust's shims pyrul_machival_cb_*).
static ai_state_pm_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_pm_cpp *>(s); }
void cmd_pyrul_stage() { cpp_cmd_pyrul_stage(); }
void cmd_pyrul_combat() { cpp_cmd_pyrul_combat(); }
void pyrul_target_filter(Character *b, boss_target *t) { cpp_pyrul_target_filter(b, t); }
void pyrul_timer_a_reset(Character *c) { cpp_pyrul_timer_a_reset(c); }
void pyrul_timer_b_reset(Character *c) { cpp_pyrul_timer_b_reset(c); }
void pyrul_stage1_reset(Character *c) { cpp_pyrul_stage1_reset(c); }
void pyrul_unload() { cpp_pyrul_unload(); }
void ai_state::pyrul_ai_idle() { cpp_ai(this)->cpp_pyrul_ai_idle(); }
void ai_state::pyrul_boss_load() { cpp_ai(this)->cpp_pyrul_boss_load(); }
void pyrul_init_move_ptrs() { cpp_pyrul_init_move_ptrs(); }
void ai_state::pyrul_check_stage() { cpp_ai(this)->cpp_pyrul_check_stage(); }
void ai_state::pyrul_ai_frame() { cpp_ai(this)->cpp_pyrul_ai_frame(); }
int ai_state::pyrul_choose_attack() { return cpp_ai(this)->cpp_pyrul_choose_attack(); }
void pyrul_timer_set_random(int a, int b) { cpp_pyrul_timer_set_random(a, b); }
void pyrul_update_attack_points(Character *c) { cpp_pyrul_update_attack_points(c); }
bool pyrul_cast_special(Character *c, int a) { return cpp_pyrul_cast_special(c, a); }
void pyrul_get_missile_origin(Character *c, matrix *o, vector3 *p) { cpp_pyrul_get_missile_origin(c, o, p); }
void pyrul_fire_attack(Character *b, Character *t) { cpp_pyrul_fire_attack(b, t); }
float pyrul_move_range(Character *c) { return cpp_pyrul_move_range(c); }
int pyrul_is_own_move(Character *c) { return cpp_pyrul_is_own_move(c); }
bool pyrul_attack_test_class0(Character *c) { return cpp_pyrul_attack_test_class0(c); }
bool pyrul_point_in_attack_cone(Character *c, boss_attack *m) { return cpp_pyrul_point_in_attack_cone(c, m); }
bool pyrul_attack_test_class2(Character *c) { return cpp_pyrul_attack_test_class2(c); }
void pyrul_resolve_hit(Character *c) { cpp_pyrul_resolve_hit(c); }
int random_stun_duration() { return cpp_random_stun_duration(); }
void cmd_machival_combat() { cpp_cmd_machival_combat(); }
void machival_filter_target(Character *b, boss_target *t) { cpp_machival_filter_target(b, t); }
bool machival_offense_point_reaches(Character *c, boss_attack *m) { return cpp_machival_offense_point_reaches(c, m); }
void machival_reset_timers() { cpp_machival_reset_timers(); }
void machival_find_teleports() { cpp_machival_find_teleports(); }
void ai_state::machival_ai_idle() { cpp_ai(this)->cpp_machival_ai_idle(); }
void ai_state::machival_boss_load() { cpp_ai(this)->cpp_machival_boss_load(); }
void machival_init_move_tables() { cpp_machival_init_move_tables(); }
void ai_state::machival_ai_frame() { cpp_ai(this)->cpp_machival_ai_frame(); }
void machival_count_targets_in_reach(Character *b, int *r, int *m, int *o, boss_target *l, int n)
{
    cpp_machival_count_targets_in_reach(b, r, m, o, l, n);
}
int machival_pick_random_party_member() { return cpp_machival_pick_random_party_member(); }
int ai_state::machival_ai_select_action() { return cpp_ai(this)->cpp_machival_ai_select_action(); }
void machival_set_attack_timer(int a, int b) { cpp_machival_set_attack_timer(a, b); }
void machival_update_offense_points(Character *c) { cpp_machival_update_offense_points(c); }
void ai_state::machival_cast_spell_at(int s, vector3 *p, int l) { cpp_ai(this)->cpp_machival_cast_spell_at(s, p, l); }
void ai_state::machival_cast_spell(int s, Character *t) { cpp_ai(this)->cpp_machival_cast_spell(s, t); }
void ai_state::machival_check_stage() { cpp_ai(this)->cpp_machival_check_stage(); }
void ai_state::machival_ai_melee(Character *t) { cpp_ai(this)->cpp_machival_ai_melee(t); }
void machival_knock_down_party(Character *b, Character *t) { cpp_machival_knock_down_party(b, t); }
int machival_get_attack_kind() { return cpp_machival_get_attack_kind(); }
bool machival_attack_test(Character *c) { return cpp_machival_attack_test(c); }
bool machival_collect_area_hits(Character *c) { return cpp_machival_collect_area_hits(c); }
void machival_apply_area_hits(Character *c) { cpp_machival_apply_area_hits(c); }
bool ai_state::machival_teleport(int i) { return cpp_ai(this)->cpp_machival_teleport(i); }
void ai_state::machival_ai_special_move() { cpp_ai(this)->cpp_machival_ai_special_move(); }
void ai_state::machival_ai_wait_move_end() { cpp_ai(this)->cpp_machival_ai_wait_move_end(); }
void machival_unload() { cpp_machival_unload(); }

// ---- one case ----
static boss_attack **const pyrul_ptrs[11] = { &pyrul_move_1_0, &pyrul_move_1_1, &pyrul_move_1_2, &pyrul_move_2_0,
                                              &pyrul_move_2_1, &pyrul_move_2_2, &pyrul_move_2_3, &pyrul_move_3_0,
                                              &pyrul_move_3_1, &pyrul_move_3_2, &pyrul_move_3_3 };
static const int pyrul_slots[11] = { 0, 1, 2, 10, 11, 12, 13, 20, 21, 22, 23 };
static boss_attack **const mach_ptrs[6] = { &machival_move_melee, &machival_move_1, &machival_move_2, &machival_move_3,
                                            &machival_move_4, &machival_move_5 };
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    inst_slot in[NCHAR];
    unsigned char py[sizeof(pyrul_boss)];
    unsigned char mc[sizeof(machival_boss)];
    boss_attack *pyp[11], *mcp[6];
    unsigned int move_flags;
    unsigned int arg_type;
    int arg_int;
};
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->in, instances, sizeof instances);
    memcpy(s->py, &pyrul, sizeof pyrul);
    memcpy(s->mc, &machival, sizeof machival);
    for (int k = 0; k < 11; k++)
        s->pyp[k] = *pyrul_ptrs[k];
    for (int k = 0; k < 6; k++)
        s->mcp[k] = *mach_ptrs[k];
    s->move_flags = ai_move_flags;
    s->arg_type = arg_type;
    s->arg_int = command_argument_int;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(instances, s->in, sizeof instances);
    memcpy(&pyrul, s->py, sizeof pyrul);
    memcpy(&machival, s->mc, sizeof machival);
    for (int k = 0; k < 11; k++)
        *pyrul_ptrs[k] = s->pyp[k];
    for (int k = 0; k < 6; k++)
        *mach_ptrs[k] = s->mcp[k];
    ai_move_flags = s->move_flags;
    arg_type = s->arg_type;
    command_argument_int = s->arg_int;
}
static bool same(const snapshot *a, const snapshot *b, const char **what)
{
#define CMP(field, name)                                                                                              \
    if (memcmp(&a->field, &b->field, sizeof a->field)) {                                                              \
        *what = name;                                                                                                 \
        return false;                                                                                                 \
    }
    CMP(c, "characters") CMP(i, "char_info") CMP(in, "instances") CMP(py, "pyrul") CMP(mc, "machival")
    CMP(pyp, "pyrul move pointers") CMP(mcp, "machival move pointers") CMP(move_flags, "ai_move_flags")
    CMP(arg_type, "arg_type") CMP(arg_int, "command_argument_int")
#undef CMP
    return true;
}

static int random_handle()
{
    int k = rnd_in(10);
    if (k < 7)
        return ch(rnd_in(NCHAR))->handle;
    if (k < 9)
        return -1;
    return 900 + rnd_in(10);
}
static vector3 rnd_v(float r) { vector3 v; v.x = rnd_f(-r, r); v.y = rnd_f(-r / 4, r / 4); v.z = rnd_f(-r, r); return v; }
static int rnd_timer() { return rnd_in(6) == 0 ? -1 : rnd_in(100000); }
static void random_attacks(boss_attack *a, int n)
{
    static const int sp[] = { -1, -1, 0x1d, 0x3a, 0x4d, 0x4e, 0x4f, 0x3b, 5 };
    for (int k = 0; k < n; k++) {
        a[k].offense_point = rnd_in(11) - 1;   // -1 (every retail move) .. 9
        a[k].range_min = rnd_f(0, 4);
        a[k].range_max = rnd_f(2, 40);
        a[k].cos_max_angle = rnd_f(-1, 1);
        a[k].enabled = rnd_in(4) != 0;
        a[k].spell = sp[rnd_in(9)];
        a[k].variation = rnd_in(300);
        a[k].flags = rnd() & 0x1f;
    }
}
static void random_points(boss_offense_point *p, int n)
{
    for (int k = 0; k < n; k++) {
        p[k].tag = rnd_in(40);
        p[k].dir = rnd_v(1.0f);
        p[k].pos = rnd_v(30.0f);
    }
}
static void random_threats(boss_threat *t)
{
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        t[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            t[k].threat[j] = rnd_f(-400.0f, 300.0f);
        t[k].timer.value = rnd_timer();
    }
}
// A move pointer: one of the table's records mostly, sometimes another record or NULL.
static boss_attack *pick_move(boss_attack *table, int n, boss_attack **ptrs, int np)
{
    int m = rnd_in(10);
    if (m == 0)
        return NULL;
    if (m < 8)
        return *ptrs ? ptrs[rnd_in(np)] : NULL;
    return &table[rnd_in(n)];
}

static void random_world()
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    memset(players, 0, sizeof players);
    memset(groups, 0, sizeof groups);
    memset(fxs, 0, sizeof fxs);
    salt = rnd();
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->flags = rnd() & 0x30;
        info->attack_radius = rnd_f(0, 8);
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i].bytes;
        c->instance->character = (ca_character *)fake_skeletons[i];
        c->instance->_unkb4 = (ubyte)rnd();
        c->handle = 100 + i * 3 + rnd_in(3);
        c->type = rnd_in(3) ? 7 : 4;
        c->ai.owner = c;
        cur_moves[i].anim = rnd_in(30);
        c->cur_move = &cur_moves[i];
        c->pos = rnd_v(30.0f);
        c->centre_offset = rnd_v(2.0f);
        c->orient.rvec = rnd_v(1.0f);
        c->orient.uvec = rnd_v(1.0f);
        c->orient.fvec = rnd_v(1.0f);
        c->flags = rnd() & (CF_HIDDEN | 0x1 | 0x80 | 0x400);
        c->obj_flags = rnd() & 7;
        c->ai.target = random_handle();
        c->ai.mode = rnd_in(4) ? 3 : rnd_in(12);
        c->ai.submode = rnd_in(4) ? (int[]){ 15, 0x16, 0x17, 0x33, 0x34, -1, 0x20 }[rnd_in(7)] : rnd_in(64);
        c->ai.priority = rnd_in(100);
        c->ai.group = rnd_in(4) ? &groups[rnd_in(NGROUPS)] : NULL;
        c->combat.state = rnd_in(3);
        c->combat.target = random_handle();
        c->combat.owner = c;
        c->combat.opponent = &ch(rnd_in(NCHAR))->combat;
        c->hp = rnd_in(6) == 0 ? 0.0f : (rnd_in(8) == 0 ? -rnd_f(0, 50) : rnd_f(0, 900));
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(8);
    }
    for (int g = 0; g < NGROUPS; g++) {
        groups[g].count = rnd_in(7);   // up to six members: a sixth hit overflows the five-entry hit lists
        for (int k = 0; k < 6; k++)
            groups[g].members[k] = random_handle();
    }
    for (int k = 0; k < NNAV; k++) {
        navpoint *n = (navpoint *)navs[k].bytes;
        n->heading = rnd_f(-3.2f, 3.2f);
        n->pos = rnd_v(50.0f);
    }
    // living_list (only its links are read through living_from_handle's mock): unused here.
    // party_list: up to four members
    Player *pp = &party_list;
    int np = rnd_in(NPARTY + 1);
    for (int i = 0; i < np; i++) {
        pl(i)->handle = random_handle();
        pp->next = pl(i);
        pp = pl(i);
    }
    pp->next = &party_list;
    // fx_active_list: a ring of up to four effects, now and then one of the boss's current animation
    effect_object *fp = &fx_active_list;
    int nf = rnd_in(NFX + 1);
    for (int i = 0; i < nf; i++) {
        effect_object *e = fxo(i);
        e->owner = rnd_in(2) ? ch(rnd_in(NCHAR))->handle : 5;
        e->source = rnd_in(8);
        e->handle = 300 + i;
        fp->fx_next = e;
        fp = e;
    }
    fp->fx_next = &fx_active_list;
    cur_character = ch(rnd_in(NCHAR));
    for (int k = 0; k < 0x70; k++)
        spells[k].variation = rnd_in(200);
    game_flags = rnd() & 0x23;
    mp_local_player = rnd_in(3) ? (mp_player *)mp_me.bytes : NULL;
    ((mp_player *)mp_me.bytes)->flags = rnd() & 1;
    ai_move_flags = rnd() & 0xff;

    // Pyrul
    unsigned char *p = (unsigned char *)&pyrul;
    for (size_t k = 0; k < sizeof pyrul; k++)
        p[k] = (unsigned char)rnd();
    pyrul.stage = rnd_in(10) == 0 ? rnd_in(6) - 1 : 1 + rnd_in(3);
    pyrul.target_stage = rnd_in(3) ? 0 : rnd_in(6) - 1;
    pyrul.missile_bone = rnd_in(3) ? rnd_in(40) : -1;
    pyrul.combat_enabled = rnd() & 1;
    random_threats(pyrul.threat);
    pyrul.num_offense_points = rnd_in(11);
    random_points(pyrul.offense_points, 10);
    for (int s = 0; s < 3; s++)
        random_attacks(pyrul.attacks[s], BOSS_MAX_OFFENSE_POINTS);
    for (int k = 0; k < 11; k++)
        *pyrul_ptrs[k] = &pyrul.attacks[0][0] + pyrul_slots[k];
    if (rnd_in(8) == 0)
        *pyrul_ptrs[rnd_in(11)] = &pyrul.attacks[rnd_in(3)][rnd_in(10)];
    boss_attack *pyp[11];
    for (int k = 0; k < 11; k++)
        pyp[k] = *pyrul_ptrs[k];
    pyrul.cur_move = pick_move(&pyrul.attacks[0][0], 30, pyp, 11);
    pyrul.move_timer.value = rnd_timer();
    pyrul.target = random_handle();
    pyrul.target_timer.value = rnd_timer();
    pyrul.timer_a.value = rnd_timer();
    pyrul.timer_b.value = rnd_timer();
    pyrul.num_hits = rnd_in(7);
    for (int k = 0; k < 5; k++)
        pyrul.hits[k] = random_handle();
    // Machival
    unsigned char *m = (unsigned char *)&machival;
    for (size_t k = 0; k < sizeof machival; k++)
        m[k] = (unsigned char)rnd();
    machival.combat_enabled = rnd() & 1;
    machival.timers_started = rnd() & 1;
    random_threats(machival.threat);
    machival.num_offense_points = rnd_in(11);
    random_points(machival.offense_points, 10);
    random_attacks(machival.attacks[0], BOSS_MAX_OFFENSE_POINTS);
    for (int k = 0; k < 6; k++)
        *mach_ptrs[k] = &machival.attacks[0][k];
    if (rnd_in(8) == 0)
        *mach_ptrs[rnd_in(6)] = &machival.attacks[0][rnd_in(10)];
    boss_attack *mcp[6];
    for (int k = 0; k < 6; k++)
        mcp[k] = *mach_ptrs[k];
    machival.current_move = pick_move(&machival.attacks[0][0], 10, mcp, 6);
    machival.target_handle = random_handle();
    GameTimer *mt[7] = { &machival.attack_timer, &machival.teleport_timer, &machival.spell100_timer, &machival.spell101_timer,
                         &machival.spell102_timer, &machival.party_spell_timer, &machival.timer_310 };
    for (GameTimer *t : mt)
        t->value = rnd_timer();
    machival.cast_anim = rnd_in(8) - 1;
    machival.casting_spell = rnd_in(3) ? -1 : 0x64 + rnd_in(3);
    machival.area_hit_count = rnd_in(7);
    for (int k = 0; k < 5; k++)
        machival.area_hits[k] = random_handle();
    for (int k = 0; k < 6; k++)
        machival.teleports[k] = (navpoint *)navs[rnd_in(NNAV)].bytes;
    machival.teleport_navpoint = rnd_in(4) ? (navpoint *)navs[rnd_in(NNAV)].bytes : NULL;
    machival.teleport_pos = rnd_v(1.0f);

    arg_type = rnd();
    command_argument_int = rnd();
    next_arg_type = rnd_in(3) ? ARG_INT : (rnd_in(2) ? 0 : ARG_INT | 2);
    next_arg_int = rnd_in(7) - 2;
    // boss_target_list_build's answer and the other per-case answers
    case_list_n = rnd_in(6) == 0 ? 0 : 1 + rnd_in(5);
    for (int k = 0; k < case_list_n; k++) {
        case_list[k].character = rnd_in(8) ? ch(rnd_in(NCHAR)) : NULL;
        case_list[k].dist = rnd_f(0, 30);
        case_list[k].score = 0.0f;
        case_list[k].flags = rnd() & 0x1f;
    }
    case_attackers = rnd_in(4);
    case_busy = rnd_in(4) == 0;
    case_fireballs = rnd_in(5);
    int e = rnd_in(10);
    case_elapsed = e == 0 ? rnd_f(0, 69) : e == 1 ? 69.0f : e == 2 ? (float)NAN : rnd_f(60, 110);
}

static const char *const fn_names[] = {
    "cmd_pyrul_stage", "cmd_pyrul_combat", "pyrul_target_filter", "pyrul_timer_a_reset", "pyrul_timer_b_reset",
    "pyrul_stage1_reset", "pyrul_unload", "pyrul_ai_idle", "pyrul_boss_load", "pyrul_init_move_ptrs",
    "pyrul_check_stage", "pyrul_ai_frame", "pyrul_choose_attack", "pyrul_timer_set_random",
    "pyrul_update_attack_points", "pyrul_cast_special", "pyrul_get_missile_origin", "pyrul_fire_attack",
    "pyrul_move_range", "pyrul_is_own_move", "pyrul_attack_test_class0", "pyrul_point_in_attack_cone",
    "pyrul_attack_test_class2", "pyrul_resolve_hit", "random_stun_duration",
    "cmd_machival_combat", "machival_filter_target", "machival_offense_point_reaches", "machival_reset_timers",
    "machival_find_teleports", "machival_ai_idle", "machival_boss_load", "machival_init_move_tables",
    "machival_ai_frame", "machival_count_targets_in_reach", "machival_pick_random_party_member",
    "machival_ai_select_action", "machival_set_attack_timer", "machival_update_offense_points",
    "machival_cast_spell_at", "machival_cast_spell", "machival_check_stage", "machival_ai_melee",
    "machival_knock_down_party", "machival_get_attack_kind", "machival_attack_test", "machival_collect_area_hits",
    "machival_apply_area_hits", "machival_teleport", "machival_ai_special_move", "machival_ai_wait_move_end",
    "machival_unload",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };
static_assert(NFN == RS_PM_FUNCTIONS, "difftest: one entry per function");

struct args {
    Character *c, *t;
    boss_target bt;
    boss_attack *mv;
    matrix orient;
    vector3 pos;
    int lo, hi, spell, anim, index, layer;
    int counts[3];
    boss_target list[5];
    int n;
};

static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    ai_state_pm_cpp *k = cpp_ai(s);
    switch (f) {
    case 0: rust ? rs_pyrul_machival_cmd_pyrul_stage() : cpp_cmd_pyrul_stage(); return 0;
    case 1: rust ? rs_pyrul_machival_cmd_pyrul_combat() : cpp_cmd_pyrul_combat(); return 0;
    case 2: rust ? rs_pyrul_machival_pyrul_target_filter(a->c, &a->bt) : cpp_pyrul_target_filter(a->c, &a->bt); return 0;
    case 3: rust ? rs_pyrul_machival_pyrul_timer_a_reset(a->c) : cpp_pyrul_timer_a_reset(a->c); return 0;
    case 4: rust ? rs_pyrul_machival_pyrul_timer_b_reset(a->c) : cpp_pyrul_timer_b_reset(a->c); return 0;
    case 5: rust ? rs_pyrul_machival_pyrul_stage1_reset(a->c) : cpp_pyrul_stage1_reset(a->c); return 0;
    case 6: rust ? rs_pyrul_machival_pyrul_unload() : cpp_pyrul_unload(); return 0;
    case 7: rust ? rs_pyrul_machival_pyrul_ai_idle(s) : k->cpp_pyrul_ai_idle(); return 0;
    case 8: rust ? rs_pyrul_machival_pyrul_boss_load(s) : k->cpp_pyrul_boss_load(); return 0;
    case 9: rust ? rs_pyrul_machival_pyrul_init_move_ptrs() : cpp_pyrul_init_move_ptrs(); return 0;
    case 10: rust ? rs_pyrul_machival_pyrul_check_stage(s) : k->cpp_pyrul_check_stage(); return 0;
    case 11: rust ? rs_pyrul_machival_pyrul_ai_frame(s) : k->cpp_pyrul_ai_frame(); return 0;
    case 12: return rust ? rs_pyrul_machival_pyrul_choose_attack(s) : k->cpp_pyrul_choose_attack();
    case 13: rust ? rs_pyrul_machival_pyrul_timer_set_random(a->lo, a->hi) : cpp_pyrul_timer_set_random(a->lo, a->hi); return 0;
    case 14: rust ? rs_pyrul_machival_pyrul_update_attack_points(a->c) : cpp_pyrul_update_attack_points(a->c); return 0;
    case 15: return rust ? rs_pyrul_machival_pyrul_cast_special(a->c, a->anim) : cpp_pyrul_cast_special(a->c, a->anim);
    case 16:
        rust ? rs_pyrul_machival_pyrul_get_missile_origin(a->c, &a->orient, &a->pos) : cpp_pyrul_get_missile_origin(a->c, &a->orient, &a->pos);
        return 0;
    case 17: rust ? rs_pyrul_machival_pyrul_fire_attack(a->c, a->t) : cpp_pyrul_fire_attack(a->c, a->t); return 0;
    case 18: {
        float r = rust ? rs_pyrul_machival_pyrul_move_range(a->c) : cpp_pyrul_move_range(a->c);
        return fb(r);
    }
    case 19: return rust ? rs_pyrul_machival_pyrul_is_own_move(a->c) : cpp_pyrul_is_own_move(a->c);
    case 20: return rust ? rs_pyrul_machival_pyrul_attack_test_class0(a->c) : cpp_pyrul_attack_test_class0(a->c);
    case 21: return rust ? rs_pyrul_machival_pyrul_point_in_attack_cone(a->t, a->mv) : cpp_pyrul_point_in_attack_cone(a->t, a->mv);
    case 22: return rust ? rs_pyrul_machival_pyrul_attack_test_class2(a->c) : cpp_pyrul_attack_test_class2(a->c);
    case 23: rust ? rs_pyrul_machival_pyrul_resolve_hit(a->c) : cpp_pyrul_resolve_hit(a->c); return 0;
    case 24: return rust ? rs_pyrul_machival_random_stun_duration() : cpp_random_stun_duration();
    case 25: rust ? rs_pyrul_machival_cmd_machival_combat() : cpp_cmd_machival_combat(); return 0;
    case 26: rust ? rs_pyrul_machival_machival_filter_target(a->c, &a->bt) : cpp_machival_filter_target(a->c, &a->bt); return 0;
    case 27:
        return rust ? rs_pyrul_machival_machival_offense_point_reaches(a->t, a->mv) : cpp_machival_offense_point_reaches(a->t, a->mv);
    case 28: rust ? rs_pyrul_machival_machival_reset_timers() : cpp_machival_reset_timers(); return 0;
    case 29: rust ? rs_pyrul_machival_machival_find_teleports() : cpp_machival_find_teleports(); return 0;
    case 30: rust ? rs_pyrul_machival_machival_ai_idle(s) : k->cpp_machival_ai_idle(); return 0;
    case 31: rust ? rs_pyrul_machival_machival_boss_load(s) : k->cpp_machival_boss_load(); return 0;
    case 32: rust ? rs_pyrul_machival_machival_init_move_tables() : cpp_machival_init_move_tables(); return 0;
    case 33: rust ? rs_pyrul_machival_machival_ai_frame(s) : k->cpp_machival_ai_frame(); return 0;
    case 34:
        rust ? rs_pyrul_machival_machival_count_targets_in_reach(a->c, &a->counts[0], &a->counts[1], &a->counts[2], a->list, a->n)
             : cpp_machival_count_targets_in_reach(a->c, &a->counts[0], &a->counts[1], &a->counts[2], a->list, a->n);
        return 0;
    case 35: return rust ? rs_pyrul_machival_machival_pick_random_party_member() : cpp_machival_pick_random_party_member();
    case 36: return rust ? rs_pyrul_machival_machival_ai_select_action(s) : k->cpp_machival_ai_select_action();
    case 37: rust ? rs_pyrul_machival_machival_set_attack_timer(a->lo, a->hi) : cpp_machival_set_attack_timer(a->lo, a->hi); return 0;
    case 38: rust ? rs_pyrul_machival_machival_update_offense_points(a->c) : cpp_machival_update_offense_points(a->c); return 0;
    case 39:
        rust ? rs_pyrul_machival_machival_cast_spell_at(s, a->spell, &a->pos, a->layer) : k->cpp_machival_cast_spell_at(a->spell, &a->pos, a->layer);
        return 0;
    case 40: rust ? rs_pyrul_machival_machival_cast_spell(s, a->spell, a->t) : k->cpp_machival_cast_spell(a->spell, a->t); return 0;
    case 41: rust ? rs_pyrul_machival_machival_check_stage(s) : k->cpp_machival_check_stage(); return 0;
    case 42: rust ? rs_pyrul_machival_machival_ai_melee(s, a->t) : k->cpp_machival_ai_melee(a->t); return 0;
    case 43: rust ? rs_pyrul_machival_machival_knock_down_party(a->c, a->t) : cpp_machival_knock_down_party(a->c, a->t); return 0;
    case 44: return rust ? rs_pyrul_machival_machival_get_attack_kind() : cpp_machival_get_attack_kind();
    case 45: return rust ? rs_pyrul_machival_machival_attack_test(a->c) : cpp_machival_attack_test(a->c);
    case 46: return rust ? rs_pyrul_machival_machival_collect_area_hits(a->c) : cpp_machival_collect_area_hits(a->c);
    case 47: rust ? rs_pyrul_machival_machival_apply_area_hits(a->c) : cpp_machival_apply_area_hits(a->c); return 0;
    case 48: return rust ? rs_pyrul_machival_machival_teleport(s, a->index) : k->cpp_machival_teleport(a->index);
    case 49: rust ? rs_pyrul_machival_machival_ai_special_move(s) : k->cpp_machival_ai_special_move(); return 0;
    case 50: rust ? rs_pyrul_machival_machival_ai_wait_move_end(s) : k->cpp_machival_ai_wait_move_end(); return 0;
    case 51: rust ? rs_pyrul_machival_machival_unload() : cpp_machival_unload(); return 0;
    }
    return 0;
}

// The boundary cases of the width mutants: values placed so that an f32 and an f64 form of a test disagree.
static float down_or_up(double d)
{
    // the float next to d on a random side: d < f, or f < d (when d is not a float)
    float f = (float)d;
    if (rnd_in(2)) {
        if ((double)f > d)
            f = nextafterf(f, -INFINITY);
    } else if ((double)f < d)
        f = nextafterf(f, INFINITY);
    return f;
}
// The cone tests: cos_max_angle right at the f64 dot of the target against the move's offense point.
static void boundary_cone(boss_offense_point *points, Character *t, boss_attack *mv)
{
    boss_offense_point *pt = &points[mv->offense_point];   // -1 included, as the code
    vector3 d;
    d.x = t->pos.x - pt->pos.x;
    d.y = 0.0f;
    d.z = t->pos.z - pt->pos.z;
    float len;
    mock_normalize(&d, true, &len);
    mv->range_max = len + 1.0f;
    double dot = (d.x * (double)pt->dir.x + d.y * (double)pt->dir.y) + d.z * (double)pt->dir.z;
    mv->cos_max_angle = (float)dot;
}
// The reach counts: the melee and move 1 cos right at the rounded dot of the first candidate.
static void boundary_reach(Character *boss)
{
    Character *target = NULL;
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == machival.target_handle)
            target = ch(i);
    if (!target || !case_list_n || !case_list[0].character)
        return;
    vector3 dir, d;
    dir.x = target->pos.x - boss->pos.x; dir.y = 0.0f; dir.z = target->pos.z - boss->pos.z;
    mock_normalize(&dir, true, NULL);
    d.x = case_list[0].character->pos.x - boss->pos.x; d.y = 0.0f; d.z = case_list[0].character->pos.z - boss->pos.z;
    mock_normalize(&d, true, NULL);
    double dot = (dir.y * (double)d.y + dir.x * (double)d.x) + d.z * (double)dir.z;
    machival_move_melee->range_max = case_list[0].dist + 1.0f;
    machival_move_melee->cos_max_angle = down_or_up(dot);
    machival_move_1->range_max = case_list[0].dist + 1.0f;
    machival_move_1->cos_max_angle = down_or_up(dot);
}
// The two "< 64" tests: a member / party character at a squared distance between 64 - 2^-19 and 64 from the boss
// (rounds to 64 in f32), in the horizontal plane (both tests see it).
static void boundary_64(Character *boss, Character *t)
{
    float x = 8.0f - 0x1p-21f;
    for (int k = 2000 + rnd_in(100); k < 4000; k++) {
        float y = k * 1e-6f;
        double s = (double)x * x + (double)y * y;
        if (s < 64.0 && (float)s == 64.0f) {
            boss->pos.x = 0.0f; boss->pos.y = 0.0f; boss->pos.z = 0.0f;
            t->pos.x = rnd_in(2) ? x : -x; t->pos.y = 0.0f; t->pos.z = rnd_in(2) ? y : -y;
            return;
        }
    }
}

static snapshot start, after_cpp, after_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long runs[NFN] = { 0 }, diffs[NFN] = { 0 }, total = 0;
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = rnd_in(NFN);
        args a0;
        memset(&a0, 0, sizeof a0);
        a0.c = ch(rnd_in(NCHAR));
        a0.t = ch(rnd_in(NCHAR));
        a0.bt.character = rnd_in(6) ? ch(rnd_in(NCHAR)) : NULL;
        a0.bt.dist = rnd_f(0, 20);
        a0.bt.score = rnd_f(0, 1);
        a0.bt.flags = rnd() & 0x1f;
        a0.mv = f == 21 ? &pyrul.attacks[rnd_in(3)][rnd_in(10)] : &machival.attacks[0][rnd_in(10)];
        a0.orient.rvec = rnd_v(1.0f);
        a0.orient.uvec = rnd_v(1.0f);
        a0.orient.fvec = rnd_v(1.0f);
        a0.pos = rnd_v(1.0f);
        static const int ranges[][2] = { { 20000, 30000 }, { 5000, 10000 }, { 15000, 25000 }, { 0, 1 } };
        int r = rnd_in(6);
        a0.lo = r < 4 ? ranges[r][0] : rnd_in(100000) - 50000;
        a0.hi = r < 4 ? ranges[r][1] : a0.lo + rnd_in(1 << 26);
        static const int spells_used[] = { 0x5b, 0x64, 0x65, 0x66, 0x1c, 0x4e };
        a0.spell = spells_used[rnd_in(6)];
        a0.anim = rnd_in(60) - 1;
        a0.index = rnd_in(10) - 2;
        a0.layer = rnd_in(3);
        a0.n = case_list_n;
        memcpy(a0.list, case_list, sizeof case_list);
        // the boundary cases (a quarter of the calls of the functions with a width mutant)
        if (rnd_in(4) == 0) {
            if (f == 21)
                boundary_cone(pyrul.offense_points, a0.t, a0.mv);
            else if (f == 27)
                boundary_cone(machival.offense_points, a0.t, a0.mv);
            else if (f == 34) {
                boundary_reach(a0.c);
                memcpy(a0.list, case_list, sizeof case_list);
            } else if (f == 43 || f == 46) {
                Character *t = f == 43 ? (party_list.next != &party_list ? living_from_handle(party_list.next->handle) : NULL)
                                       : (cur_character->ai.group && cur_character->ai.group->count
                                              ? living_from_handle(cur_character->ai.group->members[0]) : NULL);
                if (t && t != a0.c)
                    boundary_64(a0.c, t);
                if (f == 43 && machival.current_move && rnd_in(2))
                    machival.current_move->spell = 0x3b;
            }
        }
        // the teleport's sub-mode functions read the navpoint (NULL in the game only before a teleport)
        if ((f == 49 || f == 48) && machival.teleport_navpoint == NULL && rnd_in(2))
            machival.teleport_navpoint = (navpoint *)navs[0].bytes;
        if ((f == 49 || f == 33) && machival.teleport_navpoint == NULL)
            machival.teleport_navpoint = (navpoint *)navs[1].bytes;
        // the attack tests read the current move's offense point (the game calls them during a move)
        if ((f == 20 || f == 22) && pyrul.cur_move == NULL)
            pyrul.cur_move = pyrul_move_1_0;
        if (f == 45 && machival.current_move == NULL)
            machival.current_move = machival_move_melee;
        // the filters: half the time a candidate in close combat with the boss (the flag-1 test needs all three)
        if ((f == 2 || f == 26) && a0.bt.character && rnd_in(2)) {
            a0.bt.character->ai.target = a0.c->handle;
            a0.bt.character->ai.mode = 3;
            a0.bt.character->ai.submode = 0xf;
        }
        uint32_t rand_seed = rnd();
        take(&start);
        log_len = 0;
        call_log[0] = 0;
        if (argc > 3) { // trace: the case about to run (a crash names its case and function)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
            fflush(stderr);
        }

        args a;
        memcpy(&a, &a0, sizeof a); // memcpy: matrix has an out-of-line copy constructor
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_cpp = call(f, false, &a);
        take(&after_cpp);
        args a_cpp;
        memcpy(&a_cpp, &a, sizeof a);
        memcpy(log_cpp, call_log, log_len + 1);

        put(&start);
        memcpy(&a, &a0, sizeof a);
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_rs = call(f, true, &a);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
        else if (memcmp(&a_cpp.bt, &a.bt, sizeof a.bt) || memcmp(&a_cpp.orient, &a.orient, sizeof a.orient)
                 || memcmp(&a_cpp.pos, &a.pos, sizeof a.pos) || memcmp(a_cpp.counts, a.counts, sizeof a.counts))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s\n", n, fn_names[f], what);
                if (!strcmp(what, "pyrul") || !strcmp(what, "machival")) {
                    const unsigned char *x = what[0] == 'p' ? after_cpp.py : after_cpp.mc, *y = what[0] == 'p' ? after_rs.py : after_rs.mc;
                    size_t len = what[0] == 'p' ? sizeof after_cpp.py : sizeof after_cpp.mc;
                    for (size_t k = 0; k < len; k++)
                        if (x[k] != y[k]) {
                            printf("  %s +0x%zx: C++ %02x Rust %02x\n", what, k, x[k], y[k]);
                            break;
                        }
                }
                if (!strcmp(what, "call log")) {
                    size_t k = 0;
                    while (log_cpp[k] && log_cpp[k] == call_log[k])
                        k++;
                    size_t from = k > 120 ? k - 120 : 0;
                    printf("  C++:  ...%.300s\n  Rust: ...%.300s\n", log_cpp + from, call_log + from);
                }
            }
        }
        put(&start);
    }
    printf("pyrul_machival difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-38s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
