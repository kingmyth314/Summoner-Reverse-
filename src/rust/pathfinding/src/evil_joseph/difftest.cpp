// The differential test of the Rust port's evil_joseph module (2026-12-15, round 4: src/rust/notes/evil_joseph.md;
// tools/rust-evil_joseph-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 26 ported functions of the Evil Joseph unit and the cutscene camera unit run on stand-ins. Each case builds a
// random world: six fake characters (zeroed Character records with random handles, positions, orientations, flags,
// HP, layers, AI sub-modes and combat states, char_info and animation instance records), the Evil Joseph state
// (`evil_joseph` with random threat records, offense points, moves, helpers, indexes and timers; the nine move
// pointers; the loose words; evil_joseph_loaded), up to four effects on the active effect list (kinds 8 and others,
// owned by helpers or not), three teleport navpoints, one camera shot (random times, track and pool counts) and one
// blend (random times and views on a fake camera). Then one function runs on the C++ reference body (cpp_<name>, the
// units compiled with RUST_EVIL_JOSEPH) and, from the same start, on the Rust export (rs_evil_joseph_<name>).
// Compared: the return value, every byte of the characters, their char_info and instance records, the Evil Joseph
// state, the effects, the camera key pools and their counts, the shot and the blend, the out-parameter (the
// boss_target), and the ordered log of the calls into other C++ (the mocks below, each logging its arguments, floats
// as bits).
//
// The mocks answer from the world's state, from per-case data and from one deterministic generator (frand, rand,
// frand_range and random_direction draw from it, reset to the same per-case seed before each side, 15-bit values as
// the CRT's rand), so both sides get the same answers for the same call sequence. The File stand-in answers each read
// from a per-case stream (the same on both sides; a read made in another order shows as a difference in the stored
// keys and the log). Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/evil_joseph_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "levelscripts/script_internal.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/ca/character.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "experimental/experimental.h"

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
// the File stand-in's stream, reset per side
static uint32_t file_pos;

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
enum { NCHAR = 6, NFX = 4, NNAV = 3 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NCHAR];
struct alignas(16) inst_slot { unsigned char bytes[256]; };
static inst_slot instances[NCHAR];
static unsigned char fake_skeletons[NCHAR][64];
struct alignas(16) fx_slot { unsigned char bytes[sizeof(effect_object)]; };
static fx_slot fxs[NFX];
static unsigned char fake_vfx[NFX][16];
struct alignas(16) nav_slot { unsigned char bytes[sizeof(navpoint)]; };
static nav_slot navs[NNAV];
static unsigned char fake_moves[2][sizeof(move_info)];
struct alignas(16) shot_slot { unsigned char bytes[sizeof(cutscene_camera_sequence)]; };
static shot_slot shot_buf;
struct alignas(16) blend_slot { unsigned char bytes[sizeof(camera_blend_sequence)]; };
static blend_slot blend_buf;
struct alignas(16) cam_slot { unsigned char bytes[sizeof(camera)]; };
static cam_slot cam_buf;
static unsigned char fake_file[16];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static effect_object *fx(int i) { return (effect_object *)fxs[i].bytes; }
static cutscene_camera_sequence *shot() { return (cutscene_camera_sequence *)shot_buf.bytes; }
static camera_blend_sequence *blend() { return (camera_blend_sequence *)blend_buf.bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai || p == &ch(i)->combat || p == instances[i].bytes)
            return i;
    return p ? -2 : -1;
}
static int timer_index(const GameTimer *t)
{
    const char *p = (const char *)t;
    if (p >= (const char *)&evil_joseph && p < (const char *)(&evil_joseph + 1))
        return (int)(p - (const char *)&evil_joseph);
    return -1;
}

// Per-case answers of the mocks that are not functions of their arguments.
static boss_target case_list[5];
static int case_list_n;
static bool case_busy;
static unsigned case_clock;

// ---- the mocks: every game function the units (and the glue's shims for them) call ----
void print_to_console(const char *text, int flags) { logf("print(%s,%d) ", text, flags); }
int charinfo_find_by_species(int species) { logf("find_species(%d) ", species); return (int)(hsh(species, salt) % 9) - 1; }
static int next_handle;
Character *living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a, int layer, int level,
                                int unused, bool placed)
{
    logf("create(%d,%d,%08x,%08x,%08x,%d,%d,%d,%d,%d,%d) ", type, info, fb(pos->x), fb(pos->y), fb(pos->z),
         char_index((const char *)orient - offsetof(Character, orient)), a, layer, level, unused, placed);
    if (hsh(info, salt ^ 5) % 4 == 0)
        return NULL;
    Character *c = ch(hsh(info, salt) % NCHAR);
    c->handle = next_handle++;
    return c;
}
void Character::set_ai_active(int on) { logf("set_ai_active(%d,%d) ", char_index(this), on); }
move_info *Character::get_current_move()
{
    logf("get_current_move(%d) ", char_index(this));
    return hsh(handle, salt ^ 77) % 3 == 0 ? (move_info *)fake_moves[0] : NULL;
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
static const char *const offense_names[10] = { "$offense01", "$offense02", "$offense03", "$offense04", "$offense05",
                                               "$offense06", "$offense07", "$offense08", "$offense09", "$offense10" };
const char *offense_point_name(int i) { logf("offense_point_name(%d) ", i); return offense_names[i]; }
int item_type_find(const char *name) { logf("item_type_find(%s) ", name); return 41; }
navpoint *navpoint_find(const char *name)
{
    logf("navpoint_find(%s) ", name);
    int k = (int)(hsh((unsigned char)name[7], salt) % (NNAV + 1));
    return k == NNAV ? NULL : (navpoint *)navs[k].bytes;
}
void boss_ai_parse_table(const char *filename, int num_stages, boss_attack table[][BOSS_MAX_OFFENSE_POINTS], int n)
{
    logf("parse_table(%s,%d,%d,%d) ", filename, num_stages, table == evil_joseph.moves, n);
    for (int k = 0; k < BOSS_MAX_OFFENSE_POINTS; k++) {
        table[0][k].variation = k + n;
        table[0][k].enabled = 1;
        table[0][k].spell = k < 4 ? 0x5c + k : -1;
    }
}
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
            return (obj *)ch(i);
    for (int i = 0; i < NFX; i++)
        if (fx(i)->handle == h)
            return (obj *)fx(i);
    return NULL;
}
void ai_state::enter_combat() { logf("enter_combat(%d) ", char_index(this)); mode = 3; submode = 0x16; }
void ai_state::go_idle() { logf("go_idle(%d) ", char_index(this)); mode = 1; submode = -1; }
bool ai_state::combat_approach(Character *t) { logf("approach(%d,%d) ", char_index(this), char_index(t)); submode = 0x16 + (hsh(salt, 3) & 1); return true; }
ai_path *ai_state::path_find_new(vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float bias)
{
    logf("path_find_new(%d,%08x,%d,%08x,%08x,%d,%d,%08x) ", char_index(this), fb(from->x), from_layer, fb(to->x), fb(to->z),
         to_layer, size, fb(bias));
    return NULL;
}
int ai_state::set_mode(int m, int sub)
{
    logf("set_mode(%d,%d,%d) ", char_index(this), m, sub);
    mode = m;
    submode = sub;
    return 1;
}
bool ai_state::follow_path(float speed) { logf("follow_path(%d,%08x) ", char_index(this), fb(speed)); return hsh(salt, 9) & 1; }
void ai_state::combat_melee_attack(Character *t) { logf("melee(%d,%d) ", char_index(this), char_index(t)); }
void ai_state::combat_close_in(Character *t) { logf("close_in(%d,%d) ", char_index(this), char_index(t)); }
bool living_combat::is_busy() { logf("is_busy(%d) ", char_index(this)); return case_busy; }
void GameTimer::SetTimeout(int ms) { logf("SetTimeout(%d,%d) ", timer_index(this), ms); value = ms * 7 + 1; }
bool GameTimer::elapsed() { logf("elapsed(%d) ", timer_index(this)); return ((unsigned)value >> 1) % 3 != 0; }
int boss_target_list_build(Character *boss, boss_target *list, boss_threat *table)
{
    logf("list_build(%d,%d) ", char_index(boss), table == evil_joseph.threat);
    for (int i = 0; i < case_list_n; i++)
        list[i] = case_list[i];
    return case_list_n;
}
int boss_target_list_pick(boss_target *list, int count, boss_threat *table, int cur_target, bool exclude_cur, unsigned int mask)
{
    logf("list_pick(%d,%d,%d,%d,%u) ", count, table == evil_joseph.threat, cur_target, exclude_cur, mask);
    if (count <= 0)
        return -1;
    uint32_t h = hsh(cur_target ^ mask, salt);
    if (h % 5 == 0)
        return -1;
    return list[h % (unsigned)count].character ? list[h % (unsigned)count].character->handle : -1;
}
int Character::get_max_stat(int stat)
{
    logf("get_max_stat(%d,%d) ", char_index(this), stat);
    int r = (int)(hsh(handle, stat ^ salt) % 900);
    return r < 40 ? 0 : r;
}
extern "C" int __cdecl rand(void)
{
    int r = grand();
    logf("rand=%d ", r);
    return r;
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
void vector3::normalize_safe()
{
    logf("normalize_safe(%08x,%08x,%08x) ", fb(x), fb(y), fb(z));
    double l = __builtin_sqrt(x * (double)x + y * (double)y + z * (double)z);
    if (l > 1e-6) {
        x = (float)(x / l);
        y = (float)(y / l);
        z = (float)(z / l);
    } else {
        x = 1.0f;
        y = z = 0.0f;
    }
}
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    logf("navigable(%08x,%08x,%08x,%d,%d) ", fb(pos->x), fb(pos->y), fb(pos->z), size, layer);
    return hsh(fb(pos->x), fb(pos->z) ^ salt) % 3 == 0;
}
int Character::perform_spell_cast(int spell, bool arg) { logf("perform_spell_cast(%d,%d,%d) ", char_index(this), spell, arg); return 2; }
int Character::get_move_effect()
{
    int r = hsh(handle, salt ^ 31) % 3 == 0 ? -1 : (int)(500 + hsh(handle, salt) % (NFX + 1));
    logf("get_move_effect(%d)=%d ", char_index(this), r);
    return r;
}
float vfx_instance::get_time_left()
{
    int i = (int)(((unsigned char (*)[16])this) - fake_vfx);
    float r = (float)(hsh(i, salt) % 5) * 0.00005f;
    logf("time_left(%d)=%08x ", i, fb(r));
    return r;
}
void Character::resurrect() { logf("resurrect(%d) ", char_index(this)); flags &= ~0x80u; }
void Character::update_locomotion_anim() { logf("locomotion(%d) ", char_index(this)); }
void character_instance::clear_state_anims() { logf("clear_state(%d) ", char_index(this)); }
void character_instance::clear_action_anims() { logf("clear_action(%d) ", char_index(this)); }
void character_instance::process(float dt, bool culled, int lod) { logf("process(%d,%08x,%d,%d) ", char_index(this), fb(dt), culled, lod); }
void spell_cast_execute(Character *caster, int spell, int target, vector3 *pos, int layer, int a, int source_type, int b)
{
    logf("spell_cast_execute(%d,%d,%d,%08x,%08x,%08x,%d,%d,%d,%d) ", char_index(caster), spell, target, fb(pos->x), fb(pos->y),
         fb(pos->z), layer, a, source_type, b);
}
void fx_destroy(int handle) { logf("fx_destroy(%d) ", handle); }
// The File stand-in: one stream of answers per case.
static float stream_float(uint32_t pos)
{
    uint32_t h = hsh(pos, salt);
    return h % 7 == 0 ? (float)(h % 5) * 0.25f : (float)(int)(h % 20001 - 10000) / 997.0f;
}
float File::read_float(int min_ver, float def)
{
    float f = stream_float(file_pos++);
    logf("read_float(%d,%08x)=%08x ", min_ver, fb(def), fb(f));
    return f;
}
int File::read_int(int min_ver, int def)
{
    uint32_t h = hsh(file_pos++, salt ^ 1);
    int r = (int)(h % 6);
    logf("read_int(%d,%d)=%d ", min_ver, def, r);
    return r;
}
void File::read_vector(vector3 *v, int min_ver, const vector3 *def)
{
    uint32_t h = hsh(file_pos++, salt ^ 2);
    v->x = (float)(h & 0xff) / 7.0f;
    v->y = (float)((h >> 8) & 0xff) / 9.0f;
    v->z = -(float)((h >> 16) & 0xff) / 5.0f;
    logf("read_vector(%d,%d) ", min_ver, def == &file_zero_vector);
}
void File::read_quaternion(quaternion *q, int min_ver, const quaternion *def)
{
    uint32_t h = hsh(file_pos++, salt ^ 3);
    q->x = (float)((int)(h & 0xff) - 128) / 127.0f;
    q->y = (float)((int)((h >> 8) & 0xff) - 128) / 127.0f;
    q->z = (float)((int)((h >> 16) & 0xff) - 128) / 127.0f;
    q->w = h % 11 == 0 ? NAN : (float)((int)(h >> 24) - 128) / 61.0f;
    logf("read_quaternion(%d,%d) ", min_ver, def == &file_identity_quaternion);
}
void anim_track::init_tangents(bool loop) { logf("init_tangents(%d,%d,%d) ", num_pos_keys, num_rot_keys, loop); }
vector3 anim_track::get_position(int time)
{
    logf("get_position(%d) ", time);
    vector3 v;
    v.x = (float)(time % 977) * 0.5f;
    v.y = (float)num_pos_keys;
    v.z = -(float)(time / 3);
    return v;
}
quaternion anim_track::get_rotation(int time, bool squad)
{
    logf("get_rotation(%d,%d) ", time, squad);
    quaternion q;
    q.x = (float)(time % 101) / 101.0f;
    q.y = 0.25f;
    q.z = (float)num_rot_keys;
    q.w = -0.5f;
    return q;
}
void quaternion::to_matrix_b(matrix *out) const
{
    logf("to_matrix_b(%08x,%08x,%08x,%08x) ", fb(x), fb(y), fb(z), fb(w));
    memset(out, 0, sizeof *out);
    out->rvec.x = x;
    out->uvec.y = y;
    out->fvec.z = z;
    out->fvec.x = w;
}
float tcb_ease(float t, float a, float b)
{
    float r = t * t * (3.0f - 2.0f * t) + a * 0.001f - b * 0.0005f;
    logf("tcb_ease(%08x,%08x,%08x)=%08x ", fb(t), fb(a), fb(b), fb(r));
    return r;
}
void matrix::extract_angles(float *p, float *b, float *h) const
{
    logf("extract_angles(%08x) ", fb(rvec.x));
    *p = rvec.x * 4.0f;
    *b = uvec.y * 4.0f;
    *h = fvec.z * 4.0f;
}
void matrix::set_from_angles(float p, float b, float h)
{
    logf("set_from_angles(%08x,%08x,%08x) ", fb(p), fb(b), fb(h));
    rvec.x = h;
    rvec.y = p;
    rvec.z = b;
}
unsigned int exp_repro_time_ms() { logf("clock "); return case_clock; }

// The public names. The C++ bodies call each other by their public names, which the glue forwards to the Rust; here
// they go to the C++ bodies, so the C++ side of a case is the C++ alone (tools/rust-evil_joseph-difftest.mjs renames the
// glue object's other functions, so these win; the glue still provides the Rust's shims rs_evil_joseph_cb_*).
static ai_state_ej_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_ej_cpp *>(s); }
void cmd_darkjo_combat() { cpp_cmd_darkjo_combat(); }
void evil_joseph_spawn_helpers(Character *b) { cpp_evil_joseph_spawn_helpers(b); }
void ai_state::evil_joseph_boss_load() { cpp_ai(this)->cpp_evil_joseph_boss_load(); }
void evil_joseph_find_teleports() { cpp_evil_joseph_find_teleports(); }
void evil_joseph_init_move_tables() { cpp_evil_joseph_init_move_tables(); }
void evil_joseph_unload() { cpp_evil_joseph_unload(); }
void ai_state::evil_joseph_ai_idle() { cpp_ai(this)->cpp_evil_joseph_ai_idle(); }
void ai_state::evil_joseph_ai_frame() { cpp_ai(this)->cpp_evil_joseph_ai_frame(); }
bool evil_joseph_cast_special(Character *c, int a) { return cpp_evil_joseph_cast_special(c, a); }
int ai_state::evil_joseph_ai_select_action() { return cpp_ai(this)->cpp_evil_joseph_ai_select_action(); }
int boss_target_list_find(boss_target *l, int n, int h) { return cpp_boss_target_list_find(l, n, h); }
void evil_joseph_set_attack_timer(int a, int b) { cpp_evil_joseph_set_attack_timer(a, b); }
void evil_joseph_pick_helper_summon(Character *b) { cpp_evil_joseph_pick_helper_summon(b); }
void ai_state::evil_joseph_check_stage() { cpp_ai(this)->cpp_evil_joseph_check_stage(); }
void ai_state::evil_joseph_check_stage_b() { cpp_ai(this)->cpp_evil_joseph_check_stage_b(); }
void boss_resurrect_full(Character *c) { cpp_boss_resurrect_full(c); }
void evil_joseph_fire_attack(Character *b, Character *t) { cpp_evil_joseph_fire_attack(b, t); }
void evil_joseph_filter_target(Character *b, boss_target *t) { cpp_evil_joseph_filter_target(b, t); }
int evil_joseph_get_attack_move_id() { return cpp_evil_joseph_get_attack_move_id(); }
void evil_joseph_destroy_effects() { cpp_evil_joseph_destroy_effects(); }
int camera_sequence::get_state() { return static_cast<camera_sequence_ej_cpp *>(this)->cpp_get_state(); }
void cutscene_camera_sequence::read_track(File *f, float s) { static_cast<cutscene_camera_sequence_ej_cpp *>(this)->cpp_read_track(f, s); }
void cutscene_camera_sequence::sample() { static_cast<cutscene_camera_sequence_ej_cpp *>(this)->cpp_sample(); }
float camera_blend_sequence::time_left() { return static_cast<camera_blend_sequence_ej_cpp *>(this)->cpp_time_left(); }
void camera_blend_sequence::advance(float dt) { static_cast<camera_blend_sequence_ej_cpp *>(this)->cpp_advance(dt); }
void cutscene_camera_tracks_clear() { cpp_cutscene_camera_tracks_clear(); }

// ---- one case ----
static boss_attack **const move_ptrs[9] = { &evil_joseph_move_0, &evil_joseph_move_1, &evil_joseph_move_2, &evil_joseph_move_3,
                                            &evil_joseph_move_4, &evil_joseph_move_5, &evil_joseph_move_6, &evil_joseph_move_7,
                                            &evil_joseph_move_8 };
struct snapshot {
    char_slot c[NCHAR];
    info_slot i[NCHAR];
    inst_slot in[NCHAR];
    unsigned char ej[sizeof(evil_joseph_boss)];
    boss_attack *moves[9];
    int words[4];
    bool loaded;
    fx_slot f[NFX];
    unsigned char fx_head_next[8];
    anim_pos_key k40[CUTSCENE_CAM_POS_KEYS];
    anim_rot_key k20[CUTSCENE_CAM_ROT_KEYS];
    vector3 k12[2 * CUTSCENE_CAM_POS_KEYS];
    cquat k8[2 * CUTSCENE_CAM_ROT_KEYS];
    int counts[4];
    shot_slot s;
    blend_slot b;
};
static void take(snapshot *s)
{
    memcpy(s->c, chars, sizeof chars);
    memcpy(s->i, infos, sizeof infos);
    memcpy(s->in, instances, sizeof instances);
    memcpy(s->ej, &evil_joseph, sizeof s->ej);
    for (int k = 0; k < 9; k++)
        s->moves[k] = *move_ptrs[k];
    s->words[0] = evil_joseph_248b9a4;
    s->words[1] = evil_joseph_248b9a8;
    s->words[2] = evil_joseph_248b9ac;
    s->words[3] = evil_joseph_248b9b0;
    s->loaded = evil_joseph_loaded;
    memcpy(s->f, fxs, sizeof fxs);
    memcpy(s->fx_head_next, &fx_active_list.fx_next, 8);
    memcpy(s->k40, cutscene_cam_keys40, sizeof s->k40);
    memcpy(s->k20, cutscene_cam_keys20, sizeof s->k20);
    memcpy(s->k12, cutscene_cam_keys12, sizeof s->k12);
    memcpy(s->k8, cutscene_cam_keys8, sizeof s->k8);
    s->counts[0] = cutscene_cam_keys40_count;
    s->counts[1] = cutscene_cam_keys20_count;
    s->counts[2] = cutscene_cam_keys12_count;
    s->counts[3] = cutscene_cam_keys8_count;
    s->s = shot_buf;
    s->b = blend_buf;
}
static void put(const snapshot *s)
{
    memcpy(chars, s->c, sizeof chars);
    memcpy(infos, s->i, sizeof infos);
    memcpy(instances, s->in, sizeof instances);
    memcpy(&evil_joseph, s->ej, sizeof s->ej);
    for (int k = 0; k < 9; k++)
        *move_ptrs[k] = s->moves[k];
    evil_joseph_248b9a4 = s->words[0];
    evil_joseph_248b9a8 = s->words[1];
    evil_joseph_248b9ac = s->words[2];
    evil_joseph_248b9b0 = s->words[3];
    evil_joseph_loaded = s->loaded;
    memcpy(fxs, s->f, sizeof fxs);
    memcpy(&fx_active_list.fx_next, s->fx_head_next, 8);
    memcpy(cutscene_cam_keys40, s->k40, sizeof s->k40);
    memcpy(cutscene_cam_keys20, s->k20, sizeof s->k20);
    memcpy(cutscene_cam_keys12, s->k12, sizeof s->k12);
    memcpy(cutscene_cam_keys8, s->k8, sizeof s->k8);
    cutscene_cam_keys40_count = s->counts[0];
    cutscene_cam_keys20_count = s->counts[1];
    cutscene_cam_keys12_count = s->counts[2];
    cutscene_cam_keys8_count = s->counts[3];
    shot_buf = s->s;
    blend_buf = s->b;
}
static bool same(const snapshot *a, const snapshot *b, const char **what)
{
#define CMP(field, name)                                                                                              \
    if (memcmp(&a->field, &b->field, sizeof a->field)) {                                                              \
        *what = name;                                                                                                 \
        return false;                                                                                                 \
    }
    CMP(c, "characters") CMP(i, "char_info") CMP(in, "instances") CMP(ej, "evil_joseph") CMP(moves, "move pointers")
    CMP(words, "loose words") CMP(loaded, "evil_joseph_loaded") CMP(f, "effects") CMP(fx_head_next, "fx list")
    CMP(k40, "position keys") CMP(k20, "rotation keys") CMP(k12, "position controls") CMP(k8, "rotation inner")
    CMP(counts, "pool counts") CMP(s, "shot") CMP(b, "blend")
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
// A float a few units in the last place away from f (the width mutants need values at the boundaries).
static float nudge(float f)
{
    uint32_t u;
    memcpy(&u, &f, 4);
    u += (uint32_t)(rnd_in(5) - 2);
    memcpy(&f, &u, 4);
    return f;
}
static void random_matrix(matrix *m)
{
    m->rvec = rnd_v(1.6f);
    m->uvec = rnd_v(6.0f);
    m->fvec = rnd_v(1.6f);
}

static void random_world()
{
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset(instances, 0, sizeof instances);
    memset(fxs, 0, sizeof fxs);
    memset(navs, 0, sizeof navs);
    salt = rnd();
    next_handle = 700;
    for (int i = 0; i < NCHAR; i++) {
        char_info *info = (char_info *)infos[i].bytes;
        info->size = rnd_in(4);
        info->fov_range = rnd_in(5) == 0 ? nudge(10.0f) : rnd_f(0, 30);
        Character *c = ch(i);
        c->info = info;
        c->instance = (character_instance *)instances[i].bytes;
        c->instance->character = (ca_character *)fake_skeletons[i];
        c->handle = 100 + i * 3 + rnd_in(3);
        c->ai.owner = c;
        c->ai.mode = rnd_in(4);
        static const int subs[] = { 0x0f, 0x16, 0x17, 0x20, 0x20, 3, -1 };
        c->ai.submode = subs[rnd_in(7)];
        c->pos = rnd_v(20.0f);
        random_matrix(&c->orient);
        c->flags = rnd() & (0x1 | 0x8 | 0x80 | 0x400);
        c->obj_flags = rnd() & 3;
        c->hp = rnd_in(6) == 0 ? 0.0f : rnd_f(0, 900);
        c->layer = rnd_in(3);
        c->combat.state = rnd_in(3) ? 0 : rnd_in(5);
        c->combat.target = random_handle();
    }
    // the effects: a circular list through the sentinel, kinds 8 or others, owned by characters or not
    int nfx = rnd_in(NFX + 1);
    effect_object *prev = &fx_active_list;
    for (int k = 0; k < nfx; k++) {
        effect_object *e = fx(k);
        e->handle = 500 + k;
        e->kind = rnd_in(3) ? 8 : rnd_in(12);
        e->owner = rnd_in(4) ? ch(rnd_in(NCHAR))->handle : -1;
        e->instance = (vfx_instance *)fake_vfx[k];
        prev->fx_next = e;
        prev = e;
    }
    prev->fx_next = &fx_active_list;
    for (int k = nfx; k < NFX; k++)
        fx(k)->handle = -5;
    for (int k = 0; k < NNAV; k++) {
        navpoint *n = (navpoint *)navs[k].bytes;
        n->pos = rnd_v(30.0f);
        n->layer = rnd_in(3);
    }
    // the Evil Joseph state
    memset(&evil_joseph, 0, sizeof evil_joseph);
    evil_joseph.combat_enabled = rnd() & 1;
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        evil_joseph.threat[k].handle = random_handle();
        evil_joseph.threat[k].threat[0] = rnd_f(-100, 100);
        evil_joseph.threat[k].timer.value = rnd_in(100000);
    }
    evil_joseph.num_offense_points = rnd_in(11);
    for (int k = 0; k < 10; k++) {
        evil_joseph.offense_points[k].tag = rnd_in(40);
        evil_joseph.offense_points[k].pos = rnd_v(5.0f);
    }
    static const int sp[] = { -1, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x5b, 7 };
    for (int k = 0; k < BOSS_MAX_OFFENSE_POINTS; k++) {
        boss_attack *a = &evil_joseph.moves[0][k];
        a->offense_point = rnd_in(10);
        a->range_min = rnd_f(0, 4);
        a->range_max = rnd_f(2, 40);
        a->enabled = 1;
        a->spell = sp[rnd_in(9)];
        a->variation = rnd_in(300);
        a->flags = rnd() & 0x1f;
    }
    if (rnd_in(4)) {
        for (int k = 0; k < 9; k++)
            *move_ptrs[k] = &evil_joseph.moves[0][k];
    } else {
        for (int k = 0; k < 9; k++)
            *move_ptrs[k] = rnd_in(3) ? &evil_joseph.moves[0][rnd_in(10)] : NULL;
    }
    int m = rnd_in(5);
    evil_joseph.current_move = m == 0 ? NULL : m == 1 ? evil_joseph_move_8 : &evil_joseph.moves[0][rnd_in(10)];
    evil_joseph.target_handle = random_handle();
    evil_joseph.attack_timer.value = rnd_in(100000);
    evil_joseph.attack_move_id = rnd_in(4);
    evil_joseph.summon_handle = random_handle();
    for (int k = 0; k < 4; k++)
        evil_joseph.helpers[k] = rnd_in(5) ? ch(rnd_in(NCHAR))->handle : -1;
    evil_joseph.summon_pos = rnd_v(10.0f);
    evil_joseph.resurrect_count = rnd_in(3) ? 0 : rnd_in(4) - 1;
    evil_joseph.helper_index = rnd_in(7) - 1;
    evil_joseph.teleport_index = rnd_in(6) - 1;
    for (int k = 0; k < 5; k++)
        evil_joseph.teleports[k] = (navpoint *)navs[rnd_in(NNAV)].bytes;
    evil_joseph._unk338 = rnd();
    evil_joseph._unk33c = rnd();
    evil_joseph_248b9a4 = rnd();
    evil_joseph_248b9a8 = rnd();
    evil_joseph_248b9ac = rnd();
    evil_joseph_248b9b0 = rnd();
    evil_joseph_loaded = rnd() & 1;
    cur_character = rnd_in(4) ? ch(rnd_in(NCHAR)) : NULL;
    // boss_target_list_build's answer and the other per-case answers
    case_list_n = rnd_in(6) == 0 ? 0 : 1 + rnd_in(5);
    for (int k = 0; k < case_list_n; k++) {
        case_list[k].character = ch(rnd_in(NCHAR));
        case_list[k].dist = rnd_f(0, 10);
        case_list[k].score = 0.0f;
        case_list[k].flags = rnd() & 0x1f;
    }
    case_busy = rnd_in(4) == 0;
    // the camera: the key pools' counts (room for the stand-in File's at most 5 + 5 keys), one shot, one blend
    cutscene_cam_keys40_count = rnd_in(CUTSCENE_CAM_POS_KEYS - 6);
    cutscene_cam_keys12_count = rnd_in(2 * CUTSCENE_CAM_POS_KEYS - 12);
    cutscene_cam_keys20_count = rnd_in(CUTSCENE_CAM_ROT_KEYS - 6);
    cutscene_cam_keys8_count = rnd_in(2 * CUTSCENE_CAM_ROT_KEYS - 12);
    memset(&shot_buf, 0, sizeof shot_buf);
    cutscene_camera_sequence *s = shot();
    s->state = rnd_in(3);
    s->fov = rnd_f(0, 2);
    s->start = rnd_f(0, 20);
    s->end = rnd_in(8) == 0 ? (float)NAN : s->start + rnd_f(-1, 10);
    s->track.num_pos_keys = rnd_in(4);
    s->track.num_rot_keys = rnd_in(4);
    s->pos = rnd_v(5.0f);
    random_matrix(&s->orient);
    memset(&blend_buf, 0, sizeof blend_buf);
    memset(&cam_buf, 0, sizeof cam_buf);
    camera_blend_sequence *b = blend();
    b->state = 1;
    b->elapsed = rnd_f(0, 4);
    b->hold = rnd_f(0, 2);
    b->blend_in = rnd_in(8) == 0 ? 0.0f : rnd_f(0, 2);
    b->blend_out = rnd_in(8) == 0 ? 0.0f : rnd_f(0, 2);
    b->pos = rnd_v(5.0f);
    random_matrix(&b->orient);
    b->cam = (camera *)cam_buf.bytes;
    b->target_pos = rnd_v(30.0f);
    random_matrix(&b->target_orient);
    camera *c = (camera *)cam_buf.bytes;
    c->eye_pos = rnd_v(30.0f);
    random_matrix(&c->view_orient);
    the_cutscene.start_time = rnd_in(3) ? rnd() % 100000 : rnd();
    the_cutscene.time_offset = rnd_in(3) ? rnd_f(0, 30) : -1.0f;
    case_clock = rnd_in(3) ? the_cutscene.start_time + rnd_in(30000) : rnd();
}

static const char *const fn_names[] = {
    "cmd_darkjo_combat", "evil_joseph_spawn_helpers", "evil_joseph_boss_load", "evil_joseph_find_teleports",
    "evil_joseph_init_move_tables", "evil_joseph_unload", "evil_joseph_ai_idle", "evil_joseph_ai_frame",
    "evil_joseph_cast_special", "evil_joseph_ai_select_action", "boss_target_list_find", "evil_joseph_set_attack_timer",
    "evil_joseph_pick_helper_summon", "evil_joseph_check_stage", "evil_joseph_check_stage_b", "boss_resurrect_full",
    "evil_joseph_fire_attack", "evil_joseph_filter_target", "evil_joseph_get_attack_move_id",
    "evil_joseph_destroy_effects",
    "get_state", "read_track", "sample", "time_left", "advance", "cutscene_camera_tracks_clear",
};
enum { NFN = sizeof fn_names / sizeof fn_names[0] };
static_assert(NFN == RS_EJ_FUNCTIONS, "difftest: one entry per function");

struct args {
    Character *c, *t;
    boss_target bt;
    boss_target list[5];
    int n, handle, lo, hi, anim;
    float start, dt;
};

static long long call(int f, bool rust, args *a)
{
    ai_state *s = &a->c->ai;
    ai_state_ej_cpp *k = cpp_ai(s);
    cutscene_camera_sequence_ej_cpp *sh = static_cast<cutscene_camera_sequence_ej_cpp *>(shot());
    camera_blend_sequence_ej_cpp *bl = static_cast<camera_blend_sequence_ej_cpp *>(blend());
    switch (f) {
    case 0: rust ? rs_evil_joseph_cmd_darkjo_combat() : cpp_cmd_darkjo_combat(); return 0;
    case 1: rust ? rs_evil_joseph_spawn_helpers(a->c) : cpp_evil_joseph_spawn_helpers(a->c); return 0;
    case 2: rust ? rs_evil_joseph_boss_load(s) : k->cpp_evil_joseph_boss_load(); return 0;
    case 3: rust ? rs_evil_joseph_find_teleports() : cpp_evil_joseph_find_teleports(); return 0;
    case 4: rust ? rs_evil_joseph_init_move_tables() : cpp_evil_joseph_init_move_tables(); return 0;
    case 5: rust ? rs_evil_joseph_unload() : cpp_evil_joseph_unload(); return 0;
    case 6: rust ? rs_evil_joseph_ai_idle(s) : k->cpp_evil_joseph_ai_idle(); return 0;
    case 7: rust ? rs_evil_joseph_ai_frame(s) : k->cpp_evil_joseph_ai_frame(); return 0;
    case 8: return rust ? rs_evil_joseph_cast_special(a->c, a->anim) : cpp_evil_joseph_cast_special(a->c, a->anim);
    case 9: return rust ? rs_evil_joseph_ai_select_action(s) : k->cpp_evil_joseph_ai_select_action();
    case 10: return rust ? rs_evil_joseph_boss_target_list_find(a->list, a->n, a->handle) : cpp_boss_target_list_find(a->list, a->n, a->handle);
    case 11: rust ? rs_evil_joseph_set_attack_timer(a->lo, a->hi) : cpp_evil_joseph_set_attack_timer(a->lo, a->hi); return 0;
    case 12: rust ? rs_evil_joseph_pick_helper_summon(a->c) : cpp_evil_joseph_pick_helper_summon(a->c); return 0;
    case 13: rust ? rs_evil_joseph_check_stage(s) : k->cpp_evil_joseph_check_stage(); return 0;
    case 14: rust ? rs_evil_joseph_check_stage_b(s) : k->cpp_evil_joseph_check_stage_b(); return 0;
    case 15: rust ? rs_evil_joseph_boss_resurrect_full(a->c) : cpp_boss_resurrect_full(a->c); return 0;
    case 16: rust ? rs_evil_joseph_fire_attack(a->c, a->t) : cpp_evil_joseph_fire_attack(a->c, a->t); return 0;
    case 17: rust ? rs_evil_joseph_filter_target(a->c, &a->bt) : cpp_evil_joseph_filter_target(a->c, &a->bt); return 0;
    case 18: return rust ? rs_evil_joseph_get_attack_move_id() : cpp_evil_joseph_get_attack_move_id();
    case 19: rust ? rs_evil_joseph_destroy_effects() : cpp_evil_joseph_destroy_effects(); return 0;
    case 20: return rust ? rs_evil_joseph_cam_get_state(shot()) : static_cast<camera_sequence_ej_cpp *>((camera_sequence *)shot())->cpp_get_state();
    case 21: rust ? rs_evil_joseph_cam_read_track(shot(), (File *)fake_file, a->start) : sh->cpp_read_track((File *)fake_file, a->start); return 0;
    case 22: rust ? rs_evil_joseph_cam_sample(shot()) : sh->cpp_sample(); return 0;
    case 23: {
        float r = rust ? rs_evil_joseph_cam_time_left(blend()) : bl->cpp_time_left();
        return fb(r);
    }
    case 24: rust ? rs_evil_joseph_cam_advance(blend(), a->dt) : bl->cpp_advance(a->dt); return 0;
    case 25: rust ? rs_evil_joseph_cam_tracks_clear() : cpp_cutscene_camera_tracks_clear(); return 0;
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
        a0.bt.character = ch(rnd_in(NCHAR));
        a0.bt.dist = rnd_in(4) == 0 ? nudge(a0.c->info->fov_range * 0.9f) : rnd_f(0, 30);
        a0.bt.flags = rnd() & 0x1f;
        a0.n = rnd_in(6);
        for (int k = 0; k < 5; k++) {
            a0.list[k].character = ch(rnd_in(NCHAR));
            a0.list[k].flags = rnd() & 3;
        }
        a0.handle = random_handle();
        static const int ranges[][2] = { { 20000, 30000 }, { 0, 1 }, { 5, 1000000 } };
        int r = rnd_in(5);
        a0.lo = r < 3 ? ranges[r][0] : rnd_in(100000) - 50000;
        a0.hi = r < 3 ? ranges[r][1] : rnd_in(2) ? rnd_in(100000) - 50000 : a0.lo + rnd_in(1 << 24);
        a0.anim = rnd_in(60) - 1;
        a0.start = rnd_in(4) == 0 ? -1.0f : rnd_in(4) == 0 ? shot()->start : rnd_f(0, 20);
        a0.dt = rnd_in(4) == 0 ? 0.0f : rnd_f(0, 0.5f);
        // the frame: result 1 walks to teleports[teleport_index], which select_action set to 1..4 just before
        if (f == 7 && (evil_joseph.teleport_index < 0 || evil_joseph.teleport_index > 4))
            evil_joseph.teleport_index = 1 + rnd_in(4);
        // get_attack_move_id reads the current move without a NULL test (both languages read through it)
        if (f == 18 && evil_joseph.current_move == NULL)
            evil_joseph.current_move = &evil_joseph.moves[0][rnd_in(10)];
        // the helper index: the game's are -1..; a negative one below -1 would index before `helpers` (never made)
        if (evil_joseph.helper_index < -1)
            evil_joseph.helper_index = -1;
        // The width cases: values at the boundaries where an early f32 rounding changes the result (the f64
        // evaluations of the 64-bit build), which random worlds almost never hit.
        if (f == 12 && rnd_in(3) == 0) {
            // pick_helper_summon: dx = 4 - 2^-22 (dd rounds to 16 - 2^-19) and dz^2 = 1.25 * 2^-20: the f64 sum's root
            // rounds to 4 (not too close); the sum rounded to f32 first would give 4 - 2^-22 (too close)
            Character *t = ch((char_index(a0.c) + 1 + rnd_in(NCHAR - 1)) % NCHAR);
            evil_joseph.target_handle = t->handle;
            t->flags &= ~0x80u;
            t->pos.x = 0.0f;
            t->pos.z = 0.0f;
            a0.c->pos.x = 2.0f * (4.0f - 1.0f / 4194304.0f);
            a0.c->pos.z = 2.0f * (float)(sqrt(1.25) / 1024.0);
        }
        if (f == 21 && rnd_in(3) == 0) {
            // read_track: a shot start d after the cutscene start whose d * 4800 lies just below an integer, so that
            // its f32 rounding would truncate one higher
            float first = stream_float(0);
            for (int it = 0; it < 100000; it++) {
                float dd = rnd_f(0.4f, 8.0f);
                float ss = first - dd;
                float d = first - ss;
                double p = (double)d * 4800.0;
                if (ss >= 0.0f && d >= 0.4f && (int)(float)p != (int)p) {
                    a0.start = ss;
                    break;
                }
            }
        }
        uint32_t rand_seed = rnd();
        take(&start);
        if (argc > 3) { // trace: the case about to run (a crash names its case and function)
            fprintf(stderr, "case %ld: %s\n", n, fn_names[f]);
            fflush(stderr);
        }

        args a;
        memcpy(&a, &a0, sizeof a);
        log_len = 0;
        call_log[0] = 0;
        game_rand = rand_seed;
        file_pos = 0;
        next_handle = 700;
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
        file_pos = 0;
        next_handle = 700;
        long long r_rs = call(f, true, &a);
        take(&after_rs);

        runs[f]++;
        const char *what = NULL;
        if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
        else if (memcmp(&a_cpp.bt, &a.bt, sizeof a.bt))
            what = "out-parameter";
        else if (strcmp(log_cpp, call_log))
            what = "call log";
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s\n", n, fn_names[f], what);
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
    printf("evil_joseph difftest: seed %u, %ld cases, %ld differences\n", seed, cases, total);
    for (int f = 0; f < NFN; f++)
        printf("  %-38s %7ld calls %7ld differences\n", fn_names[f], runs[f], diffs[f]);
    return total ? 1 : 0;
}
