// engine/rust/automap_rust.h - the Rust port, round 9, module automap (docs/future/rust-port.md, src/rust/notes/automap.md,
// 2026-12-17): the map screen (screen 3, game/new_automap.cpp, Sum.exe 0x401e80-0x404871) and the world map markers, the
// map labels, corners and reveal grid and game states 7 and 9 (game/unnamed_worldmap_automap_0x42f1e0.cpp, 0x42f1e0-
// 0x430baf) also written in Rust (src/rust/pathfinding/src/automap.rs), for the 64-bit player build only. Not original
// source. Used only with RUST_AUTOMAP (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_AUTOMAP each of the 64 ported functions sits in a window that renames its definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_automap.cpp defines (forwarding to the Rust export
// rs_automap_<name>, or with RUST_AUTOMAP_CHECK running both sides for the compared calls). The units' data stays C++'s;
// the Rust reads it by its plain names. Everything the Rust calls in other C++ goes through the glue's extern "C" shims
// automap_cb_*. Left in C++: automap_labels_parse_table and automap_labels_save (TextFile / File locals with
// destructors); not ported: pxo_read_login, pxo_login_step (multiplayer only).
#ifndef ENGINE_RUST_AUTOMAP_RUST_H
#define ENGINE_RUST_AUTOMAP_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/math/vector.h"
#include "summoner/automap.h"
#include "summoner/interface/interface.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"

#ifdef _WIN64
// The layouts the Rust mirrors (automap.rs asserts the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "automap_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "automap_rust: ui_button_state");
static_assert(sizeof(automap_label) == 0x30 && offsetof(automap_label, x) == 4 && offsetof(automap_label, layer) == 0xc
              && offsetof(automap_label, text) == 0x10, "automap_rust: automap_label");
static_assert(sizeof(worldmap_location) == 0x38 && offsetof(worldmap_location, nav) == 8
              && offsetof(worldmap_location, scale) == 0x10 && offsetof(worldmap_location, x) == 0x18
              && offsetof(worldmap_location, label_x) == 0x20 && offsetof(worldmap_location, label_w) == 0x28
              && offsetof(worldmap_location, name) == 0x30, "automap_rust: worldmap_location");
static_assert(sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, sx) == 0xc && offsetof(gr_vertex, flags) == 0x19,
              "automap_rust: gr_vertex");
static_assert(sizeof(vector3) == 12 && sizeof(Color) == 4 && sizeof(gr::Mode) == 4, "automap_rust: vector3, Color, Mode");
#endif

// The C++ reference bodies (the units compiled with RUST_AUTOMAP).
void cpp_automap_load_bitmaps();
void cpp_automap_init();
void cpp_automap_leave();
void cpp_automap_select_label(int index);
void cpp_automap_center_on_player();
void cpp_automap_labels_update_positions();
void cpp_automap_show_player_layer();
void cpp_automap_set_layer(int layer);
void cpp_automap_update_layer_buttons();
int  cpp_automap_frame(int key);
int  cpp_automap_handle_click(int key);
bool cpp_automap_map_point_revealed(int x, int y, bool scaled);
void cpp_automap_update_buttons();
void cpp_automap_button_action(int id);
void cpp_automap_layer_down();
void cpp_automap_layer_up();
void cpp_automap_drag_scroll();
void cpp_automap_add_label_at_mouse();
bool cpp_automap_mouse_to_map_cell(int *out_x, int *out_y, int mx, int my);
void cpp_automap_map_to_world(float *out_x, float *out_z, int mx, int my);
int  cpp_automap_label_text_input(int key);
void cpp_automap_label_box_hover();
void cpp_automap_labels_hover();
void cpp_automap_draw();
void cpp_automap_draw_map();
void cpp_automap_draw_label(int index);
void cpp_automap_draw_title();
int  cpp_automap_get_panel_width();
bool cpp_automap_mouse_in_panel(int x, int y);
void cpp_cmd_map_mask();
void cpp_cmd_map_grid();
void cpp_cmd_show_coordinates();
void cpp_cmd_reset_map_labels();
void cpp_pxo_login_reset();
void cpp_worldmap_load_overlay();
void cpp_worldmap_init_locations();
int  cpp_worldmap_frame(int key);
float cpp_worldmap_marker_scale_for_distance(float dist);
float cpp_worldmap_marker_screen_angle(const gr_vertex *v);
void cpp_worldmap_marker_place_on_edge(worldmap_location *loc);
void cpp_worldmap_marker_clamp_to_edge(worldmap_location *loc);
void cpp_worldmap_center_label(worldmap_location *loc, const gr_vertex *v);
void cpp_worldmap_draw_locations();
void cpp_worldmap_draw_location(worldmap_location *loc);
void cpp_automap_clear_all();
void cpp_automap_find_map_corners();
void cpp_automap_reveal_around_party();
void cpp_automap_world_to_map(float *out_x, float *out_y, float x, float z);
void cpp_automap_get_world_scale(float *out_x, float *out_z);
void cpp_automap_world_to_reveal_cell(int *out_x, int *out_y, float x, float z);
int  cpp_automap_has_map_corners();
int  cpp_automap_is_cell_revealed(int level, int layer, int x, int y);
void cpp_automap_reveal_cell(int level, int layer, int x, int y, bool value);
int  cpp_automap_layer_map_index(int layer);
int  cpp_automap_label_alloc();
void cpp_automap_label_delete(int index);
void cpp_automap_labels_clear();
int  cpp_automap_labels_reset_default();
void cpp_cmd_save_map_labels();
void cpp_state_debug_help_enter();
void cpp_state7_leave();
void cpp_state7_frame();
void cpp_state_credits_enter();
void cpp_state_credits_frame();

// The public names no header declares (the interface manager declares it locally).
void automap_leave();

// The function slots of the counters (the order of automap.rs's C_* constants), then the event slots.
enum {
    RS_AUTOMAP_LOAD_BITMAPS, RS_AUTOMAP_INIT, RS_AUTOMAP_LEAVE, RS_AUTOMAP_SELECT_LABEL, RS_AUTOMAP_CENTER_ON_PLAYER,
    RS_AUTOMAP_LABELS_UPDATE_POSITIONS, RS_AUTOMAP_SHOW_PLAYER_LAYER, RS_AUTOMAP_SET_LAYER, RS_AUTOMAP_UPDATE_LAYER_BUTTONS,
    RS_AUTOMAP_FRAME, RS_AUTOMAP_HANDLE_CLICK, RS_AUTOMAP_MAP_POINT_REVEALED, RS_AUTOMAP_UPDATE_BUTTONS,
    RS_AUTOMAP_BUTTON_ACTION, RS_AUTOMAP_LAYER_DOWN, RS_AUTOMAP_LAYER_UP, RS_AUTOMAP_DRAG_SCROLL,
    RS_AUTOMAP_ADD_LABEL_AT_MOUSE, RS_AUTOMAP_MOUSE_TO_MAP_CELL, RS_AUTOMAP_MAP_TO_WORLD, RS_AUTOMAP_LABEL_TEXT_INPUT,
    RS_AUTOMAP_LABEL_BOX_HOVER, RS_AUTOMAP_LABELS_HOVER, RS_AUTOMAP_DRAW, RS_AUTOMAP_DRAW_MAP, RS_AUTOMAP_DRAW_LABEL,
    RS_AUTOMAP_DRAW_TITLE, RS_AUTOMAP_GET_PANEL_WIDTH, RS_AUTOMAP_MOUSE_IN_PANEL, RS_CMD_MAP_MASK, RS_CMD_MAP_GRID,
    RS_CMD_SHOW_COORDINATES, RS_CMD_RESET_MAP_LABELS,
    RS_PXO_LOGIN_RESET, RS_WORLDMAP_LOAD_OVERLAY, RS_WORLDMAP_INIT_LOCATIONS, RS_WORLDMAP_FRAME,
    RS_WORLDMAP_MARKER_SCALE_FOR_DISTANCE, RS_WORLDMAP_MARKER_SCREEN_ANGLE, RS_WORLDMAP_MARKER_PLACE_ON_EDGE,
    RS_WORLDMAP_MARKER_CLAMP_TO_EDGE, RS_WORLDMAP_CENTER_LABEL, RS_WORLDMAP_DRAW_LOCATIONS, RS_WORLDMAP_DRAW_LOCATION,
    RS_AUTOMAP_CLEAR_ALL, RS_AUTOMAP_FIND_MAP_CORNERS, RS_AUTOMAP_REVEAL_AROUND_PARTY, RS_AUTOMAP_WORLD_TO_MAP,
    RS_AUTOMAP_GET_WORLD_SCALE, RS_AUTOMAP_WORLD_TO_REVEAL_CELL, RS_AUTOMAP_HAS_MAP_CORNERS, RS_AUTOMAP_IS_CELL_REVEALED,
    RS_AUTOMAP_REVEAL_CELL, RS_AUTOMAP_LAYER_MAP_INDEX, RS_AUTOMAP_LABEL_ALLOC, RS_AUTOMAP_LABEL_DELETE,
    RS_AUTOMAP_LABELS_CLEAR, RS_AUTOMAP_LABELS_RESET_DEFAULT, RS_CMD_SAVE_MAP_LABELS, RS_STATE_DEBUG_HELP_ENTER,
    RS_STATE7_LEAVE, RS_STATE7_FRAME, RS_STATE_CREDITS_ENTER, RS_STATE_CREDITS_FRAME,
    RS_AUTOMAP_COUNT
};

extern "C" {
extern unsigned long long rs_automap_counters[RS_AUTOMAP_COUNT];
extern int rs_automap_fault;
void rs_automap_load_bitmaps();
void rs_automap_init();
void rs_automap_leave();
void rs_automap_select_label(int index);
void rs_automap_center_on_player();
void rs_automap_labels_update_positions();
void rs_automap_show_player_layer();
void rs_automap_set_layer(int layer);
void rs_automap_update_layer_buttons();
int  rs_automap_frame(int key);
int  rs_automap_handle_click(int key);
bool rs_automap_map_point_revealed(int x, int y, bool scaled);
void rs_automap_update_buttons();
void rs_automap_button_action(int id);
void rs_automap_layer_down();
void rs_automap_layer_up();
void rs_automap_drag_scroll();
void rs_automap_add_label_at_mouse();
bool rs_automap_mouse_to_map_cell(int *out_x, int *out_y, int mx, int my);
void rs_automap_map_to_world(float *out_x, float *out_z, int mx, int my);
int  rs_automap_label_text_input(int key);
void rs_automap_label_box_hover();
void rs_automap_labels_hover();
void rs_automap_draw();
void rs_automap_draw_map();
void rs_automap_draw_label(int index);
void rs_automap_draw_title();
int  rs_automap_get_panel_width();
bool rs_automap_mouse_in_panel(int x, int y);
void rs_automap_cmd_map_mask();
void rs_automap_cmd_map_grid();
void rs_automap_cmd_show_coordinates();
void rs_automap_cmd_reset_map_labels();
void rs_automap_pxo_login_reset();
void rs_automap_worldmap_load_overlay();
void rs_automap_worldmap_init_locations();
int  rs_automap_worldmap_frame(int key);
float rs_automap_worldmap_marker_scale_for_distance(float dist);
float rs_automap_worldmap_marker_screen_angle(const gr_vertex *v);
void rs_automap_worldmap_marker_place_on_edge(worldmap_location *loc);
void rs_automap_worldmap_marker_clamp_to_edge(worldmap_location *loc);
void rs_automap_worldmap_center_label(worldmap_location *loc, const gr_vertex *v);
void rs_automap_worldmap_draw_locations();
void rs_automap_worldmap_draw_location(worldmap_location *loc);
void rs_automap_clear_all();
void rs_automap_find_map_corners();
void rs_automap_reveal_around_party();
void rs_automap_world_to_map(float *out_x, float *out_y, float x, float z);
void rs_automap_get_world_scale(float *out_x, float *out_z);
void rs_automap_world_to_reveal_cell(int *out_x, int *out_y, float x, float z);
int  rs_automap_has_map_corners();
int  rs_automap_is_cell_revealed(int level, int layer, int x, int y);
void rs_automap_reveal_cell(int level, int layer, int x, int y, bool value);
int  rs_automap_layer_map_index(int layer);
int  rs_automap_label_alloc();
void rs_automap_label_delete(int index);
void rs_automap_labels_clear();
int  rs_automap_labels_reset_default();
void rs_automap_cmd_save_map_labels();
void rs_automap_state_debug_help_enter();
void rs_automap_state7_leave();
void rs_automap_state7_frame();
void rs_automap_state_credits_enter();
void rs_automap_state_credits_frame();
}

#endif
