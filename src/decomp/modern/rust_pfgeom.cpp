// The Rust pilot (docs/future/rust-port.md, 2026-12-12): the public names of the pathfinding geometry unit
// (game/unnamed_pfgeom_0x4a4ee0.cpp) in the 64-bit build made with tools/link-build.mjs --rust or --rust-check.
// Empty without RUST_PFGEOM. Not original code.
//
// --rust (RUST_PFGEOM): each name forwards to the Rust export rs_<name> (src/rust/pathfinding, module pfgeom); the C++ bodies, renamed
// cpp_<name> in the unit, are linked but not called.
//
// --rust-check (RUST_PFGEOM_CHECK as well): each name runs both and returns the C++ result, so the game plays as the
// C++ build. One call:
//   1. the globals the unit writes are saved (S): seg2d_denom / cross / param, pf_cur_size / layer / graph,
//      pf_grid_cell_count and pf_grid_cell_results[100];
//   2. the Rust runs, with copies of the out-parameters (initialised from the caller's, so a path that does not
//      write one compares equal); its return value, the copies and the globals are kept;
//   3. S is written back, so the C++ starts from the same state the Rust saw;
//   4. the C++ runs on the caller's real out-parameters and leaves its globals in place (the game continues with
//      exactly the C++ state);
//   5. return values, out-parameters and every saved global are compared: floats by bits, two NaNs equal (the NaN
//      payload depends on an SSE operation's operand order, which neither compiler promises), pointers and ints
//      exactly, pf_grid_cell_results as a whole.
// A difference is logged to experimental.log ("rust pfgeom: <function> differs: ..." with the inputs in hex; the
// first 10 per function, then every 1000th) and counted. The counters (calls and differences per function, since
// the start) are logged every 5 s from exp_frame_end and once at exit. Needs [Debug] ExperimentalLog=1.
// Limits: the unit writes no other global and no navigation-mesh field (no search ids, no pf_edge stamps; read
// 2026-12-12). Both passes call the avoidance unit's avoid_segment_hits_prim, which writes only its locals
// (avoid_prim_from_segment / avoid_prim_overlap, read 2026-12-12), so running it twice changes nothing. A caller that passes an out-parameter that is also one of the inputs would show a difference that is an
// artefact of step 2 (the Rust writes a copy); no caller in the source does (2026-12-12).
#ifdef RUST_PFGEOM
#ifndef RUST_PFGEOM_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/pathfinding.rs, the public names tools/retire-aliases/pfgeom.txt

#include <string.h>
#include <stdio.h>
#include <stdarg.h>
#include "engine/ai/pfgeom_rust.h"

// The Rust's way to the avoidance unit (not ported).
#if !(defined(RUST_PATHFINDING_RETIRED) && defined(RUST_PFGEOM_RETIRED))   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" bool rs_cb_avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin)
{
    return avoid_segment_hits_prim(ob, a, b, margin);
}
#endif

#ifndef RUST_PFGEOM_CHECK

void vector2::from_xz(const vector3 *v) { rs_vector2_from_xz(this, v); }
float float_lerp_range(float x, float x0, float y0, float x1, float y1) { return rs_float_lerp_range(x, x0, y0, x1, y1); }
void pf_select_graph(int size, int layer) { rs_pf_select_graph(size, layer); }
bool seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags) { return rs_seg2d_point_left_of(p, s, flags); }
bool pf_segment_hits_walls(const vector2 *a, const vector2 *b, int layer, int flags) { return rs_pf_segment_hits_walls(a, b, layer, flags); }
bool pf_first_edge_crossing(const seg2d *seg, int layer, vector2 *hit, int *hit_layer) { return rs_pf_first_edge_crossing(seg, layer, hit, hit_layer); }
int pf_trace_edge_crossings(const vector3 *pos, int layer, vector3 dest) { return rs_pf_trace_edge_crossings(pos, layer, &dest); }
bool segments_intersect_xz(const vector3 *a, const vector3 *b, const vector3 *c, const vector3 *d) { return rs_segments_intersect_xz(a, b, c, d); }
bool pf_straight_walk_clear(const vector2 *a, int a_layer, const vector2 *b, int b_layer, int flags) { return rs_pf_straight_walk_clear(a, a_layer, b, b_layer, flags); }
int seg2d_segment_intersect(const seg2d *a, const seg2d *b, vector2 *out) { return rs_seg2d_segment_intersect(a, b, out); }
void seg2d_line_intersect(const seg2d *s, const seg2d *line, vector2 *out, float bias) { rs_seg2d_line_intersect(s, line, out, bias); }
pf_bsp *pf_bsp_node_find(pf_bsp *node, const vector2 *pt) { return rs_pf_bsp_node_find(node, pt); }
pf_bsp *pf_bsp_find_cell(const vector3 *pos, int layer) { return rs_pf_bsp_find_cell(pos, layer); }
bool pf_point_is_navigable(const vector3 *pos, int size, int layer) { return rs_pf_point_is_navigable(pos, size, layer); }
int grid_hash_bucket(int x, int y, int w, int n) { return rs_grid_hash_bucket(x, y, w, n); }
int grid_linear_index(int x, int y, int w) { return rs_grid_linear_index(x, y, w); }
pf_grid_cell *pf_grid_hash_find(int x, int y, pf_grid *grid) { return rs_pf_grid_hash_find(x, y, grid); }
bool seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d, float *t, float *u) { return rs_seg2d_intersect_params(a, b, c, d, t, u); }
int pf_grid_cells_in_box(const vector2 *pt, float half, pf_grid *grid) { return rs_pf_grid_cells_in_box(pt, half, grid); }
int pf_grid_cells_along_segment(const vector2 *a, const vector2 *b, pf_grid *grid) { return rs_pf_grid_cells_along_segment(a, b, grid); }
int pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b) { return rs_pf_cells_along_segment(layer, size, a, b); }
int pf_cells_in_box(int layer, int size, const vector2 *pt, float half) { return rs_pf_cells_in_box(layer, size, pt, half); }
int seg2d_point_near_middle(const vector2 *pt, const seg2d *s, float dist) { return rs_seg2d_point_near_middle(pt, s, dist); }
int pf_layer_from_edges(int layer_a, int layer_b, const vector3 *pos) { return rs_pf_layer_from_edges(layer_a, layer_b, pos); }

#else // RUST_PFGEOM_CHECK

#include <stdlib.h>
#include <windows.h>
#include "experimental/experimental.h"

enum {
    F_FROM_XZ, F_LERP, F_SELECT_GRAPH, F_LEFT_OF, F_HITS_WALLS, F_FIRST_CROSSING, F_TRACE, F_INTERSECT_XZ, F_WALK_CLEAR,
    F_SEG_INTERSECT, F_LINE_INTERSECT, F_BSP_NODE_FIND, F_BSP_FIND_CELL, F_NAVIGABLE, F_HASH_BUCKET, F_LINEAR_INDEX,
    F_HASH_FIND, F_INTERSECT_PARAMS, F_CELLS_IN_BOX_GRID, F_CELLS_ALONG_GRID, F_CELLS_ALONG, F_CELLS_IN_BOX,
    F_NEAR_MIDDLE, F_LAYER_FROM_EDGES, F_COUNT
};
static const char *const fn_names[F_COUNT] = {
    "vector2::from_xz", "float_lerp_range", "pf_select_graph", "seg2d_point_left_of", "pf_segment_hits_walls",
    "pf_first_edge_crossing", "pf_trace_edge_crossings", "segments_intersect_xz", "pf_straight_walk_clear",
    "seg2d_segment_intersect", "seg2d_line_intersect", "pf_bsp_node_find", "pf_bsp_find_cell", "pf_point_is_navigable",
    "grid_hash_bucket", "grid_linear_index", "pf_grid_hash_find", "seg2d_intersect_params", "pf_grid_cells_in_box",
    "pf_grid_cells_along_segment", "pf_cells_along_segment", "pf_cells_in_box", "seg2d_point_near_middle",
    "pf_layer_from_edges",
};
static unsigned long long fn_calls[F_COUNT], fn_diffs[F_COUNT];
static unsigned long fn_logged[F_COUNT];

struct pfg_state {
    float denom, cross, param;
    int cur_layer, cur_size;
    pf_graph *cur_graph;
    int cell_count;
    pf_grid_cell *results[100];
};
static void st_save(pfg_state *s)
{
    s->denom = seg2d_denom; s->cross = seg2d_cross; s->param = seg2d_param;
    s->cur_layer = pf_cur_layer; s->cur_size = pf_cur_size; s->cur_graph = pf_cur_graph;
    s->cell_count = pf_grid_cell_count;
    memcpy(s->results, pf_grid_cell_results, sizeof s->results);
}
static void st_load(const pfg_state *s)
{
    seg2d_denom = s->denom; seg2d_cross = s->cross; seg2d_param = s->param;
    pf_cur_layer = s->cur_layer; pf_cur_size = s->cur_size; pf_cur_graph = s->cur_graph;
    pf_grid_cell_count = s->cell_count;
    memcpy(pf_grid_cell_results, s->results, sizeof s->results);
}

static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

struct pfg_check {
    int f;
    pfg_state s0, sr;
    char why[384];
    int n;
};
static void ck_note(pfg_check *c, const char *fmt, ...)
{
    va_list ap;
    if (c->n >= (int)sizeof c->why - 1)
        return;
    va_start(ap, fmt);
    int k = vsnprintf(c->why + c->n, sizeof c->why - c->n, fmt, ap);
    va_end(ap);
    if (k > 0)
        c->n += k;
}
static void ck_begin(pfg_check *c, int f)
{
    c->f = f; c->n = 0; c->why[0] = 0;
    fn_calls[f]++;
    st_save(&c->s0);
}
static void ck_mid(pfg_check *c)
{
    st_save(&c->sr);
    st_load(&c->s0);
}
static void ck_f(pfg_check *c, const char *what, float r, float k)
{
    if (fbits(r) != fbits(k) && !(r != r && k != k))
        ck_note(c, " %s rs %08x cpp %08x;", what, fbits(r), fbits(k));
}
static void ck_i(pfg_check *c, const char *what, long long r, long long k)
{
    if (r != k)
        ck_note(c, " %s rs %lld cpp %lld;", what, r, k);
}
static void ck_p(pfg_check *c, const char *what, const void *r, const void *k)
{
    if (r != k)
        ck_note(c, " %s rs %p cpp %p;", what, r, k);
}
static void ck_v2(pfg_check *c, const char *what, const vector2 &r, const vector2 &k)
{
    if ((fbits(r.x) != fbits(k.x) && !(r.x != r.x && k.x != k.x)) || (fbits(r.y) != fbits(k.y) && !(r.y != r.y && k.y != k.y)))
        ck_note(c, " %s rs (%08x %08x) cpp (%08x %08x);", what, fbits(r.x), fbits(r.y), fbits(k.x), fbits(k.y));
}
// After the C++ ran: compares the globals; true when a difference is to be logged (then call ck_log with the inputs).
static bool ck_end(pfg_check *c)
{
    pfg_state sc;
    st_save(&sc);
    const pfg_state &r = c->sr;
    ck_f(c, "seg2d_denom", r.denom, sc.denom);
    ck_f(c, "seg2d_cross", r.cross, sc.cross);
    ck_f(c, "seg2d_param", r.param, sc.param);
    ck_i(c, "pf_cur_layer", r.cur_layer, sc.cur_layer);
    ck_i(c, "pf_cur_size", r.cur_size, sc.cur_size);
    ck_p(c, "pf_cur_graph", r.cur_graph, sc.cur_graph);
    ck_i(c, "pf_grid_cell_count", r.cell_count, sc.cell_count);
    for (int i = 0; i < 100; i++)
        if (r.results[i] != sc.results[i]) {
            ck_note(c, " pf_grid_cell_results[%d] rs %p cpp %p;", i, (void *)r.results[i], (void *)sc.results[i]);
            break;
        }
    if (!c->n)
        return false;
    fn_diffs[c->f]++;
    return fn_logged[c->f] < 10 || fn_diffs[c->f] % 1000 == 0;
}
static void ck_log(pfg_check *c, const char *fmt, ...)
{
    char in[320];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(in, sizeof in, fmt, ap);
    va_end(ap);
    fn_logged[c->f]++;
    exp_log("rust pfgeom: %s differs (#%llu of %llu calls):%s inputs %s", fn_names[c->f], fn_diffs[c->f], fn_calls[c->f], c->why, in);
}

// The counters since the start: a total line, then every function (zeros too: coverage is the point) as
// "name differences/calls", 8 per line so a line stays well under exp_log's 1024 bytes. A call counts once per entry
// to a public name; the C++ reference's own nested calls (cpp_segments_intersect_xz -> vector2::from_xz) count too.
static void rust_pfgeom_report(const char *when)
{
    unsigned long long calls = 0, diffs = 0;
    for (int f = 0; f < F_COUNT; f++) {
        calls += fn_calls[f];
        diffs += fn_diffs[f];
    }
    exp_log("rust pfgeom: %s: %llu differences in %llu calls", when, diffs, calls);
    for (int f0 = 0; f0 < F_COUNT; f0 += 8) {
        char line[640];
        int n = 0;
        for (int f = f0; f < F_COUNT && f < f0 + 8; f++)
            n += snprintf(line + n, sizeof line - n, " %s %llu/%llu", fn_names[f], fn_diffs[f], fn_calls[f]);
        exp_log("rust pfgeom: %s: per function (differences/calls):%s", when, line);
    }
}
static void rust_pfgeom_atexit() { rust_pfgeom_report("at exit"); }

void rust_pfgeom_frame()
{
    static DWORD last;
    static bool started;
    DWORD now = GetTickCount();
    if (!started) {
        started = true;
        last = now;
        atexit(rust_pfgeom_atexit);
        exp_log("rust pfgeom: check mode (--rust-check): every call of the pathfinding geometry unit runs the Rust and the C++, the C++ result is used");
        return;
    }
    if (now - last >= 5000) {
        last = now;
        rust_pfgeom_report("5 s");
    }
}

#define HX(f) fbits(f)

void vector2::from_xz(const vector3 *v)
{
    pfg_check c;
    vector2 r = *this;
    ck_begin(&c, F_FROM_XZ);
    rs_vector2_from_xz(&r, v);
    ck_mid(&c);
    cpp_vector2_from_xz(this, v);
    ck_v2(&c, "this", r, *this);
    if (ck_end(&c))
        ck_log(&c, "v (%08x %08x %08x)", HX(v->x), HX(v->y), HX(v->z));
}

float float_lerp_range(float x, float x0, float y0, float x1, float y1)
{
    pfg_check c;
    ck_begin(&c, F_LERP);
    float r = rs_float_lerp_range(x, x0, y0, x1, y1);
    ck_mid(&c);
    float k = cpp_float_lerp_range(x, x0, y0, x1, y1);
    ck_f(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "%08x %08x %08x %08x %08x", HX(x), HX(x0), HX(y0), HX(x1), HX(y1));
    return k;
}

void pf_select_graph(int size, int layer)
{
    pfg_check c;
    ck_begin(&c, F_SELECT_GRAPH);
    rs_pf_select_graph(size, layer);
    ck_mid(&c);
    cpp_pf_select_graph(size, layer);
    if (ck_end(&c))
        ck_log(&c, "size %d layer %d", size, layer);
}

bool seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags)
{
    pfg_check c;
    ck_begin(&c, F_LEFT_OF);
    bool r = rs_seg2d_point_left_of(p, s, flags);
    ck_mid(&c);
    bool k = cpp_seg2d_point_left_of(p, s, flags);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "p (%08x %08x) a (%08x %08x) b (%08x %08x)", HX(p->x), HX(p->y), HX(s->a->x), HX(s->a->y), HX(s->b->x), HX(s->b->y));
    return k;
}

bool pf_segment_hits_walls(const vector2 *a, const vector2 *b, int layer, int flags)
{
    pfg_check c;
    ck_begin(&c, F_HITS_WALLS);
    bool r = rs_pf_segment_hits_walls(a, b, layer, flags);
    ck_mid(&c);
    bool k = cpp_pf_segment_hits_walls(a, b, layer, flags);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "a (%08x %08x) b (%08x %08x) layer %d flags %d", HX(a->x), HX(a->y), HX(b->x), HX(b->y), layer, flags);
    return k;
}

bool pf_first_edge_crossing(const seg2d *seg, int layer, vector2 *hit, int *hit_layer)
{
    pfg_check c;
    vector2 rh = *hit;
    int rl = *hit_layer;
    ck_begin(&c, F_FIRST_CROSSING);
    bool r = rs_pf_first_edge_crossing(seg, layer, &rh, &rl);
    ck_mid(&c);
    bool k = cpp_pf_first_edge_crossing(seg, layer, hit, hit_layer);
    ck_i(&c, "ret", r, k);
    ck_v2(&c, "hit", rh, *hit);
    ck_i(&c, "hit_layer", rl, *hit_layer);
    if (ck_end(&c))
        ck_log(&c, "a (%08x %08x) b (%08x %08x) layer %d", HX(seg->a->x), HX(seg->a->y), HX(seg->b->x), HX(seg->b->y), layer);
    return k;
}

int pf_trace_edge_crossings(const vector3 *pos, int layer, vector3 dest)
{
    pfg_check c;
    ck_begin(&c, F_TRACE);
    int r = rs_pf_trace_edge_crossings(pos, layer, &dest);
    ck_mid(&c);
    int k = cpp_pf_trace_edge_crossings(pos, layer, dest);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pos (%08x %08x) layer %d dest (%08x %08x)", HX(pos->x), HX(pos->z), layer, HX(dest.x), HX(dest.z));
    return k;
}

bool segments_intersect_xz(const vector3 *a, const vector3 *b, const vector3 *cc, const vector3 *d)
{
    pfg_check c;
    ck_begin(&c, F_INTERSECT_XZ);
    bool r = rs_segments_intersect_xz(a, b, cc, d);
    ck_mid(&c);
    bool k = cpp_segments_intersect_xz(a, b, cc, d);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "a (%08x %08x) b (%08x %08x) c (%08x %08x) d (%08x %08x)", HX(a->x), HX(a->z), HX(b->x), HX(b->z),
               HX(cc->x), HX(cc->z), HX(d->x), HX(d->z));
    return k;
}

bool pf_straight_walk_clear(const vector2 *a, int a_layer, const vector2 *b, int b_layer, int flags)
{
    pfg_check c;
    ck_begin(&c, F_WALK_CLEAR);
    bool r = rs_pf_straight_walk_clear(a, a_layer, b, b_layer, flags);
    ck_mid(&c);
    bool k = cpp_pf_straight_walk_clear(a, a_layer, b, b_layer, flags);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "a (%08x %08x) layer %d b (%08x %08x) layer %d flags %d", HX(a->x), HX(a->y), a_layer, HX(b->x), HX(b->y), b_layer, flags);
    return k;
}

int seg2d_segment_intersect(const seg2d *a, const seg2d *b, vector2 *out)
{
    pfg_check c;
    vector2 ro;
    if (out)
        ro = *out;
    ck_begin(&c, F_SEG_INTERSECT);
    int r = rs_seg2d_segment_intersect(a, b, out ? &ro : NULL);
    ck_mid(&c);
    int k = cpp_seg2d_segment_intersect(a, b, out);
    ck_i(&c, "ret", r, k);
    if (out)
        ck_v2(&c, "out", ro, *out);
    if (ck_end(&c))
        ck_log(&c, "a (%08x %08x)-(%08x %08x) b (%08x %08x)-(%08x %08x)%s", HX(a->a->x), HX(a->a->y), HX(a->b->x), HX(a->b->y),
               HX(b->a->x), HX(b->a->y), HX(b->b->x), HX(b->b->y), out ? "" : " out NULL");
    return k;
}

void seg2d_line_intersect(const seg2d *s, const seg2d *line, vector2 *out, float bias)
{
    pfg_check c;
    vector2 ro = *out;
    ck_begin(&c, F_LINE_INTERSECT);
    rs_seg2d_line_intersect(s, line, &ro, bias);
    ck_mid(&c);
    cpp_seg2d_line_intersect(s, line, out, bias);
    ck_v2(&c, "out", ro, *out);
    if (ck_end(&c))
        ck_log(&c, "s (%08x %08x)-(%08x %08x) line (%08x %08x)-(%08x %08x) bias %08x", HX(s->a->x), HX(s->a->y), HX(s->b->x),
               HX(s->b->y), HX(line->a->x), HX(line->a->y), HX(line->b->x), HX(line->b->y), HX(bias));
}

pf_bsp *pf_bsp_node_find(pf_bsp *node, const vector2 *pt)
{
    pfg_check c;
    ck_begin(&c, F_BSP_NODE_FIND);
    pf_bsp *r = rs_pf_bsp_node_find(node, pt);
    ck_mid(&c);
    pf_bsp *k = cpp_pf_bsp_node_find(node, pt);
    ck_p(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "node %p pt (%08x %08x)", (void *)node, HX(pt->x), HX(pt->y));
    return k;
}

pf_bsp *pf_bsp_find_cell(const vector3 *pos, int layer)
{
    pfg_check c;
    ck_begin(&c, F_BSP_FIND_CELL);
    pf_bsp *r = rs_pf_bsp_find_cell(pos, layer);
    ck_mid(&c);
    pf_bsp *k = cpp_pf_bsp_find_cell(pos, layer);
    ck_p(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pos (%08x %08x) layer %d", HX(pos->x), HX(pos->z), layer);
    return k;
}

bool pf_point_is_navigable(const vector3 *pos, int size, int layer)
{
    pfg_check c;
    ck_begin(&c, F_NAVIGABLE);
    bool r = rs_pf_point_is_navigable(pos, size, layer);
    ck_mid(&c);
    bool k = cpp_pf_point_is_navigable(pos, size, layer);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pos (%08x %08x) size %d layer %d", HX(pos->x), HX(pos->z), size, layer);
    return k;
}

int grid_hash_bucket(int x, int y, int w, int n)
{
    pfg_check c;
    ck_begin(&c, F_HASH_BUCKET);
    int r = rs_grid_hash_bucket(x, y, w, n);
    ck_mid(&c);
    int k = cpp_grid_hash_bucket(x, y, w, n);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "%d %d %d %d", x, y, w, n);
    return k;
}

int grid_linear_index(int x, int y, int w)
{
    pfg_check c;
    ck_begin(&c, F_LINEAR_INDEX);
    int r = rs_grid_linear_index(x, y, w);
    ck_mid(&c);
    int k = cpp_grid_linear_index(x, y, w);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "%d %d %d", x, y, w);
    return k;
}

pf_grid_cell *pf_grid_hash_find(int x, int y, pf_grid *grid)
{
    pfg_check c;
    ck_begin(&c, F_HASH_FIND);
    pf_grid_cell *r = rs_pf_grid_hash_find(x, y, grid);
    ck_mid(&c);
    pf_grid_cell *k = cpp_pf_grid_hash_find(x, y, grid);
    ck_p(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "%d %d grid %p", x, y, (void *)grid);
    return k;
}

bool seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *cc, const vector2 *d, float *t, float *u)
{
    pfg_check c;
    float rt = *t, ru = *u;
    ck_begin(&c, F_INTERSECT_PARAMS);
    bool r = rs_seg2d_intersect_params(a, b, cc, d, &rt, &ru);
    ck_mid(&c);
    bool k = cpp_seg2d_intersect_params(a, b, cc, d, t, u);
    ck_i(&c, "ret", r, k);
    ck_f(&c, "t", rt, *t);
    ck_f(&c, "u", ru, *u);
    if (ck_end(&c))
        ck_log(&c, "(%08x %08x)-(%08x %08x) (%08x %08x)-(%08x %08x)", HX(a->x), HX(a->y), HX(b->x), HX(b->y), HX(cc->x), HX(cc->y),
               HX(d->x), HX(d->y));
    return k;
}

int pf_grid_cells_in_box(const vector2 *pt, float half, pf_grid *grid)
{
    pfg_check c;
    ck_begin(&c, F_CELLS_IN_BOX_GRID);
    int r = rs_pf_grid_cells_in_box(pt, half, grid);
    ck_mid(&c);
    int k = cpp_pf_grid_cells_in_box(pt, half, grid);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pt (%08x %08x) half %08x grid %p", HX(pt->x), HX(pt->y), HX(half), (void *)grid);
    return k;
}

int pf_grid_cells_along_segment(const vector2 *a, const vector2 *b, pf_grid *grid)
{
    pfg_check c;
    ck_begin(&c, F_CELLS_ALONG_GRID);
    int r = rs_pf_grid_cells_along_segment(a, b, grid);
    ck_mid(&c);
    int k = cpp_pf_grid_cells_along_segment(a, b, grid);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "a (%08x %08x) b (%08x %08x) grid %p", HX(a->x), HX(a->y), HX(b->x), HX(b->y), (void *)grid);
    return k;
}

int pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b)
{
    pfg_check c;
    ck_begin(&c, F_CELLS_ALONG);
    int r = rs_pf_cells_along_segment(layer, size, a, b);
    ck_mid(&c);
    int k = cpp_pf_cells_along_segment(layer, size, a, b);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "layer %d size %d a (%08x %08x) b (%08x %08x)", layer, size, HX(a->x), HX(a->y), HX(b->x), HX(b->y));
    return k;
}

int pf_cells_in_box(int layer, int size, const vector2 *pt, float half)
{
    pfg_check c;
    ck_begin(&c, F_CELLS_IN_BOX);
    int r = rs_pf_cells_in_box(layer, size, pt, half);
    ck_mid(&c);
    int k = cpp_pf_cells_in_box(layer, size, pt, half);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "layer %d size %d pt (%08x %08x) half %08x", layer, size, HX(pt->x), HX(pt->y), HX(half));
    return k;
}

int seg2d_point_near_middle(const vector2 *pt, const seg2d *s, float dist)
{
    pfg_check c;
    ck_begin(&c, F_NEAR_MIDDLE);
    int r = rs_seg2d_point_near_middle(pt, s, dist);
    ck_mid(&c);
    int k = cpp_seg2d_point_near_middle(pt, s, dist);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "pt (%08x %08x) a (%08x %08x) b (%08x %08x) dist %08x", HX(pt->x), HX(pt->y), HX(s->a->x), HX(s->a->y),
               HX(s->b->x), HX(s->b->y), HX(dist));
    return k;
}

int pf_layer_from_edges(int layer_a, int layer_b, const vector3 *pos)
{
    pfg_check c;
    ck_begin(&c, F_LAYER_FROM_EDGES);
    int r = rs_pf_layer_from_edges(layer_a, layer_b, pos);
    ck_mid(&c);
    int k = cpp_pf_layer_from_edges(layer_a, layer_b, pos);
    ck_i(&c, "ret", r, k);
    if (ck_end(&c))
        ck_log(&c, "%d %d pos (%08x %08x)", layer_a, layer_b, HX(pos->x), HX(pos->z));
    return k;
}

#endif // RUST_PFGEOM_CHECK
#endif // RUST_PFGEOM_RETIRED
#endif // RUST_PFGEOM
