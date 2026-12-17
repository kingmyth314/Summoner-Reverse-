// engine/rust/ui_gadget_rust.h - the Rust port, round 7, module ui_gadget (docs/future/rust-port.md,
// src/rust/notes/ui_gadget.md, 2026-12-16): the widgets, part 1, also written in Rust
// (src/rust/pathfinding/src/ui_gadget.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_UI_GADGET (tools/link-build.mjs --rust / --rust-check, clang x64).
//   - the gadget base (vsdk/unnamed_gadget_0x52bfe0.cpp): 40 functions of ui_gadget and ui_state_bitmap;
//   - the button (vsdk/unnamed_ui_button_0x526940.cpp): 17; the static (vsdk/unnamed_ui_static_0x527e20.cpp): 7;
//   - the loading progress (vsdk/unnamed_progress_0x503dd0.cpp): 2.
// The widget glue design (ui_gadget.md): C++ owns every widget object and its vtable; each ported member's body sits in
// a window that renames only its signature line into a reference class below (`<class>_ug_cpp::cpp_<name>`), and
// modern/rust_ui_gadget.cpp defines the public member again (forwarding to rs_ui_gadget_<name>, or with
// RUST_UI_GADGET_CHECK running both sides). clang builds the vtables from the unchanged declarations, so the slots
// point at the glue's definitions. The Rust calls virtual methods, and everything else in C++, through the extern "C"
// shims ui_gadget_cb_* of the glue.
//
// Include this header FIRST in the units and the glue: ui_button and ui_static are MODERN_FINAL, and a reference class
// must derive from them, so under RUST_UI_GADGET this header makes MODERN_FINAL empty before the class declarations
// are read (the layout and the vtables are the same in every unit; a shared change for the merge, ui_gadget.md).
#ifndef ENGINE_RUST_UI_GADGET_RUST_H
#define ENGINE_RUST_UI_GADGET_RUST_H

#ifdef RUST_UI_GADGET
#include "vsdk/vsdk.h"
#undef MODERN_FINAL
#define MODERN_FINAL
#endif

#include <stddef.h>
#include "vsdk/ui/window.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/bmpman/bmpman.h"

#ifdef _WIN64
// The layouts the Rust mirrors (ui_gadget.rs asserts the same numbers; Observed with an offsetof dump, 2026-12-16).
static_assert(sizeof(ui_element) == 616 && offsetof(ui_element, kind) == 12 && offsetof(ui_element, x) == 16
              && offsetof(ui_element, hidden) == 32 && offsetof(ui_element, disabled) == 33
              && offsetof(ui_element, name) == 34 && offsetof(ui_element, id) == 292
              && offsetof(ui_element, tooltips) == 296 && offsetof(ui_element, callback) == 608, "ui_gadget_rust: ui_element");
static_assert(sizeof(ui_tooltip) == 312 && offsetof(ui_tooltip, owner) == 16 && offsetof(ui_tooltip, text) == 24
              && offsetof(ui_tooltip, delay) == 280 && offsetof(ui_tooltip, colors) == 288 && offsetof(ui_tooltip, x) == 296
              && offsetof(ui_tooltip, y) == 300 && offsetof(ui_tooltip, font) == 304, "ui_gadget_rust: ui_tooltip");
static_assert(sizeof(ui_gadget) == 688 && offsetof(ui_gadget, owned) == 616 && offsetof(ui_gadget, hotkeys) == 620
              && offsetof(ui_gadget, gadget_type) == 628 && offsetof(ui_gadget, hotspot) == 632
              && offsetof(ui_gadget, window) == 640 && offsetof(ui_gadget, window_prev) == 648
              && offsetof(ui_gadget, window_next) == 656 && offsetof(ui_gadget, parent) == 664
              && offsetof(ui_gadget, first_child) == 672 && offsetof(ui_gadget, next_sibling) == 680, "ui_gadget_rust: ui_gadget");
static_assert(sizeof(ui_window) == 1384 && offsetof(ui_window, gadgets) == 624 && offsetof(ui_window, first_gadget) == 1312
              && offsetof(ui_window, mouse_over) == 1320 && offsetof(ui_window, selected) == 1328, "ui_gadget_rust: ui_window");
static_assert(sizeof(ui_state_bitmap) == 32 && offsetof(ui_state_bitmap, bm) == 4 && offsetof(ui_state_bitmap, next) == 24,
              "ui_gadget_rust: ui_state_bitmap");
static_assert(sizeof(ui_button) == 1176 && offsetof(ui_button, flags) == 688 && offsetof(ui_button, state) == 692
              && offsetof(ui_button, text) == 696 && offsetof(ui_button, repeat_timer) == 952
              && offsetof(ui_button, press_timer) == 956 && offsetof(ui_button, press_x) == 960
              && offsetof(ui_button, font) == 968 && offsetof(ui_button, colors) == 976
              && offsetof(ui_button, state_normal) == 984 && offsetof(ui_button, state_highlighted) == 1016
              && offsetof(ui_button, state_pressed) == 1048 && offsetof(ui_button, state_disabled) == 1080
              && offsetof(ui_button, state_drag) == 1112 && offsetof(ui_button, drag_type) == 1144
              && offsetof(ui_button, capacity) == 1156 && offsetof(ui_button, drag_amount) == 1160
              && offsetof(ui_button, _unk420) == 1164 && offsetof(ui_button, drag_data) == 1168, "ui_gadget_rust: ui_button");
static_assert(sizeof(ui_static) == 1056 && offsetof(ui_static, text) == 688 && offsetof(ui_static, bm_w) == 944
              && offsetof(ui_static, bm_v) == 956 && offsetof(ui_static, font) == 960 && offsetof(ui_static, colors) == 968
              && offsetof(ui_static, state_normal) == 976 && offsetof(ui_static, state_disabled) == 1008
              && offsetof(ui_static, h_justify) == 1040 && offsetof(ui_static, text_y) == 1052, "ui_gadget_rust: ui_static");
static_assert(sizeof(RealtimeTimer) == 4 && sizeof(Color) == 4, "ui_gadget_rust: timer, colour");
#endif

// ---- The C++ reference bodies (the units compiled with RUST_UI_GADGET; no data, no virtuals) ----------------------
// Parameter types follow the window's class rename on the signature line (set_parent, link); the three members that
// return a ui_gadget * have the return type above their window and keep it.
struct ui_gadget_ug_cpp : ui_gadget {
    void cpp_unlink();
    void cpp_init(ui_element *window, int type, int x, int y, int w, int h, int id, bool owned);
    int  cpp_identity(int x);
    void cpp_find_nearest_up(int x, int y);
    void cpp_find_nearest_down(int x, int y);
    void cpp_find_nearest_left(int x, int y);
    void cpp_find_nearest_right(int x, int y);
    bool cpp_send_event(int event, int value);
    int  cpp_process(int key);
    void cpp_dtor();
    int  cpp_get_screen_x(int offset);
    int  cpp_get_screen_y(int offset);
    bool cpp_is_owned();
    bool cpp_is_hidden();
    bool cpp_is_shown();
    bool cpp_is_disabled();
    void cpp_set_parent(ui_gadget_ug_cpp *parent);
    ui_element *cpp_get_window();
    ui_gadget *cpp_get_first_child();
    ui_gadget *cpp_get_next_sibling();
    void cpp_set_focus();
    void cpp_clear_focus();
    bool cpp_is_selected();
    bool cpp_is_mouse_over();
    int  cpp_get_type();
    void cpp_set_hotkey(int key, int slot);
    void cpp_clear_hotkeys();
    bool cpp_has_hotkey(int key);
    int  cpp_get_mask_pixel(int x, int y);
    ui_gadget *cpp_hit_test(int x, int y);
    void cpp_set_hotspot(int size);
    void cpp_draw();
    bool cpp_is_selectable();
    void cpp_set_disabled(bool disabled);
    void cpp_set_enabled(bool enabled);
    void cpp_clear_window_refs();
};
struct ui_state_bitmap_ug_cpp : ui_state_bitmap {
    void cpp_link(ui_state_bitmap_ug_cpp *other);
    void cpp_clear();
    void cpp_set(int bm);
    bool cpp_draw(int x, int y, int w, int h, int u, int v);
};
struct ui_button_ug_cpp : ui_button {
    void cpp_fire_click(int right);
    bool cpp_can_accept_drop();
    int  cpp_process(int key);
    void cpp_dtor();
    void cpp_create(ui_element *window, int x, int y, int w, int h, int id, int flags, bool owned);
    void cpp_create_in_parent(ui_gadget *parent, int x, int y, int w, int h, int id, int flags, bool owned);
    void cpp_set_tooltip(const char *text, int x, int y, int delay);
    void cpp_set_text(const char *text);
    bool cpp_was_clicked();
    bool cpp_is_pressed();
    int  cpp_get_flags();
    char *cpp_get_text();
    void cpp_get_drag_origin(int *x, int *y);
    void cpp_press();
    void cpp_draw_arrow();
    void cpp_draw();
    bool cpp_is_selectable();
};
struct ui_static_ug_cpp : ui_static {
    void cpp_dtor();
    int  cpp_process(int key);
    void cpp_create(ui_element *window, int x, int y, int w, int h, int id, bool owned);
    void cpp_set_tooltip(const char *text, int x, int y, int delay);
    void cpp_set_text(const char *text);
    char *cpp_get_text();
    void cpp_draw();
};
int  cpp_progress_set_callback(void (*callback)(int step, int flags), int num_steps, bool abortable);
bool cpp_progress_update(int flags);

// ---- The functions (the order of the counters; ui_gadget.rs has the same constants) ------------------------------
enum {
    UG_UNLINK, UG_INIT, UG_IDENTITY, UG_FIND_UP, UG_FIND_DOWN, UG_FIND_LEFT, UG_FIND_RIGHT, UG_SEND_EVENT, UG_PROCESS,
    UG_DTOR, UG_SCREEN_X, UG_SCREEN_Y, UG_IS_OWNED, UG_IS_HIDDEN, UG_IS_SHOWN, UG_IS_DISABLED, UG_SET_PARENT,
    UG_GET_WINDOW, UG_FIRST_CHILD, UG_NEXT_SIBLING, UG_SET_FOCUS, UG_CLEAR_FOCUS, UG_IS_SELECTED, UG_IS_MOUSE_OVER,
    UG_GET_TYPE, UG_SET_HOTKEY, UG_CLEAR_HOTKEYS, UG_HAS_HOTKEY, UG_MASK_PIXEL, UG_HIT_TEST, UG_SET_HOTSPOT, UG_DRAW,
    UG_IS_SELECTABLE, UG_SET_DISABLED, UG_SET_ENABLED, UG_CLEAR_WINDOW_REFS,
    SB_LINK, SB_CLEAR, SB_SET, SB_DRAW,
    BT_FIRE_CLICK, BT_CAN_ACCEPT_DROP, BT_PROCESS, BT_DTOR, BT_CREATE, BT_CREATE_IN_PARENT, BT_SET_TOOLTIP, BT_SET_TEXT,
    BT_WAS_CLICKED, BT_IS_PRESSED, BT_GET_FLAGS, BT_GET_TEXT, BT_DRAG_ORIGIN, BT_PRESS, BT_DRAW_ARROW, BT_DRAW,
    BT_IS_SELECTABLE,
    ST_DTOR, ST_PROCESS, ST_CREATE, ST_SET_TOOLTIP, ST_SET_TEXT, ST_GET_TEXT, ST_DRAW,
    PR_SET_CALLBACK, PR_UPDATE,
    RS_UI_GADGET_COUNT
};

// ---- The Rust (src/rust/pathfinding/src/ui_gadget.rs) ----------------------------------------------------------
extern "C" {
extern unsigned long long rs_ui_gadget_counters[];
void rs_ui_gadget_unlink(ui_gadget *g);
void rs_ui_gadget_init(ui_gadget *g, ui_element *window, int type, int x, int y, int w, int h, int id, bool owned);
int  rs_ui_gadget_identity(ui_gadget *g, int x);
void rs_ui_gadget_find_nearest_up(ui_gadget *g, int x, int y);
void rs_ui_gadget_find_nearest_down(ui_gadget *g, int x, int y);
void rs_ui_gadget_find_nearest_left(ui_gadget *g, int x, int y);
void rs_ui_gadget_find_nearest_right(ui_gadget *g, int x, int y);
bool rs_ui_gadget_send_event(ui_gadget *g, int event, int value);
int  rs_ui_gadget_process(ui_gadget *g, int key);
void rs_ui_gadget_dtor(ui_gadget *g);
int  rs_ui_gadget_get_screen_x(ui_gadget *g, int offset);
int  rs_ui_gadget_get_screen_y(ui_gadget *g, int offset);
bool rs_ui_gadget_is_owned(ui_gadget *g);
bool rs_ui_gadget_is_hidden(ui_gadget *g);
bool rs_ui_gadget_is_shown(ui_gadget *g);
bool rs_ui_gadget_is_disabled(ui_gadget *g);
void rs_ui_gadget_set_parent(ui_gadget *g, ui_gadget *parent);
ui_element *rs_ui_gadget_get_window(ui_gadget *g);
ui_gadget *rs_ui_gadget_get_first_child(ui_gadget *g);
ui_gadget *rs_ui_gadget_get_next_sibling(ui_gadget *g);
void rs_ui_gadget_set_focus(ui_gadget *g);
void rs_ui_gadget_clear_focus(ui_gadget *g);
bool rs_ui_gadget_is_selected(ui_gadget *g);
bool rs_ui_gadget_is_mouse_over(ui_gadget *g);
int  rs_ui_gadget_get_type(ui_gadget *g);
void rs_ui_gadget_set_hotkey(ui_gadget *g, int key, int slot);
void rs_ui_gadget_clear_hotkeys(ui_gadget *g);
bool rs_ui_gadget_has_hotkey(ui_gadget *g, int key);
int  rs_ui_gadget_get_mask_pixel(ui_gadget *g, int x, int y);
ui_gadget *rs_ui_gadget_hit_test(ui_gadget *g, int x, int y);
void rs_ui_gadget_set_hotspot(ui_gadget *g, int size);
void rs_ui_gadget_draw(ui_gadget *g);
bool rs_ui_gadget_is_selectable(ui_gadget *g);
void rs_ui_gadget_set_disabled(ui_gadget *g, bool disabled);
void rs_ui_gadget_set_enabled(ui_gadget *g, bool enabled);
void rs_ui_gadget_clear_window_refs(ui_gadget *g);
void rs_ui_gadget_bitmap_link(ui_state_bitmap *b, ui_state_bitmap *other);
void rs_ui_gadget_bitmap_clear(ui_state_bitmap *b);
void rs_ui_gadget_bitmap_set(ui_state_bitmap *b, int bm);
bool rs_ui_gadget_bitmap_draw(ui_state_bitmap *b, int x, int y, int w, int h, int u, int v);
void rs_ui_gadget_button_fire_click(ui_button *b, int right);
bool rs_ui_gadget_button_can_accept_drop(ui_button *b);
int  rs_ui_gadget_button_process(ui_button *b, int key);
void rs_ui_gadget_button_dtor(ui_button *b);
void rs_ui_gadget_button_create(ui_button *b, ui_element *window, int x, int y, int w, int h, int id, int flags, bool owned);
void rs_ui_gadget_button_create_in_parent(ui_button *b, ui_gadget *parent, int x, int y, int w, int h, int id, int flags,
                                          bool owned);
void rs_ui_gadget_button_set_tooltip(ui_button *b, const char *text, int x, int y, int delay);
void rs_ui_gadget_button_set_text(ui_button *b, const char *text);
bool rs_ui_gadget_button_was_clicked(ui_button *b);
bool rs_ui_gadget_button_is_pressed(ui_button *b);
int  rs_ui_gadget_button_get_flags(ui_button *b);
char *rs_ui_gadget_button_get_text(ui_button *b);
void rs_ui_gadget_button_get_drag_origin(ui_button *b, int *x, int *y);
void rs_ui_gadget_button_press(ui_button *b);
void rs_ui_gadget_button_draw_arrow(ui_button *b);
void rs_ui_gadget_button_draw(ui_button *b);
bool rs_ui_gadget_button_is_selectable(ui_button *b);
void rs_ui_gadget_static_dtor(ui_static *s);
int  rs_ui_gadget_static_process(ui_static *s, int key);
void rs_ui_gadget_static_create(ui_static *s, ui_element *window, int x, int y, int w, int h, int id, bool owned);
void rs_ui_gadget_static_set_tooltip(ui_static *s, const char *text, int x, int y, int delay);
void rs_ui_gadget_static_set_text(ui_static *s, const char *text);
char *rs_ui_gadget_static_get_text(ui_static *s);
void rs_ui_gadget_static_draw(ui_static *s);
int  rs_ui_gadget_progress_set_callback(void (*callback)(int step, int flags), int num_steps, bool abortable);
bool rs_ui_gadget_progress_update(int flags);
}

#endif
