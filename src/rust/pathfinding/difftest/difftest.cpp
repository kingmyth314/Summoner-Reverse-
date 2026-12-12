// The Rust pilot's differential test (docs/future/rust-port.md, 2026-12-12): the C++ reference bodies of the
// pathfinding geometry unit (game/unnamed_pfgeom_0x4a4ee0.cpp built with RUST_PFGEOM, so its functions are cpp_*)
// against the Rust exports (src/rust/pathfinding, module pfgeom, rs_*), on synthetic navigation meshes and random queries. No game
// files. Built and run by tools/pfgeom-difftest.mjs with the 64-bit build's clang flags.
//
//   pfgeom-difftest.exe [cases per function (100000)] [seed (1)]
//
// Each case: a random starting state S of the globals the unit writes (seg2d_denom / cross / param, pf_cur_size /
// layer / graph, pf_grid_cell_count, pf_grid_cell_results[100]) is loaded; the Rust runs with copies of the
// out-parameters; its result and the globals are kept; S is loaded again; the C++ runs on the real out-parameters;
// then return values, out-parameters and all of the globals are compared. Floats compare by bits, except that two
// NaNs count as equal (the NaN payload an SSE operation keeps depends on its operand order, which neither compiler
// promises; the NaN cases are counted and printed). Exit code 0 only when there is no difference.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <vector>
#include "engine/ai/pfgeom_rust.h"

// ---- What the unit needs from other units -----------------------------------------------------------------------

avoid_obstacle avoid_obstacles[AVOID_NUM_OBSTACLES];
char avoid_obstacle_counts[PF_NUM_SIZES * PF_MAX_LAYERS];
char avoid_obstacle_counts_b[PF_NUM_SIZES * PF_MAX_LAYERS];

// A deterministic stand-in for the avoidance unit's test: the same answer for the same obstacle and points, so the
// two sides see the same "obstacle" whatever it is.
static uint32_t avoid_salt;
bool avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin)
{
    uint32_t h = avoid_salt ^ (uint32_t)(ob - avoid_obstacles) * 0x9e3779b9u, v[5];
    memcpy(&v[0], &a->x, 4); memcpy(&v[1], &a->y, 4); memcpy(&v[2], &b->x, 4); memcpy(&v[3], &b->y, 4);
    memcpy(&v[4], &margin, 4);
    for (int i = 0; i < 5; i++) { h ^= v[i]; h *= 0x85ebca6bu; h ^= h >> 13; }
    return (h & 3) == 0;
}
extern "C" bool rs_cb_avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin)
{
    return avoid_segment_hits_prim(ob, a, b, margin);
}

// The member (modern/rust_pfgeom.cpp in the game): cpp_segments_intersect_xz calls it.
void vector2::from_xz(const vector3 *v) { cpp_vector2_from_xz(this, v); }

// The vector unit (vsdk/unnamed_vector_0x523f30.cpp) is linked for vector2::normalize; its other functions need
// these, which the test never reaches.
extern "C" void stub_frand() __asm__("_Z5frandv");
extern "C" void stub_frand_range() __asm__("_Z11frand_rangeff");
extern "C" void stub_m1() __asm__("_ZN6matrix16set_from_forwardERK7vector3");
extern "C" void stub_m2() __asm__("_ZN6matrix21set_from_unit_forwardERK7vector3");
extern "C" void stub_m3() __asm__("_ZN6matrixC1Efff");
extern "C" void stub_frand() { abort(); }
extern "C" void stub_frand_range() { abort(); }
extern "C" void stub_m1() { abort(); }
extern "C" void stub_m2() { abort(); }
extern "C" void stub_m3() { abort(); }

// ---- Random numbers ---------------------------------------------------------------------------------------------

static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)(rng_state >> 11); }
static int rint_(int lo, int hi) { return lo + (int)(rnd() % (uint32_t)(hi - lo + 1)); }
static float bits_f(uint32_t u) { float f; memcpy(&f, &u, 4); return f; }
static uint32_t f_bits(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }

static std::vector<float> fpool;
// A coordinate: small integers (shared end points, collinear and axis-parallel cases), thirds and sevenths
// (rounding), uniform values, earlier values again (exact equalities); `wild` adds zeros, tiny, huge, infinite and
// NaN values.
static float rf(bool wild, float range = 60.0f)
{
    int k = rint_(0, 99);
    float f;
    if (k < 30) f = (float)rint_(-8, 8);
    else if (k < 45) f = (float)rint_(-300, 300) / 3.0f;
    else if (k < 55) f = (float)rint_(-300, 300) / 7.0f;
    else if (k < 80) f = ((float)(rnd() & 0xffffff) / 16777216.0f * 2.0f - 1.0f) * range;
    else if (k < 93 && !fpool.empty()) f = fpool[rnd() % fpool.size()];
    else if (wild) {
        static const uint32_t sp[] = { 0x00000000, 0x80000000, 0x00000001, 0x00800000, 0x0d800000, 0x7f7fffff, 0xff7fffff,
                                       0x4f000000, 0xcf000000, 0x4f800000, 0x7f800000, 0xff800000, 0x7fc00000, 0xffc00000,
                                       0x3f800001, 0x33800000, 0x5f000000 };
        f = bits_f(sp[rnd() % (sizeof sp / sizeof sp[0])]);
    } else
        f = (float)rint_(-40, 40) * 0.25f;
    if (!wild && !(fabsf(f) <= 1000.0f)) f = (float)rint_(-8, 8);   // the pool holds wild values too
    if (fpool.size() < 4096) fpool.push_back(f); else fpool[rnd() % fpool.size()] = f;
    return f;
}
static vector2 rv(bool wild, float range = 60.0f) { vector2 v; v.x = rf(wild, range); v.y = rf(wild, range); return v; }

// ---- A synthetic navigation mesh ---------------------------------------------------------------------------------

#define LAYERS_USED 4
static std::vector<vector2> nodes;
static std::vector<pf_edge> edges;
static std::vector<pf_wall> walls;
static std::vector<pf_cell> cells;
static std::vector<pf_bsp> bsps;
static std::vector<pf_grid_cell> gcells;
static std::vector<pf_grid_row> grows;

static int bsp_next;
static pf_bsp *build_bsp(int depth)
{
    if (bsp_next >= (int)bsps.size() || rint_(0, 11) == 0) return NULL;
    pf_bsp *b = &bsps[bsp_next++];
    int k = rint_(0, 9);
    if (depth >= 7 || k < 2) {
        b->type = 3; b->data = NULL; b->front = b->back = NULL;
        return b;
    }
    if (k < 5) { b->type = 1; b->data = &nodes[rnd() % nodes.size()]; }
    else { b->type = 2; b->data = &edges[rnd() % edges.size()]; }
    b->front = build_bsp(depth + 1);
    b->back = build_bsp(depth + 1);
    return b;
}

static void build_world()
{
    fpool.clear();
    nodes.assign(300, vector2());
    for (auto &n : nodes) n = rv(false, 50.0f);
    edges.assign(400, pf_edge());
    for (auto &e : edges) {
        e.a = &nodes[rnd() % nodes.size()];
        e.b = &nodes[rnd() % nodes.size()];
        e.flags = (ushort)rint_(0, 3); e.door = (ubyte)rint_(0, 255); e._pad0b = 0; e.search_id = rint_(0, 1000);
    }
    walls.assign(rint_(0, 80), pf_wall());
    for (size_t i = 0; i < walls.size(); i++) {
        pf_wall &w = walls[i];
        w.a = &nodes[rnd() % nodes.size()];
        w.b = &nodes[rnd() % nodes.size()];
        w.layer_a = rint_(0, LAYERS_USED - 1);
        w.layer_b = (w.layer_a + rint_(1, LAYERS_USED - 1)) % LAYERS_USED;   // a transition joins two layers (layer_a == layer_b can loop for ever in pf_trace_edge_crossings, in both)
        w.next = i + 1 < walls.size() ? &walls[i + 1] : NULL;
    }
    pf_walls = walls.empty() ? NULL : &walls[0];
    pf_wall_count = (int)walls.size();

    cells.assign(PF_NUM_SIZES * LAYERS_USED * 10, pf_cell());
    bsps.assign(PF_NUM_SIZES * LAYERS_USED * 60, pf_bsp());
    bsp_next = 0;
    memset(pf_graphs, 0, sizeof pf_graphs);
    // The grid cells: built per graph into one pool (reserved, so the pointers stay).
    gcells.clear(); gcells.reserve(PF_NUM_SIZES * LAYERS_USED * 40 * 40);
    grows.clear(); grows.reserve(PF_NUM_SIZES * LAYERS_USED * 32);
    int ci = 0;
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < LAYERS_USED; l++) {
            pf_graph *g = &pf_graphs[s][l];
            g->count = rint_(0, 4) == 0 ? 0 : rint_(1, 50);
            int nc = rint_(0, 10);
            pf_cell *prev = NULL;
            for (int i = 0; i < nc; i++) {
                pf_cell *c = &cells[ci++];
                float x0 = rf(false, 50.0f), x1 = rf(false, 50.0f), y0 = rf(false, 50.0f), y1 = rf(false, 50.0f);
                c->bounds.min_x = x0 < x1 ? x0 : x1; c->bounds.max_x = x0 < x1 ? x1 : x0;
                c->bounds.min_y = y0 < y1 ? y0 : y1; c->bounds.max_y = y0 < y1 ? y1 : y0;
                c->num_edges = rint_(0, 12);
                c->edges = &edges[rnd() % (edges.size() - 12)];
                c->_unk08 = 0;
                c->next = NULL;
                if (prev) prev->next = c; else g->cells = c;
                prev = c;
            }
            g->bsp = rint_(0, 5) == 0 ? NULL : build_bsp(0);
            if (rint_(0, 4) != 0) {
                pf_grid *gr = &g->grid;
                gr->bounds[0] = rf(false, 60.0f) - 20.0f; gr->bounds[1] = 0;
                gr->bounds[2] = rf(false, 60.0f) - 20.0f; gr->bounds[3] = 0;
                static const float sizes[] = { 1.0f, 2.5f, 3.7f, 1.0f / 3.0f, 4.0f, 0.7f, 10.0f / 7.0f };
                gr->bounds[4] = sizes[rnd() % 7]; gr->bounds[5] = sizes[rnd() % 7];
                gr->_unk18 = rint_(1, 40); gr->_unk1c = rint_(1, 40);
                gr->num_rows = rint_(1, 17);
                std::vector<std::vector<int>> buckets(gr->num_rows);
                for (int y = 0; y < gr->_unk1c; y++)
                    for (int x = 0; x < gr->_unk18; x++)
                        if (rint_(0, 1)) buckets[(x + y * gr->_unk18) % gr->num_rows].push_back(x + y * gr->_unk18);
                size_t row0 = grows.size();
                for (int r = 0; r < gr->num_rows; r++) {
                    pf_grid_row row;
                    row.num_cells = (ushort)buckets[r].size(); row._pad02 = 0;
                    row.cells = buckets[r].empty() ? NULL : &gcells[0] + gcells.size();
                    for (int idx : buckets[r]) {
                        pf_grid_cell c; c._unk00 = idx; c.num_walls = 0; c._pad06 = 0; c.walls = NULL;
                        gcells.push_back(c);
                    }
                    grows.push_back(row);
                }
                gr->rows = &grows[row0];
                gr->_unk28 = 0;
            }
        }
    for (int i = 0; i < AVOID_NUM_OBSTACLES; i++) {
        avoid_obstacle *ob = &avoid_obstacles[i];
        memset(ob, 0, sizeof *ob);
        ob->flags = (ushort)((rint_(0, 4) ? AVOID_OB_USED : 0) | rint_(0, 7) << 1 & 6);
        ob->size = (short)rint_(0, PF_NUM_SIZES - 1);
        ob->layer = (short)rint_(0, LAYERS_USED - 1);
        float x0 = rf(false, 50.0f), x1 = rf(false, 50.0f), y0 = rf(false, 50.0f), y1 = rf(false, 50.0f);
        ob->bounds.min_x = x0 < x1 ? x0 : x1; ob->bounds.max_x = x0 < x1 ? x1 : x0;
        ob->bounds.min_y = y0 < y1 ? y0 : y1; ob->bounds.max_y = y0 < y1 ? y1 : y0;
    }
    for (int i = 0; i < PF_NUM_SIZES * PF_MAX_LAYERS; i++) {
        avoid_obstacle_counts[i] = (char)rint_(0, 6);
        avoid_obstacle_counts_b[i] = (char)rint_(0, 6);
    }
    avoid_salt = rnd();
}

// ---- State, comparison ---------------------------------------------------------------------------------------

struct state {
    float denom, cross, param;
    int cur_layer, cur_size;
    pf_graph *cur_graph;
    int cell_count;
    pf_grid_cell *results[100];
};
static void st_save(state *s)
{
    s->denom = seg2d_denom; s->cross = seg2d_cross; s->param = seg2d_param;
    s->cur_layer = pf_cur_layer; s->cur_size = pf_cur_size; s->cur_graph = pf_cur_graph;
    s->cell_count = pf_grid_cell_count; memcpy(s->results, pf_grid_cell_results, sizeof s->results);
}
static void st_load(const state *s)
{
    seg2d_denom = s->denom; seg2d_cross = s->cross; seg2d_param = s->param;
    pf_cur_layer = s->cur_layer; pf_cur_size = s->cur_size; pf_cur_graph = s->cur_graph;
    pf_grid_cell_count = s->cell_count; memcpy(pf_grid_cell_results, s->results, sizeof s->results);
}
static void st_random(state *s)
{
    s->denom = rf(true); s->cross = rf(true); s->param = rf(true);
    s->cur_size = rint_(0, PF_NUM_SIZES - 1); s->cur_layer = rint_(0, LAYERS_USED - 1);
    s->cur_graph = &pf_graphs[s->cur_size][s->cur_layer];
    s->cell_count = rint_(-3, 120);
    for (int i = 0; i < 100; i++) s->results[i] = (pf_grid_cell *)(uintptr_t)(0x1000 + rnd());
}

struct fn_stat { const char *name; long cases, diffs; long extra[8]; long nan; };
static fn_stat *cur;
static long nan_equal;
static bool f_same(float a, float b)
{
    if (f_bits(a) == f_bits(b)) return true;
    if (a != a && b != b) { nan_equal++; cur->nan++; return true; }
    return false;
}

static char why[512];
static int whyn;
static void note(const char *fmt, ...) __attribute__((format(printf, 1, 2)));
#include <stdarg.h>
static void note(const char *fmt, ...)
{
    va_list ap; va_start(ap, fmt);
    if (whyn < (int)sizeof why - 1) whyn += vsnprintf(why + whyn, sizeof why - whyn, fmt, ap);
    va_end(ap);
}
static void cmp_f(const char *what, float r, float c) { if (!f_same(r, c)) note(" %s rs=%08x cpp=%08x;", what, f_bits(r), f_bits(c)); }
static void cmp_i(const char *what, long long r, long long c) { if (r != c) note(" %s rs=%lld cpp=%lld;", what, r, c); }
static void cmp_p(const char *what, const void *r, const void *c) { if (r != c) note(" %s rs=%p cpp=%p;", what, r, c); }
static void cmp_v2(const char *what, const vector2 &r, const vector2 &c)
{
    char b[64];
    snprintf(b, sizeof b, "%s.x", what); cmp_f(b, r.x, c.x);
    snprintf(b, sizeof b, "%s.y", what); cmp_f(b, r.y, c.y);
}
static void cmp_state(const state &r, const state &c)
{
    cmp_f("seg2d_denom", r.denom, c.denom); cmp_f("seg2d_cross", r.cross, c.cross); cmp_f("seg2d_param", r.param, c.param);
    cmp_i("pf_cur_layer", r.cur_layer, c.cur_layer); cmp_i("pf_cur_size", r.cur_size, c.cur_size);
    cmp_p("pf_cur_graph", r.cur_graph, c.cur_graph); cmp_i("pf_grid_cell_count", r.cell_count, c.cell_count);
    for (int i = 0; i < 100; i++)
        if (r.results[i] != c.results[i]) { note(" pf_grid_cell_results[%d] differs;", i); break; }
}
static char inputs[512];
static void end_case()
{
    cur->cases++;
    if (whyn) {
        cur->diffs++;
        if (cur->diffs <= 5) printf("DIFF %s:%s\n    inputs: %s\n", cur->name, why, inputs);
    }
    whyn = 0; why[0] = 0;
}
static void in(const char *fmt, ...)
{
    va_list ap; va_start(ap, fmt); vsnprintf(inputs, sizeof inputs, fmt, ap); va_end(ap);
}
#define HX(f) f_bits(f)

// One case: S loaded, the Rust (RS) with copies of the outs, state kept, S again, the C++ (CPP), compare.
#define CASE(RS, CPP, CMP)                       \
    do {                                         \
        state s0, sr, sc;                        \
        st_random(&s0);                          \
        st_load(&s0);                            \
        RS;                                      \
        st_save(&sr);                            \
        st_load(&s0);                            \
        CPP;                                     \
        st_save(&sc);                            \
        CMP;                                     \
        cmp_state(sr, sc);                       \
        end_case();                              \
    } while (0)

// pf_trace_edge_crossings (and pf_straight_walk_clear) loop until pf_first_edge_crossing finds nothing. On some random
// meshes that never happens (the C++ and the Rust alike): the loop is replayed here, step by step with both sides'
// pf_first_edge_crossing, and a case that has not ended after 1000 steps is skipped and counted.
static long endless;
static bool crossings_endless(vector2 cur, int layer, vector2 to)
{
    vector2 hit = {}, hit2 = {};
    seg2d seg = { &cur, &to };
    int hl = 0, hl2 = 0;
    for (int k = 0; k < 1000; k++) {
        bool c = cpp_pf_first_edge_crossing(&seg, layer, &hit, &hl);
        bool r = rs_pf_first_edge_crossing(&seg, layer, &hit2, &hl2);
        if (c != r) return false;            // a difference: let the case report it (it ends, or both loop)
        if (!c) return false;
        if (endless == 0 && k >= 990)
            fprintf(stderr, "endless pf_trace_edge_crossings: step %d at (%.9g %.9g) layer %d -> (%.9g %.9g) layer %d\n", k,
                    (double)cur.x, (double)cur.y, layer, (double)hit.x, (double)hit.y, hl);
        cur = hit;
        layer = hl;
    }
    return true;
}

// About one box query in six gets a NaN, -inf or -1e20 coordinate, or a NaN half size: the float-to-int conversions then
// give INT_MIN at both ends of that axis (one iteration, an out-of-range cell). +inf / +1e20 are left out: they are
// as safe in the C++, but the naive_int experiment would turn them into i32::MAX and loop for ever.
static void box_wild(vector2 *pt, float *half)
{
    static const uint32_t wild[] = { 0x7fc00000, 0xff800000, 0xe0ad78ec };   // NaN, -inf, -1e20
    switch (rint_(0, 31)) {
    case 0: case 1: pt->x = bits_f(wild[rnd() % 3]); break;
    case 2: case 3: pt->y = bits_f(wild[rnd() % 3]); break;
    case 4: *half = bits_f(wild[0]); break;
    default: break;
    }
}

static vector2 *pick_node() { return &nodes[rnd() % nodes.size()]; }
static vector2 pt_near() { vector2 v = rv(false, 55.0f); return v; }
static pf_grid *pick_grid(int *s, int *l)
{
    for (int k = 0; k < 50; k++) {
        *s = rint_(0, PF_NUM_SIZES - 1); *l = rint_(0, LAYERS_USED - 1);
        if (pf_graphs[*s][*l].grid.num_rows) return &pf_graphs[*s][*l].grid;
    }
    return NULL;
}

static bool trace;
#define SETCUR(k) do { cur = &st[k]; if (trace) { fprintf(stderr, "%ld %d\n", i, k); fflush(stderr); } } while (0)

int main(int argc, char **argv)
{
    trace = argc > 3;
    long n = argc > 1 ? atol(argv[1]) : 100000;
    rng_state = 0x9e3779b97f4a7c15ull ^ (uint64_t)(argc > 2 ? atoll(argv[2]) : 1) * 0x2545f4914f6cdd1dull;
    static fn_stat st[24] = {
        { "vector2::from_xz" }, { "float_lerp_range" }, { "pf_select_graph" }, { "seg2d_point_left_of" },
        { "pf_segment_hits_walls" }, { "pf_first_edge_crossing" }, { "pf_trace_edge_crossings" }, { "segments_intersect_xz" },
        { "pf_straight_walk_clear" }, { "seg2d_segment_intersect" }, { "seg2d_line_intersect" }, { "pf_bsp_node_find" },
        { "pf_bsp_find_cell" }, { "pf_point_is_navigable" }, { "grid_hash_bucket" }, { "grid_linear_index" },
        { "pf_grid_hash_find" }, { "seg2d_intersect_params" }, { "pf_grid_cells_in_box" }, { "pf_grid_cells_along_segment" },
        { "pf_cells_along_segment" }, { "pf_cells_in_box" }, { "seg2d_point_near_middle" }, { "pf_layer_from_edges" },
    };
    for (long i = 0; i < n; i++) {
        if (i % 2000 == 0) build_world();
        // 0 from_xz
        SETCUR(0);
        {
            vector3 v3 = { rf(true), rf(true), rf(true) };
            vector2 r = rv(true), c = r;
            in("v=(%08x %08x %08x)", HX(v3.x), HX(v3.y), HX(v3.z));
            CASE(rs_vector2_from_xz(&r, &v3), cpp_vector2_from_xz(&c, &v3), cmp_v2("this", r, c));
        }
        // 1 float_lerp_range
        SETCUR(1);
        {
            float x = rf(true), x0 = rf(true), y0 = rf(true), x1 = rf(true), y1 = rf(true), r = 0, c = 0;
            in("%08x %08x %08x %08x %08x", HX(x), HX(x0), HX(y0), HX(x1), HX(y1));
            CASE(r = rs_float_lerp_range(x, x0, y0, x1, y1), c = cpp_float_lerp_range(x, x0, y0, x1, y1), cmp_f("ret", r, c));
        }
        // 2 pf_select_graph (any size / layer of the table)
        SETCUR(2);
        {
            int s = rint_(0, PF_NUM_SIZES - 1), l = rint_(0, PF_MAX_LAYERS - 1);
            in("size %d layer %d", s, l);
            CASE(rs_pf_select_graph(s, l), cpp_pf_select_graph(s, l), (void)0);
        }
        // 3 seg2d_point_left_of
        SETCUR(3);
        {
            vector2 p = rv(true), a = rv(true), b = rv(true);
            seg2d s = { &a, &b };
            bool r = 0, c = 0;
            in("p=(%08x %08x) a=(%08x %08x) b=(%08x %08x)", HX(p.x), HX(p.y), HX(a.x), HX(a.y), HX(b.x), HX(b.y));
            CASE(r = rs_seg2d_point_left_of(&p, &s, 0), c = cpp_seg2d_point_left_of(&p, &s, 0), cmp_i("ret", r, c));
        }
        // 4 pf_segment_hits_walls
        SETCUR(4);
        {
            vector2 a = pt_near(), b = rint_(0, 3) ? pt_near() : *pick_node();
            int layer = rint_(-1, LAYERS_USED - 1), flags = rint_(0, 7);
            bool r = 0, c = 0;
            in("a=(%08x %08x) b=(%08x %08x) layer %d flags %d", HX(a.x), HX(a.y), HX(b.x), HX(b.y), layer, flags);
            CASE(r = rs_pf_segment_hits_walls(&a, &b, layer, flags), c = cpp_pf_segment_hits_walls(&a, &b, layer, flags), cmp_i("ret", r, c));
        }
        // 5 pf_first_edge_crossing
        SETCUR(5);
        {
            vector2 a = rint_(0, 3) ? pt_near() : *pick_node(), b = pt_near();
            seg2d s = { &a, &b };
            int layer = rint_(0, LAYERS_USED - 1);
            vector2 rh = rv(true), ch = rh;
            int rl = rint_(-5, 5), cl = rl;
            bool r = 0, c = 0;
            in("a=(%08x %08x) b=(%08x %08x) layer %d", HX(a.x), HX(a.y), HX(b.x), HX(b.y), layer);
            CASE(r = rs_pf_first_edge_crossing(&s, layer, &rh, &rl), c = cpp_pf_first_edge_crossing(&s, layer, &ch, &cl),
                 (cmp_i("ret", r, c), cmp_v2("hit", rh, ch), cmp_i("hit_layer", rl, cl)));
        }
        // 6 pf_trace_edge_crossings
        SETCUR(6);
        {
            vector3 pos = { rf(false, 55.0f), rf(false), rf(false, 55.0f) }, dest = { rf(false, 55.0f), rf(false), rf(false, 55.0f) };
            int layer = rint_(0, LAYERS_USED - 1), r = 0, c = 0;
            in("pos=(%08x %08x) dest=(%08x %08x) layer %d", HX(pos.x), HX(pos.z), HX(dest.x), HX(dest.z), layer);
            if (crossings_endless(vector2(pos.x, pos.z), layer, vector2(dest.x, dest.z)))
                endless++;
            else
                CASE(r = rs_pf_trace_edge_crossings(&pos, layer, &dest), c = cpp_pf_trace_edge_crossings(&pos, layer, dest), cmp_i("ret", r, c));
        }
        // 7 segments_intersect_xz
        SETCUR(7);
        {
            vector3 p[4];
            for (auto &v : p) { v.x = rf(true); v.y = rf(true); v.z = rf(true); }
            bool r = 0, c = 0;
            in("a=(%08x %08x) b=(%08x %08x) c=(%08x %08x) d=(%08x %08x)", HX(p[0].x), HX(p[0].z), HX(p[1].x), HX(p[1].z), HX(p[2].x), HX(p[2].z), HX(p[3].x), HX(p[3].z));
            CASE(r = rs_segments_intersect_xz(&p[0], &p[1], &p[2], &p[3]), c = cpp_segments_intersect_xz(&p[0], &p[1], &p[2], &p[3]), cmp_i("ret", r, c));
        }
        // 8 pf_straight_walk_clear
        SETCUR(8);
        {
            vector2 a = pt_near(), b = pt_near();
            int al = rint_(0, LAYERS_USED - 1), bl = rint_(0, 2) ? al : rint_(0, LAYERS_USED - 1), flags = rint_(0, 7);
            bool r = 0, c = 0;
            in("a=(%08x %08x) %d b=(%08x %08x) %d flags %d", HX(a.x), HX(a.y), al, HX(b.x), HX(b.y), bl, flags);
            if (crossings_endless(a, al, b))
                endless++;
            else
                CASE(r = rs_pf_straight_walk_clear(&a, al, &b, bl, flags), c = cpp_pf_straight_walk_clear(&a, al, &b, bl, flags), cmp_i("ret", r, c));
        }
        // 9 seg2d_segment_intersect (out NULL one time in eight)
        SETCUR(9);
        {
            vector2 p[4];
            for (auto &v : p) v = rint_(0, 4) ? rv(true) : *pick_node();
            if (rint_(0, 5) == 0) p[2 + rint_(0, 1)] = p[rint_(0, 1)];          // a shared end point
            if (rint_(0, 5) == 0) { float t = (float)rint_(-4, 8) * 0.25f;        // collinear
                p[2].x = p[0].x + (p[1].x - p[0].x) * t; p[2].y = p[0].y + (p[1].y - p[0].y) * t;
                t = (float)rint_(-4, 8) * 0.25f; p[3].x = p[0].x + (p[1].x - p[0].x) * t; p[3].y = p[0].y + (p[1].y - p[0].y) * t; }
            seg2d a = { &p[0], &p[1] }, b = { &p[2], &p[3] };
            bool null_out = rint_(0, 7) == 0;
            vector2 ro = rv(true), co = ro;
            int r = 0, c = 0;
            in("a=(%08x %08x)-(%08x %08x) b=(%08x %08x)-(%08x %08x)%s", HX(p[0].x), HX(p[0].y), HX(p[1].x), HX(p[1].y), HX(p[2].x), HX(p[2].y), HX(p[3].x), HX(p[3].y), null_out ? " out NULL" : "");
            CASE(r = rs_seg2d_segment_intersect(&a, &b, null_out ? NULL : &ro), c = cpp_seg2d_segment_intersect(&a, &b, null_out ? NULL : &co),
                 (cmp_i("ret", r, c), cmp_v2("out", ro, co)));
            if (c >= -1 && c <= 4) cur->extra[c + 1]++;
        }
        // 10 seg2d_line_intersect
        SETCUR(10);
        {
            vector2 p[4];
            for (auto &v : p) v = rv(true);
            seg2d a = { &p[0], &p[1] }, b = { &p[2], &p[3] };
            float bias = rint_(0, 1) ? 0.0f : rf(true);
            vector2 ro = rv(true), co = ro;
            in("s=(%08x %08x)-(%08x %08x) line=(%08x %08x)-(%08x %08x) bias %08x", HX(p[0].x), HX(p[0].y), HX(p[1].x), HX(p[1].y), HX(p[2].x), HX(p[2].y), HX(p[3].x), HX(p[3].y), HX(bias));
            CASE(rs_seg2d_line_intersect(&a, &b, &ro, bias), cpp_seg2d_line_intersect(&a, &b, &co, bias), cmp_v2("out", ro, co));
        }
        // 11 pf_bsp_node_find (a random node of a random tree, or NULL)
        SETCUR(11);
        {
            pf_bsp *node = bsp_next && rint_(0, 15) ? &bsps[rnd() % bsp_next] : NULL;
            vector2 pt = rint_(0, 3) ? pt_near() : *pick_node();
            pf_bsp *r = 0, *c = 0;
            in("node %d pt=(%08x %08x)", node ? (int)(node - &bsps[0]) : -1, HX(pt.x), HX(pt.y));
            CASE(r = rs_pf_bsp_node_find(node, &pt), c = cpp_pf_bsp_node_find(node, &pt), cmp_p("ret", r, c));
        }
        // 12 pf_bsp_find_cell
        SETCUR(12);
        {
            vector3 pos = { rf(false, 55.0f), rf(false), rf(false, 55.0f) };
            int layer = rint_(-1, LAYERS_USED - 1);
            pf_bsp *r = 0, *c = 0;
            in("pos=(%08x %08x) layer %d", HX(pos.x), HX(pos.z), layer);
            CASE(r = rs_pf_bsp_find_cell(&pos, layer), c = cpp_pf_bsp_find_cell(&pos, layer), cmp_p("ret", r, c));
        }
        // 13 pf_point_is_navigable
        SETCUR(13);
        {
            vector3 pos = { rf(false, 55.0f), rf(false), rf(false, 55.0f) };
            int s = rint_(0, PF_NUM_SIZES - 1), l = rint_(0, 5) ? rint_(0, LAYERS_USED - 1) : rint_(0, PF_MAX_LAYERS - 1);
            bool r = 0, c = 0;
            in("pos=(%08x %08x) size %d layer %d", HX(pos.x), HX(pos.z), s, l);
            CASE(r = rs_pf_point_is_navigable(&pos, s, l), c = cpp_pf_point_is_navigable(&pos, s, l), cmp_i("ret", r, c));
        }
        // 14 grid_hash_bucket (no division by 0, no INT_MIN % -1: both end the program)
        SETCUR(14);
        {
            int x = rint_(0, 3) ? rint_(-50, 50) : (int)rnd(), y = rint_(0, 3) ? rint_(-50, 50) : (int)rnd(), w = rint_(0, 3) ? rint_(1, 60) : (int)rnd();
            int m = rint_(0, 1) ? rint_(1, 1000) : -rint_(2, 1000), r = 0, c = 0;
            in("%d %d %d %d", x, y, w, m);
            CASE(r = rs_grid_hash_bucket(x, y, w, m), c = cpp_grid_hash_bucket(x, y, w, m), cmp_i("ret", r, c));
        }
        // 15 grid_linear_index
        SETCUR(15);
        {
            int x = (int)rnd(), y = rint_(0, 1) ? rint_(-50, 50) : (int)rnd(), w = (int)rnd(), r = 0, c = 0;
            in("%d %d %d", x, y, w);
            CASE(r = rs_grid_linear_index(x, y, w), c = cpp_grid_linear_index(x, y, w), cmp_i("ret", r, c));
        }
        // 16 pf_grid_hash_find
        SETCUR(16);
        {
            int s, l;
            pf_grid *g = pick_grid(&s, &l);
            if (g) {
                int x = rint_(-3, g->_unk18 + 2), y = rint_(-3, g->_unk1c + 2);
                pf_grid_cell *r = 0, *c = 0;
                in("%d %d grid %d/%d", x, y, s, l);
                CASE(r = rs_pf_grid_hash_find(x, y, g), c = cpp_pf_grid_hash_find(x, y, g), cmp_p("ret", r, c));
            }
        }
        // 17 seg2d_intersect_params
        SETCUR(17);
        {
            vector2 p[4];
            for (auto &v : p) v = rv(true);
            float rt = rf(true), ru = rf(true), ct = rt, cu = ru;
            bool r = 0, c = 0;
            in("(%08x %08x)-(%08x %08x) (%08x %08x)-(%08x %08x)", HX(p[0].x), HX(p[0].y), HX(p[1].x), HX(p[1].y), HX(p[2].x), HX(p[2].y), HX(p[3].x), HX(p[3].y));
            CASE(r = rs_seg2d_intersect_params(&p[0], &p[1], &p[2], &p[3], &rt, &ru), c = cpp_seg2d_intersect_params(&p[0], &p[1], &p[2], &p[3], &ct, &cu),
                 (cmp_i("ret", r, c), cmp_f("t", rt, ct), cmp_f("u", ru, cu)));
        }
        // 18 pf_grid_cells_in_box (the box stays within 9 x 9 cells: pf_grid_cell_results holds 100)
        SETCUR(18);
        {
            int s, l;
            pf_grid *g = pick_grid(&s, &l);
            if (g) {
                float cs = g->bounds[4] < g->bounds[5] ? g->bounds[4] : g->bounds[5];
                vector2 pt;
                pt.x = g->bounds[0] + (float)rint_(-60, g->_unk18 * 30 + 60) / 30.0f * g->bounds[4] + (rint_(0, 3) ? 0.0f : rf(false, 1.0f));
                pt.y = g->bounds[2] + (float)rint_(-60, g->_unk1c * 30 + 60) / 30.0f * g->bounds[5];
                float half = rint_(0, 3) ? (float)rint_(0, 400) / 100.0f * cs : (float)rint_(0, 8) * 0.5f * cs;
                box_wild(&pt, &half);
                int r = 0, c = 0;
                in("pt=(%08x %08x) half %08x grid %d/%d", HX(pt.x), HX(pt.y), HX(half), s, l);
                CASE(r = rs_pf_grid_cells_in_box(&pt, half, g), c = cpp_pf_grid_cells_in_box(&pt, half, g), cmp_i("ret", r, c));
            }
        }
        // 19 pf_grid_cells_along_segment (at most 45 cells each way: under 100 results)
        SETCUR(19);
        {
            int s, l;
            pf_grid *g = pick_grid(&s, &l);
            if (g) {
                vector2 a, b;
                a.x = g->bounds[0] + rf(false, 1.0f) * 0 + (float)rint_(-90, g->_unk18 * 30 + 90) / 30.0f * g->bounds[4];
                a.y = g->bounds[2] + (float)rint_(-90, g->_unk1c * 30 + 90) / 30.0f * g->bounds[5];
                if (rint_(0, 3)) { a.x += rf(false, 0.5f) * g->bounds[4]; a.y += rf(false, 0.5f) * g->bounds[5]; }
                b.x = a.x + (rint_(0, 7) ? rf(false, 1.0f) * 44.0f : 0.0f) * g->bounds[4];
                b.y = a.y + (rint_(0, 7) ? rf(false, 1.0f) * 44.0f : 0.0f) * g->bounds[5];
                if (rint_(0, 15) == 0) b = a;
                if (fabsf(b.x - a.x) > 44.0f * g->bounds[4] || fabsf(b.y - a.y) > 44.0f * g->bounds[5]) b = a;
                int r = 0, c = 0;
                in("a=(%08x %08x) b=(%08x %08x) grid %d/%d", HX(a.x), HX(a.y), HX(b.x), HX(b.y), s, l);
                CASE(r = rs_pf_grid_cells_along_segment(&a, &b, g), c = cpp_pf_grid_cells_along_segment(&a, &b, g), cmp_i("ret", r, c));
                cur->extra[r > 7 ? 7 : r]++;
            }
        }
        // 20 pf_cells_along_segment (layer, size; graphs without a grid return 0)
        SETCUR(20);
        {
            int s = rint_(0, PF_NUM_SIZES - 1), l = rint_(0, LAYERS_USED - 1);
            pf_grid *g = &pf_graphs[s][l].grid;
            vector2 a, b;
            float c4 = g->num_rows ? g->bounds[4] : 1.0f, c5 = g->num_rows ? g->bounds[5] : 1.0f;
            a.x = g->bounds[0] + (float)rint_(0, 40 * 30) / 30.0f * c4;
            a.y = g->bounds[2] + (float)rint_(0, 40 * 30) / 30.0f * c5;
            b.x = a.x + (float)rint_(-40 * 7, 40 * 7) / 7.0f * c4;
            b.y = a.y + (float)rint_(-40 * 7, 40 * 7) / 7.0f * c5;
            int r = 0, c = 0;
            in("layer %d size %d a=(%08x %08x) b=(%08x %08x)", l, s, HX(a.x), HX(a.y), HX(b.x), HX(b.y));
            CASE(r = rs_pf_cells_along_segment(l, s, &a, &b), c = cpp_pf_cells_along_segment(l, s, &a, &b), cmp_i("ret", r, c));
        }
        // 21 pf_cells_in_box
        SETCUR(21);
        {
            int s = rint_(0, PF_NUM_SIZES - 1), l = rint_(0, LAYERS_USED - 1);
            pf_grid *g = &pf_graphs[s][l].grid;
            float c4 = g->num_rows ? g->bounds[4] : 1.0f, c5 = g->num_rows ? g->bounds[5] : 1.0f;
            vector2 pt;
            pt.x = g->bounds[0] + (float)rint_(-60, 40 * 30) / 30.0f * c4;
            pt.y = g->bounds[2] + (float)rint_(-60, 40 * 30) / 30.0f * c5;
            float half = (float)rint_(0, 400) / 100.0f * (c4 < c5 ? c4 : c5);
            box_wild(&pt, &half);
            int r = 0, c = 0;
            in("layer %d size %d pt=(%08x %08x) half %08x", l, s, HX(pt.x), HX(pt.y), HX(half));
            CASE(r = rs_pf_cells_in_box(l, s, &pt, half), c = cpp_pf_cells_in_box(l, s, &pt, half), cmp_i("ret", r, c));
        }
        // 22 seg2d_point_near_middle
        SETCUR(22);
        {
            vector2 p = rv(true), a = rv(true), b = rv(true);
            if (rint_(0, 3) == 0) b = a;
            seg2d s = { &a, &b };
            float dist = rint_(0, 1) ? 3.0f : rf(true);
            int r = 0, c = 0;
            in("p=(%08x %08x) a=(%08x %08x) b=(%08x %08x) dist %08x", HX(p.x), HX(p.y), HX(a.x), HX(a.y), HX(b.x), HX(b.y), HX(dist));
            CASE(r = rs_seg2d_point_near_middle(&p, &s, dist), c = cpp_seg2d_point_near_middle(&p, &s, dist), cmp_i("ret", r, c));
            cur->extra[c & 1]++;
        }
        // 23 pf_layer_from_edges
        SETCUR(23);
        {
            vector3 pos = { rf(false, 55.0f), rf(false), rf(false, 55.0f) };
            if (!walls.empty() && rint_(0, 1)) {   // near the middle of a wall
                pf_wall &w = walls[rnd() % walls.size()];
                pos.x = (w.a->x + w.b->x) * 0.5f + rf(false, 3.0f);
                pos.z = (w.a->y + w.b->y) * 0.5f + rf(false, 3.0f);
            }
            int la = rint_(0, LAYERS_USED - 1), lb = rint_(0, LAYERS_USED - 1), r = 0, c = 0;
            in("%d %d pos=(%08x %08x)", la, lb, HX(pos.x), HX(pos.z));
            CASE(r = rs_pf_layer_from_edges(la, lb, &pos), c = cpp_pf_layer_from_edges(la, lb, &pos), cmp_i("ret", r, c));
            cur->extra[c == la ? 0 : 1]++;
        }
    }
    long total = 0;
    printf("%-30s %10s %8s\n", "function", "cases", "diffs");
    for (auto &f : st) {
        printf("%-30s %10ld %8ld\n", f.name, f.cases, f.diffs);
        total += f.diffs;
    }
    printf("seg2d_segment_intersect results: -1 %ld, 0 %ld, 1 %ld, 2 %ld, 3 %ld, 4 %ld\n", st[9].extra[0], st[9].extra[1],
           st[9].extra[2], st[9].extra[3], st[9].extra[4], st[9].extra[5]);
    printf("pf_grid_cells_along_segment counts: 0..6 %ld %ld %ld %ld %ld %ld %ld, 7+ %ld\n", st[19].extra[0], st[19].extra[1],
           st[19].extra[2], st[19].extra[3], st[19].extra[4], st[19].extra[5], st[19].extra[6], st[19].extra[7]);
    printf("seg2d_point_near_middle: 0 %ld, 1 %ld; pf_layer_from_edges: layer_a %ld, other %ld\n", st[22].extra[0],
           st[22].extra[1], st[23].extra[0], st[23].extra[1]);
    printf("NaN results with different bits, compared equal: %ld (", nan_equal);
    for (auto &f : st)
        if (f.nan) printf(" %s %ld", f.name, f.nan);
    printf(" )\n");
    printf("pf_trace_edge_crossings / pf_straight_walk_clear cases skipped as endless (both sides): %ld\n", endless);
    printf("total differences: %ld\n", total);
    return total ? 1 : 0;
}
