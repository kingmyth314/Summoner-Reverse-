// The differential test of the Rust port's tiger module (2026-12-14, round 3: src/rust/notes/tiger.md;
// tools/rust-tiger-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 50 functions of the Tiger Rider unit run on stand-ins. Each case builds a random world of six fake characters
// (zeroed Character records with random positions, velocities, orientations, animation indices, flags, mount links,
// AI modes and sub-modes, AI paths, HP, handles and species, linked into living_list), a fake AI group for
// cur_character, a random fight state `tiger` (stage, spear uses, every sub-mode step, threat table, timers, the move
// table and the current move), a random level name, then calls one function on the C++ reference body (cpp_<name>,
// game/unnamed_tiger_0x499e50.cpp compiled with RUST_TIGER) and, from the same start, on the Rust export (rs_<name>).
// Compared: the return value, every byte of the six characters and their char_info records, `tiger`, tiger_mount,
// tiger_wander_misses, ai_move_flags, the console argument globals, the out-parameters (the blend set, the range
// float), and the ordered log of the calls into other C++ (the mocks below, each logging its arguments, floats as
// bits).
//
// The mocks answer from the world's state and from one deterministic generator (frand, frand_range, rand,
// random_direction and SetRandomTimeout draw from it, reset to the same per-case seed before each side, 15-bit values
// as the CRT's rand), so both sides get the same answers for the same call sequence: a call made in another order,
// with another argument, or one draw more or less shows up as a difference. AI modes are real fields (set_mode writes
// mode and submode); GameTimer valid / elapsed / remaining answer from the stored value. For the charge
// (tiger_combat_update), half the cases put the trigger time on the boundary where the mount just reaches the target
// (reach == dist in exact arithmetic), so the float evaluation width decides the comparison there and a width mutant
// can be seen. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/tiger_rust.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/ca/character.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"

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
enum { NCHAR = 6, NMOVES = 8, NPATH = 4 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[256]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
static move_info moves[NCHAR][NMOVES];
static unsigned char fake_items[4][64];
static unsigned char fake_moves[4][sizeof(move_info)];
struct alignas(16) type_slot { unsigned char bytes[sizeof(ItemType)]; };
static type_slot fake_type;
static item_info fake_weapon;
static ai_path paths[NPATH];
static ai_group group;
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai)
            return i;
    if (p == &living_list)
        return 100;
    return p ? -2 : -1;
}
static int path_index(const void *p)
{
    for (int i = 0; i < NPATH; i++)
        if (p == &paths[i])
            return i;
    return p ? -2 : -1;
}
static const char *const flinch_actions[] = {
    "stage1_flinch_area", "stage2_flinch_status", "STAGE3_FLINCH_AREA", "stage2_flinch_area", "stage1_flinch_status",
    "stage0_flinch_area", "stagex_flinch_status", "stage2_flinch_xxxx", "walk", "stage", "stage4_flinch_area",
    "stage3_flinch_Status", "stage9_flinch_area",
};

// Per-case answers of the mocks that are not functions of their arguments.
static bool case_busy, case_no_cur_move;
static float case_dist;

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
bool boss_ensure_mount(Character *c) { logf("boss_ensure_mount(%d) ", char_index(c)); return true; }
void boss_release_mount(Character *c) { logf("boss_release_mount(%d) ", char_index(c)); }
int item_type_find(const char *name) { logf("item_type_find(%s) ", name); return name[5] == 'S' ? 77 : 78; }
item_info *item_create_weapon(int type) { logf("item_create_weapon(%d) ", type); return (item_info *)fake_items[type & 1]; }
static int equip_mode;
void character_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    logf("equip(%d,%d,%p) ", char_index(c), slot, (void *)item);
    *old1 = (equip_mode & 1) ? (item_info *)fake_items[2] : NULL;
    *old2 = (equip_mode & 2) ? (item_info *)fake_items[3] : NULL;
}
void item_free(item_info *item) { logf("item_free(%p) ", (void *)item); }
void character_instance::clear_state_anims() { logf("clear_state_anims(%d) ", (int)(((inst_slot *)this) - instances)); }
void character_instance::clear_action_anims() { logf("clear_action_anims(%d) ", (int)(((inst_slot *)this) - instances)); }
void Character::update_locomotion_anim() { logf("update_locomotion_anim(%d) ", char_index(this)); }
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
move_info *charinfo_find_move(char_info *info, int category, int id, bool loaded_only)
{
    int i = (int)(((info_slot *)info) - infos);
    logf("charinfo_find_move(%d,%d,%d,%d) ", i, category, id, loaded_only);
    uint32_t h = hsh(i, category * 16 + id);
    return h % 3 ? (move_info *)fake_moves[h % 4] : NULL;
}
int Character::get_max_stat(int stat)
{
    logf("get_max_stat(%d,%d) ", char_index(this), stat);
    return (int)(hsh(handle, stat) % 900) - 20;
}
bool Character::move_finished(int move) { logf("move_finished(%d,%d) ", char_index(this), move); return hsh(handle, move) & 1; }
void vector3::random_direction()
{
    x = (float)grand() / 16384.0f - 1.0f;
    y = (float)grand() / 16384.0f - 1.0f;
    z = (float)grand() / 16384.0f - 1.0f;
    logf("random_direction(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
}
void vector3::normalize_safe()
{
    logf("normalize_safe(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = x * (double)x + y * (double)y + z * (double)z;
    if (l > 0) {
        float s = (float)(1.0 / sqrt(l));
        x *= s;
        y *= s;
        z *= s;
    } else {
        x = 1.0f;
        y = z = 0.0f;
    }
}
float vector3::normalize_safe_length()
{
    logf("normalize_safe_length(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = sqrt(x * (double)x + y * (double)y + z * (double)z);
    if (l > 0) {
        float s = (float)(1.0 / l);
        x *= s;
        y *= s;
        z *= s;
    } else {
        x = 1.0f;
        y = z = 0.0f;
    }
    return (float)l;
}
void vector3::normalize()
{
    logf("normalize(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = x * (double)x + y * (double)y + z * (double)z;
    if (l > 0) {
        float s = (float)(1.0 / sqrt(l));
        x *= s;
        y *= s;
        z *= s;
    }
}
float frand()
{
    float f = (float)grand() * (1.0f / 32768.0f);
    logf("frand=%08x ", fb(f));
    return f;
}
float frand_range(float lo, float hi)
{
    float f = lo + (float)grand() * (1.0f / 32768.0f) * (hi - lo);
    logf("frand_range(%08x,%08x)=%08x ", fb(lo), fb(hi), fb(f));
    return f;
}
extern "C" int rand()
{
    int r = grand();
    logf("rand=%d ", r);
    return r;
}
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    logf("navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    return hsh(fb(pos->x), fb(pos->z)) % 4 != 0;
}
ai_path *ai_state::path_find_new(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    logf("path_find_new(%d,%d,%08x,%08x,%08x,%d,%d,%08x) ", char_index(this), char_index((char *)from - 0x1c), from_layer,
         fb(to->x), fb(to->y), fb(to->z), to_layer, size, fb(cost_bias));
    uint32_t h = hsh(fb(to->x) ^ fb(to->z), to_layer);
    return (h % 3) ? NULL : &paths[h % NPATH];
}
int ai_state::set_mode(int m, int sub)
{
    logf("set_mode(%d,%d,%d) ", char_index(this), m, sub);
    mode = m;
    submode = sub;
    return 1;
}
void ai_state::go_idle() { logf("go_idle(%d) ", char_index(this)); }
void ai_state::go_mount_idle() { logf("go_mount_idle(%d) ", char_index(this)); }
bool ai_state::follow_path(float speed) { logf("follow_path(%d,%08x) ", char_index(this), fb(speed)); return hsh(char_index(this), target) & 1; }
void ai_state::enter_combat() { logf("enter_combat(%d) ", char_index(this)); }
bool ai_state::combat_approach(Character *t) { logf("combat_approach(%d,%d) ", char_index(this), char_index(t)); return hsh(char_index(t), submode) & 1; }
void ai_state::combat_melee_attack(Character *t) { logf("melee(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_close_in(Character *t) { logf("close_in(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_ranged_attack(Character *t) { logf("ranged(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::claim_attack_slot(Character *self, Character *attacker, int ms, int slot)
{
    logf("claim_attack_slot(%d,%d,%d,%d,%d) ", char_index(this), char_index(self), char_index(attacker), ms, slot);
}
void ai_state::alert_guards_of_target(Character *attacker) { logf("alert_guards(%d,%d) ", char_index(this), char_index(attacker)); }
bool ai_state::turn_towards(vector3 *point, bool boss_rate)
{
    logf("turn_towards(%d,%08x,%08x,%08x,%d) ", char_index(this), fb(point->x), fb(point->y), fb(point->z), boss_rate);
    return hsh(fb(point->x), char_index(this)) & 1;
}
void ai_score_target(ai_target_query *q, bool boss_list)
{
    logf("score_target(%d,%d,%d,%p,%08x,%d) ", char_index(q->self), char_index(q->candidate), q->_unk08, (void *)q->result,
         fb(q->best), boss_list);
    uint32_t h = hsh(q->candidate->handle, fb(q->best));
    if (h % 3 == 0) {
        q->best = q->best * 0.5f;
        q->result = q->candidate;
        q->rating = 1.0f;
    }
}
move_info *Character::find_move(int category, int id)
{
    logf("find_move(%d,%d,%d) ", char_index(this), category, id);
    uint32_t h = hsh(handle, category * 256 + id);
    return h % 4 ? (move_info *)fake_moves[h % 4] : NULL;
}
static int timer_index(const GameTimer *t)
{
    const char *p = (const char *)t;
    if (p >= (const char *)&tiger && p < (const char *)(&tiger + 1))
        return (int)(p - (const char *)&tiger);
    for (int i = 0; i < NCHAR; i++)
        if (p >= (const char *)ch(i) && p < (const char *)(ch(i) + 1))
            return 10000 * (i + 1) + (int)(p - (const char *)ch(i));
    return -1;
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
void GameTimer::SetRandomTimeout(int lo, int hi)
{
    int r = grand();
    logf("SetRandomTimeout(%d,%d,%d,%d) ", timer_index(this), lo, hi, r);
    value = lo + r % (hi - lo + 1);
}
void GameTimer::invalidate() { logf("invalidate(%d) ", timer_index(this)); value = -1; }
bool GameTimer::valid() { logf("valid(%d) ", timer_index(this)); return value != -1 && (unsigned)value % 5 != 0; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return ((unsigned)value >> 1) % 3 != 0; }
int GameTimer::GetRemainingTime() { logf("remaining(%d) ", timer_index(this)); return (int)((unsigned)value % 700); }
int GameTimer::GetElapsedTime() { logf("elapsed_time(%d) ", timer_index(this)); return (int)((unsigned)value % 6000); }
void boss_rider_random_sound(vector3 *pos) { logf("rider_sound(%d) ", char_index((char *)pos - 0x1c)); }
void character_instance::get_set_time(float *value, bool set)
{
    int i = (int)(((inst_slot *)this) - instances);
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
    int i = (int)(((inst_slot *)this) - instances);
    logf("bone(%d,%d,%08x,%08x) ", i, bone, fb(inst_pos->x), fb(inst_orient->fvec.z));
    uint32_t h = hsh(bone, fb(inst_pos->x));
    out_pos->x = inst_pos->x + (float)(h & 0xff) / 64.0f;
    out_pos->y = inst_pos->y + (float)((h >> 8) & 0xff) / 64.0f;
    out_pos->z = inst_pos->z - (float)((h >> 16) & 0xff) / 64.0f;
    *out_orient = *inst_orient;
    out_orient->uvec.x = (float)((h >> 3) & 0x3ff) / 1024.0f;
}
move_info *Character::get_current_move()
{
    logf("get_current_move(%d) ", char_index(this));
    if (case_no_cur_move && (hsh(handle, combat.state) & 1))
        return NULL;
    return (move_info *)fake_moves[hsh(handle, 5) % 4];
}
bool living_combat::is_busy() { logf("is_busy "); return case_busy; }
bool living_combat::update(int move_id) { logf("combat_update(%d,%d) ", char_index((char *)this - offsetof(Character, combat)), move_id); return true; }
void Character::get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item, float power,
                                 int preloaded)
{
    logf("hit_by_spell(%d,%d,%d,%p,%p,%d,%p,%08x,%d) ", char_index(this), spell, source, (void *)pos, (void *)orient, source_type,
         (void *)item, fb(power), preloaded);
}
float ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    logf("ix_point_linesegment(%d,%08x,%08x,%08x,%08x,%08x,%08x) ", char_index((char *)p - 0x1c), fb(a->x), fb(a->y), fb(a->z),
         fb(b->x), fb(b->y), fb(b->z));
    closest->x = a->x;
    closest->y = a->y;
    closest->z = b->z;
    return case_dist;
}
float Character::distance_between_edges(Character *other, bool flat, int point)
{
    logf("edges(%d,%d,%d,%d) ", char_index(this), char_index(other), flat, point);
    return (float)(hsh(handle, char_index(other) * 2 + flat) % 1000) * 0.01f;
}
int Character::play_move(int move, float speed, bool keep, bool clear_actions, bool held)
{
    logf("play_move(%d,%d,%08x,%d,%d,%d) ", char_index(this), move, fb(speed), keep, clear_actions, held);
    return (int)(hsh(handle, move) % 9) - 1;
}
int Character::move_trigger_fired(int trigger, bool latch)
{
    logf("trigger_fired(%d,%d,%d) ", char_index(this), trigger, latch);
    return (int)(hsh(handle, trigger + 31 * cur_anim) % 3) - 1;
}
float Character::move_progress(int anim)
{
    logf("move_progress(%d,%d) ", char_index(this), anim);
    return (float)(hsh(handle, anim) % 11) * 0.1f;
}
void Character::move_trigger_mark(int trigger)
{
    logf("trigger_mark(%d,%d) ", char_index(this), trigger);
    trigger_latch[trigger % 3] = 1;
}
void Character::process_anim(float t) { logf("process_anim(%d,%08x) ", char_index(this), fb(t)); }
void Character::find_ground() { logf("find_ground(%d) ", char_index(this)); }
void print_to_console(const char *text, int flags) { logf("print_to_console(%s,%d) ", text, flags); }
static int next_arg_type, next_arg_int;
void process_command(int types)
{
    logf("process_command(%d) ", types);
    arg_type = next_arg_type;
    command_argument_int = next_arg_int;
}

// The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust;
// here they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-tiger-difftest.mjs renames
// the glue object's other functions, so these win; the glue still provides the Rust's shims rs_cb_tg_*).
static ai_state_tg_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_tg_cpp *>(s); }
void cmd_tiger_stage() { cpp_cmd_tiger_stage(); }
void cmd_tiger_unlink() { cpp_cmd_tiger_unlink(); }
void cmd_tiger_combat() { cpp_cmd_tiger_combat(); }
Character *tiger_find_rider() { return cpp_tiger_find_rider(); }
void cmd_tiger_solo() { cpp_cmd_tiger_solo(); }
int tiger_current_move_index() { return cpp_tiger_current_move_index(); }
void tiger_set_ride_stand_anims(Character *c) { cpp_tiger_set_ride_stand_anims(c); }
void tiger_set_stage1_anims(Character *c) { cpp_tiger_set_stage1_anims(c); }
void tiger_set_stage2_anims(Character *c) { cpp_tiger_set_stage2_anims(c); }
void tiger_rider_set_flinch(move_info *m) { cpp_tiger_rider_set_flinch(m); }
void tiger_equip_weapon(Character *c, bool on_foot) { cpp_tiger_equip_weapon(c, on_foot); }
void tiger_swap_weapon(Character *c) { cpp_tiger_swap_weapon(c); }
void tiger_setup_anims(Character *c) { cpp_tiger_setup_anims(c); }
void tiger_set_ride_anims(Character *c) { cpp_tiger_set_ride_anims(c); }
void ai_state::tiger_check_stage() { cpp_ai(this)->cpp_tiger_check_stage(); }
bool tiger_pick_wander_point(Character *s, Character *t, int n, float a, float b, float c, float d, float e)
{
    return cpp_tiger_pick_wander_point(s, t, n, a, b, c, d, e);
}
bool ai_state::tiger_wander_start(int h) { return cpp_ai(this)->cpp_tiger_wander_start(h); }
void tiger_init_move_table() { cpp_tiger_init_move_table(); }
void tiger_load_anims(Character *c) { cpp_tiger_load_anims(c); }
void tiger_reset_b58() { cpp_tiger_reset_b58(); }
void tiger_reset_b50() { cpp_tiger_reset_b50(); }
void tiger_reset_b54() { cpp_tiger_reset_b54(); }
void tiger_reset_move_state() { cpp_tiger_reset_move_state(); }
void tiger_cache_move_b8(Character *c) { cpp_tiger_cache_move_b8(c); }
void ai_state::tiger_boss_load() { cpp_ai(this)->cpp_tiger_boss_load(); }
void tiger_unload() { cpp_tiger_unload(); }
bool ai_state::tiger_seat_rider() { return cpp_ai(this)->cpp_tiger_seat_rider(); }
void ai_state::tiger_ai_idle() { cpp_ai(this)->cpp_tiger_ai_idle(); }
int tiger_threat_find(int h) { return cpp_tiger_threat_find(h); }
int tiger_pick_target(Character *b) { return cpp_tiger_pick_target(b); }
int ai_state::tiger_choose_attack() { return cpp_ai(this)->cpp_tiger_choose_attack(); }
ai_path *tiger_path_to_target(Character *s, Character *t) { return cpp_tiger_path_to_target(s, t); }
void ai_state::tiger_combat_update(Character *t) { cpp_ai(this)->cpp_tiger_combat_update(t); }
void ai_state::tiger_approach_target(Character *t) { cpp_ai(this)->cpp_tiger_approach_target(t); }
void ai_state::tiger_wander_update() { cpp_ai(this)->cpp_tiger_wander_update(); }
void ai_state::tiger_reposition_update(Character *t) { cpp_ai(this)->cpp_tiger_reposition_update(t); }
void ai_state::tiger_ai_frame() { cpp_ai(this)->cpp_tiger_ai_frame(); }
void tiger_anim_remap_in(Character *c, int *a) { cpp_tiger_anim_remap_in(c, a); }
void tiger_anim_remap_out(Character *c, int *a) { cpp_tiger_anim_remap_out(c, a); }
bool ai_state::tiger_stage_move_update() { return cpp_ai(this)->cpp_tiger_stage_move_update(); }
void tiger_set_foot_anims(Character *c) { cpp_tiger_set_foot_anims(c); }
void boss_dismount(Character *c) { cpp_boss_dismount(c); }
void tiger_dismount(Character *c) { cpp_tiger_dismount(c); }
void tiger_script_hook(Character *c) { cpp_tiger_script_hook(c); }
void tiger_move_done_hook(Character *c) { cpp_tiger_move_done_hook(c); }
int tiger_move_in_range(Character *b, Character *t) { return cpp_tiger_move_in_range(b, t); }
bool tiger_get_attack_range(Character *c, float *out) { return cpp_tiger_get_attack_range(c, out); }
void tiger_restore_ride_anims(Character *r) { cpp_tiger_restore_ride_anims(r); }
bool tiger_move_trigger(Character *c) { return cpp_tiger_move_trigger(c); }
void tiger_set_solo(Character *r) { cpp_tiger_set_solo(r); }

// ---- one case ----
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    unsigned char g[sizeof(tiger_boss)];
    Character *mount;
    int misses;
    unsigned move_flags;
    int arg_type, arg_int;
    Character *list_next;
    ai_group grp;
};
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->g, &tiger, sizeof tiger);
    s->mount = tiger_mount;
    s->misses = tiger_wander_misses;
    s->move_flags = ai_move_flags;
    s->arg_type = arg_type;
    s->arg_int = command_argument_int;
    s->list_next = living_list.live_next;
    s->grp = group;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(&tiger, s->g, sizeof tiger);
    tiger_mount = s->mount;
    tiger_wander_misses = s->misses;
    ai_move_flags = s->move_flags;
    arg_type = s->arg_type;
    command_argument_int = s->arg_int;
    living_list.live_next = s->list_next;
    group = s->grp;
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

static void random_world()
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->species = rnd_in(3) == 0 ? SPECIES_TIGER_RIDER : 0x43 + rnd_in(3);
        info->size = rnd_in(4);
        info->fov_range = rnd_f(5.0f, 40.0f);
        info->attack_radius = rnd_f(0.5f, 4.0f);
        info->speedup_rate = rnd_f(0.5f, 20.0f);
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i].bytes;
        c->instance->character = (ca_character *)fake_skeletons[i];
        c->handle = 100 + i * 3 + rnd_in(3);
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
                         &c->anim_norm_run_hurt, &c->anim_run_hurt };
        for (int *a : anims)
            *a = rnd_in(8) == 0 ? -1 : rnd_in(60);
        for (int k = 0; k < (int)(sizeof c->loco_anims / sizeof c->loco_anims[0]); k++)
            c->loco_anims[k] = rnd_in(60);
        c->pos = rnd_v(30.0f);
        c->centre_offset = rnd_v(2.0f);
        c->orient.rvec = rnd_v(1.0f);
        c->orient.uvec = rnd_v(1.0f);
        c->orient.fvec = rnd_v(1.0f);
        c->velocity = rnd_v(rnd_in(2) ? 4.0f : 12.0f);
        c->speed_scale = rnd_f(0.3f, 2.0f);
        c->stance_blend = rnd_f(0, 1);
        c->prop_tag = rnd_in(5);
        c->flags = rnd() & (CF_HIDDEN | CF_COMBAT_READY | 0x20 | 0x400);
        c->mount_flags = rnd_in(4);
        c->mount_link = random_handle();
        c->ai.target = random_handle();
        c->ai.mode = rnd_in(12);
        c->ai.submode = rnd_in(4) ? (int[]){ 14, 15, 16, 22, 23, 0x1e, 0x1f, 0x20, 0x21, -1, 7 }[rnd_in(11)] : rnd_in(64);
        c->ai.flags = rnd();
        c->ai.emerge_move = rnd_in(4) ? -1 : rnd_in(6) - 2;
        c->ai.disable_timer.value = rnd_in(4) == 0 ? -1 : rnd_in(100000);
        c->ai.path = &paths[rnd_in(NPATH)];
        c->ai.path_flags = rnd();
        c->combat.state = rnd_in(3);
        c->combat.target = random_handle();
        for (int k = 0; k < 5; k++) {
            c->attachments[k].slot = rnd_in(20);
            c->attachments[k].item_type = rnd_in(500);
        }
        c->num_attachments = rnd_in(6);
        c->hp = rnd_in(5) == 0 ? 0.0f : (rnd_in(8) == 0 ? -rnd_f(0, 50) : rnd_f(0, 900));
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(8);
    }
    for (int k = 0; k < NPATH; k++) {
        paths[k].pos = rnd_v(30.0f);
        paths[k].next = rnd_in(3) ? NULL : &paths[(k + 1) % NPATH];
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
    // cur_character's AI group: up to five members (a sixth would overflow the C++'s cand[5], see tiger.md)
    cur_character = ch(rnd_in(NCHAR));
    memset(&group, 0, sizeof group);
    group.count = rnd_in(6);
    for (int k = 0; k < 6; k++)
        group.members[k] = random_handle();
    cur_character->ai.group = rnd_in(8) ? &group : NULL;
    spells[0x37].distance = rnd_f(0.0f, 10.0f);
    static const char *const levels[] = { "Liangshan", "jadetemple", "TempleInt", "LIANGSHAN" };
    strcpy(level_info.filename, levels[rnd_in(4)]);
    ((ItemType *)fake_type.bytes)->attack_radius = rnd_f(0.5f, 5.0f);
    fake_weapon.type = (ItemType *)fake_type.bytes;
    for (int k = 0; k < 4; k++) {
        move_info *m = (move_info *)fake_moves[k];
        m->id = (int[]){ 0xb2, 0xb3, 0xb7, 0xb8 }[rnd_in(4)];
        for (int j = 0; j < 3; j++) {
            m->triggers[j].id = rnd_in(10);
            m->triggers[j].time = rnd_f(0.0f, 2.0f);
        }
    }

    unsigned char *g = (unsigned char *)&tiger;
    for (size_t k = 0; k < sizeof tiger; k++)
        g[k] = (unsigned char)rnd();
    tiger.stage = rnd_in(5);
    tiger.target_stage = rnd_in(3) ? 0 : rnd_in(5);
    tiger.dismount_stage_reached = rnd() & 1;
    tiger.stage_trigger = rnd() & 1;
    tiger.combat = rnd_in(5) != 0;
    tiger.has_rider = rnd() & 1;
    tiger.anim_remap_count = rnd_in(3);
    for (int k = 0; k < 2; k++) {
        tiger.remap_slot[k] = rnd_in(6);
        tiger.remap_weight[k] = rnd_f(0, 1);
    }
    tiger.weapon = &fake_weapon;
    tiger.axe = rnd_in(3) ? (item_info *)fake_items[1] : NULL;
    tiger.spear_uses_left = rnd_in(7) - 1;
    tiger.weapon_ready = rnd() & 1;
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        tiger.threat[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            tiger.threat[k].threat[j] = rnd_in(4) == 0 ? 0.0f : rnd_f(-500.0f, 300.0f);
        tiger.threat[k].timer.value = rnd_in(100000);
    }
    tiger.wander_point = rnd_v(30.0f);
    tiger.wander_state = rnd_in(8) - 1;
    tiger.state_b54 = rnd_in(3) - 1;
    tiger.reposition_state = rnd_in(4) - 1;
    tiger.reposition_timer.value = rnd_in(6) == 0 ? -1 : rnd_in(100000);
    tiger.wander_failures = rnd_in(4);
    tiger.reposition_failures = rnd_in(5);
    tiger.charge_state = (int[]){ -1, 2, 4, 0 }[rnd_in(4)];
    tiger.charge_trigger_time = rnd_f(0.1f, 1.5f);
    tiger.charging = rnd() & 1;
    tiger.charge_fired = rnd() & 1;
    tiger.move_trigger_pending = rnd() & 1;
    tiger.cached_move = (move_info *)fake_moves[rnd_in(4)];
    tiger.pending_submode = (int[]){ 0x21, 0xe, 0, 7 }[rnd_in(4)];
    int m = rnd_in(9);
    tiger.cur_move = m < 6 ? &tiger.moves[m] : m == 6 ? NULL : m == 7 ? &tiger.moves[0] - 1 : (boss_attack *)((char *)&tiger.moves[2] + 4);
    tiger.target_timer.value = rnd_in(6) == 0 ? -1 : rnd_in(100000);
    tiger.target = random_handle();
    tiger_mount = rnd_in(2) ? ch(rnd_in(NCHAR)) : NULL;
    tiger_wander_misses = rnd_in(10);
    ai_move_flags = rnd();
    arg_type = rnd();
    command_argument_int = rnd();
    next_arg_type = rnd_in(3) ? ARG_INT : (rnd_in(2) ? 0 : ARG_INT | 2);
    next_arg_int = rnd_in(7) - 2;
    equip_mode = rnd_in(4);
    case_busy = rnd_in(4) == 0;
    case_no_cur_move = rnd() & 1;
    case_dist = rnd_in(6) == 0 ? rnd_f(0.0f, 0.02f) : rnd_f(0.0f, 20.0f);
}

static const char *const fn_names[] = {
    "cmd_tiger_stage", "cmd_tiger_unlink", "cmd_tiger_combat", "tiger_find_rider", "cmd_tiger_solo",
    "tiger_current_move_index", "tiger_set_ride_stand_anims", "tiger_set_stage1_anims", "tiger_set_stage2_anims",
    "tiger_rider_set_flinch", "tiger_equip_weapon", "tiger_swap_weapon", "tiger_setup_anims", "tiger_set_ride_anims",
    "tiger_check_stage", "tiger_pick_wander_point", "tiger_wander_start", "tiger_init_move_table", "tiger_load_anims",
    "tiger_reset_b58", "tiger_reset_b50", "tiger_reset_b54", "tiger_reset_move_state", "tiger_cache_move_b8",
    "tiger_boss_load", "tiger_unload", "tiger_seat_rider", "tiger_ai_idle", "tiger_threat_find", "tiger_pick_target",
    "tiger_choose_attack", "tiger_path_to_target", "tiger_combat_update", "tiger_approach_target",
    "tiger_wander_update", "tiger_reposition_update", "tiger_ai_frame", "tiger_anim_remap_in", "tiger_anim_remap_out",
    "tiger_stage_move_update", "tiger_set_foot_anims", "boss_dismount", "tiger_dismount", "tiger_script_hook",
    "tiger_move_done_hook", "tiger_move_in_range", "tiger_get_attack_range", "tiger_restore_ride_anims",
    "tiger_move_trigger", "tiger_set_solo",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };
static_assert(NFN == RS_TG_FUNCS, "difftest: one entry per function");

struct args {
    Character *c, *t;
    loco_blend_set set;
    int handle, tries;
    bool on_foot;
    float rmin, rmax, dmin, dmax, mind, out;
};

static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    switch (f) {
    case 0: rust ? rs_cmd_tiger_stage() : cpp_cmd_tiger_stage(); return 0;
    case 1: rust ? rs_cmd_tiger_unlink() : cpp_cmd_tiger_unlink(); return 0;
    case 2: rust ? rs_cmd_tiger_combat() : cpp_cmd_tiger_combat(); return 0;
    case 3: return char_index(rust ? rs_tiger_find_rider() : cpp_tiger_find_rider());
    case 4: rust ? rs_cmd_tiger_solo() : cpp_cmd_tiger_solo(); return 0;
    case 5: return rust ? rs_tiger_current_move_index() : cpp_tiger_current_move_index();
    case 6: rust ? rs_tiger_set_ride_stand_anims(a->c) : cpp_tiger_set_ride_stand_anims(a->c); return 0;
    case 7: rust ? rs_tiger_set_stage1_anims(a->c) : cpp_tiger_set_stage1_anims(a->c); return 0;
    case 8: rust ? rs_tiger_set_stage2_anims(a->c) : cpp_tiger_set_stage2_anims(a->c); return 0;
    case 9: {
        move_info *m = (move_info *)a->c->info->moves[4];
        rust ? rs_tiger_rider_set_flinch(m) : cpp_tiger_rider_set_flinch(m);
        return 0;
    }
    case 10: rust ? rs_tiger_equip_weapon(a->c, a->on_foot) : cpp_tiger_equip_weapon(a->c, a->on_foot); return 0;
    case 11: rust ? rs_tiger_swap_weapon(a->c) : cpp_tiger_swap_weapon(a->c); return 0;
    case 12: rust ? rs_tiger_setup_anims(a->c) : cpp_tiger_setup_anims(a->c); return 0;
    case 13: rust ? rs_tiger_set_ride_anims(a->c) : cpp_tiger_set_ride_anims(a->c); return 0;
    case 14: rust ? rs_tiger_check_stage(s) : cpp_ai(s)->cpp_tiger_check_stage(); return 0;
    case 15: return rust ? rs_tiger_pick_wander_point(a->c, a->t, a->tries, a->rmin, a->rmax, a->dmin, a->dmax, a->mind)
                         : cpp_tiger_pick_wander_point(a->c, a->t, a->tries, a->rmin, a->rmax, a->dmin, a->dmax, a->mind);
    case 16: return rust ? rs_tiger_wander_start(s, a->handle) : cpp_ai(s)->cpp_tiger_wander_start(a->handle);
    case 17: rust ? rs_tiger_init_move_table() : cpp_tiger_init_move_table(); return 0;
    case 18: rust ? rs_tiger_load_anims(a->c) : cpp_tiger_load_anims(a->c); return 0;
    case 19: rust ? rs_tiger_reset_b58() : cpp_tiger_reset_b58(); return 0;
    case 20: rust ? rs_tiger_reset_b50() : cpp_tiger_reset_b50(); return 0;
    case 21: rust ? rs_tiger_reset_b54() : cpp_tiger_reset_b54(); return 0;
    case 22: rust ? rs_tiger_reset_move_state() : cpp_tiger_reset_move_state(); return 0;
    case 23: rust ? rs_tiger_cache_move_b8(a->c) : cpp_tiger_cache_move_b8(a->c); return 0;
    case 24: rust ? rs_tiger_boss_load(s) : cpp_ai(s)->cpp_tiger_boss_load(); return 0;
    case 25: rust ? rs_tiger_unload() : cpp_tiger_unload(); return 0;
    case 26: return rust ? rs_tiger_seat_rider(s) : cpp_ai(s)->cpp_tiger_seat_rider();
    case 27: rust ? rs_tiger_ai_idle(s) : cpp_ai(s)->cpp_tiger_ai_idle(); return 0;
    case 28: return rust ? rs_tiger_threat_find(a->handle) : cpp_tiger_threat_find(a->handle);
    case 29: return rust ? rs_tiger_pick_target(a->c) : cpp_tiger_pick_target(a->c);
    case 30: return rust ? rs_tiger_choose_attack(s) : cpp_ai(s)->cpp_tiger_choose_attack();
    case 31: return path_index(rust ? rs_tiger_path_to_target(a->c, a->t) : cpp_tiger_path_to_target(a->c, a->t));
    case 32: rust ? rs_tiger_combat_update(s, a->t) : cpp_ai(s)->cpp_tiger_combat_update(a->t); return 0;
    case 33: rust ? rs_tiger_approach_target(s, a->t) : cpp_ai(s)->cpp_tiger_approach_target(a->t); return 0;
    case 34: rust ? rs_tiger_wander_update(s) : cpp_ai(s)->cpp_tiger_wander_update(); return 0;
    case 35: rust ? rs_tiger_reposition_update(s, a->t) : cpp_ai(s)->cpp_tiger_reposition_update(a->t); return 0;
    case 36: rust ? rs_tiger_ai_frame(s) : cpp_ai(s)->cpp_tiger_ai_frame(); return 0;
    case 37: rust ? rs_tiger_anim_remap_in(a->c, (int *)&a->set) : cpp_tiger_anim_remap_in(a->c, (int *)&a->set); return 0;
    case 38: rust ? rs_tiger_anim_remap_out(a->c, (int *)&a->set) : cpp_tiger_anim_remap_out(a->c, (int *)&a->set); return 0;
    case 39: return rust ? rs_tiger_stage_move_update(s) : cpp_ai(s)->cpp_tiger_stage_move_update();
    case 40: rust ? rs_tiger_set_foot_anims(a->c) : cpp_tiger_set_foot_anims(a->c); return 0;
    case 41: rust ? rs_boss_dismount(a->c) : cpp_boss_dismount(a->c); return 0;
    case 42: rust ? rs_tiger_dismount(a->c) : cpp_tiger_dismount(a->c); return 0;
    case 43: rust ? rs_tiger_script_hook(a->c) : cpp_tiger_script_hook(a->c); return 0;
    case 44: rust ? rs_tiger_move_done_hook(a->c) : cpp_tiger_move_done_hook(a->c); return 0;
    case 45: return rust ? rs_tiger_move_in_range(a->c, a->t) : cpp_tiger_move_in_range(a->c, a->t);
    case 46: return rust ? rs_tiger_get_attack_range(a->c, &a->out) : cpp_tiger_get_attack_range(a->c, &a->out);
    case 47: rust ? rs_tiger_restore_ride_anims(a->c) : cpp_tiger_restore_ride_anims(a->c); return 0;
    case 48: return rust ? rs_tiger_move_trigger(a->c) : cpp_tiger_move_trigger(a->c);
    case 49: rust ? rs_tiger_set_solo(a->c) : cpp_tiger_set_solo(a->c); return 0;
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
        a0.set.count = rnd_in(3);
        for (int k = 0; k < 2; k++) {
            int pick = rnd_in(4);
            Character *m = ch(rnd_in(NCHAR));
            a0.set.anim[k] = pick == 0 ? m->anim_stand : pick == 1 ? m->anim_walk : pick == 2 ? m->anim_run : rnd_in(60);
            a0.set.weight[k] = rnd_f(0, 1);
        }
        a0.handle = rnd_in(4) ? random_handle() : rnd_in(2000) - 1000;
        a0.tries = rnd_in(6) == 0 ? 0 : rnd_in(12);
        a0.on_foot = rnd() & 1;
        if (rnd_in(2)) {
            a0.rmin = 8.0f; a0.rmax = 12.0f; a0.dmin = -0.707f; a0.dmax = -0.1f; a0.mind = 5.0f;
        } else {
            a0.rmin = rnd_f(0, 10); a0.rmax = rnd_f(0, 20); a0.dmin = rnd_f(-30, 10); a0.dmax = rnd_f(-10, 30); a0.mind = rnd_f(0, 20);
        }
        a0.out = rnd_f(-1, 1);
        // Functions that read through the target character or the current move with no NULL test (both languages
        // crash there; the game keeps them set): give them one.
        if (f == 34 || f == 36) {
            Character *t = ch(rnd_in(NCHAR));
            a0.c->ai.target = t->handle;
            if (f == 36 && rnd_in(2))
                tiger.target = t->handle;
        }
        if (f == 39 || f == 36)
            case_no_cur_move = false;
        // The charge: half the cases on the boundary where the mount just reaches the target (see the top).
        if ((f == 32 || f == 36) && rnd_in(2)) {
            Character *m = a0.c->get_mount();
            log_len = 0;
            if (m) {
                double v = sqrt((double)m->velocity.x * m->velocity.x + (double)m->velocity.y * m->velocity.y
                                + (double)m->velocity.z * m->velocity.z);
                v = (float)v;
                double acc = (float)(m->info->speedup_rate * m->speed_scale);
                double d = case_dist;
                if (v * v + acc * d * 2.0 <= 100.0)
                    tiger.charge_trigger_time = (float)((sqrt(v * v + 2.0 * acc * d) - v) / acc);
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
        else if (memcmp(after_cpp.g, after_rs.g, sizeof after_cpp.g))
            what = "tiger";
        else if (after_cpp.mount != after_rs.mount || after_cpp.misses != after_rs.misses
                 || after_cpp.move_flags != after_rs.move_flags || after_cpp.list_next != after_rs.list_next
                 || memcmp(&after_cpp.grp, &after_rs.grp, sizeof after_cpp.grp))
            what = "globals";
        else if (after_cpp.arg_type != after_rs.arg_type || after_cpp.arg_int != after_rs.arg_int)
            what = "console arguments";
        else if (memcmp(&a_cpp.set, &a.set, sizeof a.set) || memcmp(&a_cpp.out, &a.out, sizeof a.out))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s (C++ %lld, Rust %lld)\n", n, fn_names[f], what, r_cpp, r_rs);
                if (!strcmp(what, "tiger"))
                    for (size_t k = 0; k < sizeof after_cpp.g; k++)
                        if (after_cpp.g[k] != after_rs.g[k]) {
                            printf("  tiger +0x%zx: C++ %02x Rust %02x\n", k, after_cpp.g[k], after_rs.g[k]);
                            break;
                        }
                if (!strcmp(what, "characters"))
                    for (size_t k = 0; k < sizeof after_cpp.c; k++)
                        if (((unsigned char *)after_cpp.c)[k] != ((unsigned char *)after_rs.c)[k]) {
                            printf("  character %zu +0x%zx: C++ %02x Rust %02x\n", k / sizeof(Character), k % sizeof(Character),
                                   ((unsigned char *)after_cpp.c)[k], ((unsigned char *)after_rs.c)[k]);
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
    printf("tiger difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-30s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
