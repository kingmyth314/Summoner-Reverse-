// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module hud (screen 0, the in-game HUD:
// game/new_hud.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_HUD. Not original code. Notes:
// src/rust/notes/hud.md.
//
// The public names of the unit's 61 functions are defined here (the unit's own bodies are cpp_<name> under RUST_HUD,
// include/engine/rust/hud_rust.h). --rust: each forwards to the Rust export rs_hud_<name>. Check build (--rust-check),
// the outermost call only (the depth guard):
// - compared (snapshot of the unit's .bss, hud_target_mode, the world pick globals the unit writes, the tooltip and the
//   level-exit flags; Rust first, the snapshot written back, the C++, the results and the bytes compared; the game keeps
//   the C++'s): hud_leave, hud_portrait_set_state, hud_update_anim_time, hud_update_combat_buttons,
//   hud_interact_nearest, hud_draw_tooltips, hud_portrait_get_color, hud_get_panel_height, hud_mouse_in_panel,
//   hud_drag_icon_begin, hud_drag_icon_end, hud_mode_set_5, hud_mode_reset; and these when the call cannot act on the
//   world (predicted with the pure queries the functions call themselves):
//     hud_update_portraits when no portrait bitmap would be loaded; hud_confirm_level_exit when it returns before a
//     message box; hud_handle_keys with a key it does not handle and no middle click; hud_update_buttons,
//     hud_portraits_handle_click and hud_hot_buttons_handle_click when no release would act; hud_hot_buttons_drag
//     while the button is held; hud_death_timer_frame when it would not change the game state; hud_select_party_member
//     when it would return early; hud_key_h_cb with a button other than 0; hud_button_action and hud_portrait_action
//     with a button that is no case; hud_confirm_quit with no choice popup; hud_dead_clear_popups outside mode 6.
// - trace-only (they load bitmaps, open screens and message boxes, pause, save, play sounds, change the party or the
//   camera, or draw): every other call. Drawing functions are never run twice: the screen trace's draw hash and
//   GrTrace check them across builds. hud_draw_camera_mode and hud_draw_camera_forced_icon also move their timers
//   (mixed): trace-only, as drawing functions.
// No function of the unit draws a random number. Differences go to experimental.log ("rust hud: <name> differs ..."),
// with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_HUD
#ifndef RUST_HUD_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/hud.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stdio.h>
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/vfile/file.h"
#include "vsdk/localize/localize.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/gametarget.h"
#include "summoner/interface/interface.h"
#include "engine/gamesound/gamesound.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/spells/spells.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "summoner/interface/new_playmenu.h"
#include "summoner/interface/new_saveload.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_spell.h"
#include "summoner/interface/new_tutorial.h"
#include "summoner/interface/new_hud.h"
#include "engine/rust/hud_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // the unit's wrappers (gr_rect, gr_string, clip, screen size): keep it last

// The unit's .bss (no header declares them).
struct hud_portrait_slot_mirror {   // hud_portrait_slot (the unit asserts this layout under RUST_HUD)
    Character *character;
    int state;
    GameTimer timer;
    int species;
};
extern ui_button_state hud_buttons[62];
extern int hud_hot_button_used;
extern int hud_pause_bm;
extern int hud_shown_camera_mode;
extern int hud_hover_button;
extern hud_portrait_slot_mirror hud_portrait_slots[5] asm("hud_portrait_slots");
extern GameTimer hud_hot_button_timer;
extern int hud_flash_paused_bm;
extern GameTimer hud_death_timer;
extern GameTimer hud_camera_forced_timer;
extern int hud_drag_icon_x, hud_drag_icon_y, hud_drag_icon_w, hud_drag_icon_h;
extern unsigned int hud_drag_flags_word asm("hud_drag_flags");
extern int hud_hot_button_hover;
extern int hud_pause_frames;
extern int hud_mouse_mode;
extern int hud_flash_paused_frames;
extern int hud_portrait_count;
extern int hud_selected_portrait;
extern float hud_flash_paused_anim_time;
extern float hud_pause_anim_time;
extern GameTimer hud_camera_mode_timer;
// The tooltip (the interface core's .bss), written by ui_tooltip_set from hud_draw_tooltips.
extern int ui_tooltip_rect_x, ui_tooltip_rect_y, ui_tooltip_rect_w, ui_tooltip_rect_h;
extern int ui_tooltip_x, ui_tooltip_y, ui_tooltip_text_w, ui_tooltip_text_h;
extern char ui_tooltip_text[64];
// The unit's layout tables (external under RUST_HUD).
extern const int hud_hot_button_origin[3][2];
extern const int hud_hot_button_spacing[3][2];

static const char *const fn_names[RS_HUD_COUNT] = {
    "hud_load_bitmaps", "hud_init", "hud_leave", "hud_frame", "hud_update_portraits", "hud_portrait_set_state",
    "hud_update_anim_time", "hud_update_combat_buttons", "hud_confirm_level_exit", "hud_level_exit_step_back_thunk",
    "hud_level_exit_step_back", "hud_confirm_level_exit_cb", "hud_handle_keys", "hud_key_save",
    "hud_select_party_member", "hud_key_playmenu", "hud_key_help", "hud_key_pause", "hud_toggle_solo_mode",
    "hud_key_h_cb", "hud_key_automap", "hud_toggle_combat_mode", "hud_key_status", "hud_key_spells", "hud_key_journal",
    "hud_key_inventory", "hud_key_skills", "hud_interact_nearest", "quickload", "quicksave", "hud_key_camera",
    "hud_use_hot_button", "hud_draw_tooltips", "hud_update_buttons", "hud_button_action", "hud_portraits_handle_click",
    "hud_portrait_action", "hud_hot_buttons_handle_click", "hud_hot_buttons_drag", "hud_death_timer_frame",
    "hud_confirm_quit", "hud_confirm_quit_cb", "death_popup", "hud_draw", "hud_portrait_get_color",
    "hud_draw_camera_mode", "hud_draw_camera_forced_icon", "hud_draw_health_bars", "hud_draw_animated_icons",
    "hud_draw_hot_buttons", "draw_game_over", "mp_draw_loading_status", "hud_get_panel_height", "hud_mouse_in_panel",
    "hud_drag_icon_begin", "hud_drag_icon_end", "hud_drag_icon_draw", "hud_mode_set_5", "hud_party_dead",
    "hud_dead_clear_popups", "hud_mode_reset",
};
// 1 = compared (some only for the calls that cannot act: above).
static const unsigned char fn_checked[RS_HUD_COUNT] = {
    0, 0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0,
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 1, 0, 1, 1,
};
RG_COUNTERS(RS_HUD_COUNT);
RG_MODULE(M, "hud", RS_HUD_COUNT, fn_names, rs_hud_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_HUD_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_hud_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust hud: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_hud_level_loaded() {}

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

static_assert(sizeof(gr::Mode) == 4, "rust_hud: gr::Mode is one dword");
static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_bitmap_wrap_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}

extern "C" {
// The planted faults of the acceptance (link-build --define HUD_PLANT_STATE / HUD_PLANT_DRAW; never in a normal build):
// 1 = hud_pause_anim_time drifts by 0.001 per frame in rs_hud_update_anim_time (state), 2 = button 0 drawn one pixel
// to the right in rs_hud_draw (draw only). Read by hud.rs.
extern const int rs_hud_plant;
#if defined(HUD_PLANT_STATE)
const int rs_hud_plant = 1;
#elif defined(HUD_PLANT_DRAW)
const int rs_hud_plant = 2;
#else
const int rs_hud_plant = 0;
#endif

// The callbacks the Rust passes: the public names (the same pointers the C++ passes). `extern`: a const at namespace
// scope would otherwise have internal linkage (mainmenu.md, "Traps").
extern void (*const hud_cb_ptr_level_exit_step_back_thunk)(int);
extern void (*const hud_cb_ptr_confirm_level_exit_cb)(int);
extern void (*const hud_cb_ptr_key_h_cb)(int);
extern void (*const hud_cb_ptr_confirm_quit_cb)(int);
void (*const hud_cb_ptr_level_exit_step_back_thunk)(int) = hud_level_exit_step_back_thunk;
void (*const hud_cb_ptr_confirm_level_exit_cb)(int) = hud_confirm_level_exit_cb;
void (*const hud_cb_ptr_key_h_cb)(int) = hud_key_h_cb;
void (*const hud_cb_ptr_confirm_quit_cb)(int) = hud_confirm_quit_cb;

#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float hud_cb_ui_get_scale() { return ui_get_scale(); }
bool hud_cb_progress_update(int flags) { return progress_update(flags); }
int hud_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void hud_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
int hud_cb_bm_get_num_frames(int bm) { return bm_get_num_frames(bm, 0); }
void hud_cb_timer_set_timeout(int *t, int ms) { ((GameTimer *)t)->SetTimeout(ms); }
void hud_cb_timer_invalidate(int *t) { ((GameTimer *)t)->invalidate(); }
bool hud_cb_timer_valid(int *t) { return ((GameTimer *)t)->valid(); }
bool hud_cb_timer_elapsed(int *t) { return ((GameTimer *)t)->elapsed(); }
int hud_cb_timer_remaining(int *t) { return ((GameTimer *)t)->GetRemainingTime(); }
void hud_cb_statscreen_refresh_anim(void *c) { statscreen_refresh_anim((Character *)c); }
bool hud_cb_tutorial_frame(int key) { return tutorial_frame(key); }
void hud_cb_tutorial_draw() { tutorial_draw(); }
int hud_cb_interface_get_screen() { return interface_get_screen(); }
void hud_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
bool hud_cb_interface_input_ready() { return interface_input_ready(); }
void *hud_cb_cur_character() { return cur_character; }
void *hud_cb_cur_summon() { return cur_summon; }
void *hud_cb_living_from_handle(int handle) { return living_from_handle(handle); }
void *hud_cb_player_from_handle(int handle) { return player_from_handle(handle); }
unsigned hud_cb_char_flags(void *c) { return ((Character *)c)->flags; }
unsigned hud_cb_obj_flags(void *o) { return ((obj *)o)->obj_flags; }
int hud_cb_obj_type(void *o) { return ((obj *)o)->type; }
int hud_cb_obj_handle(void *o) { return ((Character *)o)->handle; }
void *hud_cb_obj_next(void *o) { return ((obj *)o)->next; }
float *hud_cb_obj_pos(void *o) { return &((obj *)o)->pos.x; }
void *hud_cb_obj_list_head() { return &obj_active_list; }
int hud_cb_char_species(void *c) { return ((Character *)c)->info->species; }
float hud_cb_char_hp(void *c) { return ((Character *)c)->hp; }
int hud_cb_char_ap(void *c) { return ((Character *)c)->ap; }
int hud_cb_char_get_max_stat(void *c, int i) { return CHAR_M((Character *)c)->get_max_stat(i); }
void *hud_cb_char_get_current_move(void *c) { return CHAR_HM((Character *)c)->get_current_move(); }
void hud_cb_char_get_display_name(void *c, char *out) { CHAR_HM((Character *)c)->get_display_name(out); }
#endif
// hud_level_exit_step_back after its first store: each statement reloads cur_character, as the C++.
void hud_cb_char_step_back()
{
    cur_character->last_pos = level_exit_return_pos;
    cur_character->pos = level_exit_return_pos;
    CHAR_HM(cur_character)->set_6ac(0);
    CHAR_HM(cur_character)->set_locomotion_speed(0);
    CHARINST_HM(cur_character)->clear_action_anims();
    CHARINST_HM(cur_character)->clear_state_anims();
    CHAR_HM(cur_character)->update_locomotion_anim();
    AI_HM(cur_character)->goals_clear();
    AI_HM(cur_character)->go_idle();
}
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool hud_cb_ai_is_mode(void *c, int a, int b) { return AI_HM((Character *)c)->is_mode(a, b); }
int hud_cb_ai_get_mode(void *c) { return AI_HM((Character *)c)->get_mode(); }
bool hud_cb_ai_is_combat_e_or_sneak_attack(void *c) { return AI_HM((Character *)c)->is_combat_e_or_sneak_attack(); }
bool hud_cb_item_is_in_view(void *o) { return ((item_obj *)o)->is_in_view(); }
bool hud_cb_character_is_locally_controlled(void *c) { return character_is_locally_controlled((Character *)c); }
void *hud_cb_party_head() { return &party_list; }
void *hud_cb_player_next(void *p) { return ((Player *)p)->next; }
int hud_cb_player_handle(void *p) { return ((Player *)p)->handle; }
unsigned hud_cb_player_flags(void *p) { return ((Player *)p)->flags; }
int hud_cb_player_skill_points(void *p) { return ((Player *)p)->skill_points; }
void *hud_cb_player_mp_owner(void *p) { return ((Player *)p)->mp_owner; }
void *hud_cb_mp_local_player() { return mp_local_player; }
unsigned hud_cb_mp_player_flags(void *mp) { return ((mp_player *)mp)->flags; }
int hud_cb_mp_player_state(void *mp) { return MP_PLAYER_STATE((mp_player *)mp); }
int hud_cb_mp_player_id(void *mp) { return MP_PLAYER_ID((mp_player *)mp); }
const char *hud_cb_mp_player_name(void *mp) { return MP_PLAYER_NAME((mp_player *)mp); }
int hud_cb_mp_netgame_state() { return mp_netgame_state; }
#endif
void hud_cb_mp_remove_player(void *mp, int reason) { mp_remove_player((mp_player *)mp, reason); }
void hud_cb_mp_respawn_and_notify(int id) { mp_respawn_and_notify(id); }
void hud_cb_mp_player_disconnected(int reason, bool quit) { mp_player_disconnected(reason, quit); }
bool hud_cb_hot_button_get(int *kind, int *id, int member, int slot) { return SAVEGAME_HM->hot_button_get(kind, id, member, slot); }
void hud_cb_hot_button_set(int kind, int id, int member, int slot) { SAVEGAME_HM->hot_button_set(kind, id, member, slot); }
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void hud_cb_hot_button_clear(int member, int slot) { SAVEGAME_HM->hot_button_clear(member, slot); }
bool hud_cb_skill_is_usable(int id, void *c) { return skill_is_usable(id, (Character *)c); }
bool hud_cb_skill_is_available(int id, void *c) { return skill_is_available(id, (Character *)c); }
bool hud_cb_character_can_cast_now(void *c) { return character_can_cast_now((Character *)c); }
bool hud_cb_spell_is_usable(int id, void *c, bool b) { return spell_is_usable(id, (Character *)c, b); }
bool hud_cb_character_use_skill(int id, void *target, void *c) { return character_use_skill(id, target, (Character *)c); }
void hud_cb_character_cast_spell(int id, void *c) { character_cast_spell(id, (Character *)c); }
char **hud_cb_skill_name_slot(int id) { return skill_table[id].name; }
char **hud_cb_spell_name_slot(int id) { return spell_display_names[id]; }
int hud_cb_game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    return game_play_sound(handle, volume, pan, unused, group);
}
bool hud_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
bool hud_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool hud_cb_mouse_is_down(int button) { return mouse_is_down(button); }
void hud_cb_ui_tooltip_set(int x, int y, int w, int h, const char *text) { ui_tooltip_set(x, y, w, h, text); }
bool hud_cb_ui_message_box_is_active() { return ui_message_box_is_active(); }
void hud_cb_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                                void (*callback)(int), int flags)
{
    ui_message_box_show(title, text, x, y, num_buttons, buttons, callback, flags);
}
bool hud_cb_ui_choice_popup_is_active() { return ui_choice_popup_is_active(); }
int hud_cb_ui_choice_popup_frame(int key) { return ui_choice_popup_frame(key); }
void hud_cb_ui_choice_popup_show(const char *title, int x, int y, int n, char **items, int a, int b, int c)
{
    ui_choice_popup_show(title, x, y, n, items, a, b, c);
}
void hud_cb_ui_choice_popup_draw() { ui_choice_popup_draw(); }
void hud_cb_party_cycle(int dir) { party_cycle(dir); }
void hud_cb_party_toggle_hold() { party_toggle_hold(); }
void hud_cb_party_select_member(void *p) { party_select_member((Player *)p); }
bool hud_cb_solo_confirm() { return config_solo_confirm; }
void hud_cb_combat_mode_set(bool on) { combat_mode_set(on); }
bool hud_cb_game_is_paused() { return game_is_paused(); }
void hud_cb_game_pause(int a, int b) { game_pause(a, b); }
void hud_cb_game_unpause() { game_unpause(); }
#endif
// hud_key_pause's request record: only the type is written (the C++ leaves the other two words unwritten; only a
// multiplayer client sends it).
void hud_cb_ai_service_request(int type)
{
    ai_service_req req;
    req.type = type;
    ai_service_request(&req);
}
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int hud_cb_level_script_find(const char *trigger) { return level_script_find(trigger); }
void hud_cb_level_format_display_name(char *out, int level) { level_format_display_name(out, level); }
int hud_cb_level_table_find_id(int level) { return level_table_find_id(level); }
const char *hud_cb_level_table_display_name(int i) { return level_table_display_name(i); }
#endif
int hud_cb_sprintf_s(char *out, const char *f, const char *s) { return sprintf(out, f, s); }
int hud_cb_sprintf_sis(char *out, const char *f, const char *a, int i, const char *b) { return sprintf(out, f, a, i, b); }
int hud_cb_sprintf_s4i(char *out, const char *f, const char *s, int a, int b, int c, int d)
{
    return sprintf(out, f, s, a, b, c, d);
}
int hud_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int hud_cb_savegame_location_allowed() { return savegame_location_allowed(); }
void hud_cb_open_saveload_screen() { open_saveload_screen(); }
#endif
bool hud_cb_savegame_read_info(const char *name, char *level_file, char *level_name, int *a, float *b, char *desc)
{
    return SAVEGAME_HM->read_info(name, level_file, level_name, a, b, desc, 0) != 0;
}
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void hud_cb_savegame_set_pending_load(const char *name, int n) { SAVEGAME_HM->set_pending_load(name, n); }
void hud_cb_game_change_level(const char *level_file, char *level_name) { game_change_level(level_file, level_name); }
#endif
// quicksave's count of the savegames: the list filled, counted and freed as the C++ does it.
int hud_cb_quicksave_count_files()
{
    file_entry files;
    file_entry *e;
    int count;

    file_find_files(&files, path_savegame, "*.sav", 0, 0);
    count = 0;
    for (e = files.next; e != (file_entry *)&files; e = e->next)
        count++;
    while (files.next != (file_entry *)&files) {
        files.prev = files.next;
        files.next = files.prev->next;
        delete files.prev;
    }
    files.next = (file_entry *)&files;
    files.prev = (file_entry *)&files;
    return count;
}
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void hud_cb_saveload_capture_thumbnail() { saveload_capture_thumbnail(); }
void hud_cb_conversation_save_state() { conversation_db.save_state(); }
#endif
bool hud_cb_savegame_write(const char *name, int n, const char *desc) { return SAVEGAME_HM->write(name, n, desc) != 0; }
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void hud_cb_hud_show_message(const char *msg) { hud_show_message(msg); }
void hud_cb_camera_cycle_mode() { CAMERA_HM->cycle_mode(); }
int hud_cb_camera_mode() { return game_camera.mode; }
int hud_cb_camera_prev_mode() { return game_camera.prev_mode; }
#endif
bool hud_cb_camera_high_view_suppressed() { return game_camera.high_view_suppressed != 0; }
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int hud_cb_num_lobjs() { return num_lobjs; }
void *hud_cb_lobj(int i) { return &lobjs[i]; }
unsigned hud_cb_lobj_flags(void *l) { return ((lobj *)l)->flags; }
float *hud_cb_lobj_centre(void *l) { return &((lobj *)l)->centre.x; }
float *hud_cb_lobj_pos(void *l) { return &((lobj *)l)->pos.x; }
float *hud_cb_lobj_bbox_min(void *l) { return &((lobj *)l)->bbox_min.x; }
float *hud_cb_lobj_bbox_max(void *l) { return &((lobj *)l)->bbox_max.x; }
void hud_cb_lobj_get_bbox(int i, float *mins, float *maxs) { lobj_get_bbox(i, (vector3 *)mins, (vector3 *)maxs); }
bool hud_cb_gr_cull_bounding_box(float *mins, float *maxs) { return gr_cull_bounding_box((vector3 *)mins, (vector3 *)maxs); }
bool hud_cb_door_in_use_range(void *c, void *l) { return door_in_use_range((Character *)c, (lobj *)l); }
int hud_cb_lc_entry_count() { return lc_entry_count; }
void *hud_cb_lc_object(int i) { return lc_entries[i].object; }
unsigned hud_cb_lc_flags(int i) { return lc_entries[i].flags; }
int hud_cb_lc_gold(int i) { return lc_entries[i].gold; }
void hud_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
void hud_cb_clear_frame_flag_5bd77c() { ClearFrameFlag5bd77c(); }
void hud_cb_clear_frame_flag_5bd504() { ClearFrameFlag5bd504(); }
#endif
// The drawing calls: the names below are the unit's (experimental/ui_shift.h maps them to the ui_* wrappers).
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void hud_cb_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void hud_cb_gr_set_clip(int x, int y, int w, int h) { gr__set_clip(x, y, w, h); }
int hud_cb_gr_screen_width() { return gr_screen_width(); }
int hud_cb_gr_screen_height() { return gr_screen_height(); }
void hud_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void hud_cb_gr_set_color_ptr(void *c) { gr_set_color_ptr((Color *)c); }
#endif
void hud_cb_color_ctor(unsigned char *c, int r, int g, int b, int a)
{
    Color k(r, g, b, a);
    memcpy(c, &k, sizeof k);
}
#ifndef RUST_HUD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void hud_cb_ui_bitmap_scaled(int bm, int x, int y, unsigned mode) { ui_bitmap_scaled(bm, x, y, mode_of(mode)); }
void hud_cb_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode)
{
    gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode));
}
void hud_cb_gr_rect(int x, int y, int w, int h, unsigned mode, float z) { gr_rect(x, y, w, h, mode_of(mode), z); }
void hud_cb_gr_string(int x, int y, const char *s, int font, unsigned mode) { gr_string(x, y, s, font, mode_of(mode)); }
void hud_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
int hud_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void hud_cb_gr_string_truncate_ellipsis(char *out, const char *s, int w, int font) { gr_string_truncate_ellipsis(out, s, w, font); }
void hud_cb_ui_draw_panel_frame(int x, int y, int w, int h) { ui_draw_panel_frame(x, y, w, h); }
void hud_cb_color_pulse_scale(float *r, float *g, float *b, float bias) { color_pulse_scale(r, g, b, bias); }
void hud_cb_ui_apply_pulse_rgb(float *r, float *g, float *b, float offset) { ui_apply_pulse_rgb(r, g, b, offset); }
char *hud_cb_localize_string_or_invalid(char **p) { return localize_string_or_invalid(p); }
#endif
}

static Color color_of(unsigned u)
{
    Color c;
    memcpy(&c, &u, sizeof c);
    return c;
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_HUD_CHECK

void hud_load_bitmaps() { rs_hud_load_bitmaps(); }
void hud_init() { rs_hud_init(); }
void hud_leave() { rs_hud_leave(); }
int hud_frame(int key) { return rs_hud_frame(key); }
void hud_update_portraits() { rs_hud_update_portraits(); }
void hud_portrait_set_state(int slot, int state) { rs_hud_portrait_set_state(slot, state); }
void hud_update_anim_time() { rs_hud_update_anim_time(); }
void hud_update_combat_buttons() { rs_hud_update_combat_buttons(); }
void hud_confirm_level_exit() { rs_hud_confirm_level_exit(); }
void hud_level_exit_step_back_thunk(int button) { rs_hud_level_exit_step_back_thunk(button); }
void hud_level_exit_step_back() { rs_hud_level_exit_step_back(); }
void hud_confirm_level_exit_cb(int button) { rs_hud_confirm_level_exit_cb(button); }
int hud_handle_keys(int key) { return rs_hud_handle_keys(key); }
void hud_key_save() { rs_hud_key_save(); }
void hud_select_party_member(int n) { rs_hud_select_party_member(n); }
void hud_key_playmenu() { rs_hud_key_playmenu(); }
void hud_key_help() { rs_hud_key_help(); }
void hud_key_pause() { rs_hud_key_pause(); }
void hud_toggle_solo_mode() { rs_hud_toggle_solo_mode(); }
void hud_key_h_cb(int button) { rs_hud_key_h_cb(button); }
void hud_key_automap() { rs_hud_key_automap(); }
void hud_toggle_combat_mode() { rs_hud_toggle_combat_mode(); }
void hud_key_status() { rs_hud_key_status(); }
void hud_key_spells() { rs_hud_key_spells(); }
void hud_key_journal() { rs_hud_key_journal(); }
void hud_key_inventory() { rs_hud_key_inventory(); }
void hud_key_skills() { rs_hud_key_skills(); }
void hud_interact_nearest() { rs_hud_interact_nearest(); }
void quickload() { rs_hud_quickload(); }
void quicksave() { rs_hud_quicksave(); }
void hud_key_camera() { rs_hud_key_camera(); }
void hud_use_hot_button(int slot) { rs_hud_use_hot_button(slot); }
void hud_draw_tooltips(int n, bool hot_button) { rs_hud_draw_tooltips(n, hot_button); }
void hud_update_buttons() { rs_hud_update_buttons(); }
void hud_button_action(int button) { rs_hud_button_action(button); }
void hud_portraits_handle_click() { rs_hud_portraits_handle_click(); }
void hud_portrait_action(int button) { rs_hud_portrait_action(button); }
void hud_hot_buttons_handle_click() { rs_hud_hot_buttons_handle_click(); }
void hud_hot_buttons_drag() { rs_hud_hot_buttons_drag(); }
int hud_death_timer_frame(int key) { return rs_hud_death_timer_frame(key); }
int hud_confirm_quit(int key) { return rs_hud_confirm_quit(key); }
void hud_confirm_quit_cb(int button) { rs_hud_confirm_quit_cb(button); }
void death_popup() { rs_hud_death_popup(); }
void hud_draw() { rs_hud_draw(); }
Color hud_portrait_get_color(int n) { return color_of(rs_hud_portrait_get_color(n)); }
void hud_draw_camera_mode() { rs_hud_draw_camera_mode(); }
void hud_draw_camera_forced_icon() { rs_hud_draw_camera_forced_icon(); }
void hud_draw_health_bars() { rs_hud_draw_health_bars(); }
void hud_draw_animated_icons() { rs_hud_draw_animated_icons(); }
void hud_draw_hot_buttons() { rs_hud_draw_hot_buttons(); }
void draw_game_over() { rs_hud_draw_game_over(); }
void mp_draw_loading_status() { rs_hud_mp_draw_loading_status(); }
int hud_get_panel_height() { return rs_hud_get_panel_height(); }
bool hud_mouse_in_panel(int x, int y) { return rs_hud_mouse_in_panel(x, y); }
void hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id) { rs_hud_drag_icon_begin(x, y, w, h, kind, id); }
void hud_drag_icon_end() { rs_hud_drag_icon_end(); }
void hud_drag_icon_draw() { rs_hud_drag_icon_draw(); }
void hud_mode_set_5() { rs_hud_mode_set_5(); }
void hud_party_dead() { rs_hud_party_dead(); }
void hud_dead_clear_popups() { rs_hud_dead_clear_popups(); }
void hud_mode_reset() { rs_hud_mode_reset(); }

#else

static rg_snapshot snap;

static void snap_unit()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, hud_buttons);
    RG_SNAP_VAR(&snap, hud_hot_button_used);
    RG_SNAP_VAR(&snap, hud_pause_bm);
    RG_SNAP_VAR(&snap, hud_shown_camera_mode);
    RG_SNAP_VAR(&snap, hud_hover_button);
    RG_SNAP_VAR(&snap, hud_portrait_slots);
    RG_SNAP_VAR(&snap, hud_hot_button_timer);
    RG_SNAP_VAR(&snap, hud_flash_paused_bm);
    RG_SNAP_VAR(&snap, hud_death_timer);
    RG_SNAP_VAR(&snap, hud_camera_forced_timer);
    RG_SNAP_VAR(&snap, hud_drag_icon_x);
    RG_SNAP_VAR(&snap, hud_drag_icon_y);
    RG_SNAP_VAR(&snap, hud_drag_icon_w);
    RG_SNAP_VAR(&snap, hud_drag_icon_h);
    RG_SNAP_VAR(&snap, hud_drag_flags_word);
    RG_SNAP_VAR(&snap, hud_hot_button_hover);
    RG_SNAP_VAR(&snap, hud_pause_frames);
    RG_SNAP_VAR(&snap, hud_mouse_mode);
    RG_SNAP_VAR(&snap, hud_flash_paused_frames);
    RG_SNAP_VAR(&snap, hud_portrait_count);
    RG_SNAP_VAR(&snap, hud_selected_portrait);
    RG_SNAP_VAR(&snap, hud_flash_paused_anim_time);
    RG_SNAP_VAR(&snap, hud_pause_anim_time);
    RG_SNAP_VAR(&snap, hud_camera_mode_timer);
    RG_SNAP_VAR(&snap, hud_target_mode);
    RG_SNAP_VAR(&snap, world_hover_portrait_character);
    RG_SNAP_VAR(&snap, world_pick_portrait_clicked);
    RG_SNAP_VAR(&snap, world_hover_object);
    RG_SNAP_VAR(&snap, world_interact_kind);
    RG_SNAP_VAR(&snap, world_interact_object);
    RG_SNAP_VAR(&snap, level_exit_trigger);
    RG_SNAP_VAR(&snap, game_frozen);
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
    rg_snap_save(&snap);
}

static void finish(rg_check *k)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// ---- The predictions (pure queries only) ----------------------------------------------------------------------------

// hud_update_portraits would load a portrait bitmap: a shown party member whose record holds another character.
static bool portraits_would_load()
{
    int n = 0;
    for (Player *p = party_list.next; p != &party_list; p = p->next) {
        Character *c = living_from_handle(p->handle);
        if (!c)
            continue;
        if (c->flags & 0x100) {
            if (AI_HM(c)->is_mode(6, -1))
                continue;
            if (!(c->obj_flags & 1))
                continue;
        }
        if (hud_portrait_slots[n].character != c)
            return true;
        n++;
    }
    return false;
}

// hud_confirm_level_exit returns before any message box.
static bool level_exit_returns_early()
{
    if ((game_flags & 0x40000) || !level_exit_trigger || game_frozen)
        return true;
    if ((game_flags & 2) && mp_local_player && !(mp_local_player->flags & 1))
        return true;
    return ui_message_box_is_active();
}

// The keys hud_handle_keys acts on (its switch), whatever the conditions inside.
static bool hud_key_handled(int key)
{
    switch (key) {
    case KEY_1: case KEY_1 + 1: case KEY_1 + 2: case KEY_1 + 3: case KEY_1 + 4: case KEY_6:
    case KEY_C: case KEY_H: case KEY_I: case KEY_M: case KEY_Q: case KEY_R: case KEY_S: case KEY_X: case KEY_TAB:
    case KEY_ENTER: case KEY_ESC: case KEY_F1: case KEY_SPACE: case KEY_NUMLOCK: case KEY_F2: case KEY_F3: case KEY_F4:
    case KEY_F5: case KEY_F6: case KEY_F7: case KEY_F8: case KEY_F9: case KEY_F12:
    case KEY_L | KEY_CTRLED: case KEY_S | KEY_CTRLED: case KEY_TAB | KEY_SHIFTED:
        return true;
    }
    return false;
}

// A release in mode 1 / 2 would run the button's action.
static bool release_would_act(int button)
{
    if (hud_hover_button < 0 || hud_hover_button >= 62)
        return false;
    if (mouse_is_down(button))
        return false;
    ui_button_state *b = &hud_buttons[hud_hover_button + 1];
    return (b->flags & 2) || point_in_rect(game_mouse_x, game_mouse_y, b->x, b->y, b->w, b->h);
}

static int member() { return hud_portrait_slots[hud_selected_portrait].species; }

// A release in mode 3 would use the hot button.
static bool hot_release_would_act()
{
    int kind, id;
    if (!SAVEGAME_HM->hot_button_get(&kind, &id, member(), hud_hot_button_hover))
        return false;
    if (mouse_is_down(0))
        return false;
    int s = hud_hot_button_hover, x, y;
    if (s < 3) {
        x = hud_hot_button_origin[resolution_index][0] + hud_hot_button_spacing[resolution_index][0] * s;
        y = hud_hot_button_origin[resolution_index][1];
    } else {
        x = hud_hot_button_origin[resolution_index][0] + hud_hot_button_spacing[resolution_index][0] * (s - 3);
        y = hud_hot_button_origin[resolution_index][1] + hud_hot_button_spacing[resolution_index][1];
    }
    return point_in_rect(game_mouse_x, game_mouse_y, x, y, hud_hot_button_size[resolution_index][0],
                         hud_hot_button_size[resolution_index][1]);
}

// hud_select_party_member would select (the C++'s early returns, in its order).
static bool select_would_act(int n)
{
    if (n < 0 || n >= hud_portrait_count)
        return false;
    Character *c = hud_portrait_slots[n].character;
    if (c->flags & 0x8a)
        return false;
    Player *p = player_from_handle(c->handle);
    if (!p)
        return false;
    if ((game_flags & 2) && (mp_player *)p->mp_owner != mp_local_player)
        return false;
    return true;
}

static bool death_timer_would_act(int key)
{
    if (!cur_character || CHAR_HM(cur_character)->get_current_move())
        return false;
    return hud_death_timer.valid() && hud_death_timer.elapsed() && key;
}

static bool button_is_case(int button)
{
    switch (button) {
    case 21: case 23: case 25: case 27: case 29: case 32: case 34: case 36: case 39: case 43: case 46: case 49: case 52:
    case 55: case 58: case 61:
        return true;
    }
    return false;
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
        rg_ck_i(&k, "result", (long long)r, (long long)v);                                                             \
        finish(&k);                                                                                                    \
        return v;                                                                                                      \
    } while (0)

// Trace-only: the C++ alone.
void hud_load_bitmaps() { TRACE_ONLY(RS_HUD_LOAD_BITMAPS, cpp_hud_load_bitmaps()); }
void hud_init() { TRACE_ONLY(RS_HUD_INIT, cpp_hud_init()); }
int hud_frame(int key) { TRACE_ONLY(RS_HUD_FRAME, cpp_hud_frame(key)); }
void hud_level_exit_step_back_thunk(int button) { TRACE_ONLY(RS_HUD_LEVEL_EXIT_STEP_BACK_THUNK, cpp_hud_level_exit_step_back_thunk(button)); }
void hud_level_exit_step_back() { TRACE_ONLY(RS_HUD_LEVEL_EXIT_STEP_BACK, cpp_hud_level_exit_step_back()); }
void hud_confirm_level_exit_cb(int button) { TRACE_ONLY(RS_HUD_CONFIRM_LEVEL_EXIT_CB, cpp_hud_confirm_level_exit_cb(button)); }
void hud_key_save() { TRACE_ONLY(RS_HUD_KEY_SAVE, cpp_hud_key_save()); }
void hud_key_playmenu() { TRACE_ONLY(RS_HUD_KEY_PLAYMENU, cpp_hud_key_playmenu()); }
void hud_key_help() { TRACE_ONLY(RS_HUD_KEY_HELP, cpp_hud_key_help()); }
void hud_key_pause() { TRACE_ONLY(RS_HUD_KEY_PAUSE, cpp_hud_key_pause()); }
void hud_toggle_solo_mode() { TRACE_ONLY(RS_HUD_TOGGLE_SOLO_MODE, cpp_hud_toggle_solo_mode()); }
void hud_key_automap() { TRACE_ONLY(RS_HUD_KEY_AUTOMAP, cpp_hud_key_automap()); }
void hud_toggle_combat_mode() { TRACE_ONLY(RS_HUD_TOGGLE_COMBAT_MODE, cpp_hud_toggle_combat_mode()); }
void hud_key_status() { TRACE_ONLY(RS_HUD_KEY_STATUS, cpp_hud_key_status()); }
void hud_key_spells() { TRACE_ONLY(RS_HUD_KEY_SPELLS, cpp_hud_key_spells()); }
void hud_key_journal() { TRACE_ONLY(RS_HUD_KEY_JOURNAL, cpp_hud_key_journal()); }
void hud_key_inventory() { TRACE_ONLY(RS_HUD_KEY_INVENTORY, cpp_hud_key_inventory()); }
void hud_key_skills() { TRACE_ONLY(RS_HUD_KEY_SKILLS, cpp_hud_key_skills()); }
void quickload() { TRACE_ONLY(RS_HUD_QUICKLOAD, cpp_quickload()); }
void quicksave() { TRACE_ONLY(RS_HUD_QUICKSAVE, cpp_quicksave()); }
void hud_key_camera() { TRACE_ONLY(RS_HUD_KEY_CAMERA, cpp_hud_key_camera()); }
void hud_use_hot_button(int slot) { TRACE_ONLY(RS_HUD_USE_HOT_BUTTON, cpp_hud_use_hot_button(slot)); }
void hud_confirm_quit_cb(int button) { TRACE_ONLY(RS_HUD_CONFIRM_QUIT_CB, cpp_hud_confirm_quit_cb(button)); }
void death_popup() { TRACE_ONLY(RS_HUD_DEATH_POPUP, cpp_death_popup()); }
void hud_draw() { TRACE_ONLY(RS_HUD_DRAW, cpp_hud_draw()); }
void hud_draw_camera_mode() { TRACE_ONLY(RS_HUD_DRAW_CAMERA_MODE, cpp_hud_draw_camera_mode()); }
void hud_draw_camera_forced_icon() { TRACE_ONLY(RS_HUD_DRAW_CAMERA_FORCED_ICON, cpp_hud_draw_camera_forced_icon()); }
void hud_draw_health_bars() { TRACE_ONLY(RS_HUD_DRAW_HEALTH_BARS, cpp_hud_draw_health_bars()); }
void hud_draw_animated_icons() { TRACE_ONLY(RS_HUD_DRAW_ANIMATED_ICONS, cpp_hud_draw_animated_icons()); }
void hud_draw_hot_buttons() { TRACE_ONLY(RS_HUD_DRAW_HOT_BUTTONS, cpp_hud_draw_hot_buttons()); }
void draw_game_over() { TRACE_ONLY(RS_HUD_DRAW_GAME_OVER, cpp_draw_game_over()); }
void mp_draw_loading_status() { TRACE_ONLY(RS_HUD_MP_DRAW_LOADING_STATUS, cpp_mp_draw_loading_status()); }
void hud_drag_icon_draw() { TRACE_ONLY(RS_HUD_DRAG_ICON_DRAW, cpp_hud_drag_icon_draw()); }
void hud_party_dead() { TRACE_ONLY(RS_HUD_PARTY_DEAD, cpp_hud_party_dead()); }

// Compared always.
void hud_leave()
{
    RG_NESTED(&M, RS_HUD_LEAVE, cpp_hud_leave());
    COMPARE_VOID(RS_HUD_LEAVE, rs_hud_leave(), cpp_hud_leave());
}
void hud_portrait_set_state(int slot, int state)
{
    RG_NESTED(&M, RS_HUD_PORTRAIT_SET_STATE, cpp_hud_portrait_set_state(slot, state));
    COMPARE_VOID(RS_HUD_PORTRAIT_SET_STATE, rs_hud_portrait_set_state(slot, state), cpp_hud_portrait_set_state(slot, state));
}
void hud_update_anim_time()
{
    RG_NESTED(&M, RS_HUD_UPDATE_ANIM_TIME, cpp_hud_update_anim_time());
    COMPARE_VOID(RS_HUD_UPDATE_ANIM_TIME, rs_hud_update_anim_time(), cpp_hud_update_anim_time());
}
void hud_update_combat_buttons()
{
    RG_NESTED(&M, RS_HUD_UPDATE_COMBAT_BUTTONS, cpp_hud_update_combat_buttons());
    COMPARE_VOID(RS_HUD_UPDATE_COMBAT_BUTTONS, rs_hud_update_combat_buttons(), cpp_hud_update_combat_buttons());
}
void hud_interact_nearest()
{
    RG_NESTED(&M, RS_HUD_INTERACT_NEAREST, cpp_hud_interact_nearest());
    COMPARE_VOID(RS_HUD_INTERACT_NEAREST, rs_hud_interact_nearest(), cpp_hud_interact_nearest());
}
void hud_draw_tooltips(int n, bool hot_button)
{
    RG_NESTED(&M, RS_HUD_DRAW_TOOLTIPS, cpp_hud_draw_tooltips(n, hot_button));
    COMPARE_VOID(RS_HUD_DRAW_TOOLTIPS, rs_hud_draw_tooltips(n, hot_button), cpp_hud_draw_tooltips(n, hot_button));
}
Color hud_portrait_get_color(int n)
{
    RG_NESTED(&M, RS_HUD_PORTRAIT_GET_COLOR, cpp_hud_portrait_get_color(n));
    rg_check k;
    rg_begin(&k, &M, RS_HUD_PORTRAIT_GET_COLOR);
    snap_unit();
    unsigned r = rs_hud_portrait_get_color(n);
    rg_snap_mid(&snap);
    M.cpp[RS_HUD_PORTRAIT_GET_COLOR]++;
    Color v = cpp_hud_portrait_get_color(n);
    unsigned vu;
    memcpy(&vu, &v, sizeof vu);
    rg_ck_i(&k, "colour", r, vu);
    finish(&k);
    return v;
}
int hud_get_panel_height()
{
    RG_NESTED(&M, RS_HUD_GET_PANEL_HEIGHT, cpp_hud_get_panel_height());
    COMPARE_RET(int, RS_HUD_GET_PANEL_HEIGHT, rs_hud_get_panel_height(), cpp_hud_get_panel_height());
}
bool hud_mouse_in_panel(int x, int y)
{
    RG_NESTED(&M, RS_HUD_MOUSE_IN_PANEL, cpp_hud_mouse_in_panel(x, y));
    COMPARE_RET(bool, RS_HUD_MOUSE_IN_PANEL, rs_hud_mouse_in_panel(x, y), cpp_hud_mouse_in_panel(x, y));
}
void hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id)
{
    RG_NESTED(&M, RS_HUD_DRAG_ICON_BEGIN, cpp_hud_drag_icon_begin(x, y, w, h, kind, id));
    COMPARE_VOID(RS_HUD_DRAG_ICON_BEGIN, rs_hud_drag_icon_begin(x, y, w, h, kind, id), cpp_hud_drag_icon_begin(x, y, w, h, kind, id));
}
void hud_drag_icon_end()
{
    RG_NESTED(&M, RS_HUD_DRAG_ICON_END, cpp_hud_drag_icon_end());
    COMPARE_VOID(RS_HUD_DRAG_ICON_END, rs_hud_drag_icon_end(), cpp_hud_drag_icon_end());
}
void hud_mode_set_5()
{
    RG_NESTED(&M, RS_HUD_MODE_SET_5, cpp_hud_mode_set_5());
    COMPARE_VOID(RS_HUD_MODE_SET_5, rs_hud_mode_set_5(), cpp_hud_mode_set_5());
}
void hud_mode_reset()
{
    RG_NESTED(&M, RS_HUD_MODE_RESET, cpp_hud_mode_reset());
    COMPARE_VOID(RS_HUD_MODE_RESET, rs_hud_mode_reset(), cpp_hud_mode_reset());
}

// Compared when the call cannot act.
void hud_update_portraits()
{
    RG_NESTED(&M, RS_HUD_UPDATE_PORTRAITS, cpp_hud_update_portraits());
    if (portraits_would_load())
        TRACE_ONLY(RS_HUD_UPDATE_PORTRAITS, cpp_hud_update_portraits());
    COMPARE_VOID(RS_HUD_UPDATE_PORTRAITS, rs_hud_update_portraits(), cpp_hud_update_portraits());
}
void hud_confirm_level_exit()
{
    RG_NESTED(&M, RS_HUD_CONFIRM_LEVEL_EXIT, cpp_hud_confirm_level_exit());
    if (!level_exit_returns_early())
        TRACE_ONLY(RS_HUD_CONFIRM_LEVEL_EXIT, cpp_hud_confirm_level_exit());
    COMPARE_VOID(RS_HUD_CONFIRM_LEVEL_EXIT, rs_hud_confirm_level_exit(), cpp_hud_confirm_level_exit());
}
int hud_handle_keys(int key)
{
    RG_NESTED(&M, RS_HUD_HANDLE_KEYS, cpp_hud_handle_keys(key));
    if (hud_key_handled(key) || mouse_was_pressed(2))
        TRACE_ONLY(RS_HUD_HANDLE_KEYS, cpp_hud_handle_keys(key));
    COMPARE_RET(int, RS_HUD_HANDLE_KEYS, rs_hud_handle_keys(key), cpp_hud_handle_keys(key));
}
void hud_update_buttons()
{
    RG_NESTED(&M, RS_HUD_UPDATE_BUTTONS, cpp_hud_update_buttons());
    if (release_would_act(0))
        TRACE_ONLY(RS_HUD_UPDATE_BUTTONS, cpp_hud_update_buttons());
    COMPARE_VOID(RS_HUD_UPDATE_BUTTONS, rs_hud_update_buttons(), cpp_hud_update_buttons());
}
void hud_portraits_handle_click()
{
    RG_NESTED(&M, RS_HUD_PORTRAITS_HANDLE_CLICK, cpp_hud_portraits_handle_click());
    if (release_would_act(1))
        TRACE_ONLY(RS_HUD_PORTRAITS_HANDLE_CLICK, cpp_hud_portraits_handle_click());
    COMPARE_VOID(RS_HUD_PORTRAITS_HANDLE_CLICK, rs_hud_portraits_handle_click(), cpp_hud_portraits_handle_click());
}
void hud_hot_buttons_handle_click()
{
    RG_NESTED(&M, RS_HUD_HOT_BUTTONS_HANDLE_CLICK, cpp_hud_hot_buttons_handle_click());
    if (hot_release_would_act())
        TRACE_ONLY(RS_HUD_HOT_BUTTONS_HANDLE_CLICK, cpp_hud_hot_buttons_handle_click());
    COMPARE_VOID(RS_HUD_HOT_BUTTONS_HANDLE_CLICK, rs_hud_hot_buttons_handle_click(), cpp_hud_hot_buttons_handle_click());
}
void hud_hot_buttons_drag()
{
    RG_NESTED(&M, RS_HUD_HOT_BUTTONS_DRAG, cpp_hud_hot_buttons_drag());
    if (!mouse_is_down(0))
        TRACE_ONLY(RS_HUD_HOT_BUTTONS_DRAG, cpp_hud_hot_buttons_drag());
    COMPARE_VOID(RS_HUD_HOT_BUTTONS_DRAG, rs_hud_hot_buttons_drag(), cpp_hud_hot_buttons_drag());
}
int hud_death_timer_frame(int key)
{
    RG_NESTED(&M, RS_HUD_DEATH_TIMER_FRAME, cpp_hud_death_timer_frame(key));
    if (death_timer_would_act(key))
        TRACE_ONLY(RS_HUD_DEATH_TIMER_FRAME, cpp_hud_death_timer_frame(key));
    COMPARE_RET(int, RS_HUD_DEATH_TIMER_FRAME, rs_hud_death_timer_frame(key), cpp_hud_death_timer_frame(key));
}
void hud_select_party_member(int n)
{
    RG_NESTED(&M, RS_HUD_SELECT_PARTY_MEMBER, cpp_hud_select_party_member(n));
    if (select_would_act(n))
        TRACE_ONLY(RS_HUD_SELECT_PARTY_MEMBER, cpp_hud_select_party_member(n));
    COMPARE_VOID(RS_HUD_SELECT_PARTY_MEMBER, rs_hud_select_party_member(n), cpp_hud_select_party_member(n));
}
void hud_key_h_cb(int button)
{
    RG_NESTED(&M, RS_HUD_KEY_H_CB, cpp_hud_key_h_cb(button));
    if (button == 0)
        TRACE_ONLY(RS_HUD_KEY_H_CB, cpp_hud_key_h_cb(button));
    COMPARE_VOID(RS_HUD_KEY_H_CB, rs_hud_key_h_cb(button), cpp_hud_key_h_cb(button));
}
void hud_button_action(int button)
{
    RG_NESTED(&M, RS_HUD_BUTTON_ACTION, cpp_hud_button_action(button));
    if (button_is_case(button))
        TRACE_ONLY(RS_HUD_BUTTON_ACTION, cpp_hud_button_action(button));
    COMPARE_VOID(RS_HUD_BUTTON_ACTION, rs_hud_button_action(button), cpp_hud_button_action(button));
}
void hud_portrait_action(int button)
{
    RG_NESTED(&M, RS_HUD_PORTRAIT_ACTION, cpp_hud_portrait_action(button));
    if (button_is_case(button) && button <= 29)
        TRACE_ONLY(RS_HUD_PORTRAIT_ACTION, cpp_hud_portrait_action(button));
    COMPARE_VOID(RS_HUD_PORTRAIT_ACTION, rs_hud_portrait_action(button), cpp_hud_portrait_action(button));
}
int hud_confirm_quit(int key)
{
    RG_NESTED(&M, RS_HUD_CONFIRM_QUIT, cpp_hud_confirm_quit(key));
    if (ui_choice_popup_is_active())
        TRACE_ONLY(RS_HUD_CONFIRM_QUIT, cpp_hud_confirm_quit(key));
    COMPARE_RET(int, RS_HUD_CONFIRM_QUIT, rs_hud_confirm_quit(key), cpp_hud_confirm_quit(key));
}
void hud_dead_clear_popups()
{
    RG_NESTED(&M, RS_HUD_DEAD_CLEAR_POPUPS, cpp_hud_dead_clear_popups());
    if (hud_mouse_mode == 6)
        TRACE_ONLY(RS_HUD_DEAD_CLEAR_POPUPS, cpp_hud_dead_clear_popups());
    COMPARE_VOID(RS_HUD_DEAD_CLEAR_POPUPS, rs_hud_dead_clear_popups(), cpp_hud_dead_clear_popups());
}

#endif // RUST_HUD_CHECK

#endif // RUST_HUD_RETIRED
#endif // RUST_HUD
