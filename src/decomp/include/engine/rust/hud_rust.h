// engine/rust/hud_rust.h - the Rust port, round 8, module hud (docs/future/rust-port.md, src/rust/notes/hud.md,
// 2026-12-17): screen 0, the in-game HUD (game/new_hud.cpp, 0x40cb60-0x41075a), also written in Rust
// (src/rust/pathfinding/src/hud.rs), for the 64-bit player build only. Not original source. Used only with RUST_HUD
// (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_HUD each of the unit's 61 functions sits in a window that renames its definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_hud.cpp defines (forwarding to the Rust export
// rs_hud_<name>, or with RUST_HUD_CHECK running both sides for the compared calls). The unit's data stays C++'s; the
// Rust reads it by its plain names (the unit gives its constant tables external linkage under RUST_HUD and asserts
// the layout of hud_portrait_slot). Everything the Rust calls in other C++ goes through the glue's extern "C" shims
// hud_cb_*.
#ifndef ENGINE_RUST_HUD_RUST_H
#define ENGINE_RUST_HUD_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "summoner/interface/interface.h"

#ifdef _WIN64
// The layouts the Rust mirrors (hud.rs asserts the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "hud_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "hud_rust: ui_button_state");
static_assert(sizeof(Color) == 4, "hud_rust: Color is returned as one dword");
#endif

// The C++ reference bodies (the unit compiled with RUST_HUD).
void  cpp_hud_load_bitmaps();
void  cpp_hud_init();
void  cpp_hud_leave();
int   cpp_hud_frame(int key);
void  cpp_hud_update_portraits();
void  cpp_hud_portrait_set_state(int slot, int state);
void  cpp_hud_update_anim_time();
void  cpp_hud_update_combat_buttons();
void  cpp_hud_confirm_level_exit();
void  cpp_hud_level_exit_step_back_thunk(int button);
void  cpp_hud_level_exit_step_back();
void  cpp_hud_confirm_level_exit_cb(int button);
int   cpp_hud_handle_keys(int key);
void  cpp_hud_key_save();
void  cpp_hud_select_party_member(int n);
void  cpp_hud_key_playmenu();
void  cpp_hud_key_help();
void  cpp_hud_key_pause();
void  cpp_hud_toggle_solo_mode();
void  cpp_hud_key_h_cb(int button);
void  cpp_hud_key_automap();
void  cpp_hud_toggle_combat_mode();
void  cpp_hud_key_status();
void  cpp_hud_key_spells();
void  cpp_hud_key_journal();
void  cpp_hud_key_inventory();
void  cpp_hud_key_skills();
void  cpp_hud_interact_nearest();
void  cpp_quickload();
void  cpp_quicksave();
void  cpp_hud_key_camera();
void  cpp_hud_use_hot_button(int slot);
void  cpp_hud_draw_tooltips(int n, bool hot_button);
void  cpp_hud_update_buttons();
void  cpp_hud_button_action(int button);
void  cpp_hud_portraits_handle_click();
void  cpp_hud_portrait_action(int button);
void  cpp_hud_hot_buttons_handle_click();
void  cpp_hud_hot_buttons_drag();
int   cpp_hud_death_timer_frame(int key);
int   cpp_hud_confirm_quit(int key);
void  cpp_hud_confirm_quit_cb(int button);
void  cpp_death_popup();
void  cpp_hud_draw();
Color cpp_hud_portrait_get_color(int n);
void  cpp_hud_draw_camera_mode();
void  cpp_hud_draw_camera_forced_icon();
void  cpp_hud_draw_health_bars();
void  cpp_hud_draw_animated_icons();
void  cpp_hud_draw_hot_buttons();
void  cpp_draw_game_over();
void  cpp_mp_draw_loading_status();
int   cpp_hud_get_panel_height();
bool  cpp_hud_mouse_in_panel(int x, int y);
void  cpp_hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id);
void  cpp_hud_drag_icon_end();
void  cpp_hud_drag_icon_draw();
void  cpp_hud_mode_set_5();
void  cpp_hud_party_dead();
void  cpp_hud_dead_clear_popups();
void  cpp_hud_mode_reset();

// The function slots of the counters (the order of hud.rs's C_* constants).
enum {
    RS_HUD_LOAD_BITMAPS, RS_HUD_INIT, RS_HUD_LEAVE, RS_HUD_FRAME, RS_HUD_UPDATE_PORTRAITS, RS_HUD_PORTRAIT_SET_STATE,
    RS_HUD_UPDATE_ANIM_TIME, RS_HUD_UPDATE_COMBAT_BUTTONS, RS_HUD_CONFIRM_LEVEL_EXIT,
    RS_HUD_LEVEL_EXIT_STEP_BACK_THUNK, RS_HUD_LEVEL_EXIT_STEP_BACK, RS_HUD_CONFIRM_LEVEL_EXIT_CB, RS_HUD_HANDLE_KEYS,
    RS_HUD_KEY_SAVE, RS_HUD_SELECT_PARTY_MEMBER, RS_HUD_KEY_PLAYMENU, RS_HUD_KEY_HELP, RS_HUD_KEY_PAUSE,
    RS_HUD_TOGGLE_SOLO_MODE, RS_HUD_KEY_H_CB, RS_HUD_KEY_AUTOMAP, RS_HUD_TOGGLE_COMBAT_MODE, RS_HUD_KEY_STATUS,
    RS_HUD_KEY_SPELLS, RS_HUD_KEY_JOURNAL, RS_HUD_KEY_INVENTORY, RS_HUD_KEY_SKILLS, RS_HUD_INTERACT_NEAREST,
    RS_HUD_QUICKLOAD, RS_HUD_QUICKSAVE, RS_HUD_KEY_CAMERA, RS_HUD_USE_HOT_BUTTON, RS_HUD_DRAW_TOOLTIPS,
    RS_HUD_UPDATE_BUTTONS, RS_HUD_BUTTON_ACTION, RS_HUD_PORTRAITS_HANDLE_CLICK, RS_HUD_PORTRAIT_ACTION,
    RS_HUD_HOT_BUTTONS_HANDLE_CLICK, RS_HUD_HOT_BUTTONS_DRAG, RS_HUD_DEATH_TIMER_FRAME, RS_HUD_CONFIRM_QUIT,
    RS_HUD_CONFIRM_QUIT_CB, RS_HUD_DEATH_POPUP, RS_HUD_DRAW, RS_HUD_PORTRAIT_GET_COLOR, RS_HUD_DRAW_CAMERA_MODE,
    RS_HUD_DRAW_CAMERA_FORCED_ICON, RS_HUD_DRAW_HEALTH_BARS, RS_HUD_DRAW_ANIMATED_ICONS, RS_HUD_DRAW_HOT_BUTTONS,
    RS_HUD_DRAW_GAME_OVER, RS_HUD_MP_DRAW_LOADING_STATUS, RS_HUD_GET_PANEL_HEIGHT, RS_HUD_MOUSE_IN_PANEL,
    RS_HUD_DRAG_ICON_BEGIN, RS_HUD_DRAG_ICON_END, RS_HUD_DRAG_ICON_DRAW, RS_HUD_MODE_SET_5, RS_HUD_PARTY_DEAD,
    RS_HUD_DEAD_CLEAR_POPUPS, RS_HUD_MODE_RESET,
    RS_HUD_COUNT
};

extern "C" {
extern unsigned long long rs_hud_counters[RS_HUD_COUNT];
void     rs_hud_load_bitmaps();
void     rs_hud_init();
void     rs_hud_leave();
int      rs_hud_frame(int key);
void     rs_hud_update_portraits();
void     rs_hud_portrait_set_state(int slot, int state);
void     rs_hud_update_anim_time();
void     rs_hud_update_combat_buttons();
void     rs_hud_confirm_level_exit();
void     rs_hud_level_exit_step_back_thunk(int button);
void     rs_hud_level_exit_step_back();
void     rs_hud_confirm_level_exit_cb(int button);
int      rs_hud_handle_keys(int key);
void     rs_hud_key_save();
void     rs_hud_select_party_member(int n);
void     rs_hud_key_playmenu();
void     rs_hud_key_help();
void     rs_hud_key_pause();
void     rs_hud_toggle_solo_mode();
void     rs_hud_key_h_cb(int button);
void     rs_hud_key_automap();
void     rs_hud_toggle_combat_mode();
void     rs_hud_key_status();
void     rs_hud_key_spells();
void     rs_hud_key_journal();
void     rs_hud_key_inventory();
void     rs_hud_key_skills();
void     rs_hud_interact_nearest();
void     rs_hud_quickload();
void     rs_hud_quicksave();
void     rs_hud_key_camera();
void     rs_hud_use_hot_button(int slot);
void     rs_hud_draw_tooltips(int n, bool hot_button);
void     rs_hud_update_buttons();
void     rs_hud_button_action(int button);
void     rs_hud_portraits_handle_click();
void     rs_hud_portrait_action(int button);
void     rs_hud_hot_buttons_handle_click();
void     rs_hud_hot_buttons_drag();
int      rs_hud_death_timer_frame(int key);
int      rs_hud_confirm_quit(int key);
void     rs_hud_confirm_quit_cb(int button);
void     rs_hud_death_popup();
void     rs_hud_draw();
unsigned rs_hud_portrait_get_color(int n);
void     rs_hud_draw_camera_mode();
void     rs_hud_draw_camera_forced_icon();
void     rs_hud_draw_health_bars();
void     rs_hud_draw_animated_icons();
void     rs_hud_draw_hot_buttons();
void     rs_hud_draw_game_over();
void     rs_hud_mp_draw_loading_status();
int      rs_hud_get_panel_height();
bool     rs_hud_mouse_in_panel(int x, int y);
void     rs_hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id);
void     rs_hud_drag_icon_end();
void     rs_hud_drag_icon_draw();
void     rs_hud_mode_set_5();
void     rs_hud_party_dead();
void     rs_hud_dead_clear_popups();
void     rs_hud_mode_reset();

}

#endif
