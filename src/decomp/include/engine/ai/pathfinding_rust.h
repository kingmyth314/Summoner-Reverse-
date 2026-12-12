// engine/ai/pathfinding_rust.h - the Rust port's second module (docs/future/rust-port.md, 2026-12-12): the runtime
// part of the pathfinding unit (game/pathfinding.cpp) also written in Rust (src/rust/pathfinding, module search), for
// the 64-bit player build only. Not original source. Used only with RUST_PATHFINDING (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//
// With RUST_PATHFINDING each of the 24 ported functions of game/pathfinding.cpp sits in a window that renames its
// definition to cpp_<name> (the calls inside the bodies keep the public names), and modern/rust_pathfinding.cpp defines
// the public names: each forwards to the Rust export rs_<name>, or with RUST_PATHFINDING_CHECK runs both and compares
// (experimental.log). ai_path_node_create_b / ai_path_node_create take their vector by value in C++; the Rust exports
// take a pointer to that copy.
//
// The globals stay C++'s; the Rust reaches them by their plain names (MinGW does not mangle variables of the global
// namespace). The C++ functions the Rust calls (doors, the avoidance unit, the visibility sweep, the timer, the debug
// hook, the pool's message) go through the extern "C" shims rs_cb_* defined in modern/rust_pathfinding.cpp.
#ifndef ENGINE_AI_PATHFINDING_RUST_H
#define ENGINE_AI_PATHFINDING_RUST_H

#include <stddef.h>
#include "engine/ai/pfgeom_rust.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"

// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/search.rs has the same numbers).
#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(pf_vis_node) == 64 && offsetof(pf_vis_node, flags) == 8 && offsetof(pf_vis_node, links) == 16
              && offsetof(pf_vis_node, next_open) == 40 && offsetof(pf_vis_node, parent) == 48
              && offsetof(pf_vis_node, g) == 56 && offsetof(pf_vis_node, f) == 60, "pathfinding_rust: pf_vis_node");
static_assert(sizeof(ai_path) == 48 && offsetof(ai_path, dir) == 16 && offsetof(ai_path, cost) == 28
              && offsetof(ai_path, flags) == 32 && offsetof(ai_path, next) == 40, "pathfinding_rust: ai_path");
static_assert(sizeof(pf_sweep) == 96 && offsetof(pf_sweep, wall) == 40 && offsetof(pf_sweep, hit_wall) == 48
              && offsetof(pf_sweep, t) == 72 && offsetof(pf_sweep, hit_corner) == 80 && offsetof(pf_sweep, last_corner) == 88,
              "pathfinding_rust: pf_sweep");
static_assert(sizeof(pf_search_seg) == 32 && offsetof(pf_search_seg, blocked) == 16 && offsetof(pf_search_seg, cost) == 24,
              "pathfinding_rust: pf_search_seg");
static_assert(sizeof(pf_layer_list) == 16, "pathfinding_rust: pf_layer_list");
static_assert(sizeof(avoid_seg_ref) == 32 && sizeof(avoid_corner) == 96 && offsetof(avoid_corner, node) == 24,
              "pathfinding_rust: avoid_seg_ref / avoid_corner");
static_assert(sizeof(avoid_seglist) == 3880 && offsetof(avoid_seglist, segs) == 24 && offsetof(avoid_seglist, corners) == 984
              && offsetof(avoid_seglist, bounds) == 3864, "pathfinding_rust: avoid_seglist");
static_assert(sizeof(avoid_poly) == 276 && offsetof(avoid_poly, bounds) == 260, "pathfinding_rust: avoid_poly");
static_assert(sizeof(avoid_spline) == 12 && sizeof(avoid_spline_point) == 48 && offsetof(avoid_spline_point, wall) == 8,
              "pathfinding_rust: avoid_spline(_point)");
static_assert(sizeof(bool) == 1, "pathfinding_rust: Precalc_vis_method is a u8 in Rust");
#pragma clang diagnostic pop
#endif

// The unit's sweep helpers, which no header declares (game/pathfinding.cpp declares them for itself).
bool pf_sweep_test_wall(pf_sweep *s);
void pf_wall_normal(pf_edge *wall, vector2 *out);
void pf_sweep_record_hit(pf_sweep *s, float *t, pf_edge *wall, vector2 *pt, int *kind, vector2 **corner);
bool pf_sweep_segment(pf_sweep *s);

// The C++ reference bodies (game/pathfinding.cpp under RUST_PATHFINDING).
int  cpp_pf_next_search_id();
void cpp_seg2d_closest_point(vector2 *p, const seg2d *s, vector2 *out);
bool cpp_pf_door_index_is_open(int door, float fraction);
bool cpp_pf_sweep_test_wall(pf_sweep *s);
void cpp_pf_wall_normal(pf_edge *wall, vector2 *out);
void cpp_pf_sweep_record_hit(pf_sweep *s, float *t, pf_edge *wall, vector2 *pt, int *kind, vector2 **corner);
bool cpp_pf_sweep_segment(pf_sweep *s);
bool cpp_pf_slide_move(const vector3 *from, const vector3 *to, vector3 *out, int size, int layer);
bool cpp_pf_check_direct_walk(const vector3 *from, const vector3 *to, int layer, int size, const float *max_len);
bool cpp_pf_find_nearest_navigable_point(vector3 *pos, int size, int layer);
bool cpp_pf_find_cell_crossing(vector2 *out, vector2 *from, vector2 *to);
int  cpp_pf_mark_nodes_visible_from_point(const vector2 *pt, int layer, int walk_flags);
void cpp_pf_compute_endpoint_visibility(const vector2 *start, int start_layer, const vector2 *end, int end_layer);
ai_path *cpp_ai_path_smooth(ai_path *path, const vector3 *start, int start_layer);
bool cpp_pf_add_avoidance_nodes(pf_search_seg *s);
ai_path *cpp_pf_graph_search(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
ai_path *cpp_ai_path_find(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
ai_path *cpp_ai_path_alloc_node();
ai_path *cpp_ai_path_node_create_b(vector3 pos, int layer, ai_path *next);
ai_path *cpp_ai_path_node_create(vector2 pos, int layer, ai_path *next);
void cpp_ai_path_free_node(ai_path *node);
ai_path *cpp_ai_path_pop_node(ai_path *node);
void cpp_ai_path_free(ai_path *path);
int  cpp_pf_node_index(const vector2 *node);

// The Rust exports (src/rust/pathfinding/src/search.rs).
extern "C" {
int  rs_pf_next_search_id();
void rs_seg2d_closest_point(vector2 *p, const seg2d *s, vector2 *out);
bool rs_pf_door_index_is_open(int door, float fraction);
bool rs_pf_sweep_test_wall(pf_sweep *s);
void rs_pf_wall_normal(const pf_edge *wall, vector2 *out);
void rs_pf_sweep_record_hit(const pf_sweep *s, float *t, pf_edge *wall, vector2 *pt, int *kind, vector2 **corner);
bool rs_pf_sweep_segment(pf_sweep *s);
bool rs_pf_slide_move(const vector3 *from, const vector3 *to, vector3 *out, int size, int layer);
bool rs_pf_check_direct_walk(const vector3 *from, const vector3 *to, int layer, int size, const float *max_len);
bool rs_pf_find_nearest_navigable_point(vector3 *pos, int size, int layer);
bool rs_pf_find_cell_crossing(vector2 *out, vector2 *from, vector2 *to);
int  rs_pf_mark_nodes_visible_from_point(const vector2 *pt, int layer, int walk_flags);
void rs_pf_compute_endpoint_visibility(const vector2 *start, int start_layer, const vector2 *end, int end_layer);
ai_path *rs_ai_path_smooth(ai_path *path, const vector3 *start, int start_layer);
bool rs_pf_add_avoidance_nodes(pf_search_seg *s);
ai_path *rs_pf_graph_search(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
ai_path *rs_ai_path_find(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost_bias);
ai_path *rs_ai_path_alloc_node();
ai_path *rs_ai_path_node_create_b(const vector3 *pos, int layer, ai_path *next);
ai_path *rs_ai_path_node_create(const vector2 *pos, int layer, ai_path *next);
void rs_ai_path_free_node(ai_path *node);
ai_path *rs_ai_path_pop_node(ai_path *node);
void rs_ai_path_free(ai_path *path);
int  rs_pf_node_index(const vector2 *node);

// The Rust's call counters, in the order above, then the two reads of values the original leaves uninitialised
// (pf_sweep_test_wall's u on a parallel wall; pf_graph_search's goal_entry / goal_node flags and layer).
#define RS_PF_COUNTERS 26
extern unsigned long long rs_pathfinding_counters[RS_PF_COUNTERS];

// Defined on the C++ side (modern/rust_pathfinding.cpp): the Rust's way to C++ code that is not ported.
int  rs_cb_num_doors();
bool rs_cb_door_is_open(int door, float fraction);
avoid_spline *rs_cb_avoid_spline_get(int i);
avoid_spline_point *rs_cb_avoid_spline_point_get(int i);
avoid_poly *rs_cb_avoid_poly_get(avoid_seglist *sl);
bool rs_cb_rect2d_overlap(const rect2d *a, const rect2d *b);
void rs_cb_avoid_prim_from_segment(avoid_prim *out, const vector2 *a, const vector2 *b);
bool rs_cb_avoid_prim_overlap(const avoid_obstacle *a, const avoid_prim *b, float margin);
float rs_cb_avoid_poly_add_search_nodes(const avoid_prim *seg, const avoid_obstacle *ob);
void rs_cb_determine_point_visibility(const vector2 *pt, int layer);
void rs_cb_pf_debug_search_step(float sx, float sy, float gx, float gy, pf_vis_node *to, pf_vis_node *from, int unused, float range);
int  rs_cb_timer_get(int scale);
void rs_cb_path_pool_empty();
}

// modern/rust_pathfinding.cpp: the counters' report (every 5 s from exp_frame_end, once at exit), and in the check
// build the recorder's level hook (exp_level_loaded).
void rust_pathfinding_frame();
void rust_pathfinding_level_loaded();

// The globals the recorder writes and tools/pathfinding-replay.mjs restores (by name; X(name) for each). The ported
// code reads these (and writes some); pointers inside them are relocated by the replay.
#define PF_REC_GLOBALS(X) \
    X(pf_layer_links) X(pf_layer_lists) X(pf_graphs) X(pf_nodes) X(pf_edges) X(pf_edge_count) X(pf_node_count) \
    X(pf_walls) X(pf_wall_count) X(pf_border_edges) X(pf_border_edge_count) X(pf_word_pool) X(pf_cell_pool) \
    X(pf_vis_node_pool) X(pf_link_pool) X(pf_bsp_pool) X(pf_grid_row_pool) X(pf_grid_cell_pool) X(pf_edge_ref_pool) \
    X(pf_dword_pool) X(pf_bounds) X(pf_mem_size) X(pf_debug_mode)
#define PF_REC_AVOID_GLOBALS(X) \
    X(avoid_obstacles) X(avoid_obstacle_counts) X(avoid_obstacle_counts_b) X(avoid_polys) X(avoid_seglists) \
    X(avoid_splines) X(avoid_spline_points) X(avoid_spline_point_counts) X(avoid_link_blocks)
// The unit's globals that no header declares (game/pathfinding.cpp, avoidance unit).
extern int pf_mem_size;
extern int pf_search_id;
extern int pf_search_insertions;
extern ai_path ai_path_nodes[AI_PATH_MAX_NODES];
extern short *pf_word_pool;
extern pf_cell *pf_cell_pool;
extern pf_vis_node *pf_vis_node_pool;
extern pf_vis_node **pf_link_pool;
extern pf_bsp *pf_bsp_pool;
extern pf_grid_row *pf_grid_row_pool;
extern pf_grid_cell *pf_grid_cell_pool;
extern pf_edge **pf_edge_ref_pool;
extern int *pf_dword_pool;
extern avoid_link_block avoid_link_blocks[AVOID_NUM_LINK_BLOCKS];

#ifdef RUST_PATHFINDING_CHECK
// The differences found since the start (the replay's exit code).
unsigned long long rust_pathfinding_differences();
// Closes the record file; recording stays off afterwards (the replay's round trip).
void rust_pathfinding_record_stop();
#endif

// The recorder's file (rust_pathfinding.rec, [Debug] RustRecord=1; read by tools/pathfinding-replay.mjs): "PFREC001",
// then chunks of a 4-byte tag, a 4-byte length and the payload. WRLD, REGN.., WEND: a level's graph (the heap blob
// "blob", then the globals of PF_REC_GLOBALS by name); AVOD, REGN.., AEND: the avoidance tables (PF_REC_AVOID_GLOBALS);
// CALL: rec_call_t, path_n rec_path_t, ndoors rec_door_t; NOGR: a level without a recordable graph.
enum { REC_FIND = 1, REC_DIRECT_WALK = 2, REC_SLIDE = 3, REC_NEAREST = 4 };
// A region: name (32 bytes), original address, size, bytes.
struct rec_region_hdr { char name[32]; unsigned long long addr, size; };
// One call: what the replay needs to run it again, and the game's (C++) result.
struct rec_call_t {
    int fn, precalc, search_id, door_count;   // door_count: num_doors at entry
    int cur_size, cur_layer;
    unsigned long long cur_graph;
    float denom, cross, param;
    vector3 a, b;          // from, to (ai_path_find / direct walk / slide); pos (nearest: a)
    int i0, i1, i2;        // layers and size, in the function's argument order
    float f0;              // cost_bias / *max_len
    // the C++ result
    int ret;
    vector3 out;           // to (find), out (slide), pos (nearest)
    int path_n;
    int ndoors;
    int pool_free;         // nodes on ai_path_free_list at entry (in the game, characters keep their paths in the pool)
};
struct rec_door_t { int door; float fraction; int open; };
struct rec_path_t { vector3 pos; int layer, flags; };

#endif
