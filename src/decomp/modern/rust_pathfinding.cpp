// The Rust port's second module (docs/future/rust-port.md, 2026-12-12): the public names of the runtime part of the
// pathfinding unit (game/pathfinding.cpp) in the 64-bit build made with tools/link-build.mjs --rust or --rust-check.
// Empty without RUST_PATHFINDING. Not original code.
//
// --rust (RUST_PATHFINDING): each name forwards to the Rust export rs_<name> (src/rust/pathfinding, module search); the
// C++ bodies, renamed cpp_<name> in the unit, are linked but not called. The Rust's call counters are logged every 5 s
// and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_PATHFINDING_CHECK as well): each name runs both and returns the C++ result. Only the outermost
// entry compares: a depth counter sends every call made while a comparison runs (the C++ reference's own nested calls,
// and anything the C++ the Rust calls back into might call) straight to the C++ body, counted as a C++ call. One
// outermost call:
//   1. the state the function can write is saved (S0), by scope: always the unit's scalars (pf_search_id, the search
//      counters, pf_search_start_nodes) and the geometry unit's globals (seg2d_*, pf_cur_*, the grid cell results);
//      with the path functions the node pool ai_path_nodes, its free list and counters; with the sweeps the wall
//      stamps (pf_edges, avoid_spline_points); with the visibility and the search the visibility nodes of every graph
//      (in the level's heap blob) and the avoidance segment lists (their corner nodes);
//   2. the Rust runs, with copies of the out-parameters (initialised from the caller's); its return value, the copies,
//      a copy of the path it returns (positions, layers, steps, costs, flags) and the state are kept;
//   3. S0 is written back; the C++ runs on the caller's real arguments and its state stays (the game continues with
//      exactly the C++ state);
//   4. return values, out-parameters, the returned path's contents and the state are compared: floats by bits (two
//      NaNs equal), pointers exactly, except the pointers that may point at a function's locals (the search's start /
//      goal nodes in parent, next_open, pf_search_start_nodes; the sweep's stack wall): those must be equal or both
//      point outside the known arrays (a dangling pointer to a returned frame either way).
// A door is asked once per outermost call: the first answer of door_is_open (which depends on the time) is kept for the
// rest of that call, so both sides see the same doors. Differences go to experimental.log ("rust pathfinding: <name>
// differs: ..."; the first 10 per function, then every 1000th), with counters every 5 s and at exit.
//
// Calls out of the unit that run twice (once per side) and are not snapshotted: timer_get (writes the timer's last /
// base QPC values; the result is discarded), profile_label (empty), avoid_* (pure, or write only their out-parameter;
// read 2026-12-12), door_is_open (memoised as above), pf_debug_search_step (empty; pf_debug_mode 7 only) and, only with
// Precalc_vis_method (off by default), determine_point_visibility: it writes its own .bss (pathvis_*), which is not
// restored, and prints its timing to the console twice.
//
// [Debug] RustRecord=1 (check build only) records, for tools/pathfinding-replay.mjs: at each level load the navigation
// graph (the heap blob and the globals of PF_REC_GLOBALS), the avoidance tables whenever they changed, and every
// outermost call of ai_path_find, pf_check_direct_walk, pf_slide_move and pf_find_nearest_navigable_point (inputs, the
// doors asked and their answers, the C++ result), into rust_pathfinding.rec next to the exe.
#ifdef RUST_PATHFINDING

#include <string.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdlib.h>
#include <math.h>
#include "engine/ai/pathfinding_rust.h"
#include "engine/ai/pathfinding_visibility.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/console.h"
#ifdef FIXED_BUILD
#include "experimental/experimental.h"
#endif

enum {
    F_NEXT_SEARCH_ID, F_CLOSEST_POINT, F_DOOR_OPEN, F_SWEEP_TEST_WALL, F_WALL_NORMAL, F_SWEEP_RECORD_HIT,
    F_SWEEP_SEGMENT, F_SLIDE_MOVE, F_CHECK_DIRECT_WALK, F_NEAREST_NAVIGABLE, F_CELL_CROSSING, F_MARK_VISIBLE,
    F_ENDPOINT_VISIBILITY, F_PATH_SMOOTH, F_AVOIDANCE_NODES, F_GRAPH_SEARCH, F_PATH_FIND, F_ALLOC_NODE,
    F_NODE_CREATE_B, F_NODE_CREATE, F_FREE_NODE, F_POP_NODE, F_PATH_FREE, F_NODE_INDEX, F_COUNT
};
static_assert(F_COUNT + 2 == RS_PF_COUNTERS, "rust_pathfinding: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "pf_next_search_id", "seg2d_closest_point", "pf_door_index_is_open", "pf_sweep_test_wall", "pf_wall_normal",
    "pf_sweep_record_hit", "pf_sweep_segment", "pf_slide_move", "pf_check_direct_walk",
    "pf_find_nearest_navigable_point", "pf_find_cell_crossing", "pf_mark_nodes_visible_from_point",
    "pf_compute_endpoint_visibility", "ai_path_smooth", "pf_add_avoidance_nodes", "pf_graph_search", "ai_path_find",
    "ai_path_alloc_node", "ai_path_node_create_b", "ai_path_node_create", "ai_path_free_node", "ai_path_pop_node",
    "ai_path_free", "pf_node_index",
};

// ---- The door memo (check mode) and the shims ---------------------------------------------------------------------

#ifdef RUST_PATHFINDING_CHECK
static int pfr_depth;   // > 0 while an outermost comparison runs
struct door_memo_t { int door; float fraction; bool open; };
static door_memo_t door_memo[64];
static int door_memo_n;
static unsigned long long door_memo_overflow;
static bool door_memo_find(int door, float fraction, bool *open)
{
    for (int i = 0; i < door_memo_n; i++)
        if (door_memo[i].door == door && door_memo[i].fraction == fraction) {
            *open = door_memo[i].open;
            return true;
        }
    return false;
}
static void door_memo_add(int door, float fraction, bool open)
{
    if (door_memo_n < (int)(sizeof door_memo / sizeof door_memo[0])) {
        door_memo[door_memo_n].door = door;
        door_memo[door_memo_n].fraction = fraction;
        door_memo[door_memo_n].open = open;
        door_memo_n++;
    } else {
        door_memo_overflow++;
    }
}
#endif

extern "C" int rs_cb_num_doors() { return num_doors; }
extern "C" bool rs_cb_door_is_open(int door, float fraction)
{
#ifdef RUST_PATHFINDING_CHECK
    if (pfr_depth) {
        bool open;
        if (door_memo_find(door, fraction, &open))
            return open;
        open = door_is_open(&doors[door], fraction);
        door_memo_add(door, fraction, open);
        return open;
    }
#endif
    return door_is_open(&doors[door], fraction);
}
extern "C" avoid_spline *rs_cb_avoid_spline_get(int i) { return avoid_spline_get(i); }
extern "C" avoid_spline_point *rs_cb_avoid_spline_point_get(int i) { return avoid_spline_point_get(i); }
extern "C" avoid_poly *rs_cb_avoid_poly_get(avoid_seglist *sl) { return avoid_poly_get(sl); }
extern "C" bool rs_cb_rect2d_overlap(const rect2d *a, const rect2d *b) { return rect2d_overlap(*a, *b); }
extern "C" void rs_cb_avoid_prim_from_segment(avoid_prim *out, const vector2 *a, const vector2 *b) { avoid_prim_from_segment(out, a, b); }
extern "C" bool rs_cb_avoid_prim_overlap(const avoid_obstacle *a, const avoid_prim *b, float margin) { return avoid_prim_overlap(a, b, margin); }
extern "C" float rs_cb_avoid_poly_add_search_nodes(const avoid_prim *seg, const avoid_obstacle *ob) { return avoid_poly_add_search_nodes(seg, ob); }
extern "C" void rs_cb_determine_point_visibility(const vector2 *pt, int layer) { determine_point_visibility(pt, layer); }
extern "C" void rs_cb_pf_debug_search_step(float sx, float sy, float gx, float gy, pf_vis_node *to, pf_vis_node *from, int unused, float range)
{
    pf_debug_search_step(sx, sy, gx, gy, to, from, unused, range);
}
extern "C" int rs_cb_timer_get(int scale) { return timer_get(scale); }
extern "C" void rs_cb_path_pool_empty()
{
    sprintf(string_buffer, "Out of ai path nodes -- current max is %d.  Find DaveA or Allender", AI_PATH_MAX_NODES);
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

static unsigned long long cpp_calls[F_COUNT], fn_checks[F_COUNT], fn_diffs[F_COUNT];

#ifdef FIXED_BUILD
#include <windows.h>
// The counters since the start: totals, every function as "name rust calls/C++ calls/differences" (zeros too:
// coverage is the point), then the functions nobody called, by side, so they stand out.
#ifdef RUST_PATHFINDING_CHECK
static void rec_flush();   // the recorder (below): the soak ends the exe with taskkill, so flush every 5 s
#endif
static void rust_pathfinding_report(const char *when)
{
#ifdef RUST_PATHFINDING_CHECK
    const bool check = true;
#else
    const bool check = false;
#endif
    unsigned long long checks = 0, diffs = 0, rs = 0, cpp = 0;
    for (int f = 0; f < F_COUNT; f++) {
        checks += fn_checks[f];
        diffs += fn_diffs[f];
        rs += rs_pathfinding_counters[f];
        cpp += cpp_calls[f];
    }
    if (check)
        exp_log("rust pathfinding: %s: %llu differences in %llu compared calls; %llu Rust calls, %llu C++ calls; uninitialised "
                "reads (Rust side): sweep u %llu, goal node fields %llu; door memo overflow %llu", when, diffs, checks, rs, cpp,
                rs_pathfinding_counters[F_COUNT], rs_pathfinding_counters[F_COUNT + 1],
#ifdef RUST_PATHFINDING_CHECK
                door_memo_overflow
#else
                0ull
#endif
        );
    else
        exp_log("rust pathfinding: %s: %llu Rust calls; uninitialised reads: sweep u %llu, goal node fields %llu", when, rs,
                rs_pathfinding_counters[F_COUNT], rs_pathfinding_counters[F_COUNT + 1]);
    for (int f0 = 0; f0 < F_COUNT; f0 += 6) {
        char line[768];
        int n = 0;
        for (int f = f0; f < F_COUNT && f < f0 + 6; f++)
            n += check ? snprintf(line + n, sizeof line - n, " %s %llu/%llu/%llu", fn_names[f], rs_pathfinding_counters[f],
                                  cpp_calls[f], fn_diffs[f])
                       : snprintf(line + n, sizeof line - n, " %s %llu", fn_names[f], rs_pathfinding_counters[f]);
        exp_log("rust pathfinding: %s: per function (%s):%s", when, check ? "Rust calls/C++ calls/differences" : "Rust calls", line);
    }
    for (int side = 0; side < (check ? 2 : 1); side++) {
        char line[768];
        int n = 0, k = 0;
        for (int f = 0; f < F_COUNT; f++)
            if ((side ? cpp_calls[f] : rs_pathfinding_counters[f]) == 0) {
                n += snprintf(line + n, sizeof line - n, "%s%s", k ? ", " : " ", fn_names[f]);
                k++;
            }
        if (k)
            exp_log("rust pathfinding: %s: NOT CALLED (%s side, %d functions):%s", when, side ? "C++" : "Rust", k, line);
    }
}
static void rust_pathfinding_atexit() { rust_pathfinding_report("at exit"); }

void rust_pathfinding_frame()
{
    static DWORD last;
    static bool started;
    DWORD now = GetTickCount();
    if (!started) {
        started = true;
        last = now;
        atexit(rust_pathfinding_atexit);
#ifdef RUST_PATHFINDING_CHECK
        exp_log("rust pathfinding: check mode (--rust-check): every outermost call of the pathfinding unit's 24 ported functions runs the Rust and the C++, the C++ result is used");
#else
        exp_log("rust pathfinding: --rust: the pathfinding unit's 24 ported functions run in Rust");
#endif
        return;
    }
    if (now - last >= 5000) {
        last = now;
        rust_pathfinding_report("5 s");
#ifdef RUST_PATHFINDING_CHECK
        rec_flush();
#endif
    }
}
#endif // FIXED_BUILD

#ifndef RUST_PATHFINDING_CHECK

void rust_pathfinding_level_loaded() {}

int pf_next_search_id() { return rs_pf_next_search_id(); }
void seg2d_closest_point(vector2 *p, const seg2d *s, vector2 *out) { rs_seg2d_closest_point(p, s, out); }
bool pf_door_index_is_open(int door, float fraction) { return rs_pf_door_index_is_open(door, fraction); }
bool pf_sweep_test_wall(pf_sweep *s) { return rs_pf_sweep_test_wall(s); }
void pf_wall_normal(pf_edge *wall, vector2 *out) { rs_pf_wall_normal(wall, out); }
void pf_sweep_record_hit(pf_sweep *s, float *t, pf_edge *wall, vector2 *pt, int *kind, vector2 **corner) { rs_pf_sweep_record_hit(s, t, wall, pt, kind, corner); }
bool pf_sweep_segment(pf_sweep *s) { return rs_pf_sweep_segment(s); }
bool pf_slide_move(const vector3 *from, const vector3 *to, vector3 *out, int size, int layer) { return rs_pf_slide_move(from, to, out, size, layer); }
bool pf_check_direct_walk(const vector3 *from, const vector3 *to, int layer, int size, const float *max_len) { return rs_pf_check_direct_walk(from, to, layer, size, max_len); }
bool pf_find_nearest_navigable_point(vector3 *pos, int size, int layer) { return rs_pf_find_nearest_navigable_point(pos, size, layer); }
bool pf_find_cell_crossing(vector2 *out, vector2 *from, vector2 *to) { return rs_pf_find_cell_crossing(out, from, to); }
int pf_mark_nodes_visible_from_point(const vector2 *pt, int layer, int walk_flags) { return rs_pf_mark_nodes_visible_from_point(pt, layer, walk_flags); }
void pf_compute_endpoint_visibility(const vector2 *start, int start_layer, const vector2 *end, int end_layer) { rs_pf_compute_endpoint_visibility(start, start_layer, end, end_layer); }
ai_path *ai_path_smooth(ai_path *path, const vector3 *start, int start_layer) { return rs_ai_path_smooth(path, start, start_layer); }
bool pf_add_avoidance_nodes(pf_search_seg *s) { return rs_pf_add_avoidance_nodes(s); }
ai_path *pf_graph_search(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias) { return rs_pf_graph_search(from, from_layer, to, to_layer, size, cost_bias); }
ai_path *ai_path_find(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias) { return rs_ai_path_find(from, from_layer, to, to_layer, size, cost_bias); }
ai_path *ai_path_alloc_node() { return rs_ai_path_alloc_node(); }
ai_path *ai_path_node_create_b(vector3 pos, int layer, ai_path *next) { return rs_ai_path_node_create_b(&pos, layer, next); }
ai_path *ai_path_node_create(vector2 pos, int layer, ai_path *next) { return rs_ai_path_node_create(&pos, layer, next); }
void ai_path_free_node(ai_path *node) { rs_ai_path_free_node(node); }
ai_path *ai_path_pop_node(ai_path *node) { return rs_ai_path_pop_node(node); }
void ai_path_free(ai_path *path) { rs_ai_path_free(path); }
int pf_node_index(const vector2 *node) { return rs_pf_node_index(node); }

#else // RUST_PATHFINDING_CHECK

// ---- The snapshot ----------------------------------------------------------------------------------------------------

static unsigned long fn_logged[F_COUNT];
enum { SC_POOL = 1, SC_STAMPS = 2, SC_NODES = 4 };
static const int fn_scope[F_COUNT] = {
    0, 0, 0, SC_STAMPS, 0, 0,
    SC_STAMPS, SC_STAMPS, SC_STAMPS, 0, 0, SC_NODES,
    SC_NODES, SC_POOL, 0, SC_POOL | SC_NODES, SC_POOL | SC_NODES, SC_POOL,
    SC_POOL, SC_POOL, SC_POOL, SC_POOL, SC_POOL, 0,
};
enum { K_RAW, K_NODES, K_SEGLISTS, K_POOL, K_PTRS };
struct rng_t { const char *name; void *p; size_t n; int kind; size_t off; };
static rng_t rngs[96];
static int nrng;
static size_t rng_total;
static char *buf_s0, *buf_rs;
static size_t buf_cap;

static void rng_add(const char *name, void *p, size_t n, int kind)
{
    if (!p || !n || nrng >= (int)(sizeof rngs / sizeof rngs[0]))
        return;
    rngs[nrng].name = name; rngs[nrng].p = p; rngs[nrng].n = n; rngs[nrng].kind = kind; rngs[nrng].off = rng_total;
    rng_total += n;
    nrng++;
}
#define RNG_VAR(v) rng_add(#v, (void *)&(v), sizeof(v), K_RAW)
static void rng_build(int scope)
{
    nrng = 0;
    rng_total = 0;
    RNG_VAR(pf_search_id);
    RNG_VAR(pf_search_insertions);
    RNG_VAR(pf_search_iterations);
    RNG_VAR(pf_search_start_count);
    rng_add("pf_search_start_nodes", pf_search_start_nodes, sizeof pf_search_start_nodes, K_PTRS);
    RNG_VAR(seg2d_denom);
    RNG_VAR(seg2d_cross);
    RNG_VAR(seg2d_param);
    RNG_VAR(pf_cur_layer);
    RNG_VAR(pf_cur_size);
    RNG_VAR(pf_cur_graph);
    RNG_VAR(pf_grid_cell_count);
    RNG_VAR(pf_grid_cell_results);
    if (scope & SC_POOL) {
        rng_add("ai_path_nodes", ai_path_nodes, sizeof ai_path_nodes, K_POOL);
        RNG_VAR(ai_path_free_list);
        RNG_VAR(ai_path_used);
        RNG_VAR(ai_path_peak_used);
    }
    if (scope & SC_STAMPS) {
        if (pf_edges && pf_edge_count > 0)
            rng_add("pf_edges", pf_edges, (size_t)pf_edge_count * sizeof(pf_edge), K_RAW);
        RNG_VAR(avoid_spline_points);
    }
    if (scope & SC_NODES) {
        for (int s = 0; s < PF_NUM_SIZES; s++)
            for (int l = 0; l < PF_MAX_LAYERS; l++)
                if (pf_graphs[s][l].count > 0 && pf_graphs[s][l].points)
                    rng_add("graph nodes", pf_graphs[s][l].points, (size_t)pf_graphs[s][l].count * sizeof(pf_vis_node), K_NODES);
        rng_add("avoid_seglists", avoid_seglists, sizeof avoid_seglists, K_SEGLISTS);
    }
    if (rng_total > buf_cap) {
        buf_cap = rng_total + rng_total / 2;
        buf_s0 = (char *)realloc(buf_s0, buf_cap);
        buf_rs = (char *)realloc(buf_rs, buf_cap);
        if (!buf_s0 || !buf_rs)
            abort();
    }
}
static void rng_save(char *buf) { for (int i = 0; i < nrng; i++) memcpy(buf + rngs[i].off, rngs[i].p, rngs[i].n); }
static void rng_load(const char *buf) { for (int i = 0; i < nrng; i++) memcpy(rngs[i].p, buf + rngs[i].off, rngs[i].n); }

// A pointer into the arrays the check knows (graph nodes, corner nodes, the pool, walls, obstacles, spline points),
// or NULL: compared exactly. Anything else (a function's local, dangling after it returned) counts as "foreign".
static bool in_range(const void *p, const void *base, size_t n) { return (const char *)p >= (const char *)base && (const char *)p < (const char *)base + n; }
static const void *pclass(const void *p)
{
    if (!p)
        return p;
    for (int s = 0; s < PF_NUM_SIZES; s++)
        for (int l = 0; l < PF_MAX_LAYERS; l++) {
            const pf_graph *g = &pf_graphs[s][l];
            if (g->count > 0 && g->points && in_range(p, g->points, (size_t)g->count * sizeof(pf_vis_node)))
                return p;
            if (g->count_b > 0 && g->points_b && in_range(p, g->points_b, (size_t)g->count_b * sizeof(pf_vis_node)))
                return p;
        }
    if (in_range(p, avoid_seglists, sizeof avoid_seglists) || in_range(p, ai_path_nodes, sizeof ai_path_nodes)
        || in_range(p, avoid_obstacles, sizeof avoid_obstacles) || in_range(p, avoid_spline_points, sizeof avoid_spline_points)
        || (pf_edges && in_range(p, pf_edges, (size_t)pf_edge_count * sizeof(pf_edge)))
        || (pf_nodes && in_range(p, pf_nodes, (size_t)pf_node_count * sizeof(vector2))))
        return p;
    return (const void *)1;
}

static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static bool f_same(float a, float b) { return fbits(a) == fbits(b) || (a != a && b != b); }

struct pfr_check {
    int f;
    char why[512];
    int n;
};
static void ck_note(pfr_check *c, const char *fmt, ...)
{
    va_list ap;
    if (c->n >= (int)sizeof c->why - 1)
        return;
    va_start(ap, fmt);
    int k = vsnprintf(c->why + c->n, sizeof c->why - c->n, fmt, ap);
    va_end(ap);
    if (k > 0)
        c->n += k;
    if (c->n > (int)sizeof c->why - 1)
        c->n = (int)sizeof c->why - 1;
}
static void ck_f(pfr_check *c, const char *what, float r, float k)
{
    if (!f_same(r, k))
        ck_note(c, " %s rs %08x cpp %08x;", what, fbits(r), fbits(k));
}
static void ck_i(pfr_check *c, const char *what, long long r, long long k)
{
    if (r != k)
        ck_note(c, " %s rs %lld cpp %lld;", what, r, k);
}
static void ck_p(pfr_check *c, const char *what, const void *r, const void *k)
{
    if (r != k)
        ck_note(c, " %s rs %p cpp %p;", what, r, k);
}
static void ck_pc(pfr_check *c, const char *what, const void *r, const void *k)
{
    if (pclass(r) != pclass(k))
        ck_note(c, " %s rs %p cpp %p;", what, r, k);
}
static void ck_v2(pfr_check *c, const char *what, const vector2 &r, const vector2 &k)
{
    if (!f_same(r.x, k.x) || !f_same(r.y, k.y))
        ck_note(c, " %s rs (%08x %08x) cpp (%08x %08x);", what, fbits(r.x), fbits(r.y), fbits(k.x), fbits(k.y));
}
static void ck_v3(pfr_check *c, const char *what, const vector3 &r, const vector3 &k)
{
    if (!f_same(r.x, k.x) || !f_same(r.y, k.y) || !f_same(r.z, k.z))
        ck_note(c, " %s rs (%08x %08x %08x) cpp (%08x %08x %08x);", what, fbits(r.x), fbits(r.y), fbits(r.z), fbits(k.x),
                fbits(k.y), fbits(k.z));
}
static void ck_node(pfr_check *c, const char *what, int i, const pf_vis_node *r, const pf_vis_node *k)
{
    char w[64];
    if (memcmp(r, k, 8) || memcmp((const char *)r + 10, (const char *)k + 10, 30)) {
        ck_note(c, " %s[%d] static fields;", what, i);
        return;
    }
    snprintf(w, sizeof w, "%s[%d].flags", what, i); ck_i(c, w, r->flags, k->flags);
    snprintf(w, sizeof w, "%s[%d].g", what, i); ck_f(c, w, r->g, k->g);
    snprintf(w, sizeof w, "%s[%d].f", what, i); ck_f(c, w, r->f, k->f);
    snprintf(w, sizeof w, "%s[%d].parent", what, i); ck_pc(c, w, r->parent, k->parent);
    snprintf(w, sizeof w, "%s[%d].next_open", what, i); ck_pc(c, w, r->next_open, k->next_open);
}
// After the C++ ran: the state against the Rust's (buf_rs).
static void ck_state(pfr_check *c)
{
    for (int i = 0; i < nrng; i++) {
        const rng_t &g = rngs[i];
        const char *rs = buf_rs + g.off;
        const char *cp = (const char *)g.p;
        if (!memcmp(rs, cp, g.n))
            continue;
        switch (g.kind) {
        case K_NODES:
            for (size_t k = 0; k < g.n / sizeof(pf_vis_node); k++)
                if (memcmp(rs + k * sizeof(pf_vis_node), cp + k * sizeof(pf_vis_node), sizeof(pf_vis_node)))
                    ck_node(c, "node", (int)k, (const pf_vis_node *)rs + k, (const pf_vis_node *)cp + k);
            break;
        case K_SEGLISTS:
            for (int j = 0; j < AVOID_NUM_SEGLISTS; j++) {
                const avoid_seglist *a = (const avoid_seglist *)rs + j, *b = (const avoid_seglist *)cp + j;
                if (!memcmp(a, b, sizeof *a))
                    continue;
                for (int k = 0; k < AVOID_SEGLIST_MAX; k++) {
                    const avoid_corner *ca = &a->corners[k], *cb = &b->corners[k];
                    if (memcmp(ca, cb, offsetof(avoid_corner, node)) || ca->offset_state != cb->offset_state)
                        ck_note(c, " avoid_seglists[%d].corners[%d] fields;", j, k);
                    else if (memcmp(&ca->node, &cb->node, sizeof ca->node))
                        ck_node(c, "corner node", j * 100 + k, &ca->node, &cb->node);
                }
                if (memcmp(a, b, offsetof(avoid_seglist, corners)) || memcmp(&a->bounds, &b->bounds, sizeof a->bounds))
                    ck_note(c, " avoid_seglists[%d] fields;", j);
            }
            break;
        case K_POOL:
            for (int k = 0; k < AI_PATH_MAX_NODES; k++) {
                const ai_path *a = (const ai_path *)rs + k, *b = (const ai_path *)cp + k;
                if (memcmp(a, b, sizeof *a)) {
                    char w[48];
                    snprintf(w, sizeof w, "ai_path_nodes[%d].pos", k); ck_v3(c, w, a->pos, b->pos);
                    snprintf(w, sizeof w, "ai_path_nodes[%d].layer", k); ck_i(c, w, a->layer, b->layer);
                    snprintf(w, sizeof w, "ai_path_nodes[%d].dir", k); ck_v3(c, w, a->dir, b->dir);
                    snprintf(w, sizeof w, "ai_path_nodes[%d].cost", k); ck_f(c, w, a->cost, b->cost);
                    snprintf(w, sizeof w, "ai_path_nodes[%d].flags", k); ck_i(c, w, a->flags, b->flags);
                    snprintf(w, sizeof w, "ai_path_nodes[%d].next", k); ck_p(c, w, a->next, b->next);
                }
            }
            break;
        case K_PTRS:
            for (size_t k = 0; k < g.n / sizeof(void *); k++) {
                char w[48];
                snprintf(w, sizeof w, "%s[%d]", g.name, (int)k);
                ck_pc(c, w, ((void *const *)rs)[k], ((void *const *)cp)[k]);
            }
            break;
        default: {
            size_t o = 0;
            while (o < g.n && rs[o] == cp[o])
                o++;
            o &= ~(size_t)3;
            unsigned a = 0, b = 0;
            memcpy(&a, rs + o, g.n - o >= 4 ? 4 : g.n - o);
            memcpy(&b, cp + o, g.n - o >= 4 ? 4 : g.n - o);
            ck_note(c, " %s +%u rs %08x cpp %08x;", g.name, (unsigned)o, a, b);
        }
        }
    }
}

// A copy of a returned path (the pool is written back before the C++ runs).
struct path_copy_t { int n; ai_path nodes[AI_PATH_MAX_NODES]; };
static path_copy_t path_rs;
static void path_copy(path_copy_t *pc, const ai_path *p)
{
    pc->n = 0;
    for (; p && pc->n < AI_PATH_MAX_NODES; p = p->next)
        pc->nodes[pc->n++] = *p;
}
static void ck_path(pfr_check *c, const path_copy_t *r, const ai_path *k)
{
    int i = 0;
    for (; k && i < AI_PATH_MAX_NODES; k = k->next, i++) {
        if (i >= r->n) {
            ck_note(c, " path: Rust has %d nodes, C++ more;", r->n);
            return;
        }
        const ai_path *a = &r->nodes[i];
        char w[32];
        snprintf(w, sizeof w, "path[%d].pos", i); ck_v3(c, w, a->pos, k->pos);
        snprintf(w, sizeof w, "path[%d].layer", i); ck_i(c, w, a->layer, k->layer);
        snprintf(w, sizeof w, "path[%d].dir", i); ck_v3(c, w, a->dir, k->dir);
        snprintf(w, sizeof w, "path[%d].cost", i); ck_f(c, w, a->cost, k->cost);
        snprintf(w, sizeof w, "path[%d].flags", i); ck_i(c, w, a->flags, k->flags);
    }
    if (i < r->n)
        ck_note(c, " path: Rust has %d nodes, C++ %d;", r->n, i);
}

static void ck_begin(pfr_check *c, int f)
{
    c->f = f; c->n = 0; c->why[0] = 0;
    pfr_depth++;
    door_memo_n = 0;
    fn_checks[f]++;
    rng_build(fn_scope[f]);
    rng_save(buf_s0);
}
static void ck_mid(pfr_check *c)
{
    (void)c;
    rng_save(buf_rs);
    rng_load(buf_s0);
    cpp_calls[c->f]++;
}
// After the C++ ran: compares the state; true when the difference is to be logged (then call ck_log).
static bool ck_end(pfr_check *c)
{
    ck_state(c);
    pfr_depth--;
    if (!c->n)
        return false;
    fn_diffs[c->f]++;
    return fn_logged[c->f] < 10 || fn_diffs[c->f] % 1000 == 0;
}
static void ck_log(pfr_check *c, const char *fmt, ...)
{
    char in[400];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(in, sizeof in, fmt, ap);
    va_end(ap);
    fn_logged[c->f]++;
    exp_log("rust pathfinding: %s differs (#%llu of %llu compared calls):%s inputs %s", fn_names[c->f], fn_diffs[c->f],
            fn_checks[c->f], c->why, in);
}
unsigned long long rust_pathfinding_differences()
{
    unsigned long long d = 0;
    for (int f = 0; f < F_COUNT; f++)
        d += fn_diffs[f];
    return d;
}

#define HX(f) fbits(f)
#define NESTED(F, expr) do { if (pfr_depth) { cpp_calls[F]++; return expr; } } while (0)
#define NESTED_VOID(F, stmt) do { if (pfr_depth) { cpp_calls[F]++; stmt; return; } } while (0)

// ---- The recorder ([Debug] RustRecord=1) -----------------------------------------------------------------------------

static FILE *rec_file;
static void rec_flush()
{
    if (rec_file)
        fflush(rec_file);
}
static int rec_state;   // 0 not read yet, 1 on, -1 off
static char *rec_avoid_last;
static size_t rec_avoid_size;
static unsigned long long rec_calls, rec_avoid_records;

static bool rec_on()
{
    if (!rec_state) {
        rec_state = exp_ini_int("Debug", "RustRecord", 0) ? 1 : -1;
        if (rec_state > 0) {
            char path[MAX_PATH];
            DWORD n = GetModuleFileNameA(NULL, path, sizeof path);
            while (n && path[n - 1] != '\\' && path[n - 1] != '/')
                n--;
            snprintf(path + n, sizeof path - n, "rust_pathfinding.rec");
            rec_file = fopen(path, "wb");
            if (!rec_file) {
                exp_log("rust pathfinding: RustRecord: cannot write %s", path);
                rec_state = -1;
            } else {
                fwrite("PFREC001", 1, 8, rec_file);
                exp_log("rust pathfinding: RustRecord: recording into %s", path);
            }
        }
    }
    return rec_state > 0;
}
static void rec_chunk(const char tag[4], const void *a, size_t na, const void *b = NULL, size_t nb = 0)
{
    unsigned len = (unsigned)(na + nb);
    fwrite(tag, 1, 4, rec_file);
    fwrite(&len, 4, 1, rec_file);
    fwrite(a, 1, na, rec_file);
    if (nb)
        fwrite(b, 1, nb, rec_file);
}
static void rec_region(const char *name, const void *p, size_t n)
{
    rec_region_hdr h;
    memset(&h, 0, sizeof h);
    snprintf(h.name, sizeof h.name, "%s", name);
    h.addr = (unsigned long long)(size_t)p;
    h.size = n;
    rec_chunk("REGN", &h, sizeof h, p, n);
}

// The heap blob of the graph: the pools and arrays pathfinding_load_graph carved from level_mempool, pf_mem_size bytes
// from the lowest of them. False (nothing recorded) when one lies outside.
static bool rec_blob(const char **lo_out, size_t *n_out)
{
    const void *ptrs[] = { pf_word_pool, pf_cell_pool, pf_vis_node_pool, pf_link_pool, pf_bsp_pool, pf_grid_row_pool,
                           pf_grid_cell_pool, pf_edge_ref_pool, pf_nodes, pf_edges, pf_walls, pf_dword_pool };
    const char *lo = NULL;
    for (const void *p : ptrs)
        if (p && (!lo || (const char *)p < lo))
            lo = (const char *)p;
    if (!lo || pf_mem_size <= 0)
        return false;
    for (const void *p : ptrs)
        if (p && (const char *)p >= lo + pf_mem_size) {
            exp_log("rust pathfinding: RustRecord: the graph is not one block (pf_mem_size %d); level not recorded", pf_mem_size);
            return false;
        }
    *lo_out = lo;
    *n_out = (size_t)pf_mem_size;
    return true;
}

void rust_pathfinding_level_loaded()
{
    if (!rec_on())
        return;
    const char *lo;
    size_t n;
    if (!rec_blob(&lo, &n)) {
        rec_chunk("NOGR", "", 0);
        return;
    }
    rec_chunk("WRLD", "", 0);
    rec_region("blob", lo, n);
#define REC_G(v) rec_region(#v, &(v), sizeof(v));
    PF_REC_GLOBALS(REC_G)
    rec_chunk("WEND", "", 0);
    free(rec_avoid_last);
    rec_avoid_last = NULL;
    rec_avoid_size = 0;
    fflush(rec_file);
}

// The avoidance tables, recorded again when they changed (ignoring the A* fields of the corner nodes and the spline
// walls' stamps, which every call rewrites before it reads them).
static void rec_avoid_if_changed()
{
    size_t n = 0;
#define REC_SZ(v) n += sizeof(v);
    PF_REC_AVOID_GLOBALS(REC_SZ)
    char *cur = (char *)malloc(n);
    if (!cur)
        return;
    size_t o = 0;
#define REC_CP(v) memcpy(cur + o, &(v), sizeof(v)); o += sizeof(v);
    PF_REC_AVOID_GLOBALS(REC_CP)
    // normalise the per-call fields in the comparison copy
    o = 0;
#define REC_NORM(v) \
    if ((void *)&(v) == (void *)avoid_seglists) { \
        avoid_seglist *sl = (avoid_seglist *)(cur + o); \
        for (int j = 0; j < AVOID_NUM_SEGLISTS; j++) \
            for (int k = 0; k < AVOID_SEGLIST_MAX; k++) { \
                pf_vis_node *nd = &sl[j].corners[k].node; \
                nd->flags &= 0xfe80; nd->parent = NULL; nd->next_open = NULL; nd->g = 0; nd->f = 0; \
            } \
    } \
    if ((void *)&(v) == (void *)avoid_spline_points) { \
        avoid_spline_point *sp = (avoid_spline_point *)(cur + o); \
        for (int j = 0; j < AVOID_NUM_SPLINE_POINTS; j++) sp[j].wall.search_id = 0; \
    } \
    o += sizeof(v);
    PF_REC_AVOID_GLOBALS(REC_NORM)
    if (rec_avoid_last && rec_avoid_size == n && !memcmp(rec_avoid_last, cur, n)) {
        free(cur);
        return;
    }
    free(rec_avoid_last);
    rec_avoid_last = cur;
    rec_avoid_size = n;
    rec_chunk("AVOD", "", 0);
#define REC_A(v) rec_region(#v, &(v), sizeof(v));
    PF_REC_AVOID_GLOBALS(REC_A)
    rec_chunk("AEND", "", 0);
    rec_avoid_records++;
}

static rec_call_t rec_pre;    // filled before the call (the state at entry)
static void rec_begin(int fn, const vector3 *a, const vector3 *b, int i0, int i1, int i2, float f0)
{
    memset((void *)&rec_pre, 0, sizeof rec_pre);
    rec_pre.fn = fn;
    rec_pre.precalc = Precalc_vis_method ? 1 : 0;
    rec_pre.search_id = pf_search_id;
    rec_pre.door_count = num_doors;
    rec_pre.cur_size = pf_cur_size;
    rec_pre.cur_layer = pf_cur_layer;
    rec_pre.cur_graph = (unsigned long long)(size_t)pf_cur_graph;
    rec_pre.denom = seg2d_denom; rec_pre.cross = seg2d_cross; rec_pre.param = seg2d_param;
    if (a) rec_pre.a = *a;
    if (b) rec_pre.b = *b;
    rec_pre.i0 = i0; rec_pre.i1 = i1; rec_pre.i2 = i2;
    rec_pre.f0 = f0;
    for (const ai_path *p = ai_path_free_list; p && rec_pre.pool_free < AI_PATH_MAX_NODES; p = p->next)
        rec_pre.pool_free++;
}
static void rec_end(int ret, const vector3 *out, const ai_path *path)
{
    rec_avoid_if_changed();
    rec_call_t r = rec_pre;
    r.ret = ret;
    if (out) r.out = *out;
    rec_path_t pts[64];
    for (; path && r.path_n < 64; path = path->next, r.path_n++) {
        pts[r.path_n].pos = path->pos;
        pts[r.path_n].layer = path->layer;
        pts[r.path_n].flags = path->flags;
    }
    rec_door_t ds[64];
    for (int i = 0; i < door_memo_n && i < 64; i++) {
        ds[i].door = door_memo[i].door;
        ds[i].fraction = door_memo[i].fraction;
        ds[i].open = door_memo[i].open;
        r.ndoors++;
    }
    char buf[sizeof r + sizeof pts + sizeof ds];
    size_t n = 0;
    memcpy(buf, &r, sizeof r); n += sizeof r;
    memcpy(buf + n, pts, r.path_n * sizeof pts[0]); n += r.path_n * sizeof pts[0];
    memcpy(buf + n, ds, r.ndoors * sizeof ds[0]); n += r.ndoors * sizeof ds[0];
    rec_chunk("CALL", buf, n);
    if (++rec_calls % 256 == 0)
        fflush(rec_file);
}
void rust_pathfinding_record_stop()
{
    if (rec_file) {
        fclose(rec_file);
        exp_log("rust pathfinding: RustRecord: stopped after %llu calls, %llu avoidance records", rec_calls, rec_avoid_records);
    }
    rec_file = NULL;
    rec_state = -1;
}
static bool rec_now() { return rec_state > 0 || (rec_state == 0 && rec_on()); }

// ---- The 24 public names ---------------------------------------------------------------------------------------------

int pf_next_search_id()
{
    NESTED(F_NEXT_SEARCH_ID, cpp_pf_next_search_id());
    pfr_check c;
    ck_begin(&c, F_NEXT_SEARCH_ID);
    int r = rs_pf_next_search_id();
    ck_mid(&c);
    int k = cpp_pf_next_search_id();
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pf_search_id %d", k - 1);
    return k;
}

void seg2d_closest_point(vector2 *p, const seg2d *s, vector2 *out)
{
    NESTED_VOID(F_CLOSEST_POINT, cpp_seg2d_closest_point(p, s, out));
    pfr_check c;
    vector2 rp = *p, ro = *out;
    ck_begin(&c, F_CLOSEST_POINT);
    rs_seg2d_closest_point(&rp, s, &ro);
    ck_mid(&c);
    cpp_seg2d_closest_point(p, s, out);
    ck_v2(&c, "out", ro, *out);
    if (ck_end(&c))
        ck_log(&c, "p (%08x %08x) a (%08x %08x) b (%08x %08x)", HX(p->x), HX(p->y), HX(s->a->x), HX(s->a->y), HX(s->b->x), HX(s->b->y));
}

bool pf_door_index_is_open(int door, float fraction)
{
    if (pfr_depth) {
        // the memo: the first answer for this door in this outermost call (door_is_open depends on the time)
        cpp_calls[F_DOOR_OPEN]++;
        bool open;
        if (door >= 0 && door < num_doors) {
            if (door_memo_find(door, fraction, &open))
                return open;
            open = cpp_pf_door_index_is_open(door, fraction);
            door_memo_add(door, fraction, open);
            return open;
        }
        return cpp_pf_door_index_is_open(door, fraction);
    }
    pfr_check c;
    ck_begin(&c, F_DOOR_OPEN);
    bool r = rs_pf_door_index_is_open(door, fraction);
    ck_mid(&c);
    bool k;
    if (door >= 0 && door < num_doors && door_memo_find(door, fraction, &k))
        ;
    else
        k = cpp_pf_door_index_is_open(door, fraction);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "door %d fraction %08x", door, HX(fraction));
    return k;
}

static void ck_sweep(pfr_check *c, const pf_sweep &r, const pf_sweep &k)
{
    ck_v2(c, "from", r.from, k.from);
    ck_v2(c, "to", r.to, k.to);
    ck_v2(c, "hit", r.hit, k.hit);
    ck_i(c, "size", r.size, k.size);
    ck_i(c, "layer", r.layer, k.layer);
    ck_i(c, "search_id", r.search_id, k.search_id);
    ck_pc(c, "wall", r.wall, k.wall);
    ck_p(c, "hit_wall.a", r.hit_wall.a, k.hit_wall.a);
    ck_p(c, "hit_wall.b", r.hit_wall.b, k.hit_wall.b);
    ck_i(c, "hit_wall.flags", r.hit_wall.flags, k.hit_wall.flags);
    if (k.hit_wall.flags) // an obstacle's outline wall (flags 0) has no door / spare byte in the C++ (stack garbage)
        ck_i(c, "hit_wall.door", r.hit_wall.door | r.hit_wall._pad0b << 8, k.hit_wall.door | k.hit_wall._pad0b << 8);
    ck_i(c, "hit_wall.search_id", r.hit_wall.search_id, k.hit_wall.search_id);
    ck_f(c, "t", r.t, k.t);
    ck_i(c, "hit_kind", r.hit_kind, k.hit_kind);
    ck_p(c, "hit_corner", r.hit_corner, k.hit_corner);
    ck_p(c, "last_corner", r.last_corner, k.last_corner);
}
#define SWEEP_IN(s) "from (%08x %08x) to (%08x %08x) size %d layer %d id %d", HX((s)->from.x), HX((s)->from.y), \
    HX((s)->to.x), HX((s)->to.y), (s)->size, (s)->layer, (s)->search_id

bool pf_sweep_test_wall(pf_sweep *s)
{
    NESTED(F_SWEEP_TEST_WALL, cpp_pf_sweep_test_wall(s));
    pfr_check c;
    pf_sweep rs = *s, in = *s;
    ck_begin(&c, F_SWEEP_TEST_WALL);
    bool r = rs_pf_sweep_test_wall(&rs);
    ck_mid(&c);
    bool k = cpp_pf_sweep_test_wall(s);
    ck_i(&c, "ret", r, k);
    ck_sweep(&c, rs, *s);
    if (ck_end(&c))
        ck_log(&c, SWEEP_IN(&in));
    return k;
}

void pf_wall_normal(pf_edge *wall, vector2 *out)
{
    NESTED_VOID(F_WALL_NORMAL, cpp_pf_wall_normal(wall, out));
    pfr_check c;
    vector2 ro = *out;
    ck_begin(&c, F_WALL_NORMAL);
    rs_pf_wall_normal(wall, &ro);
    ck_mid(&c);
    cpp_pf_wall_normal(wall, out);
    ck_v2(&c, "out", ro, *out);
    if (ck_end(&c))
        ck_log(&c, "a (%08x %08x) b (%08x %08x) flags %d", HX(wall->a->x), HX(wall->a->y), HX(wall->b->x), HX(wall->b->y), wall->flags);
}

void pf_sweep_record_hit(pf_sweep *s, float *t, pf_edge *wall, vector2 *pt, int *kind, vector2 **corner)
{
    NESTED_VOID(F_SWEEP_RECORD_HIT, cpp_pf_sweep_record_hit(s, t, wall, pt, kind, corner));
    pfr_check c;
    float rt = *t;
    pf_edge rw = *wall;
    vector2 rp = *pt;
    int rk = *kind;
    vector2 *rc = *corner;
    ck_begin(&c, F_SWEEP_RECORD_HIT);
    rs_pf_sweep_record_hit(s, &rt, &rw, &rp, &rk, &rc);
    ck_mid(&c);
    cpp_pf_sweep_record_hit(s, t, wall, pt, kind, corner);
    ck_f(&c, "t", rt, *t);
    if (memcmp(&rw, wall, sizeof rw))
        ck_note(&c, " wall;");
    ck_v2(&c, "pt", rp, *pt);
    ck_i(&c, "kind", rk, *kind);
    ck_p(&c, "corner", rc, *corner);
    if (ck_end(&c))
        ck_log(&c, SWEEP_IN(s));
}

bool pf_sweep_segment(pf_sweep *s)
{
    NESTED(F_SWEEP_SEGMENT, cpp_pf_sweep_segment(s));
    pfr_check c;
    pf_sweep rs = *s, in = *s;
    ck_begin(&c, F_SWEEP_SEGMENT);
    bool r = rs_pf_sweep_segment(&rs);
    ck_mid(&c);
    bool k = cpp_pf_sweep_segment(s);
    ck_i(&c, "ret", r, k);
    ck_sweep(&c, rs, *s);
    if (ck_end(&c))
        ck_log(&c, SWEEP_IN(&in));
    return k;
}

bool pf_slide_move(const vector3 *from, const vector3 *to, vector3 *out, int size, int layer)
{
    NESTED(F_SLIDE_MOVE, cpp_pf_slide_move(from, to, out, size, layer));
    pfr_check c;
    vector3 rf = *from, rt = *to, ro = *out;
    bool rec = rec_now();
    if (rec)
        rec_begin(REC_SLIDE, from, to, size, layer, 0, 0.0f);
    ck_begin(&c, F_SLIDE_MOVE);
    bool r = rs_pf_slide_move(&rf, &rt, &ro, size, layer);
    ck_mid(&c);
    bool k = cpp_pf_slide_move(from, to, out, size, layer);
    ck_i(&c, "ret", r, k);
    if (k || r)
        ck_v3(&c, "out", ro, *out);
    if (ck_end(&c))
        ck_log(&c, "from (%08x %08x %08x) to (%08x %08x %08x) size %d layer %d", HX(rf.x), HX(rf.y), HX(rf.z), HX(rt.x),
               HX(rt.y), HX(rt.z), size, layer);
    if (rec)
        rec_end(k, out, NULL);
    return k;
}

bool pf_check_direct_walk(const vector3 *from, const vector3 *to, int layer, int size, const float *max_len)
{
    NESTED(F_CHECK_DIRECT_WALK, cpp_pf_check_direct_walk(from, to, layer, size, max_len));
    pfr_check c;
    vector3 rf = *from, rt = *to;
    float rl = *max_len;
    bool rec = rec_now();
    if (rec)
        rec_begin(REC_DIRECT_WALK, from, to, layer, size, 0, *max_len);
    ck_begin(&c, F_CHECK_DIRECT_WALK);
    bool r = rs_pf_check_direct_walk(&rf, &rt, layer, size, &rl);
    ck_mid(&c);
    bool k = cpp_pf_check_direct_walk(from, to, layer, size, max_len);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "from (%08x %08x %08x) to (%08x %08x %08x) layer %d size %d max_len %08x", HX(rf.x), HX(rf.y), HX(rf.z),
               HX(rt.x), HX(rt.y), HX(rt.z), layer, size, HX(rl));
    if (rec)
        rec_end(k, NULL, NULL);
    return k;
}

bool pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    NESTED(F_NEAREST_NAVIGABLE, cpp_pf_find_nearest_navigable_point(pos, size, layer));
    pfr_check c;
    vector3 rp = *pos, in = *pos;
    bool rec = rec_now();
    if (rec)
        rec_begin(REC_NEAREST, pos, NULL, size, layer, 0, 0.0f);
    ck_begin(&c, F_NEAREST_NAVIGABLE);
    bool r = rs_pf_find_nearest_navigable_point(&rp, size, layer);
    ck_mid(&c);
    bool k = cpp_pf_find_nearest_navigable_point(pos, size, layer);
    ck_i(&c, "ret", r, k);
    ck_v3(&c, "pos", rp, *pos);
    if (ck_end(&c))
        ck_log(&c, "pos (%08x %08x %08x) size %d layer %d", HX(in.x), HX(in.y), HX(in.z), size, layer);
    if (rec)
        rec_end(k, pos, NULL);
    return k;
}

bool pf_find_cell_crossing(vector2 *out, vector2 *from, vector2 *to)
{
    NESTED(F_CELL_CROSSING, cpp_pf_find_cell_crossing(out, from, to));
    pfr_check c;
    vector2 ro = *out, rf = *from, rt = *to;
    ck_begin(&c, F_CELL_CROSSING);
    bool r = rs_pf_find_cell_crossing(&ro, &rf, &rt);
    ck_mid(&c);
    bool k = cpp_pf_find_cell_crossing(out, from, to);
    ck_i(&c, "ret", r, k);
    ck_v2(&c, "out", ro, *out);
    if (ck_end(&c))
        ck_log(&c, "from (%08x %08x) to (%08x %08x)", HX(from->x), HX(from->y), HX(to->x), HX(to->y));
    return k;
}

int pf_mark_nodes_visible_from_point(const vector2 *pt, int layer, int walk_flags)
{
    NESTED(F_MARK_VISIBLE, cpp_pf_mark_nodes_visible_from_point(pt, layer, walk_flags));
    pfr_check c;
    vector2 rp = *pt;
    ck_begin(&c, F_MARK_VISIBLE);
    int r = rs_pf_mark_nodes_visible_from_point(&rp, layer, walk_flags);
    ck_mid(&c);
    int k = cpp_pf_mark_nodes_visible_from_point(pt, layer, walk_flags);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pt (%08x %08x) layer %d flags %d size %d", HX(pt->x), HX(pt->y), layer, walk_flags, pf_cur_size);
    return k;
}

void pf_compute_endpoint_visibility(const vector2 *start, int start_layer, const vector2 *end, int end_layer)
{
    NESTED_VOID(F_ENDPOINT_VISIBILITY, cpp_pf_compute_endpoint_visibility(start, start_layer, end, end_layer));
    pfr_check c;
    vector2 rs = *start, re = *end;
    ck_begin(&c, F_ENDPOINT_VISIBILITY);
    rs_pf_compute_endpoint_visibility(&rs, start_layer, &re, end_layer);
    ck_mid(&c);
    cpp_pf_compute_endpoint_visibility(start, start_layer, end, end_layer);
    if (ck_end(&c))
        ck_log(&c, "start (%08x %08x) layer %d end (%08x %08x) layer %d", HX(start->x), HX(start->y), start_layer,
               HX(end->x), HX(end->y), end_layer);
}

ai_path *ai_path_smooth(ai_path *path, const vector3 *start, int start_layer)
{
    NESTED(F_PATH_SMOOTH, cpp_ai_path_smooth(path, start, start_layer));
    pfr_check c;
    vector3 rs = *start;
    ck_begin(&c, F_PATH_SMOOTH);
    ai_path *r = rs_ai_path_smooth(path, &rs, start_layer);
    path_copy(&path_rs, r);
    ck_mid(&c);
    ai_path *k = cpp_ai_path_smooth(path, start, start_layer);
    ck_path(&c, &path_rs, k);
    if (ck_end(&c))
        ck_log(&c, "start (%08x %08x %08x) layer %d path %p", HX(start->x), HX(start->y), HX(start->z), start_layer, (void *)path);
    return k;
}

bool pf_add_avoidance_nodes(pf_search_seg *s)
{
    NESTED(F_AVOIDANCE_NODES, cpp_pf_add_avoidance_nodes(s));
    pfr_check c;
    pf_search_seg rs = *s;
    ck_begin(&c, F_AVOIDANCE_NODES);
    bool r = rs_pf_add_avoidance_nodes(&rs);
    ck_mid(&c);
    bool k = cpp_pf_add_avoidance_nodes(s);
    ck_i(&c, "ret", r, k);
    ck_i(&c, "blocked", rs.blocked, s->blocked);
    ck_f(&c, "cost", rs.cost, s->cost);
    if (ck_end(&c))
        ck_log(&c, "a %p b %p size %d", (void *)s->a, (void *)s->b, s->size);
    return k;
}

ai_path *pf_graph_search(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    NESTED(F_GRAPH_SEARCH, cpp_pf_graph_search(from, from_layer, to, to_layer, size, cost_bias));
    pfr_check c;
    vector3 rf = *from, rt = *to, in = *to;
    ck_begin(&c, F_GRAPH_SEARCH);
    ai_path *r = rs_pf_graph_search(&rf, from_layer, &rt, to_layer, size, cost_bias);
    path_copy(&path_rs, r);
    ck_mid(&c);
    ai_path *k = cpp_pf_graph_search(from, from_layer, to, to_layer, size, cost_bias);
    ck_v3(&c, "to", rt, *to);
    ck_path(&c, &path_rs, k);
    if (ck_end(&c))
        ck_log(&c, "from (%08x %08x %08x) layer %d to (%08x %08x %08x) layer %d size %d bias %08x", HX(rf.x), HX(rf.y),
               HX(rf.z), from_layer, HX(in.x), HX(in.y), HX(in.z), to_layer, size, HX(cost_bias));
    return k;
}

ai_path *ai_path_find(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias)
{
    NESTED(F_PATH_FIND, cpp_ai_path_find(from, from_layer, to, to_layer, size, cost_bias));
    pfr_check c;
    vector3 rf = *from, rt = *to, in = *to;
    bool rec = rec_now();
    if (rec)
        rec_begin(REC_FIND, from, to, from_layer, to_layer, size, cost_bias);
    ck_begin(&c, F_PATH_FIND);
    ai_path *r = rs_ai_path_find(&rf, from_layer, &rt, to_layer, size, cost_bias);
    path_copy(&path_rs, r);
    ck_mid(&c);
    ai_path *k = cpp_ai_path_find(from, from_layer, to, to_layer, size, cost_bias);
    ck_v3(&c, "to", rt, *to);
    ck_path(&c, &path_rs, k);
    if (ck_end(&c))
        ck_log(&c, "from (%08x %08x %08x) layer %d to (%08x %08x %08x) layer %d size %d bias %08x", HX(rf.x), HX(rf.y),
               HX(rf.z), from_layer, HX(in.x), HX(in.y), HX(in.z), to_layer, size, HX(cost_bias));
    if (rec)
        rec_end(k != NULL, to, k);
    return k;
}

ai_path *ai_path_alloc_node()
{
    NESTED(F_ALLOC_NODE, cpp_ai_path_alloc_node());
    pfr_check c;
    ck_begin(&c, F_ALLOC_NODE);
    ai_path *r = rs_ai_path_alloc_node();
    ck_mid(&c);
    ai_path *k = cpp_ai_path_alloc_node();
    ck_p(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "used %d", ai_path_used);
    return k;
}

ai_path *ai_path_node_create_b(vector3 pos, int layer, ai_path *next)
{
    NESTED(F_NODE_CREATE_B, cpp_ai_path_node_create_b(pos, layer, next));
    pfr_check c;
    vector3 rp = pos;
    ck_begin(&c, F_NODE_CREATE_B);
    ai_path *r = rs_ai_path_node_create_b(&rp, layer, next);
    ck_mid(&c);
    ai_path *k = cpp_ai_path_node_create_b(pos, layer, next);
    ck_p(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pos (%08x %08x %08x) layer %d next %p", HX(pos.x), HX(pos.y), HX(pos.z), layer, (void *)next);
    return k;
}

ai_path *ai_path_node_create(vector2 pos, int layer, ai_path *next)
{
    NESTED(F_NODE_CREATE, cpp_ai_path_node_create(pos, layer, next));
    pfr_check c;
    vector2 rp = pos;
    ck_begin(&c, F_NODE_CREATE);
    ai_path *r = rs_ai_path_node_create(&rp, layer, next);
    ck_mid(&c);
    ai_path *k = cpp_ai_path_node_create(pos, layer, next);
    ck_p(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pos (%08x %08x) layer %d next %p", HX(pos.x), HX(pos.y), layer, (void *)next);
    return k;
}

void ai_path_free_node(ai_path *node)
{
    NESTED_VOID(F_FREE_NODE, cpp_ai_path_free_node(node));
    pfr_check c;
    ck_begin(&c, F_FREE_NODE);
    rs_ai_path_free_node(node);
    ck_mid(&c);
    cpp_ai_path_free_node(node);
    if (ck_end(&c))
        ck_log(&c, "node %p", (void *)node);
}

ai_path *ai_path_pop_node(ai_path *node)
{
    NESTED(F_POP_NODE, cpp_ai_path_pop_node(node));
    pfr_check c;
    ck_begin(&c, F_POP_NODE);
    ai_path *r = rs_ai_path_pop_node(node);
    ck_mid(&c);
    ai_path *k = cpp_ai_path_pop_node(node);
    ck_p(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "node %p", (void *)node);
    return k;
}

void ai_path_free(ai_path *path)
{
    NESTED_VOID(F_PATH_FREE, cpp_ai_path_free(path));
    pfr_check c;
    ck_begin(&c, F_PATH_FREE);
    rs_ai_path_free(path);
    ck_mid(&c);
    cpp_ai_path_free(path);
    if (ck_end(&c))
        ck_log(&c, "path %p", (void *)path);
}

int pf_node_index(const vector2 *node)
{
    NESTED(F_NODE_INDEX, cpp_pf_node_index(node));
    pfr_check c;
    ck_begin(&c, F_NODE_INDEX);
    int r = rs_pf_node_index(node);
    ck_mid(&c);
    int k = cpp_pf_node_index(node);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "node %p pf_nodes %p", (const void *)node, (void *)pf_nodes);
    return k;
}

#endif // RUST_PATHFINDING_CHECK
#endif // RUST_PATHFINDING
