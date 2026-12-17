// The differential test of the Rust port's ui_window module (2026-12-17, round 8; src/rust/notes/ui_window.md): all
// 38 ported functions, the 17 ui_window members of vsdk/window.cpp and the 21 pickup-screen functions of
// game/new_pickup.cpp, on random states: the C++ reference body (cpp_<name>; the units compiled with RUST_UI_WINDOW,
// and the glue with UI_WINDOW_DIFFTEST, whose public names then run the C++ bodies) against the Rust export
// (rs_ui_window_<name>), with stand-ins for every function the units and the glue's shims call. Each stand-in logs its
// call (an id and its arguments: numbers, float bits, string hashes, pointers as arena offsets) and answers from a hash
// of the case seed and the call's position in the log, so two sides that make the same calls in the same order get
// the same answers and any other order shows. Gadgets are a test class overriding every virtual method of ui_gadget
// (each logs; is_selectable answers from the gadget's own byte, so the "+Always a selection" loop of
// ui_window::process, which never advances, cannot hang the test). After each side the log, the result and the world
// (an arena with four windows, eight gadgets, a container and its items; the window list's sentinel; the UI globals;
// new_pickup.cpp's whole .bss) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-ui_window-difftest.mjs. Not original code; no game files.
//
//   ui_window-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include "engine/rust/ui_window_rust.h"   // first: the reference class of the final ui_window
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <new>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_pickup.h"
#include "summoner/player/player.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "summoner/multi/multicontainer.h"

// ---- The units' data (defined by the units) and the other data they read (defined here) ----------------------------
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
extern int pickup_list_row_width[3], pickup_list_count_x[3], pickup_list_button_x[3];

ui_window ui_window_sentinel;
ui_window_color_set ui_window_colors;
int ui_group_depth;
int ui_mouse_x, ui_mouse_y;
bool ui_left_pressed, ui_left_released, ui_right_pressed, ui_right_released, ui_left_double_clicked,
    ui_right_double_clicked;
ui_gadget *ui_current_gadget;
int game_mouse_z;
int game_flags;
int game_mouse_x, game_mouse_y;
unsigned int player_input[3];
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface;
char *localize_strings[1000];
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
gr::Mode gr_rect_mode(0, 0, 0, 3, 0, 3);
Color ui_color_text;
party_inventory_entry party_inventory[521];
int party_inventory_count;

// ---- The call log and the answers ----------------------------------------------------------------------------------
static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }

#define LOG_MAX 4096
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t dummy_log;
static log_t *cur_log = &dummy_log;   // the static destructors at exit also log
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static void call(int id) { lg(0x1000 + id); call_no++; }

// The arena: every window, gadget, container and item of a case (pointers are logged as offsets into it).
alignas(16) static unsigned char arena[0x8000];
static uint64_t pidx(const void *p)
{
    if (!p)
        return 0xffffffff;
    if (p == &ui_window_sentinel)
        return 0xfffffffe;
    if ((const unsigned char *)p >= arena && (const unsigned char *)p < arena + sizeof arena)
        return (uint64_t)((const unsigned char *)p - arena);
    if (p == &pickup_item_selected)
        return 0xfffffffd;
    if (p == &pickup_button_timer)
        return 0xfffffffc;
    if (p == &ui_color_text)
        return 0xfffffffb;
    if ((const unsigned char *)p >= (const unsigned char *)&ui_window_colors &&
        (const unsigned char *)p < (const unsigned char *)&ui_window_colors + sizeof ui_window_colors)
        return 0xfff00000 + (uint64_t)((const unsigned char *)p - (const unsigned char *)&ui_window_colors);
    return 0xbadbad;
}

// ---- The test gadget: every virtual method of ui_gadget, logged ------------------------------------------------------
struct tg : ui_gadget {
    unsigned char sel_ok;     // is_selectable's answer (fixed per gadget: see the top)
    void dtor() override { call(100); lg(pidx(this)); }
    bool send_event(int event, int value) override
    {
        call(101); lg(pidx(this)); lg(event); lg(value);
        return ans_bool(101, 50);
    }
    void set_disabled(bool d) override { call(102); lg(pidx(this)); lg(d); }
    void set_enabled(bool e) override { call(103); lg(pidx(this)); lg(e); }
    bool is_disabled() override { call(104); lg(pidx(this)); return ans_bool(104, 30); }
    int process(int key) override
    {
        call(105); lg(pidx(this)); lg(key);
        return ans_bool(105, 70) ? key : ans_int(106, 0x110);
    }
    int get_mask_pixel(int x, int y) override { call(107); lg(pidx(this)); lg(x); lg(y); return ans_int(107, 300) - 1; }
    void draw() override { call(108); lg(pidx(this)); }
    bool is_selectable() override { call(109); lg(pidx(this)); return sel_ok != 0; }
};

enum { NW = 4, NG = 8, NI = 16 };
static ui_window *win[NW];
static tg *gad[NG];
static container *cont;
static item_obj *items[NI];
static item_info *infos[NI];
static void *vptr_window, *vptr_gadget;   // restored per case (~ui_gadget's stand-in resets a gadget's)

static ui_gadget *answer_gadget(int id, int pct_null)
{
    if (ans_bool(id, pct_null))
        return NULL;
    return gad[ans_int(id + 1, NG)];
}

// ---- The stand-ins: ui_gadget's and ui_element's members (other units), the UI manager ---------------------------------
bool ui_gadget::is_owned() { call(1); lg(pidx(this)); return ans_bool(1, 50); }
ui_gadget *ui_gadget::hit_test(int x, int y) { call(2); lg(pidx(this)); lg(x); lg(y); return answer_gadget(2, 60); }
int ui_gadget::get_screen_x(int offset) { call(3); lg(pidx(this)); lg(offset); return ans_int(3, 1400) - 200; }
int ui_gadget::get_screen_y(int offset) { call(4); lg(pidx(this)); lg(offset); return ans_int(4, 1000) - 150; }
static void find(int id, ui_gadget *g, int x, int y)
{
    call(id); lg(pidx(g)); lg(x); lg(y);
    if (ans_bool(id, 50)) {
        ui_nav_best_gadget = answer_gadget(id + 10, 20);
        ui_nav_best_distance = ans_int(id + 20, 100000);
    }
}
void ui_gadget::find_nearest_up(int x, int y) { find(5, this, x, y); }
void ui_gadget::find_nearest_down(int x, int y) { find(6, this, x, y); }
void ui_gadget::find_nearest_left(int x, int y) { find(7, this, x, y); }
void ui_gadget::find_nearest_right(int x, int y) { find(8, this, x, y); }
void ui_gadget::clear_focus() { call(9); lg(pidx(this)); }
ui_gadget::~ui_gadget() { call(10); lg(pidx(this)); }
void ui_element::get_size(int *w, int *h)
{
    call(11); lg(pidx(this));
    *w = ans_int(11, 500) - 20;
    *h = ans_int(12, 400) - 20;
}
void ui_element::init(int kind, int x, int y, int w, int h, int id)
{
    call(12); lg(pidx(this)); lg(kind); lg(x); lg(y); lg(w); lg(h); lg(id);
}
void ui_element::dtor() { call(13); lg(pidx(this)); }
bool ui_element::is_hidden() { call(14); lg(pidx(this)); return ans_bool(14, 30); }
bool ui_element::is_disabled() { call(15); lg(pidx(this)); return ans_bool(15, 30); }
void ui_init() { call(16); }
void ui_draw_bevel(int x, int y, int w, int h, Color *light, Color *dark, int width, int inset)
{
    call(17); lg(x); lg(y); lg(w); lg(h); lg(pidx(light)); lg(pidx(dark)); lg(width); lg(inset);
}
void operator delete(void *p) noexcept
{
    if ((unsigned char *)p >= arena && (unsigned char *)p < arena + sizeof arena) {
        call(18); lg(pidx(p));
        return;
    }
    free(p);
}
void operator delete(void *p, size_t) noexcept { operator delete(p); }

// ---- 2D, OS, timers, sounds ------------------------------------------------------------------------------------------
void gr::reset_clip() { call(20); }
void gr_set_color(int r, int g, int b, int a) { call(21); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(22); lg(pidx(c)); }
void ui_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
{
    call(23); lg(bm); lg(x); lg(y); lg(w); lg(h); lg(sx); lg(sy); lg(sw); lg(sh); lg(mb(mode));
}
void ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z)
{
    call(24); lg(x); lg(y); lg(w); lg(h); lg(mb(mode)); lg(fb(z));
}
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode)
{
    call(25); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode));
}
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(26); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(26, 300);
    *out_h = ans_int(27, 40);
}
int gr_get_font_height(int font) { call(27); lg(font); return ans_int(28, 40); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(28); lg(bm); lg(x); lg(y); lg(mb(mode)); }
static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };
float ui_get_scale() { call(29); return scales[ans_int(29, 10)]; }
bool progress_update(int flags) { call(30); lg(flags); return ans_bool(30, 50); }
int bm_load(const char *name, int path_id, int unk)
{
    call(31); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(31, 10) ? -1 : ans_int(32, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(32); lg(bm);
    *w = ans_int(33, 2049) - 1;
    *h = ans_int(34, 2049) - 1;
}
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    call(33);
    *dx = ans_bool(35, 60) ? 0 : ans_int(36, 7) - 3;
    *dy = ans_bool(37, 60) ? 0 : ans_int(38, 7) - 3;
    *dz = ans_bool(39, 50) ? 0 : ans_int(40, 5) - 2;
}
bool mouse_is_down(int button) { call(34); lg(button); return ans_bool(41, 50); }
bool mouse_was_pressed(int button) { call(35); lg(button); return ans_bool(42, 40); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(36); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
void RealtimeTimer::invalidate() { call(37); lg(pidx(this)); }
void RealtimeTimer::SetTimeout(int ms) { call(38); lg(pidx(this)); lg(ms); }
bool RealtimeTimer::valid() { call(39); lg(pidx(this)); return ans_bool(43, 60); }
bool RealtimeTimer::elapsed() { call(40); lg(pidx(this)); return ans_bool(44, 50); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(41); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(45, 100);
}
int sound_play_2d(int sound, float volume) { call(42); lg(sound); lg(fb(volume)); return ans_int(46, 100); }

// ---- The game ----------------------------------------------------------------------------------------------------------
bool game_is_paused() { call(50); return ans_bool(50, 50); }
void game_pause(int a, int b) { call(51); lg(a); lg(b); }
void game_unpause() { call(52); }
void ui_screen_stop_player() { call(53); }
void mp_send_container_close(int handle, int num_taken, int num_items, item_obj **list, bool *selected)
{
    call(54); lg(handle); lg(num_taken); lg(num_items); lg(list ? 1 : 0); lg(pidx(selected));
    for (int i = 0; list && i < num_items && i < 16; i++)
        lg(pidx(list[i]));
}
item_obj *container::get_item(int i)
{
    call(55); lg(pidx(this)); lg(i);
    return ::items[(unsigned)i % NI];   // any index (the scroll position may be negative in the random states)
}
void container::remove_item(item_obj *it) { call(56); lg(pidx(this)); lg(pidx(it)); }
int item_obj::is_gold() { call(57); lg(pidx(this)); return ans_bool(57, 30); }
void item_get_display_name(char *buf, ItemType *type)
{
    call(58); lg((uint64_t)(uintptr_t)type);
    static const char *const names[] = { "Short Sword", "", "Potion of Healing", "Gold", "A very long item name, 40 chars." };
    snprintf(buf, 64, "%s", names[ans_int(58, 5)]);
}
void item_obj_pickup(item_obj *it, int flag) { call(59); lg(pidx(it)); lg(flag); }
void party_inventory_sort(party_inventory_entry *inv, int count) { call(60); lg(inv == party_inventory); lg(count); }
void obj_mark_for_delete(void *o) { call(61); lg(pidx(o)); }
void hud_show_message(const char *text) { call(62); lg(sh(text)); }
void interface_set_screen(int id, void *arg) { call(63); lg(id); lg(pidx(arg)); }
static bool test_callback(int event, int value)
{
    call(64); lg(event); lg(value);
    return ans_bool(64, 50);
}

// ---- The world: what a call may change -----------------------------------------------------------------------------
struct range_t {
    void *p;
    size_t n;
};
static const range_t ranges[] = {
    { arena, sizeof arena },
    { &ui_window_sentinel, sizeof ui_window_sentinel },
    { &ui_nav_best_gadget, sizeof ui_nav_best_gadget },
    { &ui_nav_best_distance, sizeof ui_nav_best_distance },
    { &ui_window_processing, sizeof ui_window_processing },
    { &ui_left_pressed, 1 }, { &ui_left_released, 1 }, { &ui_right_pressed, 1 }, { &ui_right_released, 1 },
    { &ui_left_double_clicked, 1 }, { &ui_right_double_clicked, 1 },
    { &game_mouse_z, sizeof game_mouse_z },
    { pickup_item_selected, sizeof pickup_item_selected },
    { &pickup_mouse_mode, 4 }, { pickup_buttons, sizeof pickup_buttons }, { &pickup_thumb_x, 4 }, { &pickup_thumb_y, 4 },
    { pickup_item_bm, sizeof pickup_item_bm }, { &pickup_thumb_w, 4 }, { &pickup_thumb_h, 4 },
    { &pickup_drag_start_thumb_y, 4 }, { &pickup_button_timer, 4 }, { pickup_item_pressed_bm, sizeof pickup_item_pressed_bm },
    { &pickup_thumb_bm_w, 4 }, { &pickup_thumb_bm_h, 4 }, { &pickup_flags, 4 }, { &pickup_pressed_button, 4 },
    { &pickup_list_pressed, 1 }, { &pickup_hover_item, 4 }, { &pickup_drag_start_mouse_y, 4 }, { &pickup_scroll_pos, 4 },
    { &pickup_scrollbar_bm, 4 }, { &pickup_container, sizeof pickup_container }, { &pickup_scrollbar_visible, 1 },
};
enum { NR = sizeof ranges / sizeof ranges[0] };
static size_t world_size()
{
    size_t n = 0;
    for (int i = 0; i < NR; i++)
        n += ranges[i].n;
    return n;
}
static void world_get(unsigned char *w)
{
    for (int i = 0; i < NR; i++) {
        memcpy(w, ranges[i].p, ranges[i].n);
        w += ranges[i].n;
    }
}
static void world_set(const unsigned char *w)
{
    for (int i = 0; i < NR; i++) {
        memcpy(ranges[i].p, w, ranges[i].n);
        w += ranges[i].n;
    }
}

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static bool rndb(int pct) { return rndi(100) < pct; }

static const int keys[] = { 0, 0, 0, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT,
                            KEY_ENTER, KEY_ESC, KEY_SPACE, 0x02, 0x10, 0xd2 };

// The objects are built once (constructors), then their fields are set per case.
static void build_objects()
{
    size_t off = 0;
    for (int i = 0; i < NW; i++) {
        win[i] = new (arena + off) ui_window;
        off += (sizeof(ui_window) + 15) & ~(size_t)15;
    }
    for (int i = 0; i < NG; i++) {
        gad[i] = new (arena + off) tg;
        off += (sizeof(tg) + 15) & ~(size_t)15;
    }
    cont = (container *)(arena + off);
    off += (sizeof(container) + 15) & ~(size_t)15;
    for (int i = 0; i < NI; i++) {
        items[i] = (item_obj *)(arena + off);
        off += (sizeof(item_obj) + 15) & ~(size_t)15;
        infos[i] = (item_info *)(arena + off);
        off += (sizeof(item_info) + 15) & ~(size_t)15;
    }
    memcpy(&vptr_window, win[0], sizeof(void *));
    memcpy(&vptr_gadget, gad[0], sizeof(void *));
    if (off > sizeof arena) {
        printf("arena too small (%zu)\n", off);
        exit(2);
    }
}

static void random_element(ui_element *e)
{
    e->kind = rndi(2);
    e->x = rndi(1100) - 50;
    e->y = rndi(800) - 50;
    e->w = rndi(400) - 10;
    e->h = rndi(300) - 10;
    e->hidden = rndb(20);
    e->disabled = rndb(20);
    e->id = rndi(200) - 50;
    e->callback = rndb(70) ? test_callback : NULL;
}

static void random_world(int f)
{
    // Windows: the list sentinel <-> w0 <-> w1 <-> w2 <-> sentinel; w3 is outside the list (for init).
    ui_window_sentinel.next = win[0];
    ui_window_sentinel.prev = win[2];
    for (int i = 0; i < NW; i++) {
        ui_window *w = win[i];
        memcpy(w, &vptr_window, sizeof(void *));
        random_element(w);
        w->flags = (int)(rnd() & 0x7f);
        if (rndb(10))
            w->flags |= UI_WINDOW_DESTROY;
        w->group = rndb(70) ? ui_group_depth : ui_group_depth + (rndb(50) ? 1 : -1);   // other groups above and below
        w->mask_bm = rndi(10) - 2;
        w->background_bm = rndb(50) ? -1 : rndi(100);
        w->refresh = rndb(30);
        w->colors = &ui_window_colors.c0;
        w->first_gadget = NULL;
        w->mouse_over = NULL;
        w->selected = NULL;
        w->gadgets.window_next = w->gadgets.window_prev = &w->gadgets;
        w->mask_data = NULL;
        if (i < 3) {
            w->next = i < 2 ? win[i + 1] : &ui_window_sentinel;
            w->prev = i > 0 ? win[i - 1] : &ui_window_sentinel;
        } else {
            w->next = rndb(50) ? NULL : &ui_window_sentinel;
            w->prev = &ui_window_sentinel;
        }
    }
    // The mask of window 0 (when it has one) lives in the arena's tail.
    if (rndb(50)) {
        ui_window *w = win[0];
        w->w = rndi(60);
        w->h = rndi(60);
        unsigned char *m = arena + sizeof arena - 4096;
        for (int k = 0; k < 4096; k++)
            m[k] = (unsigned char)rnd();
        w->mask_data = m;
    }
    // Gadgets: each in one window's ring (windows 0..2); a random subset chained from first_gadget.
    ui_gadget *last_top[3] = { NULL, NULL, NULL };
    for (int i = 0; i < NG; i++) {
        tg *g = gad[i];
        memcpy(g, &vptr_gadget, sizeof(void *));
        random_element(g);
        g->sel_ok = rndb(60);
        g->owned = rndb(50);
        int wi = rndi(3);
        ui_window *w = win[wi];
        g->window = w;
        g->window_prev = w->gadgets.window_prev;
        g->window_next = &w->gadgets;
        w->gadgets.window_prev->window_next = g;
        w->gadgets.window_prev = g;
        g->parent = NULL;
        g->first_child = NULL;
        g->next_sibling = NULL;
        if (rndb(70)) {
            if (last_top[wi])
                last_top[wi]->next_sibling = g;
            else
                w->first_gadget = g;
            last_top[wi] = g;
        }
    }
    for (int i = 0; i < 3; i++) {
        ui_window *w = win[i];
        if (rndb(50))
            w->selected = (ui_gadget *)gad[rndi(NG)];
        if (rndb(50))
            w->mouse_over = (ui_gadget *)gad[rndi(NG)];
        // "+Always a selection" with no selection: the first gadget of the list must be selectable, or both sides hang
        // in the same never-advancing loop (window.cpp, ui_window::process).
        if ((w->flags & UI_WINDOW_ALWAYS_SEL) && !w->selected && w->gadgets.window_next != &w->gadgets)
            ((tg *)w->gadgets.window_next)->sel_ok = 1;
    }
    ui_current_gadget = rndb(30) ? NULL : (ui_gadget *)gad[rndi(NG)];
    ui_nav_best_gadget = rndb(50) ? NULL : (ui_gadget *)gad[rndi(NG)];
    ui_nav_best_distance = rndi(1000);
    ui_window_processing = rndb(20);
    ui_mouse_x = rndi(1100) - 50;
    ui_mouse_y = rndi(800) - 50;
    if (rndb(50)) {   // the mouse over a window
        ui_window *w = win[rndi(3)];
        ui_mouse_x = w->x + rndi(w->w > 0 ? w->w + 2 : 2) - 1;
        ui_mouse_y = w->y + rndi(w->h > 0 ? w->h + 2 : 2) - 1;
    }
    ui_left_pressed = rndb(40); ui_left_released = rndb(40); ui_right_pressed = rndb(40);
    ui_right_released = rndb(40); ui_left_double_clicked = rndb(20); ui_right_double_clicked = rndb(20);
    game_mouse_z = rndi(10);

    // The pickup screen.
    int n = rndi(NI + 1);
    if (rndb(30))
        n = rndi(8);
    cont->num_items = n;
    cont->handle = rndi(100000);
    for (int i = 0; i < NI; i++) {
        items[i]->count = rndb(70) ? 1 + rndi(3) : rndi(300) - 1;
        items[i]->item = infos[i];
        infos[i]->type = (ItemType *)(uintptr_t)(0x1000 + i * 8);
    }
    pickup_container = (f == PK_DRAW_ITEM_LIST && rndb(10)) ? NULL : cont;
    for (int i = 0; i < 16; i++)
        pickup_item_selected[i] = rndb(70);
    pickup_mouse_mode = rndi(5) - (rndb(5) ? 1 : 0);
    for (int i = 0; i < 9; i++) {
        screen_button *b = &pickup_buttons[i];
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(1100) - 50;
        b->y = rndi(800) - 50;
        b->w = rndi(200);
        b->h = rndi(150);
    }
    pickup_thumb_x = rndi(800); pickup_thumb_y = rndi(600); pickup_thumb_w = rndi(40); pickup_thumb_h = rndi(200);
    pickup_item_bm[0] = rndi(100); pickup_item_bm[1] = rndi(100);
    pickup_item_pressed_bm[0] = rndi(100); pickup_item_pressed_bm[1] = rndi(100);
    pickup_drag_start_thumb_y = rndi(600);
    pickup_drag_start_mouse_y = rndi(800);
    pickup_button_timer.value = rndi(100000);
    pickup_thumb_bm_w = rndi(40);
    pickup_thumb_bm_h = 1 + rndi(40);           // pickup_draw_scrollbar divides by it (0 is a divide fault in both)
    pickup_flags = (unsigned)rndi(4);
    // update_buttons reads pickup_buttons[pressed + 1]: pressed 8 would read a record past the array (notes).
    pickup_pressed_button = rndi(f == PK_UPDATE_BUTTONS ? 9 : 11) - 1;
    pickup_list_pressed = rndb(50);
    // list_handle_click writes pickup_item_selected[hover]: keep it in the array there (notes).
    pickup_hover_item = f == PK_LIST_HANDLE_CLICK ? rndi(16) : rndi(18) - 1;
    pickup_scroll_pos = rndi(14) - 2;
    pickup_scrollbar_bm = rndi(100);
    pickup_scrollbar_visible = rndb(60);
    game_mouse_x = rndi(1100) - 50;
    game_mouse_y = rndi(800) - 50;
    if (rndb(40)) {   // over a button
        screen_button *b = &pickup_buttons[rndi(9)];
        game_mouse_x = b->x + rndi(b->w + 1);
        game_mouse_y = b->y + rndi(b->h + 1);
    } else if (rndb(40)) {   // over the list (the 640 / 800 / 1024 origins)
        static const int ox[3] = { 190, 238, 210 }, oy[3] = { 183, 229, 293 };
        game_mouse_x = ox[resolution_index] + rndi(420) - 10;
        game_mouse_y = oy[resolution_index] + rndi(300) - 10;
    }
    player_input[0] = rndb(20) ? 0x10 : (unsigned)rndi(16) & ~0x10u;
    game_flags = (int)(rnd() & 0x3);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    uint32_t m = (uint32_t)rnd();
    memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd();
    memcpy(&gr_string_mode, &m, 4);
    m = (uint32_t)rnd();
    memcpy(&gr_rect_mode, &m, 4);
    static char s701[48];
    static const char *const f701[] = { "%d items picked up", "%d", "x", "" };
    strcpy(s701, f701[rndi(4)]);
    localize_strings[701] = s701;
    party_inventory_count = rndi(521);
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

#define WR(p) static_cast<ui_window_win_cpp *>(p)
// One side of a call: returns the function's result (0 for void; pointers as arena offsets).
static long long run(int f, bool rust, ui_window *w, int a, int b, int c, int d)
{
#define V(id, name, ...) case id: if (rust) rs_ui_window_##name(__VA_ARGS__); else cpp_##name(__VA_ARGS__); return 0;
#define R(id, name, ...) case id: return rust ? (long long)rs_ui_window_##name(__VA_ARGS__) : (long long)cpp_##name(__VA_ARGS__);
#define WV(id, name, ...) case id: if (rust) rs_ui_window_##name(w, ##__VA_ARGS__); else WR(w)->cpp_##name(__VA_ARGS__); return 0;
#define WRT(id, name, ...) case id: return rust ? (long long)rs_ui_window_##name(w, ##__VA_ARGS__) : (long long)WR(w)->cpp_##name(__VA_ARGS__);
    switch (f) {
    WV(UW_CLEAR_BITMAPS, clear_bitmaps)
    WRT(UW_HANDLE_ARROW_KEY, handle_arrow_key, a)
    WV(UW_NAV_UP, nav_up, a, b)
    WV(UW_NAV_DOWN, nav_down, a, b)
    WV(UW_NAV_LEFT, nav_left, a, b)
    WV(UW_NAV_RIGHT, nav_right, a, b)
    WRT(UW_SEND_EVENT, send_event, a, b)
    WV(UW_INIT, init, a, b, c, d, a ^ b, (c * 7) & 0x7f)
    WV(UW_DTOR, dtor)
    WRT(UW_GET_FLAGS, get_flags)
    WRT(UW_CONTAINS_POINT, contains_point, a, b)
    case UW_GADGET_AT:
        return (long long)pidx(rust ? (void *)rs_ui_window_gadget_at(w, a, b) : (void *)WR(w)->cpp_gadget_at(a, b));
    WV(UW_DRAW, draw)
    WRT(UW_PROCESS, process, a)
    WRT(UW_GET_MASK_PIXEL, get_mask_pixel, a, b)
    WRT(UW_IS_HIDDEN, is_hidden)
    WRT(UW_IS_DISABLED, is_disabled)
    V(PK_LOAD_BITMAPS, pickup_load_bitmaps)
    V(PK_INIT, pickup_init, cont)
    R(PK_THUMB_HEIGHT, pickup_thumb_height)
    V(PK_UPDATE_SCROLLBAR, pickup_update_scrollbar)
    V(PK_LEAVE, pickup_leave)
    R(PK_FRAME, pickup_frame, a)
    R(PK_HANDLE_CLICK, pickup_handle_click, a)
    V(PK_PAGE_UP, pickup_page_up)
    V(PK_PAGE_DOWN, pickup_page_down)
    V(PK_TAKE_SELECTED, pickup_take_selected)
    V(PK_CLOSE, pickup_close)
    V(PK_BUTTON_ACTION, pickup_button_action, a)
    V(PK_SCROLL_UP, pickup_scroll_up)
    V(PK_SCROLL_DOWN, pickup_scroll_down)
    V(PK_UPDATE_BUTTONS, pickup_update_buttons)
    V(PK_LIST_HANDLE_CLICK, pickup_list_handle_click)
    V(PK_DRAG_SCROLLBAR, pickup_drag_scrollbar)
    V(PK_DRAW, pickup_draw)
    V(PK_DRAW_SCROLLBAR, pickup_draw_scrollbar)
    V(PK_DRAW_ITEM_LIST, pickup_draw_item_list)
    R(PK_MOUSE_IN_PANEL, pickup_mouse_in_panel, a, b)
    }
#undef V
#undef R
#undef WV
#undef WRT
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    static char strings[1000][24];
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    localize_strings[700] = (char *)"1 item picked up %d";   // a format in the original; the 64-bit build uses "%s"
    build_objects();
    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wc = (unsigned char *)malloc(ws), *wr = (unsigned char *)malloc(ws);
    static log_t log_c, log_r;
    long calls[RS_UI_WINDOW_COUNT] = { 0 }, diffs[RS_UI_WINDOW_COUNT] = { 0 };
    long total = 0;
    bool trace = getenv("DT_TRACE") != NULL;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long cs = 0; cs < cases; cs++) {
        int f = (int)(cs % RS_UI_WINDOW_COUNT);
        if (trace) fprintf(stderr, "case %ld %s\n", cs, fn_names[f]);
        random_world(f);
        ui_window *w = win[f == UW_INIT ? 3 : rndi(3)];
        int a, b = rndi(1200) - 100, c = rndi(1000), d = rndi(1000);
        if (f == UW_HANDLE_ARROW_KEY || f == UW_PROCESS || f == PK_FRAME || f == PK_HANDLE_CLICK)
            a = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
        else if (f == PK_BUTTON_ACTION)
            a = rndi(11) - 1;
        else if (f == UW_SEND_EVENT) {
            a = rndi(30);
            b = rndb(40) ? UI_USE_ID : rndi(200) - 50;
        } else if (f == UW_CONTAINS_POINT || f == UW_GET_MASK_PIXEL || f == UW_GADGET_AT) {
            a = w->x + rndi(w->w > 0 ? w->w + 3 : 3) - 1;
            b = w->y + rndi(w->h > 0 ? w->h + 3 : 3) - 1;
        } else if (f == PK_MOUSE_IN_PANEL) {
            a = pickup_buttons[0].x + rndi(pickup_buttons[0].w + 3) - 1;
            b = pickup_buttons[0].y + rndi(pickup_buttons[0].h + 3) - 1;
        } else
            a = rndi(1200) - 100;
        world_get(w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, w, a, b, c, d);
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, w, a, b, c, d);
        world_get(wr);

        calls[f]++;
        bool same_world = !memcmp(wc, wr, ws);
        bool same = vc == vr && log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n) && same_world;
        if (!same) {
            if (diffs[f] < 3) {
                printf("  differs: %s case %ld (a %d b %d): result %lld / %lld, log %d / %d, world %s", fn_names[f], cs, a, b,
                       vc, vr, log_c.n, log_r.n, same_world ? "same" : "differs");
                if (!same_world)
                    for (size_t k = 0; k < ws; k++)
                        if (wc[k] != wr[k]) {
                            printf(" (first at byte %zu: %02x / %02x)", k, wc[k], wr[k]);
                            break;
                        }
                for (int k = 0; k < log_c.n && k < log_r.n; k++)
                    if (log_c.v[k] != log_r.v[k]) {
                        printf(" (log %d: %llx / %llx)", k, (unsigned long long)log_c.v[k], (unsigned long long)log_r.v[k]);
                        break;
                    }
                printf("\n");
            }
            diffs[f]++;
            total++;
        }
    }
    printf("ui_window difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < RS_UI_WINDOW_COUNT; f++)
        printf("  %-30s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("ui_window difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
