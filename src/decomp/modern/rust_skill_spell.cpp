// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module skill_spell (the skill and
// spell screens: game/new_skill.cpp, screen 6; game/new_spell.cpp, screen 5) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_SKILL_SPELL. Not original code. Notes: src/rust/notes/skill_spell.md.
//
// The public names of the units' 78 functions are defined here (the units' own bodies are cpp_<name> under
// RUST_SKILL_SPELL, include/engine/rust/skill_spell_rust.h). --rust: each forwards to the Rust export
// rs_skill_spell_<name>. Check build (--rust-check), the outermost call only (the depth guard):
// - compared (snapshot of the two units' .bss and of the tooltip state of the interface unit, which the tooltip
//   functions write; Rust first, the snapshot written back, the C++, the results and the bytes compared; the game keeps
//   the C++'s):
//     the pure queries: skills_count_in_group, skill_is_usable, skill_is_available, spell_is_usable,
//     character_can_cast_now, spells_count_in_group, the row hit tests, the panel width and mouse tests;
//     the state functions (the units' .bss only): the species tab, count page, set page, select first page, init and
//     refresh of both screens, update_member_buttons, the page functions, release_drag, the two popup menu builders,
//     the tooltips, spells_leave; skills_leave unless a popup is open (mode 4 / 5: it clears the choice popup);
//     and these when the call cannot act on the world: skills_handle_click / spells_handle_click with a key that does
//     not change the screen; skills_update_buttons / spells_update_buttons when no release of a lit button is
//     predicted; skills_frame / spells_frame when nothing above acts (input locked, mode 0 with a quiet key, mode 1
//     without a release, mode 3).
//   The predictions use only the pure queries the functions call themselves (point_in_rect, mouse_is_down; read in
//   the source, 2026-12-17: mouse_was_pressed, mouse_is_down, interface_input_ready, GameTimer / RealtimeTimer::elapsed,
//   savegame::get_flag, Character::get_skill / find_move / has_status / spell_on_cooldown, party_count_active write
//   nothing).
// - trace-only (they load bitmaps, open screens or popups, play sounds, act on characters or draw): the two
//   load_bitmaps, button_action, goto_spells / goto_skills, ui_party_prev / next, handle_mouse, the two popup frames,
//   the draws, character_use_skill, character_cast_spell, character_use_skill_on, character_cast_at_point, and every
//   call of the conditional ones above that is predicted to act.
// No function of the units draws a random number. Differences go to experimental.log ("rust skill_spell: <name>
// differs ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// Planted faults for the acceptance runs (never in a normal build): --define SKILL_SPELL_PLANT_STATE (skills_set_page
// lists passive skills as active rows: a state fault) and --define SKILL_SPELL_PLANT_DRAW (skills_draw_list draws the
// rows 2 pixels to the right: a draw fault). The Rust reads the two constants below.
#ifdef RUST_SKILL_SPELL
#ifndef RUST_SKILL_SPELL_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/skill_spell.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/localize/localize.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_hud.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_spell.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/rendering/levelrender.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "engine/rust/skill_spell_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#ifdef FIXED_BUILD
// The widescreen wrappers the units' gr_string, gr_get_clip, gr::set_clip, gr_screen_width / height become
// (experimental/ui_shift.h, included last by both units).
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode);
void ui_gr_get_clip(int *x, int *y, int *w, int *h);
int ui_gr_screen_width();
int ui_gr_screen_height();
namespace gr {
void ui_set_clip(int x, int y, int w, int h);
}
#endif

// The units' .bss (no header declares them).
extern int  skills_popup_count;
extern int  skills_popup_flags[16];
extern int  skills_list_count;
extern ui_button_state skills_buttons[49];
extern int  skills_page;
extern bool skills_popup_pending;
extern char *skills_popup_skills[16];
extern int  skills_group_count;
extern int  skills_groups[7];
extern int  skills_mouse_mode;
extern int  skills_pressed_button;
extern int  skills_hover_row;
extern int  skills_list[7];
extern bool skills_popup_enabled[16];
extern ui_button_state spells_buttons[49];
extern int  spells_list_count;
extern int  spells_mouse_mode;
extern int  spells_page;
extern bool spells_popup_pending;
extern int  spells_list[7];
extern int  spells_pressed_button;
extern int  spells_hover_row;
// The tooltip state of the interface unit (game/unnamed_interface_0x411270.cpp; ui_tooltip_set writes it).
extern int  ui_tooltip_rect_w, ui_tooltip_rect_h, ui_tooltip_rect_x, ui_tooltip_rect_y;
extern int  ui_tooltip_x, ui_tooltip_y;
extern char ui_tooltip_text[64];
extern int  ui_tooltip_text_w, ui_tooltip_text_h;
extern bool ui_tooltip_visible;

extern "C" {
// The planted faults (the Rust reads them; 0 in every normal build).
extern const int skill_spell_plant_state;
extern const int skill_spell_plant_draw;
#ifdef SKILL_SPELL_PLANT_STATE
const int skill_spell_plant_state = 1;
#else
const int skill_spell_plant_state = 0;
#endif
#ifdef SKILL_SPELL_PLANT_DRAW
const int skill_spell_plant_draw = 1;
#else
const int skill_spell_plant_draw = 0;
#endif
}

static const char *const fn_names[RS_SKILL_SPELL_COUNT] = {
    "skills_load_bitmaps", "skills_init", "skills_count_in_group", "skills_update_species_tab", "skills_count_page",
    "skills_set_page", "skills_select_first_page", "skills_leave", "skills_frame", "skills_update_member_buttons",
    "skills_handle_click", "skills_row_hit_icon", "skills_row_hit_text", "skills_category_tooltip", "skills_show_tooltip",
    "skills_update_buttons", "skills_button_action", "skills_goto_spells", "skills_page0", "skills_page1", "skills_page2",
    "skills_page3", "skills_page4", "skills_page5", "skills_handle_mouse", "skills_build_summon_menu",
    "skills_build_aimed_attack_menu", "skills_row_hit", "skills_release_drag", "skills_summon_popup_frame",
    "skills_aimed_attack_popup_frame", "skills_draw", "skills_draw_list", "skills_refresh_for_character",
    "skills_get_panel_width", "skills_mouse_in_panel", "skill_is_usable", "skill_is_available", "character_use_skill",
    "spells_load_bitmaps", "spells_init", "spells_leave", "spells_update_species_tab", "spells_count_page",
    "spells_set_page", "spells_select_first_page", "spells_frame", "spells_update_member_buttons", "spells_handle_click",
    "spells_row_hit_icon", "spells_row_hit_text", "spells_category_tooltip", "spells_show_tooltip",
    "spells_update_buttons", "spells_button_action", "spells_goto_skills", "ui_party_prev", "ui_party_next",
    "spells_page0", "spells_page1", "spells_page2", "spells_page3", "spells_page4", "spells_page5", "spells_handle_mouse",
    "spells_row_hit", "spells_release_drag", "spells_draw", "spells_draw_list", "spells_refresh_for_character",
    "spells_get_panel_width", "spells_mouse_in_panel", "character_can_cast_now", "spell_is_usable",
    "spells_count_in_group", "character_cast_spell", "character_use_skill_on", "character_cast_at_point",
};
// 1 = compared (some calls only: leave, handle_click, update_buttons, frame; above).
static const unsigned char fn_checked[RS_SKILL_SPELL_COUNT] = {
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0,
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0,
};
RG_COUNTERS(RS_SKILL_SPELL_COUNT);
RG_MODULE(M, "skill_spell", RS_SKILL_SPELL_COUNT, fn_names, rs_skill_spell_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_SKILL_SPELL_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

// Level texts of 8+ characters in skills_draw_list (the C++'s 8-byte buffer overflows by its NUL; the Rust's does not).
extern "C" unsigned long long rs_skill_spell_level_text_overflows;
static void report(const char *when)
{
    rg_report(&M, &fmt, check, when, NULL);
    if (rs_skill_spell_level_text_overflows)
        exp_log("rust skill_spell: %llu level texts of 8+ characters (the C++ buffer would overflow) (%s)",
                rs_skill_spell_level_text_overflows, when);
}
static void report_at_exit() { report("at exit"); }

void rust_skill_spell_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust skill_spell: %s%s%s", check ? "check mode (--rust-check)" : "--rust",
                skill_spell_plant_state ? " PLANTED STATE FAULT" : "", skill_spell_plant_draw ? " PLANTED DRAW FAULT" : "");
    if (r == 2)
        report("5 s");
}
void rust_skill_spell_level_loaded() {}

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_skill_spell: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}
static Character *C(void *c) { return (Character *)c; }

extern "C" {
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float skill_spell_cb_ui_get_scale() { return ui_get_scale(); }
bool skill_spell_cb_progress_update(int flags) { return progress_update(flags); }
int skill_spell_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void skill_spell_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
bool skill_spell_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool skill_spell_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool skill_spell_cb_mouse_is_down(int button) { return mouse_is_down(button); }
bool skill_spell_cb_interface_input_ready() { return interface_input_ready(); }
void skill_spell_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
void skill_spell_cb_interface_close_screen() { interface_close_screen(); }
int skill_spell_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
void skill_spell_cb_ui_tooltip_set(int x, int y, int w, int h, const char *text) { ui_tooltip_set(x, y, w, h, text); }
int skill_spell_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void skill_spell_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
void skill_spell_cb_gr_string(int x, int y, const char *s, int font, unsigned mode)
{
#ifdef FIXED_BUILD
    ui_gr_string(x, y, s, font, mode_of(mode));
#else
    gr_string(x, y, s, font, mode_of(mode));
#endif
}
void skill_spell_cb_gr_get_clip(int *x, int *y, int *w, int *h)
{
#ifdef FIXED_BUILD
    ui_gr_get_clip(x, y, w, h);
#else
    gr_get_clip(x, y, w, h);
#endif
}
void skill_spell_cb_gr_set_clip(int x, int y, int w, int h)
{
#ifdef FIXED_BUILD
    gr::ui_set_clip(x, y, w, h);
#else
    gr::set_clip(x, y, w, h);
#endif
}
int skill_spell_cb_gr_screen_width()
{
#ifdef FIXED_BUILD
    return ui_gr_screen_width();
#else
    return gr_screen_width();
#endif
}
int skill_spell_cb_gr_screen_height()
{
#ifdef FIXED_BUILD
    return ui_gr_screen_height();
#else
    return gr_screen_height();
#endif
}
void skill_spell_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void skill_spell_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
void skill_spell_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
char *skill_spell_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
#endif
int skill_spell_cb_sprintf_d(char *out, int v) { return sprintf(out, "%d", v); }
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_clear_choice_popup() { ClearFrameFlag5bd77c(); }
#endif
// The arrays passed cast to int, as the units do (the exe is not large-address aware: link-build.mjs, image base
// 0x400000; D103).
void skill_spell_cb_ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int *values, bool *enabled)
{
    ui_choice_popup_show(title, x, y, num, items, a, (int)(intptr_t)values, (int)(intptr_t)enabled);
}
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int skill_spell_cb_ui_choice_popup_frame(int key) { return ui_choice_popup_frame(key); }
void skill_spell_cb_ui_choice_popup_draw() { ui_choice_popup_draw(); }
int skill_spell_cb_party_count_active() { return party_count_active(); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_party_cycle(int dir) { party_cycle(dir); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id) { hud_drag_icon_begin(x, y, w, h, kind, id); }
int skill_spell_cb_skill_find_by_display_name(const char *name) { return skill_find_by_display_name(name); }
bool skill_spell_cb_skill_is_summon(int skill) { return skill_is_summon(skill); }
bool skill_spell_cb_skill_has_flag8(int skill) { return skill_has_flag8(skill); }
bool skill_spell_cb_character_can_use_summon(int skill, void *c) { return character_can_use_summon(skill, C(c)); }
int skill_spell_cb_spell_get_group(int spell) { return spell_get_group(spell); }
int skill_spell_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
void *skill_spell_cb_player_from_handle(int handle) { return player_from_handle(handle); }
#endif
bool skill_spell_cb_cooldown_elapsed(void *p, int skill) { return ((Player *)p)->skill_cooldown[skill].elapsed(); }
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_player_start_skill_cooldown(void *c, int skill) { player_start_skill_cooldown(C(c), skill); }
void skill_spell_cb_ui_clear_pick_overrides() { ui_clear_pick_overrides(); }
void skill_spell_cb_world_pick_set_skill_filter(int skill) { world_pick_set_skill_filter(skill); }
void skill_spell_cb_world_pick_clear_filter() { world_pick_clear_filter(); }
void *skill_spell_cb_door_from_lobj(void *l) { return door_from_lobj((lobj *)l); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float skill_spell_cb_door_lock(void *door) { return ((door_info *)door)->lock; }
const char *skill_spell_cb_lobj_name(void *l) { return ((lobj *)l)->name; }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_two_stage_get(bool *open, bool *locked, void *l) { savegame_state.two_stage_get(open, locked, (lobj *)l); }
void skill_spell_cb_two_stage_set(bool open, bool locked, void *l) { savegame_state.two_stage_set(open, locked, (lobj *)l); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_level_script_use(const char *name) { level_script_use(name); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_feedback_play(int species, int event, const float *pos) { feedback_play(species, event, (const vector3 *)pos); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float skill_spell_cb_container_lock(void *box) { return ((container *)box)->lock; }
#endif
void skill_spell_cb_container_clear_lock(void *box) { ((container *)box)->lock = 0.0f; }
void skill_spell_cb_printf_pick(double skill, double lock) { printf("Pick skill %f, container %f\n", skill, lock); }
void skill_spell_cb_printf_pick_success() { printf("Pick success!\n"); }
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_hud_show_message(const char *text) { hud_show_message(text); }
void skill_spell_cb_object_open_pickup(void *box) { object_open_pickup((obj *)box); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int skill_spell_cb_item_value(void *item) { return ((item_info *)item)->type->value; }
#endif
void skill_spell_cb_item_clear_unidentified(void *item) { ((item_info *)item)->type->flags &= ~1; }
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *skill_spell_cb_summon_player_mp_owner() { return summon_player->mp_owner; }
int skill_spell_cb_leader_num_progression() { return party_leader->num_progression; }
#endif
void skill_spell_cb_leader_progression(int i, int *skill, int *level)
{
    const skill_progression *p = &party_leader->progression[i];
    *skill = p->skill;
    *level = p->level;
}
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float skill_spell_cb_char_get_skill(void *c, int skill) { return C(c)->get_skill(skill); }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
unsigned skill_spell_cb_char_flags(void *c) { return C(c)->flags; }
int skill_spell_cb_char_ap(void *c) { return C(c)->ap; }
int skill_spell_cb_char_level(void *c) { return C(c)->level; }
int skill_spell_cb_char_species(void *c) { return C(c)->info->species; }
int skill_spell_cb_char_info_level(void *c) { return C(c)->info->level; }
int skill_spell_cb_char_handle(void *c) { return C(c)->handle; }
unsigned skill_spell_cb_char_obj_flags(void *c) { return C(c)->obj_flags; }
int skill_spell_cb_char_obj_type(void *c) { return C(c)->type; }
float *skill_spell_cb_char_pos(void *c) { return (float *)&C(c)->pos; }
void *skill_spell_cb_char_weapon(void *c) { return C(c)->equipment[5]; }
int skill_spell_cb_item_weapon_class(void *item) { return ((item_info *)item)->type->weapon_class; }
#endif
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool skill_spell_cb_ai_is_mode(void *c, int mode, int sub) { return C(c)->ai.is_mode(mode, sub); }
bool skill_spell_cb_ai_is_casting(void *c) { return C(c)->ai.is_casting(); }
bool skill_spell_cb_ai_is_attacking(void *c) { return C(c)->ai.is_attacking(); }
bool skill_spell_cb_char_has_status(void *c, int id) { return C(c)->has_status(id); }
void *skill_spell_cb_char_find_move(void *c, int category, int id) { return C(c)->find_move(category, id); }
int skill_spell_cb_char_spell_on_cooldown(void *c, int spell) { return C(c)->spell_on_cooldown(spell); }
void skill_spell_cb_char_add_ap(void *c, float v) { C(c)->add_ap(v); }
#endif
void skill_spell_cb_combat_set_38(void *c, int skill) { C(c)->combat.set_38(skill); }
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_ai_add_hide(void *c) { C(c)->ai.add_hide(); }
void skill_spell_cb_ai_add_sneak(void *c) { C(c)->ai.add_sneak(); }
void skill_spell_cb_ai_add_skill_from_behind(void *c, void *target, int priority) { C(c)->ai.add_skill_from_behind(C(target), priority); }
void skill_spell_cb_ai_add_cast_at_target(void *c, int spell, void *target, int priority)
{
    C(c)->ai.add_cast_at_target(spell, C(target), priority);
}
#endif
void skill_spell_cb_ai_flags_or(void *c, unsigned bits) { C(c)->ai.flags |= bits; }
#ifndef RUST_SKILL_SPELL_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skill_spell_cb_ai_add_cast_at_point(void *c, int spell, float *pos, int layer, int priority)
{
    C(c)->ai.add_cast_at_point(spell, (vector3 *)pos, layer, priority);
}
void skill_spell_cb_ai_add_cast_spell(void *c, int spell, int priority) { C(c)->ai.add_cast_spell(spell, priority); }
#endif
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_SKILL_SPELL_CHECK

void skills_load_bitmaps() { rs_skill_spell_skills_load_bitmaps(); }
void skills_init() { rs_skill_spell_skills_init(); }
int skills_count_in_group(int group) { return rs_skill_spell_skills_count_in_group(group); }
void skills_update_species_tab() { rs_skill_spell_skills_update_species_tab(); }
void skills_count_page() { rs_skill_spell_skills_count_page(); }
void skills_set_page(int page) { rs_skill_spell_skills_set_page(page); }
void skills_select_first_page() { rs_skill_spell_skills_select_first_page(); }
void skills_leave() { rs_skill_spell_skills_leave(); }
int skills_frame(int key) { return rs_skill_spell_skills_frame(key); }
void skills_update_member_buttons() { rs_skill_spell_skills_update_member_buttons(); }
int skills_handle_click(int key) { return rs_skill_spell_skills_handle_click(key); }
bool skills_row_hit_icon(int row) { return rs_skill_spell_skills_row_hit_icon(row); }
bool skills_row_hit_text(int row) { return rs_skill_spell_skills_row_hit_text(row); }
void skills_category_tooltip(int button) { rs_skill_spell_skills_category_tooltip(button); }
void skills_show_tooltip(int row, bool icon) { rs_skill_spell_skills_show_tooltip(row, icon); }
void skills_update_buttons() { rs_skill_spell_skills_update_buttons(); }
void skills_button_action(int button) { rs_skill_spell_skills_button_action(button); }
void skills_goto_spells() { rs_skill_spell_skills_goto_spells(); }
void skills_page0() { rs_skill_spell_skills_page0(); }
void skills_page1() { rs_skill_spell_skills_page1(); }
void skills_page2() { rs_skill_spell_skills_page2(); }
void skills_page3() { rs_skill_spell_skills_page3(); }
void skills_page4() { rs_skill_spell_skills_page4(); }
void skills_page5() { rs_skill_spell_skills_page5(); }
void skills_handle_mouse() { rs_skill_spell_skills_handle_mouse(); }
void skills_build_summon_menu() { rs_skill_spell_skills_build_summon_menu(); }
void skills_build_aimed_attack_menu() { rs_skill_spell_skills_build_aimed_attack_menu(); }
bool skills_row_hit(int row) { return rs_skill_spell_skills_row_hit(row); }
void skills_release_drag() { rs_skill_spell_skills_release_drag(); }
int skills_summon_popup_frame(int key) { return rs_skill_spell_skills_summon_popup_frame(key); }
int skills_aimed_attack_popup_frame(int key) { return rs_skill_spell_skills_aimed_attack_popup_frame(key); }
void skills_draw() { rs_skill_spell_skills_draw(); }
void skills_draw_list() { rs_skill_spell_skills_draw_list(); }
void skills_refresh_for_character() { rs_skill_spell_skills_refresh_for_character(); }
int skills_get_panel_width() { return rs_skill_spell_skills_get_panel_width(); }
bool skills_mouse_in_panel(int x, int y) { return rs_skill_spell_skills_mouse_in_panel(x, y); }
bool skill_is_usable(int skill, Character *c) { return rs_skill_spell_skill_is_usable(skill, c); }
bool skill_is_available(int skill, Character *c) { return rs_skill_spell_skill_is_available(skill, c); }
bool character_use_skill(int skill, void *target, Character *user) { return rs_skill_spell_character_use_skill(skill, target, user); }
void spells_load_bitmaps() { rs_skill_spell_spells_load_bitmaps(); }
void spells_init() { rs_skill_spell_spells_init(); }
void spells_leave() { rs_skill_spell_spells_leave(); }
void spells_update_species_tab() { rs_skill_spell_spells_update_species_tab(); }
void spells_count_page() { rs_skill_spell_spells_count_page(); }
void spells_set_page(int page) { rs_skill_spell_spells_set_page(page); }
void spells_select_first_page() { rs_skill_spell_spells_select_first_page(); }
int spells_frame(int key) { return rs_skill_spell_spells_frame(key); }
void spells_update_member_buttons() { rs_skill_spell_spells_update_member_buttons(); }
int spells_handle_click(int key) { return rs_skill_spell_spells_handle_click(key); }
bool spells_row_hit_icon(int row) { return rs_skill_spell_spells_row_hit_icon(row); }
bool spells_row_hit_text(int row) { return rs_skill_spell_spells_row_hit_text(row); }
void spells_category_tooltip(int button) { rs_skill_spell_spells_category_tooltip(button); }
void spells_show_tooltip(int row, bool icon) { rs_skill_spell_spells_show_tooltip(row, icon); }
void spells_update_buttons() { rs_skill_spell_spells_update_buttons(); }
void spells_button_action(int button) { rs_skill_spell_spells_button_action(button); }
void spells_goto_skills() { rs_skill_spell_spells_goto_skills(); }
void ui_party_prev() { rs_skill_spell_ui_party_prev(); }
void ui_party_next() { rs_skill_spell_ui_party_next(); }
void spells_page0() { rs_skill_spell_spells_page0(); }
void spells_page1() { rs_skill_spell_spells_page1(); }
void spells_page2() { rs_skill_spell_spells_page2(); }
void spells_page3() { rs_skill_spell_spells_page3(); }
void spells_page4() { rs_skill_spell_spells_page4(); }
void spells_page5() { rs_skill_spell_spells_page5(); }
void spells_handle_mouse() { rs_skill_spell_spells_handle_mouse(); }
bool spells_row_hit(int row) { return rs_skill_spell_spells_row_hit(row); }
void spells_release_drag() { rs_skill_spell_spells_release_drag(); }
void spells_draw() { rs_skill_spell_spells_draw(); }
void spells_draw_list() { rs_skill_spell_spells_draw_list(); }
void spells_refresh_for_character() { rs_skill_spell_spells_refresh_for_character(); }
int spells_get_panel_width() { return rs_skill_spell_spells_get_panel_width(); }
bool spells_mouse_in_panel(int x, int y) { return rs_skill_spell_spells_mouse_in_panel(x, y); }
bool character_can_cast_now(Character *c) { return rs_skill_spell_character_can_cast_now(c); }
bool spell_is_usable(int spell, Character *c, bool ignore_cost) { return rs_skill_spell_spell_is_usable(spell, c, ignore_cost); }
int spells_count_in_group(int group) { return rs_skill_spell_spells_count_in_group(group); }
void character_cast_spell(int spell, Character *c) { rs_skill_spell_character_cast_spell(spell, c); }
void character_use_skill_on(int spell, Character *target, int priority, Character *user)
{
    rs_skill_spell_character_use_skill_on(spell, target, priority, user);
}
void character_cast_at_point(int spell, vector3 *pos, int layer, int priority, Character *c)
{
    rs_skill_spell_character_cast_at_point(spell, pos, layer, priority, c);
}

#else

static rg_snapshot snap;

// Everything a compared call can write: both units' .bss and the interface unit's tooltip state.
static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, skills_popup_count);
    RG_SNAP_VAR(&snap, skills_popup_flags);
    RG_SNAP_VAR(&snap, skills_list_count);
    RG_SNAP_VAR(&snap, skills_buttons);
    RG_SNAP_VAR(&snap, skills_page);
    RG_SNAP_VAR(&snap, skills_popup_pending);
    RG_SNAP_VAR(&snap, skills_popup_skills);
    RG_SNAP_VAR(&snap, skills_group_count);
    RG_SNAP_VAR(&snap, skills_groups);
    RG_SNAP_VAR(&snap, skills_mouse_mode);
    RG_SNAP_VAR(&snap, skills_pressed_button);
    RG_SNAP_VAR(&snap, skills_hover_row);
    RG_SNAP_VAR(&snap, skills_list);
    RG_SNAP_VAR(&snap, skills_icon_bms);
    RG_SNAP_VAR(&snap, skills_popup_enabled);
    RG_SNAP_VAR(&snap, spells_buttons);
    RG_SNAP_VAR(&snap, spells_list_count);
    RG_SNAP_VAR(&snap, spells_mouse_mode);
    RG_SNAP_VAR(&snap, spells_page);
    RG_SNAP_VAR(&snap, spells_popup_pending);
    RG_SNAP_VAR(&snap, spells_icon_bms);
    RG_SNAP_VAR(&snap, spells_list);
    RG_SNAP_VAR(&snap, spells_pressed_button);
    RG_SNAP_VAR(&snap, spells_hover_row);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_w);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_h);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_x);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_y);
    RG_SNAP_VAR(&snap, ui_tooltip_x);
    RG_SNAP_VAR(&snap, ui_tooltip_y);
    RG_SNAP_VAR(&snap, ui_tooltip_text);
    RG_SNAP_VAR(&snap, ui_tooltip_text_w);
    RG_SNAP_VAR(&snap, ui_tooltip_text_h);
    RG_SNAP_VAR(&snap, ui_tooltip_visible);
    rg_snap_save(&snap);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// A release in update_buttons would act: the pressed index in range, the button up, the next record lit or under the
// cursor. Pure queries only.
static bool release_would_act(ui_button_state *buttons, int pressed)
{
    if (pressed < 0 || pressed >= 49)
        return false;
    if (mouse_is_down(0))
        return false;
    ui_button_state *b = &buttons[pressed + 1];
    return (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
}
static bool skills_key_acts(int key) { return key == KEY_ESC || key == KEY_S || key == KEY_C || key == KEY_I || key == KEY_R; }
static bool spells_key_acts(int key) { return key == KEY_ESC || key == KEY_C || key == KEY_S || key == KEY_I || key == KEY_R; }
// handle_click acts when it returns through a mouse press with a mode change (only state) or a screen key: only the
// screen keys act on the world.
static bool skills_frame_would_act(int key)
{
    if (player_input[0] & 0x10)
        return false;
    switch (skills_mouse_mode) {
    case 0: return skills_key_acts(key);
    case 1: return release_would_act(skills_buttons, skills_pressed_button);
    case 3: return false;
    default: return true;    // 2: handle_mouse, 4 / 5: the popups (trace-only)
    }
}
static bool spells_frame_would_act(int key)
{
    if (player_input[0] & 0x10)
        return false;
    switch (spells_mouse_mode) {
    case 0: return spells_key_acts(key);
    case 1: return release_would_act(spells_buttons, spells_pressed_button);
    case 3: return false;
    default: return true;
    }
}

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, RS_SKILL_SPELL_##id, call)
#define NESTED(id, call) RG_NESTED(&M, RS_SKILL_SPELL_##id, call)

// The compared forms: Rust on the snapshot, the snapshot written back, C++.
#define COMPARE_VOID(id, rs_call, cpp_call)                                                                            \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, RS_SKILL_SPELL_##id);                                                                         \
        snap_unit();                                                                                                   \
        rs_call;                                                                                                       \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[RS_SKILL_SPELL_##id]++;                                                                                  \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
    } while (0)
#define COMPARE_RET(T, id, rs_call, cpp_call)                                                                          \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, RS_SKILL_SPELL_##id);                                                                         \
        snap_unit();                                                                                                   \
        T r = rs_call;                                                                                                 \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[RS_SKILL_SPELL_##id]++;                                                                                  \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)
// Whole-function forms (the depth guard first).
#define CMP_V(id, name, params, args)                                                                                  \
    void name params                                                                                                   \
    {                                                                                                                  \
        NESTED(id, cpp_##name args);                                                                                   \
        COMPARE_VOID(id, rs_skill_spell_##name args, cpp_##name args);                                                 \
    }
#define CMP_R(T, id, name, params, args)                                                                               \
    T name params                                                                                                      \
    {                                                                                                                  \
        NESTED(id, cpp_##name args);                                                                                   \
        COMPARE_RET(T, id, rs_skill_spell_##name args, cpp_##name args);                                               \
    }
#define TRACE_V(id, name, params, args) void name params { TRACE_ONLY(id, cpp_##name args); }
#define TRACE_R(T, id, name, params, args) T name params { TRACE_ONLY(id, cpp_##name args); }

TRACE_V(SKILLS_LOAD_BITMAPS, skills_load_bitmaps, (), ())
CMP_V(SKILLS_INIT, skills_init, (), ())
CMP_R(int, SKILLS_COUNT_IN_GROUP, skills_count_in_group, (int group), (group))
CMP_V(SKILLS_UPDATE_SPECIES_TAB, skills_update_species_tab, (), ())
CMP_V(SKILLS_COUNT_PAGE, skills_count_page, (), ())
CMP_V(SKILLS_SET_PAGE, skills_set_page, (int page), (page))
CMP_V(SKILLS_SELECT_FIRST_PAGE, skills_select_first_page, (), ())
void skills_leave()
{
    NESTED(SKILLS_LEAVE, cpp_skills_leave());
    if (skills_mouse_mode >= 4 && skills_mouse_mode <= 5)
        TRACE_ONLY(SKILLS_LEAVE, cpp_skills_leave());
    COMPARE_VOID(SKILLS_LEAVE, rs_skill_spell_skills_leave(), cpp_skills_leave());
}
int skills_frame(int key)
{
    NESTED(SKILLS_FRAME, cpp_skills_frame(key));
    if (skills_frame_would_act(key))
        TRACE_ONLY(SKILLS_FRAME, cpp_skills_frame(key));
    COMPARE_RET(int, SKILLS_FRAME, rs_skill_spell_skills_frame(key), cpp_skills_frame(key));
}
CMP_V(SKILLS_UPDATE_MEMBER_BUTTONS, skills_update_member_buttons, (), ())
int skills_handle_click(int key)
{
    NESTED(SKILLS_HANDLE_CLICK, cpp_skills_handle_click(key));
    if (skills_key_acts(key))
        TRACE_ONLY(SKILLS_HANDLE_CLICK, cpp_skills_handle_click(key));
    COMPARE_RET(int, SKILLS_HANDLE_CLICK, rs_skill_spell_skills_handle_click(key), cpp_skills_handle_click(key));
}
CMP_R(bool, SKILLS_ROW_HIT_ICON, skills_row_hit_icon, (int row), (row))
CMP_R(bool, SKILLS_ROW_HIT_TEXT, skills_row_hit_text, (int row), (row))
CMP_V(SKILLS_CATEGORY_TOOLTIP, skills_category_tooltip, (int button), (button))
CMP_V(SKILLS_SHOW_TOOLTIP, skills_show_tooltip, (int row, bool icon), (row, icon))
void skills_update_buttons()
{
    NESTED(SKILLS_UPDATE_BUTTONS, cpp_skills_update_buttons());
    if (release_would_act(skills_buttons, skills_pressed_button))
        TRACE_ONLY(SKILLS_UPDATE_BUTTONS, cpp_skills_update_buttons());
    COMPARE_VOID(SKILLS_UPDATE_BUTTONS, rs_skill_spell_skills_update_buttons(), cpp_skills_update_buttons());
}
TRACE_V(SKILLS_BUTTON_ACTION, skills_button_action, (int button), (button))
TRACE_V(SKILLS_GOTO_SPELLS, skills_goto_spells, (), ())
CMP_V(SKILLS_PAGE0, skills_page0, (), ())
CMP_V(SKILLS_PAGE1, skills_page1, (), ())
CMP_V(SKILLS_PAGE2, skills_page2, (), ())
CMP_V(SKILLS_PAGE3, skills_page3, (), ())
CMP_V(SKILLS_PAGE4, skills_page4, (), ())
CMP_V(SKILLS_PAGE5, skills_page5, (), ())
TRACE_V(SKILLS_HANDLE_MOUSE, skills_handle_mouse, (), ())
CMP_V(SKILLS_BUILD_SUMMON_MENU, skills_build_summon_menu, (), ())
CMP_V(SKILLS_BUILD_AIMED_ATTACK_MENU, skills_build_aimed_attack_menu, (), ())
CMP_R(bool, SKILLS_ROW_HIT, skills_row_hit, (int row), (row))
CMP_V(SKILLS_RELEASE_DRAG, skills_release_drag, (), ())
TRACE_R(int, SKILLS_SUMMON_POPUP_FRAME, skills_summon_popup_frame, (int key), (key))
TRACE_R(int, SKILLS_AIMED_ATTACK_POPUP_FRAME, skills_aimed_attack_popup_frame, (int key), (key))
TRACE_V(SKILLS_DRAW, skills_draw, (), ())
TRACE_V(SKILLS_DRAW_LIST, skills_draw_list, (), ())
CMP_V(SKILLS_REFRESH_FOR_CHARACTER, skills_refresh_for_character, (), ())
CMP_R(int, SKILLS_GET_PANEL_WIDTH, skills_get_panel_width, (), ())
CMP_R(bool, SKILLS_MOUSE_IN_PANEL, skills_mouse_in_panel, (int x, int y), (x, y))
CMP_R(bool, SKILL_IS_USABLE, skill_is_usable, (int skill, Character *c), (skill, c))
CMP_R(bool, SKILL_IS_AVAILABLE, skill_is_available, (int skill, Character *c), (skill, c))
TRACE_R(bool, CHARACTER_USE_SKILL, character_use_skill, (int skill, void *target, Character *user), (skill, target, user))
TRACE_V(SPELLS_LOAD_BITMAPS, spells_load_bitmaps, (), ())
CMP_V(SPELLS_INIT, spells_init, (), ())
CMP_V(SPELLS_LEAVE, spells_leave, (), ())
CMP_V(SPELLS_UPDATE_SPECIES_TAB, spells_update_species_tab, (), ())
CMP_V(SPELLS_COUNT_PAGE, spells_count_page, (), ())
CMP_V(SPELLS_SET_PAGE, spells_set_page, (int page), (page))
CMP_V(SPELLS_SELECT_FIRST_PAGE, spells_select_first_page, (), ())
int spells_frame(int key)
{
    NESTED(SPELLS_FRAME, cpp_spells_frame(key));
    if (spells_frame_would_act(key))
        TRACE_ONLY(SPELLS_FRAME, cpp_spells_frame(key));
    COMPARE_RET(int, SPELLS_FRAME, rs_skill_spell_spells_frame(key), cpp_spells_frame(key));
}
CMP_V(SPELLS_UPDATE_MEMBER_BUTTONS, spells_update_member_buttons, (), ())
int spells_handle_click(int key)
{
    NESTED(SPELLS_HANDLE_CLICK, cpp_spells_handle_click(key));
    if (spells_key_acts(key))
        TRACE_ONLY(SPELLS_HANDLE_CLICK, cpp_spells_handle_click(key));
    COMPARE_RET(int, SPELLS_HANDLE_CLICK, rs_skill_spell_spells_handle_click(key), cpp_spells_handle_click(key));
}
CMP_R(bool, SPELLS_ROW_HIT_ICON, spells_row_hit_icon, (int row), (row))
CMP_R(bool, SPELLS_ROW_HIT_TEXT, spells_row_hit_text, (int row), (row))
CMP_V(SPELLS_CATEGORY_TOOLTIP, spells_category_tooltip, (int button), (button))
CMP_V(SPELLS_SHOW_TOOLTIP, spells_show_tooltip, (int row, bool icon), (row, icon))
void spells_update_buttons()
{
    NESTED(SPELLS_UPDATE_BUTTONS, cpp_spells_update_buttons());
    if (release_would_act(spells_buttons, spells_pressed_button))
        TRACE_ONLY(SPELLS_UPDATE_BUTTONS, cpp_spells_update_buttons());
    COMPARE_VOID(SPELLS_UPDATE_BUTTONS, rs_skill_spell_spells_update_buttons(), cpp_spells_update_buttons());
}
TRACE_V(SPELLS_BUTTON_ACTION, spells_button_action, (int button), (button))
TRACE_V(SPELLS_GOTO_SKILLS, spells_goto_skills, (), ())
TRACE_V(UI_PARTY_PREV, ui_party_prev, (), ())
TRACE_V(UI_PARTY_NEXT, ui_party_next, (), ())
CMP_V(SPELLS_PAGE0, spells_page0, (), ())
CMP_V(SPELLS_PAGE1, spells_page1, (), ())
CMP_V(SPELLS_PAGE2, spells_page2, (), ())
CMP_V(SPELLS_PAGE3, spells_page3, (), ())
CMP_V(SPELLS_PAGE4, spells_page4, (), ())
CMP_V(SPELLS_PAGE5, spells_page5, (), ())
TRACE_V(SPELLS_HANDLE_MOUSE, spells_handle_mouse, (), ())
CMP_R(bool, SPELLS_ROW_HIT, spells_row_hit, (int row), (row))
CMP_V(SPELLS_RELEASE_DRAG, spells_release_drag, (), ())
TRACE_V(SPELLS_DRAW, spells_draw, (), ())
TRACE_V(SPELLS_DRAW_LIST, spells_draw_list, (), ())
CMP_V(SPELLS_REFRESH_FOR_CHARACTER, spells_refresh_for_character, (), ())
CMP_R(int, SPELLS_GET_PANEL_WIDTH, spells_get_panel_width, (), ())
CMP_R(bool, SPELLS_MOUSE_IN_PANEL, spells_mouse_in_panel, (int x, int y), (x, y))
CMP_R(bool, CHARACTER_CAN_CAST_NOW, character_can_cast_now, (Character *c), (c))
CMP_R(bool, SPELL_IS_USABLE, spell_is_usable, (int spell, Character *c, bool ignore_cost), (spell, c, ignore_cost))
CMP_R(int, SPELLS_COUNT_IN_GROUP, spells_count_in_group, (int group), (group))
TRACE_V(CHARACTER_CAST_SPELL, character_cast_spell, (int spell, Character *c), (spell, c))
TRACE_V(CHARACTER_USE_SKILL_ON, character_use_skill_on, (int spell, Character *target, int priority, Character *user),
        (spell, target, priority, user))
TRACE_V(CHARACTER_CAST_AT_POINT, character_cast_at_point, (int spell, vector3 *pos, int layer, int priority, Character *c),
        (spell, pos, layer, priority, c))

#endif // RUST_SKILL_SPELL_CHECK

#endif // RUST_SKILL_SPELL_RETIRED
#endif // RUST_SKILL_SPELL
