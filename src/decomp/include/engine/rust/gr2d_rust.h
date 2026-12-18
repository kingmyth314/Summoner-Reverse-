// engine/rust/gr2d_rust.h - the Rust port, round 10, module gr2d (docs/future/rust-port.md, src/rust/notes/gr2d.md,
// 2026-12-18): the 2D drawing layer (vsdk/gr.cpp) and the fonts (vsdk/gr_font.cpp) also written in Rust
// (src/rust/pathfinding/src/gr2d.rs), for the 64-bit player build only. Not original source. Used only with RUST_GR2D
// (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_GR2D each of the 63 ported functions sits in a window that renames its definition to cpp_<name> (Color::set
// becomes Color_gr2d_cpp::cpp_set); the calls inside the bodies keep the public names, which modern/rust_gr2d.cpp
// defines. The units' data stays C++'s. What the Rust calls in other C++ goes through the glue's shims gr2d_cb_*.
// Check build: gr.cpp's calls into the OpenGL back end go to gr2d_w_* (below, GR2D_UNIT only), which record them.
#ifndef ENGINE_RUST_GR2D_RUST_H
#define ENGINE_RUST_GR2D_RUST_H

#include <stddef.h>
#include <windows.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"

#ifdef _WIN64
// The layouts the Rust mirrors (gr2d.rs asserts the same numbers).
static_assert(sizeof(gr__Screen) == 0xa8 && offsetof(gr__Screen, aspect) == 0x18 && offsetof(gr__Screen, offset_x) == 0x2c
              && offsetof(gr__Screen, clip_left) == 0x44 && offsetof(gr__Screen, current_color) == 0x54
              && offsetof(gr__Screen, fog_color) == 0x61 && offsetof(gr__Screen, fog_near) == 0x68
              && offsetof(gr__Screen, tint_enabled) == 0x90 && offsetof(gr__Screen, vsync) == 0xa0, "gr2d_rust: gr__Screen");
static_assert(sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, sx) == 0xc && offsetof(gr_vertex, _unk1a) == 0x1a
              && offsetof(gr_vertex, u) == 0x1c && offsetof(gr_vertex, r) == 0x2c, "gr2d_rust: gr_vertex");
static_assert(sizeof(gr_tmapper_pass) == 0x14 && offsetof(gr_tmapper_pass, r) == 0xd && offsetof(gr_tmapper_pass, a) == 0x10,
              "gr2d_rust: gr_tmapper_pass");
static_assert(sizeof(gr_pass_vertex_data) == 12 && offsetof(gr_multipass_vertex, pass) == 8, "gr2d_rust: gr_multipass_vertex");
static_assert(sizeof(Font) == 0x90 && offsetof(Font, kern_data) == 0x48 && offsetof(Font, bm_handle) == 0x68
              && offsetof(Font, char_x_coords) == 0x78, "gr2d_rust: Font");
static_assert(sizeof(FontCharInfo) == 0x10 && sizeof(Color) == 4 && sizeof(gr::Mode) == 4 && sizeof(RECT) == 16,
              "gr2d_rust: FontCharInfo, Color, Mode, RECT");
#endif

// ---- The C++ reference bodies (the units compiled with RUST_GR2D) -----------------------------------------------------

struct Color_gr2d_cpp : Color {
    void cpp_set(int r, int g, int b, int a);
};
namespace gr {
void cpp_set_clip(int x, int y, int w, int h);
void cpp_reset_clip();
}
void cpp_cmd_level_fog();
void cpp_cmd_alpha_fog();
void cpp_cmd_gr_show_stats();
void cpp_cmd_antialiasing();
int cpp_gr_init(int w, int h, int mode, int window_mode, HWND hwnd, float far_z, bool vsync);
void cpp_gr_check_dual_monitors();
void cpp_gr_set_vsync(bool on);
int cpp_gr_screen_width();
int cpp_gr_screen_height();
void cpp_gr_deactivate();
void cpp_gr_fade_out(int ms);
void cpp_gr_fade_in(int ms);
float cpp_gr_get_fade_level();
void cpp_gr_draw_fade();
void cpp_gr_close();
float cpp_gr_get_aspect();
void cpp_gr_get_clip(int *x, int *y, int *w, int *h);
void cpp_gr_clear();
void cpp_gr_page_in(int bm, int flags);
void cpp_gr_flip();
void cpp_gr_zbuffer_clear(bool enable);
void cpp_gr_set_gamma(float gamma);
void cpp_gr_set_color(int r, int g, int b, int a);
void cpp_gr_set_color_ptr(Color *c);
void cpp_gr_set_alpha(int a);
void cpp_gr_set_texture(int bm, int bm2);
void cpp_gr_mark_texture_dirty(int bm);
void cpp_gr_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, gr::Mode mode);
void cpp_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode);
void cpp_gr_bitmap(int bm, int x, int y, gr::Mode mode);
void cpp_gr_bitmap_float(int bm, float x, float y, float scale, float angle, gr::Mode mode);
void cpp_gr_line(float x1, float y1, float x2, float y2, gr::Mode mode);
void cpp_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z);
bool cpp_gr_is_mode_supported(gr::Mode *mode);
int cpp_gr_get_video_memory_mb();
void cpp_gr_tmapper(int nv, gr_vertex **verts, gr::Mode mode);
void cpp_gr_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes);
void cpp_gr_noop_507d20(int flags);
int cpp_gr_read_backbuffer(int x, int y, int w, int h, void *buf);
void cpp_gr_set_fog(bool enable, int r, int g, int b, float near_dist, float far_dist);
void cpp_gr_set_tint(bool enable, float r, float g, float b);
void cpp_gr_tcache_flush();
void cpp_gr_tcache_free(int bm);
float cpp_rgb_to_lightened_grey(float r, float g, float b);
void cpp_gr_set_antialias(bool on);
void cpp_gr_set_alpha_test(bool enable);
void cpp_gr_close_fonts();
int cpp_gr_font_is_whitespace(char c);
int cpp_gr_font_is_space(char c);
int cpp_gr_font_french_punct(char c);
int cpp_gr_get_font_height(int font);
int cpp_gr_get_font_height2(int font);
void cpp_gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font);
int cpp_gr_font_get_char(char c, char next, int *width, int *spacing);
int cpp_gr_load_font(const char *name, int height2);
int cpp_gr_font_create(const char *name);
void cpp_gr_string(int x, int y, const char *s, int font, gr::Mode mode);
int cpp_gr_font_center_x(const char *s);
char *cpp_gr_font_fit_string(int *split_at, char *s, int max_w, int font);
int cpp_gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font);

// ---- The counters' slots (the order of gr2d.rs's C_* / E_* constants) -------------------------------------------------

enum {
    G2_CMD_LEVEL_FOG, G2_CMD_ALPHA_FOG, G2_CMD_GR_SHOW_STATS, G2_CMD_ANTIALIASING, G2_INIT, G2_CHECK_DUAL_MONITORS,
    G2_SET_VSYNC, G2_SCREEN_WIDTH, G2_SCREEN_HEIGHT, G2_DEACTIVATE, G2_FADE_OUT, G2_FADE_IN, G2_GET_FADE_LEVEL,
    G2_DRAW_FADE, G2_CLOSE, G2_COLOR_SET, G2_SET_CLIP, G2_GET_ASPECT, G2_GET_CLIP, G2_RESET_CLIP, G2_CLEAR, G2_PAGE_IN,
    G2_FLIP, G2_ZBUFFER_CLEAR, G2_SET_GAMMA, G2_SET_COLOR, G2_SET_COLOR_PTR, G2_SET_ALPHA, G2_SET_TEXTURE,
    G2_MARK_TEXTURE_DIRTY, G2_BITMAP_EX, G2_BITMAP_STRETCHED, G2_BITMAP, G2_BITMAP_FLOAT, G2_LINE, G2_RECT,
    G2_IS_MODE_SUPPORTED, G2_GET_VIDEO_MEMORY_MB, G2_TMAPPER, G2_TMAPPER_MULTIPASS, G2_NOOP_507D20, G2_READ_BACKBUFFER,
    G2_SET_FOG, G2_SET_TINT, G2_TCACHE_FLUSH, G2_TCACHE_FREE, G2_RGB_TO_LIGHTENED_GREY, G2_SET_ANTIALIAS,
    G2_SET_ALPHA_TEST, G2_CLOSE_FONTS, G2_FONT_IS_WHITESPACE, G2_FONT_IS_SPACE, G2_FONT_FRENCH_PUNCT, G2_GET_FONT_HEIGHT,
    G2_GET_FONT_HEIGHT2, G2_GET_STRING_SIZE, G2_FONT_GET_CHAR, G2_LOAD_FONT, G2_FONT_CREATE, G2_STRING, G2_FONT_CENTER_X,
    G2_FONT_FIT_STRING, G2_SPLIT_STR,
    G2_COUNT,
    G2E_SPLIT_OVERFLOW = G2_COUNT, G2E_MULTIPASS_OVERFLOW, G2_SLOTS
};

// ---- The Rust's exports -------------------------------------------------------------------------------------------------

extern "C" {
extern unsigned long long rs_gr2d_counters[G2_SLOTS];
extern int rs_gr2d_fault;
void rs_gr2d_cmd_level_fog();
void rs_gr2d_cmd_alpha_fog();
void rs_gr2d_cmd_gr_show_stats();
void rs_gr2d_cmd_antialiasing();
int rs_gr2d_init(int w, int h, int mode, int window_mode, HWND hwnd, float far_z, bool vsync);
void rs_gr2d_check_dual_monitors();
void rs_gr2d_set_vsync(bool on);
int rs_gr2d_screen_width();
int rs_gr2d_screen_height();
void rs_gr2d_deactivate();
void rs_gr2d_fade_out(int ms);
void rs_gr2d_fade_in(int ms);
float rs_gr2d_get_fade_level();
void rs_gr2d_draw_fade();
void rs_gr2d_close();
void rs_gr2d_color_set(Color *c, int r, int g, int b, int a);
void rs_gr2d_set_clip(int x, int y, int w, int h);
float rs_gr2d_get_aspect();
void rs_gr2d_get_clip(int *x, int *y, int *w, int *h);
void rs_gr2d_reset_clip();
void rs_gr2d_clear();
void rs_gr2d_page_in(int bm, int flags);
void rs_gr2d_flip();
void rs_gr2d_zbuffer_clear(bool enable);
void rs_gr2d_set_gamma(float gamma);
void rs_gr2d_set_color(int r, int g, int b, int a);
void rs_gr2d_set_color_ptr(Color *c);
void rs_gr2d_set_alpha(int a);
void rs_gr2d_set_texture(int bm, int bm2);
void rs_gr2d_mark_texture_dirty(int bm);
void rs_gr2d_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, unsigned mode);
void rs_gr2d_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode);
void rs_gr2d_bitmap(int bm, int x, int y, unsigned mode);
void rs_gr2d_bitmap_float(int bm, float x, float y, float scale, float angle, unsigned mode);
void rs_gr2d_line(float x1, float y1, float x2, float y2, unsigned mode);
void rs_gr2d_rect(int x, int y, int w, int h, unsigned mode, float z);
bool rs_gr2d_is_mode_supported(gr::Mode *mode);
int rs_gr2d_get_video_memory_mb();
void rs_gr2d_tmapper(int nv, gr_vertex **verts, unsigned mode);
void rs_gr2d_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes);
void rs_gr2d_noop_507d20(int flags);
int rs_gr2d_read_backbuffer(int x, int y, int w, int h, void *buf);
void rs_gr2d_set_fog(bool enable, int r, int g, int b, float near_dist, float far_dist);
void rs_gr2d_set_tint(bool enable, float r, float g, float b);
void rs_gr2d_tcache_flush();
void rs_gr2d_tcache_free(int bm);
float rs_gr2d_rgb_to_lightened_grey(float r, float g, float b);
void rs_gr2d_set_antialias(bool on);
void rs_gr2d_set_alpha_test(bool enable);
void rs_gr2d_close_fonts();
int rs_gr2d_font_is_whitespace(char c);
int rs_gr2d_font_is_space(char c);
int rs_gr2d_font_french_punct(char c);
int rs_gr2d_get_font_height(int font);
int rs_gr2d_get_font_height2(int font);
void rs_gr2d_get_string_size(int *out_w, int *out_h, const char *s, int len, int font);
int rs_gr2d_font_get_char(char c, char next, int *width, int *spacing);
int rs_gr2d_load_font(const char *name, int height2);
int rs_gr2d_font_create(const char *name);
void rs_gr2d_font_pack(const Font *f, ushort *bits, int *xs, int *ys);   // gr_font_create's packing loop alone
void rs_gr2d_string(int x, int y, const char *s, int font, unsigned mode);
int rs_gr2d_font_center_x(const char *s);
char *rs_gr2d_font_fit_string(int *split_at, char *s, int max_w, int font);
int rs_gr2d_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font);
}

// ---- The recorded back-end calls (modern/rust_gr2d.cpp, check build) ------------------------------------------------------

void gr2d_w_clear();
void gr2d_w_zbuffer_clear();
void gr2d_w_set_viewport();
void gr2d_w_set_color();
void gr2d_w_page_in(int bm, int stage);
void gr2d_w_mark_texture_dirty(int bm);
void gr2d_w_tcache_flush();
void gr2d_w_tcache_free(int bm);
void gr2d_w_set_fog(int set_range);
void gr2d_w_set_antialias(bool on);
void gr2d_w_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode);
void gr2d_w_line(float x1, float y1, float x2, float y2, gr::Mode mode);
void gr2d_w_tmapper(int nv, gr_vertex **verts, gr::Mode mode);
#if defined(GR2D_UNIT) && defined(RUST_GR2D_CHECK)
#define gr_opengl_clear gr2d_w_clear
#define gr_opengl_zbuffer_clear gr2d_w_zbuffer_clear
#define gr_opengl_set_viewport gr2d_w_set_viewport
#define gr_opengl_set_color gr2d_w_set_color
#define gr_opengl_page_in gr2d_w_page_in
#define gr_opengl_mark_texture_dirty gr2d_w_mark_texture_dirty
#define gr_opengl_tcache_flush gr2d_w_tcache_flush
#define gr_opengl_tcache_free gr2d_w_tcache_free
#define gr_opengl_set_fog gr2d_w_set_fog
#define gr_opengl_set_antialias gr2d_w_set_antialias
#define gr_opengl_bitmap gr2d_w_bitmap
#define gr_opengl_line gr2d_w_line
#define gr_opengl_tmapper gr2d_w_tmapper
#endif

#endif
