// The differential test of the Rust port's tentacle module (2026-12-15, round 4: src/rust/notes/tentacle.md;
// tools/rust-tentacle-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 24 functions of the Tentacle Beast unit run on stand-ins, with the experimental grab's switch on, off and not
// yet read ([Experimental] TentacleGrab: exp_tentacle_state 1 / 0 / -1, the last answered by the exp_ini_int mock
// with a random switch, chance and trace switch). Each case builds a random world of eight fake characters (zeroed
// Character records with random types, positions, orientations, flags, HP, AI modes, targets, AI groups, layers and
// char_info / instance records, linked into living_list), up to four party members (party_list, char_infos indexes),
// four random tentacle records (characters, flags, victims, thrown victims, moves, timers, hits, the throw's
// velocity, the reach and the tag points), the four move pointers, the fight globals and the grab's statics, then
// calls one function on the C++ reference body (cpp_<name>, the unit compiled with RUST_TENTACLE) and, from the same
// start, on the Rust export (rs_tentacle_<name>). Compared: the return value, every byte of the characters, their
// char_info and instance records, the four records, the unit's globals, the grab's statics, ai_move_flags,
// party_leader, the list heads, and the ordered log of the calls into other C++ (the mocks below, each logging its
// arguments, floats as bits; exp_log's formatted text).
//
// The mocks answer from the world's state, from per-case data and from one deterministic generator (frand and
// SetRandomTimeout draw from it, reset to the same per-case seed before each side), so both sides get the same
// answers for the same call sequence. AI modes are real fields (set_mode / go_idle write them); GameTimer values are
// real (SetTimeout / invalidate write them, elapsed / valid answer from them). A few answers keep the original's
// unchecked reads defined (notes): the slot handles of a record and the party's handles resolve, and trigger 8
// does not fire for a record whose victim does not resolve while the grab is off. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/tentacle_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/effects/fx.h"
#include "engine/camera/camera.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#include "experimental/experimental.h"

// ---- a small generator for the worlds (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (float)(rnd() & 0xffffff) / 16777216.0f * (hi - lo); }
static uint32_t hsh(uint32_t a, uint32_t b) { uint32_t h = a * 2654435761u ^ (b + 0x9e3779b9u + (a << 6) + (a >> 2)); h ^= h >> 15; h *= 2246822519u; h ^= h >> 13; return h; }
static uint32_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint32_t salt; // per case: the mocks' hashed answers change from case to case
// A float a few units in the last place away from f (boundary values for the width mutants).
static float nudge(float f)
{
    uint32_t u;
    memcpy(&u, &f, 4);
    u += (uint32_t)(rnd_in(5) - 2);
    memcpy(&f, &u, 4);
    return f;
}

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
enum { NCHAR = 8, NPARTY = 4, NGROUPS = 2, NFAKE_MOVES = 6 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[256]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
static player_slot players[NPARTY];
struct alignas(16) move_slot { unsigned char bytes[sizeof(move_info)]; };
static move_slot fake_moves[NFAKE_MOVES]; // 0..3: the tentacle's moves (1, 2, 0x86, 0x87); 4, 5: other finds
static move_slot info_moves[4];           // charinfo_find_move's answers (their anim set per call)
static ai_group groups[NGROUPS];
struct alignas(16) nav_slot { unsigned char bytes[sizeof(navpoint)]; };
static nav_slot nav;
struct alignas(16) mp_slot { unsigned char bytes[sizeof(mp_player)]; };
static mp_slot mp_me;
char_info char_infos[256];
mp_player *mp_local_player;
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static Player *pl(int i) { return (Player *)players[i].bytes; }
static move_info *fmv(int k) { return (move_info *)fake_moves[k].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai || p == &ch(i)->combat)
            return i;
    if (p == &living_list)
        return 100;
    return p ? -2 : -1;
}
static int player_index(const void *p)
{
    for (int i = 0; i < NPARTY; i++)
        if (p == pl(i))
            return i;
    return p ? -2 : -1;
}
static int move_index(const void *p)
{
    for (int k = 0; k < NFAKE_MOVES; k++)
        if (p == fmv(k))
            return k;
    for (int k = 0; k < 4; k++)
        if (p == info_moves[k].bytes)
            return 10 + k;
    return p ? -2 : -1;
}
static int record_index(const void *p)
{
    const char *q = (const char *)p, *b = (const char *)tentacle_beast_tentacles;
    if (q >= b && q < b + sizeof tentacle_beast_tentacles)
        return (int)((q - b) / sizeof(tentacle_info));
    return p ? -2 : -1;
}
static int timer_index(const GameTimer *t)
{
    const char *p = (const char *)t, *b = (const char *)tentacle_beast_tentacles;
    if (p >= b && p < b + sizeof tentacle_beast_tentacles)
        return (int)(p - b);
    if (t == &tentacle_beast_grab_timer)
        return 0x1000;
    return -1;
}

// Per-case answers.
static int case_ini[3];          // TentacleGrab, TentacleGrabChance, TraceTentacle
static bool case_busy, case_stance, case_sneak;
// The grab's take at its reach boundary: trigger 7 fires, the move goes on, the edge distance is (float)(reach + 1).
static bool case_edge;

// ---- the mocks: every game function the unit (and the glue's shims for it) calls ----
Character *living_from_handle(int h)
{
    logf("lfh(%d) ", h);
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
float frand()
{
    float f = (float)grand() * (1.0f / 32768.0f);
    logf("frand=%08x ", fb(f));
    return f;
}
int exp_ini_int(const char *section, const char *key, int def)
{
    int k = !strcmp(key, "TentacleGrab") ? 0 : !strcmp(key, "TentacleGrabChance") ? 1 : !strcmp(key, "TraceTentacle") ? 2 : -1;
    int v = k < 0 ? def : case_ini[k];
    logf("ini(%s,%s,%d)=%d ", section, key, def, v);
    return v;
}
void exp_log(const char *fmt, ...)
{
    char line[600];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(line, sizeof line - 1, fmt, ap);
    va_end(ap);
    line[sizeof line - 1] = 0;
    logf("log[%s] ", line);
}
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
void GameTimer::SetRandomTimeout(int lo, int hi)
{
    int r = grand();
    logf("SetRandomTimeout(%d,%d,%d) ", timer_index(this), lo, hi);
    value = lo + r % (hi - lo + 1);
}
void GameTimer::invalidate() { logf("invalidate(%d) ", timer_index(this)); value = -1; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return value != -1 && ((unsigned)value >> 1) % 3 != 0; }
bool GameTimer::valid() { logf("valid(%d) ", timer_index(this)); return value != -1; }
bool living_combat::is_busy() { logf("is_busy(%d) ", char_index(this)); return case_busy; }
void living_combat::set_owner(Character *c) { logf("set_owner(%d,%d) ", char_index(this), char_index(c)); }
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
bool Character::move_playing(int anim, float *t)
{
    logf("move_playing(%d,%d,%p) ", char_index(this), anim, (void *)t);
    return hsh(handle * 5 + anim, salt) % 3 == 0;
}
move_info *Character::find_move(int category, int id)
{
    logf("find_move(%d,%d,%d) ", char_index(this), category, id);
    if (hsh(handle * 7 + category, id ^ salt) % 5 == 0)
        return NULL;
    return fmv(4 + (id & 1));
}
int Character::play_move(int move, float speed, bool keep, bool clear_actions, bool held)
{
    // the move arrives as the pointer's low 32 bits: logged as its fake_moves index
    int k = -1;
    for (int i = 0; i < NFAKE_MOVES; i++)
        if ((int)(intptr_t)fmv(i) == move)
            k = i;
    logf("play_move(%d,%d,%08x,%d,%d,%d) ", char_index(this), k, fb(speed), keep, clear_actions, held);
    return (int)(hsh(handle, move ^ salt) % 9) - 1;
}
bool Character::move_finished(int move)
{
    logf("move_finished(%d,%d) ", char_index(this), move);
    return !case_edge && hsh(handle, move ^ salt) % 3 == 0;
}
int Character::move_trigger_fired(int trigger, bool latch)
{
    logf("trigger(%d,%d,%d) ", char_index(this), trigger, latch);
    int r = (int)(hsh(handle * 3 + trigger, salt) % 4) - 1; // -1, 0, 1, 2
    if (r == 2 || (case_edge && trigger == 7))
        r = 1;
    // the original throws without testing the victim: with the grab off, trigger 8 fires only for a record whose
    // victim resolves (the game releases only a held victim)
    if (trigger == 8 && exp_tentacle_state != 1 && tentacle_beast_active_tentacle) {
        int v = tentacle_beast_active_tentacle->victim;
        bool found = false;
        for (int i = 0; i < NCHAR; i++)
            found |= ch(i)->handle == v;
        if (!found)
            r = 0;
    }
    return r;
}
move_info *Character::get_current_move()
{
    logf("get_current_move(%d) ", char_index(this));
    return hsh(handle, salt ^ 77) & 1 ? fmv(4) : NULL;
}
float Character::distance_between_edges(Character *other, bool a, int b)
{
    logf("dist_edges(%d,%d,%d,%d) ", char_index(this), char_index(other), a, b);
    uint32_t h = hsh(handle, other->handle ^ salt);
    for (int i = 0; case_edge && i < NUM_TENTACLES; i++)
        if (tentacle_beast_tentacles[i].character == this)
            return (float)((double)tentacle_beast_tentacles[i].reach + 1.0);
    // now and then the reach (+ 1) of this character's record, a few ulps off (the f64 compare of the grab's take)
    for (int i = 0; i < NUM_TENTACLES; i++)
        if (tentacle_beast_tentacles[i].character == this && h % 3 == 0) {
            float r = tentacle_beast_tentacles[i].reach;
            float v = (h & 8) ? (float)((double)r + 1.0) : r;
            uint32_t u;
            memcpy(&u, &v, 4);
            u += (h >> 4) % 5 - 2;
            memcpy(&v, &u, 4);
            return v;
        }
    return (float)(h % 4000) / 100.0f;
}
int Character::get_max_stat(int stat)
{
    logf("get_max_stat(%d,%d) ", char_index(this), stat);
    int r = (int)(hsh(handle, stat ^ salt) % 900);
    return r < 40 ? 1 : r;
}
void Character::update_locomotion_anim() { logf("update_loco(%d) ", char_index(this)); }
void Character::set_flag_2_4(int arg) { logf("set_flag_2_4(%d,%d) ", char_index(this), arg); }
void Character::clear_flag_2_4() { logf("clear_flag_2_4(%d) ", char_index(this)); }
void Character::find_ground() { logf("find_ground(%d) ", char_index(this)); pos.y += 1.0f; }
bool Character::add_hp(float delta, int source, int a, bool from_net)
{
    logf("add_hp(%d,%08x,%d,%d,%d) ", char_index(this), fb(delta), source, a, from_net);
    hp += delta;
    return hp > 0.0f;
}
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
bool ai_state::is_mode(int m, int sub)
{
    logf("is_mode(%d,%d,%d) ", char_index(this), m, sub);
    return mode == m && (sub == -1 || submode == sub);
}
bool ai_state::is_combat_e_or_sneak_attack() { logf("is_e_sneak(%d) ", char_index(this)); return case_sneak; }
bool ai_state::combat_toggle_ready_stance() { logf("toggle_stance(%d) ", char_index(this)); return case_stance; }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    logf("goal_find(%d,%d,%d,%d,%d,%d,%p,%d,%d) ", char_index(this), mask, type, a, b, c, (void *)d, e, f);
    uint32_t h = hsh(char_index(this) * 11 + c, salt);
    return h % 3 == 0 ? -1 : (int)(h % 8);
}
bool ai_state::goal_remove(int slot) { logf("goal_remove(%d,%d) ", char_index(this), slot); return true; }
void ai_state::goals_clear() { logf("goals_clear(%d) ", char_index(this)); }
int ai_state::set_combat_mode_goal(bool on, int priority)
{
    logf("set_combat_mode_goal(%d,%d,%d) ", char_index(this), on, priority);
    return 1;
}
move_info *charinfo_find_move(char_info *info, int category, int id, bool loaded_only)
{
    int i = (int)(((info_slot *)info) - infos);
    uint32_t h = hsh(i * 131 + category, id ^ salt);
    // the flail pose (0x8c) is missing or has no anim now and then; the tentacle's own anims (0x8d, 0x93, 0x95) are
    // NULL-tested only by the grab's forms, so they are missing only with the grab on
    bool missing = id == 0x8c ? h % 5 == 0 : (exp_tentacle_state == 1 && h % 6 == 0);
    logf("charinfo_find_move(%d,%d,%d,%d)%s ", i, category, id, loaded_only, missing ? "=NULL" : "");
    if (missing)
        return NULL;
    move_info *m = (move_info *)info_moves[h % 4].bytes;
    m->anim = (id == 0x8c && h % 7 == 0) ? -1 : (int)(h % 60);
    return m;
}
void character_instance::clear_state_anims() { logf("clear_state_anims(%d) ", (int)(((inst_slot *)this) - instances)); }
void character_instance::set_state_weight(int anim, float w)
{
    logf("set_state_weight(%d,%d,%08x) ", (int)(((inst_slot *)this) - instances), anim, fb(w));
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
    logf("bone(%d,%d,%08x,%08x,%08x,%08x) ", i, bone, fb(inst_pos->x), fb(inst_pos->y), fb(inst_orient->fvec.z),
         fb(inst_orient->rvec.x));
    uint32_t h = hsh(bone, fb(inst_pos->x) ^ salt);
    out_pos->x = inst_pos->x + (float)(h & 0xff) / 64.3f;
    out_pos->y = inst_pos->y + (float)((h >> 8) & 0xff) / 61.7f;
    out_pos->z = inst_pos->z - (float)((h >> 16) & 0xff) / 64.9f;
    memcpy(out_orient, inst_orient, sizeof(matrix));
    out_orient->uvec.x = (float)((h >> 3) & 0x3ff) / 511.3f - 1.0f;
    out_orient->uvec.y = (float)((h >> 7) & 0x3ff) / 513.1f - 0.5f;
    out_orient->uvec.z = (float)((h >> 13) & 0x3ff) / 509.9f - 1.0f;
}
void vector3::zero() { logf("v3_zero "); x = y = z = 0.0f; }
void matrix::make_identity()
{
    logf("make_identity ");
    memset(this, 0, sizeof *this);
    rvec.x = uvec.y = fvec.z = 1.0f;
}
void matrix::set_from_forward_up(const vector3 &fwd, const vector3 &up)
{
    logf("set_from_forward_up(%08x,%08x,%08x,%08x,%08x,%08x) ", fb(fwd.x), fb(fwd.y), fb(fwd.z), fb(up.x), fb(up.y), fb(up.z));
    fvec.x = fwd.x;
    fvec.y = fwd.y;
    fvec.z = fwd.z;
    uvec.x = up.x;
    uvec.y = up.y;
    uvec.z = up.z;
    rvec.x = fwd.z;
    rvec.y = 0.0f;
    rvec.z = -fwd.x;
}
float distance(const vector3 *a, const vector3 *b)
{
    logf("distance(%08x,%08x,%08x,%08x,%08x,%08x) ", fb(a->x), fb(a->y), fb(a->z), fb(b->x), fb(b->y), fb(b->z));
    double dx = (double)a->x - b->x, dy = (double)a->y - b->y, dz = (double)a->z - b->z;
    return (float)sqrt(dx * dx + dy * dy + dz * dz) * 0.125f;
}
void party_set_leader(Player *p)
{
    logf("party_set_leader(%d) ", player_index(p));
    party_leader = p;
}
void camera::set_target(Character *c) { logf("camera_set_target(%d) ", char_index(c)); }
void camera::snap_to_target(bool a, bool b) { logf("camera_snap(%d,%d) ", a, b); }
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    logf("fx_attach(%s,%d,%d,%d,%d,%d) ", effect, handle, tag, source, a, b);
    return (int)(hsh(handle, salt) % 50);
}
void mp_send_obj_update(Character *c, int a) { logf("mp_obj_update(%d,%d) ", char_index(c), a); }
void mp_send_swi_boss(Character *c, int mode, int sub) { logf("mp_swi_boss(%d,%d,%d) ", char_index(c), mode, sub); }
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit)
{
    logf("raycast(%08x,%08x,%08x,%08x,%08x,%08x,%08x,%d,%u,%u,%08x) ", fb(ray->start.x), fb(ray->start.y), fb(ray->start.z),
         fb(ray->dir.x), fb(ray->dir.y), fb(ray->dir.z), fb(ray->_unk18), ray->flags, ray->require_flags,
         ray->exclude_flags, fb(ray->min_radius));
    uint32_t h = hsh(fb(ray->start.x), fb(ray->dir.z) ^ salt);
    hit->num_hits = h % 3 == 0;
    hit->t = (float)(h >> 8 & 0xffff) / 65536.0f;
}
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    logf("navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    return hsh(fb(pos->x), fb(pos->z) ^ salt) % 3 != 0;
}
bool pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    logf("nearest_navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    pos->x += 0.5f;
    pos->y -= (float)(hsh(fb(pos->z), salt) % 9);
    return true;
}
navpoint *navpoint_find(const char *name)
{
    logf("navpoint_find(%s) ", name);
    return (navpoint *)nav.bytes;
}

// The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust;
// here they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-tentacle-difftest.mjs
// renames the glue object's other functions, so these win; the glue still provides the Rust's shims
// rs_tentacle_cb_*).
static ai_state_tn_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_tn_cpp *>(s); }
int ai_state::tentacle_beast_ai_select_action() { return cpp_ai(this)->cpp_tentacle_beast_ai_select_action(); }
void ai_state::tentacle_beast_start_grab() { cpp_ai(this)->cpp_tentacle_beast_start_grab(); }
void ai_state::tentacle_beast_ai_grab(Character *v) { cpp_ai(this)->cpp_tentacle_beast_ai_grab(v); }
void ai_state::tentacle_beast_start_release() { cpp_ai(this)->cpp_tentacle_beast_start_release(); }
void ai_state::tentacle_beast_ai_release() { cpp_ai(this)->cpp_tentacle_beast_ai_release(); }
void tentacle_begin_rise(tentacle_info *t) { cpp_tentacle_begin_rise(t); }
void tentacle_begin_sink(tentacle_info *t, int ms) { cpp_tentacle_begin_sink(t, ms); }
void ai_state::tentacle_beast_boss_load() { cpp_ai(this)->cpp_tentacle_beast_boss_load(); }
void tentacle_beast_unload() { cpp_tentacle_beast_unload(); }
void ai_state::tentacle_beast_ai_idle() { cpp_ai(this)->cpp_tentacle_beast_ai_idle(); }
void ai_state::tentacle_beast_ai_frame() { cpp_ai(this)->cpp_tentacle_beast_ai_frame(); }
tentacle_info *tentacle_find(Character *c) { return cpp_tentacle_find(c); }
void ai_state::tentacle_beast_check_stage() { cpp_ai(this)->cpp_tentacle_beast_check_stage(); }
void tentacle_beast_tentacle_submerge(tentacle_info *t) { cpp_tentacle_beast_tentacle_submerge(t); }
void tentacle_beast_tentacle_resurface(tentacle_info *t) { cpp_tentacle_beast_tentacle_resurface(t); }
void tentacle_beast_battle_update() { cpp_tentacle_beast_battle_update(); }
void tentacle_beast_cycle_tentacles() { cpp_tentacle_beast_cycle_tentacles(); }
int tentacle_get_attack_kind(Character *c) { return cpp_tentacle_get_attack_kind(c); }
bool tentacle_collect_area_hits(Character *c) { return cpp_tentacle_collect_area_hits(c); }
void tentacle_apply_area_hits(Character *c) { cpp_tentacle_apply_area_hits(c); }
bool tentacle_target_in_reach(Character *b, Character *t) { return cpp_tentacle_target_in_reach(b, t); }
void tentacle_beast_frame_hook(Character *c) { cpp_tentacle_beast_frame_hook(c); }
void cmd_tentacles() { cpp_cmd_tentacles(); }
void cmd_tentacle_test() { cpp_cmd_tentacle_test(); }

// ---- one case ----
enum {
    F_SELECT_ACTION, F_START_GRAB, F_AI_GRAB, F_START_RELEASE, F_AI_RELEASE, F_BEGIN_RISE, F_BEGIN_SINK, F_BOSS_LOAD,
    F_UNLOAD, F_AI_IDLE, F_AI_FRAME, F_FIND, F_CHECK_STAGE, F_SUBMERGE, F_RESURFACE, F_BATTLE_UPDATE, F_CYCLE,
    F_GET_ATTACK_KIND, F_COLLECT_AREA_HITS, F_APPLY_AREA_HITS, F_TARGET_IN_REACH, F_FRAME_HOOK, F_CMD_TENTACLES,
    F_CMD_TENTACLE_TEST, NFN
};
static const char *const fn_names[NFN] = {
    "tentacle_beast_ai_select_action", "tentacle_beast_start_grab", "tentacle_beast_ai_grab",
    "tentacle_beast_start_release", "tentacle_beast_ai_release", "tentacle_begin_rise", "tentacle_begin_sink",
    "tentacle_beast_boss_load", "tentacle_beast_unload", "tentacle_beast_ai_idle", "tentacle_beast_ai_frame",
    "tentacle_find", "tentacle_beast_check_stage", "tentacle_beast_tentacle_submerge",
    "tentacle_beast_tentacle_resurface", "tentacle_beast_battle_update", "tentacle_beast_cycle_tentacles",
    "tentacle_get_attack_kind", "tentacle_collect_area_hits", "tentacle_apply_area_hits", "tentacle_target_in_reach",
    "tentacle_beast_frame_hook", "cmd_tentacles", "cmd_tentacle_test",
};

struct unit_globals {
    move_info *m1, *m2, *m86, *m87;
    GameTimer grab_timer;
    bool battle_started, loaded, test_mode;
    int grab_ready, lost, up, last_cycled;
    tentacle_info *active;
    int state, trace_on;
    float chance, start_y[NUM_TENTACLES], flight[NUM_TENTACLES];
};
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    inst_slot in[NCHAR];
    unsigned char records[sizeof tentacle_beast_tentacles];
    unit_globals g;
    unsigned int move_flags;
    Player *leader;
    Character *list_next;
    Player *party_next;
};
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->in, instances, sizeof instances);
    memcpy(s->records, tentacle_beast_tentacles, sizeof s->records);
    memset(&s->g, 0, sizeof s->g);
    s->g.m1 = tentacle_move_1;
    s->g.m2 = tentacle_move_2;
    s->g.m86 = tentacle_move_86;
    s->g.m87 = tentacle_move_87;
    s->g.grab_timer = tentacle_beast_grab_timer;
    s->g.battle_started = tentacle_beast_battle_started;
    s->g.loaded = tentacle_beast_loaded;
    s->g.test_mode = tentacle_test_mode;
    s->g.grab_ready = tentacle_beast_grab_ready;
    s->g.lost = tentacle_beast_tentacles_lost;
    s->g.up = tentacle_beast_tentacles_up;
    s->g.last_cycled = tentacle_last_cycled;
    s->g.active = tentacle_beast_active_tentacle;
    s->g.state = exp_tentacle_state;
    s->g.trace_on = exp_tentacle_trace_on;
    s->g.chance = exp_tentacle_chance;
    memcpy(s->g.start_y, exp_tentacle_throw_start_y, sizeof s->g.start_y);
    memcpy(s->g.flight, exp_tentacle_flight_time, sizeof s->g.flight);
    s->move_flags = ai_move_flags;
    s->leader = party_leader;
    s->list_next = living_list.live_next;
    s->party_next = party_list.next;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(instances, s->in, sizeof instances);
    memcpy(tentacle_beast_tentacles, s->records, sizeof s->records);
    tentacle_move_1 = s->g.m1;
    tentacle_move_2 = s->g.m2;
    tentacle_move_86 = s->g.m86;
    tentacle_move_87 = s->g.m87;
    tentacle_beast_grab_timer = s->g.grab_timer;
    tentacle_beast_battle_started = s->g.battle_started;
    tentacle_beast_loaded = s->g.loaded;
    tentacle_test_mode = s->g.test_mode;
    tentacle_beast_grab_ready = s->g.grab_ready;
    tentacle_beast_tentacles_lost = s->g.lost;
    tentacle_beast_tentacles_up = s->g.up;
    tentacle_last_cycled = s->g.last_cycled;
    tentacle_beast_active_tentacle = s->g.active;
    exp_tentacle_state = s->g.state;
    exp_tentacle_trace_on = s->g.trace_on;
    exp_tentacle_chance = s->g.chance;
    memcpy(exp_tentacle_throw_start_y, s->g.start_y, sizeof s->g.start_y);
    memcpy(exp_tentacle_flight_time, s->g.flight, sizeof s->g.flight);
    ai_move_flags = s->move_flags;
    party_leader = s->leader;
    living_list.live_next = s->list_next;
    party_list.next = s->party_next;
}
static bool same(const snapshot *a, const snapshot *b, const char **what, size_t *at)
{
#define CMP(field, name)                                                                                              \
    if (memcmp(&a->field, &b->field, sizeof a->field)) {                                                              \
        *what = name;                                                                                                 \
        const unsigned char *x = (const unsigned char *)&a->field, *y = (const unsigned char *)&b->field;            \
        size_t k = 0;                                                                                                 \
        while (x[k] == y[k])                                                                                          \
            k++;                                                                                                      \
        *at = k;                                                                                                      \
        return false;                                                                                                 \
    }
    CMP(c, "characters") CMP(i, "char_info") CMP(in, "instances") CMP(records, "records") CMP(g, "unit globals")
    CMP(move_flags, "ai_move_flags") CMP(leader, "party_leader") CMP(list_next, "living_list") CMP(party_next, "party_list")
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
static int live_handle() { return ch(rnd_in(NCHAR))->handle; }
static vector3 rnd_v(float r) { vector3 v; v.x = rnd_f(-r, r); v.y = rnd_f(-r / 4, r / 4); v.z = rnd_f(-r, r); return v; }
static int rnd_timer() { return rnd_in(4) == 0 ? -1 : rnd_in(100000); }

// The world for function f (some functions need the original's unchecked reads to resolve: notes).
static void random_world(int f)
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    memset(players, 0, sizeof players);
    memset(groups, 0, sizeof groups);
    memset(fake_moves, 0, sizeof fake_moves);
    memset(info_moves, 0, sizeof info_moves);
    salt = rnd();
    for (int k = 0; k < NFAKE_MOVES; k++)
        fmv(k)->id = (int[]){ 1, 2, 0x86, 0x87, 0x22, 9 }[k];
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->size = rnd_in(4);
        info->attack_radius = rnd_f(0, 8);
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i].bytes;
        c->instance->character = (ca_character *)fake_skeletons[i];
        c->handle = 100 + i * 3 + rnd_in(3);
        c->type = rnd_in(3) ? 7 : 4;
        c->ai.owner = c;
        c->pos = rnd_v(30.0f);
        c->orient.rvec = rnd_v(1.0f);
        c->orient.uvec = rnd_v(1.0f);
        c->orient.fvec = rnd_v(1.0f);
        c->flags = rnd() & (CF_HIDDEN | CF_COMBAT_READY | CF_DEAD | 0x20 | 0x1000 | 0x20000);
        if (rnd_in(3))
            c->flags &= ~(CF_HIDDEN | CF_DEAD);
        c->obj_flags = rnd() & 7;
        c->ai.target = random_handle();
        c->ai.mode = rnd_in(4) ? 3 : rnd_in(12);
        c->ai.submode = rnd_in(4) ? (int[]){ 0xf, 0x16, 0x35, 0x37, -1, 0x20 }[rnd_in(6)] : rnd_in(64);
        c->ai.emerge_move = rnd_in(20) - 1;
        c->ai.priority = rnd_in(100);
        c->ai.attack_range = rnd_f(0, 5);
        c->ai.group = rnd_in(4) ? &groups[rnd_in(NGROUPS)] : NULL;
        c->combat.target = random_handle();
        c->hp = rnd_in(6) == 0 ? 0.0f : (rnd_in(8) == 0 ? -rnd_f(0, 50) : rnd_f(0, 900));
        c->layer = rnd_in(3);
        c->cur_anim = rnd_in(8);
        c->anim_ready = rnd_in(60);
        c->anim_ready_hurt = rnd_in(60);
    }
    // the group members resolve (tentacle_collect_area_hits does not test them)
    for (int g = 0; g < NGROUPS; g++) {
        groups[g].count = rnd_in(7);
        for (int k = 0; k < 6; k++)
            groups[g].members[k] = live_handle();
    }
    navpoint *n = (navpoint *)nav.bytes;
    n->pos = rnd_v(50.0f);
    n->layer = rnd_in(3);
    // living_list: a ring through a random subset, as the game keeps it circular
    Character *prev = &living_list;
    for (int i = 0; i < NCHAR; i++) {
        if (rnd_in(5) == 0)
            continue;
        prev->live_next = ch(i);
        prev = ch(i);
    }
    prev->live_next = &living_list;
    // party_list: up to four members, their handles resolving (battle_update and the commands do not test them)
    Player *pp = &party_list;
    int np = rnd_in(NPARTY + 1);
    for (int i = 0; i < np; i++) {
        pl(i)->handle = (f == F_BATTLE_UPDATE || f == F_CMD_TENTACLES || f == F_CMD_TENTACLE_TEST || rnd_in(4)) ? live_handle()
                                                                                                               : random_handle();
        pl(i)->char_info = rnd_in(8);
        pp->next = pl(i);
        pp = pl(i);
    }
    pp->next = &party_list;
    for (int k = 0; k < 8; k++)
        char_infos[k].species = rnd_in(6);
    party_leader = rnd_in(3) && np ? pl(rnd_in(np)) : NULL;
    cur_character = ch(rnd_in(NCHAR));
    game_flags = rnd() & 0x23;
    mp_local_player = rnd_in(2) ? (mp_player *)mp_me.bytes : NULL;
    ((mp_player *)mp_me.bytes)->flags = rnd() & 1;
    ai_move_flags = rnd() & 0xff;
    reported_frametime = rnd_in(8) == 0 ? 0.0f : rnd_f(0.001f, 0.12f);
    case_busy = rnd_in(4) == 0;
    case_stance = rnd_in(2);
    case_sneak = rnd_in(5) == 0;
    case_edge = false;

    // the moves (equal or NULL now and then: the C++ compares the pointers)
    move_info **mp[4] = { &tentacle_move_1, &tentacle_move_2, &tentacle_move_86, &tentacle_move_87 };
    for (int k = 0; k < 4; k++)
        *mp[k] = rnd_in(8) == 0 ? NULL : rnd_in(10) == 0 ? fmv(rnd_in(4)) : fmv(k);

    // the records: characters 0..3 (a record without a character only where the code tests it)
    bool may_be_empty = f == F_FIND || f == F_GET_ATTACK_KIND || f == F_TARGET_IN_REACH || f == F_COLLECT_AREA_HITS
                        || f == F_APPLY_AREA_HITS || f == F_FRAME_HOOK || f == F_BOSS_LOAD || f == F_AI_FRAME
                        || f == F_CHECK_STAGE;
    int perm[4] = { 0, 1, 2, 3 };
    for (int k = 3; k > 0; k--) {
        int j = rnd_in(k + 1), t = perm[k];
        perm[k] = perm[j];
        perm[j] = t;
    }
    for (int r = 0; r < NUM_TENTACLES; r++) {
        tentacle_info *t = &tentacle_beast_tentacles[r];
        memset(t, 0, sizeof *t);
        t->character = may_be_empty && rnd_in(5) == 0 ? NULL : ch(perm[r]);
        for (int k = 0; k < 5; k++)
            t->slots[k].handle = rnd_in(3) ? -1 : live_handle();
        t->move = rnd_in(5) == 0 ? NULL : *mp[rnd_in(4)];
        t->flags = rnd_in(3) ? 0 : rnd() & 7;
        t->splash_fx = rnd_in(10);
        t->target = random_handle();
        t->num_hits = rnd_in(6);
        for (int k = 0; k < 4; k++)
            t->hits[k] = random_handle();
        t->death_anim = rnd_in(3) ? -1 : rnd_in(10);
        t->think_timer.value = rnd_timer();
        t->pickup_pos = rnd_v(30.0f);
        t->grab_tag = rnd_in(40);
        t->victim = rnd_in(2) ? -1 : random_handle();
        t->hold_timer.value = rnd_timer();
        t->squeeze_timer.value = rnd_timer();
        t->thrown = rnd_in(2) ? -1 : random_handle();
        t->throw_velocity = rnd_v(8.0f);
        t->throw_gravity = rnd_f(0, 30);
        t->release_hp = rnd_f(0, 700);
        t->reach = rnd_f(0.5f, 12.0f);
        t->swipe_pos = rnd_v(30.0f);
        t->squeeze_pos = rnd_v(30.0f);
        t->sink_timer.value = rnd_timer();
        t->hold_time = rnd_f(0, 15);
        t->up_time = rnd_f(0, 60);
        t->hp_mark = rnd_f(0, 1);
    }
    // boss_load takes the first free record: one is free (a fifth would be written past the array: notes)
    if (f == F_BOSS_LOAD)
        tentacle_beast_tentacles[rnd_in(4)].character = NULL;
    tentacle_beast_active_tentacle = &tentacle_beast_tentacles[rnd_in(4)];
    tentacle_beast_grab_timer.value = rnd_timer();
    tentacle_beast_battle_started = rnd_in(4) != 0;
    tentacle_beast_loaded = rnd_in(2);
    tentacle_test_mode = rnd_in(5) == 0;
    tentacle_beast_grab_ready = rnd_in(3) != 0;
    tentacle_beast_tentacles_lost = rnd_in(4);
    tentacle_beast_tentacles_up = rnd_in(5);
    tentacle_last_cycled = rnd_in(4);

    // the grab's switch: on, off, or not read yet (then exp_ini_int answers)
    int s = rnd_in(10);
    exp_tentacle_state = s < 5 ? 1 : s < 9 ? 0 : -1;
    exp_tentacle_chance = rnd_in(4) == 0 ? 1.0f : rnd_f(0, 1);
    exp_tentacle_trace_on = rnd_in(2);
    case_ini[0] = rnd_in(3);
    case_ini[1] = rnd_in(4) ? rnd_in(101) : rnd_in(400) - 150;
    case_ini[2] = rnd_in(2);
    for (int k = 0; k < NUM_TENTACLES; k++) {
        exp_tentacle_throw_start_y[k] = rnd_f(-10, 10);
        exp_tentacle_flight_time[k] = rnd_in(4) == 0 ? rnd_f(2.9f, 3.1f) : rnd_f(0, 3);
    }
    // all four under water now and then (the cycle's rise)
    if (f == F_CYCLE && rnd_in(3) == 0)
        for (int r = 0; r < NUM_TENTACLES; r++)
            tentacle_beast_tentacles[r].flags = 1; // TENTACLE_SUBMERGED
}
// The throw's fall test at its boundary (the grab's f64 compare): the record of c throws a living victim with no
// vertical step, placed just at floor - 3.
static void fall_boundary(Character *c)
{
    for (int r = 0; r < NUM_TENTACLES; r++) {
        tentacle_info *t = &tentacle_beast_tentacles[r];
        if (t->character != c)
            continue;
        Character *v = ch(rnd_in(NCHAR));
        t->victim = -1;
        t->thrown = v->handle;
        v->flags &= ~CF_DEAD;
        v->hp = rnd_f(1, 900);
        t->throw_velocity.y = 0.0f;
        t->swipe_pos.y = rnd_f(-3, 1);
        exp_tentacle_throw_start_y[r] = rnd_f(-3, 1);
        float floor_y = exp_tentacle_throw_start_y[r] < t->swipe_pos.y ? exp_tentacle_throw_start_y[r] : t->swipe_pos.y;
        float rounded = (float)((double)floor_y - 3.0);
        uint32_t u;
        memcpy(&u, &rounded, 4);
        u += (uint32_t)(rnd_in(3) - 1);
        memcpy(&v->pos.y, &u, 4);
        return;
    }
}

struct args {
    Character *c, *t;
    tentacle_info *rec;
    int ms;
};
static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    ai_state_tn_cpp *k = cpp_ai(s);
    switch (f) {
    case F_SELECT_ACTION: return rust ? rs_tentacle_beast_ai_select_action(s) : k->cpp_tentacle_beast_ai_select_action();
    case F_START_GRAB: rust ? rs_tentacle_beast_start_grab(s) : k->cpp_tentacle_beast_start_grab(); return 0;
    case F_AI_GRAB: rust ? rs_tentacle_beast_ai_grab(s, a->t) : k->cpp_tentacle_beast_ai_grab(a->t); return 0;
    case F_START_RELEASE: rust ? rs_tentacle_beast_start_release(s) : k->cpp_tentacle_beast_start_release(); return 0;
    case F_AI_RELEASE: rust ? rs_tentacle_beast_ai_release(s) : k->cpp_tentacle_beast_ai_release(); return 0;
    case F_BEGIN_RISE: rust ? rs_tentacle_begin_rise(a->rec) : cpp_tentacle_begin_rise(a->rec); return 0;
    case F_BEGIN_SINK: rust ? rs_tentacle_begin_sink(a->rec, a->ms) : cpp_tentacle_begin_sink(a->rec, a->ms); return 0;
    case F_BOSS_LOAD: rust ? rs_tentacle_beast_boss_load(s) : k->cpp_tentacle_beast_boss_load(); return 0;
    case F_UNLOAD: rust ? rs_tentacle_beast_unload() : cpp_tentacle_beast_unload(); return 0;
    case F_AI_IDLE: rust ? rs_tentacle_beast_ai_idle(s) : k->cpp_tentacle_beast_ai_idle(); return 0;
    case F_AI_FRAME: rust ? rs_tentacle_beast_ai_frame(s) : k->cpp_tentacle_beast_ai_frame(); return 0;
    case F_FIND: return record_index(rust ? rs_tentacle_find(a->t) : cpp_tentacle_find(a->t));
    case F_CHECK_STAGE: rust ? rs_tentacle_beast_check_stage(s) : k->cpp_tentacle_beast_check_stage(); return 0;
    case F_SUBMERGE: rust ? rs_tentacle_beast_tentacle_submerge(a->rec) : cpp_tentacle_beast_tentacle_submerge(a->rec); return 0;
    case F_RESURFACE: rust ? rs_tentacle_beast_tentacle_resurface(a->rec) : cpp_tentacle_beast_tentacle_resurface(a->rec); return 0;
    case F_BATTLE_UPDATE: rust ? rs_tentacle_beast_battle_update() : cpp_tentacle_beast_battle_update(); return 0;
    case F_CYCLE: rust ? rs_tentacle_beast_cycle_tentacles() : cpp_tentacle_beast_cycle_tentacles(); return 0;
    case F_GET_ATTACK_KIND: return rust ? rs_tentacle_get_attack_kind(a->t) : cpp_tentacle_get_attack_kind(a->t);
    case F_COLLECT_AREA_HITS: return rust ? rs_tentacle_collect_area_hits(a->c) : cpp_tentacle_collect_area_hits(a->c);
    case F_APPLY_AREA_HITS: rust ? rs_tentacle_apply_area_hits(a->c) : cpp_tentacle_apply_area_hits(a->c); return 0;
    case F_TARGET_IN_REACH: return rust ? rs_tentacle_target_in_reach(a->c, a->t) : cpp_tentacle_target_in_reach(a->c, a->t);
    case F_FRAME_HOOK: rust ? rs_tentacle_beast_frame_hook(a->c) : cpp_tentacle_beast_frame_hook(a->c); return 0;
    case F_CMD_TENTACLES: rust ? rs_tentacle_cmd_tentacles() : cpp_cmd_tentacles(); return 0;
    case F_CMD_TENTACLE_TEST: rust ? rs_tentacle_cmd_tentacle_test() : cpp_cmd_tentacle_test(); return 0;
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
    long runs[NFN] = { 0 }, runs_on[NFN] = { 0 }, diffs[NFN] = { 0 }, total = 0, on_runs = 0, off_runs = 0;
    for (long n = 0; n < cases; n++) {
        int f = rnd_in(NFN);
        random_world(f);
        args a;
        memset(&a, 0, sizeof a);
        // the AI members run on a tentacle (a record's character) mostly; the record arguments are records
        int r = rnd_in(4);
        a.rec = &tentacle_beast_tentacles[r];
        a.c = rnd_in(4) && tentacle_beast_tentacles[r].character ? tentacle_beast_tentacles[r].character : ch(rnd_in(NCHAR));
        a.t = rnd_in(8) == 0 ? NULL : ch(rnd_in(NCHAR));
        if (f == F_FIND || f == F_GET_ATTACK_KIND)
            a.t = rnd_in(3) ? a.c : a.t;
        if (f == F_TARGET_IN_REACH && !a.t) // distance_between_edges reads the target
            a.t = ch(rnd_in(NCHAR));
        a.ms = (int[]){ 5000, 7000, 0, 1234 }[rnd_in(4)];
        // the AI members' active record is the owner's (tentacle_beast_ai_frame sets it so before the others run)
        if (f <= F_AI_RELEASE && rnd_in(4)) {
            for (int k = 0; k < NUM_TENTACLES; k++)
                if (tentacle_beast_tentacles[k].character == a.c)
                    tentacle_beast_active_tentacle = &tentacle_beast_tentacles[k];
        }
        // the original's tentacle_begin_sink, submerge and resurface read the record's character without a test
        if ((f == F_BEGIN_SINK && exp_tentacle_state != 1) || f == F_SUBMERGE || f == F_RESURFACE)
            if (!a.rec->character)
                a.rec->character = ch(4 + rnd_in(4));
        if (f == F_FRAME_HOOK && rnd_in(3) == 0)
            fall_boundary(a.c);
        // the grab's take at its reach boundary: a living victim, a reach in [0.5, 1) with its last bit set (reach + 1
        // is not a float: the f64 compare and an f32 one differ for half of them)
        if (f == F_AI_GRAB && exp_tentacle_state == 1 && a.t && rnd_in(3) == 0) {
            for (int k = 0; k < NUM_TENTACLES; k++)
                if (tentacle_beast_tentacles[k].character == a.c) {
                    tentacle_beast_active_tentacle = &tentacle_beast_tentacles[k];
                    float r = rnd_f(0.5f, 1.0f);
                    uint32_t u;
                    memcpy(&u, &r, 4);
                    u |= 1;
                    memcpy(&tentacle_beast_tentacles[k].reach, &u, 4);
                    a.t->flags &= ~(CF_HIDDEN | CF_DEAD);
                    case_edge = true;
                }
        }
        // the grab's take moves the party lead off a leading victim (cur_character or the leader)
        if (f == F_AI_GRAB && a.t && rnd_in(2))
            cur_character = a.t;
        // a full group (six members: the original's fifth and sixth hits, the grab's four-hit limit)
        if (f == F_COLLECT_AREA_HITS && rnd_in(2)) {
            cur_character->ai.group = &groups[0];
            groups[0].count = 6;
        }
        if (exp_tentacle_state == 1)
            on_runs++, runs_on[f]++;
        else
            off_runs++;
        uint32_t rand_seed = rnd();
        take(&start);
        if (argc > 3) { // trace: the case about to run (a crash names its case and function)
            fprintf(stderr, "case %ld: %s (grab %d)\n", n, fn_names[f], exp_tentacle_state);
            fflush(stderr);
        }

        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_cpp = call(f, false, &a);
        take(&after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);

        put(&start);
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        long long r_rs = call(f, true, &a);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        size_t at = 0;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what, &at))
            ;
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs (grab %d): %s", n, fn_names[f], start.g.state, what);
                if (!strcmp(what, "return value"))
                    printf(" (C++ %lld, Rust %lld)", r_cpp, r_rs);
                else if (strcmp(what, "call log"))
                    printf(" at +0x%zx", at);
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
        put(&start);
    }
    printf("tentacle difftest: seed %u, %ld cases (grab on %ld, off or unread %ld), %ld differences\n", seed, cases,
           on_runs, off_runs, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-36s %7ld calls %7ld differences (grab on %ld, off or unread %ld)\n", fn_names[f], runs[f], diffs[f],
               runs_on[f], runs[f] - runs_on[f]);
    // the Rust side's event counters (the grab's steps and the original's out-of-range accesses, over all cases)
    printf("events (Rust): fifth hit %llu, grab picks %llu, takes %llu, throws %llu, landings %llu, drops %llu\n",
           rs_tentacle_counters[RS_TN_EV_HITS_PAST_END], rs_tentacle_counters[RS_TN_EV_GRAB_PICK],
           rs_tentacle_counters[RS_TN_EV_GRAB_TAKE], rs_tentacle_counters[RS_TN_EV_THROW],
           rs_tentacle_counters[RS_TN_EV_LANDING], rs_tentacle_counters[RS_TN_EV_DROP]);
    return total ? 1 : 0;
}
