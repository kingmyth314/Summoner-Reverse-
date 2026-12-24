// The Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/avoidance.md, 2026-12-15): the glue of the module
// avoidance (game/unnamed_avoidance_0x4a6710.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_AVOIDANCE. Not original code.
//
// --rust (RUST_AVOIDANCE): each of the unit's 67 public names forwards to the Rust export rs_avoidance_<name>
// (src/rust/pathfinding/src/avoidance.rs); the C++ bodies, renamed cpp_<name> in the unit, are linked but not called.
// The Rust's call counters and its event counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_AVOIDANCE_CHECK as well):
//   - the 10 trace-only functions run the C++ only: cmd_avoidance (console), avoid_clear_segment_flags (the nav walls of
//     every list), avoid_merge_shared_segments (the original's segs[-1] writes, see its wrapper), avoid_area_rebuild, avoid_do_poly_seg_list_links (pf_mark_nodes_visible_from_point writes the
//     graph's visibility flags), avoid_clip_segments (the nav walls' search stamps, pf_next_search_id, the grid query's
//     result array), avoid_create_obstacle_polys, avoid_area_add (draws random numbers), avoid_area_remove and
//     avoid_add_primitive (all of these through avoid_clip_segments). Their test is the frame-by-frame state trace of
//     the --rust build against the plain build, the difftest, and the comparison of every check-mode function they call.
//   - the 57 check-mode functions run both sides, the Rust first; only the outermost entry compares (the depth guard
//     sends nested calls straight to the C++ body, counted as C++ calls). The snapshot holds what the function writes:
//     the out-parameters (prim_from_segment's primitive, nearest_edge_hit's edge and point, poly_from_obstacle's and
//     merge_obstacle_polys' polygon, rect2d_add_point's rectangle, collect_segment_refs' count and 40 entries,
//     sort_refs_along_segment's entries), the avoidance tables a pool function writes (the whole table: avoid_seglists
//     for the corner offsets, add_segment and the seglist functions; avoid_link_blocks;
//     avoid_spline_points and the counts; ...), and for avoid_seglist_free / avoid_age_segments each nav wall it
//     references (24 bytes each). Callees that run inside a snapshot, other modules' included: vector2::len / len_sq /
//     normalize / negate (the vector unit: write only the vector passed), seg2d_intersect_params (its two out
//     floats, locals here), seg2d_point_left_of and pf_node_index (reads). None draws a random number.
#ifdef RUST_AVOIDANCE
#ifndef RUST_AVOIDANCE_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/avoidance.rs, the public names tools/retire-aliases/avoidance.txt

#include <string.h>
#include <stdio.h>
#include "engine/rust/avoidance_rust.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/ai/pathfinding.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/math/vector.h"
// avoid_reset's snapshot is every table of the unit (about 150 KB in the 64-bit build).
#define RG_SNAP_BYTES 262144
#define RG_SNAP_RANGES 160
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_AVOIDANCE, F_CLEAR_SEGMENT_FLAGS, F_BOX_CONTAINS, F_CIRCLE_CONTAINS, F_BOX_CONTAINS_EXACT,
    F_CIRCLE_CONTAINS_EXACT, F_PRIM_TEST, F_PRIM_FROM_SEGMENT, F_PRIM_OVERLAP, F_SEGMENT_HITS_PRIM, F_BOX_BOX_OVERLAP,
    F_POINTS_IN_BOX, F_POINTS_IN_CIRCLE, F_RECT2D_OVERLAP, F_SEG_PARAMS_IN_RANGE, F_NEAREST_EDGE_HIT,
    F_POLY_FROM_OBSTACLE, F_PRIM_TEST_EXACT, F_MERGE_OBSTACLE_POLYS, F_LINK_BLOCK_ALLOC, F_LINK_BLOCK_FREE,
    F_SPLINE_POINT_ALLOC, F_SPLINE_POINT_GET, F_SPLINE_ALLOC, F_SPLINE_GET, F_SPLINE_POINT_FREE,
    F_SPLINE_POINT_FREE_INDEX, F_SPLINE_FREE, F_SPLINE_POINT_CREATE, F_SPLINE_CREATE, F_SEGLIST_ALLOC, F_POLY_ALLOC,
    F_OBSTACLE_ALLOC, F_AREA_ALLOC, F_OBSTACLE_FREE, F_SEGLIST_MARK_FREE, F_AREA_FREE, F_SEGLISTS_CLEAR_REFS,
    F_SEGLIST_FREE, F_POLY_RELEASE, F_AREA_REBUILD, F_CORNER_OFFSET, F_SHARED_CORNER_OFFSET, F_ENSURE_CORNER_OFFSET,
    F_SEG_LIST_LINKS, F_RECT2D_ADD_POINT, F_ADD_SEGMENT, F_PTR_ARRAY_CONTAINS, F_COLLECT_SEGMENT_REFS,
    F_CMP_FLOAT_ASC, F_REF_ENTRY, F_SORT_REFS, F_MERGE_SHARED_SEGMENTS, F_CLIP_SEGMENTS, F_CMP_POLY_WORD,
    F_AGE_SEGMENTS, F_CREATE_OBSTACLE_POLYS, F_AREA_ADD, F_RESET, F_AREA_REMOVE, F_OBSTACLES_OVERLAP,
    F_ADD_PRIMITIVE, F_POLY_GET, F_POLY_ADD_SEARCH_NODES, F_POINT_BLOCKED, F_AREA_CONTAINS_POINT, F_RECORD_AXIS_AT,
    F_COUNT
};
static_assert(F_COUNT == RS_AVOIDANCE_COUNT, "rust_avoidance: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
#define AVOIDANCE_NAME(R, name, params, args) #name,
    AVOIDANCE_FUNCTIONS(AVOIDANCE_NAME)
#undef AVOIDANCE_NAME
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,   // 0-19
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,   // 20-39
    0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1, 0,   // 40-59
    1, 0, 1, 1, 1, 1, 1,                                          // 60-66
};

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_AVOIDANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float avoidance_cb_vector2_len(const vector2 *v) { return v->len(); }
float avoidance_cb_vector2_len_sq(const vector2 *v) { return v->len_sq(); }
float avoidance_cb_vector2_normalize(vector2 *v) { return v->normalize(); }
void avoidance_cb_vector2_negate(vector2 *v) { v->negate(); }
void avoidance_cb_random_direction(vector3 *v) { v->random_direction(); }
bool avoidance_cb_seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d,
                                         float *t, float *u)
{
    return seg2d_intersect_params(a, b, c, d, t, u);
}
bool avoidance_cb_seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags) { return seg2d_point_left_of(p, s, flags); }
int avoidance_cb_pf_node_index(const vector2 *node) { return pf_node_index(node); }
int avoidance_cb_pf_mark_nodes_visible_from_point(const vector2 *pt, int layer, int walk_flags)
{
    return pf_mark_nodes_visible_from_point(pt, layer, walk_flags);
}
bool avoidance_cb_pf_point_is_navigable(const vector3 *pos, int size, int layer) { return pf_point_is_navigable(pos, size, layer); }
int avoidance_cb_pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b)
{
    return pf_cells_along_segment(layer, size, a, b);
}
int avoidance_cb_pf_next_search_id() { return pf_next_search_id(); }
#endif
pf_graph *avoidance_cb_pf_graph(int size, int layer) { return &pf_graphs[size][layer]; }
#ifndef RUST_AVOIDANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int avoidance_cb_timer_get(int scale) { return timer_get(scale); }
void avoidance_cb_process_command(int arg_types) { process_command(arg_types); }
void avoidance_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
#endif
}

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "avoidance", F_COUNT, fn_names, rs_avoidance_counters, fn_checked);

#ifdef RUST_AVOIDANCE_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
// The event slots after the functions (avoidance.rs C_EV_*): each is expected 0 in normal play.
static const char *report_extra()
{
    static char buf[480];
    const unsigned long long *e = rs_avoidance_counters + RS_AVOIDANCE_COUNT;
    snprintf(buf, sizeof buf,
             "; events (Rust side, expected 0): rebuild_others>3 %llu, clip_hits>98 %llu, shared_refs>40 %llu, "
             "corner_on_no_segment %llu, merge_uninit_other %llu, links>=20 %llu, segs>=30 %llu, spline_points>8 %llu, "
             "shared_segs[-1] %llu",
             e[0], e[1], e[2], e[3], e[4], e[5], e[6], e[7], e[8]);
    return buf;
}
static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", report_extra()); }

void rust_avoidance_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1: {
        int k = 0;
        for (int f = 0; f < F_COUNT; f++)
            k += fn_checked[f];
        if (check_build)
            exp_log("rust avoidance: check mode (--rust-check): the avoidance unit's %d check-mode functions run the Rust "
                    "and the C++ (the C++ result is used); its %d trace-only functions run the C++ alone", k, F_COUNT - k);
        else
            exp_log("rust avoidance: --rust: the avoidance unit's %d functions run in Rust", F_COUNT);
        break;
    }
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", report_extra());
        break;
    }
}
#else
void rust_avoidance_frame() {}
#endif // FIXED_BUILD

void rust_avoidance_level_loaded() {}

#ifndef RUST_AVOIDANCE_CHECK

// ---- --rust: every name forwards to the Rust --------------------------------------------------------------------------

#define AVOIDANCE_FORWARD(R, name, params, args) R name params { return (R)rs_avoidance_##name args; }
AVOIDANCE_FUNCTIONS(AVOIDANCE_FORWARD)
#undef AVOIDANCE_FORWARD

#else // RUST_AVOIDANCE_CHECK

// ---- --rust-check: the snapshot and the comparison (engine/rust/rust_glue.h) ------------------------------------------

static rg_snapshot snap;

static void ck_begin(rg_check *c, int f)
{
    rg_begin(c, &M, f);
    rg_snap_clear(&snap);
}
static void ck_save() { rg_snap_save(&snap); }
static void ck_mid(rg_check *c)
{
    rg_snap_mid(&snap);
    M.cpp[c->f]++;
}
static void ck_end(rg_check *c)
{
    rg_snap_compare(&snap, c, true);
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s", c->why);
}
unsigned long long rust_avoidance_differences() { return rg_total_diffs(&M); }

// The snapshot ranges.
static void add_seglists() { RG_SNAP_VAR(&snap, avoid_seglists); }
static void add_link_blocks() { RG_SNAP_VAR(&snap, avoid_link_blocks); }
static void add_spline_state()
{
    RG_SNAP_VAR(&snap, avoid_splines);
    RG_SNAP_VAR(&snap, avoid_spline_points);
    RG_SNAP_VAR(&snap, avoid_spline_point_counts);
}
static void add_obstacle_state()
{
    RG_SNAP_VAR(&snap, avoid_obstacles);
    RG_SNAP_VAR(&snap, avoid_obstacle_counts);
    RG_SNAP_VAR(&snap, avoid_obstacle_counts_b);
}
static void add_all_tables()
{
    RG_SNAP_VAR(&snap, avoid_polys);
    add_obstacle_state();
    add_seglists();
    add_link_blocks();
    RG_SNAP_VAR(&snap, avoid_areas);
    add_spline_state();
    RG_SNAP_VAR(&snap, avoid_backup_seg_count);
}
static void add_wall(pf_edge *w)
{
    if (w)
        rg_snap_add(&snap, "wall", w, sizeof(pf_edge));
}

static void ck_bool(rg_check *c, const char *what, bool r, bool k) { rg_ck_i(c, what, r, k); }
static void ck_int(rg_check *c, const char *what, int r, int k) { rg_ck_i(c, what, r, k); }
static void ck_ptr(rg_check *c, const char *what, const void *r, const void *k) { rg_ck_p(c, what, r, k); }
static void ck_float(rg_check *c, const char *what, float r, float k) { rg_ck_f(c, what, r, k); }

#define TRACE_ONLY(F, expr) RG_TRACE_ONLY(&M, F, expr)
#define NESTED(F, expr) RG_NESTED(&M, F, expr)

// A function returning a value, with `setup` adding the snapshot ranges it writes (nothing for the read-only ones).
#define CK_RET(F, T, ck, setup, rs_call, cpp_call)                                                                     \
    do {                                                                                                               \
        NESTED(F, cpp_call);                                                                                           \
        rg_check ck_;                                                                                                  \
        ck_begin(&ck_, F);                                                                                             \
        setup;                                                                                                         \
        ck_save();                                                                                                     \
        T r_ = rs_call;                                                                                                \
        ck_mid(&ck_);                                                                                                  \
        T k_ = cpp_call;                                                                                               \
        ck(&ck_, "result", r_, k_);                                                                                    \
        ck_end(&ck_);                                                                                                  \
        return k_;                                                                                                     \
    } while (0)
#define CK_VOID(F, setup, rs_call, cpp_call)                                                                           \
    do {                                                                                                               \
        NESTED(F, cpp_call);                                                                                           \
        rg_check ck_;                                                                                                  \
        ck_begin(&ck_, F);                                                                                             \
        setup;                                                                                                         \
        ck_save();                                                                                                     \
        rs_call;                                                                                                       \
        ck_mid(&ck_);                                                                                                  \
        cpp_call;                                                                                                      \
        ck_end(&ck_);                                                                                                  \
    } while (0)
#define CK_PURE(F, T, ck, rs_call, cpp_call) CK_RET(F, T, ck, (void)0, rs_call, cpp_call)

// ---- The trace-only functions: the C++ alone ------------------------------------------------------------------------

void cmd_avoidance() { TRACE_ONLY(F_CMD_AVOIDANCE, cpp_cmd_avoidance()); }
void avoid_clear_segment_flags() { TRACE_ONLY(F_CLEAR_SEGMENT_FLAGS, cpp_avoid_clear_segment_flags()); }
void avoid_area_rebuild(avoid_obstacle *ob) { TRACE_ONLY(F_AREA_REBUILD, cpp_avoid_area_rebuild(ob)); }
void avoid_do_poly_seg_list_links(avoid_seglist *sl) { TRACE_ONLY(F_SEG_LIST_LINKS, cpp_avoid_do_poly_seg_list_links(sl)); }
int avoid_clip_segments(avoid_poly *poly, bool link) { TRACE_ONLY(F_CLIP_SEGMENTS, cpp_avoid_clip_segments(poly, link)); }
bool avoid_create_obstacle_polys(avoid_obstacle *ob, bool link)
{
    TRACE_ONLY(F_CREATE_OBSTACLE_POLYS, cpp_avoid_create_obstacle_polys(ob, link));
}
int avoid_area_add(avoid_area_desc *d) { TRACE_ONLY(F_AREA_ADD, cpp_avoid_area_add(d)); }
void avoid_area_remove(int slot) { TRACE_ONLY(F_AREA_REMOVE, cpp_avoid_area_remove(slot)); }
int avoid_add_primitive(const vector2 *centre, int flags, const vector2 *a, const vector2 *b, int size, int layer)
{
    TRACE_ONLY(F_ADD_PRIMITIVE, cpp_avoid_add_primitive(centre, flags, a, b, size, layer));
}

// ---- The read-only functions ------------------------------------------------------------------------------------------

bool avoid_box_contains_point(const vector2 *p, const avoid_obstacle *ob, float margin)
{
    CK_PURE(F_BOX_CONTAINS, bool, ck_bool, rs_avoidance_avoid_box_contains_point(p, ob, margin),
            cpp_avoid_box_contains_point(p, ob, margin));
}
bool avoid_circle_contains_point(const vector2 *p, const avoid_obstacle *ob, float margin)
{
    CK_PURE(F_CIRCLE_CONTAINS, bool, ck_bool, rs_avoidance_avoid_circle_contains_point(p, ob, margin),
            cpp_avoid_circle_contains_point(p, ob, margin));
}
bool avoid_box_contains_point_exact(const vector2 *p, const avoid_obstacle *ob)
{
    CK_PURE(F_BOX_CONTAINS_EXACT, bool, ck_bool, rs_avoidance_avoid_box_contains_point_exact(p, ob),
            cpp_avoid_box_contains_point_exact(p, ob));
}
bool avoid_circle_contains_point_exact(const vector2 *p, const avoid_obstacle *ob)
{
    CK_PURE(F_CIRCLE_CONTAINS_EXACT, bool, ck_bool, rs_avoidance_avoid_circle_contains_point_exact(p, ob),
            cpp_avoid_circle_contains_point_exact(p, ob));
}
bool avoid_prim_test(const vector2 *p, const avoid_obstacle *ob, float margin)
{
    CK_PURE(F_PRIM_TEST, bool, ck_bool, rs_avoidance_avoid_prim_test(p, ob, margin), cpp_avoid_prim_test(p, ob, margin));
}
bool avoid_prim_overlap(const avoid_obstacle *a, const avoid_prim *b, float margin)
{
    CK_PURE(F_PRIM_OVERLAP, bool, ck_bool, rs_avoidance_avoid_prim_overlap(a, b, margin), cpp_avoid_prim_overlap(a, b, margin));
}
bool avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin)
{
    CK_PURE(F_SEGMENT_HITS_PRIM, bool, ck_bool, rs_avoidance_avoid_segment_hits_prim(ob, a, b, margin),
            cpp_avoid_segment_hits_prim(ob, a, b, margin));
}
bool avoid_box_box_overlap(const avoid_obstacle *a, const avoid_obstacle *b)
{
    CK_PURE(F_BOX_BOX_OVERLAP, bool, ck_bool, rs_avoidance_avoid_box_box_overlap(a, b), cpp_avoid_box_box_overlap(a, b));
}
bool avoid_poly_points_in_box(const avoid_obstacle *box, const avoid_obstacle *other)
{
    CK_PURE(F_POINTS_IN_BOX, bool, ck_bool, rs_avoidance_avoid_poly_points_in_box(box, other),
            cpp_avoid_poly_points_in_box(box, other));
}
bool avoid_poly_points_in_circle(const avoid_obstacle *circle, const avoid_obstacle *other)
{
    CK_PURE(F_POINTS_IN_CIRCLE, bool, ck_bool, rs_avoidance_avoid_poly_points_in_circle(circle, other),
            cpp_avoid_poly_points_in_circle(circle, other));
}
bool rect2d_overlap(rect2d a, rect2d b)
{
    CK_PURE(F_RECT2D_OVERLAP, bool, ck_bool, rs_avoidance_rect2d_overlap(a, b), cpp_rect2d_overlap(a, b));
}
bool seg_params_in_range(const float *t, const float *u)
{
    CK_PURE(F_SEG_PARAMS_IN_RANGE, bool, ck_bool, rs_avoidance_seg_params_in_range(t, u), cpp_seg_params_in_range(t, u));
}
bool avoid_prim_test_exact(const vector2 *p, const avoid_obstacle *ob)
{
    CK_PURE(F_PRIM_TEST_EXACT, bool, ck_bool, rs_avoidance_avoid_prim_test_exact(p, ob), cpp_avoid_prim_test_exact(p, ob));
}
avoid_spline_point *avoid_spline_point_get(int i)
{
    CK_PURE(F_SPLINE_POINT_GET, avoid_spline_point *, ck_ptr, rs_avoidance_avoid_spline_point_get(i), cpp_avoid_spline_point_get(i));
}
avoid_spline *avoid_spline_get(int i)
{
    CK_PURE(F_SPLINE_GET, avoid_spline *, ck_ptr, rs_avoidance_avoid_spline_get(i), cpp_avoid_spline_get(i));
}
bool ptr_array_contains(const void *value, void *const *array, int count)
{
    CK_PURE(F_PTR_ARRAY_CONTAINS, bool, ck_bool, rs_avoidance_ptr_array_contains(value, array, count),
            cpp_ptr_array_contains(value, array, count));
}
int qsort_cmp_float_asc(const void *a, const void *b)
{
    CK_PURE(F_CMP_FLOAT_ASC, int, ck_int, rs_avoidance_qsort_cmp_float_asc(a, b), cpp_qsort_cmp_float_asc(a, b));
}
avoid_seg_ref *avoid_ref_entry(const avoid_seg_ref_entry *e)
{
    CK_PURE(F_REF_ENTRY, avoid_seg_ref *, ck_ptr, rs_avoidance_avoid_ref_entry(e), cpp_avoid_ref_entry(e));
}
int avoid_qsort_cmp_poly_word(const void *a, const void *b)
{
    CK_PURE(F_CMP_POLY_WORD, int, ck_int, rs_avoidance_avoid_qsort_cmp_poly_word(a, b), cpp_avoid_qsort_cmp_poly_word(a, b));
}
bool avoid_obstacles_overlap(const avoid_obstacle *a, const avoid_obstacle *b)
{
    CK_PURE(F_OBSTACLES_OVERLAP, bool, ck_bool, rs_avoidance_avoid_obstacles_overlap(a, b), cpp_avoid_obstacles_overlap(a, b));
}
avoid_poly *avoid_poly_get(avoid_seglist *s)
{
    CK_PURE(F_POLY_GET, avoid_poly *, ck_ptr, rs_avoidance_avoid_poly_get(s), cpp_avoid_poly_get(s));
}
float avoid_poly_add_search_nodes(const avoid_prim *seg, const avoid_obstacle *ob)
{
    CK_PURE(F_POLY_ADD_SEARCH_NODES, float, ck_float, rs_avoidance_avoid_poly_add_search_nodes(seg, ob),
            cpp_avoid_poly_add_search_nodes(seg, ob));
}
bool avoid_point_blocked(const vector3 *pos, int layer, int size)
{
    CK_PURE(F_POINT_BLOCKED, bool, ck_bool, rs_avoidance_avoid_point_blocked(pos, layer, size),
            cpp_avoid_point_blocked(pos, layer, size));
}
bool avoid_area_contains_point(const vector3 *pos, int layer, int size, int area)
{
    CK_PURE(F_AREA_CONTAINS_POINT, bool, ck_bool, rs_avoidance_avoid_area_contains_point(pos, layer, size, area),
            cpp_avoid_area_contains_point(pos, layer, size, area));
}
vector2 *avoid_record_axis_at(avoid_seglist *sl, int corner)
{
    CK_PURE(F_RECORD_AXIS_AT, vector2 *, ck_ptr, rs_avoidance_avoid_record_axis_at(sl, corner), cpp_avoid_record_axis_at(sl, corner));
}

// ---- The functions that write ---------------------------------------------------------------------------------------

void avoid_prim_from_segment(avoid_prim *out, const vector2 *a, const vector2 *b)
{
    CK_VOID(F_PRIM_FROM_SEGMENT, rg_snap_add(&snap, "out", out, sizeof *out), rs_avoidance_avoid_prim_from_segment(out, a, b),
            cpp_avoid_prim_from_segment(out, a, b));
}
bool avoid_poly_nearest_edge_hit(const vector2 *p, const vector2 *q, const avoid_poly *poly, int *edge, vector2 *hit)
{
    CK_RET(F_NEAREST_EDGE_HIT, bool, ck_bool,
           (rg_snap_add(&snap, "edge", edge, sizeof *edge), rg_snap_add(&snap, "hit", hit, sizeof *hit)),
           rs_avoidance_avoid_poly_nearest_edge_hit(p, q, poly, edge, hit), cpp_avoid_poly_nearest_edge_hit(p, q, poly, edge, hit));
}
bool avoid_poly_from_obstacle(avoid_poly *out, const avoid_obstacle *ob)
{
    CK_RET(F_POLY_FROM_OBSTACLE, bool, ck_bool, rg_snap_add(&snap, "out", out, sizeof *out),
           rs_avoidance_avoid_poly_from_obstacle(out, ob), cpp_avoid_poly_from_obstacle(out, ob));
}
bool avoid_merge_obstacle_polys(avoid_poly *poly, const avoid_obstacle *ob)
{
    CK_RET(F_MERGE_OBSTACLE_POLYS, bool, ck_bool, rg_snap_add(&snap, "poly", poly, sizeof *poly),
           rs_avoidance_avoid_merge_obstacle_polys(poly, ob), cpp_avoid_merge_obstacle_polys(poly, ob));
}
avoid_link_block *avoid_link_block_alloc()
{
    CK_RET(F_LINK_BLOCK_ALLOC, avoid_link_block *, ck_ptr, add_link_blocks(), rs_avoidance_avoid_link_block_alloc(),
           cpp_avoid_link_block_alloc());
}
void avoid_link_block_free(avoid_link_block *b)
{
    CK_VOID(F_LINK_BLOCK_FREE, add_link_blocks(), rs_avoidance_avoid_link_block_free(b), cpp_avoid_link_block_free(b));
}
avoid_spline_point *avoid_spline_point_alloc()
{
    CK_RET(F_SPLINE_POINT_ALLOC, avoid_spline_point *, ck_ptr, add_spline_state(), rs_avoidance_avoid_spline_point_alloc(),
           cpp_avoid_spline_point_alloc());
}
avoid_spline *avoid_spline_alloc()
{
    CK_RET(F_SPLINE_ALLOC, avoid_spline *, ck_ptr, add_spline_state(), rs_avoidance_avoid_spline_alloc(), cpp_avoid_spline_alloc());
}
void avoid_spline_point_free(avoid_spline_point *pt)
{
    CK_VOID(F_SPLINE_POINT_FREE, (add_spline_state(), rg_snap_add(&snap, "pt", pt, sizeof *pt)),
            rs_avoidance_avoid_spline_point_free(pt), cpp_avoid_spline_point_free(pt));
}
void avoid_spline_point_free_index(int i)
{
    CK_VOID(F_SPLINE_POINT_FREE_INDEX, add_spline_state(), rs_avoidance_avoid_spline_point_free_index(i),
            cpp_avoid_spline_point_free_index(i));
}
void avoid_spline_free(int index)
{
    CK_VOID(F_SPLINE_FREE, add_spline_state(), rs_avoidance_avoid_spline_free(index), cpp_avoid_spline_free(index));
}
int avoid_spline_point_create(const vector2 *a, const vector2 *b, int size, int layer)
{
    CK_RET(F_SPLINE_POINT_CREATE, int, ck_int, add_spline_state(), rs_avoidance_avoid_spline_point_create(a, b, size, layer),
           cpp_avoid_spline_point_create(a, b, size, layer));
}
int avoid_spline_create(avoid_spline_def *def)
{
    CK_RET(F_SPLINE_CREATE, int, ck_int, add_spline_state(), rs_avoidance_avoid_spline_create(def), cpp_avoid_spline_create(def));
}
avoid_seglist *avoid_seglist_alloc()
{
    CK_RET(F_SEGLIST_ALLOC, avoid_seglist *, ck_ptr, add_seglists(), rs_avoidance_avoid_seglist_alloc(), cpp_avoid_seglist_alloc());
}
avoid_poly *avoid_poly_alloc()
{
    CK_RET(F_POLY_ALLOC, avoid_poly *, ck_ptr, RG_SNAP_VAR(&snap, avoid_polys), rs_avoidance_avoid_poly_alloc(), cpp_avoid_poly_alloc());
}
avoid_obstacle *avoid_obstacle_alloc()
{
    CK_RET(F_OBSTACLE_ALLOC, avoid_obstacle *, ck_ptr, RG_SNAP_VAR(&snap, avoid_obstacles), rs_avoidance_avoid_obstacle_alloc(),
           cpp_avoid_obstacle_alloc());
}
avoid_area *avoid_area_alloc()
{
    CK_RET(F_AREA_ALLOC, avoid_area *, ck_ptr, RG_SNAP_VAR(&snap, avoid_areas), rs_avoidance_avoid_area_alloc(), cpp_avoid_area_alloc());
}
void avoid_obstacle_free(avoid_obstacle *ob)
{
    CK_VOID(F_OBSTACLE_FREE, (add_obstacle_state(), rg_snap_add(&snap, "ob", ob, sizeof *ob)), rs_avoidance_avoid_obstacle_free(ob),
            cpp_avoid_obstacle_free(ob));
}
void avoid_seglist_mark_free(avoid_seglist *sl)
{
    CK_VOID(F_SEGLIST_MARK_FREE, rg_snap_add(&snap, "sl", sl, sizeof *sl), rs_avoidance_avoid_seglist_mark_free(sl),
            cpp_avoid_seglist_mark_free(sl));
}
void avoid_area_free(void *slot)
{
    CK_VOID(F_AREA_FREE, rg_snap_add(&snap, "slot", slot, sizeof(short)), rs_avoidance_avoid_area_free(slot), cpp_avoid_area_free(slot));
}
void avoid_seglists_clear_refs()
{
    CK_VOID(F_SEGLISTS_CLEAR_REFS, add_seglists(), rs_avoidance_avoid_seglists_clear_refs(), cpp_avoid_seglists_clear_refs());
}
// The walls of a used list's segments (seglist_free lowers their reference counts).
static void add_list_walls(avoid_seglist *sl)
{
    int index = sl - avoid_seglists;
    if (index < 0 || index >= AVOID_NUM_SEGLISTS || !(sl->flags & AVOID_SEGLIST_USED))
        return;
    for (int i = 0; i < sl->num_segs && i < AVOID_SEGLIST_MAX; i++)
        add_wall(sl->segs[i].wall);
}
void avoid_seglist_free(avoid_seglist *sl)
{
    CK_VOID(F_SEGLIST_FREE, (add_seglists(), add_link_blocks(), add_list_walls(sl)), rs_avoidance_avoid_seglist_free(sl),
            cpp_avoid_seglist_free(sl));
}
void avoid_poly_release(avoid_poly *poly)
{
    CK_VOID(F_POLY_RELEASE, (RG_SNAP_VAR(&snap, avoid_polys), rg_snap_add(&snap, "poly", poly, sizeof(short))),
            rs_avoidance_avoid_poly_release(poly), cpp_avoid_poly_release(poly));
}
void avoid_seglist_calc_corner_offset(avoid_seglist *sl, avoid_seg_ref *seg, const pf_edge *wall, int corner, int swap)
{
    CK_VOID(F_CORNER_OFFSET, (add_seglists(), rg_snap_add(&snap, "sl", sl, sizeof *sl), rg_snap_add(&snap, "seg", seg, sizeof *seg)),
            rs_avoidance_avoid_seglist_calc_corner_offset(sl, seg, wall, corner, swap),
            cpp_avoid_seglist_calc_corner_offset(sl, seg, wall, corner, swap));
}
// A segment record of a list of the table (the original's segs[-1] path passes others: see merge_shared_segments).
static bool seg_in_table(const avoid_seg_ref *s)
{
    for (int k = 0; k < AVOID_NUM_SEGLISTS; k++)
        if (s >= avoid_seglists[k].segs && s < avoid_seglists[k].segs + AVOID_SEGLIST_MAX
            && ((const char *)s - (const char *)avoid_seglists[k].segs) % sizeof *s == 0)
            return true;
    return false;
}
void avoid_seglist_calc_shared_corner_offset(avoid_seglist *sla, avoid_seglist *slb, avoid_seg_ref *sega, avoid_seg_ref *segb,
                                             int corner_a, int corner_b)
{
    // Segments outside the lists (garbage read by the original at segs[-1]): the C++ alone, as a trace-only call;
    // its writes through them reach memory no snapshot names, and NaN signs from garbage are not comparable.
    if (!seg_in_table(sega) || !seg_in_table(segb) || corner_a < 0 || corner_a >= AVOID_SEGLIST_MAX || corner_b < 0
        || corner_b >= AVOID_SEGLIST_MAX)
        RG_TRACE_ONLY(&M, F_SHARED_CORNER_OFFSET, cpp_avoid_seglist_calc_shared_corner_offset(sla, slb, sega, segb, corner_a, corner_b));
    CK_VOID(F_SHARED_CORNER_OFFSET,
            (add_seglists(), rg_snap_add(&snap, "sla", sla, sizeof *sla), rg_snap_add(&snap, "slb", slb, sizeof *slb),
             rg_snap_add(&snap, "sega", sega, sizeof *sega), rg_snap_add(&snap, "segb", segb, sizeof *segb)),
            rs_avoidance_avoid_seglist_calc_shared_corner_offset(sla, slb, sega, segb, corner_a, corner_b),
            cpp_avoid_seglist_calc_shared_corner_offset(sla, slb, sega, segb, corner_a, corner_b));
}
void avoid_seglist_ensure_corner_offset(avoid_seglist *sl, int corner)
{
    CK_VOID(F_ENSURE_CORNER_OFFSET, (add_seglists(), rg_snap_add(&snap, "sl", sl, sizeof *sl)),
            rs_avoidance_avoid_seglist_ensure_corner_offset(sl, corner), cpp_avoid_seglist_ensure_corner_offset(sl, corner));
}
void rect2d_add_point(rect2d *r, const vector2 *p)
{
    CK_VOID(F_RECT2D_ADD_POINT, rg_snap_add(&snap, "r", r, sizeof *r), rs_avoidance_rect2d_add_point(r, p), cpp_rect2d_add_point(r, p));
}
int avoid_seglist_add_segment(const vector2 *a, const vector2 *b, pf_edge *wall_a, pf_edge *wall_b, avoid_seglist *sl)
{
    CK_RET(F_ADD_SEGMENT, int, ck_int, (add_seglists(), rg_snap_add(&snap, "sl", sl, sizeof *sl)),
           rs_avoidance_avoid_seglist_add_segment(a, b, wall_a, wall_b, sl), cpp_avoid_seglist_add_segment(a, b, wall_a, wall_b, sl));
}
void avoid_collect_segment_refs(int *count, avoid_seg_ref_entry *refs, const pf_edge *wall, int size, int layer)
{
    CK_VOID(F_COLLECT_SEGMENT_REFS,
            (rg_snap_add(&snap, "count", count, sizeof *count), rg_snap_add(&snap, "refs", refs, 40 * sizeof *refs)),
            rs_avoidance_avoid_collect_segment_refs(count, refs, wall, size, layer),
            cpp_avoid_collect_segment_refs(count, refs, wall, size, layer));
}
void avoid_sort_refs_along_segment(int count, avoid_seg_ref_entry *refs)
{
    CK_VOID(F_SORT_REFS, rg_snap_add(&snap, "refs", refs, (count > 0 ? (size_t)count : 0) * sizeof *refs),
            rs_avoidance_avoid_sort_refs_along_segment(count, refs), cpp_avoid_sort_refs_along_segment(count, refs));
}
// Trace-only: where two references with the same side lie next to each other along a wall, the original takes the
// previous segment at segs[-1] and writes a normal and a corner through the indices it finds there, outside any range a
// snapshot can name (the difftest's check-glue run found one such call differ, 2026-12-15; avoidance.rs counts the
// path as C_EV_SHARED_NEG). Its calls of calc_shared_corner_offset are compared one by one.
void avoid_merge_shared_segments(avoid_seglist *sl) { TRACE_ONLY(F_MERGE_SHARED_SEGMENTS, cpp_avoid_merge_shared_segments(sl)); }
void avoid_age_segments()
{
    CK_VOID(F_AGE_SEGMENTS, ({
                for (int i = 0; i < avoid_backup_seg_count && i < 100; i++)
                    add_wall(avoid_backup_segs[i]);
            }),
            rs_avoidance_avoid_age_segments(), cpp_avoid_age_segments());
}
void avoid_reset() { CK_VOID(F_RESET, add_all_tables(), rs_avoidance_avoid_reset(), cpp_avoid_reset()); }

#endif // RUST_AVOIDANCE_CHECK

#endif // RUST_AVOIDANCE_RETIRED
#endif // RUST_AVOIDANCE
