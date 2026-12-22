// The differential test of the Rust port's listbox module (round 13, 2026-12-21; src/rust/notes/listbox.md): the 56 forwarded
// functions of vsdk/unnamed_listbox_0x52ca60.cpp on random list box worlds, the C++ reference body (<class>_lb_cpp::cpp_<name>, the
// unit compiled with RUST_LISTBOX) against the Rust export (rs_listbox_<name>). The design is ui_widgets' difftest: every function
// the unit and the glue's shims call outside the module is a stand-in that logs its call (an id, the object, the arguments, the
// strings' contents) and answers from a hash of the case seed and the call's place in the log (the layout calls answer from the
// content, so a list laid out again comes out the same). The test's own public names of the module's members call the C++ bodies.
// Allocation goes to an arena reset for each side. After each side the log, the result and the world (the list box, its entries,
// the scroll bars and buttons, the UI globals, the line tables, the arena) are kept; the world is written back before the other side.
// Built and run by tools/rust-listbox-difftest.mjs. Not original code; no game files.
//
//   listbox-difftest.exe CASES SEED
#include "engine/rust/listbox_rust.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <new>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/key.h"
#include "vsdk/os/plainstring.h"

// ---- The call log and the answers ---------------------------------------------------------------------------------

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

#define LOG_MAX 8192
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t log_a, log_b, *cur_log;
static void lg(uint64_t x)
{
    if (cur_log && cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5eed;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t shn(const char *s, int n)   // the first n characters (n < 0: all)
{
    uint64_t h = 1469598103934665603ull;
    for (int i = 0; s[i] && (n < 0 || i < n); i++)
        h = (h ^ (unsigned char)s[i]) * 1099511628211ull;
    return h;
}
static void lgc(int id) { lg(0xca11000000000000ull | (uint64_t)id); call_no++; }
#define L1(id, a) (lgc(id), lg((uint64_t)(a)))
#define L2(id, a, b) (L1(id, a), lg((uint64_t)(b)))
#define L3(id, a, b, c) (L2(id, a, b), lg((uint64_t)(c)))
#define L4(id, a, b, c, d) (L3(id, a, b, c), lg((uint64_t)(d)))

// ---- The arena (operator new / delete) ---------------------------------------------------------------------------

alignas(16) static unsigned char arena[1 << 16];
static size_t arena_top;
void *operator new(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    if (arena_top + n > sizeof arena) {
        printf("arena full\n");
        exit(3);
    }
    void *p = arena + arena_top;
    arena_top += n;
    if (cur_log)
        L1(900, n);
    return p;
}
void *operator new[](size_t n) { return operator new(n); }
void operator delete(void *p) noexcept
{
    if (cur_log)
        L1(901, (uintptr_t)p);
}
void operator delete[](void *p) noexcept { operator delete(p); }

// ---- The test's public names of the module's members: the C++ bodies -----------------------------------------------

#define LB(p) static_cast<ui_listbox_lb_cpp *>(p)
#define LE(p) static_cast<ui_listbox_entry_lb_cpp *>(p)
#define TE(p) static_cast<ui_listbox_text_entry_lb_cpp *>(p)

int ui_listbox_entry::wrap_text(int w, int y, int (*cb)(int, int)) { return LE(this)->cpp_wrap_text(w, y, cb); }
int ui_listbox_entry::line_top(int l) { return LE(this)->cpp_line_top(l); }
int ui_listbox_entry::line_bottom(int l) { return LE(this)->cpp_line_bottom(l); }
int ui_listbox_entry::line_at_y_with_spacing(int y) { return LE(this)->cpp_line_at_y_with_spacing(y); }
int ui_listbox_entry::line_at_y(int y) { return LE(this)->cpp_line_at_y(y); }
int ui_listbox_entry::line_at_y_or_none(int y) { return LE(this)->cpp_line_at_y_or_none(y); }
ui_listbox_entry::ui_listbox_entry() { LE(this)->cpp_ctor(); }
ui_listbox_entry::~ui_listbox_entry() { LE(this)->cpp_dtor(); }
void ui_listbox_entry::set_font(int f) { LE(this)->cpp_set_font(f); }
void ui_listbox_entry::set_text(const char *s) { LE(this)->cpp_set_text(s); }
ui_listbox_text_entry::ui_listbox_text_entry() { TE(this)->cpp_ctor(); }
void ui_listbox_text_entry::set_text(const char *s) { TE(this)->cpp_set_text(s); }
int ui_listbox::layout_entry(ui_listbox_entry *e, int y) { return LB(this)->cpp_layout_entry(e, y); }
int ui_listbox::get_view_width() { return LB(this)->cpp_get_view_width(); }
int ui_listbox::get_view_height() { return LB(this)->cpp_get_view_height(); }
int ui_listbox::get_content_width() { return LB(this)->cpp_get_content_width(); }
int ui_listbox::get_content_height() { return LB(this)->cpp_get_content_height(); }
bool ui_listbox::is_entry_visible(ui_listbox_entry *e) { return LB(this)->cpp_is_entry_visible(e); }
bool ui_listbox::is_entry_fully_visible(ui_listbox_entry *e) { return LB(this)->cpp_is_entry_fully_visible(e); }
void ui_listbox::update_vscrollbar() { LB(this)->cpp_update_vscrollbar(); }
void ui_listbox::update_hscrollbar() { LB(this)->cpp_update_hscrollbar(); }
void ui_listbox::recalc_content_size() { LB(this)->cpp_recalc_content_size(); }
ui_listbox_entry *ui_listbox::entry_at(int x, int y, bool c) { return LB(this)->cpp_entry_at(x, y, c); }
ui_listbox_entry *ui_listbox::entry_above(int y) { return LB(this)->cpp_entry_above(y); }
ui_listbox_entry *ui_listbox::entry_at_y(int y) { return LB(this)->cpp_entry_at_y(y); }
void ui_listbox::relayout_dirty() { LB(this)->cpp_relayout_dirty(); }
void ui_listbox::sync_scrollbars() { LB(this)->cpp_sync_scrollbars(); }
void ui_listbox::scroll_right() { LB(this)->cpp_scroll_right(); }
void ui_listbox::scroll_left() { LB(this)->cpp_scroll_left(); }
void ui_listbox::set_hscroll(int p) { LB(this)->cpp_set_hscroll(p); }
void ui_listbox::scroll_line_down() { LB(this)->cpp_scroll_line_down(); }
void ui_listbox::scroll_line_up() { LB(this)->cpp_scroll_line_up(); }
void ui_listbox::set_vscroll(int p, bool f) { LB(this)->cpp_set_vscroll(p, f); }
int ui_listbox::process(int k) { return LB(this)->cpp_process(k); }
void ui_listbox::select_prev() { LB(this)->cpp_select_prev(); }
void ui_listbox::select_next() { LB(this)->cpp_select_next(); }
void ui_listbox::select_page_up() { LB(this)->cpp_select_page_up(); }
void ui_listbox::select_page_down() { LB(this)->cpp_select_page_down(); }
void ui_listbox::select_entry(ui_listbox_entry *e, bool s) { LB(this)->cpp_select_entry(e, s); }
void ui_listbox::dtor() { LB(this)->cpp_dtor(); }
ui_listbox::ui_listbox() { LB(this)->cpp_ctor(); }
void ui_listbox::create(ui_element *w, int x, int y, int ww, int h, int cw, int ch, int id, int fl, bool o)
{
    LB(this)->cpp_create(w, x, y, ww, h, cw, ch, id, fl, o);
}
ui_listbox_entry *ui_listbox::get_selected() { return LB(this)->cpp_get_selected(); }
bool ui_listbox::select_by_data(int d, bool s) { return LB(this)->cpp_select_by_data(d, s); }
bool ui_listbox::select_by_text(const char *t, bool s) { return LB(this)->cpp_select_by_text(t, s); }
ui_listbox_entry *ui_listbox::find_by_text(const char *t) { return LB(this)->cpp_find_by_text(t); }
void ui_listbox::clear_selection() { LB(this)->cpp_clear_selection(); }
ui_listbox_entry *ui_listbox::add_entry(const char *t, int f, int i, int wi, int ls) { return LB(this)->cpp_add_entry(t, f, i, wi, ls); }
void ui_listbox::remove_entry(ui_listbox_entry *e) { LB(this)->cpp_remove_entry(e); }
void ui_listbox::clear() { LB(this)->cpp_clear(); }
void ui_listbox::scroll_page_up() { LB(this)->cpp_scroll_page_up(); }
void ui_listbox::scroll_page_down() { LB(this)->cpp_scroll_page_down(); }
int ui_listbox::snap_scroll_bottom(int y) { return LB(this)->cpp_snap_scroll_bottom(y); }
int ui_listbox::snap_scroll_top(int y) { return LB(this)->cpp_snap_scroll_top(y); }
void ui_listbox::draw() { LB(this)->cpp_draw(); }
void ui_listbox::set_sorted(bool s) { LB(this)->cpp_set_sorted(s); }

// ---- Stand-ins: the element and gadget base, the slider, the button -------------------------------------------------

ui_element::ui_element() {}
ui_element::~ui_element() {}
void ui_element::dtor() { L1(1, (uintptr_t)this); }
void ui_element::set_disabled(bool d) { L2(2, (uintptr_t)this, d); }
void ui_element::set_enabled(bool e) { L2(3, (uintptr_t)this, e); }
bool ui_element::is_disabled() { L1(4, (uintptr_t)this); return ans_bool(4, 20); }
void ui_element::set_hidden(bool h) { L2(5, (uintptr_t)this, h); hidden = h; }
void ui_element::set_visible(bool s) { L2(6, (uintptr_t)this, s); hidden = !s; }
ui_gadget::ui_gadget() {}
ui_gadget::~ui_gadget() {}
void ui_gadget::dtor() { L1(10, (uintptr_t)this); }
bool ui_gadget::send_event(int e, int v) { L3(11, (uintptr_t)this, e, v); return ans_bool(11, 50); }
void ui_gadget::set_disabled(bool d) { L2(12, (uintptr_t)this, d); }
void ui_gadget::set_enabled(bool e) { L2(13, (uintptr_t)this, e); }
bool ui_gadget::is_disabled() { L1(14, (uintptr_t)this); return ans_bool(14, 10); }
int ui_gadget::process(int key) { L2(15, (uintptr_t)this, key); return ans_bool(15, 80) ? key : ans_int(15, 300); }
int ui_gadget::get_mask_pixel(int x, int y) { L3(16, (uintptr_t)this, x, y); return 0; }
void ui_gadget::draw() { L1(17, (uintptr_t)this); }
bool ui_gadget::is_selectable() { L1(18, (uintptr_t)this); return true; }
void ui_gadget::init(ui_element *w, int t, int x, int y, int ww, int h, int id, bool o)
{
    L4(19, (uintptr_t)this, (uintptr_t)w, t, x);
    lg((uint64_t)y); lg((uint64_t)ww); lg((uint64_t)h); lg((uint64_t)id); lg(o);
    this->x = x; this->y = y; this->w = ww; this->h = h; this->window = w; this->owned = o; this->gadget_type = t;
}
// The gadget's own position mostly (the clicks then land in the list), else from the answer.
int ui_gadget::get_screen_x(int off) { L2(20, (uintptr_t)this, off); return (ans_bool(20, 80) ? x : ans_int(20, 400) - 50) + off; }
int ui_gadget::get_screen_y(int off) { L2(21, (uintptr_t)this, off); return (ans_bool(21, 80) ? y : ans_int(21, 300) - 50) + off; }
bool ui_gadget::is_mouse_over() { L1(22, (uintptr_t)this); return ans_bool(22, 60); }
bool ui_gadget::has_hotkey(int k) { L2(23, (uintptr_t)this, k); return ans_bool(23, 30); }
void ui_gadget::set_focus() { L1(24, (uintptr_t)this); }
bool ui_gadget::is_hidden() { L1(25, (uintptr_t)this); return ans_bool(25, 15); }
void ui_gadget::draw_sunken(Color *c, int w) { L3(26, (uintptr_t)this, (uintptr_t)c, w); }

ui_slider_base::ui_slider_base() {}
int ui_slider_base::process(int k) { L2(30, (uintptr_t)this, k); return k; }
void ui_slider_base::draw() { L1(31, (uintptr_t)this); }
void ui_slider_base::set_pos(int p) { L2(32, (uintptr_t)this, p); pos = p; }
int ui_slider_base::get_pos() { L1(33, (uintptr_t)this); return ans_bool(33, 60) ? pos : ans_int(33, 300) - 20; }
void ui_slider::set_range(int c) { L2(34, (uintptr_t)this, c); count = c; }
void ui_slider::create_scrollbar(ui_gadget *lb, bool hz, int ms, int id, int fl, bool o)
{
    L4(35, (uintptr_t)this, (uintptr_t)lb, hz, ms); lg((uint64_t)id); lg((uint64_t)fl); lg(o);
    if (hz) ((ui_listbox *)lb)->hscrollbar = this; else ((ui_listbox *)lb)->vscrollbar = this;
}
bool ui_button::was_clicked() { L1(36, (uintptr_t)this); return ans_bool(36, 25); }

// ---- Stand-ins: sound, timer, keys, strings, 2D -----------------------------------------------------------------------

void ui_play_sound(int i) { L1(40, i); }
RealtimeTimer::RealtimeTimer() {}
void RealtimeTimer::SetTimeout(int ms) { L2(41, (uintptr_t)this, ms); }
int RealtimeTimer::GetElapsedTime() { L1(42, (uintptr_t)this); return ans_int(42, 3000); }
int key_to_ascii(int key) { L1(43, key); return ans_bool(43, 15) ? 0xff : "abcdeABC xyz019"[ans_int(44, 15)]; }
void trim_whitespace(char *d, const char *s, int max)
{
    L2(45, sh(s), max);
    while (*s == ' ')
        s++;
    int n = (int)strlen(s);
    while (n > 0 && s[n - 1] == ' ')
        n--;
    if (n > max - 1)
        n = max - 1;
    memcpy(d, s, n);
    d[n] = 0;
}
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3), gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
// Content-based: a character is (c % 5) + 4 pixels wide.
static int text_w(const char *s, int len)
{
    int w = 0;
    for (int i = 0; s[i] && (len < 0 || i < len); i++)
        w += ((unsigned char)s[i] % 5) + 4;
    return w;
}
int gr_get_font_height(int font) { L1(50, font); return 10 + (font & 3); }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    L3(51, shn(s, len), len, font);
    *w = text_w(s, len);
    *h = 10 + (font & 3);
}
char *gr_font_fit_string(int *split, char *s, int max_w, int font)
{
    L3(52, sh(s), max_w, font);
    int len = (int)strlen(s);
    if (len <= 1 || text_w(s, -1) <= max_w) {
        *split = len;
        return NULL;
    }
    int i = 0;
    while (i < len - 1 && text_w(s, i + 1) <= max_w)
        i++;
    if (i < 1)
        i = 1;
    *split = (s[i] == ' ' && i % 2) ? -1 : i;   // sometimes -1 (a '\n' in the original), so wrap_text measures with strlen
    return s + i;
}
namespace gr {
void reset_clip() { lgc(53); }
void ui_set_clip(int x, int y, int w, int h) { L4(54, x, y, w, h); }
}
void gr_set_color(int r, int g, int b, int a) { L4(55, r, g, b, a); }
void gr_set_color_ptr(Color *c) { L1(56, (uintptr_t)c); lg(c ? *(uint32_t *)c : 0); }
void ui_gr_bitmap(int bm, int x, int y, gr::Mode m) { L4(57, bm, x, y, m.value); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode m) { L4(58, x, y, sh(s), font); lg(m.value); }
static int test_width_cb(int y, int line_h) { L2(59, y, line_h); return (case_seed & 1) ? 0 : 40 + (int)(case_seed % 60); }

// The glue's allocation shims, here (the glue is compiled with LISTBOX_DIFFTEST), so the objects get this file's vtables.
extern "C" {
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
}

// The UI globals.
ui_colors8 ui_listbox_colors;
ui_colors2_x3 ui_listbox_entry_colors;
bool ui_left_pressed, ui_left_double_clicked;
int ui_mouse_x, ui_mouse_y, ui_mouse_wheel;
ui_gadget *ui_current_gadget;

// ---- The world --------------------------------------------------------------------------------------------------------

enum { NPOOL = 14 };
template <class T> struct store {
    alignas(16) unsigned char b[sizeof(T)];
    T *p() { return (T *)b; }
};
struct world_objs {
    store<ui_listbox> lb;
    store<ui_listbox_text_entry> ent[NPOOL];
    store<ui_slider> sld[2];
    alignas(16) unsigned char btn[4][sizeof(ui_button)];
    char texts[NPOOL][32];
};
static world_objs W;

static uint64_t rs_state = 1;
static uint64_t rnd() { rs_state = rs_state * 6364136223846793005ull + 1442695040888963407ull; return mix(rs_state); }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static bool rndb(int pct) { return rndi(100) < pct; }
static void rnd_text(char *d, int minlen, int maxlen)
{
    static const char alpha[] = "abcdeABCDE xyz019";
    int n = minlen + rndi(maxlen - minlen + 1);
    for (int i = 0; i < n; i++)
        d[i] = alpha[rndi((int)sizeof alpha - 1)];
    d[n] = 0;
}

static void random_world()
{
    ui_listbox *l = W.lb.p();
    l->x = rndi(200); l->y = rndi(200);
    l->margin = rndi(4); l->v_margin = rndi(4);
    l->w = 2 * l->margin + 10 + rndi(200);
    l->h = 2 * l->v_margin + 8 + rndi(150);
    l->hidden = rndb(10); l->disabled = rndb(10);
    l->id = rndi(20);
    l->owned = rndb(50);
    int fl = 0;
    static const int bits[] = { 0x001, 0x008, 0x010, 0x020, 0x040, 0x080, 0x100, 0x200, 0x400 };
    for (int b : bits)
        if (rndb(25))
            fl |= b;
    l->flags = fl;
    l->typeahead_len = rndb(60) ? 0 : rndi(5);
    for (int i = 0; i < 0x20; i++)
        l->typeahead[i] = "abcdexyz019 "[rndi(12)];
    if (rndb(5))
        l->typeahead_len = 0x20;
    l->max_content_w = rndb(70) ? 0 : 1 + rndi(150);
    l->max_content_h = rndb(70) ? 0 : 10 + rndi(200);
    l->user_selected = rndb(50);
    l->bm_background = rndb(70) ? -1 : rndi(5);
    l->entry_spacing = rndi(4);
    l->hscroll_step = 1 + rndi(15);
    l->colors = &ui_listbox_colors.g0.c0;
    // The colour sets (the shadow is drawn only when its alpha is not 0).
    for (int i = 0; i < 8; i++)
        (&ui_listbox_colors.g0.c0)[i].a = (unsigned char)(rndb(50) ? 0 : 1 + rndi(255));
    for (int i = 0; i < 6; i++)
        (&ui_listbox_entry_colors.g0.c0)[i].a = (unsigned char)(rndb(40) ? 0 : 1 + rndi(255));
    l->wrap_width_cb = rndb(20) ? test_width_cb : NULL;
    // The ring head's fields the constructor does not write (both sides read the same values).
    ui_listbox_entry *h = &l->entries;
    h->y = rndi(100); h->height = rndi(30); h->width = rndi(30); h->num_lines = rndi(3); h->font = -1; h->line_spacing = 0;
    h->dirty = 0; h->text = W.texts[0]; h->colors = &ui_listbox_entry_colors.g0.c0;
    h->next = h->prev = h;
    // The entries, laid out by the C++ (no log), so a layout again gives the same sizes.
    int n = rndb(8) ? 0 : 1 + rndi(rndb(30) ? NPOOL - 1 : 6);
    for (int i = 0; i < n; i++) {
        ui_listbox_entry *e = W.ent[i].p();
        ((ui_listbox_text_entry *)e)->buffer[0] = 0;
        rnd_text(W.texts[i], 1, rndb(70) ? 8 : 18);
        e->text = W.texts[i];
        e->font = rndi(4);
        e->indent = rndi(5);
        e->wrap_indent = rndi(8);
        e->line_spacing = rndi(4);
        e->data = rndi(8);
        e->colors = &ui_listbox_entry_colors.g0.c0;
        e->dirty = rndb(20);
        e->prev = h->prev; e->next = h; h->prev->next = e; h->prev = e;
        LB(l)->cpp_layout_entry(e, rndi(50));
    }
    {
        ui_listbox_entry *o = W.ent[NPOOL - 1].p();   // the entry outside the ring
        rnd_text(W.texts[NPOOL - 1], 1, 8);
        o->text = W.texts[NPOOL - 1]; o->font = rndi(4); o->line_spacing = rndi(4); o->indent = rndi(5); o->wrap_indent = rndi(8);
        o->colors = &ui_listbox_entry_colors.g0.c0; o->next = o->prev = NULL;
        o->y = rndi(200); o->height = 1 + rndi(40); o->num_lines = 1 + rndi(3); o->width = rndi(80);
    }
    l->vscrollbar = l->hscrollbar = NULL;
    LB(l)->cpp_recalc_content_size();
    if (rndb(5) && n)   // sometimes stale sizes
        l->content_height += rndi(3) - 1;
    int vh = l->h - 2 * l->v_margin;
    int ch = l->content_height;
    l->vscroll = n ? rndi(ch + vh) - vh : rndi(20) - 10;
    if (l->vscroll > ch - 1 && n)
        l->vscroll = ch - 1;
    l->hscroll = rndi(60) - 10;
    // The selection: none, an entry, rarely the ring head.
    int s = rndi(n + 2);
    l->selected = s == 0 || n == 0 ? NULL : s <= n ? W.ent[s - 1].p() : (rndb(20) ? h : NULL);
    // The scroll bars and their buttons.
    for (int k = 0; k < 2; k++) {
        ui_slider *sl = W.sld[k].p();
        sl->pos = rndi(200) - 20;
        sl->count = rndi(200);
        sl->hidden = rndb(50);
        sl->owned = rndb(50);
        sl->inc_button = rndb(70) ? (ui_button *)W.btn[2 * k] : NULL;
        sl->dec_button = rndb(70) ? (ui_button *)W.btn[2 * k + 1] : NULL;
    }
    if (rndb(60)) l->vscrollbar = W.sld[0].p();
    if (rndb(40)) l->hscrollbar = W.sld[1].p();
    // The UI globals.
    ui_left_pressed = rndb(50);
    ui_left_double_clicked = rndb(40);
    ui_mouse_x = l->x + rndi(l->w + 20) - 10;
    ui_mouse_y = l->y + rndi(l->h + 20) - 10;
    ui_mouse_wheel = rndi(3) - 1;
    ui_current_gadget = rndb(70) ? (ui_gadget *)l : NULL;
    for (int i = 0; i < 20; i++) {
        ui_listbox_line_starts[i] = W.texts[i % NPOOL];
        ui_listbox_line_lengths[i] = rndi(5);
    }
    arena_top = 0;
}

struct world_t {
    world_objs w;
    bool lp, ld;
    int mx, my, mw;
    ui_gadget *cur;
    char *ls[20];
    int ll[20];
    size_t top;
    unsigned char arena[sizeof arena];
};
static void world_io(world_t *s, bool save)
{
#define IO(a, b) (save ? memcpy(&(a), &(b), sizeof(b)) : memcpy(&(b), &(a), sizeof(b)))
    IO(s->w, W);
    IO(s->lp, ui_left_pressed); IO(s->ld, ui_left_double_clicked);
    IO(s->mx, ui_mouse_x); IO(s->my, ui_mouse_y); IO(s->mw, ui_mouse_wheel); IO(s->cur, ui_current_gadget);
    IO(s->ls, ui_listbox_line_starts); IO(s->ll, ui_listbox_line_lengths);
    IO(s->top, arena_top);
    IO(s->arena, arena);
#undef IO
}

// ---- The functions under test ------------------------------------------------------------------------------------------

static const char *const fn_names[RS_LISTBOX_FN_COUNT] = {
    "e_wrap_text", "e_line_top", "e_line_bottom", "e_line_at_y_with_spacing", "e_line_at_y", "layout_entry", "get_view_width",
    "is_entry_visible", "get_view_height", "is_entry_fully_visible", "update_vscrollbar", "get_content_height",
    "update_hscrollbar", "get_content_width", "recalc_content_size", "entry_at", "entry_above", "entry_at_y", "relayout_dirty",
    "sync_scrollbars", "scroll_right", "scroll_left", "set_hscroll", "scroll_line_down", "scroll_line_up", "set_vscroll",
    "process", "select_prev", "select_next", "select_page_up", "select_page_down", "select_entry", "dtor", "te_ctor", "e_ctor",
    "te_set_text", "e_line_at_y_or_none", "e_set_font", "e_set_text", "ctor", "create", "get_selected", "select_by_data",
    "select_by_text", "find_by_text", "clear_selection", "add_entry", "remove_entry", "clear", "scroll_page_up",
    "scroll_page_down", "snap_scroll_bottom", "snap_scroll_top", "draw", "set_sorted", "e_dtor",
};

static int A[8];
static char S1[300];
static const int keys[] = { 0, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_PAGEUP, KEY_PAGEDOWN, KEY_BACKSPACE, KEY_ENTER,
                            0x1e, 0x101e, 0x30, 0x39, 0x2c, 0x10 };
static ui_listbox_entry *pick_entry()
{
    ui_listbox *l = W.lb.p();
    int n = 0;
    for (ui_listbox_entry *e = l->entries.next; e != &l->entries; e = e->next)
        n++;
    if (!n)
        return W.ent[NPOOL - 1].p();   // an entry outside the ring
    int k = A[7] % n;
    ui_listbox_entry *e = l->entries.next;
    while (k--)
        e = e->next;
    return e;
}

// One call of function f on the side `rs`. Returns the result (0 for void functions).
static long long run(int f, bool rs, ui_listbox_entry *e)
{
    ui_listbox *l = W.lb.p();
    ui_listbox_text_entry *te = (ui_listbox_text_entry *)e;
#define R(rsx, cppx) return rs ? (long long)(rsx) : (long long)(cppx)
#define V(rsx, cppx) do { if (rs) rsx; else cppx; return 0; } while (0)
    switch (f) {
    case 0: R(rs_listbox_e_wrap_text(e, A[0], A[1], (A[2] & 1) ? test_width_cb : NULL), LE(e)->cpp_wrap_text(A[0], A[1], (A[2] & 1) ? test_width_cb : NULL));
    case 1: R(rs_listbox_e_line_top(e, A[3]), LE(e)->cpp_line_top(A[3]));
    case 2: R(rs_listbox_e_line_bottom(e, A[3]), LE(e)->cpp_line_bottom(A[3]));
    case 3: R(rs_listbox_e_line_at_y_with_spacing(e, A[1]), LE(e)->cpp_line_at_y_with_spacing(A[1]));
    case 4: R(rs_listbox_e_line_at_y(e, A[1]), LE(e)->cpp_line_at_y(A[1]));
    case 5: R(rs_listbox_layout_entry(l, e, A[1]), LB(l)->cpp_layout_entry(e, A[1]));
    case 6: R(rs_listbox_get_view_width(l), LB(l)->cpp_get_view_width());
    case 7: R(rs_listbox_is_entry_visible(l, e), LB(l)->cpp_is_entry_visible(e));
    case 8: R(rs_listbox_get_view_height(l), LB(l)->cpp_get_view_height());
    case 9: R(rs_listbox_is_entry_fully_visible(l, e), LB(l)->cpp_is_entry_fully_visible(e));
    case 10: V(rs_listbox_update_vscrollbar(l), LB(l)->cpp_update_vscrollbar());
    case 11: R(rs_listbox_get_content_height(l), LB(l)->cpp_get_content_height());
    case 12: V(rs_listbox_update_hscrollbar(l), LB(l)->cpp_update_hscrollbar());
    case 13: R(rs_listbox_get_content_width(l), LB(l)->cpp_get_content_width());
    case 14: V(rs_listbox_recalc_content_size(l), LB(l)->cpp_recalc_content_size());
    case 15: R((uintptr_t)rs_listbox_entry_at(l, A[4], A[1], A[2] & 1), (uintptr_t)LB(l)->cpp_entry_at(A[4], A[1], A[2] & 1));
    case 16: R((uintptr_t)rs_listbox_entry_above(l, A[1]), (uintptr_t)LB(l)->cpp_entry_above(A[1]));
    case 17: R((uintptr_t)rs_listbox_entry_at_y(l, A[1]), (uintptr_t)LB(l)->cpp_entry_at_y(A[1]));
    case 18: V(rs_listbox_relayout_dirty(l), LB(l)->cpp_relayout_dirty());
    case 19: V(rs_listbox_sync_scrollbars(l), LB(l)->cpp_sync_scrollbars());
    case 20: V(rs_listbox_scroll_right(l), LB(l)->cpp_scroll_right());
    case 21: V(rs_listbox_scroll_left(l), LB(l)->cpp_scroll_left());
    case 22: V(rs_listbox_set_hscroll(l, A[1]), LB(l)->cpp_set_hscroll(A[1]));
    case 23: V(rs_listbox_scroll_line_down(l), LB(l)->cpp_scroll_line_down());
    case 24: V(rs_listbox_scroll_line_up(l), LB(l)->cpp_scroll_line_up());
    case 25: V(rs_listbox_set_vscroll(l, A[1], A[2] & 1), LB(l)->cpp_set_vscroll(A[1], A[2] & 1));
    case 26: R(rs_listbox_process(l, A[5]), LB(l)->cpp_process(A[5]));
    case 27: V(rs_listbox_select_prev(l), LB(l)->cpp_select_prev());
    case 28: V(rs_listbox_select_next(l), LB(l)->cpp_select_next());
    case 29: V(rs_listbox_select_page_up(l), LB(l)->cpp_select_page_up());
    case 30: V(rs_listbox_select_page_down(l), LB(l)->cpp_select_page_down());
    case 31: V(rs_listbox_select_entry(l, e, A[2] & 1), LB(l)->cpp_select_entry(e, A[2] & 1));
    case 32: V(rs_listbox_dtor(l), LB(l)->cpp_dtor());
    case 33: V(rs_listbox_te_ctor(te), TE(te)->cpp_ctor());
    case 34: V(rs_listbox_e_ctor(e), LE(e)->cpp_ctor());
    case 35: V(rs_listbox_te_set_text(te, S1), TE(te)->cpp_set_text(S1));
    case 36: R(rs_listbox_e_line_at_y_or_none(e, A[1]), LE(e)->cpp_line_at_y_or_none(A[1]));
    case 37: V(rs_listbox_e_set_font(e, A[3]), LE(e)->cpp_set_font(A[3]));
    case 38: V(rs_listbox_e_set_text(e, S1), LE(e)->cpp_set_text(S1));
    case 39: V(rs_listbox_ctor(l), LB(l)->cpp_ctor());
    case 40: V(rs_listbox_create(l, (ui_element *)W.btn[0], A[0], A[1], 2 + (A[4] & 255), 2 + (A[6] & 255), A[3] & 63, A[6] & 127, A[2], A[7] & 0x7ff, A[2] & 1),
               LB(l)->cpp_create((ui_element *)W.btn[0], A[0], A[1], 2 + (A[4] & 255), 2 + (A[6] & 255), A[3] & 63, A[6] & 127, A[2], A[7] & 0x7ff, A[2] & 1));
    case 41: R((uintptr_t)rs_listbox_get_selected(l), (uintptr_t)LB(l)->cpp_get_selected());
    case 42: R(rs_listbox_select_by_data(l, A[3] & 7, A[2] & 1), LB(l)->cpp_select_by_data(A[3] & 7, A[2] & 1));
    case 43: R(rs_listbox_select_by_text(l, S1, A[2] & 1), LB(l)->cpp_select_by_text(S1, A[2] & 1));
    case 44: R((uintptr_t)rs_listbox_find_by_text(l, S1), (uintptr_t)LB(l)->cpp_find_by_text(S1));
    case 45: V(rs_listbox_clear_selection(l), LB(l)->cpp_clear_selection());
    case 46: R((uintptr_t)rs_listbox_add_entry(l, S1, A[3] & 3, A[4] & 7, A[6] & 7, A[7] & 3),
               (uintptr_t)LB(l)->cpp_add_entry(S1, A[3] & 3, A[4] & 7, A[6] & 7, A[7] & 3));
    case 47: if (e == W.ent[NPOOL - 1].p()) return 0; V(rs_listbox_remove_entry(l, e), LB(l)->cpp_remove_entry(e));
    case 48: V(rs_listbox_clear(l), LB(l)->cpp_clear());
    case 49: V(rs_listbox_scroll_page_up(l), LB(l)->cpp_scroll_page_up());
    case 50: V(rs_listbox_scroll_page_down(l), LB(l)->cpp_scroll_page_down());
    case 51: R(rs_listbox_snap_scroll_bottom(l, A[1]), LB(l)->cpp_snap_scroll_bottom(A[1]));
    case 52: R(rs_listbox_snap_scroll_top(l, A[1]), LB(l)->cpp_snap_scroll_top(A[1]));
    case 53: V(rs_listbox_draw(l), LB(l)->cpp_draw());
    case 54: V(rs_listbox_set_sorted(l, A[2] & 1), LB(l)->cpp_set_sorted(A[2] & 1));
    case 55: V(rs_listbox_e_dtor(e), LE(e)->cpp_dtor());
    }
    return 0;
#undef R
#undef V
}

// A page scroll dereferences entry_at's result: skip the worlds where the C++ itself would read through NULL (not a list the game
// builds: a stale content height or a view taller than the list in the bottom-aligned modes). Decided by running the C++ on a copy.
static bool deref_safe(int f)
{
    ui_listbox *l = W.lb.p();
    bool page = f == 49 || f == 50 || f == 29 || f == 30 || f == 26;
    if (!page)
        return true;
    // entry_at(.., true) is NULL only past the content or with no width; the generator keeps the content consistent, so only the
    // perturbed heights are risky.
    return l->content_height == 0 || l->entries.prev == &l->entries ||
           l->content_height == l->entries.prev->y + l->entries.prev->height;
}

static world_t w0, wa, wb;
int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    rs_state = seed;
    new (W.lb.b) ui_listbox;
    for (int i = 0; i < NPOOL; i++)
        new (W.ent[i].b) ui_listbox_text_entry;
    new (W.sld[0].b) ui_slider;
    new (W.sld[1].b) ui_slider;
    static long calls[RS_LISTBOX_FN_COUNT], diffs[RS_LISTBOX_FN_COUNT], skipped[RS_LISTBOX_FN_COUNT];
    long total = 0;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % RS_LISTBOX_FN_COUNT);
        random_world();
        for (int i = 0; i < 8; i++)
            A[i] = rndb(15) ? rndi(2000) - 1000 : rndi(120) - 20;
        A[5] = rndb(70) ? keys[rndi(15)] : rndi(300);
        A[7] = rndi(1 << 16);
        // Texts: an entry's text (find / select by text), trimmed spaces, a new one, a long one (te_set_text's limit).
        int tk = rndi(10);
        if (tk < 4 && W.lb.p()->entries.next != &W.lb.p()->entries)
            snprintf(S1, sizeof S1, tk == 0 ? "%s" : tk == 1 ? " %s " : tk == 2 ? "%s  " : "%sq", pick_entry()->text);
        else if (tk == 9)
            rnd_text(S1, 252, 258);
        else
            rnd_text(S1, 1, rndb(70) ? 8 : 18);
        if (f == 46 && strlen(S1) > 18)
            S1[18] = 0;   // more than 20 lines overrun the line tables (F6202), on both sides
        ui_listbox_entry *e = pick_entry();
        if (!deref_safe(f)) {
            skipped[f]++;
            continue;
        }
        world_io(&w0, true);
        case_seed = rnd();

        cur_log = &log_b; log_b.n = 0; call_no = 0;
        long long vc = run(f, false, e);
        cur_log = NULL;
        world_io(&wb, true);

        world_io(&w0, false);
        cur_log = &log_a; log_a.n = 0; call_no = 0;
        long long vr = run(f, true, e);
        cur_log = NULL;
        world_io(&wa, true);

        calls[f]++;
        bool wsame = !memcmp(&wa, &wb, sizeof wa);
        bool same = vc == vr && log_a.n == log_b.n && !memcmp(log_a.v, log_b.v, sizeof(uint64_t) * log_a.n) && wsame;
        if (!same) {
            if (diffs[f] < 3) {
                int k = 0;
                while (k < log_a.n && k < log_b.n && log_a.v[k] == log_b.v[k])
                    k++;
                size_t wo = 0;
                const unsigned char *pa = (const unsigned char *)&wa, *pb = (const unsigned char *)&wb;
                while (wo < sizeof wa && pa[wo] == pb[wo])
                    wo++;
                printf("  differs: %s case %ld: result %lld / %lld (rs / cpp), log %d / %d first at %d (%llx / %llx), "
                       "world %s (+0x%zx)\n", fn_names[f], c, vr, vc, log_a.n, log_b.n, k,
                       k < log_a.n ? (unsigned long long)log_a.v[k] : 0ull, k < log_b.n ? (unsigned long long)log_b.v[k] : 0ull,
                       wsame ? "same" : "differs", wo);
            }
            diffs[f]++;
            total++;
        }
    }
    printf("listbox difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < RS_LISTBOX_FN_COUNT; f++)
        printf("  %-26s %8ld calls %8ld differences %6ld skipped\n", fn_names[f], calls[f], diffs[f], skipped[f]);
    printf("listbox difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
