// The Rust port, round 9 (docs/future/rust-port.md, 2026-12-17): the glue of the module side_screens (the journal,
// assessment, tutorial and credits screens: game/new_journal.cpp, new_assess.cpp, new_tutorial.cpp, new_credits.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_SIDE_SCREENS. Not original code. Notes:
// src/rust/notes/side_screens.md.
//
// The public names of the units' 70 ported functions are defined here (the units' own bodies are cpp_<name> under
// RUST_SIDE_SCREENS, include/engine/rust/side_screens_rust.h). --rust: each forwards to the Rust export
// rs_side_screens_<name>. credits_parse_table stays C++ (a TextFile local with a destructor) and keeps its public name in
// the unit. Check build (--rust-check), the outermost call only (the depth guard, one for the whole module):
// - compared (Rust first on a snapshot of the unit's .bss, the snapshot written back, the C++, results, out-arguments
//   and bytes compared; the game keeps the C++'s): the functions that only change their unit's state (the scrollbars,
//   the scroll and page functions, the quest selection, journal_get_quest, the drags, assess_format_info,
//   tutorial_reset / layout / ok_hit_test / is_active, credits_get_line_size, the mouse_in_panel queries); and these
//   when the call cannot act on the world:
//     journal_handle_click / assess_handle_click: no key the screen takes (Esc, Q, B, I, R / Esc) and no mouse press;
//     journal_update_buttons / assess_update_buttons: no release or auto-repeat would call the button action;
//     journal_frame / assess_frame: mode 0 or 1 with the predicates above, or mode 2 (the drag);
//     the five tutorial conditions: their flag tests say false (no savegame flag, door or effect is touched);
//     tutorial_frame: no entry's condition can fire, and no Space, Esc or press with a hint shown;
//     credits_frame: the fade timer not elapsed and no Esc.
//   The predictions use only the pure queries the functions call themselves (point_in_rect, mouse_was_pressed,
//   mouse_is_down, the repeat timers' valid / elapsed, savegame::get_flag, level_script_find_index,
//   interface_get_screen; read in the source, 2026-12-17: none writes anything).
// - trace-only (they load bitmaps, pause the game, open or close screens, play sounds, music or a movie, fade, write the
//   console or the level pool, or draw): every other function.
// No function of the units draws a random number. Differences go to experimental.log ("rust side_screens: <name>
// differs ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// The planted faults (acceptance only, as status's RustStatusFault): the glue reads [Debug] RustSideScreensFault at the
// first frame into the Rust's rs_side_screens_fault (1-8, side_screens.rs; 0 or absent in every normal run) and logs
// "PLANTED FAULT". Set it only through a scenario's #ini line. The C++ has no fault.
#ifdef RUST_SIDE_SCREENS
#ifndef RUST_SIDE_SCREENS_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/side_screens.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/movie.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/matrix.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/interface/new_journal.h"
#include "summoner/interface/new_assess.h"
#include "summoner/interface/new_tutorial.h"
#include "summoner/interface/new_credits.h"
#include "summoner/player/player.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "engine/rust/side_screens_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // Under FIXED_BUILD, gr_string, the clip calls, gr_screen_height are the widescreen wrappers, as in the units; keep it last

static_assert(SPECIES_FLECE == 2, "side_screens: side_screens.rs's SPECIES_FLECE");
static_assert(ARG_NONE == 1 && ARG_TRUE == 0x40 && ARG_FALSE == 0x80, "side_screens: side_screens.rs's ARG_* bits");

// The units' .bss the glue reads (no header declares them).
struct tutorial_entry_glue {
    bool (*cond)();
    void *pages;
    int num_pages, level, script, screen, x, y, w;
};
static_assert(sizeof(tutorial_entry_glue) == 0x30, "side_screens: tutorial_entry (the unit asserts the same)");
extern int journal_desc_line_count, journal_desc_scrollbar_x, journal_desc_scrollbar_y, journal_drag_start_y;
extern quest_info *journal_selected_quest, *journal_hover_quest;
extern int journal_mouse_mode, journal_drag_start_thumb, journal_list_scrollbar_size[2][2], journal_pressed_button;
extern RealtimeTimer journal_repeat_timer;
extern ui_button_state journal_buttons[19];
extern int journal_scrollbar_bm, journal_desc_scrollbar_w, journal_desc_scrollbar_h;
extern bool journal_list_scrollbar_visible[2], journal_desc_scrollbar_visible;
extern int journal_drag_scrollbar_index, journal_leave_flags, journal_list_scroll_pos[2], journal_scrollbar_bm_w;
extern int journal_scrollbar_bm_h, journal_thumb_pos[2][2], journal_list_count[2], journal_desc_first_line;
extern int assess_scrollbar_w, assess_scrollbar_h, assess_scrollbar_x, assess_scrollbar_y, assess_paused_game;
extern int assess_pressed_button, assess_scrollbar_bm_w, assess_scrollbar_bm_h;
extern screen_button assess_buttons[7];
extern int assess_scroll_pos;
extern RealtimeTimer assess_repeat_timer;
extern int assess_drag_start_thumb;
extern bool assess_scrollbar_visible;
extern int assess_scrollbar_bm, assess_line_count, assess_drag_start_y;
extern char assess_text[256];
extern int assess_mouse_mode;
extern bool tutorial_was_paused, tutorial_drawn;
extern int tutorial_page;
extern tutorial_entry_glue *tutorial_current;
extern tutorial_entry_glue tutorial_entries[5];
extern char *credits_lines;
extern int credits_left_align;
extern unsigned int credits_saved_mempool_offset;
extern int credits_line_count;
extern RealtimeTimer credits_timer;
extern int credits_bkgrnd_bm;
extern float credits_scroll_y;

static const char *const fn_names[RS_SS_COUNT] = {
    "journal_load_bitmaps",
    "journal_init",
    "journal_update_list_scrollbar",
    "journal_select_quest",
    "journal_update_desc_scrollbar",
    "journal_leave",
    "journal_mouse_in_panel",
    "journal_frame",
    "journal_handle_click",
    "journal_get_quest",
    "journal_list_page_up",
    "journal_list_page_down",
    "journal_desc_page_up",
    "journal_desc_page_down",
    "journal_button_action",
    "journal_goto_shop_or_status",
    "journal_goto_inventory",
    "journal_list_scroll_up",
    "journal_list_scroll_down",
    "journal_desc_scroll_up",
    "journal_desc_scroll_down",
    "journal_update_buttons",
    "journal_drag_scrollbar",
    "journal_draw",
    "journal_draw_quest_list",
    "journal_draw_description",
    "journal_draw_list_scrollbar",
    "journal_draw_desc_scrollbar",
    "assess_load_bitmaps",
    "assess_init",
    "assess_format_info",
    "assess_update_scrollbar",
    "assess_leave",
    "assess_frame",
    "assess_handle_click",
    "assess_page_up",
    "assess_page_down",
    "assess_button_action",
    "assess_scroll_up",
    "assess_scroll_down",
    "assess_update_buttons",
    "assess_drag_scrollbar",
    "assess_draw",
    "assess_draw_text",
    "assess_draw_scrollbar",
    "assess_mouse_in_panel",
    "cmd_Ignore_tutorial",
    "tutorial_cond_basic_controls",
    "tutorial_cond_combat_part1",
    "tutorial_cond_combat_part2",
    "tutorial_cond_sewer_flece",
    "tutorial_cond_ring",
    "tutorial_reset",
    "tutorial_show",
    "tutorial_close",
    "tutorial_layout",
    "tutorial_ok_hit_test",
    "tutorial_frame",
    "tutorial_draw",
    "tutorial_is_active",
    "tutorial_mouse_in_panel",
    "credits_init",
    "credits_exit",
    "credits_get_line_size",
    "credits_leave",
    "credits_mouse_in_panel",
    "credits_frame",
    "credits_finish",
    "credits_draw",
    "credits_draw_lines",
};
// 1 = compared (for P and S: some calls only, the predicates below).
static const unsigned char fn_checked[RS_SS_COUNT] = {
    0, 0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 0, 0,
};
RG_COUNTERS(RS_SS_COUNT);
RG_MODULE(M, "side_screens", RS_SS_COUNT, fn_names, rs_side_screens_counters, fn_checked);
#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#endif
#ifdef RUST_SIDE_SCREENS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifdef FIXED_BUILD
static void report(const char *when)
{
    char extra[240];
    snprintf(extra, sizeof extra,
             "; events (Rust): scrollbar tile height 0 (the C++ would divide by zero) %llu, journal description line past "
             "the 16 split lines (the C++ would read its stack) %llu",
             rs_side_screens_counters[RS_SS_EV_SCROLL_DIV0], rs_side_screens_counters[RS_SS_EV_DESC_LINE_RANGE]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_side_screens_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_side_screens_fault = exp_ini_int("Debug", "RustSideScreensFault", 0);
        if (rs_side_screens_fault)
            exp_log("rust side_screens: PLANTED FAULT %d ([Debug] RustSideScreensFault): a test run, not a game",
                    rs_side_screens_fault);
        exp_log("rust side_screens: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_side_screens_level_loaded() {}
#endif

// ---- The shims (the Rust's calls out of the units) -----------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_side_screens: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}
static Character *C(void *c) { return (Character *)c; }
static quest_info *Q(void *q) { return (quest_info *)q; }
static RealtimeTimer *timer_of(int t) { return t == 0 ? &journal_repeat_timer : t == 1 ? &assess_repeat_timer : &credits_timer; }

extern "C" {
// Accessors.
void *side_screens_cb_quest_at(int i) { return &quest_table[i]; }
int side_screens_cb_quest_index(void *q) { return (int)(Q(q) - quest_table); }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
unsigned char side_screens_cb_quest_side(void *q) { return Q(q)->side_quest; }
const char *side_screens_cb_quest_name(void *q) { return Q(q)->name; }
const char *side_screens_cb_quest_step_text(void *q, int step) { return Q(q)->steps[step].text; }
const char *side_screens_cb_char_info_name(void *c) { return C(c)->info->name; }
int side_screens_cb_char_level(void *c) { return C(c)->level; }
float side_screens_cb_char_hp(void *c) { return C(c)->hp; }
void *side_screens_cb_char_weapon(void *c) { return C(c)->equipment[5]; }
unsigned side_screens_cb_char_info_flags(void *c) { return C(c)->info->flags; }
int side_screens_cb_weapon_damage(void *w) { return (unsigned short)((item_info *)w)->type->damage; }
int side_screens_cb_info_damage(void *c) { return (unsigned short)C(c)->info->damage; }
#endif
void side_screens_cb_info_resistance(void *c, int *out) { memcpy(out, &C(c)->info->resistance, sizeof(resistance_set)); }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char **side_screens_cb_damage_type_name_slot(int i) { return damage_type_loc_names[i]; }
char **side_screens_cb_resistance_level_name_slot(int r) { return resistance_level_names[r]; }
void *side_screens_cb_char_live_next(void *c) { return C(c)->live_next; }
void *side_screens_cb_living_inactive_head() { return &living_list_inactive; }
void *side_screens_cb_party_head() { return &party_list; }
void *side_screens_cb_player_next(void *p) { return ((Player *)p)->next; }
#endif
int side_screens_cb_player_species(void *p) { return living_from_handle(((Player *)p)->handle)->info->species; }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float side_screens_cb_level_session_time() { return level_session_time; }
const char *side_screens_cb_level_script_name() { return level_script_name; }
unsigned side_screens_cb_mempool_offset() { return level_mempool.offset; }
#endif
void side_screens_cb_mempool_set_offset(unsigned off) { level_mempool.offset = off; }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int side_screens_cb_console_calling() { return calling_a_command_function; }
int side_screens_cb_console_help() { return doing_help_for_comand; }
int side_screens_cb_console_status() { return checking_status_for_command; }
unsigned side_screens_cb_arg_type() { return arg_type; }
char *side_screens_cb_string_buffer() { return string_buffer; }
#endif

// Calls.
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float side_screens_cb_ui_get_scale() { return ui_get_scale(); }
bool side_screens_cb_progress_update(int flags) { return progress_update(flags); }
int side_screens_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void side_screens_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
bool side_screens_cb_game_is_paused() { return game_is_paused(); }
void side_screens_cb_game_pause(int a, int b) { game_pause(a, b); }
void side_screens_cb_game_unpause() { game_unpause(); }
#endif
void side_screens_cb_ui_screen_stop_player() { ui_screen_stop_player(); }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int side_screens_cb_get_quest_bit(int i) { return savegame_state.get_quest_bit(i); }
int side_screens_cb_quest_get_current_step(int i) { return quest_get_current_step(i); }
void side_screens_cb_statscreen_refresh_anim(void *c) { statscreen_refresh_anim(C(c)); }
void side_screens_cb_shop_set_shopkeeper_from_char(void *c) { shop_set_shopkeeper_from_char(c); }
void side_screens_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
void side_screens_cb_interface_close_screen() { interface_close_screen(); }
int side_screens_cb_interface_get_screen() { return interface_get_screen(); }
int side_screens_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
int side_screens_cb_sound_play_2d(int sound, float volume) { return sound_play_2d(sound, volume); }
bool side_screens_cb_ui_has_owner_character() { return ui_has_owner_character(); }
bool side_screens_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool side_screens_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool side_screens_cb_mouse_is_down(int button) { return mouse_is_down(button); }
void side_screens_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
void side_screens_cb_mouse_flush() { mouse_flush(); }
#endif
void side_screens_cb_timer_invalidate(int t) { timer_of(t)->invalidate(); }
void side_screens_cb_timer_set_timeout(int t, int ms) { timer_of(t)->SetTimeout(ms); }
bool side_screens_cb_timer_valid(int t) { return timer_of(t)->valid(); }
bool side_screens_cb_timer_elapsed(int t) { return timer_of(t)->elapsed(); }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int side_screens_cb_gr_split_str(int *lengths, int *starts, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(lengths, starts, s, max_w, max_lines, ignore, font);
}
int side_screens_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void side_screens_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
void side_screens_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void side_screens_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
void side_screens_cb_gr_set_alpha(int a) { gr_set_alpha(a); }
#endif
// The widescreen wrappers under FIXED_BUILD (ui_shift.h, included last): ui_gr_string, ui_gr_get_clip, gr::ui_set_clip,
// ui_gr_screen_height, as the units' own calls.
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void side_screens_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
void side_screens_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
void side_screens_cb_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void side_screens_cb_gr_set_clip(int x, int y, int w, int h) { gr::set_clip(x, y, w, h); }
int side_screens_cb_gr_screen_height() { return gr_screen_height(); }
void side_screens_cb_gr_fade_in(int ms) { gr_fade_in(ms); }
void side_screens_cb_gr_fade_out(int ms) { gr_fade_out(ms); }
char *side_screens_cb_gr_string_truncate_ellipsis(char *dest, const char *s, int max_w, int font)
{
    return gr_string_truncate_ellipsis(dest, s, max_w, font);
}
char *side_screens_cb_localize_quest_name(const char *name) { return localize_quest_name(name); }
char *side_screens_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
void side_screens_cb_ui_draw_text_box(int x, int y, int w, int h) { ui_draw_text_box(x, y, w, h); }
void side_screens_cb_char_get_display_name(void *c, char *buf) { C(c)->get_display_name(buf); }
int side_screens_cb_char_get_max_stat(void *c, int stat) { return CHAR_M(C(c))->get_max_stat(stat); }
#endif
float side_screens_cb_char_get_protection(void *c) { return COMBAT_M(C(c))->get_protection(); }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float side_screens_cb_char_get_resistance(void *c, int kind) { return CHAR_M(C(c))->get_resistance(kind); }
const char *side_screens_cb_char_get_name(void *c) { return C(c)->get_name(); }
#endif
bool side_screens_cb_char_has_current_move(void *c) { return C(c)->get_current_move() != NULL; }
int side_screens_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
size_t side_screens_cb_strcspn(const char *s, const char *set) { return strcspn(s, set); }
int side_screens_cb_sprintf_assess(char *out, const char *f, const char *name, int level, int hp, int max_hp, int damage,
                                   int protection, int magic)
{
    return sprintf(out, f, name, level, hp, max_hp, damage, protection, magic);
}
int side_screens_cb_sprintf_ss(char *out, const char *f, const char *a, const char *b) { return sprintf(out, f, a, b); }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void side_screens_cb_process_command(int arg_types) { process_command(arg_types); }
void side_screens_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
int side_screens_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
void side_screens_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
int side_screens_cb_script_object_find(const char *name) { return script_object_find(name); }
bool side_screens_cb_script_object_is_type5(int obj) { return script_object_is_type5(obj); }
bool side_screens_cb_script_npc_near_player(const char *name, float dist) { return script_npc_near_player(name, dist); }
int side_screens_cb_lobj_find_by_name(const char *name) { return lobj_find_by_name(name); }
#endif
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *side_screens_cb_lobj_at(int i) { return &lobjs[i]; }
#endif
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *side_screens_cb_door_from_lobj(void *l) { return door_from_lobj((lobj *)l); }
void side_screens_cb_two_stage_get(bool *open, bool *locked, void *l) { savegame_state.two_stage_get(open, locked, (lobj *)l); }
void side_screens_cb_two_stage_set(bool open, bool locked, void *l) { savegame_state.two_stage_set(open, locked, (lobj *)l); }
#endif
void side_screens_cb_lobj_set_open_pose(void *lp, void *dp)
{
    lobj *l = (lobj *)lp;
    door_info *door = (door_info *)dp;
    l->pos = door->open_pos;
    door->open_orient.to_matrix_b(&l->orient);
}
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void side_screens_cb_fx_disable_by_effect_name(const char *name) { fx_disable_by_effect_name(name); }
int side_screens_cb_level_script_find_index(int level, const char *name) { return level_script_find_index(level, name); }
int side_screens_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
void side_screens_cb_music_play(int index, bool loop) { music_play(index, loop); }
void side_screens_cb_music_stop(int fade_ms) { music_stop(fade_ms); }
#endif
void side_screens_cb_movie_play(const char *name) { movie_play(name); }
#ifndef RUST_SIDE_SCREENS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void side_screens_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
void side_screens_cb_credits_parse_table() { credits_parse_table(); }
#endif
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_SIDE_SCREENS_CHECK

void journal_load_bitmaps() { rs_side_screens_journal_load_bitmaps(); }
void journal_init() { rs_side_screens_journal_init(); }
void journal_update_list_scrollbar(int list) { rs_side_screens_journal_update_list_scrollbar(list); }
void journal_select_quest(quest_info *quest) { rs_side_screens_journal_select_quest((void *)quest); }
void journal_update_desc_scrollbar() { rs_side_screens_journal_update_desc_scrollbar(); }
void journal_leave() { rs_side_screens_journal_leave(); }
bool journal_mouse_in_panel(int x, int y) { return rs_side_screens_journal_mouse_in_panel(x, y); }
int journal_frame(int key) { return rs_side_screens_journal_frame(key); }
int journal_handle_click(int key) { return rs_side_screens_journal_handle_click(key); }
quest_info *journal_get_quest(int list, int n) { return (quest_info *)rs_side_screens_journal_get_quest(list, n); }
void journal_list_page_up(int list) { rs_side_screens_journal_list_page_up(list); }
void journal_list_page_down(int list) { rs_side_screens_journal_list_page_down(list); }
void journal_desc_page_up() { rs_side_screens_journal_desc_page_up(); }
void journal_desc_page_down() { rs_side_screens_journal_desc_page_down(); }
void journal_button_action(int button) { rs_side_screens_journal_button_action(button); }
void journal_goto_shop_or_status() { rs_side_screens_journal_goto_shop_or_status(); }
void journal_goto_inventory() { rs_side_screens_journal_goto_inventory(); }
void journal_list_scroll_up(int list) { rs_side_screens_journal_list_scroll_up(list); }
void journal_list_scroll_down(int list) { rs_side_screens_journal_list_scroll_down(list); }
void journal_desc_scroll_up() { rs_side_screens_journal_desc_scroll_up(); }
void journal_desc_scroll_down() { rs_side_screens_journal_desc_scroll_down(); }
void journal_update_buttons() { rs_side_screens_journal_update_buttons(); }
void journal_drag_scrollbar() { rs_side_screens_journal_drag_scrollbar(); }
void journal_draw() { rs_side_screens_journal_draw(); }
void journal_draw_quest_list() { rs_side_screens_journal_draw_quest_list(); }
void journal_draw_description() { rs_side_screens_journal_draw_description(); }
void journal_draw_list_scrollbar(int list) { rs_side_screens_journal_draw_list_scrollbar(list); }
void journal_draw_desc_scrollbar() { rs_side_screens_journal_draw_desc_scrollbar(); }
void assess_load_bitmaps() { rs_side_screens_assess_load_bitmaps(); }
void assess_init(Character *target) { rs_side_screens_assess_init((void *)target); }
void assess_format_info(Character *target) { rs_side_screens_assess_format_info((void *)target); }
void assess_update_scrollbar() { rs_side_screens_assess_update_scrollbar(); }
void assess_leave() { rs_side_screens_assess_leave(); }
int assess_frame(int key) { return rs_side_screens_assess_frame(key); }
int assess_handle_click(int key) { return rs_side_screens_assess_handle_click(key); }
void assess_page_up() { rs_side_screens_assess_page_up(); }
void assess_page_down() { rs_side_screens_assess_page_down(); }
void assess_button_action(int id) { rs_side_screens_assess_button_action(id); }
void assess_scroll_up() { rs_side_screens_assess_scroll_up(); }
void assess_scroll_down() { rs_side_screens_assess_scroll_down(); }
void assess_update_buttons() { rs_side_screens_assess_update_buttons(); }
void assess_drag_scrollbar() { rs_side_screens_assess_drag_scrollbar(); }
void assess_draw() { rs_side_screens_assess_draw(); }
void assess_draw_text() { rs_side_screens_assess_draw_text(); }
void assess_draw_scrollbar() { rs_side_screens_assess_draw_scrollbar(); }
bool assess_mouse_in_panel(int x, int y) { return rs_side_screens_assess_mouse_in_panel(x, y); }
void cmd_Ignore_tutorial() { rs_side_screens_cmd_Ignore_tutorial(); }
bool tutorial_cond_basic_controls() { return rs_side_screens_tutorial_cond_basic_controls(); }
bool tutorial_cond_combat_part1() { return rs_side_screens_tutorial_cond_combat_part1(); }
bool tutorial_cond_combat_part2() { return rs_side_screens_tutorial_cond_combat_part2(); }
bool tutorial_cond_sewer_flece() { return rs_side_screens_tutorial_cond_sewer_flece(); }
bool tutorial_cond_ring() { return rs_side_screens_tutorial_cond_ring(); }
void tutorial_reset() { rs_side_screens_tutorial_reset(); }
void tutorial_show(int entry) { rs_side_screens_tutorial_show(entry); }
void tutorial_close() { rs_side_screens_tutorial_close(); }
void tutorial_layout(int *x, int *y, int *w, int *h, int *offsets, int *lengths) { rs_side_screens_tutorial_layout(x, y, w, h, offsets, lengths); }
bool tutorial_ok_hit_test() { return rs_side_screens_tutorial_ok_hit_test(); }
bool tutorial_frame(int key) { return rs_side_screens_tutorial_frame(key); }
void tutorial_draw() { rs_side_screens_tutorial_draw(); }
bool tutorial_is_active() { return rs_side_screens_tutorial_is_active(); }
bool tutorial_mouse_in_panel(int x, int y) { return rs_side_screens_tutorial_mouse_in_panel(x, y); }
void credits_init() { rs_side_screens_credits_init(); }
void credits_exit() { rs_side_screens_credits_exit(); }
void credits_get_line_size(int *w, int *h, char *s) { rs_side_screens_credits_get_line_size(w, h, s); }
void credits_leave() { rs_side_screens_credits_leave(); }
bool credits_mouse_in_panel(int x, int y) { return rs_side_screens_credits_mouse_in_panel(x, y); }
int credits_frame(int key) { return rs_side_screens_credits_frame(key); }
void credits_finish() { rs_side_screens_credits_finish(); }
void credits_draw() { rs_side_screens_credits_draw(); }
int credits_draw_lines(int w, int y, char *s) { return rs_side_screens_credits_draw_lines(w, y, s); }

#else

static rg_snapshot snap;

// Each unit's .bss (the compared functions of a unit write only their own unit's).
static void snap_journal()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, journal_desc_line_count);
    RG_SNAP_VAR(&snap, journal_desc_scrollbar_x);
    RG_SNAP_VAR(&snap, journal_desc_scrollbar_y);
    RG_SNAP_VAR(&snap, journal_selected_quest);
    RG_SNAP_VAR(&snap, journal_drag_start_y);
    RG_SNAP_VAR(&snap, journal_mouse_mode);
    RG_SNAP_VAR(&snap, journal_drag_start_thumb);
    RG_SNAP_VAR(&snap, journal_hover_quest);
    RG_SNAP_VAR(&snap, journal_list_scrollbar_size);
    RG_SNAP_VAR(&snap, journal_pressed_button);
    RG_SNAP_VAR(&snap, journal_repeat_timer);
    RG_SNAP_VAR(&snap, journal_buttons);
    RG_SNAP_VAR(&snap, journal_scrollbar_bm);
    RG_SNAP_VAR(&snap, journal_desc_scrollbar_w);
    RG_SNAP_VAR(&snap, journal_desc_scrollbar_h);
    RG_SNAP_VAR(&snap, journal_list_scrollbar_visible);
    RG_SNAP_VAR(&snap, journal_desc_scrollbar_visible);
    RG_SNAP_VAR(&snap, journal_drag_scrollbar_index);
    RG_SNAP_VAR(&snap, journal_leave_flags);
    RG_SNAP_VAR(&snap, journal_list_scroll_pos);
    RG_SNAP_VAR(&snap, journal_scrollbar_bm_w);
    RG_SNAP_VAR(&snap, journal_scrollbar_bm_h);
    RG_SNAP_VAR(&snap, journal_thumb_pos);
    RG_SNAP_VAR(&snap, journal_list_count);
    RG_SNAP_VAR(&snap, journal_desc_first_line);
    rg_snap_save(&snap);
}
static void snap_assess()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, assess_scrollbar_w);
    RG_SNAP_VAR(&snap, assess_scrollbar_h);
    RG_SNAP_VAR(&snap, assess_scrollbar_x);
    RG_SNAP_VAR(&snap, assess_scrollbar_y);
    RG_SNAP_VAR(&snap, assess_paused_game);
    RG_SNAP_VAR(&snap, assess_pressed_button);
    RG_SNAP_VAR(&snap, assess_scrollbar_bm_w);
    RG_SNAP_VAR(&snap, assess_scrollbar_bm_h);
    RG_SNAP_VAR(&snap, assess_buttons);
    RG_SNAP_VAR(&snap, assess_scroll_pos);
    RG_SNAP_VAR(&snap, assess_repeat_timer);
    RG_SNAP_VAR(&snap, assess_drag_start_thumb);
    RG_SNAP_VAR(&snap, assess_scrollbar_visible);
    RG_SNAP_VAR(&snap, assess_scrollbar_bm);
    RG_SNAP_VAR(&snap, assess_line_count);
    RG_SNAP_VAR(&snap, assess_drag_start_y);
    RG_SNAP_VAR(&snap, assess_text);
    RG_SNAP_VAR(&snap, assess_mouse_mode);
    rg_snap_save(&snap);
}
static void snap_tutorial()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, tutorial_was_paused);
    RG_SNAP_VAR(&snap, tutorial_page);
    RG_SNAP_VAR(&snap, tutorial_drawn);
    RG_SNAP_VAR(&snap, Ignore_tutorial);
    RG_SNAP_VAR(&snap, tutorial_current);
    RG_SNAP_VAR(&snap, tutorial_entries);
    rg_snap_save(&snap);
}
static void snap_credits()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, credits_lines);
    RG_SNAP_VAR(&snap, credits_left_align);
    RG_SNAP_VAR(&snap, credits_saved_mempool_offset);
    RG_SNAP_VAR(&snap, credits_line_count);
    RG_SNAP_VAR(&snap, credits_timer);
    RG_SNAP_VAR(&snap, credits_bkgrnd_bm);
    RG_SNAP_VAR(&snap, credits_scroll_y);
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
#define COMPARE_VOID(snapf, id, rs_call, cpp_call)                                                                     \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snapf();                                                                                                       \
        rs_call;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_RET(T, snapf, id, rs_call, cpp_call)                                                                   \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snapf();                                                                                                       \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)
#define COMPARE_PTR(T, snapf, id, rs_call, cpp_call)                                                                   \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snapf();                                                                                                       \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_p(&k, "result", r, v);                                                                                   \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)

// ---- The "cannot act" predictions (pure queries only) ----------------------------------------------------------------

// The Press record after the pressed HiLite would act: lit (flag 2 or under the cursor: a superset of the function's own
// test, which runs after the frame function cleared flag 2) and the release with the timer invalid, or held with the
// timer valid and elapsed.
static bool update_would_act(ui_button_state *buttons, int pressed, int n, RealtimeTimer *timer)
{
    if (pressed < 0 || pressed >= n)
        return false;
    ui_button_state *b = &buttons[pressed + 1];
    bool lit = (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
    if (!lit)
        return false;
    if (!mouse_is_down(0))
        return !timer->valid();
    return timer->valid() && timer->elapsed();
}
static bool journal_click_would_act(int key)
{
    switch (key) {
    case KEY_ESC: case KEY_Q: case KEY_B: case KEY_I: case KEY_R:
        return true;
    }
    return mouse_was_pressed(0);
}
static bool journal_update_would_act()
{
    return update_would_act(journal_buttons, journal_pressed_button, 19, &journal_repeat_timer);
}
static bool journal_frame_would_act(int key)
{
    switch (journal_mouse_mode) {
    case 0: return journal_click_would_act(key);
    case 1: return journal_update_would_act();
    }
    return false;
}
static bool assess_click_would_act(int key) { return key == KEY_ESC || mouse_was_pressed(0); }
static bool assess_update_would_act()
{
    return update_would_act(assess_buttons, assess_pressed_button, 7, &assess_repeat_timer);
}
static bool assess_frame_would_act(int key)
{
    switch (assess_mouse_mode) {
    case 0: return assess_click_would_act(key);
    case 1: return assess_update_would_act();
    }
    return false;
}
// A tutorial condition would act (set its flag, open the door, show the hint): its flag tests pass. The later tests
// (the scout, the party, the time) are left to the function: the prediction says "may act" there.
static bool flag(const char *name) { return savegame_state.get_flag(cur_level_index, name) != 0; }
static bool cond_would_act(bool (*cond)())
{
    if (cond == tutorial_cond_basic_controls)
        return !flag("masad_basic_controls_tutorial") && flag("masad_intro") && !(level_session_time < 0.5f);
    if (cond == tutorial_cond_combat_part1)
        return !flag("masad_basic_combat_tutorial_part1") && flag("masad_basic_controls_tutorial");
    if (cond == tutorial_cond_combat_part2)
        return !flag("masad_basic_combat_tutorial_part2") && flag("masad_basic_combat_tutorial_part1");
    if (cond == tutorial_cond_sewer_flece)
        return !flag("sewer_flece_tutorial");
    if (cond == tutorial_cond_ring)
        return !flag("lpalaceint_ring_tutorial_part1") && flag("got_ring_of_darkness");
    return true;
}
static bool tutorial_frame_would_act(int key)
{
    if (!level_entered_by_load || Ignore_tutorial)
        return false;
    int screen = interface_get_screen();
    for (int i = 0; i < 5; i++) {
        tutorial_entry_glue *t = &tutorial_entries[i];
        if (t->screen == screen && t->level == cur_level_index
            && t->script == level_script_find_index(cur_level_index, level_script_name) && cond_would_act(t->cond))
            return true;
    }
    return tutorial_current && tutorial_current->pages && (key == KEY_SPACE || key == KEY_ESC || mouse_was_pressed(0));
}
static bool credits_frame_would_act(int key)
{
    if (credits_timer.valid())
        return credits_timer.elapsed();
    return key == KEY_ESC;
}

// ---- Trace-only and the plain compared functions ----------------------------------------------------------------------

void journal_load_bitmaps() { TRACE_ONLY(RS_SS_JOURNAL_LOAD_BITMAPS, cpp_journal_load_bitmaps()); }
void journal_init() { TRACE_ONLY(RS_SS_JOURNAL_INIT, cpp_journal_init()); }
void journal_update_list_scrollbar(int list)
{
    RG_NESTED(&M, RS_SS_JOURNAL_UPDATE_LIST_SCROLLBAR, cpp_journal_update_list_scrollbar(list));
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_UPDATE_LIST_SCROLLBAR, rs_side_screens_journal_update_list_scrollbar(list), cpp_journal_update_list_scrollbar(list));
}
void journal_select_quest(quest_info *quest)
{
    RG_NESTED(&M, RS_SS_JOURNAL_SELECT_QUEST, cpp_journal_select_quest(quest));
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_SELECT_QUEST, rs_side_screens_journal_select_quest((void *)quest), cpp_journal_select_quest(quest));
}
void journal_update_desc_scrollbar()
{
    RG_NESTED(&M, RS_SS_JOURNAL_UPDATE_DESC_SCROLLBAR, cpp_journal_update_desc_scrollbar());
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_UPDATE_DESC_SCROLLBAR, rs_side_screens_journal_update_desc_scrollbar(), cpp_journal_update_desc_scrollbar());
}
void journal_leave() { TRACE_ONLY(RS_SS_JOURNAL_LEAVE, cpp_journal_leave()); }
bool journal_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_SS_JOURNAL_MOUSE_IN_PANEL, cpp_journal_mouse_in_panel(x, y));
    COMPARE_RET(bool, snap_journal, RS_SS_JOURNAL_MOUSE_IN_PANEL, rs_side_screens_journal_mouse_in_panel(x, y), cpp_journal_mouse_in_panel(x, y));
}
quest_info *journal_get_quest(int list, int n)
{
    RG_NESTED(&M, RS_SS_JOURNAL_GET_QUEST, cpp_journal_get_quest(list, n));
    COMPARE_PTR(quest_info *, snap_journal, RS_SS_JOURNAL_GET_QUEST, (quest_info *)rs_side_screens_journal_get_quest(list, n), cpp_journal_get_quest(list, n));
}
void journal_list_page_up(int list)
{
    RG_NESTED(&M, RS_SS_JOURNAL_LIST_PAGE_UP, cpp_journal_list_page_up(list));
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_LIST_PAGE_UP, rs_side_screens_journal_list_page_up(list), cpp_journal_list_page_up(list));
}
void journal_list_page_down(int list)
{
    RG_NESTED(&M, RS_SS_JOURNAL_LIST_PAGE_DOWN, cpp_journal_list_page_down(list));
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_LIST_PAGE_DOWN, rs_side_screens_journal_list_page_down(list), cpp_journal_list_page_down(list));
}
void journal_desc_page_up()
{
    RG_NESTED(&M, RS_SS_JOURNAL_DESC_PAGE_UP, cpp_journal_desc_page_up());
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_DESC_PAGE_UP, rs_side_screens_journal_desc_page_up(), cpp_journal_desc_page_up());
}
void journal_desc_page_down()
{
    RG_NESTED(&M, RS_SS_JOURNAL_DESC_PAGE_DOWN, cpp_journal_desc_page_down());
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_DESC_PAGE_DOWN, rs_side_screens_journal_desc_page_down(), cpp_journal_desc_page_down());
}
void journal_button_action(int button) { TRACE_ONLY(RS_SS_JOURNAL_BUTTON_ACTION, cpp_journal_button_action(button)); }
void journal_goto_shop_or_status() { TRACE_ONLY(RS_SS_JOURNAL_GOTO_SHOP_OR_STATUS, cpp_journal_goto_shop_or_status()); }
void journal_goto_inventory() { TRACE_ONLY(RS_SS_JOURNAL_GOTO_INVENTORY, cpp_journal_goto_inventory()); }
void journal_list_scroll_up(int list)
{
    RG_NESTED(&M, RS_SS_JOURNAL_LIST_SCROLL_UP, cpp_journal_list_scroll_up(list));
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_LIST_SCROLL_UP, rs_side_screens_journal_list_scroll_up(list), cpp_journal_list_scroll_up(list));
}
void journal_list_scroll_down(int list)
{
    RG_NESTED(&M, RS_SS_JOURNAL_LIST_SCROLL_DOWN, cpp_journal_list_scroll_down(list));
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_LIST_SCROLL_DOWN, rs_side_screens_journal_list_scroll_down(list), cpp_journal_list_scroll_down(list));
}
void journal_desc_scroll_up()
{
    RG_NESTED(&M, RS_SS_JOURNAL_DESC_SCROLL_UP, cpp_journal_desc_scroll_up());
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_DESC_SCROLL_UP, rs_side_screens_journal_desc_scroll_up(), cpp_journal_desc_scroll_up());
}
void journal_desc_scroll_down()
{
    RG_NESTED(&M, RS_SS_JOURNAL_DESC_SCROLL_DOWN, cpp_journal_desc_scroll_down());
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_DESC_SCROLL_DOWN, rs_side_screens_journal_desc_scroll_down(), cpp_journal_desc_scroll_down());
}
void journal_drag_scrollbar()
{
    RG_NESTED(&M, RS_SS_JOURNAL_DRAG_SCROLLBAR, cpp_journal_drag_scrollbar());
    COMPARE_VOID(snap_journal, RS_SS_JOURNAL_DRAG_SCROLLBAR, rs_side_screens_journal_drag_scrollbar(), cpp_journal_drag_scrollbar());
}
void journal_draw() { TRACE_ONLY(RS_SS_JOURNAL_DRAW, cpp_journal_draw()); }
void journal_draw_quest_list() { TRACE_ONLY(RS_SS_JOURNAL_DRAW_QUEST_LIST, cpp_journal_draw_quest_list()); }
void journal_draw_description() { TRACE_ONLY(RS_SS_JOURNAL_DRAW_DESCRIPTION, cpp_journal_draw_description()); }
void journal_draw_list_scrollbar(int list) { TRACE_ONLY(RS_SS_JOURNAL_DRAW_LIST_SCROLLBAR, cpp_journal_draw_list_scrollbar(list)); }
void journal_draw_desc_scrollbar() { TRACE_ONLY(RS_SS_JOURNAL_DRAW_DESC_SCROLLBAR, cpp_journal_draw_desc_scrollbar()); }
void assess_load_bitmaps() { TRACE_ONLY(RS_SS_ASSESS_LOAD_BITMAPS, cpp_assess_load_bitmaps()); }
void assess_init(Character *target) { TRACE_ONLY(RS_SS_ASSESS_INIT, cpp_assess_init(target)); }
void assess_format_info(Character *target)
{
    RG_NESTED(&M, RS_SS_ASSESS_FORMAT_INFO, cpp_assess_format_info(target));
    COMPARE_VOID(snap_assess, RS_SS_ASSESS_FORMAT_INFO, rs_side_screens_assess_format_info((void *)target), cpp_assess_format_info(target));
}
void assess_update_scrollbar()
{
    RG_NESTED(&M, RS_SS_ASSESS_UPDATE_SCROLLBAR, cpp_assess_update_scrollbar());
    COMPARE_VOID(snap_assess, RS_SS_ASSESS_UPDATE_SCROLLBAR, rs_side_screens_assess_update_scrollbar(), cpp_assess_update_scrollbar());
}
void assess_leave() { TRACE_ONLY(RS_SS_ASSESS_LEAVE, cpp_assess_leave()); }
void assess_page_up()
{
    RG_NESTED(&M, RS_SS_ASSESS_PAGE_UP, cpp_assess_page_up());
    COMPARE_VOID(snap_assess, RS_SS_ASSESS_PAGE_UP, rs_side_screens_assess_page_up(), cpp_assess_page_up());
}
void assess_page_down()
{
    RG_NESTED(&M, RS_SS_ASSESS_PAGE_DOWN, cpp_assess_page_down());
    COMPARE_VOID(snap_assess, RS_SS_ASSESS_PAGE_DOWN, rs_side_screens_assess_page_down(), cpp_assess_page_down());
}
void assess_button_action(int id) { TRACE_ONLY(RS_SS_ASSESS_BUTTON_ACTION, cpp_assess_button_action(id)); }
void assess_scroll_up()
{
    RG_NESTED(&M, RS_SS_ASSESS_SCROLL_UP, cpp_assess_scroll_up());
    COMPARE_VOID(snap_assess, RS_SS_ASSESS_SCROLL_UP, rs_side_screens_assess_scroll_up(), cpp_assess_scroll_up());
}
void assess_scroll_down()
{
    RG_NESTED(&M, RS_SS_ASSESS_SCROLL_DOWN, cpp_assess_scroll_down());
    COMPARE_VOID(snap_assess, RS_SS_ASSESS_SCROLL_DOWN, rs_side_screens_assess_scroll_down(), cpp_assess_scroll_down());
}
void assess_drag_scrollbar()
{
    RG_NESTED(&M, RS_SS_ASSESS_DRAG_SCROLLBAR, cpp_assess_drag_scrollbar());
    COMPARE_VOID(snap_assess, RS_SS_ASSESS_DRAG_SCROLLBAR, rs_side_screens_assess_drag_scrollbar(), cpp_assess_drag_scrollbar());
}
void assess_draw() { TRACE_ONLY(RS_SS_ASSESS_DRAW, cpp_assess_draw()); }
void assess_draw_text() { TRACE_ONLY(RS_SS_ASSESS_DRAW_TEXT, cpp_assess_draw_text()); }
void assess_draw_scrollbar() { TRACE_ONLY(RS_SS_ASSESS_DRAW_SCROLLBAR, cpp_assess_draw_scrollbar()); }
bool assess_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_SS_ASSESS_MOUSE_IN_PANEL, cpp_assess_mouse_in_panel(x, y));
    COMPARE_RET(bool, snap_assess, RS_SS_ASSESS_MOUSE_IN_PANEL, rs_side_screens_assess_mouse_in_panel(x, y), cpp_assess_mouse_in_panel(x, y));
}
void cmd_Ignore_tutorial() { TRACE_ONLY(RS_SS_CMD_IGNORE_TUTORIAL, cpp_cmd_Ignore_tutorial()); }
void tutorial_reset()
{
    RG_NESTED(&M, RS_SS_TUTORIAL_RESET, cpp_tutorial_reset());
    COMPARE_VOID(snap_tutorial, RS_SS_TUTORIAL_RESET, rs_side_screens_tutorial_reset(), cpp_tutorial_reset());
}
void tutorial_show(int entry) { TRACE_ONLY(RS_SS_TUTORIAL_SHOW, cpp_tutorial_show(entry)); }
void tutorial_close() { TRACE_ONLY(RS_SS_TUTORIAL_CLOSE, cpp_tutorial_close()); }
bool tutorial_ok_hit_test()
{
    RG_NESTED(&M, RS_SS_TUTORIAL_OK_HIT_TEST, cpp_tutorial_ok_hit_test());
    COMPARE_RET(bool, snap_tutorial, RS_SS_TUTORIAL_OK_HIT_TEST, rs_side_screens_tutorial_ok_hit_test(), cpp_tutorial_ok_hit_test());
}
void tutorial_draw() { TRACE_ONLY(RS_SS_TUTORIAL_DRAW, cpp_tutorial_draw()); }
bool tutorial_is_active()
{
    RG_NESTED(&M, RS_SS_TUTORIAL_IS_ACTIVE, cpp_tutorial_is_active());
    COMPARE_RET(bool, snap_tutorial, RS_SS_TUTORIAL_IS_ACTIVE, rs_side_screens_tutorial_is_active(), cpp_tutorial_is_active());
}
bool tutorial_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_SS_TUTORIAL_MOUSE_IN_PANEL, cpp_tutorial_mouse_in_panel(x, y));
    COMPARE_RET(bool, snap_tutorial, RS_SS_TUTORIAL_MOUSE_IN_PANEL, rs_side_screens_tutorial_mouse_in_panel(x, y), cpp_tutorial_mouse_in_panel(x, y));
}
void credits_init() { TRACE_ONLY(RS_SS_CREDITS_INIT, cpp_credits_init()); }
void credits_exit() { TRACE_ONLY(RS_SS_CREDITS_EXIT, cpp_credits_exit()); }
void credits_leave() { TRACE_ONLY(RS_SS_CREDITS_LEAVE, cpp_credits_leave()); }
bool credits_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_SS_CREDITS_MOUSE_IN_PANEL, cpp_credits_mouse_in_panel(x, y));
    COMPARE_RET(bool, snap_credits, RS_SS_CREDITS_MOUSE_IN_PANEL, rs_side_screens_credits_mouse_in_panel(x, y), cpp_credits_mouse_in_panel(x, y));
}
void credits_finish() { TRACE_ONLY(RS_SS_CREDITS_FINISH, cpp_credits_finish()); }
void credits_draw() { TRACE_ONLY(RS_SS_CREDITS_DRAW, cpp_credits_draw()); }
int credits_draw_lines(int w, int y, char *s) { TRACE_ONLY(RS_SS_CREDITS_DRAW_LINES, cpp_credits_draw_lines(w, y, s)); }

// ---- Compared when the call cannot act -----------------------------------------------------------------------------

#define COMPARED_UNLESS(T, snapf, ID, would_act, rs_call, cpp_call)                                                    \
    RG_NESTED(&M, ID, cpp_call);                                                                                       \
    if (would_act)                                                                                                     \
        TRACE_ONLY(ID, cpp_call);                                                                                      \
    COMPARE_RET(T, snapf, ID, rs_call, cpp_call)
#define COMPARED_UNLESS_VOID(snapf, ID, would_act, rs_call, cpp_call)                                                  \
    RG_NESTED(&M, ID, cpp_call);                                                                                       \
    if (would_act)                                                                                                     \
        TRACE_ONLY(ID, cpp_call);                                                                                      \
    COMPARE_VOID(snapf, ID, rs_call, cpp_call)

int journal_frame(int key)
{
    COMPARED_UNLESS(int, snap_journal, RS_SS_JOURNAL_FRAME, journal_frame_would_act(key), rs_side_screens_journal_frame(key),
                    cpp_journal_frame(key));
}
int journal_handle_click(int key)
{
    COMPARED_UNLESS(int, snap_journal, RS_SS_JOURNAL_HANDLE_CLICK, journal_click_would_act(key),
                    rs_side_screens_journal_handle_click(key), cpp_journal_handle_click(key));
}
void journal_update_buttons()
{
    COMPARED_UNLESS_VOID(snap_journal, RS_SS_JOURNAL_UPDATE_BUTTONS, journal_update_would_act(),
                         rs_side_screens_journal_update_buttons(), cpp_journal_update_buttons());
}
int assess_frame(int key)
{
    COMPARED_UNLESS(int, snap_assess, RS_SS_ASSESS_FRAME, assess_frame_would_act(key), rs_side_screens_assess_frame(key),
                    cpp_assess_frame(key));
}
int assess_handle_click(int key)
{
    COMPARED_UNLESS(int, snap_assess, RS_SS_ASSESS_HANDLE_CLICK, assess_click_would_act(key),
                    rs_side_screens_assess_handle_click(key), cpp_assess_handle_click(key));
}
void assess_update_buttons()
{
    COMPARED_UNLESS_VOID(snap_assess, RS_SS_ASSESS_UPDATE_BUTTONS, assess_update_would_act(),
                         rs_side_screens_assess_update_buttons(), cpp_assess_update_buttons());
}
#define COND(name, ID)                                                                                                 \
    bool name()                                                                                                        \
    {                                                                                                                  \
        COMPARED_UNLESS(bool, snap_tutorial, ID, cond_would_act(name), rs_side_screens_##name(), cpp_##name());        \
    }
COND(tutorial_cond_basic_controls, RS_SS_TUTORIAL_COND_BASIC_CONTROLS)
COND(tutorial_cond_combat_part1, RS_SS_TUTORIAL_COND_COMBAT_PART1)
COND(tutorial_cond_combat_part2, RS_SS_TUTORIAL_COND_COMBAT_PART2)
COND(tutorial_cond_sewer_flece, RS_SS_TUTORIAL_COND_SEWER_FLECE)
COND(tutorial_cond_ring, RS_SS_TUTORIAL_COND_RING)
bool tutorial_frame(int key)
{
    COMPARED_UNLESS(bool, snap_tutorial, RS_SS_TUTORIAL_FRAME, tutorial_frame_would_act(key), rs_side_screens_tutorial_frame(key),
                    cpp_tutorial_frame(key));
}
int credits_frame(int key)
{
    COMPARED_UNLESS(int, snap_credits, RS_SS_CREDITS_FRAME, credits_frame_would_act(key), rs_side_screens_credits_frame(key),
                    cpp_credits_frame(key));
}

// ---- Compared with out-arguments -----------------------------------------------------------------------------------

void tutorial_layout(int *x, int *y, int *w, int *h, int *offsets, int *lengths)
{
    RG_NESTED(&M, RS_SS_TUTORIAL_LAYOUT, cpp_tutorial_layout(x, y, w, h, offsets, lengths));
    rg_check k;
    rg_begin(&k, &M, RS_SS_TUTORIAL_LAYOUT);
    snap_tutorial();
    int rx, ry, rw, rh, ro[16], rl[16];
    memcpy(ro, offsets, sizeof ro);   // the split writes at most 16 entries; the rest equal on both sides
    memcpy(rl, lengths, sizeof rl);
    rs_side_screens_tutorial_layout(&rx, &ry, &rw, &rh, ro, rl);
    rg_snap_mid(&snap);
    M.cpp[RS_SS_TUTORIAL_LAYOUT]++;
    cpp_tutorial_layout(x, y, w, h, offsets, lengths);
    rg_ck_i(&k, "x", rx, *x);
    rg_ck_i(&k, "y", ry, *y);
    rg_ck_i(&k, "w", rw, *w);
    rg_ck_i(&k, "h", rh, *h);
    rg_ck_i(&k, "offsets", memcmp(ro, offsets, sizeof ro) != 0, 0);
    rg_ck_i(&k, "lengths", memcmp(rl, lengths, sizeof rl) != 0, 0);
    finish(&k);
}
void credits_get_line_size(int *w, int *h, char *s)
{
    RG_NESTED(&M, RS_SS_CREDITS_GET_LINE_SIZE, cpp_credits_get_line_size(w, h, s));
    rg_check k;
    rg_begin(&k, &M, RS_SS_CREDITS_GET_LINE_SIZE);
    snap_credits();
    int rw = *w, rh = *h;
    rs_side_screens_credits_get_line_size(&rw, &rh, s);
    rg_snap_mid(&snap);
    M.cpp[RS_SS_CREDITS_GET_LINE_SIZE]++;
    cpp_credits_get_line_size(w, h, s);
    rg_ck_i(&k, "w", rw, *w);
    rg_ck_i(&k, "h", rh, *h);
    finish(&k);
}

#endif // RUST_SIDE_SCREENS_CHECK

#endif // RUST_SIDE_SCREENS_RETIRED
#endif // RUST_SIDE_SCREENS
