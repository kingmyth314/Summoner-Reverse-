// The differential test of the Rust port's avoidance module (2026-12-15, round 4: src/rust/notes/avoidance.md;
// tools/rust-avoidance-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 67 ported functions of game/unnamed_avoidance_0x4a6710.cpp run on random fake worlds. A world: 40 nav walls
// (door and side flags, reference counts, avoidance marks) in 8 grid cells, visibility graphs for size classes 0-2 on
// layers 0-2, and the avoidance tables built by the C++ itself from a random sequence of avoid_add_primitive /
// avoid_area_add / avoid_area_remove / avoid_spline_create calls (boxes and octagons, prohibit and soft, size classes
// 1 and 2, overlapping or not), sometimes with a few fields perturbed. Each case calls one function on the C++
// reference body (cpp_<name>, the unit compiled with RUST_AVOIDANCE) and, from the same start, on the Rust export
// (rs_avoidance_<name>), with arguments drawn for that function: table records or synthetic ones (random axes, half
// sizes, NaN and infinity now and then), points near the obstacles' edges, parameters at the 0.0002 / 0.9998 limits.
// Compared: the return value, every avoidance table and counter, the walls and their points, the graph nodes, the
// grid query's result array, pf_cur_size, the search id, the random state, the console globals, the case's
// argument buffers (out-parameters, reference arrays), and the ordered log of every call into other C++ (the mocks
// below). Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <windows.h>
#include "engine/rust/avoidance_rust.h"
#include "engine/ai/pathfinding.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/math/vector.h"

// ---- The game data the unit reads that is not the unit's own ----
int pf_cur_size;
pf_graph pf_graphs[PF_NUM_SIZES][PF_MAX_LAYERS];
pf_grid_cell *pf_grid_cell_results[100];
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
char next_arg[256];
char string_buffer[1024];

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_float(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
static float odd_float()
{
    switch (rnd_in(40)) {
    case 0: return NAN;
    case 1: return INFINITY;
    case 2: return -INFINITY;
    case 3: return 0.0f;
    case 4: return -0.0f;
    case 5: return 1e-30f;
    default: return rnd_float(-12.0f, 12.0f);
    }
}
static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- the worlds the original survives ----
// The original reads segs[-1] in avoid_merge_shared_segments when two prohibit lists of one size class and layer end
// on the same nav wall with the same side next to each other along it, and then indexes with what it finds there
// (garbage: a crash). The fake worlds avoid it as the game's levels apparently do (reach.md: 10 calls, no crash): at
// most one prohibit obstacle per size class and layer is added while a world is built (they may still merge).
// GUARD is kept as a plain statement wrapper.
#define GUARD(stmt) ({ stmt; true; })

// The glue's log (its check wrappers report their differences through it).
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    printf("exp_log: ");
    vprintf(fmt, ap);
    printf("\n");
    va_end(ap);
}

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

// ---- the fake nav world ----
enum { NWALL = 40, NCELL = 8, NGNODE = 10 };
static vector2 wall_pts[2 * NWALL];
static pf_edge walls[NWALL];
static pf_grid_cell cells[NCELL];
static pf_edge *cell_walls[NCELL][16];
static vector2 gpts[PF_NUM_SIZES][3][NGNODE];
static pf_vis_node gnodes[PF_NUM_SIZES][3][NGNODE];
static int search_id_counter;
static uint32_t rand_dir_state;
static int process_mode;                 // what process_command answers
static char process_arg[64];

static int wall_index(const pf_edge *w) { return w >= walls && w < walls + NWALL ? (int)(w - walls) : -1; }

// ---- the mocks: every game function the unit (and the glue's shims) call ----
// The vector unit's out-of-line members (vsdk/unnamed_vector_0x523f30.cpp), the same bodies.
float vector2::len() const { return (float)sqrt(x * x + y * y); }
float vector2::len_sq() const { return x * x + y * y; }
float vector2::normalize()
{
    float l = len();
    if (l == 0.0f) {
        x = 1.0f;
        y = 0.0f;
        return 1.0f;
    }
    x /= l;
    y /= l;
    return l;
}
void vector2::negate()
{
    x = -x;
    y = -y;
}
void vector3::random_direction()
{
    rand_dir_state = rand_dir_state * 1103515245u + 12345u;
    float a = (float)(rand_dir_state >> 8) * (6.2831853f / 16777216.0f);
    x = cosf(a);
    y = 0.25f;
    z = sinf(a);
    if ((rand_dir_state & 0xff) == 7)
        x = z = 0.0f;                    // a vertical direction now and then: normalize's zero case
    logf("rdir ");
}
bool seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d, float *t, float *u)
{
    double rx = b->x - a->x, ry = b->y - a->y, sx = d->x - c->x, sy = d->y - c->y;
    double den = rx * sy - ry * sx;
    if (fabs(den) < 1e-12)
        return false;
    double qx = c->x - a->x, qy = c->y - a->y;
    *t = (float)((qx * sy - qy * sx) / den);
    *u = (float)((qx * ry - qy * rx) / den);
    return true;
}
bool seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags)
{
    double cr = (double)(s->b->x - s->a->x) * (p->y - s->a->y) - (double)(s->b->y - s->a->y) * (p->x - s->a->x);
    logf("left(%08x,%d) ", fbits(p->x), flags);
    return cr > 0.0;
}
int pf_node_index(const vector2 *node)
{
    int i = node >= wall_pts && node < wall_pts + 2 * NWALL ? (int)(node - wall_pts) : -1;
    logf("nodeidx(%d) ", i);
    return i;
}
// Navigable: outside the closed wall loops (even crossings of a ray in +x), so the inside / outside state the clip
// walks agrees with the walls it crosses, as on a real level.
bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    int odd = 0;
    for (int i = 0; i < NWALL; i++) {
        const pf_edge *w = &walls[i];
        if (w->flags & PF_EDGE_DOOR)
            continue;
        const vector2 *p1 = w->a, *p2 = w->b;
        if ((p1->y > pos->z) != (p2->y > pos->z)
            && pos->x < (p2->x - p1->x) * (pos->z - p1->y) / (p2->y - p1->y) + p1->x)
            odd ^= 1;
    }
    logf("nav(%08x,%08x,%d,%d) ", fbits(pos->x), fbits(pos->z), size, layer);
    return !odd;
}
// Every cell, so every wall the segment crosses is found (each wall is in at least one cell).
int pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b)
{
    for (int i = 0; i < NCELL; i++)
        pf_grid_cell_results[i] = &cells[(i + layer) % NCELL];
    logf("cells(%d,%d,%08x) ", layer, size, fbits(a->x) ^ fbits(b->y));
    return NCELL;
}
int pf_next_search_id()
{
    logf("sid ");
    return ++search_id_counter;
}
int pf_mark_nodes_visible_from_point(const vector2 *pt, int layer, int walk_flags)
{
    unsigned h = fbits(pt->x) * 2654435761u ^ fbits(pt->y) * 40503u ^ (unsigned)layer;
    int n = 0;
    if (pf_cur_size >= 0 && pf_cur_size < PF_NUM_SIZES && layer >= 0 && layer < 3) {
        pf_graph *g = &pf_graphs[pf_cur_size][layer];
        for (int i = 0; i < g->count; i++) {
            h = h * 1103515245u + 12345u;
            if ((h >> 16) & 1) {
                g->points[i].flags |= PFN_VISIBLE;
                n++;
            } else
                g->points[i].flags &= ~PFN_VISIBLE;
        }
    }
    for (int k = 0; k < AVOID_NUM_SEGLISTS; k++) {
        avoid_seglist *sl = &avoid_seglists[k];
        if (!(sl->flags & AVOID_SEGLIST_USED))
            continue;
        for (int i = 0; i < sl->num_corners && i < AVOID_SEGLIST_MAX; i++) {
            h = h * 1103515245u + 12345u;
            if ((h >> 17) & 1) {
                sl->corners[i].node.flags |= PFN_VISIBLE;
                n++;
            } else
                sl->corners[i].node.flags &= ~PFN_VISIBLE;
        }
    }
    if ((h & 15) == 3)
        n += 2;                          // a count that does not match the flags now and then
    logf("vis(%08x,%08x,%d,%d)=%d ", fbits(pt->x), fbits(pt->y), layer, walk_flags, n);
    return n;
}
int timer_get(int scale)
{
    logf("timer(%d) ", scale);
    return 0;
}
void process_command(int arg_types)
{
    logf("process(%d) ", arg_types);
    if (process_mode) {
        arg_type = ARG_STRING;
        strcpy(next_arg, process_arg);
    } else
        arg_type = 0;
}
void print_to_console(const char *text, int flags) { logf("con(%.40s,%d) ", text, flags); }

// ---- The public names: the C++ bodies (the reference), unless the check glue defines them ----
#ifndef AV_CHECK_GLUE
#define AVOIDANCE_TO_CPP(R, name, params, args) R name params { return (R)cpp_##name args; }
AVOIDANCE_FUNCTIONS(AVOIDANCE_TO_CPP)
#undef AVOIDANCE_TO_CPP
#endif

// ---- the state compared after each side ----
struct args {
    avoid_obstacle ob[2];
    avoid_prim prim;
    avoid_poly poly;
    vector2 pts[4];
    vector3 pos;
    rect2d rect;
    float t, u;
    int edge;
    int count;
    avoid_seg_ref_entry refs[600];
    void *ptrs[8];
    int idx[4];
    avoid_area_desc desc;
    avoid_spline_def def;
};
static args A;

struct state {
    avoid_poly polys[AVOID_NUM_POLYS];
    avoid_obstacle obstacles[AVOID_NUM_OBSTACLES];
    avoid_seglist seglists[AVOID_NUM_SEGLISTS];
    avoid_link_block blocks[AVOID_NUM_LINK_BLOCKS];
    avoid_area areas[AVOID_NUM_AREAS];
    avoid_spline splines[AVOID_NUM_SPLINES];
    avoid_spline_point spoints[AVOID_NUM_SPLINE_POINTS];
    char c1[60], c2[60], c3[60];
    int backup_count;
    pf_edge *backup[100];
    int sw[4];
    vector2 wpts[2 * NWALL];
    pf_edge walls[NWALL];
    pf_vis_node gnodes[PF_NUM_SIZES][3][NGNODE];
    pf_grid_cell *cell_results[100];
    int cur_size, sid;
    uint32_t rdir;
    int con[3];
    unsigned atype;
    char next[256], sbuf[256];
    args a;
};
static state start, after_cpp, after_rs;

static void take(state *s)
{
    memcpy(s->polys, avoid_polys, sizeof s->polys);
    memcpy(s->obstacles, avoid_obstacles, sizeof s->obstacles);
    memcpy(s->seglists, avoid_seglists, sizeof s->seglists);
    memcpy(s->blocks, avoid_link_blocks, sizeof s->blocks);
    memcpy(s->areas, avoid_areas, sizeof s->areas);
    memcpy(s->splines, avoid_splines, sizeof s->splines);
    memcpy(s->spoints, avoid_spline_points, sizeof s->spoints);
    memcpy(s->c1, avoid_obstacle_counts, 60);
    memcpy(s->c2, avoid_obstacle_counts_b, 60);
    memcpy(s->c3, avoid_spline_point_counts, 60);
    s->backup_count = avoid_backup_seg_count;
    memcpy(s->backup, avoid_backup_segs, sizeof s->backup);
    s->sw[0] = avoidance_enabled;
    s->sw[1] = avoidance_no_remove;
    s->sw[2] = avoidance_area_type;
    s->sw[3] = avoidance_prohibit;
    memcpy(s->wpts, wall_pts, sizeof s->wpts);
    memcpy(s->walls, walls, sizeof s->walls);
    memcpy(s->gnodes, gnodes, sizeof s->gnodes);
    memcpy(s->cell_results, pf_grid_cell_results, sizeof s->cell_results);
    s->cur_size = pf_cur_size;
    s->sid = search_id_counter;
    s->rdir = rand_dir_state;
    s->con[0] = calling_a_command_function;
    s->con[1] = doing_help_for_comand;
    s->con[2] = checking_status_for_command;
    s->atype = arg_type;
    memcpy(s->next, next_arg, sizeof s->next);
    memcpy(s->sbuf, string_buffer, sizeof s->sbuf);
    memcpy(&s->a, &A, sizeof A);
}
static void put(const state *s)
{
    memcpy(avoid_polys, s->polys, sizeof s->polys);
    memcpy(avoid_obstacles, s->obstacles, sizeof s->obstacles);
    memcpy(avoid_seglists, s->seglists, sizeof s->seglists);
    memcpy(avoid_link_blocks, s->blocks, sizeof s->blocks);
    memcpy(avoid_areas, s->areas, sizeof s->areas);
    memcpy(avoid_splines, s->splines, sizeof s->splines);
    memcpy(avoid_spline_points, s->spoints, sizeof s->spoints);
    memcpy(avoid_obstacle_counts, s->c1, 60);
    memcpy(avoid_obstacle_counts_b, s->c2, 60);
    memcpy(avoid_spline_point_counts, s->c3, 60);
    avoid_backup_seg_count = s->backup_count;
    memcpy(avoid_backup_segs, s->backup, sizeof s->backup);
    avoidance_enabled = s->sw[0];
    avoidance_no_remove = s->sw[1];
    avoidance_area_type = s->sw[2];
    avoidance_prohibit = s->sw[3];
    memcpy(wall_pts, s->wpts, sizeof s->wpts);
    memcpy(walls, s->walls, sizeof s->walls);
    memcpy(gnodes, s->gnodes, sizeof s->gnodes);
    memcpy(pf_grid_cell_results, s->cell_results, sizeof s->cell_results);
    pf_cur_size = s->cur_size;
    search_id_counter = s->sid;
    rand_dir_state = s->rdir;
    calling_a_command_function = s->con[0];
    doing_help_for_comand = s->con[1];
    checking_status_for_command = s->con[2];
    arg_type = s->atype;
    memcpy(next_arg, s->next, sizeof s->next);
    memcpy(string_buffer, s->sbuf, sizeof s->sbuf);
    memcpy(&A, &s->a, sizeof A);
}
// The first differing part; NaN payloads count (both sides run the same operations).
static bool same(const state *a, const state *b, const char **what)
{
#define CMP(field, name)                                                                                               \
    if (memcmp(&a->field, &b->field, sizeof a->field)) {                                                               \
        *what = name;                                                                                                  \
        return false;                                                                                                  \
    }
    CMP(polys, "avoid_polys") CMP(obstacles, "avoid_obstacles") CMP(seglists, "avoid_seglists")
    CMP(blocks, "avoid_link_blocks") CMP(areas, "avoid_areas") CMP(splines, "avoid_splines")
    CMP(spoints, "avoid_spline_points") CMP(c1, "avoid_obstacle_counts") CMP(c2, "avoid_obstacle_counts_b")
    CMP(c3, "avoid_spline_point_counts") CMP(backup_count, "avoid_backup_seg_count") CMP(backup, "avoid_backup_segs")
    CMP(sw, "switches") CMP(wpts, "wall points") CMP(walls, "walls") CMP(gnodes, "graph nodes")
    CMP(cell_results, "pf_grid_cell_results") CMP(cur_size, "pf_cur_size") CMP(sid, "search id")
    CMP(rdir, "random state") CMP(con, "console flags") CMP(atype, "arg_type") CMP(next, "next_arg")
    CMP(sbuf, "string_buffer") CMP(a, "arguments")
#undef CMP
    return true;
}

// ---- the world ----
// A free cell of the loop grid (the first loop resets the set).
static unsigned loop_cells_used;
static int used_cells_pick(int nw)
{
    if (nw == 0)
        loop_cells_used = 0;
    int c = rnd_in(16);
    while (loop_cells_used & (1u << c))
        c = (c + 1) % 16;
    loop_cells_used |= 1u << c;
    return c;
}
static void random_nav()
{
    // closed loops (convex polygons around random centres), then door walls on their own
    int nw = 0, np = 0;
    while (nw < NWALL - 6) {
        int k = 3 + rnd_in(5);
        if (nw + k > NWALL - 4)
            k = NWALL - 4 - nw;
        if (k < 3)
            break;
        // loops on separate cells of a 4 x 4 grid (spacing 5, radius below 2.5): walls never cross, as on a level
        int cell = (int)(used_cells_pick(nw));
        float cx = -7.5f + 5.0f * (cell % 4), cy = -7.5f + 5.0f * (cell / 4), r = rnd_float(0.8f, 2.4f), a0 = rnd_float(0, 6.2831853f);
        int first = np;
        for (int i = 0; i < k; i++) {
            float ang = a0 + (float)i * 6.2831853f / k;
            wall_pts[np].x = cx + r * cosf(ang) * rnd_float(0.7f, 1.0f);
            wall_pts[np].y = cy + r * sinf(ang) * rnd_float(0.7f, 1.0f);
            np++;
        }
        for (int i = 0; i < k; i++) {
            walls[nw].a = &wall_pts[first + i];
            walls[nw].b = &wall_pts[first + (i + 1) % k];
            walls[nw].flags = (ushort)(rnd_in(3) == 0 ? PF_EDGE_SIDE : 0);
            nw++;
        }
    }
    while (nw < NWALL) {
        wall_pts[np].x = rnd_float(-10, 10);
        wall_pts[np].y = rnd_float(-10, 10);
        wall_pts[np + 1].x = wall_pts[np].x + rnd_float(-3, 3);
        wall_pts[np + 1].y = wall_pts[np].y + rnd_float(-3, 3);
        walls[nw].a = &wall_pts[np];
        walls[nw].b = &wall_pts[np + 1];
        walls[nw].flags = PF_EDGE_DOOR;
        np += 2;
        nw++;
    }
    for (int i = 0; i < NWALL; i++) {
        walls[i].door = 0;
        walls[i]._pad0b = 0;
        walls[i].search_id = 0;
    }
    for (int c = 0; c < NCELL; c++)
        cells[c].num_walls = 0;
    for (int i = 0; i < NWALL; i++) {
        int c = i % NCELL;
        cell_walls[c][cells[c].num_walls++] = &walls[i];
    }
    for (int c = 0; c < NCELL; c++) {
        int extra = rnd_in(4);
        for (int j = 0; j < extra && cells[c].num_walls < 16; j++)
            cell_walls[c][cells[c].num_walls++] = &walls[rnd_in(NWALL)];
        cells[c]._unk00 = 0;
        cells[c].walls = cell_walls[c];
    }
    memset(pf_graphs, 0, sizeof pf_graphs);
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < 3; l++) {
            int n = rnd_in(NGNODE + 1);
            for (int i = 0; i < NGNODE; i++) {
                gpts[s][l][i].x = rnd_float(-10, 10);
                gpts[s][l][i].y = rnd_float(-10, 10);
                memset(&gnodes[s][l][i], 0, sizeof gnodes[s][l][i]);
                gnodes[s][l][i].pos = &gpts[s][l][i];
                gnodes[s][l][i].layer = (short)l;
                gnodes[s][l][i].flags = (ushort)(rnd_in(2) ? PFN_VISIBLE : 0);
            }
            pf_graphs[s][l].count = n;
            pf_graphs[s][l].points = gnodes[s][l];
        }
    memset(pf_grid_cell_results, 0, sizeof pf_grid_cell_results);
    pf_cur_size = rnd_in(3);
    search_id_counter = rnd_in(1000);
}

static void random_axes(vector2 *a, vector2 *b, float ea, float eb)
{
    float ang = rnd_float(0, 6.2831853f);
    if (rnd_in(5) == 0)
        ang = (float)rnd_in(8) * 0.78539816f;
    a->x = ea * cosf(ang);
    a->y = ea * sinf(ang);
    b->x = -eb * sinf(ang);
    b->y = eb * cosf(ang);
}

static bool trace_world;
// A prohibit obstacle of this size class and layer already exists.
static bool has_prohibit(int size, int layer)
{
    for (int i = 0; i < AVOID_NUM_OBSTACLES; i++)
        if ((avoid_obstacles[i].flags & AVOID_OB_USED) && (avoid_obstacles[i].flags & AVOID_OB_PROHIBIT)
            && avoid_obstacles[i].size == size && avoid_obstacles[i].layer == layer)
            return true;
    return false;
}
// The centre of the prohibit obstacle of this size class and layer, if there is one.
static const avoid_obstacle *prohibit_of(int size, int layer)
{
    for (int i = 0; i < AVOID_NUM_OBSTACLES; i++)
        if ((avoid_obstacles[i].flags & AVOID_OB_USED) && (avoid_obstacles[i].flags & AVOID_OB_PROHIBIT)
            && avoid_obstacles[i].size == size && avoid_obstacles[i].layer == layer)
            return &avoid_obstacles[i];
    return NULL;
}
// A new prohibit obstacle may go in only as the first of its size class and layer, or on top of that one (so that
// it merges): else it is made soft. Returns the flags to use; may move the centre.
static int prohibit_rule(int flags, int size, int layer, vector2 *c)
{
    if (!(flags & 4))
        return flags;
    const avoid_obstacle *o = prohibit_of(size, layer);
    if (!o)
        return flags;
    if (rnd_in(2)) {
        c->x = o->centre.x + rnd_float(-0.2f, 0.2f);
        c->y = o->centre.y + rnd_float(-0.2f, 0.2f);
        return flags;
    }
    return (flags & ~4) | 8;
}
// Removing an obstacle re-adds the others of its polygon one by one; with more than one other in a prohibit polygon
// they may no longer overlap and become two lists of one size class and layer.
static bool remove_safe()
{
    for (int p = 0; p < AVOID_NUM_POLYS; p++)
        if ((avoid_polys[p].flags & 1) && avoid_polys[p].count > ((avoid_polys[p].flags & 2) ? 2 : 4))
            return false;
    return true;
}
static bool build_world()
{
    cpp_avoid_reset();
    random_nav();
    rand_dir_state = rnd();
    avoidance_enabled = rnd_in(20) != 0;
    avoidance_no_remove = rnd_in(10) == 0;
    avoidance_area_type = rnd_in(2);
    avoidance_prohibit = rnd_in(2);
    int ops = rnd_in(9);
    int layer_mode = rnd_in(3);
    for (int k = 0; k < ops; k++) {
        int what = rnd_in(10);
        if (trace_world)
            fprintf(stderr, "  world op %d: %d\n", k, what);
        int layer = layer_mode == 0 ? 0 : rnd_in(layer_mode == 1 ? 2 : 3);
        // a cluster near the origin, so that obstacles overlap and merge
        vector2 c = { rnd_float(-4, 4), rnd_float(-4, 4) };
        if (what < 5) {
            vector2 a, b;
            float ea = rnd_float(0.3f, 3.0f), eb = rnd_float(0.3f, 3.0f);
            random_axes(&a, &b, ea, rnd_in(3) ? eb : ea);
            int size = 1 + rnd_in(2);
            int flags = prohibit_rule((rnd_in(2) ? 1 : 2) | (rnd_in(3) ? 4 : 8), size, layer, &c);
            if (!GUARD(cpp_avoid_add_primitive(&c, flags, &a, &b, size, layer)))
                return false;
        } else if (what < 8) {
            avoid_area_desc d;
            memset(&d, 0, sizeof d);
            d._unk00 = rnd_in(2) && !has_prohibit(1, layer) && !has_prohibit(2, layer);
            d.shape = rnd_in(2);
            d.cx = c.x;
            d.cz = c.y;
            vector2 a, b;
            random_axes(&a, &b, 1.0f, 1.0f);
            d.ax = a.x;
            d.az = a.y;
            d.bx = b.x;
            d.bz = b.y;
            d.extent_a = rnd_float(0.3f, 3.0f);
            d.extent_b = rnd_float(0.3f, 3.0f);
            d._unk28 = 0.5f;
            d.owner = layer;
            if (!GUARD(cpp_avoid_area_add(&d)))
                return false;
        } else if (what == 8) {
            if (!remove_safe())
                continue;
            int slot = rnd_in(AVOID_NUM_AREAS);
            if (!GUARD(cpp_avoid_area_remove(slot)))
                return false;
        } else {
            avoid_spline_def d;
            memset(&d, 0, sizeof d);
            d.count = rnd_in(9);
            for (int i = 0; i < d.count; i++) {
                d.cell_x[i] = rnd_in(3);
                d.cell_y[i] = rnd_in(3);
                d.p0[i].x = rnd_float(-8, 8);
                d.p0[i].y = rnd_float(-8, 8);
                d.p1[i].x = rnd_float(-8, 8);
                d.p1[i].y = rnd_float(-8, 8);
            }
            cpp_avoid_spline_create(&d);
        }
    }
    if (rnd_in(4) == 0)
        avoid_backup_seg_count = 0;
    // a few perturbations
    if (rnd_in(5) == 0)
        avoid_link_blocks[rnd_in(AVOID_NUM_LINK_BLOCKS)].flags ^= 1;
    if (rnd_in(5) == 0)
        avoid_areas[rnd_in(AVOID_NUM_AREAS)].flags ^= 1;
    log_len = 0;
    call_log[0] = 0;
    return true;
}

// ---- the arguments ----
static avoid_obstacle *used_obstacle()
{
    int k = rnd_in(AVOID_NUM_OBSTACLES);
    for (int i = 0; i < AVOID_NUM_OBSTACLES; i++, k = (k + 1) % AVOID_NUM_OBSTACLES)
        if (avoid_obstacles[k].flags & AVOID_OB_USED)
            return &avoid_obstacles[k];
    return NULL;
}
static avoid_seglist *used_seglist(uint flags)
{
    int k = rnd_in(AVOID_NUM_SEGLISTS);
    for (int i = 0; i < AVOID_NUM_SEGLISTS; i++, k = (k + 1) % AVOID_NUM_SEGLISTS)
        if ((avoid_seglists[k].flags & AVOID_SEGLIST_USED) && (avoid_seglists[k].flags & flags) == flags
            && avoid_seglists[k].num_segs > 0)
            return &avoid_seglists[k];
    return NULL;
}
static avoid_poly *used_poly()
{
    int k = rnd_in(AVOID_NUM_POLYS);
    for (int i = 0; i < AVOID_NUM_POLYS; i++, k = (k + 1) % AVOID_NUM_POLYS)
        if (avoid_polys[k].flags & 1)
            return &avoid_polys[k];
    return NULL;
}
// A synthetic obstacle: a box or an octagon from add_primitive's formulas, or odd values.
static void synthetic_obstacle(avoid_obstacle *o)
{
    avoid_obstacle *u = used_obstacle();
    if (u && rnd_in(2)) {
        *o = *u;
        if (rnd_in(4) == 0)
            o->half_a = odd_float();
        return;
    }
    memset(o, 0, sizeof *o);
    vector2 a, b, c = { rnd_float(-6, 6), rnd_float(-6, 6) };
    float ea = rnd_float(0.1f, 4.0f), eb = rnd_float(0.1f, 4.0f);
    random_axes(&a, &b, ea, eb);
    bool box = rnd_in(2);
    o->flags = (ushort)(AVOID_OB_USED | (rnd_in(2) ? AVOID_OB_PROHIBIT : AVOID_OB_AVOID) | (box ? AVOID_OB_BOX : AVOID_OB_CIRCLE));
    o->size = (short)rnd_in(3);
    o->layer = (short)rnd_in(3);
    o->centre = c;
    o->num_points = box ? 4 : 8;
    vector2 ta = a, tb = b;
    o->half_a = ta.normalize();
    o->axis_a = ta;
    o->half_b = box ? tb.normalize() : o->half_a;
    o->axis_b = box ? tb : vector2(-ta.y, ta.x);
    vector2 s = o->axis_a + o->axis_b;
    s.normalize();
    o->axis_c = s;
    o->axis_d = vector2(-s.y, s.x);
    for (int i = 0; i < o->num_points; i++) {
        float ang = (float)i * 6.2831853f / o->num_points + 0.3926991f;
        o->points[i].x = c.x + o->half_a * cosf(ang) * 1.08f;
        o->points[i].y = c.y + o->half_b * sinf(ang) * 1.08f;
    }
    o->bounds.max_y = c.y + o->half_b * 1.1f;
    o->bounds.min_y = c.y - o->half_b * 1.1f;
    o->bounds.max_x = c.x + o->half_a * 1.1f;
    o->bounds.min_x = c.x - o->half_a * 1.1f;
    if (rnd_in(10) == 0)
        o->axis_b.x = odd_float();
    if (rnd_in(10) == 0)
        o->centre.y = odd_float();
}
static avoid_obstacle *some_obstacle(int k)
{
    if (rnd_in(2)) {
        avoid_obstacle *u = used_obstacle();
        if (u)
            return u;
    }
    synthetic_obstacle(&A.ob[k]);
    return &A.ob[k];
}
// A point near an obstacle: inside, outside, on an edge.
static void point_near(vector2 *p, const avoid_obstacle *o)
{
    switch (rnd_in(4)) {
    case 0:
        p->x = o->centre.x + rnd_float(-1, 1) * o->half_a * 1.3f;
        p->y = o->centre.y + rnd_float(-1, 1) * o->half_b * 1.3f;
        break;
    case 1:
        if (o->num_points > 0) {
            *p = o->points[rnd_in(o->num_points > 8 ? 8 : o->num_points)];
            break;
        }
        // fall through
    case 2:
        p->x = o->centre.x + o->axis_a.x * o->half_a * rnd_float(0.98f, 1.02f);
        p->y = o->centre.y + o->axis_a.y * o->half_a * rnd_float(0.98f, 1.02f);
        break;
    default:
        p->x = odd_float();
        p->y = rnd_float(-10, 10);
    }
}
static void random_rect(rect2d *r)
{
    float x = rnd_float(-8, 8), y = rnd_float(-8, 8);
    r->min_x = x;
    r->max_x = x + rnd_float(-1, 5);
    r->min_y = y;
    r->max_y = y + rnd_float(-1, 5);
    if (rnd_in(15) == 0)
        r->min_x = odd_float();
}
static pf_edge *some_wall() { return &walls[rnd_in(NWALL)]; }

// ---- running one case ----
#ifdef AV_CHECK_GLUE
unsigned long long rust_avoidance_differences();
#define RS(name) name
#else
#define RS(name) rs_avoidance_##name
#endif
#define SIDE(name) (rust ? RS(name) : cpp_##name)

struct callargs {
    int f;
    vector2 *p, *q;
    avoid_obstacle *o1, *o2;
    avoid_prim *prim;
    avoid_poly *poly;
    float margin;
    int i, j, k;
    avoid_seglist *sl, *sl2;
    avoid_seg_ref *s1, *s2;
    pf_edge *w1, *w2;
    void *ptr;
    bool flag;
};

static long long run_side(const callargs &c, bool rust)
{
    switch (c.f) {
    case 0: SIDE(cmd_avoidance)(); return 0;
    case 1: SIDE(avoid_clear_segment_flags)(); return 0;
    case 2: return SIDE(avoid_box_contains_point)(c.p, c.o1, c.margin);
    case 3: return SIDE(avoid_circle_contains_point)(c.p, c.o1, c.margin);
    case 4: return SIDE(avoid_box_contains_point_exact)(c.p, c.o1);
    case 5: return SIDE(avoid_circle_contains_point_exact)(c.p, c.o1);
    case 6: return SIDE(avoid_prim_test)(c.p, c.o1, c.margin);
    case 7: SIDE(avoid_prim_from_segment)(c.prim, c.p, c.q); return 0;
    case 8: return SIDE(avoid_prim_overlap)(c.o1, c.prim, c.margin);
    case 9: return SIDE(avoid_segment_hits_prim)(c.o1, c.p, c.q, c.margin);
    case 10: return SIDE(avoid_box_box_overlap)(c.o1, c.o2);
    case 11: return SIDE(avoid_poly_points_in_box)(c.o1, c.o2);
    case 12: return SIDE(avoid_poly_points_in_circle)(c.o1, c.o2);
    case 13: return SIDE(rect2d_overlap)(A.rect, A.poly.bounds);
    case 14: return SIDE(seg_params_in_range)(&A.t, &A.u);
    case 15: return SIDE(avoid_poly_nearest_edge_hit)(c.p, c.q, c.poly, &A.edge, &A.pts[2]);
    case 16: return SIDE(avoid_poly_from_obstacle)(&A.poly, c.o1);
    case 17: return SIDE(avoid_prim_test_exact)(c.p, c.o1);
    case 18: return SIDE(avoid_merge_obstacle_polys)(&A.poly, c.o1);
    case 19: return (long long)(intptr_t)SIDE(avoid_link_block_alloc)();
    case 20: SIDE(avoid_link_block_free)((avoid_link_block *)c.ptr); return 0;
    case 21: return (long long)(intptr_t)SIDE(avoid_spline_point_alloc)();
    case 22: return (long long)(intptr_t)SIDE(avoid_spline_point_get)(c.i);
    case 23: return (long long)(intptr_t)SIDE(avoid_spline_alloc)();
    case 24: return (long long)(intptr_t)SIDE(avoid_spline_get)(c.i);
    case 25: SIDE(avoid_spline_point_free)((avoid_spline_point *)c.ptr); return 0;
    case 26: SIDE(avoid_spline_point_free_index)(c.i); return 0;
    case 27: SIDE(avoid_spline_free)(c.i); return 0;
    case 28: return SIDE(avoid_spline_point_create)(c.p, c.q, c.i, c.j);
    case 29: return SIDE(avoid_spline_create)(&A.def);
    case 30: return (long long)(intptr_t)SIDE(avoid_seglist_alloc)();
    case 31: return (long long)(intptr_t)SIDE(avoid_poly_alloc)();
    case 32: return (long long)(intptr_t)SIDE(avoid_obstacle_alloc)();
    case 33: return (long long)(intptr_t)SIDE(avoid_area_alloc)();
    case 34: SIDE(avoid_obstacle_free)(c.o1); return 0;
    case 35: SIDE(avoid_seglist_mark_free)(c.sl); return 0;
    case 36: SIDE(avoid_area_free)(c.ptr); return 0;
    case 37: SIDE(avoid_seglists_clear_refs)(); return 0;
    case 38: SIDE(avoid_seglist_free)(c.sl); return 0;
    case 39: SIDE(avoid_poly_release)((avoid_poly *)c.ptr); return 0;
    case 40: SIDE(avoid_area_rebuild)(c.o1); return 0;
    case 41: SIDE(avoid_seglist_calc_corner_offset)(c.sl, c.s1, c.w1, c.i, c.j); return 0;
    case 42: SIDE(avoid_seglist_calc_shared_corner_offset)(c.sl, c.sl2, c.s1, c.s2, c.i, c.j); return 0;
    case 43: SIDE(avoid_seglist_ensure_corner_offset)(c.sl, c.i); return 0;
    case 44: SIDE(avoid_do_poly_seg_list_links)(c.sl); return 0;
    case 45: SIDE(rect2d_add_point)(&A.rect, c.p); return 0;
    case 46: return SIDE(avoid_seglist_add_segment)(c.p, c.q, c.w1, c.w2, c.sl);
    case 47: return SIDE(ptr_array_contains)(c.ptr, A.ptrs, c.i);
    case 48: SIDE(avoid_collect_segment_refs)(&A.count, A.refs, c.w1, c.i, c.j); return 0;
    case 49: return SIDE(qsort_cmp_float_asc)(&A.t, &A.u);
    case 50: return (long long)(intptr_t)SIDE(avoid_ref_entry)(&A.refs[c.i]);
    case 51: SIDE(avoid_sort_refs_along_segment)(A.count, A.refs); return 0;
    case 52: SIDE(avoid_merge_shared_segments)(c.sl); return 0;
    case 53: return SIDE(avoid_clip_segments)(c.poly, c.flag);
    case 54: return SIDE(avoid_qsort_cmp_poly_word)(&A.idx[0], &A.idx[1]);
    case 55: SIDE(avoid_age_segments)(); return 0;
    case 56: return SIDE(avoid_create_obstacle_polys)(c.o1, c.flag);
    case 57: return SIDE(avoid_area_add)(&A.desc);
    case 58: SIDE(avoid_reset)(); return 0;
    case 59: SIDE(avoid_area_remove)(c.i); return 0;
    case 60: return SIDE(avoid_obstacles_overlap)(c.o1, c.o2);
    case 61: return SIDE(avoid_add_primitive)(c.p, c.i, &A.pts[2], &A.pts[3], c.j, c.k);
    case 62: return (long long)(intptr_t)SIDE(avoid_poly_get)(c.sl);
    case 63: {
        float r = SIDE(avoid_poly_add_search_nodes)(c.prim, c.o1);
        return (long long)fbits(r);
    }
    case 64: return SIDE(avoid_point_blocked)(&A.pos, c.i, c.j);
    case 65: return SIDE(avoid_area_contains_point)(&A.pos, c.i, c.j, c.k);
    case 66: return (long long)(intptr_t)SIDE(avoid_record_axis_at)(c.sl, c.i);
    }
    return 0;
}

static const char *const keywords[] = { "enable", "no_remove", "reset", "rect", "circle", "prohibit", "avoid", "ENABLE", "bogus", "" };

// Arguments for function f; false when the world has nothing to call it on (the case is drawn again).
static bool make_args(int f, callargs *c)
{
    memset(c, 0, sizeof *c);
    c->f = f;
    c->margin = rnd_in(3) == 0 ? 0.0f : rnd_in(6) == 0 ? odd_float() : rnd_float(-0.5f, 0.5f);
    for (int i = 0; i < 4; i++) {
        A.pts[i].x = rnd_float(-9, 9);
        A.pts[i].y = rnd_float(-9, 9);
    }
    c->p = &A.pts[0];
    c->q = &A.pts[1];
    switch (f) {
    case 0:
        calling_a_command_function = rnd_in(4) != 0;
        checking_status_for_command = rnd_in(3) == 0;
        doing_help_for_comand = rnd_in(4) == 0;
        process_mode = rnd_in(5) != 0;
        strcpy(process_arg, keywords[rnd_in(10)]);
        return true;
    case 2: case 3: case 4: case 5: case 6: case 17:
        c->o1 = some_obstacle(0);
        point_near(c->p, c->o1);
        return true;
    case 7:
        memset(&A.prim, rnd_in(256), sizeof A.prim);
        c->prim = &A.prim;
        if (rnd_in(8) == 0)
            *c->q = *c->p;
        return true;
    case 8: case 9: case 63:
        c->o1 = some_obstacle(0);
        point_near(c->p, c->o1);
        if (rnd_in(2))
            point_near(c->q, c->o1);
        cpp_avoid_prim_from_segment(&A.prim, c->p, c->q);
        c->prim = &A.prim;
        return true;
    case 10: case 11: case 12: case 60:
        c->o1 = some_obstacle(0);
        c->o2 = some_obstacle(1);
        if (rnd_in(2)) {
            c->o2->centre.x = c->o1->centre.x + rnd_float(-3, 3);
            c->o2->centre.y = c->o1->centre.y + rnd_float(-3, 3);
        }
        return true;
    case 13:
        random_rect(&A.rect);
        if (rnd_in(2))
            random_rect(&A.poly.bounds);
        else {
            A.poly.bounds = A.rect;
            A.poly.bounds.min_x += rnd_float(-6, 6);
            A.poly.bounds.max_y += rnd_float(-6, 6);
        }
        return true;
    case 14: case 49: {
        static const float edges[] = { 0.0002f, 0.9998f, 0.0f, 1.0f, 0.00019999f, 0.99980003f, 0.5f };
        A.t = rnd_in(2) ? edges[rnd_in(7)] : rnd_in(10) == 0 ? odd_float() : rnd_float(-0.2f, 1.2f);
        A.u = rnd_in(2) ? edges[rnd_in(7)] : rnd_in(10) == 0 ? odd_float() : rnd_float(-0.2f, 1.2f);
        return true;
    }
    case 15: {
        avoid_poly *p = used_poly();
        if (!p || rnd_in(3) == 0) {
            synthetic_obstacle(&A.ob[0]);
            memset(&A.poly, 0, sizeof A.poly);
            cpp_avoid_poly_from_obstacle(&A.poly, &A.ob[0]);
            p = &A.poly;
        }
        c->poly = p;
        if (p->num_points > 0) {
            *c->p = p->points[0];
            c->p->x += rnd_float(-3, 3);
            c->q->x = p->points[0].x + rnd_float(-6, 6);
            c->q->y = p->points[0].y + rnd_float(-6, 6);
        }
        A.edge = rnd();
        return true;
    }
    case 16:
        memset(&A.poly, rnd_in(256), sizeof A.poly);
        c->o1 = some_obstacle(0);
        if (rnd_in(5) == 0)
            c->o1->flags &= ~(AVOID_OB_BOX | AVOID_OB_CIRCLE);
        return true;
    case 18: {
        avoid_poly *p = used_poly();
        if (!p)
            return false;
        A.poly = *p;
        c->o1 = some_obstacle(0);
        c->o1->flags = (ushort)((c->o1->flags & ~7) | (A.poly.flags & 7));
        if (rnd_in(6) == 0)
            c->o1->flags ^= AVOID_OB_AVOID;   // the kinds differ: false at once
        if (!(c->o1->flags & (AVOID_OB_BOX | AVOID_OB_CIRCLE)))
            c->o1->flags |= AVOID_OB_BOX;
        return true;
    }
    case 20:
        c->ptr = rnd_in(6) == 0 ? NULL : &avoid_link_blocks[rnd_in(AVOID_NUM_LINK_BLOCKS)];
        return true;
    case 22: case 24: case 26: case 27:
        c->i = rnd_in(8) == 0 ? -1 - rnd_in(2) : rnd_in(f == 22 || f == 26 ? AVOID_NUM_SPLINE_POINTS + 3 : AVOID_NUM_SPLINES + 3);
        if (f == 27) {
            // only splines whose points are valid indices (a stale one would read counts far out of range)
            if (c->i >= 0 && c->i < AVOID_NUM_SPLINES && (avoid_splines[c->i].flags & 1))
                for (int k = 0; k < avoid_splines[c->i].count && k < 8; k++)
                    if (avoid_splines[c->i].points[k] < 0)
                        return false;
        }
        if (f == 26 && c->i >= 0 && c->i < AVOID_NUM_SPLINE_POINTS) {
            avoid_spline_point *pt = &avoid_spline_points[c->i];
            if (pt->size * PF_MAX_LAYERS + pt->layer < -1000)
                return false;
        }
        return true;
    case 25: {
        avoid_spline_point *pt = &avoid_spline_points[rnd_in(AVOID_NUM_SPLINE_POINTS)];
        c->ptr = pt;
        return true;
    }
    case 28:
        c->i = rnd_in(3);
        c->j = rnd_in(3);
        return true;
    case 29:
        memset(&A.def, 0, sizeof A.def);
        A.def.count = rnd_in(9);
        for (int i = 0; i < 8; i++) {
            A.def.cell_x[i] = rnd_in(3);
            A.def.cell_y[i] = rnd_in(3);
            A.def.p0[i].x = rnd_float(-8, 8);
            A.def.p0[i].y = rnd_float(-8, 8);
            A.def.p1[i].x = rnd_float(-8, 8);
            A.def.p1[i].y = rnd_float(-8, 8);
        }
        return true;
    case 34: case 40: {
        c->o1 = used_obstacle();
        if (!c->o1)
            return false;
        if (f == 40) {
            if (!remove_safe())   // also the original's others[3] (D7503)
                return false;
        }
        return true;
    }
    case 35: case 38: case 44: case 52: case 62: case 66: {
        c->sl = used_seglist(f == 52 ? AVOID_SEGLIST_DOOR : 0);
        if (!c->sl)
            return false;
        if (f == 38 && rnd_in(6) == 0)
            c->sl = &avoid_seglists[AVOID_NUM_SEGLISTS - 1] + 1;   // past the table: refused by the index test
        if (f == 66)
            c->i = rnd_in(AVOID_SEGLIST_MAX);
        if (f == 44)
            for (int k = 0; k < c->sl->num_corners; k++)
                if (!c->sl->corners[k].node.links)
                    return rnd_in(2) == 0;   // the out-of-memory exit
        return true;
    }
    case 36:
        c->ptr = rnd_in(2) ? (void *)&avoid_areas[rnd_in(AVOID_NUM_AREAS)] : (void *)&avoid_polys[rnd_in(AVOID_NUM_POLYS)];
        return true;
    case 39:
        c->ptr = rnd_in(6) == 0 ? (void *)(&avoid_polys[AVOID_NUM_POLYS - 1] + 1) : (void *)&avoid_polys[rnd_in(AVOID_NUM_POLYS)];
        if (rnd_in(6) == 0)
            c->ptr = &A.poly;   // outside the table
        return true;
    case 41: case 42: case 43: {
        c->sl = used_seglist(0);
        if (!c->sl || c->sl->num_corners == 0)
            return false;
        c->s1 = &c->sl->segs[rnd_in(c->sl->num_segs)];
        c->i = rnd_in(2) ? c->s1->a : c->s1->b;
        if (f == 41) {
            c->w1 = some_wall();
            c->j = rnd_in(2);
        }
        if (f == 42) {
            c->sl2 = used_seglist(0);
            c->s2 = &c->sl2->segs[rnd_in(c->sl2->num_segs)];
            c->j = rnd_in(2) ? c->s2->a : c->s2->b;
        }
        if (f == 43 && rnd_in(3) == 0)
            c->sl->corners[c->i].offset_state = rnd_in(3) - 1;
        if (f == 43 && c->sl->corners[c->i].offset_state != 1) {
            // a corner on one segment reads that segment's wall (NULL on open ends of soft lists: the clip never asks)
            int on = 0, first = -1;
            for (int k = 0; k < c->sl->num_segs && on < 2; k++)
                if (c->sl->segs[k].a == c->i || c->sl->segs[k].b == c->i) {
                    if (first < 0)
                        first = k;
                    on++;
                }
            if (on == 1 && !c->sl->segs[first].wall)
                return false;
        }
        return true;
    }
    case 45:
        random_rect(&A.rect);
        if (rnd_in(8) == 0)
            c->p->y = odd_float();
        return true;
    case 46: {
        avoid_seglist *sl = used_seglist(0);
        if (!sl || rnd_in(4) == 0) {
            sl = cpp_avoid_seglist_alloc();
            if (!sl)
                return false;
            sl->flags = AVOID_SEGLIST_USED | (rnd_in(2) ? AVOID_SEGLIST_AVOID : AVOID_SEGLIST_DOOR);
            sl->bounds.min_x = sl->bounds.min_y = 3e38f;
            sl->bounds.max_x = sl->bounds.max_y = -3e38f;
        }
        if (sl->num_segs >= 27)
            return false;
        c->sl = sl;
        if (sl->num_corners > 0 && rnd_in(2))
            *c->p = sl->corners[rnd_in(sl->num_corners)].pos;
        if (sl->num_corners > 0 && rnd_in(3) == 0)
            *c->q = sl->corners[rnd_in(sl->num_corners)].pos;
        c->w1 = rnd_in(2) ? some_wall() : NULL;
        c->w2 = rnd_in(2) ? some_wall() : NULL;
        return true;
    }
    case 47:
        for (int i = 0; i < 8; i++)
            A.ptrs[i] = &walls[rnd_in(NWALL)];
        c->ptr = rnd_in(2) ? A.ptrs[rnd_in(8)] : &walls[rnd_in(NWALL)];
        c->i = rnd_in(9);
        return true;
    case 48: case 50: case 51: {
        avoid_seglist *sl = used_seglist(0);
        pf_edge *w = NULL;
        if (sl)
            for (int i = 0; i < sl->num_segs; i++)
                if (sl->segs[i].wall && rnd_in(2)) {
                    w = sl->segs[i].wall;
                    break;
                }
        if (!w)
            w = some_wall();
        c->w1 = w;
        c->i = sl && rnd_in(4) ? sl->size : rnd_in(3);
        c->j = sl && rnd_in(4) ? sl->layer : rnd_in(3);
        memset(A.refs, rnd_in(2) ? 0 : 0x41, sizeof A.refs);
        A.count = f == 48 ? rnd_in(3) : 0;
        if (f == 50 || f == 51) {
            cpp_avoid_collect_segment_refs(&A.count, A.refs, w, c->i, c->j);
            if (A.count == 0)
                return false;
            c->i = rnd_in(A.count);
            if (f == 51 && rnd_in(3) == 0 && A.count > 1)
                A.count = 1 + rnd_in(A.count);
        }
        return true;
    }
    case 53: {
        avoid_poly *p = used_poly();
        if (!p || rnd_in(3) == 0) {
            synthetic_obstacle(&A.ob[0]);
            memset(&A.poly, 0, sizeof A.poly);
            cpp_avoid_poly_from_obstacle(&A.poly, &A.ob[0]);
            p = &A.poly;
        }
        if (p != &A.poly)
            A.poly = *p;
        // a second prohibit list of a size class and layer that has one: made soft (see prohibit_rule)
        for (int k = 0; k < AVOID_NUM_SEGLISTS; k++)
            if ((avoid_seglists[k].flags & (AVOID_SEGLIST_USED | AVOID_SEGLIST_DOOR)) == (AVOID_SEGLIST_USED | AVOID_SEGLIST_DOOR)
                && avoid_seglists[k].size == A.poly.size && avoid_seglists[k].layer == A.poly.layer && !(A.poly.flags & 4))
                A.poly.flags = (short)((A.poly.flags & ~2) | 4);
        c->poly = &A.poly;
        c->flag = rnd_in(2);
        return A.poly.num_points > 0;
    }
    case 54:
        A.idx[0] = rnd_in(AVOID_NUM_POLYS);
        A.idx[1] = rnd_in(AVOID_NUM_POLYS);
        return true;
    case 56: {
        // a fresh obstacle as add_primitive leaves it before its polygon is made
        avoid_obstacle *o = cpp_avoid_obstacle_alloc();
        if (!o)
            return false;
        synthetic_obstacle(&A.ob[0]);
        ushort keep = A.ob[0].flags;
        *o = A.ob[0];
        o->flags = 0;
        ushort fl0 = keep | AVOID_OB_USED;
        o->size = (short)(1 + rnd_in(2));
        o->layer = (short)rnd_in(2);
        o->flags = fl0;
        if (rnd_in(2)) {
            avoid_obstacle *u = used_obstacle();
            if (u && u != o) {
                o->centre.x = u->centre.x + rnd_float(-1, 1);
                o->size = u->size;
                o->layer = u->layer;
                o->flags = (ushort)((o->flags & ~6) | (u->flags & 6));
            }
        }
        if ((o->flags & AVOID_OB_PROHIBIT) && prohibit_of(o->size, o->layer)) {
            vector2 cc = o->centre;
            int fl = prohibit_rule(4, o->size, o->layer, &cc);
            o->centre = cc;
            if (!(fl & 4))
                o->flags = (ushort)((o->flags & ~AVOID_OB_PROHIBIT) | AVOID_OB_AVOID);
        }
        c->o1 = o;
        c->flag = rnd_in(2);
        return true;
    }
    case 57: {
        memset(&A.desc, 0, sizeof A.desc);
        A.desc.owner = rnd_in(3);
        A.desc._unk00 = rnd_in(2) && !prohibit_of(1, A.desc.owner) && !prohibit_of(2, A.desc.owner);
        A.desc.shape = rnd_in(2);
        A.desc.cx = rnd_float(-5, 5);
        A.desc.cz = rnd_float(-5, 5);
        vector2 a, b;
        random_axes(&a, &b, 1.0f, 1.0f);
        A.desc.ax = a.x;
        A.desc.az = a.y;
        A.desc.bx = b.x;
        A.desc.bz = b.y;
        A.desc.extent_a = rnd_float(0.2f, 3.0f);
        A.desc.extent_b = rnd_float(0.2f, 3.0f);
        A.desc._unk28 = rnd_in(4) ? 0.5f : rnd_float(0, 1);
        return true;
    }
    case 59:
        c->i = rnd_in(AVOID_NUM_AREAS + 4) - 2;
        return remove_safe();   // also the original's others[3] (D7503)
    case 61: {
        float ea = rnd_float(0.2f, 3.0f), eb = rnd_float(0.2f, 3.0f);
        random_axes(&A.pts[2], &A.pts[3], ea, rnd_in(3) ? eb : ea);
        A.pts[0].x = rnd_float(-5, 5);
        A.pts[0].y = rnd_float(-5, 5);
        c->j = 1 + rnd_in(2);
        c->k = rnd_in(3);
        c->i = prohibit_rule(rnd_in(16), c->j, c->k, &A.pts[0]);
        return true;
    }
    case 64: case 65: {
        avoid_obstacle *o = used_obstacle();
        A.pos.y = rnd_float(-1, 1);
        if (o) {
            vector2 p;
            point_near(&p, o);
            A.pos.x = p.x;
            A.pos.z = p.y;
        } else {
            A.pos.x = rnd_float(-8, 8);
            A.pos.z = rnd_float(-8, 8);
        }
        c->i = o && rnd_in(4) ? o->layer : rnd_in(3);
        c->j = o && rnd_in(4) ? o->size : rnd_in(3);
        c->k = rnd_in(AVOID_NUM_AREAS);
        if (f == 65 && rnd_in(4)) {
            // a used area and a point near one of its obstacles, on that obstacle's layer and size class
            for (int t = 0; t < AVOID_NUM_AREAS; t++) {
                int k = (c->k + t) % AVOID_NUM_AREAS;
                if ((avoid_areas[k].flags & 1) && avoid_areas[k].count > 0) {
                    const avoid_obstacle *ao = &avoid_obstacles[(int)avoid_areas[k].obstacles[rnd_in(avoid_areas[k].count)]];
                    vector2 p;
                    point_near(&p, ao);
                    A.pos.x = p.x;
                    A.pos.z = p.y;
                    c->i = rnd_in(4) ? ao->layer : rnd_in(3);
                    c->j = rnd_in(4) ? ao->size : rnd_in(3);
                    c->k = k;
                    break;
                }
            }
        }
        return true;
    }
    }
    return true;
}

// ---- the statistics, and a crash of either side ----
// The original reads segs[-1] in some configurations and indexes with what it finds there; the fake worlds avoid
// the ones known (see prohibit_rule), and a crash that remains ends the run with its statistics so far: exit code 3
// when the C++ reference (or the C++ world building) crashed, 4 when the Rust crashed after the C++ side of the
// same case did not (a difference). tools/rust-avoidance-difftest.mjs restarts with the next seed after a 3.
static long runs[RS_AVOIDANCE_COUNT], diffs[RS_AVOIDANCE_COUNT], total, redrawn, cases_done;
static unsigned seed;
static int side_now, f_now = -1;
static const char *const names[RS_AVOIDANCE_COUNT] = {
#define AVOIDANCE_NAME(R, name, params, args) #name,
    AVOIDANCE_FUNCTIONS(AVOIDANCE_NAME)
#undef AVOIDANCE_NAME
};
static void print_summary()
{
    printf("avoidance difftest: seed %u, %ld cases, %ld differences\n", seed, cases_done, total);
    printf("  (redrawn %ld; Rust events: rebuild_others %llu, clip_hits %llu, shared_refs %llu, corner_no_seg %llu, "
           "merge_uninit %llu, links_over %llu, segs_over %llu, spline_over %llu, shared_neg %llu)\n", redrawn,
           rs_avoidance_counters[67], rs_avoidance_counters[68], rs_avoidance_counters[69], rs_avoidance_counters[70],
           rs_avoidance_counters[71], rs_avoidance_counters[72], rs_avoidance_counters[73], rs_avoidance_counters[74], rs_avoidance_counters[75]);
#ifdef AV_CHECK_GLUE
    unsigned long long glue_diffs = rust_avoidance_differences();
    printf("check-glue mode: the glue's check wrappers counted %llu differences\n", glue_diffs);
    if (glue_diffs)
        total++;
#endif
    for (int f = 0; f < RS_AVOIDANCE_COUNT; f++)
        printf("  %-42s %7ld calls %7ld differences\n", names[f], runs[f], diffs[f]);
    fflush(stdout);
}
static LONG CALLBACK crash_handler(EXCEPTION_POINTERS *e)
{
    DWORD code = e->ExceptionRecord->ExceptionCode;
    if (code != EXCEPTION_ACCESS_VIOLATION && code != EXCEPTION_STACK_OVERFLOW)
        return EXCEPTION_CONTINUE_SEARCH;
    if (side_now == 2 && f_now >= 0) {
        runs[f_now]++;
        diffs[f_now]++;
        total++;
    }
    printf("CRASH: %s side, %s, after %ld cases\n", side_now == 2 ? "Rust" : "C++", f_now >= 0 ? names[f_now] : "world building",
           cases_done);
    print_summary();
    ExitProcess(side_now == 2 ? 4 : 3);
    return EXCEPTION_CONTINUE_SEARCH;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    long world_crashes = 0, case_crashes = 0;
    AddVectoredExceptionHandler(1, crash_handler);

    const bool trace = getenv("AV_DIFFTEST_TRACE") != NULL;
    trace_world = trace;
    static char log_cpp[sizeof call_log];
    long world_age = 0;
    for (long n = 0; n < cases; n++) {
        if (world_age-- <= 0) {
            if (trace)
                fprintf(stderr, "world\n");
            side_now = 1;
            f_now = -1;
            while (!build_world())
                world_crashes++;   // (never: a crash ends the run)
            world_age = 8;
        }
        int f = rnd_in(RS_AVOIDANCE_COUNT);
        callargs c;
        if (!make_args(f, &c)) {
            redrawn++;
            n--;
            world_age = 0;
            continue;
        }
        log_len = 0;
        call_log[0] = 0;
        if (trace)
            fprintf(stderr, "case %ld: %s\n", n, names[f]);
        take(&start);
        volatile long long r_cpp = 0, r_rs = 0;
        side_now = 1;
        f_now = f;
        if (!GUARD(r_cpp = run_side(c, false))) {
            case_crashes++;
            put(&start);
            world_age = 0;
            continue;
        }
        take(&after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);
        put(&start);
        log_len = 0;
        call_log[0] = 0;
        side_now = 2;
        bool rs_ok = GUARD(r_rs = run_side(c, true));
        side_now = 0;
        take(&after_rs);
        runs[f]++;
        const char *what = NULL;
        if (!rs_ok)
            what = "the Rust crashed";
        else if (r_cpp != r_rs)
            what = "return value";
        else if (!same(&after_cpp, &after_rs, &what))
            ;
#ifndef AV_CHECK_GLUE
        else if (strcmp(log_cpp, call_log))
            what = "call log";
#endif
        if (what) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld: %s differs: %s (cpp %llx rs %llx)\n", n, names[f], what, (long long)r_cpp, (long long)r_rs);
                if (!strcmp(what, "call log"))
                    printf("  C++:  %.600s\n  Rust: %.600s\n", log_cpp, call_log);
            }
        }
        // the world goes on from the C++ side's state
        put(&after_cpp);
        cases_done++;
    }
    print_summary();
    return total ? 1 : 0;
}
