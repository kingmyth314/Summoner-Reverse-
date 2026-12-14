// The differential test of the Rust port's phoenix module (2026-12-13, round 2: src/rust/notes/phoenix.md;
// tools/rust-phoenix-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 38 functions of the Phoenix Rider unit run on stand-ins. Each case builds a random world of six fake characters
// (zeroed Character records with random positions, orientations, animation indices, flags, mount links, AI modes,
// HP, handles and species, linked into living_list), up to four party members (party_list), up to four effects
// (fx_active_list), a random fight state `phoenix` (arbitrary threat floats, ranged_count 0..8, every flag, stage
// and timer value), a random level name, then calls one function on the C++ reference body (cpp_<name>,
// game/unnamed_phoenix_0x497ac0.cpp compiled with RUST_PHOENIX) and, from the same start, on the Rust export
// (rs_<name>). Compared: the return value, every byte of the six characters and their char_info records, `phoenix`,
// the fifteen move pointers, phoenix_mount, phoenix_loaded, the console argument globals, the out-parameters (the
// target list, the blend set, the boss_target, the range float), and the ordered log of the calls into other C++
// (the mocks below, each logging its arguments, floats as bits).
//
// The mocks answer from the world's state and from one deterministic generator (frand, frand_range and
// random_direction draw from it, reset to the same per-case seed before each side, 15-bit values as the CRT's
// rand), so both sides get the same answers for the same call sequence: a call made in another order, with another
// argument, or one draw more or less shows up as a difference. AI modes are real fields (is_mode / set_mode read and
// write mode and submode); GameTimer valid / elapsed answer from the stored value; boss_target_list_build fills the
// list from per-case data. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include "engine/rust/phoenix_rust.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "summoner/level_info.h"

extern Character living_list;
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
enum { NCHAR = 6, NPARTY = 4, NFX = 4, NMOVES = 8 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[256]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
static player_slot players[NPARTY];
struct alignas(16) fx_slot { unsigned char bytes[sizeof(effect_object)]; };
static fx_slot effects[NFX];
static move_info moves[NCHAR][NMOVES];
static unsigned char fake_items[4][64];
static unsigned char fake_moves[4][sizeof(move_info)];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static Player *pl(int i) { return (Player *)players[i].bytes; }
static effect_object *fxo(int i) { return (effect_object *)effects[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai)
            return i;
    if (p == &living_list)
        return 100;
    return p ? -2 : -1;
}
static const char *const flinch_actions[] = {
    "stage1_flinch_area", "stage2_flinch_status", "STAGE3_FLINCH_AREA", "stage2_flinch_area", "stage1_flinch_status",
    "stage0_flinch_area", "stagex_flinch_status", "stage2_flinch_xxxx", "walk", "stage", "stage4_flinch_area", "stage3_flinch_Status",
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
ai_path *ai_state::path_find_new(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    logf("path_find_new(%d,%d,%08x,%08x,%08x,%d,%d,%08x) ", char_index(this), char_index((char *)from - 0x1c), from_layer,
         fb(to->x), fb(to->y), fb(to->z), to_layer, size, fb(cost_bias));
    return (hsh(fb(to->x) ^ fb(to->z), to_layer) % 3) ? NULL : (ai_path *)fake_items[0];
}
bool ai_state::follow_path(float speed) { logf("follow_path(%d,%08x) ", char_index(this), fb(speed)); return hsh(char_index(this), target) & 1; }
void ai_state::enter_combat() { logf("enter_combat(%d) ", char_index(this)); }
int ai_state::count_attackers() { logf("count_attackers(%d) ", char_index(this)); return case_attackers; }
void ai_state::go_idle() { logf("go_idle(%d) ", char_index(this)); }
bool ai_state::combat_approach(Character *t) { logf("combat_approach(%d,%d) ", char_index(this), char_index(t)); return true; }
void ai_state::combat_melee_attack(Character *t) { logf("melee(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_close_in(Character *t) { logf("close_in(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_ranged_attack(Character *t) { logf("ranged(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::knock_down(int ms) { logf("knock_down(%d,%d) ", char_index(this), ms); }
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    logf("navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    return hsh(fb(pos->x), fb(pos->z)) % 4 != 0;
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
void vector3::random_direction()
{
    x = (float)grand() / 16384.0f - 1.0f;
    y = (float)grand() / 16384.0f - 1.0f;
    z = (float)grand() / 16384.0f - 1.0f;
    logf("random_direction(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
}
void vector3::normalize()
{
    logf("normalize(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = x * (double)x + y * (double)y + z * (double)z;
    if (l > 0) {
        float s = (float)(1.0 / __builtin_sqrt(l));
        x *= s;
        y *= s;
        z *= s;
    }
}
void matrix::set_from_forward_up(const vector3 &fwd, const vector3 &up)
{
    logf("set_from_forward_up(%08x,%08x,%08x,%08x,%08x,%08x) ", fb(fwd.x), fb(fwd.y), fb(fwd.z), fb(up.x), fb(up.y), fb(up.z));
    fvec = fwd;
    uvec = up;
    rvec.x = up.y * fwd.z - up.z * fwd.y;
    rvec.y = up.z * fwd.x - up.x * fwd.z;
    rvec.z = up.x * fwd.y - up.y * fwd.x;
}
static int timer_index(const GameTimer *t)
{
    const char *p = (const char *)t;
    if (p >= (const char *)&phoenix && p < (const char *)(&phoenix + 1))
        return (int)(p - (const char *)&phoenix);
    for (int i = 0; i < NCHAR; i++)
        if (p >= (const char *)ch(i) && p < (const char *)(ch(i) + 1))
            return 10000 * (i + 1) + (int)(p - (const char *)ch(i));
    return -1;
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
void GameTimer::invalidate() { logf("invalidate(%d) ", timer_index(this)); value = -1; }
bool GameTimer::valid() { logf("valid(%d) ", timer_index(this)); return value != -1 && (unsigned)value % 5 != 0; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return ((unsigned)value >> 1) % 3 != 0; }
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
void character_instance::clear_state_anims() { logf("clear_state_anims(%d) ", (int)(((inst_slot *)this) - instances)); }
void character_instance::clear_action_anims() { logf("clear_action_anims(%d) ", (int)(((inst_slot *)this) - instances)); }
bool boss_ensure_mount(Character *c) { logf("boss_ensure_mount(%d) ", char_index(c)); return true; }
void boss_release_mount(Character *c) { logf("boss_release_mount(%d) ", char_index(c)); }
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
int item_type_find(const char *name) { logf("item_type_find(%s) ", name); return 77; }
item_info *item_create_weapon(int type) { logf("item_create_weapon(%d) ", type); return (item_info *)fake_items[1]; }
static int equip_mode;
void character_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    logf("equip(%d,%d,%p) ", char_index(c), slot, (void *)item);
    *old1 = (equip_mode & 1) ? (item_info *)fake_items[2] : NULL;
    *old2 = (equip_mode & 2) ? (item_info *)fake_items[3] : NULL;
}
void item_free(item_info *item) { logf("item_free(%p) ", (void *)item); }
move_info *Character::get_current_move()
{
    logf("get_current_move(%d) ", char_index(this));
    return hsh(handle, combat.state) & 1 ? (move_info *)fake_moves[0] : NULL;
}
bool living_combat::is_busy() { logf("is_busy "); return case_busy; }
bool fx_is_finished(int fx, float *progress) { logf("fx_is_finished(%d,%p) ", fx, (void *)progress); return hsh(fx, 3) & 1; }
int boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    logf("list_build(%d,%p) ", char_index(boss), (void *)table);
    for (int i = 0; i < case_list_n; i++)
        list[i] = case_list[i];
    return case_list_n;
}
int boss_target_list_find(boss_target *list, int count, int handle)
{
    logf("list_find(%d,%d) ", count, handle);
    for (int i = 0; i < count; i++)
        if (list[i].character && list[i].character->handle == handle)
            return i;
    return -1;
}
move_info *Character::find_move(int category, int id)
{
    logf("find_move(%d,%d,%d) ", char_index(this), category, id);
    return hsh(handle, category + id) % 4 ? (move_info *)fake_moves[1] : NULL;
}
int Character::play_move(int move, float speed, bool keep, bool clear_actions, bool held)
{
    logf("play_move(%d,%d,%08x,%d,%d,%d) ", char_index(this), move, fb(speed), keep, clear_actions, held);
    return (int)(hsh(handle, move) % 9) - 1;
}
bool Character::move_finished(int move) { logf("move_finished(%d,%d) ", char_index(this), move); return hsh(handle, move) & 1; }
int Character::get_max_stat(int stat)
{
    logf("get_max_stat(%d,%d) ", char_index(this), stat);
    return (int)(hsh(handle, stat) % 900) - 20;
}
int Character::perform_spell_cast(int spell, bool arg) { logf("cast(%d,%d,%d) ", char_index(this), spell, arg); return 4; }
int fx_create_spell_effect_facing(int spell, int caster, int target) { logf("fx_facing(%d,%d,%d) ", spell, caster, target); return 9; }
void Character::get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item, float power,
                                 int preloaded)
{
    logf("hit_by_spell(%d,%d,%d,%p,%p,%d,%p,%08x,%d) ", char_index(this), spell, source, (void *)pos, (void *)orient, source_type,
         (void *)item, fb(power), preloaded);
}
int spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient)
{
    logf("ground_effect(%d,%d,%08x,%08x,%d,%08x,%08x,%08x) ", spell, caster, fb(pos->x), fb(pos->z), owner, fb(orient->rvec.x),
         fb(orient->fvec.x), fb(orient->fvec.z));
    return 31;
}
int spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start, const matrix *orient)
{
    logf("fire_missile(%d,%d,%d,%d,%p,%p) ", spell, missile, char_index(caster), char_index(target), (void *)start, (void *)orient);
    return 5;
}
void Character::update_locomotion_anim() { logf("update_locomotion_anim(%d) ", char_index(this)); }
void rider_unlink_mount(Character *c) { logf("rider_unlink_mount(%d) ", char_index(c)); }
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
// here they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-phoenix-difftest.mjs
// renames the glue object's other functions, so these win; the glue still provides the Rust's shims rs_cb_px_*).
static ai_state_px_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_px_cpp *>(s); }
void cmd_phoenix_stage() { cpp_cmd_phoenix_stage(); }
void cmd_phoenix_unlink() { cpp_cmd_phoenix_unlink(); }
Character *phoenix_find_rider() { return cpp_phoenix_find_rider(); }
void cmd_phoenix_solo() { cpp_cmd_phoenix_solo(); }
void cmd_phoenix_combat() { cpp_cmd_phoenix_combat(); }
void ai_state::phoenix_set_dive_point() { cpp_ai(this)->cpp_phoenix_set_dive_point(); }
bool ai_state::phoenix_reposition_update() { return cpp_ai(this)->cpp_phoenix_reposition_update(); }
void ai_state::phoenix_wander_update() { cpp_ai(this)->cpp_phoenix_wander_update(); }
void phoenix_timer_c4_set_random(int lo, int hi) { cpp_phoenix_timer_c4_set_random(lo, hi); }
void ai_state::phoenix_end_move_3a() { cpp_ai(this)->cpp_phoenix_end_move_3a(); }
void ai_state::phoenix_end_move_3b() { cpp_ai(this)->cpp_phoenix_end_move_3b(); }
bool ai_state::phoenix_seat_rider() { return cpp_ai(this)->cpp_phoenix_seat_rider(); }
void ai_state::phoenix_boss_load() { cpp_ai(this)->cpp_phoenix_boss_load(); }
void phoenix_rider_set_flinch(move_info *m) { cpp_phoenix_rider_set_flinch(m); }
void phoenix_set_stage1_anims(Character *c) { cpp_phoenix_set_stage1_anims(c); }
void phoenix_setup_anims_wrapper(Character *c) { cpp_phoenix_setup_anims_wrapper(c); }
void phoenix_setup_anims(Character *c) { cpp_phoenix_setup_anims(c); }
void phoenix_unload() { cpp_phoenix_unload(); }
void ai_state::phoenix_ai_idle() { cpp_ai(this)->cpp_phoenix_ai_idle(); }
int ai_state::phoenix_choose_attack() { return cpp_ai(this)->cpp_phoenix_choose_attack(); }
void phoenix_timer_c0_set_random(int lo, int hi) { cpp_phoenix_timer_c0_set_random(lo, hi); }
int phoenix_pick_weighted_move(boss_target *l, int n, int cur, bool ex, bool far_only) { return cpp_phoenix_pick_weighted_move(l, n, cur, ex, far_only); }
int phoenix_threat_find(int h) { return cpp_phoenix_threat_find(h); }
void ai_state::phoenix_ai_frame() { cpp_ai(this)->cpp_phoenix_ai_frame(); }
void ai_state::phoenix_stage_transition_move() { cpp_ai(this)->cpp_phoenix_stage_transition_move(); }
void ai_state::phoenix_check_stage() { cpp_ai(this)->cpp_phoenix_check_stage(); }
bool phoenix_get_attack_range(Character *c, float *out) { return cpp_phoenix_get_attack_range(c, out); }
bool phoenix_cast_special(Character *c, int anim) { return cpp_phoenix_cast_special(c, anim); }
void phoenix_special_strike(Character *b, Character *t) { cpp_phoenix_special_strike(b, t); }
move_info *phoenix_select_ranged_move(Character *c) { return cpp_phoenix_select_ranged_move(c); }
void phoenix_anim_remap_in(Character *c, int *a) { cpp_phoenix_anim_remap_in(c, a); }
void phoenix_anim_remap_out(Character *c, int *a) { cpp_phoenix_anim_remap_out(c, a); }
void phoenix_set_foot_anims(Character *c) { cpp_phoenix_set_foot_anims(c); }
void phoenix_script_hook(Character *c) { cpp_phoenix_script_hook(c); }
void phoenix_dismount(Character *c) { cpp_phoenix_dismount(c); }
void phoenix_set_ride_anims(Character *c) { cpp_phoenix_set_ride_anims(c); }
void phoenix_set_solo(Character *r) { cpp_phoenix_set_solo(r); }
void phoenix_evaluate_target(Character *b, boss_target *t) { cpp_phoenix_evaluate_target(b, t); }

// ---- one case ----
static boss_attack **const move_ptrs[15] = {
    &phoenix_move_s1_0, &phoenix_move_s1_1, &phoenix_move_s1_2, &phoenix_move_s2_0, &phoenix_move_s2_1,
    &phoenix_move_s2_2, &phoenix_move_s2_3, &phoenix_move_s2_4, &phoenix_move_s3_0, &phoenix_move_s3_1,
    &phoenix_move_s3_2, &phoenix_move_s3_3, &phoenix_move_s3_4, &phoenix_move_s3_5, &phoenix_move_s3_6,
};
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    unsigned char g[sizeof(phoenix_boss)];
    boss_attack *moves[15];
    Character *mount;
    bool loaded;
    int arg_type, arg_int;
    Character *list_next;
};
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->g, &phoenix, sizeof phoenix);
    for (int k = 0; k < 15; k++)
        s->moves[k] = *move_ptrs[k];
    s->mount = phoenix_mount;
    s->loaded = phoenix_loaded;
    s->arg_type = arg_type;
    s->arg_int = command_argument_int;
    s->list_next = living_list.live_next;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(&phoenix, s->g, sizeof phoenix);
    for (int k = 0; k < 15; k++)
        *move_ptrs[k] = s->moves[k];
    phoenix_mount = s->mount;
    phoenix_loaded = s->loaded;
    arg_type = s->arg_type;
    command_argument_int = s->arg_int;
    living_list.live_next = s->list_next;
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
static int rnd_spell()
{
    static const int s[] = { -1, 0x1a, 0x1d, 0x1e, 5 };
    return s[rnd_in(5)];
}

static void random_world()
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    memset(players, 0, sizeof players);
    memset(effects, 0, sizeof effects);
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->species = rnd_in(3) == 0 ? SPECIES_PHOENIX_RIDER : (rnd_in(2) ? SPECIES_BOSS_MOUNT : 0x43 + rnd_in(3));
        info->size = rnd_in(4);
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i].bytes;
        c->instance->character = (ca_character *)fake_skeletons[i];
        c->handle = 100 + i * 3 + rnd_in(3);
        c->ai.owner = c;
        // the flinch move list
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
        c->pos = rnd_v(30.0f);
        c->centre_offset = rnd_v(2.0f);
        c->orient.rvec = rnd_v(1.0f);
        c->orient.uvec = rnd_v(1.0f);
        c->orient.fvec = rnd_v(1.0f);
        c->flags = rnd() & (CF_HIDDEN | CF_COMBAT_READY | 0x20 | 0x400);
        c->mount_flags = rnd_in(4);
        c->mount_link = random_handle();
        c->ai.target = random_handle();
        c->ai.mode = rnd_in(4) ? rnd_in(12) : 8;
        c->ai.submode = rnd_in(3) ? (int[]){ 15, 16, 22, 23, 0x20, 0x3a, 0x3b, -1, 0x2d }[rnd_in(9)] : rnd_in(64);
        c->ai.flags = rnd();
        c->ai.emerge_move = rnd_in(4) ? -1 : rnd_in(6) - 2;
        c->ai.cast_point = rnd_v(30.0f);
        c->ai.cast_arg = rnd_in(50);
        c->combat.state = rnd_in(3);
        c->combat.target = random_handle();
        c->attachments[0].slot = rnd_in(20);
        c->attachments[0].item_type = rnd_in(500);
        c->num_attachments = rnd_in(3);
        c->hp = rnd_in(5) == 0 ? 0.0f : (rnd_in(8) == 0 ? -rnd_f(0, 50) : rnd_f(0, 900));
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(8);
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
    // fx_active_list: up to four effects
    effect_object *fp = &fx_active_list;
    int nf = rnd_in(NFX + 1);
    for (int i = 0; i < nf; i++) {
        fxo(i)->owner = random_handle();
        fxo(i)->source = rnd_in(8);
        fxo(i)->handle = 500 + i;
        fp->fx_next = fxo(i);
        fp = fxo(i);
    }
    fp->fx_next = &fx_active_list;
    spells[0x1e].distance = rnd_f(0.0f, 40.0f);
    static const char *const levels[] = { "Liangshan", "jadetemple", "rand_hills01", "LIANGSHAN" };
    strcpy(level_info.filename, levels[rnd_in(4)]);
    cur_character = ch(rnd_in(NCHAR));

    unsigned char *g = (unsigned char *)&phoenix;
    for (size_t k = 0; k < sizeof phoenix; k++)
        g[k] = (unsigned char)rnd();
    phoenix.stage = rnd_in(5);
    phoenix.target_stage = rnd_in(5);
    phoenix.dismount_stage_reached = rnd() & 1;
    phoenix.stage_trigger = rnd() & 1;
    phoenix.combat = rnd_in(5) != 0;
    phoenix.has_rider = rnd() & 1;
    phoenix.anim_remap_count = rnd_in(3);
    for (int k = 0; k < 2; k++) {
        phoenix.remap_slot[k] = rnd_in(6);
        phoenix.remap_weight[k] = rnd_f(0, 1);
    }
    phoenix.num_offense_points = rnd_in(11);
    for (int k = 0; k < 10; k++)
        phoenix.offense_points[k].tag = rnd_in(40);
    for (int s = 0; s < 3; s++)
        for (int k = 0; k < BOSS_MAX_OFFENSE_POINTS; k++) {
            phoenix.attacks[s][k].spell = rnd_spell();
            phoenix.attacks[s][k].range_max = rnd_f(0, 30);
            phoenix.attacks[s][k].range_min = rnd_f(0, 5);
        }
    phoenix.pending_submode = (int[]){ 0x20, 0x3a, 0x3b, 0, 7 }[rnd_in(5)];
    phoenix.dive_point = rnd_v(30.0f);
    phoenix.flags = rnd() & 0x1f;
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        phoenix.threat[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            phoenix.threat[k].threat[j] = rnd_in(4) == 0 ? 0.0f : rnd_f(-500.0f, 300.0f);
    }
    phoenix.target_handle = random_handle();
    phoenix.ranged_count = rnd_in(9);
    phoenix.ground_effect = rnd_in(2) ? -1 : rnd_in(40);
    GameTimer *timers[] = { &phoenix.timer_c0, &phoenix.timer_c4, &phoenix.wander_timer, &phoenix.timer_cc, &phoenix.timer_d0, &phoenix.timer_d4 };
    for (GameTimer *t : timers)
        t->value = rnd_in(6) == 0 ? -1 : rnd_in(100000);
    // the move pointers as phoenix_boss_load sets them, some changed
    for (int s = 0, k = 0; k < 15; k++) {
        static const int st[15] = { 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2 };
        static const int ix[15] = { 0, 1, 2, 0, 1, 2, 3, 4, 0, 1, 2, 3, 4, 5, 6 };
        *move_ptrs[k] = &phoenix.attacks[st[k]][ix[k]];
        (void)s;
    }
    for (int k = 0; k < 15; k++)
        if (rnd_in(12) == 0)
            // never NULL: phoenix_get_attack_range reads through a match, and a NULL cur_attack would match a NULL one
            // (both languages crash; the game sets all fifteen at the load)
            *move_ptrs[k] = &phoenix.attacks[rnd_in(3)][rnd_in(BOSS_MAX_OFFENSE_POINTS)];
    int m = rnd_in(18);
    phoenix.cur_attack = m < 15 ? *move_ptrs[m] : m == 15 ? NULL : &phoenix.attacks[rnd_in(3)][rnd_in(BOSS_MAX_OFFENSE_POINTS)];
    phoenix_mount = rnd_in(2) ? ch(rnd_in(NCHAR)) : NULL;
    phoenix_loaded = rnd() & 1;
    arg_type = rnd();
    command_argument_int = rnd();
    next_arg_type = rnd_in(3) ? ARG_INT : (rnd_in(2) ? 0 : ARG_INT | 2);
    next_arg_int = rnd_in(7) - 2;
    equip_mode = rnd_in(4);
    // boss_target_list_build's answer and the other per-case answers
    case_list_n = rnd_in(6) == 0 ? 0 : 1 + rnd_in(5);
    for (int k = 0; k < case_list_n; k++) {
        case_list[k].character = ch(rnd_in(NCHAR));
        case_list[k].dist = rnd_f(0, 10);
        case_list[k].score = 0.0f;
        case_list[k].flags = rnd() & 1;
    }
    case_attackers = rnd_in(4);
    case_busy = rnd() & 1;
}

static const char *const fn_names[] = {
    "cmd_phoenix_stage", "cmd_phoenix_unlink", "phoenix_find_rider", "cmd_phoenix_solo", "cmd_phoenix_combat",
    "phoenix_set_dive_point", "phoenix_reposition_update", "phoenix_wander_update", "phoenix_timer_c4_set_random",
    "phoenix_end_move_3a", "phoenix_end_move_3b", "phoenix_seat_rider", "phoenix_boss_load", "phoenix_rider_set_flinch",
    "phoenix_set_stage1_anims", "phoenix_setup_anims_wrapper", "phoenix_setup_anims", "phoenix_unload",
    "phoenix_ai_idle", "phoenix_choose_attack", "phoenix_timer_c0_set_random", "phoenix_pick_weighted_move",
    "phoenix_threat_find", "phoenix_ai_frame", "phoenix_stage_transition_move", "phoenix_check_stage",
    "phoenix_get_attack_range", "phoenix_cast_special", "phoenix_special_strike", "phoenix_select_ranged_move",
    "phoenix_anim_remap_in", "phoenix_anim_remap_out", "phoenix_set_foot_anims", "phoenix_script_hook",
    "phoenix_dismount", "phoenix_set_ride_anims", "phoenix_set_solo", "phoenix_evaluate_target",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };
static_assert(NFN == RS_PX_COUNTERS, "difftest: one entry per function");

struct args {
    Character *c, *t;
    loco_blend_set set;
    boss_target bt;
    boss_target list[6];
    int n, cur, lo, hi, handle;
    bool ex, far_only;
    float out;
};

static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    switch (f) {
    case 0: rust ? rs_cmd_phoenix_stage() : cpp_cmd_phoenix_stage(); return 0;
    case 1: rust ? rs_cmd_phoenix_unlink() : cpp_cmd_phoenix_unlink(); return 0;
    case 2: return char_index(rust ? rs_phoenix_find_rider() : cpp_phoenix_find_rider());
    case 3: rust ? rs_cmd_phoenix_solo() : cpp_cmd_phoenix_solo(); return 0;
    case 4: rust ? rs_cmd_phoenix_combat() : cpp_cmd_phoenix_combat(); return 0;
    case 5: rust ? rs_phoenix_set_dive_point(s) : cpp_ai(s)->cpp_phoenix_set_dive_point(); return 0;
    case 6: return rust ? rs_phoenix_reposition_update(s) : cpp_ai(s)->cpp_phoenix_reposition_update();
    case 7: rust ? rs_phoenix_wander_update(s) : cpp_ai(s)->cpp_phoenix_wander_update(); return 0;
    case 8: rust ? rs_phoenix_timer_c4_set_random(a->lo, a->hi) : cpp_phoenix_timer_c4_set_random(a->lo, a->hi); return 0;
    case 9: rust ? rs_phoenix_end_move_3a(s) : cpp_ai(s)->cpp_phoenix_end_move_3a(); return 0;
    case 10: rust ? rs_phoenix_end_move_3b(s) : cpp_ai(s)->cpp_phoenix_end_move_3b(); return 0;
    case 11: return rust ? rs_phoenix_seat_rider(s) : cpp_ai(s)->cpp_phoenix_seat_rider();
    case 12: rust ? rs_phoenix_boss_load(s) : cpp_ai(s)->cpp_phoenix_boss_load(); return 0;
    case 13: {
        move_info *m = (move_info *)a->c->info->moves[4];
        rust ? rs_phoenix_rider_set_flinch(m) : cpp_phoenix_rider_set_flinch(m);
        return 0;
    }
    case 14: rust ? rs_phoenix_set_stage1_anims(a->c) : cpp_phoenix_set_stage1_anims(a->c); return 0;
    case 15: rust ? rs_phoenix_setup_anims_wrapper(a->c) : cpp_phoenix_setup_anims_wrapper(a->c); return 0;
    case 16: rust ? rs_phoenix_setup_anims(a->c) : cpp_phoenix_setup_anims(a->c); return 0;
    case 17: rust ? rs_phoenix_unload() : cpp_phoenix_unload(); return 0;
    case 18: rust ? rs_phoenix_ai_idle(s) : cpp_ai(s)->cpp_phoenix_ai_idle(); return 0;
    case 19: return rust ? rs_phoenix_choose_attack(s) : cpp_ai(s)->cpp_phoenix_choose_attack();
    case 20: rust ? rs_phoenix_timer_c0_set_random(a->lo, a->hi) : cpp_phoenix_timer_c0_set_random(a->lo, a->hi); return 0;
    case 21: return rust ? rs_phoenix_pick_weighted_move(a->list, a->n, a->cur, a->ex, a->far_only)
                         : cpp_phoenix_pick_weighted_move(a->list, a->n, a->cur, a->ex, a->far_only);
    case 22: return rust ? rs_phoenix_threat_find(a->handle) : cpp_phoenix_threat_find(a->handle);
    case 23: rust ? rs_phoenix_ai_frame(s) : cpp_ai(s)->cpp_phoenix_ai_frame(); return 0;
    case 24: rust ? rs_phoenix_stage_transition_move(s) : cpp_ai(s)->cpp_phoenix_stage_transition_move(); return 0;
    case 25: rust ? rs_phoenix_check_stage(s) : cpp_ai(s)->cpp_phoenix_check_stage(); return 0;
    case 26: return rust ? rs_phoenix_get_attack_range(a->c, &a->out) : cpp_phoenix_get_attack_range(a->c, &a->out);
    case 27: return rust ? rs_phoenix_cast_special(a->c, 3) : cpp_phoenix_cast_special(a->c, 3);
    case 28: rust ? rs_phoenix_special_strike(a->c, a->t) : cpp_phoenix_special_strike(a->c, a->t); return 0;
    case 29: return (long long)(intptr_t)(rust ? rs_phoenix_select_ranged_move(a->c) : cpp_phoenix_select_ranged_move(a->c));
    case 30: rust ? rs_phoenix_anim_remap_in(a->c, (int *)&a->set) : cpp_phoenix_anim_remap_in(a->c, (int *)&a->set); return 0;
    case 31: rust ? rs_phoenix_anim_remap_out(a->c, (int *)&a->set) : cpp_phoenix_anim_remap_out(a->c, (int *)&a->set); return 0;
    case 32: rust ? rs_phoenix_set_foot_anims(a->c) : cpp_phoenix_set_foot_anims(a->c); return 0;
    case 33: rust ? rs_phoenix_script_hook(a->c) : cpp_phoenix_script_hook(a->c); return 0;
    case 34: rust ? rs_phoenix_dismount(a->c) : cpp_phoenix_dismount(a->c); return 0;
    case 35: rust ? rs_phoenix_set_ride_anims(a->c) : cpp_phoenix_set_ride_anims(a->c); return 0;
    case 36: rust ? rs_phoenix_set_solo(a->c) : cpp_phoenix_set_solo(a->c); return 0;
    case 37: rust ? rs_phoenix_evaluate_target(a->c, &a->bt) : cpp_phoenix_evaluate_target(a->c, &a->bt); return 0;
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
        a0.bt.character = rnd_in(6) ? ch(rnd_in(NCHAR)) : NULL;
        a0.bt.dist = rnd_in(8) == 0 ? 2.5f : rnd_f(0, 6);
        a0.bt.score = rnd_f(0, 1);
        a0.bt.flags = rnd() & 6;
        // the target list of phoenix_pick_weighted_move: entries always have a character (the game's lists do)
        a0.n = rnd_in(6);
        for (int k = 0; k < 6; k++) {
            a0.list[k].character = ch(rnd_in(NCHAR));
            a0.list[k].dist = rnd_f(0, 10);
            a0.list[k].score = rnd_f(0, 1);
            a0.list[k].flags = rnd() & 1;
        }
        a0.cur = random_handle();
        a0.ex = rnd() & 1;
        a0.far_only = rnd() & 1;
        static const int ranges[][2] = { { 20000, 30000 }, { 5000, 10000 }, { 3000, 5000 }, { 15000, 25000 }, { 0, 1 } };
        int r = rnd_in(6);
        a0.lo = r < 5 ? ranges[r][0] : rnd_in(100000) - 50000;
        // wide ranges too: the f64 product only differs from an f32 one when the f32 ulp is coarse enough to round
        // across an integer (the timer width mutant)
        a0.hi = r < 5 ? ranges[r][1] : rnd_in(2) ? rnd_in(100000) - 50000 : a0.lo + rnd_in(1 << 22);
        a0.handle = rnd_in(4) ? random_handle() : rnd_in(2000) - 1000;
        a0.out = rnd_f(-1, 1);
        if (f == 27 && phoenix.cur_attack == NULL) // both sides read through it: give it one
            phoenix.cur_attack = &phoenix.attacks[0][0];
        if ((f == 19 || f == 23) && rnd_in(4)) // the choice runs only without a current attack
            phoenix.cur_attack = NULL;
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
            what = "phoenix";
        else if (memcmp(after_cpp.moves, after_rs.moves, sizeof after_cpp.moves) || after_cpp.mount != after_rs.mount
                 || after_cpp.loaded != after_rs.loaded || after_cpp.list_next != after_rs.list_next)
            what = "globals";
        else if (after_cpp.arg_type != after_rs.arg_type || after_cpp.arg_int != after_rs.arg_int)
            what = "console arguments";
        else if (memcmp(&a_cpp.set, &a.set, sizeof a.set) || memcmp(&a_cpp.bt, &a.bt, sizeof a.bt)
                 || memcmp(a_cpp.list, a.list, sizeof a.list) || memcmp(&a_cpp.out, &a.out, sizeof a.out))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s\n", n, fn_names[f], what);
                if (!strcmp(what, "phoenix"))
                    for (size_t k = 0; k < sizeof after_cpp.g; k++)
                        if (after_cpp.g[k] != after_rs.g[k]) {
                            printf("  phoenix +0x%zx: C++ %02x Rust %02x\n", k, after_cpp.g[k], after_rs.g[k]);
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
    printf("phoenix difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-30s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
