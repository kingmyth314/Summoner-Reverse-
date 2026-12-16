// engine/rust/mainmenu_rust.h - the Rust port, round 5, pilot mainmenu (docs/future/rust-port.md,
// src/rust/notes/mainmenu.md, 2026-12-15): the main menu (game/new_mainmenu.cpp, screen 14) also written in Rust
// (src/rust/pathfinding/src/mainmenu.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_MAINMENU (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_MAINMENU each of the unit's 15 functions (13 compiled ones and the two the original's linker folded,
// mainmenu_leave and mainmenu_mouse_in_panel) sits in a window that renames its definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_mainmenu.cpp defines (forwarding to the Rust export
// rs_mainmenu_<name>, or with RUST_MAINMENU_CHECK running both sides for the compared calls). The unit's data (the
// button table, the button records, the mouse mode and the pressed button) stays C++'s; the Rust reads it by its plain
// names. Everything the Rust calls in other C++ goes through the extern "C" shims rs_mainmenu_cb_* of the glue.
#ifndef ENGINE_RUST_MAINMENU_RUST_H
#define ENGINE_RUST_MAINMENU_RUST_H

#include <stddef.h>
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"

#ifdef _WIN64
// The layouts the Rust mirrors (mainmenu.rs asserts the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "mainmenu_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "mainmenu_rust: ui_button_state");
#endif

// The C++ reference bodies (the unit compiled with RUST_MAINMENU).
void cpp_mainmenu_load_bitmaps();
void cpp_mainmenu_init();
void cpp_mainmenu_leave();
bool cpp_mainmenu_mouse_in_panel(int x, int y);
int  cpp_mainmenu_frame(int key);
int  cpp_mainmenu_handle_click(int key);
void cpp_mainmenu_start_new_game();
void cpp_mainmenu_check_network();
void cpp_mainmenu_check_network_cb(int button);
void cpp_mainmenu_check_network_cb2(int button);
void cpp_ui_open_options();
void cpp_mainmenu_quit();
void cpp_mainmenu_update_buttons();
void cpp_mainmenu_button_action(int button);
void cpp_mainmenu_draw();

// The function slots of the counters (the order of mainmenu.rs's C_* constants).
enum {
    RS_MAINMENU_LOAD_BITMAPS, RS_MAINMENU_INIT, RS_MAINMENU_LEAVE, RS_MAINMENU_MOUSE_IN_PANEL, RS_MAINMENU_FRAME,
    RS_MAINMENU_HANDLE_CLICK, RS_MAINMENU_START_NEW_GAME, RS_MAINMENU_CHECK_NETWORK, RS_MAINMENU_CHECK_NETWORK_CB,
    RS_MAINMENU_CHECK_NETWORK_CB2, RS_MAINMENU_UI_OPEN_OPTIONS, RS_MAINMENU_QUIT, RS_MAINMENU_UPDATE_BUTTONS,
    RS_MAINMENU_BUTTON_ACTION, RS_MAINMENU_DRAW,
    RS_MAINMENU_COUNT
};

extern "C" {
extern unsigned long long rs_mainmenu_counters[RS_MAINMENU_COUNT];
void rs_mainmenu_load_bitmaps();
void rs_mainmenu_init();
void rs_mainmenu_leave();
bool rs_mainmenu_mouse_in_panel(int x, int y);
int  rs_mainmenu_frame(int key);
int  rs_mainmenu_handle_click(int key);
void rs_mainmenu_start_new_game();
void rs_mainmenu_check_network();
void rs_mainmenu_check_network_cb(int button);
void rs_mainmenu_check_network_cb2(int button);
void rs_mainmenu_ui_open_options();
void rs_mainmenu_quit();
void rs_mainmenu_update_buttons();
void rs_mainmenu_button_action(int button);
void rs_mainmenu_draw();
}

#endif
