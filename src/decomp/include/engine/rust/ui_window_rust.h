// engine/rust/ui_window_rust.h - the Rust port, round 8, module ui_window (docs/future/rust-port.md,
// src/rust/notes/ui_window.md, 2026-12-17): the VSDK window (vsdk/window.cpp, 17 members) and the pickup screen
// (game/new_pickup.cpp, screen 4, 21 functions), also written in Rust (src/rust/pathfinding/src/ui_window.rs), for the
// 64-bit player build only. Not original source. Used only with RUST_UI_WINDOW (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//
// The widget glue design of round 7 (src/rust/notes/ui_gadget.md): C++ owns every window and gadget object and its
// vtable; each ported member's body sits in a window that renames only its signature line into the reference class
// below (ui_window_win_cpp::cpp_<name>), and modern/rust_ui_window.cpp defines the public member again (forwarding to
// rs_ui_window_<name>, or with RUST_UI_WINDOW_CHECK running both sides). clang builds the vtable from the unchanged
// class declaration, so slots 0, 1 and 4 (dtor, send_event, is_disabled) point at the glue's definitions. The pickup
// screen's free functions are renamed whole (cpp_<name>); their data stays the unit's.
//
// Include this header FIRST in vsdk/window.cpp and the glue: ui_window is MODERN_FINAL, and the reference class must
// derive from it, so under RUST_UI_WINDOW MODERN_FINAL is emptied for the including file (the class layout and vtable are
// the same; the device of ui_widgets_rust.h and ui_gadget_rust.h).
#ifndef ENGINE_RUST_UI_WINDOW_RUST_H
#define ENGINE_RUST_UI_WINDOW_RUST_H

#include "vsdk/vsdk.h"
#ifdef RUST_UI_WINDOW
#undef MODERN_FINAL
#define MODERN_FINAL
#endif
#include <stddef.h>
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/window.h"
#include "summoner/interface/interface.h"

#ifdef _WIN64
// The layouts the Rust mirrors (ui_window.rs asserts the same numbers).
static_assert(sizeof(ui_element) == 616 && offsetof(ui_element, kind) == 12 && offsetof(ui_element, x) == 16
              && offsetof(ui_element, hidden) == 32 && offsetof(ui_element, disabled) == 33
              && offsetof(ui_element, name) == 34 && offsetof(ui_element, id) == 292
              && offsetof(ui_element, tooltips) == 296 && offsetof(ui_element, callback) == 608, "ui_window_rust: ui_element");
static_assert(sizeof(ui_gadget) == 688 && offsetof(ui_gadget, owned) == 616 && offsetof(ui_gadget, window) == 640
              && offsetof(ui_gadget, window_prev) == 648 && offsetof(ui_gadget, window_next) == 656
              && offsetof(ui_gadget, parent) == 664 && offsetof(ui_gadget, next_sibling) == 680, "ui_window_rust: ui_gadget");
static_assert(sizeof(ui_window) == 1384 && offsetof(ui_window, flags) == 616 && offsetof(ui_window, group) == 620
              && offsetof(ui_window, gadgets) == 624 && offsetof(ui_window, first_gadget) == 1312
              && offsetof(ui_window, mouse_over) == 1320 && offsetof(ui_window, selected) == 1328
              && offsetof(ui_window, mask_bm) == 1336 && offsetof(ui_window, background_bm) == 1340
              && offsetof(ui_window, mask_data) == 1344 && offsetof(ui_window, refresh) == 1352
              && offsetof(ui_window, colors) == 1360 && offsetof(ui_window, next) == 1368
              && offsetof(ui_window, prev) == 1376, "ui_window_rust: ui_window");
static_assert(sizeof(screen_button) == 24 && sizeof(screen_button_def) == 64 && sizeof(Color) == 4,
              "ui_window_rust: screen_button");
#endif

#ifdef RUST_UI_WINDOW

class container;

// ---- The C++ reference bodies (vsdk/window.cpp compiled with RUST_UI_WINDOW; no data, no virtuals) -------------------
struct ui_window_win_cpp : ui_window {
    void cpp_clear_bitmaps();
    int  cpp_handle_arrow_key(int key);
    void cpp_nav_up(int x, int y);
    void cpp_nav_down(int x, int y);
    void cpp_nav_left(int x, int y);
    void cpp_nav_right(int x, int y);
    bool cpp_send_event(int event, int value);
    void cpp_init(int x, int y, int w, int h, int id, int flags);
    void cpp_dtor();
    int  cpp_get_flags();
    bool cpp_contains_point(int x, int y);
    ui_gadget *cpp_gadget_at(int x, int y);
    void cpp_draw();
    int  cpp_process(int key);
    int  cpp_get_mask_pixel(int x, int y);
    bool cpp_is_hidden();
    bool cpp_is_disabled();
};
// game/new_pickup.cpp compiled with RUST_UI_WINDOW.
void cpp_pickup_load_bitmaps();
void cpp_pickup_init(container *c);
int  cpp_pickup_thumb_height();
void cpp_pickup_update_scrollbar();
void cpp_pickup_leave();
int  cpp_pickup_frame(int key);
int  cpp_pickup_handle_click(int key);
void cpp_pickup_page_up();
void cpp_pickup_page_down();
void cpp_pickup_take_selected();
void cpp_pickup_close();
void cpp_pickup_button_action(int id);
void cpp_pickup_scroll_up();
void cpp_pickup_scroll_down();
void cpp_pickup_update_buttons();
void cpp_pickup_list_handle_click();
void cpp_pickup_drag_scrollbar();
void cpp_pickup_draw();
void cpp_pickup_draw_scrollbar();
void cpp_pickup_draw_item_list();
bool cpp_pickup_mouse_in_panel(int x, int y);
int  pickup_thumb_height();          // the public name (the glue's; static in the unit without RUST_UI_WINDOW)

// ---- The functions (the order of the counters; ui_window.rs has the same constants) -----------------------------
enum {
    UW_CLEAR_BITMAPS, UW_HANDLE_ARROW_KEY, UW_NAV_UP, UW_NAV_DOWN, UW_NAV_LEFT, UW_NAV_RIGHT, UW_SEND_EVENT, UW_INIT,
    UW_DTOR, UW_GET_FLAGS, UW_CONTAINS_POINT, UW_GADGET_AT, UW_DRAW, UW_PROCESS, UW_GET_MASK_PIXEL, UW_IS_HIDDEN,
    UW_IS_DISABLED,
    PK_LOAD_BITMAPS, PK_INIT, PK_THUMB_HEIGHT, PK_UPDATE_SCROLLBAR, PK_LEAVE, PK_FRAME, PK_HANDLE_CLICK, PK_PAGE_UP,
    PK_PAGE_DOWN, PK_TAKE_SELECTED, PK_CLOSE, PK_BUTTON_ACTION, PK_SCROLL_UP, PK_SCROLL_DOWN, PK_UPDATE_BUTTONS,
    PK_LIST_HANDLE_CLICK, PK_DRAG_SCROLLBAR, PK_DRAW, PK_DRAW_SCROLLBAR, PK_DRAW_ITEM_LIST, PK_MOUSE_IN_PANEL,
    RS_UI_WINDOW_COUNT
};

// ---- The Rust (src/rust/pathfinding/src/ui_window.rs) ----------------------------------------------------------
extern "C" {
extern unsigned long long rs_ui_window_counters[];
void rs_ui_window_clear_bitmaps(ui_window *w);
int  rs_ui_window_handle_arrow_key(ui_window *w, int key);
void rs_ui_window_nav_up(ui_window *w, int x, int y);
void rs_ui_window_nav_down(ui_window *w, int x, int y);
void rs_ui_window_nav_left(ui_window *w, int x, int y);
void rs_ui_window_nav_right(ui_window *w, int x, int y);
bool rs_ui_window_send_event(ui_window *w, int event, int value);
void rs_ui_window_init(ui_window *w, int x, int y, int wd, int h, int id, int flags);
void rs_ui_window_dtor(ui_window *w);
int  rs_ui_window_get_flags(ui_window *w);
bool rs_ui_window_contains_point(ui_window *w, int x, int y);
ui_gadget *rs_ui_window_gadget_at(ui_window *w, int x, int y);
void rs_ui_window_draw(ui_window *w);
int  rs_ui_window_process(ui_window *w, int key);
int  rs_ui_window_get_mask_pixel(ui_window *w, int x, int y);
bool rs_ui_window_is_hidden(ui_window *w);
bool rs_ui_window_is_disabled(ui_window *w);
void rs_ui_window_pickup_load_bitmaps();
void rs_ui_window_pickup_init(container *c);
int  rs_ui_window_pickup_thumb_height();
void rs_ui_window_pickup_update_scrollbar();
void rs_ui_window_pickup_leave();
int  rs_ui_window_pickup_frame(int key);
int  rs_ui_window_pickup_handle_click(int key);
void rs_ui_window_pickup_page_up();
void rs_ui_window_pickup_page_down();
void rs_ui_window_pickup_take_selected();
void rs_ui_window_pickup_close();
void rs_ui_window_pickup_button_action(int id);
void rs_ui_window_pickup_scroll_up();
void rs_ui_window_pickup_scroll_down();
void rs_ui_window_pickup_update_buttons();
void rs_ui_window_pickup_list_handle_click();
void rs_ui_window_pickup_drag_scrollbar();
void rs_ui_window_pickup_draw();
void rs_ui_window_pickup_draw_scrollbar();
void rs_ui_window_pickup_draw_item_list();
bool rs_ui_window_pickup_mouse_in_panel(int x, int y);
}

#endif // RUST_UI_WINDOW
#endif
