// The differential test of the Rust port's small_bosses module (2026-12-14, round 3: src/rust/notes/small_bosses.md;
// tools/rust-small_bosses-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 51 functions of the Murod, Murod Oni and Giant Salamanka units run on stand-ins. Each case builds a random world
// of six fake characters (zeroed Character records with random types, positions, orientations, flags, AI modes and
// targets, AI groups, combat states, HP, layers, current moves and char_info records with flinch move lists, linked
// into living_list), up to four party members (party_list), random fight states (the Murod's globals, `murod_oni`
// and its five move pointers, `gsal` with every stage, flag and timer value), then calls one function on the C++
// reference body (cpp_<name>, the units compiled with RUST_SMALL_BOSSES) and, from the same start, on the Rust export
// (rs_<name>). Compared: the return value, every byte of the six characters, their char_info and instance records,
// the three units' state, the level renderer's tint globals, ai_move_flags, the console argument globals, the
// out-parameters (the boss_target, the missile bone's matrix and position), and the ordered log of the calls into
// other C++ (the mocks below, each logging its arguments, floats as bits).
//
// The mocks answer from the world's state, from per-case data and from one deterministic generator (frand and rand
// draw from it, reset to the same per-case seed before each side, 15-bit values as the CRT's rand), so both sides get
// the same answers for the same call sequence: a call made in another order, with another argument, or one draw more
// or less shows up as a difference. AI modes are real fields (set_mode / go_idle write them); GameTimer elapsed and
// GetRemainingTime answer from the stored value. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/small_bosses_rust.h"
#include "engine/objects/objects.h"
#include "engine/ai/pathfinding.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/script_internal.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"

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
enum { NCHAR = 6, NPARTY = 4, NMOVES = 8, NGROUPS = 2 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[256]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
static player_slot players[NPARTY];
static move_info moves[NCHAR][NMOVES];
static move_info cur_moves[NCHAR];
static unsigned char fake_moves[4][sizeof(move_info)];
static ai_group groups[NGROUPS];
struct alignas(16) nav_slot { unsigned char bytes[sizeof(navpoint)]; };
static nav_slot navs[3];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static Player *pl(int i) { return (Player *)players[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai || p == &ch(i)->combat)
            return i;
    if (p == &living_list)
        return 100;
    return p ? -2 : -1;
}
static int move_index(const void *p)
{
    for (int k = 0; k < 4; k++)
        if (p == fake_moves[k])
            return k;
    return p ? -2 : -1;
}
static const char *const flinch_actions[] = {
    "stage1_flinch_area", "stage2_flinch_status", "STAGE3_FLINCH_LEFT", "stage2_flinch_right", "stage1_flinch_front",
    "stage3_flinch_Front", "stage2_flinch_xxxx", "stage3_flinch_area", "stage1_flinch_Status", "stage2_flinch_left",
};

// Per-case answers of the mocks that are not functions of their arguments.
static boss_target case_list[5];
static int case_list_n, case_attackers, case_fireballs;
static bool case_busy;
static float case_elapsed;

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
static int timer_index(const GameTimer *t)
{
    const char *p = (const char *)t;
    if (p >= (const char *)&gsal && p < (const char *)(&gsal + 1))
        return (int)(p - (const char *)&gsal);
    if (p >= (const char *)&murod_oni && p < (const char *)(&murod_oni + 1))
        return 0x1000 + (int)(p - (const char *)&murod_oni);
    const GameTimer *mt[4] = { &murod_attack_timer, &murod_leap_timer, &murod_heal_timer, &murod_spell_timer };
    for (int k = 0; k < 4; k++)
        if (t == mt[k])
            return 0x2000 + k;
    if (p >= (const char *)murod_threat_table && p < (const char *)(murod_threat_table + BOSS_MAX_THREATS))
        return 0x3000 + (int)(p - (const char *)murod_threat_table);
    return -1;
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return ((unsigned)value >> 1) % 3 != 0; }
int GameTimer::GetRemainingTime() { logf("remaining(%d) ", timer_index(this)); return (int)((unsigned)value % 12000u); }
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
bool ai_state::combat_approach(Character *t) { logf("approach(%d,%d) ", char_index(this), char_index(t)); return true; }
void ai_state::combat_melee_attack(Character *t) { logf("melee(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_close_in(Character *t) { logf("close_in(%d,%d) ", char_index(this), char_index(t)); }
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
bool ai_state::is_attacking() { logf("is_attacking(%d) ", char_index(this)); return mode == 3 && (submode == 0xf || submode == 0x17); }
bool ai_state::is_combat_sub16() { logf("is_sub16(%d) ", char_index(this)); return mode == 3 && submode == 0x16; }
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
bool Character::has_status(int s)
{
    logf("has_status(%d,%d) ", char_index(this), s);
    return hsh(handle * 31 + s, salt) % 5 == 0;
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
void Character::set_6ac(float v) { logf("set_6ac(%d,%08x) ", char_index(this), fb(v)); }
void Character::find_ground() { logf("find_ground(%d) ", char_index(this)); pos.y += 1.0f; }
int Character::get_max_stat(int stat)
{
    logf("get_max_stat(%d,%d) ", char_index(this), stat);
    int r = (int)(hsh(handle, stat ^ salt) % 900);
    return r < 40 ? 0 : r;
}
float Character::distance_between_edges(Character *other, bool a, int b)
{
    logf("dist_edges(%d,%d,%d,%d) ", char_index(this), char_index(other), a, b);
    return (float)(hsh(handle, other->handle ^ salt) % 4000) / 100.0f;
}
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
    *out_orient = *inst_orient;
    out_orient->uvec.x = (float)((h >> 3) & 0x3ff) / 512.0f - 1.0f;
    out_orient->uvec.z = (float)((h >> 13) & 0x3ff) / 512.0f - 1.0f;
}
void matrix::set_from_forward(const vector3 &fwd)
{
    logf("set_from_forward(%08x,%08x,%08x) ", fb(fwd.x), fb(fwd.y), fb(fwd.z));
    fvec = fwd;
    uvec.x = 0.0f;
    uvec.y = 1.0f;
    uvec.z = 0.0f;
    rvec.x = fwd.z;
    rvec.y = 0.0f;
    rvec.z = -fwd.x;
}
void matrix::set_from_angles(float p, float b, float h)
{
    logf("set_from_angles(%08x,%08x,%08x) ", fb(p), fb(b), fb(h));
    rvec.x = h;
    rvec.y = p;
    rvec.z = b;
    fvec.x = h * 0.5f;
}
float vector3::normalize_length()
{
    logf("normalize_length(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = __builtin_sqrt(x * (double)x + y * (double)y + z * (double)z);
    if (hsh(fb(x), salt) % 16 == 0)
        return 0.0f; // the zero-length answer now and then
    if (l > 0) {
        x = (float)(x / l);
        y = (float)(y / l);
        z = (float)(z / l);
    }
    return (float)l;
}
float vector3::normalize_safe_length()
{
    logf("normalize_safe_length(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = __builtin_sqrt(x * (double)x + y * (double)y + z * (double)z);
    if (l > 1e-6) {
        x = (float)(x / l);
        y = (float)(y / l);
        z = (float)(z / l);
    }
    return (float)l;
}
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    logf("navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    return hsh(fb(pos->x), fb(pos->z) ^ salt) % 3 != 0;
}
int fx_count_spells_1a_1d_4e() { logf("fx_count "); return case_fireballs; }
int fx_create_missile(int spell, const vector3 *start, const matrix *orient, int caster, int target)
{
    logf("missile(%d,%08x,%08x,%08x,%08x,%d,%d) ", spell, fb(start->x), fb(start->y), fb(start->z), fb(orient->uvec.x), caster, target);
    return 3;
}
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
int charinfo_find_anim(char_info *info, const char *name)
{
    unsigned h = 2166136261u;
    for (const char *p = name; *p; p++)
        h = (h ^ (unsigned char)*p) * 16777619u;
    h ^= (unsigned)(((info_slot *)info) - infos) * 2654435761u;
    int r = (h % 7 == 0) ? -1 : (int)(h % 60);
    logf("find_anim(%s)=%d ", name, r);
    return r;
}
navpoint *navpoint_find(const char *name)
{
    int k = name[5] - '1';
    logf("navpoint_find(%s) ", name);
    if (k < 0 || k > 2 || hsh(k, salt) % 4 == 0)
        return NULL;
    return (navpoint *)navs[k].bytes;
}
void bm_release(int bm) { logf("bm_release(%d) ", bm); }

// The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust;
// here they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-small_bosses-difftest.mjs
// renames the glue object's other functions, so these win; the glue still provides the Rust's shims rs_cb_sb_*).
static ai_state_sb_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_sb_cpp *>(s); }
bool ai_state::murod_start_leap() { return cpp_ai(this)->cpp_murod_start_leap(); }
void ai_state::murod_ai_leap() { cpp_ai(this)->cpp_murod_ai_leap(); }
void ai_state::murod_end_move() { cpp_ai(this)->cpp_murod_end_move(); }
bool ai_state::murod_try_self_heal() { return cpp_ai(this)->cpp_murod_try_self_heal(); }
void ai_state::murod_cast_spell(int spell, Character *target) { cpp_ai(this)->cpp_murod_cast_spell(spell, target); }
void ai_state::murod_ai_idle() { cpp_ai(this)->cpp_murod_ai_idle(); }
void murod_unload() { cpp_murod_unload(); }
void ai_state::murod_boss_load() { cpp_ai(this)->cpp_murod_boss_load(); }
void ai_state::murod_check_stage() { cpp_ai(this)->cpp_murod_check_stage(); }
int ai_state::murod_ai_select_action() { return cpp_ai(this)->cpp_murod_ai_select_action(); }
void murod_set_attack_timer(int a, int b) { cpp_murod_set_attack_timer(a, b); }
void ai_state::murod_ai_frame() { cpp_ai(this)->cpp_murod_ai_frame(); }
void murod_filter_target(Character *b, boss_target *t) { cpp_murod_filter_target(b, t); }
void ai_state::murod_oni_ai_idle() { cpp_ai(this)->cpp_murod_oni_ai_idle(); }
void ai_state::murod_oni_boss_load() { cpp_ai(this)->cpp_murod_oni_boss_load(); }
void murod_oni_init_move_tables() { cpp_murod_oni_init_move_tables(); }
void murod_oni_init_timers(Character *c) { cpp_murod_oni_init_timers(c); }
int ai_state::murod_oni_ai_select_action() { return cpp_ai(this)->cpp_murod_oni_ai_select_action(); }
void murod_oni_update_offense_points(Character *c) { cpp_murod_oni_update_offense_points(c); }
void murod_oni_set_attack_timer(int a, int b) { cpp_murod_oni_set_attack_timer(a, b); }
void ai_state::murod_oni_ai_frame() { cpp_ai(this)->cpp_murod_oni_ai_frame(); }
void murod_oni_evaluate_target(Character *b, boss_target *t) { cpp_murod_oni_evaluate_target(b, t); }
bool murod_oni_offense_point_reaches(Character *c, boss_attack *m) { return cpp_murod_oni_offense_point_reaches(c, m); }
int murod_oni_get_attack_kind(Character *c) { return cpp_murod_oni_get_attack_kind(c); }
bool murod_oni_collect_area_hits(Character *c) { return cpp_murod_oni_collect_area_hits(c); }
void murod_oni_apply_area_hits(Character *c) { cpp_murod_oni_apply_area_hits(c); }
bool murod_oni_move_is_kick() { return cpp_murod_oni_move_is_kick(); }
void murod_oni_unload() { cpp_murod_oni_unload(); }
void ai_state::murod_oni_check_stage() { cpp_ai(this)->cpp_murod_oni_check_stage(); }
void murod_oni_fire_attack(Character *b, Character *t) { cpp_murod_oni_fire_attack(b, t); }
bool murod_oni_cast_special(Character *c, int a) { return cpp_murod_oni_cast_special(c, a); }
void cmd_gs_stage() { cpp_cmd_gs_stage(); }
void cmd_gsal_combat() { cpp_cmd_gsal_combat(); }
void character_set_locomotion_anims(Character *c, int a) { cpp_character_set_locomotion_anims(c, a); }
void giant_salamanka_place_boss1(Character *c) { cpp_giant_salamanka_place_boss1(c); }
void giant_salamanka_place_boss2(Character *c) { cpp_giant_salamanka_place_boss2(c); }
void giant_salamanka_place_boss3(Character *c) { cpp_giant_salamanka_place_boss3(c); }
void giant_salamanka_set_flinch(move_info *m) { cpp_giant_salamanka_set_flinch(m); }
void ai_state::giant_salamanka_boss_load() { cpp_ai(this)->cpp_giant_salamanka_boss_load(); }
void giant_salamanka_free_bitmap() { cpp_giant_salamanka_free_bitmap(); }
void ai_state::giant_salamanka_check_stage() { cpp_ai(this)->cpp_giant_salamanka_check_stage(); }
void ai_state::giant_salamanka_ai_idle() { cpp_ai(this)->cpp_giant_salamanka_ai_idle(); }
void ai_state::giant_salamanka_ai_frame() { cpp_ai(this)->cpp_giant_salamanka_ai_frame(); }
int ai_state::giant_salamanka_ai_select_action() { return cpp_ai(this)->cpp_giant_salamanka_ai_select_action(); }
void giant_salamanka_get_missile_bone(Character *c, matrix *o, vector3 *p) { cpp_giant_salamanka_get_missile_bone(c, o, p); }
bool giant_salamanka_move_has_spell(int h, int a) { return cpp_giant_salamanka_move_has_spell(h, a); }
void giant_salamanka_fire_attack(Character *b, Character *t) { cpp_giant_salamanka_fire_attack(b, t); }
bool giant_salamanka_move_pushes() { return cpp_giant_salamanka_move_pushes(); }
bool giant_salamanka_move_knocks_down() { return cpp_giant_salamanka_move_knocks_down(); }
int giant_salamanka_target_in_reach(Character *b, Character *t) { return cpp_giant_salamanka_target_in_reach(b, t); }
bool giant_salamanka_stage_attack_enabled(int i) { return cpp_giant_salamanka_stage_attack_enabled(i); }

// ---- one case ----
struct murod_globals {
    bool engaged;
    boss_threat threat[BOSS_MAX_THREATS];
    int target_handle, casting_spell, action22_count;
    float last_health;
    int move_anim;
    vector3 leap_dest, leap_dir;
    GameTimer t_attack, t_leap, t_heal, t_spell;
};
static void murod_take(murod_globals *m)
{
    m->engaged = murod_engaged;
    memcpy(m->threat, murod_threat_table, sizeof m->threat);
    m->target_handle = murod_target_handle;
    m->casting_spell = murod_casting_spell;
    m->action22_count = murod_action22_count;
    m->last_health = murod_last_health;
    m->move_anim = murod_move_anim;
    m->leap_dest = murod_leap_dest;
    m->leap_dir = murod_leap_dir;
    m->t_attack = murod_attack_timer;
    m->t_leap = murod_leap_timer;
    m->t_heal = murod_heal_timer;
    m->t_spell = murod_spell_timer;
}
static void murod_put(const murod_globals *m)
{
    murod_engaged = m->engaged;
    memcpy(murod_threat_table, m->threat, sizeof m->threat);
    murod_target_handle = m->target_handle;
    murod_casting_spell = m->casting_spell;
    murod_action22_count = m->action22_count;
    murod_last_health = m->last_health;
    murod_move_anim = m->move_anim;
    murod_leap_dest = m->leap_dest;
    murod_leap_dir = m->leap_dir;
    murod_attack_timer = m->t_attack;
    murod_leap_timer = m->t_leap;
    murod_heal_timer = m->t_heal;
    murod_spell_timer = m->t_spell;
}
static boss_attack **const oni_ptrs[5] = { &murod_oni_move_0, &murod_oni_move_1, &murod_oni_move_2, &murod_oni_move_3,
                                           &murod_oni_move_4 };
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    inst_slot in[NCHAR];
    murod_globals m;
    unsigned char oni[sizeof(murod_oni_boss) + 16]; // the struct and what follows it (area_hits past five)
    boss_attack *oni_moves[5];
    int oni_c000;
    unsigned char g[sizeof(giant_salamanka_boss)];
    int bitmap;
    Character *fx_char;
    float tint[3];
    unsigned int move_flags;
    unsigned int arg_type;
    int arg_int;
    Character *list_next;
};
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->in, instances, sizeof instances);
    murod_take(&s->m);
    memcpy(s->oni, &murod_oni, sizeof(murod_oni_boss));
    for (int k = 0; k < 5; k++)
        s->oni_moves[k] = *oni_ptrs[k];
    s->oni_c000 = murod_oni_248c000;
    memcpy(s->g, &gsal, sizeof gsal);
    s->bitmap = giant_salamanka_bitmap;
    s->fx_char = levelrender_fx_char;
    s->tint[0] = levelrender_fx_char_tint_r;
    s->tint[1] = levelrender_fx_char_tint_g;
    s->tint[2] = levelrender_fx_char_tint_b;
    s->move_flags = ai_move_flags;
    s->arg_type = arg_type;
    s->arg_int = command_argument_int;
    s->list_next = living_list.live_next;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(instances, s->in, sizeof instances);
    murod_put(&s->m);
    memcpy(&murod_oni, s->oni, sizeof(murod_oni_boss));
    for (int k = 0; k < 5; k++)
        *oni_ptrs[k] = s->oni_moves[k];
    murod_oni_248c000 = s->oni_c000;
    memcpy(&gsal, s->g, sizeof gsal);
    giant_salamanka_bitmap = s->bitmap;
    levelrender_fx_char = s->fx_char;
    levelrender_fx_char_tint_r = s->tint[0];
    levelrender_fx_char_tint_g = s->tint[1];
    levelrender_fx_char_tint_b = s->tint[2];
    ai_move_flags = s->move_flags;
    arg_type = s->arg_type;
    command_argument_int = s->arg_int;
    living_list.live_next = s->list_next;
}
static bool same(const snapshot *a, const snapshot *b, const char **what)
{
#define CMP(field, name)                                                                                              \
    if (memcmp(&a->field, &b->field, sizeof a->field)) {                                                              \
        *what = name;                                                                                                 \
        return false;                                                                                                 \
    }
    CMP(c, "characters") CMP(i, "char_info") CMP(in, "instances") CMP(m, "murod globals") CMP(oni, "murod_oni")
    CMP(oni_moves, "murod_oni move pointers") CMP(oni_c000, "murod_oni_248c000") CMP(g, "gsal") CMP(bitmap, "bitmap")
    CMP(fx_char, "levelrender_fx_char") CMP(tint, "tints") CMP(move_flags, "ai_move_flags") CMP(arg_type, "arg_type")
    CMP(arg_int, "command_argument_int") CMP(list_next, "living_list")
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
// A handle that is valid or -1 (the threat tables' handles: giant_salamanka_ai_select_action reads through them).
static int live_or_none() { return rnd_in(4) ? ch(rnd_in(NCHAR))->handle : -1; }
static vector3 rnd_v(float r) { vector3 v; v.x = rnd_f(-r, r); v.y = rnd_f(-r / 4, r / 4); v.z = rnd_f(-r, r); return v; }
static float rnd_threat() { return rnd_in(4) == 0 ? 0.0f : rnd_f(-400.0f, 300.0f); }
// A float a few units in the last place away from f (the quotients' width mutants need values at the boundary).
static float nudge(float f)
{
    uint32_t u;
    memcpy(&u, &f, 4);
    u += (uint32_t)(rnd_in(5) - 2);
    memcpy(&f, &u, 4);
    return f;
}
static int rnd_timer() { return rnd_in(6) == 0 ? -1 : rnd_in(100000); }
static void random_attacks(boss_attack *a, int n)
{
    static const int sp[] = { -1, -1, 0x38, 0x1a, 5 };
    for (int k = 0; k < n; k++) {
        a[k].offense_point = rnd_in(10);
        a[k].range_min = rnd_f(0, 4);
        a[k].range_max = rnd_f(2, 40);
        a[k].cos_max_angle = rnd_f(-1, 1);
        a[k].enabled = rnd_in(4) != 0;
        a[k].spell = sp[rnd_in(5)];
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

static void random_world()
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    memset(players, 0, sizeof players);
    memset(groups, 0, sizeof groups);
    salt = rnd();
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->size = rnd_in(4);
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
        // the flinch move list (always an action: the 64-bit build reads through a NULL one, as the Rust)
        int nm = rnd_in(NMOVES + 1);
        for (int k = 0; k < nm; k++) {
            moves[i][k].action = flinch_actions[rnd_in(sizeof flinch_actions / sizeof flinch_actions[0])];
            moves[i][k].anim_file = "anim";
            moves[i][k].next = k + 1 < nm ? &moves[i][k + 1] : NULL;
        }
        info->moves[4] = nm ? &moves[i][0] : NULL;
        cur_moves[i].anim = rnd_in(30);
        c->cur_move = &cur_moves[i];
        c->pos = rnd_v(30.0f);
        c->centre_offset = rnd_v(2.0f);
        c->orient.rvec = rnd_v(1.0f);
        c->orient.uvec = rnd_v(1.0f);
        c->orient.fvec = rnd_v(1.0f);
        c->flags = rnd() & (CF_HIDDEN | CF_COMBAT_READY | CF_DEAD | CF_ON_GROUND | 0x400);
        c->obj_flags = rnd() & 6;
        c->ai.target = random_handle();
        c->ai.mode = rnd_in(4) ? 3 : rnd_in(12);
        c->ai.submode = rnd_in(4) ? (int[]){ 15, 0x16, 0x17, 0x33, 0x34, -1, 0x20 }[rnd_in(7)] : rnd_in(64);
        c->ai.priority = rnd_in(100);
        c->ai.attack_range = rnd_f(0, 5);
        c->ai.group = rnd_in(4) ? &groups[rnd_in(NGROUPS)] : NULL;
        c->combat.state = rnd_in(3);
        c->combat.target = random_handle();
        c->hp = rnd_in(6) == 0 ? 0.0f : (rnd_in(8) == 0 ? -rnd_f(0, 50) : rnd_f(0, 900));
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(8);
        c->anim_stand = rnd_in(60);
        c->anim_walk = rnd_in(60);
    }
    for (int g = 0; g < NGROUPS; g++) {
        groups[g].count = rnd_in(7);
        for (int k = 0; k < 6; k++)
            groups[g].members[k] = random_handle();
    }
    for (int k = 0; k < 3; k++) {
        navpoint *n = (navpoint *)navs[k].bytes;
        n->heading = rnd_f(-3.2f, 3.2f);
        n->pos = rnd_v(50.0f);
    }
    // living_list: a ring through a random subset (sometimes empty), as the game keeps it circular
    Character *prev = &living_list;
    for (int i = 0; i < NCHAR; i++) {
        if (rnd_in(5) == 0)
            continue;
        prev->live_next = ch(i);
        prev = ch(i);
    }
    prev->live_next = &living_list;
    // party_list: up to four members
    Player *pp = &party_list;
    int np = rnd_in(NPARTY + 1);
    for (int i = 0; i < np; i++) {
        pl(i)->handle = random_handle();
        pp->next = pl(i);
        pp = pl(i);
    }
    pp->next = &party_list;
    cur_character = ch(rnd_in(NCHAR));
    for (int k = 0; k < 0x40; k++)
        spells[k].variation = rnd_in(200);
    game_flags = rnd() & 0x21;
    ai_move_flags = rnd() & 0xff;
    levelrender_fx_char = NULL;
    levelrender_fx_char_tint_r = levelrender_fx_char_tint_g = levelrender_fx_char_tint_b = 0.5f;

    // the Murod
    murod_engaged = rnd() & 1;
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        murod_threat_table[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            murod_threat_table[k].threat[j] = rnd_threat();
        murod_threat_table[k].timer.value = rnd_timer();
    }
    // the threat ratio of murod_filter_target near 0.25 now and then (the f64 quotient against an f32 one)
    for (int k = 0; k < BOSS_MAX_THREATS; k++)
        if (rnd_in(3) == 0)
            murod_threat_table[k].threat[2] = nudge(murod_threat_table[k].threat[3] * 0.25f);
    murod_target_handle = random_handle();
    murod_casting_spell = rnd_in(3) ? -1 : rnd_in(3);
    murod_action22_count = rnd_in(4);
    murod_last_health = rnd_in(8) == 0 ? 0.0f : rnd_f(1, 900);
    // murod_try_self_heal's hp / last_health near 0.8 now and then
    for (int i = 0; i < NCHAR; i++)
        if (rnd_in(3) == 0)
            ch(i)->hp = nudge(murod_last_health * 0.8f);
    murod_move_anim = rnd_in(8);
    murod_leap_dest = rnd_v(30.0f);
    murod_leap_dir = rnd_v(1.0f);
    GameTimer *mt[4] = { &murod_attack_timer, &murod_leap_timer, &murod_heal_timer, &murod_spell_timer };
    for (GameTimer *t : mt)
        t->value = rnd_timer();
    // the Murod Oni
    unsigned char *o = (unsigned char *)&murod_oni;
    for (size_t k = 0; k < sizeof murod_oni; k++)
        o[k] = (unsigned char)rnd();
    murod_oni.engaged = rnd() & 1;
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        murod_oni.threat[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            murod_oni.threat[k].threat[j] = rnd_threat();
    }
    murod_oni.num_offense_points = rnd_in(11);
    random_points(murod_oni.offense_points, 10);
    random_attacks(murod_oni.moves[0], BOSS_MAX_OFFENSE_POINTS);
    murod_oni.target_handle = random_handle();
    murod_oni.saved_target_handle = rnd_in(2) ? -1 : random_handle();
    murod_oni.attack_timer.value = rnd_timer();
    murod_oni.crowd_timer.value = rnd_timer();
    murod_oni.timer_b.value = rnd_timer();
    murod_oni.area_hit_count = rnd_in(6);
    for (int k = 0; k < 5; k++)
        murod_oni.area_hits[k] = random_handle();
    for (int k = 0; k < 5; k++)
        *oni_ptrs[k] = &murod_oni.moves[0][k];
    if (rnd_in(8) == 0)
        *oni_ptrs[rnd_in(5)] = &murod_oni.moves[0][rnd_in(10)];
    int m = rnd_in(8);
    murod_oni.current_move = m < 5 ? *oni_ptrs[m] : m == 5 ? NULL : &murod_oni.moves[0][rnd_in(10)];
    murod_oni_248c000 = rnd();
    // the Giant Salamanka
    unsigned char *g = (unsigned char *)&gsal;
    for (size_t k = 0; k < sizeof gsal; k++)
        g[k] = (unsigned char)rnd();
    gsal.combat_enabled = rnd_in(4) != 0;
    gsal.stage = rnd_in(12) == 0 ? (rnd_in(2) ? 0 : 4) : 1 + rnd_in(3);
    gsal.forced_stage = rnd_in(3) ? 0 : rnd_in(5);
    gsal.stage2_reached = rnd() & 1;
    gsal.stage2_ack = rnd() & 1;
    gsal.stage3_reached = rnd() & 1;
    gsal.stage3_ack = rnd() & 1;
    gsal.missile_tag = rnd_in(40);
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        gsal.threat[k].handle = live_or_none();
        for (int j = 0; j < 4; j++)
            gsal.threat[k].threat[j] = rnd_threat();
    }
    // at most four live records: with five and a party entity outside them the C++ writes past its cand[5] (stack;
    // the Rust's six entries count the event), which no comparison can follow
    gsal.threat[rnd_in(BOSS_MAX_THREATS)].handle = -1;
    gsal.attack_timer.value = rnd_timer();
    gsal.num_offense_points = rnd_in(11);
    random_points(gsal.offense_points, 10);
    for (int s = 0; s < 3; s++)
        random_attacks(gsal.moves[s], BOSS_MAX_OFFENSE_POINTS);
    gsal.stage_move_id[0] = 0xa7;
    gsal.stage_move_id[1] = 0xac;
    gsal.stage_move_id[2] = 0xaf;
    m = rnd_in(6);
    gsal.current_move = m == 0 ? NULL : &gsal.moves[rnd_in(3)][rnd_in(10)];
    gsal.target_handle = random_handle();
    for (int k = 0; k < 8; k++) {
        gsal.stage1_attacks[k] = rnd() & 1;
        gsal.stage2_attacks[k] = rnd() & 1;
        gsal.stage3_attacks[k] = rnd() & 1;
    }
    giant_salamanka_bitmap = rnd_in(3) ? -1 : rnd_in(50);
    arg_type = rnd();
    command_argument_int = rnd();
    next_arg_type = rnd_in(3) ? ARG_INT : (rnd_in(2) ? 0 : ARG_INT | 2);
    next_arg_int = rnd_in(7) - 2;
    // boss_target_list_build's answer and the other per-case answers
    case_list_n = rnd_in(6) == 0 ? 0 : 1 + rnd_in(5);
    for (int k = 0; k < case_list_n; k++) {
        case_list[k].character = ch(rnd_in(NCHAR));
        case_list[k].dist = rnd_f(0, 10);
        case_list[k].score = 0.0f;
        case_list[k].flags = rnd() & 0x1f;
    }
    case_attackers = rnd_in(4);
    case_busy = rnd_in(4) == 0;
    case_fireballs = rnd_in(3) ? 0 : rnd_in(3);
    int e = rnd_in(10);
    case_elapsed = e == 0 ? rnd_f(0, 73) : e == 1 ? 73.0f + (float)rnd_in(40) : e == 2 ? (float)NAN : rnd_f(73, 110);
}

static const char *const fn_names[] = {
    "murod_start_leap", "murod_ai_leap", "murod_end_move", "murod_try_self_heal", "murod_cast_spell", "murod_ai_idle",
    "murod_unload", "murod_boss_load", "murod_check_stage", "murod_ai_select_action", "murod_set_attack_timer",
    "murod_ai_frame", "murod_filter_target",
    "murod_oni_ai_idle", "murod_oni_boss_load", "murod_oni_init_move_tables", "murod_oni_init_timers",
    "murod_oni_ai_select_action", "murod_oni_update_offense_points", "murod_oni_set_attack_timer", "murod_oni_ai_frame",
    "murod_oni_evaluate_target", "murod_oni_offense_point_reaches", "murod_oni_get_attack_kind",
    "murod_oni_collect_area_hits", "murod_oni_apply_area_hits", "murod_oni_move_is_kick", "murod_oni_unload",
    "murod_oni_check_stage", "murod_oni_fire_attack", "murod_oni_cast_special",
    "cmd_gs_stage", "cmd_gsal_combat", "character_set_locomotion_anims", "giant_salamanka_place_boss1",
    "giant_salamanka_place_boss2", "giant_salamanka_place_boss3", "giant_salamanka_set_flinch",
    "giant_salamanka_boss_load", "giant_salamanka_free_bitmap", "giant_salamanka_check_stage",
    "giant_salamanka_ai_idle", "giant_salamanka_ai_frame", "giant_salamanka_ai_select_action",
    "giant_salamanka_get_missile_bone", "giant_salamanka_move_has_spell", "giant_salamanka_fire_attack",
    "giant_salamanka_move_pushes", "giant_salamanka_move_knocks_down", "giant_salamanka_target_in_reach",
    "giant_salamanka_stage_attack_enabled",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };
static_assert(NFN == RS_SB_FUNCTIONS, "difftest: one entry per function");

struct args {
    Character *c, *t;
    boss_target bt;
    boss_attack *mv;
    matrix orient;
    vector3 pos;
    int lo, hi, spell, anim, index;
};

static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    ai_state_sb_cpp *k = cpp_ai(s);
    switch (f) {
    case 0: return rust ? rs_murod_start_leap(s) : k->cpp_murod_start_leap();
    case 1: rust ? rs_murod_ai_leap(s) : k->cpp_murod_ai_leap(); return 0;
    case 2: rust ? rs_murod_end_move(s) : k->cpp_murod_end_move(); return 0;
    case 3: return rust ? rs_murod_try_self_heal(s) : k->cpp_murod_try_self_heal();
    case 4: rust ? rs_murod_cast_spell(s, a->spell, a->t) : k->cpp_murod_cast_spell(a->spell, a->t); return 0;
    case 5: rust ? rs_murod_ai_idle(s) : k->cpp_murod_ai_idle(); return 0;
    case 6: rust ? rs_murod_unload() : cpp_murod_unload(); return 0;
    case 7: rust ? rs_murod_boss_load(s) : k->cpp_murod_boss_load(); return 0;
    case 8: rust ? rs_murod_check_stage(s) : k->cpp_murod_check_stage(); return 0;
    case 9: return rust ? rs_murod_ai_select_action(s) : k->cpp_murod_ai_select_action();
    case 10: rust ? rs_murod_set_attack_timer(a->lo, a->hi) : cpp_murod_set_attack_timer(a->lo, a->hi); return 0;
    case 11: rust ? rs_murod_ai_frame(s) : k->cpp_murod_ai_frame(); return 0;
    case 12: rust ? rs_murod_filter_target(a->c, &a->bt) : cpp_murod_filter_target(a->c, &a->bt); return 0;
    case 13: rust ? rs_murod_oni_ai_idle(s) : k->cpp_murod_oni_ai_idle(); return 0;
    case 14: rust ? rs_murod_oni_boss_load(s) : k->cpp_murod_oni_boss_load(); return 0;
    case 15: rust ? rs_murod_oni_init_move_tables() : cpp_murod_oni_init_move_tables(); return 0;
    case 16: rust ? rs_murod_oni_init_timers(a->c) : cpp_murod_oni_init_timers(a->c); return 0;
    case 17: return rust ? rs_murod_oni_ai_select_action(s) : k->cpp_murod_oni_ai_select_action();
    case 18: rust ? rs_murod_oni_update_offense_points(a->c) : cpp_murod_oni_update_offense_points(a->c); return 0;
    case 19: rust ? rs_murod_oni_set_attack_timer(a->lo, a->hi) : cpp_murod_oni_set_attack_timer(a->lo, a->hi); return 0;
    case 20: rust ? rs_murod_oni_ai_frame(s) : k->cpp_murod_oni_ai_frame(); return 0;
    case 21: rust ? rs_murod_oni_evaluate_target(a->c, &a->bt) : cpp_murod_oni_evaluate_target(a->c, &a->bt); return 0;
    case 22: return rust ? rs_murod_oni_offense_point_reaches(a->t, a->mv) : cpp_murod_oni_offense_point_reaches(a->t, a->mv);
    case 23: return rust ? rs_murod_oni_get_attack_kind(a->c) : cpp_murod_oni_get_attack_kind(a->c);
    case 24: return rust ? rs_murod_oni_collect_area_hits(a->c) : cpp_murod_oni_collect_area_hits(a->c);
    case 25: rust ? rs_murod_oni_apply_area_hits(a->c) : cpp_murod_oni_apply_area_hits(a->c); return 0;
    case 26: return rust ? rs_murod_oni_move_is_kick() : cpp_murod_oni_move_is_kick();
    case 27: rust ? rs_murod_oni_unload() : cpp_murod_oni_unload(); return 0;
    case 28: rust ? rs_murod_oni_check_stage(s) : k->cpp_murod_oni_check_stage(); return 0;
    case 29: rust ? rs_murod_oni_fire_attack(a->c, a->t) : cpp_murod_oni_fire_attack(a->c, a->t); return 0;
    case 30: return rust ? rs_murod_oni_cast_special(a->c, a->anim) : cpp_murod_oni_cast_special(a->c, a->anim);
    case 31: rust ? rs_cmd_gs_stage() : cpp_cmd_gs_stage(); return 0;
    case 32: rust ? rs_cmd_gsal_combat() : cpp_cmd_gsal_combat(); return 0;
    case 33: rust ? rs_character_set_locomotion_anims(a->c, a->anim) : cpp_character_set_locomotion_anims(a->c, a->anim); return 0;
    case 34: rust ? rs_giant_salamanka_place_boss1(a->c) : cpp_giant_salamanka_place_boss1(a->c); return 0;
    case 35: rust ? rs_giant_salamanka_place_boss2(a->c) : cpp_giant_salamanka_place_boss2(a->c); return 0;
    case 36: rust ? rs_giant_salamanka_place_boss3(a->c) : cpp_giant_salamanka_place_boss3(a->c); return 0;
    case 37: {
        move_info *m = (move_info *)a->c->info->moves[4];
        rust ? rs_giant_salamanka_set_flinch(m) : cpp_giant_salamanka_set_flinch(m);
        return 0;
    }
    case 38: rust ? rs_giant_salamanka_boss_load(s) : k->cpp_giant_salamanka_boss_load(); return 0;
    case 39: rust ? rs_giant_salamanka_free_bitmap() : cpp_giant_salamanka_free_bitmap(); return 0;
    case 40: rust ? rs_giant_salamanka_check_stage(s) : k->cpp_giant_salamanka_check_stage(); return 0;
    case 41: rust ? rs_giant_salamanka_ai_idle(s) : k->cpp_giant_salamanka_ai_idle(); return 0;
    case 42: rust ? rs_giant_salamanka_ai_frame(s) : k->cpp_giant_salamanka_ai_frame(); return 0;
    case 43: return rust ? rs_giant_salamanka_ai_select_action(s) : k->cpp_giant_salamanka_ai_select_action();
    case 44:
        rust ? rs_giant_salamanka_get_missile_bone(a->c, &a->orient, &a->pos) : cpp_giant_salamanka_get_missile_bone(a->c, &a->orient, &a->pos);
        return 0;
    case 45: return rust ? rs_giant_salamanka_move_has_spell(a->c->handle, a->anim) : cpp_giant_salamanka_move_has_spell(a->c->handle, a->anim);
    case 46: rust ? rs_giant_salamanka_fire_attack(a->c, a->t) : cpp_giant_salamanka_fire_attack(a->c, a->t); return 0;
    case 47: return rust ? rs_giant_salamanka_move_pushes() : cpp_giant_salamanka_move_pushes();
    case 48: return rust ? rs_giant_salamanka_move_knocks_down() : cpp_giant_salamanka_move_knocks_down();
    case 49: return rust ? rs_giant_salamanka_target_in_reach(a->c, a->t) : cpp_giant_salamanka_target_in_reach(a->c, a->t);
    case 50: return rust ? rs_giant_salamanka_stage_attack_enabled(a->index) : cpp_giant_salamanka_stage_attack_enabled(a->index);
    }
    return 0;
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
        // boss_target filters: the character is never NULL there in the game (boss_target_list_build fills it); the
        // Murod's filter reads the handle before its NULL test (both languages read through it)
        a0.bt.character = (f == 12 || rnd_in(6)) ? ch(rnd_in(NCHAR)) : NULL;
        a0.bt.dist = rnd_f(0, 6);
        a0.bt.score = rnd_f(0, 1);
        a0.bt.flags = rnd() & 0x1f;
        a0.mv = &murod_oni.moves[0][rnd_in(10)];
        a0.orient.rvec = rnd_v(1.0f);
        a0.pos = rnd_v(1.0f);
        static const int ranges[][2] = { { 5000, 15000 }, { 10000, 20000 }, { 0, 1 } };
        int r = rnd_in(5);
        a0.lo = r < 3 ? ranges[r][0] : rnd_in(100000) - 50000;
        a0.hi = r < 3 ? ranges[r][1] : rnd_in(2) ? rnd_in(100000) - 50000 : a0.lo + rnd_in(1 << 22);
        static const int spells_used[] = { 0, 1, 7, 8, 0xf, 0x1a, 0x22 };
        a0.spell = spells_used[rnd_in(7)];
        a0.anim = rnd_in(60) - 1;
        a0.index = rnd_in(8);
        // the murod / oni AI state functions run on the boss whose AI it is: the owner is the character itself
        if ((f == 24 || f == 49 || f == 46) && gsal.current_move == NULL && murod_oni.current_move == NULL)
            murod_oni.current_move = &murod_oni.moves[0][0];
        if (f == 24 && murod_oni.current_move == NULL) // collect_area_hits reads the current move's range
            murod_oni.current_move = &murod_oni.moves[0][1];
        // the frame and the choice: the stage in 1-3 (stage 4 makes both languages read moves[3], past `gsal`, and use
        // its garbage as offense point indexes; the game's stage is 1-3 in a fight)
        if (f == 42 || f == 43)
            gsal.stage = 1 + rnd_in(3);
        uint32_t rand_seed = rnd();
        take(&start);
        if (argc > 3) { // trace: the case about to run (a crash names its case and function)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
            fflush(stderr);
        }

        args a;
        memcpy(&a, &a0, sizeof a); // memcpy: matrix has an out-of-line copy constructor (a stub here)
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
                 || memcmp(&a_cpp.pos, &a.pos, sizeof a.pos))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s\n", n, fn_names[f], what);
                if (!strcmp(what, "gsal"))
                    for (size_t k = 0; k < sizeof after_cpp.g; k++)
                        if (after_cpp.g[k] != after_rs.g[k]) {
                            printf("  gsal +0x%zx: C++ %02x Rust %02x\n", k, after_cpp.g[k], after_rs.g[k]);
                            break;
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
    printf("small_bosses difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-38s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
