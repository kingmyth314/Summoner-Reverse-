// engine/rust/visibility_states_rust.h - the Rust port, round 5 (docs/future/rust-port.md,
// src/rust/notes/visibility_states.md, 2026-12-15): the point visibility of the pathfinding graphs
// (game/pathfinding_visibility.cpp) and the boot, title and load-game states (game/unnamed_states_0x431870.cpp), also
// written in Rust (src/rust/pathfinding/src/visibility_states.rs), for the 64-bit player build only. Not original
// source. Used only with RUST_VISIBILITY_STATES (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_VISIBILITY_STATES each of the 25 ported functions sits in a window that renames its definition to
// cpp_<name> (free functions only: the shared window device, src/rust/notes/README.md); the calls inside the bodies
// keep the public names, which modern/rust_visibility_states.cpp defines. Left in C++ (not renamed): the static
// initialisers, constructors and destructors of the load-game screen's objects and of ccmd_us_open_demo, the
// ui_listbox destructor COMDAT, and loadgame_debug_hook (empty, no address of its own; the Rust leaves its calls out).
//
// The data stays C++'s. The visibility unit's records are #[repr(C)] mirrors in visibility_states.rs; the asserts
// below hold the 64-bit numbers, and the .rs carries the same ones.
#ifndef ENGINE_RUST_VISIBILITY_STATES_RUST_H
#define ENGINE_RUST_VISIBILITY_STATES_RUST_H

#include <stddef.h>
#include "engine/ai/pathfinding.h"
#include "engine/ai/pathfinding_visibility.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(vector2) == 8 && sizeof(seg2d) == 0x10 && sizeof(pf_edge) == 0x18 && offsetof(pf_edge, flags) == 0x10
              && offsetof(pf_edge, search_id) == 0x14,
              "visibility_states_rust: seg2d / pf_edge");
static_assert(sizeof(pf_vis_node) == 0x40 && offsetof(pf_vis_node, flags) == 8 && offsetof(pf_vis_node, layer) == 0xa
              && offsetof(pf_vis_node, links) == 0x10 && offsetof(pf_vis_node, edges) == 0x18
              && offsetof(pf_vis_node, next_open) == 0x28 && offsetof(pf_vis_node, parent) == 0x30
              && offsetof(pf_vis_node, g) == 0x38 && offsetof(pf_vis_node, f) == 0x3c,
              "visibility_states_rust: pf_vis_node");
static_assert(sizeof(pf_cell) == 0x30 && offsetof(pf_cell, edges) == 8 && offsetof(pf_cell, bounds) == 0x14
              && offsetof(pf_cell, next) == 0x28 && sizeof(pf_bsp) == 0x20 && offsetof(pf_bsp, data) == 8
              && offsetof(pf_bsp, front) == 0x10 && offsetof(pf_bsp, back) == 0x18,
              "visibility_states_rust: pf_cell / pf_bsp");
static_assert(sizeof(pf_graph) == 0x80 && offsetof(pf_graph, points) == 0x10 && offsetof(pf_graph, bsp) == 0x28
              && offsetof(pf_graph, cells) == 0x30,
              "visibility_states_rust: pf_graph");
static_assert(sizeof(pathvis_edge) == 0x38 && offsetof(pathvis_edge, dist) == 0x18 && offsetof(pathvis_edge, dx) == 0x1c
              && offsetof(pathvis_edge, dy) == 0x20 && offsetof(pathvis_edge, tag) == 0x24
              && offsetof(pathvis_edge, prev) == 0x28 && offsetof(pathvis_edge, next) == 0x30,
              "visibility_states_rust: pathvis_edge");
static_assert(sizeof(bool) == 1 && PF_MAX_LAYERS == 20 && PF_NUM_SIZES == 3 && PATHVIS_MAX_EDGES == 100
              && PATHVIS_MAX_PENDING == 50,
              "visibility_states_rust: constants");
#pragma clang diagnostic pop
#endif

class ui_window;
class ui_listbox;
class ui_button;
class ui_static;
class ui_listbox_entry;

// ---- The C++ reference bodies (the unit's definitions, renamed) ------------------------------------------------------
pf_vis_node *cpp_sort_points_clockwise(const vector2 *pt);
void cpp_make_initial_edge_tree(const vector2 *pt);
pathvis_edge *cpp_pathvis_add_edge_node();
void cpp_pathvis_edge_pool_init();
void cpp_pathvis_insert_sorted(pathvis_edge *e, int layer);
void cpp_add_or_remove_edge(pf_edge *edge, int layer, vector2 *pos);
void cpp_pathvis_free_edge_node(pathvis_edge *e);
void cpp_pathvis_insert_by_side(pathvis_edge *e, int layer);
int  cpp_do_single_vis_check(pf_vis_node *from, pf_vis_node *to, bool all);
void cpp_determine_point_visibility(const vector2 *pt, int layer);
bool cpp_pathvis_bsp_contains(const vector2 *pt, pf_bsp *node);

void cpp_game_change_level(const char *filename, void *arg);
void cpp_cmd_us_open_demo();
void cpp_state_boot_enter();
void cpp_build_stamp_show();
void cpp_state_boot_leave();
void cpp_state_boot_frame();
void cpp_state_title_enter();
void cpp_state_title_frame();
void cpp_state_loadgame_enter();
bool cpp_loadgame_level_list_cb(int event, int value);
bool cpp_loadgame_list_dblclick_cb(int event, int value);
bool cpp_loadgame_load_cb(int event, int value);
void cpp_state_loadgame_frame();
void cpp_state_loadgame_leave();

// The states unit's objects and flags (game/unnamed_states_0x431870.cpp; no header declares them).
extern ui_window loadgame_window;
extern ui_listbox loadgame_level_listbox, loadgame_save_listbox;
extern ui_static loadgame_title_static;
extern ui_button loadgame_load_button, loadgame_cancel_button;
extern int build_stamp_pending;
extern bool game_change_level_early;
extern bool US_open_demo;

// ---- The Rust exports (src/rust/pathfinding/src/visibility_states.rs) -------------------------------------------------
// The counters: one per function in the order of the glue's F_* list, then the event counters.
#define RS_VS_FN_COUNT 25
#define RS_VS_EV_PENDING_OVER 25     // determine_point_visibility: a 51st or later point on one sweep ray (C++: pending[50+])
#define RS_VS_EV_PENDING_DROP 26     // ... beyond the Rust's own 1024 (not stored)
#define RS_VS_EV_BSP_TYPE 27         // pathvis_bsp_contains: a node of an unknown type (both sides loop for ever)
#define RS_VS_COUNT 28
extern "C" {
extern unsigned long long rs_visibility_states_counters[RS_VS_COUNT];
pf_vis_node *rs_visibility_states_sort_points_clockwise(const vector2 *pt);
void rs_visibility_states_make_initial_edge_tree(const vector2 *pt);
pathvis_edge *rs_visibility_states_pathvis_add_edge_node();
void rs_visibility_states_pathvis_edge_pool_init();
void rs_visibility_states_pathvis_insert_sorted(pathvis_edge *e, int layer);
void rs_visibility_states_add_or_remove_edge(pf_edge *edge, int layer, vector2 *pos);
void rs_visibility_states_pathvis_free_edge_node(pathvis_edge *e);
void rs_visibility_states_pathvis_insert_by_side(pathvis_edge *e, int layer);
int  rs_visibility_states_do_single_vis_check(pf_vis_node *from, pf_vis_node *to, bool all);
void rs_visibility_states_determine_point_visibility(const vector2 *pt, int layer);
bool rs_visibility_states_pathvis_bsp_contains(const vector2 *pt, pf_bsp *node);

void rs_visibility_states_game_change_level(const char *filename, void *arg);
void rs_visibility_states_cmd_us_open_demo();
void rs_visibility_states_state_boot_enter();
void rs_visibility_states_build_stamp_show();
void rs_visibility_states_state_boot_leave();
void rs_visibility_states_state_boot_frame();
void rs_visibility_states_state_title_enter();
void rs_visibility_states_state_title_frame();
void rs_visibility_states_state_loadgame_enter();
bool rs_visibility_states_loadgame_level_list_cb(int event, int value);
bool rs_visibility_states_loadgame_list_dblclick_cb(int event, int value);
bool rs_visibility_states_loadgame_load_cb(int event, int value);
void rs_visibility_states_state_loadgame_frame();
void rs_visibility_states_state_loadgame_leave();
}

#endif
