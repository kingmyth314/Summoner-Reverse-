// engine/rust/ui_widgets_rust.h - the Rust port, round 7 (2026-12-16): the module ui_widgets (the widgets, part 2:
// ui_element, the UI manager, the slider unit, checkbox, input box, ui_container). Not original source. Used only
// with RUST_UI_WIDGETS (tools/link-build.mjs --rust / --rust-check). Notes: src/rust/notes/ui_widgets.md; the glue
// design: src/rust/notes/ui_gadget.md, "The widget glue design".
//
// The reference classes: with RUST_UI_WIDGETS the units' ported members are renamed by a window over their signature
// line into <class>_uw_cpp::cpp_<name> (free functions: cpp_<name>); the glue (modern/rust_ui_widgets.cpp) defines
// the public names, which forward to the Rust exports rs_ui_widgets_* (src/rust/pathfinding/src/ui_widgets.rs).
//
// Include this header FIRST in the units and the glue: ui_window is MODERN_FINAL, and the manager unit's
// ui_window::get_mask_data needs a reference class derived from it; under RUST_UI_WIDGETS MODERN_FINAL is emptied
// for the including file (the class layout and vtable are the same; the same device as ui_gadget's for ui_button).
#ifndef ENGINE_RUST_UI_WIDGETS_RUST_H
#define ENGINE_RUST_UI_WIDGETS_RUST_H

#include "vsdk/vsdk.h"
#ifdef RUST_UI_WIDGETS
#undef MODERN_FINAL
#define MODERN_FINAL
#endif
#include <stddef.h>
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/ui_container.h"
#include "vsdk/ui/window.h"

#ifdef RUST_UI_WIDGETS

// ---- The reference classes (no data, no virtuals) ------------------------------------------------------------------

struct ui_element_uw_cpp : ui_element {
    void cpp_dtor();
    void cpp_init(int kind, int x, int y, int w, int h, int id);
    int  cpp_get_kind();
    void cpp_set_position(int x, int y);
    void cpp_get_position(int *x, int *y);
    void cpp_set_size(int w, int h);
    void cpp_get_size(int *w, int *h);
    void cpp_set_hidden(bool hide);
    void cpp_set_visible(bool show);
    void cpp_set_disabled(bool disabled);
    void cpp_set_enabled(bool enabled);
    bool cpp_is_hidden();
    bool cpp_is_shown();
    bool cpp_is_disabled();
};
struct ui_gadget_uw_cpp : ui_gadget {
    void cpp_fill_inset(Color c, int inset);
    void cpp_draw_bevel(Color *light, Color *dark, int width, int inset);
    void cpp_draw_raised(Color *colors, int width);
    void cpp_draw_sunken(Color *colors, int width);
};
struct ui_slider_base_uw_cpp : ui_slider_base {
    void cpp_get_marker_rect(int *x, int *y, int *w, int *h);
    int  cpp_process(int key);
    void cpp_create(ui_element *window, int x, int y, int w, int h, bool horizontal, int marker_size, int positions,
                    int id, int flags, bool owned);
    void cpp_set_tooltip(const char *text, int x, int y, int delay);
    int  cpp_get_pos();
    void cpp_set_pos(int pos);
    void cpp_set_marker_size(int size);
    void cpp_set_page_size(int size);
    void cpp_draw();
};
struct ui_slider_uw_cpp : ui_slider {
    void cpp_create_scrollbar(ui_gadget *listbox, bool horizontal, int marker_size, int id, int flags, bool owned);
    void cpp_set_range(int content);
    void cpp_update_marker();
};
struct ui_tooltip_uw_cpp : ui_tooltip {
    void cpp_draw();
};
struct ui_checkbox_uw_cpp : ui_checkbox {
    int  cpp_process(int key);
    void cpp_dtor();
    void cpp_create(ui_element *window, int x, int y, int box_w, int box_h, const char *label, int label_x, int label_y,
                    int font, bool checked, int id, bool owned);
    void cpp_set_tooltip(const char *text, int x, int y, int delay);
    void cpp_toggle();
    void cpp_set_checked(bool checked);
    bool cpp_is_checked();
    void cpp_draw();
    bool cpp_is_selectable();
};
struct ui_radio_button_uw_cpp : ui_radio_button {
    int  cpp_process(int key);
    void cpp_create(ui_gadget *parent, int x, int y, int box_w, int box_h, const char *label, int label_x, int label_y,
                    int font, int id, bool owned);
};
struct ui_inputbox_uw_cpp : ui_inputbox {
    int  cpp_numpad_to_ascii(int key);
    bool cpp_is_char_allowed(char c);
    int  cpp_process(int key);
    void cpp_dtor();
    void cpp_create(ui_element *window, int x, int y, int w, int h, int id, int flags, bool owned);
    void cpp_set_tooltip(const char *text, int x, int y, int delay);
    int  cpp_set_valid_chars(const char *chars);
    int  cpp_set_invalid_chars(const char *chars);
    int  cpp_set_text(const char *text);
    char *cpp_get_text();
    void cpp_draw();
    bool cpp_is_selectable();
};
struct ui_container_uw_cpp : ui_container {
    ubyte *cpp_get_mask_buffer();
    int  cpp_process(int key);
    void cpp_dtor();
    void cpp_create(ui_element *window, int x, int y, int w, int h, int id, int flags, bool allocated);
    void cpp_set_tooltip(const char *text, int font, int x, int y, int delay);
    void cpp_set_label(const char *label);
    void cpp_load_mask_bitmap(const char *name);
    void cpp_set_mask_bitmap(int bm, const char *name);
    int  cpp_get_mask_pixel(int x, int y);
    void cpp_draw();
};
struct ui_window_uw_cpp : ui_window {
    ubyte *cpp_get_mask_data();
};

void atexit_nop_52f710();          // the public name (no header declares it; the glue defines it)
void cpp_atexit_nop_52f710();
void cpp_ui_play_sound(int index);
void cpp_ui_init();
void cpp_ui_draw(void (*callback)());
int  cpp_ui_process(int key, bool clear_clicks);
void cpp_ui_push_group();
void cpp_ui_pop_group();
void cpp_ui_draw_bevel(int x, int y, int w, int h, Color *light, Color *dark, int width, int inset);
void cpp_ui_draw_raised(int x, int y, int w, int h, Color *colors, int width);

// The UI manager's file statics, extern under RUST_UI_WIDGETS (the Rust reads and writes them).
extern int ui_last_mouse_x, ui_last_mouse_y, ui_inited;
extern bool ui_left_double_click_ok, ui_right_double_click_ok;
extern int ui_next_auto_id;

// ---- The Rust exports (src/rust/pathfinding/src/ui_widgets.rs) ---------------------------------------------------------

#define RS_UI_WIDGETS_FN_COUNT 75
extern "C" {
extern unsigned long long rs_ui_widgets_counters[78];
void rs_ui_widgets_el_dtor(ui_element *e);
void rs_ui_widgets_el_init(ui_element *e, int kind, int x, int y, int w, int h, int id);
int  rs_ui_widgets_el_get_kind(ui_element *e);
void rs_ui_widgets_el_set_position(ui_element *e, int x, int y);
void rs_ui_widgets_el_get_position(ui_element *e, int *x, int *y);
void rs_ui_widgets_el_set_size(ui_element *e, int w, int h);
void rs_ui_widgets_el_get_size(ui_element *e, int *w, int *h);
void rs_ui_widgets_el_set_hidden(ui_element *e, bool hide);
void rs_ui_widgets_el_set_visible(ui_element *e, bool show);
void rs_ui_widgets_el_set_disabled(ui_element *e, bool d);
void rs_ui_widgets_el_set_enabled(ui_element *e, bool en);
bool rs_ui_widgets_el_is_hidden(ui_element *e);
bool rs_ui_widgets_el_is_shown(ui_element *e);
bool rs_ui_widgets_el_is_disabled(ui_element *e);
void rs_ui_widgets_atexit_nop();
void rs_ui_widgets_play_sound(int index);
void rs_ui_widgets_ui_init();
void rs_ui_widgets_ui_draw(void (*callback)());
int  rs_ui_widgets_ui_process(int key, bool clear_clicks);
void rs_ui_widgets_push_group();
void rs_ui_widgets_pop_group();
ubyte *rs_ui_widgets_ct_get_mask_buffer(ui_container *c);
ubyte *rs_ui_widgets_win_get_mask_data(ui_window *w);
void rs_ui_widgets_draw_bevel(int x, int y, int w, int h, Color *light, Color *dark, int width, int inset);
void rs_ui_widgets_draw_raised(int x, int y, int w, int h, Color *colors, int width);
void rs_ui_widgets_g_fill_inset(ui_gadget *g, Color c, int inset);
void rs_ui_widgets_g_draw_bevel(ui_gadget *g, Color *light, Color *dark, int width, int inset);
void rs_ui_widgets_g_draw_raised(ui_gadget *g, Color *colors, int width);
void rs_ui_widgets_g_draw_sunken(ui_gadget *g, Color *colors, int width);
void rs_ui_widgets_sl_get_marker_rect(ui_slider_base *s, int *x, int *y, int *w, int *h);
int  rs_ui_widgets_sl_process(ui_slider_base *s, int key);
void rs_ui_widgets_sl_create(ui_slider_base *s, ui_element *window, int x, int y, int w, int h, bool horizontal,
                             int marker_size, int positions, int id, int flags, bool owned);
void rs_ui_widgets_sl_set_tooltip(ui_slider_base *s, const char *text, int x, int y, int delay);
int  rs_ui_widgets_sl_get_pos(ui_slider_base *s);
void rs_ui_widgets_sl_set_pos(ui_slider_base *s, int pos);
void rs_ui_widgets_sl_set_marker_size(ui_slider_base *s, int size);
void rs_ui_widgets_sl_set_page_size(ui_slider_base *s, int size);
void rs_ui_widgets_sl_draw(ui_slider_base *s);
void rs_ui_widgets_sl_create_scrollbar(ui_slider *s, ui_gadget *listbox, bool horizontal, int marker_size, int id,
                                       int flags, bool owned);
void rs_ui_widgets_sl_set_range(ui_slider *s, int content);
void rs_ui_widgets_sl_update_marker(ui_slider *s);
void rs_ui_widgets_tt_draw(ui_tooltip *t);
int  rs_ui_widgets_cb_process(ui_checkbox *c, int key);
void rs_ui_widgets_cb_dtor(ui_checkbox *c);
void rs_ui_widgets_cb_create(ui_checkbox *c, ui_element *window, int x, int y, int box_w, int box_h, const char *label,
                             int label_x, int label_y, int font, bool checked, int id, bool owned);
void rs_ui_widgets_cb_set_tooltip(ui_checkbox *c, const char *text, int x, int y, int delay);
void rs_ui_widgets_cb_toggle(ui_checkbox *c);
void rs_ui_widgets_cb_set_checked(ui_checkbox *c, bool checked);
bool rs_ui_widgets_cb_is_checked(ui_checkbox *c);
void rs_ui_widgets_cb_draw(ui_checkbox *c);
bool rs_ui_widgets_cb_is_selectable(ui_checkbox *c);
int  rs_ui_widgets_rb_process(ui_radio_button *r, int key);
void rs_ui_widgets_rb_create(ui_radio_button *r, ui_gadget *parent, int x, int y, int box_w, int box_h,
                             const char *label, int label_x, int label_y, int font, int id, bool owned);
int  rs_ui_widgets_ib_numpad_to_ascii(ui_inputbox *ib, int key);
bool rs_ui_widgets_ib_is_char_allowed(ui_inputbox *ib, char c);
int  rs_ui_widgets_ib_process(ui_inputbox *ib, int key);
void rs_ui_widgets_ib_dtor(ui_inputbox *ib);
void rs_ui_widgets_ib_create(ui_inputbox *ib, ui_element *window, int x, int y, int w, int h, int id, int flags,
                             bool owned);
void rs_ui_widgets_ib_set_tooltip(ui_inputbox *ib, const char *text, int x, int y, int delay);
int  rs_ui_widgets_ib_set_valid_chars(ui_inputbox *ib, const char *chars);
int  rs_ui_widgets_ib_set_invalid_chars(ui_inputbox *ib, const char *chars);
int  rs_ui_widgets_ib_set_text(ui_inputbox *ib, const char *text);
char *rs_ui_widgets_ib_get_text(ui_inputbox *ib);
void rs_ui_widgets_ib_draw(ui_inputbox *ib);
bool rs_ui_widgets_ib_is_selectable(ui_inputbox *ib);
int  rs_ui_widgets_ct_process(ui_container *c, int key);
void rs_ui_widgets_ct_dtor(ui_container *c);
void rs_ui_widgets_ct_create(ui_container *c, ui_element *window, int x, int y, int w, int h, int id, int flags,
                             bool allocated);
void rs_ui_widgets_ct_set_tooltip(ui_container *c, const char *text, int font, int x, int y, int delay);
void rs_ui_widgets_ct_set_label(ui_container *c, const char *label);
void rs_ui_widgets_ct_load_mask_bitmap(ui_container *c, const char *name);
void rs_ui_widgets_ct_set_mask_bitmap(ui_container *c, int bm, const char *name);
int  rs_ui_widgets_ct_get_mask_pixel(ui_container *c, int x, int y);
void rs_ui_widgets_ct_draw(ui_container *c);
}

// ---- The x64 layout the Rust mirrors (src/rust/pathfinding/src/ui_widgets.rs asserts the same numbers) ---------------
#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(ui_tooltip) == 312 && offsetof(ui_tooltip, text) == 24 && offsetof(ui_tooltip, delay) == 280 &&
              offsetof(ui_tooltip, colors) == 288 && offsetof(ui_tooltip, font) == 304, "ui_widgets: ui_tooltip");
static_assert(sizeof(ui_element) == 616 && offsetof(ui_element, kind) == 12 && offsetof(ui_element, hidden) == 32 &&
              offsetof(ui_element, name) == 34 && offsetof(ui_element, id) == 292 &&
              offsetof(ui_element, tooltips) == 296 && offsetof(ui_element, callback) == 608, "ui_widgets: ui_element");
static_assert(sizeof(ui_gadget) == 688 && offsetof(ui_gadget, owned) == 616 && offsetof(ui_gadget, hotspot) == 632 &&
              offsetof(ui_gadget, window) == 640 && offsetof(ui_gadget, next_sibling) == 680, "ui_widgets: ui_gadget");
static_assert(sizeof(ui_checkbox) == 0x3e8 && offsetof(ui_checkbox, label) == 0x2bc &&
              offsetof(ui_checkbox, state) == 0x3c8 && offsetof(ui_checkbox, colors) == 0x3d0 &&
              offsetof(ui_checkbox, bm_disabled) == 0x3e4, "ui_widgets: ui_checkbox");
static_assert(sizeof(ui_inputbox) == 0x5f8 && offsetof(ui_inputbox, text) == 0x2b4 &&
              offsetof(ui_inputbox, font) == 0x5b4 && offsetof(ui_inputbox, password_char) == 0x5c4 &&
              offsetof(ui_inputbox, char_filter) == 0x5f0, "ui_widgets: ui_inputbox");
static_assert(sizeof(ui_slider_base) == 0x2f0 && sizeof(ui_slider) == 0x2f8 &&
              offsetof(ui_slider_base, count) == 0x2c4 && offsetof(ui_slider_base, horizontal) == 0x2d4 &&
              offsetof(ui_slider_base, colors) == 0x2d8 && offsetof(ui_slider_base, dec_button) == 0x2e8 &&
              offsetof(ui_slider, visible) == 0x2f0, "ui_widgets: ui_slider");
static_assert(sizeof(ui_container) == 0x3d0 && offsetof(ui_container, flags) == 0x3b0 &&
              offsetof(ui_container, mask_data) == 0x3b8 && offsetof(ui_container, font) == 0x3c0 &&
              offsetof(ui_container, colors) == 0x3c8, "ui_widgets: ui_container");
static_assert(offsetof(ui_window, mask_data) == 0x540 && offsetof(ui_window, next) == 0x558 &&
              offsetof(ui_window, prev) == 0x560 && sizeof(ui_window) == 0x568, "ui_widgets: ui_window");
static_assert(offsetof(ui_button, font) == 0x3c8 && offsetof(ui_button, colors) == 0x3d0 &&
              offsetof(ui_button, state_drag) == 0x458 && offsetof(ui_button, count) == 0x480 &&
              offsetof(ui_button, capacity) == 0x484 && offsetof(ui_button, drag_amount) == 0x488 &&
              offsetof(ui_button, drag_data) == 0x490, "ui_widgets: ui_button");
static_assert(offsetof(ui_listbox, vscrollbar) == 0x370 && offsetof(ui_listbox, hscrollbar) == 0x378,
              "ui_widgets: ui_listbox");
static_assert(sizeof(RealtimeTimer) == 4 && sizeof(Color) == 4, "ui_widgets: timer, colour");
#pragma clang diagnostic pop
#endif

#endif // RUST_UI_WIDGETS
#endif
