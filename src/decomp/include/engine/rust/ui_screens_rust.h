// engine/rust/ui_screens_rust.h - the Rust port, round 6, module ui_screens (docs/future/rust-port.md,
// src/rust/notes/ui_screens.md, 2026-12-16): two interface screens also written in Rust
// (src/rust/pathfinding/src/ui_screens.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_UI_SCREENS (tools/link-build.mjs --rust / --rust-check, clang x64).
//   - the play menu, screen 9 (game/new_playmenu.cpp, 0x421590-0x421dd3): 16 functions;
//   - the help pages, screen 22 (game/new_help.cpp, 0x40bf30-0x40cb55): 12 functions (the four page drawers, the
//     seven screen functions and the folded help_mouse_in_panel). The five init_strptrs_* dynamic initialisers stay
//     C++ (static initialisers).
// With RUST_UI_SCREENS each function sits in a window that renames its definition to cpp_<name>; the calls inside the
// bodies keep the public names, which modern/rust_ui_screens.cpp defines (forwarding to the Rust export
// rs_ui_screens_<name>, or with RUST_UI_SCREENS_CHECK running both sides for the compared calls). The units' data
// stays C++'s; the Rust reads it by its plain names. Everything the Rust calls in other C++ goes through the extern "C"
// shims ui_screens_cb_* of the glue.
#ifndef ENGINE_RUST_UI_SCREENS_RUST_H
#define ENGINE_RUST_UI_SCREENS_RUST_H

#include <stddef.h>
#include "summoner/interface/interface.h"

#ifdef _WIN64
// The layouts the Rust mirrors (ui_screens.rs asserts the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "ui_screens_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "ui_screens_rust: ui_button_state");
#endif

// The C++ reference bodies (the units compiled with RUST_UI_SCREENS).
void cpp_playmenu_load_bitmaps();
void cpp_playmenu_init();
void cpp_playmenu_leave();
int  cpp_playmenu_frame(int key);
int  cpp_playmenu_handle_click(int key);
void cpp_playmenu_update_buttons();
void cpp_playmenu_button_action(int button);
void cpp_playmenu_confirm_new_game();
void cpp_mainmenu_confirm_new_game_cb(int button);
void cpp_playmenu_open_save();
void cpp_open_saveload_screen();
void cpp_playmenu_confirm_quit();
void cpp_mainmenu_confirm_quit_cb(int button);
void cpp_playmenu_draw();
bool cpp_playmenu_mouse_in_panel(int x, int y);
void cpp_game_abandon_to_menu();
void cpp_help_draw_page_mouse();
void cpp_help_draw_page_keyboard1();
void cpp_help_draw_page_keyboard2();
void cpp_help_draw_page_automap();
void cpp_help_reset_page();
void cpp_help_init(bool in_game);
void cpp_help_leave();
bool cpp_help_mouse_in_panel(int x, int y);
int  cpp_help_frame(int key);
void cpp_help_prev_page();
void cpp_help_next_page();
void cpp_help_draw();

// The public names no header declares (the page drawers were static in the unit; help_mouse_in_panel is declared
// locally by the interface manager).
void help_draw_page_mouse();
void help_draw_page_keyboard1();
void help_draw_page_keyboard2();
void help_draw_page_automap();
bool help_mouse_in_panel(int x, int y);

// The function slots of the counters (the order of ui_screens.rs's C_* constants).
enum {
    RS_UI_SCREENS_PLAYMENU_LOAD_BITMAPS, RS_UI_SCREENS_PLAYMENU_INIT, RS_UI_SCREENS_PLAYMENU_LEAVE,
    RS_UI_SCREENS_PLAYMENU_FRAME, RS_UI_SCREENS_PLAYMENU_HANDLE_CLICK, RS_UI_SCREENS_PLAYMENU_UPDATE_BUTTONS,
    RS_UI_SCREENS_PLAYMENU_BUTTON_ACTION, RS_UI_SCREENS_PLAYMENU_CONFIRM_NEW_GAME, RS_UI_SCREENS_MAINMENU_CONFIRM_NEW_GAME_CB,
    RS_UI_SCREENS_PLAYMENU_OPEN_SAVE, RS_UI_SCREENS_OPEN_SAVELOAD_SCREEN, RS_UI_SCREENS_PLAYMENU_CONFIRM_QUIT,
    RS_UI_SCREENS_MAINMENU_CONFIRM_QUIT_CB, RS_UI_SCREENS_PLAYMENU_DRAW, RS_UI_SCREENS_PLAYMENU_MOUSE_IN_PANEL,
    RS_UI_SCREENS_GAME_ABANDON_TO_MENU,
    RS_UI_SCREENS_HELP_DRAW_PAGE_MOUSE, RS_UI_SCREENS_HELP_DRAW_PAGE_KEYBOARD1, RS_UI_SCREENS_HELP_DRAW_PAGE_KEYBOARD2,
    RS_UI_SCREENS_HELP_DRAW_PAGE_AUTOMAP, RS_UI_SCREENS_HELP_RESET_PAGE, RS_UI_SCREENS_HELP_INIT, RS_UI_SCREENS_HELP_LEAVE,
    RS_UI_SCREENS_HELP_MOUSE_IN_PANEL, RS_UI_SCREENS_HELP_FRAME, RS_UI_SCREENS_HELP_PREV_PAGE, RS_UI_SCREENS_HELP_NEXT_PAGE,
    RS_UI_SCREENS_HELP_DRAW,
    RS_UI_SCREENS_COUNT
};

extern "C" {
extern unsigned long long rs_ui_screens_counters[RS_UI_SCREENS_COUNT];
void rs_ui_screens_playmenu_load_bitmaps();
void rs_ui_screens_playmenu_init();
void rs_ui_screens_playmenu_leave();
int  rs_ui_screens_playmenu_frame(int key);
int  rs_ui_screens_playmenu_handle_click(int key);
void rs_ui_screens_playmenu_update_buttons();
void rs_ui_screens_playmenu_button_action(int button);
void rs_ui_screens_playmenu_confirm_new_game();
void rs_ui_screens_mainmenu_confirm_new_game_cb(int button);
void rs_ui_screens_playmenu_open_save();
void rs_ui_screens_open_saveload_screen();
void rs_ui_screens_playmenu_confirm_quit();
void rs_ui_screens_mainmenu_confirm_quit_cb(int button);
void rs_ui_screens_playmenu_draw();
bool rs_ui_screens_playmenu_mouse_in_panel(int x, int y);
void rs_ui_screens_game_abandon_to_menu();
void rs_ui_screens_help_draw_page_mouse();
void rs_ui_screens_help_draw_page_keyboard1();
void rs_ui_screens_help_draw_page_keyboard2();
void rs_ui_screens_help_draw_page_automap();
void rs_ui_screens_help_reset_page();
void rs_ui_screens_help_init(bool in_game);
void rs_ui_screens_help_leave();
bool rs_ui_screens_help_mouse_in_panel(int x, int y);
int  rs_ui_screens_help_frame(int key);
void rs_ui_screens_help_prev_page();
void rs_ui_screens_help_next_page();
void rs_ui_screens_help_draw();
}

#endif
