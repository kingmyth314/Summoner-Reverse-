// The differential test of the Rust port's ui_widgets module (round 7, 2026-12-16; src/rust/notes/ui_widgets.md): the
// 74 forwarded functions of the six widget units (and cb_line inside the checkbox draw) on random widget worlds, the
// C++ reference body (<class>_uw_cpp::cpp_<name>, the units compiled with RUST_UI_WIDGETS) against the Rust export
// (rs_ui_widgets_<name>). Every function the units and the glue's shims call outside the module is a stand-in here:
// it logs its call (an id, the object, the arguments, the strings' contents) and answers from a hash of the case seed
// and the call's place in the log, so two sides that make the same calls in the same order get the same answers. The
// test's own public names of the module's members call the C++ bodies (the C++ side is the reference all through; the
// Rust's calls of its own functions stay in Rust). Allocation goes to an arena reset for each side, so both sides get
// the same addresses. After each side the log, the result and the world (every widget object, the UI globals, the
// arena) are kept; the world is written back before the other side. Built and run by tools/rust-ui_widgets-difftest.mjs.
// Not original code; no game files.
//
//   ui_widgets-difftest.exe CASES SEED
#include "engine/rust/ui_widgets_rust.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <setjmp.h>
#include <new>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/snd/snd.h"
#include "vsdk/bmpman/bmpman.h"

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

#define LOG_MAX 4096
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
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5eed;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
// One logged call: its id first; call_no advances so the answers depend on the place.
static void lgc(int id) { lg(0xca11000000000000ull | (uint64_t)id); call_no++; }
#define L1(id, a) (lgc(id), lg((uint64_t)(a)))
#define L2(id, a, b) (L1(id, a), lg((uint64_t)(b)))
#define L3(id, a, b, c) (L2(id, a, b), lg((uint64_t)(c)))
#define L4(id, a, b, c, d) (L3(id, a, b, c), lg((uint64_t)(d)))

// ---- The arena (operator new / delete) ---------------------------------------------------------------------------

alignas(16) static unsigned char arena[1 << 18];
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

#define EL(p) static_cast<ui_element_uw_cpp *>(p)
#define GD(p) static_cast<ui_gadget_uw_cpp *>(p)
#define SB(p) static_cast<ui_slider_base_uw_cpp *>(p)
#define SL(p) static_cast<ui_slider_uw_cpp *>(p)
#define TT(p) static_cast<ui_tooltip_uw_cpp *>(p)
#define CB(p) static_cast<ui_checkbox_uw_cpp *>(p)
#define RB(p) static_cast<ui_radio_button_uw_cpp *>(p)
#define IB(p) static_cast<ui_inputbox_uw_cpp *>(p)
#define CT(p) static_cast<ui_container_uw_cpp *>(p)
#define WN(p) static_cast<ui_window_uw_cpp *>(p)

void ui_element::dtor() { EL(this)->cpp_dtor(); }
void ui_element::init(int k, int x, int y, int w, int h, int id) { EL(this)->cpp_init(k, x, y, w, h, id); }
int ui_element::get_kind() { return EL(this)->cpp_get_kind(); }
void ui_element::set_position(int x, int y) { EL(this)->cpp_set_position(x, y); }
void ui_element::get_position(int *x, int *y) { EL(this)->cpp_get_position(x, y); }
void ui_element::set_size(int w, int h) { EL(this)->cpp_set_size(w, h); }
void ui_element::get_size(int *w, int *h) { EL(this)->cpp_get_size(w, h); }
void ui_element::set_hidden(bool v) { EL(this)->cpp_set_hidden(v); }
void ui_element::set_visible(bool v) { EL(this)->cpp_set_visible(v); }
void ui_element::set_disabled(bool v) { EL(this)->cpp_set_disabled(v); }
void ui_element::set_enabled(bool v) { EL(this)->cpp_set_enabled(v); }
bool ui_element::is_hidden() { return EL(this)->cpp_is_hidden(); }
bool ui_element::is_shown() { return EL(this)->cpp_is_shown(); }
bool ui_element::is_disabled() { return EL(this)->cpp_is_disabled(); }
void atexit_nop_52f710() { cpp_atexit_nop_52f710(); }
void ui_play_sound(int i) { cpp_ui_play_sound(i); }
void ui_init() { cpp_ui_init(); }
void ui_draw(void (*cb)()) { cpp_ui_draw(cb); }
int ui_process(int k, bool c) { return cpp_ui_process(k, c); }
void ui_push_group() { cpp_ui_push_group(); }
void ui_pop_group() { cpp_ui_pop_group(); }
ubyte *ui_container::get_mask_buffer() { return CT(this)->cpp_get_mask_buffer(); }
ubyte *ui_window::get_mask_data() { return WN(this)->cpp_get_mask_data(); }
void ui_draw_bevel(int x, int y, int w, int h, Color *l, Color *d, int wd, int in) { cpp_ui_draw_bevel(x, y, w, h, l, d, wd, in); }
void ui_draw_raised(int x, int y, int w, int h, Color *c, int wd) { cpp_ui_draw_raised(x, y, w, h, c, wd); }
void ui_gadget::fill_inset(Color c, int in) { GD(this)->cpp_fill_inset(c, in); }
void ui_gadget::draw_bevel(Color *l, Color *d, int w, int in) { GD(this)->cpp_draw_bevel(l, d, w, in); }
void ui_gadget::draw_raised(Color *c, int w) { GD(this)->cpp_draw_raised(c, w); }
void ui_gadget::draw_sunken(Color *c, int w) { GD(this)->cpp_draw_sunken(c, w); }
void ui_slider_base::get_marker_rect(int *x, int *y, int *w, int *h) { SB(this)->cpp_get_marker_rect(x, y, w, h); }
int ui_slider_base::process(int k) { return SB(this)->cpp_process(k); }
void ui_slider_base::create(ui_element *win, int x, int y, int w, int h, bool hz, int ms, int pos, int id, int fl, bool ow)
{
    SB(this)->cpp_create(win, x, y, w, h, hz, ms, pos, id, fl, ow);
}
void ui_slider_base::set_tooltip(const char *t, int x, int y, int d) { SB(this)->cpp_set_tooltip(t, x, y, d); }
int ui_slider_base::get_pos() { return SB(this)->cpp_get_pos(); }
void ui_slider_base::set_pos(int p) { SB(this)->cpp_set_pos(p); }
void ui_slider_base::set_marker_size(int s) { SB(this)->cpp_set_marker_size(s); }
void ui_slider_base::set_page_size(int s) { SB(this)->cpp_set_page_size(s); }
void ui_slider_base::draw() { SB(this)->cpp_draw(); }
void ui_slider::create_scrollbar(ui_gadget *lb, bool hz, int ms, int id, int fl, bool ow) { SL(this)->cpp_create_scrollbar(lb, hz, ms, id, fl, ow); }
void ui_slider::set_range(int c) { SL(this)->cpp_set_range(c); }
void ui_slider::update_marker() { SL(this)->cpp_update_marker(); }
void ui_tooltip::draw() { TT(this)->cpp_draw(); }
int ui_checkbox::process(int k) { return CB(this)->cpp_process(k); }
void ui_checkbox::dtor() { CB(this)->cpp_dtor(); }
void ui_checkbox::create(ui_element *w, int x, int y, int bw, int bh, const char *l, int lx, int ly, int f, bool c, int id, bool o)
{
    CB(this)->cpp_create(w, x, y, bw, bh, l, lx, ly, f, c, id, o);
}
void ui_checkbox::set_tooltip(const char *t, int x, int y, int d) { CB(this)->cpp_set_tooltip(t, x, y, d); }
void ui_checkbox::toggle() { CB(this)->cpp_toggle(); }
void ui_checkbox::set_checked(bool c) { CB(this)->cpp_set_checked(c); }
bool ui_checkbox::is_checked() { return CB(this)->cpp_is_checked(); }
void ui_checkbox::draw() { CB(this)->cpp_draw(); }
bool ui_checkbox::is_selectable() { return CB(this)->cpp_is_selectable(); }
int ui_radio_button::process(int k) { return RB(this)->cpp_process(k); }
void ui_radio_button::create(ui_gadget *p, int x, int y, int bw, int bh, const char *l, int lx, int ly, int f, int id, bool o)
{
    RB(this)->cpp_create(p, x, y, bw, bh, l, lx, ly, f, id, o);
}
int ui_inputbox::numpad_to_ascii(int k) { return IB(this)->cpp_numpad_to_ascii(k); }
bool ui_inputbox::is_char_allowed(char c) { return IB(this)->cpp_is_char_allowed(c); }
int ui_inputbox::process(int k) { return IB(this)->cpp_process(k); }
void ui_inputbox::dtor() { IB(this)->cpp_dtor(); }
void ui_inputbox::create(ui_element *w, int x, int y, int ww, int h, int id, int fl, bool o) { IB(this)->cpp_create(w, x, y, ww, h, id, fl, o); }
void ui_inputbox::set_tooltip(const char *t, int x, int y, int d) { IB(this)->cpp_set_tooltip(t, x, y, d); }
int ui_inputbox::set_valid_chars(const char *c) { return IB(this)->cpp_set_valid_chars(c); }
int ui_inputbox::set_invalid_chars(const char *c) { return IB(this)->cpp_set_invalid_chars(c); }
int ui_inputbox::set_text(const char *t) { return IB(this)->cpp_set_text(t); }
char *ui_inputbox::get_text() { return IB(this)->cpp_get_text(); }
void ui_inputbox::draw() { IB(this)->cpp_draw(); }
bool ui_inputbox::is_selectable() { return IB(this)->cpp_is_selectable(); }
int ui_container::process(int k) { return CT(this)->cpp_process(k); }
void ui_container::dtor() { CT(this)->cpp_dtor(); }
void ui_container::create(ui_element *w, int x, int y, int ww, int h, int id, int fl, bool a) { CT(this)->cpp_create(w, x, y, ww, h, id, fl, a); }
void ui_container::set_tooltip(const char *t, int f, int x, int y, int d) { CT(this)->cpp_set_tooltip(t, f, x, y, d); }
void ui_container::set_label(const char *l) { CT(this)->cpp_set_label(l); }
void ui_container::load_mask_bitmap(const char *n) { CT(this)->cpp_load_mask_bitmap(n); }
void ui_container::set_mask_bitmap(int bm, const char *n) { CT(this)->cpp_set_mask_bitmap(bm, n); }
int ui_container::get_mask_pixel(int x, int y) { return CT(this)->cpp_get_mask_pixel(x, y); }
void ui_container::draw() { CT(this)->cpp_draw(); }

// ---- Stand-ins: the gadget lane (ui_gadget, ui_button, ui_state_bitmap) ----------------------------------------------

static ui_gadget *pool_gadget(int id);   // a gadget of the world chosen by the answer (or NULL)

ui_gadget::ui_gadget() {}
ui_gadget::~ui_gadget() {}
void ui_gadget::dtor() { L1(1, (uintptr_t)this); }
bool ui_gadget::send_event(int e, int v) { L3(2, (uintptr_t)this, e, v); return ans_bool(2, 50); }
void ui_gadget::set_disabled(bool d) { L2(3, (uintptr_t)this, d); }
void ui_gadget::set_enabled(bool e) { L2(4, (uintptr_t)this, e); }
bool ui_gadget::is_disabled() { L1(5, (uintptr_t)this); return ans_bool(5, 20); }
int ui_gadget::process(int key) { L2(6, (uintptr_t)this, key); return ans_bool(6, 50) ? key : ans_int(6, 300); }
int ui_gadget::get_mask_pixel(int x, int y) { L3(7, (uintptr_t)this, x, y); return ans_int(7, 5) - 1; }
void ui_gadget::draw() { L1(8, (uintptr_t)this); }
bool ui_gadget::is_selectable() { L1(9, (uintptr_t)this); return ans_bool(9, 50); }
void ui_gadget::init(ui_element *w, int t, int x, int y, int ww, int h, int id, bool o)
{
    L4(10, (uintptr_t)this, (uintptr_t)w, t, x);
    lg((uint64_t)y); lg((uint64_t)ww); lg((uint64_t)h); lg((uint64_t)id); lg(o);
    this->x = x; this->y = y; this->w = ww; this->h = h; this->window = w; this->owned = o; this->gadget_type = t;
}
int ui_gadget::get_screen_x(int off) { L2(11, (uintptr_t)this, off); return ans_int(11, 400) - 50 + off; }
int ui_gadget::get_screen_y(int off) { L2(12, (uintptr_t)this, off); return ans_int(12, 300) - 50 + off; }
bool ui_gadget::is_mouse_over() { L1(13, (uintptr_t)this); return ans_bool(13, 60); }
bool ui_gadget::is_selected() { L1(14, (uintptr_t)this); return ans_bool(14, 60); }
bool ui_gadget::has_hotkey(int k) { L2(15, (uintptr_t)this, k); return ans_bool(15, 30); }
void ui_gadget::set_focus() { L1(16, (uintptr_t)this); }
void ui_gadget::set_parent(ui_gadget *p) { L2(17, (uintptr_t)this, (uintptr_t)p); parent = p; }
ui_element *ui_gadget::get_window() { L1(18, (uintptr_t)this); return window; }
int ui_gadget::get_type() { L1(19, (uintptr_t)this); return ans_int(19, 9); }
ui_gadget *ui_gadget::get_first_child() { L1(20, (uintptr_t)this); return pool_gadget(20); }
ui_gadget *ui_gadget::get_next_sibling() { L1(21, (uintptr_t)this); return ans_bool(21, 45) ? pool_gadget(21) : NULL; }
bool ui_gadget::is_hidden() { L1(22, (uintptr_t)this); return ans_bool(22, 25); }
bool ui_gadget::is_shown() { L1(23, (uintptr_t)this); return ans_bool(23, 70); }

ui_state_bitmap::ui_state_bitmap() {}
bool ui_state_bitmap::draw(int x, int y, int w, int h, int u, int v)
{
    L4(30, (uintptr_t)this, x, y, w); lg((uint64_t)h); lg((uint64_t)u); lg((uint64_t)v);
    return ans_bool(30, 40);
}
ui_button::ui_button() { L1(31, (uintptr_t)this); }
void ui_button::dtor() { L1(32, (uintptr_t)this); }
int ui_button::process(int k) { L2(33, (uintptr_t)this, k); return k; }
void ui_button::draw() { L1(34, (uintptr_t)this); }
bool ui_button::is_selectable() { L1(35, (uintptr_t)this); return true; }
void ui_button::create(ui_element *w, int x, int y, int ww, int h, int id, int fl, bool o)
{
    L4(36, (uintptr_t)this, (uintptr_t)w, x, y); lg((uint64_t)ww); lg((uint64_t)h); lg((uint64_t)id); lg((uint64_t)fl); lg(o);
}
bool ui_button::was_clicked() { L1(37, (uintptr_t)this); return ans_bool(37, 40); }
int ui_button::get_flags() { L1(38, (uintptr_t)this); return ans_int(38, 16); }
void ui_button::get_drag_origin(int *x, int *y) { L1(39, (uintptr_t)this); *x = ans_int(39, 21) - 10; *y = ans_int(40, 21) - 10; }
char *ui_button::get_text() { L1(41, (uintptr_t)this); return text; }

// ---- Stand-ins: the list box and the window (C++ this round) ---------------------------------------------------------

int ui_listbox::get_view_width() { L1(50, (uintptr_t)this); return ans_int(50, 200); }
int ui_listbox::get_view_height() { L1(51, (uintptr_t)this); return ans_int(51, 200); }
int ui_listbox::get_content_width() { L1(52, (uintptr_t)this); return ans_int(52, 400); }
int ui_listbox::get_content_height() { L1(53, (uintptr_t)this); return ans_int(53, 400); }
ui_window::ui_window() {}
ui_window::~ui_window() {}
void ui_window::dtor() { L1(54, (uintptr_t)this); }
bool ui_window::send_event(int e, int v) { L3(55, (uintptr_t)this, e, v); return true; }
bool ui_window::is_disabled() { L1(56, (uintptr_t)this); return ans_bool(56, 25); }
void ui_window::draw() { L1(57, (uintptr_t)this); }
int ui_window::process(int k) { L2(58, (uintptr_t)this, k); return ans_bool(58, 70) ? k : ans_int(58, 100); }
ui_gadget *ui_window::gadget_at(int x, int y) { L3(59, (uintptr_t)this, x, y); return ans_bool(59, 40) ? pool_gadget(59) : NULL; }
int ui_window::get_mask_pixel(int x, int y) { L3(60, (uintptr_t)this, x, y); return ans_int(60, 4) - 1; }

// ---- Stand-ins: 2D, input, sound, timers, keys, bitmaps --------------------------------------------------------------

gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3), gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3), gr_line_mode(0, 0, 0, 3, 0, 3),
    gr_rect_mode(0, 0, 0, 3, 0, 3);
void ui_gr_bitmap(int bm, int x, int y, gr::Mode m) { L4(70, bm, x, y, m.value); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode m) { L4(71, x, y, sh(s), font); lg(m.value); }
void ui_gr_rect(int x, int y, int w, int h, gr::Mode m, float z) { L4(72, x, y, w, h); lg(m.value); lg(fb(z)); }
void ui_gr_line(float a, float b, float c, float d, gr::Mode m) { L4(73, fb(a), fb(b), fb(c), fb(d)); lg(m.value); }
namespace gr {
void ui_set_clip(int x, int y, int w, int h) { L4(74, x, y, w, h); }
void reset_clip() { lgc(75); }
}
int ui_gr_screen_width() { lgc(76); return 600 + ans_int(76, 500); }
int ui_gr_screen_height() { lgc(77); return 400 + ans_int(77, 400); }
int ui_mouse_get_pos(int *x, int *y, int *z) { lgc(78); *x = ans_int(78, 200); *y = ans_int(79, 200); *z = ans_int(80, 9); return 0; }
void gr_set_color_ptr(Color *c) { L1(81, (uintptr_t)c); lg(c ? *(uint32_t *)c : 0); }
void gr_set_color(int r, int g, int b, int a) { L4(82, r, g, b, a); }
// Content-based (not by the call's place), so the input box's tails are measured monotonically.
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    L3(83, sh(s), len, font);
    int ww = 0;
    for (const char *p = s; *p; p++)
        ww += ((unsigned char)*p % 7) + 3;
    *w = ww;
    *h = 8 + (font & 3);
}
int gr_get_font_height(int font) { L1(84, font); return 10 + (font & 3); }
int gr_get_font_height2(int font) { L1(85, font); return 7 + (font & 3); }
bool mouse_was_pressed(int b) { L1(86, b); return ans_bool(86, 35); }
bool mouse_was_released(int b) { L1(87, b); return ans_bool(87, 35); }
bool mouse_was_double_clicked(int b) { L1(88, b); return ans_bool(88, 35); }
bool mouse_is_down(int b) { L1(89, b); return ans_bool(89, 50); }
void mouse_get_delta(int *x, int *y, int *z) { lgc(90); *x = ans_int(90, 9) - 4; *y = ans_int(91, 9) - 4; *z = ans_int(92, 5) - 2; }
void mouse_clear_clicks() { lgc(93); }
int snd_play(int h, float v, float p, int a, int u) { L4(94, h, fb(v), fb(p), a); lg((uint64_t)u); return 0; }
RealtimeTimer::RealtimeTimer() {}
void RealtimeTimer::SetTimeout(int ms) { L2(95, (uintptr_t)this, ms); }
bool RealtimeTimer::elapsed() { L1(96, (uintptr_t)this); return ans_bool(96, 50); }
int key_to_ascii(int key) { L1(97, key); return ans_bool(97, 15) ? (ans_bool(98, 50) ? 0 : 0xff) : 32 + ans_int(97, 95); }
ubyte *bm_lock_format_unused;
static jmp_buf error_jump;
int bm_load(const char *n, int a, int b) { L3(100, sh(n), a, b); return ans_int(100, 8) - 1; }
void bm_unlock(int bm) { L1(101, bm); }
void bm_get_dimensions(int bm, int *w, int *h) { L1(102, bm); *w = 64; *h = 64; }
static ubyte mask_store[64 * 64];
int bm_lock(int bm, ubyte **data, ubyte **pal) { L2(103, bm, (uintptr_t)pal); *data = mask_store; return ans_bool(103, 70); }
void DebugError(const char *f, int line, const char *msg) { L3(104, sh(f), line, sh(msg)); longjmp(error_jump, 1); }
int exp_bm_real_point(int bm, int *x, int *y, int w) { L4(105, bm, *x, *y, w); return w; }
void Color::set(int r, int g, int b, int a) { L4(106, (uintptr_t)this, r, g, b); lg((uint64_t)a); this->r = r; this->g = g; this->b = b; this->a = a; }
int game_mouse_z;
static bool test_filter(const char *text, char c) { L2(107, sh(text), c); return ans_bool(107, 70); }
static void test_draw_cb() { lgc(108); }

// ---- The world --------------------------------------------------------------------------------------------------------

template <class T> struct store {
    alignas(16) unsigned char b[sizeof(T)];
    T *p() { return (T *)b; }
};
struct world_objs {
    store<ui_checkbox> cbx[4];
    store<ui_radio_button> rad;
    store<ui_inputbox> ibx;
    store<ui_slider> sld;
    store<ui_container> ctr;
    store<ui_button> btn[2];
    store<ui_window> win[2];
    alignas(16) unsigned char lb[sizeof(ui_listbox)];
    ubyte mask[64 * 64];
};
static world_objs W;
static ui_gadget *pool_gadget(int id)
{
    switch (ans_int(id + 1000, 6)) {
    case 0: return NULL;
    case 1: return W.cbx[1].p();
    case 2: return W.cbx[2].p();
    case 3: return W.rad.p();
    case 4: return W.btn[0].p();
    default: return W.cbx[3].p();
    }
}

static uint64_t rs_state = 1;
static uint64_t rnd() { rs_state = rs_state * 6364136223846793005ull + 1442695040888963407ull; return mix(rs_state); }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static bool rndb(int pct) { return rndi(100) < pct; }
static void rnd_text(char *d, int maxlen, const char *alphabet = NULL)
{
    int n = rndi(maxlen + 1);
    for (int i = 0; i < n; i++)
        d[i] = alphabet ? alphabet[rndi((int)strlen(alphabet))] : (char)(32 + rndi(95));
    d[n] = 0;
}
static void rnd_bytes(void *p, size_t n)
{
    unsigned char *c = (unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        c[i] = (unsigned char)rnd();
}

static void fix_element(ui_element *e, int kind)
{
    e->initialized = (ubyte)rndi(2);
    e->kind = kind;
    e->x = rndi(400) - 50; e->y = rndi(300) - 50; e->w = rndi(120); e->h = rndi(80);
    e->hidden = rndb(30); e->disabled = rndb(30);
    rnd_text(e->name, 20);
    e->id = rndi(40) - 20;
    e->callback = NULL;
    ui_tooltip *head = &e->tooltips;
    head->next = head->prev = head;
    head->owner = e;
    int n = rndi(4);
    for (int i = 0; i < n; i++) {
        ui_tooltip *t = (ui_tooltip *)operator new(sizeof(ui_tooltip));
        memset(t, 0, sizeof *t);
        t->owner = e;
        rnd_text(t->text, 30);
        t->delay = rndi(1000); t->x = rndi(40) - 20; t->y = rndi(40) - 20;
        t->font = rndi(5) - 1;
        t->colors = &ui_tooltip_colors.c0;
        t->next = head; t->prev = head->prev; head->prev->next = t; head->prev = t;
    }
}
static void fix_gadget(ui_gadget *g, int type)
{
    fix_element(g, 0);
    g->owned = (bool)rndi(2);
    g->hotkeys[0] = rndi(300) - 1; g->hotkeys[1] = rndi(300) - 1;
    g->gadget_type = type;
    g->hotspot = rndi(4) - 1;
    g->window = W.win[0].p();
    g->window_prev = g->window_next = NULL;
    g->parent = rndb(50) ? (ui_gadget *)W.cbx[3].p() : NULL;
    g->first_child = g->next_sibling = NULL;
}
static void fix_checkbox(ui_checkbox *c, int type)
{
    fix_gadget(c, type);
    c->checked = rndb(50);
    c->box_w = 1 + rndi(20); c->box_h = 1 + rndi(20);
    rnd_text(c->label, 30);
    c->font = rndi(5) - 1; c->label_x = rndi(10); c->label_y = rndi(10) - 3;
    c->state = rndi(5) - 1;
    c->colors = &ui_checkbox_colors.g0.c0;
    c->bm_unchecked = rndi(4) - 2; c->bm_checked = rndi(4) - 2; c->bm_pressed = rndi(4) - 2; c->bm_disabled = rndi(4) - 2;
}
static const char *sets[] = { "", "a-z", "A-Z0-9", "0-9-", "a-", "!-?", "x--", "a-5", "$_", "abc", "Z-A", "-", "a-zA-Z0-9$_-", "x-5", "9-0q" };
static void fix_inputbox(ui_inputbox *b)
{
    fix_gadget(b, UI_TYPE_INPUTBOX);
    b->flags = rndi(8);
    b->max_length = rndb(20) ? 0x50 : rndi(30);
    rnd_text(b->text, rndb(50) ? 12 : 60);
    if (rndb(60)) b->valid_chars[0] = 0; else rnd_text(b->valid_chars, 40);
    if (rndb(70)) b->invalid_chars[0] = 0; else rnd_text(b->invalid_chars, 20);
    b->font = rndi(5) - 1;
    b->colors = &ui_inputbox_colors.g0.c0;
    b->password_char = (char)(33 + rndi(90));
    b->v_justify = rndi(4); b->margin = rndi(5); b->text_y = rndi(4); b->cursor_y = rndi(4);
    b->cursor_w = rndi(5); b->cursor_h = rndi(20);
    b->bm_cursor = rndi(4) - 2; b->bm_normal = rndi(4) - 2; b->bm_disabled = rndi(4) - 2;
    b->char_filter = rndb(30) ? test_filter : NULL;
    if (rndb(15)) b->w = rndi(12);   // little or no room left: the tail cases
}
static void fix_slider(ui_slider *s)
{
    fix_gadget(s, UI_TYPE_SLIDER);
    rnd_bytes(&s->repeat_timer, sizeof s->repeat_timer);
    s->drag_state = rndi(4); s->drag_start = rndi(200) - 50; s->drag_pos = rndi(40) - 5;
    s->count = rndb(15) ? 1 : rndi(33) - 2;
    s->pos = rndi(40) - 5;
    s->marker_size = rndi(40); s->page_size = rndi(10);
    s->horizontal = rndb(50);
    s->colors = &ui_slider_colors.c0;
    s->inc_button = rndb(50) ? W.btn[0].p() : NULL;
    s->dec_button = rndb(50) ? W.btn[1].p() : NULL;
    s->visible = rndi(40) - 5;
    s->w = rndi(200); s->h = rndi(200);
}
static void fix_container(ui_container *c)
{
    fix_gadget(c, UI_TYPE_CONTAINER);
    if (rndb(50)) c->label[0] = 0; else rnd_text(c->label, 20);
    c->flags = rndi(4);
    c->mask_bm = rndi(6) - 1;
    c->mask_data = rndb(60) ? W.mask : NULL;
    c->font = rndi(5) - 1;
    c->colors = &ui_container_colors.c0;
    if (c->mask_data) { c->w = rndi(65); c->h = rndi(65); }
}
static void fix_button(ui_button *b)
{
    fix_gadget(b, UI_TYPE_BUTTON);
    b->flags = rndi(0x800); b->state = rndi(10);
    rnd_text(b->text, rndb(30) ? 0 : 20);
    b->font = rndi(5) - 1;
    b->colors = &ui_button_colors.g0.c0;
    b->count = rndi(10); b->capacity = rndi(12) - 1; b->drag_amount = rndi(4);
    int d = rndi(3);
    b->drag_data = d == 0 ? NULL : d == 1 ? W.btn[0].p() : W.btn[1].p();
}
static void fix_window(ui_window *w)
{
    fix_element(w, 1);
    w->mask_data = rndb(50) ? W.mask : NULL;
    if (w->mask_data) { w->w = rndi(65); w->h = rndi(65); }
}
static void link_windows()
{
    ui_window *s = &ui_window_sentinel;
    s->next = s->prev = s;
    int n = rndi(3);
    for (int i = 0; i < n; i++) {
        ui_window *w = W.win[i].p();
        w->prev = s->prev; w->next = s; s->prev->next = w; s->prev = w;
    }
}
static void rnd_colors(Color *c, int n)
{
    for (int i = 0; i < n; i++) {
        c[i].r = (ubyte)rnd(); c[i].g = (ubyte)rnd(); c[i].b = (ubyte)rnd();
        c[i].a = rndb(30) ? 0 : (ubyte)rnd();
    }
}
static ui_element *target_element_cur;
static ui_element *target_element()
{
    switch (rndi(5)) {
    case 4: return W.win[0].p();   // a window: its send_event / is_disabled override the gadget's (virtual calls on this)
    case 0: return W.cbx[0].p();
    case 1: return W.ibx.p();
    case 2: return W.ctr.p();
    default: return W.sld.p();
    }
}
static void random_world()
{
    arena_top = 0;
    cur_log = NULL;
    for (int i = 0; i < 4; i++)
        fix_checkbox(W.cbx[i].p(), UI_TYPE_CHECKBOX);
    fix_checkbox(W.rad.p(), UI_TYPE_RADIO);
    fix_inputbox(W.ibx.p());
    fix_slider(W.sld.p());
    fix_container(W.ctr.p());
    fix_button(W.btn[0].p());
    fix_button(W.btn[1].p());
    fix_window(W.win[0].p());
    fix_window(W.win[1].p());
    rnd_bytes(W.lb, sizeof W.lb);
    fix_gadget((ui_gadget *)W.lb, UI_TYPE_LISTBOX);
    rnd_bytes(W.mask, sizeof W.mask);
    link_windows();
    rnd_colors(&ui_tooltip_colors.c0, 3);
    rnd_colors(&ui_container_colors.c0, 4);
    rnd_colors(&ui_window_colors.c0, 4);
    rnd_colors(&ui_button_colors.g0.c0, 15);
    rnd_colors(&ui_checkbox_colors.g0.c0, 16);
    rnd_colors(&ui_inputbox_colors.g0.c0, 12);
    rnd_colors(&ui_slider_colors.c0, 5);
    ui_left_pressed = rndb(40); ui_right_released = rndb(40); ui_right_pressed = rndb(40);
    for (int i = 0; i < 8; i++)
        ui_sounds[i] = rndi(6) - 2;
    ui_tooltip_ready = rndb(50); ui_left_double_clicked = rndb(30); ui_right_double_clicked = rndb(30);
    ui_key = rndi(300); ui_mouse_wheel = rndi(5); ui_left_released = rndb(40);
    ui_mouse_x = rndi(200); ui_mouse_y = rndi(200);
    ui_last_mouse_x = rndb(50) ? ui_mouse_x : rndi(200); ui_last_mouse_y = rndb(50) ? ui_mouse_y : rndi(200);
    ui_drag_gadget = rndb(50) ? W.btn[0].p() : NULL;
    ui_drop_target = rndb(50) ? (ui_gadget *)W.btn[1].p() : NULL;
    ui_drag_dropped = rndb(30);
    ui_group_depth = rndi(5) - 1;
    ui_inited = rndb(70);
    ui_last_gadget = rndb(50) ? (ui_gadget *)W.cbx[1].p() : NULL;
    ui_left_double_click_ok = rndb(50); ui_right_double_click_ok = rndb(50);
    ui_next_auto_id = rndb(10) ? 3 : -(1 + rndi(5));
    rnd_bytes(&ui_tooltip_timer, sizeof ui_tooltip_timer);
    game_mouse_z = rndi(5);
}
static void set_focus_and_tooltip(ui_element *target)
{
    int c = rndi(3);
    ui_current_gadget = c == 0 ? NULL : c == 1 ? (ui_gadget *)target : (ui_gadget *)W.cbx[3].p();
    int t = rndi(4);
    ui_tooltip_gadget = t == 0 ? NULL : t == 1 ? target : t == 2 ? (ui_element *)W.win[0].p() : (ui_element *)W.btn[0].p();
}

// The world as bytes: the objects, the globals, the arena.
struct world_t {
    world_objs w;
    unsigned char sentinel[sizeof(ui_window)];
    Color colors[3 + 4 + 4 + 15 + 6 + 16 + 12 + 5 + 6 + 8];
    int ints[16];
    unsigned char bools[16];
    void *ptrs[8];
    int sounds[8];
    RealtimeTimer timer;
    size_t top;
    unsigned char arena[1 << 16];
};
#define GLOBAL_LISTS                                                                                                   \
    X_INT(ui_key) X_INT(ui_mouse_wheel) X_INT(ui_mouse_x) X_INT(ui_mouse_y) X_INT(ui_last_mouse_x)                     \
    X_INT(ui_last_mouse_y) X_INT(ui_group_depth) X_INT(ui_inited) X_INT(ui_next_auto_id) X_INT(game_mouse_z)           \
    X_BOOL(ui_left_pressed) X_BOOL(ui_right_released) X_BOOL(ui_right_pressed) X_BOOL(ui_tooltip_ready)                \
    X_BOOL(ui_left_double_clicked) X_BOOL(ui_right_double_clicked) X_BOOL(ui_left_released) X_BOOL(ui_drag_dropped)    \
    X_BOOL(ui_left_double_click_ok) X_BOOL(ui_right_double_click_ok)                                                   \
    X_PTR(ui_drag_gadget) X_PTR(ui_drop_target) X_PTR(ui_current_gadget) X_PTR(ui_tooltip_gadget) X_PTR(ui_last_gadget)
static void world_io(world_t *s, bool get)
{
#define IO(dst, src, n) (get ? memcpy(dst, src, n) : memcpy(src, dst, n))
    IO(&s->w, &W, sizeof W);
    IO(s->sentinel, &ui_window_sentinel, sizeof(ui_window));
    Color *c = s->colors;
    Color *sets_[] = { &ui_tooltip_colors.c0, &ui_container_colors.c0, &ui_window_colors.c0, &ui_button_colors.g0.c0,
                       &ui_static_colors.g0.c0, &ui_checkbox_colors.g0.c0, &ui_inputbox_colors.g0.c0,
                       &ui_slider_colors.c0, &ui_listbox_entry_colors.g0.c0, &ui_listbox_colors.g0.c0 };
    int ns[] = { 3, 4, 4, 15, 6, 16, 12, 5, 6, 8 };
    for (int i = 0; i < 10; i++) {
        IO(c, sets_[i], ns[i] * sizeof(Color));
        c += ns[i];
    }
    int ni = 0, nb = 0, np = 0;
#define X_INT(v) IO(&s->ints[ni++], &v, sizeof(int));
#define X_BOOL(v) IO(&s->bools[nb++], &v, 1);
#define X_PTR(v) IO(&s->ptrs[np++], &v, sizeof(void *));
    GLOBAL_LISTS
#undef X_INT
#undef X_BOOL
#undef X_PTR
    IO(s->sounds, ui_sounds, sizeof ui_sounds);
    IO(&s->timer, &ui_tooltip_timer, sizeof(RealtimeTimer));
    if (get) {
        s->top = arena_top;
        memcpy(s->arena, arena, sizeof s->arena);
    } else {
        arena_top = s->top;
        memcpy(arena, s->arena, sizeof s->arena);
    }
#undef IO
}

// ---- The functions under test ------------------------------------------------------------------------------------------

static const char *const fn_names[RS_UI_WIDGETS_FN_COUNT] = {
    "el_dtor", "el_init", "el_get_kind", "el_set_position", "el_get_position", "el_set_size", "el_get_size",
    "el_set_hidden", "el_set_visible", "el_set_disabled", "el_set_enabled", "el_is_hidden", "el_is_shown",
    "el_is_disabled", "atexit_nop", "play_sound", "ui_init", "ui_draw", "ui_process", "push_group", "pop_group",
    "ct_get_mask_buffer", "win_get_mask_data", "draw_bevel", "draw_raised", "g_fill_inset", "g_draw_bevel",
    "g_draw_raised", "g_draw_sunken", "sl_get_marker_rect", "sl_process", "sl_create", "sl_set_tooltip", "sl_get_pos",
    "sl_set_pos", "sl_set_marker_size", "sl_set_page_size", "sl_draw", "sl_create_scrollbar", "sl_set_range",
    "sl_update_marker", "tt_draw", "cb_process", "cb_dtor", "cb_create", "cb_set_tooltip", "cb_toggle",
    "cb_set_checked", "cb_is_checked", "cb_draw", "cb_is_selectable", "rb_process", "rb_create", "cb_line",
    "ib_numpad_to_ascii", "ib_is_char_allowed", "ib_process", "ib_dtor", "ib_create", "ib_set_tooltip",
    "ib_set_valid_chars", "ib_set_invalid_chars", "ib_set_text", "ib_get_text", "ib_draw", "ib_is_selectable",
    "ct_process", "ct_dtor", "ct_create", "ct_set_tooltip", "ct_set_label", "ct_load_mask_bitmap",
    "ct_set_mask_bitmap", "ct_get_mask_pixel", "ct_draw",
};
enum { F_CB_LINE = 53, F_CB_DRAW = 49 };

static int A[8];
static char S1[300];
static const char *P1;
static int out[4];
static const int keys[] = { 0, 0x0e, 0xcb, 0xd3, 0x1c, 0x01, 0xc7, 0x52, 0x4f, 0x47, 0x49, 0x10, 0x2010, 0x4011, 0x1e, 0x39 };

// One call of function f on the side `rs`. Returns the result (0 for void functions).
static long long run(int f, bool rs)
{
    ui_element *e = target_element_cur;
    ui_checkbox *cb = W.cbx[0].p();
    ui_radio_button *rb = W.rad.p();
    ui_inputbox *ib = W.ibx.p();
    ui_slider *sl = W.sld.p();
    ui_container *ct = W.ctr.p();
    ui_window *wn = W.win[0].p();
    ui_gadget *g = (ui_gadget *)e;
    Color *col = &ui_checkbox_colors.g0.c0 + (A[3] & 7);
    Color cv = col[1];
    int *o = out;
#define R(rsx, cppx) return rs ? (long long)(rsx) : (long long)(cppx)
#define V(rsx, cppx) do { if (rs) rsx; else cppx; return 0; } while (0)
    switch (f) {
    case 0: V(rs_ui_widgets_el_dtor(e), EL(e)->cpp_dtor());
    case 1: V(rs_ui_widgets_el_init(e, A[0], A[1], A[2], A[3], A[4], A[5]), EL(e)->cpp_init(A[0], A[1], A[2], A[3], A[4], A[5]));
    case 2: R(rs_ui_widgets_el_get_kind(e), EL(e)->cpp_get_kind());
    case 3: V(rs_ui_widgets_el_set_position(e, A[0], A[1]), EL(e)->cpp_set_position(A[0], A[1]));
    case 4: V(rs_ui_widgets_el_get_position(e, o, o + 1), EL(e)->cpp_get_position(o, o + 1));
    case 5: V(rs_ui_widgets_el_set_size(e, A[0], A[1]), EL(e)->cpp_set_size(A[0], A[1]));
    case 6: V(rs_ui_widgets_el_get_size(e, o, o + 1), EL(e)->cpp_get_size(o, o + 1));
    case 7: V(rs_ui_widgets_el_set_hidden(e, A[0] & 1), EL(e)->cpp_set_hidden(A[0] & 1));
    case 8: V(rs_ui_widgets_el_set_visible(e, A[0] & 1), EL(e)->cpp_set_visible(A[0] & 1));
    case 9: V(rs_ui_widgets_el_set_disabled(e, A[0] & 1), EL(e)->cpp_set_disabled(A[0] & 1));
    case 10: V(rs_ui_widgets_el_set_enabled(e, A[0] & 1), EL(e)->cpp_set_enabled(A[0] & 1));
    case 11: R(rs_ui_widgets_el_is_hidden(e), EL(e)->cpp_is_hidden());
    case 12: R(rs_ui_widgets_el_is_shown(e), EL(e)->cpp_is_shown());
    case 13: R(rs_ui_widgets_el_is_disabled(e), EL(e)->cpp_is_disabled());
    case 14: V(rs_ui_widgets_atexit_nop(), cpp_atexit_nop_52f710());
    case 15: V(rs_ui_widgets_play_sound(A[0] & 7), cpp_ui_play_sound(A[0] & 7));
    case 16: V(rs_ui_widgets_ui_init(), cpp_ui_init());
    case 17: V(rs_ui_widgets_ui_draw((A[0] & 1) ? test_draw_cb : NULL), cpp_ui_draw((A[0] & 1) ? test_draw_cb : NULL));
    case 18: R(rs_ui_widgets_ui_process(A[1], A[0] & 1), cpp_ui_process(A[1], A[0] & 1));
    case 19: V(rs_ui_widgets_push_group(), cpp_ui_push_group());
    case 20: V(rs_ui_widgets_pop_group(), cpp_ui_pop_group());
    case 21: R(rs_ui_widgets_ct_get_mask_buffer(ct), CT(ct)->cpp_get_mask_buffer());
    case 22: R(rs_ui_widgets_win_get_mask_data(wn), WN(wn)->cpp_get_mask_data());
    case 23: V(rs_ui_widgets_draw_bevel(A[0], A[1], A[2], A[3], col, col + 1, A[4] & 3, A[5] & 3),
               cpp_ui_draw_bevel(A[0], A[1], A[2], A[3], col, col + 1, A[4] & 3, A[5] & 3));
    case 24: V(rs_ui_widgets_draw_raised(A[0], A[1], A[2], A[3], col, A[4] & 3), cpp_ui_draw_raised(A[0], A[1], A[2], A[3], col, A[4] & 3));
    case 25: V(rs_ui_widgets_g_fill_inset(g, cv, A[4] & 3), GD(g)->cpp_fill_inset(cv, A[4] & 3));
    case 26: V(rs_ui_widgets_g_draw_bevel(g, col, col + 2, A[4] & 3, A[5] & 3), GD(g)->cpp_draw_bevel(col, col + 2, A[4] & 3, A[5] & 3));
    case 27: V(rs_ui_widgets_g_draw_raised(g, col, A[4] & 3), GD(g)->cpp_draw_raised(col, A[4] & 3));
    case 28: V(rs_ui_widgets_g_draw_sunken(g, col, A[4] & 3), GD(g)->cpp_draw_sunken(col, A[4] & 3));
    case 29: V(rs_ui_widgets_sl_get_marker_rect(sl, o, o + 1, o + 2, o + 3), SB((ui_slider_base *)sl)->cpp_get_marker_rect(o, o + 1, o + 2, o + 3));
    case 30: R(rs_ui_widgets_sl_process(sl, A[1]), SB((ui_slider_base *)sl)->cpp_process(A[1]));
    case 31: V(rs_ui_widgets_sl_create(sl, wn, A[0], A[1], A[2], A[3], A[4] & 1, A[5], A[6], A[7], A[2] & 3, A[3] & 1),
               SB((ui_slider_base *)sl)->cpp_create(wn, A[0], A[1], A[2], A[3], A[4] & 1, A[5], A[6], A[7], A[2] & 3, A[3] & 1));
    case 32: V(rs_ui_widgets_sl_set_tooltip(sl, S1, A[0], A[1], A[2]), SB((ui_slider_base *)sl)->cpp_set_tooltip(S1, A[0], A[1], A[2]));
    case 33: R(rs_ui_widgets_sl_get_pos(sl), SB((ui_slider_base *)sl)->cpp_get_pos());
    case 34: V(rs_ui_widgets_sl_set_pos(sl, A[0]), SB((ui_slider_base *)sl)->cpp_set_pos(A[0]));
    case 35: V(rs_ui_widgets_sl_set_marker_size(sl, A[0]), SB((ui_slider_base *)sl)->cpp_set_marker_size(A[0]));
    case 36: V(rs_ui_widgets_sl_set_page_size(sl, A[0]), SB((ui_slider_base *)sl)->cpp_set_page_size(A[0]));
    case 37: V(rs_ui_widgets_sl_draw(sl), SB((ui_slider_base *)sl)->cpp_draw());
    case 38: V(rs_ui_widgets_sl_create_scrollbar(sl, (ui_gadget *)W.lb, A[4] & 1, A[5], A[6], A[2] & 3, A[3] & 1),
               SL(sl)->cpp_create_scrollbar((ui_gadget *)W.lb, A[4] & 1, A[5], A[6], A[2] & 3, A[3] & 1));
    case 39: V(rs_ui_widgets_sl_set_range(sl, A[0]), SL(sl)->cpp_set_range(A[0]));
    case 40: V(rs_ui_widgets_sl_update_marker(sl), SL(sl)->cpp_update_marker());
    case 41: {
        ui_tooltip *t = e->tooltips.next;
        if (t == &e->tooltips)
            return 0;
        V(rs_ui_widgets_tt_draw(t), TT(t)->cpp_draw());
    }
    case 42: R(rs_ui_widgets_cb_process(cb, A[1]), CB(cb)->cpp_process(A[1]));
    case 43: V(rs_ui_widgets_cb_dtor(cb), CB(cb)->cpp_dtor());
    case 44: V(rs_ui_widgets_cb_create(cb, wn, A[0], A[1], A[2], A[3], S1, A[4], A[5], A[6], A[7] & 1, A[2], A[3] & 1),
               CB(cb)->cpp_create(wn, A[0], A[1], A[2], A[3], S1, A[4], A[5], A[6], A[7] & 1, A[2], A[3] & 1));
    case 45: V(rs_ui_widgets_cb_set_tooltip(cb, S1, A[0], A[1], A[2]), CB(cb)->cpp_set_tooltip(S1, A[0], A[1], A[2]));
    case 46: V(rs_ui_widgets_cb_toggle(cb), CB(cb)->cpp_toggle());
    case 47: V(rs_ui_widgets_cb_set_checked(cb, A[0] & 1), CB(cb)->cpp_set_checked(A[0] & 1));
    case 48: R(rs_ui_widgets_cb_is_checked(cb), CB(cb)->cpp_is_checked());
    case 49: case 53: V(rs_ui_widgets_cb_draw(cb), CB(cb)->cpp_draw());
    case 50: R(rs_ui_widgets_cb_is_selectable(cb), CB(cb)->cpp_is_selectable());
    case 51: R(rs_ui_widgets_rb_process(rb, A[1]), RB(rb)->cpp_process(A[1]));
    case 52: V(rs_ui_widgets_rb_create(rb, (ui_gadget *)W.cbx[3].p(), A[0], A[1], A[2], A[3], S1, A[4], A[5], A[6], A[7], A[3] & 1),
               RB(rb)->cpp_create((ui_gadget *)W.cbx[3].p(), A[0], A[1], A[2], A[3], S1, A[4], A[5], A[6], A[7], A[3] & 1));
    case 54: R(rs_ui_widgets_ib_numpad_to_ascii(ib, A[1]), IB(ib)->cpp_numpad_to_ascii(A[1]));
    case 55: R(rs_ui_widgets_ib_is_char_allowed(ib, (char)A[6]), IB(ib)->cpp_is_char_allowed((char)A[6]));
    case 56: R(rs_ui_widgets_ib_process(ib, A[1]), IB(ib)->cpp_process(A[1]));
    case 57: V(rs_ui_widgets_ib_dtor(ib), IB(ib)->cpp_dtor());
    case 58: V(rs_ui_widgets_ib_create(ib, wn, A[0], A[1], A[2], A[3], A[4], A[5], A[3] & 1), IB(ib)->cpp_create(wn, A[0], A[1], A[2], A[3], A[4], A[5], A[3] & 1));
    case 59: V(rs_ui_widgets_ib_set_tooltip(ib, S1, A[0], A[1], A[2]), IB(ib)->cpp_set_tooltip(S1, A[0], A[1], A[2]));
    case 60: R(rs_ui_widgets_ib_set_valid_chars(ib, P1), IB(ib)->cpp_set_valid_chars(P1));
    case 61: R(rs_ui_widgets_ib_set_invalid_chars(ib, P1), IB(ib)->cpp_set_invalid_chars(P1));
    case 62: R(rs_ui_widgets_ib_set_text(ib, P1), IB(ib)->cpp_set_text(P1));
    case 63: R((uintptr_t)rs_ui_widgets_ib_get_text(ib), (uintptr_t)IB(ib)->cpp_get_text());
    case 64: V(rs_ui_widgets_ib_draw(ib), IB(ib)->cpp_draw());
    case 65: R(rs_ui_widgets_ib_is_selectable(ib), IB(ib)->cpp_is_selectable());
    case 66: R(rs_ui_widgets_ct_process(ct, A[1]), CT(ct)->cpp_process(A[1]));
    case 67: V(rs_ui_widgets_ct_dtor(ct), CT(ct)->cpp_dtor());
    case 68: V(rs_ui_widgets_ct_create(ct, wn, A[0], A[1], A[2], A[3], A[4], A[5], A[3] & 1), CT(ct)->cpp_create(wn, A[0], A[1], A[2], A[3], A[4], A[5], A[3] & 1));
    case 69: V(rs_ui_widgets_ct_set_tooltip(ct, S1, A[0], A[1], A[2], A[3]), CT(ct)->cpp_set_tooltip(S1, A[0], A[1], A[2], A[3]));
    case 70: V(rs_ui_widgets_ct_set_label(ct, S1), CT(ct)->cpp_set_label(S1));
    case 71:
        if (setjmp(error_jump))
            return -7;
        V(rs_ui_widgets_ct_load_mask_bitmap(ct, S1), CT(ct)->cpp_load_mask_bitmap(S1));
    case 72: V(rs_ui_widgets_ct_set_mask_bitmap(ct, A[0] % 7 - 1, S1), CT(ct)->cpp_set_mask_bitmap(A[0] % 7 - 1, S1));
    case 73: R(rs_ui_widgets_ct_get_mask_pixel(ct, A[0], A[1]), CT(ct)->cpp_get_mask_pixel(A[0], A[1]));
    case 74: V(rs_ui_widgets_ct_draw(ct), CT(ct)->cpp_draw());
    }
    return 0;
#undef R
#undef V
}

static world_t w0, wa, wb;
int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 150000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    rs_state = seed;
    // Construct the objects once (their vtables); the bytes after the vtable pointer are randomised per case.
    for (int i = 0; i < 4; i++)
        new (W.cbx[i].b) ui_checkbox;
    new (W.rad.b) ui_radio_button;
    new (W.ibx.b) ui_inputbox;
    new (W.sld.b) ui_slider;
    new (W.ctr.b) ui_container;
    new (W.btn[0].b) ui_button;
    new (W.btn[1].b) ui_button;
    new (W.win[0].b) ui_window;
    new (W.win[1].b) ui_window;
    static long calls[RS_UI_WIDGETS_FN_COUNT], diffs[RS_UI_WIDGETS_FN_COUNT];
    long total = 0;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % RS_UI_WIDGETS_FN_COUNT);
        random_world();
        target_element_cur = target_element();
        // The widget functions' own object as the target, so the focus and the tooltip globals can point at it.
        if (f >= 29 && f <= 40) target_element_cur = W.sld.p();
        else if (f == 51 || f == 52) target_element_cur = W.rad.p();
        else if (f >= 42 && f <= 53) target_element_cur = W.cbx[0].p();
        else if (f >= 54 && f <= 65) target_element_cur = W.ibx.p();
        else if (f >= 66) target_element_cur = W.ctr.p();
        set_focus_and_tooltip(target_element_cur);
        for (int i = 0; i < 8; i++)
            A[i] = rndb(20) ? rndi(2000) - 1000 : rndi(60) - 10;
        A[1] = rndb(60) ? keys[rndi(16)] : rndi(300);
        A[6] = rndb(80) ? 32 + rndi(95) : rndi(256) - 128;
        rnd_text(S1, rndb(90) ? 30 : 280);
        int pk = rndi(20);
        P1 = pk == 0 ? NULL : pk < 15 ? sets[pk % 15] : S1;
        if (f == 71 || f == 72)   // the bitmap name goes into a 256-byte sprintf buffer (the original overflows past ~220)
            rnd_text(S1, 100);
        if (f == 62 && pk >= 15)
            rnd_text(S1, 60);
        if (f == 60 || f == 61)   // set strings without characters >= 128 (the original writes past its table)
            if (P1 == S1)
                rnd_text(S1, 12, "aZ09-!_$ xq");
        out[0] = out[1] = out[2] = out[3] = 0x7777;
        world_io(&w0, true);
        case_seed = rnd();
        int o0[4];

        cur_log = &log_b; log_b.n = 0; call_no = 0;
        long long vc = run(f, false);
        cur_log = NULL;
        memcpy(o0, out, sizeof o0);
        world_io(&wb, true);

        world_io(&w0, false);
        memcpy(out, (int[4]){ 0x7777, 0x7777, 0x7777, 0x7777 }, sizeof out);
        cur_log = &log_a; log_a.n = 0; call_no = 0;
        long long vr = run(f, true);
        cur_log = NULL;
        world_io(&wa, true);

        calls[f]++;
        bool wsame = !memcmp(&wa, &wb, sizeof wa);
        bool same = vc == vr && log_a.n == log_b.n && !memcmp(log_a.v, log_b.v, sizeof(uint64_t) * log_a.n) && wsame &&
                    !memcmp(o0, out, sizeof o0);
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
    printf("ui_widgets difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < RS_UI_WIDGETS_FN_COUNT; f++)
        printf("  %-22s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("ui_widgets difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
