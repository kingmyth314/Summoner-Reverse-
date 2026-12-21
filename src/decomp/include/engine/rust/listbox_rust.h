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


#endif // RUST_LISTBOX
#endif // ENGINE_RUST_LISTBOX_RUST_H
