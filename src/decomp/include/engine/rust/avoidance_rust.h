// engine/rust/avoidance_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/avoidance.md,
// 2026-12-15): the obstacle avoidance unit (game/unnamed_avoidance_0x4a6710.cpp) also written in Rust
// (src/rust/pathfinding/src/avoidance.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_AVOIDANCE (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_AVOIDANCE all 67 functions of the unit sit in a window that renames their definition to cpp_<name>; the
// calls inside the bodies keep the public names, which modern/rust_avoidance.cpp defines (forwarding to the Rust export
// rs_avoidance_<name>, or with RUST_AVOIDANCE_CHECK running both sides for the check-mode functions). Left in C++: the
// four static initialisers (constructors). The data stays C++'s (every avoid_* table and counter of the unit, and
// avoidance_enabled / avoidance_no_remove / avoidance_area_type / avoidance_prohibit); the Rust reaches it by the plain
// names. Calls out of the unit go through the extern "C" shims avoidance_cb_* of the glue; the C runtime's printf,
// qsort, memset, memcpy, strcat, _stricmp, sprintf, asin and sin are called directly (the same CRT symbols the C++
// calls). The asserts hold the byte offsets avoidance.rs uses (64-bit); avoidance.rs carries the same numbers.
#ifndef ENGINE_RUST_AVOIDANCE_RUST_H
#define ENGINE_RUST_AVOIDANCE_RUST_H

#include <stddef.h>
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/ai/pathfinding.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(avoid_obstacle) == 0x88 && offsetof(avoid_obstacle, centre) == 0x08
              && offsetof(avoid_obstacle, half_a) == 0x30 && offsetof(avoid_obstacle, points) == 0x38
              && offsetof(avoid_obstacle, bounds) == 0x78, "avoidance_rust: avoid_obstacle");
static_assert(sizeof(avoid_poly) == 276 && offsetof(avoid_poly, obstacles) == 8 && offsetof(avoid_poly, size) == 16
              && offsetof(avoid_poly, points) == 20 && offsetof(avoid_poly, bounds) == 260, "avoidance_rust: avoid_poly");
static_assert(sizeof(avoid_seg_ref) == 32 && offsetof(avoid_seg_ref, wall) == 8 && offsetof(avoid_seg_ref, side) == 16
              && offsetof(avoid_seg_ref, normal) == 20, "avoidance_rust: avoid_seg_ref");
static_assert(sizeof(pf_vis_node) == 64 && offsetof(pf_vis_node, flags) == 8 && offsetof(pf_vis_node, layer) == 10
              && offsetof(pf_vis_node, num_links) == 12 && offsetof(pf_vis_node, _pad0a) == 14
              && offsetof(pf_vis_node, links) == 16, "avoidance_rust: pf_vis_node");
static_assert(sizeof(avoid_corner) == 96 && offsetof(avoid_corner, offset) == 16 && offsetof(avoid_corner, node) == 24
              && offsetof(avoid_corner, offset_state) == 88, "avoidance_rust: avoid_corner");
static_assert(sizeof(avoid_seglist) == 3880 && offsetof(avoid_seglist, num_segs) == 12
              && offsetof(avoid_seglist, size) == 16 && offsetof(avoid_seglist, segs) == 24
              && offsetof(avoid_seglist, corners) == 984 && offsetof(avoid_seglist, bounds) == 3864,
              "avoidance_rust: avoid_seglist");
static_assert(sizeof(avoid_link_block) == 168 && offsetof(avoid_link_block, flags) == 160, "avoidance_rust: avoid_link_block");
static_assert(sizeof(pf_edge) == 24 && offsetof(pf_edge, flags) == 16 && offsetof(pf_edge, door) == 18
              && offsetof(pf_edge, _pad0b) == 19 && offsetof(pf_edge, search_id) == 20, "avoidance_rust: pf_edge");
static_assert(sizeof(avoid_spline_point) == 48 && offsetof(avoid_spline_point, wall) == 8
              && offsetof(avoid_spline_point, p0) == 32 && offsetof(avoid_spline_point, p1) == 40,
              "avoidance_rust: avoid_spline_point");
static_assert(sizeof(avoid_spline) == 12 && sizeof(avoid_area) == 8 && sizeof(avoid_area_desc) == 0x30
              && sizeof(avoid_spline_def) == 0xc4, "avoidance_rust: avoid_spline / avoid_area / descriptors");
static_assert(sizeof(avoid_seg_ref_entry) == 24 && offsetof(avoid_seg_ref_entry, list) == 8
              && offsetof(avoid_seg_ref_entry, index) == 16, "avoidance_rust: avoid_seg_ref_entry");
static_assert(sizeof(pf_grid_cell) == 16 && offsetof(pf_grid_cell, num_walls) == 4 && offsetof(pf_grid_cell, walls) == 8,
              "avoidance_rust: pf_grid_cell");
static_assert(offsetof(pf_graph, count) == 0 && offsetof(pf_graph, points) == 16, "avoidance_rust: pf_graph");
static_assert(sizeof(rect2d) == 16 && sizeof(vector2) == 8, "avoidance_rust: rect2d / vector2");
#pragma clang diagnostic pop
#endif

// The unit's link blocks (defined in the unit; its header does not declare them).
extern avoid_link_block avoid_link_blocks[AVOID_NUM_LINK_BLOCKS];   // 0x246c7a8

// The function order of the counters (address order); the Rust's C_* constants follow it.
#define RS_AVOIDANCE_COUNT 67
// The counter slots: the functions, then the events of avoidance.rs (C_EV_*).
#define RS_AVOIDANCE_SLOTS 76

// The C++ bodies (the unit under RUST_AVOIDANCE) and the Rust exports, same signatures.
#define AVOIDANCE_FUNCTIONS(X)                                                                                         \
    X(void, cmd_avoidance, (), ())                                                                                     \
    X(void, avoid_clear_segment_flags, (), ())                                                                         \
    X(bool, avoid_box_contains_point, (const vector2 *p, const avoid_obstacle *ob, float margin), (p, ob, margin))      \
    X(bool, avoid_circle_contains_point, (const vector2 *p, const avoid_obstacle *ob, float margin), (p, ob, margin))   \
    X(bool, avoid_box_contains_point_exact, (const vector2 *p, const avoid_obstacle *ob), (p, ob))                     \
    X(bool, avoid_circle_contains_point_exact, (const vector2 *p, const avoid_obstacle *ob), (p, ob))                  \
    X(bool, avoid_prim_test, (const vector2 *p, const avoid_obstacle *ob, float margin), (p, ob, margin))               \
    X(void, avoid_prim_from_segment, (avoid_prim *out, const vector2 *a, const vector2 *b), (out, a, b))               \
    X(bool, avoid_prim_overlap, (const avoid_obstacle *a, const avoid_prim *b, float margin), (a, b, margin))          \
    X(bool, avoid_segment_hits_prim, (const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin),      \
      (ob, a, b, margin))                                                                                              \
    X(bool, avoid_box_box_overlap, (const avoid_obstacle *a, const avoid_obstacle *b), (a, b))                         \
    X(bool, avoid_poly_points_in_box, (const avoid_obstacle *box, const avoid_obstacle *other), (box, other))          \
    X(bool, avoid_poly_points_in_circle, (const avoid_obstacle *circle, const avoid_obstacle *other), (circle, other)) \
    X(bool, rect2d_overlap, (rect2d a, rect2d b), (a, b))                                                              \
    X(bool, seg_params_in_range, (const float *t, const float *u), (t, u))                                             \
    X(bool, avoid_poly_nearest_edge_hit,                                                                               \
      (const vector2 *p, const vector2 *q, const avoid_poly *poly, int *edge, vector2 *hit), (p, q, poly, edge, hit))  \
    X(bool, avoid_poly_from_obstacle, (avoid_poly *out, const avoid_obstacle *ob), (out, ob))                          \
    X(bool, avoid_prim_test_exact, (const vector2 *p, const avoid_obstacle *ob), (p, ob))                              \
    X(bool, avoid_merge_obstacle_polys, (avoid_poly *poly, const avoid_obstacle *ob), (poly, ob))                      \
    X(avoid_link_block *, avoid_link_block_alloc, (), ())                                                              \
    X(void, avoid_link_block_free, (avoid_link_block *b), (b))                                                         \
    X(avoid_spline_point *, avoid_spline_point_alloc, (), ())                                                          \
    X(avoid_spline_point *, avoid_spline_point_get, (int i), (i))                                                      \
    X(avoid_spline *, avoid_spline_alloc, (), ())                                                                      \
    X(avoid_spline *, avoid_spline_get, (int i), (i))                                                                  \
    X(void, avoid_spline_point_free, (avoid_spline_point *pt), (pt))                                                   \
    X(void, avoid_spline_point_free_index, (int i), (i))                                                               \
    X(void, avoid_spline_free, (int index), (index))                                                                   \
    X(int, avoid_spline_point_create, (const vector2 *a, const vector2 *b, int size, int layer), (a, b, size, layer))   \
    X(int, avoid_spline_create, (avoid_spline_def *def), (def))                                                        \
    X(avoid_seglist *, avoid_seglist_alloc, (), ())                                                                    \
    X(avoid_poly *, avoid_poly_alloc, (), ())                                                                          \
    X(avoid_obstacle *, avoid_obstacle_alloc, (), ())                                                                  \
    X(avoid_area *, avoid_area_alloc, (), ())                                                                          \
    X(void, avoid_obstacle_free, (avoid_obstacle *ob), (ob))                                                           \
    X(void, avoid_seglist_mark_free, (avoid_seglist *sl), (sl))                                                        \
    X(void, avoid_area_free, (void *slot), (slot))                                                                     \
    X(void, avoid_seglists_clear_refs, (), ())                                                                         \
    X(void, avoid_seglist_free, (avoid_seglist *sl), (sl))                                                             \
    X(void, avoid_poly_release, (avoid_poly *poly), (poly))                                                            \
    X(void, avoid_area_rebuild, (avoid_obstacle *ob), (ob))                                                            \
    X(void, avoid_seglist_calc_corner_offset,                                                                          \
      (avoid_seglist *sl, avoid_seg_ref *seg, const pf_edge *wall, int corner, int swap), (sl, seg, wall, corner, swap)) \
    X(void, avoid_seglist_calc_shared_corner_offset,                                                                   \
      (avoid_seglist *sla, avoid_seglist *slb, avoid_seg_ref *sega, avoid_seg_ref *segb, int corner_a, int corner_b),   \
      (sla, slb, sega, segb, corner_a, corner_b))                                                                      \
    X(void, avoid_seglist_ensure_corner_offset, (avoid_seglist *sl, int corner), (sl, corner))                         \
    X(void, avoid_do_poly_seg_list_links, (avoid_seglist *sl), (sl))                                                   \
    X(void, rect2d_add_point, (rect2d *r, const vector2 *p), (r, p))                                                   \
    X(int, avoid_seglist_add_segment,                                                                                  \
      (const vector2 *a, const vector2 *b, pf_edge *wall_a, pf_edge *wall_b, avoid_seglist *sl), (a, b, wall_a, wall_b, sl)) \
    X(bool, ptr_array_contains, (const void *value, void *const *array, int count), (value, array, count))             \
    X(void, avoid_collect_segment_refs, (int *count, avoid_seg_ref_entry *refs, const pf_edge *wall, int size, int layer), \
      (count, refs, wall, size, layer))                                                                                \
    X(int, qsort_cmp_float_asc, (const void *a, const void *b), (a, b))                                                \
    X(avoid_seg_ref *, avoid_ref_entry, (const avoid_seg_ref_entry *e), (e))                                           \
    X(void, avoid_sort_refs_along_segment, (int count, avoid_seg_ref_entry *refs), (count, refs))                      \
    X(void, avoid_merge_shared_segments, (avoid_seglist *sl), (sl))                                                    \
    X(int, avoid_clip_segments, (avoid_poly *poly, bool link), (poly, link))                                           \
    X(int, avoid_qsort_cmp_poly_word, (const void *a, const void *b), (a, b))                                          \
    X(void, avoid_age_segments, (), ())                                                                                \
    X(bool, avoid_create_obstacle_polys, (avoid_obstacle *ob, bool link), (ob, link))                                  \
    X(int, avoid_area_add, (avoid_area_desc *d), (d))                                                                  \
    X(void, avoid_reset, (), ())                                                                                       \
    X(void, avoid_area_remove, (int slot), (slot))                                                                     \
    X(bool, avoid_obstacles_overlap, (const avoid_obstacle *a, const avoid_obstacle *b), (a, b))                       \
    X(int, avoid_add_primitive, (const vector2 *centre, int flags, const vector2 *a, const vector2 *b, int size, int layer), \
      (centre, flags, a, b, size, layer))                                                                              \
    X(avoid_poly *, avoid_poly_get, (avoid_seglist *s), (s))                                                           \
    X(float, avoid_poly_add_search_nodes, (const avoid_prim *seg, const avoid_obstacle *ob), (seg, ob))               \
    X(bool, avoid_point_blocked, (const vector3 *pos, int layer, int size), (pos, layer, size))                       \
    X(bool, avoid_area_contains_point, (const vector3 *pos, int layer, int size, int area), (pos, layer, size, area)) \
    X(vector2 *, avoid_record_axis_at, (avoid_seglist *sl, int corner), (sl, corner))

#define AVOIDANCE_DECLARE_CPP(R, name, params, args) R cpp_##name params;
AVOIDANCE_FUNCTIONS(AVOIDANCE_DECLARE_CPP)
#undef AVOIDANCE_DECLARE_CPP

extern "C" {
#define AVOIDANCE_DECLARE_RS(R, name, params, args) R rs_avoidance_##name params;
AVOIDANCE_FUNCTIONS(AVOIDANCE_DECLARE_RS)
#undef AVOIDANCE_DECLARE_RS
extern unsigned long long rs_avoidance_counters[RS_AVOIDANCE_SLOTS];

// The shims (modern/rust_avoidance.cpp): the Rust's calls out of the unit.
float avoidance_cb_vector2_len(const vector2 *v);
float avoidance_cb_vector2_len_sq(const vector2 *v);
float avoidance_cb_vector2_normalize(vector2 *v);
void avoidance_cb_vector2_negate(vector2 *v);
void avoidance_cb_random_direction(vector3 *v);
bool avoidance_cb_seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d,
                                         float *t, float *u);
bool avoidance_cb_seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags);
int avoidance_cb_pf_node_index(const vector2 *node);
int avoidance_cb_pf_mark_nodes_visible_from_point(const vector2 *pt, int layer, int walk_flags);
bool avoidance_cb_pf_point_is_navigable(const vector3 *pos, int size, int layer);
int avoidance_cb_pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b);
int avoidance_cb_pf_next_search_id();
pf_graph *avoidance_cb_pf_graph(int size, int layer);
int avoidance_cb_timer_get(int scale);
void avoidance_cb_process_command(int arg_types);
void avoidance_cb_print_to_console(const char *text, int flags);
}

#endif
