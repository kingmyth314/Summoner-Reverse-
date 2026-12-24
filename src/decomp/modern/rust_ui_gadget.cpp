// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module ui_gadget (the widgets, part 1:
// gadget, ui_button, ui_static, progress) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_UI_GADGET.
// Not original code. Notes and the widget glue design: src/rust/notes/ui_gadget.md.
//
// The forwarders: the public definitions of the 66 ported members and functions are here (the units' own bodies are
// <class>_ug_cpp::cpp_<name> under RUST_UI_GADGET, include/engine/rust/ui_gadget_rust.h). clang builds the widget
// vtables from the unchanged class declarations, so their slots (ui_gadget's 9, ui_button's 4 and ui_static's 3 own
// ones) point here. --rust: each forwards to the Rust export rs_ui_gadget_<name>. Check build (--rust-check), the
// outermost call only (the depth guard):
// - compared (snapshot, Rust first, the snapshot written back, the C++, the results and the bytes compared; the game
//   keeps the C++'s): the getters and tests, the links (init, unlink, set_parent, create, create_in_parent: the
//   object, the window, and the link fields of every gadget of the window's list), the hotkeys and hotspot, the state
//   bitmap's ring and state, the setters, the navigation searches (their two globals). A RealtimeTimer word that a
//   function sets (create, press) is left out of the compare: it holds a clock reading.
// - trace-only (they can reach send_event, whose window callback is game code; draw; play a sound; free or allocate;
//   poll keys; or call the loading callback): send_event, process (all three), dtor (all three), set_focus,
//   clear_focus, draw (all four), set_disabled, set_enabled, fire_click, set_tooltip (both), draw_arrow,
//   progress_set_callback, progress_update.
// Differences go to experimental.log ("rust ui_gadget: <name> differs ..."), counters every 5 s and at exit.
#if defined(RUST_UI_GADGET) && !defined(RUST_UI_GADGET_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include "engine/rust/ui_gadget_rust.h"   // first (the reference classes of the final ui_button / ui_static)
#include <string.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // last, as in the units: the shims' 2D calls become the same widescreen wrappers

extern int ui_next_auto_id;          // vsdk/unnamed_ui_element_0x542cd0.cpp (ui_element::init writes it)

static const char *const fn_names[RS_UI_GADGET_COUNT] = {
    "unlink", "init", "identity", "find_nearest_up", "find_nearest_down", "find_nearest_left", "find_nearest_right",
    "send_event", "process", "dtor", "get_screen_x", "get_screen_y", "is_owned", "is_hidden", "is_shown", "is_disabled",
    "set_parent", "get_window", "get_first_child", "get_next_sibling", "set_focus", "clear_focus", "is_selected",
    "is_mouse_over", "get_type", "set_hotkey", "clear_hotkeys", "has_hotkey", "get_mask_pixel", "hit_test",
    "set_hotspot", "draw", "is_selectable", "set_disabled", "set_enabled", "clear_window_refs",
    "bitmap_link", "bitmap_clear", "bitmap_set", "bitmap_draw",
    "button_fire_click", "button_can_accept_drop", "button_process", "button_dtor", "button_create",
    "button_create_in_parent", "button_set_tooltip", "button_set_text", "button_was_clicked", "button_is_pressed",
    "button_get_flags", "button_get_text", "button_get_drag_origin", "button_press", "button_draw_arrow", "button_draw",
    "button_is_selectable",
    "static_dtor", "static_process", "static_create", "static_set_tooltip", "static_set_text", "static_get_text",
    "static_draw",
    "progress_set_callback", "progress_update",
};
static const unsigned char fn_checked[RS_UI_GADGET_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 0, 1,
    1, 1, 1, 0,
    0, 1, 0, 0, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1,
    0, 0, 1, 0, 1, 1, 0,
    0, 0,
};
RG_COUNTERS(RS_UI_GADGET_COUNT);
RG_MODULE(M, "ui_gadget", RS_UI_GADGET_COUNT, fn_names, rs_ui_gadget_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_UI_GADGET_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifndef UI_GADGET_DIFFTEST
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_ui_gadget_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust ui_gadget: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_ui_gadget_level_loaded() {}
#endif

// ---- The shims (the Rust's calls out of the module) -----------------------------------------------------------------
extern "C" {
// Virtual calls: the object's vtable decides (C++, ui_widgets' forwarder, or this module's).
int  ui_gadget_cb_v_process(ui_gadget *g, int key) { return g->process(key); }
bool ui_gadget_cb_v_send_event(ui_element *e, int event, int value) { return e->send_event(event, value); }
void ui_gadget_cb_v_draw(ui_gadget *g) { g->draw(); }
bool ui_gadget_cb_v_is_selectable(ui_gadget *g) { return g->is_selectable(); }
bool ui_gadget_cb_v_is_disabled(ui_element *e) { return e->is_disabled(); }
int  ui_gadget_cb_v_get_mask_pixel(ui_gadget *g, int x, int y) { return g->get_mask_pixel(x, y); }
// ui_element's members, called qualified (ui_widgets' unit).
#ifndef RUST_UI_GADGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_gadget_cb_element_init(ui_element *e, int kind, int x, int y, int w, int h, int id) { e->ui_element::init(kind, x, y, w, h, id); }
void ui_gadget_cb_element_dtor(ui_element *e) { e->ui_element::dtor(); }
bool ui_gadget_cb_element_is_hidden(ui_element *e) { return e->ui_element::is_hidden(); }
bool ui_gadget_cb_element_is_shown(ui_element *e) { return e->ui_element::is_shown(); }
bool ui_gadget_cb_element_is_disabled(ui_element *e) { return e->ui_element::is_disabled(); }
void ui_gadget_cb_element_set_disabled(ui_element *e, bool d) { e->ui_element::set_disabled(d); }
void ui_gadget_cb_element_set_enabled(ui_element *e, bool en) { e->ui_element::set_enabled(en); }
#endif
// The window (window.cpp).
#ifndef RUST_UI_GADGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool ui_gadget_cb_window_is_hidden(ui_element *w) { return ((ui_window *)w)->is_hidden(); }
int  ui_gadget_cb_window_get_mask_pixel(ui_element *w, int x, int y) { return ((ui_window *)w)->get_mask_pixel(x, y); }
#endif
// ui_gadget's members in the slider unit (ui_widgets').
#ifndef RUST_UI_GADGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_gadget_cb_fill_inset(ui_gadget *g, const Color *c, int inset) { g->fill_inset(*c, inset); }
void ui_gadget_cb_draw_raised(ui_gadget *g, Color *colors, int width) { g->draw_raised(colors, width); }
void ui_gadget_cb_draw_sunken(ui_gadget *g, Color *colors, int width) { g->draw_sunken(colors, width); }
#endif
// 2D: the names below are the units' (experimental/ui_shift.h makes gr_bitmap, gr_string, gr_rect, gr_line and
// gr::set_clip the widescreen wrappers, as it does in the units).
#ifndef RUST_UI_GADGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_gadget_cb_gr_reset_clip() { gr::reset_clip(); }
void ui_gadget_cb_gr_set_clip(int x, int y, int w, int h) { gr::set_clip(x, y, w, h); }
void ui_gadget_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void ui_gadget_cb_gr_set_color_ptr(Color *c) { gr_set_color_ptr(c); }
void ui_gadget_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }
#endif
void ui_gadget_cb_gr_string(int x, int y, const char *s, int font) { gr_string(x, y, s, font, gr_string_mode); }
void ui_gadget_cb_gr_rect(int x, int y, int w, int h) { gr_rect(x, y, w, h, gr_rect_mode, 1.0f); }
void ui_gadget_cb_gr_line(float x1, float y1, float x2, float y2) { gr_line(x1, y1, x2, y2, gr_line_mode); }
#ifndef RUST_UI_GADGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_gadget_cb_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
int  ui_gadget_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
int  ui_gadget_cb_gr_get_font_height2(int font) { return gr_get_font_height2(font); }
#endif
// OS, sound, memory.
#ifndef RUST_UI_GADGET_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool ui_gadget_cb_mouse_is_down(int button) { return mouse_is_down(button); }
void ui_gadget_cb_timer_set(int *t, int ms) { ((RealtimeTimer *)t)->SetTimeout(ms); }
bool ui_gadget_cb_timer_elapsed(int *t) { return ((RealtimeTimer *)t)->elapsed(); }
void ui_gadget_cb_play_sound(int index) { ui_play_sound(index); }
ui_tooltip *ui_gadget_cb_new_tooltip() { return new ui_tooltip; }
int  ui_gadget_cb_timer_get(int scale) { return timer_get(scale); }
int  ui_gadget_cb_key_queue_not_empty() { return key_queue_not_empty(); }
int  ui_gadget_cb_key_inkey() { return key_inkey(); }
#endif
}
static_assert(offsetof(RealtimeTimer, value) == 0, "rust_ui_gadget: RealtimeTimer is its int");

// ---- The forwarders --------------------------------------------------------------------------------------------------
#define G(p) RG_CPP_REF(ui_gadget_ug_cpp, p)
#define SB(p) RG_CPP_REF(ui_state_bitmap_ug_cpp, p)
#define BT(p) RG_CPP_REF(ui_button_ug_cpp, p)
#define ST(p) RG_CPP_REF(ui_static_ug_cpp, p)

#if defined(UI_GADGET_DIFFTEST)
// tools/rust-ui_gadget-difftest.mjs: the public names are the C++ reference (the test calls the Rust exports itself).
#define TRACE(F, RS, CPP) return CPP
#define CMP(F, SNAP, RS, CPP, CK) return CPP
#define CMPV(F, SNAP, RS, CPP) return CPP
#elif !defined(RUST_UI_GADGET_CHECK)
#define TRACE(F, RS, CPP) return RS
#define CMP(F, SNAP, RS, CPP, CK) return RS
#define CMPV(F, SNAP, RS, CPP) return RS
#else
static rg_snapshot snap;
// The link fields (window_prev .. next_sibling) of every gadget in a window's list: one block, compared per gadget.
static struct {
    ui_gadget *g[512];
    unsigned char s0[512][40], first[512][40];
    int n;
    bool full;
} ring;
static const size_t LINKS = offsetof(ui_gadget, window_prev);
static void ring_add(ui_element *w)
{
    ring.n = 0;
    ring.full = false;
    if (!w)
        return;
    ui_gadget *head = &((ui_window *)w)->gadgets;
    for (ui_gadget *g = head->window_next; g && g != head; g = g->window_next) {
        if (ring.n == 512) {
            ring.full = true;
            break;
        }
        ring.g[ring.n++] = g;
    }
}
static void ring_save() { for (int i = 0; i < ring.n; i++) memcpy(ring.s0[i], (char *)ring.g[i] + LINKS, 40); }
// Round 7 merge (2026-12-17): the Rust's links are taken before rg_snap_mid, which restores the snapshotted gadgets
// (this, the parents) and so hid the Rust's result for them: set_parent reported two gadgets per call (cmp7).
static void ring_take() { for (int i = 0; i < ring.n; i++) memcpy(ring.first[i], (char *)ring.g[i] + LINKS, 40); }
static void ring_mid() { for (int i = 0; i < ring.n; i++) memcpy((char *)ring.g[i] + LINKS, ring.s0[i], 40); }
static void ring_compare(rg_check *k)
{
    if (ring.full)
        rg_note(k, " window list over 512 gadgets (links not compared);");
    for (int i = 0; i < ring.n; i++)
        if (memcmp(ring.first[i], (char *)ring.g[i] + LINKS, 40))
            rg_note(k, " links of list gadget %d differ;", i);
}
// The snapshot pieces.
static void snap_gadget(void *g, const char *name) { rg_snap_add(&snap, name, g, sizeof(ui_gadget)); }
static void snap_window(ui_element *w)
{
    if (!w)
        return;
    rg_snap_add(&snap, "window", w, sizeof(ui_window));
    ring_add(w);
}
// An object whose RealtimeTimer word at off is left out (it holds a clock reading).
static void snap_skip_timer(void *p, size_t n, size_t off, const char *name)
{
    rg_snap_add(&snap, name, p, off);
    rg_snap_add(&snap, "after the timer", (char *)p + off + 4, n - off - 4);
}
#define TRACE(F, RS, CPP) RG_TRACE_ONLY(&M, F, CPP)
// A compared call with a result (CK compares r, the Rust's, with v, the C++'s).
#define CMP(F, SNAP, RS, CPP, CK)                                                                                      \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        ring.n = 0;                                                                                                    \
        ring.full = false;                                                                                             \
        SNAP;                                                                                                          \
        rg_snap_save(&snap);                                                                                           \
        ring_save();                                                                                                   \
        auto r = RS;                                                                                                   \
        ring_take();                                                                                                   \
        rg_snap_mid(&snap);                                                                                            \
        ring_mid();                                                                                                    \
        M.cpp[F]++;                                                                                                    \
        auto v = CPP;                                                                                                  \
        CK;                                                                                                            \
        rg_snap_compare(&snap, &k, true);                                                                              \
        ring_compare(&k);                                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return v;                                                                                                      \
    } while (0)
// A compared call without a result.
#define CMPV(F, SNAP, RS, CPP)                                                                                         \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        ring.n = 0;                                                                                                    \
        ring.full = false;                                                                                             \
        SNAP;                                                                                                          \
        rg_snap_save(&snap);                                                                                           \
        ring_save();                                                                                                   \
        RS;                                                                                                            \
        ring_take();                                                                                                   \
        rg_snap_mid(&snap);                                                                                            \
        ring_mid();                                                                                                    \
        M.cpp[F]++;                                                                                                    \
        CPP;                                                                                                           \
        rg_snap_compare(&snap, &k, true);                                                                              \
        ring_compare(&k);                                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
    } while (0)
#endif
#define CKI rg_ck_i(&k, "result", r, v)
#define CKP rg_ck_p(&k, "result", r, v)
#define SG snap_gadget(this, "gadget")
#define NONE ((void)0)

// ui_gadget (vsdk/unnamed_gadget_0x52bfe0.cpp)
void ui_gadget::unlink()
{
    CMPV(UG_UNLINK, (SG, snap_gadget(parent, "parent"), snap_window(window)), rs_ui_gadget_unlink(this), G(this)->cpp_unlink());
}
void ui_gadget::init(ui_element *window, int type, int x, int y, int w, int h, int id, bool owned)
{
    CMPV(UG_INIT, (SG, snap_window(window), RG_SNAP_VAR(&snap, ui_next_auto_id)),
         rs_ui_gadget_init(this, window, type, x, y, w, h, id, owned), G(this)->cpp_init(window, type, x, y, w, h, id, owned));
}
int ui_gadget::identity(int x) { CMP(UG_IDENTITY, NONE, rs_ui_gadget_identity(this, x), G(this)->cpp_identity(x), CKI); }
#define FIND(F, NAME)                                                                                                  \
    void ui_gadget::NAME(int x, int y)                                                                                 \
    {                                                                                                                  \
        CMPV(F, (RG_SNAP_VAR(&snap, ui_nav_best_gadget), RG_SNAP_VAR(&snap, ui_nav_best_distance)),                     \
             rs_ui_gadget_##NAME(this, x, y), G(this)->cpp_##NAME(x, y));                                              \
    }
FIND(UG_FIND_UP, find_nearest_up)
FIND(UG_FIND_DOWN, find_nearest_down)
FIND(UG_FIND_LEFT, find_nearest_left)
FIND(UG_FIND_RIGHT, find_nearest_right)
bool ui_gadget::send_event(int event, int value)
{
    TRACE(UG_SEND_EVENT, rs_ui_gadget_send_event(this, event, value), G(this)->cpp_send_event(event, value));
}
int ui_gadget::process(int key) { TRACE(UG_PROCESS, rs_ui_gadget_process(this, key), G(this)->cpp_process(key)); }
void ui_gadget::dtor() { TRACE(UG_DTOR, rs_ui_gadget_dtor(this), G(this)->cpp_dtor()); }
int ui_gadget::get_screen_x(int offset) { CMP(UG_SCREEN_X, SG, rs_ui_gadget_get_screen_x(this, offset), G(this)->cpp_get_screen_x(offset), CKI); }
int ui_gadget::get_screen_y(int offset) { CMP(UG_SCREEN_Y, SG, rs_ui_gadget_get_screen_y(this, offset), G(this)->cpp_get_screen_y(offset), CKI); }
bool ui_gadget::is_owned() { CMP(UG_IS_OWNED, SG, rs_ui_gadget_is_owned(this), G(this)->cpp_is_owned(), CKI); }
bool ui_gadget::is_hidden() { CMP(UG_IS_HIDDEN, SG, rs_ui_gadget_is_hidden(this), G(this)->cpp_is_hidden(), CKI); }
bool ui_gadget::is_shown() { CMP(UG_IS_SHOWN, SG, rs_ui_gadget_is_shown(this), G(this)->cpp_is_shown(), CKI); }
bool ui_gadget::is_disabled() { CMP(UG_IS_DISABLED, SG, rs_ui_gadget_is_disabled(this), G(this)->cpp_is_disabled(), CKI); }
void ui_gadget::set_parent(ui_gadget *parent)
{
    CMPV(UG_SET_PARENT, (SG, snap_gadget(parent, "new parent"), snap_gadget(this->parent, "old parent"), snap_window(window)),
         rs_ui_gadget_set_parent(this, parent), G(this)->cpp_set_parent(G(parent)));
}
ui_element *ui_gadget::get_window() { CMP(UG_GET_WINDOW, SG, rs_ui_gadget_get_window(this), G(this)->cpp_get_window(), CKP); }
ui_gadget *ui_gadget::get_first_child() { CMP(UG_FIRST_CHILD, SG, rs_ui_gadget_get_first_child(this), G(this)->cpp_get_first_child(), CKP); }
ui_gadget *ui_gadget::get_next_sibling() { CMP(UG_NEXT_SIBLING, SG, rs_ui_gadget_get_next_sibling(this), G(this)->cpp_get_next_sibling(), CKP); }
void ui_gadget::set_focus() { TRACE(UG_SET_FOCUS, rs_ui_gadget_set_focus(this), G(this)->cpp_set_focus()); }
void ui_gadget::clear_focus() { TRACE(UG_CLEAR_FOCUS, rs_ui_gadget_clear_focus(this), G(this)->cpp_clear_focus()); }
bool ui_gadget::is_selected() { CMP(UG_IS_SELECTED, SG, rs_ui_gadget_is_selected(this), G(this)->cpp_is_selected(), CKI); }
bool ui_gadget::is_mouse_over() { CMP(UG_IS_MOUSE_OVER, SG, rs_ui_gadget_is_mouse_over(this), G(this)->cpp_is_mouse_over(), CKI); }
int ui_gadget::get_type() { CMP(UG_GET_TYPE, SG, rs_ui_gadget_get_type(this), G(this)->cpp_get_type(), CKI); }
void ui_gadget::set_hotkey(int key, int slot) { CMPV(UG_SET_HOTKEY, SG, rs_ui_gadget_set_hotkey(this, key, slot), G(this)->cpp_set_hotkey(key, slot)); }
void ui_gadget::clear_hotkeys() { CMPV(UG_CLEAR_HOTKEYS, SG, rs_ui_gadget_clear_hotkeys(this), G(this)->cpp_clear_hotkeys()); }
bool ui_gadget::has_hotkey(int key) { CMP(UG_HAS_HOTKEY, SG, rs_ui_gadget_has_hotkey(this, key), G(this)->cpp_has_hotkey(key), CKI); }
int ui_gadget::get_mask_pixel(int x, int y) { CMP(UG_MASK_PIXEL, SG, rs_ui_gadget_get_mask_pixel(this, x, y), G(this)->cpp_get_mask_pixel(x, y), CKI); }
ui_gadget *ui_gadget::hit_test(int x, int y) { CMP(UG_HIT_TEST, SG, rs_ui_gadget_hit_test(this, x, y), G(this)->cpp_hit_test(x, y), CKP); }
void ui_gadget::set_hotspot(int size) { CMPV(UG_SET_HOTSPOT, SG, rs_ui_gadget_set_hotspot(this, size), G(this)->cpp_set_hotspot(size)); }
void ui_gadget::draw() { TRACE(UG_DRAW, rs_ui_gadget_draw(this), G(this)->cpp_draw()); }
bool ui_gadget::is_selectable() { CMP(UG_IS_SELECTABLE, SG, rs_ui_gadget_is_selectable(this), G(this)->cpp_is_selectable(), CKI); }
void ui_gadget::set_disabled(bool d) { TRACE(UG_SET_DISABLED, rs_ui_gadget_set_disabled(this, d), G(this)->cpp_set_disabled(d)); }
void ui_gadget::set_enabled(bool e) { TRACE(UG_SET_ENABLED, rs_ui_gadget_set_enabled(this, e), G(this)->cpp_set_enabled(e)); }
void ui_gadget::clear_window_refs()
{
    CMPV(UG_CLEAR_WINDOW_REFS, (SG, rg_snap_add(&snap, "window", window, sizeof(ui_window))),
         rs_ui_gadget_clear_window_refs(this), G(this)->cpp_clear_window_refs());
}

// ui_state_bitmap
void ui_state_bitmap::link(ui_state_bitmap *other)
{
    CMPV(SB_LINK, (rg_snap_add(&snap, "bitmap", this, sizeof *this), rg_snap_add(&snap, "other", other, sizeof *other)),
         rs_ui_gadget_bitmap_link(this, other), SB(this)->cpp_link(SB(other)));
}
void ui_state_bitmap::clear()
{
    CMPV(SB_CLEAR, rg_snap_add(&snap, "bitmap", this, sizeof *this), rs_ui_gadget_bitmap_clear(this), SB(this)->cpp_clear());
}
void ui_state_bitmap::set(int bm)
{
    CMPV(SB_SET, rg_snap_add(&snap, "bitmap", this, sizeof *this), rs_ui_gadget_bitmap_set(this, bm), SB(this)->cpp_set(bm));
}
bool ui_state_bitmap::draw(int x, int y, int w, int h, int u, int v)
{
    TRACE(SB_DRAW, rs_ui_gadget_bitmap_draw(this, x, y, w, h, u, v), SB(this)->cpp_draw(x, y, w, h, u, v));
}

// ui_button (vsdk/unnamed_ui_button_0x526940.cpp)
#define SBT rg_snap_add(&snap, "button", this, sizeof(ui_button))
#define SBT_T snap_skip_timer(this, sizeof(ui_button), offsetof(ui_button, press_timer), "button")
void ui_button::fire_click(int right) { TRACE(BT_FIRE_CLICK, rs_ui_gadget_button_fire_click(this, right), BT(this)->cpp_fire_click(right)); }
bool ui_button::can_accept_drop() { CMP(BT_CAN_ACCEPT_DROP, SBT, rs_ui_gadget_button_can_accept_drop(this), BT(this)->cpp_can_accept_drop(), CKI); }
int ui_button::process(int key) { TRACE(BT_PROCESS, rs_ui_gadget_button_process(this, key), BT(this)->cpp_process(key)); }
void ui_button::dtor() { TRACE(BT_DTOR, rs_ui_gadget_button_dtor(this), BT(this)->cpp_dtor()); }
void ui_button::create(ui_element *window, int x, int y, int w, int h, int id, int flags, bool owned)
{
    CMPV(BT_CREATE, (SBT_T, snap_window(window), RG_SNAP_VAR(&snap, ui_next_auto_id)),
         rs_ui_gadget_button_create(this, window, x, y, w, h, id, flags, owned),
         BT(this)->cpp_create(window, x, y, w, h, id, flags, owned));
}
void ui_button::create_in_parent(ui_gadget *parent, int x, int y, int w, int h, int id, int flags, bool owned)
{
    CMPV(BT_CREATE_IN_PARENT, (SBT_T, snap_gadget(parent, "parent"), snap_window(parent->window), RG_SNAP_VAR(&snap, ui_next_auto_id)),
         rs_ui_gadget_button_create_in_parent(this, parent, x, y, w, h, id, flags, owned),
         BT(this)->cpp_create_in_parent(parent, x, y, w, h, id, flags, owned));
}
void ui_button::set_tooltip(const char *text, int x, int y, int delay)
{
    TRACE(BT_SET_TOOLTIP, rs_ui_gadget_button_set_tooltip(this, text, x, y, delay), BT(this)->cpp_set_tooltip(text, x, y, delay));
}
void ui_button::set_text(const char *text) { CMPV(BT_SET_TEXT, SBT, rs_ui_gadget_button_set_text(this, text), BT(this)->cpp_set_text(text)); }
bool ui_button::was_clicked() { CMP(BT_WAS_CLICKED, SBT, rs_ui_gadget_button_was_clicked(this), BT(this)->cpp_was_clicked(), CKI); }
bool ui_button::is_pressed() { CMP(BT_IS_PRESSED, SBT, rs_ui_gadget_button_is_pressed(this), BT(this)->cpp_is_pressed(), CKI); }
int ui_button::get_flags() { CMP(BT_GET_FLAGS, SBT, rs_ui_gadget_button_get_flags(this), BT(this)->cpp_get_flags(), CKI); }
char *ui_button::get_text() { CMP(BT_GET_TEXT, SBT, rs_ui_gadget_button_get_text(this), BT(this)->cpp_get_text(), CKP); }
void ui_button::get_drag_origin(int *x, int *y)
{
    CMPV(BT_DRAG_ORIGIN, (SBT, rg_snap_add(&snap, "x", x, sizeof *x), rg_snap_add(&snap, "y", y, sizeof *y)),
         rs_ui_gadget_button_get_drag_origin(this, x, y), BT(this)->cpp_get_drag_origin(x, y));
}
void ui_button::press() { CMPV(BT_PRESS, SBT_T, rs_ui_gadget_button_press(this), BT(this)->cpp_press()); }
void ui_button::draw_arrow() { TRACE(BT_DRAW_ARROW, rs_ui_gadget_button_draw_arrow(this), BT(this)->cpp_draw_arrow()); }
void ui_button::draw() { TRACE(BT_DRAW, rs_ui_gadget_button_draw(this), BT(this)->cpp_draw()); }
bool ui_button::is_selectable() { CMP(BT_IS_SELECTABLE, SBT, rs_ui_gadget_button_is_selectable(this), BT(this)->cpp_is_selectable(), CKI); }

// ui_static (vsdk/unnamed_ui_static_0x527e20.cpp)
#define SST rg_snap_add(&snap, "static", this, sizeof(ui_static))
void ui_static::dtor() { TRACE(ST_DTOR, rs_ui_gadget_static_dtor(this), ST(this)->cpp_dtor()); }
int ui_static::process(int key) { TRACE(ST_PROCESS, rs_ui_gadget_static_process(this, key), ST(this)->cpp_process(key)); }
void ui_static::create(ui_element *window, int x, int y, int w, int h, int id, bool owned)
{
    CMPV(ST_CREATE, (SST, snap_window(window), RG_SNAP_VAR(&snap, ui_next_auto_id)),
         rs_ui_gadget_static_create(this, window, x, y, w, h, id, owned), ST(this)->cpp_create(window, x, y, w, h, id, owned));
}
void ui_static::set_tooltip(const char *text, int x, int y, int delay)
{
    TRACE(ST_SET_TOOLTIP, rs_ui_gadget_static_set_tooltip(this, text, x, y, delay), ST(this)->cpp_set_tooltip(text, x, y, delay));
}
void ui_static::set_text(const char *text) { CMPV(ST_SET_TEXT, SST, rs_ui_gadget_static_set_text(this, text), ST(this)->cpp_set_text(text)); }
char *ui_static::get_text() { CMP(ST_GET_TEXT, SST, rs_ui_gadget_static_get_text(this), ST(this)->cpp_get_text(), CKP); }
void ui_static::draw() { TRACE(ST_DRAW, rs_ui_gadget_static_draw(this), ST(this)->cpp_draw()); }

// The loading progress (vsdk/unnamed_progress_0x503dd0.cpp)
int progress_set_callback(void (*callback)(int step, int flags), int num_steps, bool abortable)
{
    TRACE(PR_SET_CALLBACK, rs_ui_gadget_progress_set_callback(callback, num_steps, abortable),
          cpp_progress_set_callback(callback, num_steps, abortable));
}
bool progress_update(int flags) { TRACE(PR_UPDATE, rs_ui_gadget_progress_update(flags), cpp_progress_update(flags)); }

#endif // RUST_UI_GADGET
