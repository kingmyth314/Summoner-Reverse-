// The differential test of the Rust port's status module (2026-12-17, round 8; src/rust/notes/status.md): all 52
// functions of game/new_status.cpp (the status screen, screen 2) on random states, the C++ reference body (cpp_<name>,
// the unit compiled with RUST_STATUS) against the Rust export (rs_status_<name>), with stand-ins for every game function
// the unit and the glue's shims call. Each stand-in logs its call (an id and its arguments: numbers, float bits, the
// contents of the strings and float arrays it was given, an id for a colour, a character, a player or a message box
// callback) and answers from a hash of the case seed and the call's position in the log, so two sides that make the
// same calls in the same order get the same answers and any other order shows. After each side the log, the return
// value and the world (every .bss variable of the unit, the status character's skill bytes, the player's skill points,
// the screen offsets, game_flags) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-status-difftest.mjs. Made from the ui_screens difftest (round 6). Not original code; no game files.
//
//   status-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <new>
#include "engine/rust/status_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/localize/localize.h"
#include "vsdk/ca/character_instance.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_status.h"
#include "summoner/player/player.h"

// ---- The unit's data (defined by the unit) ----------------------------------------------------------------------------

struct st_row {
    bool is_chain;
    int skill, base_level, level, pending;
};
extern int status_skills_dirty, status_scrollbar_bm, status_thumb_x, status_thumb_y, status_num_skills;
extern unsigned int status_flags;
extern int status_pressed_button, status_scroll_pos, status_mouse_mode, status_skill_row_bm, status_drag_start_mouse_y;
extern int status_pending_screen, status_hover_row, status_thumb_bm_w, status_thumb_bm_h;
extern int status_skill_button_bm, status_thumb_w, status_thumb_h, status_saved_gr_offset_x, status_saved_gr_offset_y;
extern int status_skill_button2_bm, status_drag_start_thumb_y, status_skill_row_bm_w, status_skill_row_bm_h;
extern bool status_skill_buttons_shown, status_skill_button_pressed, status_scrollbar_visible, status_skill_button_side;
extern RealtimeTimer status_button_timer;
extern ui_button_state status_buttons[21];
extern st_row status_skill_entries[35];

// ---- The other units' data the unit reads (defined here) ---------------------------------------------------------------

int game_flags;
int game_mouse_x, game_mouse_y;
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface;
char *localize_strings[1000];
Character *status_character;
Player *summon_player;
unsigned int ui_choice_popup_flags;
const int ui_choice_popup_margin[3] = { 5, 6, 7 };
char **ai_combat_style_names[6];
char **status_effect_names[18];
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
gr::Mode gr_rect_mode(0, 0, 0, 3, 0, 3);
gr::Mode gr_mode_flat_alpha(0, 0, 0, 3, 4, 0);
bool gr_byte_25d921d;
float reported_frametime;
Color ui_color_text, ui_color_blue, ui_color_red, ui_color_highlight, ui_color_dark_green, ui_color_dark_red,
    ui_color_dark_blue, ui_color_white, ui_color_disabled;
gr__Screen gr_screen;
skill_info skill_table[MAX_SKILLS];

extern "C" {
extern void (*const status_cb_ptr_confirm_skills_cb)(int);
extern void (*const status_cb_ptr_confirm_skills_b_cb)(int);
extern void (*const status_cb_ptr_confirm_skills_b_cb2)(int);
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

#define LOG_MAX 4096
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
static void lgf(const float *f, int n) { for (int i = 0; i < n; i++) lg(fb(f[i])); }
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static void call(int id) { lg(0x1000 + id); call_no++; }

alignas(16) static unsigned char char_mem[3][sizeof(Character)];
alignas(16) static unsigned char player_mem[2][sizeof(Player)];
alignas(16) static char_info info_mem;
alignas(16) static unsigned char inst_mem[64];
alignas(16) static unsigned char appearance_mem[16];
static item_info weapon;
static ItemType weapon_type;
static skill_progression progression[24];

static uint64_t ptr_id(const void *p)
{
    for (int i = 0; i < 3; i++)
        if (p == char_mem[i])
            return 0xc0 + i;
    for (int i = 0; i < 2; i++)
        if (p == player_mem[i])
            return 0xd0 + i;
    if (p == &living_list)
        return 0xcf;
    if (p == &info_mem) return 0xe0;
    if (p == inst_mem) return 0xe1;
    if (p == appearance_mem) return 0xe2;
    return p ? 0xbad : 0;
}
static uint64_t color_id(const Color *c)
{
    const Color *const all[] = { &ui_color_text, &ui_color_blue, &ui_color_red, &ui_color_highlight, &ui_color_dark_green,
                                 &ui_color_dark_red, &ui_color_dark_blue, &ui_color_white, &ui_color_disabled };
    for (int i = 0; i < 9; i++)
        if (c == all[i])
            return 1 + i;
    return 0xbad;
}

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

void new_icam_load(void *table, const char *filename) { call(1); lg(sh(filename)); lg(table != NULL); }
void new_icam_get(void *table, const char *name, matrix *orient, vector3 *pos)
{
    call(2); lg(sh(name)); lg(table != NULL);
    if (ans_bool(1, 20))
        return;   // the name is not in the table: nothing stored (the settle site)
    float *o = (float *)orient, *p = (float *)pos;
    for (int i = 0; i < 9; i++)
        o[i] = ans_float(2 + i, -1.0f, 1.0f);
    for (int i = 0; i < 3; i++)
        p[i] = ans_float(12 + i, -5.0f, 5.0f);
}
float ui_get_scale() { call(3); return scales[ans_int(1, 10)]; }
bool progress_update(int flags) { call(4); lg(flags); return ans_bool(1, 50); }
int bm_load(const char *name, int path_id, int unk)
{
    call(5); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(1, 10) ? -1 : ans_int(2, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(6); lg(bm);
    *w = ans_int(1, 2049) - 1;
    *h = ans_int(2, 2049) - 1;
}
bool game_is_paused() { call(7); return ans_bool(1, 50); }
void game_pause(int a, int b) { call(8); lg(a); lg(b); }
void game_unpause() { call(9); }
void ui_screen_stop_player() { call(10); }
void statscreen_refresh_anim(Character *c) { call(11); lg(ptr_id(c)); }
void statscreen_unload_anim(Character *c) { call(12); lg(ptr_id(c)); }
void statscreen_show_next_member(bool skip) { call(13); lg(skip); }
void statscreen_show_prev_member(bool skip) { call(14); lg(skip); }
void interface_set_screen(int id, void *arg) { call(15); lg(id); lg(arg ? *(unsigned char *)arg : 0x100); }
int party_count_active() { call(16); return ans_int(1, 6); }
Player *player_from_handle(int handle) { call(17); lg(handle); return ans_bool(1, 15) ? NULL : (Player *)player_mem[ans_int(2, 2)]; }
float Character::get_skill(int skill)
{
    call(18); lg(ptr_id(this)); lg(skill);
    int k = ans_int(1, 20);
    if (k == 0) return -999999.0f;
    if (k == 1) return 0.0f;
    if (k == 2) return -0.25f;
    return ans_float(2, 0.0f, 3.0f);
}
int Character::get_max_stat(int stat) { call(19); lg(ptr_id(this)); lg(stat); return ans_bool(1, 10) ? 0 : ans_int(2, 900) - 20; }
int Character::equip_bonus(int stat) { call(20); lg(ptr_id(this)); lg(stat); return ans_int(1, 21) - 10; }
float Character::get_resistance(int type) { call(21); lg(ptr_id(this)); lg(type); return ans_float(1, -1.0f, 2.0f); }
float Character::resist_equip_bonus(int type) { call(22); lg(ptr_id(this)); lg(type); return ans_float(1, -0.5f, 0.5f); }
bool Character::has_status(int status) { call(23); lg(ptr_id(this)); lg(status); return ans_bool(1, 40); }
const char *Character::hero_model_prefix()
{
    static const char *const p[] = { "jos", "jek", NULL, "ros" };
    call(24); lg(ptr_id(this));
    return p[ans_int(1, 4)];
}
float living_combat::get_protection() { call(25); return ans_float(1, -0.2f, 1.2f); }
void ai_state::set_18(int style) { call(26); lg(style); }
int ai_state::get_combat_style() { call(27); return ans_int(1, 6); }
void character_instance::process(float frametime, bool culled, int lod) { call(28); lg(ptr_id(this)); lg(fb(frametime)); lg(culled); lg(lod); }
void character_instance::render(vector3 *pos, matrix *orient, gr_light_desc *light)
{
    call(29); lg(ptr_id(this)); lgf((float *)pos, 3); lgf((float *)orient, 9);
    lg(light->_unk00); lg(light->_unk04); lg(light->_unk08); lg(ptr_id(light->appearance)); lg(fb(light->f14));
    lg(sh(light->model_prefix));
}
void matrix::make_identity()
{
    call(30);
    float *m = (float *)this;
    for (int i = 0; i < 9; i++)
        m[i] = (i % 4 == 0) ? 1.0f : 0.0f;
}
gr_light_desc::gr_light_desc()
{
    call(31);
    _unk04 = -1; _unk00 = 0; _unk08 = 0xff; appearance = NULL; f14 = -1.0f; model_prefix = NULL;
}
RealtimeTimer::RealtimeTimer() { value = -1; }
void RealtimeTimer::invalidate() { call(32); value = -1; }
void RealtimeTimer::SetTimeout(int ms) { call(33); lg(ms); value = 1000 + ms; }
bool RealtimeTimer::valid() { call(34); return value >= 0; }
bool RealtimeTimer::elapsed() { call(35); return ans_bool(1, 50); }
int chain_count_unlocked_skills(Player *p) { call(36); lg(ptr_id(p)); return ans_int(1, 6); }
int chain_get_unlocked_skill(Player *p, int n) { call(37); lg(ptr_id(p)); lg(n); return ans_int(1, MAX_SKILLS); }
int chain_config_find_skill(Player *p, int skill) { call(38); lg(ptr_id(p)); lg(skill); return ans_int(1, 6) - 1; }
void character_set_chain_skill(Player *p, int slot, int skill) { call(39); lg(ptr_id(p)); lg(slot); lg(skill); }
void mp_send_character_skills(Character *c) { call(40); lg(ptr_id(c)); }
void shop_set_shopkeeper_from_char(void *c) { call(41); lg(ptr_id(c)); }
bool ui_message_box_is_active() { call(42); return ans_bool(1, 15); }
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    call(43); lg(sh(title)); lg(sh(text)); lg(x); lg(y); lg(num_buttons);
    for (int i = 0; i < num_buttons && i < 4; i++)
        lg(sh(buttons[i]));
    // The C++ passes the public name, the Rust the glue's pointer to it (renamed in this test): the same function.
    if (!callback)
        lg(0);
    else if (callback == status_confirm_skills_cb || callback == status_cb_ptr_confirm_skills_cb)
        lg(1);
    else if (callback == status_confirm_skills_b_cb || callback == status_cb_ptr_confirm_skills_b_cb)
        lg(2);
    else if (callback == status_confirm_skills_b_cb2 || callback == status_cb_ptr_confirm_skills_b_cb2)
        lg(3);
    else
        lg(0xbad);
    lg(flags);
}
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(44); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(45); lg(button); return ans_bool(1, 40); }
bool mouse_is_down(int button) { call(46); lg(button); return ans_bool(1, 50); }
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    call(47);
    *dx = ans_int(1, 7) - 3;
    *dy = ans_int(2, 7) - 3;
    *dz = ans_bool(3, 50) ? 0 : ans_int(4, 5) - 2;
}
char *localize_string_or_invalid(char **p)
{
    call(48); lg(p ? sh(*p) : 0x77);
    return p && *p ? *p : (char *)"INVALID";
}
void ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c)
{
    call(49); lg(sh(title)); lg(x); lg(y); lg(num);
    for (int i = 0; i < num && i < 8; i++)
        lg(sh(items[i]));
    lg(a); lg(b); lg(c);
}
int ui_choice_popup_frame(int key) { call(50); lg(key); return ans_int(1, 9) - 3; }
void ui_choice_popup_draw() { call(51); }
bool interface_input_ready() { call(52); return ans_bool(1, 50); }
void ui_tooltip_set(int x, int y, int w, int h, const char *text) { call(53); lg(x); lg(y); lg(w); lg(h); lg(sh(text)); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(54); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(1, 100);
}
bool ui_has_owner_character() { call(55); return ans_bool(1, 50); }
float xp_level_skill_cap(int level) { call(56); lg(level); return ans_bool(1, 10) ? 0.0f : ans_float(2, 0.0f, 10.0f); }
int xp_for_level(int level)
{
    call(57); lg(level);
    int k = ans_int(1, 10);
    if (k == 0) return -5;
    if (k == 1) return 0;
    if (k == 2) return 30000000 + ans_int(2, 1000000);
    return ans_int(3, 200000);
}
char *int_to_string_with_commas(char *dest, int size, int value)
{
    call(58); lg(size); lg(value);
    snprintf(dest, size, "%d,", value);
    return dest;
}
void gr_set_color(int r, int g, int b, int a) { call(59); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(60); lg(color_id(c)); }
int gr_get_font_height(int font) { call(61); lg(font); return ans_int(1, 40); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(62); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(1, 600) - 3;
    *out_h = ans_int(2, 40);
}
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(63); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
void ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { call(64); lg(x); lg(y); lg(w); lg(h); lg(mb(mode)); lg(fb(z)); }
void ui_gr_bitmap(int bm, int x, int y, gr::Mode mode) { call(65); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_gr_get_clip(int *x, int *y, int *w, int *h)
{
    call(66);
    *x = ans_int(1, 100); *y = ans_int(2, 100); *w = ans_int(3, 1000); *h = ans_int(4, 800);
}
namespace gr {
void ui_set_clip(int x, int y, int w, int h) { call(67); lg(x); lg(y); lg(w); lg(h); }
}
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(68); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void gr_set_alpha_test(bool enable) { call(69); lg(enable); }
void gr_setup_3d(matrix *orient, vector3 *pos, float fov, bool zbuffer, int a5)
{
    call(70); lgf((float *)orient, 9); lgf((float *)pos, 3); lg(fb(fov)); lg(zbuffer); lg(a5);
}
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    call(71); lg(sh(s)); lg(max_w); lg(max_lines); lg(ignore_char); lg(font);
    int n = (int)strlen(s), lines = ans_int(1, max_lines + 1);
    for (int i = 0; i < lines; i++) {
        int st = n ? ans_int(2 + i, n) : 0;
        offset_array[i] = st;
        len_array[i] = ans_int(12 + i, (n - st) + 3);   // up to 2 past the text's end (strncpy pads)
        if (len_array[i] > 250)
            len_array[i] = 250;
    }
    return lines;
}
void ui_apply_pulse_rgb(float *r, float *g, float *b, float offset)
{
    call(72); lg(fb(*r)); lg(fb(*g)); lg(fb(*b)); lg(fb(offset));
    *r = ans_float(1, 0.0f, 1.0f); *g = ans_float(2, 0.0f, 1.0f); *b = ans_float(3, 0.0f, 1.0f);
}
void ui_3d_begin(vector3 *pos) { call(73); lgf((float *)pos, 3); }
void ui_3d_end() { call(74); }
void *charinfo_get_multi_appearance(char_info *info) { call(75); lg(ptr_id(info)); return appearance_mem; }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void status_cameras_parse_table() { cpp_status_cameras_parse_table(); }
void status_load_bitmaps() { cpp_status_load_bitmaps(); }
void status_init() { cpp_status_init(); }
void status_update_species_tab() { cpp_status_update_species_tab(); }
void status_update_member_buttons() { cpp_status_update_member_buttons(); }
void status_build_skill_list() { cpp_status_build_skill_list(); }
void status_update_scrollbar() { cpp_status_update_scrollbar(); }
void status_leave() { cpp_status_leave(); }
bool status_mouse_in_panel(int x, int y) { return cpp_status_mouse_in_panel(x, y); }
void status_apply_skill_points() { cpp_status_apply_skill_points(); }
void status_cancel_skill_points() { cpp_status_cancel_skill_points(); }
int status_frame(int key) { return cpp_status_frame(key); }
int status_handle_click(int key) { return cpp_status_handle_click(key); }
bool status_get_skill_points(int row) { return cpp_status_get_skill_points(row); }
void status_confirm_skills(int screen) { cpp_status_confirm_skills(screen); }
void status_goto_pending_screen() { cpp_status_goto_pending_screen(); }
void status_confirm_skills_cb(int button) { cpp_status_confirm_skills_cb(button); }
void status_page_up() { cpp_status_page_up(); }
void status_page_down() { cpp_status_page_down(); }
void status_button_action(int button) { cpp_status_button_action(button); }
void status_confirm_inventory() { cpp_status_confirm_inventory(); }
void status_goto_shop_or_inventory() { cpp_status_goto_shop_or_inventory(); }
void status_confirm_skills_switch_member(bool next) { cpp_status_confirm_skills_switch_member(next); }
void status_show_prev_member() { cpp_status_show_prev_member(); }
void status_confirm_skills_b_cb(int button) { cpp_status_confirm_skills_b_cb(button); }
void status_show_next_member() { cpp_status_show_next_member(); }
void status_confirm_skills_b_cb2(int button) { cpp_status_confirm_skills_b_cb2(button); }
void status_scroll_up() { cpp_status_scroll_up(); }
void status_scroll_down() { cpp_status_scroll_down(); }
void status_ai_popup_show() { cpp_status_ai_popup_show(); }
void status_confirm_close() { cpp_status_confirm_close(); }
void status_show_skill_tooltip(int row) { cpp_status_show_skill_tooltip(row); }
void status_update_buttons() { cpp_status_update_buttons(); }
void status_drag_scrollbar() { cpp_status_drag_scrollbar(); }
int status_ai_popup_frame(int key) { return cpp_status_ai_popup_frame(key); }
void status_handle_skill_buttons() { cpp_status_handle_skill_buttons(); }
void status_skill_increment(int row) { cpp_status_skill_increment(row); }
void status_skill_decrement(int row) { cpp_status_skill_decrement(row); }
int status_chain_popup_frame(int key) { return cpp_status_chain_popup_frame(key); }
void status_draw() { cpp_status_draw(); }
void status_draw_model() { cpp_status_draw_model(); }
void status_model_view_begin() { cpp_status_model_view_begin(); }
void status_model_view_end() { cpp_status_model_view_end(); }
void status_draw_level() { cpp_status_draw_level(); }
void status_draw_stats() { cpp_status_draw_stats(); }
void status_draw_skills() { cpp_status_draw_skills(); }
void status_draw_scrollbar() { cpp_status_draw_scrollbar(); }
void status_draw_skill_points() { cpp_status_draw_skill_points(); }
void status_draw_resistances() { cpp_status_draw_resistances(); }
void status_draw_status_effects() { cpp_status_draw_status_effects(); }
void status_draw_combat_style() { cpp_status_draw_combat_style(); }
void status_refresh_for_character() { cpp_status_refresh_for_character(); }

// ---- The world ------------------------------------------------------------------------------------------------------

struct range { void *p; size_t n; };
#define R(v) { (void *)&(v), sizeof(v) }
static range ranges[] = {
    R(status_skills_dirty), R(status_scrollbar_bm), R(status_thumb_x), R(status_thumb_y), R(status_num_skills),
    R(status_flags), R(status_pressed_button), R(status_scroll_pos), R(status_mouse_mode), R(status_skill_row_bm),
    R(status_drag_start_mouse_y), R(status_pending_screen), R(status_hover_row), R(status_thumb_bm_w),
    R(status_thumb_bm_h), R(status_skill_button_bm), R(status_thumb_w), R(status_thumb_h), R(status_saved_gr_offset_x),
    R(status_saved_gr_offset_y), R(status_skill_button2_bm), R(status_drag_start_thumb_y), R(status_skill_row_bm_w),
    R(status_skill_row_bm_h), R(status_skill_buttons_shown), R(status_skill_button_pressed), R(status_scrollbar_visible),
    R(status_skill_button_side), R(status_button_timer), R(status_buttons), R(status_skill_entries), R(game_flags),
    R(gr_screen.offset_x), R(gr_screen.offset_y), R(char_mem), R(player_mem),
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
static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_R, KEY_B, KEY_I, KEY_Q, KEY_ESC, 0x02, 0x11, 0x2f, 0x31, 0xd2 };

static void random_char(Character *c, bool head)
{
    c->handle = rndi(100000);
    c->level = (short)(rndi(70) - 2);
    c->xp = rndi(8) == 0 ? 30000000 + rndi(9000000) : rndi(300000) - 10;
    c->hp = rndi(10) == 0 ? 0.0f : (float)(rndi(100000)) / 77.0f;
    c->ap = (short)(rndi(500) - 5);
    for (int i = 0; i < (int)sizeof c->skill; i++)
        c->skill[i] = (unsigned char)rnd();
    c->type = rndi(3) ? 7 : rndi(12);
    c->flags = rndi(3) ? 0 : (unsigned)rnd();
    c->info = &info_mem;
    c->instance = (character_instance *)inst_mem;
    c->equipment[5] = rndi(4) ? &weapon : NULL;
    (void)head;
}

static void random_world()
{
    for (int i = 0; i < 21; i++) {
        ui_button_state *b = &status_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50;
        b->y = rndi(800) - 50;
        b->w = rndi(300);
        b->h = rndi(200);
    }
    for (int i = 0; i < 35; i++) {
        st_row *e = &status_skill_entries[i];
        e->is_chain = rndi(4) == 0;
        e->skill = rndi(MAX_SKILLS);
        e->base_level = rndi(12) - 1;
        e->level = rndi(14) - 1;
        e->pending = rndi(5) - 1;
    }
    status_num_skills = rndi(5) == 0 ? rndi(38) - 2 : rndi(25);   // -2..35 (build_skill_list never passes 35)
    status_scroll_pos = rndi(15);   // rows are read at scroll + row: kept in the array
    status_skills_dirty = rndi(3) == 0;
    status_flags = (unsigned)rndi(8);
    int pb = rndi(23) - 1;            // -1..21; 20 left out (record 21 is past the array: see the notes)
    status_pressed_button = pb == 20 ? 19 : pb;
    status_mouse_mode = rndi(8) - 1;
    status_hover_row = rndi(14) - 2;
    status_skill_buttons_shown = rndi(2);
    status_skill_button_pressed = rndi(2);
    status_skill_button_side = rndi(2);
    status_scrollbar_visible = rndi(2);
    status_thumb_x = rndi(1000); status_thumb_y = rndi(700); status_thumb_w = rndi(40); status_thumb_h = rndi(300);
    status_thumb_bm_w = rndi(40); status_thumb_bm_h = 1 + rndi(40);    // never 0: the C++ divides by it
    status_skill_row_bm_w = rndi(100); status_skill_row_bm_h = rndi(30);
    status_drag_start_mouse_y = rndi(800); status_drag_start_thumb_y = rndi(800);
    status_pending_screen = rndi(12);
    status_saved_gr_offset_x = rndi(100); status_saved_gr_offset_y = rndi(100);
    status_skill_row_bm = rndi(2800); status_skill_button_bm = rndi(2800); status_skill_button2_bm = rndi(2800);
    status_scrollbar_bm = rndi(2800);
    // value: -1 (invalid) or a time
    memset(&status_button_timer, 0, sizeof status_button_timer);
    *(int *)&status_button_timer = rndi(2) ? -1 : rndi(5000);

    game_flags = (int)(rnd() & 0x800f);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    ui_choice_popup_flags = rndi(2) ? 0x80000000u : (unsigned)rndi(16);
    gr_byte_25d921d = rndi(2);
    reported_frametime = (float)rndi(1000) / 3000.0f;
    gr_screen.offset_x = rndi(300) - 100; gr_screen.offset_y = rndi(300) - 100;
    gr_screen.max_w = 640 + rndi(1400); gr_screen.max_h = 480 + rndi(900);
    uint32_t m = (uint32_t)rnd(); memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_string_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_rect_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_mode_flat_alpha, &m, 4);
    ui_color_white.r = (unsigned char)rnd(); ui_color_white.g = (unsigned char)rnd(); ui_color_white.b = (unsigned char)rnd();
    ui_color_disabled.r = (unsigned char)rnd(); ui_color_disabled.g = (unsigned char)rnd(); ui_color_disabled.b = (unsigned char)rnd();

    for (int i = 0; i < 3; i++)
        random_char((Character *)char_mem[i], i == 0);
    // The living list: living_list -> char 1 -> char 2 -> living_list (or empty).
    Character *a = (Character *)char_mem[1], *b = (Character *)char_mem[2];
    if (rndi(5) == 0)
        living_list.live_next = &living_list;
    else {
        living_list.live_next = a;
        a->live_next = rndi(2) ? b : &living_list;
        b->live_next = &living_list;
    }
    status_character = rndi(8) == 0 ? NULL : (Character *)char_mem[0];
    summon_player = rndi(2) ? NULL : (Player *)player_mem[1];
    info_mem.species = rndi(7) - 1;
    static const char *const nm[] = { "Joseph", "Jekhar", "Flece", "Rosalind" };
    info_mem.name = nm[rndi(4)];
    info_mem.flags = rndi(2) ? 0x10000 : (unsigned)rndi(0x10000);
    weapon.type = &weapon_type;
    weapon_type.damage = (unsigned short)rnd();
    for (int k = 0; k < 2; k++) {
        Player *p = (Player *)player_mem[k];
        p->skill_points = rndi(8) - 2;
        p->num_progression = rndi(26) - 2;
        if (p->num_progression > 24) p->num_progression = 24;
        p->progression = progression;
    }
    for (int k = 0; k < 24; k++) {
        progression[k].level = rndi(60);
        progression[k].skill = rndi(4) == 0 ? 0x14 + rndi(2) : rndi(MAX_SKILLS);
        progression[k].value = rndi(10);
    }
    // The cursor near a target.
    int kind = rndi(5);
    if (kind == 0) {
        int on = rndi(21);
        game_mouse_x = status_buttons[on].x + rndi(status_buttons[on].w + 1);
        game_mouse_y = status_buttons[on].y + rndi(status_buttons[on].h + 1);
    } else if (kind == 1) {
        game_mouse_x = status_thumb_x + rndi(status_thumb_w + 1);
        game_mouse_y = status_thumb_y + rndi(status_thumb_h + 1);
    } else if (kind == 2) {
        // A skill row and its +/- pair (layout tables of the unit: 640 / 800 / 1024).
        static const int lx[3] = { 342, 428, 547 }, ly[3] = { 88, 109, 141 }, bx[3] = { 195, 244, 312 };
        game_mouse_x = lx[resolution_index] + (rndi(2) ? bx[resolution_index] + rndi(status_skill_row_bm_w + 2) : rndi(400));
        game_mouse_y = ly[resolution_index] + rndi(400);
    } else {
        game_mouse_x = rndi(1100) - 50;
        game_mouse_y = rndi(800) - 50;
    }
    // Some localized strings change per case (the format of 747, an empty name, a NULL slot).
    static char s747[32];
    static const char *const f747[] = { "Skill points: %d", "%d", "", "Points" };
    strcpy(s747, f747[rndi(4)]);
    localize_strings[747] = s747;
    // A slot read through localize_string_or_invalid may be NULL ("INVALID"): the skill names and descriptions, the
    // combat styles, the status effects. The slots the unit reads directly (XSTR, 654-755) never are, in the game.
    for (int k = 100; k < 100 + MAX_SKILLS; k++)
        localize_strings[k] = rndi(30) ? strings[k] : NULL;
    for (int k = 300; k < 300 + MAX_SKILLS; k++)
        localize_strings[k] = rndi(30) ? strings[k] : NULL;
    for (int k = 600; k < 640; k++)
        localize_strings[k] = rndi(30) ? strings[k] : NULL;
    localize_strings[734] = rndi(10) ? strings[734] : (char *)"";   // an empty key name: the chain row draws nothing
}

enum { F_COUNT = RS_STATUS_COUNT };
static const char *const fn_names[F_COUNT] = {
    "status_cameras_parse_table", "status_load_bitmaps", "status_init", "status_update_species_tab",
    "status_update_member_buttons", "status_build_skill_list", "status_update_scrollbar", "status_leave",
    "status_mouse_in_panel", "status_apply_skill_points", "status_cancel_skill_points", "status_frame",
    "status_handle_click", "status_get_skill_points", "status_confirm_skills", "status_goto_pending_screen",
    "status_confirm_skills_cb", "status_page_up", "status_page_down", "status_button_action", "status_confirm_inventory",
    "status_goto_shop_or_inventory", "status_confirm_skills_switch_member", "status_show_prev_member",
    "status_confirm_skills_b_cb", "status_show_next_member", "status_confirm_skills_b_cb2", "status_scroll_up",
    "status_scroll_down", "status_ai_popup_show", "status_confirm_close", "status_show_skill_tooltip",
    "status_update_buttons", "status_drag_scrollbar", "status_ai_popup_frame", "status_handle_skill_buttons",
    "status_skill_increment", "status_skill_decrement", "status_chain_popup_frame", "status_draw", "status_draw_model",
    "status_model_view_begin", "status_model_view_end", "status_draw_level", "status_draw_stats", "status_draw_skills",
    "status_draw_scrollbar", "status_draw_skill_points", "status_draw_resistances", "status_draw_status_effects",
    "status_draw_combat_style", "status_refresh_for_character",
};

// The functions that dereference status_character without a test (as the original): the case keeps it set.
static bool needs_character(int f)
{
    switch (f) {
    case RS_STATUS_CAMERAS_PARSE_TABLE: case RS_STATUS_LOAD_BITMAPS: case RS_STATUS_INIT:
    case RS_STATUS_UPDATE_SPECIES_TAB: case RS_STATUS_UPDATE_MEMBER_BUTTONS: case RS_STATUS_BUILD_SKILL_LIST:
    // Not status_leave: with the dirty flag it applies the points, which reads the character without a test.
    case RS_STATUS_UPDATE_SCROLLBAR: case RS_STATUS_MOUSE_IN_PANEL: case RS_STATUS_CANCEL_SKILL_POINTS:
    case RS_STATUS_REFRESH_FOR_CHARACTER: case RS_STATUS_PAGE_UP: case RS_STATUS_PAGE_DOWN: case RS_STATUS_SCROLL_UP:
    case RS_STATUS_SCROLL_DOWN: case RS_STATUS_DRAG_SCROLLBAR: case RS_STATUS_CONFIRM_SKILLS: case RS_STATUS_CONFIRM_SKILLS_CB:
    case RS_STATUS_GOTO_PENDING_SCREEN: case RS_STATUS_CONFIRM_INVENTORY: case RS_STATUS_CONFIRM_CLOSE:
    case RS_STATUS_GOTO_SHOP_OR_INVENTORY: case RS_STATUS_SHOW_NEXT_MEMBER: case RS_STATUS_SHOW_PREV_MEMBER:
    case RS_STATUS_CONFIRM_SKILLS_SWITCH_MEMBER: case RS_STATUS_MODEL_VIEW_END: case RS_STATUS_UPDATE_BUTTONS:
        return false;
    }
    return true;
}

// One side of a call: returns the function's int result (0 for void).
static long long run(int f, bool rust, int a, int b)
{
#define V(id, name, ...) case id: rust ? rs_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define RT(id, name, ...) case id: return rust ? rs_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__);
    switch (f) {
    V(RS_STATUS_CAMERAS_PARSE_TABLE, status_cameras_parse_table)
    V(RS_STATUS_LOAD_BITMAPS, status_load_bitmaps)
    V(RS_STATUS_INIT, status_init)
    V(RS_STATUS_UPDATE_SPECIES_TAB, status_update_species_tab)
    V(RS_STATUS_UPDATE_MEMBER_BUTTONS, status_update_member_buttons)
    V(RS_STATUS_BUILD_SKILL_LIST, status_build_skill_list)
    V(RS_STATUS_UPDATE_SCROLLBAR, status_update_scrollbar)
    V(RS_STATUS_LEAVE, status_leave)
    RT(RS_STATUS_MOUSE_IN_PANEL, status_mouse_in_panel, a, b)
    V(RS_STATUS_APPLY_SKILL_POINTS, status_apply_skill_points)
    V(RS_STATUS_CANCEL_SKILL_POINTS, status_cancel_skill_points)
    RT(RS_STATUS_FRAME, status_frame, a)
    RT(RS_STATUS_HANDLE_CLICK, status_handle_click, a)
    RT(RS_STATUS_GET_SKILL_POINTS, status_get_skill_points, a)
    V(RS_STATUS_CONFIRM_SKILLS, status_confirm_skills, a)
    V(RS_STATUS_GOTO_PENDING_SCREEN, status_goto_pending_screen)
    V(RS_STATUS_CONFIRM_SKILLS_CB, status_confirm_skills_cb, a)
    V(RS_STATUS_PAGE_UP, status_page_up)
    V(RS_STATUS_PAGE_DOWN, status_page_down)
    V(RS_STATUS_BUTTON_ACTION, status_button_action, a)
    V(RS_STATUS_CONFIRM_INVENTORY, status_confirm_inventory)
    V(RS_STATUS_GOTO_SHOP_OR_INVENTORY, status_goto_shop_or_inventory)
    V(RS_STATUS_CONFIRM_SKILLS_SWITCH_MEMBER, status_confirm_skills_switch_member, a != 0)
    V(RS_STATUS_SHOW_PREV_MEMBER, status_show_prev_member)
    V(RS_STATUS_CONFIRM_SKILLS_B_CB, status_confirm_skills_b_cb, a)
    V(RS_STATUS_SHOW_NEXT_MEMBER, status_show_next_member)
    V(RS_STATUS_CONFIRM_SKILLS_B_CB2, status_confirm_skills_b_cb2, a)
    V(RS_STATUS_SCROLL_UP, status_scroll_up)
    V(RS_STATUS_SCROLL_DOWN, status_scroll_down)
    V(RS_STATUS_AI_POPUP_SHOW, status_ai_popup_show)
    V(RS_STATUS_CONFIRM_CLOSE, status_confirm_close)
    V(RS_STATUS_SHOW_SKILL_TOOLTIP, status_show_skill_tooltip, a)
    V(RS_STATUS_UPDATE_BUTTONS, status_update_buttons)
    V(RS_STATUS_DRAG_SCROLLBAR, status_drag_scrollbar)
    RT(RS_STATUS_AI_POPUP_FRAME, status_ai_popup_frame, a)
    V(RS_STATUS_HANDLE_SKILL_BUTTONS, status_handle_skill_buttons)
    V(RS_STATUS_SKILL_INCREMENT, status_skill_increment, a)
    V(RS_STATUS_SKILL_DECREMENT, status_skill_decrement, a)
    RT(RS_STATUS_CHAIN_POPUP_FRAME, status_chain_popup_frame, a)
    V(RS_STATUS_DRAW, status_draw)
    V(RS_STATUS_DRAW_MODEL, status_draw_model)
    V(RS_STATUS_MODEL_VIEW_BEGIN, status_model_view_begin)
    V(RS_STATUS_MODEL_VIEW_END, status_model_view_end)
    V(RS_STATUS_DRAW_LEVEL, status_draw_level)
    V(RS_STATUS_DRAW_STATS, status_draw_stats)
    V(RS_STATUS_DRAW_SKILLS, status_draw_skills)
    V(RS_STATUS_DRAW_SCROLLBAR, status_draw_scrollbar)
    V(RS_STATUS_DRAW_SKILL_POINTS, status_draw_skill_points)
    V(RS_STATUS_DRAW_RESISTANCES, status_draw_resistances)
    V(RS_STATUS_DRAW_STATUS_EFFECTS, status_draw_status_effects)
    V(RS_STATUS_DRAW_COMBAT_STYLE, status_draw_combat_style)
    V(RS_STATUS_REFRESH_FOR_CHARACTER, status_refresh_for_character)
    }
#undef V
#undef RT
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    for (int i = 0; i < 6; i++)
        ai_combat_style_names[i] = &localize_strings[600 + i];
    for (int i = 0; i < 18; i++)
        status_effect_names[i] = &localize_strings[620 + i];
    for (int i = 0; i < MAX_SKILLS; i++) {
        skill_table[i].name = &localize_strings[100 + i];
        skill_table[i].description = &localize_strings[300 + i];
    }

    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wc = (unsigned char *)malloc(ws), *wr = (unsigned char *)malloc(ws);
    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        random_world();
        if (needs_character(f) && !status_character)
            status_character = (Character *)char_mem[0];
        int a, b = rndi(1000);
        if (f == RS_STATUS_FRAME || f == RS_STATUS_HANDLE_CLICK || f == RS_STATUS_AI_POPUP_FRAME || f == RS_STATUS_CHAIN_POPUP_FRAME)
            a = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
        else if (f == RS_STATUS_BUTTON_ACTION)
            a = rndi(24) - 2;
        else if (f == RS_STATUS_CONFIRM_SKILLS_CB || f == RS_STATUS_CONFIRM_SKILLS_B_CB || f == RS_STATUS_CONFIRM_SKILLS_B_CB2)
            a = rndi(5) - 2;
        else if (f == RS_STATUS_CONFIRM_SKILLS)
            a = rndi(12);
        else if (f == RS_STATUS_GET_SKILL_POINTS || f == RS_STATUS_SKILL_INCREMENT || f == RS_STATUS_SKILL_DECREMENT)
            a = rndi(40) - 2;
        else if (f == RS_STATUS_SHOW_SKILL_TOOLTIP)
            a = rndi(12);
        else
            a = rndi(1000);
        // status_show_skill_tooltip and the frame's row reads index status_scroll_pos + row: kept in the array.
        if (status_scroll_pos + 12 > 35)
            status_scroll_pos = rndi(20);
        world_get(w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a, b);
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a, b);
        world_get(wr);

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
    printf("status difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-38s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("status difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
