// engine/rust/saveload_rust.h - the Rust port, round 9, module saveload (docs/future/rust-port.md,
// src/rust/notes/saveload.md, 2026-12-17): the save and load screen (screen 8, game/new_saveload.cpp, Sum.exe
// 0x425410-0x42723b) also written in Rust (src/rust/pathfinding/src/saveload.rs), for the 64-bit player build only.
// Not original source. Used only with RUST_SAVELOAD (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_SAVELOAD 36 of the unit's 38 functions sit in a window that renames the definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_saveload.cpp defines (forwarding to the Rust export
// rs_saveload_<name>, or with RUST_SAVELOAD_CHECK running both sides for the compared calls). saveload_save_to_slot and
// saveload_delete_save stay C++ (a File local with a destructor). The unit's data stays C++'s; the Rust reads it by
// its plain names. Everything the Rust calls in other C++ goes through the glue's extern "C" shims saveload_cb_*.
#ifndef ENGINE_RUST_SAVELOAD_RUST_H
#define ENGINE_RUST_SAVELOAD_RUST_H

#include <stddef.h>
#include <time.h>
#include "vsdk/gr/gr.h"
#include "vsdk/vfile/file.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"

#ifdef _WIN64
// The layouts the Rust mirrors (saveload.rs asserts the same numbers).
static_assert(sizeof(ui_button_def) == 0x40 && offsetof(ui_button_def, pos) == 0x24 && offsetof(ui_button_def, flags) == 0x3c,
              "saveload_rust: ui_button_def");
static_assert(sizeof(ui_button_state) == 0x18 && offsetof(ui_button_state, bitmap) == 4 && offsetof(ui_button_state, x) == 8
              && offsetof(ui_button_state, w) == 0x10, "saveload_rust: ui_button_state");
static_assert(sizeof(file_find_node) == 0x48 && offsetof(file_find_node, name) == 0x10
              && offsetof(file_find_node, attributes) == 0x38 && offsetof(file_find_node, time) == 0x40,
              "saveload_rust: file_find_node (64-bit pointers and time_t)");
static_assert(sizeof(struct tm) == 36 && offsetof(struct tm, tm_hour) == 8 && offsetof(struct tm, tm_year) == 20,
              "saveload_rust: struct tm is nine ints");
static_assert(sizeof(level_display_name) == 16, "saveload_rust: level_display_name is two pointers");
static_assert(sizeof(time_t) == 8, "saveload_rust: time_t");
#endif

// The C++ reference bodies (the unit compiled with RUST_SAVELOAD).
void cpp_saveload_load_bitmaps();
void cpp_saveload_init(bool save_mode, bool in_game);
void cpp_saveload_update_save_button();
void cpp_saveload_refresh(bool save_mode);
void cpp_saveload_update_mode_buttons();
void cpp_saveload_scan_saves();
void cpp_saveload_update_scrollbar();
void cpp_saveload_load_thumbnail(int row);
void cpp_saveload_leave();
bool cpp_saveload_mouse_in_panel(int x, int y);
int  cpp_saveload_frame(int key);
void cpp_saveload_update_select_button();
void cpp_saveload_update_delete_button();
int  cpp_saveload_handle_input(int key);
void cpp_saveload_page_up();
void cpp_saveload_page_down();
void cpp_saveload_close();
void cpp_saveload_save_or_load();
int  cpp_saveload_try_save();
int  cpp_saveload_load_selected();
void cpp_saveload_confirm_overwrite();
void cpp_saveload_confirm_overwrite_cb(int button);
void cpp_saveload_button_action(int button);
void cpp_saveload_scroll_up();
void cpp_saveload_scroll_down();
void cpp_saveload_confirm_delete();
void cpp_saveload_update_buttons();
void cpp_saveload_hover_thumbnail();
void cpp_saveload_drag_scrollbar();
void cpp_saveload_draw();
void cpp_saveload_draw_list();
void cpp_saveload_format_level_name(char *out, int level);
void cpp_saveload_draw_info();
void cpp_saveload_draw_thumbnail();
void cpp_saveload_draw_scrollbar();
void cpp_saveload_capture_thumbnail();

// The public name no header declares (the interface manager declares it locally).
bool saveload_mouse_in_panel(int x, int y);

// The function slots of the counters (the order of saveload.rs's C_* constants), then the event slots.
enum {
    RS_SAVELOAD_LOAD_BITMAPS, RS_SAVELOAD_INIT, RS_SAVELOAD_UPDATE_SAVE_BUTTON, RS_SAVELOAD_REFRESH,
    RS_SAVELOAD_UPDATE_MODE_BUTTONS, RS_SAVELOAD_SCAN_SAVES, RS_SAVELOAD_UPDATE_SCROLLBAR, RS_SAVELOAD_LOAD_THUMBNAIL,
    RS_SAVELOAD_LEAVE, RS_SAVELOAD_MOUSE_IN_PANEL, RS_SAVELOAD_FRAME, RS_SAVELOAD_UPDATE_SELECT_BUTTON,
    RS_SAVELOAD_UPDATE_DELETE_BUTTON, RS_SAVELOAD_HANDLE_INPUT, RS_SAVELOAD_PAGE_UP, RS_SAVELOAD_PAGE_DOWN,
    RS_SAVELOAD_CLOSE, RS_SAVELOAD_SAVE_OR_LOAD, RS_SAVELOAD_TRY_SAVE, RS_SAVELOAD_LOAD_SELECTED,
    RS_SAVELOAD_CONFIRM_OVERWRITE, RS_SAVELOAD_CONFIRM_OVERWRITE_CB, RS_SAVELOAD_BUTTON_ACTION, RS_SAVELOAD_SCROLL_UP,
    RS_SAVELOAD_SCROLL_DOWN, RS_SAVELOAD_CONFIRM_DELETE, RS_SAVELOAD_UPDATE_BUTTONS, RS_SAVELOAD_HOVER_THUMBNAIL,
    RS_SAVELOAD_DRAG_SCROLLBAR, RS_SAVELOAD_DRAW, RS_SAVELOAD_DRAW_LIST, RS_SAVELOAD_FORMAT_LEVEL_NAME,
    RS_SAVELOAD_DRAW_INFO, RS_SAVELOAD_DRAW_THUMBNAIL, RS_SAVELOAD_DRAW_SCROLLBAR, RS_SAVELOAD_CAPTURE_THUMBNAIL,
    RS_SAVELOAD_COUNT,
    RS_SAVELOAD_EV_LOCALTIME_NULL = RS_SAVELOAD_COUNT,   // saveload_draw_info: localtime gave NULL (the C++ would crash)
    RS_SAVELOAD_EV_EMPTY_LINE,                           // saveload_draw_info: the blink cut of an empty last line
                                                         //   (the C++ writes the byte before its line buffer)
    RS_SAVELOAD_EV_SCROLL_DIV0,                          // saveload_draw_scrollbar: tile height 0 (the C++ divides by 0)
    RS_SAVELOAD_SLOTS
};

extern "C" {
extern unsigned long long rs_saveload_counters[RS_SAVELOAD_SLOTS];
extern int rs_saveload_fault;
void rs_saveload_load_bitmaps();
void rs_saveload_init(bool save_mode, bool in_game);
void rs_saveload_update_save_button();
void rs_saveload_refresh(bool save_mode);
void rs_saveload_update_mode_buttons();
void rs_saveload_scan_saves();
void rs_saveload_update_scrollbar();
void rs_saveload_load_thumbnail(int row);
void rs_saveload_leave();
bool rs_saveload_mouse_in_panel(int x, int y);
int  rs_saveload_frame(int key);
void rs_saveload_update_select_button();
void rs_saveload_update_delete_button();
int  rs_saveload_handle_input(int key);
void rs_saveload_page_up();
void rs_saveload_page_down();
void rs_saveload_close();
void rs_saveload_save_or_load();
int  rs_saveload_try_save();
int  rs_saveload_load_selected();
void rs_saveload_confirm_overwrite();
void rs_saveload_confirm_overwrite_cb(int button);
void rs_saveload_button_action(int button);
void rs_saveload_scroll_up();
void rs_saveload_scroll_down();
void rs_saveload_confirm_delete();
void rs_saveload_update_buttons();
void rs_saveload_hover_thumbnail();
void rs_saveload_drag_scrollbar();
void rs_saveload_draw();
void rs_saveload_draw_list();
void rs_saveload_format_level_name(char *out, int level);
void rs_saveload_draw_info();
void rs_saveload_draw_thumbnail();
void rs_saveload_draw_scrollbar();
void rs_saveload_capture_thumbnail();
}

#endif
