// The differential test of the Rust port's saveload module (2026-12-17, round 9; src/rust/notes/saveload.md): the 36
// ported functions of game/new_saveload.cpp (the save and load screen, screen 8) on random states, the C++ reference
// body (cpp_<name>, the unit compiled with RUST_SAVELOAD) against the Rust export (rs_saveload_<name>), with stand-ins
// for every game function the unit and the glue's shims call. Each stand-in logs its call (an id and its arguments:
// numbers, float bits, the contents of the strings it was given, an id for a colour or a message box callback) and
// answers from a hash of the case seed and the call's position in the log, so two sides that make the same calls in the
// same order get the same answers and any other order shows. After each side the log, the return value and the world
// (every .bss variable of the unit, game_flags, the clip shift flag, the out buffer) are kept; the world is written back
// before the other side runs. The clock (`time`, `localtime`: the CRT's _time64 / _localtime64) is a stand-in too.
// Built and run by tools/rust-saveload-difftest.mjs. Made from the status difftest (round 8). Not original code; no game
// files.
//
//   saveload-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <time.h>
#include "engine/rust/saveload_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/localize/localize.h"
#include "vsdk/bmpman/bmpman.h"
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
#include "experimental/experimental.h"
// The unit's and the glue's clock (helper_trace's modern_repro_time) as time() itself: the _time64 stand-in below.
#define REPRO_TIME_STANDIN
#include "modern/repro_time.h"

// ---- The unit's data (defined by the unit) ----------------------------------------------------------------------------

struct sl_entry {
    char filename[0x20];
    int level, script;
    float level_time;
    time_t time;
    char name[0x100];
};
extern bool saveload_cursor_visible, saveload_scrollbar_visible, saveload_editing_name, saveload_list_pressed;
extern bool saveload_save_mode;
extern int saveload_num_saves, saveload_drag_start_thumb_y, saveload_scroll_pos, saveload_pressed_button;
extern int saveload_thumb_bm_w, saveload_thumb_bm_h, saveload_scrollbar_bm, saveload_mouse_mode, saveload_hover_row;
extern int saveload_drag_start_mouse_y, saveload_thumb_x, saveload_thumb_y, saveload_selected_row;
extern int saveload_thumb_w, saveload_thumb_h, saveload_thumbnail_bm;
extern unsigned int saveload_flags;
extern RealtimeTimer saveload_cursor_timer, saveload_button_timer;
extern ui_button_state saveload_buttons[23];
extern sl_entry saveload_entries[32];
extern char saveload_name_input[256];
extern unsigned char saveload_thumbnail_buf[201 * 151 * 4];

// ---- The other units' data the unit reads (defined here) ---------------------------------------------------------------

int game_flags;
int game_mouse_x, game_mouse_y;
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface, path_savegame;
char *localize_strings[1000];
level_display_name level_display_names[51];
level_script_info level_script_table[NUM_LEVEL_SCRIPTS];
void *conversation_save_table[357 * 4];
savegame savegame_state;
int savegame_thumbnail_bm;
int savegame_file_version;
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
Color ui_color_text, ui_color_highlight;
int exp_ws_clip_shifted;
// game_camera (camera_fov, camera_view_orient, camera_view_pos) and conversation_db are the tool's zeroed data stubs.

extern "C" {
extern void (*const saveload_cb_ptr_confirm_overwrite_cb)(int);
extern void (*const saveload_cb_ptr_delete_save)(int);
}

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

#define LOG_MAX 8192
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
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
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static void call(int id) { lg(0x1000 + id); call_no++; }
static uint64_t color_id(const Color *c)
{
    if (c == &ui_color_text) return 1;
    if (c == &ui_color_highlight) return 2;
    return 0xbad;
}

static char strings[1000][40];
static const char *const save_names[] = { "summoner0.sav", "summoner1.sav", "repro.sav", "autosave0.sav", "AutoSave3.sav",
                                          "autosav.sav", "x.sav", "a_very_long_save_file_name_x.sav",
                                          "a_name_of_thirty_nine_characters_xx.sav" };
static const char *const level_pool[] = { "masad", "sewer", "lenele1b", "MASAD", "orenia", "", "igniskeep", "x" };
static char text_pool[8][300];

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

float ui_get_scale() { call(1); return scales[ans_int(1, 10)]; }
int bm_load(const char *name, int path_id, int unk)
{
    call(2); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(1, 10) ? -1 : ans_int(2, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(3); lg(bm);
    *w = ans_int(1, 2049) - 1;
    *h = ans_int(2, 2049) - 1;
}
int bm_create(int format, int w, int h, void *data, void *palette, int a6)
{
    call(4); lg(format); lg(w); lg(h); lg(data == (void *)saveload_thumbnail_pixels); lg(palette != NULL); lg(a6);
    return ans_int(1, 3000) - 1;
}
bool game_is_paused() { call(5); return ans_bool(1, 50); }
void game_pause(int a, int b) { call(6); lg(a); lg(b); }
void game_unpause() { call(7); }
int savegame_location_allowed() { call(8); return ans_int(1, 6) - 1; }
void file_find_files(file_find_list *list, int path_id, const char *pattern, int flags, void *callback)
{
    call(9); lg(path_id); lg(sh(pattern)); lg(flags); lg(callback != NULL);
    file_find_node *head = (file_find_node *)list;
    int n = ans_bool(1, 10) ? 0 : ans_int(2, 40);
    file_find_node *prev = head;
    for (int i = 0; i < n; i++) {
        file_find_node *node = new file_find_node;
        memset(node, 0, sizeof *node);
        strcpy(node->name, save_names[ans_int(10 + i, 9)]);
        node->time = (time_t)(ans(60 + i) % 2000000000ull);
        prev->next = node;
        node->prev = prev;
        prev = node;
    }
    prev->next = head;
    head->prev = prev;
}
bool exp_autosave_enabled() { call(10); return ans_bool(1, 50); }
int savegame::read_info(const char *filename, char *level_name, char *script_name, int *unk_a8, float *level_time,
                        char *description, int *version)
{
    call(11); lg(sh(filename)); lg(version != NULL);
    int k = ans_int(1, 10);
    if (k == 0)
        return 0;
    if (k == 1)
        return -1;   // the tag or the version was wrong: nothing written (the settle site)
    strcpy(level_name, level_pool[ans_int(2, 8)]);
    strcpy(script_name, ans_bool(3, 80) ? "default" : "");
    *unk_a8 = ans_int(4, 100);
    int t = ans_int(5, 10);
    *level_time = t == 0 ? -61.0f : t == 1 ? 1.0e9f : ans_float(6, 0.0f, 400000.0f);
    strcpy(description, text_pool[ans_int(7, 8)]);
    return ans_bool(8, 80) ? 1 : -1;
}
int savegame::read_thumbnail_file(const char *filename, int unk) { call(12); lg(sh(filename)); lg(unk); return ans_int(1, 2); }
void savegame::set_pending_load(const char *filename, int slot) { call(13); lg(sh(filename)); lg(slot); }
int savegame::write(const char *filename, int unk, const char *description)
{
    call(14); lg(sh(filename)); lg(unk); lg(sh(description));
    return ans_int(1, 2);
}
savegame::savegame() {}
void conversation::save_state() { call(15); }
File::File() {}
File::~File() {}
bool File::find(const char *name, int path_id) { call(16); lg(sh(name)); lg(path_id); return ans_bool(1, 60); }
int File::Delete(const char *name, int path_id) { call(17); lg(sh(name)); lg(path_id); return ans_int(1, 2); }
int level_script_find(const char *name)
{
    call(18); lg(sh(name));
    return name[0] ? ans_int(1, 52) - 1 : -1;
}
int level_script_find_index(int level, const char *script) { call(19); lg(level); lg(sh(script)); return ans_int(1, 9) - 2; }
void game_change_level(const char *filename, void *arg) { call(20); lg(sh(filename)); lg((uint64_t)(uintptr_t)arg); }
void exp_repro_epoch() { call(21); }
extern "C" long long dt_time64(long long *t) __asm__("_time64");
extern "C" long long dt_time64(long long *t)
{
    call(22); lg(t != NULL);
    long long v = (long long)(ans(1) % 2000000000ull);
    if (t)
        *t = v;
    return v;
}
static struct tm tm_answer;
extern "C" struct tm *dt_localtime64(const long long *t) __asm__("_localtime64");
extern "C" struct tm *dt_localtime64(const long long *t)
{
    call(23); lg((uint64_t)*t);
    tm_answer.tm_sec = ans_int(1, 60);
    tm_answer.tm_min = ans_int(2, 60);
    tm_answer.tm_hour = ans_int(3, 24);
    tm_answer.tm_mday = 1 + ans_int(4, 31);
    tm_answer.tm_mon = ans_int(5, 12);
    tm_answer.tm_year = ans_int(6, 200);
    return &tm_answer;
}
bool ui_message_box_is_active() { call(24); return ans_bool(1, 15); }
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    call(25); lg(sh(title)); lg(sh(text)); lg(x); lg(y); lg(num_buttons);
    for (int i = 0; i < num_buttons && i < 4; i++)
        lg(sh(buttons[i]));
    // The C++ passes the public name, the Rust the glue's pointer to it (renamed in this test): the same function.
    if (!callback)
        lg(0);
    else if (callback == saveload_confirm_overwrite_cb || callback == saveload_cb_ptr_confirm_overwrite_cb)
        lg(1);
    else if (callback == saveload_delete_save || callback == saveload_cb_ptr_delete_save)
        lg(2);
    else
        lg(0xbad);
    lg(flags);
}
void interface_set_screen(int id, void *arg) { call(26); lg(id); lg(arg ? *(unsigned char *)arg : 0x100); }
void hud_show_message(const char *text) { call(27); lg(sh(text)); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(28); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(29); lg(button); return ans_bool(1, 40); }
bool mouse_was_double_clicked(int button) { call(30); lg(button); return ans_bool(1, 25); }
bool mouse_is_down(int button) { call(31); lg(button); return ans_bool(1, 50); }
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    call(32);
    *dx = ans_int(1, 7) - 3;
    *dy = ans_int(2, 7) - 3;
    *dz = ans_bool(3, 40) ? 0 : ans_int(4, 5) - 2;
}
int key_to_ascii(int key)
{
    call(33); lg(key);
    if (key == 0 || key == KEY_ESC || key == KEY_ENTER || key == KEY_BACKSPACE)
        return 0xff;
    return ans_bool(1, 70) ? 'a' + ans_int(2, 26) : 0xff;
}
RealtimeTimer::RealtimeTimer() { value = -1; }
void RealtimeTimer::invalidate() { call(34); lg(this == &saveload_cursor_timer); value = -1; }
void RealtimeTimer::SetTimeout(int ms) { call(35); lg(this == &saveload_cursor_timer); lg(ms); value = 1000 + ms; }
bool RealtimeTimer::valid() { call(36); lg(this == &saveload_cursor_timer); return value >= 0; }
bool RealtimeTimer::elapsed() { call(37); lg(this == &saveload_cursor_timer); return ans_bool(1, 50); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(38); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(1, 100);
}
char *localize_string_or_invalid(char **p)
{
    call(39); lg(p ? sh(*p) : 0x77);
    return p && *p ? *p : (char *)"INVALID";
}
char *gr_string_truncate_ellipsis(char *dest, const char *s, int max_w, int font)
{
    call(40); lg(sh(s)); lg(max_w); lg(font);
    size_t n = strlen(s), cut = ans_bool(1, 50) ? n : (size_t)ans_int(2, (int)n + 1);
    memcpy(dest, s, cut);
    dest[cut] = 0;
    if (cut < n)
        strcat(dest, "...");
    return dest;
}
void gr_set_color(int r, int g, int b, int a) { call(41); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(42); lg(color_id(c)); }
int gr_get_font_height(int font) { call(43); lg(font); return ans_int(1, 40); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(44); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(1, 600) - 3;
    *out_h = ans_int(2, 40);
}
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(45); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(46); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh_, gr::Mode mode)
{
    call(47); lg(bm); lg(x); lg(y); lg(w); lg(h); lg(sx); lg(sy); lg(sw); lg(sh_); lg(mb(mode));
}
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    call(48); lg(sh(s)); lg(max_w); lg(max_lines); lg(ignore_char); lg(font);
    int n = (int)strlen(s), lines = ans_int(1, max_lines + 1);
    for (int i = 0; i < lines; i++) {
        int st = n ? ans_int(2 + i, n) : 0;
        offset_array[i] = st;
        // At least one character: a 0 on the blink's last line makes the C++ write before its buffer (the notes).
        len_array[i] = 1 + ans_int(12 + i, (n - st) + 2);   // up to 2 past the text's end (strncpy pads)
        if (len_array[i] > 250)
            len_array[i] = 250;
    }
    return lines;
}
void gr_get_clip(int *x, int *y, int *w, int *h)
{
    call(49);
    *x = ans_int(1, 100); *y = ans_int(2, 100); *w = ans_int(3, 1000); *h = ans_int(4, 800);
}
namespace gr {
void set_clip(int x, int y, int w, int h) { call(50); lg(x); lg(y); lg(w); lg(h); exp_ws_clip_shifted = 0; }
}
void gr_setup_3d(matrix *orient, vector3 *pos, float fov, bool zbuffer, int a5)
{
    call(51); lg(orient == &camera_view_orient); lg(pos == &camera_view_pos); lg(fb(fov)); lg(zbuffer); lg(a5);
}
void gr_clear() { call(52); }
void levelrender_render_scene() { call(53); lg(game_flags); }
int gr_read_backbuffer(int x, int y, int w, int h, void *buf)
{
    call(54); lg(x); lg(y); lg(w); lg(h); lg(buf == (void *)saveload_thumbnail_buf);
    uint64_t s = ans(1);
    unsigned char *b = (unsigned char *)buf;
    for (int i = 0; i < 201 * 151 * 4; i += 8) {
        s = mix(s + i);
        memcpy(b + i, &s, 201 * 151 * 4 - i >= 8 ? 8 : 201 * 151 * 4 - i);
    }
    static const int formats[] = { 3, 7, 0, 6, 7, 3 };
    return formats[ans_int(2, 6)];
}
void gr_mark_texture_dirty(int bm) { call(55); lg(bm); }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void saveload_load_bitmaps() { cpp_saveload_load_bitmaps(); }
void saveload_init(bool save_mode, bool in_game) { cpp_saveload_init(save_mode, in_game); }
void saveload_update_save_button() { cpp_saveload_update_save_button(); }
void saveload_refresh(bool save_mode) { cpp_saveload_refresh(save_mode); }
void saveload_update_mode_buttons() { cpp_saveload_update_mode_buttons(); }
void saveload_scan_saves() { cpp_saveload_scan_saves(); }
void saveload_update_scrollbar() { cpp_saveload_update_scrollbar(); }
void saveload_load_thumbnail(int row) { cpp_saveload_load_thumbnail(row); }
void saveload_leave() { cpp_saveload_leave(); }
bool saveload_mouse_in_panel(int x, int y) { return cpp_saveload_mouse_in_panel(x, y); }
int saveload_frame(int key) { return cpp_saveload_frame(key); }
void saveload_update_select_button() { cpp_saveload_update_select_button(); }
void saveload_update_delete_button() { cpp_saveload_update_delete_button(); }
int saveload_handle_input(int key) { return cpp_saveload_handle_input(key); }
void saveload_page_up() { cpp_saveload_page_up(); }
void saveload_page_down() { cpp_saveload_page_down(); }
void saveload_close() { cpp_saveload_close(); }
void saveload_save_or_load() { cpp_saveload_save_or_load(); }
int saveload_try_save() { return cpp_saveload_try_save(); }
int saveload_load_selected() { return cpp_saveload_load_selected(); }
void saveload_confirm_overwrite() { cpp_saveload_confirm_overwrite(); }
void saveload_confirm_overwrite_cb(int button) { cpp_saveload_confirm_overwrite_cb(button); }
void saveload_button_action(int button) { cpp_saveload_button_action(button); }
void saveload_scroll_up() { cpp_saveload_scroll_up(); }
void saveload_scroll_down() { cpp_saveload_scroll_down(); }
void saveload_confirm_delete() { cpp_saveload_confirm_delete(); }
void saveload_update_buttons() { cpp_saveload_update_buttons(); }
void saveload_hover_thumbnail() { cpp_saveload_hover_thumbnail(); }
void saveload_drag_scrollbar() { cpp_saveload_drag_scrollbar(); }
void saveload_draw() { cpp_saveload_draw(); }
void saveload_draw_list() { cpp_saveload_draw_list(); }
void saveload_format_level_name(char *out, int level) { cpp_saveload_format_level_name(out, level); }
void saveload_draw_info() { cpp_saveload_draw_info(); }
void saveload_draw_thumbnail() { cpp_saveload_draw_thumbnail(); }
void saveload_draw_scrollbar() { cpp_saveload_draw_scrollbar(); }
void saveload_capture_thumbnail() { cpp_saveload_capture_thumbnail(); }

// ---- The world ------------------------------------------------------------------------------------------------------

static char out_buf[1024];
struct range { void *p; size_t n; };
#define R(v) { (void *)&(v), sizeof(v) }
static range ranges[] = {
    R(saveload_cursor_visible), R(saveload_num_saves), R(saveload_buttons), R(saveload_drag_start_thumb_y),
    R(saveload_scroll_pos), R(saveload_pressed_button), R(saveload_thumb_bm_w), R(saveload_thumb_bm_h),
    R(saveload_scrollbar_bm), R(saveload_mouse_mode), R(saveload_hover_row), R(saveload_scrollbar_visible),
    R(saveload_button_timer), R(saveload_drag_start_mouse_y), R(saveload_flags), R(saveload_thumb_x),
    R(saveload_thumb_y), R(saveload_selected_row), R(saveload_editing_name), R(saveload_cursor_timer),
    R(saveload_list_pressed), R(saveload_entries), R(saveload_name_input), R(saveload_thumb_w), R(saveload_thumb_h),
    R(saveload_save_mode), R(saveload_thumbnail_bm), R(game_flags), R(exp_ws_clip_shifted), R(out_buf),
    // The capture's buffers last: compared only in the cases that can write them (the copy is large).
    R(saveload_thumbnail_buf), R(saveload_thumbnail_pixels),
};
#undef R
static const int n_small = (int)(sizeof ranges / sizeof ranges[0]) - 2;
static size_t world_size(int n)
{
    size_t s = 0;
    for (int i = 0; i < n; i++)
        s += ranges[i].n;
    return s;
}
static void world_get(unsigned char *w, int n)
{
    for (int i = 0; i < n; i++) {
        memcpy(w, ranges[i].p, ranges[i].n);
        w += ranges[i].n;
    }
}
static void world_set(const unsigned char *w, int n)
{
    for (int i = 0; i < n; i++) {
        memcpy(ranges[i].p, w, ranges[i].n);
        w += ranges[i].n;
    }
}

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static const int keys[] = { 0, 0, 0, 0, KEY_ESC, KEY_ENTER, KEY_BACKSPACE, KEY_ESC, 0x10, 0x11, 0x1e, 0x2f, 0x39, 0xd2 };

static void random_text(char *dst, int max)
{
    int k = rndi(6);
    int n = k == 0 ? 0 : k == 1 ? max - 1 : k == 2 ? max - 2 : rndi(max < 40 ? max : 40);
    for (int i = 0; i < n; i++)
        dst[i] = (char)('a' + rndi(26));
    dst[n] = 0;
}

static void random_world()
{
    for (int i = 0; i < 23; i++) {
        ui_button_state *b = &saveload_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50;
        b->y = rndi(800) - 50;
        b->w = rndi(300);
        b->h = rndi(200);
    }
    saveload_save_mode = rndi(2);
    for (int i = 0; i < 32; i++) {
        sl_entry *e = &saveload_entries[i];
        strcpy(e->filename, save_names[rndi(7)]);
        e->level = rndi(51);
        e->script = rndi(7);
        int t = rndi(12);
        e->level_time = t == 0 ? 0.0f : t == 1 ? -61.0f : t == 2 ? 1.0e9f : (float)rndi(4000000) / 7.0f;
        e->time = (time_t)(rnd() % 2000000000ull);
        random_text(e->name, 256);
    }
    if (saveload_save_mode && rndi(2)) {
        saveload_entries[0].level = -1;
        saveload_entries[0].script = -1;
    }
    saveload_num_saves = rndi(6) == 0 ? rndi(3) - 1 : rndi(33);
    saveload_scroll_pos = rndi(4) == 0 ? 0 : rndi(23);   // + a visible row stays in the list (negative ones: scrolling cases only, main)
    saveload_selected_row = rndi(4) == 0 ? 0 : rndi(12) - 2;   // row 0 often: the new row's save path
    saveload_hover_row = rndi(12) - 2;
    saveload_pressed_button = rndi(24) - 1;                            // -1..22 (pressed + 1 stays in the array)
    saveload_mouse_mode = rndi(6) - 1;
    saveload_flags = (unsigned)rndi(4);
    saveload_editing_name = rndi(2);
    saveload_cursor_visible = rndi(2);
    saveload_list_pressed = rndi(2);
    saveload_scrollbar_visible = rndi(2);
    saveload_thumb_x = rndi(1000); saveload_thumb_y = rndi(700); saveload_thumb_w = rndi(40); saveload_thumb_h = rndi(300);
    saveload_thumb_bm_w = rndi(40); saveload_thumb_bm_h = 1 + rndi(40);   // never 0: the C++ divides by it
    saveload_drag_start_mouse_y = rndi(800); saveload_drag_start_thumb_y = rndi(800);
    saveload_scrollbar_bm = rndi(2800);
    saveload_thumbnail_bm = rndi(2800);
    random_text(saveload_name_input, 256);
    memset(&saveload_button_timer, 0, sizeof saveload_button_timer);
    *(int *)&saveload_button_timer = rndi(2) ? -1 : rndi(5000);
    memset(&saveload_cursor_timer, 0, sizeof saveload_cursor_timer);
    *(int *)&saveload_cursor_timer = rndi(2) ? -1 : rndi(5000);
    memset(out_buf, 0x5c, sizeof out_buf);

    game_flags = (int)(rnd() & 0x2800f);
    exp_ws_clip_shifted = rndi(2);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    path_savegame = rndi(40);
    savegame_thumbnail_bm = rndi(3000);
    camera_fov = (float)rndi(1000) / 7.0f;
    uint32_t m = (uint32_t)rnd(); memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_string_mode, &m, 4);
    for (int i = 0; i < 8; i++)
        random_text(text_pool[i], 256);
    // The localized level names: some cut at a digit or '#', some empty, some slots NULL ("INVALID").
    static const char *const shown[] = { "Masad 2", "Sewers", "#3 Lenele", "Orenia", "", "Ignis Keep of the Long Name 9",
                                         "Plain" };
    for (int i = 0; i < 51; i++) {
        int k = 400 + i;   // slots no XSTR of the unit reads
        localize_strings[k] = rndi(20) ? strings[k] : NULL;
        if (localize_strings[k])
            strcpy(strings[k], shown[rndi(7)]);
    }

    // The cursor near a target.
    int kind = rndi(6);
    static const int lx[3] = { 27, 36, 43 }, ly[3] = { 103, 128, 165 }, nx[3] = { 201, 251, 322 }, ny[3] = { 312, 390, 499 };
    if (kind == 0) {
        int on = rndi(23);
        game_mouse_x = saveload_buttons[on].x + rndi(saveload_buttons[on].w + 1);
        game_mouse_y = saveload_buttons[on].y + rndi(saveload_buttons[on].h + 1);
    } else if (kind == 1) {
        game_mouse_x = saveload_thumb_x + rndi(saveload_thumb_w + 1);
        game_mouse_y = saveload_thumb_y + rndi(saveload_thumb_h + 1);
    } else if (kind == 2) {
        game_mouse_x = lx[resolution_index] + rndi(480);
        game_mouse_y = ly[resolution_index] + rndi(400);
    } else if (kind == 3) {
        game_mouse_x = nx[resolution_index] + rndi(660);
        game_mouse_y = ny[resolution_index] + rndi(220);
    } else {
        game_mouse_x = rndi(1100) - 50;
        game_mouse_y = rndi(800) - 50;
    }
}

enum { F_COUNT = RS_SAVELOAD_COUNT };
static const char *const fn_names[F_COUNT] = {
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

// One side of a call: returns the function's int result (0 for void).
static long long run(int f, bool rust, int a, int b)
{
#define V(id, name, ...) case id: rust ? rs_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define RT(id, name, ...) case id: return rust ? rs_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__);
    switch (f) {
    V(RS_SAVELOAD_LOAD_BITMAPS, saveload_load_bitmaps)
    V(RS_SAVELOAD_INIT, saveload_init, (a & 1) != 0, (a & 2) != 0)
    V(RS_SAVELOAD_UPDATE_SAVE_BUTTON, saveload_update_save_button)
    V(RS_SAVELOAD_REFRESH, saveload_refresh, (a & 1) != 0)
    V(RS_SAVELOAD_UPDATE_MODE_BUTTONS, saveload_update_mode_buttons)
    V(RS_SAVELOAD_SCAN_SAVES, saveload_scan_saves)
    V(RS_SAVELOAD_UPDATE_SCROLLBAR, saveload_update_scrollbar)
    V(RS_SAVELOAD_LOAD_THUMBNAIL, saveload_load_thumbnail, a)
    V(RS_SAVELOAD_LEAVE, saveload_leave)
    RT(RS_SAVELOAD_MOUSE_IN_PANEL, saveload_mouse_in_panel, a, b)
    RT(RS_SAVELOAD_FRAME, saveload_frame, a)
    V(RS_SAVELOAD_UPDATE_SELECT_BUTTON, saveload_update_select_button)
    V(RS_SAVELOAD_UPDATE_DELETE_BUTTON, saveload_update_delete_button)
    RT(RS_SAVELOAD_HANDLE_INPUT, saveload_handle_input, a)
    V(RS_SAVELOAD_PAGE_UP, saveload_page_up)
    V(RS_SAVELOAD_PAGE_DOWN, saveload_page_down)
    V(RS_SAVELOAD_CLOSE, saveload_close)
    V(RS_SAVELOAD_SAVE_OR_LOAD, saveload_save_or_load)
    RT(RS_SAVELOAD_TRY_SAVE, saveload_try_save)
    RT(RS_SAVELOAD_LOAD_SELECTED, saveload_load_selected)
    V(RS_SAVELOAD_CONFIRM_OVERWRITE, saveload_confirm_overwrite)
    V(RS_SAVELOAD_CONFIRM_OVERWRITE_CB, saveload_confirm_overwrite_cb, a)
    V(RS_SAVELOAD_BUTTON_ACTION, saveload_button_action, a)
    V(RS_SAVELOAD_SCROLL_UP, saveload_scroll_up)
    V(RS_SAVELOAD_SCROLL_DOWN, saveload_scroll_down)
    V(RS_SAVELOAD_CONFIRM_DELETE, saveload_confirm_delete)
    V(RS_SAVELOAD_UPDATE_BUTTONS, saveload_update_buttons)
    V(RS_SAVELOAD_HOVER_THUMBNAIL, saveload_hover_thumbnail)
    V(RS_SAVELOAD_DRAG_SCROLLBAR, saveload_drag_scrollbar)
    V(RS_SAVELOAD_DRAW, saveload_draw)
    V(RS_SAVELOAD_DRAW_LIST, saveload_draw_list)
    V(RS_SAVELOAD_FORMAT_LEVEL_NAME, saveload_format_level_name, out_buf, a)
    V(RS_SAVELOAD_DRAW_INFO, saveload_draw_info)
    V(RS_SAVELOAD_DRAW_THUMBNAIL, saveload_draw_thumbnail)
    V(RS_SAVELOAD_DRAW_SCROLLBAR, saveload_draw_scrollbar)
    V(RS_SAVELOAD_CAPTURE_THUMBNAIL, saveload_capture_thumbnail)
    }
#undef V
#undef RT
    return 0;
}

// The functions whose call can reach the capture (and so the two pixel buffers).
static bool writes_pixels(int f) { return f == RS_SAVELOAD_CAPTURE_THUMBNAIL || f == RS_SAVELOAD_INIT; }

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    // The level tables: file names (one display name in another case, two levels missing from the display table).
    static char lnames[51][16], dnames[51][16];
    for (int i = 0; i < 51; i++) {
        snprintf(lnames[i], sizeof lnames[i], "level%d", i);
        level_script_table[i].name = lnames[i];
        snprintf(dnames[i], sizeof dnames[i], i == 7 ? "LEVEL%d" : (i == 9 || i == 30) ? "nolevel%d" : "level%d", i);
        level_display_names[(i * 13) % 51].name = dnames[i];
        level_display_names[(i * 13) % 51].text = &localize_strings[400 + i];
    }
    for (int i = 0; i < 357 * 4; i++)
        conversation_save_table[i] = (void *)(uintptr_t)(0x10000 + i);

    size_t ws_small = world_size(n_small), ws_all = world_size(n_small + 2);
    unsigned char *w0 = (unsigned char *)malloc(ws_all), *wc = (unsigned char *)malloc(ws_all), *wr = (unsigned char *)malloc(ws_all);
    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        random_world();
        int a, b = rndi(1000);
        if (f == RS_SAVELOAD_FRAME || f == RS_SAVELOAD_HANDLE_INPUT)
            a = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
        else if (f == RS_SAVELOAD_BUTTON_ACTION)
            a = rndi(26) - 2;
        else if (f == RS_SAVELOAD_CONFIRM_OVERWRITE_CB)
            a = rndi(4) - 1;
        else if (f == RS_SAVELOAD_LOAD_THUMBNAIL)
            a = rndi(12) - 2;
        else if (f == RS_SAVELOAD_FORMAT_LEVEL_NAME)
            a = rndi(54) - 3;   // -3..50: level_script_table has 51 records
        else
            a = rndi(1000);
        // A negative scroll position only where no entry is read through it.
        if ((f == RS_SAVELOAD_PAGE_UP || f == RS_SAVELOAD_PAGE_DOWN || f == RS_SAVELOAD_SCROLL_UP || f == RS_SAVELOAD_SCROLL_DOWN
             || f == RS_SAVELOAD_UPDATE_SCROLLBAR || f == RS_SAVELOAD_UPDATE_DELETE_BUTTON) && rndi(5) == 0)
            saveload_scroll_pos = -1 - rndi(12);
        // The overwrite question's Yes saves to selected + scroll without a test: the box opens only after
        // saveload_try_save found a selected row (an entry before the list would be copied as a file name).
        if (f == RS_SAVELOAD_CONFIRM_OVERWRITE_CB && saveload_selected_row < 0)
            saveload_selected_row = rndi(10);
        int nr = writes_pixels(f) ? n_small + 2 : n_small;
        size_t ws = writes_pixels(f) ? ws_all : ws_small;
        world_get(w0, nr);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a, b);
        world_get(wc, nr);

        world_set(w0, nr);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a, b);
        world_get(wr, nr);

        calls[f]++;
        bool same_log = log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n);
        bool same_world = !memcmp(wc, wr, ws);
        if (vc != vr || !same_log || !same_world) {
            if (diffs[f] < 3) {
                int at = 0;
                while (at < log_c.n && at < log_r.n && log_c.v[at] == log_r.v[at])
                    at++;
                printf("  differs: %s case %ld (a %d): result %lld / %lld, log %d / %d (first at %d: %llx / %llx), world %s\n",
                       fn_names[f], c, a, vc, vr, log_c.n, log_r.n, at, at < log_c.n ? (unsigned long long)log_c.v[at] : 0ull,
                       at < log_r.n ? (unsigned long long)log_r.v[at] : 0ull, same_world ? "same" : "differs");
                if (!same_world) {
                    size_t o = 0;
                    while (o < ws && wc[o] == wr[o])
                        o++;
                    size_t base = 0;
                    for (int i = 0; i < nr; i++) {
                        if (o < base + ranges[i].n) {
                            printf("    world range %d +%zu: %02x / %02x\n", i, o - base, wc[o], wr[o]);
                            break;
                        }
                        base += ranges[i].n;
                    }
                }
            }
            diffs[f]++;
            total++;
        }
    }
    printf("saveload difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-38s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("saveload difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
