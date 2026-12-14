// The differential test of the Rust port's serpent module (2026-12-14, round 3: src/rust/notes/serpent.md;
// tools/rust-serpent-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 45 functions of the Serpent Rider unit run on stand-ins. Each case builds a random world of six fake characters
// (zeroed Character records with random positions, orientations, animation indices, flags, mount links, AI modes,
// HP, handles, species and instances), an AI group for cur_character, a random fight state `serpent` (the part handles
// and count, the stage, every flag and timer value, the busy slots, the attack table's ranges and angles), a random level
// name, then calls one function on the C++ reference body (cpp_<name>, game/unnamed_serpent_0x495290.cpp compiled with
// RUST_SERPENT) and, from the same start, on the Rust export (rs_<name>). Compared: the return value, every byte of the
// six characters, their instances and char_info records, `serpent`, the seven move ids, serpent_mount,
// serpent_boss_needs_setup, the AI group, the console argument globals, the out-parameters (the target list, the blend
// set, the boss_target), and the ordered log of the calls into other C++ (the mocks below, each logging its arguments,
// floats as bits).
//
// The mocks answer from the world's state and from one deterministic generator (frand, rand, random_direction,
// rand_weighted_index and boss_target_list_pick draw from it, reset to the same per-case seed before each side, 15-bit
// values as the CRT's rand), so both sides get the same answers for the same call sequence: a call made in another
// order, with another argument, or one draw more or less shows up as a difference. AI modes are real fields (is_mode /
// set_mode read and write mode and submode); GameTimer valid / elapsed / GetRemainingTime answer from the stored value
// (the remaining time falls in every band the illusion code tests); boss_target_list_build fills the list from
// per-case data. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include "engine/rust/serpent_rust.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/effects/fx.h"
#include "engine/ai/pathfinding.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "summoner/level_info.h"

extern Character *cur_character;

// ---- a small generator for the worlds (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (float)(rnd() & 0xffffff) / 16777216.0f * (hi - lo); }
static uint32_t hsh(uint32_t a, uint32_t b) { uint32_t h = a * 2654435761u ^ (b + 0x9e3779b9u + (a << 6) + (a >> 2)); h ^= h >> 15; h *= 2246822519u; h ^= h >> 13; return h; }
static uint32_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }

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
enum { NCHAR = 6, NMOVES = 8 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[256]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
static move_info moves[NCHAR][NMOVES];
static unsigned char fake_moves[4][sizeof(move_info)];
static unsigned char fake_path[64];
static ai_group group;
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai || p == &ch(i)->combat)
            return i;
    return p ? -2 : -1;
}
static int inst_index(const void *p) { return (int)(((const inst_slot *)p) - instances); }
// Stage indexes 0..3 only: "stage4_flinch_area" would write flinch_area[3], past the end of `serpent` (both sides
// alike, the same address; the game's table has stages 1-3, Inferred).
static const char *const flinch_actions[] = {
    "stage1_flinch_area", "stage2_flinch_status", "STAGE3_FLINCH_AREA", "stage2_flinch_area", "stage1_flinch_status",
    "stage0_flinch_area", "stagex_flinch_status", "stage2_flinch_xxxx", "walk", "stage4_flinch_status", "stage3_flinch_Status",
};

// Per-case answers of the mocks that are not functions of their arguments.
static boss_target case_list[6];
static int case_list_n, case_attackers;
static bool case_busy;

// The mocks: every game function the unit (and the glue's shims for it) calls.
Character *living_from_handle(int h)
{
    logf("living_from_handle(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
Character *Character::get_mount()
{
    logf("get_mount(%d) ", char_index(this));
    if (!(mount_flags & 2))
        return NULL;
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == mount_link)
            return ch(i);
    return NULL;
}
Character *Character::get_rider()
{
    logf("get_rider(%d) ", char_index(this));
    if (!(mount_flags & 1))
        return NULL;
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == mount_link)
            return ch(i);
    return NULL;
}
void rider_unlink_mount(Character *c) { logf("rider_unlink_mount(%d) ", char_index(c)); }
void Character::set_ai_active(int on) { logf("set_ai_active(%d,%d) ", char_index(this), on); ai.flags ^= (unsigned)on + 0x100; }
void Character::find_ground() { logf("find_ground(%d) ", char_index(this)); pos.y += 0.5f; }
void Character::process_anim(float t) { logf("process_anim(%d,%08x) ", char_index(this), fb(t)); }
void Character::update_locomotion_anim() { logf("update_locomotion_anim(%d) ", char_index(this)); }
void character_instance::clear_state_anims() { logf("clear_state_anims(%d) ", inst_index(this)); }
void character_instance::clear_action_anims() { logf("clear_action_anims(%d) ", inst_index(this)); }
void character_instance::get_set_time(float *value, bool set)
{
    int i = inst_index(this);
    if (!set)
        *value = 1.5f + (float)i * 0.25f;
    logf("get_set_time(%d,%d,%08x) ", i, set, fb(*value));
}
int ca_character::find_mesh_tag(const char *name)
{
    int i = (int)((unsigned char (*)[64])this - fake_skeletons);
    unsigned h = 2166136261u;
    for (const char *p = name; *p; p++)
        h = (h ^ (unsigned char)*p) * 16777619u;
    int r = (hsh(h, i) % 4 == 0) ? -1 : (int)(hsh(h, i + 7) % 40);
    logf("find_mesh_tag(%d,%s)=%d ", i, name, r);
    return r;
}
void character_instance::get_bone_world_transform(int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                                  vector3 *out_pos)
{
    int i = inst_index(this);
    logf("bone(%d,%d,%08x,%08x) ", i, bone, fb(inst_pos->x), fb(inst_orient->fvec.z));
    uint32_t h = hsh(bone, fb(inst_pos->x));
    out_pos->x = inst_pos->x + (float)(h & 0xff) / 64.0f;
    out_pos->y = inst_pos->y + (float)((h >> 8) & 0xff) / 64.0f;
    out_pos->z = inst_pos->z - (float)((h >> 16) & 0xff) / 64.0f;
    *out_orient = *inst_orient;
    out_orient->uvec.x = (float)((h >> 3) & 0x3ff) / 1024.0f;
}
float character_instance::get_anim_length(int anim)
{
    int i = inst_index(this);
    // m / 1000 rounded to float: the f64 product with -1000 truncates to another integer than the f32 product would
    float f = (float)((double)(hsh(i, anim + fb(((float *)this)[3])) % 9000) / 1000.0);
    logf("get_anim_length(%d,%d)=%08x ", i, anim, fb(f));
    return f;
}
int charinfo_find_anim(char_info *info, const char *name)
{
    unsigned h = 2166136261u;
    for (const char *p = name; *p; p++)
        h = (h ^ (unsigned char)*p) * 16777619u;
    h ^= (unsigned)(((info_slot *)info) - infos) * 2654435761u;
    int r = (h % 7 == 0) ? -1 : (int)(h % 60);
    logf("charinfo_find_anim(%s)=%d ", name, r);
    return r;
}
int charinfo_index_from_species(int species) { logf("index_from_species(%d) ", species); return species * 3 + 1; }
int item_type_find(const char *name) { logf("item_type_find(%s) ", name); return 77; }
static int create_mode;
Character *living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a, int layer, int level,
                                int unused, bool placed)
{
    logf("create(%d,%d,%08x,%08x,%08x,%08x,%d,%d,%d,%d,%d) ", type, info, fb(pos->x), fb(pos->y), fb(pos->z), fb(orient->fvec.x),
         a, layer, level, unused, placed);
    int k = (create_mode++) % 4;
    return k == 3 ? NULL : ch(k + 2);
}
bool boss_ensure_mount(Character *c) { logf("boss_ensure_mount(%d) ", char_index(c)); return true; }
void boss_release_mount(Character *c) { logf("boss_release_mount(%d) ", char_index(c)); }
static const char *const offense_names[10] = { "$offense01", "$offense02", "$offense03", "$offense04", "$offense05",
                                               "$offense06", "$offense07", "$offense08", "$offense09", "$offense10" };
const char *offense_point_name(int i) { logf("offense_point_name(%d) ", i); return offense_names[i]; }
void boss_ai_parse_table(const char *filename, int num_stages, boss_attack table[][BOSS_MAX_OFFENSE_POINTS], int n)
{
    logf("parse_table(%s,%d,%p,%d) ", filename, num_stages, (void *)table, n);
    for (int s = 0; s < num_stages; s++)
        for (int k = 0; k < BOSS_MAX_OFFENSE_POINTS; k++)
            table[s][k].variation = s * 100 + k + n;
}
void boss_rider_random_sound(vector3 *pos) { logf("rider_sound(%d) ", char_index((char *)pos - 0x1c)); }
int boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    logf("list_build(%d,%p) ", char_index(boss), (void *)table);
    for (int i = 0; i < case_list_n; i++)
        list[i] = case_list[i];
    return case_list_n;
}
int boss_target_list_find_b(boss_target *list, int count, int handle)
{
    logf("list_find_b(%d,%d) ", count, handle);
    for (int i = 0; i < count; i++)
        if (list[i].character->handle == handle)
            return i;
    return -1;
}
// A list member's handle or -1 (one draw), as the real pick answers.
int boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur_target, bool exclude_cur, unsigned int mask)
{
    int r = grand();
    logf("list_pick(%d,%p,%d,%d,%u,%d) ", count, (void *)table, cur_target, exclude_cur, mask, r);
    if (!count || r % 5 == 0)
        return -1;
    return list[r % count].character->handle;
}
int rand_weighted_index(float *weights, int n)
{
    logf("weighted(%d:", n);
    float cum[10], sum = 0.0f;
    for (int i = 0; i < n; i++) {
        logf("%08x,", fb(weights[i]));
        sum += weights[i];
        cum[i] = sum;
    }
    for (int i = 0; i < n; i++)
        cum[i] /= sum;
    float r = (float)grand() * (1.0f / 32768.0f);
    int result = -1;
    for (int i = 0; i < n; i++)
        if (r <= cum[i]) {
            result = i;
            break;
        }
    logf(")=%d ", result);
    return result;
}
bool boss_move_target_in_range(Character *boss, Character *t, boss_attack *m)
{
    logf("move_in_range(%d,%d,%p) ", char_index(boss), char_index(t), (void *)m);
    return hsh(char_index(boss), (uint32_t)(uintptr_t)m) & 1;
}
bool character_is_serpent_part(Character *c) { logf("is_serpent_part(%d) ", char_index(c)); return (c->handle & 3) == 1; }
int Character::get_max_stat(int stat)
{
    logf("get_max_stat(%d,%d) ", char_index(this), stat);
    return (int)(hsh(handle, stat) % 900) - 20;
}
int Character::status_time_left(int id)
{
    static const int v[] = { 0, 0, 5000, 10000, 10001, 20000 };
    int r = v[hsh(handle * 31 + id, ai.submode) % 6];
    logf("status_time_left(%d,%d)=%d ", char_index(this), id, r);
    return r;
}
float Character::distance_between_edges(Character *other, bool a, int b)
{
    float d = other ? (float)(hsh(handle, other->handle) % 1000) / 100.0f : 999999.0f;
    logf("distance(%d,%d,%d,%d)=%08x ", char_index(this), char_index(other), a, b, fb(d));
    return d;
}
move_info *Character::find_move(int category, int id)
{
    logf("find_move(%d,%d,%d) ", char_index(this), category, id);
    return hsh(handle, category + id) % 4 ? (move_info *)fake_moves[1] : NULL;
}
int Character::play_move(int move, float speed, bool keep, bool clear_actions, bool held)
{
    logf("play_move(%d,%d,%08x,%d,%d,%d) ", char_index(this), move, fb(speed), keep, clear_actions, held);
    return (int)(hsh(handle, cur_anim) % 4) - 1;
}
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    logf("fx_attach(%s,%d,%d,%d,%d,%d) ", effect, handle, tag, source, a, b);
    return 3;
}
static int timer_index(const GameTimer *t)
{
    const char *p = (const char *)t;
    if (p >= (const char *)&serpent && p < (const char *)(&serpent + 1))
        return (int)(p - (const char *)&serpent);
    if (p >= (const char *)&group && p < (const char *)(&group + 1))
        return 5000 + (int)(p - (const char *)&group);
    return -1;
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
void GameTimer::invalidate() { logf("invalidate(%d) ", timer_index(this)); value = -1; }
bool GameTimer::valid() { logf("valid(%d) ", timer_index(this)); return value != -1 && (unsigned)value % 5 != 0; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return ((unsigned)value >> 1) % 3 != 0; }
// -600 .. 4399: every band of the illusion code (> 2000, 1300..2000, 300..1300, 1..300, <= 0)
int GameTimer::GetRemainingTime() { int r = (int)((unsigned)value % 5000) - 600; logf("remaining(%d)=%d ", timer_index(this), r); return r; }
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
bool living_combat::is_busy() { logf("is_busy "); return case_busy; }
void living_combat::set_special_skill_species89(int skill) { logf("special(%d,%d) ", char_index(this), skill); }
bool living_combat_test_defense(living_combat *c, living_combat *opp)
{
    logf("test_defense(%d,%d) ", char_index(c), char_index(opp));
    return grand() & 1;
}
bool living_combat_resolve_hit_vs(living_combat *c, living_combat *opp)
{
    logf("resolve_hit(%d,%d) ", char_index(c), char_index(opp));
    return true;
}
bool ai_state::is_mode(int m, int sub)
{
    logf("is_mode(%d,%d,%d) ", char_index(this), m, sub);
    return mode == m && (sub == -1 || submode == sub);
}
int ai_state::set_mode(int m, int sub)
{
    logf("set_mode(%d,%d,%d) ", char_index(this), m, sub);
    mode = m;
    submode = sub;
    return 1;
}
void ai_state::go_idle() { logf("go_idle(%d) ", char_index(this)); mode = 1; }
int ai_state::count_attackers() { logf("count_attackers(%d) ", char_index(this)); return case_attackers; }
bool ai_state::follow_path(float speed) { logf("follow_path(%d,%08x) ", char_index(this), fb(speed)); return hsh(char_index(this), target) & 1; }
ai_path *ai_state::path_find_new(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    logf("path_find_new(%d,%d,%d,%08x,%08x,%08x,%d,%d,%08x) ", char_index(this), char_index((char *)from - 0x1c), from_layer,
         fb(to->x), fb(to->y), fb(to->z), to_layer, size, fb(cost_bias));
    return (hsh(fb(to->x) ^ fb(to->z), to_layer) % 3) ? NULL : (ai_path *)fake_path;
}
void ai_state::goals_remove_type1() { logf("goals_remove_type1(%d) ", char_index(this)); }
bool ai_state::combat_approach(Character *t) { logf("combat_approach(%d,%d) ", char_index(this), char_index(t)); return true; }
void ai_state::combat_melee_attack(Character *t) { logf("melee(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_close_in(Character *t) { logf("close_in(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_ranged_attack(Character *t) { logf("ranged(%d,%d) ", char_index(this), char_index(t)); }
void vector3::normalize_safe()
{
    logf("normalize_safe(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = x * (double)x + y * (double)y + z * (double)z;
    if (l > 0) {
        float s = (float)(1.0 / __builtin_sqrt(l));
        x *= s;
        y *= s;
        z *= s;
    } else {
        x = 1.0f;
        y = 0.0f;
        z = 0.0f;
    }
}
void vector3::random_direction()
{
    x = (float)grand() / 16384.0f - 1.0f;
    y = (float)grand() / 16384.0f - 1.0f;
    z = (float)grand() / 16384.0f - 1.0f;
    logf("random_direction(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
}
bool pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    logf("nearest(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    uint32_t h = hsh(fb(pos->x), fb(pos->z));
    if (h & 1) {
        pos->x += (float)((h >> 4) & 0xff) / 512.0f;
        pos->z -= (float)((h >> 12) & 0xff) / 512.0f;
        return true;
    }
    return false;
}
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    logf("navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    return hsh(fb(pos->x), fb(pos->z)) % 4 != 0;
}
void print_to_console(const char *text, int flags) { logf("print_to_console(%s,%d) ", text, flags); }
static int next_arg_type, next_arg_int;
void process_command(int types)
{
    logf("process_command(%d) ", types);
    arg_type = next_arg_type;
    command_argument_int = next_arg_int;
}

// The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust; here
// they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-serpent-difftest.mjs renames the
// glue object's other functions, so these win; the glue still provides the Rust's shims rs_cb_sp_*).
static ai_state_sp_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_sp_cpp *>(s); }
void cmd_serpent_stage() { cpp_cmd_serpent_stage(); }
void cmd_serpent_unlink() { cpp_cmd_serpent_unlink(); }
Character *serpent_get_rider() { return cpp_serpent_get_rider(); }
void cmd_serpent_solo() { cpp_cmd_serpent_solo(); }
void cmd_serpent_combat() { cpp_cmd_serpent_combat(); }
void serpent_rider_set_flinch(move_info *m) { cpp_serpent_rider_set_flinch(m); }
void serpent_spawn_rider(Character *c) { cpp_serpent_spawn_rider(c); }
void serpent_setup_anims(Character *c) { cpp_serpent_setup_anims(c); }
void serpent_deactivate_parts(Character *c) { cpp_serpent_deactivate_parts(c); }
void ai_state::serpent_boss_load() { cpp_ai(this)->cpp_serpent_boss_load(); }
void ai_state::serpent_check_stage() { cpp_ai(this)->cpp_serpent_check_stage(); }
void serpent_unload() { cpp_serpent_unload(); }
void serpent_anim_remap_in(Character *c, int *a) { cpp_serpent_anim_remap_in(c, a); }
void serpent_anim_remap_out(Character *c, int *a) { cpp_serpent_anim_remap_out(c, a); }
bool ai_state::serpent_seat_rider() { return cpp_ai(this)->cpp_serpent_seat_rider(); }
void ai_state::serpent_ai_idle() { cpp_ai(this)->cpp_serpent_ai_idle(); }
float serpent_target_weight(int s) { return cpp_serpent_target_weight(s); }
int serpent_pick_target(boss_target *l, int n) { return cpp_serpent_pick_target(l, n); }
bool serpent_part_is_asleep(boss_target *l, int i) { return cpp_serpent_part_is_asleep(l, i); }
bool serpent_part_is_busy(boss_target *l, bool a, int i) { return cpp_serpent_part_is_busy(l, a, i); }
bool serpent_part_is_busy_or_asleep(boss_target *l, int i) { return cpp_serpent_part_is_busy_or_asleep(l, i); }
void serpent_timer_a_set_random(int lo, int hi) { cpp_serpent_timer_a_set_random(lo, hi); }
void serpent_timer_b_set_random(int lo, int hi) { cpp_serpent_timer_b_set_random(lo, hi); }
void serpent_evaluate_target(Character *b, boss_target *t) { cpp_serpent_evaluate_target(b, t); }
int ai_state::serpent_choose_attack() { return cpp_ai(this)->cpp_serpent_choose_attack(); }
void ai_state::serpent_wander_update() { cpp_ai(this)->cpp_serpent_wander_update(); }
void serpent_illusion_freeze_party() { cpp_serpent_illusion_freeze_party(); }
void ai_state::serpent_illusion_start() { cpp_ai(this)->cpp_serpent_illusion_start(); }
void ai_state::serpent_illusion_update() { cpp_ai(this)->cpp_serpent_illusion_update(); }
bool ai_state::serpent_place_parts() { return cpp_ai(this)->cpp_serpent_place_parts(); }
bool ai_state::serpent_wander_start() { return cpp_ai(this)->cpp_serpent_wander_start(); }
void serpent_part_update_alpha(Character *c) { cpp_serpent_part_update_alpha(c); }
void ai_state::serpent_ai_frame() { cpp_ai(this)->cpp_serpent_ai_frame(); }
int serpent_part_index(Character *c) { return cpp_serpent_part_index(c); }
void boss_part_deactivate(Character *c) { cpp_boss_part_deactivate(c); }
void ai_state::serpent_part_check_timeout() { cpp_ai(this)->cpp_serpent_part_check_timeout(); }
void serpent_set_foot_anims(Character *c) { cpp_serpent_set_foot_anims(c); }
void serpent_script_hook(Character *c) { cpp_serpent_script_hook(c); }
void serpent_dismount(Character *c) { cpp_serpent_dismount(c); }
void serpent_set_ride_anims(Character *c) { cpp_serpent_set_ride_anims(c); }
void serpent_set_cutscene_walk_anim() { cpp_serpent_set_cutscene_walk_anim(); }
bool serpent_whip_test(Character *b) { return cpp_serpent_whip_test(b); }
void serpent_whip_resolve_hit(Character *b) { cpp_serpent_whip_resolve_hit(b); }
bool serpent_move_in_range(Character *b, Character *t) { return cpp_serpent_move_in_range(b, t); }
void serpent_set_solo(Character *r) { cpp_serpent_set_solo(r); }

// ---- one case ----
static int *const anim_ids[7] = {
    &serpent_attack_anim_a, &serpent_attack_anim_b, &serpent_attack_anim_c, &serpent_attack_anim_d,
    &serpent_attack_anim_e, &serpent_attack_anim_f, &serpent_illusion_anim,
};
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    inst_slot in[NCHAR];
    unsigned char g[sizeof(serpent_boss)];
    int ids[7];
    Character *mount;
    bool needs_setup;
    ai_group grp;
    int arg_type, arg_int, create;
};
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->in, instances, sizeof instances);
    memcpy(s->g, &serpent, sizeof serpent);
    for (int k = 0; k < 7; k++)
        s->ids[k] = *anim_ids[k];
    s->mount = serpent_mount;
    s->needs_setup = serpent_boss_needs_setup;
    s->grp = group;
    s->arg_type = arg_type;
    s->arg_int = command_argument_int;
    s->create = create_mode;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(instances, s->in, sizeof instances);
    memcpy(&serpent, s->g, sizeof serpent);
    for (int k = 0; k < 7; k++)
        *anim_ids[k] = s->ids[k];
    serpent_mount = s->mount;
    serpent_boss_needs_setup = s->needs_setup;
    group = s->grp;
    arg_type = s->arg_type;
    command_argument_int = s->arg_int;
    create_mode = s->create;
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

static void random_world(int f)
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->species = rnd_in(3) == 0 ? SPECIES_SERPENT_RIDER : rnd_in(5);
        info->size = rnd_in(4);
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i].bytes;
        c->instance->character = (ca_character *)fake_skeletons[i];
        ((float *)c->instance)[3] = rnd_f(0, 100);
        c->instance->_unkb4 = (ubyte)rnd();
        c->handle = 100 + i * 3 + rnd_in(3);
        c->obj_flags = rnd();
        c->ai.owner = c;
        int nm = rnd_in(NMOVES + 1);
        for (int k = 0; k < nm; k++) {
            moves[i][k].action = rnd_in(10) == 0 ? NULL : flinch_actions[rnd_in(sizeof flinch_actions / sizeof flinch_actions[0])];
            moves[i][k].anim_file = "anim";
            moves[i][k].next = k + 1 < nm ? &moves[i][k + 1] : NULL;
        }
        info->moves[4] = nm ? &moves[i][0] : NULL;
    }
    for (int i = 0; i < NCHAR; i++) {
        Character *c = ch(i);
        int *anims[] = { &c->anim_stand, &c->anim_ready, &c->anim_stand_hurt, &c->anim_ready_hurt, &c->anim_norm_walk,
                         &c->anim_walk, &c->anim_norm_walk_hurt, &c->anim_walk_hurt, &c->anim_norm_run, &c->anim_run,
                         &c->anim_norm_run_hurt, &c->anim_run_hurt, &c->anim_tripped_liedown };
        for (int *a : anims)
            *a = rnd_in(8) == 0 ? -1 : rnd_in(60);
        for (int k = 0; k < (int)(sizeof c->loco_anims / sizeof c->loco_anims[0]); k++)
            c->loco_anims[k] = rnd_in(60);
        c->pos = rnd_v(12.0f);
        c->centre_offset = rnd_v(2.0f);
        c->orient.rvec = rnd_v(1.0f);
        c->orient.uvec = rnd_v(1.0f);
        c->orient.fvec = rnd_v(1.0f);
        c->flags = rnd() & (CF_HIDDEN | CF_COMBAT_READY | CF_DEAD | 0x20 | 0x400 | 0x20000);
        c->mount_flags = rnd_in(4);
        c->mount_link = random_handle();
        c->ai.target = random_handle();
        c->ai.mode = rnd_in(4) ? rnd_in(12) : (rnd_in(2) ? 8 : 3);
        c->ai.submode = rnd_in(3) ? (int[]){ 15, 16, 22, 23, 0x20, 0x38, 0x39, -1, 0x2d, 0x16 }[rnd_in(10)] : rnd_in(64);
        c->ai.flags = rnd();
        c->ai.attack_range = rnd_f(0, 4);
        c->combat.target = random_handle();
        c->attachments[0].slot = rnd_in(20);
        c->attachments[0].item_type = rnd_in(500);
        c->num_attachments = rnd_in(3);
        c->hp = rnd_in(5) == 0 ? 0.0f : (rnd_in(8) == 0 ? -rnd_f(0, 50) : rnd_f(0, 900));
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(8);
    }
    // cur_character's AI group: up to six members (whip_test reads every member's position: no missing handle there)
    memset(&group, 0, sizeof group);
    group.count = rnd_in(7);
    for (int k = 0; k < 6; k++)
        group.members[k] = (f == 41 || rnd_in(8)) ? ch(rnd_in(NCHAR))->handle : random_handle();
    group.timer.value = rnd_in(100000);
    cur_character = ch(rnd_in(NCHAR));
    for (int i = 0; i < NCHAR; i++)
        ch(i)->ai.group = rnd_in(6) ? &group : NULL;
    static const char *const levels[] = { "Liangshan", "jadetemple", "rand_forest01", "LIANGSHAN" };
    strcpy(level_info.filename, levels[rnd_in(4)]);

    unsigned char *g = (unsigned char *)&serpent;
    for (size_t k = 0; k < sizeof serpent; k++)
        g[k] = (unsigned char)rnd();
    serpent.stage = rnd_in(5);
    serpent.target_stage = rnd_in(5);
    serpent.dismount_stage_reached = rnd() & 1;
    serpent.stage_trigger = rnd() & 1;
    serpent.combat = rnd_in(5) != 0;
    serpent.has_rider = rnd() & 1;
    serpent.anim_remap_count = rnd_in(3);
    for (int k = 0; k < 2; k++) {
        serpent.remap_slot[k] = rnd_in(6);
        serpent.remap_weight[k] = rnd_f(0, 1);
    }
    serpent.num_offense_points = rnd_in(11);
    for (int k = 0; k < 10; k++)
        serpent.offense_points[k].tag = rnd_in(40);
    for (int s = 0; s < 3; s++)
        for (int k = 0; k < BOSS_MAX_OFFENSE_POINTS; k++) {
            serpent.attacks[s][k].range_max = rnd_f(0, 10);
            serpent.attacks[s][k].cos_max_angle = rnd_f(-1, 1);
        }
    serpent.num_extra_parts = rnd_in(3);
    for (int k = 0; k < 3; k++)
        serpent.handles[k] = rnd_in(5) ? ch(rnd_in(NCHAR))->handle : random_handle();
    for (int k = 0; k < 3; k++)
        serpent.part_pos[k] = rnd_v(12.0f);
    serpent.illusion_fx_on = rnd() & 1;
    serpent.whip_hit_count = rnd_in(6);
    for (int k = 0; k < 5; k++)
        serpent.whip_hits[k] = random_handle();
    for (int k = 0; k < 3; k++) {
        serpent.part_target[k] = random_handle();
        serpent.part_busy[k] = rnd_in(2) ? NULL : &serpent.attacks[rnd_in(3)][rnd_in(BOSS_MAX_OFFENSE_POINTS)];
        serpent.part_move[k] = rnd_in(300);
        serpent.part_attack_count[k] = rnd_in(4);
    }
    serpent.pending_submode = (int[]){ 0x20, 0x38, 0, 7 }[rnd_in(4)];
    serpent.first_attack = rnd() & 1;
    GameTimer *timers[] = { &serpent.timer_attack, &serpent.place_timer, &serpent.illusion_timer, &serpent.illusion_active_timer,
                            &serpent.timer_a, &serpent.timer_b, &serpent.wander_timer };
    for (GameTimer *t : timers)
        t->value = rnd_in(6) == 0 ? -1 : rnd_in(100000);
    for (int k = 0; k < 7; k++)
        *anim_ids[k] = rnd_in(10);
    serpent_mount = rnd_in(2) ? ch(rnd_in(NCHAR)) : NULL;
    serpent_boss_needs_setup = rnd() & 1;
    arg_type = rnd();
    command_argument_int = rnd();
    next_arg_type = rnd_in(3) ? ARG_INT : (rnd_in(2) ? 0 : ARG_INT | 2);
    next_arg_int = rnd_in(7) - 2;
    create_mode = rnd_in(4);
    // boss_target_list_build's answer (at most five: the C++'s list[5]) and the other per-case answers
    case_list_n = rnd_in(6) == 0 ? 0 : 1 + rnd_in(5);
    for (int k = 0; k < case_list_n; k++) {
        case_list[k].character = ch(rnd_in(NCHAR));
        case_list[k].dist = rnd_f(0, 10);
        case_list[k].score = 0.0f;
        case_list[k].flags = rnd() & 0x1fe;
    }
    // often the AI target in the list (the choice needs it there)
    if (case_list_n && rnd_in(4)) {
        Character *o = ch(rnd_in(NCHAR));
        o->ai.target = case_list[rnd_in(case_list_n)].character->handle;
    }
    case_attackers = rnd_in(4);
    case_busy = rnd() & 1;
}

static const char *const fn_names[] = {
    "cmd_serpent_stage", "cmd_serpent_unlink", "serpent_get_rider", "cmd_serpent_solo", "cmd_serpent_combat",
    "serpent_rider_set_flinch", "serpent_spawn_rider", "serpent_setup_anims", "serpent_deactivate_parts",
    "serpent_boss_load", "serpent_check_stage", "serpent_unload", "serpent_anim_remap_in", "serpent_anim_remap_out",
    "serpent_seat_rider", "serpent_ai_idle", "serpent_target_weight", "serpent_pick_target", "serpent_part_is_asleep",
    "serpent_part_is_busy", "serpent_part_is_busy_or_asleep", "serpent_timer_a_set_random", "serpent_timer_b_set_random",
    "serpent_evaluate_target", "serpent_choose_attack", "serpent_wander_update", "serpent_illusion_freeze_party",
    "serpent_illusion_start", "serpent_illusion_update", "serpent_place_parts", "serpent_wander_start",
    "serpent_part_update_alpha", "serpent_ai_frame", "serpent_part_index", "boss_part_deactivate",
    "serpent_part_check_timeout", "serpent_set_foot_anims", "serpent_script_hook", "serpent_dismount",
    "serpent_set_ride_anims", "serpent_set_cutscene_walk_anim", "serpent_whip_test", "serpent_whip_resolve_hit",
    "serpent_move_in_range", "serpent_set_solo",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };
static_assert(NFN == RS_SP_FUNCS, "difftest: one entry per function");

struct args {
    Character *c, *t;
    loco_blend_set set;
    boss_target bt;
    boss_target list[6];
    int n, i, lo, hi, species;
    bool asleep;
};

static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    switch (f) {
    case 0: rust ? rs_cmd_serpent_stage() : cpp_cmd_serpent_stage(); return 0;
    case 1: rust ? rs_cmd_serpent_unlink() : cpp_cmd_serpent_unlink(); return 0;
    case 2: return char_index(rust ? rs_serpent_get_rider() : cpp_serpent_get_rider());
    case 3: rust ? rs_cmd_serpent_solo() : cpp_cmd_serpent_solo(); return 0;
    case 4: rust ? rs_cmd_serpent_combat() : cpp_cmd_serpent_combat(); return 0;
    case 5: {
        move_info *m = (move_info *)a->c->info->moves[4];
        rust ? rs_serpent_rider_set_flinch(m) : cpp_serpent_rider_set_flinch(m);
        return 0;
    }
    case 6: rust ? rs_serpent_spawn_rider(a->c) : cpp_serpent_spawn_rider(a->c); return 0;
    case 7: rust ? rs_serpent_setup_anims(a->c) : cpp_serpent_setup_anims(a->c); return 0;
    case 8: rust ? rs_serpent_deactivate_parts(a->c) : cpp_serpent_deactivate_parts(a->c); return 0;
    case 9: rust ? rs_serpent_boss_load(s) : cpp_ai(s)->cpp_serpent_boss_load(); return 0;
    case 10: rust ? rs_serpent_check_stage(s) : cpp_ai(s)->cpp_serpent_check_stage(); return 0;
    case 11: rust ? rs_serpent_unload() : cpp_serpent_unload(); return 0;
    case 12: rust ? rs_serpent_anim_remap_in(a->c, (int *)&a->set) : cpp_serpent_anim_remap_in(a->c, (int *)&a->set); return 0;
    case 13: rust ? rs_serpent_anim_remap_out(a->c, (int *)&a->set) : cpp_serpent_anim_remap_out(a->c, (int *)&a->set); return 0;
    case 14: return rust ? rs_serpent_seat_rider(s) : cpp_ai(s)->cpp_serpent_seat_rider();
    case 15: rust ? rs_serpent_ai_idle(s) : cpp_ai(s)->cpp_serpent_ai_idle(); return 0;
    case 16: {
        float r = rust ? rs_serpent_target_weight(a->species) : cpp_serpent_target_weight(a->species);
        return fb(r);
    }
    case 17: return rust ? rs_serpent_pick_target(a->list, a->n) : cpp_serpent_pick_target(a->list, a->n);
    case 18: return rust ? rs_serpent_part_is_asleep(a->list, a->i) : cpp_serpent_part_is_asleep(a->list, a->i);
    case 19: return rust ? rs_serpent_part_is_busy(a->list, a->asleep, a->i) : cpp_serpent_part_is_busy(a->list, a->asleep, a->i);
    case 20: return rust ? rs_serpent_part_is_busy_or_asleep(a->list, a->i) : cpp_serpent_part_is_busy_or_asleep(a->list, a->i);
    case 21: rust ? rs_serpent_timer_a_set_random(a->lo, a->hi) : cpp_serpent_timer_a_set_random(a->lo, a->hi); return 0;
    case 22: rust ? rs_serpent_timer_b_set_random(a->lo, a->hi) : cpp_serpent_timer_b_set_random(a->lo, a->hi); return 0;
    case 23: rust ? rs_serpent_evaluate_target(a->c, &a->bt) : cpp_serpent_evaluate_target(a->c, &a->bt); return 0;
    case 24: return rust ? rs_serpent_choose_attack(s) : cpp_ai(s)->cpp_serpent_choose_attack();
    case 25: rust ? rs_serpent_wander_update(s) : cpp_ai(s)->cpp_serpent_wander_update(); return 0;
    case 26: rust ? rs_serpent_illusion_freeze_party() : cpp_serpent_illusion_freeze_party(); return 0;
    case 27: rust ? rs_serpent_illusion_start(s) : cpp_ai(s)->cpp_serpent_illusion_start(); return 0;
    case 28: rust ? rs_serpent_illusion_update(s) : cpp_ai(s)->cpp_serpent_illusion_update(); return 0;
    case 29: return rust ? rs_serpent_place_parts(s) : cpp_ai(s)->cpp_serpent_place_parts();
    case 30: return rust ? rs_serpent_wander_start(s) : cpp_ai(s)->cpp_serpent_wander_start();
    case 31: rust ? rs_serpent_part_update_alpha(a->c) : cpp_serpent_part_update_alpha(a->c); return 0;
    case 32: rust ? rs_serpent_ai_frame(s) : cpp_ai(s)->cpp_serpent_ai_frame(); return 0;
    case 33: return rust ? rs_serpent_part_index(a->c) : cpp_serpent_part_index(a->c);
    case 34: rust ? rs_boss_part_deactivate(a->c) : cpp_boss_part_deactivate(a->c); return 0;
    case 35: rust ? rs_serpent_part_check_timeout(s) : cpp_ai(s)->cpp_serpent_part_check_timeout(); return 0;
    case 36: rust ? rs_serpent_set_foot_anims(a->c) : cpp_serpent_set_foot_anims(a->c); return 0;
    case 37: rust ? rs_serpent_script_hook(a->c) : cpp_serpent_script_hook(a->c); return 0;
    case 38: rust ? rs_serpent_dismount(a->c) : cpp_serpent_dismount(a->c); return 0;
    case 39: rust ? rs_serpent_set_ride_anims(a->c) : cpp_serpent_set_ride_anims(a->c); return 0;
    case 40: rust ? rs_serpent_set_cutscene_walk_anim() : cpp_serpent_set_cutscene_walk_anim(); return 0;
    case 41: return rust ? rs_serpent_whip_test(a->c) : cpp_serpent_whip_test(a->c);
    case 42: rust ? rs_serpent_whip_resolve_hit(a->c) : cpp_serpent_whip_resolve_hit(a->c); return 0;
    case 43: return rust ? rs_serpent_move_in_range(a->c, a->t) : cpp_serpent_move_in_range(a->c, a->t);
    case 44: rust ? rs_serpent_set_solo(a->c) : cpp_serpent_set_solo(a->c); return 0;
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
        int f = rnd_in(NFN);
        random_world(f);
        args a0;
        memset(&a0, 0, sizeof a0);
        a0.c = ch(rnd_in(NCHAR));
        a0.t = rnd_in(8) ? ch(rnd_in(NCHAR)) : NULL;
        if (f == 32 || f == 24 || f == 27 || f == 28 || f == 35 || f == 9) {
            // the serpent or one of its parts as the owner, often
            if (rnd_in(4))
                a0.c = living_from_handle(serpent.handles[rnd_in(serpent.num_extra_parts + 1)]) ?: a0.c;
        }
        a0.set.count = rnd_in(3);
        for (int k = 0; k < 2; k++) {
            int pick = rnd_in(4);
            Character *m = ch(rnd_in(NCHAR));
            a0.set.anim[k] = pick == 0 ? m->anim_stand : pick == 1 ? m->anim_walk : pick == 2 ? m->anim_run : rnd_in(60);
            a0.set.weight[k] = rnd_f(0, 1);
        }
        a0.bt.character = rnd_in(6) ? ch(rnd_in(NCHAR)) : NULL;
        a0.bt.dist = rnd_f(0, 6);
        a0.bt.flags = rnd() & 0x1ff;
        // the lists: entries always have a character (the game's lists do)
        a0.n = rnd_in(6);
        for (int k = 0; k < 6; k++) {
            a0.list[k].character = ch(rnd_in(NCHAR));
            a0.list[k].dist = rnd_f(0, 10);
            a0.list[k].flags = rnd() & 0x1ff;
        }
        a0.i = rnd_in(6) - 1;
        a0.asleep = rnd() & 1;
        a0.species = rnd_in(6) - 1;
        static const int ranges[][2] = { { 20000, 30000 }, { 5000, 10000 }, { 10000, 15000 }, { 15000, 25000 }, { 0, 1 } };
        int r = rnd_in(6);
        a0.lo = r < 5 ? ranges[r][0] : rnd_in(100000) - 50000;
        // wide ranges too: the f64 product only differs from an f32 one when the f32 ulp is coarse (the width mutant)
        a0.hi = r < 5 ? ranges[r][1] : rnd_in(2) ? rnd_in(100000) - 50000 : a0.lo + rnd_in(1 << 22);
        if (f == 24 || f == 32) {
            serpent.combat = rnd_in(8) != 0;
            // most cases past the early exits, so the deep branches of the choice run often: no busy slot, the owner
            // not in sub-modes 0x38 / 0x39 / 0x20, its target in a list of two or more
            if (rnd_in(4)) {
                for (int k = 0; k < 3; k++)
                    serpent.part_busy[k] = NULL;
                if (a0.c->ai.mode == 3)
                    a0.c->ai.submode = 0x16;
                if (case_list_n < 2) {
                    case_list_n = 2 + rnd_in(4);
                    for (int k = 0; k < case_list_n; k++) {
                        case_list[k].character = ch(rnd_in(NCHAR));
                        case_list[k].flags = rnd() & 0x1fe;
                    }
                }
                a0.c->ai.target = case_list[rnd_in(case_list_n)].character->handle;
            }
        }
        uint32_t rand_seed = rnd();
        take(&start);
        if (argc > 3) { // trace: the case about to run (a crash names its case and function)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
            fflush(stderr);
        }

        args a = a0;
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_cpp = call(f, false, &a);
        take(&after_cpp);
        args a_cpp = a;
        memcpy(log_cpp, call_log, log_len + 1);

        put(&start);
        a = a0;
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_rs = call(f, true, &a);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (memcmp(after_cpp.c, after_rs.c, sizeof after_cpp.c))
            what = "characters";
        else if (memcmp(after_cpp.i, after_rs.i, sizeof after_cpp.i))
            what = "char_info";
        else if (memcmp(after_cpp.in, after_rs.in, sizeof after_cpp.in))
            what = "instances";
        else if (memcmp(after_cpp.g, after_rs.g, sizeof after_cpp.g))
            what = "serpent";
        else if (memcmp(after_cpp.ids, after_rs.ids, sizeof after_cpp.ids) || after_cpp.mount != after_rs.mount
                 || after_cpp.needs_setup != after_rs.needs_setup || memcmp(&after_cpp.grp, &after_rs.grp, sizeof after_cpp.grp))
            what = "globals";
        else if (after_cpp.arg_type != after_rs.arg_type || after_cpp.arg_int != after_rs.arg_int)
            what = "console arguments";
        else if (memcmp(&a_cpp.set, &a.set, sizeof a.set) || memcmp(&a_cpp.bt, &a.bt, sizeof a.bt)
                 || memcmp(a_cpp.list, a.list, sizeof a.list))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s (C++ %lld, Rust %lld)\n", n, fn_names[f], what, r_cpp, r_rs);
                if (!strcmp(what, "serpent"))
                    for (size_t k = 0; k < sizeof after_cpp.g; k++)
                        if (after_cpp.g[k] != after_rs.g[k]) {
                            printf("  serpent +0x%zx: C++ %02x Rust %02x\n", k, after_cpp.g[k], after_rs.g[k]);
                            break;
                        }
                if (!strcmp(what, "characters"))
                    for (size_t k = 0; k < sizeof after_cpp.c; k++)
                        if (((unsigned char *)after_cpp.c)[k] != ((unsigned char *)after_rs.c)[k]) {
                            printf("  character %zu +0x%zx\n", k / sizeof(Character), k % sizeof(Character));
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
    printf("serpent difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-32s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    printf("  events (Rust): stage-3 list[-1] %llu, NULL pick candidate %llu, list over five %llu\n",
           rs_serpent_counters[RS_SP_EV_CUR_MISSING], rs_serpent_counters[RS_SP_EV_NULL_CANDIDATE],
           rs_serpent_counters[RS_SP_EV_LIST_OVER]);
    return total ? 1 : 0;
}
