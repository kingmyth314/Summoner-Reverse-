// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module listbox (the list box: vsdk/unnamed_listbox_0x52ca60.cpp)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_LISTBOX. Not original code. Notes: src/rust/notes/listbox.md; the
// design is the widget lanes' (src/rust/notes/ui_gadget.md, "The widget glue design"; ui_widgets.md).
//
// With RUST_LISTBOX the unit's 56 ported members keep their C++ bodies as <class>_lb_cpp::cpp_<name> (engine/rust/listbox_rust.h).
// This file defines the public names: they are the forwarders, and clang builds the three vtables from the unchanged class
// declarations, so the slots (dtor, process, draw, the entries' set_text) point here. C++ keeps owning every list box and entry.
//
// --rust: each public name calls the Rust export rs_listbox_<name> (src/rust/pathfinding/src/listbox.rs).
//
// --rust-check: a compared function's outermost call saves what it can write (the list box, its scroll bars, every entry of its
// ring, the two line tables), runs the Rust, writes the saved state back, runs the C++ (the game goes on with the C++) and compares
// the result and the state. Trace-only (the C++ alone): what sends events (process, the select_* keys), allocates or frees (add_entry,
// remove_entry, clear, dtor, create, the constructors), draws (draw: GrTrace, GlTrace and the screen trace's draw hash), reads a
// button's click (sync_scrollbars), and wrap_text with a width callback. A list with more entries than the snapshot holds (56) is
// trace-only for that call. A call made while a comparison runs goes to the C++ body (the depth guard).
#if defined(RUST_LISTBOX) && !defined(RUST_LISTBOX_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include "engine/rust/listbox_rust.h"
#include <string.h>
#include <stdio.h>
#include <ctype.h>
#include <stdint.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/key.h"
#include "vsdk/os/plainstring.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // last: the 2D shims call the widescreen wrappers, as the unit does

// ---- The shims: the Rust's way to the C++ of other units ----------------------------------------------------------------

extern "C" {
// Virtual calls (the object's vtable decides).
bool listbox_cb_v_is_disabled(ui_listbox *l) { return l->is_disabled(); }
bool listbox_cb_v_send_event(ui_listbox *l, int event, int value) { return l->send_event(event, value); }
void listbox_cb_v_set_text(ui_listbox_entry *e, const char *s) { e->set_text(s); }
// The gadget base's members, qualified as the unit calls them; the element's set_hidden / set_visible on a scroll bar.
#ifndef RUST_LISTBOX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool listbox_cb_g_is_hidden(ui_listbox *l) { return l->ui_gadget::is_hidden(); }
bool listbox_cb_g_is_mouse_over(ui_listbox *l) { return l->is_mouse_over(); }
bool listbox_cb_g_has_hotkey(ui_listbox *l, int key) { return l->has_hotkey(key); }
void listbox_cb_g_set_focus(ui_listbox *l) { l->set_focus(); }
int listbox_cb_g_screen_x(ui_listbox *l, int off) { return l->get_screen_x(off); }
int listbox_cb_g_screen_y(ui_listbox *l, int off) { return l->get_screen_y(off); }
void listbox_cb_g_init(ui_listbox *l, ui_element *window, int type, int x, int y, int w, int h, int id, bool owned)
{
    l->init(window, type, x, y, w, h, id, owned);
}
int listbox_cb_g_process(ui_listbox *l, int key) { return l->ui_gadget::process(key); }
void listbox_cb_g_draw(ui_listbox *l) { l->ui_gadget::draw(); }
void listbox_cb_g_dtor(ui_listbox *l) { l->ui_gadget::dtor(); }
void listbox_cb_g_draw_sunken(ui_listbox *l, Color *colors, int width) { l->draw_sunken(colors, width); }
void listbox_cb_el_set_hidden(ui_slider *s, bool hide) { s->set_hidden(hide); }
void listbox_cb_el_set_visible(ui_slider *s, bool show) { s->set_visible(show); }
#endif
// The scroll bars and their buttons.
#ifndef RUST_LISTBOX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void listbox_cb_sl_set_range(ui_slider *s, int content) { s->set_range(content); }
void listbox_cb_sl_set_pos(ui_slider *s, int pos) { s->set_pos(pos); }
int listbox_cb_sl_get_pos(ui_slider *s) { return s->get_pos(); }
void listbox_cb_sl_create_scrollbar(ui_slider *s, ui_gadget *lb, bool horizontal, int marker, int id, int flags, bool owned)
{
    s->create_scrollbar(lb, horizontal, marker, id, flags, owned);
}
bool listbox_cb_btn_was_clicked(ui_button *b) { return b->was_clicked(); }
#endif
// The entries and scroll bars, allocated and deleted as the unit's types (add_entry; remove_entry and clear; the destructor deletes as
// the base). Not in tools/rust-listbox-difftest.mjs (LISTBOX_DIFFTEST): the test defines the same four, so the objects get its vtables.
#ifndef LISTBOX_DIFFTEST
ui_slider *listbox_cb_sl_new() { return new ui_slider; }
ui_listbox_entry *listbox_cb_new_entry(bool preallocated)
{
    if (preallocated)
        return new ui_listbox_entry;
    return new ui_listbox_text_entry;
}
void listbox_cb_delete_entry(ui_listbox_entry *e, bool preallocated)
{
    if (preallocated)
        e->ui_listbox_entry::~ui_listbox_entry();
    else
        ((ui_listbox_text_entry *)e)->ui_listbox_text_entry::~ui_listbox_text_entry();
    ::operator delete(e);
}
void listbox_cb_delete_base(ui_listbox_entry *e)
{
    e->ui_listbox_entry::~ui_listbox_entry();
    ::operator delete(e);
}
#endif
// Sound, the timer, keys, strings.
#ifndef RUST_LISTBOX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void listbox_cb_play_sound(int index) { ui_play_sound(index); }
void listbox_cb_timer_set(RealtimeTimer *t, int ms) { t->SetTimeout(ms); }
int listbox_cb_timer_elapsed_ms(RealtimeTimer *t) { return t->GetElapsedTime(); }
int listbox_cb_key_to_ascii(int key) { return key_to_ascii(key); }
#endif
int listbox_cb_tolower(int c) { return tolower(c); }
#ifndef RUST_LISTBOX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void listbox_cb_trim_whitespace(char *dest, const char *src, int max) { trim_whitespace(dest, src, max); }
#endif
int listbox_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
// 2D: gr_string / gr_bitmap / set_clip are the ui_* wrappers here (ui_shift.h), as in the unit.
#ifndef RUST_LISTBOX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int listbox_cb_gr_font_height(int font) { return gr_get_font_height(font); }
char *listbox_cb_gr_fit_string(int *split, char *s, int max_w, int font) { return gr_font_fit_string(split, s, max_w, font); }
void listbox_cb_gr_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
void listbox_cb_gr_reset_clip() { gr::reset_clip(); }
void listbox_cb_gr_set_clip(int x, int y, int w, int h) { gr::set_clip(x, y, w, h); }
void listbox_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void listbox_cb_gr_set_color_ptr(Color *c) { gr_set_color_ptr(c); }
void listbox_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }
#endif
void listbox_cb_gr_string(int x, int y, const char *s, int font) { gr_string(x, y, s, font, gr_string_mode); }
}

// ---- The function table (the order of rs_listbox_counters) -------------------------------------------------------------

enum {
    F_E_WRAP_TEXT, F_E_LINE_TOP, F_E_LINE_BOTTOM, F_E_LINE_AT_Y_WITH_SPACING, F_E_LINE_AT_Y, F_LAYOUT_ENTRY, F_GET_VIEW_WIDTH,
    F_IS_ENTRY_VISIBLE, F_GET_VIEW_HEIGHT, F_IS_ENTRY_FULLY_VISIBLE, F_UPDATE_VSCROLLBAR, F_GET_CONTENT_HEIGHT, F_UPDATE_HSCROLLBAR,
    F_GET_CONTENT_WIDTH, F_RECALC_CONTENT_SIZE, F_ENTRY_AT, F_ENTRY_ABOVE, F_ENTRY_AT_Y, F_RELAYOUT_DIRTY, F_SYNC_SCROLLBARS,
    F_SCROLL_RIGHT, F_SCROLL_LEFT, F_SET_HSCROLL, F_SCROLL_LINE_DOWN, F_SCROLL_LINE_UP, F_SET_VSCROLL, F_PROCESS, F_SELECT_PREV,
    F_SELECT_NEXT, F_SELECT_PAGE_UP, F_SELECT_PAGE_DOWN, F_SELECT_ENTRY, F_DTOR, F_TE_CTOR, F_E_CTOR, F_TE_SET_TEXT,
    F_E_LINE_AT_Y_OR_NONE, F_E_SET_FONT, F_E_SET_TEXT, F_CTOR, F_CREATE, F_GET_SELECTED, F_SELECT_BY_DATA, F_SELECT_BY_TEXT,
    F_FIND_BY_TEXT, F_CLEAR_SELECTION, F_ADD_ENTRY, F_REMOVE_ENTRY, F_CLEAR, F_SCROLL_PAGE_UP, F_SCROLL_PAGE_DOWN,
    F_SNAP_SCROLL_BOTTOM, F_SNAP_SCROLL_TOP, F_DRAW, F_SET_SORTED, F_E_DTOR,
    F_COUNT
};
static_assert(F_COUNT == RS_LISTBOX_FN_COUNT, "rust_listbox: function table");
enum { E_LINES_OVERRUN = F_COUNT, E_DRAW_LINE_LONG, E_HEAD_READ };
static const char *const fn_names[F_COUNT] = {
    "ui_listbox_entry::wrap_text", "ui_listbox_entry::line_top", "ui_listbox_entry::line_bottom",
    "ui_listbox_entry::line_at_y_with_spacing", "ui_listbox_entry::line_at_y", "ui_listbox::layout_entry",
    "ui_listbox::get_view_width", "ui_listbox::is_entry_visible", "ui_listbox::get_view_height",
    "ui_listbox::is_entry_fully_visible", "ui_listbox::update_vscrollbar", "ui_listbox::get_content_height",
    "ui_listbox::update_hscrollbar", "ui_listbox::get_content_width", "ui_listbox::recalc_content_size", "ui_listbox::entry_at",
    "ui_listbox::entry_above", "ui_listbox::entry_at_y", "ui_listbox::relayout_dirty", "ui_listbox::sync_scrollbars",
    "ui_listbox::scroll_right", "ui_listbox::scroll_left", "ui_listbox::set_hscroll", "ui_listbox::scroll_line_down",
    "ui_listbox::scroll_line_up", "ui_listbox::set_vscroll", "ui_listbox::process", "ui_listbox::select_prev",
    "ui_listbox::select_next", "ui_listbox::select_page_up", "ui_listbox::select_page_down", "ui_listbox::select_entry",
    "ui_listbox::dtor", "ui_listbox_text_entry::ui_listbox_text_entry", "ui_listbox_entry::ui_listbox_entry",
    "ui_listbox_text_entry::set_text", "ui_listbox_entry::line_at_y_or_none", "ui_listbox_entry::set_font",
    "ui_listbox_entry::set_text", "ui_listbox::ui_listbox", "ui_listbox::create", "ui_listbox::get_selected",
    "ui_listbox::select_by_data", "ui_listbox::select_by_text", "ui_listbox::find_by_text", "ui_listbox::clear_selection",
    "ui_listbox::add_entry", "ui_listbox::remove_entry", "ui_listbox::clear", "ui_listbox::scroll_page_up",
    "ui_listbox::scroll_page_down", "ui_listbox::snap_scroll_bottom", "ui_listbox::snap_scroll_top", "ui_listbox::draw",
    "ui_listbox::set_sorted", "ui_listbox_entry::~ui_listbox_entry",
};
// 1 = compared, 0 = trace-only (the header names why).
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,   // wrap_text .. sync_scrollbars
    1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1,                           // scroll_right .. select_entry
    0, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1,                     // dtor .. clear_selection
    0, 0, 0, 1, 1, 1, 1, 0, 1, 0,                                 // add_entry .. ~ui_listbox_entry
};
static_assert(sizeof(fn_checked) == F_COUNT, "rust_listbox: fn_checked");

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "listbox", F_COUNT, fn_names, rs_listbox_counters, fn_checked);
#ifdef RUST_LISTBOX_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static unsigned long long not_fitted;   // compared functions run trace-only: the ring was longer than the snapshot holds

unsigned long long rust_listbox_differences() { return rg_total_diffs(&M); }

// ---- The counters' report (both modes) --------------------------------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[240];
    snprintf(extra, sizeof extra,
             "; events (Rust): more than 20 lines %llu, a drawn line of 1,024 bytes or more %llu, the ring head's fields read %llu; "
             "long lists not compared %llu",
             rs_listbox_counters[E_LINES_OVERRUN], rs_listbox_counters[E_DRAW_LINE_LONG], rs_listbox_counters[E_HEAD_READ], not_fitted);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_listbox_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        rs_listbox_fault = exp_ini_int("Debug", "RustListboxFault", 0);
        if (rs_listbox_fault)
            exp_log("rust listbox: PLANTED FAULT %d ([Debug] RustListboxFault): a test build, not a game", rs_listbox_fault);
        if (check_build)
            exp_log("rust listbox: check mode (--rust-check): the outermost call of each compared function runs the Rust and the "
                    "C++ (the C++ result is used); trace-only functions run the C++ alone");
        else
            exp_log("rust listbox: --rust: the list box unit's %d ported functions run in Rust", F_COUNT);
        break;
    case 2:
        report("5 s");
        break;
    }
}
#else
void rust_listbox_frame() {}
#endif // FIXED_BUILD

void rust_listbox_level_loaded() {}

#define LB(p) RG_CPP_REF(ui_listbox_lb_cpp, p)
#define LE(p) RG_CPP_REF(ui_listbox_entry_lb_cpp, p)
#define TE(p) RG_CPP_REF(ui_listbox_text_entry_lb_cpp, p)

// The forwarders. In --rust the Rust call; in --rust-check a compared function runs both over the snapshot `SN` (an expression that
// adds the ranges and is false when they do not fit: then the C++ alone), a trace-only one the C++ alone.
#ifndef RUST_LISTBOX_CHECK
#define TRACE(F, RS_, CPP_) return RS_
#define TRACE_S(F, RS_, CPP_) RS_   // constructors and destructors (no return of a void expression)
#define CMP_V(F, SN_, RS_, CPP_) do { RS_; return; } while (0)
#define CMP_R(F, T, SN_, RS_, CPP_) return RS_
#else
static rg_snapshot snap;
#define TRACE(F, RS_, CPP_) RG_TRACE_ONLY(&M, F, CPP_)
#define TRACE_S(F, RS_, CPP_) do { __atomic_fetch_add(&M.cpp[F], 1, __ATOMIC_RELAXED); CPP_; } while (0)
#define CMP_V(F, SN_, RS_, CPP_)                                                                                       \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP_);                                                                                        \
        rg_snap_clear(&snap);                                                                                          \
        if (!(SN_)) {                                                                                                  \
            not_fitted++;                                                                                              \
            RG_TRACE_ONLY(&M, F, CPP_);                                                                                \
        }                                                                                                              \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_save(&snap);                                                                                           \
        RS_;                                                                                                           \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        CPP_;                                                                                                          \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return;                                                                                                        \
    } while (0)
#define CMP_R(F, T, SN_, RS_, CPP_)                                                                                    \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP_);                                                                                        \
        rg_snap_clear(&snap);                                                                                          \
        if (!(SN_)) {                                                                                                  \
            not_fitted++;                                                                                              \
            RG_TRACE_ONLY(&M, F, CPP_);                                                                                \
        }                                                                                                              \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_save(&snap);                                                                                           \
        T r_ = RS_;                                                                                                    \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        T c_ = CPP_;                                                                                                   \
        rg_ck_i(&k, "result", (long long)(intptr_t)r_, (long long)(intptr_t)c_);                                       \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return c_;                                                                                                     \
    } while (0)

// What a list box function can write: the list box, its scroll bars, every entry of its ring and the line tables. False when the
// ring is longer than the snapshot holds (or not a ring within that many steps).
enum { SNAP_MAX_ENTRIES = 56 };
static bool snap_listbox(ui_listbox *l)
{
    rg_snap_add(&snap, "listbox", l, sizeof(ui_listbox));
    if (l->vscrollbar)
        rg_snap_add(&snap, "vscrollbar", l->vscrollbar, sizeof(ui_slider));
    if (l->hscrollbar)
        rg_snap_add(&snap, "hscrollbar", l->hscrollbar, sizeof(ui_slider));
    rg_snap_add(&snap, "ui_listbox_line_starts", ui_listbox_line_starts, sizeof ui_listbox_line_starts);
    rg_snap_add(&snap, "ui_listbox_line_lengths", ui_listbox_line_lengths, sizeof ui_listbox_line_lengths);
    int n = 0;
    for (ui_listbox_entry *e = l->entries.next; e != &l->entries; e = e->next) {
        if (++n > SNAP_MAX_ENTRIES)
            return false;
        rg_snap_add(&snap, "entry", e, sizeof(ui_listbox_entry));
    }
    return snap.overflow == snap.overflow0;
}
static bool snap_entry(ui_listbox_entry *e, size_t n)
{
    rg_snap_add(&snap, "entry", e, n);
    rg_snap_add(&snap, "ui_listbox_line_starts", ui_listbox_line_starts, sizeof ui_listbox_line_starts);
    rg_snap_add(&snap, "ui_listbox_line_lengths", ui_listbox_line_lengths, sizeof ui_listbox_line_lengths);
    return true;
}
#endif
#define SN_LB snap_listbox(this)
#define SN_E snap_entry(this, sizeof(ui_listbox_entry))

// ---- ui_listbox_entry, ui_listbox_text_entry ---------------------------------------------------------------------------------

int ui_listbox_entry::wrap_text(int width, int y, int (*width_cb)(int y, int line_h))
{
#ifdef RUST_LISTBOX_CHECK
    if (width_cb)   // a C++ callback (none is set in the game: wrap_width_cb stays 0)
        TRACE(F_E_WRAP_TEXT, , LE(this)->cpp_wrap_text(width, y, width_cb));
#endif
    CMP_R(F_E_WRAP_TEXT, int, SN_E, rs_listbox_e_wrap_text(this, width, y, width_cb), LE(this)->cpp_wrap_text(width, y, width_cb));
}
int ui_listbox_entry::line_top(int line) { CMP_R(F_E_LINE_TOP, int, SN_E, rs_listbox_e_line_top(this, line), LE(this)->cpp_line_top(line)); }
int ui_listbox_entry::line_bottom(int line) { CMP_R(F_E_LINE_BOTTOM, int, SN_E, rs_listbox_e_line_bottom(this, line), LE(this)->cpp_line_bottom(line)); }
int ui_listbox_entry::line_at_y_with_spacing(int y)
{
    CMP_R(F_E_LINE_AT_Y_WITH_SPACING, int, SN_E, rs_listbox_e_line_at_y_with_spacing(this, y), LE(this)->cpp_line_at_y_with_spacing(y));
}
int ui_listbox_entry::line_at_y(int y) { CMP_R(F_E_LINE_AT_Y, int, SN_E, rs_listbox_e_line_at_y(this, y), LE(this)->cpp_line_at_y(y)); }
int ui_listbox_entry::line_at_y_or_none(int y)
{
    CMP_R(F_E_LINE_AT_Y_OR_NONE, int, SN_E, rs_listbox_e_line_at_y_or_none(this, y), LE(this)->cpp_line_at_y_or_none(y));
}
ui_listbox_entry::ui_listbox_entry() { TRACE_S(F_E_CTOR, rs_listbox_e_ctor(this), LE(this)->cpp_ctor()); }
ui_listbox_entry::~ui_listbox_entry() { TRACE_S(F_E_DTOR, rs_listbox_e_dtor(this), LE(this)->cpp_dtor()); }
void ui_listbox_entry::set_font(int font) { CMP_V(F_E_SET_FONT, SN_E, rs_listbox_e_set_font(this, font), LE(this)->cpp_set_font(font)); }
void ui_listbox_entry::set_text(const char *s) { CMP_V(F_E_SET_TEXT, SN_E, rs_listbox_e_set_text(this, s), LE(this)->cpp_set_text(s)); }
ui_listbox_text_entry::ui_listbox_text_entry() { TRACE_S(F_TE_CTOR, rs_listbox_te_ctor(this), TE(this)->cpp_ctor()); }
void ui_listbox_text_entry::set_text(const char *s)
{
    CMP_V(F_TE_SET_TEXT, snap_entry(this, sizeof(ui_listbox_text_entry)), rs_listbox_te_set_text(this, s), TE(this)->cpp_set_text(s));
}

// ---- ui_listbox ---------------------------------------------------------------------------------------------------------

int ui_listbox::layout_entry(ui_listbox_entry *e, int y)
{
#ifdef RUST_LISTBOX_CHECK
    if (wrap_width_cb)
        TRACE(F_LAYOUT_ENTRY, , LB(this)->cpp_layout_entry(e, y));
#endif
    // The entry need not be in the ring (add_entry lays it out first).
    CMP_R(F_LAYOUT_ENTRY, int, (SN_LB && snap_entry(e, sizeof(ui_listbox_entry))), rs_listbox_layout_entry(this, e, y),
          LB(this)->cpp_layout_entry(e, y));
}
int ui_listbox::get_view_width() { CMP_R(F_GET_VIEW_WIDTH, int, SN_LB, rs_listbox_get_view_width(this), LB(this)->cpp_get_view_width()); }
int ui_listbox::get_view_height() { CMP_R(F_GET_VIEW_HEIGHT, int, SN_LB, rs_listbox_get_view_height(this), LB(this)->cpp_get_view_height()); }
int ui_listbox::get_content_width() { CMP_R(F_GET_CONTENT_WIDTH, int, SN_LB, rs_listbox_get_content_width(this), LB(this)->cpp_get_content_width()); }
int ui_listbox::get_content_height()
{
    CMP_R(F_GET_CONTENT_HEIGHT, int, SN_LB, rs_listbox_get_content_height(this), LB(this)->cpp_get_content_height());
}
bool ui_listbox::is_entry_visible(ui_listbox_entry *e)
{
    CMP_R(F_IS_ENTRY_VISIBLE, bool, SN_LB, rs_listbox_is_entry_visible(this, e), LB(this)->cpp_is_entry_visible(e));
}
bool ui_listbox::is_entry_fully_visible(ui_listbox_entry *e)
{
    CMP_R(F_IS_ENTRY_FULLY_VISIBLE, bool, SN_LB, rs_listbox_is_entry_fully_visible(this, e), LB(this)->cpp_is_entry_fully_visible(e));
}
void ui_listbox::update_vscrollbar() { CMP_V(F_UPDATE_VSCROLLBAR, SN_LB, rs_listbox_update_vscrollbar(this), LB(this)->cpp_update_vscrollbar()); }
void ui_listbox::update_hscrollbar() { CMP_V(F_UPDATE_HSCROLLBAR, SN_LB, rs_listbox_update_hscrollbar(this), LB(this)->cpp_update_hscrollbar()); }
void ui_listbox::recalc_content_size()
{
    CMP_V(F_RECALC_CONTENT_SIZE, SN_LB, rs_listbox_recalc_content_size(this), LB(this)->cpp_recalc_content_size());
}
ui_listbox_entry *ui_listbox::entry_at(int x, int y, bool clamp)
{
    CMP_R(F_ENTRY_AT, ui_listbox_entry *, SN_LB, rs_listbox_entry_at(this, x, y, clamp), LB(this)->cpp_entry_at(x, y, clamp));
}
ui_listbox_entry *ui_listbox::entry_above(int y) { CMP_R(F_ENTRY_ABOVE, ui_listbox_entry *, SN_LB, rs_listbox_entry_above(this, y), LB(this)->cpp_entry_above(y)); }
ui_listbox_entry *ui_listbox::entry_at_y(int y) { CMP_R(F_ENTRY_AT_Y, ui_listbox_entry *, SN_LB, rs_listbox_entry_at_y(this, y), LB(this)->cpp_entry_at_y(y)); }
void ui_listbox::relayout_dirty()
{
#ifdef RUST_LISTBOX_CHECK
    if (wrap_width_cb)
        TRACE(F_RELAYOUT_DIRTY, , LB(this)->cpp_relayout_dirty());
#endif
    CMP_V(F_RELAYOUT_DIRTY, SN_LB, rs_listbox_relayout_dirty(this), LB(this)->cpp_relayout_dirty());
}
void ui_listbox::sync_scrollbars() { TRACE(F_SYNC_SCROLLBARS, rs_listbox_sync_scrollbars(this), LB(this)->cpp_sync_scrollbars()); }
void ui_listbox::scroll_right() { CMP_V(F_SCROLL_RIGHT, SN_LB, rs_listbox_scroll_right(this), LB(this)->cpp_scroll_right()); }
void ui_listbox::scroll_left() { CMP_V(F_SCROLL_LEFT, SN_LB, rs_listbox_scroll_left(this), LB(this)->cpp_scroll_left()); }
void ui_listbox::set_hscroll(int pos) { CMP_V(F_SET_HSCROLL, SN_LB, rs_listbox_set_hscroll(this, pos), LB(this)->cpp_set_hscroll(pos)); }
void ui_listbox::scroll_line_down() { CMP_V(F_SCROLL_LINE_DOWN, SN_LB, rs_listbox_scroll_line_down(this), LB(this)->cpp_scroll_line_down()); }
void ui_listbox::scroll_line_up() { CMP_V(F_SCROLL_LINE_UP, SN_LB, rs_listbox_scroll_line_up(this), LB(this)->cpp_scroll_line_up()); }
void ui_listbox::set_vscroll(int pos, bool force)
{
    CMP_V(F_SET_VSCROLL, SN_LB, rs_listbox_set_vscroll(this, pos, force), LB(this)->cpp_set_vscroll(pos, force));
}
int ui_listbox::process(int key) { TRACE(F_PROCESS, rs_listbox_process(this, key), LB(this)->cpp_process(key)); }
void ui_listbox::select_prev() { TRACE(F_SELECT_PREV, rs_listbox_select_prev(this), LB(this)->cpp_select_prev()); }
void ui_listbox::select_next() { TRACE(F_SELECT_NEXT, rs_listbox_select_next(this), LB(this)->cpp_select_next()); }
void ui_listbox::select_page_up() { TRACE(F_SELECT_PAGE_UP, rs_listbox_select_page_up(this), LB(this)->cpp_select_page_up()); }
void ui_listbox::select_page_down() { TRACE(F_SELECT_PAGE_DOWN, rs_listbox_select_page_down(this), LB(this)->cpp_select_page_down()); }
void ui_listbox::select_entry(ui_listbox_entry *e, bool scroll_into_view)
{
    CMP_V(F_SELECT_ENTRY, SN_LB, rs_listbox_select_entry(this, e, scroll_into_view), LB(this)->cpp_select_entry(e, scroll_into_view));
}
void ui_listbox::dtor() { TRACE(F_DTOR, rs_listbox_dtor(this), LB(this)->cpp_dtor()); }
ui_listbox::ui_listbox() { TRACE_S(F_CTOR, rs_listbox_ctor(this), LB(this)->cpp_ctor()); }
void ui_listbox::create(ui_element *window, int x, int y, int w, int h, int content_w, int content_h, int id, int flags, bool owned)
{
    TRACE(F_CREATE, rs_listbox_create(this, window, x, y, w, h, content_w, content_h, id, flags, owned),
          LB(this)->cpp_create(window, x, y, w, h, content_w, content_h, id, flags, owned));
}
ui_listbox_entry *ui_listbox::get_selected() { CMP_R(F_GET_SELECTED, ui_listbox_entry *, SN_LB, rs_listbox_get_selected(this), LB(this)->cpp_get_selected()); }
bool ui_listbox::select_by_data(int data, bool scroll_into_view)
{
    CMP_R(F_SELECT_BY_DATA, bool, SN_LB, rs_listbox_select_by_data(this, data, scroll_into_view), LB(this)->cpp_select_by_data(data, scroll_into_view));
}
bool ui_listbox::select_by_text(const char *text, bool scroll_into_view)
{
    CMP_R(F_SELECT_BY_TEXT, bool, SN_LB, rs_listbox_select_by_text(this, text, scroll_into_view), LB(this)->cpp_select_by_text(text, scroll_into_view));
}
ui_listbox_entry *ui_listbox::find_by_text(const char *text)
{
    CMP_R(F_FIND_BY_TEXT, ui_listbox_entry *, SN_LB, rs_listbox_find_by_text(this, text), LB(this)->cpp_find_by_text(text));
}
void ui_listbox::clear_selection() { CMP_V(F_CLEAR_SELECTION, SN_LB, rs_listbox_clear_selection(this), LB(this)->cpp_clear_selection()); }
ui_listbox_entry *ui_listbox::add_entry(const char *text, int font, int indent, int wrap_indent, int line_spacing)
{
    TRACE(F_ADD_ENTRY, rs_listbox_add_entry(this, text, font, indent, wrap_indent, line_spacing),
          LB(this)->cpp_add_entry(text, font, indent, wrap_indent, line_spacing));
}
void ui_listbox::remove_entry(ui_listbox_entry *e) { TRACE(F_REMOVE_ENTRY, rs_listbox_remove_entry(this, e), LB(this)->cpp_remove_entry(e)); }
void ui_listbox::clear() { TRACE(F_CLEAR, rs_listbox_clear(this), LB(this)->cpp_clear()); }
void ui_listbox::scroll_page_up() { CMP_V(F_SCROLL_PAGE_UP, SN_LB, rs_listbox_scroll_page_up(this), LB(this)->cpp_scroll_page_up()); }
void ui_listbox::scroll_page_down() { CMP_V(F_SCROLL_PAGE_DOWN, SN_LB, rs_listbox_scroll_page_down(this), LB(this)->cpp_scroll_page_down()); }
int ui_listbox::snap_scroll_bottom(int y)
{
    CMP_R(F_SNAP_SCROLL_BOTTOM, int, SN_LB, rs_listbox_snap_scroll_bottom(this, y), LB(this)->cpp_snap_scroll_bottom(y));
}
int ui_listbox::snap_scroll_top(int y) { CMP_R(F_SNAP_SCROLL_TOP, int, SN_LB, rs_listbox_snap_scroll_top(this, y), LB(this)->cpp_snap_scroll_top(y)); }
void ui_listbox::draw() { TRACE(F_DRAW, rs_listbox_draw(this), LB(this)->cpp_draw()); }
void ui_listbox::set_sorted(bool sorted) { CMP_V(F_SET_SORTED, SN_LB, rs_listbox_set_sorted(this, sorted), LB(this)->cpp_set_sorted(sorted)); }

#endif // RUST_LISTBOX
