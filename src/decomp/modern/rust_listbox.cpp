// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module listbox (the list box: vsdk/unnamed_listbox_0x52ca60.cpp)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_LISTBOX. Not original code.
// Slot: every public name below still forwards to its C++ reference (cpp_<name>), so --rust plays as before. The module's agent
// changes each to the Rust export rs_listbox_<name>, or in the check build to both sides (rust_glue.h, src/rust/notes/README.md).
#ifdef RUST_LISTBOX

#include "engine/rust/listbox_rust.h"
#include "experimental/experimental.h"

int ui_listbox_entry::wrap_text(int width, int y, int (*width_cb)(int y, int line_h)) { return static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_wrap_text(width, y, width_cb); }
int ui_listbox_entry::line_top(int line) { return static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_line_top(line); }
int ui_listbox_entry::line_bottom(int line) { return static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_line_bottom(line); }
int ui_listbox_entry::line_at_y_with_spacing(int y) { return static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_line_at_y_with_spacing(y); }
int ui_listbox_entry::line_at_y(int y) { return static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_line_at_y(y); }
int ui_listbox::layout_entry(ui_listbox_entry *e, int y) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_layout_entry(e, y); }
int ui_listbox::get_view_width() { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_get_view_width(); }
bool ui_listbox::is_entry_visible(ui_listbox_entry *e) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_is_entry_visible(e); }
int ui_listbox::get_view_height() { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_get_view_height(); }
bool ui_listbox::is_entry_fully_visible(ui_listbox_entry *e) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_is_entry_fully_visible(e); }
void ui_listbox::update_vscrollbar() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_update_vscrollbar(); }
int ui_listbox::get_content_height() { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_get_content_height(); }
void ui_listbox::update_hscrollbar() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_update_hscrollbar(); }
int ui_listbox::get_content_width() { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_get_content_width(); }
void ui_listbox::recalc_content_size() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_recalc_content_size(); }
ui_listbox_entry *ui_listbox::entry_at(int x, int y, bool clamp) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_entry_at(x, y, clamp); }
ui_listbox_entry *ui_listbox::entry_above(int y) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_entry_above(y); }
ui_listbox_entry *ui_listbox::entry_at_y(int y) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_entry_at_y(y); }
void ui_listbox::relayout_dirty() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_relayout_dirty(); }
void ui_listbox::sync_scrollbars() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_sync_scrollbars(); }
void ui_listbox::scroll_right() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_scroll_right(); }
void ui_listbox::scroll_left() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_scroll_left(); }
void ui_listbox::set_hscroll(int pos) { static_cast<ui_listbox_lb_cpp *>(this)->cpp_set_hscroll(pos); }
void ui_listbox::scroll_line_down() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_scroll_line_down(); }
void ui_listbox::scroll_line_up() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_scroll_line_up(); }
void ui_listbox::set_vscroll(int pos, bool force) { static_cast<ui_listbox_lb_cpp *>(this)->cpp_set_vscroll(pos, force); }
int ui_listbox::process(int key) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_process(key); }
void ui_listbox::select_prev() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_select_prev(); }
void ui_listbox::select_next() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_select_next(); }
void ui_listbox::select_page_up() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_select_page_up(); }
void ui_listbox::select_page_down() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_select_page_down(); }
void ui_listbox::select_entry(ui_listbox_entry *e, bool scroll_into_view) { static_cast<ui_listbox_lb_cpp *>(this)->cpp_select_entry(e, scroll_into_view); }
void ui_listbox::dtor() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_dtor(); }
ui_listbox_text_entry::ui_listbox_text_entry() { static_cast<ui_listbox_text_entry_lb_cpp *>(this)->cpp_ctor(); }
ui_listbox_entry::ui_listbox_entry() { static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_ctor(); }
void ui_listbox_text_entry::set_text(const char *s) { static_cast<ui_listbox_text_entry_lb_cpp *>(this)->cpp_set_text(s); }
int ui_listbox_entry::line_at_y_or_none(int y) { return static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_line_at_y_or_none(y); }
void ui_listbox_entry::set_font(int font) { static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_set_font(font); }
void ui_listbox_entry::set_text(const char *s) { static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_set_text(s); }
ui_listbox::ui_listbox() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_ctor(); }
void ui_listbox::create(ui_element *window, int x, int y, int w, int h, int content_w, int content_h, int id, int flags, bool owned) { static_cast<ui_listbox_lb_cpp *>(this)->cpp_create(window, x, y, w, h, content_w, content_h, id, flags, owned); }
ui_listbox_entry *ui_listbox::get_selected() { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_get_selected(); }
bool ui_listbox::select_by_data(int data, bool scroll_into_view) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_select_by_data(data, scroll_into_view); }
bool ui_listbox::select_by_text(const char *text, bool scroll_into_view) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_select_by_text(text, scroll_into_view); }
ui_listbox_entry *ui_listbox::find_by_text(const char *text) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_find_by_text(text); }
void ui_listbox::clear_selection() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_clear_selection(); }
ui_listbox_entry *ui_listbox::add_entry(const char *text, int font, int indent, int wrap_indent, int line_spacing) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_add_entry(text, font, indent, wrap_indent, line_spacing); }
void ui_listbox::remove_entry(ui_listbox_entry *e) { static_cast<ui_listbox_lb_cpp *>(this)->cpp_remove_entry(e); }
void ui_listbox::clear() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_clear(); }
void ui_listbox::scroll_page_up() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_scroll_page_up(); }
void ui_listbox::scroll_page_down() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_scroll_page_down(); }
int ui_listbox::snap_scroll_bottom(int y) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_snap_scroll_bottom(y); }
int ui_listbox::snap_scroll_top(int y) { return static_cast<ui_listbox_lb_cpp *>(this)->cpp_snap_scroll_top(y); }
void ui_listbox::draw() { static_cast<ui_listbox_lb_cpp *>(this)->cpp_draw(); }
void ui_listbox::set_sorted(bool sorted) { static_cast<ui_listbox_lb_cpp *>(this)->cpp_set_sorted(sorted); }
ui_listbox_entry::~ui_listbox_entry() { static_cast<ui_listbox_entry_lb_cpp *>(this)->cpp_dtor(); }

void rust_listbox_frame() {}
void rust_listbox_level_loaded() {}

#endif // RUST_LISTBOX
