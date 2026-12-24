// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module saveload (the save and load
// screen, screen 8: game/new_saveload.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_SAVELOAD.
// Not original code. Notes: src/rust/notes/saveload.md.
//
// The public names of 36 of the unit's 38 functions are defined here (the unit's own bodies are cpp_<name> under
// RUST_SAVELOAD, include/engine/rust/saveload_rust.h); saveload_save_to_slot and saveload_delete_save stay C++ (a File
// local with a destructor) and the Rust calls them through shims. --rust: each forwards to the Rust export
// rs_saveload_<name>. Check build (--rust-check), the outermost call only (the depth guard):
// - compared (Rust first on a snapshot of the unit's .bss without the two thumbnail pixel buffers, which only the
//   trace-only capture writes; the snapshot written back, the C++, results and bytes compared; the game keeps the
//   C++'s): saveload_update_save_button, saveload_update_mode_buttons, saveload_update_scrollbar,
//   saveload_mouse_in_panel, saveload_update_select_button, saveload_update_delete_button, saveload_page_up,
//   saveload_page_down, saveload_scroll_up, saveload_scroll_down, saveload_drag_scrollbar, saveload_format_level_name
//   (the out string compared);
//   with the save files read twice (Rust, then C++): saveload_refresh, saveload_scan_saves, saveload_load_thumbnail,
//   saveload_hover_thumbnail. The reads write only savegame_state's buffer (the header and thumbnail part
//   read_thumbnail_file reads) and savegame_file_version, which the snapshot adds; FileTrace of a check build shows
//   those reads twice. Outside repeatable runs (the real clock) the save screen's new row reads time() on both sides:
//   a second boundary between the two calls would be logged as a difference (never seen; the fixed clock of the
//   repeatable runs gives both the same value);
//   and these when the call cannot act on the world:
//     saveload_handle_input: no Esc, no double click, and no press on an enabled auto-repeat button (the scroll
//       arrows act at once: a sound, saveload_button_action);
//     saveload_update_buttons: no release or auto-repeat would call saveload_button_action;
//     saveload_frame: the message box is up (it returns at once), or mode 2 / 3, or mode 0 / 1 with the predicates
//       above.
//   The predictions use only the pure queries the functions call themselves (point_in_rect, mouse_was_pressed,
//   mouse_was_double_clicked, mouse_is_down, the button timer's valid / elapsed, ui_message_box_is_active).
// - trace-only (they load bitmaps, render, pause, open screens or message boxes, play sounds, write or load saves, or
//   draw): saveload_load_bitmaps, saveload_init, saveload_leave, saveload_close, saveload_save_or_load,
//   saveload_try_save, saveload_load_selected, saveload_confirm_overwrite, saveload_confirm_overwrite_cb,
//   saveload_button_action, saveload_confirm_delete, the five draws, saveload_capture_thumbnail.
// No function of the unit draws a random number. Differences go to experimental.log ("rust saveload: <name> differs
// ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// The planted faults (acceptance only, as status's RustStatusFault): the glue reads [Debug] RustSaveloadFault at the
// first frame into the Rust's rs_saveload_fault (1 a state fault, 2 a draw fault: saveload.rs; 0 or absent in every
// normal run) and logs "PLANTED FAULT". Set it only through a scenario's #ini line. The C++ has no fault.
#ifdef RUST_SAVELOAD
#ifndef RUST_SAVELOAD_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/saveload.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include <time.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/localize/localize.h"
#include "vsdk/vfile/file.h"
#include "engine/gamesound/gamesound.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_saveload.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "engine/rust/saveload_rust.h"
#include "modern/repro_time.h"
// The snapshot of the calls that read a save holds the read part of savegame_state's buffer (0xef16 bytes) and the
// unit's list (0x2700 bytes).
#define RG_SNAP_BYTES 0x20000
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // Under FIXED_BUILD, gr_string, gr_bitmap_stretched are the widescreen wrappers, as in the unit; keep it last

// The unit's data the glue reads (no header declares them).
struct saveload_entry_glue {
    char filename[0x20];
    int level, script;
    float level_time;
    time_t time;
    char name[0x100];
};
static_assert(sizeof(saveload_entry_glue) == 0x138, "rust_saveload: saveload_entry");
extern bool saveload_cursor_visible, saveload_scrollbar_visible, saveload_editing_name, saveload_list_pressed;
extern bool saveload_save_mode;
extern int saveload_num_saves, saveload_drag_start_thumb_y, saveload_scroll_pos, saveload_pressed_button;
extern int saveload_thumb_bm_w, saveload_thumb_bm_h, saveload_scrollbar_bm, saveload_mouse_mode, saveload_hover_row;
extern int saveload_drag_start_mouse_y, saveload_thumb_x, saveload_thumb_y, saveload_selected_row;
extern int saveload_thumb_w, saveload_thumb_h, saveload_thumbnail_bm;
extern unsigned int saveload_flags;
extern RealtimeTimer saveload_cursor_timer, saveload_button_timer;
extern ui_button_state saveload_buttons[23];
extern ui_button_def saveload_button_defs[23];
extern saveload_entry_glue saveload_entries[32];
extern char saveload_name_input[256];
extern const int saveload_list_pos[3][2];
extern const int saveload_list_w[3];
extern const int saveload_list_page[3];

static const char *const fn_names[RS_SAVELOAD_COUNT] = {
    "saveload_load_bitmaps", "saveload_init", "saveload_update_save_button", "saveload_refresh",
    "saveload_update_mode_buttons", "saveload_scan_saves", "saveload_update_scrollbar", "saveload_load_thumbnail",
    "saveload_leave", "saveload_mouse_in_panel", "saveload_frame", "saveload_update_select_button",
    "saveload_update_delete_button", "saveload_handle_input", "saveload_page_up", "saveload_page_down",
    "saveload_close", "saveload_save_or_load", "saveload_try_save", "saveload_load_selected",
    "saveload_confirm_overwrite", "saveload_confirm_overwrite_cb", "saveload_button_action", "saveload_scroll_up",
    "saveload_scroll_down", "saveload_confirm_delete", "saveload_update_buttons", "saveload_hover_thumbnail",
    "saveload_drag_scrollbar", "saveload_draw", "saveload_draw_list", "saveload_format_level_name",
    "saveload_draw_info", "saveload_draw_thumbnail", "saveload_draw_scrollbar", "saveload_capture_thumbnail",
};
// 1 = compared (some calls only: frame, handle_input, update_buttons; above).
static const unsigned char fn_checked[RS_SAVELOAD_COUNT] = {
    0, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0,
};
RG_COUNTERS(RS_SAVELOAD_COUNT);
RG_MODULE(M, "saveload", RS_SAVELOAD_COUNT, fn_names, rs_saveload_counters, fn_checked);
#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#endif
#ifdef RUST_SAVELOAD_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifdef FIXED_BUILD
static void report(const char *when)
{
    char extra[320];
    snprintf(extra, sizeof extra,
             "; events (Rust): localtime NULL (the C++ would crash) %llu, empty last line cut (the C++ writes before its "
             "buffer) %llu, scrollbar tile height 0 (the C++ would divide by zero) %llu",
             rs_saveload_counters[RS_SAVELOAD_EV_LOCALTIME_NULL], rs_saveload_counters[RS_SAVELOAD_EV_EMPTY_LINE],
             rs_saveload_counters[RS_SAVELOAD_EV_SCROLL_DIV0]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_saveload_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_saveload_fault = exp_ini_int("Debug", "RustSaveloadFault", 0);
        if (rs_saveload_fault)
            exp_log("rust saveload: PLANTED FAULT %d ([Debug] RustSaveloadFault): a test run, not a game", rs_saveload_fault);
        exp_log("rust saveload: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_saveload_level_loaded() {}
#endif

// ---- The shims (the Rust's calls out of the unit) ------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_saveload: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}
static RealtimeTimer *timer_of(int t) { return t ? &saveload_cursor_timer : &saveload_button_timer; }

extern "C" {
// The message box callbacks the Rust passes: the public names (the same pointers the C++ passes). `extern`: a const at
// namespace scope would otherwise have internal linkage.
extern void (*const saveload_cb_ptr_confirm_overwrite_cb)(int);
extern void (*const saveload_cb_ptr_delete_save)(int);
void (*const saveload_cb_ptr_confirm_overwrite_cb)(int) = saveload_confirm_overwrite_cb;
void (*const saveload_cb_ptr_delete_save)(int) = saveload_delete_save;

#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float saveload_cb_ui_get_scale() { return ui_get_scale(); }
int saveload_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void saveload_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
int saveload_cb_bm_create(int format, int w, int h, void *data, void *palette, int a6)
{
    return bm_create(format, w, h, data, palette, a6);
}
bool saveload_cb_game_is_paused() { return game_is_paused(); }
void saveload_cb_game_pause(int a, int b) { game_pause(a, b); }
void saveload_cb_game_unpause() { game_unpause(); }
int saveload_cb_savegame_location_allowed() { return savegame_location_allowed(); }
#endif
void saveload_cb_file_find_files(file_find_node *list, int path_id, const char *pattern, int flags)
{
    file_find_files(list, path_id, pattern, flags, 0);
}
void saveload_cb_delete_node(file_find_node *node) { delete node; }
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool saveload_cb_exp_autosave_enabled()
{
#ifdef EXPERIMENTAL_BUILD
    return exp_autosave_enabled();
#else
    return false;
#endif
}
#endif
int saveload_cb_strnicmp(const char *a, const char *b, int n) { return _strnicmp(a, b, n); }
int saveload_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
int saveload_cb_read_info(const char *filename, char *level_name, char *script_name, int *unk_a8, float *level_time,
                          char *description, int *version)
{
    return savegame_state.read_info(filename, level_name, script_name, unk_a8, level_time, description, version);
}
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int saveload_cb_read_thumbnail_file(const char *filename, int unk) { return savegame_state.read_thumbnail_file(filename, unk); }
void saveload_cb_set_pending_load(const char *filename, int slot) { savegame_state.set_pending_load(filename, slot); }
int saveload_cb_level_script_find(const char *name) { return level_script_find(name); }
int saveload_cb_level_script_find_index(int level, const char *script) { return level_script_find_index(level, script); }
#endif
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *saveload_cb_level_script_name(int level) { return level_script_table[level].name; }
void *saveload_cb_conversation_save_entry(int index) { return conversation_save_table[index]; }
#endif
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void saveload_cb_game_change_level(const char *filename, void *arg) { game_change_level(filename, arg); }
#endif
void saveload_cb_exp_repro_epoch()
{
#ifdef FIXED_BUILD
    exp_repro_epoch();
#endif
}
// The unit's time() is modern_repro_time under MODERN_BUILD (helper_trace's fixed clock of the repeatable runs, the
// real clock otherwise: modern/repro_time.h); the Rust reads the same clock.
long long saveload_cb_time(long long *t)
{
    time_t now;
    modern_repro_time(&now);
    *t = (long long)now;
    return (long long)now;
}
struct tm *saveload_cb_localtime(const long long *t)
{
    time_t v = (time_t)*t;
    return localtime(&v);
}
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool saveload_cb_ui_message_box_is_active() { return ui_message_box_is_active(); }
void saveload_cb_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                                     void (*callback)(int), int flags)
{
    ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags);
}
void saveload_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
void saveload_cb_hud_show_message(const char *text) { hud_show_message(text); }
int saveload_cb_save_to_slot() { return saveload_save_to_slot(); }
bool saveload_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool saveload_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool saveload_cb_mouse_was_double_clicked(int button) { return mouse_was_double_clicked(button); }
bool saveload_cb_mouse_is_down(int button) { return mouse_is_down(button); }
void saveload_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
int saveload_cb_key_to_ascii(int key) { return key_to_ascii(key); }
#endif
void saveload_cb_timer_invalidate(int t) { timer_of(t)->invalidate(); }
void saveload_cb_timer_set_timeout(int t, int ms) { timer_of(t)->SetTimeout(ms); }
bool saveload_cb_timer_valid(int t) { return timer_of(t)->valid(); }
bool saveload_cb_timer_elapsed(int t) { return timer_of(t)->elapsed(); }
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int saveload_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
char *saveload_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
#endif
int saveload_cb_sprintf_ii(char *out, const char *f, int a, int b) { return sprintf(out, f, a, b); }
int saveload_cb_sprintf_iis(char *out, const char *f, int a, int b, const char *s) { return sprintf(out, f, a, b, s); }
int saveload_cb_sprintf_sii(char *out, const char *f, const char *s, int a, int b) { return sprintf(out, f, s, a, b); }
int saveload_cb_sprintf_s(char *out, const char *f, const char *s) { return sprintf(out, f, s); }
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *saveload_cb_gr_string_truncate_ellipsis(char *dest, const char *s, int max_w, int font)
{
    return gr_string_truncate_ellipsis(dest, s, max_w, font);
}
void saveload_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void saveload_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
int saveload_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void saveload_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
#endif
// The widescreen wrappers under FIXED_BUILD (ui_shift.h, included last): ui_gr_string, ui_gr_bitmap_stretched, as the
// unit's own calls.
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void saveload_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
void saveload_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
void saveload_cb_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode)
{
    gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode));
}
int saveload_cb_gr_split_str(int *lengths, int *starts, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(lengths, starts, s, max_w, max_lines, ignore, font);
}
#endif
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float saveload_cb_camera_fov() { return camera_fov; }
#endif
void *saveload_cb_camera_view_orient() { return &camera_view_orient; }
void *saveload_cb_camera_view_pos() { return &camera_view_pos; }
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void saveload_cb_gr_setup_3d(void *orient, void *pos, float fov, bool zbuffer, int a5)
{
    gr_setup_3d((matrix *)orient, (vector3 *)pos, fov, zbuffer, a5);
}
void saveload_cb_gr_clear() { gr_clear(); }
void saveload_cb_levelrender_render_scene() { levelrender_render_scene(); }
int saveload_cb_gr_read_backbuffer(int x, int y, int w, int h, void *buf) { return gr_read_backbuffer(x, y, w, h, buf); }
void saveload_cb_gr_mark_texture_dirty(int bm) { gr_mark_texture_dirty(bm); }
#endif
}

// The thumbnail capture's clip: unshifted, as the unit's FIXED_BUILD block before saveload_capture_thumbnail does
// (ui_shift.h's names undone here, then restored).
#ifdef FIXED_BUILD
#undef gr__set_clip
#undef set_clip
#undef gr_get_clip
#define gr__set_clip gr::set_clip
#endif
extern "C" {
#ifndef RUST_SAVELOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void saveload_cb_gr_get_clip_plain(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void saveload_cb_gr_set_clip_plain(int x, int y, int w, int h) { gr__set_clip(x, y, w, h); }
#endif
}
#ifdef FIXED_BUILD
#undef gr__set_clip
#define gr__set_clip gr::ui_set_clip
#define set_clip ui_set_clip
#define gr_get_clip ui_gr_get_clip
#endif

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_SAVELOAD_CHECK

void saveload_load_bitmaps() { rs_saveload_load_bitmaps(); }
void saveload_init(bool save_mode, bool in_game) { rs_saveload_init(save_mode, in_game); }
void saveload_update_save_button() { rs_saveload_update_save_button(); }
void saveload_refresh(bool save_mode) { rs_saveload_refresh(save_mode); }
void saveload_update_mode_buttons() { rs_saveload_update_mode_buttons(); }
void saveload_scan_saves() { rs_saveload_scan_saves(); }
void saveload_update_scrollbar() { rs_saveload_update_scrollbar(); }
void saveload_load_thumbnail(int row) { rs_saveload_load_thumbnail(row); }
void saveload_leave() { rs_saveload_leave(); }
bool saveload_mouse_in_panel(int x, int y) { return rs_saveload_mouse_in_panel(x, y); }
int saveload_frame(int key) { return rs_saveload_frame(key); }
void saveload_update_select_button() { rs_saveload_update_select_button(); }
void saveload_update_delete_button() { rs_saveload_update_delete_button(); }
int saveload_handle_input(int key) { return rs_saveload_handle_input(key); }
void saveload_page_up() { rs_saveload_page_up(); }
void saveload_page_down() { rs_saveload_page_down(); }
void saveload_close() { rs_saveload_close(); }
void saveload_save_or_load() { rs_saveload_save_or_load(); }
int saveload_try_save() { return rs_saveload_try_save(); }
int saveload_load_selected() { return rs_saveload_load_selected(); }
void saveload_confirm_overwrite() { rs_saveload_confirm_overwrite(); }
void saveload_confirm_overwrite_cb(int button) { rs_saveload_confirm_overwrite_cb(button); }
void saveload_button_action(int button) { rs_saveload_button_action(button); }
void saveload_scroll_up() { rs_saveload_scroll_up(); }
void saveload_scroll_down() { rs_saveload_scroll_down(); }
void saveload_confirm_delete() { rs_saveload_confirm_delete(); }
void saveload_update_buttons() { rs_saveload_update_buttons(); }
void saveload_hover_thumbnail() { rs_saveload_hover_thumbnail(); }
void saveload_drag_scrollbar() { rs_saveload_drag_scrollbar(); }
void saveload_draw() { rs_saveload_draw(); }
void saveload_draw_list() { rs_saveload_draw_list(); }
void saveload_format_level_name(char *out, int level) { rs_saveload_format_level_name(out, level); }
void saveload_draw_info() { rs_saveload_draw_info(); }
void saveload_draw_thumbnail() { rs_saveload_draw_thumbnail(); }
void saveload_draw_scrollbar() { rs_saveload_draw_scrollbar(); }
void saveload_capture_thumbnail() { rs_saveload_capture_thumbnail(); }

#else

static rg_snapshot snap;

// The unit's .bss without the two thumbnail pixel buffers (only the trace-only capture writes them); with_save: also
// what reading a save writes (savegame::read_info / read_thumbnail_file: the header and thumbnail part of the buffer,
// savegame_file_version).
static void snap_unit(bool with_save)
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, saveload_cursor_visible);
    RG_SNAP_VAR(&snap, saveload_num_saves);
    RG_SNAP_VAR(&snap, saveload_buttons);
    RG_SNAP_VAR(&snap, saveload_drag_start_thumb_y);
    RG_SNAP_VAR(&snap, saveload_scroll_pos);
    RG_SNAP_VAR(&snap, saveload_pressed_button);
    RG_SNAP_VAR(&snap, saveload_thumb_bm_w);
    RG_SNAP_VAR(&snap, saveload_thumb_bm_h);
    RG_SNAP_VAR(&snap, saveload_scrollbar_bm);
    RG_SNAP_VAR(&snap, saveload_mouse_mode);
    RG_SNAP_VAR(&snap, saveload_hover_row);
    RG_SNAP_VAR(&snap, saveload_scrollbar_visible);
    RG_SNAP_VAR(&snap, saveload_button_timer);
    RG_SNAP_VAR(&snap, saveload_drag_start_mouse_y);
    RG_SNAP_VAR(&snap, saveload_flags);
    RG_SNAP_VAR(&snap, saveload_thumb_x);
    RG_SNAP_VAR(&snap, saveload_thumb_y);
    RG_SNAP_VAR(&snap, saveload_selected_row);
    RG_SNAP_VAR(&snap, saveload_editing_name);
    RG_SNAP_VAR(&snap, saveload_cursor_timer);
    RG_SNAP_VAR(&snap, saveload_list_pressed);
    RG_SNAP_VAR(&snap, saveload_entries);
    RG_SNAP_VAR(&snap, saveload_name_input);
    RG_SNAP_VAR(&snap, saveload_thumb_w);
    RG_SNAP_VAR(&snap, saveload_thumb_h);
    RG_SNAP_VAR(&snap, saveload_save_mode);
    RG_SNAP_VAR(&snap, saveload_thumbnail_bm);
    if (with_save) {
        if (savegame_state.buffer && savegame_state.header.size + savegame_state.thumbnail.size > 0)
            rg_snap_add(&snap, "savegame_state.buffer", savegame_state.buffer,
                        (size_t)(savegame_state.header.size + savegame_state.thumbnail.size));
        RG_SNAP_VAR(&snap, savegame_file_version);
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
#define COMPARE_VOID(id, save, rs_call, cpp_call)                                                                      \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit(save);                                                                                               \
        rs_call;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_RET(T, id, save, rs_call, cpp_call)                                                                    \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit(save);                                                                                               \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (int)r, (int)v);                                                                         \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)

// ---- The "cannot act" predictions (pure queries only) ----------------------------------------------------------------

// saveload_handle_input would act: Esc (the screen closes), a double click (a row would save or load), or a press on
// the first lit button when it is an auto-repeat button (flag 4 without flag 2: the scroll arrows act at once).
static bool input_would_act(int key)
{
    if (key == KEY_ESC)
        return true;
    if (mouse_was_double_clicked(0))
        return true;
    for (int i = 0; i < 23; i++) {
        ui_button_state *b = &saveload_buttons[i];
        ui_button_def *d = &saveload_button_defs[i];
        if (!(b->flags & 4) && (d->flags & 7) && point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h))
            return !(d->flags & 2) && (d->flags & 4) && mouse_was_pressed(0);
    }
    return false;
}

// saveload_update_buttons would call saveload_button_action: record pressed + 1 lit or under the cursor, and the
// release with the timer invalid, or the button held with the timer valid and elapsed.
static bool update_would_act()
{
    if (saveload_pressed_button < 0 || saveload_pressed_button >= 23)
        return false;
    ui_button_state *b = &saveload_buttons[saveload_pressed_button + 1];
    bool lit = (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
    if (!lit)
        return false;
    if (!mouse_is_down(0))
        return !saveload_button_timer.valid();
    return saveload_button_timer.valid() && saveload_button_timer.elapsed();
}

static bool frame_would_act(int key)
{
    if (ui_message_box_is_active())
        return false;
    switch (saveload_mouse_mode) {
    case 0: return input_would_act(key);
    case 1: return update_would_act();
    }
    return false;
}

// ---- Trace-only -----------------------------------------------------------------------------------------------------

void saveload_load_bitmaps() { TRACE_ONLY(RS_SAVELOAD_LOAD_BITMAPS, cpp_saveload_load_bitmaps()); }
void saveload_init(bool save_mode, bool in_game) { TRACE_ONLY(RS_SAVELOAD_INIT, cpp_saveload_init(save_mode, in_game)); }
void saveload_leave() { TRACE_ONLY(RS_SAVELOAD_LEAVE, cpp_saveload_leave()); }
void saveload_close() { TRACE_ONLY(RS_SAVELOAD_CLOSE, cpp_saveload_close()); }
void saveload_save_or_load() { TRACE_ONLY(RS_SAVELOAD_SAVE_OR_LOAD, cpp_saveload_save_or_load()); }
int saveload_try_save() { TRACE_ONLY(RS_SAVELOAD_TRY_SAVE, cpp_saveload_try_save()); }
int saveload_load_selected() { TRACE_ONLY(RS_SAVELOAD_LOAD_SELECTED, cpp_saveload_load_selected()); }
void saveload_confirm_overwrite() { TRACE_ONLY(RS_SAVELOAD_CONFIRM_OVERWRITE, cpp_saveload_confirm_overwrite()); }
void saveload_confirm_overwrite_cb(int button)
{
    TRACE_ONLY(RS_SAVELOAD_CONFIRM_OVERWRITE_CB, cpp_saveload_confirm_overwrite_cb(button));
}
void saveload_button_action(int button) { TRACE_ONLY(RS_SAVELOAD_BUTTON_ACTION, cpp_saveload_button_action(button)); }
void saveload_confirm_delete() { TRACE_ONLY(RS_SAVELOAD_CONFIRM_DELETE, cpp_saveload_confirm_delete()); }
void saveload_draw() { TRACE_ONLY(RS_SAVELOAD_DRAW, cpp_saveload_draw()); }
void saveload_draw_list() { TRACE_ONLY(RS_SAVELOAD_DRAW_LIST, cpp_saveload_draw_list()); }
void saveload_draw_info() { TRACE_ONLY(RS_SAVELOAD_DRAW_INFO, cpp_saveload_draw_info()); }
void saveload_draw_thumbnail() { TRACE_ONLY(RS_SAVELOAD_DRAW_THUMBNAIL, cpp_saveload_draw_thumbnail()); }
void saveload_draw_scrollbar() { TRACE_ONLY(RS_SAVELOAD_DRAW_SCROLLBAR, cpp_saveload_draw_scrollbar()); }
void saveload_capture_thumbnail() { TRACE_ONLY(RS_SAVELOAD_CAPTURE_THUMBNAIL, cpp_saveload_capture_thumbnail()); }

// ---- Compared -------------------------------------------------------------------------------------------------------

#define COMPARED_VOID0(name, ID, save)                                                                                 \
    void name()                                                                                                        \
    {                                                                                                                  \
        RG_NESTED(&M, ID, cpp_##name());                                                                               \
        COMPARE_VOID(ID, save, rs_##name(), cpp_##name());                                                             \
    }
COMPARED_VOID0(saveload_update_save_button, RS_SAVELOAD_UPDATE_SAVE_BUTTON, false)
COMPARED_VOID0(saveload_update_mode_buttons, RS_SAVELOAD_UPDATE_MODE_BUTTONS, false)
COMPARED_VOID0(saveload_scan_saves, RS_SAVELOAD_SCAN_SAVES, true)
COMPARED_VOID0(saveload_update_scrollbar, RS_SAVELOAD_UPDATE_SCROLLBAR, false)
COMPARED_VOID0(saveload_update_select_button, RS_SAVELOAD_UPDATE_SELECT_BUTTON, false)
COMPARED_VOID0(saveload_update_delete_button, RS_SAVELOAD_UPDATE_DELETE_BUTTON, false)
COMPARED_VOID0(saveload_page_up, RS_SAVELOAD_PAGE_UP, false)
COMPARED_VOID0(saveload_page_down, RS_SAVELOAD_PAGE_DOWN, false)
COMPARED_VOID0(saveload_scroll_up, RS_SAVELOAD_SCROLL_UP, false)
COMPARED_VOID0(saveload_scroll_down, RS_SAVELOAD_SCROLL_DOWN, false)
COMPARED_VOID0(saveload_hover_thumbnail, RS_SAVELOAD_HOVER_THUMBNAIL, true)
COMPARED_VOID0(saveload_drag_scrollbar, RS_SAVELOAD_DRAG_SCROLLBAR, false)

void saveload_refresh(bool save_mode)
{
    RG_NESTED(&M, RS_SAVELOAD_REFRESH, cpp_saveload_refresh(save_mode));
    COMPARE_VOID(RS_SAVELOAD_REFRESH, true, rs_saveload_refresh(save_mode), cpp_saveload_refresh(save_mode));
}

void saveload_load_thumbnail(int row)
{
    RG_NESTED(&M, RS_SAVELOAD_LOAD_THUMBNAIL, cpp_saveload_load_thumbnail(row));
    COMPARE_VOID(RS_SAVELOAD_LOAD_THUMBNAIL, true, rs_saveload_load_thumbnail(row), cpp_saveload_load_thumbnail(row));
}

bool saveload_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_SAVELOAD_MOUSE_IN_PANEL, cpp_saveload_mouse_in_panel(x, y));
    COMPARE_RET(bool, RS_SAVELOAD_MOUSE_IN_PANEL, false, rs_saveload_mouse_in_panel(x, y), cpp_saveload_mouse_in_panel(x, y));
}

// The out string compared (the caller's buffer gets the C++'s).
void saveload_format_level_name(char *out, int level)
{
    RG_NESTED(&M, RS_SAVELOAD_FORMAT_LEVEL_NAME, cpp_saveload_format_level_name(out, level));
    rg_check k;
    rg_begin(&k, &M, RS_SAVELOAD_FORMAT_LEVEL_NAME);
    snap_unit(false);
    char rs_out[1024];
    memset(rs_out, 0, sizeof rs_out);
    rs_saveload_format_level_name(rs_out, level);
    rg_snap_mid(&snap);
    M.cpp[RS_SAVELOAD_FORMAT_LEVEL_NAME]++;
    cpp_saveload_format_level_name(out, level);
    if (strcmp(rs_out, out))
        rg_note(&k, " out rs \"%.40s\" cpp \"%.40s\";", rs_out, out);
    finish(&k);
}

int saveload_frame(int key)
{
    RG_NESTED(&M, RS_SAVELOAD_FRAME, cpp_saveload_frame(key));
    if (frame_would_act(key))
        TRACE_ONLY(RS_SAVELOAD_FRAME, cpp_saveload_frame(key));
    COMPARE_RET(int, RS_SAVELOAD_FRAME, saveload_mouse_mode == 2, rs_saveload_frame(key), cpp_saveload_frame(key));
}

int saveload_handle_input(int key)
{
    RG_NESTED(&M, RS_SAVELOAD_HANDLE_INPUT, cpp_saveload_handle_input(key));
    if (input_would_act(key))
        TRACE_ONLY(RS_SAVELOAD_HANDLE_INPUT, cpp_saveload_handle_input(key));
    COMPARE_RET(int, RS_SAVELOAD_HANDLE_INPUT, false, rs_saveload_handle_input(key), cpp_saveload_handle_input(key));
}

void saveload_update_buttons()
{
    RG_NESTED(&M, RS_SAVELOAD_UPDATE_BUTTONS, cpp_saveload_update_buttons());
    if (update_would_act())
        TRACE_ONLY(RS_SAVELOAD_UPDATE_BUTTONS, cpp_saveload_update_buttons());
    COMPARE_VOID(RS_SAVELOAD_UPDATE_BUTTONS, false, rs_saveload_update_buttons(), cpp_saveload_update_buttons());
}

#endif // RUST_SAVELOAD_CHECK

#endif // RUST_SAVELOAD_RETIRED
#endif // RUST_SAVELOAD
