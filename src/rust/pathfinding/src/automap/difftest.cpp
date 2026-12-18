// The differential test of the Rust port's automap module (2026-12-17, round 9; src/rust/notes/automap.md): the 64 ported
// functions of game/new_automap.cpp (the map screen) and game/unnamed_worldmap_automap_0x42f1e0.cpp (the world map
// markers, the map labels, corners and reveal grid, the console commands, states 7 and 9) on random states, the C++
// reference body (cpp_<name>, the units compiled with RUST_AUTOMAP) against the Rust export (rs_automap_<name>), with
// stand-ins for every game function the units and the glue's shims call. Each stand-in logs its call (an id and its
// arguments: numbers, float bits, the contents of the strings and vectors it was given, an id for a colour, a character, a
// player, a navpoint or a label) and answers from a hash of the case seed and the call's position in the log, so two sides
// that make the same calls in the same order get the same answers and any other order shows. The log keeps its first
// 4096 entries and a running hash of all of them (automap_clear_all makes thousands of calls). After each side the log,
// the return value and the world (every .bss / .data variable of both units, the out-parameters, the console buffer,
// cursor_visible) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-automap-difftest.mjs. Made from the status difftest (round 8). Not original code; no game files.
//
//   automap-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include "engine/rust/automap_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/console.h"
#include "vsdk/localize/localize.h"
#include "vsdk/parse/parse.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "engine/objects/living_entity.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_automap.h"
#include "summoner/player/player.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "levelscripts/savegame.h"

// ---- The units' data (defined by the units) ---------------------------------------------------------------------------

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
extern int worldmap_overlay_w, worldmap_overlay_h;

// ---- The other units' data the units read (defined here; the larger objects are the tool's zeroed stubs) --------------

int game_flags;
int game_mouse_x, game_mouse_y;
int resolution_index;
int ui_hires;
int path_interface, path_tables;
int cur_level_index;
unsigned int player_input[3];
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
char string_buffer[0x800];
bool cursor_visible;
int level_shopkeeper_count;
shopkeeper level_shopkeepers[MAX_LEVEL_SHOPKEEPERS];
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
Color ui_color_text;
Character *cur_character;
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
gr::Mode gr_line_mode(0, 0, 0, 3, 0, 3);
gr::Mode gr_rect_mode(0, 0, 0, 3, 0, 3);
gr::Mode gr_mode_automap_additive(1, 1, 0, 2, 0, 3);
gr::Mode gr_mode_ui_bitmap(1, 1, 0, 3, 0, 3);
// level_info, level_script_table, game_camera, savegame_state, living_list, party_list, localize_strings: stubs.

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }
static float ans_float(int id, float lo, float hi) { return lo + (hi - lo) * (float)(ans(id) % 100000) / 100000.0f; }

#define LOG_MAX 4096
struct log_t {
    int n;
    uint64_t h;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    cur_log->h = mix(cur_log->h ^ (x + 0x1234567ull * (uint64_t)(cur_log->n + 1)));
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n] = x;
    cur_log->n++;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static void lgf(const float *f, int n) { for (int i = 0; i < n; i++) lg(fb(f[i])); }
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static bool trace_calls;
static void call(int id)
{
    if (trace_calls) {
        fprintf(stderr, "    call %d\n", id);
        fflush(stderr);
    }
    lg(0x1000 + id);
    call_no++;
}

alignas(16) static unsigned char char_mem[3][sizeof(Character)];
alignas(16) static unsigned char player_mem[2][sizeof(Player)];
alignas(16) static unsigned char nav_mem[4][sizeof(navpoint)];
static const char *const char_names[3] = { "Wid", "Arms Merchant", "Gerard" };

static uint64_t ptr_id(const void *p)
{
    for (int i = 0; i < 3; i++)
        if (p == char_mem[i])
            return 0xc0 + i;
    for (int i = 0; i < 2; i++)
        if (p == player_mem[i])
            return 0xd0 + i;
    for (int i = 0; i < 4; i++)
        if (p == nav_mem[i])
            return 0xe0 + i;
    if (p == &living_list) return 0xcf;
    if (p == &party_list) return 0xdf;
    if ((const char *)p >= (const char *)automap_labels && (const char *)p < (const char *)(automap_labels + 33))
        return 0x100 + ((const char *)p - (const char *)automap_labels);
    return p ? 0xbad : 0;
}
static uint64_t color_id(const Color *c)
{
    if (c == &ui_color_text)
        return 1;
    return 0x200 + ((const char *)c - (const char *)automap_label_type_colors);
}

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

char *Character::get_name() { call(1); lg(ptr_id(this)); return (char *)char_names[(unsigned char *)this == char_mem[0] ? 0 : (unsigned char *)this == char_mem[1] ? 1 : 2]; }
void Character::get_display_name(char *buf)
{
    call(2); lg(ptr_id(this));
    int n = ans_int(1, 45);
    for (int i = 0; i < n; i++)
        buf[i] = (char)('a' + ans_int(2 + i, 26));
    buf[n] = 0;
}
RealtimeTimer::RealtimeTimer() { value = -1; }
void RealtimeTimer::SetTimeout(int ms) { call(3); lg(ms); value = 1000 + ms; }
bool RealtimeTimer::elapsed() { call(4); return ans_bool(1, 50); }
int TextFile::Open(const char *name, int path_id) { call(5); lg(sh(name)); lg(path_id); return 1; }
int PollInputEvents() { call(6); return ans_int(1, 0x40); }
bool progress_update(int flags) { call(7); lg(flags); return ans_bool(1, 50); }
int bm_load(const char *name, int path_id, int unk)
{
    call(8); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(1, 10) ? -1 : ans_int(2, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(9); lg(bm);
    *w = ans_bool(3, 5) ? 0 : ans_int(1, 2049) - 1;
    *h = ans_bool(4, 5) ? 0 : ans_int(2, 2049) - 1;
}
void empty_frame_hook_40acc0() { call(10); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(11); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(1, 100);
}
int game_stage_get() { call(12); return ans_int(1, 18); }
int gameseq_get_prev_state() { call(13); return ans_int(1, 10); }
int gameseq_get_state() { call(14); return ans_bool(1, 70) ? 4 : ans_int(2, 10); }
void gameseq_set_state(int s) { call(15); lg(s); }
namespace gr {
void reset_clip() { call(16); }
void ui_set_clip(int x, int y, int w, int h) { call(17); lg(x); lg(y); lg(w); lg(h); }
}
void gr_clear() { call(18); }
bool gr_cull_sphere(const vector3 *pos, float radius, bool ignore_far)
{
    call(19); lgf((const float *)pos, 3); lg(fb(radius)); lg(ignore_far);
    return ans_bool(1, 50);
}
int gr_get_font_height(int font) { call(20); lg(font); return ans_int(1, 40); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(21); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(1, 600) - 3;
    *out_h = ans_int(2, 40);
}
ubyte gr_project_vertex(gr_vertex *v)
{
    call(22); lgf((float *)v, 3); lg(v->flags);
    v->flags = ans_bool(1, 85) ? 1 : (ans_bool(5, 50) ? 2 : 3);
    v->sx = ans_float(2, -100.0f, 1200.0f);
    v->sy = ans_float(3, -100.0f, 900.0f);
    v->sw = ans_float(4, 0.0f, 1.0f);
    return v->flags;
}
ubyte gr_rotate_vertex(gr_vertex *out, const vector3 *p)
{
    call(23); lgf((const float *)p, 3);
    out->x = ans_float(1, -50.0f, 50.0f);
    out->y = ans_float(2, -50.0f, 50.0f);
    out->z = ans_float(3, -10.0f, 80.0f);
    out->flags = 0;
    out->codes = (ubyte)ans_int(4, 64);
    return out->codes;
}
void gr_set_color(int r, int g, int b, int a) { call(24); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(25); lg(color_id(c)); }
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    call(26); lg(sh(s)); lg(max_w); lg(max_lines); lg(ignore_char); lg(font);
    int n = (int)strlen(s), lines = ans_int(1, max_lines + 1);
    for (int i = 0; i < lines; i++) {
        int st = n ? ans_int(2 + i, n) : 0;
        offset_array[i] = st;
        len_array[i] = ans_int(12 + i, (n - st) + 3);   // up to 2 past the text's end (strncpy pads)
    }
    return lines;
}
void interface_close_screen() { call(27); }
void interface_draw() { call(28); }
int interface_frame(int key) { call(29); lg(key); return ans_int(1, 4); }
void interface_set_screen(int id, void *arg) { call(30); lg(id); lg(arg ? *(unsigned char *)arg : 0x100); }
void interface_set_view_clip() { call(31); }
bool key_is_down(int key) { call(32); lg(key); return ans_bool(1, 30); }
int key_to_ascii(int key) { call(33); lg(key); return ans_bool(1, 50) ? 0xff : 'a' + ans_int(2, 26); }
void level_format_display_name(char *out, int level)
{
    call(34); lg(level);
    snprintf(out, 64, "Level %d %c", level, 'a' + ans_int(1, 26));
}
bool level_marker_find(const char *name, vector3 *pos, matrix *orient)
{
    call(35); lg(sh(name));
    if (ans_bool(1, 10))
        return false;
    pos->x = ans_float(2, -3000.0f, 3000.0f);
    pos->y = ans_float(3, -100.0f, 100.0f);
    pos->z = ans_float(4, -3000.0f, 3000.0f);
    if (ans_bool(5, 5))
        pos->x = ans_bool(6, 50) ? 0.0f : 1e30f;
    (void)orient;
    return true;
}
int level_script_find_index(int level, const char *script_name) { call(36); lg(level); lg(sh(script_name)); return ans_int(1, 8) - 1; }
char *level_table_display_name(int level) { call(37); lg(level); static char t[3][24] = { "Masad", "Iona", "Wolong" }; return t[ans_int(1, 3)]; }
int level_table_find_id(int level) { call(38); lg(level); return ans_bool(1, 30) ? -1 : ans_int(2, 20); }
Character *living_from_handle(int handle)
{
    call(39); lg(handle);
    return ans_bool(1, 15) ? NULL : (Character *)char_mem[ans_int(2, 3)];
}
bool mouse_is_down(int button) { call(40); lg(button); return ans_bool(1, 50); }
bool mouse_was_pressed(int button) { call(41); lg(button); return ans_bool(1, 40); }
navpoint *navpoint_find(const char *name) { call(42); lg(sh(name)); return (navpoint *)nav_mem[ans_int(1, 4)]; }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(43); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
void print_to_console(const char *text, int flags) { call(44); lg(sh(text)); lg(flags); }
void process_command(int arg_types) { call(45); lg(arg_types); }
int savegame::get_bit(int level, int index) { call(46); lg(level); lg(index); return ans_bool(1, 50); }
int savegame::get_flag(int level, const char *name) { call(47); lg(level); lg(sh(name)); return ans_bool(1, 50); }
void savegame::set_bit(int level, int index, bool value) { call(48); lg(level); lg(index); lg(value); }
static void lg_label(const automap_label *l)
{
    lg(ptr_id(l)); lg(l->type); lg(fb(l->x)); lg(fb(l->z)); lg(l->layer); lg(sh(l->text));
}
void savegame::automap_label_add(int level, int script, automap_label *label) { call(49); lg(level); lg(script); lg_label(label); }
void savegame::automap_label_remove(int level, int script, automap_label *label) { call(50); lg(level); lg(script); lg_label(label); }
void savegame::automap_labels_reset_level(int level, int script) { call(51); lg(level); lg(script); }
int savegame::automap_label_count() { call(52); return ans_bool(1, 20) ? 0x80 + ans_int(2, 3) : ans_int(3, 0x80); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(53); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_draw_text_box(int x, int y, int w, int h) { call(54); lg(x); lg(y); lg(w); lg(h); }
float ui_get_scale() { call(55); return scales[ans_int(1, 10)]; }
void ui_gr_bitmap(int bm, int x, int y, gr::Mode mode) { call(56); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_gr_bitmap_float(int bm, float x, float y, float scale, float angle, gr::Mode mode)
{
    call(57); lg(bm); lg(fb(x)); lg(fb(y)); lg(fb(scale)); lg(fb(angle)); lg(mb(mode));
}
void ui_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int shh, gr::Mode mode)
{
    call(58); lg(bm); lg(x); lg(y); lg(w); lg(h); lg(sx); lg(sy); lg(sw); lg(shh); lg(mb(mode));
}
void ui_gr_get_clip(int *x, int *y, int *w, int *h)
{
    call(59);
    *x = ans_int(1, 100); *y = ans_int(2, 100); *w = ans_int(3, 1000); *h = ans_int(4, 800);
}
void ui_gr_line(float x1, float y1, float x2, float y2, gr::Mode mode) { call(60); lg(fb(x1)); lg(fb(y1)); lg(fb(x2)); lg(fb(y2)); lg(mb(mode)); }
void ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { call(61); lg(x); lg(y); lg(w); lg(h); lg(mb(mode)); lg(fb(z)); }
int ui_gr_screen_height() { call(62); return 480 + ans_int(1, 900); }
int ui_gr_screen_width() { call(63); return 640 + ans_int(1, 1400); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(64); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
int ui_poll_and_process(void (*key_handler)(int key), bool process_ui) { call(65); lg(key_handler != NULL); lg(process_ui); return ans_int(1, 3); }
void vector3::normalize_safe()
{
    call(66); lgf(&x, 3);
    x = ans_float(1, -1.0f, 1.0f); y = ans_float(2, -1.0f, 1.0f); z = ans_float(3, -1.0f, 1.0f);
}
float vector3_angle_and_axis(const vector3 *a, const vector3 *b, const vector3 *axis)
{
    call(67); lgf(&a->x, 3); lgf(&b->x, 3); lgf(&axis->x, 3);
    return ans_bool(1, 5) ? 0.0f : ans_float(2, -7.0f, 7.0f);
}
float vector3_project_onto_normal(vector3 *out, const vector3 *v, const vector3 *n)
{
    call(68); lgf(&v->x, 3); lgf(&n->x, 3);
    out->x = ans_float(1, -60.0f, 60.0f); out->y = ans_float(2, -60.0f, 60.0f); out->z = ans_float(3, -1.0f, 1.0f);
    return ans_bool(4, 10) ? 0.0f : ans_float(5, -50.0f, 50.0f);
}
// puts (automap_find_map_corners's messages) is the CRT's: both sides print the same lines.

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void automap_load_bitmaps() { cpp_automap_load_bitmaps(); }
void automap_init() { cpp_automap_init(); }
void automap_leave() { cpp_automap_leave(); }
void automap_select_label(int index) { cpp_automap_select_label(index); }
void automap_center_on_player() { cpp_automap_center_on_player(); }
void automap_labels_update_positions() { cpp_automap_labels_update_positions(); }
void automap_show_player_layer() { cpp_automap_show_player_layer(); }
void automap_set_layer(int layer) { cpp_automap_set_layer(layer); }
void automap_update_layer_buttons() { cpp_automap_update_layer_buttons(); }
int automap_frame(int key) { return cpp_automap_frame(key); }
int automap_handle_click(int key) { return cpp_automap_handle_click(key); }
bool automap_map_point_revealed(int x, int y, bool scaled) { return cpp_automap_map_point_revealed(x, y, scaled); }
void automap_update_buttons() { cpp_automap_update_buttons(); }
void automap_button_action(int id) { cpp_automap_button_action(id); }
void automap_layer_down() { cpp_automap_layer_down(); }
void automap_layer_up() { cpp_automap_layer_up(); }
void automap_drag_scroll() { cpp_automap_drag_scroll(); }
void automap_add_label_at_mouse() { cpp_automap_add_label_at_mouse(); }
bool automap_mouse_to_map_cell(int *out_x, int *out_y, int mx, int my) { return cpp_automap_mouse_to_map_cell(out_x, out_y, mx, my); }
void automap_map_to_world(float *out_x, float *out_z, int mx, int my) { cpp_automap_map_to_world(out_x, out_z, mx, my); }
int automap_label_text_input(int key) { return cpp_automap_label_text_input(key); }
void automap_label_box_hover() { cpp_automap_label_box_hover(); }
void automap_labels_hover() { cpp_automap_labels_hover(); }
void automap_draw() { cpp_automap_draw(); }
void automap_draw_map() { cpp_automap_draw_map(); }
void automap_draw_label(int index) { cpp_automap_draw_label(index); }
void automap_draw_title() { cpp_automap_draw_title(); }
int automap_get_panel_width() { return cpp_automap_get_panel_width(); }
bool automap_mouse_in_panel(int x, int y) { return cpp_automap_mouse_in_panel(x, y); }
void cmd_map_mask() { cpp_cmd_map_mask(); }
void cmd_map_grid() { cpp_cmd_map_grid(); }
void cmd_show_coordinates() { cpp_cmd_show_coordinates(); }
void cmd_reset_map_labels() { cpp_cmd_reset_map_labels(); }
void pxo_login_reset() { cpp_pxo_login_reset(); }
void worldmap_load_overlay() { cpp_worldmap_load_overlay(); }
void worldmap_init_locations() { cpp_worldmap_init_locations(); }
int worldmap_frame(int key) { return cpp_worldmap_frame(key); }
float worldmap_marker_scale_for_distance(float dist) { return cpp_worldmap_marker_scale_for_distance(dist); }
float worldmap_marker_screen_angle(const gr_vertex *v) { return cpp_worldmap_marker_screen_angle(v); }
void worldmap_marker_place_on_edge(worldmap_location *loc) { cpp_worldmap_marker_place_on_edge(loc); }
void worldmap_marker_clamp_to_edge(worldmap_location *loc) { cpp_worldmap_marker_clamp_to_edge(loc); }
void worldmap_center_label(worldmap_location *loc, const gr_vertex *v) { cpp_worldmap_center_label(loc, v); }
void worldmap_draw_locations() { cpp_worldmap_draw_locations(); }
void worldmap_draw_location(worldmap_location *loc) { cpp_worldmap_draw_location(loc); }
void automap_clear_all() { cpp_automap_clear_all(); }
void automap_find_map_corners() { cpp_automap_find_map_corners(); }
void automap_reveal_around_party() { cpp_automap_reveal_around_party(); }
void automap_world_to_map(float *out_x, float *out_y, float x, float z) { cpp_automap_world_to_map(out_x, out_y, x, z); }
void automap_get_world_scale(float *out_x, float *out_z) { cpp_automap_get_world_scale(out_x, out_z); }
void automap_world_to_reveal_cell(int *out_x, int *out_y, float x, float z) { cpp_automap_world_to_reveal_cell(out_x, out_y, x, z); }
int automap_has_map_corners() { return cpp_automap_has_map_corners(); }
int automap_is_cell_revealed(int level, int layer, int x, int y) { return cpp_automap_is_cell_revealed(level, layer, x, y); }
void automap_reveal_cell(int level, int layer, int x, int y, bool value) { cpp_automap_reveal_cell(level, layer, x, y, value); }
int automap_layer_map_index(int layer) { return cpp_automap_layer_map_index(layer); }
int automap_label_alloc() { return cpp_automap_label_alloc(); }
void automap_label_delete(int index) { cpp_automap_label_delete(index); }
void automap_labels_clear() { cpp_automap_labels_clear(); }
int automap_labels_reset_default() { return cpp_automap_labels_reset_default(); }
void cmd_save_map_labels() { cpp_cmd_save_map_labels(); }
void state_debug_help_enter() { cpp_state_debug_help_enter(); }
void state7_leave() { cpp_state7_leave(); }
void state7_frame() { cpp_state7_frame(); }
void state_credits_enter() { cpp_state_credits_enter(); }
void state_credits_frame() { cpp_state_credits_frame(); }

// ---- The world ------------------------------------------------------------------------------------------------------

static float out_f[2];
static int out_i[2];
struct range { void *p; size_t n; };
#define R(v) { (void *)&(v), sizeof(v) }
static range ranges[] = {
    R(automap_label_w), R(automap_label_h), R(automap_saved_scroll_x), R(automap_saved_scroll_y),
    R(automap_label_edit_mode), R(automap_layer_w), R(automap_layer_h), R(automap_centered), R(automap_mouse_mode),
    R(automap_label_text), R(automap_mask_bm), R(automap_label_blink_timer), R(automap_scale_x), R(automap_scale_y),
    R(automap_drag_start_mouse_x), R(automap_drag_start_mouse_y), R(automap_scroll_x), R(automap_scroll_y),
    R(automap_mask_tile_w), R(automap_mask_tile_h), R(automap_pressed_button), R(automap_mask_scale),
    R(automap_label_bm_w), R(automap_label_bm_h), R(automap_selected_label), R(automap_hover_label),
    R(automap_label_screen_pos), R(automap_you_are_here_w), R(automap_you_are_here_h), R(automap_label_cursor_on),
    R(automap_on_player_layer), R(automap_mask_w), R(automap_mask_h), R(automap_label_box_x), R(automap_label_box_y),
    R(automap_drag_start_scroll_x), R(automap_drag_start_scroll_y), R(automap_label_bm), R(automap_you_are_here_bm),
    R(automap_layer), R(automap_buttons), R(automap_label_editing), R(automap_camera_bm), R(automap_camera_bm_w),
    R(automap_camera_bm_h), R(Map_mask), R(Map_grid), R(Show_coordinates),
    R(pxo_login_state), R(worldmap_overlay_w), R(worldmap_overlay_h), R(worldmap_locations), R(worldmap_center_x),
    R(worldmap_center_y), R(worldmap_overlay_bm), R(worldmap_show_locations), R(automap_labels), R(automap_lower_right),
    R(automap_upper_left), R(automap_num_labels), R(automap_cells_x), R(automap_cells_z), R(automap_corners_found),
    R(state7_message), R(out_f), R(out_i), R(string_buffer), R(cursor_visible),
};
#undef R
static size_t world_size()
{
    size_t n = 0;
    for (auto &r : ranges)
        n += r.n;
    return n;
}
static void world_get(unsigned char *w)
{
    for (auto &r : ranges) {
        memcpy(w, r.p, r.n);
        w += r.n;
    }
}
static void world_set(const unsigned char *w)
{
    for (auto &r : ranges) {
        memcpy(r.p, w, r.n);
        w += r.n;
    }
}

static char strings[1000][24];
static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static float rndf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 1000000) / 1000000.0f; }
static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_M, KEY_C, KEY_I, KEY_R, KEY_S, KEY_DELETE, KEY_DELETE, KEY_ENTER,
                            KEY_BACKSPACE, KEY_BACKSPACE, KEY_L, KEY_L, 0x10, 0x11, 0x1e, 0x30, 0x39, 0xd2 };
static void rnd_text(char *t, int max)
{
    int n = rndi(max + 1);
    for (int i = 0; i < n; i++)
        t[i] = rndi(12) == 0 ? '\n' : (char)('a' + rndi(26));
    t[n] = 0;
}
static float rnd_odd_float()
{
    switch (rndi(40)) {
    case 0: return 0.0f;
    case 1: return -0.0f;
    case 2: return NAN;
    case 3: return INFINITY;
    case 4: return 1e20f;
    }
    return rndf(-2000.0f, 2000.0f);
}

static void random_world(int f)
{
    for (int i = 0; i < 9; i++) {
        ui_button_state *b = &automap_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50;
        b->y = rndi(800) - 50;
        b->w = rndi(500);
        b->h = rndi(300);
    }
    automap_label_w = rndi(300) - 5; automap_label_h = rndi(60);
    automap_saved_scroll_x = rndi(2000) - 1000; automap_saved_scroll_y = rndi(2000) - 1000;
    automap_label_edit_mode = rndi(3);
    automap_layer_w = rndi(10) == 0 ? 0 : rndi(2049); automap_layer_h = rndi(10) == 0 ? 0 : rndi(2049);
    automap_centered = rndi(2); automap_mouse_mode = rndi(9) - 1;
    rnd_text(automap_label_text, rndi(5) ? 40 : 120);
    automap_mask_bm = rndi(8) == 0 ? -1 : rndi(2800);
    memset(&automap_label_blink_timer, 0, sizeof automap_label_blink_timer);
    *(int *)&automap_label_blink_timer = rndi(2) ? -1 : rndi(5000);
    automap_scale_x = rndi(15) == 0 ? 0.0f : rndf(0.0f, 60.0f); automap_scale_y = rndi(15) == 0 ? 0.0f : rndf(0.0f, 60.0f);
    automap_drag_start_mouse_x = rndi(1100); automap_drag_start_mouse_y = rndi(800);
    automap_scroll_x = rndi(2000) - 1000; automap_scroll_y = rndi(2000) - 1000;
    automap_mask_tile_w = rndi(200); automap_mask_tile_h = rndi(200);
    automap_pressed_button = rndi(11) - 1;   // -1..9 (record pressed + 1 is at most 9: past the array by one at 9? no: < 9 tested)
    if (automap_pressed_button == 9) automap_pressed_button = 8;
    automap_mask_scale = rndf(0.0f, 3.0f);
    automap_label_bm_w = rndi(80); automap_label_bm_h = rndi(80);
    automap_num_labels = rndi(34);
    if (automap_num_labels > 32) automap_num_labels = 32;
    // The selected label is one of the labels (the Delete path removes it: label_delete with an index past the count
    // would memmove a negative size, in both).
    automap_selected_label = rndi(4) == 0 || !automap_num_labels ? -1 : rndi(automap_num_labels);
    automap_hover_label = rndi(32);
    for (int i = 0; i < 32; i++) {
        automap_label_screen_pos[i][0] = rndi(6) == 0 ? -1 : rndi(2600) - 200;
        automap_label_screen_pos[i][1] = rndi(6) == 0 ? -1 : rndi(2600) - 200;
        automap_label *l = &automap_labels[i];
        l->type = rndi(10) == 0 ? rndi(2) + 2 : rndi(2);
        l->x = rndf(-3000.0f, 3000.0f); l->z = rndf(-3000.0f, 3000.0f);
        l->layer = rndi(5) - 1;
        rnd_text(l->text, rndi(3) ? 20 : 31);
    }
    automap_you_are_here_w = rndi(64); automap_you_are_here_h = rndi(64);
    automap_label_cursor_on = rndi(2); automap_on_player_layer = rndi(2);
    automap_mask_w = rndi(10) == 0 ? 0 : rndi(256); automap_mask_h = rndi(10) == 0 ? 0 : rndi(256);
    automap_label_box_x = rndi(2000) - 1000; automap_label_box_y = rndi(2000) - 1000;
    automap_drag_start_scroll_x = rndi(2000) - 1000; automap_drag_start_scroll_y = rndi(2000) - 1000;
    automap_label_bm = rndi(2800); automap_you_are_here_bm = rndi(2800);
    automap_layer = rndi(10);
    automap_label_editing = rndi(2);
    automap_camera_bm = rndi(6) == 0 ? -1 : rndi(2800);
    automap_camera_bm_w = rndi(64); automap_camera_bm_h = rndi(64);
    Map_mask = rndi(3) != 0; Map_grid = rndi(3) == 0; Show_coordinates = rndi(2);

    pxo_login_state = rndi(5);
    worldmap_overlay_w = rndi(100); worldmap_overlay_h = rndi(100);
    for (int i = 0; i < WORLDMAP_NUM_LOCATIONS; i++) {
        worldmap_location *l = &worldmap_locations[i];
        l->flags = (unsigned)rndi(8);
        l->nav = (navpoint *)nav_mem[rndi(4)];
        l->scale = rndf(0.0f, 1.0f); l->angle = rndf(-7.0f, 7.0f);
        l->x = rndf(-100.0f, 1200.0f); l->y = rndf(-100.0f, 900.0f);
        l->label_x = rndf(-100.0f, 1200.0f); l->label_y = rndf(-100.0f, 900.0f);
        l->label_w = rndi(200) - 2; l->label_h = rndi(40) - 2;
        l->name = strings[rndi(1000)];
    }
    worldmap_center_x = rndf(-100.0f, 1200.0f); worldmap_center_y = rndf(-100.0f, 900.0f);
    worldmap_overlay_bm = rndi(6) == 0 ? -1 : rndi(2800);
    worldmap_show_locations = rndi(2);
    automap_upper_left.x = rnd_odd_float(); automap_upper_left.y = rndf(-10, 10); automap_upper_left.z = rnd_odd_float();
    automap_lower_right.x = rndi(20) == 0 ? automap_upper_left.x : rnd_odd_float();
    automap_lower_right.y = rndf(-10, 10);
    automap_lower_right.z = rndi(20) == 0 ? automap_upper_left.z : rnd_odd_float();
    automap_cells_x = rndi(5) == 0 ? rndi(3) - 1 : rndi(40); automap_cells_z = rndi(5) == 0 ? rndi(3) - 1 : rndi(40);
    automap_corners_found = rndi(3) ? 1 : 0;
    rnd_text(state7_message, rndi(3) ? 0 : 60);
    out_f[0] = out_f[1] = 0; out_i[0] = out_i[1] = 0;
    string_buffer[0] = 0;
    cursor_visible = rndi(2);

    // The other units.
    game_flags = (int)(rnd() & 0x800f);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40); path_tables = rndi(40);
    cur_level_index = rndi(51);
    if (f == RS_AUTOMAP_LABELS_RESET_DEFAULT && rndi(10) == 0)
        cur_level_index = -1;
    if ((f == RS_WORLDMAP_LOAD_OVERLAY || f == RS_WORLDMAP_INIT_LOCATIONS) && rndi(2))
        cur_level_index = 4;
    player_input[0] = rndi(4) == 0 ? 0x10 : (unsigned)rndi(16);
    calling_a_command_function = rndi(2); doing_help_for_comand = rndi(3) == 0; checking_status_for_command = rndi(2);
    arg_type = (unsigned)(rnd() & 0xc1);
    level_shopkeeper_count = rndi(5);
    for (int i = 0; i < MAX_LEVEL_SHOPKEEPERS; i++)
        level_shopkeepers[i].name = rndi(2) ? char_names[rndi(3)] : strings[rndi(1000)];
    ui_color_text.r = (unsigned char)rnd();
    uint32_t m = (uint32_t)rnd(); memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_string_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_line_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_rect_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_mode_automap_additive, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_mode_ui_bitmap, &m, 4);
    level_info.num_layers = rndi(12) - 1;
    if (level_info.num_layers > 10) level_info.num_layers = 10;
    for (int i = 0; i < 10; i++)
        level_info.layer_maps[i] = rndi(12) == 0 ? -1 : rndi(2800);
    for (int i = 0; i < 40; i++)
        level_info.layer_automap_index[i] = rndi(6) - 1;
    snprintf(level_info.script_name, sizeof level_info.script_name, "script%d", rndi(50));
    bool small = f == RS_AUTOMAP_CLEAR_ALL;
    for (int l = 0; l < NUM_LEVEL_SCRIPTS; l++)
        level_script_table[l].automap_layers = small ? (rndi(40) == 0 ? 1 : 0) - (rndi(60) == 0) : rndi(4) - (rndi(20) == 0);
    game_camera.yaw = rnd_odd_float() / 300.0f;
    for (int i = 0; i < 3; i++) {
        Character *c = (Character *)char_mem[i];
        c->pos.x = rndf(-3000.0f, 3000.0f); c->pos.y = rndf(-50.0f, 50.0f); c->pos.z = rndf(-3000.0f, 3000.0f);
        c->layer = rndi(40);
        c->flags = rndi(3) ? 0 : (unsigned)rnd();
        c->start_navpoint = nav_mem[rndi(4)];
    }
    for (int i = 0; i < 4; i++) {
        navpoint *n = (navpoint *)nav_mem[i];
        n->pos.x = rndf(-3000.0f, 3000.0f); n->pos.y = rndf(-50.0f, 50.0f); n->pos.z = rndf(-3000.0f, 3000.0f);
        n->layer = rndi(40);
    }
    cur_character = (Character *)char_mem[0];
    if (f == RS_WORLDMAP_FRAME && rndi(10) == 0)
        cur_character = NULL;
    // The lists: living_list -> char 1 -> char 2 -> living_list (or shorter); party_list -> player 0 -> player 1.
    Character *a = (Character *)char_mem[1], *b = (Character *)char_mem[2];
    if (rndi(5) == 0)
        living_list.live_next = &living_list;
    else {
        living_list.live_next = a;
        a->live_next = rndi(2) ? b : &living_list;
        b->live_next = &living_list;
    }
    Player *p0 = (Player *)player_mem[0], *p1 = (Player *)player_mem[1];
    p0->handle = rndi(1000); p1->handle = rndi(1000);
    if (rndi(5) == 0)
        party_list.next = &party_list;
    else {
        party_list.next = p0;
        p0->next = rndi(2) ? p1 : &party_list;
        p1->next = &party_list;
    }
    // The cursor near a target.
    int kind = rndi(6);
    if (kind == 0) {
        int on = rndi(9);
        game_mouse_x = automap_buttons[on].x + rndi(automap_buttons[on].w + 1);
        game_mouse_y = automap_buttons[on].y + rndi(automap_buttons[on].h + 1);
    } else if (kind == 1) {
        static const int vx[3] = { 14, 18, 22 }, vy[3] = { 78, 98, 125 };
        game_mouse_x = vx[resolution_index] + rndi(470);
        game_mouse_y = vy[resolution_index] + rndi(430);
    } else if (kind == 2 && automap_selected_label >= 0) {
        static const int vx[3] = { 14, 18, 22 }, vy[3] = { 78, 98, 125 };
        game_mouse_x = vx[resolution_index] + automap_scroll_x + automap_label_box_x + rndi(automap_label_w > 0 ? automap_label_w + 2 : 2);
        game_mouse_y = vy[resolution_index] + automap_scroll_y + automap_label_box_y + rndi(automap_label_h + 2);
    } else if (kind == 3) {
        // On the hovered label's marker (automap_labels_hover's hit test).
        static const int vx[3] = { 14, 18, 22 }, vy[3] = { 78, 98, 125 };
        int h = automap_hover_label;
        game_mouse_x = automap_label_screen_pos[h][0] + vx[resolution_index] - automap_label_bm_w / 2 + automap_scroll_x
                       + rndi(automap_label_bm_w + 1);
        game_mouse_y = automap_label_screen_pos[h][1] + vy[resolution_index] - automap_label_bm_h / 2 + automap_scroll_y
                       + rndi(automap_label_bm_h + 1);
    } else {
        game_mouse_x = rndi(1100) - 50;
        game_mouse_y = rndi(800) - 50;
    }
    localize_strings[639] = rndi(4) ? (char *)"%d of %d" : (char *)"%d / %d layers";
}

enum { F_COUNT = RS_AUTOMAP_COUNT };
static const char *const fn_names[F_COUNT] = {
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

static gr_vertex arg_vertex;

// One side of a call: returns the function's result (float bits for float results, 0 for void).
static long long run(int f, bool rust, int a, int b, int c, int d, float x, float y)
{
#define V(id, rs, name, ...) case id: rust ? rs(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define RT(id, rs, name, ...) case id: return rust ? rs(__VA_ARGS__) : cpp_##name(__VA_ARGS__);
#define RF(id, rs, name, ...) case id: return (long long)fb(rust ? rs(__VA_ARGS__) : cpp_##name(__VA_ARGS__));
    worldmap_location *loc = &worldmap_locations[b & 7];
    switch (f) {
    V(RS_AUTOMAP_LOAD_BITMAPS, rs_automap_load_bitmaps, automap_load_bitmaps)
    V(RS_AUTOMAP_INIT, rs_automap_init, automap_init)
    V(RS_AUTOMAP_LEAVE, rs_automap_leave, automap_leave)
    V(RS_AUTOMAP_SELECT_LABEL, rs_automap_select_label, automap_select_label, a)
    V(RS_AUTOMAP_CENTER_ON_PLAYER, rs_automap_center_on_player, automap_center_on_player)
    V(RS_AUTOMAP_LABELS_UPDATE_POSITIONS, rs_automap_labels_update_positions, automap_labels_update_positions)
    V(RS_AUTOMAP_SHOW_PLAYER_LAYER, rs_automap_show_player_layer, automap_show_player_layer)
    V(RS_AUTOMAP_SET_LAYER, rs_automap_set_layer, automap_set_layer, a)
    V(RS_AUTOMAP_UPDATE_LAYER_BUTTONS, rs_automap_update_layer_buttons, automap_update_layer_buttons)
    RT(RS_AUTOMAP_FRAME, rs_automap_frame, automap_frame, a)
    RT(RS_AUTOMAP_HANDLE_CLICK, rs_automap_handle_click, automap_handle_click, a)
    RT(RS_AUTOMAP_MAP_POINT_REVEALED, rs_automap_map_point_revealed, automap_map_point_revealed, a, b, c != 0)
    V(RS_AUTOMAP_UPDATE_BUTTONS, rs_automap_update_buttons, automap_update_buttons)
    V(RS_AUTOMAP_BUTTON_ACTION, rs_automap_button_action, automap_button_action, a)
    V(RS_AUTOMAP_LAYER_DOWN, rs_automap_layer_down, automap_layer_down)
    V(RS_AUTOMAP_LAYER_UP, rs_automap_layer_up, automap_layer_up)
    V(RS_AUTOMAP_DRAG_SCROLL, rs_automap_drag_scroll, automap_drag_scroll)
    V(RS_AUTOMAP_ADD_LABEL_AT_MOUSE, rs_automap_add_label_at_mouse, automap_add_label_at_mouse)
    RT(RS_AUTOMAP_MOUSE_TO_MAP_CELL, rs_automap_mouse_to_map_cell, automap_mouse_to_map_cell, &out_i[0], &out_i[1], a, b)
    V(RS_AUTOMAP_MAP_TO_WORLD, rs_automap_map_to_world, automap_map_to_world, &out_f[0], &out_f[1], a, b)
    RT(RS_AUTOMAP_LABEL_TEXT_INPUT, rs_automap_label_text_input, automap_label_text_input, a)
    V(RS_AUTOMAP_LABEL_BOX_HOVER, rs_automap_label_box_hover, automap_label_box_hover)
    V(RS_AUTOMAP_LABELS_HOVER, rs_automap_labels_hover, automap_labels_hover)
    V(RS_AUTOMAP_DRAW, rs_automap_draw, automap_draw)
    V(RS_AUTOMAP_DRAW_MAP, rs_automap_draw_map, automap_draw_map)
    V(RS_AUTOMAP_DRAW_LABEL, rs_automap_draw_label, automap_draw_label, a)
    V(RS_AUTOMAP_DRAW_TITLE, rs_automap_draw_title, automap_draw_title)
    RT(RS_AUTOMAP_GET_PANEL_WIDTH, rs_automap_get_panel_width, automap_get_panel_width)
    RT(RS_AUTOMAP_MOUSE_IN_PANEL, rs_automap_mouse_in_panel, automap_mouse_in_panel, a, b)
    V(RS_CMD_MAP_MASK, rs_automap_cmd_map_mask, cmd_map_mask)
    V(RS_CMD_MAP_GRID, rs_automap_cmd_map_grid, cmd_map_grid)
    V(RS_CMD_SHOW_COORDINATES, rs_automap_cmd_show_coordinates, cmd_show_coordinates)
    V(RS_CMD_RESET_MAP_LABELS, rs_automap_cmd_reset_map_labels, cmd_reset_map_labels)
    V(RS_PXO_LOGIN_RESET, rs_automap_pxo_login_reset, pxo_login_reset)
    V(RS_WORLDMAP_LOAD_OVERLAY, rs_automap_worldmap_load_overlay, worldmap_load_overlay)
    V(RS_WORLDMAP_INIT_LOCATIONS, rs_automap_worldmap_init_locations, worldmap_init_locations)
    RT(RS_WORLDMAP_FRAME, rs_automap_worldmap_frame, worldmap_frame, a)
    RF(RS_WORLDMAP_MARKER_SCALE_FOR_DISTANCE, rs_automap_worldmap_marker_scale_for_distance, worldmap_marker_scale_for_distance, x)
    RF(RS_WORLDMAP_MARKER_SCREEN_ANGLE, rs_automap_worldmap_marker_screen_angle, worldmap_marker_screen_angle, &arg_vertex)
    V(RS_WORLDMAP_MARKER_PLACE_ON_EDGE, rs_automap_worldmap_marker_place_on_edge, worldmap_marker_place_on_edge, loc)
    V(RS_WORLDMAP_MARKER_CLAMP_TO_EDGE, rs_automap_worldmap_marker_clamp_to_edge, worldmap_marker_clamp_to_edge, loc)
    V(RS_WORLDMAP_CENTER_LABEL, rs_automap_worldmap_center_label, worldmap_center_label, loc, &arg_vertex)
    V(RS_WORLDMAP_DRAW_LOCATIONS, rs_automap_worldmap_draw_locations, worldmap_draw_locations)
    V(RS_WORLDMAP_DRAW_LOCATION, rs_automap_worldmap_draw_location, worldmap_draw_location, loc)
    V(RS_AUTOMAP_CLEAR_ALL, rs_automap_clear_all, automap_clear_all)
    V(RS_AUTOMAP_FIND_MAP_CORNERS, rs_automap_find_map_corners, automap_find_map_corners)
    V(RS_AUTOMAP_REVEAL_AROUND_PARTY, rs_automap_reveal_around_party, automap_reveal_around_party)
    V(RS_AUTOMAP_WORLD_TO_MAP, rs_automap_world_to_map, automap_world_to_map, &out_f[0], &out_f[1], x, y)
    V(RS_AUTOMAP_GET_WORLD_SCALE, rs_automap_get_world_scale, automap_get_world_scale, &out_f[0], &out_f[1])
    V(RS_AUTOMAP_WORLD_TO_REVEAL_CELL, rs_automap_world_to_reveal_cell, automap_world_to_reveal_cell, &out_i[0], &out_i[1], x, y)
    RT(RS_AUTOMAP_HAS_MAP_CORNERS, rs_automap_has_map_corners, automap_has_map_corners)
    RT(RS_AUTOMAP_IS_CELL_REVEALED, rs_automap_is_cell_revealed, automap_is_cell_revealed, a, b, c, d)
    V(RS_AUTOMAP_REVEAL_CELL, rs_automap_reveal_cell, automap_reveal_cell, a, b, c, d, (c ^ d) & 1)
    RT(RS_AUTOMAP_LAYER_MAP_INDEX, rs_automap_layer_map_index, automap_layer_map_index, a)
    RT(RS_AUTOMAP_LABEL_ALLOC, rs_automap_label_alloc, automap_label_alloc)
    V(RS_AUTOMAP_LABEL_DELETE, rs_automap_label_delete, automap_label_delete, a)
    V(RS_AUTOMAP_LABELS_CLEAR, rs_automap_labels_clear, automap_labels_clear)
    RT(RS_AUTOMAP_LABELS_RESET_DEFAULT, rs_automap_labels_reset_default, automap_labels_reset_default)
    V(RS_CMD_SAVE_MAP_LABELS, rs_automap_cmd_save_map_labels, cmd_save_map_labels)
    V(RS_STATE_DEBUG_HELP_ENTER, rs_automap_state_debug_help_enter, state_debug_help_enter)
    V(RS_STATE7_LEAVE, rs_automap_state7_leave, state7_leave)
    V(RS_STATE7_FRAME, rs_automap_state7_frame, state7_frame)
    V(RS_STATE_CREDITS_ENTER, rs_automap_state_credits_enter, state_credits_enter)
    V(RS_STATE_CREDITS_FRAME, rs_automap_state_credits_frame, state_credits_frame)
    }
#undef V
#undef RT
#undef RF
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 640000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    trace_calls = argc > 4;
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }

    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wc = (unsigned char *)malloc(ws), *wr = (unsigned char *)malloc(ws);
    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long cs = 0; cs < cases; cs++) {
        int f = (int)(cs % F_COUNT);
        random_world(f);
        int a = rndi(2000) - 500, b = rndi(2000) - 500, c = rndi(100), d = rndi(100);
        float x = rnd_odd_float(), y = rnd_odd_float();
        switch (f) {
        case RS_AUTOMAP_FRAME: case RS_AUTOMAP_HANDLE_CLICK: case RS_AUTOMAP_LABEL_TEXT_INPUT: case RS_WORLDMAP_FRAME:
            a = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
            break;
        case RS_AUTOMAP_SELECT_LABEL: a = rndi(34) - 2; break;
        case RS_AUTOMAP_SET_LAYER: a = rndi(15) - 2; break;
        case RS_AUTOMAP_BUTTON_ACTION: a = rndi(12) - 1; break;
        case RS_AUTOMAP_DRAW_LABEL: a = automap_num_labels ? rndi(automap_num_labels) : 0; break;
        case RS_AUTOMAP_IS_CELL_REVEALED: case RS_AUTOMAP_REVEAL_CELL:
            a = rndi(56) - 2; b = rndi(6) - 1; c = rndi(70) - 3; d = rndi(70) - 3;
            break;
        case RS_AUTOMAP_LAYER_MAP_INDEX: a = rndi(40); break;
        case RS_AUTOMAP_MOUSE_TO_MAP_CELL:
            if (rndi(2)) {   // near the map's top left corner (the >= 0 tests)
                static const int vx[3] = { 14, 18, 22 }, vy[3] = { 78, 98, 125 };
                a = vx[resolution_index] + automap_scroll_x + rndi(8) - 3;
                b = vy[resolution_index] + automap_scroll_y + rndi(8) - 3;
            }
            break;
        case RS_AUTOMAP_LABEL_DELETE:
            // index < the count, or out of range (the early return): the C++'s memmove size is negative otherwise.
            a = rndi(4) == 0 ? (rndi(2) ? -1 - rndi(3) : 32 + rndi(3)) : (automap_num_labels ? rndi(automap_num_labels) : -1);
            break;
        case RS_WORLDMAP_MARKER_SCALE_FOR_DISTANCE: x = rndi(10) == 0 ? x : rndf(-20.0f, 120.0f); break;
        }
        if (f == RS_AUTOMAP_DRAW_LABEL && automap_num_labels == 0)
            automap_num_labels = 1;
        arg_vertex.sx = rnd_odd_float(); arg_vertex.sy = rnd_odd_float();
        world_get(w0);
        case_seed = rnd();
        if (argc > 3) {   // a third argument: each case named on stderr before it runs (to find a crash)
            fprintf(stderr, "%ld %s\n", cs, fn_names[f]);
            fflush(stderr);
        }

        cur_log = &log_c; log_c.n = 0; log_c.h = 0; call_no = 0;
        long long vc = run(f, false, a, b, c, d, x, y);
        if (argc > 3) {
            fprintf(stderr, "  C++ done (a %d, mode %d, sel %d, n %d)\n", a, automap_mouse_mode, automap_selected_label, automap_num_labels);
            fflush(stderr);
        }
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; log_r.h = 0; call_no = 0;
        long long vr = run(f, true, a, b, c, d, x, y);
        world_get(wr);

        calls[f]++;
        int nk = log_c.n < LOG_MAX ? log_c.n : LOG_MAX;
        bool same_log = log_c.n == log_r.n && log_c.h == log_r.h && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * nk);
        bool same_world = !memcmp(wc, wr, ws);
        // A NaN result (float bits) counts as equal to another NaN.
        bool same_v = vc == vr;
        if (!same_v && (f == RS_WORLDMAP_MARKER_SCALE_FOR_DISTANCE || f == RS_WORLDMAP_MARKER_SCREEN_ANGLE)) {
            uint32_t uc = (uint32_t)vc, ur = (uint32_t)vr;
            same_v = (uc & 0x7f800000u) == 0x7f800000u && (uc & 0x7fffff) && (ur & 0x7f800000u) == 0x7f800000u && (ur & 0x7fffff);
        }
        if (!same_v || !same_log || !same_world) {
            if (diffs[f] < 3) {
                int at = 0;
                while (at < nk && at < log_r.n && log_c.v[at] == log_r.v[at])
                    at++;
                printf("  differs: %s case %ld (a %d b %d c %d d %d): result %llx / %llx, log %d / %d (first at %d: %llx / %llx), world %s\n",
                       fn_names[f], cs, a, b, c, d, vc, vr, log_c.n, log_r.n, at,
                       at < nk ? (unsigned long long)log_c.v[at] : 0ull, at < log_r.n && at < LOG_MAX ? (unsigned long long)log_r.v[at] : 0ull,
                       same_world ? "same" : "differs");
                if (!same_world) {
                    size_t o = 0;
                    while (o < ws && wc[o] == wr[o])
                        o++;
                    size_t base = 0;
                    for (auto &r : ranges) {
                        if (o < base + r.n) {
                            printf("    world range %d +%zu: %02x / %02x\n", (int)(&r - ranges), o - base, wc[o], wr[o]);
                            break;
                        }
                        base += r.n;
                    }
                }
            }
            diffs[f]++;
            total++;
        }
    }
    printf("automap difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-38s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("automap difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
