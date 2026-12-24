// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module gr2d (the 2D drawing layer
// vsdk/gr.cpp and the fonts vsdk/gr_font.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_GR2D.
// Not original code. Notes: src/rust/notes/gr2d.md.
//
// The public names of the 63 ported functions are defined here (the units' own bodies are cpp_<name> under RUST_GR2D,
// include/engine/rust/gr2d_rust.h). --rust: each forwards to the Rust export rs_gr2d_<name>. Check build
// (--rust-check), the outermost call only (the depth guard), OpenGL's slot only:
// - compared: the C++ runs first, for real; each call it makes into the back end is recorded (the call, a hash of its
//   arguments, of the vertices' fields the back end reads, and of gr_screen at that moment). Its end state is kept, the
//   snapshot written back, and the Rust runs: its back-end calls are not made but matched against the recorded ones.
//   Then results, out-parameters, the snapshot and the number of calls are compared and the C++'s state is written back.
//   So nothing is drawn twice. Sampled, one outermost call in 61: gr_set_color, gr_set_texture, gr_set_tint,
//   gr_tmapper_multipass, gr_noop_507d20, gr_font_get_char (28 to 255 million calls in the survey); the others run the
//   C++ alone.
// - trace-only: the four console commands, gr_init, gr_deactivate, gr_close, gr_flip (gr_poly_buffer_flush draws and
//   changes the state through this module), gr_read_backbuffer, gr_close_fonts, gr_load_font. The functions they call
//   by public name are compared.
// - gr_font_create: the C++ runs; for a font it loaded, the Rust's packing loop (rs_gr2d_font_pack) runs on scratch
//   arrays, and its pixels and coordinates are compared with the font's.
// No function of the units draws a random number. Differences go to experimental.log ("rust gr2d: <name> differs ..."),
// with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// The planted faults (acceptance only): [Debug] RustGr2dFault = 1, 2 or 3 (gr2d.rs, rs_gr2d_fault), read at gr_init (the
// gamma table and the fonts are made before the first frame) and logged at the first frame.
#if defined(RUST_GR2D) && !defined(RUST_GR2D_RETIRED)

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/bmpman/bmpman.h"
#include "modern/modern.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "engine/rust/gr2d_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#define GR_CPP "D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr.cpp"
#define GR_FONT_CPP "D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr_font.cpp"

static const char *const fn_names[G2_COUNT] = {
    "cmd_level_fog", "cmd_alpha_fog", "cmd_gr_show_stats", "cmd_antialiasing", "gr_init", "gr_check_dual_monitors",
    "gr_set_vsync", "gr_screen_width", "gr_screen_height", "gr_deactivate", "gr_fade_out", "gr_fade_in",
    "gr_get_fade_level", "gr_draw_fade", "gr_close", "Color::set", "gr::set_clip", "gr_get_aspect", "gr_get_clip",
    "gr::reset_clip", "gr_clear", "gr_page_in", "gr_flip", "gr_zbuffer_clear", "gr_set_gamma", "gr_set_color",
    "gr_set_color_ptr", "gr_set_alpha", "gr_set_texture", "gr_mark_texture_dirty", "gr_bitmap_ex", "gr_bitmap_stretched",
    "gr_bitmap", "gr_bitmap_float", "gr_line", "gr_rect", "gr_is_mode_supported", "gr_get_video_memory_mb", "gr_tmapper",
    "gr_tmapper_multipass", "gr_noop_507d20", "gr_read_backbuffer", "gr_set_fog", "gr_set_tint", "gr_tcache_flush",
    "gr_tcache_free", "rgb_to_lightened_grey", "gr_set_antialias", "gr_set_alpha_test", "gr_close_fonts",
    "gr_font_is_whitespace", "gr_font_is_space", "gr_font_french_punct", "gr_get_font_height", "gr_get_font_height2",
    "gr_get_string_size", "gr_font_get_char", "gr_load_font", "gr_font_create", "gr_string", "gr_font_center_x",
    "gr_font_fit_string", "gr_split_str",
};
// 1 = compared (gr_font_create: its packing loop only), 0 = trace-only.
static const unsigned char fn_checked[G2_COUNT] = {
    0, 0, 0, 0, 0, 1,        // the commands, gr_init, gr_check_dual_monitors
    1, 1, 1, 0, 1, 1,        // gr_deactivate
    1, 1, 0, 1, 1, 1, 1,     // gr_close
    1, 1, 1, 0, 1, 1, 1,     // gr_flip
    1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1,
    1, 1, 0, 1, 1, 1,        // gr_read_backbuffer
    1, 1, 1, 1, 0,           // gr_close_fonts
    1, 1, 1, 1, 1,
    1, 1, 0, 1, 1, 1,        // gr_load_font
    1, 1,
};
RG_COUNTERS(G2_COUNT);
RG_MODULE(M, "gr2d", G2_COUNT, fn_names, rs_gr2d_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_GR2D_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report(const char *when)
{
    char extra[120];
    _snprintf(extra, sizeof extra, "; events: split buffer full %llu, multipass over 32 vertices %llu",
              rs_gr2d_counters[G2E_SPLIT_OVERFLOW], rs_gr2d_counters[G2E_MULTIPASS_OVERFLOW]);
    extra[sizeof extra - 1] = 0;
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

static void read_fault() { rs_gr2d_fault = exp_ini_int("Debug", "RustGr2dFault", 0); }

void rust_gr2d_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        if (rs_gr2d_fault)
            exp_log("rust gr2d: PLANTED FAULT %d ([Debug] RustGr2dFault): a test run, not a game", rs_gr2d_fault);
        exp_log("rust gr2d: %s", check ? "check mode (--rust-check), one call in 61 of the six hottest" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_gr2d_level_loaded() {}

static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m = gr_rect_mode;
    memcpy(&m, &bits, sizeof bits);
    return m;
}
static unsigned bits_of(gr::Mode m)
{
    unsigned bits;
    memcpy(&bits, &m, sizeof bits);
    return bits;
}

// ---- The back-end calls, recorded and replayed in the check build -----------------------------------------------------

#ifdef RUST_GR2D_CHECK

enum { W_OFF, W_REC, W_REPLAY };
enum { K_CLEAR = 1, K_ZCLEAR, K_VIEWPORT, K_COLOR, K_PAGE_IN, K_DIRTY, K_FLUSH, K_FREE, K_FOG, K_AA, K_BITMAP, K_LINE,
       K_TMAPPER };
static const char *const k_names[] = { "none", "clear", "zbuffer_clear", "set_viewport", "set_color", "page_in",
    "mark_texture_dirty", "tcache_flush", "tcache_free", "set_fog", "set_antialias", "bitmap", "line", "tmapper" };

struct w_hash {
    unsigned long long h;
    w_hash() : h(1469598103934665603ull) {}
    void bytes(const void *p, size_t n)
    {
        for (size_t i = 0; i < n; i++)
            h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    }
    template <class T> w_hash &operator<<(const T &v) { bytes(&v, sizeof v); return *this; }
    // Every NaN alike (gr_trace.cpp, grt f): a NaN's sign follows the order of operands.
    w_hash &operator<<(const float &v)
    {
        unsigned u;
        memcpy(&u, &v, 4);
        if ((u & 0x7fffffff) > 0x7f800000)
            u = 0x7fc00000;
        bytes(&u, 4);
        return *this;
    }
};

#define W_MAX 4096
static struct w_rec { int kind; unsigned long long h; } w_recs[W_MAX];   // past W_MAX only the number of calls is compared
static int w_mode, w_n, w_pos, w_bad, w_bad_kind;

// Before a back-end call: true when it is to be made.
static bool w_call(int kind, w_hash &a)
{
    if (w_mode == W_OFF)
        return true;
    a << gr_screen;
    if (w_mode == W_REC) {
        if (w_n < W_MAX) {
            w_recs[w_n].kind = kind;
            w_recs[w_n].h = a.h;
        }
        w_n++;
        return true;
    }
    if (w_bad < 0 && (w_pos >= w_n || (w_pos < W_MAX && (w_recs[w_pos].kind != kind || w_recs[w_pos].h != a.h)))) {
        w_bad = w_pos;
        w_bad_kind = kind;
    }
    w_pos++;
    return false;
}
// The call itself runs with the recorder off: what the back end calls in this module is its own business.
#define W_BODY(kind, args, real)                                                                                       \
    {                                                                                                                  \
        w_hash a;                                                                                                      \
        if (w_mode != W_OFF) {                                                                                         \
            args;                                                                                                      \
        }                                                                                                              \
        if (w_call(kind, a)) {                                                                                         \
            int was = w_mode;                                                                                          \
            w_mode = W_OFF;                                                                                            \
            real;                                                                                                      \
            w_mode = was;                                                                                              \
        }                                                                                                              \
    }
// The fields of a vertex the back ends read (as gr_trace.cpp's grt_vertex; the rest may be stale stack data).
static void hash_vertices(w_hash &a, int nv, gr_vertex **verts, gr::Mode mode)
{
    bool multi = mode.is_multitexture();
    a << nv << bits_of(mode);
    for (int i = 0; i < nv; i++) {
        const gr_vertex *v = verts[i];
        a << v->sx << v->sy << v->z << v->_unk1a;
        if (v->_unk1a & 1)
            a << v->u << v->v << v->sw;
        if (v->_unk1a & 4)
            a << v->r << v->g << v->b;
        if (v->_unk1a & 8)
            a << v->a;
        if (multi)
            a << v->u2 << v->v2;
    }
}
#else
#define W_BODY(kind, args, real) { real; }
#endif

void gr2d_w_clear() W_BODY(K_CLEAR, (void)0, gr_opengl_clear())
void gr2d_w_zbuffer_clear() W_BODY(K_ZCLEAR, (void)0, gr_opengl_zbuffer_clear())
void gr2d_w_set_viewport() W_BODY(K_VIEWPORT, (void)0, gr_opengl_set_viewport())
void gr2d_w_set_color() W_BODY(K_COLOR, (void)0, gr_opengl_set_color())
void gr2d_w_page_in(int bm, int stage) W_BODY(K_PAGE_IN, a << bm << stage, gr_opengl_page_in(bm, stage))
void gr2d_w_mark_texture_dirty(int bm) W_BODY(K_DIRTY, a << bm, gr_opengl_mark_texture_dirty(bm))
void gr2d_w_tcache_flush() W_BODY(K_FLUSH, (void)0, gr_opengl_tcache_flush())
void gr2d_w_tcache_free(int bm) W_BODY(K_FREE, a << bm, gr_opengl_tcache_free(bm))
void gr2d_w_set_fog(int set_range) W_BODY(K_FOG, a << set_range, gr_opengl_set_fog(set_range))
void gr2d_w_set_antialias(bool on) W_BODY(K_AA, a << on, gr_opengl_set_antialias(on))
void gr2d_w_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
    W_BODY(K_BITMAP, a << bm << x << y << w << h << sx << sy << sw << sh << bits_of(mode),
           gr_opengl_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode))
void gr2d_w_line(float x1, float y1, float x2, float y2, gr::Mode mode)
    W_BODY(K_LINE, a << x1 << y1 << x2 << y2 << bits_of(mode), gr_opengl_line(x1, y1, x2, y2, mode))
void gr2d_w_tmapper(int nv, gr_vertex **verts, gr::Mode mode)
    W_BODY(K_TMAPPER, hash_vertices(a, nv, verts, mode), gr_opengl_tmapper(nv, verts, mode))

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------

extern "C" {
// OpenGL's slot.
#ifndef RUST_GR2D_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void gr2d_cb_gl_init(HWND hwnd) { gr_opengl_init(hwnd); }
void gr2d_cb_gl_close() { gr_opengl_close(); }
void gr2d_cb_gl_flip() { gr_opengl_flip(); }
void gr2d_cb_gl_clear() { gr2d_w_clear(); }
void gr2d_cb_gl_zbuffer_clear() { gr2d_w_zbuffer_clear(); }
void gr2d_cb_gl_set_viewport() { gr2d_w_set_viewport(); }
void gr2d_cb_gl_set_color() { gr2d_w_set_color(); }
void gr2d_cb_gl_page_in(int bm, int stage) { gr2d_w_page_in(bm, stage); }
void gr2d_cb_gl_mark_texture_dirty(int bm) { gr2d_w_mark_texture_dirty(bm); }
void gr2d_cb_gl_tcache_flush() { gr2d_w_tcache_flush(); }
void gr2d_cb_gl_tcache_free(int bm) { gr2d_w_tcache_free(bm); }
void gr2d_cb_gl_set_fog(int set_range) { gr2d_w_set_fog(set_range); }
#endif
void gr2d_cb_gl_set_antialias(bool on) { gr2d_w_set_antialias(on); }
#ifndef RUST_GR2D_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void gr2d_cb_gl_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode)
{
    gr2d_w_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode));
}
void gr2d_cb_gl_line(float x1, float y1, float x2, float y2, unsigned mode) { gr2d_w_line(x1, y1, x2, y2, mode_of(mode)); }
void gr2d_cb_gl_tmapper(int nv, gr_vertex **verts, unsigned mode) { gr2d_w_tmapper(nv, verts, mode_of(mode)); }
int gr2d_cb_gl_read_backbuffer(int x, int y, int w, int h, void *buf)
{
    return gr_opengl_read_backbuffer(x, y, w, h, (ubyte *)buf);
}
#endif

// The other modes' branches of gr.cpp's switches (an unknown mode: nothing).
#define OTHER(d3d, glide)                                                                                              \
    switch (gr_screen.mode) {                                                                                          \
    case GR_DIRECT3D:                                                                                                  \
        d3d;                                                                                                           \
        break;                                                                                                         \
    case GR_GLIDE:                                                                                                     \
        glide;                                                                                                         \
        break;                                                                                                         \
    }
void gr2d_cb_other_init(HWND hwnd) { OTHER(gr_d3d_init(hwnd), gr_glide_init(hwnd)) }
void gr2d_cb_other_deactivate() { gr_glide_deactivate(); }
void gr2d_cb_other_close() { OTHER(gr_d3d_close_thunk(), gr_glide_close()) }
void gr2d_cb_other_flip() { OTHER(gr_d3d_flip_thunk(), gr_glide_flip()) }
void gr2d_cb_other_clear() { OTHER(gr_d3d_clear(), gr_glide_clear()) }
void gr2d_cb_other_zbuffer_clear() { OTHER(gr_d3d_zbuffer_clear(), gr_glide_zbuffer_clear()) }
void gr2d_cb_other_set_viewport() { OTHER(gr_d3d_set_viewport(), gr_glide_set_viewport()) }
void gr2d_cb_other_set_color() { OTHER(gr_d3d_set_color(), (void)0) }
void gr2d_cb_other_set_gamma() { OTHER(gr_d3d_set_gamma(), gr_glide_set_gamma()) }
void gr2d_cb_other_page_in(int bm, int flags) { OTHER(gr_d3d_page_in(bm), gr_glide_page_in(bm, flags)) }
void gr2d_cb_other_mark_texture_dirty(int bm) { OTHER(gr_d3d_mark_texture_dirty(bm), gr_glide_mark_texture_dirty(bm)) }
void gr2d_cb_other_tcache_flush() { OTHER(gr_d3d_tcache_flush(), gr_glide_tcache_flush()) }
void gr2d_cb_other_tcache_free(int bm) { OTHER(gr_d3d_tcache_free(bm), gr_glide_tcache_free(bm)) }
void gr2d_cb_other_set_fog(int set_range) { OTHER(gr_d3d_set_fog(set_range), gr_glide_set_fog(set_range)) }
void gr2d_cb_other_set_antialias(bool on) { OTHER(gr_d3d_set_antialias(on), gr_glide_set_antialias(on)) }
void gr2d_cb_other_set_alpha_test(bool enable) { OTHER(gr_d3d_set_alpha_test(enable), gr_glide_set_alpha_test(enable)) }
void gr2d_cb_other_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode)
{
    OTHER(gr_d3d_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode)),
          gr_glide_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode)))
}
void gr2d_cb_other_line(float x1, float y1, float x2, float y2, unsigned mode)
{
    OTHER(gr_d3d_line(x1, y1, x2, y2, mode_of(mode)), gr_glide_line(x1, y1, x2, y2, mode_of(mode)))
}
void gr2d_cb_other_tmapper(int nv, gr_vertex **verts, unsigned mode)
{
    OTHER(gr_d3d_tmapper(nv, verts, mode_of(mode)), gr_glide_tmapper(nv, verts, mode_of(mode)))
}
void gr2d_cb_other_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes)
{
    OTHER(gr_d3d_tmapper_multipass(nv, verts, npasses, passes), gr_glide_tmapper_multitexture(nv, verts, npasses, passes))
}
int gr2d_cb_other_read_backbuffer(int x, int y, int w, int h, void *buf)
{
    OTHER(return gr_d3d_read_backbuffer(x, y, w, h, buf), return gr_glide_read_backbuffer(x, y, w, h, buf))
    return 0;
}
bool gr2d_cb_other_is_mode_supported(gr::Mode *mode)
{
    OTHER(return gr_d3d_is_mode_supported(mode), return gr_glide_is_mode_supported(mode))
    return false;
}
int gr2d_cb_other_get_video_memory_mb()
{
    OTHER(return gr_d3d_get_video_memory_mb(), return gr_glide_get_video_memory_mb())
    return 0;
}

// Other C++.
#ifndef RUST_GR2D_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void gr2d_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
#endif
int gr2d_cb_bm_create(int format, int w, int h, ushort *bits) { return bm_create(format, w, h, bits, NULL, -1); }
#ifndef RUST_GR2D_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void gr2d_cb_poly_buffer_flush() { gr_poly_buffer_flush(); }
float gr2d_cb_scale_by_far_clip(float f) { return gr_scale_by_far_clip(f); }
#endif
bool gr2d_cb_font_read_file(const char *name, Font *f) { return gr_font_read_file(name, f); }
#ifndef RUST_GR2D_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void gr2d_cb_font_hires(Font *f) { exp_font_hires(f); }
#endif
ushort *gr2d_cb_new_u16(int n) { return new ushort[n]; }
int *gr2d_cb_new_int(int n) { return new int[n]; }
#ifndef RUST_GR2D_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void gr2d_cb_delete(void *p) { operator delete(p); }
void gr2d_cb_process_command(int arg_types) { process_command(arg_types); }
void gr2d_cb_print_to_console(const char *text) { print_to_console(text, 0); }
#endif
void gr2d_cb_cmd_help_float(const char *cmd, const char *var)
{
    sprintf(string_buffer, "Usage: %s [float]\nSets %s to the specified value.\n", cmd, var);
    print_to_console(string_buffer, 0);
}
void gr2d_cb_cmd_status_float(const char *cmd, float v)
{
    sprintf(string_buffer, "%s is %f\n", cmd, v);
    print_to_console(string_buffer, 0);
}
void gr2d_cb_cmd_help_bool(const char *cmd, const char *var)
{
    sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n", cmd, var);
    print_to_console(string_buffer, 0);
}
void gr2d_cb_cmd_status_bool(const char *cmd, int v)
{
    sprintf(string_buffer, "%s is %s\n", cmd, v ? "TRUE" : "FALSE");
    print_to_console(string_buffer, 0);
}
// The 3dfx SST_DUALHEAD variable is a number other than 0 (gr_check_dual_monitors).
bool gr2d_cb_dualhead_env()
{
    char value[32];
    DWORD len = GetEnvironmentVariableA("SST_DUALHEAD", value, 31);
    return len >= 1 && atoi(value) != 0;
}
void gr2d_cb_error(int which)
{
    switch (which) {
    case 0:
        VSDK_ERROR(GR_CPP, 0x183, "Invalid window_mode passed to gr_init\n");
    case 1:
        VSDK_ERROR(GR_FONT_CPP, 676, "Too many fonts!\nSee John, or change MAX_FONTS in Graphics\\Font.h\n");
    default:
        VSDK_ERROR(GR_FONT_CPP, 731, "Font too big!\n");
    }
}

// gr_init's window calls.
bool gr2d_cb_modern_window(HWND hwnd)
{
    if (!modern_host())
        return false;
    modern_window_setup(hwnd);
    return true;
}
void gr2d_cb_adjust_window_rect(RECT *rect) { AdjustWindowRect(rect, WS_CAPTION, FALSE); }
void gr2d_cb_work_area(RECT *work) { SystemParametersInfoA(SPI_GETWORKAREA, 0, work, 0); }
void gr2d_cb_show_window(HWND hwnd) { ShowWindow(hwnd, SW_SHOWNORMAL); }
void gr2d_cb_set_window_style(HWND hwnd, bool ex, unsigned style)
{
    SetWindowLongA(hwnd, ex ? GWL_EXSTYLE : GWL_STYLE, (LONG)style);
}
void gr2d_cb_set_window_pos(HWND hwnd, bool topmost, int x, int y, int w, int h, unsigned flags)
{
    SetWindowPos(hwnd, topmost ? HWND_TOPMOST : HWND_NOTOPMOST, x, y, w, h, flags);
}
void gr2d_cb_activate_window(HWND hwnd)
{
    SetActiveWindow(hwnd);
    SetForegroundWindow(hwnd);
}
int gr2d_cb_screen_metric(bool height) { return GetSystemMetrics(height ? SM_CYSCREEN : SM_CXSCREEN); }
}

// ---- The public names -----------------------------------------------------------------------------------------------

#ifndef RUST_GR2D_CHECK

void cmd_level_fog() { rs_gr2d_cmd_level_fog(); }
void cmd_alpha_fog() { rs_gr2d_cmd_alpha_fog(); }
void cmd_gr_show_stats() { rs_gr2d_cmd_gr_show_stats(); }
void cmd_antialiasing() { rs_gr2d_cmd_antialiasing(); }
int gr_init(int w, int h, int mode, int window_mode, HWND hwnd, float far_z, bool vsync)
{
    read_fault();
    return rs_gr2d_init(w, h, mode, window_mode, hwnd, far_z, vsync);
}
void gr_check_dual_monitors() { rs_gr2d_check_dual_monitors(); }
void gr_set_vsync(bool on) { rs_gr2d_set_vsync(on); }
int gr_screen_width() { return rs_gr2d_screen_width(); }
int gr_screen_height() { return rs_gr2d_screen_height(); }
void gr_deactivate() { rs_gr2d_deactivate(); }
void gr_fade_out(int ms) { rs_gr2d_fade_out(ms); }
void gr_fade_in(int ms) { rs_gr2d_fade_in(ms); }
float gr_get_fade_level() { return rs_gr2d_get_fade_level(); }
void gr_draw_fade() { rs_gr2d_draw_fade(); }
void gr_close() { rs_gr2d_close(); }
void Color::set(int r, int g, int b, int a) { rs_gr2d_color_set(this, r, g, b, a); }
void gr::set_clip(int x, int y, int w, int h) { rs_gr2d_set_clip(x, y, w, h); }
float gr_get_aspect() { return rs_gr2d_get_aspect(); }
void gr_get_clip(int *x, int *y, int *w, int *h) { rs_gr2d_get_clip(x, y, w, h); }
void gr::reset_clip() { rs_gr2d_reset_clip(); }
void gr_clear() { rs_gr2d_clear(); }
void gr_page_in(int bm, int flags) { rs_gr2d_page_in(bm, flags); }
void gr_flip() { rs_gr2d_flip(); }
void gr_zbuffer_clear(bool enable) { rs_gr2d_zbuffer_clear(enable); }
void gr_set_gamma(float gamma) { rs_gr2d_set_gamma(gamma); }
void gr_set_color(int r, int g, int b, int a) { rs_gr2d_set_color(r, g, b, a); }
void gr_set_color_ptr(Color *c) { rs_gr2d_set_color_ptr(c); }
void gr_set_alpha(int a) { rs_gr2d_set_alpha(a); }
void gr_set_texture(int bm, int bm2) { rs_gr2d_set_texture(bm, bm2); }
void gr_mark_texture_dirty(int bm) { rs_gr2d_mark_texture_dirty(bm); }
void gr_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, gr::Mode mode)
{
    rs_gr2d_bitmap_ex(bm, x, y, w, h, sx, sy, bits_of(mode));
}
void gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
{
    rs_gr2d_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, bits_of(mode));
}
void gr_bitmap(int bm, int x, int y, gr::Mode mode) { rs_gr2d_bitmap(bm, x, y, bits_of(mode)); }
void gr_bitmap_float(int bm, float x, float y, float scale, float angle, gr::Mode mode)
{
    rs_gr2d_bitmap_float(bm, x, y, scale, angle, bits_of(mode));
}
void gr_line(float x1, float y1, float x2, float y2, gr::Mode mode) { rs_gr2d_line(x1, y1, x2, y2, bits_of(mode)); }
void gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { rs_gr2d_rect(x, y, w, h, bits_of(mode), z); }
bool gr_is_mode_supported(gr::Mode *mode) { return rs_gr2d_is_mode_supported(mode); }
int gr_get_video_memory_mb() { return rs_gr2d_get_video_memory_mb(); }
void gr_tmapper(int nv, gr_vertex **verts, gr::Mode mode) { rs_gr2d_tmapper(nv, verts, bits_of(mode)); }
void gr_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes)
{
    rs_gr2d_tmapper_multipass(nv, verts, npasses, passes);
}
void gr_noop_507d20(int flags) { rs_gr2d_noop_507d20(flags); }
int gr_read_backbuffer(int x, int y, int w, int h, void *buf) { return rs_gr2d_read_backbuffer(x, y, w, h, buf); }
void gr_set_fog(bool enable, int r, int g, int b, float near_dist, float far_dist)
{
    rs_gr2d_set_fog(enable, r, g, b, near_dist, far_dist);
}
void gr_set_tint(bool enable, float r, float g, float b) { rs_gr2d_set_tint(enable, r, g, b); }
void gr_tcache_flush() { rs_gr2d_tcache_flush(); }
void gr_tcache_free(int bm) { rs_gr2d_tcache_free(bm); }
float rgb_to_lightened_grey(float r, float g, float b) { return rs_gr2d_rgb_to_lightened_grey(r, g, b); }
void gr_set_antialias(bool on) { rs_gr2d_set_antialias(on); }
void gr_set_alpha_test(bool enable) { rs_gr2d_set_alpha_test(enable); }
void gr_close_fonts() { rs_gr2d_close_fonts(); }
int gr_font_is_whitespace(char c) { return rs_gr2d_font_is_whitespace(c); }
int gr_font_is_space(char c) { return rs_gr2d_font_is_space(c); }
int gr_font_french_punct(char c) { return rs_gr2d_font_french_punct(c); }
int gr_get_font_height(int font) { return rs_gr2d_get_font_height(font); }
int gr_get_font_height2(int font) { return rs_gr2d_get_font_height2(font); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    rs_gr2d_get_string_size(out_w, out_h, s, len, font);
}
int gr_font_get_char(char c, char next, int *width, int *spacing) { return rs_gr2d_font_get_char(c, next, width, spacing); }
int gr_load_font(const char *name, int height2) { return rs_gr2d_load_font(name, height2); }
int gr_font_create(const char *name) { return rs_gr2d_font_create(name); }
void gr_string(int x, int y, const char *s, int font, gr::Mode mode) { rs_gr2d_string(x, y, s, font, bits_of(mode)); }
int gr_font_center_x(const char *s) { return rs_gr2d_font_center_x(s); }
char *gr_font_fit_string(int *split_at, char *s, int max_w, int font) { return rs_gr2d_font_fit_string(split_at, s, max_w, font); }
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    return rs_gr2d_split_str(len_array, offset_array, s, max_w, max_lines, ignore_char, font);
}

#else

static rg_snapshot snap;

// One comparison: the C++ first (recorded), then the Rust (replayed); see the head of the file.
struct g2_cmp {
    rg_check k;
    g2_cmp(int f)
    {
        rg_begin(&k, &M, f);
        rg_snap_clear(&snap);
        RG_SNAP_VAR(&snap, gr_screen);
        RG_SNAP_VAR(&snap, gr_fade_level);
        RG_SNAP_VAR(&snap, gr_fade_time);
        RG_SNAP_VAR(&snap, gr_fade_duration);
        RG_SNAP_VAR(&snap, gr_fade_state);
        RG_SNAP_VAR(&snap, gr_zbuffer_enabled);
        RG_SNAP_VAR(&snap, gr_current_font);
        RG_SNAP_VAR(&snap, gr_text_pos_x);
        RG_SNAP_VAR(&snap, gr_text_pos_y);
        RG_SNAP_VAR(&snap, exp_ws_clip_shifted);
    }
    void add(const char *name, void *p, size_t n) { rg_snap_add(&snap, name, p, n); }
    void cpp()
    {
        rg_snap_save(&snap);
        M.cpp[k.f]++;
        w_n = 0;
        w_mode = W_REC;
    }
    void rust()
    {
        w_mode = W_OFF;
        rg_snap_mid(&snap);
        w_pos = 0;
        w_bad = -1;
        w_mode = W_REPLAY;
    }
    void done()
    {
        w_mode = W_OFF;
        rg_snap_compare(&snap, &k, false);
        if (w_bad >= 0) {
            bool rec = w_bad < w_n && w_bad < W_MAX;
            rg_note(&k, " back-end call %d: rs %s cpp %s%s;", w_bad, k_names[w_bad_kind],
                    rec ? k_names[w_recs[w_bad].kind] : "none",
                    rec && w_recs[w_bad].kind == w_bad_kind ? " (other arguments or state)" : "");
        }
        rg_ck_i(&k, "back-end calls", w_pos, w_n);
        rg_snap_copy_in(&snap, snap.first);   // the game goes on with the C++'s state
        if (rg_end(&k))
            rg_log_diff(&k, "compared calls):%s", k.why);
    }
};

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)
// Runs the C++ alone for a nested call, and for a renderer other than OpenGL's slot (its calls are not recorded).
#define GUARD(id, call)                                                                                                \
    if (gr_screen.mode != GR_OPENGL)                                                                                   \
        TRACE_ONLY(id, call);                                                                                          \
    RG_NESTED(&M, id, call)
// The hottest functions: one outermost call in SAMPLE goes on to the comparison (counted per function, never by time).
enum { SAMPLE = 61 };
#define SAMPLED(id, call)                                                                                              \
    static unsigned sample_n;                                                                                          \
    if (M.depth || ++sample_n % SAMPLE) {                                                                              \
        M.cpp[id]++;                                                                                                   \
        return call;                                                                                                   \
    }
#define COMPARE_VOID(id, rs_call, cpp_call)                                                                            \
    GUARD(id, cpp_call);                                                                                               \
    g2_cmp cmp_(id);                                                                                                   \
    cmp_.cpp();                                                                                                        \
    cpp_call;                                                                                                          \
    cmp_.rust();                                                                                                       \
    rs_call;                                                                                                           \
    cmp_.done()
#define COMPARE_RET(T, ck, id, rs_call, cpp_call)                                                                      \
    GUARD(id, cpp_call);                                                                                               \
    g2_cmp cmp_(id);                                                                                                   \
    cmp_.cpp();                                                                                                        \
    T cpp_v = cpp_call;                                                                                                \
    cmp_.rust();                                                                                                       \
    T rs_v = rs_call;                                                                                                  \
    ck(&cmp_.k, "result", rs_v, cpp_v);                                                                                \
    cmp_.done();                                                                                                       \
    return cpp_v

// Trace-only.
void cmd_level_fog() { TRACE_ONLY(G2_CMD_LEVEL_FOG, cpp_cmd_level_fog()); }
void cmd_alpha_fog() { TRACE_ONLY(G2_CMD_ALPHA_FOG, cpp_cmd_alpha_fog()); }
void cmd_gr_show_stats() { TRACE_ONLY(G2_CMD_GR_SHOW_STATS, cpp_cmd_gr_show_stats()); }
void cmd_antialiasing() { TRACE_ONLY(G2_CMD_ANTIALIASING, cpp_cmd_antialiasing()); }
int gr_init(int w, int h, int mode, int window_mode, HWND hwnd, float far_z, bool vsync)
{
    read_fault();
    TRACE_ONLY(G2_INIT, cpp_gr_init(w, h, mode, window_mode, hwnd, far_z, vsync));
}
void gr_deactivate() { TRACE_ONLY(G2_DEACTIVATE, cpp_gr_deactivate()); }
void gr_close() { TRACE_ONLY(G2_CLOSE, cpp_gr_close()); }
void gr_flip() { TRACE_ONLY(G2_FLIP, cpp_gr_flip()); }
int gr_read_backbuffer(int x, int y, int w, int h, void *buf)
{
    TRACE_ONLY(G2_READ_BACKBUFFER, cpp_gr_read_backbuffer(x, y, w, h, buf));
}
void gr_close_fonts() { TRACE_ONLY(G2_CLOSE_FONTS, cpp_gr_close_fonts()); }
int gr_load_font(const char *name, int height2) { TRACE_ONLY(G2_LOAD_FONT, cpp_gr_load_font(name, height2)); }

// Compared.
void gr_check_dual_monitors() { COMPARE_VOID(G2_CHECK_DUAL_MONITORS, rs_gr2d_check_dual_monitors(), cpp_gr_check_dual_monitors()); }
void gr_set_vsync(bool on) { COMPARE_VOID(G2_SET_VSYNC, rs_gr2d_set_vsync(on), cpp_gr_set_vsync(on)); }
int gr_screen_width() { COMPARE_RET(int, rg_ck_i, G2_SCREEN_WIDTH, rs_gr2d_screen_width(), cpp_gr_screen_width()); }
int gr_screen_height() { COMPARE_RET(int, rg_ck_i, G2_SCREEN_HEIGHT, rs_gr2d_screen_height(), cpp_gr_screen_height()); }
void gr_fade_out(int ms) { COMPARE_VOID(G2_FADE_OUT, rs_gr2d_fade_out(ms), cpp_gr_fade_out(ms)); }
void gr_fade_in(int ms) { COMPARE_VOID(G2_FADE_IN, rs_gr2d_fade_in(ms), cpp_gr_fade_in(ms)); }
float gr_get_fade_level() { COMPARE_RET(float, rg_ck_f, G2_GET_FADE_LEVEL, rs_gr2d_get_fade_level(), cpp_gr_get_fade_level()); }
void gr_draw_fade() { COMPARE_VOID(G2_DRAW_FADE, rs_gr2d_draw_fade(), cpp_gr_draw_fade()); }
void Color::set(int r, int g, int b, int a)
{
    Color_gr2d_cpp *ref = RG_CPP_REF(Color_gr2d_cpp, this);
    GUARD(G2_COLOR_SET, ref->cpp_set(r, g, b, a));
    g2_cmp c(G2_COLOR_SET);
    c.add("color", this, sizeof *this);
    c.cpp();
    ref->cpp_set(r, g, b, a);
    c.rust();
    rs_gr2d_color_set(this, r, g, b, a);
    c.done();
}
void gr::set_clip(int x, int y, int w, int h) { COMPARE_VOID(G2_SET_CLIP, rs_gr2d_set_clip(x, y, w, h), gr::cpp_set_clip(x, y, w, h)); }
float gr_get_aspect() { COMPARE_RET(float, rg_ck_f, G2_GET_ASPECT, rs_gr2d_get_aspect(), cpp_gr_get_aspect()); }
void gr_get_clip(int *x, int *y, int *w, int *h)
{
    GUARD(G2_GET_CLIP, cpp_gr_get_clip(x, y, w, h));
    g2_cmp c(G2_GET_CLIP);
    int v[4] = { 0, 0, 0, 0 };
    c.cpp();
    cpp_gr_get_clip(x, y, w, h);
    c.rust();
    rs_gr2d_get_clip(&v[0], &v[1], &v[2], &v[3]);
    rg_ck_i(&c.k, "x", v[0], *x);
    rg_ck_i(&c.k, "y", v[1], *y);
    rg_ck_i(&c.k, "w", v[2], *w);
    rg_ck_i(&c.k, "h", v[3], *h);
    c.done();
}
void gr::reset_clip() { COMPARE_VOID(G2_RESET_CLIP, rs_gr2d_reset_clip(), gr::cpp_reset_clip()); }
void gr_clear() { COMPARE_VOID(G2_CLEAR, rs_gr2d_clear(), cpp_gr_clear()); }
void gr_page_in(int bm, int flags) { COMPARE_VOID(G2_PAGE_IN, rs_gr2d_page_in(bm, flags), cpp_gr_page_in(bm, flags)); }
void gr_zbuffer_clear(bool enable) { COMPARE_VOID(G2_ZBUFFER_CLEAR, rs_gr2d_zbuffer_clear(enable), cpp_gr_zbuffer_clear(enable)); }
void gr_set_gamma(float gamma)
{
    GUARD(G2_SET_GAMMA, cpp_gr_set_gamma(gamma));
    g2_cmp c(G2_SET_GAMMA);
    c.add("gr_gamma", &gr_gamma, sizeof gr_gamma);
    c.add("gr_gamma_percent", &gr_gamma_percent, sizeof gr_gamma_percent);
    c.add("gr_gamma_ramp", gr_gamma_ramp, sizeof gr_gamma_ramp);
    c.add("gr_color_gamma_lut", gr_color_gamma_lut, sizeof gr_color_gamma_lut);
    c.cpp();
    cpp_gr_set_gamma(gamma);
    c.rust();
    rs_gr2d_set_gamma(gamma);
    c.done();
}
void gr_set_color(int r, int g, int b, int a)
{
    SAMPLED(G2_SET_COLOR, cpp_gr_set_color(r, g, b, a));
    COMPARE_VOID(G2_SET_COLOR, rs_gr2d_set_color(r, g, b, a), cpp_gr_set_color(r, g, b, a));
}
void gr_set_color_ptr(Color *p) { COMPARE_VOID(G2_SET_COLOR_PTR, rs_gr2d_set_color_ptr(p), cpp_gr_set_color_ptr(p)); }
void gr_set_alpha(int a) { COMPARE_VOID(G2_SET_ALPHA, rs_gr2d_set_alpha(a), cpp_gr_set_alpha(a)); }
void gr_set_texture(int bm, int bm2)
{
    SAMPLED(G2_SET_TEXTURE, cpp_gr_set_texture(bm, bm2));
    COMPARE_VOID(G2_SET_TEXTURE, rs_gr2d_set_texture(bm, bm2), cpp_gr_set_texture(bm, bm2));
}
void gr_mark_texture_dirty(int bm) { COMPARE_VOID(G2_MARK_TEXTURE_DIRTY, rs_gr2d_mark_texture_dirty(bm), cpp_gr_mark_texture_dirty(bm)); }
void gr_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, gr::Mode mode)
{
    COMPARE_VOID(G2_BITMAP_EX, rs_gr2d_bitmap_ex(bm, x, y, w, h, sx, sy, bits_of(mode)),
                 cpp_gr_bitmap_ex(bm, x, y, w, h, sx, sy, mode));
}
void gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
{
    COMPARE_VOID(G2_BITMAP_STRETCHED, rs_gr2d_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, bits_of(mode)),
                 cpp_gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode));
}
void gr_bitmap(int bm, int x, int y, gr::Mode mode)
{
    COMPARE_VOID(G2_BITMAP, rs_gr2d_bitmap(bm, x, y, bits_of(mode)), cpp_gr_bitmap(bm, x, y, mode));
}
void gr_bitmap_float(int bm, float x, float y, float scale, float angle, gr::Mode mode)
{
    COMPARE_VOID(G2_BITMAP_FLOAT, rs_gr2d_bitmap_float(bm, x, y, scale, angle, bits_of(mode)),
                 cpp_gr_bitmap_float(bm, x, y, scale, angle, mode));
}
void gr_line(float x1, float y1, float x2, float y2, gr::Mode mode)
{
    COMPARE_VOID(G2_LINE, rs_gr2d_line(x1, y1, x2, y2, bits_of(mode)), cpp_gr_line(x1, y1, x2, y2, mode));
}
void gr_rect(int x, int y, int w, int h, gr::Mode mode, float z)
{
    COMPARE_VOID(G2_RECT, rs_gr2d_rect(x, y, w, h, bits_of(mode), z), cpp_gr_rect(x, y, w, h, mode, z));
}
bool gr_is_mode_supported(gr::Mode *mode)
{
    COMPARE_RET(bool, rg_ck_i, G2_IS_MODE_SUPPORTED, rs_gr2d_is_mode_supported(mode), cpp_gr_is_mode_supported(mode));
}
int gr_get_video_memory_mb()
{
    COMPARE_RET(int, rg_ck_i, G2_GET_VIDEO_MEMORY_MB, rs_gr2d_get_video_memory_mb(), cpp_gr_get_video_memory_mb());
}
void gr_tmapper(int nv, gr_vertex **verts, gr::Mode mode)
{
    COMPARE_VOID(G2_TMAPPER, rs_gr2d_tmapper(nv, verts, bits_of(mode)), cpp_gr_tmapper(nv, verts, mode));
}
void gr_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes)
{
    SAMPLED(G2_TMAPPER_MULTIPASS, cpp_gr_tmapper_multipass(nv, verts, npasses, passes));
    GUARD(G2_TMAPPER_MULTIPASS, cpp_gr_tmapper_multipass(nv, verts, npasses, passes));
    g2_cmp c(G2_TMAPPER_MULTIPASS);
    for (int i = 0; i < nv; i++)            // the passes write the vertices
        c.add("vertex", verts[i]->v, sizeof(gr_vertex));
    c.cpp();
    cpp_gr_tmapper_multipass(nv, verts, npasses, passes);
    c.rust();
    rs_gr2d_tmapper_multipass(nv, verts, npasses, passes);
    c.done();
}
void gr_noop_507d20(int flags)
{
    SAMPLED(G2_NOOP_507D20, cpp_gr_noop_507d20(flags));
    COMPARE_VOID(G2_NOOP_507D20, rs_gr2d_noop_507d20(flags), cpp_gr_noop_507d20(flags));
}
void gr_set_fog(bool enable, int r, int g, int b, float near_dist, float far_dist)
{
    COMPARE_VOID(G2_SET_FOG, rs_gr2d_set_fog(enable, r, g, b, near_dist, far_dist),
                 cpp_gr_set_fog(enable, r, g, b, near_dist, far_dist));
}
void gr_set_tint(bool enable, float r, float g, float b)
{
    SAMPLED(G2_SET_TINT, cpp_gr_set_tint(enable, r, g, b));
    COMPARE_VOID(G2_SET_TINT, rs_gr2d_set_tint(enable, r, g, b), cpp_gr_set_tint(enable, r, g, b));
}
void gr_tcache_flush() { COMPARE_VOID(G2_TCACHE_FLUSH, rs_gr2d_tcache_flush(), cpp_gr_tcache_flush()); }
void gr_tcache_free(int bm) { COMPARE_VOID(G2_TCACHE_FREE, rs_gr2d_tcache_free(bm), cpp_gr_tcache_free(bm)); }
float rgb_to_lightened_grey(float r, float g, float b)
{
    COMPARE_RET(float, rg_ck_f, G2_RGB_TO_LIGHTENED_GREY, rs_gr2d_rgb_to_lightened_grey(r, g, b),
                cpp_rgb_to_lightened_grey(r, g, b));
}
void gr_set_antialias(bool on) { COMPARE_VOID(G2_SET_ANTIALIAS, rs_gr2d_set_antialias(on), cpp_gr_set_antialias(on)); }
void gr_set_alpha_test(bool enable) { COMPARE_VOID(G2_SET_ALPHA_TEST, rs_gr2d_set_alpha_test(enable), cpp_gr_set_alpha_test(enable)); }

// The fonts.
int gr_font_is_whitespace(char c) { COMPARE_RET(int, rg_ck_i, G2_FONT_IS_WHITESPACE, rs_gr2d_font_is_whitespace(c), cpp_gr_font_is_whitespace(c)); }
int gr_font_is_space(char c) { COMPARE_RET(int, rg_ck_i, G2_FONT_IS_SPACE, rs_gr2d_font_is_space(c), cpp_gr_font_is_space(c)); }
int gr_font_french_punct(char c) { COMPARE_RET(int, rg_ck_i, G2_FONT_FRENCH_PUNCT, rs_gr2d_font_french_punct(c), cpp_gr_font_french_punct(c)); }
int gr_get_font_height(int font) { COMPARE_RET(int, rg_ck_i, G2_GET_FONT_HEIGHT, rs_gr2d_get_font_height(font), cpp_gr_get_font_height(font)); }
int gr_get_font_height2(int font) { COMPARE_RET(int, rg_ck_i, G2_GET_FONT_HEIGHT2, rs_gr2d_get_font_height2(font), cpp_gr_get_font_height2(font)); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    GUARD(G2_GET_STRING_SIZE, cpp_gr_get_string_size(out_w, out_h, s, len, font));
    g2_cmp c(G2_GET_STRING_SIZE);
    int w = 0, h = 0;
    c.cpp();
    cpp_gr_get_string_size(out_w, out_h, s, len, font);
    c.rust();
    rs_gr2d_get_string_size(&w, &h, s, len, font);
    rg_ck_i(&c.k, "w", w, *out_w);
    rg_ck_i(&c.k, "h", h, *out_h);
    c.done();
}
int gr_font_get_char(char ch, char next, int *width, int *spacing)
{
    SAMPLED(G2_FONT_GET_CHAR, cpp_gr_font_get_char(ch, next, width, spacing));
    GUARD(G2_FONT_GET_CHAR, cpp_gr_font_get_char(ch, next, width, spacing));
    g2_cmp c(G2_FONT_GET_CHAR);
    int w = 0, sp = 0;
    c.cpp();
    int v = cpp_gr_font_get_char(ch, next, width, spacing);
    c.rust();
    int r = rs_gr2d_font_get_char(ch, next, &w, &sp);
    rg_ck_i(&c.k, "result", r, v);
    rg_ck_i(&c.k, "width", w, *width);
    rg_ck_i(&c.k, "spacing", sp, *spacing);
    c.done();
    return v;
}
int gr_font_create(const char *name)
{
    int before = gr_num_fonts;
    M.cpp[G2_FONT_CREATE]++;
    int i = cpp_gr_font_create(name);
    if (i < before)
        return i;                                       // an already loaded font, or a file that did not load
    const Font *f = &gr_fonts[i];
    int cells = f->bm_width * f->bm_height;
    ushort *bits = (ushort *)malloc(cells * sizeof(ushort));
    int *xy = (int *)malloc((f->num_chars * 2 + 1) * sizeof(int));
    memcpy(bits, f->bm_bits, cells * sizeof(ushort));   // the cells no glyph covers are never written (kept as they are)
    for (int c = 0; c < f->num_chars; c++)              // each glyph's cells inverted, so the Rust must write them all
        for (int row = 0; row < f->height; row++)
            for (int col = 0; col < f->chars[c].width; col++) {
                int at = (f->char_y_coords[c] + row) * f->bm_width + f->char_x_coords[c] + col;
                bits[at] = (ushort)~f->bm_bits[at];
            }
    rg_check k;
    rg_begin(&k, &M, G2_FONT_CREATE);
    rs_gr2d_font_pack(f, bits, xy, xy + f->num_chars);
    for (int c = 0; c < cells && !k.n; c++)
        if (bits[c] != f->bm_bits[c])
            rg_note(&k, " pixel %d,%d rs %04x cpp %04x;", c % f->bm_width, c / f->bm_width, bits[c], f->bm_bits[c]);
    if (memcmp(xy, f->char_x_coords, f->num_chars * sizeof(int)) ||
        memcmp(xy + f->num_chars, f->char_y_coords, f->num_chars * sizeof(int)))
        rg_note(&k, " glyph coordinates;");
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s font %s", k.why, name);
    free(bits);
    free(xy);
    return i;
}
void gr_string(int x, int y, const char *s, int font, gr::Mode mode)
{
    COMPARE_VOID(G2_STRING, rs_gr2d_string(x, y, s, font, bits_of(mode)), cpp_gr_string(x, y, s, font, mode));
}
int gr_font_center_x(const char *s) { COMPARE_RET(int, rg_ck_i, G2_FONT_CENTER_X, rs_gr2d_font_center_x(s), cpp_gr_font_center_x(s)); }
char *gr_font_fit_string(int *split_at, char *s, int max_w, int font)
{
    GUARD(G2_FONT_FIT_STRING, cpp_gr_font_fit_string(split_at, s, max_w, font));
    g2_cmp c(G2_FONT_FIT_STRING);
    int at = 0;
    c.cpp();
    char *v = cpp_gr_font_fit_string(split_at, s, max_w, font);
    c.rust();
    char *r = rs_gr2d_font_fit_string(&at, s, max_w, font);
    rg_ck_p(&c.k, "result", r, v);
    rg_ck_i(&c.k, "split_at", at, *split_at);
    c.done();
    return v;
}
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    GUARD(G2_SPLIT_STR, cpp_gr_split_str(len_array, offset_array, s, max_w, max_lines, ignore_char, font));
    g2_cmp c(G2_SPLIT_STR);
    // max_lines entries; both sides also write -1 to the offset after the last line (one past them when all are used).
    c.add("len_array", len_array, max_lines > 0 ? max_lines * sizeof(int) : 0);
    c.add("offset_array", offset_array, max_lines > 0 ? max_lines * sizeof(int) : 0);
    c.cpp();
    int v = cpp_gr_split_str(len_array, offset_array, s, max_w, max_lines, ignore_char, font);
    c.rust();
    int r = rs_gr2d_split_str(len_array, offset_array, s, max_w, max_lines, ignore_char, font);
    rg_ck_i(&c.k, "result", r, v);
    c.done();
    return v;
}

#endif

#endif // RUST_GR2D
