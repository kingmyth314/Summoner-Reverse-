// engine/rust/listbox_rust.h - the Rust port, round 13, module listbox (the list box: vsdk/unnamed_listbox_0x52ca60.cpp; src/rust/notes/round13-loose.md, 2026-12-21).
// Not original source. Used only with RUST_LISTBOX (tools/link-build.mjs --rust / --rust-check, clang x64).
// The C++ reference bodies: each unit renames only the signature line of a ported function (cpp_<name>; a member moves to the
// class <class>_lb_cpp, derived from the public one with no data of its own; a constructor or destructor body is cpp_ctor /
// cpp_dtor). modern/rust_listbox.cpp defines the public names again.
#ifndef ENGINE_RUST_LISTBOX_RUST_H
#define ENGINE_RUST_LISTBOX_RUST_H

#include "vsdk/ui/ui_gadgets.h"

#ifdef RUST_LISTBOX

struct ui_listbox_entry_lb_cpp : ui_listbox_entry {
    int cpp_wrap_text(int width, int y, int (*width_cb)(int y, int line_h));
    int cpp_line_top(int line);
    int cpp_line_bottom(int line);
    int cpp_line_at_y_with_spacing(int y);
    int cpp_line_at_y(int y);
    void cpp_ctor();
    int cpp_line_at_y_or_none(int y);
    void cpp_set_font(int font);
    void cpp_set_text(const char *s);
    void cpp_dtor();
};

struct ui_listbox_lb_cpp : ui_listbox {
    int cpp_layout_entry(ui_listbox_entry *e, int y);
    int cpp_get_view_width();
    bool cpp_is_entry_visible(ui_listbox_entry *e);
    int cpp_get_view_height();
    bool cpp_is_entry_fully_visible(ui_listbox_entry *e);
    void cpp_update_vscrollbar();
    int cpp_get_content_height();
    void cpp_update_hscrollbar();
    int cpp_get_content_width();
    void cpp_recalc_content_size();
    ui_listbox_entry *cpp_entry_at(int x, int y, bool clamp);
    ui_listbox_entry *cpp_entry_above(int y);
    ui_listbox_entry *cpp_entry_at_y(int y);
    void cpp_relayout_dirty();
    void cpp_sync_scrollbars();
    void cpp_scroll_right();
    void cpp_scroll_left();
    void cpp_set_hscroll(int pos);
    void cpp_scroll_line_down();
    void cpp_scroll_line_up();
    void cpp_set_vscroll(int pos, bool force);
    int cpp_process(int key);
    void cpp_select_prev();
    void cpp_select_next();
    void cpp_select_page_up();
    void cpp_select_page_down();
    void cpp_select_entry(ui_listbox_entry *e, bool scroll_into_view);
    void cpp_dtor();
    void cpp_ctor();
    void cpp_create(ui_element *window, int x, int y, int w, int h, int content_w, int content_h, int id, int flags, bool owned);
    ui_listbox_entry *cpp_get_selected();
    bool cpp_select_by_data(int data, bool scroll_into_view);
    bool cpp_select_by_text(const char *text, bool scroll_into_view);
    ui_listbox_entry *cpp_find_by_text(const char *text);
    void cpp_clear_selection();
    ui_listbox_entry *cpp_add_entry(const char *text, int font, int indent, int wrap_indent, int line_spacing);
    void cpp_remove_entry(ui_listbox_entry *e);
    void cpp_clear();
    void cpp_scroll_page_up();
    void cpp_scroll_page_down();
    int cpp_snap_scroll_bottom(int y);
    int cpp_snap_scroll_top(int y);
    void cpp_draw();
    void cpp_set_sorted(bool sorted);
};

struct ui_listbox_text_entry_lb_cpp : ui_listbox_text_entry {
    void cpp_ctor();
    void cpp_set_text(const char *s);
};


// ---- The Rust exports (src/rust/pathfinding/src/listbox.rs; stage 2 of round 13, 2026-12-21) -----------------------

#define RS_LISTBOX_FN_COUNT 56
extern "C" {
extern unsigned long long rs_listbox_counters[59];
extern int rs_listbox_fault;
int  rs_listbox_e_wrap_text(ui_listbox_entry *e, int width, int y, int (*width_cb)(int, int));
int  rs_listbox_e_line_top(ui_listbox_entry *e, int line);
int  rs_listbox_e_line_bottom(ui_listbox_entry *e, int line);
int  rs_listbox_e_line_at_y_with_spacing(ui_listbox_entry *e, int y);
int  rs_listbox_e_line_at_y(ui_listbox_entry *e, int y);
int  rs_listbox_layout_entry(ui_listbox *l, ui_listbox_entry *e, int y);
int  rs_listbox_get_view_width(ui_listbox *l);
bool rs_listbox_is_entry_visible(ui_listbox *l, ui_listbox_entry *e);
int  rs_listbox_get_view_height(ui_listbox *l);
bool rs_listbox_is_entry_fully_visible(ui_listbox *l, ui_listbox_entry *e);
void rs_listbox_update_vscrollbar(ui_listbox *l);
int  rs_listbox_get_content_height(ui_listbox *l);
void rs_listbox_update_hscrollbar(ui_listbox *l);
int  rs_listbox_get_content_width(ui_listbox *l);
void rs_listbox_recalc_content_size(ui_listbox *l);
ui_listbox_entry *rs_listbox_entry_at(ui_listbox *l, int x, int y, bool clamp);
ui_listbox_entry *rs_listbox_entry_above(ui_listbox *l, int y);
ui_listbox_entry *rs_listbox_entry_at_y(ui_listbox *l, int y);
void rs_listbox_relayout_dirty(ui_listbox *l);
void rs_listbox_sync_scrollbars(ui_listbox *l);
void rs_listbox_scroll_right(ui_listbox *l);
void rs_listbox_scroll_left(ui_listbox *l);
void rs_listbox_set_hscroll(ui_listbox *l, int pos);
void rs_listbox_scroll_line_down(ui_listbox *l);
void rs_listbox_scroll_line_up(ui_listbox *l);
void rs_listbox_set_vscroll(ui_listbox *l, int pos, bool force);
int  rs_listbox_process(ui_listbox *l, int key);
void rs_listbox_select_prev(ui_listbox *l);
void rs_listbox_select_next(ui_listbox *l);
void rs_listbox_select_page_up(ui_listbox *l);
void rs_listbox_select_page_down(ui_listbox *l);
void rs_listbox_select_entry(ui_listbox *l, ui_listbox_entry *e, bool scroll_into_view);
void rs_listbox_dtor(ui_listbox *l);
void rs_listbox_te_ctor(ui_listbox_text_entry *e);
void rs_listbox_e_ctor(ui_listbox_entry *e);
void rs_listbox_te_set_text(ui_listbox_text_entry *e, const char *s);
int  rs_listbox_e_line_at_y_or_none(ui_listbox_entry *e, int y);
void rs_listbox_e_set_font(ui_listbox_entry *e, int font);
void rs_listbox_e_set_text(ui_listbox_entry *e, const char *s);
void rs_listbox_ctor(ui_listbox *l);
void rs_listbox_create(ui_listbox *l, ui_element *window, int x, int y, int w, int h, int content_w, int content_h, int id, int flags, bool owned);
ui_listbox_entry *rs_listbox_get_selected(ui_listbox *l);
bool rs_listbox_select_by_data(ui_listbox *l, int data, bool scroll_into_view);
bool rs_listbox_select_by_text(ui_listbox *l, const char *text, bool scroll_into_view);
ui_listbox_entry *rs_listbox_find_by_text(ui_listbox *l, const char *text);
void rs_listbox_clear_selection(ui_listbox *l);
ui_listbox_entry *rs_listbox_add_entry(ui_listbox *l, const char *text, int font, int indent, int wrap_indent, int line_spacing);
void rs_listbox_remove_entry(ui_listbox *l, ui_listbox_entry *e);
void rs_listbox_clear(ui_listbox *l);
void rs_listbox_scroll_page_up(ui_listbox *l);
void rs_listbox_scroll_page_down(ui_listbox *l);
int  rs_listbox_snap_scroll_bottom(ui_listbox *l, int y);
int  rs_listbox_snap_scroll_top(ui_listbox *l, int y);
void rs_listbox_draw(ui_listbox *l);
void rs_listbox_set_sorted(ui_listbox *l, bool sorted);
void rs_listbox_e_dtor(ui_listbox_entry *e);
}

#ifdef _WIN64
#include <stddef.h>
// The Rust mirrors (listbox.rs) assert the same offsets.
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(ui_gadget) == 0x2b0 && offsetof(ui_gadget, owned) == 0x268, "listbox_rust: ui_gadget");
static_assert(sizeof(ui_listbox_entry) == 0x58 && sizeof(ui_listbox_text_entry) == 0x158, "listbox_rust: entries");
static_assert(offsetof(ui_listbox_entry, next) == 0x10 && offsetof(ui_listbox_entry, num_lines) == 0x3c &&
              offsetof(ui_listbox_entry, text) == 0x40 && offsetof(ui_listbox_entry, colors) == 0x50, "listbox_rust: entry");
static_assert(sizeof(ui_listbox) == 0x390 && offsetof(ui_listbox, flags) == 0x2b0 && offsetof(ui_listbox, typeahead_timer) == 0x2d8 &&
              offsetof(ui_listbox, selected) == 0x2f0 && offsetof(ui_listbox, entries) == 0x318 &&
              offsetof(ui_listbox, vscrollbar) == 0x370 && offsetof(ui_listbox, wrap_width_cb) == 0x388, "listbox_rust: ui_listbox");
static_assert(offsetof(ui_slider_base, inc_button) == 0x2e0 && offsetof(ui_slider_base, dec_button) == 0x2e8, "listbox_rust: slider");
#pragma clang diagnostic pop
#endif

#endif // RUST_LISTBOX
#endif // ENGINE_RUST_LISTBOX_RUST_H
