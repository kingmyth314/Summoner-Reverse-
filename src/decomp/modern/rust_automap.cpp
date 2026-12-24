// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module automap (the automaps:
// game/new_automap.cpp, the map screen 3, and game/unnamed_worldmap_automap_0x42f1e0.cpp, the world map markers, the map
// labels / corners / reveal grid, the console commands and game states 7 and 9) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_AUTOMAP. Not original code. Notes: src/rust/notes/automap.md.
//
// The public names of the 64 ported functions are defined here (the units' own bodies are cpp_<name> under RUST_AUTOMAP,
// include/engine/rust/automap_rust.h). --rust: each forwards to the Rust export rs_automap_<name>. Check build
// (--rust-check), the outermost call only (the depth guard):
// - compared (Rust first on a snapshot of both units' .bss / .data, the savegame's map label section and, for the reveal
//   functions, the savegame blocks of the levels they can write (the level and its twin; every level for
//   automap_clear_all); the snapshot written back, the C++, results, out-parameters and bytes compared; the game keeps
//   the C++'s): every state function of both units, and these when the call cannot act on the world:
//     automap_handle_click: no Esc / M / C / I / R / S key (they open or close screens and play a sound);
//     automap_update_buttons: no release over a lit button (automap_button_action plays a sound);
//     automap_frame: no dispatch to either of those that could act (the same predicates by mouse mode);
//     worldmap_frame: not key L (it plays a sound).
//   The predictions use only the pure queries the functions call themselves (point_in_rect, mouse_is_down).
// - trace-only (they load bitmaps or files, print to the console or stdout, open screens, play sounds, change the game
//   state, or draw): automap_load_bitmaps, automap_button_action, the draws, the five console commands,
//   worldmap_load_overlay, worldmap_draw_locations / _location, automap_find_map_corners, state7_frame and the two
//   credits states.
// No function of the units draws a random number. Differences go to experimental.log ("rust automap: <name> differs
// ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// The planted faults (acceptance only, as status' RustStatusFault): the glue reads [Debug] RustAutomapFault at the first
// frame into the Rust's rs_automap_fault (1 / 3 state faults, 2 / 4 draw faults: automap.rs; 0 or absent in every
// normal run) and logs "PLANTED FAULT". Set it only through a scenario's #ini line. The C++ has no fault.
#ifdef RUST_AUTOMAP
#ifndef RUST_AUTOMAP_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/automap.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/console.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_automap.h"
#include "summoner/player/player.h"
#include "summoner/automap.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"
#include "engine/gamesound/gamesound.h"
#include "engine/camera/camera.h"
#include "engine/objects/living_entity.h"
#include "engine/rendering/levelrender.h"
#include "summoner/gameplay.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "levelscripts/savegame.h"
#include "engine/rust/automap_rust.h"
#define RG_SNAP_BYTES (512 * 1024)
#define RG_SNAP_RANGES 160
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // Under FIXED_BUILD, the gr_* draws and the clip calls are the widescreen wrappers, as in the units; keep it last

// The units' variables no header declares.
extern int automap_label_w, automap_label_h, automap_saved_scroll_x, automap_saved_scroll_y, automap_label_edit_mode;
extern int automap_layer_w, automap_layer_h, automap_mouse_mode, automap_mask_bm, automap_drag_start_mouse_x;
extern int automap_drag_start_mouse_y, automap_scroll_x, automap_scroll_y, automap_mask_tile_w, automap_mask_tile_h;
extern int automap_pressed_button, automap_label_bm_w, automap_label_bm_h, automap_selected_label, automap_hover_label;
extern int automap_you_are_here_w, automap_you_are_here_h, automap_mask_w, automap_mask_h, automap_label_box_x;
extern int automap_label_box_y, automap_drag_start_scroll_x, automap_drag_start_scroll_y, automap_label_bm;
extern int automap_you_are_here_bm, automap_layer, automap_camera_bm, automap_camera_bm_w, automap_camera_bm_h;
extern float automap_scale_x, automap_scale_y, automap_mask_scale;
extern bool automap_centered, automap_label_cursor_on, automap_on_player_layer, automap_label_editing;
extern char automap_label_text[0x120];
extern RealtimeTimer automap_label_blink_timer;
extern Color automap_label_type_colors[2];
extern int automap_label_screen_pos[AUTOMAP_MAX_LABELS][2];
extern ui_button_state automap_buttons[9];
extern const ui_button_def automap_button_defs[9];
extern int worldmap_overlay_w, worldmap_overlay_h;

static const char *const fn_names[RS_AUTOMAP_COUNT] = {
    "automap_load_bitmaps", "automap_init", "automap_leave", "automap_select_label", "automap_center_on_player",
    "automap_labels_update_positions", "automap_show_player_layer", "automap_set_layer", "automap_update_layer_buttons",
    "automap_frame", "automap_handle_click", "automap_map_point_revealed", "automap_update_buttons",
    "automap_button_action", "automap_layer_down", "automap_layer_up", "automap_drag_scroll",
    "automap_add_label_at_mouse", "automap_mouse_to_map_cell", "automap_map_to_world", "automap_label_text_input",
    "automap_label_box_hover", "automap_labels_hover", "automap_draw", "automap_draw_map", "automap_draw_label",
    "automap_draw_title", "automap_get_panel_width", "automap_mouse_in_panel", "cmd_map_mask", "cmd_map_grid",
    "cmd_show_coordinates", "cmd_reset_map_labels",
    "pxo_login_reset", "worldmap_load_overlay", "worldmap_init_locations", "worldmap_frame",
    "worldmap_marker_scale_for_distance", "worldmap_marker_screen_angle", "worldmap_marker_place_on_edge",
    "worldmap_marker_clamp_to_edge", "worldmap_center_label", "worldmap_draw_locations", "worldmap_draw_location",
    "automap_clear_all", "automap_find_map_corners", "automap_reveal_around_party", "automap_world_to_map",
    "automap_get_world_scale", "automap_world_to_reveal_cell", "automap_has_map_corners", "automap_is_cell_revealed",
    "automap_reveal_cell", "automap_layer_map_index", "automap_label_alloc", "automap_label_delete",
    "automap_labels_clear", "automap_labels_reset_default", "cmd_save_map_labels", "state_debug_help_enter",
    "state7_leave", "state7_frame", "state_credits_enter", "state_credits_frame",
};
// 1 = compared (frame, handle_click, update_buttons, worldmap_frame only for the calls that cannot act; above).
static const unsigned char fn_checked[RS_AUTOMAP_COUNT] = {
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0,
    1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0,
};
RG_COUNTERS(RS_AUTOMAP_COUNT);
RG_MODULE(M, "automap", RS_AUTOMAP_COUNT, fn_names, rs_automap_counters, fn_checked);
#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#endif
#ifdef RUST_AUTOMAP_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifdef FIXED_BUILD
static void report(const char *when) { rg_report(&M, &fmt, check, when, NULL); }
static void report_at_exit() { report("at exit"); }

void rust_automap_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_automap_fault = exp_ini_int("Debug", "RustAutomapFault", 0);
        if (rs_automap_fault)
            exp_log("rust automap: PLANTED FAULT %d ([Debug] RustAutomapFault): a test run, not a game", rs_automap_fault);
        exp_log("rust automap: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_automap_level_loaded() {}
#endif

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------

static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}
static Character *C(void *c) { return (Character *)c; }

extern "C" {
// Accessors.
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *automap_cb_cur_character() { return cur_character; }
vector3 *automap_cb_char_pos(void *c) { return &C(c)->pos; }
int automap_cb_char_layer(void *c) { return C(c)->layer; }
unsigned automap_cb_char_flags(void *c) { return C(c)->flags; }
void *automap_cb_char_live_next(void *c) { return C(c)->live_next; }
void *automap_cb_living_list_head() { return &living_list; }
#endif
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *automap_cb_char_get_name(void *c) { return C(c)->get_name(); }
void automap_cb_char_get_display_name(void *c, char *buf) { C(c)->get_display_name(buf); }
#endif
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *automap_cb_char_start_nav(void *c) { return C(c)->start_navpoint; }
vector3 *automap_cb_nav_pos(void *nav) { return &((navpoint *)nav)->pos; }
int automap_cb_nav_layer(void *nav) { return ((navpoint *)nav)->layer; }
void *automap_cb_party_head() { return &party_list; }
void *automap_cb_player_next(void *p) { return ((Player *)p)->next; }
int automap_cb_player_handle(void *p) { return ((Player *)p)->handle; }
#endif
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *automap_cb_living_from_handle(int h) { return living_from_handle(h); }
#endif
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *automap_cb_shopkeeper_name(int i) { return level_shopkeepers[i].name; }
int automap_cb_level_num_layers() { return level_num_layers; }
#endif
const int *automap_cb_level_layer_maps() { return level_layer_maps; }
const int *automap_cb_level_layer_automap_index() { return level_layer_automap_index; }
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *automap_cb_level_script_name() { return level_script_name; }
int automap_cb_level_automap_layers(int level) { return level_script_table[level].automap_layers; }
float automap_cb_camera_heading() { return game_camera_heading; }
#endif

// Calls.
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int automap_cb_sg_get_bit(int level, int index) { return savegame_state.get_bit(level, index); }
void automap_cb_sg_set_bit(int level, int index, bool value) { savegame_state.set_bit(level, index, value); }
int automap_cb_sg_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
void automap_cb_sg_label_add(int level, int script, automap_label *l) { SAVEGAME_AUTOMAP.automap_label_add(level, script, l); }
void automap_cb_sg_label_remove(int level, int script, automap_label *l) { SAVEGAME_AUTOMAP.automap_label_remove(level, script, l); }
void automap_cb_sg_labels_reset_level(int level, int script) { SAVEGAME_AUTOMAP.automap_labels_reset_level(level, script); }
int automap_cb_sg_label_count() { return SAVEGAME_AUTOMAP.automap_label_count(); }
int automap_cb_level_script_find_index(int level, const char *name) { return level_script_find_index(level, name); }
int automap_cb_level_table_find_id(int level) { return level_table_find_id(level); }
const char *automap_cb_level_table_display_name(int level) { return level_table_display_name(level); }
void automap_cb_level_format_display_name(char *out, int level) { level_format_display_name(out, level); }
bool automap_cb_level_marker_find(const char *name, vector3 *pos, float *orient)
{
    return level_marker_find(name, pos, (matrix *)orient);
}
void *automap_cb_navpoint_find(const char *name) { return navpoint_find(name); }
int automap_cb_game_stage_get() { return game_stage_get(); }
int automap_cb_gameseq_get_state() { return gameseq_get_state(); }
void automap_cb_gameseq_set_state(int s) { gameseq_set_state(s); }
int automap_cb_gameseq_get_prev_state() { return gameseq_get_prev_state(); }
int automap_cb_ui_poll_and_process() { return ui_poll_and_process(NULL, true); }
int automap_cb_poll_input_events() { return PollInputEvents(); }
int automap_cb_interface_frame(int key) { return interface_frame(key); }
void automap_cb_interface_draw() { interface_draw(); }
void automap_cb_interface_set_view_clip() { interface_set_view_clip(); }
void automap_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
void automap_cb_interface_close_screen() { interface_close_screen(); }
int automap_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
float automap_cb_ui_get_scale() { return ui_get_scale(); }
bool automap_cb_progress_update(int flags) { return progress_update(flags); }
int automap_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void automap_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
int automap_cb_gr_split_str(int *lengths, int *starts, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(lengths, starts, s, max_w, max_lines, ignore, font);
}
void automap_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
#endif
// The widescreen wrappers under FIXED_BUILD (ui_shift.h, included last), as the units' own calls.
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void automap_cb_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void automap_cb_gr_set_clip(int x, int y, int w, int h) { gr__set_clip(x, y, w, h); }
void automap_cb_gr_reset_clip() { gr::reset_clip(); }
void automap_cb_gr_clear() { gr_clear(); }
int automap_cb_gr_screen_width() { return gr_screen_width(); }
int automap_cb_gr_screen_height() { return gr_screen_height(); }
void automap_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void automap_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
void automap_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
void automap_cb_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode)
{
    gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode));
}
#endif
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
unsigned automap_cb_mode_automap_masked()
{
    gr::Mode m = GR_MODE_AUTOMAP_MASKED;
    unsigned bits;
    memcpy(&bits, &m, sizeof bits);
    return bits;
}
#endif
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void automap_cb_gr_line(float x1, float y1, float x2, float y2, unsigned mode) { gr_line(x1, y1, x2, y2, mode_of(mode)); }
void automap_cb_gr_rect(int x, int y, int w, int h, unsigned mode, float z) { gr_rect(x, y, w, h, mode_of(mode), z); }
void automap_cb_gr_bitmap_float(int bm, float x, float y, float scale, float angle, unsigned mode)
{
    gr_bitmap_float(bm, x, y, scale, angle, mode_of(mode));
}
void automap_cb_gr_bitmap(int bm, int x, int y, unsigned mode) { gr_bitmap(bm, x, y, mode_of(mode)); }
void automap_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
int automap_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void automap_cb_ui_draw_text_box(int x, int y, int w, int h) { ui_draw_text_box(x, y, w, h); }
#endif
void automap_cb_empty_frame_hook() { empty_frame_hook_40acc0(); }
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
unsigned char automap_cb_gr_rotate_vertex(gr_vertex *out, const vector3 *p) { return gr_rotate_vertex(out, p); }
unsigned char automap_cb_gr_project_vertex(gr_vertex *v) { return gr_project_vertex(v); }
bool automap_cb_gr_cull_sphere(const vector3 *pos, float radius, bool ignore_far) { return gr_cull_sphere(pos, radius, ignore_far); }
bool automap_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool automap_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool automap_cb_mouse_is_down(int button) { return mouse_is_down(button); }
bool automap_cb_key_is_down(int key) { return key_is_down(key); }
int automap_cb_key_to_ascii(int key) { return key_to_ascii(key); }
void automap_cb_timer_set_timeout(int ms) { automap_label_blink_timer.SetTimeout(ms); }
bool automap_cb_timer_elapsed() { return automap_label_blink_timer.elapsed(); }
void automap_cb_process_command(int arg_types) { process_command(arg_types); }
void automap_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
#endif
int automap_cb_sprintf_s(char *out, const char *f, const char *a) { return sprintf(out, f, a); }
int automap_cb_sprintf_ss(char *out, const char *f, const char *a, const char *b) { return sprintf(out, f, a, b); }
int automap_cb_sprintf_ii(char *out, const char *f, int a, int b) { return sprintf(out, f, a, b); }
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *automap_cb_xstr(int id) { return localize_strings[id]; }
#endif
void automap_cb_puts(const char *s) { puts(s); }
#ifndef RUST_AUTOMAP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float automap_cb_vector3_angle_and_axis(const vector3 *a, const vector3 *b, const vector3 *axis)
{
    return vector3_angle_and_axis(a, b, axis);
}
float automap_cb_vector3_project_onto_normal(vector3 *out, const vector3 *v, const vector3 *n)
{
    return vector3_project_onto_normal(out, v, n);
}
void automap_cb_vector3_normalize_safe(vector3 *v) { v->normalize_safe(); }
void automap_cb_labels_parse_table() { automap_labels_parse_table(); }
int automap_cb_labels_save() { return automap_labels_save(); }
#endif
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_AUTOMAP_CHECK

void automap_load_bitmaps() { rs_automap_load_bitmaps(); }
void automap_init() { rs_automap_init(); }
void automap_leave() { rs_automap_leave(); }
void automap_select_label(int index) { rs_automap_select_label(index); }
void automap_center_on_player() { rs_automap_center_on_player(); }
void automap_labels_update_positions() { rs_automap_labels_update_positions(); }
void automap_show_player_layer() { rs_automap_show_player_layer(); }
void automap_set_layer(int layer) { rs_automap_set_layer(layer); }
void automap_update_layer_buttons() { rs_automap_update_layer_buttons(); }
int automap_frame(int key) { return rs_automap_frame(key); }
int automap_handle_click(int key) { return rs_automap_handle_click(key); }
bool automap_map_point_revealed(int x, int y, bool scaled) { return rs_automap_map_point_revealed(x, y, scaled); }
void automap_update_buttons() { rs_automap_update_buttons(); }
void automap_button_action(int id) { rs_automap_button_action(id); }
void automap_layer_down() { rs_automap_layer_down(); }
void automap_layer_up() { rs_automap_layer_up(); }
void automap_drag_scroll() { rs_automap_drag_scroll(); }
void automap_add_label_at_mouse() { rs_automap_add_label_at_mouse(); }
bool automap_mouse_to_map_cell(int *out_x, int *out_y, int mx, int my) { return rs_automap_mouse_to_map_cell(out_x, out_y, mx, my); }
void automap_map_to_world(float *out_x, float *out_z, int mx, int my) { rs_automap_map_to_world(out_x, out_z, mx, my); }
int automap_label_text_input(int key) { return rs_automap_label_text_input(key); }
void automap_label_box_hover() { rs_automap_label_box_hover(); }
void automap_labels_hover() { rs_automap_labels_hover(); }
void automap_draw() { rs_automap_draw(); }
void automap_draw_map() { rs_automap_draw_map(); }
void automap_draw_label(int index) { rs_automap_draw_label(index); }
void automap_draw_title() { rs_automap_draw_title(); }
int automap_get_panel_width() { return rs_automap_get_panel_width(); }
bool automap_mouse_in_panel(int x, int y) { return rs_automap_mouse_in_panel(x, y); }
void cmd_map_mask() { rs_automap_cmd_map_mask(); }
void cmd_map_grid() { rs_automap_cmd_map_grid(); }
void cmd_show_coordinates() { rs_automap_cmd_show_coordinates(); }
void cmd_reset_map_labels() { rs_automap_cmd_reset_map_labels(); }
void pxo_login_reset() { rs_automap_pxo_login_reset(); }
void worldmap_load_overlay() { rs_automap_worldmap_load_overlay(); }
void worldmap_init_locations() { rs_automap_worldmap_init_locations(); }
int worldmap_frame(int key) { return rs_automap_worldmap_frame(key); }
float worldmap_marker_scale_for_distance(float dist) { return rs_automap_worldmap_marker_scale_for_distance(dist); }
float worldmap_marker_screen_angle(const gr_vertex *v) { return rs_automap_worldmap_marker_screen_angle(v); }
void worldmap_marker_place_on_edge(worldmap_location *loc) { rs_automap_worldmap_marker_place_on_edge(loc); }
void worldmap_marker_clamp_to_edge(worldmap_location *loc) { rs_automap_worldmap_marker_clamp_to_edge(loc); }
void worldmap_center_label(worldmap_location *loc, const gr_vertex *v) { rs_automap_worldmap_center_label(loc, v); }
void worldmap_draw_locations() { rs_automap_worldmap_draw_locations(); }
void worldmap_draw_location(worldmap_location *loc) { rs_automap_worldmap_draw_location(loc); }
void automap_clear_all() { rs_automap_clear_all(); }
void automap_find_map_corners() { rs_automap_find_map_corners(); }
void automap_reveal_around_party() { rs_automap_reveal_around_party(); }
void automap_world_to_map(float *out_x, float *out_y, float x, float z) { rs_automap_world_to_map(out_x, out_y, x, z); }
void automap_get_world_scale(float *out_x, float *out_z) { rs_automap_get_world_scale(out_x, out_z); }
void automap_world_to_reveal_cell(int *out_x, int *out_y, float x, float z) { rs_automap_world_to_reveal_cell(out_x, out_y, x, z); }
int automap_has_map_corners() { return rs_automap_has_map_corners(); }
int automap_is_cell_revealed(int level, int layer, int x, int y) { return rs_automap_is_cell_revealed(level, layer, x, y); }
void automap_reveal_cell(int level, int layer, int x, int y, bool value) { rs_automap_reveal_cell(level, layer, x, y, value); }
int automap_layer_map_index(int layer) { return rs_automap_layer_map_index(layer); }
int automap_label_alloc() { return rs_automap_label_alloc(); }
void automap_label_delete(int index) { rs_automap_label_delete(index); }
void automap_labels_clear() { rs_automap_labels_clear(); }
int automap_labels_reset_default() { return rs_automap_labels_reset_default(); }
void cmd_save_map_labels() { rs_automap_cmd_save_map_labels(); }
void state_debug_help_enter() { rs_automap_state_debug_help_enter(); }
void state7_leave() { rs_automap_state7_leave(); }
void state7_frame() { rs_automap_state7_frame(); }
void state_credits_enter() { rs_automap_state_credits_enter(); }
void state_credits_frame() { rs_automap_state_credits_frame(); }

#else

static rg_snapshot snap;

// The savegame block of one level (its flag bits, automap bits, ints and floats).
static void snap_level(int level)
{
    if (level < 0 || level >= SAVEGAME_NUM_LEVELS)
        return;
    savegame_level_data &ld = savegame_state.levels[level];
    if (ld.data && ld.size > 0)
        rg_snap_add(&snap, "savegame level block", ld.data, (size_t)ld.size);
}
static int twin_of(int level)
{
    switch (level) {
    case 7: return 49;
    case 49: return 7;
    case 35: return 30;
    case 30: return 35;
    case 36: return 31;
    case 31: return 36;
    }
    return -1;
}

// Both units' .bss / .data and the savegame's map label section (the label add / remove / reset paths write it).
// levels: -2 none, -1 every level's block, else that level's block and its twin's.
static void snap_unit(int levels)
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, automap_label_w);
    RG_SNAP_VAR(&snap, automap_label_h);
    RG_SNAP_VAR(&snap, automap_label_type_colors);
    RG_SNAP_VAR(&snap, automap_saved_scroll_x);
    RG_SNAP_VAR(&snap, automap_saved_scroll_y);
    RG_SNAP_VAR(&snap, automap_label_edit_mode);
    RG_SNAP_VAR(&snap, automap_layer_w);
    RG_SNAP_VAR(&snap, automap_layer_h);
    RG_SNAP_VAR(&snap, automap_centered);
    RG_SNAP_VAR(&snap, automap_mouse_mode);
    RG_SNAP_VAR(&snap, automap_label_text);
    RG_SNAP_VAR(&snap, automap_mask_bm);
    RG_SNAP_VAR(&snap, automap_label_blink_timer);
    RG_SNAP_VAR(&snap, automap_scale_x);
    RG_SNAP_VAR(&snap, automap_scale_y);
    RG_SNAP_VAR(&snap, automap_drag_start_mouse_x);
    RG_SNAP_VAR(&snap, automap_drag_start_mouse_y);
    RG_SNAP_VAR(&snap, automap_scroll_x);
    RG_SNAP_VAR(&snap, automap_scroll_y);
    RG_SNAP_VAR(&snap, automap_mask_tile_w);
    RG_SNAP_VAR(&snap, automap_mask_tile_h);
    RG_SNAP_VAR(&snap, automap_pressed_button);
    RG_SNAP_VAR(&snap, automap_mask_scale);
    RG_SNAP_VAR(&snap, automap_label_bm_w);
    RG_SNAP_VAR(&snap, automap_label_bm_h);
    RG_SNAP_VAR(&snap, automap_selected_label);
    RG_SNAP_VAR(&snap, automap_hover_label);
    RG_SNAP_VAR(&snap, automap_label_screen_pos);
    RG_SNAP_VAR(&snap, automap_you_are_here_w);
    RG_SNAP_VAR(&snap, automap_you_are_here_h);
    RG_SNAP_VAR(&snap, automap_label_cursor_on);
    RG_SNAP_VAR(&snap, automap_on_player_layer);
    RG_SNAP_VAR(&snap, automap_mask_w);
    RG_SNAP_VAR(&snap, automap_mask_h);
    RG_SNAP_VAR(&snap, automap_label_box_x);
    RG_SNAP_VAR(&snap, automap_label_box_y);
    RG_SNAP_VAR(&snap, automap_drag_start_scroll_x);
    RG_SNAP_VAR(&snap, automap_drag_start_scroll_y);
    RG_SNAP_VAR(&snap, automap_label_bm);
    RG_SNAP_VAR(&snap, automap_you_are_here_bm);
    RG_SNAP_VAR(&snap, automap_layer);
    RG_SNAP_VAR(&snap, automap_buttons);
    RG_SNAP_VAR(&snap, automap_label_editing);
    RG_SNAP_VAR(&snap, automap_camera_bm);
    RG_SNAP_VAR(&snap, automap_camera_bm_w);
    RG_SNAP_VAR(&snap, automap_camera_bm_h);
    RG_SNAP_VAR(&snap, Map_mask);
    RG_SNAP_VAR(&snap, Map_grid);
    RG_SNAP_VAR(&snap, Show_coordinates);
    RG_SNAP_VAR(&snap, pxo_login_state);
    RG_SNAP_VAR(&snap, worldmap_overlay_w);
    RG_SNAP_VAR(&snap, worldmap_overlay_h);
    RG_SNAP_VAR(&snap, worldmap_locations);
    RG_SNAP_VAR(&snap, worldmap_center_x);
    RG_SNAP_VAR(&snap, worldmap_center_y);
    RG_SNAP_VAR(&snap, worldmap_overlay_bm);
    RG_SNAP_VAR(&snap, worldmap_show_locations);
    RG_SNAP_VAR(&snap, automap_labels);
    RG_SNAP_VAR(&snap, automap_lower_right);
    RG_SNAP_VAR(&snap, automap_upper_left);
    RG_SNAP_VAR(&snap, automap_num_labels);
    RG_SNAP_VAR(&snap, automap_cells_x);
    RG_SNAP_VAR(&snap, automap_cells_z);
    RG_SNAP_VAR(&snap, automap_corners_found);
    RG_SNAP_VAR(&snap, state7_message);
    if (savegame_state.map_labels.data && savegame_state.map_labels.size > 0)
        rg_snap_add(&snap, "savegame map labels", savegame_state.map_labels.data, (size_t)savegame_state.map_labels.size);
    if (levels == -1) {
        for (int l = 0; l < SAVEGAME_NUM_LEVELS; l++)
            snap_level(l);
    } else if (levels >= 0) {
        snap_level(levels);
        snap_level(twin_of(levels));
    }
    rg_snap_save(&snap);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)

// The compared forms: Rust on the snapshot, the snapshot written back, C++.
#define COMPARE_VOID_L(id, levels, rs_call, cpp_call)                                                                  \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit(levels);                                                                                             \
        rs_call;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_VOID(id, rs_call, cpp_call) COMPARE_VOID_L(id, -2, rs_call, cpp_call)
#define COMPARE_RET(T, id, rs_call, cpp_call)                                                                          \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit(-2);                                                                                                 \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)

// ---- The "cannot act" predictions (pure queries only) ----------------------------------------------------------------

// automap_handle_click would act: a key that opens or closes a screen (and plays a sound).
static bool click_would_act(int key)
{
    switch (key) {
    case KEY_ESC: case KEY_M: case KEY_C: case KEY_I: case KEY_R: case KEY_S:
        return true;
    }
    return false;
}
// automap_update_buttons would call automap_button_action: the pressed record + 1 lit or under the cursor, released.
static bool update_would_act()
{
    int b = automap_pressed_button;
    if (b < 0 || b >= 9)
        return false;
    ui_button_state *bt = &automap_buttons[b + 1];
    bool lit = (bt->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, bt->x, bt->y, bt->w, bt->h);
    return lit && !mouse_is_down(0);
}
static bool frame_would_act(int key)
{
    if (player_input[0] & 0x10)
        return false;
    switch (automap_mouse_mode) {
    case 0: return click_would_act(key);
    case 1: return update_would_act();
    }
    return false;
}

// ---- Trace-only -----------------------------------------------------------------------------------------------------

void automap_load_bitmaps() { TRACE_ONLY(RS_AUTOMAP_LOAD_BITMAPS, cpp_automap_load_bitmaps()); }
void automap_button_action(int id) { TRACE_ONLY(RS_AUTOMAP_BUTTON_ACTION, cpp_automap_button_action(id)); }
void automap_draw() { TRACE_ONLY(RS_AUTOMAP_DRAW, cpp_automap_draw()); }
void automap_draw_map() { TRACE_ONLY(RS_AUTOMAP_DRAW_MAP, cpp_automap_draw_map()); }
void automap_draw_label(int index) { TRACE_ONLY(RS_AUTOMAP_DRAW_LABEL, cpp_automap_draw_label(index)); }
void automap_draw_title() { TRACE_ONLY(RS_AUTOMAP_DRAW_TITLE, cpp_automap_draw_title()); }
void cmd_map_mask() { TRACE_ONLY(RS_CMD_MAP_MASK, cpp_cmd_map_mask()); }
void cmd_map_grid() { TRACE_ONLY(RS_CMD_MAP_GRID, cpp_cmd_map_grid()); }
void cmd_show_coordinates() { TRACE_ONLY(RS_CMD_SHOW_COORDINATES, cpp_cmd_show_coordinates()); }
void cmd_reset_map_labels() { TRACE_ONLY(RS_CMD_RESET_MAP_LABELS, cpp_cmd_reset_map_labels()); }
void worldmap_load_overlay() { TRACE_ONLY(RS_WORLDMAP_LOAD_OVERLAY, cpp_worldmap_load_overlay()); }
void worldmap_draw_locations() { TRACE_ONLY(RS_WORLDMAP_DRAW_LOCATIONS, cpp_worldmap_draw_locations()); }
void worldmap_draw_location(worldmap_location *loc) { TRACE_ONLY(RS_WORLDMAP_DRAW_LOCATION, cpp_worldmap_draw_location(loc)); }
void automap_find_map_corners() { TRACE_ONLY(RS_AUTOMAP_FIND_MAP_CORNERS, cpp_automap_find_map_corners()); }
void cmd_save_map_labels() { TRACE_ONLY(RS_CMD_SAVE_MAP_LABELS, cpp_cmd_save_map_labels()); }
void state7_frame() { TRACE_ONLY(RS_STATE7_FRAME, cpp_state7_frame()); }
void state_credits_enter() { TRACE_ONLY(RS_STATE_CREDITS_ENTER, cpp_state_credits_enter()); }
void state_credits_frame() { TRACE_ONLY(RS_STATE_CREDITS_FRAME, cpp_state_credits_frame()); }

// ---- Compared -------------------------------------------------------------------------------------------------------

#define COMPARED_VOID0(name, rs, ID)                                                                                   \
    void name()                                                                                                        \
    {                                                                                                                  \
        RG_NESTED(&M, ID, cpp_##name());                                                                               \
        COMPARE_VOID(ID, rs(), cpp_##name());                                                                          \
    }
COMPARED_VOID0(automap_init, rs_automap_init, RS_AUTOMAP_INIT)
COMPARED_VOID0(automap_leave, rs_automap_leave, RS_AUTOMAP_LEAVE)
COMPARED_VOID0(automap_center_on_player, rs_automap_center_on_player, RS_AUTOMAP_CENTER_ON_PLAYER)
COMPARED_VOID0(automap_labels_update_positions, rs_automap_labels_update_positions, RS_AUTOMAP_LABELS_UPDATE_POSITIONS)
COMPARED_VOID0(automap_show_player_layer, rs_automap_show_player_layer, RS_AUTOMAP_SHOW_PLAYER_LAYER)
COMPARED_VOID0(automap_update_layer_buttons, rs_automap_update_layer_buttons, RS_AUTOMAP_UPDATE_LAYER_BUTTONS)
COMPARED_VOID0(automap_layer_down, rs_automap_layer_down, RS_AUTOMAP_LAYER_DOWN)
COMPARED_VOID0(automap_layer_up, rs_automap_layer_up, RS_AUTOMAP_LAYER_UP)
COMPARED_VOID0(automap_drag_scroll, rs_automap_drag_scroll, RS_AUTOMAP_DRAG_SCROLL)
COMPARED_VOID0(automap_add_label_at_mouse, rs_automap_add_label_at_mouse, RS_AUTOMAP_ADD_LABEL_AT_MOUSE)
COMPARED_VOID0(automap_label_box_hover, rs_automap_label_box_hover, RS_AUTOMAP_LABEL_BOX_HOVER)
COMPARED_VOID0(automap_labels_hover, rs_automap_labels_hover, RS_AUTOMAP_LABELS_HOVER)
COMPARED_VOID0(pxo_login_reset, rs_automap_pxo_login_reset, RS_PXO_LOGIN_RESET)
COMPARED_VOID0(worldmap_init_locations, rs_automap_worldmap_init_locations, RS_WORLDMAP_INIT_LOCATIONS)
COMPARED_VOID0(automap_labels_clear, rs_automap_labels_clear, RS_AUTOMAP_LABELS_CLEAR)
COMPARED_VOID0(state_debug_help_enter, rs_automap_state_debug_help_enter, RS_STATE_DEBUG_HELP_ENTER)
COMPARED_VOID0(state7_leave, rs_automap_state7_leave, RS_STATE7_LEAVE)

void automap_select_label(int index)
{
    RG_NESTED(&M, RS_AUTOMAP_SELECT_LABEL, cpp_automap_select_label(index));
    COMPARE_VOID(RS_AUTOMAP_SELECT_LABEL, rs_automap_select_label(index), cpp_automap_select_label(index));
}
void automap_set_layer(int layer)
{
    RG_NESTED(&M, RS_AUTOMAP_SET_LAYER, cpp_automap_set_layer(layer));
    COMPARE_VOID(RS_AUTOMAP_SET_LAYER, rs_automap_set_layer(layer), cpp_automap_set_layer(layer));
}
int automap_frame(int key)
{
    RG_NESTED(&M, RS_AUTOMAP_FRAME, cpp_automap_frame(key));
    if (frame_would_act(key))
        TRACE_ONLY(RS_AUTOMAP_FRAME, cpp_automap_frame(key));
    COMPARE_RET(int, RS_AUTOMAP_FRAME, rs_automap_frame(key), cpp_automap_frame(key));
}
int automap_handle_click(int key)
{
    RG_NESTED(&M, RS_AUTOMAP_HANDLE_CLICK, cpp_automap_handle_click(key));
    if (click_would_act(key))
        TRACE_ONLY(RS_AUTOMAP_HANDLE_CLICK, cpp_automap_handle_click(key));
    COMPARE_RET(int, RS_AUTOMAP_HANDLE_CLICK, rs_automap_handle_click(key), cpp_automap_handle_click(key));
}
bool automap_map_point_revealed(int x, int y, bool scaled)
{
    RG_NESTED(&M, RS_AUTOMAP_MAP_POINT_REVEALED, cpp_automap_map_point_revealed(x, y, scaled));
    COMPARE_RET(bool, RS_AUTOMAP_MAP_POINT_REVEALED, rs_automap_map_point_revealed(x, y, scaled),
                cpp_automap_map_point_revealed(x, y, scaled));
}
void automap_update_buttons()
{
    RG_NESTED(&M, RS_AUTOMAP_UPDATE_BUTTONS, cpp_automap_update_buttons());
    if (update_would_act())
        TRACE_ONLY(RS_AUTOMAP_UPDATE_BUTTONS, cpp_automap_update_buttons());
    COMPARE_VOID(RS_AUTOMAP_UPDATE_BUTTONS, rs_automap_update_buttons(), cpp_automap_update_buttons());
}
bool automap_mouse_to_map_cell(int *out_x, int *out_y, int mx, int my)
{
    RG_NESTED(&M, RS_AUTOMAP_MOUSE_TO_MAP_CELL, cpp_automap_mouse_to_map_cell(out_x, out_y, mx, my));
    rg_check k;
    rg_begin(&k, &M, RS_AUTOMAP_MOUSE_TO_MAP_CELL);
    snap_unit(-2);
    int rx = 0, ry = 0;
    bool r = rs_automap_mouse_to_map_cell(&rx, &ry, mx, my);
    rg_snap_mid(&snap);
    M.cpp[RS_AUTOMAP_MOUSE_TO_MAP_CELL]++;
    bool v = cpp_automap_mouse_to_map_cell(out_x, out_y, mx, my);
    rg_ck_i(&k, "result", r, v);
    rg_ck_i(&k, "out_x", rx, *out_x);
    rg_ck_i(&k, "out_y", ry, *out_y);
    finish(&k);
    return v;
}
void automap_map_to_world(float *out_x, float *out_z, int mx, int my)
{
    RG_NESTED(&M, RS_AUTOMAP_MAP_TO_WORLD, cpp_automap_map_to_world(out_x, out_z, mx, my));
    rg_check k;
    rg_begin(&k, &M, RS_AUTOMAP_MAP_TO_WORLD);
    snap_unit(-2);
    float rx = 0, rz = 0;
    rs_automap_map_to_world(&rx, &rz, mx, my);
    rg_snap_mid(&snap);
    M.cpp[RS_AUTOMAP_MAP_TO_WORLD]++;
    cpp_automap_map_to_world(out_x, out_z, mx, my);
    rg_ck_f(&k, "out_x", rx, *out_x);
    rg_ck_f(&k, "out_z", rz, *out_z);
    finish(&k);
}
int automap_label_text_input(int key)
{
    RG_NESTED(&M, RS_AUTOMAP_LABEL_TEXT_INPUT, cpp_automap_label_text_input(key));
    COMPARE_RET(int, RS_AUTOMAP_LABEL_TEXT_INPUT, rs_automap_label_text_input(key), cpp_automap_label_text_input(key));
}
int automap_get_panel_width()
{
    RG_NESTED(&M, RS_AUTOMAP_GET_PANEL_WIDTH, cpp_automap_get_panel_width());
    COMPARE_RET(int, RS_AUTOMAP_GET_PANEL_WIDTH, rs_automap_get_panel_width(), cpp_automap_get_panel_width());
}
bool automap_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_AUTOMAP_MOUSE_IN_PANEL, cpp_automap_mouse_in_panel(x, y));
    COMPARE_RET(bool, RS_AUTOMAP_MOUSE_IN_PANEL, rs_automap_mouse_in_panel(x, y), cpp_automap_mouse_in_panel(x, y));
}
int worldmap_frame(int key)
{
    RG_NESTED(&M, RS_WORLDMAP_FRAME, cpp_worldmap_frame(key));
    if (key == KEY_L)
        TRACE_ONLY(RS_WORLDMAP_FRAME, cpp_worldmap_frame(key));
    COMPARE_RET(int, RS_WORLDMAP_FRAME, rs_automap_worldmap_frame(key), cpp_worldmap_frame(key));
}
float worldmap_marker_scale_for_distance(float dist)
{
    RG_NESTED(&M, RS_WORLDMAP_MARKER_SCALE_FOR_DISTANCE, cpp_worldmap_marker_scale_for_distance(dist));
    rg_check k;
    rg_begin(&k, &M, RS_WORLDMAP_MARKER_SCALE_FOR_DISTANCE);
    snap_unit(-2);
    float r = rs_automap_worldmap_marker_scale_for_distance(dist);
    rg_snap_mid(&snap);
    M.cpp[RS_WORLDMAP_MARKER_SCALE_FOR_DISTANCE]++;
    float v = cpp_worldmap_marker_scale_for_distance(dist);
    rg_ck_f(&k, "result", r, v);
    finish(&k);
    return v;
}
float worldmap_marker_screen_angle(const gr_vertex *vx)
{
    RG_NESTED(&M, RS_WORLDMAP_MARKER_SCREEN_ANGLE, cpp_worldmap_marker_screen_angle(vx));
    rg_check k;
    rg_begin(&k, &M, RS_WORLDMAP_MARKER_SCREEN_ANGLE);
    snap_unit(-2);
    float r = rs_automap_worldmap_marker_screen_angle(vx);
    rg_snap_mid(&snap);
    M.cpp[RS_WORLDMAP_MARKER_SCREEN_ANGLE]++;
    float v = cpp_worldmap_marker_screen_angle(vx);
    rg_ck_f(&k, "result", r, v);
    finish(&k);
    return v;
}
void worldmap_marker_place_on_edge(worldmap_location *loc)
{
    RG_NESTED(&M, RS_WORLDMAP_MARKER_PLACE_ON_EDGE, cpp_worldmap_marker_place_on_edge(loc));
    COMPARE_VOID(RS_WORLDMAP_MARKER_PLACE_ON_EDGE, rs_automap_worldmap_marker_place_on_edge(loc),
                 cpp_worldmap_marker_place_on_edge(loc));
}
void worldmap_marker_clamp_to_edge(worldmap_location *loc)
{
    RG_NESTED(&M, RS_WORLDMAP_MARKER_CLAMP_TO_EDGE, cpp_worldmap_marker_clamp_to_edge(loc));
    COMPARE_VOID(RS_WORLDMAP_MARKER_CLAMP_TO_EDGE, rs_automap_worldmap_marker_clamp_to_edge(loc),
                 cpp_worldmap_marker_clamp_to_edge(loc));
}
void worldmap_center_label(worldmap_location *loc, const gr_vertex *vx)
{
    RG_NESTED(&M, RS_WORLDMAP_CENTER_LABEL, cpp_worldmap_center_label(loc, vx));
    COMPARE_VOID(RS_WORLDMAP_CENTER_LABEL, rs_automap_worldmap_center_label(loc, vx), cpp_worldmap_center_label(loc, vx));
}
void automap_clear_all()
{
    RG_NESTED(&M, RS_AUTOMAP_CLEAR_ALL, cpp_automap_clear_all());
    COMPARE_VOID_L(RS_AUTOMAP_CLEAR_ALL, -1, rs_automap_clear_all(), cpp_automap_clear_all());
}
void automap_reveal_around_party()
{
    RG_NESTED(&M, RS_AUTOMAP_REVEAL_AROUND_PARTY, cpp_automap_reveal_around_party());
    COMPARE_VOID_L(RS_AUTOMAP_REVEAL_AROUND_PARTY, cur_level_index, rs_automap_reveal_around_party(),
                   cpp_automap_reveal_around_party());
}
void automap_world_to_map(float *out_x, float *out_y, float x, float z)
{
    RG_NESTED(&M, RS_AUTOMAP_WORLD_TO_MAP, cpp_automap_world_to_map(out_x, out_y, x, z));
    rg_check k;
    rg_begin(&k, &M, RS_AUTOMAP_WORLD_TO_MAP);
    snap_unit(-2);
    float rx = 0, ry = 0;
    rs_automap_world_to_map(&rx, &ry, x, z);
    rg_snap_mid(&snap);
    M.cpp[RS_AUTOMAP_WORLD_TO_MAP]++;
    cpp_automap_world_to_map(out_x, out_y, x, z);
    rg_ck_f(&k, "out_x", rx, *out_x);
    rg_ck_f(&k, "out_y", ry, *out_y);
    finish(&k);
}
void automap_get_world_scale(float *out_x, float *out_z)
{
    RG_NESTED(&M, RS_AUTOMAP_GET_WORLD_SCALE, cpp_automap_get_world_scale(out_x, out_z));
    rg_check k;
    rg_begin(&k, &M, RS_AUTOMAP_GET_WORLD_SCALE);
    snap_unit(-2);
    float rx = 0, rz = 0;
    rs_automap_get_world_scale(&rx, &rz);
    rg_snap_mid(&snap);
    M.cpp[RS_AUTOMAP_GET_WORLD_SCALE]++;
    cpp_automap_get_world_scale(out_x, out_z);
    rg_ck_f(&k, "out_x", rx, *out_x);
    rg_ck_f(&k, "out_z", rz, *out_z);
    finish(&k);
}
void automap_world_to_reveal_cell(int *out_x, int *out_y, float x, float z)
{
    RG_NESTED(&M, RS_AUTOMAP_WORLD_TO_REVEAL_CELL, cpp_automap_world_to_reveal_cell(out_x, out_y, x, z));
    rg_check k;
    rg_begin(&k, &M, RS_AUTOMAP_WORLD_TO_REVEAL_CELL);
    snap_unit(-2);
    int rx = 0, ry = 0;
    rs_automap_world_to_reveal_cell(&rx, &ry, x, z);
    rg_snap_mid(&snap);
    M.cpp[RS_AUTOMAP_WORLD_TO_REVEAL_CELL]++;
    cpp_automap_world_to_reveal_cell(out_x, out_y, x, z);
    rg_ck_i(&k, "out_x", rx, *out_x);
    rg_ck_i(&k, "out_y", ry, *out_y);
    finish(&k);
}
int automap_has_map_corners()
{
    RG_NESTED(&M, RS_AUTOMAP_HAS_MAP_CORNERS, cpp_automap_has_map_corners());
    COMPARE_RET(int, RS_AUTOMAP_HAS_MAP_CORNERS, rs_automap_has_map_corners(), cpp_automap_has_map_corners());
}
// Sampled: the map draws (trace-only, so their calls are outermost) ask once per reveal cell per frame, about a
// thousand calls a frame with the map open; one outermost call in 16 is compared, the others run the C++ alone.
int automap_is_cell_revealed(int level, int layer, int x, int y)
{
    RG_NESTED(&M, RS_AUTOMAP_IS_CELL_REVEALED, cpp_automap_is_cell_revealed(level, layer, x, y));
    static unsigned sample;
    if (sample++ % 16 != 0)
        TRACE_ONLY(RS_AUTOMAP_IS_CELL_REVEALED, cpp_automap_is_cell_revealed(level, layer, x, y));
    COMPARE_RET(int, RS_AUTOMAP_IS_CELL_REVEALED, rs_automap_is_cell_revealed(level, layer, x, y),
                cpp_automap_is_cell_revealed(level, layer, x, y));
}
void automap_reveal_cell(int level, int layer, int x, int y, bool value)
{
    RG_NESTED(&M, RS_AUTOMAP_REVEAL_CELL, cpp_automap_reveal_cell(level, layer, x, y, value));
    COMPARE_VOID_L(RS_AUTOMAP_REVEAL_CELL, level, rs_automap_reveal_cell(level, layer, x, y, value),
                   cpp_automap_reveal_cell(level, layer, x, y, value));
}
int automap_layer_map_index(int layer)
{
    RG_NESTED(&M, RS_AUTOMAP_LAYER_MAP_INDEX, cpp_automap_layer_map_index(layer));
    COMPARE_RET(int, RS_AUTOMAP_LAYER_MAP_INDEX, rs_automap_layer_map_index(layer), cpp_automap_layer_map_index(layer));
}
int automap_label_alloc()
{
    RG_NESTED(&M, RS_AUTOMAP_LABEL_ALLOC, cpp_automap_label_alloc());
    COMPARE_RET(int, RS_AUTOMAP_LABEL_ALLOC, rs_automap_label_alloc(), cpp_automap_label_alloc());
}
void automap_label_delete(int index)
{
    RG_NESTED(&M, RS_AUTOMAP_LABEL_DELETE, cpp_automap_label_delete(index));
    COMPARE_VOID(RS_AUTOMAP_LABEL_DELETE, rs_automap_label_delete(index), cpp_automap_label_delete(index));
}
int automap_labels_reset_default()
{
    RG_NESTED(&M, RS_AUTOMAP_LABELS_RESET_DEFAULT, cpp_automap_labels_reset_default());
    COMPARE_RET(int, RS_AUTOMAP_LABELS_RESET_DEFAULT, rs_automap_labels_reset_default(), cpp_automap_labels_reset_default());
}

#endif // RUST_AUTOMAP_CHECK

#endif // RUST_AUTOMAP_RETIRED
#endif // RUST_AUTOMAP
