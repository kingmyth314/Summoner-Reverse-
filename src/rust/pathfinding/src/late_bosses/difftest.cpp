// The differential test of the Rust port's late_bosses module (2026-12-15, round 4: src/rust/notes/late_bosses.md;
// tools/rust-late_bosses-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 72 functions of the Evil Urath, Luminar and Titus units run on stand-ins. Each case builds a random world of
// six fake characters (zeroed Character records with random types, positions, orientations, flags, AI modes and
// sub-modes of all three bosses, targets, paths, AI groups, combat states and opponents, HP, AP, layers, current
// moves and char_info records, linked into living_list), up to four party members (party_list), nine navpoints, a
// nav grid of four cells with walls, a multiplayer host or client now and then, random fight states (the three units'
// globals, `titus` with every stage, flag and timer value, the move pointers), then calls one function on the C++
// reference body (cpp_<name>, the units compiled with RUST_LATE_BOSSES) and, from the same start, on the Rust export
// (rs_late_bosses_<name>). Compared: the return value, every byte of the six characters and their char_info and
// instance records, the three units' state, the game globals the units write (level light, renderer tints,
// ai_move_flags, the console arguments, living_list), the out-parameters, and the ordered log of the calls into other
// C++ (the mocks below, each logging its arguments, floats as bits).
//
// The mocks answer from the world's state, from per-case data and from one deterministic generator (frand and rand
// draw from it, reset to the same per-case seed before each side, 15-bit values as the CRT's rand), so both sides get
// the same answers for the same call sequence. AI modes are real fields (set_mode / go_idle write them); GameTimer
// answers from the stored value. Every mock that fills a C++ out-parameter writes all of it (the C++ locals are
// uninitialised there). With --hist the test prints a histogram of each function's return values (proof of reach).
// Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/late_bosses_rust.h"
#include "engine/effects/fx.h"
#include "engine/camera/camera.h"
#include "levelscripts/script_internal.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"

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
enum { NCHAR = 6, NPARTY = 4, NGROUPS = 2, NNAV = 9, NCELL = 4, NEDGE = 8 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[512]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
static player_slot players[NPARTY];
static move_info cur_moves[NCHAR];
static move_info fake_moves[4];       // find_move's answers
static move_info ci_moves[3];         // charinfo_find_move's answers
static ai_group groups[NGROUPS];
struct alignas(16) nav_slot { unsigned char bytes[sizeof(navpoint)]; };
static nav_slot navs[NNAV];
static pf_grid_cell cells[NCELL];
static pf_edge edges[NEDGE];
static pf_edge *cell_walls[NCELL][NEDGE];
static vector2 verts[NEDGE * 2];
static unsigned char fake_paths[4][16];
static mp_player fake_mp;
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static Player *pl(int i) { return (Player *)players[i].bytes; }
static navpoint *nav(int i) { return (navpoint *)navs[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai || p == &ch(i)->combat)
            return i;
    if (p == &living_list)
        return 100;
    return p ? -2 : -1;
}
static int inst_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == instances[i].bytes)
            return i;
    return p ? -2 : -1;
}
static int move_index(const void *p)
{
    for (int k = 0; k < 4; k++)
        if (p == &fake_moves[k])
            return k;
    for (int k = 0; k < 3; k++)
        if (p == &ci_moves[k])
            return 10 + k;
    for (int k = 0; k < NCHAR; k++)
        if (p == &cur_moves[k])
            return 20 + k;
    return p ? -2 : -1;
}
static int nav_index(const void *p)
{
    for (int k = 0; k < NNAV; k++)
        if (p == navs[k].bytes || p == &nav(k)->pos)
            return k;
    return p ? -2 : -1;
}
static int path_index(const void *p)
{
    for (int k = 0; k < 4; k++)
        if (p == fake_paths[k])
            return k;
    return p ? -2 : -1;
}
static uint32_t vhash(const vector3 *v) { return v ? hsh(hsh(fb(v->x), fb(v->y)), fb(v->z)) : 0; }

// Per-case answers of the mocks that are not functions of their arguments.
static boss_target case_list[5];
static int case_list_n;
static bool case_busy;
static float case_elapsed;

// ---- the mocks: every game function the units (and the glue's shims for them) call ----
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
    if (p >= (const char *)&titus && p < (const char *)(&titus + 1))
        return (int)(p - (const char *)&titus);
    const GameTimer *ut[] = { &evil_urath_attack_timer, &luminar_release_timer, &luminar_teleport_timer, &luminar_beam_timer,
                              &luminar_retarget_timer, &luminar_attack_timer };
    for (int k = 0; k < (int)(sizeof ut / sizeof ut[0]); k++)
        if (t == ut[k])
            return 0x2000 + k;
    for (int i = 0; i < NCHAR; i++)
        if (t == &ch(i)->ai.disable_timer)
            return 0x3000 + i;
    return -1;
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return ((unsigned)value >> 1) % 3 != 0; }
int GameTimer::GetRemainingTime() { logf("remaining(%d) ", timer_index(this)); return (int)((unsigned)value % 12000u); }
int GameTimer::GetElapsedTime() { logf("elapsed_ms(%d) ", timer_index(this)); return (int)(((unsigned)value * 13u) % 16000u); }
bool GameTimer::valid() { logf("valid(%d) ", timer_index(this)); return value != -1 && ((unsigned)value >> 3) % 4 != 0; }
void GameTimer::invalidate() { logf("invalidate(%d) ", timer_index(this)); value = -1; }
void GameTimer::reset() { logf("reset(%d) ", timer_index(this)); value = 5; }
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
void ai_state::enter_combat() { logf("enter_combat(%d) ", char_index(this)); mode = 3; }
int ai_state::add_cast_at_target(int spell, Character *target, int priority)
{
    logf("add_cast(%d,%d,%d,%d) ", char_index(this), spell, char_index(target), priority);
    return 2;
}
bool ai_state::turn_towards(vector3 *point, bool boss_rate)
{
    logf("turn(%d,%d,%08x,%08x,%08x,%d) ", char_index(this), nav_index(point), fb(point->x), fb(point->y), fb(point->z), boss_rate);
    return hsh(vhash(point), salt) % 3 == 0;
}
void ai_state::combat_close_in(Character *t) { logf("close_in(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_melee_attack(Character *t) { logf("melee(%d,%d) ", char_index(this), char_index(t)); }
bool ai_state::combat_approach(Character *t) { logf("approach(%d,%d) ", char_index(this), char_index(t)); return true; }
bool ai_state::combat_face_target(Character *t) { logf("face(%d,%d) ", char_index(this), char_index(t)); return hsh(char_index(t), salt ^ 5) & 1; }
void ai_state::claim_attack_slot(Character *self, Character *attacker, int ms, int slot)
{
    logf("claim(%d,%d,%d,%d,%d) ", char_index(this), char_index(self), char_index(attacker), ms, slot);
}
void ai_state::alert_guards_of_target(Character *attacker) { logf("alert(%d,%d) ", char_index(this), char_index(attacker)); }
int ai_state::chase_target_until_in_range(Character *t, float range)
{
    logf("chase(%d,%d,%08x) ", char_index(this), char_index(t), fb(range));
    return (int)(hsh(char_index(t), salt ^ 9) % 3) - 1;
}
void ai_state::offset_point_sideways(const vector3 *pos, const vector3 *offset)
{
    logf("sideways(%d,%08x,%08x) ", char_index(this), fb(pos->x), fb(offset->z));
    travel_dest.x = pos->x + offset->x;
    travel_dest.y = pos->y;
    travel_dest.z = pos->z - offset->z;
}
bool ai_state::is_mode(int m, int sub)
{
    logf("is_mode(%d,%d,%d) ", char_index(this), m, sub);
    return mode == m && (sub == -1 || submode == sub);
}
bool ai_state::is_disabled_any() { logf("is_disabled(%d) ", char_index(this)); return mode == 8 || hsh(char_index(this), salt ^ 13) % 3 == 0; }
bool ai_state::is_combat_e_or_sneak_attack() { logf("is_e_sneak(%d) ", char_index(this)); return mode == 3 && submode == 0xe; }
bool ai_state::can_be_knocked_down() { logf("can_kd(%d) ", char_index(this)); return hsh(char_index(this), salt ^ 3) % 4 != 0; }
void ai_state::knock_down(int ms) { logf("knock_down(%d,%d) ", char_index(this), ms); mode = 8; }
void ai_path_free(ai_path *path) { logf("path_free(%d) ", path_index(path)); }
bool living_combat::is_busy() { logf("is_busy(%d) ", char_index(this)); return case_busy; }
bool living_combat::update(int move_id) { logf("combat_update(%d,%d) ", char_index(this), move_id); return hsh(move_id, salt) & 1; }
void living_combat::set_owner(Character *c) { logf("set_owner(%d,%d) ", char_index(this), char_index(c)); owner = c; }
void living_combat::play_flinch(int v) { logf("flinch(%d,%d) ", char_index(this), v); }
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
    return hsh(handle * 31 + s, salt) % 4 == 0;
}
move_info *Character::get_current_move()
{
    logf("get_current_move(%d) ", char_index(this));
    return hsh(handle, salt ^ 77) & 1 ? &fake_moves[0] : NULL;
}
move_info *Character::find_move(int category, int id)
{
    logf("find_move(%d,%d,%d) ", char_index(this), category, id);
    return hsh(handle * 7 + category, id ^ salt) % 5 ? &fake_moves[1 + (id % 3)] : NULL;
}
int Character::play_move(int move, float speed, bool keep, bool clear_actions, bool held)
{
    // the move arrives as the pointer's low 32 bits: logged as its index
    int k = -1;
    for (int i = 0; i < 4; i++)
        if ((int)(intptr_t)&fake_moves[i] == move)
            k = i;
    logf("play_move(%d,%d,%08x,%d,%d,%d) ", char_index(this), k, fb(speed), keep, clear_actions, held);
    return (int)(hsh(handle, move ^ salt) % 9) - 1;
}
bool Character::move_finished(int move) { logf("move_finished(%d,%d) ", char_index(this), move); return hsh(handle, move ^ salt) % 3 == 0; }
int Character::move_trigger_fired(int trigger, bool latch)
{
    logf("trigger(%d,%d,%d) ", char_index(this), trigger, latch);
    return (int)(hsh(handle * 3 + trigger, salt) % 3) - 1;
}
bool Character::move_playing(int anim, float *t)
{
    logf("move_playing(%d,%d) ", char_index(this), anim);
    uint32_t h = hsh(handle + anim, salt ^ 11);
    *t = (float)(h % 5000) / 1000.0f;
    return h & 1;
}
float Character::move_trigger_time_left(int trigger)
{
    logf("time_left(%d,%d) ", char_index(this), trigger);
    uint32_t h = hsh(handle, salt ^ trigger);
    return h % 3 == 0 ? -0.5f : h % 3 == 1 ? 0.00009f : 0.5f;
}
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
    return (float)(hsh(handle, other->handle ^ salt ^ a) % 4000) / 400.0f;
}
bool Character::add_hp(float delta, int source, int a, bool from_net)
{
    logf("add_hp(%d,%08x,%d,%d,%d) ", char_index(this), fb(delta), source, a, from_net);
    hp += delta;
    return hp > 0.0f;
}
void Character::set_flag_2_4(int arg) { logf("set_flag_2_4(%d,%d) ", char_index(this), arg); }
void Character::clear_flag_2_4() { logf("clear_flag_2_4(%d) ", char_index(this)); }
void Character::update_locomotion_anim() { logf("update_loco(%d,%d,%d) ", char_index(this), anim_ready, anim_ready_hurt); }
float Character::get_698() { logf("get_698(%d) ", char_index(this)); return (float)(hsh(handle, salt ^ 0x698) % 1000) / 197.0f; }
int Character::perform_spell_cast(int spell, bool arg) { logf("perform_cast(%d,%d,%d) ", char_index(this), spell, arg); return 3; }
float character_instance::get_anim_elapsed(int anim)
{
    logf("anim_elapsed(%d,%d) ", inst_index(this), anim);
    return case_elapsed;
}
void character_instance::clear_state_anims() { logf("clear_state_anims(%d) ", inst_index(this)); }
void character_instance::set_state_weight(int anim, float w) { logf("state_weight(%d,%d,%08x) ", inst_index(this), anim, fb(w)); }
void character_instance::ca_noop_2arg(int a, int b) { logf("noop2(%d,%d,%08x) ", inst_index(this), a, b); }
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
    int i = inst_index(this);
    logf("bone(%d,%d,%08x,%08x) ", i, bone, fb(inst_pos->x), fb(inst_orient->fvec.z));
    uint32_t h = hsh(bone, fb(inst_pos->x) ^ salt);
    vector3 p;
    p.x = inst_pos->x + (float)(h & 0xff) / 64.0f - 2.0f;
    p.y = inst_pos->y + (float)((h >> 8) & 0xff) / 64.0f;
    p.z = inst_pos->z - (float)((h >> 16) & 0xff) / 64.0f + 2.0f;
    matrix m;
    memcpy(&m, inst_orient, sizeof m);
    m.uvec.x = (float)((h >> 3) & 0x3ff) / 512.0f - 1.0f;
    m.uvec.z = (float)((h >> 13) & 0x3ff) / 512.0f - 1.0f;
    memcpy(out_orient, &m, sizeof m);
    *out_pos = p;
}
void matrix::set_from_forward(const vector3 &fwd)
{
    logf("set_from_forward(%08x,%08x,%08x) ", fb(fwd.x), fb(fwd.y), fb(fwd.z));
    fvec = fwd;
    uvec.x = 0.0f; uvec.y = 1.0f; uvec.z = 0.0f;
    rvec.x = fwd.z; rvec.y = 0.0f; rvec.z = -fwd.x;
}
void matrix::set_from_forward_up(const vector3 &fwd, const vector3 &up)
{
    logf("set_from_forward_up(%08x,%08x,%08x,%08x,%08x,%08x) ", fb(fwd.x), fb(fwd.y), fb(fwd.z), fb(up.x), fb(up.y), fb(up.z));
    fvec = fwd;
    uvec = up;
    rvec.x = fwd.z * up.y; rvec.y = fwd.x * up.z; rvec.z = -fwd.x;
}
void matrix::set_from_angles(float p, float b, float h)
{
    logf("set_from_angles(%08x,%08x,%08x) ", fb(p), fb(b), fb(h));
    rvec.x = h; rvec.y = p; rvec.z = b;
    uvec.x = 0.0f; uvec.y = 1.0f; uvec.z = h * 0.25f;
    fvec.x = h * 0.5f; fvec.y = -h; fvec.z = 1.0f - h;
}
void matrix::make_identity()
{
    logf("identity ");
    rvec.x = 1.0f; rvec.y = 0.0f; rvec.z = 0.0f;
    uvec.x = 0.0f; uvec.y = 1.0f; uvec.z = 0.0f;
    fvec.x = 0.0f; fvec.y = 0.0f; fvec.z = 1.0f;
}
void vector3::zero() { logf("zero "); x = y = z = 0.0f; }
void vector3::normalize()
{
    logf("normalize(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = __builtin_sqrt(x * (double)x + y * (double)y + z * (double)z);
    if (l > 0) {
        x = (float)(x / l);
        y = (float)(y / l);
        z = (float)(z / l);
    }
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
float vector2::len() const
{
    logf("v2len(%08x,%08x) ", fb(x), fb(y));
    return (float)__builtin_sqrt(x * (double)x + y * (double)y);
}
float distance(const vector3 *a, const vector3 *b)
{
    logf("distance(%08x,%08x) ", fb(a->x), fb(b->z));
    double dx = a->x - (double)b->x, dy = a->y - (double)b->y, dz = a->z - (double)b->z;
    return (float)__builtin_sqrt(dx * dx + dy * dy + dz * dz);
}
float distance_squared(const vector3 *a, const vector3 *b)
{
    logf("distance_sq(%08x,%08x) ", fb(a->x), fb(b->z));
    double dx = a->x - (double)b->x, dy = a->y - (double)b->y, dz = a->z - (double)b->z;
    return (float)(dx * dx + dy * dy + dz * dz);
}
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    logf("navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    return hsh(fb(pos->x), fb(pos->z) ^ salt) % 3 != 0;
}
bool pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    logf("nearest(%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->z), size, layer);
    pos->x += 0.25f;
    pos->z -= 0.125f;
    return true;
}
int pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b)
{
    logf("cells(%d,%d,%08x,%08x,%08x,%08x) ", layer, size, fb(a->x), fb(a->y), fb(b->x), fb(b->y));
    int n = (int)(hsh(fb(a->x) ^ fb(b->y), salt) % (NCELL + 1));
    for (int k = 0; k < n; k++)
        pf_grid_cell_results[k] = &cells[(k + salt) % NCELL];
    return n;
}
bool seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d, float *t, float *u)
{
    logf("seg2d(%08x,%08x,%08x,%08x) ", fb(a->x), fb(b->y), fb(c->x), fb(d->y));
    uint32_t h = hsh(fb(c->x) ^ fb(a->y), fb(d->y) ^ salt);
    if (h % 5 == 0)
        return false;
    *t = (float)(h & 0xfff) / 3000.0f - 0.1f;
    *u = (float)((h >> 12) & 0xfff) / 3500.0f - 0.05f;
    return true;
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
int rand_weighted_index(float *weights, int n)
{
    logf("weighted(%d:", n);
    uint32_t h = salt;
    for (int i = 0; i < n; i++) {
        logf("%08x,", fb(weights[i]));
        h = hsh(h, fb(weights[i]));
    }
    logf(") ");
    int k = (int)(h % (unsigned)(n + 1));
    return k == n ? -1 : k;
}
int rand_int_range(int lo, int hi) { logf("rand_int_range(%d,%d) ", lo, hi); return lo + (int)(hsh(lo, salt) % (unsigned)(hi - lo + 1)); }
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
    int group = !strncmp(name, "$balc01_0", 9) ? 0 : !strncmp(name, "$temple_0", 9) ? 1 : !strncmp(name, "$balc02_0", 9) ? 2 : -1;
    int k = name[9] - '1';
    logf("navpoint_find(%s) ", name);
    if (group < 0 || k < 0 || k > 2 || name[10] != 0 || hsh(group * 3 + k, salt) % 6 == 0)
        return NULL;
    return nav(group * 3 + k);
}
int bm_load(const char *name, int path_id, int unk) { logf("bm_load(%s,%d,%d) ", name, path_id, unk); return 7; }
void bm_release(int bm) { logf("bm_release(%d) ", bm); }
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    logf("fx_attach(%s,%d,%d,%d,%d,%d) ", effect, handle, tag, source, a, b);
    return 4;
}
int fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag)
{
    logf("fx_add(%s,%08x,%08x,%08x,%08x,%08x,%d) ", effect, fb(pos->x), fb(pos->z), fb(orient->fvec.x), fb(orient->fvec.z),
         fb(orient->uvec.y), flag);
    return 5;
}
bool fx_is_finished(int fx, float *progress) { logf("fx_finished(%d,%d) ", fx, progress != NULL); return hsh(fx, salt) & 1; }
int titus_rock_erupt_fx(int handle) { logf("rock_fx(%d) ", handle); return hsh(handle, salt ^ 21) % 3 == 0 ? -1 : 9; }
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit)
{
    logf("raycast(%08x,%08x,%08x,%08x,%08x,%08x,%08x,%d,%u,%u,%08x) ", fb(ray->start.x), fb(ray->start.y), fb(ray->start.z),
         fb(ray->dir.x), fb(ray->dir.y), fb(ray->dir.z), fb(ray->_unk18), ray->flags, ray->require_flags, ray->exclude_flags,
         fb(ray->min_radius));
    uint32_t h = hsh(fb(ray->dir.x), salt ^ 0x77);
    memset(hit, 0, sizeof *hit);
    hit->num_hits = h % 3 == 0;
    hit->t = (float)(h >> 8 & 0xfff) / 4096.0f;
}
void mp_send_swi_boss(Character *boss, int mode, int submode) { logf("swi(%d,%d,%d) ", char_index(boss), mode, submode); }
void mp_send_obj_update(Character *c, int a) { logf("obj_upd(%d,%d) ", char_index(c), a); }
void spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    logf("cast_exec(%d,%d,%d,%d,%d,%d,%d,%d) ", char_index(caster), spell, target, pos != NULL, layer, a, source_type, b);
}
void camera::set_target(Character *c) { logf("camera(%d) ", char_index(c)); }
move_info *charinfo_find_move(char_info *info, int category, int id, bool loaded_only)
{
    int i = (int)(((info_slot *)info) - infos);
    logf("ci_find_move(%d,%d,%d,%d) ", i, category, id, loaded_only);
    uint32_t h = hsh(i * 17 + id, salt);
    if (id == 0x8c && h % 4 == 0)
        return NULL;
    return &ci_moves[h % 3];
}
mp_player *mp_local_player;

// The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust; here
// they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-late_bosses-difftest.mjs renames
// the glue object's other functions, so these win; the glue still provides the Rust's shims rs_late_bosses_cb_*).
static ai_state_lb_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_lb_cpp *>(s); }
void cmd_urath_combat() { cpp_cmd_urath_combat(); }
bool evil_urath_leap_check_path(Character *b, int l, float *d) { return cpp_evil_urath_leap_check_path(b, l, d); }
void evil_urath_pick_teleport_point() { cpp_evil_urath_pick_teleport_point(); }
void ai_state::evil_urath_cast_spell(int s, Character *t) { cpp_ai(this)->cpp_evil_urath_cast_spell(s, t); }
void evil_urath_filter_target(Character *b, boss_target *t) { cpp_evil_urath_filter_target(b, t); }
int boss_target_list_find_b(boss_target *l, int n, int h) { return cpp_boss_target_list_find_b(l, n, h); }
void evil_urath_load_hook() { cpp_evil_urath_load_hook(); }
void evil_urath_unload() { cpp_evil_urath_unload(); }
void ai_state::evil_urath_boss_load() { cpp_ai(this)->cpp_evil_urath_boss_load(); }
void evil_urath_find_teleports() { cpp_evil_urath_find_teleports(); }
void ai_state::evil_urath_hold_height() { cpp_ai(this)->cpp_evil_urath_hold_height(); }
void ai_state::evil_urath_ai_idle() { cpp_ai(this)->cpp_evil_urath_ai_idle(); }
void ai_state::evil_urath_ai_frame() { cpp_ai(this)->cpp_evil_urath_ai_frame(); }
void ai_state::evil_urath_check_stage() { cpp_ai(this)->cpp_evil_urath_check_stage(); }
void ai_state::evil_urath_ai_leap_start() { cpp_ai(this)->cpp_evil_urath_ai_leap_start(); }
void ai_state::evil_urath_ai_leap_rise() { cpp_ai(this)->cpp_evil_urath_ai_leap_rise(); }
void ai_state::evil_urath_ai_leap_travel() { cpp_ai(this)->cpp_evil_urath_ai_leap_travel(); }
void ai_state::evil_urath_ai_leap_land() { cpp_ai(this)->cpp_evil_urath_ai_leap_land(); }
int ai_state::evil_urath_ai_select_action() { return cpp_ai(this)->cpp_evil_urath_ai_select_action(); }
void evil_urath_set_attack_timer(int a, int b) { cpp_evil_urath_set_attack_timer(a, b); }
void cmd_stage() { cpp_cmd_stage(); }
void ai_state::luminar_boss_load() { cpp_ai(this)->cpp_luminar_boss_load(); }
void luminar_free_bitmap() { cpp_luminar_free_bitmap(); }
void luminar_frame_hook(Character *c) { cpp_luminar_frame_hook(c); }
void ai_state::luminar_ai_select_action(Character *t) { cpp_ai(this)->cpp_luminar_ai_select_action(t); }
void ai_state::luminar_ai_idle() { cpp_ai(this)->cpp_luminar_ai_idle(); }
void ai_state::luminar_ai_frame() { cpp_ai(this)->cpp_luminar_ai_frame(); }
int ai_state::luminar_choose_melee_move(Character *t) { return cpp_ai(this)->cpp_luminar_choose_melee_move(t); }
bool ai_state::luminar_ai_melee(Character *t) { return cpp_ai(this)->cpp_luminar_ai_melee(t); }
bool ai_state::luminar_try_start_grab(Character *t) { return cpp_ai(this)->cpp_luminar_try_start_grab(t); }
bool ai_state::luminar_ai_grab_approach(Character *t) { return cpp_ai(this)->cpp_luminar_ai_grab_approach(t); }
void ai_state::luminar_ai_grab(Character *t) { cpp_ai(this)->cpp_luminar_ai_grab(t); }
void ai_state::luminar_start_release() { cpp_ai(this)->cpp_luminar_start_release(); }
void ai_state::luminar_ai_release() { cpp_ai(this)->cpp_luminar_ai_release(); }
bool ai_state::luminar_teleport_out() { return cpp_ai(this)->cpp_luminar_teleport_out(); }
void ai_state::luminar_teleport_in() { cpp_ai(this)->cpp_luminar_teleport_in(); }
void ai_state::luminar_ai_beam_move_end() { cpp_ai(this)->cpp_luminar_ai_beam_move_end(); }
bool ai_state::luminar_beam_start(Character *t) { return cpp_ai(this)->cpp_luminar_beam_start(t); }
void ai_state::luminar_beam_hit(Character *t) { cpp_ai(this)->cpp_luminar_beam_hit(t); }
bool luminar_hold_attack(Character *b, Character *t) { return cpp_luminar_hold_attack(b, t); }
bool luminar_can_switch_target() { return cpp_luminar_can_switch_target(); }
void luminar_delay_next_attack(Character *c) { cpp_luminar_delay_next_attack(c); }
void ai_state::predict_owner_position(vector3 *o, float s) { cpp_ai(this)->cpp_predict_owner_position(o, s); }
void cmd_titus_stage() { cpp_cmd_titus_stage(); }
void cmd_titus_combat() { cpp_cmd_titus_combat(); }
void titus_filter_target(boss_target *t) { cpp_titus_filter_target(t); }
bool titus_target_list_any_within(boss_target *l, int n, float r) { return cpp_titus_target_list_any_within(l, n, r); }
void titus_update_turn_lock(Character *c) { cpp_titus_update_turn_lock(c); }
void titus_reset_attack_timers(Character *c) { cpp_titus_reset_attack_timers(c); }
void titus_reset_stage_timers(Character *c) { cpp_titus_reset_stage_timers(c); }
void titus_stage1_reset(Character *c) { cpp_titus_stage1_reset(c); }
void titus_unload() { cpp_titus_unload(); }
void ai_state::titus_boss_load() { cpp_ai(this)->cpp_titus_boss_load(); }
void titus_init_move_tables() { cpp_titus_init_move_tables(); }
void ai_state::titus_check_stage() { cpp_ai(this)->cpp_titus_check_stage(); }
void titus_end_attack(Character *c) { cpp_titus_end_attack(c); }
void ai_state::titus_ai_frame() { cpp_ai(this)->cpp_titus_ai_frame(); }
int ai_state::titus_ai_select_action() { return cpp_ai(this)->cpp_titus_ai_select_action(); }
void titus_set_attack_timer(int a, int b) { cpp_titus_set_attack_timer(a, b); }
void titus_update_offense_points(Character *c) { cpp_titus_update_offense_points(c); }
void ai_state::titus_ai_idle() { cpp_ai(this)->cpp_titus_ai_idle(); }
float titus_get_attack_reach(Character *c) { return cpp_titus_get_attack_reach(c); }
void titus_knock_down_party(Character *b, Character *t) { cpp_titus_knock_down_party(b, t); }
int titus_get_attack_kind(Character *c) { return cpp_titus_get_attack_kind(c); }
bool titus_hold_attack(Character *b, Character *t) { return cpp_titus_hold_attack(b, t); }
bool titus_collect_area_hits(Character *c) { return cpp_titus_collect_area_hits(c); }
void titus_apply_area_hits(Character *c) { cpp_titus_apply_area_hits(c); }
void ai_state::titus_ai_rock_erupt() { cpp_ai(this)->cpp_titus_ai_rock_erupt(); }
void ai_state::titus_start_rock_erupt() { cpp_ai(this)->cpp_titus_start_rock_erupt(); }
void ai_state::titus_ai_wait_rock_erupt_fx() { cpp_ai(this)->cpp_titus_ai_wait_rock_erupt_fx(); }
bool titus_cast_special(Character *c, int a) { return cpp_titus_cast_special(c, a); }
void titus_rock_erupt_damage(const vector3 *p, int s) { cpp_titus_rock_erupt_damage(p, s); }

// ---- the state a case can change (byte ranges) ----
struct range { void *p; size_t n; const char *name; };
#define R(v) { (void *)&(v), sizeof(v), #v }
static range ranges[] = {
    R(chars), R(infos), R(instances),
    // Evil Urath
    R(evil_urath_248bd00), R(evil_urath_248bd04), R(evil_urath_leap_flags), R(evil_urath_combat_enabled),
    R(evil_urath_threat_table), R(evil_urath_unused_moves), R(evil_urath_current_move), R(evil_urath_pending_mode),
    R(evil_urath_target_handle), R(evil_urath_attack_timer), R(evil_urath_leap_target), R(evil_urath_teleports_a),
    R(evil_urath_teleports_b), R(evil_urath_teleports_c), R(evil_urath_248bf00), R(evil_urath_leap_rise_speed),
    R(evil_urath_leap_fall_speed), R(evil_urath_leap_height), R(evil_urath_leap_start_y), R(evil_urath_leap_peak_y),
    R(evil_urath_casting_spell), R(evil_urath_cast_anim), R(evil_urath_248bf24),
    // Luminar
    R(luminar_beam_bm), R(luminar_move_anim), R(luminar_248cdb4), R(luminar_stage), R(luminar_forced_stage),
    R(luminar_bite_tag_pos), R(luminar_pickup_tag_pos), R(luminar_melee_reach), R(luminar_pickup_reach),
    R(luminar_grabbed_handle), R(luminar_thrown_handle), R(luminar_release_timer), R(luminar_teleport_timer),
    R(luminar_beam_timer), R(luminar_throw_velocity), R(luminar_grab_release_health), R(luminar_throw_gravity),
    R(luminar_grab_cooldown), R(luminar_beam_hit_done), R(luminar_beam_fx_variant), R(luminar_teleport_dest),
    R(luminar_teleport_dir), R(luminar_retarget_timer), R(luminar_attack_timer),
    // Titus
    R(titus), R(titus_move_0), R(titus_move_1), R(titus_move_2), R(titus_move_10), R(titus_move_11), R(titus_move_12),
    R(titus_move_13), R(titus_move_20), R(titus_move_21), R(titus_move_22), R(titus_move_23),
    // the game's
    R(level_light_scale), R(levelrender_fx_char), R(levelrender_fx_char_tint_r), R(levelrender_fx_char_tint_g),
    R(levelrender_fx_char_tint_b), R(ai_move_flags), R(arg_type), R(command_argument_int), R(living_list.live_next),
};
enum { NRANGE = sizeof ranges / sizeof ranges[0] };
static size_t total_bytes()
{
    size_t t = 0;
    for (int k = 0; k < NRANGE; k++)
        t += ranges[k].n;
    return t;
}
struct snapshot { unsigned char *b; };
static void take(unsigned char *s)
{
    for (int k = 0; k < NRANGE; k++) {
        memcpy(s, ranges[k].p, ranges[k].n);
        s += ranges[k].n;
    }
}
static void put(const unsigned char *s)
{
    for (int k = 0; k < NRANGE; k++) {
        memcpy(ranges[k].p, s, ranges[k].n);
        s += ranges[k].n;
    }
}
// The first differing range and byte.
static bool same(const unsigned char *a, const unsigned char *b, const char **what, size_t *at)
{
    for (int k = 0; k < NRANGE; k++) {
        for (size_t i = 0; i < ranges[k].n; i++)
            if (a[i] != b[i]) {
                *what = ranges[k].name;
                *at = i;
                return false;
            }
        a += ranges[k].n;
        b += ranges[k].n;
    }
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
static int live_handle() { return ch(rnd_in(NCHAR))->handle; }
static vector3 rnd_v(float r) { vector3 v; v.x = rnd_f(-r, r); v.y = rnd_f(-r / 4, r / 4); v.z = rnd_f(-r, r); return v; }
static float rnd_threat() { return rnd_in(4) == 0 ? 0.0f : rnd_f(-400.0f, 300.0f); }
// A float a few units in the last place away from f (boundary values for the width mutants).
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
    static const int sp[] = { -1, -1, 0x3b, 0x4c, 5 };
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
static boss_attack *titus_ptr_of(int k)
{
    static const int sk[11][2] = { { 0, 0 }, { 0, 1 }, { 0, 2 }, { 1, 0 }, { 1, 1 }, { 1, 2 }, { 1, 3 }, { 2, 0 }, { 2, 1 }, { 2, 2 }, { 2, 3 } };
    return &titus_moves[sk[k][0]][sk[k][1]];
}
static boss_attack **const titus_ptrs[11] = { &titus_move_0, &titus_move_1, &titus_move_2, &titus_move_10, &titus_move_11,
                                               &titus_move_12, &titus_move_13, &titus_move_20, &titus_move_21, &titus_move_22,
                                               &titus_move_23 };
static const int submodes[] = { 0xf, 0x16, 0x17, -1, 0x23, 0x24, 0x25, 0x26, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x3c, 0x3d, 0x3e, 0xe, 0x2c };

static void random_world()
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    memset(players, 0, sizeof players);
    memset(groups, 0, sizeof groups);
    salt = rnd();
    reported_frametime = rnd_in(8) == 0 ? rnd_f(0.0f, 0.25f) : (rnd_in(2) ? 1.0f / 60.0f : 1.0f / 30.0f);
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->size = rnd_in(4);
        info->species = rnd_in(3) ? 0x51 : rnd_in(6);
        info->attack_radius = rnd_f(0, 8);
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i].bytes;
        c->instance->character = (ca_character *)fake_skeletons[i];
        c->instance->_unkb4 = (ubyte)rnd();
        c->handle = 100 + i * 3 + rnd_in(3);
        c->type = rnd_in(3) ? 7 : (rnd_in(2) ? 4 : 9);
        c->ai.owner = c;
        cur_moves[i].anim = rnd_in(30);
        cur_moves[i].id = rnd_in(3) ? 5 : rnd_in(8);
        c->cur_move = &cur_moves[i]; // NULL only for titus_update_turn_lock (main): the teleport reads it unchecked
        c->pos = rnd_v(30.0f);
        c->centre_offset = rnd_v(2.0f);
        c->orient.rvec = rnd_v(1.0f);
        c->orient.uvec = rnd_v(1.0f);
        c->orient.fvec = rnd_v(1.0f);
        c->flags = rnd() & (CF_HIDDEN | CF_COMBAT_READY | CF_DEAD | CF_ON_GROUND | 0x1000 | 0x100 | 0x20);
        c->obj_flags = rnd() & 6;
        c->ai.target = random_handle();
        c->ai.mode = rnd_in(4) ? 3 : rnd_in(12);
        c->ai.submode = rnd_in(5) ? submodes[rnd_in(sizeof submodes / sizeof submodes[0])] : rnd_in(64);
        c->ai.priority = rnd_in(100);
        c->ai.attack_range = rnd_f(0, 5);
        c->ai.travel_dest = rnd_v(30.0f);
        c->ai.path = rnd_in(3) ? (ai_path *)fake_paths[rnd_in(4)] : NULL;
        c->ai.disable_timer.value = rnd_timer();
        c->ai.group = rnd_in(4) ? &groups[rnd_in(NGROUPS)] : NULL;
        c->combat.state = rnd_in(3);
        c->combat.target = random_handle();
        c->combat.owner = c;
        c->hp = rnd_in(6) == 0 ? 0.0f : (rnd_in(8) == 0 ? -rnd_f(0, 50) : rnd_f(0, 900));
        c->ap = (short)rnd();
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(8);
        c->anim_ready = rnd_in(60);
        c->anim_ready_hurt = rnd_in(60);
    }
    for (int i = 0; i < NCHAR; i++)
        ch(i)->combat.opponent = &ch(rnd_in(NCHAR))->combat;
    // HP near the stage bands now and then (get_max_stat's mock answers from the handle and the salt, set above): the
    // band mutants (0.2, 0.3, 0.3333, 0.4, 0.6, 0.66, 0.6667, 0.8) need fractions near the thresholds
    for (int i = 0; i < NCHAR; i++) {
        int mx = (int)(hsh(ch(i)->handle, 0 ^ salt) % 900);
        if (mx >= 40 && rnd_in(3) == 0)
            ch(i)->hp = (float)mx * rnd_f(0.15f, 0.85f);
    }
    for (int g = 0; g < NGROUPS; g++) {
        groups[g].count = rnd_in(7);
        for (int k = 0; k < 6; k++)
            groups[g].members[k] = random_handle();
    }
    for (int k = 0; k < NNAV; k++) {
        navpoint *n = nav(k);
        n->heading = rnd_f(-3.2f, 3.2f);
        n->pos = rnd_v(50.0f);
        n->layer = rnd_in(3);
    }
    for (int k = 0; k < NEDGE * 2; k++) {
        verts[k].x = rnd_f(-50, 50);
        verts[k].y = rnd_f(-50, 50);
    }
    for (int k = 0; k < NEDGE; k++) {
        edges[k].a = &verts[2 * k];
        edges[k].b = &verts[2 * k + 1];
    }
    for (int c = 0; c < NCELL; c++) {
        cells[c].num_walls = (ushort)rnd_in(NEDGE + 1);
        for (int k = 0; k < NEDGE; k++)
            cell_walls[c][k] = &edges[rnd_in(NEDGE)];
        cells[c].walls = cell_walls[c];
    }
    for (int k = 0; k < 4; k++) {
        fake_moves[k].anim = rnd_in(40);
        fake_moves[k].id = k;
    }
    for (int k = 0; k < 3; k++)
        ci_moves[k].anim = rnd_in(5) ? rnd_in(60) : -1;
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
    for (int k = 0; k < MAX_SPELLS; k++)
        spells[k].variation = rnd_in(200);
    game_flags = rnd() & 0x2b;
    // multiplayer: a host or a client now and then (no scenario reaches these branches)
    int mp = rnd_in(4);
    mp_local_player = mp == 0 ? NULL : &fake_mp;
    fake_mp.flags = mp == 1 ? 1 : 0;
    ai_move_flags = rnd() & 0xff;
    level_light_scale = rnd_f(0, 1);
    levelrender_fx_char = NULL;
    levelrender_fx_char_tint_r = levelrender_fx_char_tint_g = levelrender_fx_char_tint_b = 0.5f;
    arg_type = rnd();
    command_argument_int = rnd();
    next_arg_type = rnd_in(3) ? ARG_INT : (rnd_in(2) ? 0 : ARG_INT | 2);
    next_arg_int = rnd_in(8) - 2;

    // Evil Urath
    evil_urath_248bd00 = rnd();
    evil_urath_248bd04 = rnd();
    static const unsigned lf[] = { 1, 2, 4, 8, 9, 6, 0, 0xf };
    evil_urath_leap_flags = lf[rnd_in(8)];
    evil_urath_combat_enabled = rnd_in(4) ? (rnd() & 1) : 2;
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        evil_urath_threat_table[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            evil_urath_threat_table[k].threat[j] = rnd_threat();
        evil_urath_threat_table[k].timer.value = rnd_timer();
        if (rnd_in(3) == 0)
            evil_urath_threat_table[k].threat[2] = nudge(evil_urath_threat_table[k].threat[3] * 0.25f);
    }
    evil_urath_current_move = rnd_in(2) ? NULL : &titus_moves[0][0];
    evil_urath_pending_mode = rnd_in(2) ? 0x23 : rnd_in(64) - 1;
    evil_urath_target_handle = random_handle();
    evil_urath_attack_timer.value = rnd_timer();
    evil_urath_leap_target = rnd_in(8) ? nav(rnd_in(NNAV)) : NULL;
    for (int k = 0; k < 3; k++) {
        evil_urath_teleports_a[k] = rnd_in(6) ? nav(rnd_in(NNAV)) : NULL;
        evil_urath_teleports_b[k] = rnd_in(6) ? nav(rnd_in(NNAV)) : NULL;
        evil_urath_teleports_c[k] = rnd_in(6) ? nav(rnd_in(NNAV)) : NULL;
    }
    evil_urath_leap_rise_speed = rnd_f(0, 3);
    evil_urath_leap_fall_speed = rnd_f(0, 3);
    // now and then a height of the size of one frame's fall (the width mutant of the fall product needs it)
    evil_urath_leap_height = rnd_in(4) ? rnd_f(-10, 20) : rnd_f(-0.05f, 0.05f);
    evil_urath_leap_start_y = rnd_f(-10, 10);
    evil_urath_leap_peak_y = rnd_f(-5, 30);
    evil_urath_casting_spell = rnd_in(3) ? -1 : 0x55 + rnd_in(7);
    evil_urath_cast_anim = rnd_in(8) - 1;
    // Luminar
    luminar_beam_bm = rnd_in(3) ? -1 : rnd_in(50);
    luminar_move_anim = rnd_in(8);
    luminar_stage = 1 + rnd_in(3);
    luminar_forced_stage = rnd_in(3) ? 0 : rnd_in(5);
    luminar_bite_tag_pos = rnd_v(2.0f);
    luminar_pickup_tag_pos = rnd_v(2.0f);
    luminar_melee_reach = rnd_f(0, 6);
    luminar_pickup_reach = rnd_f(0, 4);
    luminar_grabbed_handle = rnd_in(3) ? -1 : live_handle();
    luminar_thrown_handle = rnd_in(3) ? -1 : live_handle();
    luminar_release_timer.value = rnd_timer();
    luminar_teleport_timer.value = rnd_timer();
    luminar_beam_timer.value = rnd_timer();
    luminar_throw_velocity = rnd_v(10.0f);
    luminar_grab_release_health = rnd_in(2) ? rnd_f(-100, 900) : -200.0f;
    luminar_throw_gravity = rnd_f(0, 20);
    luminar_grab_cooldown = rnd_in(3) ? rnd_f(-1, 31) : rnd_f(-0.5f, 1.5f);
    luminar_beam_hit_done = rnd() & 1;
    luminar_beam_fx_variant = rnd() & 1;
    luminar_teleport_dest = rnd_v(30.0f);
    luminar_teleport_dir = rnd_v(1.0f);
    luminar_retarget_timer.value = rnd_timer();
    luminar_attack_timer.value = rnd_timer();
    // Titus
    unsigned char *tb = (unsigned char *)&titus;
    for (size_t k = 0; k < sizeof titus; k++)
        tb[k] = (unsigned char)rnd();
    titus_stage = rnd_in(10) == 0 ? (rnd_in(2) ? 0 : 4) : 1 + rnd_in(3);
    titus_forced_stage = rnd_in(3) ? 0 : rnd_in(6);
    titus_flags = rnd() & 3;
    titus_combat_enabled = rnd_in(4) ? (rnd() & 1) : 2;
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        titus_threat_table[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            titus_threat_table[k].threat[j] = rnd_threat();
    }
    titus_offense_point_count = rnd_in(11);
    for (int k = 0; k < 10; k++)
        titus_offense_points[k].tag = rnd_in(40);
    for (int s = 0; s < 3; s++)
        random_attacks(titus_moves[s], BOSS_MAX_OFFENSE_POINTS);
    for (int k = 0; k < 11; k++)
        *titus_ptrs[k] = titus_ptr_of(k);
    if (rnd_in(8) == 0)
        *titus_ptrs[rnd_in(11)] = &titus_moves[rnd_in(3)][rnd_in(10)];
    int m = rnd_in(14);
    titus_current_move = m < 11 ? *titus_ptrs[m] : m == 11 ? NULL : &titus_moves[rnd_in(3)][rnd_in(10)];
    titus_action_timer.value = rnd_timer();
    titus_turn_lock = rnd_in(4) ? (rnd() & 1) : 2;
    titus_target_handle = random_handle();
    titus_attack_timer.value = rnd_timer();
    titus_move10_timer.value = rnd_timer();
    titus_move13_timer.value = rnd_timer();
    titus_stage_timer_a.value = rnd_timer();
    titus_stage_timer_b.value = rnd_timer();
    titus_pending_mode = rnd_in(2) ? 0x3c : rnd_in(64);
    titus_area_hit_count = rnd_in(6);
    for (int k = 0; k < 5; k++)
        titus_area_hits[k] = random_handle();
    titus_rock_erupt_move = rnd_in(4) ? &fake_moves[rnd_in(4)] : NULL;
    titus_rock_erupt_fx_handle = rnd_in(20);
    // boss_target_list_build's answer and the other per-case answers
    case_list_n = rnd_in(6) == 0 ? 0 : 1 + rnd_in(5);
    for (int k = 0; k < case_list_n; k++) {
        case_list[k].character = ch(rnd_in(NCHAR));
        case_list[k].dist = rnd_in(4) ? rnd_f(0, 20) : 15.0f;
        case_list[k].score = 0.0f;
        case_list[k].flags = rnd() & 0x7f;
    }
    case_busy = rnd_in(4) == 0;
    int e = rnd_in(10);
    case_elapsed = e == 0 ? rnd_f(0, 73) : e == 1 ? 73.0f + (float)rnd_in(40) : e == 2 ? (float)NAN : rnd_f(73, 110);
}

static const char *const fn_names[] = {
    "cmd_urath_combat", "evil_urath_leap_check_path", "evil_urath_pick_teleport_point", "evil_urath_cast_spell",
    "evil_urath_filter_target", "boss_target_list_find_b", "evil_urath_load_hook", "evil_urath_unload",
    "evil_urath_boss_load", "evil_urath_find_teleports", "evil_urath_hold_height", "evil_urath_ai_idle",
    "evil_urath_ai_frame", "evil_urath_check_stage", "evil_urath_ai_leap_start", "evil_urath_ai_leap_rise",
    "evil_urath_ai_leap_travel", "evil_urath_ai_leap_land", "evil_urath_ai_select_action", "evil_urath_set_attack_timer",
    "cmd_stage", "luminar_boss_load", "luminar_free_bitmap", "luminar_frame_hook", "luminar_ai_select_action",
    "luminar_ai_idle", "luminar_ai_frame", "luminar_choose_melee_move", "luminar_ai_melee", "luminar_try_start_grab",
    "luminar_ai_grab_approach", "luminar_ai_grab", "luminar_start_release", "luminar_ai_release", "luminar_teleport_out",
    "luminar_teleport_in", "luminar_ai_beam_move_end", "luminar_beam_start", "luminar_beam_hit", "luminar_hold_attack",
    "luminar_can_switch_target", "luminar_delay_next_attack", "predict_owner_position",
    "cmd_titus_stage", "cmd_titus_combat", "titus_filter_target", "titus_target_list_any_within",
    "titus_update_turn_lock", "titus_reset_attack_timers", "titus_reset_stage_timers", "titus_stage1_reset",
    "titus_unload", "titus_boss_load", "titus_init_move_tables", "titus_check_stage", "titus_end_attack",
    "titus_ai_frame", "titus_ai_select_action", "titus_set_attack_timer", "titus_update_offense_points",
    "titus_ai_idle", "titus_get_attack_reach", "titus_knock_down_party", "titus_get_attack_kind", "titus_hold_attack",
    "titus_collect_area_hits", "titus_apply_area_hits", "titus_ai_rock_erupt", "titus_start_rock_erupt",
    "titus_ai_wait_rock_erupt_fx", "titus_cast_special", "titus_rock_erupt_damage",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };
static_assert(NFN == RS_LB_FUNCTIONS, "difftest: one entry per function");

struct args {
    Character *c, *t;
    boss_target bt;
    boss_target list[5];
    int count, lo, hi, spell, layer, handle, anim, source;
    float dist, seconds, range;
    vector3 out, pos;
};

static long long fbits(float f) { return (long long)fb(f); }

static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    ai_state_lb_cpp *k = cpp_ai(s);
    switch (f) {
    case 0: rust ? rs_late_bosses_cmd_urath_combat() : cpp_cmd_urath_combat(); return 0;
    case 1: return rust ? rs_late_bosses_evil_urath_leap_check_path(a->c, a->layer, &a->dist) : cpp_evil_urath_leap_check_path(a->c, a->layer, &a->dist);
    case 2: rust ? rs_late_bosses_evil_urath_pick_teleport_point() : cpp_evil_urath_pick_teleport_point(); return 0;
    case 3: rust ? rs_late_bosses_evil_urath_cast_spell(s, a->spell, a->t) : k->cpp_evil_urath_cast_spell(a->spell, a->t); return 0;
    case 4: rust ? rs_late_bosses_evil_urath_filter_target(a->c, &a->bt) : cpp_evil_urath_filter_target(a->c, &a->bt); return 0;
    case 5: return rust ? rs_late_bosses_boss_target_list_find_b(a->list, a->count, a->handle) : cpp_boss_target_list_find_b(a->list, a->count, a->handle);
    case 6: rust ? rs_late_bosses_evil_urath_load_hook() : cpp_evil_urath_load_hook(); return 0;
    case 7: rust ? rs_late_bosses_evil_urath_unload() : cpp_evil_urath_unload(); return 0;
    case 8: rust ? rs_late_bosses_evil_urath_boss_load(s) : k->cpp_evil_urath_boss_load(); return 0;
    case 9: rust ? rs_late_bosses_evil_urath_find_teleports() : cpp_evil_urath_find_teleports(); return 0;
    case 10: rust ? rs_late_bosses_evil_urath_hold_height(s) : k->cpp_evil_urath_hold_height(); return 0;
    case 11: rust ? rs_late_bosses_evil_urath_ai_idle(s) : k->cpp_evil_urath_ai_idle(); return 0;
    case 12: rust ? rs_late_bosses_evil_urath_ai_frame(s) : k->cpp_evil_urath_ai_frame(); return 0;
    case 13: rust ? rs_late_bosses_evil_urath_check_stage(s) : k->cpp_evil_urath_check_stage(); return 0;
    case 14: rust ? rs_late_bosses_evil_urath_ai_leap_start(s) : k->cpp_evil_urath_ai_leap_start(); return 0;
    case 15: rust ? rs_late_bosses_evil_urath_ai_leap_rise(s) : k->cpp_evil_urath_ai_leap_rise(); return 0;
    case 16: rust ? rs_late_bosses_evil_urath_ai_leap_travel(s) : k->cpp_evil_urath_ai_leap_travel(); return 0;
    case 17: rust ? rs_late_bosses_evil_urath_ai_leap_land(s) : k->cpp_evil_urath_ai_leap_land(); return 0;
    case 18: return rust ? rs_late_bosses_evil_urath_ai_select_action(s) : k->cpp_evil_urath_ai_select_action();
    case 19: rust ? rs_late_bosses_evil_urath_set_attack_timer(a->lo, a->hi) : cpp_evil_urath_set_attack_timer(a->lo, a->hi); return 0;
    case 20: rust ? rs_late_bosses_cmd_stage() : cpp_cmd_stage(); return 0;
    case 21: rust ? rs_late_bosses_luminar_boss_load(s) : k->cpp_luminar_boss_load(); return 0;
    case 22: rust ? rs_late_bosses_luminar_free_bitmap() : cpp_luminar_free_bitmap(); return 0;
    case 23: rust ? rs_late_bosses_luminar_frame_hook(a->c) : cpp_luminar_frame_hook(a->c); return 0;
    case 24: rust ? rs_late_bosses_luminar_ai_select_action(s, a->t) : k->cpp_luminar_ai_select_action(a->t); return 0;
    case 25: rust ? rs_late_bosses_luminar_ai_idle(s) : k->cpp_luminar_ai_idle(); return 0;
    case 26: rust ? rs_late_bosses_luminar_ai_frame(s) : k->cpp_luminar_ai_frame(); return 0;
    case 27: return rust ? rs_late_bosses_luminar_choose_melee_move(s, a->t) : k->cpp_luminar_choose_melee_move(a->t);
    case 28: return rust ? rs_late_bosses_luminar_ai_melee(s, a->t) : k->cpp_luminar_ai_melee(a->t);
    case 29: return rust ? rs_late_bosses_luminar_try_start_grab(s, a->t) : k->cpp_luminar_try_start_grab(a->t);
    case 30: return rust ? rs_late_bosses_luminar_ai_grab_approach(s, a->t) : k->cpp_luminar_ai_grab_approach(a->t);
    case 31: rust ? rs_late_bosses_luminar_ai_grab(s, a->t) : k->cpp_luminar_ai_grab(a->t); return 0;
    case 32: rust ? rs_late_bosses_luminar_start_release(s) : k->cpp_luminar_start_release(); return 0;
    case 33: rust ? rs_late_bosses_luminar_ai_release(s) : k->cpp_luminar_ai_release(); return 0;
    case 34: return rust ? rs_late_bosses_luminar_teleport_out(s) : k->cpp_luminar_teleport_out();
    case 35: rust ? rs_late_bosses_luminar_teleport_in(s) : k->cpp_luminar_teleport_in(); return 0;
    case 36: rust ? rs_late_bosses_luminar_ai_beam_move_end(s) : k->cpp_luminar_ai_beam_move_end(); return 0;
    case 37: return rust ? rs_late_bosses_luminar_beam_start(s, a->t) : k->cpp_luminar_beam_start(a->t);
    case 38: rust ? rs_late_bosses_luminar_beam_hit(s, a->t) : k->cpp_luminar_beam_hit(a->t); return 0;
    case 39: return rust ? rs_late_bosses_luminar_hold_attack(a->c, a->t) : cpp_luminar_hold_attack(a->c, a->t);
    case 40: return rust ? rs_late_bosses_luminar_can_switch_target() : cpp_luminar_can_switch_target();
    case 41: rust ? rs_late_bosses_luminar_delay_next_attack(a->c) : cpp_luminar_delay_next_attack(a->c); return 0;
    case 42: rust ? rs_late_bosses_predict_owner_position(s, &a->out, a->seconds) : k->cpp_predict_owner_position(&a->out, a->seconds); return 0;
    case 43: rust ? rs_late_bosses_cmd_titus_stage() : cpp_cmd_titus_stage(); return 0;
    case 44: rust ? rs_late_bosses_cmd_titus_combat() : cpp_cmd_titus_combat(); return 0;
    case 45: rust ? rs_late_bosses_titus_filter_target(&a->bt) : cpp_titus_filter_target(&a->bt); return 0;
    case 46: return rust ? rs_late_bosses_titus_target_list_any_within(a->list, a->count, a->range) : cpp_titus_target_list_any_within(a->list, a->count, a->range);
    case 47: rust ? rs_late_bosses_titus_update_turn_lock(a->c) : cpp_titus_update_turn_lock(a->c); return 0;
    case 48: rust ? rs_late_bosses_titus_reset_attack_timers(a->c) : cpp_titus_reset_attack_timers(a->c); return 0;
    case 49: rust ? rs_late_bosses_titus_reset_stage_timers(a->c) : cpp_titus_reset_stage_timers(a->c); return 0;
    case 50: rust ? rs_late_bosses_titus_stage1_reset(a->c) : cpp_titus_stage1_reset(a->c); return 0;
    case 51: rust ? rs_late_bosses_titus_unload() : cpp_titus_unload(); return 0;
    case 52: rust ? rs_late_bosses_titus_boss_load(s) : k->cpp_titus_boss_load(); return 0;
    case 53: rust ? rs_late_bosses_titus_init_move_tables() : cpp_titus_init_move_tables(); return 0;
    case 54: rust ? rs_late_bosses_titus_check_stage(s) : k->cpp_titus_check_stage(); return 0;
    case 55: rust ? rs_late_bosses_titus_end_attack(a->c) : cpp_titus_end_attack(a->c); return 0;
    case 56: rust ? rs_late_bosses_titus_ai_frame(s) : k->cpp_titus_ai_frame(); return 0;
    case 57: return rust ? rs_late_bosses_titus_ai_select_action(s) : k->cpp_titus_ai_select_action();
    case 58: rust ? rs_late_bosses_titus_set_attack_timer(a->lo, a->hi) : cpp_titus_set_attack_timer(a->lo, a->hi); return 0;
    case 59: rust ? rs_late_bosses_titus_update_offense_points(a->c) : cpp_titus_update_offense_points(a->c); return 0;
    case 60: rust ? rs_late_bosses_titus_ai_idle(s) : k->cpp_titus_ai_idle(); return 0;
    case 61: return fbits(rust ? rs_late_bosses_titus_get_attack_reach(a->c) : cpp_titus_get_attack_reach(a->c));
    case 62: rust ? rs_late_bosses_titus_knock_down_party(a->c, a->t) : cpp_titus_knock_down_party(a->c, a->t); return 0;
    case 63: return rust ? rs_late_bosses_titus_get_attack_kind(a->c) : cpp_titus_get_attack_kind(a->c);
    case 64: return rust ? rs_late_bosses_titus_hold_attack(a->c, a->t) : cpp_titus_hold_attack(a->c, a->t);
    case 65: return rust ? rs_late_bosses_titus_collect_area_hits(a->c) : cpp_titus_collect_area_hits(a->c);
    case 66: rust ? rs_late_bosses_titus_apply_area_hits(a->c) : cpp_titus_apply_area_hits(a->c); return 0;
    case 67: rust ? rs_late_bosses_titus_ai_rock_erupt(s) : k->cpp_titus_ai_rock_erupt(); return 0;
    case 68: rust ? rs_late_bosses_titus_start_rock_erupt(s) : k->cpp_titus_start_rock_erupt(); return 0;
    case 69: rust ? rs_late_bosses_titus_ai_wait_rock_erupt_fx(s) : k->cpp_titus_ai_wait_rock_erupt_fx(); return 0;
    case 70: return rust ? rs_late_bosses_titus_cast_special(a->c, a->anim) : cpp_titus_cast_special(a->c, a->anim);
    case 71: rust ? rs_late_bosses_titus_rock_erupt_damage(&a->pos, a->source) : cpp_titus_rock_erupt_damage(&a->pos, a->source); return 0;
    }
    return 0;
}

// Proof of reach: a histogram of each function's return values (the first 8 distinct values).
struct hist { long long v[8]; long n[8]; int k; };
static hist hists[NFN];
static void hist_add(int f, long long v)
{
    hist *h = &hists[f];
    for (int i = 0; i < h->k; i++)
        if (h->v[i] == v) {
            h->n[i]++;
            return;
        }
    if (h->k < 8) {
        h->v[h->k] = v;
        h->n[h->k++] = 1;
    }
}

static unsigned char *start, *after_cpp, *after_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    bool trace = argc > 3 && !strcmp(argv[3], "trace");
    bool show_hist = argc > 3 && !strcmp(argv[3], "hist");
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    size_t tb = total_bytes();
    start = (unsigned char *)malloc(tb);
    after_cpp = (unsigned char *)malloc(tb);
    after_rs = (unsigned char *)malloc(tb);
    long runs[NFN] = { 0 }, diffs[NFN] = { 0 }, total = 0;
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = rnd_in(NFN);
        args a0;
        memset(&a0, 0, sizeof a0);
        a0.c = ch(rnd_in(NCHAR));
        a0.t = rnd_in(6) ? ch(rnd_in(NCHAR)) : NULL;
        a0.bt.character = ch(rnd_in(NCHAR));
        a0.bt.dist = rnd_in(4) ? rnd_f(0, 20) : 10.0f;
        a0.bt.score = rnd_f(0, 1);
        a0.bt.flags = rnd() & 0x7f;
        a0.count = rnd_in(6);
        for (int k = 0; k < 5; k++) {
            a0.list[k].character = (f == 5 || rnd_in(4)) ? ch(rnd_in(NCHAR)) : NULL;
            a0.list[k].dist = rnd_f(0, 10);
            a0.list[k].flags = rnd();
        }
        a0.handle = random_handle();
        static const int ranges_ms[][2] = { { 5000, 15000 }, { 20000, 30000 }, { 0, 1 } };
        int r = rnd_in(5);
        a0.lo = r < 3 ? ranges_ms[r][0] : rnd_in(100000) - 50000;
        a0.hi = r < 3 ? ranges_ms[r][1] : rnd_in(2) ? rnd_in(100000) - 50000 : a0.lo + rnd_in(1 << 22);
        a0.spell = 0x55 + rnd_in(7);
        a0.layer = rnd_in(3);
        a0.anim = rnd_in(60) - 1;
        a0.source = rnd_in(200);
        a0.dist = rnd_f(0, 10);
        a0.seconds = rnd_in(4) ? rnd_f(0, 3) : 0.5f;
        a0.range = rnd_in(2) ? 5.0f : rnd_f(0, 10);
        a0.out = rnd_v(10.0f);
        a0.pos = rnd_v(30.0f);
        // The preconditions of the game (both languages read through NULL where the C++ does):
        // the boss AI functions run on the boss whose AI it is (owner = the character itself; set in random_world).
        if ((f >= 14 && f <= 17) || f == 1 || f == 12) // the leap reads the leap target (non-NULL in the game while leaping)
            if (!evil_urath_leap_target)
                evil_urath_leap_target = nav(rnd_in(NNAV));
        if (f == 12 || f == 18) { // the frame dispatches the leap sub-modes, which read the target
            if (!evil_urath_leap_target)
                evil_urath_leap_target = nav(rnd_in(NNAV));
        }
        if (f == 27 || f == 37 || f == 39 || f == 62 || f == 64) // these read the target without a test
            if (!a0.t)
                a0.t = ch(rnd_in(NCHAR));
        if (f == 70 && !titus_current_move) // titus_cast_special reads the current move without a test
            titus_current_move = titus_move_0;
        if (f == 71) { // titus_rock_erupt_damage reads through every handle (live party and group in the game)
            for (int g = 0; g < NGROUPS; g++)
                for (int k = 0; k < 6; k++)
                    groups[g].members[k] = live_handle();
            for (Player *p = party_list.next; p != &party_list; p = p->next)
                p->handle = live_handle();
        }
        if (f == 26 || f == 24 || f == 25) // the frame's beam start reads the target
            for (int i = 0; i < NCHAR; i++)
                if (ch(i)->ai.target == -1 || ch(i)->ai.target >= 900)
                    ch(i)->ai.target = rnd_in(2) ? ch(rnd_in(NCHAR))->handle : ch(i)->ai.target;
        if ((f == 27 || f == 28) && a0.t && a0.t != a0.c && rnd_in(3) == 0) {
            // the target at the bite tag now and then (luminar_choose_melee_move's 0.15 test)
            a0.t->pos.x = a0.c->pos.x + luminar_bite_tag_pos.x + rnd_f(-0.45f, 0.45f);
            a0.t->pos.z = a0.c->pos.z + luminar_bite_tag_pos.z + rnd_f(-0.45f, 0.45f);
        }
        if (f == 28 && a0.t && rnd_in(2) == 0) {
            // the edge distance just past the attack radius + 0.19 now and then (the mock answers from the handles)
            float edge = (float)(hsh(a0.c->handle, a0.t->handle ^ salt ^ 1) % 4000) / 400.0f;
            a0.c->info->attack_radius = edge - rnd_f(0.185f, 0.205f);
        }
        if ((f == 62 || f == 65 || f == 71) && rnd_in(2) == 0) {
            // the party around the boss (or the eruption) now and then: the 6 / 8 radius tests
            const vector3 &o = f == 71 ? a0.pos : a0.c->pos;
            for (int i = 0; i < NCHAR; i++)
                if (ch(i) != a0.c) {
                    ch(i)->pos.x = o.x + rnd_f(-8.5f, 8.5f);
                    ch(i)->pos.y = o.y + rnd_f(-2.0f, 2.0f);
                    ch(i)->pos.z = o.z + rnd_f(-8.5f, 8.5f);
                }
        }
        if (f == 16 && rnd_in(2) == 0) {
            // coming down past the start of the fall, low over a lower target (the fall product's width)
            evil_urath_leap_flags = 4;
            evil_urath_leap_peak_y = 1000.0f;
            evil_urath_leap_height = rnd_f(-0.05f, 0.05f);
            nav_slot *ns = (nav_slot *)evil_urath_leap_target;
            ((navpoint *)ns)->pos.y = rnd_f(-12.0f, -2.5f);
        }
        if (f == 62 && rnd_in(2) == 0) {
            // the party knock-down of moves 10 / 22 (spell 0x3b), every party handle live
            titus_current_move = rnd_in(2) ? titus_move_10 : titus_move_22;
            titus_current_move->spell = 0x3b;
            for (Player *p = party_list.next; p != &party_list; p = p->next)
                p->handle = live_handle();
        }
        if ((f == 56 || f == 57) && rnd_in(3) == 0) {
            // stage 2 with the move-10 follow-up pending (moves 11 / 12 / 13)
            titus_stage = 2;
            titus_flags |= 1;
            titus_current_move = NULL;
        }
        if (f == 47 && rnd_in(4) == 0) // titus_update_turn_lock tests the current move for NULL
            a0.c->cur_move = NULL;
        uint32_t rand_seed = rnd();
        take(start);
        if (trace) { // the case about to run (a crash names its case and function)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
            fflush(stderr);
        }

        args a;
        memcpy(&a, &a0, sizeof a); // memcpy: matrix-free here, but as the round-3 tests do
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_cpp = call(f, false, &a);
        take(after_cpp);
        args a_cpp;
        memcpy(&a_cpp, &a, sizeof a);
        memcpy(log_cpp, call_log, log_len + 1);

        put(start);
        memcpy(&a, &a0, sizeof a);
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_rs = call(f, true, &a);
        take(after_rs);

        runs[f]++;
        hist_add(f, r_cpp);
        const char *what = NULL;
        size_t at = 0;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(after_cpp, after_rs, &what, &at))
            ;
        else if (memcmp(&a_cpp, &a, sizeof a))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s", n, fn_names[f], what);
                if (!strcmp(what, "return value"))
                    printf(" (C++ %lld, Rust %lld)", r_cpp, r_rs);
                else if (strcmp(what, "out-parameter") && strcmp(what, "call log"))
                    printf(" +0x%zx", at);
                printf("\n");
                if (!strcmp(what, "call log")) {
                    size_t k = 0;
                    while (log_cpp[k] && log_cpp[k] == call_log[k])
                        k++;
                    size_t from = k > 120 ? k - 120 : 0;
                    printf("  C++:  ...%.300s\n  Rust: ...%.300s\n", log_cpp + from, call_log + from);
                }
            }
        }
        put(start);
    }
    printf("late_bosses difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++) {
        printf("  %-38s %7ld calls %7ld differences", fn_names[f], runs[f], diffs[f]);
        if (show_hist) {
            printf("  results:");
            for (int i = 0; i < hists[f].k; i++)
                printf(" %lld x%ld", hists[f].v[i], hists[f].n[i]);
        }
        printf("\n");
    }
    return total ? 1 : 0;
}
