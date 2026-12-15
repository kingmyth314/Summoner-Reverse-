// The differential test of the Rust port's goals_doors module (2026-12-15, round 4: src/rust/notes/goals_doors.md;
// tools/rust-goals_doors-difftest.mjs builds and runs it). Not original code, no game files.
//
// Every one of the 65 ported functions of game/unnamed_goals_doors_0x475180.cpp is called here directly, in turn, on
// random fake worlds: four characters with AI states and goal slots, their player records, a multiplayer player list,
// twelve level objects with door records (sorted by level object), a name index, navpoints, vis sets, named paths,
// waving records, navigation edges and wall-grid cells, the net handle map and the packet table. Each case calls one
// function on the C++ reference body (cpp_<name>, the unit compiled with RUST_GOALS_DOORS) and, from the same start, on
// the Rust export (rs_goals_doors_<name>). The game functions they call are mocks below: each logs its arguments
// (objects by name, floats by their bits) and answers from the world or from a mock generator restarted at the same
// seed for both sides. Compared: the result, every byte of the world (all the regions below, the out-parameters
// included), and the ordered call log. Exit code 0 when nothing differs.
//
// Limits (src/rust/notes/goals_doors.md): the mocks are not the game (a mock answers at random where the game would
// compute), so this shows the Rust makes the same calls with the same arguments and writes the same state as the C++
// for the same answers; the repeatable runs show the answers are the game's. Inputs on which the C++ faults (a door
// flag without a door record in lobj_is_door, a cast-at-target goal without its target during a cutscene, more than
// four edges of one door in door_find_floor_point) are not generated.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include "engine/rust/goals_doors_rust.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/net/net.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/multi/multicontainer.h"

extern int ai_goal_next_id;

// ---- generators (xorshift): the world's and the mocks' ----
static uint64_t world_rng, mock_rng;
static uint32_t xs(uint64_t *s) { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; return (uint32_t)*s; }
static uint32_t wr_() { return xs(&world_rng); }
static int wr_in(int n) { return (int)(wr_() % (unsigned)n); }
static bool wr_b(int p) { return wr_in(100) < p; }
static float wr_f(float lo, float hi) { return lo + (hi - lo) * (float)(wr_() & 0xffffff) / 16777216.0f; }
static uint32_t mr() { return xs(&mock_rng); }
static int mr_in(int n) { return (int)(mr() % (unsigned)n); }
static bool mr_b(int p) { return mr_in(100) < p; }
static float mr_f(float lo, float hi) { return lo + (hi - lo) * (float)(mr() & 0xffffff) / 16777216.0f; }

// ---- the call log ----
static char call_log[1 << 15];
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

// ---- the fake world (and the C++ globals the unit and the glue's shims read) ----
enum { NCH = 4, NMP = 3, NL = 12, ND = 6, NNP = 4, NVIS = 4, NNPATH = 4, NTEX = 4, NE = 10, NV = 12, NCELL = 6,
       NGEOM = 3, NAIPATH = 3 };
struct alignas(16) ch_slot { unsigned char b[sizeof(Character)]; };
struct alignas(16) pl_slot { unsigned char b[sizeof(Player)]; };
struct alignas(16) mp_slot { unsigned char b[sizeof(mp_player)]; };
struct lo_slot { unsigned char b[sizeof(lobj)]; };   // the arrays the code indexes: no padding (alignas on the array)
struct door_slot { unsigned char b[sizeof(door_info)]; };
struct np_slot { unsigned char b[sizeof(s3d_navpoint)]; };
struct alignas(16) geom_slot { unsigned char b[sizeof(s3d_geometry)]; };
static ch_slot chars[NCH];
static pl_slot players[NCH];
static bool player_missing[NCH];
static mp_slot mps[NMP];
alignas(16) static lo_slot lobj_arr[NL];
alignas(16) static door_slot door_arr[ND];
static s3d_door_name dnames[ND];
alignas(16) static np_slot navs[NNP];
static_assert(sizeof(lo_slot) == sizeof(lobj) && sizeof(door_slot) == sizeof(door_info) && sizeof(np_slot) == sizeof(s3d_navpoint), "unpadded");
static s3d_vis_set vis[NVIS];
static s3d_named_path npaths[NNPATH];
static s3d_textured_record tex[NTEX];
static pf_edge edges[NE];
static vector2 verts[NV];
static pf_grid_cell cells[NCELL];
static pf_edge *cell_walls[NCELL][4];
static geom_slot geoms[NGEOM];
static bool ts_open[NL], ts_locked[NL];
static unsigned char ai_paths[NAIPATH][16];
static int ticker;
static bool leader[NCH];
// The out-parameters and the input records.
static struct outs_t {
    short sx, sy, sz;
    vector3 v1, v2;
    float f;
    matrix m;
    mp_packed_orient po;
    lobj *ol;
    door_info *od;
} outs;
static struct ins_t {
    matrix m;
    mp_packed_orient po;
    vector3 v;
    ai_service_req req;
    ubyte data[16];
    ubyte addr[8];
    int i1, i2;
    const char *n1, *n2;
} ins;

mp_player mp_player_list;
mp_player *mp_local_player;
int game_flags;
int mp_net_handle_map[MP_NET_HANDLE_MAP_SIZE];
mp_packet_info mp_packet_table[MP_NUM_PACKET_TYPES];
Character *cur_character;
rect2d pf_bounds;
s3d_level level_s3d;
int pf_edge_count;
pf_edge *pf_edges;
pf_grid_cell *pf_grid_cell_results[100];
int pf_cur_size, pf_cur_layer;
pf_graph *pf_cur_graph;
level_info_block level_info;
char string_buffer[1024];

static Character *ch(int i) { return (Character *)chars[i].b; }
static lobj *lo(int i) { return (lobj *)lobj_arr[i].b; }
static door_info *dr(int i) { return (door_info *)door_arr[i].b; }

// The regions compared after each call (and restored between the sides).
struct region { const char *name; void *p; size_t n; };
static const region regions[] = {
    { "chars", chars, sizeof chars }, { "players", players, sizeof players }, { "mps", mps, sizeof mps },
    { "mp_player_list", &mp_player_list, sizeof mp_player_list }, { "mp_local_player", &mp_local_player, sizeof mp_local_player },
    { "game_flags", &game_flags, sizeof game_flags }, { "net_map", mp_net_handle_map, sizeof mp_net_handle_map },
    { "packet_table", mp_packet_table, sizeof mp_packet_table }, { "cur_character", &cur_character, sizeof cur_character },
    { "pf_bounds", &pf_bounds, sizeof pf_bounds }, { "level_s3d", &level_s3d, sizeof level_s3d },
    { "lobjs", lobj_arr, sizeof lobj_arr }, { "doors", door_arr, sizeof door_arr }, { "dnames", dnames, sizeof dnames },
    { "navs", navs, sizeof navs }, { "vis", vis, sizeof vis }, { "npaths", npaths, sizeof npaths }, { "tex", tex, sizeof tex },
    { "edges", edges, sizeof edges }, { "verts", verts, sizeof verts }, { "cells", cells, sizeof cells },
    { "cell_walls", cell_walls, sizeof cell_walls }, { "geoms", geoms, sizeof geoms }, { "ts_open", ts_open, sizeof ts_open },
    { "ts_locked", ts_locked, sizeof ts_locked }, { "pf_edge_count", &pf_edge_count, sizeof pf_edge_count },
    { "pf_edges", &pf_edges, sizeof pf_edges }, { "cell_results", pf_grid_cell_results, sizeof pf_grid_cell_results },
    { "pf_cur_size", &pf_cur_size, sizeof pf_cur_size }, { "pf_cur_layer", &pf_cur_layer, sizeof pf_cur_layer },
    { "pf_cur_graph", &pf_cur_graph, sizeof pf_cur_graph }, { "level_info", &level_info, sizeof level_info },
    { "string_buffer", string_buffer, sizeof string_buffer }, { "ai_goal_next_id", &ai_goal_next_id, sizeof ai_goal_next_id },
    { "outs", &outs, sizeof outs }, { "ins", &ins, sizeof ins }, { "ai_paths", ai_paths, sizeof ai_paths },
};
enum { NREG = sizeof regions / sizeof regions[0] };
static size_t total_bytes()
{
    size_t t = 0;
    for (int i = 0; i < NREG; i++)
        t += regions[i].n;
    return t;
}
static void save_regions(unsigned char *buf)
{
    for (int i = 0; i < NREG; i++) {
        memcpy(buf, regions[i].p, regions[i].n);
        buf += regions[i].n;
    }
}
static void load_regions(const unsigned char *buf)
{
    for (int i = 0; i < NREG; i++) {
        memcpy(regions[i].p, buf, regions[i].n);
        buf += regions[i].n;
    }
}

// The world after both sides: byte for byte, except that two NaNs in the same aligned float word that differ only in
// the sign bit count as equal (the NaN an SSE operation returns depends on its operand order, which neither compiler
// promises: rg_feq in the glue). Only the sign: ints such as -1 and -2 are NaN patterns too.
static bool is_nan_word(const unsigned char *p)
{
    unsigned w;
    memcpy(&w, p, 4);
    return (w & 0x7f800000u) == 0x7f800000u && (w & 0x007fffffu) != 0;
}
static bool sign_only(const unsigned char *a, const unsigned char *b)
{
    unsigned x, y;
    memcpy(&x, a, 4);
    memcpy(&y, b, 4);
    return (x ^ y) == 0x80000000u;
}
static bool regions_equal(const unsigned char *a, const unsigned char *b, int *reg, size_t *at)
{
    size_t off = 0;
    for (int i = 0; i < NREG; i++) {
        size_t n = regions[i].n, o = 0;
        for (; o + 4 <= n; o += 4)
            if (memcmp(a + off + o, b + off + o, 4) && !(is_nan_word(a + off + o) && is_nan_word(b + off + o) && sign_only(a + off + o, b + off + o))) {
                *reg = i;
                *at = o;
                return false;
            }
        for (; o < n; o++)
            if (a[off + o] != b[off + o]) {
                *reg = i;
                *at = o;
                return false;
            }
        off += n;
    }
    return true;
}

// A pointer by name: the region and the offset, or x (a local of one side).
static const char *nm(const void *p)
{
    static char buf[8][48];
    static int k;
    char *b = buf[k++ & 7];
    if (!p)
        return "0";
    for (int i = 0; i < NREG; i++) {
        const unsigned char *q = (const unsigned char *)regions[i].p;
        if ((const unsigned char *)p >= q && (const unsigned char *)p < q + regions[i].n) {
            snprintf(b, 48, "%s+%x", regions[i].name, (unsigned)((const unsigned char *)p - q));
            return b;
        }
    }
    return "x";
}
static const char *vs(const float *v, int n)
{
    static char buf[8][100];
    static int k;
    char *b = buf[k++ & 7];
    int o = 0;
    for (int i = 0; i < n; i++)
        o += snprintf(b + o, 100 - o, "%s%08x", i ? " " : "(", fb(v[i]));
    snprintf(b + o, 100 - o, ")");
    return b;
}
static int lobj_index_of(const lobj *l) { return (int)(((const unsigned char *)l - lobj_arr[0].b) / (long)sizeof(lo_slot)); }

// ---- the mocks: every game function the unit and the glue's shims call ----
static bool last_lfh_null;
static bool player_never_null;
int nw_addr_equal(const void *a, const void *b, bool check_port)
{
    logf("addr_eq(%s,%s,%d) ", nm(a), nm(b), check_port);
    return memcmp(a, b, check_port ? 8 : 4) ? 1 : 0;
}
int handle_to_index(int h)
{
    logf("h2i(%d) ", h);
    return mr_b(10) ? 1000 + (h & 7) : (int)((unsigned)h % 1000u);
}
obj *obj_from_handle(int h)
{
    logf("ofh(%d) ", h);
    for (int i = 0; i < NCH; i++)
        if (ch(i)->handle == h)
            return ch(i);
    return NULL;
}
Character *living_from_handle(int h)
{
    logf("lfh(%d) ", h);
    for (int i = 0; i < NCH; i++)
        if (ch(i)->handle == h) {
            last_lfh_null = false;
            return ch(i);
        }
    last_lfh_null = true;
    return NULL;
}
Player *player_from_handle(int h)
{
    logf("pfh(%d) ", h);
    for (int i = 0; i < NCH; i++)
        if (ch(i)->handle == h && (player_never_null || !player_missing[i]))
            return (Player *)players[i].b;
    return player_never_null ? (Player *)players[0].b : NULL;
}
bool Player::is_leader()
{
    logf("is_leader(%s) ", nm(this));
    return mr_b(50);
}
void mp_broadcast_packet(ubyte *data, int len, bool skip)
{
    logf("broadcast(%d,%d:", len, skip);
    for (int i = 0; i < len; i++)
        logf("%02x", data[i]);
    logf(") ");
}
void multi_send_packet(ubyte *data, int len, mp_player *to, bool flush)
{
    logf("send(%d,%s,%d:", len, nm(to), flush);
    for (int i = 0; i < len; i++)
        logf("%02x", data[i]);
    logf(") ");
}
bool ai_state::is_mode(int m, int s) { logf("is_mode(%s,%d,%d) ", nm(this), m, s); return mr_b(30); }
bool ai_state::is_casting() { logf("is_casting(%s) ", nm(this)); return mr_b(25); }
bool ai_state::is_combat_e_or_sneak_attack() { logf("combat_e(%s) ", nm(this)); return mr_b(25); }
bool ai_state::path_get_destination(vector3 *out)
{
    logf("path_dest(%s,%s) ", nm(this), nm(out));
    if (mr_b(50)) {
        out->x = out->y = out->z = 1.0f;
        return true;
    }
    return false;
}
bool ai_state::can_backstab_target(Character *t) { logf("backstab(%s,%s) ", nm(this), nm(t)); return mr_b(50); }
bool cutscene_script_is_active()
{
    logf("cutscene() ");
    if (last_lfh_null)
        return false;   // a NULL target would be read (the C++ faults there): not generated
    return mr_b(30);
}
int Character::get_team() { logf("team(%s) ", nm(this)); return mr_in(2); }
bool Character::has_status(int s) { logf("has_status(%s,%d) ", nm(this), s); return mr_b(30); }
bool obj::is_dead_type() { logf("dead_type(%s) ", nm(this)); return mr_b(30); }
bool Character::is_rider() { logf("is_rider(%s) ", nm(this)); return mr_b(40); }
Character *Character::get_mount()
{
    logf("get_mount(%s) ", nm(this));
    return mr_b(30) ? NULL : ch(mr_in(NCH));
}
void Character::set_6ac(float v) { logf("set_6ac(%s,%08x) ", nm(this), fb(v)); }
void Character::set_locomotion_speed(float v) { logf("set_loco(%s,%08x) ", nm(this), fb(v)); }
void Character::find_ground() { logf("find_ground(%s) ", nm(this)); }
void ai_path_free(ai_path *p) { logf("path_free(%s) ", nm(p)); }
void Character::set_speed_scale(float s, bool now) { logf("speed_scale(%s,%08x,%d) ", nm(this), fb(s), now); }
int ai_state::goal_do_attack(int t, unsigned int f) { logf("do_attack(%s,%d,%x) ", nm(this), t, f); return 0; }
int ai_state::goal_do_follow(int t) { logf("do_follow(%s,%d) ", nm(this), t); return 0; }
int ai_state::goal_do_travel(vector3 *p, int layer, int pr, unsigned int f)
{
    logf("do_travel(%s,%s,%d,%d,%x) ", nm(this), nm(p), layer, pr, f);
    return 0;
}
int ai_state::goal_do_nothing() { logf("do_nothing(%s) ", nm(this)); return -1; }
int ai_state::goal_do_approach_party(int t) { logf("do_approach(%s,%d) ", nm(this), t); return 0; }
int ai_state::goal_do_combat_mode() { logf("do_combat_mode(%s) ", nm(this)); return 0; }
int ai_state::goal_do_cast_spell(int s) { logf("do_cast(%s,%d) ", nm(this), s); return 0; }
int ai_state::goal_do_cast_at_target(int s, int t) { logf("do_cast_t(%s,%d,%d) ", nm(this), s, t); return 0; }
int ai_state::goal_do_cast_at_point(int s, vector3 *p, int layer) { logf("do_cast_p(%s,%d,%s,%d) ", nm(this), s, nm(p), layer); return 0; }
int ai_state::goal_do_move_to(vector3 *p, int layer, bool walk, ai_path *path)
{
    logf("do_move_to(%s,%s,%d,%d,%s) ", nm(this), nm(p), layer, walk, nm(path));
    return 0;
}
void ai_state::goal_do_move_to_timed(vector3 *p, int layer, float arg, bool walk)
{
    logf("do_move_timed(%s,%s,%d,%08x,%d) ", nm(this), nm(p), layer, fb(arg), walk);
}
void ai_state::goal_do_hide() { logf("do_hide(%s) ", nm(this)); }
void ai_state::goal_do_sneak() { logf("do_sneak(%s) ", nm(this)); }
void ai_state::goal_do_special_attack(int t) { logf("do_special(%s,%d) ", nm(this), t); }
void ai_state::goal_do_pickup(int t) { logf("do_pickup(%s,%d) ", nm(this), t); }
void game_pause(int a, int b) { logf("pause(%d,%d) ", a, b); }
void game_unpause() { logf("unpause() "); }
void container_take_gold_server(int a, int b) { logf("gold(%d,%d) ", a, b); }
void container_request_open(int a, int b) { logf("copen(%d,%d) ", a, b); }
void container_lockpick(int a, int b) { logf("lockpick(%d,%d) ", a, b); }
void door_find_by_mesh(int a, int b, int o) { logf("door_mesh(%d,%d,%d) ", a, b, o); }
void door_pick_by_mesh(int a, int b) { logf("door_pick(%d,%d) ", a, b); }
void savegame::two_stage_get(bool *open, bool *locked, lobj *l)
{
    int i = lobj_index_of(l);
    logf("ts_get(%s) ", nm(l));
    *open = ts_open[i];
    *locked = ts_locked[i];
}
void savegame::two_stage_set(bool open, bool locked, lobj *l)
{
    int i = lobj_index_of(l);
    logf("ts_set(%d,%d,%s) ", open, locked, nm(l));
    ts_open[i] = open;
    ts_locked[i] = locked;
}
GameTimer::GameTimer() { value = -1; }
int GameTimer::GetElapsedTime() { logf("elapsed(%s) ", nm(this)); return ticker - value; }
void GameTimer::SetTimeout(int ms) { logf("timeout(%s,%d) ", nm(this), ms); value = ticker + ms; }
int sound_play_3d_at(int s, const vector3 *p) { logf("sound(%d,%s,%s) ", s, nm(p), vs(&p->x, 3)); return 0; }
char level_script_use(const char *name) { logf("script_use(%s) ", name); return 0; }
int pf_cells_in_box(int layer, int size, const vector2 *pt, float half)
{
    logf("cells(%d,%d,%s,%08x) ", layer, size, vs(&pt->x, 2), fb(half));
    int n = mr_b(40) ? 0 : 1 + mr_in(3);
    for (int c = 0; c < n; c++)
        pf_grid_cell_results[c] = &cells[mr_in(NCELL)];
    return n;
}
void lobj_raycast(int index, lobj_ray *ray, lobj_hit *hit, bool clear)
{
    logf("raycast(%d,%s,%s,%08x,%x,%x,%x,%08x,%x,%08x,%d) ", index, vs(&ray->start.x, 3), vs(&ray->dir.x, 3), fb(ray->_unk18),
         ray->flags, ray->require_flags, ray->exclude_flags, fb(ray->stop_t), ray->_unk2c, fb(ray->min_radius), clear);
    hit->num_hits = mr_b(40) ? 1 + mr_in(2) : 0;
    hit->t = mr_f(0.0f, 1.0f);
}
bool pf_point_is_navigable(const vector3 *p, int size, int layer)
{
    logf("navigable(%s,%d,%d) ", vs(&p->x, 3), size, layer);
    pf_cur_size = size;
    pf_cur_layer = layer;
    return mr_b(60);
}
int pf_layer_from_edges(int a, int b, const vector3 *p) { logf("layer_edges(%d,%d,%s) ", a, b, vs(&p->x, 3)); return mr_in(5); }
void quaternion_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t)
{
    logf("slerp(%s,%s,%s,%08x) ", nm(out), nm(a), nm(b), fb(t));
    out->x = a->x * (1.0f - t) + b->x * t;
    out->y = a->y * (1.0f - t) + b->y * t;
    out->z = a->z * (1.0f - t) + b->z * t;
    out->w = a->w * (1.0f - t) + b->w * t;
}
void quaternion::to_matrix_b(matrix *out) const
{
    logf("to_matrix(%s,%s,%s) ", nm(this), vs(&x, 4), nm(out));
    float *m = &out->rvec.x;
    for (int i = 0; i < 9; i++)
        m[i] = (&x)[i % 4] * (float)(i + 1);
}

// ---- the test's public names: the C++ bodies (the Rust side calls its own functions) ----
static ai_state_gd_cpp *ca(ai_state *s) { return static_cast<ai_state_gd_cpp *>(s); }
static lobj_gd_cpp *cl(lobj *l) { return static_cast<lobj_gd_cpp *>(l); }
mp_player *mp_player_find_by_addr(const void *a, bool c) { return cpp_mp_player_find_by_addr(a, c); }
mp_player *mp_player_find_by_id(int id) { return cpp_mp_player_find_by_id(id); }
mp_player *mp_player_find_by_name(const char *n) { return cpp_mp_player_find_by_name(n); }
obj *mp_obj_from_net_handle(int h) { return cpp_mp_obj_from_net_handle(h); }
int mp_local_handle_from_net(int h) { return cpp_mp_local_handle_from_net(h); }
int mp_handle_to_net(int h) { return cpp_mp_handle_to_net(h); }
void mp_map_net_handle(int a, int b) { cpp_mp_map_net_handle(a, b); }
bool mp_all_players_have_status(int s) { return cpp_mp_all_players_have_status(s); }
void matrix3_pack_orientation(mp_packed_orient *o, const matrix *m) { cpp_matrix3_pack_orientation(o, m); }
void matrix3_unpack_orientation(const mp_packed_orient *i, matrix *o) { cpp_matrix3_unpack_orientation(i, o); }
void mp_broadcast_packet_3e() { cpp_mp_broadcast_packet_3e(); }
void mp_quantize_position(short *x, short *y, short *z, vector3 p) { cpp_mp_quantize_position(x, y, z, p); }
vector3 mp_dequantize_position(ushort x, ushort y, ushort z) { return cpp_mp_dequantize_position(x, y, z); }
bool character_is_locally_controlled(Character *c) { return cpp_character_is_locally_controlled(c); }
int ai_goal_evaluate(ai_state *ai, ai_goal *g) { return cpp_ai_goal_evaluate(ai, g); }
int ai_goal_compare(const void *a, const void *b) { return cpp_ai_goal_compare(a, b); }
void ai_goals_sort(ai_goal *g) { cpp_ai_goals_sort(g); }
void ai_state::goals_remove_type9() { ca(this)->cpp_goals_remove_type9(); }
void ai_state::goals_remove_type1() { ca(this)->cpp_goals_remove_type1(); }
void ai_state::goals_remove_types_3_5() { ca(this)->cpp_goals_remove_types_3_5(); }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f) { return ca(this)->cpp_goal_find(mask, type, a, b, c, d, e, f); }
unsigned int ai_goal_type_fields(int t) { return cpp_ai_goal_type_fields(t); }
int ai_state::goal_alloc(int t, int p, unsigned int f, int tg, vector3 *pos, int l, int s) { return ca(this)->cpp_goal_alloc(t, p, f, tg, pos, l, s); }
int ai_state::goal_add(int t, int p, unsigned int f, int tg, vector3 *pos, int l, int s, float a) { return ca(this)->cpp_goal_add(t, p, f, tg, pos, l, s, a); }
bool ai_state::goal_remove(int s) { return ca(this)->cpp_goal_remove(s); }
void ai_state::goals_clear() { ca(this)->cpp_goals_clear(); }
void ai_state::process_goals() { ca(this)->cpp_process_goals(); }
void ai_goals_validate(ai_state *ai) { cpp_ai_goals_validate(ai); }
bool ai_state::has_goal_without_flag20() { return ca(this)->cpp_has_goal_without_flag20(); }
void ai_state::goals_mark_keep() { ca(this)->cpp_goals_mark_keep(); }
void ai_state::goals_remove_unmarked() { ca(this)->cpp_goals_remove_unmarked(); }
void ai_service_request(ai_service_req *r) { cpp_ai_service_request(r); }
void mp_handle_srv_req(ubyte *d, void *f) { cpp_mp_handle_srv_req(d, f); }
int lobj_index_compare(const void *a, const void *b) { return cpp_lobj_index_compare(a, b); }
int name_ptr_stricmp_compare(const void *a, const void *b) { return cpp_name_ptr_stricmp_compare(a, b); }
door_info *door_from_lobj(lobj *l) { return cpp_door_from_lobj(l); }
bool door_is_open(door_info *d, float f) { return cpp_door_is_open(d, f); }
bool lobj_door_is_open(lobj *l, float f) { return cpp_lobj_door_is_open(l, f); }
bool door_in_use_range(Character *c, lobj *l) { return cpp_door_in_use_range(c, l); }
void door_find_floor_point(lobj *l) { cpp_door_find_floor_point(l); }
bool door_set_open(lobj *l, float d, bool f, bool s) { return cpp_door_set_open(l, d, f, s); }
void door_set_closed(lobj *l) { cpp_door_set_closed(l); }
bool door_toggle_state(lobj *l, bool f) { return cpp_door_toggle_state(l, f); }
bool door_start_move(lobj *l, float d, bool f, bool s) { return cpp_door_start_move(l, d, f, s); }
void door_update(lobj *l) { cpp_door_update(l); }
int door_find_by_name(const char *n, lobj **ol, door_info **od) { return cpp_door_find_by_name(n, ol, od); }
bool lobj_is_door(lobj *l) { return cpp_lobj_is_door(l); }
void door_apply_saved_state(const char *n, bool o) { cpp_door_apply_saved_state(n, o); }
bool door_is_open_by_name(const char *n, float f) { return cpp_door_is_open_by_name(n, f); }
s3d_textured_record *lobj_find_textured_record(int i) { return cpp_lobj_find_textured_record(i); }
bool level_marker_find(const char *n, vector3 *p, matrix *o) { return cpp_level_marker_find(n, p, o); }
s3d_vis_set *level_vis_record_find(const char *n) { return cpp_level_vis_record_find(n); }
s3d_named_path *level_trigger_record_find(const char *n) { return cpp_level_trigger_record_find(n); }
int lobj_get_layer(int i) { return cpp_lobj_get_layer(i); }
int lobj::get_layer_n(int n) { return cl(this)->cpp_get_layer_n(n); }
int lobj::pick_layer(const vector3 *p, int r) { return cl(this)->cpp_pick_layer(p, r); }
void lobj::set_layer_n(int n, int layer) { cl(this)->cpp_set_layer_n(n, layer); }
bool lobj_index_out_of_range(int i) { return cpp_lobj_index_out_of_range(i); }
void lobj_get_bbox(int i, vector3 *a, vector3 *b) { cpp_lobj_get_bbox(i, a, b); }
void lobj_get_bounding_sphere(int i, vector3 *c, float *r) { cpp_lobj_get_bounding_sphere(i, c, r); }
int lobj_get_count() { return cpp_lobj_get_count(); }
lobj *lobj_from_index(int i) { return cpp_lobj_from_index(i); }
int lobj_find_by_name(const char *n) { return cpp_lobj_find_by_name(n); }
void lobjs_hide_by_prefix(const char *p) { cpp_lobjs_hide_by_prefix(p); }
void lobjs_show_by_prefix(const char *p) { cpp_lobjs_show_by_prefix(p); }

// ---- the world generator ----
static const char *const names[] = { "Door-A", "door-a", "DOOR-B", "Gate-1", "gate-10", "LAB-Rm3-DoorPylon01",
                                     "lab-rm3-doorpylon02", "Crate", "crate", "$npc1", "", "Door" };
enum { NNAMES = sizeof names / sizeof names[0] };
static const char *rname() { return names[wr_in(NNAMES)]; }
static float rfloat()
{
    static const float special[] = { 0.0f, -0.0f, 1.0f, -1.0f, 0.5f, 1e-30f, 3e9f, -3e9f, 1.5f, 2.0f };
    if (wr_b(15))
        return special[wr_in(10)];
    if (wr_b(2))
        return NAN;
    return wr_f(-12.0f, 12.0f);
}
static void rvec(float *v, int n)
{
    for (int i = 0; i < n; i++)
        v[i] = rfloat();
}
static const vector3 goal_points[] = { { 1.0f, 2.0f, 3.0f }, { 1.0005f, 2.0f, 3.0f }, { 1.002f, 2.0f, 3.0f },
                                       { 1.0f, 2.0f, 2.9995f }, { -4.0f, 0.0f, 7.5f } };
static int stricmp_names(const void *a, const void *b) { return _stricmp(((const s3d_door_name *)a)->name, ((const s3d_door_name *)b)->name); }

static void gen_world()
{
    memset(chars, 0, sizeof chars);
    memset(players, 0, sizeof players);
    memset(mps, 0, sizeof mps);
    memset(lobj_arr, 0, sizeof lobj_arr);
    memset(door_arr, 0, sizeof door_arr);
    memset(&outs, 0, sizeof outs);
    memset(&ins, 0, sizeof ins);
    memset(string_buffer, 0, sizeof string_buffer);
    ticker = 100000 + wr_in(100000);
    // characters, their AI and goals
    static const int types[] = { 4, 5, 6, 7, 9, 7, 10 };
    for (int i = 0; i < NCH; i++) {
        Character *c = ch(i);
        c->type = types[wr_in(7)];
        rvec(&c->pos.x, 3);
        c->handle = 100 + i;
        c->net_handle = wr_in(50);
        unsigned f = 0;
        static const unsigned fl[] = { 1, 8, 0x80, 0x200, 0x400 };
        for (int k = 0; k < 5; k++)
            if (wr_b(35))
                f |= fl[k];
        c->flags = f;
        c->layer = wr_in(3);
        static const float speeds[] = { 0.0f, 1.5f, -1.0f, 0.0f, NAN };
        c->forward_speed = speeds[wr_in(5)];
        c->run_speed = wr_f(1.0f, 6.0f);
        ai_state *a = &c->ai;
        a->owner = c;
        a->flags = wr_b(30) ? 1 : 0;
        a->cur_goal = wr_b(20) ? -1 : 1 + wr_in(8);
        for (int j = 0; j < 5; j++) {
            ai_goal *g = &a->goals[j];
            g->type = wr_b(25) ? 0 : 1 + wr_in(17);
            static const unsigned gf[] = { 1, 2, 4, 8, 0x10, 0x20, 0x40, 0x100, 0x200 };
            unsigned x = 0;
            for (int k = 0; k < 9; k++)
                if (wr_b(20))
                    x |= gf[k];
            g->flags = x;
            g->id = 1 + wr_in(8);
            static const float times[] = { 0.0f, 1.0f, 1.0f, 2.5f };
            g->time = times[wr_in(4)];
            static const int prios[] = { -1, 0, 5, 5, 10, 1000 };
            g->priority = prios[wr_in(6)];
            g->pos = goal_points[wr_in(5)];
            g->layer = wr_in(3);
            static const int spells[] = { AI_NO_SPELL, 3, 7 };
            g->spell = spells[wr_in(3)];
            static const int targets[] = { -1, 100, 101, 102, 103, 999 };
            g->target = targets[wr_in(6)];
            g->arg = wr_f(0.0f, 30.0f);
            g->path = wr_b(50) ? NULL : (ai_path *)ai_paths[wr_in(NAIPATH)];
        }
        player_missing[i] = wr_b(20);
        leader[i] = wr_b(50);
    }
    // multiplayer players
    int nmp = wr_in(NMP + 1);
    mp_player *prev = &mp_player_list;
    for (int i = 0; i < nmp; i++) {
        mp_player *p = (mp_player *)mps[i].b;
        prev->next = p;
        p->prev = prev;
        for (int k = 0; k < 8; k++)
            p->addr[k] = (ubyte)(wr_b(70) ? k : wr_in(3));
        p->flags = wr_in(4);
        static const int st[] = { 3, 9, 9 };
        p->type = st[wr_in(3)];
        p->id = wr_in(4);
        strcpy(p->name, rname());
        prev = p;
    }
    prev->next = &mp_player_list;
    mp_player_list.prev = prev;
    mp_local_player = (nmp && wr_b(70)) ? (mp_player *)mps[wr_in(nmp)].b : NULL;
    for (int i = 0; i < NCH; i++) {
        Player *p = (Player *)players[i].b;
        p->handle = 100 + i;
        p->flags = wr_in(8);
        p->mp_owner = wr_b(50) ? mp_local_player : (nmp ? (mp_player *)mps[wr_in(nmp)].b : NULL);
    }
    static const int gfl[] = { 0, 2, 0x100, 0x102, 1, 3 };
    game_flags = gfl[wr_in(6)];
    cur_character = wr_b(30) ? NULL : ch(wr_in(NCH));
    for (int i = 0; i < MP_NET_HANDLE_MAP_SIZE; i++)
        mp_net_handle_map[i] = wr_b(50) ? -1 : 100 + wr_in(6);
    memset(mp_packet_table, 0, sizeof mp_packet_table);
    mp_packet_table[MP_NEW_MON].sent = wr_in(5);
    mp_packet_table[MP_SRV_REQ].sent = wr_in(5);
    pf_bounds.max_y = wr_f(10, 100);
    pf_bounds.min_y = wr_b(10) ? pf_bounds.max_y : wr_f(-100, 0);
    pf_bounds.min_x = wr_f(-100, 0);
    pf_bounds.max_x = wr_b(10) ? pf_bounds.min_x : wr_f(10, 100);
    level_info.session_time = wr_f(0, 500);
    // level objects
    for (int i = 0; i < NGEOM; i++) {
        memset(geoms[i].b, 0, sizeof geoms[i].b);
        ((s3d_geometry *)geoms[i].b)->_unk30 = wr_f(0, 5);
    }
    for (int i = 0; i < NL; i++) {
        lobj *l = lo(i);
        l->name = (char *)rname();
        l->mesh = (s3d_geometry *)geoms[wr_in(NGEOM)].b;
        unsigned f = wr_in(16);
        if (wr_b(55))
            f |= 0x100;
        if (wr_b(30))
            f |= 0x20;
        if (wr_b(30))
            f |= 0x80;
        l->flags = f;
        rvec(&l->pos.x, 3);
        rvec(&l->orient.rvec.x, 9);
        rvec(&l->centre.x, 3);
        rvec(&l->bbox_min.x, 3);
        rvec(&l->bbox_max.x, 3);
        l->layers[0] = (signed char)(wr_in(4) - 1);
        l->layers[1] = (signed char)(wr_b(40) ? -1 : wr_in(5));
        l->layers[2] = (signed char)wr_in(256);
        l->layers[3] = (signed char)wr_in(256);
        ts_open[i] = wr_b(50);
        ts_locked[i] = wr_b(30);
    }
    // doors: sorted by level object, mostly on door-flagged objects
    int nd = 0;
    for (int i = 0; i < NL && nd < ND; i++)
        if (wr_b((lo(i)->flags & 0x100) ? 80 : 15)) {
            door_info *d = dr(nd++);
            d->lobj_index = i;
            d->named_path = (short)(wr_b(30) ? -1 : wr_in(4));
            static const float durs[] = { 0.5f, 1.0f, 2.5f, 0.001f, 3.0f, 0.0f };
            d->duration = durs[wr_in(6)];
            rvec(&d->closed_pos.x, 3);
            rvec(&d->closed_orient.x, 4);
            rvec(&d->open_pos.x, 3);
            rvec(&d->open_orient.x, 4);
            d->timer.value = ticker - (wr_b(10) ? -wr_in(1000) : wr_in(4000));
            rvec(d->_unk48, 3);
            unsigned st = wr_in(16);
            if (wr_b(50))
                st |= (unsigned)wr_in(5000) << 4;
            d->state = st;
            d->open_sound.handle = wr_b(50) ? -1 : wr_in(100);
            d->close_sound.handle = wr_b(50) ? -1 : wr_in(100);
        }
    for (int i = 0; i < nd; i++) {
        dnames[i].name = rname();
        dnames[i].door = wr_b(85) ? i : (wr_b(50) ? -1 : nd + 2);
    }
    qsort(dnames, nd, sizeof dnames[0], stricmp_names);
    int ntex = 0;
    for (int i = 0; i < NL && ntex < NTEX; i++)
        if (wr_b(30)) {
            memset(&tex[ntex], 0, sizeof tex[ntex]);
            tex[ntex++].lobj = i;
        }
    for (int i = 0; i < NNP; i++) {
        s3d_navpoint *np = (s3d_navpoint *)navs[i].b;
        np->name = (char *)rname();
        rvec(&np->orient.rvec.x, 9);
        rvec(&np->pos.x, 3);
    }
    for (int i = 0; i < NVIS; i++) {
        memset(&vis[i], 0, sizeof vis[i]);
        vis[i].name = (char *)rname();
    }
    for (int i = 0; i < NNPATH; i++) {
        memset(&npaths[i], 0, sizeof npaths[i]);
        npaths[i].name = (char *)rname();
    }
    memset(&level_s3d, 0, sizeof level_s3d);
    level_s3d.num_meshes = NL - wr_in(3);
    level_s3d.meshes = lo(0);
    level_s3d.num_navpoints = wr_in(NNP + 1);
    level_s3d.navpoints = (s3d_navpoint *)navs[0].b;
    level_s3d.num_named_paths = wr_in(NNPATH + 1);
    level_s3d.named_paths = npaths;
    level_s3d.num_vis_sets = wr_in(NVIS + 1);
    level_s3d.vis_sets = vis;
    level_s3d.num_door_records = nd;
    level_s3d.door_records = dr(0);
    level_s3d.door_names = dnames;
    level_s3d.num_textured = ntex;
    level_s3d.textured = tex;
    // navigation edges (at most four of one door: the C++'s edges[4])
    for (int i = 0; i < NV; i++)
        rvec(&verts[i].x, 2);
    int per_door[16] = { 0 };
    for (int i = 0; i < NE; i++) {
        edges[i].a = &verts[wr_in(NV)];
        edges[i].b = &verts[wr_in(NV)];
        int door = wr_in(nd + 2);
        unsigned fl = wr_in(2) ? 2 : 0;
        if ((fl & 2) && per_door[door] >= 4)
            fl = 0;
        if (fl & 2)
            per_door[door]++;
        edges[i].flags = (ushort)(fl | (wr_in(4) << 2));
        edges[i].door = (ubyte)door;
        edges[i]._pad0b = 0;
        edges[i].search_id = 0;
    }
    pf_edge_count = NE - wr_in(3);
    pf_edges = edges;
    for (int c = 0; c < NCELL; c++) {
        memset(&cells[c], 0, sizeof cells[c]);
        cells[c].num_walls = (ushort)wr_in(5);
        for (int k = 0; k < 4; k++)
            cell_walls[c][k] = &edges[wr_in(NE)];
        cells[c].walls = cell_walls[c];
    }
    memset(pf_grid_cell_results, 0, sizeof pf_grid_cell_results);
    pf_cur_size = pf_cur_layer = 0;
    pf_cur_graph = NULL;
    ai_goal_next_id = 1 + wr_in(1000);
}

// A level object the faulting functions can take: no door flag, or a door flag with its door record.
static lobj *safe_lobj()
{
    for (int tries = 0; tries < 20; tries++) {
        lobj *l = lo(wr_in(NL));
        if (!(l->flags & 0x100) || cpp_door_from_lobj(l))
            return l;
    }
    lo(0)->flags &= ~0x100;
    return lo(0);
}

// ---- the functions, in the unit's order: one call of either side on the case's arguments ----
static const char *const fn_names[] = {
    "mp_player_find_by_addr", "mp_player_find_by_id", "mp_player_find_by_name", "mp_obj_from_net_handle",
    "mp_local_handle_from_net", "mp_handle_to_net", "mp_map_net_handle", "mp_all_players_have_status",
    "matrix3_pack_orientation", "matrix3_unpack_orientation", "mp_broadcast_packet_3e", "mp_quantize_position",
    "mp_dequantize_position", "character_is_locally_controlled", "ai_goal_evaluate", "ai_goal_compare", "ai_goals_sort",
    "goals_remove_type9", "goals_remove_type1", "goals_remove_types_3_5", "goal_find", "ai_goal_type_fields", "goal_alloc",
    "goal_add", "goal_remove", "goals_clear", "process_goals", "ai_goals_validate", "has_goal_without_flag20",
    "goals_mark_keep", "goals_remove_unmarked", "ai_service_request", "mp_handle_srv_req", "lobj_index_compare",
    "name_ptr_stricmp_compare", "door_from_lobj", "door_is_open", "lobj_door_is_open", "door_in_use_range",
    "door_find_floor_point", "door_set_open", "door_set_closed", "door_toggle_state", "door_start_move", "door_update",
    "door_find_by_name", "lobj_is_door", "door_apply_saved_state", "door_is_open_by_name", "lobj_find_textured_record",
    "level_marker_find", "level_vis_record_find", "level_trigger_record_find", "lobj_get_layer", "get_layer_n",
    "pick_layer", "set_layer_n", "lobj_index_out_of_range", "lobj_get_bbox", "lobj_get_bounding_sphere",
    "lobj_get_count", "lobj_from_index", "lobj_find_by_name", "lobjs_hide_by_prefix", "lobjs_show_by_prefix",
};
enum { NF = sizeof fn_names / sizeof fn_names[0] };
static_assert(NF == RS_GD_FUNCS, "difftest: one entry per ported function");

// The case's arguments (drawn from the world generator after the world).
static struct args_t {
    Character *c;
    ai_state *ai;
    ai_goal *g, *g2;
    lobj *l, *ls;
    door_info *d;
    const char *name;
    int i[8];
    unsigned u;
    float f;
    bool b1, b2;
    vector3 *pos;
} A;

static void gen_args(int f)
{
    A.c = ch(wr_in(NCH));
    A.ai = &A.c->ai;
    A.g = &A.ai->goals[wr_in(5)];
    A.g2 = &ch(wr_in(NCH))->ai.goals[wr_in(5)];
    A.l = lo(wr_in(NL));
    A.ls = safe_lobj();
    A.d = level_s3d.num_door_records ? dr(wr_in(level_s3d.num_door_records)) : dr(0);
    if (wr_b(60))
        A.name = rname();
    else if (wr_b(50))
        A.name = lo(wr_in(NL))->name;
    else
        A.name = wr_b(20) ? NULL : dnames[0].name ? dnames[0].name : "Door";
    for (int k = 0; k < 8; k++)
        A.i[k] = wr_in(8) - 1;
    A.u = wr_() & 0x3ff;
    static const float fr[] = { 0.4f, 1.0f, 0.0f, -1.0f, 0.5f, 2.5f };
    A.f = wr_b(70) ? fr[wr_in(6)] : wr_f(-2.0f, 5.0f);
    A.b1 = wr_b(50);
    A.b2 = wr_b(50);
    ins.v = goal_points[wr_in(5)];
    if (wr_b(30))
        rvec(&ins.v.x, 3);
    A.pos = &ins.v;
    rvec(&ins.m.rvec.x, 9);
    rvec(&ins.po.r0, 4);
    ins.po.signs = (ubyte)wr_in(256);
    ins.req.type = wr_in(9) - 1;
    ins.req._unk04 = wr_in(100);
    ins.req._unk08 = wr_in(100);
    for (int k = 0; k < 16; k++)
        ins.data[k] = (ubyte)wr_in(256);
    *(int *)ins.data = wr_in(10) - 1;
    for (int k = 0; k < 8; k++)
        ins.addr[k] = (ubyte)(wr_b(70) ? k : wr_in(3));
    ins.i1 = wr_in(20) - 5;
    ins.i2 = wr_b(10) ? INT32_MIN : wr_in(20) - 5;
    ins.n1 = wr_b(50) ? rname() : A.name ? A.name : "x";
    ins.n2 = rname();
    if (f == 14) {
        // ai_goal_evaluate: every goal type equally, the running goal half the time, a combat-ready owner more often.
        A.g->type = 1 + wr_in(17);
        if (wr_b(50))
            A.ai->cur_goal = A.g->id;
        if (wr_b(50))
            A.c->flags |= 1;
        if (wr_b(60))
            A.g->target = 100 + wr_in(NCH);
    }
}

static const char *nonnull(const char *s) { return s ? s : "Door"; }

static uint64_t call(int f, bool rust)
{
    ai_state *ai = A.ai;
    switch (f) {
    case 0: return (uintptr_t)(rust ? rs_goals_doors_mp_player_find_by_addr(ins.addr, A.b1) : cpp_mp_player_find_by_addr(ins.addr, A.b1));
    case 1: return (uintptr_t)(rust ? rs_goals_doors_mp_player_find_by_id(A.i[0]) : cpp_mp_player_find_by_id(A.i[0]));
    case 2: return (uintptr_t)(rust ? rs_goals_doors_mp_player_find_by_name(A.name) : cpp_mp_player_find_by_name(A.name));
    case 3: {
        int h = wr_b(20) ? -1 : 100 + A.i[0];
        return (uintptr_t)(rust ? rs_goals_doors_mp_obj_from_net_handle(h) : cpp_mp_obj_from_net_handle(h));
    }
    case 4: {
        int h = wr_b(20) ? -1 : 50 + A.i[0] * 7;
        return (uint32_t)(rust ? rs_goals_doors_mp_local_handle_from_net(h) : cpp_mp_local_handle_from_net(h));
    }
    case 5: return (uint32_t)(rust ? rs_goals_doors_mp_handle_to_net(100 + A.i[0]) : cpp_mp_handle_to_net(100 + A.i[0]));
    case 6: {
        int a = A.i[1] * 37, b = 99 + A.i[2];
        rust ? rs_goals_doors_mp_map_net_handle(a, b) : cpp_mp_map_net_handle(a, b);
        return 0;
    }
    case 7: return rust ? rs_goals_doors_mp_all_players_have_status(A.i[0] + 4) : cpp_mp_all_players_have_status(A.i[0] + 4);
    case 8: rust ? rs_goals_doors_matrix3_pack_orientation(&outs.po, &ins.m) : cpp_matrix3_pack_orientation(&outs.po, &ins.m); return 0;
    case 9: rust ? rs_goals_doors_matrix3_unpack_orientation(&ins.po, &outs.m) : cpp_matrix3_unpack_orientation(&ins.po, &outs.m); return 0;
    case 10: rust ? rs_goals_doors_mp_broadcast_packet_3e() : cpp_mp_broadcast_packet_3e(); return 0;
    case 11:
        rust ? rs_goals_doors_mp_quantize_position(&outs.sx, &outs.sy, &outs.sz, &ins.v)
             : cpp_mp_quantize_position(&outs.sx, &outs.sy, &outs.sz, ins.v);
        return 0;
    case 12: {
        ushort x = (ushort)(A.u * 64 + A.i[0]), y = (ushort)(A.u * 61), z = (ushort)(65535 - A.u * 13);
        if (rust)
            rs_goals_doors_mp_dequantize_position(&outs.v1, x, y, z);
        else
            outs.v1 = cpp_mp_dequantize_position(x, y, z);
        return 0;
    }
    case 13: return rust ? rs_goals_doors_character_is_locally_controlled(A.c) : cpp_character_is_locally_controlled(A.c);
    case 14: return (uint32_t)(rust ? rs_goals_doors_ai_goal_evaluate(ai, A.g) : cpp_ai_goal_evaluate(ai, A.g));
    case 15: return (uint32_t)(rust ? rs_goals_doors_ai_goal_compare(A.g, A.g2) : cpp_ai_goal_compare(A.g, A.g2));
    case 16: rust ? rs_goals_doors_ai_goals_sort(ai->goals) : cpp_ai_goals_sort(ai->goals); return 0;
    case 17: rust ? rs_goals_doors_goals_remove_type9(ai) : ca(ai)->cpp_goals_remove_type9(); return 0;
    case 18: rust ? rs_goals_doors_goals_remove_type1(ai) : ca(ai)->cpp_goals_remove_type1(); return 0;
    case 19: rust ? rs_goals_doors_goals_remove_types_3_5(ai) : ca(ai)->cpp_goals_remove_types_3_5(); return 0;
    case 20: {
        int mask = A.u & 0x7f, type = 1 + (A.i[0] + 1) * 2 % 17, b = (int)(A.u * 0x9e3779b9u) & 0x37f;
        vector3 *d = A.pos;
        if (A.i[7] < 0) {
            d = NULL;
            mask &= ~8;
        }
        int c = 100 + A.i[1];
        return (uint32_t)(rust ? rs_goals_doors_goal_find(ai, mask, type, A.i[2], b, c, d, A.i[3] & 3, A.i[4] == 2 ? 3 : AI_NO_SPELL)
                               : ca(ai)->cpp_goal_find(mask, type, A.i[2], b, c, d, A.i[3] & 3, A.i[4] == 2 ? 3 : AI_NO_SPELL));
    }
    case 21: return rust ? rs_goals_doors_ai_goal_type_fields(A.i[0] * 3 + A.i[1]) : cpp_ai_goal_type_fields(A.i[0] * 3 + A.i[1]);
    case 22: {
        int type = 1 + (A.u % 17), pr = A.i[0] * 3, fl = A.i[1] & 0x13;
        vector3 *p = A.b1 ? A.pos : NULL;
        return (uint32_t)(rust ? rs_goals_doors_goal_alloc(ai, type, pr, fl, 100 + A.i[2], p, A.i[3], A.i[4])
                               : ca(ai)->cpp_goal_alloc(type, pr, fl, 100 + A.i[2], p, A.i[3], A.i[4]));
    }
    case 23: {
        int type = 1 + (A.u % 17), pr = A.i[0] * 3, fl = A.i[1] & 0x13;
        float arg = A.f;
        return (uint32_t)(rust ? rs_goals_doors_goal_add(ai, type, pr, fl, 100 + A.i[2], A.pos, A.i[3], A.i[4], arg)
                               : ca(ai)->cpp_goal_add(type, pr, fl, 100 + A.i[2], A.pos, A.i[3], A.i[4], arg));
    }
    case 24: return rust ? rs_goals_doors_goal_remove(ai, A.i[0]) : ca(ai)->cpp_goal_remove(A.i[0]);
    case 25: rust ? rs_goals_doors_goals_clear(ai) : ca(ai)->cpp_goals_clear(); return 0;
    case 26: rust ? rs_goals_doors_process_goals(ai) : ca(ai)->cpp_process_goals(); return 0;
    case 27: rust ? rs_goals_doors_ai_goals_validate(ai) : cpp_ai_goals_validate(ai); return 0;
    case 28: return rust ? rs_goals_doors_has_goal_without_flag20(ai) : ca(ai)->cpp_has_goal_without_flag20();
    case 29: rust ? rs_goals_doors_goals_mark_keep(ai) : ca(ai)->cpp_goals_mark_keep(); return 0;
    case 30: rust ? rs_goals_doors_goals_remove_unmarked(ai) : ca(ai)->cpp_goals_remove_unmarked(); return 0;
    case 31: rust ? rs_goals_doors_ai_service_request(&ins.req) : cpp_ai_service_request(&ins.req); return 0;
    case 32: rust ? rs_goals_doors_mp_handle_srv_req(ins.data, NULL) : cpp_mp_handle_srv_req(ins.data, NULL); return 0;
    case 33: return (uint32_t)(rust ? rs_goals_doors_lobj_index_compare(&ins.i1, &ins.i2) : cpp_lobj_index_compare(&ins.i1, &ins.i2));
    case 34: return (uint32_t)(rust ? rs_goals_doors_name_ptr_stricmp_compare(&ins.n1, &ins.n2) : cpp_name_ptr_stricmp_compare(&ins.n1, &ins.n2));
    case 35: return (uintptr_t)(rust ? rs_goals_doors_door_from_lobj(A.l) : cpp_door_from_lobj(A.l));
    case 36: return rust ? rs_goals_doors_door_is_open(A.d, A.f) : cpp_door_is_open(A.d, A.f);
    case 37: return rust ? rs_goals_doors_lobj_door_is_open(A.ls, A.f) : cpp_lobj_door_is_open(A.ls, A.f);
    case 38: {
        Character *c = A.b1 && A.b2 ? NULL : A.c;
        if (A.b1)   // near the door, so the height test runs
            A.c->pos = A.ls->pos;
        return rust ? rs_goals_doors_door_in_use_range(c, A.ls) : cpp_door_in_use_range(c, A.ls);
    }
    case 39: rust ? rs_goals_doors_door_find_floor_point(A.ls) : cpp_door_find_floor_point(A.ls); return 0;
    case 40: return rust ? rs_goals_doors_door_set_open(A.l, A.f, A.b1, A.b2) : cpp_door_set_open(A.l, A.f, A.b1, A.b2);
    case 41: rust ? rs_goals_doors_door_set_closed(A.l) : cpp_door_set_closed(A.l); return 0;
    case 42: return rust ? rs_goals_doors_door_toggle_state(A.l, A.b1) : cpp_door_toggle_state(A.l, A.b1);
    case 43: return rust ? rs_goals_doors_door_start_move(A.l, A.f, A.b1, A.b2) : cpp_door_start_move(A.l, A.f, A.b1, A.b2);
    case 44: rust ? rs_goals_doors_door_update(A.l) : cpp_door_update(A.l); return 0;
    case 45: return (uint32_t)(rust ? rs_goals_doors_door_find_by_name(nonnull(A.name), &outs.ol, &outs.od)
                                    : cpp_door_find_by_name(nonnull(A.name), &outs.ol, &outs.od));
    case 46: return rust ? rs_goals_doors_lobj_is_door(A.ls) : cpp_lobj_is_door(A.ls);
    case 47: rust ? rs_goals_doors_door_apply_saved_state(nonnull(A.name), A.b1) : cpp_door_apply_saved_state(nonnull(A.name), A.b1); return 0;
    case 48: return rust ? rs_goals_doors_door_is_open_by_name(nonnull(A.name), A.f) : cpp_door_is_open_by_name(nonnull(A.name), A.f);
    case 49: {
        int i = lobj_index_of(A.l);
        return (uintptr_t)(rust ? rs_goals_doors_lobj_find_textured_record(i) : cpp_lobj_find_textured_record(i));
    }
    case 50: return rust ? rs_goals_doors_level_marker_find(A.name, &outs.v1, &outs.m) : cpp_level_marker_find(A.name, &outs.v1, &outs.m);
    case 51: return (uintptr_t)(rust ? rs_goals_doors_level_vis_record_find(nonnull(A.name)) : cpp_level_vis_record_find(nonnull(A.name)));
    case 52: return (uintptr_t)(rust ? rs_goals_doors_level_trigger_record_find(nonnull(A.name)) : cpp_level_trigger_record_find(nonnull(A.name)));
    case 53: {
        int i = lobj_index_of(A.l);
        return (uint32_t)(rust ? rs_goals_doors_lobj_get_layer(i) : cpp_lobj_get_layer(i));
    }
    case 54: return (uint32_t)(rust ? rs_goals_doors_get_layer_n(A.l, A.i[0] & 3) : cl(A.l)->cpp_get_layer_n(A.i[0] & 3));
    case 55: return (uint32_t)(rust ? rs_goals_doors_pick_layer(A.l, A.pos, A.i[1] & 3) : cl(A.l)->cpp_pick_layer(A.pos, A.i[1] & 3));
    case 56: rust ? rs_goals_doors_set_layer_n(A.l, A.i[0] & 3, A.i[1] * 41) : cl(A.l)->cpp_set_layer_n(A.i[0] & 3, A.i[1] * 41); return 0;
    case 57: return rust ? rs_goals_doors_lobj_index_out_of_range(A.i[0] + 8) : cpp_lobj_index_out_of_range(A.i[0] + 8);
    case 58: {
        int i = lobj_index_of(A.l);
        rust ? rs_goals_doors_lobj_get_bbox(i, &outs.v1, &outs.v2) : cpp_lobj_get_bbox(i, &outs.v1, &outs.v2);
        return 0;
    }
    case 59: {
        int i = lobj_index_of(A.l);
        rust ? rs_goals_doors_lobj_get_bounding_sphere(i, &outs.v1, &outs.f) : cpp_lobj_get_bounding_sphere(i, &outs.v1, &outs.f);
        return 0;
    }
    case 60: return (uint32_t)(rust ? rs_goals_doors_lobj_get_count() : cpp_lobj_get_count());
    case 61: return (uintptr_t)(rust ? rs_goals_doors_lobj_from_index(A.i[0] * 3) : cpp_lobj_from_index(A.i[0] * 3));
    case 62: return (uint32_t)(rust ? rs_goals_doors_lobj_find_by_name(nonnull(A.name)) : cpp_lobj_find_by_name(nonnull(A.name)));
    case 63: {
        const char *p = A.b1 ? "lab-rm3" : A.b2 ? "" : nonnull(A.name);
        rust ? rs_goals_doors_lobjs_hide_by_prefix(p) : cpp_lobjs_hide_by_prefix(p);
        return 0;
    }
    case 64: {
        const char *p = A.b1 ? "DOOR" : A.b2 ? "" : nonnull(A.name);
        rust ? rs_goals_doors_lobjs_show_by_prefix(p) : cpp_lobjs_show_by_prefix(p);
        return 0;
    }
    }
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    size_t total = total_bytes();
    unsigned char *before = (unsigned char *)malloc(total), *after_cpp = (unsigned char *)malloc(total),
                  *after_rs = (unsigned char *)malloc(total);
    static char log_cpp[sizeof call_log];
    unsigned long long calls[NF] = { 0 }, diffs[NF] = { 0 }, all = 0;
    int shown = 0;
    bool trace = getenv("GD_TRACE") != NULL;
    for (long k = 0; k < cases; k++) {
        int f = (int)(k % NF);
        world_rng = (seed * 0x9E3779B97F4A7C15ull) ^ (unsigned long long)(k + 1) * 0xD1B54A32D192ED03ull;
        if (!world_rng)
            world_rng = 1;
        for (int w = 0; w < 4; w++)
            wr_();
        gen_world();
        gen_args(f);
        // The faulting inputs of the AI functions (see the top): a player record for every type-7 owner.
        player_never_null = (f == 14 || f == 26 || f == 27);
        uint64_t mseed = world_rng ^ 0x5DEECE66Dull;
        // the arguments the call itself draws (cases 3, 4) come from the world generator: keep it equal too
        uint64_t wseed = world_rng;
        save_regions(before);
        log_len = 0;
        last_lfh_null = false;
        mock_rng = mseed;
        world_rng = wseed;
        if (trace)
            fprintf(stderr, "case %ld %s cpp\n", k, fn_names[f]);
        uint64_t rc = call(f, false);
        save_regions(after_cpp);
        size_t lc = log_len;
        memcpy(log_cpp, call_log, lc);
        load_regions(before);
        log_len = 0;
        last_lfh_null = false;
        mock_rng = mseed;
        world_rng = wseed;
        if (trace)
            fprintf(stderr, "case %ld %s rust\n", k, fn_names[f]);
        uint64_t rr = call(f, true);
        save_regions(after_rs);
        calls[f]++;
        int dreg = -1;
        size_t dat = 0;
        bool differ = rc != rr || lc != log_len || memcmp(log_cpp, call_log, lc) || !regions_equal(after_cpp, after_rs, &dreg, &dat);
        if (differ) {
            diffs[f]++;
            all++;
            if (shown < 12) {
                shown++;
                printf("DIFF case %ld %s: result cpp %llx rs %llx\n", k, fn_names[f], (unsigned long long)rc, (unsigned long long)rr);
                if (dreg >= 0) {
                    size_t off = 0;
                    for (int i = 0; i < dreg; i++)
                        off += regions[i].n;
                    printf("  region %s +0x%zx: cpp %02x rs %02x\n", regions[dreg].name, dat, after_cpp[off + dat], after_rs[off + dat]);
                }
                if (lc != log_len || memcmp(log_cpp, call_log, lc)) {
                    size_t o = 0;
                    while (o < lc && o < log_len && log_cpp[o] == call_log[o])
                        o++;
                    size_t from = o > 60 ? o - 60 : 0;
                    printf("  log differs at %zu:\n    cpp ...%.*s\n    rs  ...%.*s\n", o, (int)((lc - from) > 160 ? 160 : lc - from),
                           log_cpp + from, (int)((log_len - from) > 160 ? 160 : log_len - from), call_log + from);
                }
            }
        }
        load_regions(before);
    }
    printf("per function:\n");
    for (int f = 0; f < NF; f++)
        printf("  %-34s %8llu calls %8llu differences\n", fn_names[f], calls[f], diffs[f]);
    printf("goals_doors difftest: %ld cases, seed %llu, %llu differences\n", cases, seed, all);
    return all ? 1 : 0;
}
