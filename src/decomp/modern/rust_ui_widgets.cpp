// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module ui_widgets (the widgets, part 2:
// ui_element, the UI manager, the slider unit, checkbox, inputbox, ui_container) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_UI_WIDGETS. Not original code. Notes: src/rust/notes/ui_widgets.md; the design:
// src/rust/notes/ui_gadget.md, "The widget glue design".
//
// With RUST_UI_WIDGETS the six units' 74 ported members keep their C++ bodies as <class>_uw_cpp::cpp_<name> (free
// functions cpp_<name>; engine/rust/ui_widgets_rust.h). This file defines the public names: they are the forwarders,
// and clang builds every vtable from the unchanged class declarations, so the slots point here.
//
// --rust: each public name calls the Rust export rs_ui_widgets_<name> (src/rust/pathfinding/src/ui_widgets.rs).
//
// --rust-check: a compared function's outermost call saves what it can write (the object, the out-parameters, the
// globals it writes), runs the Rust, writes the saved state back, runs the C++ (the game goes on with the C++), and
// compares results and state. Trace-only (the C++ alone): everything that can reach a window callback (send_event),
// draws (the acceptance is GrTrace and the screen trace's draw hash), plays a sound, allocates or frees, links a gadget
// into a window, polls the mouse, sets a timer or loads a bitmap. Some functions are compared only on the calls that
// cannot do any of that (set_hidden / set_visible when the focus stays, set_disabled / set_enabled when nothing
// changes, ui_init once initialised, is_char_allowed without a filter). A call made while a comparison runs goes to the
// C++ body (the depth guard).
#if defined(RUST_UI_WIDGETS) && !defined(RUST_UI_WIDGETS_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include "engine/rust/ui_widgets_rust.h"   // first (the final-class device)
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <ctype.h>
#include <stdint.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/debug.h"
#include "vsdk/snd/snd.h"
#include "vsdk/bmpman/bmpman.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // last: the 2D shims call the widescreen wrappers, as the units do

extern int game_mouse_z;

// ---- The shims: the Rust's way to the C++ of other units ----------------------------------------------------------------

extern "C" {
// Virtual calls: the object's vtable decides (the other lane's forwarder, a window, a list box).
bool ui_widgets_cb_v_send_event(ui_element *e, int event, int value) { return e->send_event(event, value); }
bool ui_widgets_cb_v_is_disabled(ui_element *e) { return e->is_disabled(); }
int ui_widgets_cb_v_get_mask_pixel(ui_gadget *g, int x, int y) { return g->get_mask_pixel(x, y); }
// The gadget lane's members, qualified as the units call them.
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_widgets_cb_g_process(ui_gadget *g, int key) { return g->ui_gadget::process(key); }
void ui_widgets_cb_g_draw(ui_gadget *g) { g->ui_gadget::draw(); }
void ui_widgets_cb_g_dtor(ui_gadget *g) { g->ui_gadget::dtor(); }
void ui_widgets_cb_g_init(ui_gadget *g, ui_element *window, int type, int x, int y, int w, int h, int id, bool owned)
{
    g->init(window, type, x, y, w, h, id, owned);
}
int ui_widgets_cb_g_screen_x(ui_gadget *g, int off) { return g->get_screen_x(off); }
int ui_widgets_cb_g_screen_y(ui_gadget *g, int off) { return g->get_screen_y(off); }
bool ui_widgets_cb_g_is_mouse_over(ui_gadget *g) { return g->is_mouse_over(); }
bool ui_widgets_cb_g_is_selected(ui_gadget *g) { return g->is_selected(); }
bool ui_widgets_cb_g_has_hotkey(ui_gadget *g, int key) { return g->has_hotkey(key); }
void ui_widgets_cb_g_set_focus(ui_gadget *g) { g->set_focus(); }
void ui_widgets_cb_g_set_parent(ui_gadget *g, ui_gadget *parent) { g->set_parent(parent); }
ui_element *ui_widgets_cb_g_get_window(ui_gadget *g) { return g->get_window(); }
int ui_widgets_cb_g_get_type(ui_gadget *g) { return g->get_type(); }
ui_gadget *ui_widgets_cb_g_first_child(ui_gadget *g) { return g->get_first_child(); }
ui_gadget *ui_widgets_cb_g_next_sibling(ui_gadget *g) { return g->get_next_sibling(); }
bool ui_widgets_cb_g_is_hidden(ui_gadget *g) { return g->ui_gadget::is_hidden(); }
bool ui_widgets_cb_g_is_shown(ui_gadget *g) { return g->ui_gadget::is_shown(); }
#endif
// ui_button, ui_state_bitmap.
ui_button *ui_widgets_cb_btn_new() { return new ui_button; }
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_widgets_cb_btn_create(ui_button *b, ui_element *window, int x, int y, int w, int h, int id, int flags, bool owned)
{
    b->create(window, x, y, w, h, id, flags, owned);
}
bool ui_widgets_cb_btn_was_clicked(ui_button *b) { return b->was_clicked(); }
int ui_widgets_cb_btn_get_flags(ui_button *b) { return b->get_flags(); }
void ui_widgets_cb_btn_drag_origin(ui_button *b, int *x, int *y) { b->get_drag_origin(x, y); }
const char *ui_widgets_cb_btn_get_text(ui_button *b) { return b->get_text(); }
bool ui_widgets_cb_bm_draw(ui_state_bitmap *s, int x, int y, int w, int h, int u, int v) { return s->draw(x, y, w, h, u, v); }
#endif
// The list box and the window (C++ this round).
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_widgets_cb_lb_view_width(ui_listbox *lb) { return lb->get_view_width(); }
int ui_widgets_cb_lb_view_height(ui_listbox *lb) { return lb->get_view_height(); }
int ui_widgets_cb_lb_content_width(ui_listbox *lb) { return lb->get_content_width(); }
int ui_widgets_cb_lb_content_height(ui_listbox *lb) { return lb->get_content_height(); }
void ui_widgets_cb_win_draw(ui_window *w) { w->draw(); }
int ui_widgets_cb_win_process(ui_window *w, int key) { return w->process(key); }
ui_gadget *ui_widgets_cb_win_gadget_at(ui_window *w, int x, int y) { return w->gadget_at(x, y); }
int ui_widgets_cb_win_mask_pixel(ui_window *w, int x, int y) { return w->get_mask_pixel(x, y); }
#endif
bool ui_widgets_cb_win_is_disabled(ui_window *w) { return w->is_disabled(); }
// 2D: gr_rect / gr_line / gr_string / gr_bitmap / set_clip / gr_screen_* are the ui_* wrappers here (ui_shift.h).
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_widgets_cb_gr_reset_clip() { gr::reset_clip(); }
void ui_widgets_cb_gr_set_clip(int x, int y, int w, int h) { gr::set_clip(x, y, w, h); }
void ui_widgets_cb_gr_set_color_ptr(Color *c) { gr_set_color_ptr(c); }
void ui_widgets_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
#endif
void ui_widgets_cb_gr_rect(int x, int y, int w, int h) { gr_rect(x, y, w, h, gr_rect_mode, 1.0f); }
void ui_widgets_cb_gr_line(float x1, float y1, float x2, float y2) { gr_line(x1, y1, x2, y2, gr_line_mode); }
void ui_widgets_cb_gr_string(int x, int y, const char *s, int font) { gr_string(x, y, s, font, gr_string_mode); }
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_widgets_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }
void ui_widgets_cb_gr_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
int ui_widgets_cb_gr_font_height(int font) { return gr_get_font_height(font); }
int ui_widgets_cb_gr_font_height2(int font) { return gr_get_font_height2(font); }
int ui_widgets_cb_gr_screen_width() { return gr_screen_width(); }
int ui_widgets_cb_gr_screen_height() { return gr_screen_height(); }
#endif
// Input, sound, timers, keys, the C runtime's character classes.
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool ui_widgets_cb_mouse_was_pressed(int b) { return mouse_was_pressed(b); }
bool ui_widgets_cb_mouse_was_released(int b) { return mouse_was_released(b); }
bool ui_widgets_cb_mouse_was_double_clicked(int b) { return mouse_was_double_clicked(b); }
bool ui_widgets_cb_mouse_is_down(int b) { return mouse_is_down(b); }
int ui_widgets_cb_mouse_get_pos(int *x, int *y, int *z) { return mouse_get_pos(x, y, z); }
void ui_widgets_cb_mouse_get_delta(int *x, int *y, int *wheel) { mouse_get_delta(x, y, wheel); }
void ui_widgets_cb_mouse_clear_clicks() { mouse_clear_clicks(); }
#endif
void ui_widgets_cb_snd_play(int handle) { snd_play(handle, 1.0f, 0.0f, 0, 0); }
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_widgets_cb_timer_set(RealtimeTimer *t, int ms) { t->SetTimeout(ms); }
bool ui_widgets_cb_timer_elapsed(RealtimeTimer *t) { return t->elapsed(); }
int ui_widgets_cb_key_to_ascii(int key) { return key_to_ascii(key); }
#endif
int ui_widgets_cb_isdigit(int c) { return isdigit(c); }
int ui_widgets_cb_isupper(int c) { return isupper(c); }
int ui_widgets_cb_islower(int c) { return islower(c); }
// Allocation, bitmaps, the start-up registration, the colour sets.
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
ui_tooltip *ui_widgets_cb_new_tooltip() { return new ui_tooltip; }
#endif
void ui_widgets_cb_delete_tooltip(ui_tooltip *t) { delete t; }
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_widgets_cb_bm_load(const char *name) { return bm_load(name, -1, -1); }
void ui_widgets_cb_bm_unlock(int bm) { bm_unlock(bm); }
void ui_widgets_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
int ui_widgets_cb_bm_lock(int bm, ubyte **data) { return bm_lock(bm, data, &bm_lock_format_unused); }
#endif
void ui_widgets_cb_mask_load_error(const char *name)
{
    char error[256];
    sprintf(error, "Could not load in \"%s\"!", name);
    for (;;)
        DebugError("D:\\projects\\Summoner\\pccode\\vsdk\\ui\\ui_container.cpp", 266, error);
}
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ui_widgets_cb_bm_real_point(int bm, int *x, int *y, int w) { return exp_bm_real_point(bm, x, y, w); }
#endif
void ui_widgets_cb_register_atexit_nop() { atexit(atexit_nop_52f710); }
#ifndef RUST_UI_WIDGETS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_widgets_cb_color_set(Color *c, int r, int g, int b, int a) { c->set(r, g, b, a); }
#endif
}

// ---- The function table (the order of rs_ui_widgets_counters) -------------------------------------------------------

enum {
    F_EL_DTOR, F_EL_INIT, F_EL_GET_KIND, F_EL_SET_POSITION, F_EL_GET_POSITION, F_EL_SET_SIZE, F_EL_GET_SIZE,
    F_EL_SET_HIDDEN, F_EL_SET_VISIBLE, F_EL_SET_DISABLED, F_EL_SET_ENABLED, F_EL_IS_HIDDEN, F_EL_IS_SHOWN,
    F_EL_IS_DISABLED, F_ATEXIT_NOP, F_PLAY_SOUND, F_UI_INIT, F_UI_DRAW, F_UI_PROCESS, F_PUSH_GROUP, F_POP_GROUP,
    F_CT_GET_MASK_BUFFER, F_WIN_GET_MASK_DATA, F_DRAW_BEVEL, F_DRAW_RAISED, F_G_FILL_INSET, F_G_DRAW_BEVEL,
    F_G_DRAW_RAISED, F_G_DRAW_SUNKEN, F_SL_GET_MARKER_RECT, F_SL_PROCESS, F_SL_CREATE, F_SL_SET_TOOLTIP, F_SL_GET_POS,
    F_SL_SET_POS, F_SL_SET_MARKER_SIZE, F_SL_SET_PAGE_SIZE, F_SL_DRAW, F_SL_CREATE_SCROLLBAR, F_SL_SET_RANGE,
    F_SL_UPDATE_MARKER, F_TT_DRAW, F_CB_PROCESS, F_CB_DTOR, F_CB_CREATE, F_CB_SET_TOOLTIP, F_CB_TOGGLE,
    F_CB_SET_CHECKED, F_CB_IS_CHECKED, F_CB_DRAW, F_CB_IS_SELECTABLE, F_RB_PROCESS, F_RB_CREATE, F_CB_LINE,
    F_IB_NUMPAD, F_IB_IS_CHAR_ALLOWED, F_IB_PROCESS, F_IB_DTOR, F_IB_CREATE, F_IB_SET_TOOLTIP, F_IB_SET_VALID,
    F_IB_SET_INVALID, F_IB_SET_TEXT, F_IB_GET_TEXT, F_IB_DRAW, F_IB_IS_SELECTABLE, F_CT_PROCESS, F_CT_DTOR,
    F_CT_CREATE, F_CT_SET_TOOLTIP, F_CT_SET_LABEL, F_CT_LOAD_MASK, F_CT_SET_MASK, F_CT_GET_MASK_PIXEL, F_CT_DRAW,
    F_COUNT
};
static_assert(F_COUNT == RS_UI_WIDGETS_FN_COUNT, "rust_ui_widgets: function table");
enum { E_SET_INDEX_HIGH = F_COUNT, E_TEXT_OVERFLOW, E_DRAW_TAIL_PAST };
static const char *const fn_names[F_COUNT] = {
    "ui_element::dtor", "ui_element::init", "ui_element::get_kind", "ui_element::set_position",
    "ui_element::get_position", "ui_element::set_size", "ui_element::get_size", "ui_element::set_hidden",
    "ui_element::set_visible", "ui_element::set_disabled", "ui_element::set_enabled", "ui_element::is_hidden",
    "ui_element::is_shown", "ui_element::is_disabled", "atexit_nop_52f710", "ui_play_sound", "ui_init", "ui_draw",
    "ui_process", "ui_push_group", "ui_pop_group", "ui_container::get_mask_buffer", "ui_window::get_mask_data",
    "ui_draw_bevel", "ui_draw_raised", "ui_gadget::fill_inset", "ui_gadget::draw_bevel", "ui_gadget::draw_raised",
    "ui_gadget::draw_sunken", "ui_slider_base::get_marker_rect", "ui_slider_base::process", "ui_slider_base::create",
    "ui_slider_base::set_tooltip", "ui_slider_base::get_pos", "ui_slider_base::set_pos",
    "ui_slider_base::set_marker_size", "ui_slider_base::set_page_size", "ui_slider_base::draw",
    "ui_slider::create_scrollbar", "ui_slider::set_range", "ui_slider::update_marker", "ui_tooltip::draw",
    "ui_checkbox::process", "ui_checkbox::dtor", "ui_checkbox::create", "ui_checkbox::set_tooltip",
    "ui_checkbox::toggle", "ui_checkbox::set_checked", "ui_checkbox::is_checked", "ui_checkbox::draw",
    "ui_checkbox::is_selectable", "ui_radio_button::process", "ui_radio_button::create", "cb_line",
    "ui_inputbox::numpad_to_ascii", "ui_inputbox::is_char_allowed", "ui_inputbox::process", "ui_inputbox::dtor",
    "ui_inputbox::create", "ui_inputbox::set_tooltip", "ui_inputbox::set_valid_chars", "ui_inputbox::set_invalid_chars",
    "ui_inputbox::set_text", "ui_inputbox::get_text", "ui_inputbox::draw", "ui_inputbox::is_selectable",
    "ui_container::process", "ui_container::dtor", "ui_container::create", "ui_container::set_tooltip",
    "ui_container::set_label", "ui_container::load_mask_bitmap", "ui_container::set_mask_bitmap",
    "ui_container::get_mask_pixel", "ui_container::draw",
};
// 1 = compared (on the calls the notes name), 0 = trace-only. cb_line is the checkbox draw's static helper (no public
// name: it runs inside the Rust draw only).
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 0, 1, 1, 1, 1,   // element, manager
    0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 0,               // slider unit
    0, 0, 0, 0, 1, 1, 1, 0, 1, 0, 0, 0,                                    // checkbox
    1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 1,                                    // input box
    0, 0, 0, 0, 1, 0, 0, 1, 0,                                             // container
};
static_assert(sizeof(fn_checked) == F_COUNT, "rust_ui_widgets: fn_checked");

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ui_widgets", F_COUNT, fn_names, rs_ui_widgets_counters, fn_checked);
#ifdef RUST_UI_WIDGETS_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

extern "C" int rs_ui_widgets_fault;   // the planted faults (ui_widgets.rs); [Debug] RustUiWidgetsFault, 0 = none

unsigned long long rust_ui_widgets_differences() { return rg_total_diffs(&M); }

// ---- The counters' report (both modes) --------------------------------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[240];
    snprintf(extra, sizeof extra,
             "; events (Rust): set character >= 128 %llu, text copy past 256 bytes %llu, input box tail past the "
             "terminator (settled) %llu",
             rs_ui_widgets_counters[E_SET_INDEX_HIGH], rs_ui_widgets_counters[E_TEXT_OVERFLOW],
             rs_ui_widgets_counters[E_DRAW_TAIL_PAST]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_ui_widgets_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        rs_ui_widgets_fault = exp_ini_int("Debug", "RustUiWidgetsFault", 0);
        if (rs_ui_widgets_fault)
            exp_log("rust ui_widgets: PLANTED FAULT %d ([Debug] RustUiWidgetsFault): a test build, not a game", rs_ui_widgets_fault);
        if (check_build)
            exp_log("rust ui_widgets: check mode (--rust-check): the outermost call of each compared function runs the "
                    "Rust and the C++ (the C++ result is used); trace-only functions run the C++ alone");
        else
            exp_log("rust ui_widgets: --rust: the widget units' %d ported functions run in Rust", F_COUNT - 1);
        break;
    case 2:
        report("5 s");
        break;
    }
}
#else
void rust_ui_widgets_frame() {}
#endif // FIXED_BUILD

void rust_ui_widgets_level_loaded() {}

#define EL(p) RG_CPP_REF(ui_element_uw_cpp, p)
#define GD(p) RG_CPP_REF(ui_gadget_uw_cpp, p)
#define SB(p) RG_CPP_REF(ui_slider_base_uw_cpp, p)
#define SL(p) RG_CPP_REF(ui_slider_uw_cpp, p)
#define TT(p) RG_CPP_REF(ui_tooltip_uw_cpp, p)
#define CB(p) RG_CPP_REF(ui_checkbox_uw_cpp, p)
#define RB(p) RG_CPP_REF(ui_radio_button_uw_cpp, p)
#define IB(p) RG_CPP_REF(ui_inputbox_uw_cpp, p)
#define CT(p) RG_CPP_REF(ui_container_uw_cpp, p)
#define WN(p) RG_CPP_REF(ui_window_uw_cpp, p)

// The forwarders. FWD(F, rust call, C++ call, compare): in --rust the Rust call; in --rust-check `compare` (a block
// using the C++ call), or the C++ alone for a trace-only function.
#ifndef RUST_UI_WIDGETS_CHECK
#define TRACE(F, RS_, CPP_) return RS_
#define CMP_V(F, SNAPS_, RS_, CPP_) do { RS_; return; } while (0)
#define CMP_R(F, T, SNAPS_, RS_, CPP_) return RS_
#else
static rg_snapshot snap;
#define TRACE(F, RS_, CPP_) RG_TRACE_ONLY(&M, F, CPP_)
// A void function compared over `snap` (statements adding the ranges).
#define CMP_V(F, SNAPS_, RS_, CPP_)                                                                                   \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP_);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        SNAPS_;                                                                                                     \
        rg_snap_save(&snap);                                                                                           \
        RS_;                                                                                                            \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        CPP_;                                                                                                           \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return;                                                                                                        \
    } while (0)
// A function returning T (an integer, a bool or a pointer), compared on the result and `snap`.
#define CMP_R(F, T, SNAPS_, RS_, CPP_)                                                                                \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP_);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        SNAPS_;                                                                                                     \
        rg_snap_save(&snap);                                                                                           \
        T r_ = RS_;                                                                                                     \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        T c_ = CPP_;                                                                                                    \
        rg_ck_i(&k, "result", (long long)(intptr_t)r_, (long long)(intptr_t)c_);                                       \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return c_;                                                                                                     \
    } while (0)
#endif
#define SNAP(p, n) rg_snap_add(&snap, #p, (void *)(p), n)
#define SNAP_OBJ(T) SNAP(this, sizeof(T))

// ---- vsdk/unnamed_ui_element_0x542cd0.cpp ------------------------------------------------------------------------------

void ui_element::dtor() { TRACE(F_EL_DTOR, rs_ui_widgets_el_dtor(this), EL(this)->cpp_dtor()); }
void ui_element::init(int kind, int x, int y, int w, int h, int id)
{
    CMP_V(F_EL_INIT, (SNAP_OBJ(ui_element), SNAP(&ui_next_auto_id, sizeof(int))),
          rs_ui_widgets_el_init(this, kind, x, y, w, h, id), EL(this)->cpp_init(kind, x, y, w, h, id));
}
int ui_element::get_kind() { CMP_R(F_EL_GET_KIND, int, SNAP_OBJ(ui_element), rs_ui_widgets_el_get_kind(this), EL(this)->cpp_get_kind()); }
void ui_element::set_position(int x, int y)
{
    CMP_V(F_EL_SET_POSITION, SNAP_OBJ(ui_element), rs_ui_widgets_el_set_position(this, x, y), EL(this)->cpp_set_position(x, y));
}
void ui_element::get_position(int *x, int *y)
{
    CMP_V(F_EL_GET_POSITION, (SNAP_OBJ(ui_element), SNAP(x, sizeof(int)), SNAP(y, sizeof(int))),
          rs_ui_widgets_el_get_position(this, x, y), EL(this)->cpp_get_position(x, y));
}
void ui_element::set_size(int w, int h)
{
    CMP_V(F_EL_SET_SIZE, SNAP_OBJ(ui_element), rs_ui_widgets_el_set_size(this, w, h), EL(this)->cpp_set_size(w, h));
}
void ui_element::get_size(int *w, int *h)
{
    CMP_V(F_EL_GET_SIZE, (SNAP_OBJ(ui_element), SNAP(w, sizeof(int)), SNAP(h, sizeof(int))),
          rs_ui_widgets_el_get_size(this, w, h), EL(this)->cpp_get_size(w, h));
}
// Compared only when the focus stays (else event 4 goes to the window callback: trace-only for that call).
void ui_element::set_hidden(bool hide)
{
#ifdef RUST_UI_WIDGETS_CHECK
    if (ui_current_gadget == (ui_gadget *)this && hide)
        TRACE(F_EL_SET_HIDDEN, , EL(this)->cpp_set_hidden(hide));
#endif
    CMP_V(F_EL_SET_HIDDEN, (SNAP_OBJ(ui_element), SNAP(&ui_current_gadget, sizeof(void *))),
          rs_ui_widgets_el_set_hidden(this, hide), EL(this)->cpp_set_hidden(hide));
}
void ui_element::set_visible(bool show)
{
#ifdef RUST_UI_WIDGETS_CHECK
    if (ui_current_gadget == (ui_gadget *)this && !show)
        TRACE(F_EL_SET_VISIBLE, , EL(this)->cpp_set_visible(show));
#endif
    CMP_V(F_EL_SET_VISIBLE, (SNAP_OBJ(ui_element), SNAP(&ui_current_gadget, sizeof(void *))),
          rs_ui_widgets_el_set_visible(this, show), EL(this)->cpp_set_visible(show));
}
// Compared only when nothing changes (a change sends events 4 / 9 / 10).
void ui_element::set_disabled(bool d)
{
#ifdef RUST_UI_WIDGETS_CHECK
    if (disabled != d)
        TRACE(F_EL_SET_DISABLED, , EL(this)->cpp_set_disabled(d));
#endif
    CMP_V(F_EL_SET_DISABLED, SNAP_OBJ(ui_element), rs_ui_widgets_el_set_disabled(this, d), EL(this)->cpp_set_disabled(d));
}
void ui_element::set_enabled(bool enabled)
{
#ifdef RUST_UI_WIDGETS_CHECK
    if (disabled == enabled)
        TRACE(F_EL_SET_ENABLED, , EL(this)->cpp_set_enabled(enabled));
#endif
    CMP_V(F_EL_SET_ENABLED, SNAP_OBJ(ui_element), rs_ui_widgets_el_set_enabled(this, enabled), EL(this)->cpp_set_enabled(enabled));
}
bool ui_element::is_hidden() { CMP_R(F_EL_IS_HIDDEN, bool, SNAP_OBJ(ui_element), rs_ui_widgets_el_is_hidden(this), EL(this)->cpp_is_hidden()); }
bool ui_element::is_shown() { CMP_R(F_EL_IS_SHOWN, bool, SNAP_OBJ(ui_element), rs_ui_widgets_el_is_shown(this), EL(this)->cpp_is_shown()); }
bool ui_element::is_disabled() { CMP_R(F_EL_IS_DISABLED, bool, SNAP_OBJ(ui_element), rs_ui_widgets_el_is_disabled(this), EL(this)->cpp_is_disabled()); }

// ---- vsdk/unnamed_ui_manager_0x52f570.cpp --------------------------------------------------------------------------

void atexit_nop_52f710() { CMP_V(F_ATEXIT_NOP, (void)0, rs_ui_widgets_atexit_nop(), cpp_atexit_nop_52f710()); }
void ui_play_sound(int index) { TRACE(F_PLAY_SOUND, rs_ui_widgets_play_sound(index), cpp_ui_play_sound(index)); }
// Compared once initialised (a no-op); the first call sets the timer and registers an atexit handler: trace-only.
void ui_init()
{
#ifdef RUST_UI_WIDGETS_CHECK
    if (!ui_inited)
        TRACE(F_UI_INIT, , cpp_ui_init());
#endif
    CMP_V(F_UI_INIT, SNAP(&ui_inited, sizeof(int)), rs_ui_widgets_ui_init(), cpp_ui_init());
}
void ui_draw(void (*callback)()) { TRACE(F_UI_DRAW, rs_ui_widgets_ui_draw(callback), cpp_ui_draw(callback)); }
int ui_process(int key, bool clear_clicks) { TRACE(F_UI_PROCESS, rs_ui_widgets_ui_process(key, clear_clicks), cpp_ui_process(key, clear_clicks)); }
void ui_push_group() { CMP_V(F_PUSH_GROUP, SNAP(&ui_group_depth, sizeof(int)), rs_ui_widgets_push_group(), cpp_ui_push_group()); }
void ui_pop_group() { CMP_V(F_POP_GROUP, SNAP(&ui_group_depth, sizeof(int)), rs_ui_widgets_pop_group(), cpp_ui_pop_group()); }
ubyte *ui_container::get_mask_buffer()
{
    CMP_R(F_CT_GET_MASK_BUFFER, ubyte *, SNAP_OBJ(ui_container), rs_ui_widgets_ct_get_mask_buffer(this), CT(this)->cpp_get_mask_buffer());
}
ubyte *ui_window::get_mask_data()
{
    CMP_R(F_WIN_GET_MASK_DATA, ubyte *, SNAP_OBJ(ui_window), rs_ui_widgets_win_get_mask_data(this), WN(this)->cpp_get_mask_data());
}

// ---- vsdk/unnamed_ui_slider_0x55e040.cpp ---------------------------------------------------------------------------

void ui_draw_bevel(int x, int y, int w, int h, Color *light, Color *dark, int width, int inset)
{
    TRACE(F_DRAW_BEVEL, rs_ui_widgets_draw_bevel(x, y, w, h, light, dark, width, inset),
          cpp_ui_draw_bevel(x, y, w, h, light, dark, width, inset));
}
void ui_draw_raised(int x, int y, int w, int h, Color *colors, int width)
{
    TRACE(F_DRAW_RAISED, rs_ui_widgets_draw_raised(x, y, w, h, colors, width), cpp_ui_draw_raised(x, y, w, h, colors, width));
}
void ui_gadget::fill_inset(Color c, int inset) { TRACE(F_G_FILL_INSET, rs_ui_widgets_g_fill_inset(this, c, inset), GD(this)->cpp_fill_inset(c, inset)); }
void ui_gadget::draw_bevel(Color *light, Color *dark, int width, int inset)
{
    TRACE(F_G_DRAW_BEVEL, rs_ui_widgets_g_draw_bevel(this, light, dark, width, inset), GD(this)->cpp_draw_bevel(light, dark, width, inset));
}
void ui_gadget::draw_raised(Color *colors, int width)
{
    TRACE(F_G_DRAW_RAISED, rs_ui_widgets_g_draw_raised(this, colors, width), GD(this)->cpp_draw_raised(colors, width));
}
void ui_gadget::draw_sunken(Color *colors, int width)
{
    TRACE(F_G_DRAW_SUNKEN, rs_ui_widgets_g_draw_sunken(this, colors, width), GD(this)->cpp_draw_sunken(colors, width));
}
void ui_slider_base::get_marker_rect(int *x, int *y, int *w, int *h)
{
    CMP_V(F_SL_GET_MARKER_RECT, (SNAP_OBJ(ui_slider_base), SNAP(x, 4), SNAP(y, 4), SNAP(w, 4), SNAP(h, 4)),
          rs_ui_widgets_sl_get_marker_rect(this, x, y, w, h), SB(this)->cpp_get_marker_rect(x, y, w, h));
}
int ui_slider_base::process(int key) { TRACE(F_SL_PROCESS, rs_ui_widgets_sl_process(this, key), SB(this)->cpp_process(key)); }
void ui_slider_base::create(ui_element *window, int x, int y, int w, int h, bool horizontal, int marker_size,
                            int positions, int id, int flags, bool owned)
{
    TRACE(F_SL_CREATE, rs_ui_widgets_sl_create(this, window, x, y, w, h, horizontal, marker_size, positions, id, flags, owned),
          SB(this)->cpp_create(window, x, y, w, h, horizontal, marker_size, positions, id, flags, owned));
}
void ui_slider_base::set_tooltip(const char *text, int x, int y, int delay)
{
    TRACE(F_SL_SET_TOOLTIP, rs_ui_widgets_sl_set_tooltip(this, text, x, y, delay), SB(this)->cpp_set_tooltip(text, x, y, delay));
}
int ui_slider_base::get_pos() { CMP_R(F_SL_GET_POS, int, SNAP_OBJ(ui_slider_base), rs_ui_widgets_sl_get_pos(this), SB(this)->cpp_get_pos()); }
void ui_slider_base::set_pos(int pos) { CMP_V(F_SL_SET_POS, SNAP_OBJ(ui_slider_base), rs_ui_widgets_sl_set_pos(this, pos), SB(this)->cpp_set_pos(pos)); }
void ui_slider_base::set_marker_size(int size)
{
    CMP_V(F_SL_SET_MARKER_SIZE, SNAP_OBJ(ui_slider_base), rs_ui_widgets_sl_set_marker_size(this, size), SB(this)->cpp_set_marker_size(size));
}
void ui_slider_base::set_page_size(int size)
{
    CMP_V(F_SL_SET_PAGE_SIZE, SNAP_OBJ(ui_slider_base), rs_ui_widgets_sl_set_page_size(this, size), SB(this)->cpp_set_page_size(size));
}
void ui_slider_base::draw() { TRACE(F_SL_DRAW, rs_ui_widgets_sl_draw(this), SB(this)->cpp_draw()); }
void ui_slider::create_scrollbar(ui_gadget *listbox, bool horizontal, int marker_size, int id, int flags, bool owned)
{
    TRACE(F_SL_CREATE_SCROLLBAR, rs_ui_widgets_sl_create_scrollbar(this, listbox, horizontal, marker_size, id, flags, owned),
          SL(this)->cpp_create_scrollbar(listbox, horizontal, marker_size, id, flags, owned));
}
void ui_slider::set_range(int content) { CMP_V(F_SL_SET_RANGE, SNAP_OBJ(ui_slider), rs_ui_widgets_sl_set_range(this, content), SL(this)->cpp_set_range(content)); }
void ui_slider::update_marker() { CMP_V(F_SL_UPDATE_MARKER, SNAP_OBJ(ui_slider), rs_ui_widgets_sl_update_marker(this), SL(this)->cpp_update_marker()); }
void ui_tooltip::draw() { TRACE(F_TT_DRAW, rs_ui_widgets_tt_draw(this), TT(this)->cpp_draw()); }

// ---- vsdk/unnamed_checkbox_0x553ba0.cpp ----------------------------------------------------------------------------

int ui_checkbox::process(int key) { TRACE(F_CB_PROCESS, rs_ui_widgets_cb_process(this, key), CB(this)->cpp_process(key)); }
void ui_checkbox::dtor() { TRACE(F_CB_DTOR, rs_ui_widgets_cb_dtor(this), CB(this)->cpp_dtor()); }
void ui_checkbox::create(ui_element *window, int x, int y, int box_w, int box_h, const char *label, int label_x,
                         int label_y, int font, bool checked, int id, bool owned)
{
    TRACE(F_CB_CREATE, rs_ui_widgets_cb_create(this, window, x, y, box_w, box_h, label, label_x, label_y, font, checked, id, owned),
          CB(this)->cpp_create(window, x, y, box_w, box_h, label, label_x, label_y, font, checked, id, owned));
}
void ui_checkbox::set_tooltip(const char *text, int x, int y, int delay)
{
    TRACE(F_CB_SET_TOOLTIP, rs_ui_widgets_cb_set_tooltip(this, text, x, y, delay), CB(this)->cpp_set_tooltip(text, x, y, delay));
}
void ui_checkbox::toggle() { CMP_V(F_CB_TOGGLE, SNAP_OBJ(ui_checkbox), rs_ui_widgets_cb_toggle(this), CB(this)->cpp_toggle()); }
void ui_checkbox::set_checked(bool checked)
{
    CMP_V(F_CB_SET_CHECKED, SNAP_OBJ(ui_checkbox), rs_ui_widgets_cb_set_checked(this, checked), CB(this)->cpp_set_checked(checked));
}
bool ui_checkbox::is_checked() { CMP_R(F_CB_IS_CHECKED, bool, SNAP_OBJ(ui_checkbox), rs_ui_widgets_cb_is_checked(this), CB(this)->cpp_is_checked()); }
void ui_checkbox::draw() { TRACE(F_CB_DRAW, rs_ui_widgets_cb_draw(this), CB(this)->cpp_draw()); }
bool ui_checkbox::is_selectable()
{
    CMP_R(F_CB_IS_SELECTABLE, bool, SNAP_OBJ(ui_checkbox), rs_ui_widgets_cb_is_selectable(this), CB(this)->cpp_is_selectable());
}
int ui_radio_button::process(int key) { TRACE(F_RB_PROCESS, rs_ui_widgets_rb_process(this, key), RB(this)->cpp_process(key)); }
void ui_radio_button::create(ui_gadget *parent, int x, int y, int box_w, int box_h, const char *label, int label_x,
                             int label_y, int font, int id, bool owned)
{
    TRACE(F_RB_CREATE, rs_ui_widgets_rb_create(this, parent, x, y, box_w, box_h, label, label_x, label_y, font, id, owned),
          RB(this)->cpp_create(parent, x, y, box_w, box_h, label, label_x, label_y, font, id, owned));
}

// ---- vsdk/unnamed_inputbox_0x5521a0.cpp ----------------------------------------------------------------------------

int ui_inputbox::numpad_to_ascii(int key)
{
    CMP_R(F_IB_NUMPAD, int, SNAP_OBJ(ui_inputbox), rs_ui_widgets_ib_numpad_to_ascii(this, key), IB(this)->cpp_numpad_to_ascii(key));
}
// Compared without a filter (the filter is game code).
bool ui_inputbox::is_char_allowed(char c)
{
#ifdef RUST_UI_WIDGETS_CHECK
    if (char_filter)
        TRACE(F_IB_IS_CHAR_ALLOWED, false, IB(this)->cpp_is_char_allowed(c));
#endif
    CMP_R(F_IB_IS_CHAR_ALLOWED, bool, SNAP_OBJ(ui_inputbox), rs_ui_widgets_ib_is_char_allowed(this, c), IB(this)->cpp_is_char_allowed(c));
}
int ui_inputbox::process(int key) { TRACE(F_IB_PROCESS, rs_ui_widgets_ib_process(this, key), IB(this)->cpp_process(key)); }
void ui_inputbox::dtor() { TRACE(F_IB_DTOR, rs_ui_widgets_ib_dtor(this), IB(this)->cpp_dtor()); }
void ui_inputbox::create(ui_element *window, int x, int y, int w, int h, int id, int flags, bool owned)
{
    TRACE(F_IB_CREATE, rs_ui_widgets_ib_create(this, window, x, y, w, h, id, flags, owned),
          IB(this)->cpp_create(window, x, y, w, h, id, flags, owned));
}
void ui_inputbox::set_tooltip(const char *text, int x, int y, int delay)
{
    TRACE(F_IB_SET_TOOLTIP, rs_ui_widgets_ib_set_tooltip(this, text, x, y, delay), IB(this)->cpp_set_tooltip(text, x, y, delay));
}
int ui_inputbox::set_valid_chars(const char *chars)
{
    CMP_R(F_IB_SET_VALID, int, SNAP_OBJ(ui_inputbox), rs_ui_widgets_ib_set_valid_chars(this, chars), IB(this)->cpp_set_valid_chars(chars));
}
int ui_inputbox::set_invalid_chars(const char *chars)
{
    CMP_R(F_IB_SET_INVALID, int, SNAP_OBJ(ui_inputbox), rs_ui_widgets_ib_set_invalid_chars(this, chars), IB(this)->cpp_set_invalid_chars(chars));
}
int ui_inputbox::set_text(const char *text)
{
    CMP_R(F_IB_SET_TEXT, int, SNAP_OBJ(ui_inputbox), rs_ui_widgets_ib_set_text(this, text), IB(this)->cpp_set_text(text));
}
char *ui_inputbox::get_text() { CMP_R(F_IB_GET_TEXT, char *, SNAP_OBJ(ui_inputbox), rs_ui_widgets_ib_get_text(this), IB(this)->cpp_get_text()); }
void ui_inputbox::draw() { TRACE(F_IB_DRAW, rs_ui_widgets_ib_draw(this), IB(this)->cpp_draw()); }
bool ui_inputbox::is_selectable()
{
    CMP_R(F_IB_IS_SELECTABLE, bool, SNAP_OBJ(ui_inputbox), rs_ui_widgets_ib_is_selectable(this), IB(this)->cpp_is_selectable());
}

// ---- vsdk/ui_container.cpp ---------------------------------------------------------------------------------------------

int ui_container::process(int key) { TRACE(F_CT_PROCESS, rs_ui_widgets_ct_process(this, key), CT(this)->cpp_process(key)); }
void ui_container::dtor() { TRACE(F_CT_DTOR, rs_ui_widgets_ct_dtor(this), CT(this)->cpp_dtor()); }
void ui_container::create(ui_element *window, int x, int y, int w, int h, int id, int flags, bool allocated)
{
    TRACE(F_CT_CREATE, rs_ui_widgets_ct_create(this, window, x, y, w, h, id, flags, allocated),
          CT(this)->cpp_create(window, x, y, w, h, id, flags, allocated));
}
void ui_container::set_tooltip(const char *text, int font, int x, int y, int delay)
{
    TRACE(F_CT_SET_TOOLTIP, rs_ui_widgets_ct_set_tooltip(this, text, font, x, y, delay), CT(this)->cpp_set_tooltip(text, font, x, y, delay));
}
void ui_container::set_label(const char *label)
{
    CMP_V(F_CT_SET_LABEL, SNAP_OBJ(ui_container), rs_ui_widgets_ct_set_label(this, label), CT(this)->cpp_set_label(label));
}
void ui_container::load_mask_bitmap(const char *name)
{
    TRACE(F_CT_LOAD_MASK, rs_ui_widgets_ct_load_mask_bitmap(this, name), CT(this)->cpp_load_mask_bitmap(name));
}
void ui_container::set_mask_bitmap(int bm, const char *name)
{
    TRACE(F_CT_SET_MASK, rs_ui_widgets_ct_set_mask_bitmap(this, bm, name), CT(this)->cpp_set_mask_bitmap(bm, name));
}
int ui_container::get_mask_pixel(int x, int y)
{
    CMP_R(F_CT_GET_MASK_PIXEL, int, SNAP_OBJ(ui_container), rs_ui_widgets_ct_get_mask_pixel(this, x, y), CT(this)->cpp_get_mask_pixel(x, y));
}
void ui_container::draw() { TRACE(F_CT_DRAW, rs_ui_widgets_ct_draw(this), CT(this)->cpp_draw()); }

#endif // RUST_UI_WIDGETS
