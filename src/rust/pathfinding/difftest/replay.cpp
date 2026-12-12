// The Rust port's second module, outside the game (docs/future/rust-port.md, 2026-12-12): runs the pathfinding unit's
// ported functions through the game's own check wrapper (src/decomp/modern/rust_pathfinding.cpp with
// RUST_PATHFINDING_CHECK), which runs the Rust and the C++ reference and logs every difference. Built and run by
// tools/pathfinding-replay.mjs, with the real C++ units it calls (pathfinding, geometry, vector, shadows, avoidance,
// visibility) and the Rust library; exp_log prints to stdout. Three modes:
//
//   replay FILE         a recording of the game ([Debug] RustRecord=1 in the check build, rust_pathfinding.rec): the
//                       level graphs and avoidance tables are rebuilt (their pointers relocated) and each recorded call
//                       of ai_path_find / pf_check_direct_walk / pf_slide_move / pf_find_nearest_navigable_point runs
//                       again (the doors answer as they did in the game). Besides the Rust/C++ comparison the C++
//                       result is compared with the game's (informational: the node pool starts fresh, so a path
//                       node's stale height can differ; it is not compared).
//   synth N SEED        N random calls of all 24 functions on random, structurally valid worlds (a new world every 200
//                       calls): graphs with cells, BSP, wall grid, visibility nodes and links across layers, doors, and
//                       avoidance obstacles, polygons, segment lists with corner nodes and link blocks, splines.
//   roundtrip N SEED    a synthetic world recorded with the game's recorder, N recorded calls, the world wiped (the
//                       old graph block filled with 0xcd), then replayed from the file: tests the recorder, the file
//                       and the relocation. Must give 0 differences and 0 game-result mismatches.
//
// Exit code: 0 when the check wrapper logged no difference (and, for roundtrip, every result matched). A watchdog
// stops a run whose current call takes over 20 s and prints which call (seed and index) hung.
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <windows.h>
#include "engine/ai/pathfinding_rust.h"
#include "engine/ai/pathfinding_visibility.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "vsdk/os/console.h"
#include "experimental/experimental.h"

// ---- What the game provides around the units ---------------------------------------------------------------------

static int record_flag;
static bool quiet_logs;
static unsigned long long log_lines;
void exp_log(const char *fmt, ...)
{
    log_lines++;
    if (quiet_logs && strncmp(fmt, "rust pathfinding: %s differs", 28) != 0)
        return;
    va_list ap;
    va_start(ap, fmt);
    printf("log: ");
    vprintf(fmt, ap);
    printf("\n");
    va_end(ap);
}
int exp_ini_int(const char *section, const char *key, int def)
{
    if (!strcmp(section, "Debug") && !strcmp(key, "RustRecord"))
        return record_flag;
    return def;
}
int exp_ini_string(const char *, const char *, const char *def, char *out, int n)
{
    snprintf(out, n, "%s", def);
    return (int)strlen(out);
}

s3d_level level_s3d;
static door_info door_table[256];
static signed char door_answer[256];   // -1: not recorded
static unsigned long long door_unrecorded;
bool door_is_open(door_info *d, float)
{
    long i = (long)(d - door_table);
    if (i < 0 || i >= 256)
        abort();
    if (door_answer[i] < 0) {
        door_unrecorded++;
        return true;
    }
    return door_answer[i] != 0;
}
int timer_get(int) { return 0; }
char string_buffer[4096];

// The geometry unit's avoidance callback (modern/rust_pfgeom.cpp in the game, which this harness does not link).
extern "C" bool rs_cb_avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin)
{
    return avoid_segment_hits_prim(ob, a, b, margin);
}

// ---- The watchdog ------------------------------------------------------------------------------------------------

static volatile LONG progress;
static volatile unsigned long long cur_index;
static unsigned long long cur_seed;
static const char *volatile cur_what = "";
static DWORD WINAPI watchdog(LPVOID)
{
    LONG last = -1;
    int still = 0;
    for (;;) {
        Sleep(1000);
        LONG p = progress;
        if (p == last) {
            if (++still >= 20) {
                printf("WATCHDOG: no progress for 20 s in call %llu (%s), seed %llu; stopping\n", cur_index, cur_what, cur_seed);
                fflush(stdout);
                ExitProcess(3);
            }
        } else {
            still = 0;
            last = p;
        }
    }
    return 0;
}

// ---- Random numbers ----------------------------------------------------------------------------------------------

static uint64_t rng;
static uint32_t rnd() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return (uint32_t)(rng >> 11); }
static int ri(int lo, int hi) { return lo + (int)(rnd() % (uint32_t)(hi - lo + 1)); }
static float rf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / (float)0x1000000; }

// ---- The synthetic world -----------------------------------------------------------------------------------------

#define LAYERS 3
static char *blob;
static size_t blob_cap, blob_used;
template <class T> static T *carve(size_t n)
{
    size_t sz = (n * sizeof(T) + 15) & ~(size_t)15;
    if (!sz)
        sz = 16;
    if (blob_used + sz > blob_cap) {
        printf("synthetic world: block too small\n");
        exit(2);
    }
    T *p = (T *)(blob + blob_used);
    blob_used += sz;
    memset((void *)p, 0, sz);
    return p;
}

static vector2 rv(float r) { vector2 v; v.x = rf(-r, r); v.y = rf(-r, r); return v; }
static pf_bsp *bsp_pool_s;
static int bsp_next, bsp_max;
static pf_bsp *build_bsp(int depth)
{
    if (bsp_next >= bsp_max || ri(0, 11) == 0)
        return NULL;
    pf_bsp *b = &bsp_pool_s[bsp_next++];
    int k = ri(0, 9);
    if (depth >= 6 || k < 2) {
        b->type = 3;
        return b;
    }
    if (k < 5) { b->type = 1; b->data = &pf_nodes[rnd() % pf_node_count]; }
    else { b->type = 2; b->data = &pf_edges[rnd() % pf_edge_count]; }
    b->front = build_bsp(depth + 1);
    b->back = build_bsp(depth + 1);
    return b;
}

static bool synth_walls;
static void build_world()
{
    if (!blob) {
        blob_cap = 8 << 20;
        blob = (char *)malloc(blob_cap);
    }
    blob_used = 0;
    memset(pf_graphs, 0, sizeof pf_graphs);
    memset(pf_layer_links, 0, sizeof pf_layer_links);
    memset(pf_layer_lists, 0, sizeof pf_layer_lists);
    pf_word_pool = carve<short>(8);
    // The nodes: corners of axis-aligned rooms (4 per room, 1 to 9 units wide), so cell edges are room sides.
    const int rooms = 60;
    pf_node_count = rooms * 4;
    pf_nodes = carve<vector2>(pf_node_count);
    for (int r = 0; r < rooms; r++) {
        float x = rf(-40, 40), y = rf(-40, 40), w = rf(1, 9), h = rf(1, 9);
        if (ri(0, 7) == 0) { x = (float)ri(-20, 20); y = (float)ri(-20, 20); w = (float)ri(1, 6); h = (float)ri(1, 6); } // exact coordinates, ties
        pf_nodes[r * 4 + 0].x = x;     pf_nodes[r * 4 + 0].y = y;
        pf_nodes[r * 4 + 1].x = x + w; pf_nodes[r * 4 + 1].y = y;
        pf_nodes[r * 4 + 2].x = x + w; pf_nodes[r * 4 + 2].y = y + h;
        pf_nodes[r * 4 + 3].x = x;     pf_nodes[r * 4 + 3].y = y + h;
    }
    pf_edge_count = rooms * 4;
    pf_edges = carve<pf_edge>(pf_edge_count);
    for (int r = 0; r < rooms; r++)
        for (int k = 0; k < 4; k++) {
            pf_edge *e = &pf_edges[r * 4 + k];
            e->a = &pf_nodes[r * 4 + k];
            e->b = &pf_nodes[r * 4 + (k + 1) % 4];
            e->flags = (ushort)((ri(0, 3) == 0 ? PF_EDGE_SIDE : 0) | (ri(0, 4) == 0 ? PF_EDGE_DOOR : 0));
            e->door = (ubyte)ri(0, 11);
        }
    pf_border_edges = NULL;
    pf_border_edge_count = 0;
    pf_wall_count = synth_walls ? ri(0, 6) : 0;
    pf_walls = pf_wall_count ? carve<pf_wall>(pf_wall_count) : NULL;
    for (int i = 0; i < pf_wall_count; i++) {
        pf_wall *w = &pf_walls[i];
        pf_edge *e = &pf_edges[rnd() % pf_edge_count];
        w->a = e->a;
        w->b = e->b;
        w->layer_a = ri(0, LAYERS - 1);
        w->layer_b = (w->layer_a + ri(1, LAYERS - 1)) % LAYERS;
        w->next = i + 1 < pf_wall_count ? &pf_walls[i + 1] : NULL;
        pf_layer_links[w->layer_a] |= 1 << w->layer_b;
        pf_layer_links[w->layer_b] |= 1 << w->layer_a;
    }
    for (int l = 0; l < LAYERS; l++)
        pf_layer_links[l] |= (uint)(rnd() & ((1 << LAYERS) - 1));
    pf_dword_pool = carve<int>(LAYERS * 4);
    for (int l = 0; l < LAYERS; l++) {
        pf_layer_lists[l].count = ri(0, 3) ? ri(1, 4) : 0;
        pf_layer_lists[l].list = pf_layer_lists[l].count ? &pf_dword_pool[l * 4] : NULL;
    }
    pf_cell_pool = carve<pf_cell>(PF_NUM_SIZES * LAYERS * 8);
    bsp_max = PF_NUM_SIZES * LAYERS * 40;
    pf_bsp_pool = bsp_pool_s = carve<pf_bsp>(bsp_max);
    bsp_next = 0;
    const int max_gcells = PF_NUM_SIZES * LAYERS * 400;
    pf_grid_row_pool = carve<pf_grid_row>(PF_NUM_SIZES * LAYERS * 17);
    pf_grid_cell_pool = carve<pf_grid_cell>(max_gcells);
    pf_edge_ref_pool = carve<pf_edge *>(max_gcells * 6);
    const int max_nodes = PF_NUM_SIZES * LAYERS * 30;
    pf_vis_node_pool = carve<pf_vis_node>(max_nodes);
    pf_link_pool = carve<pf_vis_node *>(max_nodes * 8);
    int ci = 0, ri_ = 0, gci = 0, eri = 0, vi = 0, li = 0;
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < LAYERS; l++) {
            pf_graph *g = &pf_graphs[s][l];
            int nc = ri(0, 4) ? ri(1, 8) : 0;
            pf_cell *prev = NULL;
            for (int i = 0; i < nc; i++) {
                pf_cell *c = &pf_cell_pool[ci++];
                int r = (int)(rnd() % rooms);
                c->edges = &pf_edges[r * 4];
                c->num_edges = 4;
                if (ri(0, 5) == 0 && r + 1 < rooms) c->num_edges = 8;   // two rooms in one cell
                const vector2 *n0 = &pf_nodes[r * 4];
                c->bounds.min_x = n0[0].x; c->bounds.max_x = n0[2].x;
                c->bounds.min_y = n0[0].y; c->bounds.max_y = n0[2].y;
                if (ri(0, 4) == 0) { c->bounds.min_x -= 1; c->bounds.max_y += 2; }
                if (prev) prev->next = c; else g->cells = c;
                prev = c;
            }
            g->bsp = ri(0, 5) == 0 ? NULL : build_bsp(0);
            g->num_bsp = 0;
            if (ri(0, 4) != 0) {
                pf_grid *gr = &g->grid;
                gr->bounds[0] = rf(-50, -20); gr->bounds[1] = 0;
                gr->bounds[2] = rf(-50, -20); gr->bounds[3] = 0;
                static const float sizes[] = { 2.0f, 2.5f, 3.7f, 4.0f, 5.0f, 10.0f / 7.0f };
                gr->bounds[4] = sizes[rnd() % 6]; gr->bounds[5] = sizes[rnd() % 6];
                gr->_unk18 = ri(1, 20); gr->_unk1c = ri(1, 20);
                gr->num_rows = ri(1, 17);
                pf_grid_row *rows = &pf_grid_row_pool[ri_];
                ri_ += gr->num_rows;
                // count per row first, then place
                int counts[17] = { 0 }, idxs[400], nidx = 0;
                for (int y = 0; y < gr->_unk1c && nidx < 400; y++)
                    for (int x = 0; x < gr->_unk18 && nidx < 400; x++)
                        if (ri(0, 1)) { idxs[nidx++] = x + y * gr->_unk18; counts[(x + y * gr->_unk18) % gr->num_rows]++; }
                for (int r = 0; r < gr->num_rows; r++) {
                    rows[r].num_cells = (ushort)counts[r];
                    rows[r].cells = counts[r] ? &pf_grid_cell_pool[gci] : NULL;
                    for (int k = 0; k < nidx; k++)
                        if (idxs[k] % gr->num_rows == r) {
                            pf_grid_cell *gc = &pf_grid_cell_pool[gci++];
                            gc->_unk00 = idxs[k];
                            gc->num_walls = (ushort)ri(0, 6);
                            gc->walls = gc->num_walls ? &pf_edge_ref_pool[eri] : NULL;
                            for (int w = 0; w < gc->num_walls; w++)
                                pf_edge_ref_pool[eri++] = &pf_edges[rnd() % pf_edge_count];
                        }
                }
                gr->rows = rows;
            }
            g->count = ri(0, 4) ? ri(1, 30) : 0;
            g->points = g->count ? &pf_vis_node_pool[vi] : NULL;
            vi += g->count;
        }
    // the visibility nodes and their links (to nodes of the same size class, any layer)
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < LAYERS; l++) {
            pf_graph *g = &pf_graphs[s][l];
            for (int i = 0; i < g->count; i++) {
                pf_vis_node *n = &g->points[i];
                n->pos = &pf_nodes[rnd() % pf_node_count];
                n->layer = (short)l;
                n->flags = (ushort)(ri(0, 5) == 0 ? PFN_SKIP_DOOR_LISTS : 0);
                n->edges[0] = &pf_edges[rnd() % pf_edge_count];
                n->edges[1] = &pf_edges[rnd() % pf_edge_count];
                n->num_links = (short)ri(0, 8);
                n->links = n->num_links ? &pf_link_pool[li] : NULL;
                li += n->num_links;
                for (int k = 0; k < n->num_links; k++) {
                    pf_graph *t = &pf_graphs[s][ri(0, LAYERS - 1)];
                    if (!t->count) t = g;
                    n->links[k] = &t->points[rnd() % t->count];
                }
            }
        }
    pf_mem_size = (int)blob_used;
    pf_bounds.min_x = -60; pf_bounds.max_x = 60; pf_bounds.min_y = -60; pf_bounds.max_y = 60;
    pf_select_graph(0, 0);

    // avoidance
    memset(avoid_obstacles, 0, sizeof avoid_obstacles);
    for (int i = 0; i < AVOID_NUM_OBSTACLES; i++) {
        avoid_obstacle *ob = &avoid_obstacles[i];
        ob->flags = (ushort)((ri(0, 4) ? AVOID_OB_USED : 0) | (ri(0, 1) ? AVOID_OB_PROHIBIT : 0) | (ri(0, 1) ? AVOID_OB_AVOID : 0));
        ob->size = (short)ri(0, PF_NUM_SIZES - 1);
        ob->layer = (short)ri(0, LAYERS - 1);
        ob->num_points = (short)ri(0, 8);
        vector2 c = rv(35.0f);
        float a = rf(0, 6.283f), ha = rf(0.5f, 4), hb = rf(0.5f, 4);
        ob->centre = c;
        ob->axis_a.x = cosf(a); ob->axis_a.y = sinf(a);
        ob->axis_b.x = -sinf(a); ob->axis_b.y = cosf(a);
        ob->axis_c = ob->axis_a; ob->axis_d = ob->axis_b;
        ob->half_a = ha; ob->half_b = hb;
        float mnx = c.x, mxx = c.x, mny = c.y, mxy = c.y;
        for (int k = 0; k < ob->num_points; k++) {
            float t = 6.283f * k / ob->num_points;
            ob->points[k].x = c.x + cosf(t) * ha;
            ob->points[k].y = c.y + sinf(t) * hb;
            if (ob->points[k].x < mnx) mnx = ob->points[k].x;
            if (ob->points[k].x > mxx) mxx = ob->points[k].x;
            if (ob->points[k].y < mny) mny = ob->points[k].y;
            if (ob->points[k].y > mxy) mxy = ob->points[k].y;
        }
        ob->bounds.min_x = mnx; ob->bounds.max_x = mxx; ob->bounds.min_y = mny; ob->bounds.max_y = mxy;
    }
    for (int i = 0; i < PF_NUM_SIZES * PF_MAX_LAYERS; i++) {
        avoid_obstacle_counts[i] = (char)ri(0, 5);
        avoid_obstacle_counts_b[i] = (char)ri(0, 5);
        avoid_spline_point_counts[i] = (char)ri(0, 5);
    }
    memset(avoid_polys, 0, sizeof avoid_polys);
    for (int i = 0; i < AVOID_NUM_POLYS; i++) {
        avoid_poly *p = &avoid_polys[i];
        p->flags = (short)ri(0, 7);
        p->count = (short)ri(0, 4);
        for (int k = 0; k < 8; k++)
            p->obstacles[k] = (char)ri(0, AVOID_NUM_OBSTACLES - 1);
        p->size = (short)ri(0, 2);
        p->layer = (short)ri(0, LAYERS - 1);
        vector2 c = rv(35.0f);
        float w = rf(1, 20), h = rf(1, 20);
        p->bounds.min_x = c.x - w; p->bounds.max_x = c.x + w; p->bounds.min_y = c.y - h; p->bounds.max_y = c.y + h;
    }
    memset(avoid_link_blocks, 0, sizeof avoid_link_blocks);
    memset(avoid_seglists, 0, sizeof avoid_seglists);
    int blk = 0;
    for (int j = 0; j < AVOID_NUM_SEGLISTS; j++) {
        avoid_seglist *sl = &avoid_seglists[j];
        sl->flags = (uint)((ri(0, 3) ? AVOID_SEGLIST_USED : 0) | (ri(0, 2) == 0 ? AVOID_SEGLIST_DOOR : 0)
                           | (ri(0, 5) == 0 ? AVOID_SEGLIST_OFF : 0));
        sl->poly = ri(0, AVOID_NUM_POLYS - 1);
        sl->size = ri(0, PF_NUM_SIZES - 1);
        sl->layer = ri(0, LAYERS - 1);
        sl->num_corners = (short)ri(0, 10);
        for (int k = 0; k < sl->num_corners; k++) {
            avoid_corner *c = &sl->corners[k];
            c->pos = rv(35.0f);
            c->node.pos = &c->pos;
            c->node.layer = (short)sl->layer;
            c->node.flags = (ushort)(ri(0, 5) == 0 ? PFN_SKIP_DOOR_LISTS : 0);
        }
    }
    for (int j = 0; j < AVOID_NUM_SEGLISTS; j++) {
        avoid_seglist *sl = &avoid_seglists[j];
        for (int k = 0; k < sl->num_corners; k++) {
            pf_vis_node *n = &sl->corners[k].node;
            n->num_links = (short)ri(0, 6);
            n->links = avoid_link_blocks[blk++].links;
            for (int q = 0; q < n->num_links; q++) {
                pf_graph *t = &pf_graphs[sl->size][ri(0, LAYERS - 1)];
                avoid_seglist *o = &avoid_seglists[ri(0, AVOID_NUM_SEGLISTS - 1)];
                if (ri(0, 2) == 0 && o->num_corners && o->size == sl->size)
                    n->links[q] = &o->corners[rnd() % o->num_corners].node;
                else if (t->count)
                    n->links[q] = &t->points[rnd() % t->count];
                else
                    n->links[q] = &sl->corners[rnd() % sl->num_corners].node;
            }
        }
        vector2 c = rv(35.0f);
        sl->bounds.min_x = c.x - 5; sl->bounds.max_x = c.x + 5; sl->bounds.min_y = c.y - 5; sl->bounds.max_y = c.y + 5;
    }
    memset(avoid_splines, 0, sizeof avoid_splines);
    memset(avoid_spline_points, 0, sizeof avoid_spline_points);
    for (int i = 0; i < AVOID_NUM_SPLINES; i++) {
        avoid_spline *sp = &avoid_splines[i];
        sp->flags = (short)(ri(0, 2) ? 1 : 0);
        sp->count = (short)ri(0, 8);
        for (int k = 0; k < 8; k++)
            sp->points[k] = (char)(ri(0, 15) == 0 ? -1 : ri(0, AVOID_NUM_SPLINE_POINTS - 1));
    }
    for (int i = 0; i < AVOID_NUM_SPLINE_POINTS; i++) {
        avoid_spline_point *p = &avoid_spline_points[i];
        p->flags = (ushort)ri(0, 1);
        p->size = (char)ri(0, 2);
        p->layer = (char)ri(0, LAYERS - 1);
        p->p0 = rv(35.0f);
        p->p1 = p->p0;
        p->p1.x += rf(-6, 6);
        p->p1.y += rf(-6, 6);
        p->wall.a = &p->p0;
        p->wall.b = &p->p1;
        p->wall.flags = (ushort)ri(0, 1);
    }
    level_s3d.door_records = door_table;
}

static void random_doors()
{
    level_s3d.door_records = door_table;
    level_s3d.num_door_records = ri(0, 12);
    for (int i = 0; i < 256; i++)
        door_answer[i] = (signed char)ri(0, 1);
}

// A point near the graph: a node, a room's inside, or anywhere.
static vector3 rpos()
{
    vector3 v;
    int k = ri(0, 3);
    if (k == 0) { const vector2 &n = pf_nodes[rnd() % pf_node_count]; v.x = n.x; v.z = n.y; }
    else if (k == 1) { const vector2 &n = pf_nodes[(rnd() % (pf_node_count / 4)) * 4]; v.x = n.x + rf(0, 1.5f); v.z = n.y + rf(0, 1.5f); }
    else { v.x = rf(-45, 45); v.z = rf(-45, 45); }
    v.y = ri(0, 3) ? 0.0f : rf(-5, 5);
    return v;
}
static pf_vis_node *rnode(int size)
{
    for (int tries = 0; tries < 8; tries++) {
        if (ri(0, 3) == 0) {
            avoid_seglist *sl = &avoid_seglists[ri(0, AVOID_NUM_SEGLISTS - 1)];
            if (sl->num_corners)
                return &sl->corners[rnd() % sl->num_corners].node;
        }
        pf_graph *g = &pf_graphs[size][ri(0, LAYERS - 1)];
        if (g->count)
            return &g->points[rnd() % g->count];
    }
    return NULL;
}

static const char *const synth_names[] = {
    "ai_path_find", "pf_graph_search", "pf_check_direct_walk", "pf_slide_move", "pf_find_nearest_navigable_point",
    "pf_mark_nodes_visible_from_point", "pf_compute_endpoint_visibility", "ai_path_smooth", "pf_add_avoidance_nodes",
    "pf_sweep_segment", "pf_find_cell_crossing", "seg2d_closest_point", "pool", "pf_node_index", "pf_door_index_is_open",
    "pf_sweep_test_wall", "pf_wall_normal", "pf_sweep_record_hit", "pf_next_search_id",
};
#define SYNTH_KINDS 19

static void random_sweep(pf_sweep *s)
{
    memset((void *)s, 0, sizeof *s);
    vector3 a = rpos(), b = rpos();
    if (ri(0, 1)) { b = a; b.x += rf(-4, 4); b.z += rf(-4, 4); }
    s->from.x = a.x; s->from.y = a.z; s->to.x = b.x; s->to.y = b.z;
    s->size = ri(0, 2);
    s->layer = ri(0, LAYERS - 1);
    s->search_id = pf_next_search_id();
    s->wall = &pf_edges[rnd() % pf_edge_count];
    s->last_corner = ri(0, 3) ? NULL : s->wall->a;
}

static void synth_call(int kind)
{
    int size = ri(0, 2), l0 = ri(0, LAYERS - 1), l1 = ri(0, LAYERS - 1);
    cur_what = synth_names[kind];
    switch (kind) {
    case 0: case 1: {
        vector3 a = rpos(), b = rpos();
        ai_path *p = kind == 0 ? ai_path_find(&a, l0, &b, l1, size, rf(0, 3)) : pf_graph_search(&a, l0, &b, l1, size, rf(0, 3));
        ai_path_free(p);
        break;
    }
    case 2: {
        vector3 a = rpos(), b = rpos();
        float m = ri(0, 2) ? rf(1, 30) : 1e9f;
        pf_check_direct_walk(&a, &b, l0, size, &m);
        break;
    }
    case 3: {
        vector3 a = rpos(), b = a, o = rpos();
        b.x += rf(-5, 5); b.z += rf(-5, 5);
        pf_slide_move(&a, &b, &o, size, l0);
        break;
    }
    case 4: { vector3 a = rpos(); pf_find_nearest_navigable_point(&a, size, l0); break; }
    case 5: { vector3 a = rpos(); vector2 p; p.x = a.x; p.y = a.z; pf_select_graph(size, l0); pf_mark_nodes_visible_from_point(&p, l0, ri(0, 7)); break; }
    case 6: {
        vector3 a = rpos(), b = rpos();
        vector2 p, q; p.x = a.x; p.y = a.z; q.x = b.x; q.y = b.z;
        pf_select_graph(size, l0);
        pf_compute_endpoint_visibility(&p, l0, &q, l1);
        break;
    }
    case 7: {
        ai_path *p = NULL;
        int n = ri(1, 8);
        for (int i = 0; i < n; i++) {
            vector3 v = rpos();
            p = ai_path_node_create_b(v, ri(0, LAYERS - 1), p);
            if (p && ri(0, 6) == 0) p->flags = 2;
        }
        vector3 s = rpos();
        p = ai_path_smooth(p, &s, l0);
        ai_path_free(p);
        break;
    }
    case 8: {
        pf_search_seg sg;
        memset((void *)&sg, 0, sizeof sg);
        sg.a = rnode(size);
        sg.b = rnode(size);
        sg.size = size;
        if (sg.a && sg.b) {
            if (ri(0, 2) == 0) sg.b->layer = sg.a->layer;   // same layer more often
            pf_add_avoidance_nodes(&sg);
        }
        break;
    }
    case 9: { pf_sweep s; random_sweep(&s); pf_sweep_segment(&s); break; }
    case 10: {
        vector3 a = rpos(), b = rpos();
        vector2 p, q, o; p.x = a.x; p.y = a.z; q.x = b.x; q.y = b.z; o = p;
        pf_select_graph(size, l0);
        pf_find_cell_crossing(&o, &p, &q);
        break;
    }
    case 11: {
        vector3 a = rpos();
        vector2 p, o; p.x = a.x; p.y = a.z; o = p;
        pf_edge *e = &pf_edges[rnd() % pf_edge_count];
        if (ri(0, 7) == 0) e->b = e->a;   // degenerate (restored below)
        seg2d_closest_point(&p, e, &o);
        int r = (int)(e - pf_edges) / 4, k = (int)(e - pf_edges) % 4;
        e->a = &pf_nodes[r * 4 + k]; e->b = &pf_nodes[r * 4 + (k + 1) % 4];
        break;
    }
    case 12: {
        ai_path *list = NULL;
        int n = ri(0, 30);
        for (int i = 0; i < n; i++) {
            ai_path *a = ai_path_alloc_node();
            if (a) { a->next = list; list = a; }
        }
        if (list && ri(0, 1)) list = ai_path_pop_node(list);
        if (list && ri(0, 1)) { ai_path *nx = list->next; ai_path_free_node(list); list = nx; }
        vector2 v; v.x = rf(-9, 9); v.y = rf(-9, 9);
        list = ai_path_node_create(v, l0, list);
        ai_path_free(list);
        break;
    }
    case 13: pf_node_index(&pf_nodes[rnd() % pf_node_count]); break;
    case 14: pf_door_index_is_open(ri(-2, 14), 0.4f); break;
    case 15: { pf_sweep s; random_sweep(&s); pf_sweep_test_wall(&s); break; }
    case 16: { vector2 o; o.x = 0; o.y = 0; pf_wall_normal(&pf_edges[rnd() % pf_edge_count], &o); break; }
    case 17: {
        pf_sweep s; random_sweep(&s);
        s.t = rf(0, 1); s.hit_kind = ri(0, 2); s.hit = s.from; s.hit_corner = ri(0, 1) ? s.wall->b : NULL;
        float t = 0; pf_edge w; memset((void *)&w, 0, sizeof w); vector2 pt; pt.x = pt.y = 0; int k = 0; vector2 *c = NULL;
        pf_sweep_record_hit(&s, &t, &w, &pt, &k, &c);
        break;
    }
    case 18: pf_next_search_id(); break;
    }
}

// ---- The recording's reader ----------------------------------------------------------------------------------------

struct region_t { char name[32]; uint64_t addr, size; char *dest; };
static region_t regions[64];
static int nregions;   // world regions first, then the avoidance ones
static int nworld;
static unsigned long long relocated;

struct gdesc_t { const char *name; void *p; size_t n; };
#define G_DESC(v) { #v, (void *)&(v), sizeof(v) },
static gdesc_t gtab[] = { PF_REC_GLOBALS(G_DESC) PF_REC_AVOID_GLOBALS(G_DESC) };

static bool reloc_value(uint64_t v, uint64_t *out)
{
    for (int i = 0; i < nregions; i++)
        if (v >= regions[i].addr && v < regions[i].addr + regions[i].size) {
            *out = v - regions[i].addr + (uint64_t)(size_t)regions[i].dest;
            return true;
        }
    return false;
}
static void relocate(int from, int to)
{
    for (int i = from; i < to; i++) {
        region_t *r = &regions[i];
        for (uint64_t o = (8 - (r->addr & 7)) & 7; o + 8 <= r->size; o += 8) {
            uint64_t v, nv;
            memcpy(&v, r->dest + o, 8);
            if (v && reloc_value(v, &nv)) {
                memcpy(r->dest + o, &nv, 8);
                relocated++;
            }
        }
    }
}

static unsigned long long game_mismatch, calls_replayed, calls_skipped_precalc;
static bool f_eq(float a, float b) { return a == b || (a != a && b != b); }

static int replay_file(const char *path, bool roundtrip)
{
    FILE *f = fopen(path, "rb");
    if (!f) { printf("cannot open %s\n", path); return 2; }
    char magic[8];
    if (fread(magic, 1, 8, f) != 8 || memcmp(magic, "PFREC001", 8)) { printf("%s: not a recording\n", path); return 2; }
    bool have_world = false;
    int mode = 0;   // 0 none, 1 world, 2 avoidance
    char tag[5] = { 0 };
    unsigned len;
    char *buf = NULL;
    size_t cap = 0;
    while (fread(tag, 1, 4, f) == 4 && fread(&len, 4, 1, f) == 1) {
        if (len > cap) { cap = len; buf = (char *)realloc(buf, cap); }
        if (len && fread(buf, 1, len, f) != len) { printf("truncated chunk %s\n", tag); break; }
        if (!strcmp(tag, "WRLD")) {
            nregions = nworld = 0;
            mode = 1;
        } else if (!strcmp(tag, "AVOD")) {
            nregions = nworld;
            mode = 2;
        } else if (!strcmp(tag, "REGN")) {
            rec_region_hdr h;
            memcpy(&h, buf, sizeof h);
            region_t *r = &regions[nregions++];
            memcpy(r->name, h.name, 32);
            r->addr = h.addr;
            r->size = h.size;
            if (!strcmp(h.name, "blob")) {
                r->dest = (char *)malloc(h.size + 16);
            } else {
                r->dest = NULL;
                for (const gdesc_t &g : gtab)
                    if (!strcmp(g.name, h.name)) {
                        if (g.n != h.size) { printf("%s: size %llu in the file, %llu here\n", h.name, h.size, (unsigned long long)g.n); return 2; }
                        r->dest = (char *)g.p;
                    }
                if (!r->dest) { printf("unknown global %s in the file\n", h.name); return 2; }
            }
            memcpy(r->dest, buf + sizeof h, h.size);
        } else if (!strcmp(tag, "WEND")) {
            nworld = nregions;
            relocate(0, nworld);
            have_world = true;
            mode = 0;
        } else if (!strcmp(tag, "AEND")) {
            relocate(nworld, nregions);
            mode = 0;
        } else if (!strcmp(tag, "NOGR")) {
            have_world = false;
        } else if (!strcmp(tag, "CALL")) {
            if (!have_world) continue;
            rec_call_t r;
            memcpy((void *)&r, buf, sizeof r);
            const rec_path_t *pts = (const rec_path_t *)(buf + sizeof r);
            const rec_door_t *ds = (const rec_door_t *)(buf + sizeof r + r.path_n * sizeof(rec_path_t));
            if (r.precalc) { calls_skipped_precalc++; continue; }
            Precalc_vis_method = false;
            pf_search_id = r.search_id;
            pf_cur_size = r.cur_size;
            pf_cur_layer = r.cur_layer;
            uint64_t g = 0;
            pf_cur_graph = r.cur_graph && reloc_value(r.cur_graph, &g) ? (pf_graph *)(size_t)g : &pf_graphs[0][0];
            seg2d_denom = r.denom; seg2d_cross = r.cross; seg2d_param = r.param;
            ai_path_pool_init();
            for (int i = r.pool_free; i < AI_PATH_MAX_NODES && ai_path_free_list; i++)   // as short as in the game
                ai_path_free_list = ai_path_free_list->next;
            level_s3d.door_records = door_table;
            level_s3d.num_door_records = r.door_count;
            memset(door_answer, -1, sizeof door_answer);
            for (int i = 0; i < r.ndoors; i++)
                if (ds[i].door >= 0 && ds[i].door < 256)
                    door_answer[ds[i].door] = (signed char)ds[i].open;
            cur_index = calls_replayed;
            InterlockedIncrement(&progress);
            bool mism = false;
            vector3 a = r.a, b = r.b, o;
            memset((void *)&o, 0, sizeof o);
            switch (r.fn) {
            case REC_FIND: {
                cur_what = "ai_path_find";
                ai_path *p = ai_path_find(&a, r.i0, &b, r.i1, r.i2, r.f0);
                mism |= (p != NULL) != (r.ret != 0) || !f_eq(b.x, r.out.x) || !f_eq(b.z, r.out.z);
                int i = 0;
                for (ai_path *n = p; n; n = n->next, i++)
                    if (i >= r.path_n || !f_eq(n->pos.x, pts[i].pos.x) || !f_eq(n->pos.z, pts[i].pos.z) || n->layer != pts[i].layer
                        || n->flags != pts[i].flags)
                        mism = true;
                if (i != r.path_n && r.path_n < 64) mism = true;
                if (mism && game_mismatch < 10) {
                    int pn = 0;
                    for (ai_path *n = p; n; n = n->next) pn++;
                    printf("  ai_path_find: recorded ret %d path %d to (%g %g), replayed path %d to (%g %g)\n", r.ret, r.path_n,
                           r.out.x, r.out.z, pn, b.x, b.z);
                    ai_path *n = p;
                    for (int q = 0; q < r.path_n && q < 6; q++, n = n ? n->next : NULL)
                        printf("    [%d] rec (%g %g L%d f%d) now (%g %g L%d f%d)\n", q, pts[q].pos.x, pts[q].pos.z, pts[q].layer,
                               pts[q].flags, n ? n->pos.x : 0, n ? n->pos.z : 0, n ? n->layer : -9, n ? n->flags : -9);
                }
                ai_path_free(p);
                break;
            }
            case REC_DIRECT_WALK:
                cur_what = "pf_check_direct_walk";
                mism |= pf_check_direct_walk(&a, &b, r.i0, r.i1, &r.f0) != (r.ret != 0);
                break;
            case REC_SLIDE: {
                cur_what = "pf_slide_move";
                bool k = pf_slide_move(&a, &b, &o, r.i0, r.i1);
                mism |= k != (r.ret != 0) || (k && (!f_eq(o.x, r.out.x) || !f_eq(o.y, r.out.y) || !f_eq(o.z, r.out.z)));
                break;
            }
            case REC_NEAREST: {
                cur_what = "pf_find_nearest_navigable_point";
                bool k = pf_find_nearest_navigable_point(&a, r.i0, r.i1);
                mism |= k != (r.ret != 0) || !f_eq(a.x, r.out.x) || !f_eq(a.y, r.out.y) || !f_eq(a.z, r.out.z);
                break;
            }
            }
            if (mism) {
                game_mismatch++;
                if (game_mismatch <= 10)
                    printf("game result differs (call %llu, %s)\n", calls_replayed, cur_what);
            }
            calls_replayed++;
        }
        (void)mode;
    }
    fclose(f);
    printf("replay: %llu calls replayed (%llu with Precalc_vis_method skipped), %llu pointers relocated, %llu C++ results "
           "differ from the game's (informational), %llu door queries not in the recording\n", calls_replayed,
           calls_skipped_precalc, relocated, game_mismatch, door_unrecorded);
    return roundtrip && (game_mismatch || door_unrecorded) ? 1 : 0;
}

int main(int argc, char **argv)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    if (argc < 2) {
        printf("usage: replay FILE | synth N SEED [walls] | roundtrip N SEED\n");
        return 2;
    }
    CreateThread(NULL, 0, watchdog, NULL, 0, NULL);
    rust_pathfinding_frame();   // the check mode's start line; its report runs at exit
    pf_debug_mode = 1;
    int rc = 0;
    if (!strcmp(argv[1], "replay") && argc >= 3) {
        rc = replay_file(argv[2], false);
    } else if (!strcmp(argv[1], "synth") && argc >= 4) {
        unsigned long long n = strtoull(argv[2], NULL, 10);
        cur_seed = strtoull(argv[3], NULL, 10);
        synth_walls = argc >= 5 && !strcmp(argv[4], "walls");
        // PF_POOL_KEEP=1: never re-initialise the node pool between calls, and print its free count every 1000 calls
        // (a leak shows as a falling count)
        const char *pk = getenv("PF_POOL_KEEP");
        int pool_keep = pk && *pk == '1';
        rng = cur_seed * 0x9e3779b97f4a7c15ull + 1;
        unsigned long long per_kind[SYNTH_KINDS] = { 0 };
        for (unsigned long long i = 0; i < n; i++) {
            if (i % 200 == 0) build_world();
            cur_index = i;
            InterlockedIncrement(&progress);
            if (!pool_keep || i == 0) ai_path_pool_init();
            else if (i % 1000 == 0) {
                int f = 0;
                for (ai_path *q = ai_path_free_list; q; q = q->next) f++;
                printf("pool: call %llu, %d free\n", i, f);
            }
            random_doors();
            int kind = ri(0, 9) < 4 ? ri(0, 4) : ri(0, SYNTH_KINDS - 1);   // the four entry points more often
            per_kind[kind]++;
            synth_call(kind);
        }
        printf("synth: %llu calls, seed %llu%s:", n, cur_seed, synth_walls ? ", with layer walls" : "");
        for (int k = 0; k < SYNTH_KINDS; k++)
            printf(" %s %llu", synth_names[k], per_kind[k]);
        printf("\n");
    } else if (!strcmp(argv[1], "roundtrip") && argc >= 4) {
        unsigned long long n = strtoull(argv[2], NULL, 10);
        cur_seed = strtoull(argv[3], NULL, 10);
        rng = cur_seed * 0x9e3779b97f4a7c15ull + 1;
        build_world();
        record_flag = 1;
        rust_pathfinding_level_loaded();
        for (unsigned long long i = 0; i < n; i++) {
            cur_index = i;
            InterlockedIncrement(&progress);
            ai_path_pool_init();
            if (i % 7 == 3)   // a nearly empty pool now and then (in the game, characters hold paths in it)
                for (int q = 0; q < AI_PATH_MAX_NODES - 3 && ai_path_free_list; q++)
                    ai_path_free_list = ai_path_free_list->next;
            random_doors();
            if (i % 50 == 25) {   // the avoidance tables change now and then
                avoid_obstacles[i % AVOID_NUM_OBSTACLES].centre.x += 1.0f;
                avoid_spline_points[i % AVOID_NUM_SPLINE_POINTS].p1.y += 0.5f;
            }
            synth_call(ri(0, 4) == 1 ? 0 : ri(0, 4));   // the four recorded functions (and graph_search, unrecorded)
        }
        rust_pathfinding_record_stop();
        record_flag = 0;
        unsigned long long before = rust_pathfinding_differences();
        // wipe the world: the old block becomes garbage, the globals zero
        memset(blob, 0xcd, blob_cap);
        blob = NULL;   // a new block for any later world (the old one stays allocated, garbage)
#define G_WIPE(v) memset((void *)&(v), 0, sizeof(v));
        PF_REC_GLOBALS(G_WIPE)
        PF_REC_AVOID_GLOBALS(G_WIPE)
        char path[MAX_PATH];
        DWORD k = GetModuleFileNameA(NULL, path, sizeof path);
        while (k && path[k - 1] != '\\' && path[k - 1] != '/') k--;
        snprintf(path + k, sizeof path - k, "rust_pathfinding.rec");
        rc = replay_file(path, true);
        printf("roundtrip: %llu differences while recording, %llu in the replay\n", before, rust_pathfinding_differences() - before);
    } else {
        printf("usage: replay FILE | synth N SEED [walls] | roundtrip N SEED\n");
        return 2;
    }
    unsigned long long d = rust_pathfinding_differences();
    printf("total differences (Rust against C++): %llu\n", d);
    return d ? 1 : rc;
}
