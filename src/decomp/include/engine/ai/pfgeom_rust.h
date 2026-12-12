// engine/ai/pfgeom_rust.h - the Rust pilot (docs/future/rust-port.md, 2026-12-12): the pathfinding geometry unit
// (game/unnamed_pfgeom_0x4a4ee0.cpp) also written in Rust (src/rust/pathfinding, module pfgeom; the crate was src/rust/pfgeom until
// the second module, 2026-12-12), for the 64-bit player build only.
// Not original source. Used only with RUST_PFGEOM (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_PFGEOM the unit's 24 functions keep their bodies under a cpp_ prefix (the unit #defines each name to
// cpp_<name> after its includes, so the C++ bodies also call each other as cpp_*), and modern/rust_pfgeom.cpp
// defines the public names: each forwards to the Rust export rs_<name>, or with RUST_PFGEOM_CHECK runs both and
// compares (experimental.log). The member vector2::from_xz becomes the free cpp_vector2_from_xz / rs_vector2_from_xz.
// pf_trace_edge_crossings takes its vector3 by value in C++; the Rust export takes a pointer to that copy.
//
// The globals stay C++'s (defined in the unit). The Rust reaches them by their plain names: MinGW's Itanium C++ ABI
// does not mangle variables of the global namespace, so no alias or accessor is needed (2026-12-12, llvm-nm). The
// one C++ function the Rust calls, avoid_segment_hits_prim (avoidance unit, not ported), goes through the extern "C"
// shim rs_cb_avoid_segment_hits_prim (its mangled name would tie the Rust to the C++ signature's spelling).
#ifndef ENGINE_AI_PFGEOM_RUST_H
#define ENGINE_AI_PFGEOM_RUST_H

#include <stddef.h>
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"

// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/pfgeom.rs has the same numbers): a drift fails both.
#ifdef _WIN64
// pf_edge and pf_wall derive from seg2d, so they are not standard-layout and offsetof warns; the layout is still the
// plain one (base first), which is what the asserts pin down.
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(vector2) == 8 && sizeof(vector3) == 12, "pfgeom_rust: vector sizes");
static_assert(sizeof(seg2d) == 16, "pfgeom_rust: seg2d");
static_assert(sizeof(pf_edge) == 24 && offsetof(pf_edge, flags) == 16 && offsetof(pf_edge, search_id) == 20, "pfgeom_rust: pf_edge");
static_assert(sizeof(pf_wall) == 32 && offsetof(pf_wall, layer_a) == 16 && offsetof(pf_wall, layer_b) == 20
              && offsetof(pf_wall, next) == 24, "pfgeom_rust: pf_wall");
static_assert(sizeof(rect2d) == 16, "pfgeom_rust: rect2d");
static_assert(sizeof(pf_cell) == 48 && offsetof(pf_cell, edges) == 8 && offsetof(pf_cell, bounds) == 20
              && offsetof(pf_cell, next) == 40, "pfgeom_rust: pf_cell");
static_assert(sizeof(pf_bsp) == 32 && offsetof(pf_bsp, data) == 8 && offsetof(pf_bsp, front) == 16
              && offsetof(pf_bsp, back) == 24, "pfgeom_rust: pf_bsp");
static_assert(sizeof(pf_grid_cell) == 16 && offsetof(pf_grid_cell, num_walls) == 4 && offsetof(pf_grid_cell, walls) == 8,
              "pfgeom_rust: pf_grid_cell");
static_assert(sizeof(pf_grid_row) == 16 && offsetof(pf_grid_row, cells) == 8, "pfgeom_rust: pf_grid_row");
static_assert(sizeof(pf_grid) == 56 && offsetof(pf_grid, _unk18) == 24 && offsetof(pf_grid, num_rows) == 32
              && offsetof(pf_grid, rows) == 40, "pfgeom_rust: pf_grid");
static_assert(sizeof(pf_graph) == 128 && offsetof(pf_graph, bsp) == 40 && offsetof(pf_graph, cells) == 48
              && offsetof(pf_graph, grid) == 56, "pfgeom_rust: pf_graph");
static_assert(sizeof(avoid_obstacle) == 0x88 && offsetof(avoid_obstacle, layer) == 6 && offsetof(avoid_obstacle, bounds) == 0x78,
              "pfgeom_rust: avoid_obstacle");
static_assert(sizeof(char) == 1 && (char)-1 < 0, "pfgeom_rust: avoid_obstacle_counts are signed chars (i8 in Rust)");
#pragma clang diagnostic pop
#endif

// The C++ reference bodies (game/unnamed_pfgeom_0x4a4ee0.cpp under RUST_PFGEOM).
void cpp_vector2_from_xz(vector2 *self, const vector3 *v);
float cpp_float_lerp_range(float x, float x0, float y0, float x1, float y1);
void cpp_pf_select_graph(int size, int layer);
bool cpp_seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags);
bool cpp_pf_segment_hits_walls(const vector2 *a, const vector2 *b, int layer, int flags);
bool cpp_pf_first_edge_crossing(const seg2d *seg, int layer, vector2 *hit, int *hit_layer);
int  cpp_pf_trace_edge_crossings(const vector3 *pos, int layer, vector3 dest);
bool cpp_segments_intersect_xz(const vector3 *a, const vector3 *b, const vector3 *c, const vector3 *d);
bool cpp_pf_straight_walk_clear(const vector2 *a, int a_layer, const vector2 *b, int b_layer, int flags);
int  cpp_seg2d_segment_intersect(const seg2d *a, const seg2d *b, vector2 *out);
void cpp_seg2d_line_intersect(const seg2d *s, const seg2d *line, vector2 *out, float bias);
pf_bsp *cpp_pf_bsp_node_find(pf_bsp *node, const vector2 *pt);
pf_bsp *cpp_pf_bsp_find_cell(const vector3 *pos, int layer);
bool cpp_pf_point_is_navigable(const vector3 *pos, int size, int layer);
int  cpp_grid_hash_bucket(int x, int y, int w, int n);
int  cpp_grid_linear_index(int x, int y, int w);
pf_grid_cell *cpp_pf_grid_hash_find(int x, int y, pf_grid *grid);
bool cpp_seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d, float *t, float *u);
int  cpp_pf_grid_cells_in_box(const vector2 *pt, float half, pf_grid *grid);
int  cpp_pf_grid_cells_along_segment(const vector2 *a, const vector2 *b, pf_grid *grid);
int  cpp_pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b);
int  cpp_pf_cells_in_box(int layer, int size, const vector2 *pt, float half);
int  cpp_seg2d_point_near_middle(const vector2 *pt, const seg2d *s, float dist);
int  cpp_pf_layer_from_edges(int layer_a, int layer_b, const vector3 *pos);

// The Rust exports (src/rust/pathfinding/src/pfgeom.rs).
extern "C" {
void rs_vector2_from_xz(vector2 *self, const vector3 *v);
float rs_float_lerp_range(float x, float x0, float y0, float x1, float y1);
void rs_pf_select_graph(int size, int layer);
bool rs_seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags);
bool rs_pf_segment_hits_walls(const vector2 *a, const vector2 *b, int layer, int flags);
bool rs_pf_first_edge_crossing(const seg2d *seg, int layer, vector2 *hit, int *hit_layer);
int  rs_pf_trace_edge_crossings(const vector3 *pos, int layer, const vector3 *dest);
bool rs_segments_intersect_xz(const vector3 *a, const vector3 *b, const vector3 *c, const vector3 *d);
bool rs_pf_straight_walk_clear(const vector2 *a, int a_layer, const vector2 *b, int b_layer, int flags);
int  rs_seg2d_segment_intersect(const seg2d *a, const seg2d *b, vector2 *out);
void rs_seg2d_line_intersect(const seg2d *s, const seg2d *line, vector2 *out, float bias);
pf_bsp *rs_pf_bsp_node_find(pf_bsp *node, const vector2 *pt);
pf_bsp *rs_pf_bsp_find_cell(const vector3 *pos, int layer);
bool rs_pf_point_is_navigable(const vector3 *pos, int size, int layer);
int  rs_grid_hash_bucket(int x, int y, int w, int n);
int  rs_grid_linear_index(int x, int y, int w);
pf_grid_cell *rs_pf_grid_hash_find(int x, int y, pf_grid *grid);
bool rs_seg2d_intersect_params(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d, float *t, float *u);
int  rs_pf_grid_cells_in_box(const vector2 *pt, float half, pf_grid *grid);
int  rs_pf_grid_cells_along_segment(const vector2 *a, const vector2 *b, pf_grid *grid);
int  rs_pf_cells_along_segment(int layer, int size, const vector2 *a, const vector2 *b);
int  rs_pf_cells_in_box(int layer, int size, const vector2 *pt, float half);
int  rs_seg2d_point_near_middle(const vector2 *pt, const seg2d *s, float dist);
int  rs_pf_layer_from_edges(int layer_a, int layer_b, const vector3 *pos);
// Defined on the C++ side (modern/rust_pfgeom.cpp; the difftest has its own): the Rust's way to the avoidance unit.
bool rs_cb_avoid_segment_hits_prim(const avoid_obstacle *ob, const vector2 *a, const vector2 *b, float margin);
}

#endif
