// The Rust port, round 8 (docs/future/rust-port.md, 2026-12-17): the glue of the module ui_window (the VSDK window and
// the pickup screen: vsdk/window.cpp, game/new_pickup.cpp) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_UI_WINDOW. Not original code. Notes: src/rust/notes/ui_window.md; the widget glue design:
// src/rust/notes/ui_gadget.md.
//
// The forwarders: the public definitions of the 17 ported ui_window members and the 21 pickup functions are here (the
// units' own bodies are ui_window_win_cpp::cpp_<name> and cpp_<name> under RUST_UI_WINDOW,
// include/engine/rust/ui_window_rust.h). clang builds ui_window's vtable from the unchanged class declaration, so its
// slots 0, 1 and 4 (dtor, send_event, is_disabled) point here. --rust: each forwards to the Rust export
// rs_ui_window_<name>. Check build (--rust-check), the outermost call only (the depth guard):
// - compared (snapshot, Rust first, the snapshot written back, the C++, the results and the bytes compared; the game
//   keeps the C++'s): the window's getters and tests, clear_bitmaps, the arrow-key navigation (the window and the two
//   search globals); the pickup screen's scroll functions, the thumb, the panel test, and pickup_frame /
//   pickup_handle_click / pickup_list_handle_click / pickup_leave whenever they cannot act (no Enter or Esc, no mouse
//   press, no release in mode 2, mode 1 never, no pause or network flag for leave): the unit's whole .bss.
// - trace-only (they reach game code through the window callback or a gadget's virtual, draw, play sounds, free or
//   allocate, pause, change the screen, or take items): send_event, init, dtor, draw, process; pickup load_bitmaps, init,
//   take_selected, close, button_action, update_buttons (it also reads the clock), and the three draws.
// Differences go to experimental.log ("rust ui_window: <name> differs ..."), counters every 5 s and at exit.
//
// [Debug] RustUiWindowFault=N (a test switch for the planted faults, read once at the first frame; 0 = none): 1 the
// pickup list opens with its first item unchecked (state: S4 sel, the state trace), 2 the window never records the
// gadget under the mouse (state: WN over, and every hover highlight), 3 the pickup count column one pixel right (draw),
// 4 the window does not draw its first top-level gadget (draw). Only the Rust has them: plain and the C++ side of the
// check build are unchanged.
#if defined(RUST_UI_WINDOW) && !defined(RUST_UI_WINDOW_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include "engine/rust/ui_window_rust.h"   // first (the reference class of the final ui_window)
#include <string.h>
#include <stdio.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "engine/gamesound/gamesound.h"
#include "engine/objects/objects.h"
#include "summoner/multi/multi.h"
#include "summoner/player/player.h"
#include "summoner/interface/new_pickup.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"   // last, as in the units: the shims' 2D calls become the same widescreen wrappers

// new_pickup.cpp's .bss (the snapshot) and the game data the shims read.
extern bool pickup_item_selected[16];
extern int pickup_mouse_mode;
extern screen_button pickup_buttons[9];
extern int pickup_thumb_x, pickup_thumb_y, pickup_item_bm[2], pickup_thumb_w, pickup_thumb_h, pickup_drag_start_thumb_y;
extern RealtimeTimer pickup_button_timer;
extern int pickup_item_pressed_bm[2], pickup_thumb_bm_w, pickup_thumb_bm_h;
extern unsigned int pickup_flags;
extern int pickup_pressed_button;
extern bool pickup_list_pressed;
extern int pickup_hover_item, pickup_drag_start_mouse_y, pickup_scroll_pos, pickup_scrollbar_bm;
extern container *pickup_container;
extern bool pickup_scrollbar_visible;
extern int game_mouse_z;               // game/unnamed_dialogue_table_0x4feb50.cpp (no header declares it)
bool progress_update(int flags);       // vsdk/unnamed_progress_0x503dd0.cpp

extern "C" {
extern int rs_ui_window_fault;         // ui_window.rs: the planted-fault switch
}

static const char *const fn_names[RS_UI_WINDOW_COUNT] = {
    "clear_bitmaps", "handle_arrow_key", "nav_up", "nav_down", "nav_left", "nav_right", "send_event", "init", "dtor",
    "get_flags", "contains_point", "gadget_at", "draw", "process", "get_mask_pixel", "is_hidden", "is_disabled",
    "pickup_load_bitmaps", "pickup_init", "pickup_thumb_height", "pickup_update_scrollbar", "pickup_leave",
    "pickup_frame", "pickup_handle_click", "pickup_page_up", "pickup_page_down", "pickup_take_selected", "pickup_close",
    "pickup_button_action", "pickup_scroll_up", "pickup_scroll_down", "pickup_update_buttons",
    "pickup_list_handle_click", "pickup_drag_scrollbar", "pickup_draw", "pickup_draw_scrollbar",
    "pickup_draw_item_list", "pickup_mouse_in_panel",
};
static const unsigned char fn_checked[RS_UI_WINDOW_COUNT] = {
    1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1,
    0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 1,
};
RG_COUNTERS(RS_UI_WINDOW_COUNT);
RG_MODULE(M, "ui_window", RS_UI_WINDOW_COUNT, fn_names, rs_ui_window_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_UI_WINDOW_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifndef UI_WINDOW_DIFFTEST
static void report(const char *when)
{
    char extra[120];
    snprintf(extra, sizeof extra, "; events (Rust): take_selected past 16 items %llu", rs_ui_window_counters[RS_UI_WINDOW_COUNT]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_ui_window_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_ui_window_fault = exp_ini_int("Debug", "RustUiWindowFault", 0);
        exp_log("rust ui_window: %s%s", check ? "check mode (--rust-check)" : "--rust",
                rs_ui_window_fault ? "; PLANTED FAULT ([Debug] RustUiWindowFault): a test build, not a game" : "");
    }
    if (r == 2)
        report("5 s");
}
void rust_ui_window_level_loaded() {}
#endif

// ---- The shims (the Rust's calls out of the module) -----------------------------------------------------------------
extern "C" {
// Virtual calls on gadgets: the object's vtable decides (C++, or another module's forwarder).
int  ui_window_cb_v_gadget_process(ui_gadget *g, int key) { return g->process(key); }
bool ui_window_cb_v_gadget_send_event(ui_gadget *g, int event, int value) { return g->send_event(event, value); }
void ui_window_cb_v_gadget_draw(ui_gadget *g) { g->draw(); }
bool ui_window_cb_v_gadget_is_selectable(ui_gadget *g) { return g->is_selectable(); }
void ui_window_cb_v_gadget_dtor(ui_gadget *g) { g->dtor(); }
// ui_gadget's and ui_element's members (ui_gadget's and ui_widgets' units).
void ui_window_cb_gadget_delete(ui_gadget *g)
{
    // What `delete g` compiles to in window.cpp's MODERN_BUILD form: the non-virtual ~ui_gadget, then operator delete.
    g->ui_gadget::~ui_gadget();
    ::operator delete((void *)g);
}
bool ui_window_cb_gadget_is_owned(ui_gadget *g) { return g->is_owned(); }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
ui_gadget *ui_window_cb_gadget_hit_test(ui_gadget *g, int x, int y) { return g->hit_test(x, y); }
int  ui_window_cb_gadget_get_screen_x(ui_gadget *g, int offset) { return g->get_screen_x(offset); }
int  ui_window_cb_gadget_get_screen_y(ui_gadget *g, int offset) { return g->get_screen_y(offset); }
#endif
void ui_window_cb_gadget_find_nearest(int dir, ui_gadget *g, int x, int y)
{
    switch (dir) {
    case 0: g->find_nearest_up(x, y); break;
    case 1: g->find_nearest_down(x, y); break;
    case 2: g->find_nearest_left(x, y); break;
    default: g->find_nearest_right(x, y); break;
    }
}
// ui_current_gadget may be NULL here, as in window.cpp's ui_window::process (ui_gadget::clear_focus tests `this`, D27234).
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_gadget_clear_focus(ui_gadget *g) { g->clear_focus(); }
void ui_window_cb_element_get_size(ui_element *e, int *w, int *h) { e->get_size(w, h); }
void ui_window_cb_element_init(ui_element *e, int kind, int x, int y, int w, int h, int id) { e->ui_element::init(kind, x, y, w, h, id); }
void ui_window_cb_element_dtor(ui_element *e) { e->ui_element::dtor(); }
#endif
bool ui_window_cb_element_is_hidden(ui_element *e) { return e->ui_element::is_hidden(); }
bool ui_window_cb_element_is_disabled(ui_element *e) { return e->ui_element::is_disabled(); }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_ui_init() { ui_init(); }
#endif
// 2D: the names below are the units' (experimental/ui_shift.h makes gr_bitmap_stretched, gr_rect and gr_string the
// widescreen wrappers, as it does in the units).
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_gr_reset_clip() { gr::reset_clip(); }
void ui_window_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void ui_window_cb_gr_set_color_ptr(Color *c) { gr_set_color_ptr(c); }
void ui_window_cb_gr_set_color_text() { gr_set_color_ptr(&ui_color_text); }
#endif
void ui_window_cb_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh)
{
    gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, gr_bitmap_wrap_mode);
}
void ui_window_cb_gr_rect(int x, int y, int w, int h) { gr_rect(x, y, w, h, gr_rect_mode, 1.0f); }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_draw_bevel(int x, int y, int w, int h, Color *light, Color *dark, int width, int inset)
{
    ui_draw_bevel(x, y, w, h, light, dark, width, inset);
}
#endif
void ui_window_cb_gr_string(int x, int y, const char *s) { gr_string(x, y, s, -1, gr_string_mode); }
void ui_window_cb_gr_get_string_size(int *w, int *h, const char *s) { gr_get_string_size(w, h, s, -1, -1); }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int  ui_window_cb_gr_get_font_height(int font) { return gr_get_font_height(font); }
void ui_window_cb_ui_bitmap_scaled(int bm, int x, int y) { ui_bitmap_scaled(bm, x, y, gr_bitmap_wrap_mode); }
int  ui_window_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void ui_window_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
float ui_window_cb_ui_get_scale() { return ui_get_scale(); }
#endif
void ui_window_cb_progress_update(int flags) { progress_update(flags); }
// OS, timers, sounds.
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
#endif
bool ui_window_cb_mouse_is_down(int button) { return mouse_is_down(button); }
bool ui_window_cb_mouse_was_pressed(int button) { return mouse_was_pressed(button); }
bool ui_window_cb_point_in_rect(int px, int py, int x, int y, int w, int h) { return point_in_rect(px, py, x, y, w, h); }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_timer_invalidate(int *t) { ((RealtimeTimer *)t)->invalidate(); }
void ui_window_cb_timer_set(int *t, int ms) { ((RealtimeTimer *)t)->SetTimeout(ms); }
#endif
bool ui_window_cb_timer_valid(int *t) { return ((RealtimeTimer *)t)->valid(); }
bool ui_window_cb_timer_elapsed(int *t) { return ((RealtimeTimer *)t)->elapsed(); }
void ui_window_cb_game_play_sound(int handle) { game_play_sound(handle, 1.0f, 0, 0, 0); }
void ui_window_cb_sound_play_2d(int sound) { sound_play_2d(sound, 1.0f); }
// The game.
bool ui_window_cb_game_is_paused() { return game_is_paused(); }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_game_pause() { game_pause(0, 0); }
void ui_window_cb_game_unpause() { game_unpause(); }
#endif
void ui_window_cb_ui_screen_stop_player() { ui_screen_stop_player(); }
void ui_window_cb_mp_send_container_close(container *c, int num_taken, int num_items, item_obj **items, bool *selected)
{
    mp_send_container_close(c->handle, num_taken, num_items, items, selected);
}
int  ui_window_cb_container_num_items(container *c) { return c->num_items; }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
item_obj *ui_window_cb_container_get_item(container *c, int i) { return c->get_item(i); }
void ui_window_cb_container_remove_item(container *c, item_obj *it) { c->remove_item(it); }
int  ui_window_cb_item_is_gold(item_obj *it) { return it->is_gold(); }
#endif
int  ui_window_cb_item_count(item_obj *it) { return it->count; }
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_item_display_name(char *buf, item_obj *it) { item_get_display_name(buf, it->item->type); }
void ui_window_cb_item_obj_pickup(item_obj *it, int flag) { item_obj_pickup(it, flag); }
void ui_window_cb_party_inventory_sort() { party_inventory_sort(party_inventory, party_inventory_count); }
void ui_window_cb_obj_mark_for_delete(void *o) { obj_mark_for_delete(o); }
#endif
// The formatting stays C (the translated text 701 is a format); 700 goes through "%s" as the unit's MODERN_BUILD form.
void ui_window_cb_message_one()
{
    char msg[128];
    sprintf(msg, "%s", XSTR("1 item picked up", 700));
    hud_show_message(msg);
}
void ui_window_cb_message_many(int picked)
{
    char msg[128];
    sprintf(msg, XSTR("%d items picked up", 701), picked);
    hud_show_message(msg);
}
#ifndef RUST_UI_WINDOW_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ui_window_cb_interface_close_to_play() { interface_set_screen(0, 0); }
#endif
}
static_assert(sizeof(RealtimeTimer) == 4 && offsetof(RealtimeTimer, value) == 0, "rust_ui_window: RealtimeTimer is its int");

// ---- The forwarders --------------------------------------------------------------------------------------------------
#define W(p) RG_CPP_REF(ui_window_win_cpp, p)

#if defined(UI_WINDOW_DIFFTEST)
// tools/rust-ui_window-difftest.mjs: the public names are the C++ reference (the test calls the Rust exports itself).
#define TRACE(F, RS, CPP) return CPP
#define CMP(F, SNAP, RS, CPP, CK) return CPP
#define CMPV(F, SNAP, RS, CPP) return CPP
#define CMPIF(F, ACTS, SNAP, RS, CPP, CK) return CPP
#define CMPVIF(F, ACTS, SNAP, RS, CPP) return CPP
#elif !defined(RUST_UI_WINDOW_CHECK)
#define TRACE(F, RS, CPP) return RS
#define CMP(F, SNAP, RS, CPP, CK) return RS
#define CMPV(F, SNAP, RS, CPP) return RS
#define CMPIF(F, ACTS, SNAP, RS, CPP, CK) return RS
#define CMPVIF(F, ACTS, SNAP, RS, CPP) return RS
#else
static rg_snapshot snap;
static void snap_window(ui_window *w) { rg_snap_add(&snap, "window", w, sizeof(ui_window)); }
static void snap_nav()
{
    RG_SNAP_VAR(&snap, ui_nav_best_gadget);
    RG_SNAP_VAR(&snap, ui_nav_best_distance);
}
// new_pickup.cpp's whole .bss (the timer included: no compared call writes it).
static void snap_pickup()
{
    RG_SNAP_VAR(&snap, pickup_item_selected);
    RG_SNAP_VAR(&snap, pickup_mouse_mode);
    RG_SNAP_VAR(&snap, pickup_buttons);
    RG_SNAP_VAR(&snap, pickup_thumb_x);
    RG_SNAP_VAR(&snap, pickup_thumb_y);
    RG_SNAP_VAR(&snap, pickup_item_bm);
    RG_SNAP_VAR(&snap, pickup_thumb_w);
    RG_SNAP_VAR(&snap, pickup_thumb_h);
    RG_SNAP_VAR(&snap, pickup_drag_start_thumb_y);
    RG_SNAP_VAR(&snap, pickup_button_timer);
    RG_SNAP_VAR(&snap, pickup_item_pressed_bm);
    RG_SNAP_VAR(&snap, pickup_thumb_bm_w);
    RG_SNAP_VAR(&snap, pickup_thumb_bm_h);
    RG_SNAP_VAR(&snap, pickup_flags);
    RG_SNAP_VAR(&snap, pickup_pressed_button);
    RG_SNAP_VAR(&snap, pickup_list_pressed);
    RG_SNAP_VAR(&snap, pickup_hover_item);
    RG_SNAP_VAR(&snap, pickup_drag_start_mouse_y);
    RG_SNAP_VAR(&snap, pickup_scroll_pos);
    RG_SNAP_VAR(&snap, pickup_scrollbar_bm);
    RG_SNAP_VAR(&snap, pickup_container);
    RG_SNAP_VAR(&snap, pickup_scrollbar_visible);
}
#define TRACE(F, RS, CPP) RG_TRACE_ONLY(&M, F, CPP)
// A compared call with a result (CK compares r, the Rust's, with v, the C++'s).
#define CMP(F, SNAP, RS, CPP, CK)                                                                                      \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        SNAP;                                                                                                          \
        rg_snap_save(&snap);                                                                                           \
        auto r = RS;                                                                                                   \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        auto v = CPP;                                                                                                  \
        CK;                                                                                                            \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
        return v;                                                                                                      \
    } while (0)
#define CMPV(F, SNAP, RS, CPP)                                                                                         \
    do {                                                                                                               \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        SNAP;                                                                                                          \
        rg_snap_save(&snap);                                                                                           \
        RS;                                                                                                            \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        CPP;                                                                                                           \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
    } while (0)
// Compared only when the call cannot act (ACTS false): otherwise the C++ alone, as a trace-only call.
#define CMPIF(F, ACTS, SNAP, RS, CPP, CK)                                                                              \
    do {                                                                                                               \
        if (M.depth == 0 && (ACTS)) {                                                                                  \
            M.cpp[F]++;                                                                                                \
            return CPP;                                                                                                \
        }                                                                                                              \
        CMP(F, SNAP, RS, CPP, CK);                                                                                     \
    } while (0)
#define CMPVIF(F, ACTS, SNAP, RS, CPP)                                                                                 \
    do {                                                                                                               \
        if (M.depth == 0 && (ACTS)) {                                                                                  \
            M.cpp[F]++;                                                                                                \
            CPP;                                                                                                       \
            return;                                                                                                    \
        }                                                                                                              \
        CMPV(F, SNAP, RS, CPP);                                                                                        \
    } while (0)
#endif
#define CKI rg_ck_i(&k, "result", r, v)
#define CKP rg_ck_p(&k, "result", r, v)
#define SW snap_window(this)
#define SWN (snap_window(this), snap_nav())
#define SP snap_pickup()

#if defined(RUST_UI_WINDOW_CHECK) && !defined(UI_WINDOW_DIFFTEST)
// The "can act" predictions (pure queries only: the mouse, the player input flags, game_flags).
static bool pk_click_acts(int key) { return key == KEY_ENTER || key == KEY_ESC || mouse_was_pressed(0); }
static bool pk_frame_acts(int key)
{
    if (player_input[0] & 0x10)
        return false;
    switch (pickup_mouse_mode) {
    case 0: return pk_click_acts(key);
    case 1: return true;                    // pickup_update_buttons: fires buttons, reads the clock
    case 2: return !mouse_is_down(0);       // the release toggles a row and plays a sound
    default: return false;                  // 3: the drag only moves the thumb
    }
}
static bool pk_leave_acts() { return (pickup_flags & 1) || ((game_flags & 2) && (pickup_flags & 2)); }
#endif

// ui_window (vsdk/window.cpp)
void ui_window::clear_bitmaps() { CMPV(UW_CLEAR_BITMAPS, SW, rs_ui_window_clear_bitmaps(this), W(this)->cpp_clear_bitmaps()); }
int ui_window::handle_arrow_key(int key)
{
    CMP(UW_HANDLE_ARROW_KEY, SWN, rs_ui_window_handle_arrow_key(this, key), W(this)->cpp_handle_arrow_key(key), CKI);
}
void ui_window::nav_up(int x, int y) { CMPV(UW_NAV_UP, SWN, rs_ui_window_nav_up(this, x, y), W(this)->cpp_nav_up(x, y)); }
void ui_window::nav_down(int x, int y) { CMPV(UW_NAV_DOWN, SWN, rs_ui_window_nav_down(this, x, y), W(this)->cpp_nav_down(x, y)); }
void ui_window::nav_left(int x, int y) { CMPV(UW_NAV_LEFT, SWN, rs_ui_window_nav_left(this, x, y), W(this)->cpp_nav_left(x, y)); }
void ui_window::nav_right(int x, int y) { CMPV(UW_NAV_RIGHT, SWN, rs_ui_window_nav_right(this, x, y), W(this)->cpp_nav_right(x, y)); }
bool ui_window::send_event(int event, int value)
{
    TRACE(UW_SEND_EVENT, rs_ui_window_send_event(this, event, value), W(this)->cpp_send_event(event, value));
}
void ui_window::init(int x, int y, int w, int h, int id, int flags)
{
    TRACE(UW_INIT, rs_ui_window_init(this, x, y, w, h, id, flags), W(this)->cpp_init(x, y, w, h, id, flags));
}
void ui_window::dtor() { TRACE(UW_DTOR, rs_ui_window_dtor(this), W(this)->cpp_dtor()); }
int ui_window::get_flags() { CMP(UW_GET_FLAGS, SW, rs_ui_window_get_flags(this), W(this)->cpp_get_flags(), CKI); }
bool ui_window::contains_point(int x, int y)
{
    CMP(UW_CONTAINS_POINT, SW, rs_ui_window_contains_point(this, x, y), W(this)->cpp_contains_point(x, y), CKI);
}
ui_gadget *ui_window::gadget_at(int x, int y)
{
    CMP(UW_GADGET_AT, SW, rs_ui_window_gadget_at(this, x, y), W(this)->cpp_gadget_at(x, y), CKP);
}
void ui_window::draw() { TRACE(UW_DRAW, rs_ui_window_draw(this), W(this)->cpp_draw()); }
int ui_window::process(int key) { TRACE(UW_PROCESS, rs_ui_window_process(this, key), W(this)->cpp_process(key)); }
int ui_window::get_mask_pixel(int x, int y)
{
    CMP(UW_GET_MASK_PIXEL, SW, rs_ui_window_get_mask_pixel(this, x, y), W(this)->cpp_get_mask_pixel(x, y), CKI);
}
bool ui_window::is_hidden() { CMP(UW_IS_HIDDEN, SW, rs_ui_window_is_hidden(this), W(this)->cpp_is_hidden(), CKI); }
bool ui_window::is_disabled() { CMP(UW_IS_DISABLED, SW, rs_ui_window_is_disabled(this), W(this)->cpp_is_disabled(), CKI); }

// The pickup screen (game/new_pickup.cpp)
void pickup_load_bitmaps() { TRACE(PK_LOAD_BITMAPS, rs_ui_window_pickup_load_bitmaps(), cpp_pickup_load_bitmaps()); }
void pickup_init(container *c) { TRACE(PK_INIT, rs_ui_window_pickup_init(c), cpp_pickup_init(c)); }
int pickup_thumb_height() { CMP(PK_THUMB_HEIGHT, SP, rs_ui_window_pickup_thumb_height(), cpp_pickup_thumb_height(), CKI); }
void pickup_update_scrollbar() { CMPV(PK_UPDATE_SCROLLBAR, SP, rs_ui_window_pickup_update_scrollbar(), cpp_pickup_update_scrollbar()); }
void pickup_leave() { CMPVIF(PK_LEAVE, pk_leave_acts(), SP, rs_ui_window_pickup_leave(), cpp_pickup_leave()); }
int pickup_frame(int key) { CMPIF(PK_FRAME, pk_frame_acts(key), SP, rs_ui_window_pickup_frame(key), cpp_pickup_frame(key), CKI); }
int pickup_handle_click(int key)
{
    CMPIF(PK_HANDLE_CLICK, pk_click_acts(key), SP, rs_ui_window_pickup_handle_click(key), cpp_pickup_handle_click(key), CKI);
}
void pickup_page_up() { CMPV(PK_PAGE_UP, SP, rs_ui_window_pickup_page_up(), cpp_pickup_page_up()); }
void pickup_page_down() { CMPV(PK_PAGE_DOWN, SP, rs_ui_window_pickup_page_down(), cpp_pickup_page_down()); }
void pickup_take_selected() { TRACE(PK_TAKE_SELECTED, rs_ui_window_pickup_take_selected(), cpp_pickup_take_selected()); }
void pickup_close() { TRACE(PK_CLOSE, rs_ui_window_pickup_close(), cpp_pickup_close()); }
void pickup_button_action(int id) { TRACE(PK_BUTTON_ACTION, rs_ui_window_pickup_button_action(id), cpp_pickup_button_action(id)); }
void pickup_scroll_up() { CMPV(PK_SCROLL_UP, SP, rs_ui_window_pickup_scroll_up(), cpp_pickup_scroll_up()); }
void pickup_scroll_down() { CMPV(PK_SCROLL_DOWN, SP, rs_ui_window_pickup_scroll_down(), cpp_pickup_scroll_down()); }
void pickup_update_buttons() { TRACE(PK_UPDATE_BUTTONS, rs_ui_window_pickup_update_buttons(), cpp_pickup_update_buttons()); }
void pickup_list_handle_click()
{
    CMPVIF(PK_LIST_HANDLE_CLICK, !mouse_is_down(0), SP, rs_ui_window_pickup_list_handle_click(), cpp_pickup_list_handle_click());
}
void pickup_drag_scrollbar() { CMPV(PK_DRAG_SCROLLBAR, SP, rs_ui_window_pickup_drag_scrollbar(), cpp_pickup_drag_scrollbar()); }
void pickup_draw() { TRACE(PK_DRAW, rs_ui_window_pickup_draw(), cpp_pickup_draw()); }
void pickup_draw_scrollbar() { TRACE(PK_DRAW_SCROLLBAR, rs_ui_window_pickup_draw_scrollbar(), cpp_pickup_draw_scrollbar()); }
void pickup_draw_item_list() { TRACE(PK_DRAW_ITEM_LIST, rs_ui_window_pickup_draw_item_list(), cpp_pickup_draw_item_list()); }
bool pickup_mouse_in_panel(int x, int y)
{
    CMP(PK_MOUSE_IN_PANEL, SP, rs_ui_window_pickup_mouse_in_panel(x, y), cpp_pickup_mouse_in_panel(x, y), CKI);
}

#endif // RUST_UI_WINDOW
