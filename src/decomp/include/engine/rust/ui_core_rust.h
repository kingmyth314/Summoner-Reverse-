// engine/rust/ui_core_rust.h - the Rust port, round 8, module ui_core (docs/future/rust-port.md,
// src/rust/notes/ui_core.md, 2026-12-17): the interface core also written in Rust (src/rust/pathfinding/src/ui_core.rs),
// for the 64-bit player build only. Not original source. Used only with RUST_UI_CORE (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//   - game/unnamed_interface_0x411270.cpp (0x411270-0x414d20): all 69 functions; the static initialisers stay C++;
//   - game/unnamed_icam_0x410760.cpp (0x410760-0x410ce6): new_icam_find, new_icam_get (new_icam_load stays C++: a
//     TextFile local with a destructor).
// With RUST_UI_CORE each ported function sits in a window that renames its definition to cpp_<name>; the calls inside
// the bodies keep the public names, which modern/rust_ui_core.cpp defines (forwarding to the Rust export
// rs_ui_core_<name>, or with RUST_UI_CORE_CHECK running both sides for the compared calls). The units' data stays
// C++'s; the Rust reads it by its plain names. Everything the Rust calls in other C++ goes through the extern "C" shims
// ui_core_cb_* of the glue.
#ifndef ENGINE_RUST_UI_CORE_RUST_H
#define ENGINE_RUST_UI_CORE_RUST_H

#include <stddef.h>
#include "summoner/interface/interface.h"

class Character;
struct vector3;

// The C++ reference bodies (the units compiled with RUST_UI_CORE).
int  cpp_new_icam_find(void *table, const char *name);
void cpp_new_icam_get(void *table, const char *name, matrix *orient, vector3 *pos);
void cpp_interface_init_global();
void cpp_interface_reset_state();
void cpp_interface_load_all();
int  cpp_interface_frame(int key);
void cpp_ui_tooltip_hide_on_mouse_activity(int key);
void cpp_interface_draw();
void cpp_ui_tooltip_draw();
void cpp_hud_draw_message();
void cpp_hud_draw_chain_message();
void cpp_interface_pulse_update(float frametime);
void cpp_interface_set_view_clip();
void cpp_ui_load_model_lights();
void cpp_ui_model_lights_reset();
void cpp_ui_3d_begin(vector3 *pos);
void cpp_ui_3d_end();
int  cpp_interface_get_screen();
void cpp_interface_set_screen(int id, void *arg);
bool cpp_interface_screen_is_fullscreen();
bool cpp_interface_mouse_over_panel();
void cpp_interface_refresh_cur_screen();
void cpp_statscreen_set_reduced_textures(int reduced);
void cpp_statscreen_refresh_anim(Character *c);
void cpp_statscreen_clone_instance(int loco_anim);
void cpp_statscreen_restore_instance();
Character *cpp_party_find_next_member(bool skip_summon);
Character *cpp_party_find_prev_member(bool skip_summon);
void cpp_statscreen_show_next_member(bool skip_summon);
void cpp_statscreen_show_prev_member(bool skip_summon);
int  cpp_party_cycle(int forward);
bool cpp_point_in_rect(int px, int py, int x, int y, int w, int h);
float cpp_ui_get_scale();
void cpp_ui_draw_panel_frame(int x, int y, int w, int h);
void cpp_ui_draw_text_box(int x, int y, int w, int h);
void cpp_ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c);
void cpp_ClearFrameFlag5bd77c();
int  cpp_ui_choice_popup_frame(int key);
int  cpp_ui_choice_popup_handle_click(int key);
int  cpp_ui_choice_popup_hit_test();
int  cpp_ui_choice_popup_update_buttons();
int  cpp_ui_choice_popup_wait_release();
void cpp_ui_choice_popup_draw();
bool cpp_ui_choice_popup_is_active();
void cpp_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                             void (*callback)(int), int flags);
void cpp_ClearFrameFlag5bd504();
bool cpp_ui_message_box_frame(int key);
int  cpp_ui_message_box_handle_click(int key);
int  cpp_ui_message_box_hit_test();
int  cpp_ui_message_box_update_buttons();
void cpp_ui_message_box_draw();
bool cpp_ui_message_box_is_active();
void cpp_ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode);
void cpp_ui_clear_pick_overrides();
bool cpp_ui_get_pick_screen_override(float *x, float *y);
bool cpp_ui_get_pick_world_override(vector3 *pos);
void cpp_game_draw_leader_marker();
void cpp_ui_input_lock();
void cpp_ui_input_unlock();
void cpp_options_draw_version();
void cpp_ui_tooltip_set(int x, int y, int w, int h, const char *text);
void cpp_interface_start_input_delay();
bool cpp_interface_input_ready();
void cpp_cutscene_draw_loading();
void cpp_cutscene_begin_loading(int total);
void cpp_cutscene_loading_finish();
void cpp_hud_show_message(const char *text);
void cpp_hud_show_chain_message(const char *text);
void cpp_color_pulse_scale(float *r, float *g, float *b, float bias);
void cpp_ui_apply_pulse_rgb(float *r, float *g, float *b, float offset);
void cpp_cmd_show_ui();

// The function slots of the counters (the order of ui_core.rs's C_* constants), then the two event slots.
enum {
    RS_UI_CORE_NEW_ICAM_FIND, RS_UI_CORE_NEW_ICAM_GET, RS_UI_CORE_INTERFACE_INIT_GLOBAL, RS_UI_CORE_INTERFACE_RESET_STATE,
    RS_UI_CORE_INTERFACE_LOAD_ALL, RS_UI_CORE_INTERFACE_FRAME, RS_UI_CORE_UI_TOOLTIP_HIDE_ON_MOUSE_ACTIVITY,
    RS_UI_CORE_INTERFACE_DRAW, RS_UI_CORE_UI_TOOLTIP_DRAW, RS_UI_CORE_HUD_DRAW_MESSAGE, RS_UI_CORE_HUD_DRAW_CHAIN_MESSAGE,
    RS_UI_CORE_INTERFACE_PULSE_UPDATE, RS_UI_CORE_INTERFACE_SET_VIEW_CLIP, RS_UI_CORE_UI_LOAD_MODEL_LIGHTS,
    RS_UI_CORE_UI_MODEL_LIGHTS_RESET, RS_UI_CORE_UI_3D_BEGIN, RS_UI_CORE_UI_3D_END, RS_UI_CORE_INTERFACE_GET_SCREEN,
    RS_UI_CORE_INTERFACE_SET_SCREEN, RS_UI_CORE_INTERFACE_SCREEN_IS_FULLSCREEN, RS_UI_CORE_INTERFACE_MOUSE_OVER_PANEL,
    RS_UI_CORE_INTERFACE_REFRESH_CUR_SCREEN, RS_UI_CORE_STATSCREEN_SET_REDUCED_TEXTURES, RS_UI_CORE_STATSCREEN_REFRESH_ANIM,
    RS_UI_CORE_STATSCREEN_CLONE_INSTANCE, RS_UI_CORE_STATSCREEN_RESTORE_INSTANCE, RS_UI_CORE_PARTY_FIND_NEXT_MEMBER,
    RS_UI_CORE_PARTY_FIND_PREV_MEMBER, RS_UI_CORE_STATSCREEN_SHOW_NEXT_MEMBER, RS_UI_CORE_STATSCREEN_SHOW_PREV_MEMBER,
    RS_UI_CORE_PARTY_CYCLE, RS_UI_CORE_POINT_IN_RECT, RS_UI_CORE_UI_GET_SCALE, RS_UI_CORE_UI_DRAW_PANEL_FRAME,
    RS_UI_CORE_UI_DRAW_TEXT_BOX, RS_UI_CORE_UI_CHOICE_POPUP_SHOW, RS_UI_CORE_CLEAR_FRAME_FLAG_5BD77C,
    RS_UI_CORE_UI_CHOICE_POPUP_FRAME, RS_UI_CORE_UI_CHOICE_POPUP_HANDLE_CLICK, RS_UI_CORE_UI_CHOICE_POPUP_HIT_TEST,
    RS_UI_CORE_UI_CHOICE_POPUP_UPDATE_BUTTONS, RS_UI_CORE_UI_CHOICE_POPUP_WAIT_RELEASE, RS_UI_CORE_UI_CHOICE_POPUP_DRAW,
    RS_UI_CORE_UI_CHOICE_POPUP_IS_ACTIVE, RS_UI_CORE_UI_MESSAGE_BOX_SHOW, RS_UI_CORE_CLEAR_FRAME_FLAG_5BD504,
    RS_UI_CORE_UI_MESSAGE_BOX_FRAME, RS_UI_CORE_UI_MESSAGE_BOX_HANDLE_CLICK, RS_UI_CORE_UI_MESSAGE_BOX_HIT_TEST,
    RS_UI_CORE_UI_MESSAGE_BOX_UPDATE_BUTTONS, RS_UI_CORE_UI_MESSAGE_BOX_DRAW, RS_UI_CORE_UI_MESSAGE_BOX_IS_ACTIVE,
    RS_UI_CORE_UI_BITMAP_SCALED, RS_UI_CORE_UI_CLEAR_PICK_OVERRIDES, RS_UI_CORE_UI_GET_PICK_SCREEN_OVERRIDE,
    RS_UI_CORE_UI_GET_PICK_WORLD_OVERRIDE, RS_UI_CORE_GAME_DRAW_LEADER_MARKER, RS_UI_CORE_UI_INPUT_LOCK,
    RS_UI_CORE_UI_INPUT_UNLOCK, RS_UI_CORE_OPTIONS_DRAW_VERSION, RS_UI_CORE_UI_TOOLTIP_SET,
    RS_UI_CORE_INTERFACE_START_INPUT_DELAY, RS_UI_CORE_INTERFACE_INPUT_READY, RS_UI_CORE_CUTSCENE_DRAW_LOADING,
    RS_UI_CORE_CUTSCENE_BEGIN_LOADING, RS_UI_CORE_CUTSCENE_LOADING_FINISH, RS_UI_CORE_HUD_SHOW_MESSAGE,
    RS_UI_CORE_HUD_SHOW_CHAIN_MESSAGE, RS_UI_CORE_COLOR_PULSE_SCALE, RS_UI_CORE_UI_APPLY_PULSE_RGB, RS_UI_CORE_CMD_SHOW_UI,
    RS_UI_CORE_FN_COUNT,
    RS_UI_CORE_EV_LINE_OVER = RS_UI_CORE_FN_COUNT, RS_UI_CORE_EV_LIGHTS_OVER,
    RS_UI_CORE_COUNT
};

extern "C" {
extern unsigned long long rs_ui_core_counters[RS_UI_CORE_COUNT];
extern unsigned rs_ui_core_plant;   // the planted faults (0 normally; UI_CORE_PLANT_STATE / UI_CORE_PLANT_DRAW)
int  rs_ui_core_new_icam_find(void *table, const char *name);
void rs_ui_core_new_icam_get(void *table, const char *name, matrix *orient, vector3 *pos);
void rs_ui_core_interface_init_global();
void rs_ui_core_interface_reset_state();
void rs_ui_core_interface_load_all();
int  rs_ui_core_interface_frame(int key);
void rs_ui_core_ui_tooltip_hide_on_mouse_activity(int key);
void rs_ui_core_interface_draw();
void rs_ui_core_ui_tooltip_draw();
void rs_ui_core_hud_draw_message();
void rs_ui_core_hud_draw_chain_message();
void rs_ui_core_interface_pulse_update(float frametime);
void rs_ui_core_interface_set_view_clip();
void rs_ui_core_ui_load_model_lights();
void rs_ui_core_ui_model_lights_reset();
void rs_ui_core_ui_3d_begin(vector3 *pos);
void rs_ui_core_ui_3d_end();
int  rs_ui_core_interface_get_screen();
void rs_ui_core_interface_set_screen(int id, void *arg);
bool rs_ui_core_interface_screen_is_fullscreen();
bool rs_ui_core_interface_mouse_over_panel();
void rs_ui_core_interface_refresh_cur_screen();
void rs_ui_core_statscreen_set_reduced_textures(int reduced);
void rs_ui_core_statscreen_refresh_anim(Character *c);
void rs_ui_core_statscreen_clone_instance(int loco_anim);
void rs_ui_core_statscreen_restore_instance();
Character *rs_ui_core_party_find_next_member(bool skip_summon);
Character *rs_ui_core_party_find_prev_member(bool skip_summon);
void rs_ui_core_statscreen_show_next_member(bool skip_summon);
void rs_ui_core_statscreen_show_prev_member(bool skip_summon);
int  rs_ui_core_party_cycle(int forward);
bool rs_ui_core_point_in_rect(int px, int py, int x, int y, int w, int h);
float rs_ui_core_ui_get_scale();
void rs_ui_core_ui_draw_panel_frame(int x, int y, int w, int h);
void rs_ui_core_ui_draw_text_box(int x, int y, int w, int h);
void rs_ui_core_ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c);
void rs_ui_core_clear_frame_flag_5bd77c();
int  rs_ui_core_ui_choice_popup_frame(int key);
int  rs_ui_core_ui_choice_popup_handle_click(int key);
int  rs_ui_core_ui_choice_popup_hit_test();
int  rs_ui_core_ui_choice_popup_update_buttons();
int  rs_ui_core_ui_choice_popup_wait_release();
void rs_ui_core_ui_choice_popup_draw();
bool rs_ui_core_ui_choice_popup_is_active();
void rs_ui_core_ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                                    void (*callback)(int), int flags);
void rs_ui_core_clear_frame_flag_5bd504();
bool rs_ui_core_ui_message_box_frame(int key);
int  rs_ui_core_ui_message_box_handle_click(int key);
int  rs_ui_core_ui_message_box_hit_test();
int  rs_ui_core_ui_message_box_update_buttons();
void rs_ui_core_ui_message_box_draw();
bool rs_ui_core_ui_message_box_is_active();
void rs_ui_core_ui_bitmap_scaled(int bm, int x, int y, unsigned mode);
void rs_ui_core_ui_clear_pick_overrides();
bool rs_ui_core_ui_get_pick_screen_override(float *x, float *y);
bool rs_ui_core_ui_get_pick_world_override(vector3 *pos);
void rs_ui_core_game_draw_leader_marker();
void rs_ui_core_ui_input_lock();
void rs_ui_core_ui_input_unlock();
void rs_ui_core_options_draw_version();
void rs_ui_core_ui_tooltip_set(int x, int y, int w, int h, const char *text);
void rs_ui_core_interface_start_input_delay();
bool rs_ui_core_interface_input_ready();
void rs_ui_core_cutscene_draw_loading();
void rs_ui_core_cutscene_begin_loading(int total);
void rs_ui_core_cutscene_loading_finish();
void rs_ui_core_hud_show_message(const char *text);
void rs_ui_core_hud_show_chain_message(const char *text);
void rs_ui_core_color_pulse_scale(float *r, float *g, float *b, float bias);
void rs_ui_core_ui_apply_pulse_rgb(float *r, float *g, float *b, float offset);
void rs_ui_core_cmd_show_ui();
}

#endif
