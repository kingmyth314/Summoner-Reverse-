// The differential test of the Rust port's boss_ai module (2026-12-14, round 3: src/rust/notes/boss_ai.md;
// tools/rust-boss_ai-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 57 ported functions of game/boss_ai.cpp run on stand-ins. Each case builds a random world: six fake characters
// (zeroed Character records with random types, species, handles, positions, mount links and flags, AI targets, frame
// times, layers, an AI group), their char_info records (attack radius, size, target points, fov range, an alternate
// texture set), living_list and party_list rings, random bytes in every boss state object (with the stages, the
// current-move pointers, the serpent's part slots and handles and the threat tables set to meaningful values), the
// path graphs pf_graphs[3][20] with a few points each, a boss_target list, weights, game_flags, the level name and the
// multiplayer player. Then it calls one function on the C++ reference body (cpp_<name>, game/boss_ai.cpp compiled with
// RUST_BOSS_AI) and, from the same start, on the Rust export (rs_<name>). Compared: the return value, every byte of
// the characters, the char_info records, every boss state object and loose boss variable, the sound timer, the list,
// the out-parameters, and the ordered log of the calls into other C++ (the mocks below, each logging its arguments).
//
// The 171 per-boss functions are generated mocks (mocks.inc: each logs its name and arguments and answers from a hash
// of the case's salt, its id and its arguments; the void ones with a Character flip a flag bit, the remaps write the
// blend set, the filters set a flag), so a call to the wrong boss, a missing call, an extra one or one with other
// arguments shows up. frand and SetRandomTimeout draw from one LCG (as the CRT's rand), reset to the same seed for
// each side. Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include "engine/rust/boss_ai_rust.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"

void serpent_dismount(Character *c);
void tiger_dismount(Character *c);
void phoenix_dismount(Character *c);

// ---- the globals the unit and the glue read (defined here; the rest are the driver's zeroed stubs) ----
Character living_list;
Player party_list;
Character *cur_character;
int game_flags;
level_info_block level_info;
int num_char_infos;
char_info char_infos[256];
const float character_size_heights[4] = { 1.5f, 2.0f, 2.75f, 3.5f };
float character_size_radii[4] = { 0.4f, 0.6f, 1.1f, 1.6f };
int lamp_glow_bitmap;
pf_graph pf_graphs[PF_NUM_SIZES][PF_MAX_LAYERS];
tiger_boss tiger;
serpent_boss serpent;
phoenix_boss phoenix;
ghost_boss ghost;
giant_salamanka_boss gsal;
pyrul_boss pyrul;
titus_boss titus;
machival_boss machival;
evil_joseph_boss evil_joseph;
murod_oni_boss murod_oni;
boss_attack *evil_urath_current_move;
boss_threat murod_threat_table[BOSS_MAX_THREATS];
boss_threat evil_urath_threat_table[BOSS_MAX_THREATS];
GameTimer luminar_attack_timer;
mp_player *mp_local_player;

// ---- a small generator for the worlds (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (float)(rnd() & 0xffffff) / 16777216.0f * (hi - lo); }
static uint32_t hsh(uint32_t a, uint32_t b) { uint32_t h = a * 2654435761u ^ (b + 0x9e3779b9u + (a << 6) + (a >> 2)); h ^= h >> 15; h *= 2246822519u; h ^= h >> 13; return h; }
static uint32_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint32_t case_salt;

// ---- the game's random numbers: one LCG (as the CRT's rand), reset per side ----
static uint32_t game_rand;
static int grand() { game_rand = game_rand * 214013u + 2531011u; return (game_rand >> 16) & 0x7fff; }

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

// ---- the fake world ----
enum { NCHAR = 6, NPARTY = 4, NLIST = 8, NINFO = 8, NPOINTS = 6 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCHAR];
static unsigned char instances[NCHAR][256];
struct alignas(16) player_slot { unsigned char bytes[sizeof(Player)]; };
static player_slot players[NPARTY];
static alt_texture_set alt_sets[2];
static ai_group groups[2];
static pf_vis_node nodes[PF_NUM_SIZES][PF_MAX_LAYERS][NPOINTS];
static vector2 node_pos[PF_NUM_SIZES][PF_MAX_LAYERS][NPOINTS];
static boss_attack moves[16];
static boss_target list[NLIST];
static float weights[10];
static vector3 out_v;
static float out_min, out_max;
static loco_blend_set blend;
static unsigned char mp_player_bytes[256];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static Player *pl(int i) { return (Player *)players[i].bytes; }
static int ci(const void *p)
{
    for (int i = 0; i < NCHAR; i++)
        if (p == ch(i) || p == &ch(i)->ai || p == &ch(i)->combat)
            return i;
    if (p == &living_list)
        return 100;
    return p ? -2 : -1;
}

// ---- the engine mocks ----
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
    logf("get_mount(%d) ", ci(this));
    if (!(mount_flags & 1))
        return NULL;
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == mount_link)
            return ch(i);
    return NULL;
}
static int rider_calls;   // the rider chain of the fake world can be a cycle: cut it after 8 steps (both sides alike)
Character *Character::get_rider()
{
    logf("get_rider(%d) ", ci(this));
    if (++rider_calls > 8)
        return NULL;
    if (!(mount_flags & 2))
        return NULL;
    for (int i = 0; i < NCHAR; i++)
        if (ch(i)->handle == mount_link && ch(i) != this)
            return ch(i);
    return NULL;
}
float Character::distance_between_edges(Character *other, bool a, int b)
{
    logf("distance(%d,%d,%d,%d) ", ci(this), ci(other), a, b);
    uint32_t h = hsh(case_salt ^ fb(pos.x), ci(other) * 7 + b);
    return (h & 1) ? (float)(h % 16) * 0.5f : (float)(h % 1000) / 100.0f;   // a 0.5 grid half the time: ties with the radii
}
float Character::get_698()
{
    logf("get_698(%d) ", ci(this));
    return (float)(hsh(case_salt, handle) % 100) / 250.0f;
}
void Character::get_hit_by_spell(int spell, int source, vector3 *pos, matrix *orient, int source_type, ItemType *item,
                                 float power, int preloaded)
{
    logf("hit_by_spell(%d,%d,%d,%p,%p,%d,%p,%08x,%d) ", ci(this), spell, source, (void *)pos, (void *)orient, source_type,
         (void *)item, fb(power), preloaded);
}
int fx_create_spell_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *orient)
{
    logf("fx_at(%d,%d,%d,%d,%p,%p) ", spell, caster, owner, ms, (void *)pos, (void *)orient);
    return 3;
}
void GameTimer::SetTimeout(int ms)
{
    logf("SetTimeout(%d) ", ms);
    value = ms + 1000;
}
void GameTimer::SetRandomTimeout(int lo, int hi)
{
    int r = grand();
    logf("SetRandomTimeout(%d,%d)=%d ", lo, hi, r);
    value = r % (hi - lo + 1) + lo;
}
bool GameTimer::elapsed()
{
    logf("elapsed(%d) ", value);
    return value >= 0 && (hsh(case_salt, value) & 1);
}
Character *living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a, int layer, int level,
                                int unused, bool placed)
{
    logf("living_entity_create(%d,%d,%08x,%p,%d,%d,%d,%d,%d) ", type, info, fb(pos->x), (void *)orient, a, layer, level, unused, placed);
    return (hsh(case_salt, info) % 3) ? ch(hsh(case_salt, 9) % NCHAR) : NULL;
}
int ai_state::add_move_to_timed(vector3 *pos, int layer, float f, bool walk, int ms)
{
    logf("add_move_to_timed(%d,%08x,%08x,%08x,%d,%08x,%d,%d) ", ci(this), fb(pos->x), fb(pos->y), fb(pos->z), layer, fb(f), walk, ms);
    return 1;
}
float vector2::len_sq() const { return x * x + y * y; }
int living_combat::get_special_skill() { logf("get_special_skill(%d) ", ci(this)); return hsh(case_salt, 77) % 2 ? SKILL_SERPENT_WHIP_MULTI : 3; }
void living_combat::set_40(int n) { logf("set_40(%d,%d) ", ci(this), n); }
void ai_score_target(ai_target_query *q, bool boss_list)
{
    logf("ai_score_target(%d,%d,%d,%08x,%p,%d) ", ci(q->self), ci(q->candidate), q->_unk08, fb(q->best), (void *)q->result, boss_list);
    if (hsh(case_salt, ci(q->candidate)) & 1)
        q->best *= 0.5f;
}
float frand()
{
    int g = grand();
    if ((g & 3) == 0)
        g &= 0x6000;   // a quarter of the rolls exactly 0, 1/4, 1/2 or 3/4: ties with the weights and thresholds
    float f = (float)g * (1.0f / 32768.0f);
    logf("frand=%08x ", fb(f));
    return f;
}
int sound_play_3d_at(int sound, const vector3 *pos) { logf("sound(%d,%08x) ", sound, fb(pos->x)); return 0; }
int effects_load_preload_rfx() { logf("preload_rfx "); return 0; }
void character_instance::page_in_textures() { logf("page_in_textures(%p) ", (void *)this); }
void gr_page_in(int bm, int flags) { logf("gr_page_in(%d,%d) ", bm, flags); }
void charinfo_page_in_sounds(char_info *info) { logf("page_in_sounds(%p) ", (void *)info); }
int snd_load(int handle, bool streamed) { logf("snd_load(%d,%d) ", handle, streamed); return 0; }

// ---- the per-boss mocks (generated) ----
#include "mocks.inc"

// ---- the public names: the C++ bodies call each other by them; here they go to the C++ bodies, so the C++ side of a
// case is the C++ alone (tools/rust-boss_ai-difftest.mjs renames the glue object's other functions, so these win; the
// glue still provides the Rust's shims rs_cb_ba_* and rs_ba_refs) ----
static ai_state_ba_cpp *cpp_ai(ai_state *s) { return static_cast<ai_state_ba_cpp *>(s); }
void ai_state::boss_ai_unload() { cpp_ai(this)->cpp_boss_ai_unload(); }
void ai_state::boss_ai_load() { cpp_ai(this)->cpp_boss_ai_load(); }
void ai_state::boss_ai_check_stage() { cpp_ai(this)->cpp_boss_ai_check_stage(); }
void ai_state::boss_ai_idle_dispatch() { cpp_ai(this)->cpp_boss_ai_idle_dispatch(); }
void ai_state::boss_ai_frame() { cpp_ai(this)->cpp_boss_ai_frame(); }
void ai_state::boss_threat_decay() { cpp_ai(this)->cpp_boss_threat_decay(); }
float ai_state::boss_turn_rate_override() { return cpp_ai(this)->cpp_boss_turn_rate_override(); }
int ai_state::boss_get_attack_move_id() { return cpp_ai(this)->cpp_boss_get_attack_move_id(); }
void ai_state::boss_get_move_range(float *a, float *b) { cpp_ai(this)->cpp_boss_get_move_range(a, b); }
bool boss_cast_special_dispatch(Character *c, int a) { return cpp_boss_cast_special_dispatch(c, a); }
void boss_attack_trigger_dispatch(Character *b, Character *t) { cpp_boss_attack_trigger_dispatch(b, t); }
bool boss_move_target_in_range(Character *b, Character *t, boss_attack *m) { return cpp_boss_move_target_in_range(b, t, m); }
bool boss_move_in_range_dispatch(Character *b, Character *t) { return cpp_boss_move_in_range_dispatch(b, t); }
bool boss_attack_stuns_dispatch(int s) { return cpp_boss_attack_stuns_dispatch(s); }
bool boss_attack_knocks_down_dispatch(int s) { return cpp_boss_attack_knocks_down_dispatch(s); }
boss_threat *boss_get_threat_table(Character *b) { return cpp_boss_get_threat_table(b); }
void boss_threat_add(Character *b, float a, int h, int f) { cpp_boss_threat_add(b, a, h, f); }
bool species_is_boss(int s) { return cpp_species_is_boss(s); }
float charinfo_boss_height(char_info *i) { return cpp_charinfo_boss_height(i); }
float charinfo_boss_radius(char_info *i) { return cpp_charinfo_boss_radius(i); }
bool boss_stage_attack_enabled_dispatch(int s, int i) { return cpp_boss_stage_attack_enabled_dispatch(s, i); }
void boss_anim_remap_in(Character *c, int *a) { cpp_boss_anim_remap_in(c, a); }
void boss_anim_remap_out(Character *c, int *a) { cpp_boss_anim_remap_out(c, a); }
int charinfo_index_from_species(int s) { return cpp_charinfo_index_from_species(s); }
bool boss_ensure_mount(Character *b) { return cpp_boss_ensure_mount(b); }
void boss_mount_pick_flee_point(Character *m, vector3 *o) { cpp_boss_mount_pick_flee_point(m, o); }
void boss_release_mount(Character *r) { cpp_boss_release_mount(r); }
int character_target_point_count(Character *c) { return cpp_character_target_point_count(c); }
void boss_counter_hit_dispatch(Character *a, Character *d) { cpp_boss_counter_hit_dispatch(a, d); }
void boss_set_ride_anims(Character *c) { cpp_boss_set_ride_anims(c); }
void boss_script_hook_stub(Character *c) { cpp_boss_script_hook_stub(c); }
void boss_set_foot_anims(Character *c) { cpp_boss_set_foot_anims(c); }
void boss_dismount_dispatch(Character *c) { cpp_boss_dismount_dispatch(c); }
bool boss_species_mounted_stage(int s) { return cpp_boss_species_mounted_stage(s); }
bool species_is_boss_b(int s) { return cpp_species_is_boss_b(s); }
void boss_ai_do_frame_hook(Character *c) { cpp_boss_ai_do_frame_hook(c); }
void boss_clear_current_move(Character *c) { cpp_boss_clear_current_move(c); }
bool boss_get_attack_range(Character *c, float *o) { return cpp_boss_get_attack_range(c, o); }
bool serpent_part_on_hit(Character *c) { return cpp_serpent_part_on_hit(c); }
bool character_is_serpent_part(Character *c) { return cpp_character_is_serpent_part(c); }
bool boss_attack_test_dispatch(living_combat *lc) { return cpp_boss_attack_test_dispatch(lc); }
bool boss_attack_resolve_dispatch(living_combat *lc) { return cpp_boss_attack_resolve_dispatch(lc); }
bool character_is_not_boss(Character *c) { return cpp_character_is_not_boss(c); }
bool boss_move_trigger_dispatch(Character *c) { return cpp_boss_move_trigger_dispatch(c); }
bool character_uses_pathfinding(Character *c) { return cpp_character_uses_pathfinding(c); }
bool boss_hook_dispatch_51_c1(Character *b, Character *t) { return cpp_boss_hook_dispatch_51_c1(b, t); }
int boss_threat_find(int h, boss_threat *t) { return cpp_boss_threat_find(h, t); }
void boss_target_filter_dispatch(Character *b, boss_target *t) { cpp_boss_target_filter_dispatch(b, t); }
int boss_target_list_build(Character *b, boss_target *l, boss_threat *t) { return cpp_boss_target_list_build(b, l, t); }
int boss_target_list_pick(boss_target *l, int n, boss_threat *t, int c, bool e, unsigned int m) { return cpp_boss_target_list_pick(l, n, t, c, e, m); }
void rider_unlink_mount(Character *r) { cpp_rider_unlink_mount(r); }
int rand_int_range(int lo, int hi) { return cpp_rand_int_range(lo, hi); }
int rand_weighted_index(float *w, int n) { return cpp_rand_weighted_index(w, n); }
void boss_rider_sound_timer_reset() { cpp_boss_rider_sound_timer_reset(); }
void boss_rider_random_sound(vector3 *p) { cpp_boss_rider_random_sound(p); }
void level_preload_effects() { cpp_level_preload_effects(); }
void level_page_in_characters() { cpp_level_page_in_characters(); }

// ---- the state of a case ----
struct snapshot {
    char_slot c[NCHAR];
    char_info infos[NINFO];
    tiger_boss tg;
    serpent_boss sp;
    phoenix_boss px;
    ghost_boss gh;
    giant_salamanka_boss gs;
    pyrul_boss py;
    titus_boss ti;
    machival_boss ma;
    evil_joseph_boss ej;
    murod_oni_boss mo;
    boss_attack *eu_move;
    boss_threat mt[BOSS_MAX_THREATS], et[BOSS_MAX_THREATS];
    GameTimer lum, sound;
    boss_target l[NLIST];
    float w[10];
    vector3 ov;
    float omin, omax;
    loco_blend_set bl;
    Character *list_next;
    int gflags;
};
#define SNAP_ALL(X)                                                                                                    \
    X(c, chars) X(tg, tiger) X(sp, serpent) X(px, phoenix) X(gh, ghost) X(gs, gsal) X(py, pyrul) X(ti, titus)          \
    X(ma, machival) X(ej, evil_joseph) X(mo, murod_oni) X(eu_move, evil_urath_current_move) X(mt, murod_threat_table)   \
    X(et, evil_urath_threat_table) X(lum, luminar_attack_timer) X(sound, boss_rider_sound_timer) X(l, list)             \
    X(w, weights) X(ov, out_v) X(omin, out_min) X(omax, out_max) X(bl, blend) X(list_next, living_list.live_next)      \
    X(gflags, game_flags)
static void take(snapshot *s)
{
#define T_(f, g) memcpy(&s->f, &g, sizeof s->f);
    SNAP_ALL(T_)
#undef T_
    memcpy(s->infos, char_infos, sizeof s->infos);
}
static void put(const snapshot *s)
{
#define P_(f, g) memcpy(&g, &s->f, sizeof s->f);
    SNAP_ALL(P_)
#undef P_
    memcpy(char_infos, s->infos, sizeof s->infos);
}
// The first differing part, or NULL.
static const char *differs(const snapshot *a, const snapshot *b)
{
#define D_(f, g) if (memcmp(&a->f, &b->f, sizeof a->f)) return #g;
    SNAP_ALL(D_)
#undef D_
    if (memcmp(a->infos, b->infos, sizeof a->infos))
        return "char_infos";
    return NULL;
}

static const int species_pool[] = { SPECIES_LUMINAR, SPECIES_TIGER_RIDER, SPECIES_PHOENIX_RIDER, SPECIES_SERPENT_RIDER,
                                    SPECIES_GHOST_RIDER, SPECIES_TENTACLE_BEAST, SPECIES_GIANT_SALAMANKA, SPECIES_EVIL_URATH,
                                    SPECIES_MUROD, SPECIES_MUROD_ONI, SPECIES_TITUS, SPECIES_PYRUL, SPECIES_MACHIVAL,
                                    SPECIES_EVIL_JOSEPH, SPECIES_BOSS_MOUNT, 0x43, 0x56, 0x5b, 0xc6 };
enum { NSPECIES = sizeof species_pool / sizeof species_pool[0] };
static int rnd_species() { return species_pool[rnd_in(NSPECIES)]; }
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
static void rnd_bytes(void *p, size_t n)
{
    unsigned char *b = (unsigned char *)p;
    for (size_t k = 0; k < n; k++)
        b[k] = (unsigned char)rnd();
}
static boss_attack *rnd_move(bool may_null)
{
    if (may_null && rnd_in(5) == 0)
        return NULL;
    return &moves[rnd_in(16)];
}
static void rnd_threats(boss_threat *t)
{
    for (int k = 0; k < BOSS_MAX_THREATS; k++) {
        t[k].handle = random_handle();
        for (int j = 0; j < 4; j++)
            t[k].threat[j] = rnd_in(4) == 0 ? 0.0f : rnd_f(-500.0f, 300.0f);
        t[k].timer.value = rnd_in(6) == 0 ? -1 : rnd_in(100000);
    }
}

static void random_world(int f)
{
    memset(chars, 0, sizeof chars);
    memset(char_infos, 0, sizeof(char_info) * NINFO);
    memset(players, 0, sizeof players);
    case_salt = rnd();
    num_char_infos = rnd_in(NINFO + 1);
    for (int k = 0; k < NINFO; k++) {
        char_info *info = &char_infos[k];
        info->species = rnd_species();
        info->size = (f == 23 || f == 24) ? rnd_in(PF_NUM_SIZES) : rnd_in(4);   // the flee point indexes pf_graphs[size]
        info->attack_radius = rnd_in(2) ? (float)rnd_in(16) * 0.5f : rnd_f(0.5f, 6.0f);
        info->num_target_points = (short)(rnd_in(7) - 1);
        info->fov_range = rnd_f(2.0f, 40.0f);
        info->alt_parent = rnd_in(3) == 0 ? &char_infos[rnd_in(NINFO)] : NULL;
        info->alt_textures = &alt_sets[rnd_in(2)];
    }
    for (int k = 0; k < 2; k++) {
        alt_sets[k].count = (ushort)rnd_in(16);
        for (int j = 0; j < 15; j++)
            alt_sets[k].bitmaps[j] = rnd_in(200) - 1;
        groups[k].count = rnd_in(7);
    }
    for (int i = 0; i < NCHAR; i++) {
        Character *c = ch(i);
        c->info = &char_infos[rnd_in(NINFO)];
        c->instance = (character_instance *)instances[i];
        c->handle = 100 + i * 3 + rnd_in(3);
        c->type = (int[]){ 9, 9, 9, 7, 7, 4 }[rnd_in(6)];
        c->ai.owner = c;
        c->combat.owner = c;
        c->pos = rnd_v(30.0f);
        c->flags = rnd() & 0xffff;
        c->obj_flags = rnd() & 0xf;
        c->mount_flags = rnd_in(4);
        c->frametime = rnd_in(5) == 0 ? 0.0f : rnd_f(0.0f, 0.1f);
        c->layer = rnd_in(PF_MAX_LAYERS);
        c->ai.target = random_handle();
        c->ai._unk7c = rnd_in(6) - 1;
        c->ai.attack_range = rnd_f(0.0f, 9.0f);
        c->ai.group = rnd_in(4) ? &groups[rnd_in(2)] : NULL;
    }
    for (int i = 0; i < NCHAR; i++)
        ch(i)->mount_link = random_handle();
    if (f == 23 || f == 24)
        for (int i = 0; i < NCHAR; i++) {
            ch(i)->pos.x = (float)(rnd_in(3) - 1);
            ch(i)->pos.z = (float)(rnd_in(3) - 1);
        }
    for (int k = 0; k < 2; k++)
        for (int j = 0; j < 6; j++)
            groups[k].members[j] = random_handle();
    // living_list: a ring through a random subset (sometimes empty), as the game keeps it circular
    Character *prev = &living_list;
    for (int i = 0; i < NCHAR; i++) {
        if (rnd_in(5) == 0)
            continue;
        prev->live_next = ch(i);
        prev = ch(i);
    }
    prev->live_next = &living_list;
    Player *pp = &party_list;
    int np = rnd_in(NPARTY + 1);
    for (int i = 0; i < np; i++) {
        pl(i)->handle = random_handle();
        pp->next = pl(i);
        pp = pl(i);
    }
    pp->next = &party_list;
    cur_character = ch(rnd_in(NCHAR));
    game_flags = (rnd_in(4) ? GF_SINGLE_PLAYER : 0) | (rnd() & (2 | 0x20 | 0x200));
    rnd_bytes(mp_player_bytes, sizeof mp_player_bytes);
    mp_local_player = rnd_in(3) ? (mp_player *)mp_player_bytes : NULL;
    static const char *const levels[] = { "Liangshan", "jadetemple", "rand_hills01", "LIANGSHAN", "lenele1" };
    strcpy(level_info.filename, levels[rnd_in(5)]);
    lamp_glow_bitmap = rnd_in(3) ? rnd_in(50) : -1;
    // the path graphs (the size / layer the mount picks)
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < PF_MAX_LAYERS; l++) {
            pf_graphs[s][l].count = rnd_in(NPOINTS + 1);
            pf_graphs[s][l].points = nodes[s][l];
            for (int k = 0; k < NPOINTS; k++) {
                bool grid = f == 23 || f == 24 || rnd_in(8) == 0;   // integer points: equal distances (the > test's ties)
                node_pos[s][l][k].x = grid ? (float)(rnd_in(5) - 2) : rnd_f(-50.0f, 50.0f);
                node_pos[s][l][k].y = grid ? (float)(rnd_in(5) - 2) : rnd_f(-50.0f, 50.0f);
                nodes[s][l][k].pos = &node_pos[s][l][k];
            }
        }
    // the boss records and states
    for (int k = 0; k < 16; k++) {
        moves[k].range_min = rnd_f(0.0f, 4.0f);
        moves[k].range_max = rnd_in(2) ? (float)rnd_in(16) * 0.5f : rnd_f(0.0f, 12.0f);
        moves[k].spell = rnd_in(4) == 0 ? -1 : (int[]){ SPELL_NIGHTMARE, SPELL_GHOST_DEATH, 5, 0x1e }[rnd_in(4)];
        moves[k].variation = rnd_in(3) == 0 ? 0xbb : rnd_in(0xc2);
        moves[k].flags = rnd() & 0x1f;
    }
    rnd_bytes(&tiger, sizeof tiger);
    rnd_bytes(&serpent, sizeof serpent);
    rnd_bytes(&phoenix, sizeof phoenix);
    rnd_bytes(&ghost, sizeof ghost);
    rnd_bytes(&gsal, sizeof gsal);
    rnd_bytes(&pyrul, sizeof pyrul);
    rnd_bytes(&titus, sizeof titus);
    rnd_bytes(&machival, sizeof machival);
    rnd_bytes(&evil_joseph, sizeof evil_joseph);
    rnd_bytes(&murod_oni, sizeof murod_oni);
    tiger_stage = rnd_in(5);
    serpent_stage = rnd_in(5);
    phoenix_stage = rnd_in(5);
    ghost_stage = rnd_in(5);
    bool null_ok = f != 25;   // boss_get_attack_move_id reads through the pointers without a test (as the game)
    tiger_cur_move = rnd_move(null_ok);
    phoenix_cur_attack = rnd_move(null_ok);
    ghost_cur_move = rnd_move(null_ok);
    titus_current_move = rnd_move(null_ok);
    pyrul_cur_move = rnd_move(null_ok);
    murod_oni_current_move = rnd_move(null_ok);
    evil_urath_current_move = rnd_move(null_ok);
    evil_joseph_current_move = rnd_move(null_ok);
    machival_current_move = rnd_move(null_ok);
    for (int k = 0; k < 4; k++)
        serpent_part_busy[k < 3 ? k : 2] = rnd_move(true);
    for (int k = 0; k < 3; k++)
        serpent_part_move[k] = rnd_in(0xc2);
    serpent_handle = rnd_in(2) ? ch(rnd_in(NCHAR))->handle : 950;
    serpent_timer_attack.value = rnd_in(10000);
    boss_threat *tables[] = { giant_salamanka_threat_table, tiger_threat_table, serpent_threat_table, phoenix_threat_table,
                              ghost_rider_threat_table, titus_threat_table, pyrul_threat_table, murod_oni_threat_table,
                              murod_threat_table, evil_urath_threat_table, evil_joseph_threat_table };
    for (boss_threat *t : tables)
        rnd_threats(t);
    luminar_attack_timer.value = rnd_in(10000);
    boss_rider_sound_timer.value = rnd_in(6) == 0 ? -1 : rnd_in(10000);
    // the out-parameters and inputs
    for (int k = 0; k < NLIST; k++) {
        list[k].character = k && rnd_in(8) == 0 ? NULL : ch(rnd_in(NCHAR));   // entry 0 never NULL: a roll of 0 picks it unread
        list[k].dist = rnd_in(10) == 0 ? 1000.0f : rnd_f(0.0f, 30.0f);
        list[k].score = rnd_f(0.0f, 1.0f);
        list[k].flags = rnd() & 0xff;
    }
    for (int k = 0; k < 10; k++)
        weights[k] = rnd_in(2) ? (float)rnd_in(3) : rnd_in(5) == 0 ? 0.0f : rnd_f(0.0f, 5.0f);   // small integers: exact cumulative quarters
    out_v = rnd_v(10.0f);
    out_min = rnd_f(-1, 1);
    out_max = rnd_f(-1, 1);
    blend.count = rnd_in(3);
    for (int k = 0; k < 2; k++) {
        blend.anim[k] = rnd_in(20);
        blend.weight[k] = rnd_f(0, 1);
    }
}

// ---- one call, on one side ----
enum { NFUNC = RS_BA_FUNCTIONS };
static const char *const names[NFUNC] = {
    "boss_ai_unload", "boss_ai_load", "boss_ai_check_stage", "boss_ai_idle_dispatch", "boss_ai_frame",
    "boss_cast_special_dispatch", "boss_attack_trigger_dispatch", "boss_move_target_in_range",
    "boss_move_in_range_dispatch", "boss_attack_stuns_dispatch", "boss_attack_knocks_down_dispatch",
    "boss_get_threat_table", "boss_threat_decay", "boss_threat_add", "species_is_boss", "charinfo_boss_height",
    "charinfo_boss_radius", "boss_stage_attack_enabled_dispatch", "boss_anim_remap_in", "boss_anim_remap_out",
    "boss_turn_rate_override", "charinfo_index_from_species", "boss_ensure_mount", "boss_mount_pick_flee_point",
    "boss_release_mount", "boss_get_attack_move_id", "character_target_point_count", "boss_counter_hit_dispatch",
    "boss_set_ride_anims", "boss_script_hook_stub", "boss_set_foot_anims", "boss_dismount_dispatch",
    "boss_species_mounted_stage", "species_is_boss_b", "boss_ai_do_frame_hook", "boss_clear_current_move",
    "boss_get_move_range", "boss_get_attack_range", "serpent_part_on_hit", "character_is_serpent_part",
    "boss_attack_test_dispatch", "boss_attack_resolve_dispatch", "character_is_not_boss", "boss_move_trigger_dispatch",
    "character_uses_pathfinding", "boss_hook_dispatch_51_c1", "boss_threat_find", "boss_target_filter_dispatch",
    "boss_target_list_build", "boss_target_list_pick", "rider_unlink_mount", "rand_int_range", "rand_weighted_index",
    "boss_rider_sound_timer_reset", "boss_rider_random_sound", "level_preload_effects", "level_page_in_characters",
};
struct args {
    Character *a, *b;
    int i, j, k;
    float x;
    bool e;
    unsigned int mask;
    boss_threat *table;
    char_info *info;
    boss_attack *move;
};
static uint64_t fbits(float v) { return fb(v); }
static uint64_t call(int f, bool rust, const args &g)
{
    Character *a = g.a, *b = g.b;
    ai_state *s = &a->ai;
    living_combat *lc = &a->combat;
#define SIDE(rs, cpp) (rust ? (rs) : (cpp))
#define SIDE_V(rs, cpp) do { if (rust) rs; else cpp; } while (0)
    switch (f) {
    case 0: SIDE_V(rs_boss_ai_unload(s), cpp_ai(s)->cpp_boss_ai_unload()); return 0;
    case 1: SIDE_V(rs_boss_ai_load(s), cpp_ai(s)->cpp_boss_ai_load()); return 0;
    case 2: SIDE_V(rs_boss_ai_check_stage(s), cpp_ai(s)->cpp_boss_ai_check_stage()); return 0;
    case 3: SIDE_V(rs_boss_ai_idle_dispatch(s), cpp_ai(s)->cpp_boss_ai_idle_dispatch()); return 0;
    case 4: SIDE_V(rs_boss_ai_frame(s), cpp_ai(s)->cpp_boss_ai_frame()); return 0;
    case 5: return SIDE(rs_boss_cast_special_dispatch(a, g.i), cpp_boss_cast_special_dispatch(a, g.i));
    case 6: SIDE_V(rs_boss_attack_trigger_dispatch(a, b), cpp_boss_attack_trigger_dispatch(a, b)); return 0;
    case 7: return SIDE(rs_boss_move_target_in_range(a, b, g.move), cpp_boss_move_target_in_range(a, b, g.move));
    case 8: return SIDE(rs_boss_move_in_range_dispatch(a, b), cpp_boss_move_in_range_dispatch(a, b));
    case 9: return SIDE(rs_boss_attack_stuns_dispatch(g.i), cpp_boss_attack_stuns_dispatch(g.i));
    case 10: return SIDE(rs_boss_attack_knocks_down_dispatch(g.i), cpp_boss_attack_knocks_down_dispatch(g.i));
    case 11: return (uint64_t)(uintptr_t)SIDE(rs_boss_get_threat_table(a), cpp_boss_get_threat_table(a));
    case 12: SIDE_V(rs_boss_threat_decay(s), cpp_ai(s)->cpp_boss_threat_decay()); return 0;
    case 13: SIDE_V(rs_boss_threat_add(a, g.x, g.j, g.k), cpp_boss_threat_add(a, g.x, g.j, g.k)); return 0;
    case 14: return SIDE(rs_species_is_boss(g.i), cpp_species_is_boss(g.i));
    case 15: return fbits(SIDE(rs_charinfo_boss_height(g.info), cpp_charinfo_boss_height(g.info)));
    case 16: return fbits(SIDE(rs_charinfo_boss_radius(g.info), cpp_charinfo_boss_radius(g.info)));
    case 17: return SIDE(rs_boss_stage_attack_enabled_dispatch(g.i, g.j), cpp_boss_stage_attack_enabled_dispatch(g.i, g.j));
    case 18: SIDE_V(rs_boss_anim_remap_in(a, (int *)&blend), cpp_boss_anim_remap_in(a, (int *)&blend)); return 0;
    case 19: SIDE_V(rs_boss_anim_remap_out(a, (int *)&blend), cpp_boss_anim_remap_out(a, (int *)&blend)); return 0;
    case 20: return fbits(SIDE(rs_boss_turn_rate_override(s), cpp_ai(s)->cpp_boss_turn_rate_override()));
    case 21: return (uint32_t)SIDE(rs_charinfo_index_from_species(g.i), cpp_charinfo_index_from_species(g.i));
    case 22: return SIDE(rs_boss_ensure_mount(a), cpp_boss_ensure_mount(a));
    case 23: SIDE_V(rs_boss_mount_pick_flee_point(a, &out_v), cpp_boss_mount_pick_flee_point(a, &out_v)); return 0;
    case 24: SIDE_V(rs_boss_release_mount(a), cpp_boss_release_mount(a)); return 0;
    case 25: return (uint32_t)SIDE(rs_boss_get_attack_move_id(s), cpp_ai(s)->cpp_boss_get_attack_move_id());
    case 26: return (uint32_t)SIDE(rs_character_target_point_count(a), cpp_character_target_point_count(a));
    case 27: SIDE_V(rs_boss_counter_hit_dispatch(a, b), cpp_boss_counter_hit_dispatch(a, b)); return 0;
    case 28: SIDE_V(rs_boss_set_ride_anims(a), cpp_boss_set_ride_anims(a)); return 0;
    case 29: SIDE_V(rs_boss_script_hook_stub(a), cpp_boss_script_hook_stub(a)); return 0;
    case 30: SIDE_V(rs_boss_set_foot_anims(a), cpp_boss_set_foot_anims(a)); return 0;
    case 31: SIDE_V(rs_boss_dismount_dispatch(a), cpp_boss_dismount_dispatch(a)); return 0;
    case 32: return SIDE(rs_boss_species_mounted_stage(g.i), cpp_boss_species_mounted_stage(g.i));
    case 33: return SIDE(rs_species_is_boss_b(g.i), cpp_species_is_boss_b(g.i));
    case 34: SIDE_V(rs_boss_ai_do_frame_hook(a), cpp_boss_ai_do_frame_hook(a)); return 0;
    case 35: SIDE_V(rs_boss_clear_current_move(a), cpp_boss_clear_current_move(a)); return 0;
    case 36: {
        float *mn = g.e ? &out_max : &out_min;   // sometimes the same float twice (the C++ reads *max back)
        SIDE_V(rs_boss_get_move_range(s, mn, &out_max), cpp_ai(s)->cpp_boss_get_move_range(mn, &out_max));
        return 0;
    }
    case 37: return SIDE(rs_boss_get_attack_range(a, &out_min), cpp_boss_get_attack_range(a, &out_min));
    case 38: return SIDE(rs_serpent_part_on_hit(a), cpp_serpent_part_on_hit(a));
    case 39: return SIDE(rs_character_is_serpent_part(a), cpp_character_is_serpent_part(a));
    case 40: return SIDE(rs_boss_attack_test_dispatch(lc), cpp_boss_attack_test_dispatch(lc));
    case 41: return SIDE(rs_boss_attack_resolve_dispatch(lc), cpp_boss_attack_resolve_dispatch(lc));
    case 42: return SIDE(rs_character_is_not_boss(a), cpp_character_is_not_boss(a));
    case 43: return SIDE(rs_boss_move_trigger_dispatch(a), cpp_boss_move_trigger_dispatch(a));
    case 44: return SIDE(rs_character_uses_pathfinding(a), cpp_character_uses_pathfinding(a));
    case 45: return SIDE(rs_boss_hook_dispatch_51_c1(a, b), cpp_boss_hook_dispatch_51_c1(a, b));
    case 46: return (uint32_t)SIDE(rs_boss_threat_find(g.j, g.table), cpp_boss_threat_find(g.j, g.table));
    case 47: SIDE_V(rs_boss_target_filter_dispatch(a, &list[g.k]), cpp_boss_target_filter_dispatch(a, &list[g.k])); return 0;
    case 48: return (uint32_t)SIDE(rs_boss_target_list_build(a, list, g.table), cpp_boss_target_list_build(a, list, g.table));
    case 49: return (uint32_t)SIDE(rs_boss_target_list_pick(list, g.k, g.table, g.j, g.e, g.mask),
                                   cpp_boss_target_list_pick(list, g.k, g.table, g.j, g.e, g.mask));
    case 50: SIDE_V(rs_rider_unlink_mount(a), cpp_rider_unlink_mount(a)); return 0;
    case 51: return (uint32_t)SIDE(rs_rand_int_range(g.i, g.j), cpp_rand_int_range(g.i, g.j));
    case 52: return (uint32_t)SIDE(rs_rand_weighted_index(weights, g.k), cpp_rand_weighted_index(weights, g.k));
    case 53: SIDE_V(rs_boss_rider_sound_timer_reset(), cpp_boss_rider_sound_timer_reset()); return 0;
    case 54: SIDE_V(rs_boss_rider_random_sound(&out_v), cpp_boss_rider_random_sound(&out_v)); return 0;
    case 55: SIDE_V(rs_level_preload_effects(), cpp_level_preload_effects()); return 0;
    case 56: SIDE_V(rs_level_page_in_characters(), cpp_level_page_in_characters()); return 0;
    }
    return 0;
}

static snapshot s0, s_cpp, s_rs;
static char log_cpp[sizeof call_log];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    rng_state = 0x9e3779b97f4a7c15ull ^ (uint64_t)(argc > 2 ? atol(argv[2]) : 1);
    static long calls[NFUNC], diffs[NFUNC];
    long total = 0;
    boss_threat *tables[] = { giant_salamanka_threat_table, tiger_threat_table, serpent_threat_table, phoenix_threat_table,
                              ghost_rider_threat_table, titus_threat_table, pyrul_threat_table, murod_oni_threat_table,
                              murod_threat_table, evil_urath_threat_table, evil_joseph_threat_table };
    for (long n = 0; n < cases; n++) {
        int f = (int)(n % NFUNC);
        random_world(f);
        args g;
        g.a = ch(rnd_in(NCHAR));
        g.b = ch(rnd_in(NCHAR));
        g.i = rnd_in(4) ? rnd_species() : rnd_in(300) - 20;
        g.j = random_handle();
        g.k = rnd_in(NLIST + 1);
        g.x = rnd_f(-300.0f, 50.0f);
        g.e = rnd() & 1;
        g.mask = (unsigned int[]){ 0x80000000u, 0, 1, 2, 6, 0x10 }[rnd_in(6)];
        g.table = tables[rnd_in(11)];
        g.info = &char_infos[rnd_in(NINFO)];
        g.move = rnd_in(4) ? &moves[rnd_in(16)] : NULL;
        if (f == 13)
            g.k = rnd_in(3) == 0;   // threat_add's flag
        if (f == 17 || f == 51)
            g.j = rnd_in(f == 17 ? 10 : 9000) - (f == 51 ? 1000 : 0);
        if (f == 51)
            g.i = rnd_in(5000) - 1000;
        if (f == 52)
            g.k = rnd_in(11);
        if (f == 47)
            g.k = rnd_in(NLIST);
        if (f == 48)   // the list holds one entry per group member / party record
            for (int k = 0; k < 2; k++)
                groups[k].count = rnd_in(7);
        if (f == 20) {
            g.a->type = 9;
            g.a->info->species = rnd_in(2) ? SPECIES_TIGER_RIDER : SPECIES_SERPENT_RIDER;
            g.a->mount_flags &= ~2;
            tiger_stage = rnd_in(3) ? 2 : rnd_in(4);
            serpent_stage = rnd_in(3) ? 1 : rnd_in(4);
            g.a->ai.target = ch(rnd_in(NCHAR))->handle;
        }
        if (f == 51 && rnd_in(2)) {   // ranges large enough for the f32 rounding of the product to cross an integer
            g.i = (int)(rnd() % 2000000000u) - 1000000000;
            g.j = g.i + (int)(rnd() % 1000000000u);
        }
        uint32_t seed = rnd();
        take(&s0);
        // the C++ side
        game_rand = seed;
        log_len = 0;
        call_log[0] = 0;
        rider_calls = 0;
        uint64_t r_cpp = call(f, false, g);
        uint32_t rand_cpp = game_rand;
        take(&s_cpp);
        memcpy(log_cpp, call_log, log_len + 1);
        size_t len_cpp = log_len;
        // the Rust side, from the same start
        put(&s0);
        game_rand = seed;
        log_len = 0;
        call_log[0] = 0;
        rider_calls = 0;
        uint64_t r_rs = call(f, true, g);
        take(&s_rs);
        const char *why = NULL;
        if (r_cpp != r_rs)
            why = "result";
        else if (rand_cpp != game_rand)
            why = "rand";
        else if (len_cpp != log_len || memcmp(log_cpp, call_log, log_len))
            why = "call log";
        else
            why = differs(&s_cpp, &s_rs);
        calls[f]++;
        if (why) {
            diffs[f]++;
            total++;
            if (diffs[f] <= 3)
                printf("case %ld %s: %s differs (result cpp %llx rs %llx)\n  cpp: %.300s\n  rs:  %.300s\n", n, names[f], why,
                       (unsigned long long)r_cpp, (unsigned long long)r_rs, log_cpp, call_log);
        }
    }
    printf("boss_ai difftest: %ld cases, per function:\n", cases);
    for (int f = 0; f < NFUNC; f++)
        printf("  %-36s %ld calls %ld differences\n", names[f], calls[f], diffs[f]);
    printf("boss_ai difftest: %ld differences\n", total);
    return total ? 1 : 0;
}
