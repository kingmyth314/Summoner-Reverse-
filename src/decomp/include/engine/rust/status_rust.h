// engine/rust/status_rust.h - the Rust port, round 8, module status (docs/future/rust-port.md, src/rust/notes/status.md,
// 2026-12-17): the status screen (screen 2, game/new_status.cpp, Sum.exe 0x42b1c0-0x42e62e) also written in Rust
// (src/rust/pathfinding/src/status.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_STATUS (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_STATUS each of the unit's 52 functions sits in a window that renames its definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_status.cpp defines (forwarding to the Rust export
// rs_status_<name>, or with RUST_STATUS_CHECK running both sides for the compared calls). The unit's data stays C++'s;
// the Rust reads it by its plain names. Everything the Rust calls in other C++ goes through the glue's extern "C" shims
// status_cb_*.
#ifndef ENGINE_RUST_STATUS_RUST_H
#define ENGINE_RUST_STATUS_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/vector.h"
#include "summoner/interface/interface.h"

#ifdef _WIN64
// The layouts the Rust mirrors (status.rs asserts the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "status_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "status_rust: ui_button_state");
static_assert(sizeof(gr_light_desc) == 0x28 && offsetof(gr_light_desc, appearance) == 0x10 && offsetof(gr_light_desc, f14) == 0x18
              && offsetof(gr_light_desc, tint) == 0x1c && offsetof(gr_light_desc, model_prefix) == 0x20, "status_rust: gr_light_desc");
static_assert(sizeof(matrix) == 36 && sizeof(vector3) == 12, "status_rust: matrix is 9 floats, vector3 3");
static_assert(sizeof(Color) == 4, "status_rust: Color");
#endif

// The C++ reference bodies (the unit compiled with RUST_STATUS).
void cpp_status_cameras_parse_table();
void cpp_status_load_bitmaps();
void cpp_status_init();
void cpp_status_update_species_tab();
void cpp_status_update_member_buttons();
void cpp_status_build_skill_list();
void cpp_status_update_scrollbar();
void cpp_status_leave();
bool cpp_status_mouse_in_panel(int x, int y);
void cpp_status_apply_skill_points();
void cpp_status_cancel_skill_points();
int  cpp_status_frame(int key);
int  cpp_status_handle_click(int key);
bool cpp_status_get_skill_points(int row);
void cpp_status_confirm_skills(int screen);
void cpp_status_goto_pending_screen();
void cpp_status_confirm_skills_cb(int button);
void cpp_status_page_up();
void cpp_status_page_down();
void cpp_status_button_action(int button);
void cpp_status_confirm_inventory();
void cpp_status_goto_shop_or_inventory();
void cpp_status_confirm_skills_switch_member(bool next);
void cpp_status_show_prev_member();
void cpp_status_confirm_skills_b_cb(int button);
void cpp_status_show_next_member();
void cpp_status_confirm_skills_b_cb2(int button);
void cpp_status_scroll_up();
void cpp_status_scroll_down();
void cpp_status_ai_popup_show();
void cpp_status_confirm_close();
void cpp_status_show_skill_tooltip(int row);
void cpp_status_update_buttons();
void cpp_status_drag_scrollbar();
int  cpp_status_ai_popup_frame(int key);
void cpp_status_handle_skill_buttons();
void cpp_status_skill_increment(int row);
void cpp_status_skill_decrement(int row);
int  cpp_status_chain_popup_frame(int key);
void cpp_status_draw();
void cpp_status_draw_model();
void cpp_status_model_view_begin();
void cpp_status_model_view_end();
void cpp_status_draw_level();
void cpp_status_draw_stats();
void cpp_status_draw_skills();
void cpp_status_draw_scrollbar();
void cpp_status_draw_skill_points();
void cpp_status_draw_resistances();
void cpp_status_draw_status_effects();
void cpp_status_draw_combat_style();
void cpp_status_refresh_for_character();

// The public name no header declares (the interface manager declares it locally).
bool status_mouse_in_panel(int x, int y);

// The function slots of the counters (the order of status.rs's C_* constants), then one event slot.
enum {
    RS_STATUS_CAMERAS_PARSE_TABLE, RS_STATUS_LOAD_BITMAPS, RS_STATUS_INIT, RS_STATUS_UPDATE_SPECIES_TAB,
    RS_STATUS_UPDATE_MEMBER_BUTTONS, RS_STATUS_BUILD_SKILL_LIST, RS_STATUS_UPDATE_SCROLLBAR, RS_STATUS_LEAVE,
    RS_STATUS_MOUSE_IN_PANEL, RS_STATUS_APPLY_SKILL_POINTS, RS_STATUS_CANCEL_SKILL_POINTS, RS_STATUS_FRAME,
    RS_STATUS_HANDLE_CLICK, RS_STATUS_GET_SKILL_POINTS, RS_STATUS_CONFIRM_SKILLS, RS_STATUS_GOTO_PENDING_SCREEN,
    RS_STATUS_CONFIRM_SKILLS_CB, RS_STATUS_PAGE_UP, RS_STATUS_PAGE_DOWN, RS_STATUS_BUTTON_ACTION,
    RS_STATUS_CONFIRM_INVENTORY, RS_STATUS_GOTO_SHOP_OR_INVENTORY, RS_STATUS_CONFIRM_SKILLS_SWITCH_MEMBER,
    RS_STATUS_SHOW_PREV_MEMBER, RS_STATUS_CONFIRM_SKILLS_B_CB, RS_STATUS_SHOW_NEXT_MEMBER, RS_STATUS_CONFIRM_SKILLS_B_CB2,
    RS_STATUS_SCROLL_UP, RS_STATUS_SCROLL_DOWN, RS_STATUS_AI_POPUP_SHOW, RS_STATUS_CONFIRM_CLOSE,
    RS_STATUS_SHOW_SKILL_TOOLTIP, RS_STATUS_UPDATE_BUTTONS, RS_STATUS_DRAG_SCROLLBAR, RS_STATUS_AI_POPUP_FRAME,
    RS_STATUS_HANDLE_SKILL_BUTTONS, RS_STATUS_SKILL_INCREMENT, RS_STATUS_SKILL_DECREMENT, RS_STATUS_CHAIN_POPUP_FRAME,
    RS_STATUS_DRAW, RS_STATUS_DRAW_MODEL, RS_STATUS_MODEL_VIEW_BEGIN, RS_STATUS_MODEL_VIEW_END, RS_STATUS_DRAW_LEVEL,
    RS_STATUS_DRAW_STATS, RS_STATUS_DRAW_SKILLS, RS_STATUS_DRAW_SCROLLBAR, RS_STATUS_DRAW_SKILL_POINTS,
    RS_STATUS_DRAW_RESISTANCES, RS_STATUS_DRAW_STATUS_EFFECTS, RS_STATUS_DRAW_COMBAT_STYLE,
    RS_STATUS_REFRESH_FOR_CHARACTER,
    RS_STATUS_COUNT,
    RS_STATUS_EV_SCROLL_DIV0 = RS_STATUS_COUNT,   // status_draw_scrollbar with a zero tile height (the C++ would crash)
    RS_STATUS_SLOTS
};

extern "C" {
extern unsigned long long rs_status_counters[RS_STATUS_SLOTS];
extern int rs_status_fault;
void rs_status_cameras_parse_table();
void rs_status_load_bitmaps();
void rs_status_init();
void rs_status_update_species_tab();
void rs_status_update_member_buttons();
void rs_status_build_skill_list();
void rs_status_update_scrollbar();
void rs_status_leave();
bool rs_status_mouse_in_panel(int x, int y);
void rs_status_apply_skill_points();
void rs_status_cancel_skill_points();
int  rs_status_frame(int key);
int  rs_status_handle_click(int key);
bool rs_status_get_skill_points(int row);
void rs_status_confirm_skills(int screen);
void rs_status_goto_pending_screen();
void rs_status_confirm_skills_cb(int button);
void rs_status_page_up();
void rs_status_page_down();
void rs_status_button_action(int button);
void rs_status_confirm_inventory();
void rs_status_goto_shop_or_inventory();
void rs_status_confirm_skills_switch_member(bool next);
void rs_status_show_prev_member();
void rs_status_confirm_skills_b_cb(int button);
void rs_status_show_next_member();
void rs_status_confirm_skills_b_cb2(int button);
void rs_status_scroll_up();
void rs_status_scroll_down();
void rs_status_ai_popup_show();
void rs_status_confirm_close();
void rs_status_show_skill_tooltip(int row);
void rs_status_update_buttons();
void rs_status_drag_scrollbar();
int  rs_status_ai_popup_frame(int key);
void rs_status_handle_skill_buttons();
void rs_status_skill_increment(int row);
void rs_status_skill_decrement(int row);
int  rs_status_chain_popup_frame(int key);
void rs_status_draw();
void rs_status_draw_model();
void rs_status_model_view_begin();
void rs_status_model_view_end();
void rs_status_draw_level();
void rs_status_draw_stats();
void rs_status_draw_skills();
void rs_status_draw_scrollbar();
void rs_status_draw_skill_points();
void rs_status_draw_resistances();
void rs_status_draw_status_effects();
void rs_status_draw_combat_style();
void rs_status_refresh_for_character();
}

#endif
