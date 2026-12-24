// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module status (the status screen,
// screen 2: game/new_status.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_STATUS. Not original
// code. Notes: src/rust/notes/status.md.
//
// The public names of the unit's 52 functions are defined here (the unit's own bodies are cpp_<name> under RUST_STATUS,
// include/engine/rust/status_rust.h). --rust: each forwards to the Rust export rs_status_<name>. Check build
// (--rust-check), the outermost call only (the depth guard):
// - compared (Rust first on a snapshot of the unit's .bss, without the 0x3628-byte camera table that no compared
//   function writes, plus the status character's skill bytes and its player's skill points when they exist; the
//   snapshot written back, the C++, results and bytes compared; the game keeps the C++'s):
//   status_update_species_tab, status_update_member_buttons, status_build_skill_list, status_update_scrollbar,
//   status_mouse_in_panel, status_cancel_skill_points, status_get_skill_points, status_page_up, status_page_down,
//   status_scroll_up, status_scroll_down, status_drag_scrollbar, status_skill_increment, status_skill_decrement,
//   status_refresh_for_character; status_apply_skill_points outside multiplayer (it sends a packet there) and with a
//   status character (the C++ would crash on none); and these when the call cannot act on the world:
//     status_handle_click: no Esc / R / B / I / Q key, no mouse press (either button), and no tooltip possible (the
//       input-ready test true with the cursor over the skill list); the wheel is compared (it only pages);
//     status_update_buttons: no release or auto-repeat would call status_button_action;
//     status_handle_skill_buttons: no release over the pressed half;
//     status_frame: the message box is up (it returns at once), or mode 2, or mode 0 / 1 / 4 with the predicate above.
//   The predictions use only the pure queries the functions call themselves (point_in_rect, mouse_was_pressed,
//   mouse_is_down, the button timer's valid / elapsed, interface_input_ready, gr_get_font_height,
//   ui_message_box_is_active, ui_has_owner_character: read in the source, 2026-12-17: none writes anything).
// - trace-only (they load files or bitmaps, pause the game, open screens, message boxes, popups or tooltips, change the
//   status character, play sounds, set the AI's style or a chain key, or draw): every other function.
// No function of the unit draws a random number. Differences go to experimental.log ("rust status: <name> differs
// ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// The planted faults (acceptance only, as ui_widgets' RustUiWidgetsFault): the glue reads [Debug] RustStatusFault at the
// first frame into the Rust's rs_status_fault (1 a state fault, 2 a draw fault: status.rs; 0 or absent in every normal
// run) and logs "PLANTED FAULT". Set it only through a scenario's #ini line. The C++ (plain, settled, and the check
// build's compared C++ side) has no fault.
#ifdef RUST_STATUS
#ifndef RUST_STATUS_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/status.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include <new>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/localize/localize.h"
#include "vsdk/ca/character_instance.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/interface/new_status.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/rust/status_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // Under FIXED_BUILD, gr_string, gr_rect, gr_bitmap, the clip calls are the widescreen wrappers, as in the unit; keep it last

// The unit's .bss the glue reads (no header declares them).
struct status_skill_entry_glue {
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
extern status_skill_entry_glue status_skill_entries[35];
extern const ui_button_def status_button_defs[21];
extern const int status_skill_list_pos[3][2];
extern int status_skill_row_right[3];
extern int status_skill_button_pos[3][2];
extern int status_page_size[3];

static const char *const fn_names[RS_STATUS_COUNT] = {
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
// 1 = compared (some calls only: apply, frame, handle_click, update_buttons, handle_skill_buttons; above).
static const unsigned char fn_checked[RS_STATUS_COUNT] = {
    0, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0,
    0, 1, 1, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
};
RG_COUNTERS(RS_STATUS_COUNT);
RG_MODULE(M, "status", RS_STATUS_COUNT, fn_names, rs_status_counters, fn_checked);
#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#endif
#ifdef RUST_STATUS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifdef FIXED_BUILD
static void report(const char *when)
{
    char extra[160];
    snprintf(extra, sizeof extra, "; events (Rust): scrollbar tile height 0 (the C++ would divide by zero) %llu",
             rs_status_counters[RS_STATUS_EV_SCROLL_DIV0]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_status_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_status_fault = exp_ini_int("Debug", "RustStatusFault", 0);
        if (rs_status_fault)
            exp_log("rust status: PLANTED FAULT %d ([Debug] RustStatusFault): a test run, not a game", rs_status_fault);
        exp_log("rust status: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_status_level_loaded() {}
#endif

// ---- The shims (the Rust's calls out of the unit) ------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_status: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}
static Character *C(void *c) { return (Character *)c; }

extern "C" {
// The message box callbacks the Rust passes: the public names (the same pointers the C++ passes). `extern`: a const at
// namespace scope would otherwise have internal linkage.
extern void (*const status_cb_ptr_confirm_skills_cb)(int);
extern void (*const status_cb_ptr_confirm_skills_b_cb)(int);
extern void (*const status_cb_ptr_confirm_skills_b_cb2)(int);
void (*const status_cb_ptr_confirm_skills_cb)(int) = status_confirm_skills_cb;
void (*const status_cb_ptr_confirm_skills_b_cb)(int) = status_confirm_skills_b_cb;
void (*const status_cb_ptr_confirm_skills_b_cb2)(int) = status_confirm_skills_b_cb2;

// Accessors.
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int status_cb_char_handle(void *c) { return C(c)->handle; }
int status_cb_char_level(void *c) { return C(c)->level; }
int status_cb_char_xp(void *c) { return C(c)->xp; }
float status_cb_char_hp(void *c) { return C(c)->hp; }
int status_cb_char_ap(void *c) { return C(c)->ap; }
unsigned char *status_cb_char_skill_ptr(void *c) { return C(c)->skill; }
int status_cb_char_type(void *c) { return C(c)->type; }
unsigned status_cb_char_flags(void *c) { return C(c)->flags; }
void *status_cb_char_live_next(void *c) { return C(c)->live_next; }
int status_cb_char_species(void *c) { return C(c)->info->species; }
void *status_cb_char_info(void *c) { return C(c)->info; }
const char *status_cb_char_info_name(void *c) { return C(c)->info->name; }
unsigned status_cb_char_info_flags(void *c) { return C(c)->info->flags; }
void *status_cb_char_instance(void *c) { return C(c)->instance; }
void *status_cb_char_weapon(void *c) { return C(c)->equipment[5]; }
int status_cb_weapon_damage(void *w) { return (unsigned short)((item_info *)w)->type->damage; }
int *status_cb_player_skill_points_ptr(void *p) { return &((Player *)p)->skill_points; }
int status_cb_player_num_progression(void *p) { return ((Player *)p)->num_progression; }
#endif
void status_cb_player_progression(void *p, int i, int *level, int *skill)
{
    *level = ((Player *)p)->progression[i].level;
    *skill = ((Player *)p)->progression[i].skill;
}
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *status_cb_summon_player() { return summon_player; }
char **status_cb_skill_name_slot(int skill) { return skill_table[skill].name; }
char **status_cb_skill_description_slot(int skill) { return skill_table[skill].description; }
int *status_cb_gr_offset_ptr(bool y) { return y ? &gr_screen.offset_y : &gr_screen.offset_x; }
int status_cb_gr_max_w() { return gr_screen.max_w; }
int status_cb_gr_max_h() { return gr_screen.max_h; }
#endif

// Calls.
void status_cb_new_icam_load(void *table, const char *filename) { new_icam_load(table, filename); }
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void status_cb_new_icam_get(void *table, const char *name, float *orient, float *pos)
{
    new_icam_get(table, name, (matrix *)orient, (vector3 *)pos);
}
float status_cb_ui_get_scale() { return ui_get_scale(); }
bool status_cb_progress_update(int flags) { return progress_update(flags); }
int status_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void status_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
bool status_cb_game_is_paused() { return game_is_paused(); }
void status_cb_game_pause(int a, int b) { game_pause(a, b); }
void status_cb_game_unpause() { game_unpause(); }
#endif
void status_cb_ui_screen_stop_player() { ui_screen_stop_player(); }
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void status_cb_statscreen_refresh_anim(void *c) { statscreen_refresh_anim(C(c)); }
void status_cb_statscreen_unload_anim(void *c) { statscreen_unload_anim(C(c)); }
void status_cb_statscreen_show_next_member(bool skip_summon) { statscreen_show_next_member(skip_summon); }
void status_cb_statscreen_show_prev_member(bool skip_summon) { statscreen_show_prev_member(skip_summon); }
void status_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
int status_cb_party_count_active() { return party_count_active(); }
void *status_cb_player_from_handle(int handle) { return player_from_handle(handle); }
float status_cb_get_skill(void *c, int skill) { return C(c)->get_skill(skill); }
int status_cb_chain_count_unlocked_skills(void *p) { return chain_count_unlocked_skills((Player *)p); }
int status_cb_chain_get_unlocked_skill(void *p, int n) { return chain_get_unlocked_skill((Player *)p, n); }
int status_cb_chain_config_find_skill(void *p, int skill) { return chain_config_find_skill((Player *)p, skill); }
void status_cb_character_set_chain_skill(void *p, int slot, int skill) { character_set_chain_skill((Player *)p, slot, skill); }
#endif
void status_cb_mp_send_character_skills(void *c) { mp_send_character_skills(C(c)); }
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void status_cb_shop_set_shopkeeper_from_char(void *c) { shop_set_shopkeeper_from_char(c); }
bool status_cb_ui_message_box_is_active() { return ui_message_box_is_active(); }
void status_cb_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                                   void (*callback)(int), int flags)
{
    ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags);
}
bool status_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool status_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool status_cb_mouse_is_down(int button) { return mouse_is_down(button); }
void status_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
void status_cb_timer_invalidate() { status_button_timer.invalidate(); }
void status_cb_timer_set_timeout(int ms) { status_button_timer.SetTimeout(ms); }
bool status_cb_timer_valid() { return status_button_timer.valid(); }
bool status_cb_timer_elapsed() { return status_button_timer.elapsed(); }
char *status_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
void status_cb_ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c)
{
    ui_choice_popup_show(title, x, y, num, items, a, b, c);
}
int status_cb_ui_choice_popup_frame(int key) { return ui_choice_popup_frame(key); }
void status_cb_ui_choice_popup_draw() { ui_choice_popup_draw(); }
bool status_cb_interface_input_ready() { return interface_input_ready(); }
void status_cb_ui_tooltip_set(int x, int y, int w, int h, const char *text) { ui_tooltip_set(x, y, w, h, text); }
int status_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
bool status_cb_ui_has_owner_character() { return ui_has_owner_character(); }
void status_cb_ai_set_18(void *c, int style) { AI_M(C(c))->set_18(style); }
int status_cb_ai_get_combat_style(void *c) { return AI_M(C(c))->get_combat_style(); }
float status_cb_xp_level_skill_cap(int level) { return xp_level_skill_cap(level); }
int status_cb_xp_for_level(int level) { return xp_for_level(level); }
char *status_cb_int_to_string_with_commas(char *dest, int size, int value) { return int_to_string_with_commas(dest, size, value); }
#endif
int status_cb_sprintf_i(char *out, const char *f, int a) { return sprintf(out, f, a); }
int status_cb_sprintf_ii(char *out, const char *f, int a, int b) { return sprintf(out, f, a, b); }
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void status_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void status_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
int status_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void status_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
#endif
// The widescreen wrappers under FIXED_BUILD (ui_shift.h, included last): ui_gr_string, ui_gr_rect, ui_gr_bitmap,
// ui_gr_get_clip, gr::ui_set_clip, as the unit's own calls.
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void status_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
void status_cb_gr_rect(int x, int y, int w, int h, unsigned mode, float z) { gr_rect(x, y, w, h, mode_of(mode), z); }
void status_cb_gr_bitmap(int bm, int x, int y, unsigned mode) { gr_bitmap(bm, x, y, mode_of(mode)); }
void status_cb_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void status_cb_gr_set_clip(int x, int y, int w, int h) { gr__set_clip(x, y, w, h); }
void status_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
#endif
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void status_cb_gr_set_alpha_test(bool enable) { gr_set_alpha_test(enable); }
#endif
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void status_cb_gr_setup_3d(float *orient, float *pos, float fov, bool zbuffer, int a5)
{
    gr_setup_3d((matrix *)orient, (vector3 *)pos, fov, zbuffer, a5);
}
int status_cb_gr_split_str(int *lengths, int *starts, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(lengths, starts, s, max_w, max_lines, ignore, font);
}
void status_cb_ui_apply_pulse_rgb(float *r, float *g, float *b, float offset) { ui_apply_pulse_rgb(r, g, b, offset); }
void status_cb_ui_3d_begin(float *pos) { ui_3d_begin((vector3 *)pos); }
void status_cb_ui_3d_end() { ui_3d_end(); }
void status_cb_matrix_make_identity(float *m) { MATRIX3_M((matrix *)m)->make_identity(); }
#endif
void status_cb_light_init(gr_light_desc *light) { new (light) gr_light_desc(); }
const char *status_cb_hero_model_prefix(void *c) { return CHAR_M(C(c))->hero_model_prefix(); }
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *status_cb_charinfo_get_multi_appearance(void *info) { return charinfo_get_multi_appearance((char_info *)info); }
void status_cb_instance_process(void *inst, float frametime, bool culled, int lod)
{
    ((character_instance *)inst)->process(frametime, culled, lod);
}
void status_cb_instance_render(void *inst, float *pos, float *orient, gr_light_desc *light)
{
    ((character_instance *)inst)->render((vector3 *)pos, (matrix *)orient, light);
}
int status_cb_get_max_stat(void *c, int stat) { return CHAR_M(C(c))->get_max_stat(stat); }
int status_cb_equip_bonus(void *c, int stat) { return CHAR_M(C(c))->equip_bonus(stat); }
#endif
float status_cb_get_protection(void *c) { return COMBAT_M(C(c))->get_protection(); }
#ifndef RUST_STATUS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float status_cb_get_resistance(void *c, int kind) { return CHAR_M(C(c))->get_resistance(kind); }
float status_cb_resist_equip_bonus(void *c, int kind) { return CHAR_M(C(c))->resist_equip_bonus(kind); }
bool status_cb_has_status(void *c, int status) { return CHAR_M(C(c))->has_status(status); }
#endif
void status_cb_strcat(char *dst, const char *src) { strcat(dst, src); }
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_STATUS_CHECK

void status_cameras_parse_table() { rs_status_cameras_parse_table(); }
void status_load_bitmaps() { rs_status_load_bitmaps(); }
void status_init() { rs_status_init(); }
void status_update_species_tab() { rs_status_update_species_tab(); }
void status_update_member_buttons() { rs_status_update_member_buttons(); }
void status_build_skill_list() { rs_status_build_skill_list(); }
void status_update_scrollbar() { rs_status_update_scrollbar(); }
void status_leave() { rs_status_leave(); }
bool status_mouse_in_panel(int x, int y) { return rs_status_mouse_in_panel(x, y); }
void status_apply_skill_points() { rs_status_apply_skill_points(); }
void status_cancel_skill_points() { rs_status_cancel_skill_points(); }
int status_frame(int key) { return rs_status_frame(key); }
int status_handle_click(int key) { return rs_status_handle_click(key); }
bool status_get_skill_points(int row) { return rs_status_get_skill_points(row); }
void status_confirm_skills(int screen) { rs_status_confirm_skills(screen); }
void status_goto_pending_screen() { rs_status_goto_pending_screen(); }
void status_confirm_skills_cb(int button) { rs_status_confirm_skills_cb(button); }
void status_page_up() { rs_status_page_up(); }
void status_page_down() { rs_status_page_down(); }
void status_button_action(int button) { rs_status_button_action(button); }
void status_confirm_inventory() { rs_status_confirm_inventory(); }
void status_goto_shop_or_inventory() { rs_status_goto_shop_or_inventory(); }
void status_confirm_skills_switch_member(bool next) { rs_status_confirm_skills_switch_member(next); }
void status_show_prev_member() { rs_status_show_prev_member(); }
void status_confirm_skills_b_cb(int button) { rs_status_confirm_skills_b_cb(button); }
void status_show_next_member() { rs_status_show_next_member(); }
void status_confirm_skills_b_cb2(int button) { rs_status_confirm_skills_b_cb2(button); }
void status_scroll_up() { rs_status_scroll_up(); }
void status_scroll_down() { rs_status_scroll_down(); }
void status_ai_popup_show() { rs_status_ai_popup_show(); }
void status_confirm_close() { rs_status_confirm_close(); }
void status_show_skill_tooltip(int row) { rs_status_show_skill_tooltip(row); }
void status_update_buttons() { rs_status_update_buttons(); }
void status_drag_scrollbar() { rs_status_drag_scrollbar(); }
int status_ai_popup_frame(int key) { return rs_status_ai_popup_frame(key); }
void status_handle_skill_buttons() { rs_status_handle_skill_buttons(); }
void status_skill_increment(int row) { rs_status_skill_increment(row); }
void status_skill_decrement(int row) { rs_status_skill_decrement(row); }
int status_chain_popup_frame(int key) { return rs_status_chain_popup_frame(key); }
void status_draw() { rs_status_draw(); }
void status_draw_model() { rs_status_draw_model(); }
void status_model_view_begin() { rs_status_model_view_begin(); }
void status_model_view_end() { rs_status_model_view_end(); }
void status_draw_level() { rs_status_draw_level(); }
void status_draw_stats() { rs_status_draw_stats(); }
void status_draw_skills() { rs_status_draw_skills(); }
void status_draw_scrollbar() { rs_status_draw_scrollbar(); }
void status_draw_skill_points() { rs_status_draw_skill_points(); }
void status_draw_resistances() { rs_status_draw_resistances(); }
void status_draw_status_effects() { rs_status_draw_status_effects(); }
void status_draw_combat_style() { rs_status_draw_combat_style(); }
void status_refresh_for_character() { rs_status_refresh_for_character(); }

#else

static rg_snapshot snap;

// The unit's .bss (without the camera table, which no compared function writes), and what the compared functions write
// outside it: the status character's skill bytes (status_apply_skill_points) and its player's skill points (cancel,
// increment, decrement).
static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, status_skills_dirty);
    RG_SNAP_VAR(&snap, status_scrollbar_bm);
    RG_SNAP_VAR(&snap, status_skill_entries);
    RG_SNAP_VAR(&snap, status_thumb_x);
    RG_SNAP_VAR(&snap, status_thumb_y);
    RG_SNAP_VAR(&snap, status_num_skills);
    RG_SNAP_VAR(&snap, status_flags);
    RG_SNAP_VAR(&snap, status_pressed_button);
    RG_SNAP_VAR(&snap, status_scroll_pos);
    RG_SNAP_VAR(&snap, status_skill_buttons_shown);
    RG_SNAP_VAR(&snap, status_button_timer);
    RG_SNAP_VAR(&snap, status_mouse_mode);
    RG_SNAP_VAR(&snap, status_skill_row_bm);
    RG_SNAP_VAR(&snap, status_drag_start_mouse_y);
    RG_SNAP_VAR(&snap, status_pending_screen);
    RG_SNAP_VAR(&snap, status_buttons);
    RG_SNAP_VAR(&snap, status_hover_row);
    RG_SNAP_VAR(&snap, status_skill_button_pressed);
    RG_SNAP_VAR(&snap, status_thumb_bm_w);
    RG_SNAP_VAR(&snap, status_thumb_bm_h);
    RG_SNAP_VAR(&snap, status_skill_button_bm);
    RG_SNAP_VAR(&snap, status_thumb_w);
    RG_SNAP_VAR(&snap, status_thumb_h);
    RG_SNAP_VAR(&snap, status_scrollbar_visible);
    RG_SNAP_VAR(&snap, status_saved_gr_offset_x);
    RG_SNAP_VAR(&snap, status_saved_gr_offset_y);
    RG_SNAP_VAR(&snap, status_skill_button2_bm);
    RG_SNAP_VAR(&snap, status_skill_button_side);
    RG_SNAP_VAR(&snap, status_drag_start_thumb_y);
    RG_SNAP_VAR(&snap, status_skill_row_bm_w);
    RG_SNAP_VAR(&snap, status_skill_row_bm_h);
    if (status_character) {
        rg_snap_add(&snap, "status_character->skill", status_character->skill, sizeof status_character->skill);
        Player *p = player_from_handle(status_character->handle);
        if (p)
            rg_snap_add(&snap, "player->skill_points", &p->skill_points, sizeof p->skill_points);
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
#define COMPARE_VOID(id, rs_call, cpp_call)                                                                            \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit();                                                                                                   \
        rs_call;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_RET(T, id, rs_call, cpp_call)                                                                          \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit();                                                                                                   \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (int)r, (int)v);                                                                         \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)

// ---- The "cannot act" predictions (pure queries only) ----------------------------------------------------------------

// status_handle_click would act: a key it takes, a mouse press, or a possible tooltip (input ready and the cursor over
// the skill list).
static bool click_would_act(int key)
{
    switch (key) {
    case KEY_ESC: case KEY_R: case KEY_B: case KEY_I: case KEY_Q:
        return true;
    }
    if (mouse_was_pressed(0) || mouse_was_pressed(1))
        return true;
    if (interface_input_ready()) {
        int rows = status_num_skills;
        if (rows >= status_page_size[resolution_index])
            rows = status_page_size[resolution_index];
        int font_h = gr_get_font_height(-1);
        if (point_in_rect(game_mouse_x, game_mouse_y, status_skill_list_pos[resolution_index][0],
                          status_skill_list_pos[resolution_index][1], status_skill_row_right[resolution_index], rows * font_h))
            return true;
    }
    return false;
}

// status_update_buttons would call status_button_action: record pressed + 1 lit or under the cursor, and the release
// with the timer invalid, or the button held with the timer valid and elapsed.
static bool update_would_act()
{
    if (status_pressed_button < 0 || status_pressed_button >= 21)
        return false;
    ui_button_state *b = &status_buttons[status_pressed_button + 1];
    bool lit = (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
    if (!lit)
        return false;
    if (!mouse_is_down(0))
        return !status_button_timer.valid();
    return status_button_timer.valid() && status_button_timer.elapsed();
}

// status_handle_skill_buttons would act: the release over the pressed half.
static bool skill_buttons_would_act()
{
    int font_h = gr_get_font_height(-1);
    int x = status_skill_list_pos[resolution_index][0] + status_skill_button_pos[resolution_index][0];
    int y = status_skill_list_pos[resolution_index][1] + status_skill_button_pos[resolution_index][1]
            + status_hover_row * font_h;
    int half = (int)((status_skill_row_bm_w + 1.0f) * 0.5f);
    if (!status_skill_button_side)
        x += half;
    return point_in_rect(game_mouse_x, game_mouse_y, x, y, half, status_skill_row_bm_h) && !mouse_is_down(0);
}

static bool frame_would_act(int key)
{
    if (ui_message_box_is_active())
        return false;
    switch (status_mouse_mode) {
    case 0: return click_would_act(key);
    case 1: return update_would_act();
    case 2: return false;
    case 4: return skill_buttons_would_act();
    case 3: case 5: return true;
    }
    return false;
}

// ---- Trace-only -----------------------------------------------------------------------------------------------------

void status_cameras_parse_table() { TRACE_ONLY(RS_STATUS_CAMERAS_PARSE_TABLE, cpp_status_cameras_parse_table()); }
void status_load_bitmaps() { TRACE_ONLY(RS_STATUS_LOAD_BITMAPS, cpp_status_load_bitmaps()); }
void status_init() { TRACE_ONLY(RS_STATUS_INIT, cpp_status_init()); }
void status_leave() { TRACE_ONLY(RS_STATUS_LEAVE, cpp_status_leave()); }
void status_confirm_skills(int screen) { TRACE_ONLY(RS_STATUS_CONFIRM_SKILLS, cpp_status_confirm_skills(screen)); }
void status_goto_pending_screen() { TRACE_ONLY(RS_STATUS_GOTO_PENDING_SCREEN, cpp_status_goto_pending_screen()); }
void status_confirm_skills_cb(int button) { TRACE_ONLY(RS_STATUS_CONFIRM_SKILLS_CB, cpp_status_confirm_skills_cb(button)); }
void status_button_action(int button) { TRACE_ONLY(RS_STATUS_BUTTON_ACTION, cpp_status_button_action(button)); }
void status_confirm_inventory() { TRACE_ONLY(RS_STATUS_CONFIRM_INVENTORY, cpp_status_confirm_inventory()); }
void status_goto_shop_or_inventory() { TRACE_ONLY(RS_STATUS_GOTO_SHOP_OR_INVENTORY, cpp_status_goto_shop_or_inventory()); }
void status_confirm_skills_switch_member(bool next)
{
    TRACE_ONLY(RS_STATUS_CONFIRM_SKILLS_SWITCH_MEMBER, cpp_status_confirm_skills_switch_member(next));
}
void status_show_prev_member() { TRACE_ONLY(RS_STATUS_SHOW_PREV_MEMBER, cpp_status_show_prev_member()); }
void status_confirm_skills_b_cb(int button) { TRACE_ONLY(RS_STATUS_CONFIRM_SKILLS_B_CB, cpp_status_confirm_skills_b_cb(button)); }
void status_show_next_member() { TRACE_ONLY(RS_STATUS_SHOW_NEXT_MEMBER, cpp_status_show_next_member()); }
void status_confirm_skills_b_cb2(int button) { TRACE_ONLY(RS_STATUS_CONFIRM_SKILLS_B_CB2, cpp_status_confirm_skills_b_cb2(button)); }
void status_ai_popup_show() { TRACE_ONLY(RS_STATUS_AI_POPUP_SHOW, cpp_status_ai_popup_show()); }
void status_confirm_close() { TRACE_ONLY(RS_STATUS_CONFIRM_CLOSE, cpp_status_confirm_close()); }
void status_show_skill_tooltip(int row) { TRACE_ONLY(RS_STATUS_SHOW_SKILL_TOOLTIP, cpp_status_show_skill_tooltip(row)); }
int status_ai_popup_frame(int key) { TRACE_ONLY(RS_STATUS_AI_POPUP_FRAME, cpp_status_ai_popup_frame(key)); }
int status_chain_popup_frame(int key) { TRACE_ONLY(RS_STATUS_CHAIN_POPUP_FRAME, cpp_status_chain_popup_frame(key)); }
void status_draw() { TRACE_ONLY(RS_STATUS_DRAW, cpp_status_draw()); }
void status_draw_model() { TRACE_ONLY(RS_STATUS_DRAW_MODEL, cpp_status_draw_model()); }
void status_model_view_begin() { TRACE_ONLY(RS_STATUS_MODEL_VIEW_BEGIN, cpp_status_model_view_begin()); }
void status_model_view_end() { TRACE_ONLY(RS_STATUS_MODEL_VIEW_END, cpp_status_model_view_end()); }
void status_draw_level() { TRACE_ONLY(RS_STATUS_DRAW_LEVEL, cpp_status_draw_level()); }
void status_draw_stats() { TRACE_ONLY(RS_STATUS_DRAW_STATS, cpp_status_draw_stats()); }
void status_draw_skills() { TRACE_ONLY(RS_STATUS_DRAW_SKILLS, cpp_status_draw_skills()); }
void status_draw_scrollbar() { TRACE_ONLY(RS_STATUS_DRAW_SCROLLBAR, cpp_status_draw_scrollbar()); }
void status_draw_skill_points() { TRACE_ONLY(RS_STATUS_DRAW_SKILL_POINTS, cpp_status_draw_skill_points()); }
void status_draw_resistances() { TRACE_ONLY(RS_STATUS_DRAW_RESISTANCES, cpp_status_draw_resistances()); }
void status_draw_status_effects() { TRACE_ONLY(RS_STATUS_DRAW_STATUS_EFFECTS, cpp_status_draw_status_effects()); }
void status_draw_combat_style() { TRACE_ONLY(RS_STATUS_DRAW_COMBAT_STYLE, cpp_status_draw_combat_style()); }

// ---- Compared -------------------------------------------------------------------------------------------------------

#define COMPARED_VOID0(name, ID)                                                                                       \
    void name()                                                                                                        \
    {                                                                                                                  \
        RG_NESTED(&M, ID, cpp_##name());                                                                               \
        COMPARE_VOID(ID, rs_##name(), cpp_##name());                                                                   \
    }
COMPARED_VOID0(status_update_species_tab, RS_STATUS_UPDATE_SPECIES_TAB)
COMPARED_VOID0(status_update_member_buttons, RS_STATUS_UPDATE_MEMBER_BUTTONS)
COMPARED_VOID0(status_build_skill_list, RS_STATUS_BUILD_SKILL_LIST)
COMPARED_VOID0(status_update_scrollbar, RS_STATUS_UPDATE_SCROLLBAR)
COMPARED_VOID0(status_cancel_skill_points, RS_STATUS_CANCEL_SKILL_POINTS)
COMPARED_VOID0(status_page_up, RS_STATUS_PAGE_UP)
COMPARED_VOID0(status_page_down, RS_STATUS_PAGE_DOWN)
COMPARED_VOID0(status_scroll_up, RS_STATUS_SCROLL_UP)
COMPARED_VOID0(status_scroll_down, RS_STATUS_SCROLL_DOWN)
COMPARED_VOID0(status_drag_scrollbar, RS_STATUS_DRAG_SCROLLBAR)
COMPARED_VOID0(status_refresh_for_character, RS_STATUS_REFRESH_FOR_CHARACTER)

bool status_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_STATUS_MOUSE_IN_PANEL, cpp_status_mouse_in_panel(x, y));
    COMPARE_RET(bool, RS_STATUS_MOUSE_IN_PANEL, rs_status_mouse_in_panel(x, y), cpp_status_mouse_in_panel(x, y));
}

void status_apply_skill_points()
{
    RG_NESTED(&M, RS_STATUS_APPLY_SKILL_POINTS, cpp_status_apply_skill_points());
    if ((game_flags & 2) || !status_character)
        TRACE_ONLY(RS_STATUS_APPLY_SKILL_POINTS, cpp_status_apply_skill_points());
    COMPARE_VOID(RS_STATUS_APPLY_SKILL_POINTS, rs_status_apply_skill_points(), cpp_status_apply_skill_points());
}

bool status_get_skill_points(int row)
{
    RG_NESTED(&M, RS_STATUS_GET_SKILL_POINTS, cpp_status_get_skill_points(row));
    COMPARE_RET(bool, RS_STATUS_GET_SKILL_POINTS, rs_status_get_skill_points(row), cpp_status_get_skill_points(row));
}

void status_skill_increment(int row)
{
    RG_NESTED(&M, RS_STATUS_SKILL_INCREMENT, cpp_status_skill_increment(row));
    COMPARE_VOID(RS_STATUS_SKILL_INCREMENT, rs_status_skill_increment(row), cpp_status_skill_increment(row));
}

void status_skill_decrement(int row)
{
    RG_NESTED(&M, RS_STATUS_SKILL_DECREMENT, cpp_status_skill_decrement(row));
    COMPARE_VOID(RS_STATUS_SKILL_DECREMENT, rs_status_skill_decrement(row), cpp_status_skill_decrement(row));
}

int status_frame(int key)
{
    RG_NESTED(&M, RS_STATUS_FRAME, cpp_status_frame(key));
    if (frame_would_act(key))
        TRACE_ONLY(RS_STATUS_FRAME, cpp_status_frame(key));
    COMPARE_RET(int, RS_STATUS_FRAME, rs_status_frame(key), cpp_status_frame(key));
}

int status_handle_click(int key)
{
    RG_NESTED(&M, RS_STATUS_HANDLE_CLICK, cpp_status_handle_click(key));
    if (click_would_act(key))
        TRACE_ONLY(RS_STATUS_HANDLE_CLICK, cpp_status_handle_click(key));
    COMPARE_RET(int, RS_STATUS_HANDLE_CLICK, rs_status_handle_click(key), cpp_status_handle_click(key));
}

void status_update_buttons()
{
    RG_NESTED(&M, RS_STATUS_UPDATE_BUTTONS, cpp_status_update_buttons());
    if (update_would_act())
        TRACE_ONLY(RS_STATUS_UPDATE_BUTTONS, cpp_status_update_buttons());
    COMPARE_VOID(RS_STATUS_UPDATE_BUTTONS, rs_status_update_buttons(), cpp_status_update_buttons());
}

void status_handle_skill_buttons()
{
    RG_NESTED(&M, RS_STATUS_HANDLE_SKILL_BUTTONS, cpp_status_handle_skill_buttons());
    if (skill_buttons_would_act())
        TRACE_ONLY(RS_STATUS_HANDLE_SKILL_BUTTONS, cpp_status_handle_skill_buttons());
    COMPARE_VOID(RS_STATUS_HANDLE_SKILL_BUTTONS, rs_status_handle_skill_buttons(), cpp_status_handle_skill_buttons());
}

#endif // RUST_STATUS_CHECK

#endif // RUST_STATUS_RETIRED
#endif // RUST_STATUS
