// The differential test of the Rust port's ui_gadget module (round 7, 2026-12-16; src/rust/notes/ui_gadget.md), built
// and run by tools/rust-ui_gadget-difftest.mjs. Not original code.
//
// Every case builds two identical random widget worlds (a window with up to eight gadgets: plain ui_gadget, a test
// class derived from ui_gadget that overrides every virtual method, ui_button, ui_static; a random parent tree, the
// window's list, tooltips, state bitmaps, the UI globals) in two arenas, calls one of the 66 functions on world R
// through the Rust export and on world C through the public C++ name (the glue compiled with UI_GADGET_DIFFTEST,
// whose public names run the units' reference bodies), and compares the results, the logs of every call into other
// C++ (the 2D calls, the window, ui_element's members via the real unit, the timers, the mouse, sounds, the keys, the
// callbacks, the test class's virtual methods) and both arenas and the globals afterwards, with pointers into the
// arenas compared by offset. The answers of the stand-ins come from a hash of the case, the call kind and how many
// such calls the side made, so both sides see the same world as long as they make the same calls.
#include "engine/rust/ui_gadget_rust.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <new>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"

// ---- The arenas, the logs, the answers -----------------------------------------------------------------------------
enum { ARENA = 1 << 16, LOGN = 4096 };
struct Side {
    alignas(16) unsigned char mem[ARENA];
    size_t used;
    uint64_t log[LOGN];
    int nlog;
    unsigned calls[64];
};
static Side sides[2];
static Side *cur;
static uint64_t case_seed;

static void *arena_alloc(size_t n)
{
    size_t a = (cur->used + 15) & ~(size_t)15;
    if (a + n > ARENA) {
        fprintf(stderr, "arena full\n");
        exit(3);
    }
    cur->used = a + n;
    return cur->mem + a;
}
void *operator new(size_t n) { return arena_alloc(n); }
void *operator new[](size_t n) { return arena_alloc(n); }
void operator delete(void *) noexcept {}
void operator delete[](void *) noexcept {}

static uint64_t mix(uint64_t x)
{
    x ^= x >> 33;
    x *= 0xff51afd7ed558ccdULL;
    x ^= x >> 33;
    x *= 0xc4ceb9fe1a85ec53ULL;
    x ^= x >> 33;
    return x;
}
// The pointer as an arena offset when it points into the current side's arena (tag 1 << 40), else as it is.
static uint64_t rel(const void *p)
{
    uintptr_t u = (uintptr_t)p;
    uintptr_t b = (uintptr_t)cur->mem;
    if (u >= b && u < b + ARENA)
        return (uint64_t)(u - b) | (1ULL << 40);
    return (uint64_t)u;
}
static void logv(int kind, uint64_t a = 0, uint64_t b = 0, uint64_t c = 0, uint64_t d = 0)
{
    uint64_t h = mix((uint64_t)kind * 0x9e3779b97f4a7c15ULL ^ mix(a) ^ mix(b + 1) * 3 ^ mix(c + 2) * 5 ^ mix(d + 3) * 7);
    if (cur->nlog < LOGN)
        cur->log[cur->nlog] = h;
    cur->nlog++;
}
static uint64_t answer(int kind)
{
    unsigned n = cur->calls[kind & 63]++;
    return mix(case_seed * 0x100000001b3ULL ^ (uint64_t)kind << 32 ^ n);
}
static uint32_t fbits(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t strhash(const char *s)
{
    uint64_t h = 1469598103934665603ULL;
    while (*s)
        h = (h ^ (unsigned char)*s++) * 1099511628211ULL;
    return h;
}
static uint64_t colbits(const Color *c) { uint32_t u; memcpy(&u, c, 4); return u | ((uint64_t)rel(c) << 32); }

// ---- The stand-ins for the C++ outside the module ----------------------------------------------------------------
enum {
    K_RESET_CLIP = 1, K_SET_CLIP, K_SET_COLOR, K_SET_COLOR_PTR, K_BITMAP, K_STRING, K_RECT, K_LINE, K_STRING_SIZE, K_FONT_H,
    K_FONT_H2, K_MOUSE_DOWN, K_TIMER_SET, K_TIMER_ELAPSED, K_SOUND, K_TIMER_GET, K_KEY_QUEUE, K_KEY_INKEY, K_WIN_HIDDEN,
    K_WIN_MASK, K_WIN_DISABLED, K_WIN_EVENT, K_FILL_INSET, K_RAISED, K_SUNKEN, K_CALLBACK, K_T_SELECTABLE, K_T_DISABLED,
    K_T_MASK, K_T_PROCESS, K_T_DRAW, K_T_EVENT, K_PROGRESS_CB
};
gr::Mode gr_string_mode, gr_bitmap_wrap_mode, gr_line_mode, gr_rect_mode;
void gr::reset_clip() { logv(K_RESET_CLIP); }
namespace gr { void ui_set_clip(int x, int y, int w, int h); }
void gr::ui_set_clip(int x, int y, int w, int h) { logv(K_SET_CLIP, x, y, w, h); }
void gr_set_color(int r, int g, int b, int a) { logv(K_SET_COLOR, r, g, b, a); }
void gr_set_color_ptr(Color *c) { logv(K_SET_COLOR_PTR, colbits(c)); }
void ui_gr_bitmap(int bm, int x, int y, gr::Mode) { logv(K_BITMAP, bm, x, y); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode) { logv(K_STRING, x, y, strhash(s), font); }
void ui_gr_rect(int x, int y, int w, int h, gr::Mode, float z) { logv(K_RECT, x, y, w, h + ((uint64_t)fbits(z) << 32)); }
void ui_gr_line(float x1, float y1, float x2, float y2, gr::Mode) { logv(K_LINE, fbits(x1), fbits(y1), fbits(x2), fbits(y2)); }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    logv(K_STRING_SIZE, strhash(s), len, font);
    uint64_t a = answer(K_STRING_SIZE);
    *w = (int)(a % 200);
    *h = (int)((a >> 16) % 30);
}
int gr_get_font_height(int font) { logv(K_FONT_H, font); return (int)(answer(K_FONT_H) % 20); }
int gr_get_font_height2(int font) { logv(K_FONT_H2, font); return (int)(answer(K_FONT_H2) % 20); }
bool mouse_is_down(int b) { logv(K_MOUSE_DOWN, b); return answer(K_MOUSE_DOWN) & 1; }
void RealtimeTimer::SetTimeout(int ms) { logv(K_TIMER_SET, rel(this), ms); value = ms + 1000; }
bool RealtimeTimer::elapsed() { logv(K_TIMER_ELAPSED, rel(this), value); return answer(K_TIMER_ELAPSED) & 1; }
void ui_play_sound(int i) { logv(K_SOUND, i); }
int timer_get(int scale) { logv(K_TIMER_GET, scale); return (int)(answer(K_TIMER_GET) % 400); }
int key_queue_not_empty() { logv(K_KEY_QUEUE); return answer(K_KEY_QUEUE) % 3 != 0; }
int key_inkey() { logv(K_KEY_INKEY); return (int)(answer(K_KEY_INKEY) % 4); }
ui_tooltip::~ui_tooltip() {}
// The window (window.cpp is not linked): the members the module calls.
ui_window::ui_window() {}
ui_window::~ui_window() {}
void ui_window::dtor() {}
bool ui_window::send_event(int event, int value) { logv(K_WIN_EVENT, rel(this), event, value); return answer(K_WIN_EVENT) & 1; }
bool ui_window::is_disabled() { logv(K_WIN_DISABLED, rel(this)); return disabled || (answer(K_WIN_DISABLED) % 8 == 0); }
bool ui_window::is_hidden() { logv(K_WIN_HIDDEN, rel(this)); return hidden || (answer(K_WIN_HIDDEN) % 8 == 0); }
int ui_window::get_mask_pixel(int px, int py)
{
    logv(K_WIN_MASK, rel(this), px, py);
    if (mask_data) {
        int dx = px - x, dy = py - y;
        if (dx >= 0 && dy >= 0 && dx < w && dy < h)
            return mask_data[dy * w + dx];
    }
    return -1;
}
ui_window ui_window_sentinel;
ui_gadget *ui_nav_best_gadget;
int ui_nav_best_distance;
bool ui_window_processing;
// ui_gadget's members of the slider unit.
void ui_gadget::fill_inset(Color c, int inset) { logv(K_FILL_INSET, rel(this), colbits(&c) & 0xffffffff, inset); }
void ui_gadget::draw_raised(Color *colors, int width) { logv(K_RAISED, rel(this), rel(colors), width); }
void ui_gadget::draw_sunken(Color *colors, int width) { logv(K_SUNKEN, rel(this), rel(colors), width); }
// The UI manager's globals.
ui_colors3 ui_tooltip_colors;
ui_colors5_x3 ui_button_colors;
ui_colors3_x2 ui_static_colors;
ui_gadget *ui_drop_target;
bool ui_drag_dropped;
ui_gadget *ui_current_gadget;
int ui_group_depth;
int ui_mouse_x, ui_mouse_y;
bool ui_left_pressed, ui_right_released, ui_right_pressed, ui_left_double_clicked, ui_left_released, ui_right_double_clicked;
ui_button *ui_drag_gadget;
// The progress unit's data is the unit's own (linked).
extern int progress_next_time, progress_step_count, progress_current, progress_update_count, progress_last_draw;
extern bool progress_abortable, progress_aborted;
extern void (*progress_callback)(int step, int flags);
extern int ui_next_auto_id;

static bool test_callback(int event, int value) { logv(K_CALLBACK, event, value); return answer(K_CALLBACK) % 3 == 0; }
static void test_progress(int step, int flags)
{
    logv(K_PROGRESS_CB, step, flags, progress_current, progress_update_count);
    if (answer(K_PROGRESS_CB) % 4 == 0)
        progress_update(7);   // nested: refused while the callback runs (progress_current)
}

// The test class: a gadget whose virtual methods are the test's (as a list box or a checkbox would be C++'s).
struct tgadget : ui_gadget {
    bool is_selectable() override { logv(K_T_SELECTABLE, rel(this)); return answer(K_T_SELECTABLE) & 1; }
    bool is_disabled() override { logv(K_T_DISABLED, rel(this)); return answer(K_T_DISABLED) % 4 == 0; }
    int get_mask_pixel(int x, int y) override { logv(K_T_MASK, rel(this), x, y); return (int)(answer(K_T_MASK) % 5) - 1; }
    int process(int key) override { logv(K_T_PROCESS, rel(this), key); return key ^ (int)(answer(K_T_PROCESS) % 4); }
    void draw() override { logv(K_T_DRAW, rel(this)); }
    bool send_event(int event, int value) override { logv(K_T_EVENT, rel(this), event, value); return answer(K_T_EVENT) & 1; }
};

// ---- The worlds ------------------------------------------------------------------------------------------------------
struct Rng {
    uint64_t s;
    uint32_t next() { s = s * 6364136223846793005ULL + 1442695040888963407ULL; return (uint32_t)(s >> 33); }
    int range(int a, int b) { return a + (int)(next() % (uint32_t)(b - a + 1)); }
    bool chance(int pct) { return range(0, 99) < pct; }
};
enum { MAXG = 8 };
struct World {
    ui_window *win;
    ui_gadget *g[MAXG];
    int kind[MAXG];   // 0 ui_gadget, 1 tgadget, 2 button, 3 static
    int n;
    ui_gadget *loose;   // a gadget in no list (init / create targets)
    int loose_kind;
};
static World worlds[2];

static void fill_text(Rng &r, char *t, int maxlen)
{
    int n = r.chance(30) ? 0 : r.range(1, maxlen);
    for (int i = 0; i < n; i++)
        t[i] = (char)r.range('a', 'z');
    t[n] = 0;
}
static void fill_bitmap(Rng &r, ui_state_bitmap *b)
{
    b->state = r.range(0, 2);
    b->bm = r.range(-1, 5);
}
static ui_gadget *make(Rng &r, int kind)
{
    ui_gadget *g;
    switch (kind) {
    case 0: g = new ui_gadget; break;
    case 1: g = new tgadget; break;
    case 2: g = new ui_button; break;
    default: g = new ui_static; break;
    }
    return g;
}
static void fill_gadget(Rng &r, World &w, ui_gadget *g, int kind)
{
    g->initialized = 1;
    g->kind = 0;
    g->x = r.range(-20, 120);
    g->y = r.range(-20, 120);
    g->w = r.range(0, 70);
    g->h = r.range(0, 50);
    g->hidden = r.chance(15);
    g->disabled = r.chance(15);
    strcpy(g->name, "g");
    g->id = r.range(-3, 40);
    g->tooltips.next = g->tooltips.prev = &g->tooltips;
    if (r.chance(30)) {
        ui_tooltip *t = new ui_tooltip;
        memset(t, 0, sizeof *t);
        t->next = t->prev = &g->tooltips;
        g->tooltips.next = g->tooltips.prev = t;
        t->owner = g;
    }
    g->callback = r.chance(50) ? test_callback : NULL;
    g->owned = r.chance(50);
    g->hotkeys[0] = r.range(-1, 4);
    g->hotkeys[1] = r.range(-1, 4);
    g->gadget_type = kind == 2 ? UI_TYPE_BUTTON : kind == 3 ? UI_TYPE_STATIC : r.chance(40) ? UI_TYPE_CONTAINER : r.range(4, 8);
    g->hotspot = r.range(0, 3);
    g->window = w.win;
    g->window_prev = g->window_next = NULL;
    g->parent = g->first_child = g->next_sibling = NULL;
    if (kind == 2) {
        ui_button *b = (ui_button *)g;
        b->flags = (int)(r.next() & 0x7ff);
        if (r.chance(50))
            b->flags &= ~0x3c0;
        b->state = r.range(0, 9);
        fill_text(r, b->text, 12);
        b->repeat_timer.value = r.range(0, 100);
        b->press_timer.value = r.range(0, 100);
        b->press_x = r.range(0, 100);
        b->press_y = r.range(0, 100);
        b->font = r.range(-1, 3);
        b->colors = ui_button_colors;
        fill_bitmap(r, &b->state_normal);
        fill_bitmap(r, &b->state_highlighted);
        fill_bitmap(r, &b->state_pressed);
        fill_bitmap(r, &b->state_disabled);
        fill_bitmap(r, &b->state_drag);
        b->drag_type = r.range(0, 3);
        b->drop_types = r.range(0, 3);
        b->count = r.range(0, 5);
        b->capacity = r.range(-1, 6);
        b->drag_amount = r.range(0, 3);
        b->_unk420 = 0xff;
        b->drag_data = b;
        // draw_arrow divides by the inner width and height: keep them non-zero (a zero ends both sides alike).
        int mx = (b->w - 4) / 4 + 2, my = (b->h - 4) / 4 + 2;
        if (b->w - 1 - 2 * mx == 0)
            b->w++;
        if (b->h - 1 - 2 * my == 0)
            b->h++;
    } else if (kind == 3) {
        ui_static *s = (ui_static *)g;
        fill_text(r, s->text, 12);
        s->bm_w = r.range(0, 60);
        s->bm_h = r.range(0, 60);
        s->bm_u = r.range(-1, 5);
        s->bm_v = r.range(-1, 5);
        s->font = r.range(-1, 3);
        s->colors = ui_static_colors;
        fill_bitmap(r, &s->state_normal);
        fill_bitmap(r, &s->state_disabled);
        s->h_justify = r.range(0, 3);
        s->v_justify = r.range(0, 3);
        s->text_x = r.range(-2, 20);
        s->text_y = r.range(-2, 20);
    }
}
static void build(World &w, uint64_t seed)
{
    Rng r = { seed };
    cur->used = 0;
    w.win = new ui_window;
    ui_window *win = w.win;
    win->initialized = 1;
    win->kind = 1;
    win->x = r.range(0, 300);
    win->y = r.range(0, 200);
    win->w = r.range(20, 120);
    win->h = r.range(20, 100);
    win->hidden = r.chance(10);
    win->disabled = r.chance(10);
    win->tooltips.next = win->tooltips.prev = &win->tooltips;
    win->callback = NULL;
    win->gadgets.window_next = win->gadgets.window_prev = &win->gadgets;
    win->first_gadget = NULL;
    win->mask_data = NULL;
    if (r.chance(60)) {
        win->mask_data = (ubyte *)arena_alloc(win->w * win->h);
        for (int i = 0; i < win->w * win->h; i++)
            win->mask_data[i] = (ubyte)r.range(0, 3);
    }
    w.n = r.range(1, MAXG);
    for (int i = 0; i < w.n; i++) {
        w.kind[i] = r.range(0, 3);
        ui_gadget *g = make(r, w.kind[i]);
        w.g[i] = g;
        fill_gadget(r, w, g, w.kind[i]);
        // the window's list (append), then the tree (prepend, as set_parent does)
        ui_gadget *last = win->gadgets.window_prev;
        g->window_next = &win->gadgets;
        g->window_prev = last;
        last->window_next = g;
        win->gadgets.window_prev = g;
        if (i > 0 && r.chance(45)) {
            ui_gadget *p = w.g[r.range(0, i - 1)];
            g->parent = p;
            g->next_sibling = p->first_child;
            p->first_child = g;
        } else {
            g->next_sibling = win->first_gadget;
            win->first_gadget = g;
        }
    }
    win->mouse_over = r.chance(70) ? w.g[r.range(0, w.n - 1)] : NULL;
    win->selected = r.chance(70) ? w.g[r.range(0, w.n - 1)] : NULL;
    w.loose_kind = r.range(0, 3);
    w.loose = make(r, w.loose_kind);
    fill_gadget(r, w, w.loose, w.loose_kind);
}

// The globals of one side, kept for the compare (pointers by arena offset).
struct Globals {
    uint64_t v[24];
};
static void set_globals(World &w, uint64_t seed)
{
    Rng r = { seed ^ 0x5bd1e995 };
    ui_current_gadget = r.chance(60) ? w.g[r.range(0, w.n - 1)] : NULL;
    ui_drag_gadget = NULL;
    if (r.chance(50)) {
        int i = r.range(0, w.n - 1);
        if (w.kind[i] == 2)
            ui_drag_gadget = (ui_button *)w.g[i];
    }
    ui_drop_target = NULL;
    ui_drag_dropped = false;
    ui_mouse_x = r.range(0, 400);
    ui_mouse_y = r.range(0, 300);
    ui_left_pressed = r.chance(40);
    ui_right_pressed = r.chance(30);
    ui_left_released = r.chance(40);
    ui_right_released = r.chance(30);
    ui_left_double_clicked = r.chance(15);
    ui_right_double_clicked = r.chance(15);
    ui_nav_best_gadget = NULL;
    ui_nav_best_distance = r.chance(50) ? 0x7fffffff : r.range(0, 200);
    ui_next_auto_id = r.range(-5, 2);
    progress_current = r.chance(20) ? 1 : 0;
    progress_next_time = r.range(-1, 300);
    progress_callback = r.chance(85) ? test_progress : NULL;
    progress_step_count = r.range(-1, 10);
    progress_update_count = r.range(0, 400);
    progress_last_draw = r.range(0, 400);
    progress_abortable = r.chance(50);
    progress_aborted = r.chance(20);
    unsigned char *c = (unsigned char *)&ui_button_colors;
    for (size_t i = 0; i < sizeof ui_button_colors; i++)
        c[i] = (unsigned char)r.range(0, 3);
    c = (unsigned char *)&ui_static_colors;
    for (size_t i = 0; i < sizeof ui_static_colors; i++)
        c[i] = (unsigned char)r.range(0, 3);
}
static void get_globals(Globals &g)
{
    int i = 0;
    g.v[i++] = rel(ui_current_gadget);
    g.v[i++] = rel(ui_drag_gadget);
    g.v[i++] = rel(ui_drop_target);
    g.v[i++] = ui_drag_dropped;
    g.v[i++] = rel(ui_nav_best_gadget);
    g.v[i++] = (uint32_t)ui_nav_best_distance;
    g.v[i++] = (uint32_t)ui_next_auto_id;
    g.v[i++] = (uint32_t)progress_current;
    g.v[i++] = (uint32_t)progress_next_time;
    g.v[i++] = (uint64_t)(uintptr_t)progress_callback;
    g.v[i++] = (uint32_t)progress_step_count;
    g.v[i++] = (uint32_t)progress_update_count;
    g.v[i++] = (uint32_t)progress_last_draw;
    g.v[i++] = progress_abortable;
    g.v[i++] = progress_aborted;
    while (i < 24)
        g.v[i++] = 0;
}

// ---- The functions -------------------------------------------------------------------------------------------------
static const char *const names[RS_UI_GADGET_COUNT] = {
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
static unsigned long long ncalls[RS_UI_GADGET_COUNT], ndiffs[RS_UI_GADGET_COUNT];

struct Args {
    int i, j, k, a, b, c, d, e;
    int out_x, out_y;
    char text[40];
};
// The target of function f in world w (a gadget of the right class), or NULL when the world has none.
static ui_gadget *pick(World &w, int f, const Args &A, int want)
{
    for (int t = 0; t < w.n; t++) {
        int i = (A.i + t) % w.n;
        if (want < 0 || w.kind[i] == want)
            return w.g[i];
    }
    return NULL;
}

// Runs f on world w: Rust when rust, else the C++ reference. Returns the result (pointers as offsets).
static uint64_t run(int f, World &w, Args &A, bool rust)
{
    ui_gadget *g = pick(w, f, A, -1);
    ui_gadget *o = w.g[A.j % w.n];
    ui_button *b = (ui_button *)pick(w, f, A, 2);
    ui_static *s = (ui_static *)pick(w, f, A, 3);
    ui_state_bitmap *bm = NULL, *bm2 = NULL;
    if (b) {
        ui_state_bitmap *list[5] = { &b->state_normal, &b->state_highlighted, &b->state_pressed, &b->state_disabled, &b->state_drag };
        bm = list[A.a % 5];
        bm2 = list[A.b % 5];
    }
    ui_button *lb = w.loose_kind == 2 ? (ui_button *)w.loose : NULL;
    ui_static *ls = w.loose_kind == 3 ? (ui_static *)w.loose : NULL;
    switch (f) {
    case UG_UNLINK: rust ? rs_ui_gadget_unlink(g) : g->unlink(); return 0;
    case UG_INIT:
        rust ? rs_ui_gadget_init(w.loose, w.win, A.k, A.a, A.b, A.c, A.d, A.e, A.k & 1)
             : w.loose->init(w.win, A.k, A.a, A.b, A.c, A.d, A.e, A.k & 1);
        return 0;
    case UG_IDENTITY: return (uint32_t)(rust ? rs_ui_gadget_identity(g, A.a) : g->identity(A.a));
    case UG_FIND_UP: rust ? rs_ui_gadget_find_nearest_up(g, A.a, A.b) : g->find_nearest_up(A.a, A.b); return 0;
    case UG_FIND_DOWN: rust ? rs_ui_gadget_find_nearest_down(g, A.a, A.b) : g->find_nearest_down(A.a, A.b); return 0;
    case UG_FIND_LEFT: rust ? rs_ui_gadget_find_nearest_left(g, A.a, A.b) : g->find_nearest_left(A.a, A.b); return 0;
    case UG_FIND_RIGHT: rust ? rs_ui_gadget_find_nearest_right(g, A.a, A.b) : g->find_nearest_right(A.a, A.b); return 0;
    case UG_SEND_EVENT: {
        int value = A.k & 1 ? UI_USE_ID : A.b;
        return rust ? rs_ui_gadget_send_event(g, A.a, value) : g->ui_gadget::send_event(A.a, value);
    }
    case UG_PROCESS: return (uint32_t)(rust ? rs_ui_gadget_process(g, A.a) : g->ui_gadget::process(A.a));
    case UG_DTOR: rust ? rs_ui_gadget_dtor(g) : g->ui_gadget::dtor(); return 0;
    case UG_SCREEN_X: return (uint32_t)(rust ? rs_ui_gadget_get_screen_x(g, A.a) : g->get_screen_x(A.a));
    case UG_SCREEN_Y: return (uint32_t)(rust ? rs_ui_gadget_get_screen_y(g, A.a) : g->get_screen_y(A.a));
    case UG_IS_OWNED: return rust ? rs_ui_gadget_is_owned(g) : g->is_owned();
    case UG_IS_HIDDEN:
        if (A.k % 7 == 0)
            g->window = NULL;
        return rust ? rs_ui_gadget_is_hidden(g) : g->is_hidden();
    case UG_IS_SHOWN:
        if (A.k % 7 == 0)
            g->window = NULL;
        return rust ? rs_ui_gadget_is_shown(g) : g->is_shown();
    case UG_IS_DISABLED:
        if (A.k % 7 == 0)
            g->window = NULL;
        return rust ? rs_ui_gadget_is_disabled(g) : g->ui_gadget::is_disabled();
    case UG_SET_PARENT: {
        // a new parent that is not g itself nor below it (no cycle), or none
        ui_gadget *p = A.k % 3 == 0 ? NULL : o;
        for (ui_gadget *q = p; q; q = q->parent)
            if (q == g)
                p = NULL;
        rust ? rs_ui_gadget_set_parent(g, p) : g->set_parent(p);
        return 0;
    }
    case UG_GET_WINDOW: return rel(rust ? rs_ui_gadget_get_window(g) : g->get_window());
    case UG_FIRST_CHILD: return rel(rust ? rs_ui_gadget_get_first_child(g) : g->get_first_child());
    case UG_NEXT_SIBLING: return rel(rust ? rs_ui_gadget_get_next_sibling(g) : g->get_next_sibling());
    case UG_SET_FOCUS: rust ? rs_ui_gadget_set_focus(g) : g->set_focus(); return 0;
    case UG_CLEAR_FOCUS:
        if (A.k & 1)
            ui_current_gadget = g;
        if (A.k % 5 == 0) {
            // ui_window::process's `ui_current_gadget->clear_focus()` with no focus: this is NULL (D27234, first numbered D-R7-UG1)
            ui_current_gadget = NULL;
            g = NULL;
        }
        rust ? rs_ui_gadget_clear_focus(g) : g->clear_focus();
        return 0;
    case UG_IS_SELECTED: return rust ? rs_ui_gadget_is_selected(g) : g->is_selected();
    case UG_IS_MOUSE_OVER: return rust ? rs_ui_gadget_is_mouse_over(g) : g->is_mouse_over();
    case UG_GET_TYPE: return (uint32_t)(rust ? rs_ui_gadget_get_type(g) : g->get_type());
    case UG_SET_HOTKEY: rust ? rs_ui_gadget_set_hotkey(g, A.a, A.k & 1) : g->set_hotkey(A.a, A.k & 1); return 0;
    case UG_CLEAR_HOTKEYS: rust ? rs_ui_gadget_clear_hotkeys(g) : g->clear_hotkeys(); return 0;
    case UG_HAS_HOTKEY: return rust ? rs_ui_gadget_has_hotkey(g, A.k % 6 - 1) : g->has_hotkey(A.k % 6 - 1);
    case UG_MASK_PIXEL:
        return (uint32_t)(rust ? rs_ui_gadget_get_mask_pixel(g, A.a + w.win->x, A.b + w.win->y)
                               : g->ui_gadget::get_mask_pixel(A.a + w.win->x, A.b + w.win->y));
    case UG_HIT_TEST: {
        int x = A.a * 3 + w.win->x, y = A.b * 3 + w.win->y;
        return rel(rust ? rs_ui_gadget_hit_test(g, x, y) : g->hit_test(x, y));
    }
    case UG_SET_HOTSPOT: rust ? rs_ui_gadget_set_hotspot(g, A.k % 5 - 1) : g->set_hotspot(A.k % 5 - 1); return 0;
    case UG_DRAW: rust ? rs_ui_gadget_draw(g) : g->ui_gadget::draw(); return 0;
    case UG_IS_SELECTABLE: return rust ? rs_ui_gadget_is_selectable(g) : g->ui_gadget::is_selectable();
    case UG_SET_DISABLED: rust ? rs_ui_gadget_set_disabled(g, A.k & 1) : g->ui_gadget::set_disabled(A.k & 1); return 0;
    case UG_SET_ENABLED: rust ? rs_ui_gadget_set_enabled(g, A.k & 1) : g->ui_gadget::set_enabled(A.k & 1); return 0;
    case UG_CLEAR_WINDOW_REFS: rust ? rs_ui_gadget_clear_window_refs(g) : g->clear_window_refs(); return 0;
    }
    if (f >= SB_LINK && f <= SB_DRAW && !bm)
        return 0x5ab;   // no button in this world
    switch (f) {
    case SB_LINK: {
        if (bm == bm2)
            return 0;
        // splice a lone bitmap: the drag bitmap is alone in its ring after the constructor
        ui_state_bitmap *lone = &b->state_drag;
        lone->next = lone;
        ui_state_bitmap *into = bm == lone ? &b->state_normal : bm;
        rust ? rs_ui_gadget_bitmap_link(lone, into) : lone->link(into);
        return 0;
    }
    case SB_CLEAR: rust ? rs_ui_gadget_bitmap_clear(bm) : bm->clear(); return 0;
    case SB_SET: rust ? rs_ui_gadget_bitmap_set(bm, A.a) : bm->set(A.a); return 0;
    case SB_DRAW:
        return rust ? rs_ui_gadget_bitmap_draw(bm, A.a, A.b, A.c, A.d, A.e % 4 - 1, A.k % 4 - 1)
                    : bm->draw(A.a, A.b, A.c, A.d, A.e % 4 - 1, A.k % 4 - 1);
    }
    if (f >= BT_FIRE_CLICK && f <= BT_IS_SELECTABLE && !b && f != BT_CREATE && f != BT_CREATE_IN_PARENT)
        return 0x5ab;
    switch (f) {
    case BT_FIRE_CLICK: rust ? rs_ui_gadget_button_fire_click(b, A.k & 1) : b->fire_click(A.k & 1); return 0;
    case BT_CAN_ACCEPT_DROP: return rust ? rs_ui_gadget_button_can_accept_drop(b) : b->can_accept_drop();
    case BT_PROCESS: {
        int key = A.k % 3 == 0 ? 0x1c : A.k % 6 - 1;
        if (b->state == 5 && !ui_drag_gadget)
            b->state = 0;   // state 5 (a drop target) exists only during a drag; without one both sides read NULL
        return (uint32_t)(rust ? rs_ui_gadget_button_process(b, key) : b->process(key));
    }
    case BT_DTOR: rust ? rs_ui_gadget_button_dtor(b) : b->dtor(); return 0;
    case BT_CREATE:
        if (!lb)
            return 0x5ab;
        rust ? rs_ui_gadget_button_create(lb, w.win, A.a, A.b, A.c, A.d, A.e, A.k, A.k & 2)
             : lb->create(w.win, A.a, A.b, A.c, A.d, A.e, A.k, A.k & 2);
        return 0;
    case BT_CREATE_IN_PARENT:
        if (!lb)
            return 0x5ab;
        rust ? rs_ui_gadget_button_create_in_parent(lb, o, A.a, A.b, A.c, A.d, A.e, A.k, A.k & 2)
             : lb->create_in_parent(o, A.a, A.b, A.c, A.d, A.e, A.k, A.k & 2);
        return 0;
    case BT_SET_TOOLTIP:
        rust ? rs_ui_gadget_button_set_tooltip(b, A.text, A.a, A.b, A.c) : b->set_tooltip(A.text, A.a, A.b, A.c);
        return 0;
    case BT_SET_TEXT: rust ? rs_ui_gadget_button_set_text(b, A.text) : b->set_text(A.text); return 0;
    case BT_WAS_CLICKED: return rust ? rs_ui_gadget_button_was_clicked(b) : b->was_clicked();
    case BT_IS_PRESSED: return rust ? rs_ui_gadget_button_is_pressed(b) : b->is_pressed();
    case BT_GET_FLAGS: return (uint32_t)(rust ? rs_ui_gadget_button_get_flags(b) : b->get_flags());
    case BT_GET_TEXT: return rel(rust ? rs_ui_gadget_button_get_text(b) : b->get_text());
    case BT_DRAG_ORIGIN:
        rust ? rs_ui_gadget_button_get_drag_origin(b, &A.out_x, &A.out_y) : b->get_drag_origin(&A.out_x, &A.out_y);
        return (uint32_t)A.out_x | (uint64_t)(uint32_t)A.out_y << 32;
    case BT_PRESS: rust ? rs_ui_gadget_button_press(b) : b->press(); return 0;
    case BT_DRAW_ARROW: rust ? rs_ui_gadget_button_draw_arrow(b) : b->draw_arrow(); return 0;
    case BT_DRAW: rust ? rs_ui_gadget_button_draw(b) : b->draw(); return 0;
    case BT_IS_SELECTABLE: return rust ? rs_ui_gadget_button_is_selectable(b) : b->is_selectable();
    }
    if (f >= ST_DTOR && f <= ST_DRAW && !s && f != ST_CREATE)
        return 0x5ab;
    switch (f) {
    case ST_DTOR: rust ? rs_ui_gadget_static_dtor(s) : s->dtor(); return 0;
    case ST_PROCESS: return (uint32_t)(rust ? rs_ui_gadget_static_process(s, A.a) : s->process(A.a));
    case ST_CREATE:
        if (!ls)
            return 0x5ab;
        rust ? rs_ui_gadget_static_create(ls, w.win, A.a, A.b, A.c, A.d, A.e, A.k & 1)
             : ls->create(w.win, A.a, A.b, A.c, A.d, A.e, A.k & 1);
        return 0;
    case ST_SET_TOOLTIP:
        rust ? rs_ui_gadget_static_set_tooltip(s, A.text, A.a, A.b, A.c) : s->set_tooltip(A.text, A.a, A.b, A.c);
        return 0;
    case ST_SET_TEXT: rust ? rs_ui_gadget_static_set_text(s, A.text) : s->set_text(A.text); return 0;
    case ST_GET_TEXT: return rel(rust ? rs_ui_gadget_static_get_text(s) : s->get_text());
    case ST_DRAW: rust ? rs_ui_gadget_static_draw(s) : s->draw(); return 0;
    case PR_SET_CALLBACK: {
        void (*cb)(int, int) = A.k % 3 == 0 ? NULL : test_progress;
        if (!cb && !progress_callback)
            progress_callback = test_progress;   // ending with no callback crashes both
        return (uint32_t)(rust ? rs_ui_gadget_progress_set_callback(cb, A.a, A.k & 1) : progress_set_callback(cb, A.a, A.k & 1));
    }
    case PR_UPDATE: return rust ? rs_ui_gadget_progress_update(A.a) : progress_update(A.a);
    }
    return 0;
}

// Arena compare: 8-byte words; equal, or both pointers into their own arena at the same offset.
static size_t arena_diff(const Side &r, const Side &c)
{
    size_t n = r.used > c.used ? r.used : c.used;
    uintptr_t br = (uintptr_t)r.mem, bc = (uintptr_t)c.mem;
    for (size_t o = 0; o + 8 <= ((n + 7) & ~(size_t)7); o += 8) {
        uint64_t a, b;
        memcpy(&a, r.mem + o, 8);
        memcpy(&b, c.mem + o, 8);
        if (a == b)
            continue;
        if (a >= br && a < br + ARENA && b >= bc && b < bc + ARENA && a - br == b - bc)
            continue;
        return o + 1;
    }
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 150000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    int only = argc > 3 ? atoi(argv[3]) : -1;
    unsigned long long total = 0, shown = 0;
    for (long n = 0; n < cases; n++) {
        int f = only >= 0 ? only : (int)(n % RS_UI_GADGET_COUNT);
        case_seed = mix(seed * 1000003 + n);
        Rng ar = { case_seed ^ 0xabcdef };
        Args A;
        A.i = ar.range(0, 100);
        A.j = ar.range(0, 100);
        A.k = ar.range(0, 1000);
        A.a = ar.range(-30, 160);
        A.b = ar.range(-30, 160);
        A.c = ar.range(-10, 80);
        A.d = ar.range(-10, 80);
        A.e = ar.range(-10, 60);
        A.out_x = A.out_y = 0;
        int tl = ar.range(0, 30);
        for (int i = 0; i < tl; i++)
            A.text[i] = (char)ar.range('A', 'Z');
        A.text[tl] = 0;
        uint64_t res[2];
        Globals gl[2];
        for (int side = 0; side < 2; side++) {
            cur = &sides[side];
            cur->nlog = 0;
            memset(cur->calls, 0, sizeof cur->calls);
            memset(cur->mem, 0, sizeof cur->mem);
            build(worlds[side], case_seed);
            set_globals(worlds[side], case_seed);
            Args a = A;
            res[side] = run(f, worlds[side], a, side == 0);
            get_globals(gl[side]);
        }
        ncalls[f]++;
        const char *why = NULL;
        if (res[0] != res[1])
            why = "result";
        else if (sides[0].nlog != sides[1].nlog || memcmp(sides[0].log, sides[1].log, sizeof(uint64_t) * (sides[0].nlog < LOGN ? sides[0].nlog : LOGN)))
            why = "calls out";
        else if (memcmp(&gl[0], &gl[1], sizeof gl[0]))
            why = "globals";
        else if (arena_diff(sides[0], sides[1]))
            why = "memory";
        if (why) {
            ndiffs[f]++;
            total++;
            if (shown++ < 20)
                printf("case %ld %s: %s differs (rs %llx cpp %llx, logs %d / %d, memory at %zu)\n", n, names[f], why,
                       (unsigned long long)res[0], (unsigned long long)res[1], sides[0].nlog, sides[1].nlog,
                       arena_diff(sides[0], sides[1]));
        }
    }
    printf("ui_gadget difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < RS_UI_GADGET_COUNT; f++)
        printf("  %-26s %llu calls %llu differences\n", names[f], ncalls[f], ndiffs[f]);
    printf("ui_gadget difftest total %llu differences\n", total);
    return total ? 1 : 0;
}
