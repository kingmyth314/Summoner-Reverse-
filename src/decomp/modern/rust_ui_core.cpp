// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module ui_core (the interface core:
// game/unnamed_interface_0x411270.cpp, game/unnamed_icam_0x410760.cpp) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_UI_CORE. Not original code. Notes: src/rust/notes/ui_core.md.
//
// The public names of the units' 71 ported functions are defined here (the units' own bodies are cpp_<name> under
// RUST_UI_CORE, include/engine/rust/ui_core_rust.h). --rust: each forwards to the Rust export rs_ui_core_<name>.
// Check build (--rust-check), the outermost call only (the depth guard):
// - compared: the Rust first on a snapshot of the two units' state (the choice popup and message box objects, their
//   flags, mouse modes, callback and G170 pause flag, the tooltip, the three timers, the HUD message texts, the pulse,
//   the pick overrides, the input lock, the model lights pointer, the screen, status_character, hud_target_mode, and
//   the caller's out-arguments), the snapshot written back, the C++, the results and bytes compared; the game keeps
//   the C++'s. During the Rust side the outside effects a compared function can have are recorded, not made ("dry":
//   game_play_sound, game_pause, game_unpause, hud_drag_icon_begin; registry.md's device): the C++ side makes them.
//   The calls that could reach anything else are trace-only (predicted with pure queries only):
//     ui_message_box_show when it would close a side panel (screens 3, 5, 6, 19) or stop the player (multiplayer);
//     ui_message_box_frame when the message box callback would run.
// - trace-only (they draw, or reach the screens, the renderer's state, characters, lights, files): the rest, listed
//   in fn_checked below.
// No function of the units draws a random number. Differences go to experimental.log ("rust ui_core: <name> differs
// ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_UI_CORE
#ifndef RUST_UI_CORE_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/ui_core.rs, the alias rows in tools/retire-aliases-screens.mjs)

#ifndef FIXED_BUILD
#error "rust_ui_core.cpp: RUST_UI_CORE is built only in the 64-bit player build (FIXED_BUILD)"
#endif

#include <string.h>
#include <stdio.h>
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/console.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "engine/gamesound/gamesound.h"
#include "engine/camera/camera.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/rendering/levelrender.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "levelscripts/level_scripts.h"
#include "summoner/interface/new_assess.h"
#include "summoner/interface/new_automap.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/interface/new_charselect.h"
#include "summoner/interface/new_credits.h"
#include "summoner/interface/new_dialogue.h"
#include "summoner/interface/new_gamecreate.h"
#include "summoner/interface/new_gamelist.h"
#include "summoner/interface/new_help.h"
#include "summoner/interface/new_hud.h"
#include "summoner/interface/new_inventory.h"
#include "summoner/interface/new_itemtrade.h"
#include "summoner/interface/new_journal.h"
#include "summoner/interface/new_levelselect.h"
#include "summoner/interface/new_mainmenu.h"
#include "summoner/interface/new_multi.h"
#include "summoner/interface/new_options.h"
#include "summoner/interface/new_pickup.h"
#include "summoner/interface/new_playmenu.h"
#include "summoner/interface/new_pxochat.h"
#include "summoner/interface/new_saveload.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_spell.h"
#include "summoner/interface/new_status.h"
#include "summoner/interface/new_tutorial.h"
#include "experimental/experimental.h"
#include "engine/rust/ui_core_rust.h"
#include "engine/rust/rust_glue.h"

// ---- The units' data no header declares ---------------------------------------------------------------------------------

// The two state objects (the unit's struct names: their globals are not mangled by type in this ABI).
struct ui_message_box_state {
    char  title[0x21];
    char  text[0x100];
    int   x;
    int   y;
    int   button_count;
    char  button_labels[3][32];
    int   hover_button;
};
struct ui_choice_popup_state {
    char  title[0x201];
    int   x, y, w, h;
    int   count;
    char *choices[16];
    int  *values;
    bool *enabled;
    int   hover;
};
static_assert(sizeof(ui_message_box_state) == 0x194 && offsetof(ui_message_box_state, hover_button) == 0x190,
              "rust_ui_core: ui_message_box_state (ui_core.rs MessageBox)");
static_assert(sizeof(ui_choice_popup_state) == 0x2b0 && offsetof(ui_choice_popup_state, choices) == 0x218
              && offsetof(ui_choice_popup_state, enabled) == 0x2a0 && offsetof(ui_choice_popup_state, hover) == 0x2a8,
              "rust_ui_core: ui_choice_popup_state (ui_core.rs ChoicePopup)");
static_assert(offsetof(vfx_instance, id_bits) == 0, "rust_ui_core: ui_core.rs reads vfx_instance::id_bits at +0");
static_assert(sizeof(GameTimer) == 4 && sizeof(RealtimeTimer) == 4 && sizeof(Color) == 4, "rust_ui_core: timers, Color");
static_assert(sizeof(gr::Mode) == 4, "rust_ui_core: gr::Mode is one dword");
extern ui_message_box_state ui_message_box;
extern ui_choice_popup_state ui_choice_popup;
extern int   ui_tooltip_rect_x, ui_tooltip_rect_y, ui_tooltip_rect_w, ui_tooltip_rect_h;
extern int   ui_tooltip_x, ui_tooltip_y, ui_tooltip_text_w, ui_tooltip_text_h;
extern char  ui_tooltip_text[64];
extern void (*ui_message_box_callback)(int);
extern bool  ui_message_box_paused;
extern float ui_3d_saved_ambient_r, ui_3d_saved_ambient_g, ui_3d_saved_ambient_b;
extern int   ui_3d_saved_max_lights, ui_3d_lights[10], ui_3d_light_count;
extern int   cutscene_loading_total, cutscene_loading_progress;
extern float leader_marker_phase;

// The functions the interface manager declares for itself (their units do not declare them; folded or empty).
void hud_leave();
void automap_leave();
void spells_leave();
void mainmenu_leave();
void gamelist_leave();
void charselect_leave();
void gamecreate_leave();
void levelselect_leave();
bool inventory_mouse_in_panel(int x, int y);
bool status_mouse_in_panel(int x, int y);
bool saveload_mouse_in_panel(int x, int y);
bool journal_mouse_in_panel(int x, int y);
bool pxochat_mouse_in_panel(int x, int y);
bool options_mouse_in_panel(int x, int y);
bool mainmenu_mouse_in_panel(int x, int y);
bool gamelist_mouse_in_panel(int x, int y);
bool charselect_mouse_in_panel(int x, int y);
bool gamecreate_mouse_in_panel(int x, int y);
bool levelselect_mouse_in_panel(int x, int y);
bool credits_mouse_in_panel(int x, int y);
bool help_mouse_in_panel(int x, int y);

// ---- The report ----------------------------------------------------------------------------------------------------------

static const char *const fn_names[RS_UI_CORE_FN_COUNT] = {
    "new_icam_find", "new_icam_get", "interface_init_global", "interface_reset_state", "interface_load_all",
    "interface_frame", "ui_tooltip_hide_on_mouse_activity", "interface_draw", "ui_tooltip_draw", "hud_draw_message",
    "hud_draw_chain_message", "interface_pulse_update", "interface_set_view_clip", "ui_load_model_lights",
    "ui_model_lights_reset", "ui_3d_begin", "ui_3d_end", "interface_get_screen", "interface_set_screen",
    "interface_screen_is_fullscreen", "interface_mouse_over_panel", "interface_refresh_cur_screen",
    "statscreen_set_reduced_textures", "statscreen_refresh_anim", "statscreen_clone_instance",
    "statscreen_restore_instance", "party_find_next_member", "party_find_prev_member", "statscreen_show_next_member",
    "statscreen_show_prev_member", "party_cycle", "point_in_rect", "ui_get_scale", "ui_draw_panel_frame",
    "ui_draw_text_box", "ui_choice_popup_show", "ClearFrameFlag5bd77c", "ui_choice_popup_frame",
    "ui_choice_popup_handle_click", "ui_choice_popup_hit_test", "ui_choice_popup_update_buttons",
    "ui_choice_popup_wait_release", "ui_choice_popup_draw", "ui_choice_popup_is_active", "ui_message_box_show",
    "ClearFrameFlag5bd504", "ui_message_box_frame", "ui_message_box_handle_click", "ui_message_box_hit_test",
    "ui_message_box_update_buttons", "ui_message_box_draw", "ui_message_box_is_active", "ui_bitmap_scaled",
    "ui_clear_pick_overrides", "ui_get_pick_screen_override", "ui_get_pick_world_override", "game_draw_leader_marker",
    "ui_input_lock", "ui_input_unlock", "options_draw_version", "ui_tooltip_set", "interface_start_input_delay",
    "interface_input_ready", "cutscene_draw_loading", "cutscene_begin_loading", "cutscene_loading_finish",
    "hud_show_message", "hud_show_chain_message", "color_pulse_scale", "ui_apply_pulse_rgb", "cmd_show_ui",
};
// 1 = compared (ui_message_box_show and ui_message_box_frame only for the calls that cannot act: above).
static const unsigned char fn_checked[RS_UI_CORE_FN_COUNT] = {
    1, 1, 0, 0, 0, 0, 1, 0, 0, 0,   // icam find, get, init_global, reset, load_all, frame, tooltip_hide, draw, tooltip_draw, draw_message
    0, 1, 0, 0, 1, 0, 0, 1, 0, 1,   // chain_message, pulse_update, view_clip, load_lights, lights_reset, 3d_begin, 3d_end, get_screen, set_screen, is_fullscreen
    1, 0, 0, 0, 0, 0, 1, 1, 0, 0,   // mouse_over_panel, refresh, reduced, refresh_anim, clone, restore, find_next, find_prev, show_next, show_prev
    0, 1, 1, 0, 0, 1, 1, 1, 1, 1,   // party_cycle, point_in_rect, get_scale, panel_frame, text_box, cp_show, clear77c, cp_frame, cp_click, cp_hit
    1, 1, 0, 1, 1, 1, 1, 1, 1, 1,   // cp_update, cp_wait, cp_draw, cp_active, mb_show, clear504, mb_frame, mb_click, mb_hit, mb_update
    0, 1, 0, 1, 1, 1, 0, 1, 1, 0,   // mb_draw, mb_active, bitmap_scaled, clear_pick, pick_screen, pick_world, leader_marker, lock, unlock, version
    1, 1, 1, 0, 0, 0, 1, 1, 1, 1,   // tooltip_set, start_delay, input_ready, draw_loading, begin_loading, loading_finish, show_msg, show_chain, pulse_scale, pulse_rgb
    0,                              // cmd_show_ui
};
RG_COUNTERS(RS_UI_CORE_FN_COUNT);
RG_MODULE(M, "ui_core", RS_UI_CORE_FN_COUNT, fn_names, rs_ui_core_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_UI_CORE_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static unsigned long long dry_calls;   // outside effects of a compared call's Rust side, recorded and not made

static void report(const char *when)
{
    char extra[160];
    snprintf(extra, sizeof extra, "; events: message box line > 63 bytes %llu, model lights > 10 %llu; dry calls %llu",
             rs_ui_core_counters[RS_UI_CORE_EV_LINE_OVER], rs_ui_core_counters[RS_UI_CORE_EV_LIGHTS_OVER], dry_calls);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_ui_core_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        exp_log("rust ui_core: %s", check ? "check mode (--rust-check)" : "--rust");
#ifdef UI_CORE_PLANT_STATE
        rs_ui_core_plant |= 1;   // the planted state fault (acceptance check only)
        exp_log("rust ui_core: PLANTED STATE FAULT");
#endif
#ifdef UI_CORE_PLANT_DRAW
        rs_ui_core_plant |= 2;   // the planted draw fault (acceptance check only)
        exp_log("rust ui_core: PLANTED DRAW FAULT");
#endif
    }
    if (r == 2)
        report("5 s");
}
void rust_ui_core_level_loaded() {}

// ---- The shims (the Rust's calls out of the units) -------------------------------------------------------------------

static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}
static unsigned bits_of(gr::Mode m)
{
    unsigned u;
    memcpy(&u, &m, sizeof u);
    return u;
}
static int dry;   // > 0 while a compared call's Rust side runs

extern "C" {
extern const size_t ui_core_sizeof_character_instance;   // extern: a const at namespace scope is internal otherwise
const size_t ui_core_sizeof_character_instance = sizeof(character_instance);

// interface_set_view_clip's forms: written before ui_shift.h is included, so these are the raw clip and the 3D view's
// sizes the unit's FIXED_BUILD block maps gr_screen_width / gr_screen_height / the panel widths to.
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_view_set_clip(int x, int y, int w, int h) { gr::set_clip(x, y, w, h); }
int ui_core_cb_view_width() { return exp_ws_view_width(); }
int ui_core_cb_view_height() { return exp_ws_view_height(); }
#endif
int ui_core_cb_view_automap_panel_width() { return exp_ws_panel_width(automap_get_panel_width()); }
int ui_core_cb_view_spells_panel_width() { return exp_ws_panel_width(spells_get_panel_width()); }
int ui_core_cb_view_skills_panel_width() { return exp_ws_panel_width(skills_get_panel_width()); }
int ui_core_cb_view_itemtrade_panel_width() { return exp_ws_panel_width(itemtrade_get_panel_width()); }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_core_cb_hud_get_panel_height() { return hud_get_panel_height(); }
void ui_core_cb_gr_reset_clip() { gr::reset_clip(); }
#endif
}

// Everything below draws through the widescreen wrappers, as the unit does (it includes ui_shift.h last).
#include "experimental/ui_shift.h"

extern "C" {
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ui_core_cb_party_list() { return &party_list; }
void *ui_core_cb_living_list() { return &living_list; }
void *ui_core_cb_party_leader() { return party_leader; }
void *ui_core_cb_cur_character() { return cur_character; }
void *ui_core_cb_cur_summon() { return cur_summon; }
void *ui_core_cb_mp_local_player() { return mp_local_player; }
int ui_core_cb_mp_local_player_handle() { return mp_local_player->object->handle; }
int ui_core_cb_cutscene_data_flags() { return cutscene_data->flags; }
int ui_core_cb_texture_quality() { return Summoner_options.texture_quality; }
float ui_core_cb_camera_fov() { return camera_fov; }
#endif
void ui_core_cb_set_camera_fov(float fov) { camera_fov = fov; }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *ui_core_cb_item_type_name(int i) { return item_types[i].name; }
const char *ui_core_cb_charinfo_name(int i) { return char_infos[i].name; }
#endif
int ui_core_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_matrix_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
#endif
void ui_core_cb_matrix_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }

#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_core_cb_char_handle(Character *c) { return c->handle; }
unsigned ui_core_cb_char_flags(Character *c) { return c->flags; }
int ui_core_cb_char_type(Character *c) { return c->type; }
void *ui_core_cb_char_live_next(Character *c) { return c->live_next; }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_core_cb_char_is_main_hero(Character *c) { return c->is_main_hero(); }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_core_cb_char_anim_statscreen(Character *c) { return c->anim_statscreen; }
int ui_core_cb_char_loco_anim(Character *c, int i) { return c->loco_anims[i]; }
void *ui_core_cb_char_equipment(Character *c, int i) { return c->equipment[i]; }
int ui_core_cb_item_slot(item_info *item) { return item->type->slot; }
void *ui_core_cb_char_info(Character *c) { return c->info; }
unsigned ui_core_cb_info_flags(char_info *info) { return info->flags; }
int ui_core_cb_info_size(char_info *info) { return info->size; }
float *ui_core_cb_char_pos(Character *c) { return &c->pos.x; }
void *ui_core_cb_char_instance(Character *c) { return c->instance; }
#endif
void ui_core_cb_char_set_instance(Character *c, character_instance *ci) { c->instance = ci; }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int *ui_core_cb_char_vim_textures(Character *c) { return c->instance->character->mesh->vim->textures; }
int ui_core_cb_char_vim_num_textures(Character *c) { return c->instance->character->mesh->vim->num_textures; }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_char_update_locomotion_anim(Character *c) { c->update_locomotion_anim(); }
int *ui_core_cb_charinfo_get_multi_appearance(char_info *info) { return (int *)charinfo_get_multi_appearance(info); }
void ui_core_cb_bm_set_reduced(int bm, bool reduce) { bm_set_reduced(bm, reduce); }
void ui_core_cb_statscreen_load_anim(Character *c, int heavy) { statscreen_load_anim(c, heavy); }
void ui_core_cb_statscreen_unload_anim(Character *c) { statscreen_unload_anim(c); }
#endif
void ui_core_cb_ci_assign(character_instance *dst, character_instance *src) { *dst = *src; }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_ci_clear_action_anims(character_instance *ci) { ci->clear_action_anims(); }
void ui_core_cb_ci_clear_state_anims(character_instance *ci) { ci->clear_state_anims(); }
void ui_core_cb_ci_set_state_weight(character_instance *ci, int anim, float weight) { ci->set_state_weight(anim, weight); }
void ui_core_cb_ci_process(character_instance *ci, float t, bool b, int i) { ci->process(t, b, i); }
void *ui_core_cb_player_from_handle(int h) { return player_from_handle(h); }
void *ui_core_cb_living_from_handle(int h) { return living_from_handle(h); }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ui_core_cb_player_next(Player *p) { return p->next; }
void *ui_core_cb_player_prev(Player *p) { return p->prev; }
int ui_core_cb_player_handle(Player *p) { return p->handle; }
void *ui_core_cb_player_mp_owner(Player *p) { return p->mp_owner; }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_party_select_member(Player *p) { party_select_member(p); }
#endif

#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ui_core_cb_vfx_load(const char *name, int a) { return vfx_load(name, a); }
void ui_core_cb_vfx_instance_free(vfx_instance *v) { vfx_instance_free(v); }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ui_core_cb_vfx_lights(vfx_instance *v) { return v->lights; }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ui_core_cb_effect_get_base(int id) { return effect_get_base(id); }
#endif
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *ui_core_cb_base_light_tracks(vfx_base *base) { return base->light_tracks; }
#endif
void ui_core_cb_light_pos(vfx_light_desc *l, float *out) { out[0] = l->pos.x; out[1] = l->pos.y; out[2] = l->pos.z; }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_light_sample(vfx_light_desc *l, char *track, float t) { l->sample(track, t); }
#endif
void ui_core_cb_light_fields(vfx_light_desc *l, int *range, int *r, int *g, int *b)
{
    *range = l->range;
    *r = l->r;
    *g = l->g;
    *b = l->b;
}
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ui_core_cb_light_next(vfx_light_desc *l) { return l->next; }
#endif
int ui_core_cb_light_create_point(float *pos, float a, float range, float c, float r, float g, float b, int d)
{
    return light_create_point((vector3 *)pos, a, range, c, r, g, b, d);
}
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_light_delete(int h) { light_delete(h); }
void ui_core_cb_light_set_all_enabled(bool on) { light_set_all_enabled(on); }
void ui_core_cb_lights_set_max_per_object(int n) { lights_set_max_per_object(n); }
#endif

#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool ui_core_cb_gametimer_elapsed(GameTimer *t) { return t->elapsed(); }
void ui_core_cb_gametimer_invalidate(GameTimer *t) { t->invalidate(); }
bool ui_core_cb_gametimer_valid(GameTimer *t) { return t->valid(); }
int ui_core_cb_gametimer_remaining(GameTimer *t) { return t->GetRemainingTime(); }
void ui_core_cb_gametimer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
void ui_core_cb_realtimer_set_timeout(RealtimeTimer *t, int ms) { t->SetTimeout(ms); }
bool ui_core_cb_realtimer_elapsed(RealtimeTimer *t) { return t->elapsed(); }
#endif

// The renderer: gr_rect, gr_line, gr_string, gr_get_clip, set_clip, gr_screen_width / height and gr_bitmap_stretched
// are the widescreen wrappers here (ui_shift.h), as in the unit.
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void ui_core_cb_gr_set_color_ptr(Color *c) { gr_set_color_ptr(c); }
void ui_core_cb_gr_rect(int x, int y, int w, int h, unsigned mode, float z) { gr_rect(x, y, w, h, mode_of(mode), z); }
void ui_core_cb_gr_line(float x1, float y1, float x2, float y2, unsigned mode) { gr_line(x1, y1, x2, y2, mode_of(mode)); }
void ui_core_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
void ui_core_cb_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void ui_core_cb_gr_set_clip(int x, int y, int w, int h) { gr::set_clip(x, y, w, h); }
int ui_core_cb_gr_screen_width() { return gr_screen_width(); }
int ui_core_cb_gr_screen_height() { return gr_screen_height(); }
void ui_core_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
int ui_core_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
int ui_core_cb_gr_split_str(int *len, int *off, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(len, off, s, max_w, max_lines, ignore, font);
}
void ui_core_cb_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode)
{
    gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode));
}
void ui_core_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
int ui_core_cb_bm_load(const char *name, int path, int unk) { return bm_load(name, path, unk); }
void ui_core_cb_gr_clear() { gr_clear(); }
void ui_core_cb_gr_flip() { gr_flip(); }
#endif
void ui_core_cb_gr_setup_3d_camera(float fov) { gr_setup_3d(&camera_view_orient, &camera_view_pos, fov, 1, 1); }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_gr_get_view_fov(float *h, float *v) { gr_get_view_fov(h, v); }
float ui_core_cb_gr_fov_to_vertical(float fov) { return gr_fov_to_vertical(fov); }
void ui_core_cb_place_ground_decal(int bm, float *pos, float yaw, float w, float h)
{
    place_ground_decal(bm, (vector3 *)pos, yaw, w, h);
}
#endif

#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_core_cb_ws_real_screen_height() { return exp_ws_real_screen_height(); }
int ui_core_cb_ws_side_panel_begin(bool frame) { return exp_ws_side_panel_begin(frame); }
void ui_core_cb_ws_side_panel_end(int undo) { exp_ws_side_panel_end(undo); }
#endif

#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
bool ui_core_cb_mouse_is_down(int b) { return mouse_is_down(b); }
bool ui_core_cb_mouse_was_pressed(int b) { return mouse_was_pressed(b); }
void ui_core_cb_mouse_flush() { mouse_flush(); }
#endif
// The dry shims: during a compared call's Rust side they record (count) and do nothing.
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_core_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    if (dry) {
        dry_calls++;
        return 0;
    }
    return game_play_sound(handle, volume, pan, unused, group);
}
void ui_core_cb_game_pause(int a, int b)
{
    if (dry) {
        dry_calls++;
        return;
    }
    game_pause(a, b);
}
void ui_core_cb_game_unpause()
{
    if (dry) {
        dry_calls++;
        return;
    }
    game_unpause();
}
void ui_core_cb_hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id)
{
    if (dry) {
        dry_calls++;
        return;
    }
    hud_drag_icon_begin(x, y, w, h, kind, id);
}
bool ui_core_cb_game_is_paused() { return game_is_paused(); }
int ui_core_cb_gameseq_get_state() { return gameseq_get_state(); }
#endif
void ui_core_cb_ui_screen_stop_player() { ui_screen_stop_player(); }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_core_cb_hud_drag_icon_draw() { hud_drag_icon_draw(); }
void ui_core_cb_cutscene_cleanup() { cutscene_cleanup(); }
bool ui_core_cb_tutorial_is_active() { return tutorial_is_active(); }
bool ui_core_cb_tutorial_mouse_in_panel(int x, int y) { return tutorial_mouse_in_panel(x, y); }
bool ui_core_cb_hud_mouse_in_panel(int x, int y) { return hud_mouse_in_panel(x, y); }
void ui_core_cb_print_to_console(const char *s, int flags) { print_to_console(s, flags); }
void ui_core_cb_party_inventory_clear() { party_inventory_clear(); }
int ui_core_cb_worldmap_frame(int key) { return worldmap_frame(key); }
void ui_core_cb_worldmap_draw_locations() { worldmap_draw_locations(); }
#endif
void ui_core_cb_elevator_popup_frame() { elevator_popup_frame(); }
int ui_core_cb_chat_input_frame(int key) { return chat_input_frame(key); }
void ui_core_cb_chat_draw() { chat_draw(); }
#ifndef RUST_UI_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_core_cb_hud_frame(int key) { return hud_frame(key); }
void ui_core_cb_hud_draw() { hud_draw(); }
void ui_core_cb_overhead_label_slots_clear() { overhead_label_slots_clear(); }
#endif

// The screen dispatch: an id (the screen number; for the load lists the index in file order, ui_core.rs `sf`) turned
// into its one call. The switch over the screens, and which calls are made, are the Rust's.
int ui_core_cb_screen_frame(int s, int key)
{
    switch (s) {
    case 1:  return inventory_frame(key);
    case 2:  return status_frame(key);
    case 3:  return automap_frame(key);
    case 4:  return pickup_frame(key);
    case 5:  return spells_frame(key);
    case 6:  return skills_frame(key);
    case 7:  return buysell_frame(key);
    case 8:  return saveload_frame(key);
    case 9:  return playmenu_frame(key);
    case 10: return journal_frame(key);
    case 11: return pxochat_frame(key);
    case 12: return options_frame(key);
    case 13: return dialogue_frame(key);
    case 14: return mainmenu_frame(key);
    case 15: return gamelist_frame(key);
    case 16: return mp_charselect_frame(key);
    case 17: return gamecreate_frame(key);
    case 18: return mp_levelselect_frame(key);
    case 19: return itemtrade_frame(key);
    case 20: return assess_frame(key);
    case 21: return credits_frame(key);
    case 22: return help_frame(key);
    }
    return key;
}
void ui_core_cb_screen_draw(int s)
{
    switch (s) {
    case 1:  inventory_draw(); break;
    case 2:  status_draw(); break;
    case 3:  automap_draw(); break;
    case 4:  pickup_draw(); break;
    case 5:  spells_draw(); break;
    case 6:  skills_draw(); break;
    case 7:  buysell_draw(); break;
    case 8:  saveload_draw(); break;
    case 9:  playmenu_draw(); break;
    case 10: journal_draw(); break;
    case 11: pxochat_draw(); break;
    case 12: options_draw(); break;
    case 13: dialogue_draw(); break;
    case 14: mainmenu_draw(); break;
    case 15: gamelist_draw(); break;
    case 16: mp_charselect_draw(); break;
    case 17: gamecreate_draw(); break;
    case 18: mp_levelselect_draw(); break;
    case 19: itemtrade_draw(); break;
    case 20: assess_draw(); break;
    case 21: credits_draw(); break;
    case 22: help_draw(); break;
    }
}
bool ui_core_cb_screen_mouse_in_panel(int s, int x, int y)
{
    switch (s) {
    case 1:  return inventory_mouse_in_panel(x, y);
    case 2:  return status_mouse_in_panel(x, y);
    case 3:  return automap_mouse_in_panel(x, y);
    case 4:  return pickup_mouse_in_panel(x, y);
    case 5:  return spells_mouse_in_panel(x, y);
    case 6:  return skills_mouse_in_panel(x, y);
    case 7:  return ui_return_true(x, y);
    case 8:  return saveload_mouse_in_panel(x, y);
    case 9:  return playmenu_mouse_in_panel(x, y);
    case 10: return journal_mouse_in_panel(x, y);
    case 11: return pxochat_mouse_in_panel(x, y);
    case 12: return options_mouse_in_panel(x, y);
    case 13: return dialogue_mouse_in_panel(x, y);
    case 14: return mainmenu_mouse_in_panel(x, y);
    case 15: return gamelist_mouse_in_panel(x, y);
    case 16: return charselect_mouse_in_panel(x, y);
    case 17: return gamecreate_mouse_in_panel(x, y);
    case 18: return levelselect_mouse_in_panel(x, y);
    case 19: return itemtrade_mouse_in_panel(x, y);
    case 20: return assess_mouse_in_panel(x, y);
    case 21: return credits_mouse_in_panel(x, y);
    case 22: return help_mouse_in_panel(x, y);
    }
    return false;
}
void ui_core_cb_screen_leave(int s)
{
    switch (s) {
    case 0:  hud_leave(); break;
    case 1:  inventory_leave(); break;
    case 2:  status_leave(); break;
    case 3:  automap_leave(); break;
    case 4:  pickup_leave(); break;
    case 5:  spells_leave(); break;
    case 6:  skills_leave(); break;
    case 7:  buysell_leave(); break;
    case 8:  saveload_leave(); break;
    case 9:  playmenu_leave(); break;
    case 10: journal_leave(); break;
    case 11: pxochat_leave_thunk(); break;
    case 12: options_leave(); break;
    case 13: dialogue_leave(); break;
    case 14: mainmenu_leave(); break;
    case 15: gamelist_leave(); break;
    case 16: charselect_leave(); break;
    case 17: gamecreate_leave(); break;
    case 18: levelselect_leave(); break;
    case 19: itemtrade_leave(); break;
    case 20: assess_leave(); break;
    case 21: credits_leave(); break;
    case 22: help_leave(); break;
    }
}
// a: the pointer argument (pickup, dialogue, assess); b: the bool / byte arguments (saveload: b & 0xff and b >> 8).
void ui_core_cb_screen_init(int s, void *a, int b)
{
    switch (s) {
    case 0:  hud_init(); break;
    case 1:  inventory_init((bool)(unsigned char)b); break;
    case 2:  status_init(); break;
    case 3:  automap_init(); break;
    case 4:  pickup_init((container *)a); break;
    case 5:  spells_init(); break;
    case 6:  skills_init(); break;
    case 7:  buysell_init(); break;
    case 8:  saveload_init((bool)(unsigned char)b, (b >> 8) != 0); break;
    case 9:  playmenu_init(); break;
    case 10: journal_init(); break;
    case 11: pxochat_init(); break;
    case 12: options_init(b != 0); break;
    case 13: dialogue_init((const char *)a); break;
    case 14: mainmenu_init(); break;
    case 15: gamelist_init(); break;
    case 16: mp_charselect_init(); break;
    case 17: gamecreate_init(); break;
    case 18: mp_levelselect_init(); break;
    case 19: itemtrade_init(); break;
    case 20: assess_init((Character *)a); break;
    case 21: credits_init(); break;
    case 22: help_init(b != 0); break;
    }
}
void ui_core_cb_global_init(int f)
{
    switch (f) {
    case 0:  bs_cameras_parse_table(); break;
    case 1:  mp_charcreate_load_bitmaps(); break;
    case 2:  gamecreate_load_bitmaps(); break;
    case 3:  gamelist_load_bitmaps(); break;
    case 4:  inv_cameras_parse_table(); break;
    case 5:  mp_levelselect_load_bitmaps(); break;
    case 6:  mainmenu_load_bitmaps(); break;
    case 7:  options_load_bitmaps(); break;
    case 8:  pxochat_load_bitmaps(); break;
    case 9:  saveload_load_bitmaps(); break;
    case 10: status_cameras_parse_table(); break;
    }
}
void ui_core_cb_load_all(int f)
{
    switch (f) {
    case 0:  assess_load_bitmaps(); break;
    case 1:  automap_load_bitmaps(); break;
    case 2:  buysell_load_bitmaps(); break;
    case 3:  dialogue_load_bitmaps(); break;
    case 4:  hud_load_bitmaps(); break;
    case 5:  inventory_load_bitmaps(); break;
    case 6:  item_info_popup_load_bitmaps(); break;
    case 7:  itemtrade_load_bitmaps(); break;
    case 8:  journal_load_bitmaps(); break;
    case 9:  chat_reset(); break;
    case 10: pickup_load_bitmaps(); break;
    case 11: playmenu_load_bitmaps(); break;
    case 12: skills_load_bitmaps(); break;
    case 13: spells_load_bitmaps(); break;
    case 14: status_load_bitmaps(); break;
    case 15: help_reset_page(); break;
    case 16: tutorial_reset(); break;
    case 17: worldmap_load_overlay(); break;
    }
}
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_UI_CORE_CHECK

int new_icam_find(void *table, const char *name) { return rs_ui_core_new_icam_find(table, name); }
void new_icam_get(void *table, const char *name, matrix *orient, vector3 *pos) { rs_ui_core_new_icam_get(table, name, orient, pos); }
void interface_init_global() { rs_ui_core_interface_init_global(); }
void interface_reset_state() { rs_ui_core_interface_reset_state(); }
void interface_load_all() { rs_ui_core_interface_load_all(); }
int interface_frame(int key) { return rs_ui_core_interface_frame(key); }
void ui_tooltip_hide_on_mouse_activity(int key) { rs_ui_core_ui_tooltip_hide_on_mouse_activity(key); }
void interface_draw() { rs_ui_core_interface_draw(); }
void ui_tooltip_draw() { rs_ui_core_ui_tooltip_draw(); }
void hud_draw_message() { rs_ui_core_hud_draw_message(); }
void hud_draw_chain_message() { rs_ui_core_hud_draw_chain_message(); }
void interface_pulse_update(float frametime) { rs_ui_core_interface_pulse_update(frametime); }
void interface_set_view_clip() { rs_ui_core_interface_set_view_clip(); }
void ui_load_model_lights() { rs_ui_core_ui_load_model_lights(); }
void ui_model_lights_reset() { rs_ui_core_ui_model_lights_reset(); }
void ui_3d_begin(vector3 *pos) { rs_ui_core_ui_3d_begin(pos); }
void ui_3d_end() { rs_ui_core_ui_3d_end(); }
int interface_get_screen() { return rs_ui_core_interface_get_screen(); }
void interface_set_screen(int id, void *arg) { rs_ui_core_interface_set_screen(id, arg); }
bool interface_screen_is_fullscreen() { return rs_ui_core_interface_screen_is_fullscreen(); }
bool interface_mouse_over_panel() { return rs_ui_core_interface_mouse_over_panel(); }
void interface_refresh_cur_screen() { rs_ui_core_interface_refresh_cur_screen(); }
void statscreen_set_reduced_textures(int reduced) { rs_ui_core_statscreen_set_reduced_textures(reduced); }
void statscreen_refresh_anim(Character *c) { rs_ui_core_statscreen_refresh_anim(c); }
void statscreen_clone_instance(int loco_anim) { rs_ui_core_statscreen_clone_instance(loco_anim); }
void statscreen_restore_instance() { rs_ui_core_statscreen_restore_instance(); }
Character *party_find_next_member(bool skip_summon) { return rs_ui_core_party_find_next_member(skip_summon); }
Character *party_find_prev_member(bool skip_summon) { return rs_ui_core_party_find_prev_member(skip_summon); }
void statscreen_show_next_member(bool skip_summon) { rs_ui_core_statscreen_show_next_member(skip_summon); }
void statscreen_show_prev_member(bool skip_summon) { rs_ui_core_statscreen_show_prev_member(skip_summon); }
int party_cycle(int forward) { return rs_ui_core_party_cycle(forward); }
bool point_in_rect(int px, int py, int x, int y, int w, int h) { return rs_ui_core_point_in_rect(px, py, x, y, w, h); }
float ui_get_scale() { return rs_ui_core_ui_get_scale(); }
void ui_draw_panel_frame(int x, int y, int w, int h) { rs_ui_core_ui_draw_panel_frame(x, y, w, h); }
void ui_draw_text_box(int x, int y, int w, int h) { rs_ui_core_ui_draw_text_box(x, y, w, h); }
void ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c)
{
    rs_ui_core_ui_choice_popup_show(title, x, y, num, items, a, b, c);
}
void ClearFrameFlag5bd77c() { rs_ui_core_clear_frame_flag_5bd77c(); }
int ui_choice_popup_frame(int key) { return rs_ui_core_ui_choice_popup_frame(key); }
int ui_choice_popup_handle_click(int key) { return rs_ui_core_ui_choice_popup_handle_click(key); }
int ui_choice_popup_hit_test() { return rs_ui_core_ui_choice_popup_hit_test(); }
int ui_choice_popup_update_buttons() { return rs_ui_core_ui_choice_popup_update_buttons(); }
int ui_choice_popup_wait_release() { return rs_ui_core_ui_choice_popup_wait_release(); }
void ui_choice_popup_draw() { rs_ui_core_ui_choice_popup_draw(); }
bool ui_choice_popup_is_active() { return rs_ui_core_ui_choice_popup_is_active(); }
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    rs_ui_core_ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags);
}
void ClearFrameFlag5bd504() { rs_ui_core_clear_frame_flag_5bd504(); }
bool ui_message_box_frame(int key) { return rs_ui_core_ui_message_box_frame(key); }
int ui_message_box_handle_click(int key) { return rs_ui_core_ui_message_box_handle_click(key); }
int ui_message_box_hit_test() { return rs_ui_core_ui_message_box_hit_test(); }
int ui_message_box_update_buttons() { return rs_ui_core_ui_message_box_update_buttons(); }
void ui_message_box_draw() { rs_ui_core_ui_message_box_draw(); }
bool ui_message_box_is_active() { return rs_ui_core_ui_message_box_is_active(); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { rs_ui_core_ui_bitmap_scaled(bm, x, y, bits_of(mode)); }
void ui_clear_pick_overrides() { rs_ui_core_ui_clear_pick_overrides(); }
bool ui_get_pick_screen_override(float *x, float *y) { return rs_ui_core_ui_get_pick_screen_override(x, y); }
bool ui_get_pick_world_override(vector3 *pos) { return rs_ui_core_ui_get_pick_world_override(pos); }
void game_draw_leader_marker() { rs_ui_core_game_draw_leader_marker(); }
void ui_input_lock() { rs_ui_core_ui_input_lock(); }
void ui_input_unlock() { rs_ui_core_ui_input_unlock(); }
void options_draw_version() { rs_ui_core_options_draw_version(); }
void ui_tooltip_set(int x, int y, int w, int h, const char *text) { rs_ui_core_ui_tooltip_set(x, y, w, h, text); }
void interface_start_input_delay() { rs_ui_core_interface_start_input_delay(); }
bool interface_input_ready() { return rs_ui_core_interface_input_ready(); }
void cutscene_draw_loading() { rs_ui_core_cutscene_draw_loading(); }
void cutscene_begin_loading(int total) { rs_ui_core_cutscene_begin_loading(total); }
void cutscene_loading_finish() { rs_ui_core_cutscene_loading_finish(); }
void hud_show_message(const char *text) { rs_ui_core_hud_show_message(text); }
void hud_show_chain_message(const char *text) { rs_ui_core_hud_show_chain_message(text); }
void color_pulse_scale(float *r, float *g, float *b, float bias) { rs_ui_core_color_pulse_scale(r, g, b, bias); }
void ui_apply_pulse_rgb(float *r, float *g, float *b, float offset) { rs_ui_core_ui_apply_pulse_rgb(r, g, b, offset); }
void cmd_show_ui() { rs_ui_core_cmd_show_ui(); }

#else // RUST_UI_CORE_CHECK

static rg_snapshot snap;

// Everything of the two units a compared function can write (and the caller's out-arguments, added per call).
static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, ui_choice_popup);
    RG_SNAP_VAR(&snap, ui_choice_popup_flags);
    RG_SNAP_VAR(&snap, ui_choice_popup_mouse_mode);
    RG_SNAP_VAR(&snap, ui_message_box);
    RG_SNAP_VAR(&snap, ui_message_box_flags);
    RG_SNAP_VAR(&snap, ui_message_box_callback);
    RG_SNAP_VAR(&snap, ui_message_box_mouse_mode);
    RG_SNAP_VAR(&snap, ui_message_box_paused);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_x);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_y);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_w);
    RG_SNAP_VAR(&snap, ui_tooltip_rect_h);
    RG_SNAP_VAR(&snap, ui_tooltip_x);
    RG_SNAP_VAR(&snap, ui_tooltip_y);
    RG_SNAP_VAR(&snap, ui_tooltip_text_w);
    RG_SNAP_VAR(&snap, ui_tooltip_text_h);
    RG_SNAP_VAR(&snap, ui_tooltip_text);
    RG_SNAP_VAR(&snap, ui_tooltip_visible);
    RG_SNAP_VAR(&snap, interface_input_delay_timer);
    RG_SNAP_VAR(&snap, hud_message_timer);
    RG_SNAP_VAR(&snap, hud_chain_message_timer);
    RG_SNAP_VAR(&snap, hud_message_text);
    RG_SNAP_VAR(&snap, hud_chain_message_text);
    RG_SNAP_VAR(&snap, interface_pulse_time);
    RG_SNAP_VAR(&snap, ui_pulse_scale_phase);
    RG_SNAP_VAR(&snap, ui_pulse_rgb_phase);
    RG_SNAP_VAR(&snap, ui_pick_screen_override_on);
    RG_SNAP_VAR(&snap, ui_pick_world_override_on);
    RG_SNAP_VAR(&snap, ui_using_list_item);
    RG_SNAP_VAR(&snap, ui_using_equipped_item);
    RG_SNAP_VAR(&snap, ui_input_locked);
    RG_SNAP_VAR(&snap, ui_model_lights_vfx);
    RG_SNAP_VAR(&snap, interface_cur_screen);
    RG_SNAP_VAR(&snap, status_character);
    RG_SNAP_VAR(&snap, hud_target_mode);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// The Rust side of a compared call: dry (outside effects recorded, not made).
#define RS_SIDE(stmt) do { dry++; stmt; dry--; } while (0)

#define COMPARE_VOID(id, extra_snaps, rs_call, cpp_call)                                                                \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit();                                                                                                   \
        extra_snaps;                                                                                                   \
        rg_snap_save(&snap);                                                                                           \
        RS_SIDE(rs_call);                                                                                              \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        cpp_call;                                                                                                      \
        finish(&k);                                                                                                    \
        return;                                                                                                        \
    } while (0)
#define COMPARE_RET(T, id, extra_snaps, rs_call, cpp_call)                                                              \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        snap_unit();                                                                                                   \
        extra_snaps;                                                                                                   \
        rg_snap_save(&snap);                                                                                           \
        T r;                                                                                                           \
        RS_SIDE(r = rs_call);                                                                                          \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)
// A pure function (it writes nothing): the results only, no snapshot.
#define COMPARE_PURE(T, id, rs_call, cpp_call)                                                                          \
    do {                                                                                                               \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, id);                                                                                          \
        T r;                                                                                                           \
        RS_SIDE(r = rs_call);                                                                                          \
        M.cpp[id]++;                                                                                                   \
        T v = cpp_call;                                                                                                \
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return v;                                                                                                      \
    } while (0)
#define NOSNAP ((void)0)
#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)

// The trace-only functions.
void interface_init_global() { TRACE_ONLY(RS_UI_CORE_INTERFACE_INIT_GLOBAL, cpp_interface_init_global()); }
void interface_reset_state() { TRACE_ONLY(RS_UI_CORE_INTERFACE_RESET_STATE, cpp_interface_reset_state()); }
void interface_load_all() { TRACE_ONLY(RS_UI_CORE_INTERFACE_LOAD_ALL, cpp_interface_load_all()); }
int interface_frame(int key) { TRACE_ONLY(RS_UI_CORE_INTERFACE_FRAME, cpp_interface_frame(key)); }
void interface_draw() { TRACE_ONLY(RS_UI_CORE_INTERFACE_DRAW, cpp_interface_draw()); }
void ui_tooltip_draw() { TRACE_ONLY(RS_UI_CORE_UI_TOOLTIP_DRAW, cpp_ui_tooltip_draw()); }
void hud_draw_message() { TRACE_ONLY(RS_UI_CORE_HUD_DRAW_MESSAGE, cpp_hud_draw_message()); }
void hud_draw_chain_message() { TRACE_ONLY(RS_UI_CORE_HUD_DRAW_CHAIN_MESSAGE, cpp_hud_draw_chain_message()); }
void interface_set_view_clip() { TRACE_ONLY(RS_UI_CORE_INTERFACE_SET_VIEW_CLIP, cpp_interface_set_view_clip()); }
void ui_load_model_lights() { TRACE_ONLY(RS_UI_CORE_UI_LOAD_MODEL_LIGHTS, cpp_ui_load_model_lights()); }
void ui_3d_begin(vector3 *pos) { TRACE_ONLY(RS_UI_CORE_UI_3D_BEGIN, cpp_ui_3d_begin(pos)); }
void ui_3d_end() { TRACE_ONLY(RS_UI_CORE_UI_3D_END, cpp_ui_3d_end()); }
void interface_set_screen(int id, void *arg) { TRACE_ONLY(RS_UI_CORE_INTERFACE_SET_SCREEN, cpp_interface_set_screen(id, arg)); }
void interface_refresh_cur_screen() { TRACE_ONLY(RS_UI_CORE_INTERFACE_REFRESH_CUR_SCREEN, cpp_interface_refresh_cur_screen()); }
void statscreen_set_reduced_textures(int reduced) { TRACE_ONLY(RS_UI_CORE_STATSCREEN_SET_REDUCED_TEXTURES, cpp_statscreen_set_reduced_textures(reduced)); }
void statscreen_refresh_anim(Character *c) { TRACE_ONLY(RS_UI_CORE_STATSCREEN_REFRESH_ANIM, cpp_statscreen_refresh_anim(c)); }
void statscreen_clone_instance(int loco_anim) { TRACE_ONLY(RS_UI_CORE_STATSCREEN_CLONE_INSTANCE, cpp_statscreen_clone_instance(loco_anim)); }
void statscreen_restore_instance() { TRACE_ONLY(RS_UI_CORE_STATSCREEN_RESTORE_INSTANCE, cpp_statscreen_restore_instance()); }
void statscreen_show_next_member(bool skip_summon) { TRACE_ONLY(RS_UI_CORE_STATSCREEN_SHOW_NEXT_MEMBER, cpp_statscreen_show_next_member(skip_summon)); }
void statscreen_show_prev_member(bool skip_summon) { TRACE_ONLY(RS_UI_CORE_STATSCREEN_SHOW_PREV_MEMBER, cpp_statscreen_show_prev_member(skip_summon)); }
int party_cycle(int forward) { TRACE_ONLY(RS_UI_CORE_PARTY_CYCLE, cpp_party_cycle(forward)); }
void ui_draw_panel_frame(int x, int y, int w, int h) { TRACE_ONLY(RS_UI_CORE_UI_DRAW_PANEL_FRAME, cpp_ui_draw_panel_frame(x, y, w, h)); }
void ui_draw_text_box(int x, int y, int w, int h) { TRACE_ONLY(RS_UI_CORE_UI_DRAW_TEXT_BOX, cpp_ui_draw_text_box(x, y, w, h)); }
void ui_choice_popup_draw() { TRACE_ONLY(RS_UI_CORE_UI_CHOICE_POPUP_DRAW, cpp_ui_choice_popup_draw()); }
void ui_message_box_draw() { TRACE_ONLY(RS_UI_CORE_UI_MESSAGE_BOX_DRAW, cpp_ui_message_box_draw()); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { TRACE_ONLY(RS_UI_CORE_UI_BITMAP_SCALED, cpp_ui_bitmap_scaled(bm, x, y, mode)); }
void game_draw_leader_marker() { TRACE_ONLY(RS_UI_CORE_GAME_DRAW_LEADER_MARKER, cpp_game_draw_leader_marker()); }
void options_draw_version() { TRACE_ONLY(RS_UI_CORE_OPTIONS_DRAW_VERSION, cpp_options_draw_version()); }
void cutscene_draw_loading() { TRACE_ONLY(RS_UI_CORE_CUTSCENE_DRAW_LOADING, cpp_cutscene_draw_loading()); }
void cutscene_begin_loading(int total) { TRACE_ONLY(RS_UI_CORE_CUTSCENE_BEGIN_LOADING, cpp_cutscene_begin_loading(total)); }
void cutscene_loading_finish() { TRACE_ONLY(RS_UI_CORE_CUTSCENE_LOADING_FINISH, cpp_cutscene_loading_finish()); }
void cmd_show_ui() { TRACE_ONLY(RS_UI_CORE_CMD_SHOW_UI, cpp_cmd_show_ui()); }

// The compared functions.
int new_icam_find(void *table, const char *name)
{
    RG_NESTED(&M, RS_UI_CORE_NEW_ICAM_FIND, cpp_new_icam_find(table, name));
    COMPARE_PURE(int, RS_UI_CORE_NEW_ICAM_FIND, rs_ui_core_new_icam_find(table, name), cpp_new_icam_find(table, name));
}
void new_icam_get(void *table, const char *name, matrix *orient, vector3 *pos)
{
    RG_NESTED(&M, RS_UI_CORE_NEW_ICAM_GET, cpp_new_icam_get(table, name, orient, pos));
    COMPARE_VOID(RS_UI_CORE_NEW_ICAM_GET, (rg_snap_add(&snap, "orient", orient, sizeof *orient), rg_snap_add(&snap, "pos", pos, sizeof *pos)),
                 rs_ui_core_new_icam_get(table, name, orient, pos), cpp_new_icam_get(table, name, orient, pos));
}
void ui_tooltip_hide_on_mouse_activity(int key)
{
    RG_NESTED(&M, RS_UI_CORE_UI_TOOLTIP_HIDE_ON_MOUSE_ACTIVITY, cpp_ui_tooltip_hide_on_mouse_activity(key));
    COMPARE_VOID(RS_UI_CORE_UI_TOOLTIP_HIDE_ON_MOUSE_ACTIVITY, NOSNAP, rs_ui_core_ui_tooltip_hide_on_mouse_activity(key),
                 cpp_ui_tooltip_hide_on_mouse_activity(key));
}
void interface_pulse_update(float frametime)
{
    RG_NESTED(&M, RS_UI_CORE_INTERFACE_PULSE_UPDATE, cpp_interface_pulse_update(frametime));
    COMPARE_VOID(RS_UI_CORE_INTERFACE_PULSE_UPDATE, NOSNAP, rs_ui_core_interface_pulse_update(frametime),
                 cpp_interface_pulse_update(frametime));
}
void ui_model_lights_reset()
{
    RG_NESTED(&M, RS_UI_CORE_UI_MODEL_LIGHTS_RESET, cpp_ui_model_lights_reset());
    COMPARE_VOID(RS_UI_CORE_UI_MODEL_LIGHTS_RESET, NOSNAP, rs_ui_core_ui_model_lights_reset(), cpp_ui_model_lights_reset());
}
int interface_get_screen()
{
    RG_NESTED(&M, RS_UI_CORE_INTERFACE_GET_SCREEN, cpp_interface_get_screen());
    COMPARE_PURE(int, RS_UI_CORE_INTERFACE_GET_SCREEN, rs_ui_core_interface_get_screen(), cpp_interface_get_screen());
}
bool interface_screen_is_fullscreen()
{
    RG_NESTED(&M, RS_UI_CORE_INTERFACE_SCREEN_IS_FULLSCREEN, cpp_interface_screen_is_fullscreen());
    COMPARE_PURE(bool, RS_UI_CORE_INTERFACE_SCREEN_IS_FULLSCREEN, rs_ui_core_interface_screen_is_fullscreen(),
                 cpp_interface_screen_is_fullscreen());
}
bool interface_mouse_over_panel()
{
    RG_NESTED(&M, RS_UI_CORE_INTERFACE_MOUSE_OVER_PANEL, cpp_interface_mouse_over_panel());
    COMPARE_PURE(bool, RS_UI_CORE_INTERFACE_MOUSE_OVER_PANEL, rs_ui_core_interface_mouse_over_panel(),
                 cpp_interface_mouse_over_panel());
}
Character *party_find_next_member(bool skip_summon)
{
    RG_NESTED(&M, RS_UI_CORE_PARTY_FIND_NEXT_MEMBER, cpp_party_find_next_member(skip_summon));
    COMPARE_PURE(Character *, RS_UI_CORE_PARTY_FIND_NEXT_MEMBER, rs_ui_core_party_find_next_member(skip_summon),
                 cpp_party_find_next_member(skip_summon));
}
Character *party_find_prev_member(bool skip_summon)
{
    RG_NESTED(&M, RS_UI_CORE_PARTY_FIND_PREV_MEMBER, cpp_party_find_prev_member(skip_summon));
    COMPARE_PURE(Character *, RS_UI_CORE_PARTY_FIND_PREV_MEMBER, rs_ui_core_party_find_prev_member(skip_summon),
                 cpp_party_find_prev_member(skip_summon));
}
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    RG_NESTED(&M, RS_UI_CORE_POINT_IN_RECT, cpp_point_in_rect(px, py, x, y, w, h));
    COMPARE_PURE(bool, RS_UI_CORE_POINT_IN_RECT, rs_ui_core_point_in_rect(px, py, x, y, w, h), cpp_point_in_rect(px, py, x, y, w, h));
}
float ui_get_scale()
{
    RG_NESTED(&M, RS_UI_CORE_UI_GET_SCALE, cpp_ui_get_scale());
    rg_check k;
    rg_begin(&k, &M, RS_UI_CORE_UI_GET_SCALE);
    float r = rs_ui_core_ui_get_scale();
    M.cpp[RS_UI_CORE_UI_GET_SCALE]++;
    float v = cpp_ui_get_scale();
    rg_ck_f(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
void ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c)
{
    RG_NESTED(&M, RS_UI_CORE_UI_CHOICE_POPUP_SHOW, cpp_ui_choice_popup_show(title, x, y, num, items, a, b, c));
    COMPARE_VOID(RS_UI_CORE_UI_CHOICE_POPUP_SHOW, NOSNAP, rs_ui_core_ui_choice_popup_show(title, x, y, num, items, a, b, c),
                 cpp_ui_choice_popup_show(title, x, y, num, items, a, b, c));
}
void ClearFrameFlag5bd77c()
{
    RG_NESTED(&M, RS_UI_CORE_CLEAR_FRAME_FLAG_5BD77C, cpp_ClearFrameFlag5bd77c());
    COMPARE_VOID(RS_UI_CORE_CLEAR_FRAME_FLAG_5BD77C, NOSNAP, rs_ui_core_clear_frame_flag_5bd77c(), cpp_ClearFrameFlag5bd77c());
}
int ui_choice_popup_frame(int key)
{
    RG_NESTED(&M, RS_UI_CORE_UI_CHOICE_POPUP_FRAME, cpp_ui_choice_popup_frame(key));
    COMPARE_RET(int, RS_UI_CORE_UI_CHOICE_POPUP_FRAME, NOSNAP, rs_ui_core_ui_choice_popup_frame(key), cpp_ui_choice_popup_frame(key));
}
int ui_choice_popup_handle_click(int key)
{
    RG_NESTED(&M, RS_UI_CORE_UI_CHOICE_POPUP_HANDLE_CLICK, cpp_ui_choice_popup_handle_click(key));
    COMPARE_RET(int, RS_UI_CORE_UI_CHOICE_POPUP_HANDLE_CLICK, NOSNAP, rs_ui_core_ui_choice_popup_handle_click(key),
                cpp_ui_choice_popup_handle_click(key));
}
int ui_choice_popup_hit_test()
{
    RG_NESTED(&M, RS_UI_CORE_UI_CHOICE_POPUP_HIT_TEST, cpp_ui_choice_popup_hit_test());
    COMPARE_PURE(int, RS_UI_CORE_UI_CHOICE_POPUP_HIT_TEST, rs_ui_core_ui_choice_popup_hit_test(), cpp_ui_choice_popup_hit_test());
}
int ui_choice_popup_update_buttons()
{
    RG_NESTED(&M, RS_UI_CORE_UI_CHOICE_POPUP_UPDATE_BUTTONS, cpp_ui_choice_popup_update_buttons());
    COMPARE_RET(int, RS_UI_CORE_UI_CHOICE_POPUP_UPDATE_BUTTONS, NOSNAP, rs_ui_core_ui_choice_popup_update_buttons(),
                cpp_ui_choice_popup_update_buttons());
}
int ui_choice_popup_wait_release()
{
    RG_NESTED(&M, RS_UI_CORE_UI_CHOICE_POPUP_WAIT_RELEASE, cpp_ui_choice_popup_wait_release());
    COMPARE_RET(int, RS_UI_CORE_UI_CHOICE_POPUP_WAIT_RELEASE, NOSNAP, rs_ui_core_ui_choice_popup_wait_release(),
                cpp_ui_choice_popup_wait_release());
}
bool ui_choice_popup_is_active()
{
    RG_NESTED(&M, RS_UI_CORE_UI_CHOICE_POPUP_IS_ACTIVE, cpp_ui_choice_popup_is_active());
    COMPARE_PURE(bool, RS_UI_CORE_UI_CHOICE_POPUP_IS_ACTIVE, rs_ui_core_ui_choice_popup_is_active(), cpp_ui_choice_popup_is_active());
}
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    RG_NESTED(&M, RS_UI_CORE_UI_MESSAGE_BOX_SHOW, cpp_ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags));
    // It would close a side panel (interface_set_screen) or stop the player: trace-only.
    if (interface_cur_screen == 3 || interface_cur_screen == 5 || interface_cur_screen == 6 || interface_cur_screen == 19
        || ((game_flags & GF_MULTIPLAYER) && gameseq_get_state() == 4))
        TRACE_ONLY(RS_UI_CORE_UI_MESSAGE_BOX_SHOW, cpp_ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags));
    COMPARE_VOID(RS_UI_CORE_UI_MESSAGE_BOX_SHOW, NOSNAP,
                 rs_ui_core_ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags),
                 cpp_ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags));
}
void ClearFrameFlag5bd504()
{
    RG_NESTED(&M, RS_UI_CORE_CLEAR_FRAME_FLAG_5BD504, cpp_ClearFrameFlag5bd504());
    COMPARE_VOID(RS_UI_CORE_CLEAR_FRAME_FLAG_5BD504, NOSNAP, rs_ui_core_clear_frame_flag_5bd504(), cpp_ClearFrameFlag5bd504());
}
bool ui_message_box_frame(int key)
{
    RG_NESTED(&M, RS_UI_CORE_UI_MESSAGE_BOX_FRAME, cpp_ui_message_box_frame(key));
    // The callback would run (mouse mode 1, button up, the pressed button still under the cursor): trace-only.
    if ((ui_message_box_flags & 0x80000000u) && ui_message_box_callback && ui_message_box_mouse_mode == 1
        && !mouse_is_down(0) && ui_message_box.hover_button >= 0 && cpp_ui_message_box_hit_test() == ui_message_box.hover_button)
        TRACE_ONLY(RS_UI_CORE_UI_MESSAGE_BOX_FRAME, cpp_ui_message_box_frame(key));
    COMPARE_RET(bool, RS_UI_CORE_UI_MESSAGE_BOX_FRAME, NOSNAP, rs_ui_core_ui_message_box_frame(key), cpp_ui_message_box_frame(key));
}
int ui_message_box_handle_click(int key)
{
    RG_NESTED(&M, RS_UI_CORE_UI_MESSAGE_BOX_HANDLE_CLICK, cpp_ui_message_box_handle_click(key));
    COMPARE_RET(int, RS_UI_CORE_UI_MESSAGE_BOX_HANDLE_CLICK, NOSNAP, rs_ui_core_ui_message_box_handle_click(key),
                cpp_ui_message_box_handle_click(key));
}
int ui_message_box_hit_test()
{
    RG_NESTED(&M, RS_UI_CORE_UI_MESSAGE_BOX_HIT_TEST, cpp_ui_message_box_hit_test());
    COMPARE_PURE(int, RS_UI_CORE_UI_MESSAGE_BOX_HIT_TEST, rs_ui_core_ui_message_box_hit_test(), cpp_ui_message_box_hit_test());
}
int ui_message_box_update_buttons()
{
    RG_NESTED(&M, RS_UI_CORE_UI_MESSAGE_BOX_UPDATE_BUTTONS, cpp_ui_message_box_update_buttons());
    COMPARE_RET(int, RS_UI_CORE_UI_MESSAGE_BOX_UPDATE_BUTTONS, NOSNAP, rs_ui_core_ui_message_box_update_buttons(),
                cpp_ui_message_box_update_buttons());
}
bool ui_message_box_is_active()
{
    RG_NESTED(&M, RS_UI_CORE_UI_MESSAGE_BOX_IS_ACTIVE, cpp_ui_message_box_is_active());
    COMPARE_PURE(bool, RS_UI_CORE_UI_MESSAGE_BOX_IS_ACTIVE, rs_ui_core_ui_message_box_is_active(), cpp_ui_message_box_is_active());
}
void ui_clear_pick_overrides()
{
    RG_NESTED(&M, RS_UI_CORE_UI_CLEAR_PICK_OVERRIDES, cpp_ui_clear_pick_overrides());
    COMPARE_VOID(RS_UI_CORE_UI_CLEAR_PICK_OVERRIDES, NOSNAP, rs_ui_core_ui_clear_pick_overrides(), cpp_ui_clear_pick_overrides());
}
bool ui_get_pick_screen_override(float *x, float *y)
{
    RG_NESTED(&M, RS_UI_CORE_UI_GET_PICK_SCREEN_OVERRIDE, cpp_ui_get_pick_screen_override(x, y));
    COMPARE_RET(bool, RS_UI_CORE_UI_GET_PICK_SCREEN_OVERRIDE,
                (rg_snap_add(&snap, "x", x, sizeof *x), rg_snap_add(&snap, "y", y, sizeof *y)),
                rs_ui_core_ui_get_pick_screen_override(x, y), cpp_ui_get_pick_screen_override(x, y));
}
bool ui_get_pick_world_override(vector3 *pos)
{
    RG_NESTED(&M, RS_UI_CORE_UI_GET_PICK_WORLD_OVERRIDE, cpp_ui_get_pick_world_override(pos));
    COMPARE_RET(bool, RS_UI_CORE_UI_GET_PICK_WORLD_OVERRIDE, rg_snap_add(&snap, "pos", pos, sizeof *pos),
                rs_ui_core_ui_get_pick_world_override(pos), cpp_ui_get_pick_world_override(pos));
}
void ui_input_lock()
{
    RG_NESTED(&M, RS_UI_CORE_UI_INPUT_LOCK, cpp_ui_input_lock());
    COMPARE_VOID(RS_UI_CORE_UI_INPUT_LOCK, NOSNAP, rs_ui_core_ui_input_lock(), cpp_ui_input_lock());
}
void ui_input_unlock()
{
    RG_NESTED(&M, RS_UI_CORE_UI_INPUT_UNLOCK, cpp_ui_input_unlock());
    COMPARE_VOID(RS_UI_CORE_UI_INPUT_UNLOCK, NOSNAP, rs_ui_core_ui_input_unlock(), cpp_ui_input_unlock());
}
void ui_tooltip_set(int x, int y, int w, int h, const char *text)
{
    RG_NESTED(&M, RS_UI_CORE_UI_TOOLTIP_SET, cpp_ui_tooltip_set(x, y, w, h, text));
    COMPARE_VOID(RS_UI_CORE_UI_TOOLTIP_SET, NOSNAP, rs_ui_core_ui_tooltip_set(x, y, w, h, text), cpp_ui_tooltip_set(x, y, w, h, text));
}
void interface_start_input_delay()
{
    RG_NESTED(&M, RS_UI_CORE_INTERFACE_START_INPUT_DELAY, cpp_interface_start_input_delay());
    COMPARE_VOID(RS_UI_CORE_INTERFACE_START_INPUT_DELAY, NOSNAP, rs_ui_core_interface_start_input_delay(),
                 cpp_interface_start_input_delay());
}
bool interface_input_ready()
{
    RG_NESTED(&M, RS_UI_CORE_INTERFACE_INPUT_READY, cpp_interface_input_ready());
    COMPARE_PURE(bool, RS_UI_CORE_INTERFACE_INPUT_READY, rs_ui_core_interface_input_ready(), cpp_interface_input_ready());
}
void hud_show_message(const char *text)
{
    RG_NESTED(&M, RS_UI_CORE_HUD_SHOW_MESSAGE, cpp_hud_show_message(text));
    COMPARE_VOID(RS_UI_CORE_HUD_SHOW_MESSAGE, NOSNAP, rs_ui_core_hud_show_message(text), cpp_hud_show_message(text));
}
void hud_show_chain_message(const char *text)
{
    RG_NESTED(&M, RS_UI_CORE_HUD_SHOW_CHAIN_MESSAGE, cpp_hud_show_chain_message(text));
    COMPARE_VOID(RS_UI_CORE_HUD_SHOW_CHAIN_MESSAGE, NOSNAP, rs_ui_core_hud_show_chain_message(text), cpp_hud_show_chain_message(text));
}
void color_pulse_scale(float *r, float *g, float *b, float bias)
{
    RG_NESTED(&M, RS_UI_CORE_COLOR_PULSE_SCALE, cpp_color_pulse_scale(r, g, b, bias));
    COMPARE_VOID(RS_UI_CORE_COLOR_PULSE_SCALE,
                 (rg_snap_add(&snap, "r", r, 4), rg_snap_add(&snap, "g", g, 4), rg_snap_add(&snap, "b", b, 4)),
                 rs_ui_core_color_pulse_scale(r, g, b, bias), cpp_color_pulse_scale(r, g, b, bias));
}
void ui_apply_pulse_rgb(float *r, float *g, float *b, float offset)
{
    RG_NESTED(&M, RS_UI_CORE_UI_APPLY_PULSE_RGB, cpp_ui_apply_pulse_rgb(r, g, b, offset));
    COMPARE_VOID(RS_UI_CORE_UI_APPLY_PULSE_RGB,
                 (rg_snap_add(&snap, "r", r, 4), rg_snap_add(&snap, "g", g, 4), rg_snap_add(&snap, "b", b, 4)),
                 rs_ui_core_ui_apply_pulse_rgb(r, g, b, offset), cpp_ui_apply_pulse_rgb(r, g, b, offset));
}

#endif // RUST_UI_CORE_CHECK

#endif // RUST_UI_CORE_RETIRED
#endif // RUST_UI_CORE
