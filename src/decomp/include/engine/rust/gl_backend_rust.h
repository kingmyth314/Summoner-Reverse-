// engine/rust/gl_backend_rust.h - the Rust port, round 11, module gl_backend (docs/future/rust-port.md,
// src/rust/notes/gl_backend.md, 2026-12-19): the OpenGL back end (vsdk/gr_opengl.cpp) also written in Rust
// (src/rust/pathfinding/src/gl_backend.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_GL_BACKEND (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_GL_BACKEND the unit defines GL_BACKEND_UNIT and includes this header after its other includes: the 44 ported
// functions become cpp_<name> there, definitions and calls alike, so the C++ reference calls only C++; their public
// names (<name>_gl for the entry points, modern/gl_redirect.h) are defined by modern/rust_gl_backend.cpp. The unit's data
// and the functions left in C++ keep their names.
// Check build: the unit's calls out of the module that must not run twice (the bitmap lock, the swap) go to
// gl_backend_w_*, which record them.
#ifndef ENGINE_RUST_GL_BACKEND_RUST_H
#define ENGINE_RUST_GL_BACKEND_RUST_H

#include <stddef.h>
#include <windows.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/opengl/gr_opengl.h"

#ifdef _WIN64
// The layouts the Rust mirrors (gl_backend.rs asserts the same numbers).
static_assert(sizeof(gr__Screen) == 0xa8 && offsetof(gr__Screen, max_h) == 8 && offsetof(gr__Screen, window_mode) == 0x10
              && offsetof(gr__Screen, offset_x) == 0x2c && offsetof(gr__Screen, max_bitmap_w) == 0x3c
              && offsetof(gr__Screen, clip_bottom) == 0x50 && offsetof(gr__Screen, current_color) == 0x54
              && offsetof(gr__Screen, current_bitmap) == 0x58 && offsetof(gr__Screen, fog_enabled) == 0x60
              && offsetof(gr__Screen, fog_color) == 0x61 && offsetof(gr__Screen, fog_near) == 0x68
              && offsetof(gr__Screen, tint_enabled) == 0x90 && offsetof(gr__Screen, tint_r) == 0x94, "gl_backend_rust: gr__Screen");
static_assert(sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, sx) == 0xc && offsetof(gr_vertex, _unk1a) == 0x1a
              && offsetof(gr_vertex, u) == 0x1c && offsetof(gr_vertex, r) == 0x2c, "gl_backend_rust: gr_vertex");
static_assert(sizeof(gl_tcache_entry) == 0x1c && offsetof(gl_tcache_entry, dirty) == 0x18 && sizeof(gr::Mode) == 4,
              "gl_backend_rust: gl_tcache_entry, gr::Mode");
#endif

// ---- The C++ reference bodies (vsdk/gr_opengl.cpp compiled with RUST_GL_BACKEND) ---------------------------------------

void cpp_gl_convert_a8_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_565_to_rgb888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_888_to_rgb888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_4444_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_1555_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_8888_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_4444_to_rgba4444(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_1555_to_rgba5551(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_888_to_rgba5551(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void cpp_gl_convert_8888_to_rgba4444(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
ubyte *cpp_gl_build_mipmaps(int format, int levels, int w, int h, ubyte *src, ubyte *dst);
void cpp_gr_opengl_tcache_close_gl();
void cpp_gr_opengl_texture_init_gl();
void cpp_gr_opengl_delete_texture(gl_tcache_entry *e);
void cpp_gr_opengl_tcache_flush_gl();
void cpp_gr_opengl_tcache_frame_gl();
void cpp_gr_opengl_create_texture(int bm, gl_tcache_entry *e, int update, int unused);
int cpp_gr_opengl_tcache_set_gl(int bm, float *u_scale, float *v_scale, int stage);
void cpp_gr_opengl_mark_texture_dirty_gl(int bm);
void cpp_gr_opengl_tcache_free_gl(int bm);
gr::Mode *cpp_gr_opengl_get_current_mode_gl();
void cpp_gr_opengl_set_mode_gl(gr::Mode mode);
void cpp_gr_opengl_page_in_gl(int bm, int stage);
void cpp_gr_opengl_set_bitmap_gl(gr::Mode mode, int bm, int stage);
void cpp_gl_init_multitexture();
bool cpp_gl_extension_supported(const char *name, const char *extensions);
void cpp_gr_opengl_init_context_gl(HWND hwnd);
void cpp_gr_opengl_init_gl(HWND hwnd);
void cpp_gr_opengl_close_gl();
void cpp_gr_opengl_flip_gl();
void cpp_gr_opengl_clear_gl();
void cpp_gr_opengl_zbuffer_clear_gl();
void cpp_gr_opengl_set_viewport_gl();
void cpp_gr_opengl_apply_tint_gl(ubyte *rgb);
void cpp_gr_opengl_bitmap_gl(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode);
void cpp_gr_opengl_set_color_gl();
void cpp_gr_opengl_line_gl(float x1, float y1, float x2, float y2, gr::Mode mode);
void cpp_gr_opengl_line_3d_gl(gr_vertex *v1, gr_vertex *v2, gr::Mode mode);
void cpp_gl_setup_multitexture_state();
void cpp_gr_opengl_tmapper_gl(int nv, gr_vertex **verts, gr::Mode mode);
int cpp_gr_opengl_read_backbuffer_gl(int x, int y, int w, int h, ubyte *buf);
void cpp_gr_opengl_set_fog_gl(int set_range);
void cpp_gr_opengl_set_antialias_gl(bool on);
void cpp_clamp_ubyte(ubyte *v, ubyte lo, ubyte hi);

// ---- The counters' slots (the order of gl_backend.rs's C_* / E_* constants) ---------------------------------------------

enum {
    GB_CONVERT_A8_RGBA8888, GB_CONVERT_565_RGB888, GB_CONVERT_888_RGB888, GB_CONVERT_4444_RGBA8888,
    GB_CONVERT_1555_RGBA8888, GB_CONVERT_8888_RGBA8888, GB_CONVERT_4444_RGBA4444, GB_CONVERT_1555_RGBA5551,
    GB_CONVERT_888_RGBA5551, GB_CONVERT_8888_RGBA4444, GB_BUILD_MIPMAPS, GB_TCACHE_CLOSE, GB_TEXTURE_INIT,
    GB_DELETE_TEXTURE, GB_TCACHE_FLUSH, GB_TCACHE_FRAME, GB_CREATE_TEXTURE, GB_TCACHE_SET, GB_MARK_TEXTURE_DIRTY,
    GB_TCACHE_FREE, GB_GET_CURRENT_MODE, GB_SET_MODE, GB_PAGE_IN, GB_SET_BITMAP, GB_INIT_MULTITEXTURE,
    GB_EXTENSION_SUPPORTED, GB_INIT_CONTEXT, GB_INIT, GB_CLOSE, GB_FLIP, GB_CLEAR, GB_ZBUFFER_CLEAR, GB_SET_VIEWPORT,
    GB_APPLY_TINT, GB_BITMAP, GB_SET_COLOR, GB_LINE, GB_LINE_3D, GB_SETUP_MULTITEXTURE_STATE, GB_TMAPPER,
    GB_READ_BACKBUFFER, GB_SET_FOG, GB_SET_ANTIALIAS, GB_CLAMP_UBYTE,
    GB_COUNT,
    GBE_TMAPPER_OVERFLOW = GB_COUNT, GBE_PACKED, GBE_NO_CONVERTER, GB_SLOTS
};

// ---- The Rust's exports -------------------------------------------------------------------------------------------------

extern "C" {
extern unsigned long long rs_gl_backend_counters[GB_SLOTS];
extern int rs_gl_backend_fault;
void rs_gl_backend_a8_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_565_to_rgb888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_888_to_rgb888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_4444_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_1555_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_8888_to_rgba8888(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_4444_to_rgba4444(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_1555_to_rgba5551(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_888_to_rgba5551(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
void rs_gl_backend_8888_to_rgba4444(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst);
ubyte *rs_gl_backend_build_mipmaps(int format, int levels, int w, int h, ubyte *src, ubyte *dst);
void rs_gl_backend_tcache_close();
void rs_gl_backend_texture_init();
void rs_gl_backend_delete_texture(gl_tcache_entry *e);
void rs_gl_backend_tcache_flush();
void rs_gl_backend_tcache_frame();
void rs_gl_backend_create_texture(int bm, gl_tcache_entry *e, int update, int unused);
int rs_gl_backend_tcache_set(int bm, float *u_scale, float *v_scale, int stage);
void rs_gl_backend_mark_texture_dirty(int bm);
void rs_gl_backend_tcache_free(int bm);
gr::Mode *rs_gl_backend_get_current_mode();
void rs_gl_backend_set_mode(unsigned mode);
void rs_gl_backend_page_in(int bm, int stage);
void rs_gl_backend_set_bitmap(unsigned mode, int bm, int stage);
void rs_gl_backend_init_multitexture();
bool rs_gl_backend_extension_supported(const char *name, const char *extensions);
void rs_gl_backend_init_context(HWND hwnd);
void rs_gl_backend_init(HWND hwnd);
void rs_gl_backend_close();
void rs_gl_backend_flip();
void rs_gl_backend_clear();
void rs_gl_backend_zbuffer_clear();
void rs_gl_backend_set_viewport();
void rs_gl_backend_apply_tint(ubyte *rgb);
void rs_gl_backend_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode);
void rs_gl_backend_set_color();
void rs_gl_backend_line(float x1, float y1, float x2, float y2, unsigned mode);
void rs_gl_backend_line_3d(gr_vertex *v1, gr_vertex *v2, unsigned mode);
void rs_gl_backend_setup_multitexture_state();
void rs_gl_backend_tmapper(int nv, gr_vertex **verts, unsigned mode);
int rs_gl_backend_read_backbuffer(int x, int y, int w, int h, ubyte *buf);
void rs_gl_backend_set_fog(int set_range);
void rs_gl_backend_set_antialias(bool on);
void rs_gl_backend_clamp_ubyte(ubyte *v, ubyte lo, ubyte hi);
}

// ---- The recorded calls out of the module (modern/rust_gl_backend.cpp, check build) ---------------------------------------

int gl_backend_w_bm_lock(int bm, ubyte **data, ubyte **palette);
void gl_backend_w_bm_unlock(int bm);
void gl_backend_w_swap_buffers(HDC dc);

#ifdef GL_BACKEND_UNIT
#define gl_convert_a8_to_rgba8888 cpp_gl_convert_a8_to_rgba8888
#define gl_convert_565_to_rgb888 cpp_gl_convert_565_to_rgb888
#define gl_convert_888_to_rgb888 cpp_gl_convert_888_to_rgb888
#define gl_convert_4444_to_rgba8888 cpp_gl_convert_4444_to_rgba8888
#define gl_convert_1555_to_rgba8888 cpp_gl_convert_1555_to_rgba8888
#define gl_convert_8888_to_rgba8888 cpp_gl_convert_8888_to_rgba8888
#define gl_convert_4444_to_rgba4444 cpp_gl_convert_4444_to_rgba4444
#define gl_convert_1555_to_rgba5551 cpp_gl_convert_1555_to_rgba5551
#define gl_convert_888_to_rgba5551 cpp_gl_convert_888_to_rgba5551
#define gl_convert_8888_to_rgba4444 cpp_gl_convert_8888_to_rgba4444
#define gl_build_mipmaps cpp_gl_build_mipmaps
#define gr_opengl_tcache_close_gl cpp_gr_opengl_tcache_close_gl
#define gr_opengl_texture_init_gl cpp_gr_opengl_texture_init_gl
#define gr_opengl_delete_texture cpp_gr_opengl_delete_texture
#define gr_opengl_tcache_flush_gl cpp_gr_opengl_tcache_flush_gl
#define gr_opengl_tcache_frame_gl cpp_gr_opengl_tcache_frame_gl
#define gr_opengl_create_texture cpp_gr_opengl_create_texture
#define gr_opengl_tcache_set_gl cpp_gr_opengl_tcache_set_gl
#define gr_opengl_mark_texture_dirty_gl cpp_gr_opengl_mark_texture_dirty_gl
#define gr_opengl_tcache_free_gl cpp_gr_opengl_tcache_free_gl
#define gr_opengl_get_current_mode_gl cpp_gr_opengl_get_current_mode_gl
#define gr_opengl_set_mode_gl cpp_gr_opengl_set_mode_gl
#define gr_opengl_page_in_gl cpp_gr_opengl_page_in_gl
#define gr_opengl_set_bitmap_gl cpp_gr_opengl_set_bitmap_gl
#define gl_init_multitexture cpp_gl_init_multitexture
#define gl_extension_supported cpp_gl_extension_supported
#define gr_opengl_init_context_gl cpp_gr_opengl_init_context_gl
#define gr_opengl_init_gl cpp_gr_opengl_init_gl
#define gr_opengl_close_gl cpp_gr_opengl_close_gl
#define gr_opengl_flip_gl cpp_gr_opengl_flip_gl
#define gr_opengl_clear_gl cpp_gr_opengl_clear_gl
#define gr_opengl_zbuffer_clear_gl cpp_gr_opengl_zbuffer_clear_gl
#define gr_opengl_set_viewport_gl cpp_gr_opengl_set_viewport_gl
#define gr_opengl_apply_tint_gl cpp_gr_opengl_apply_tint_gl
#define gr_opengl_bitmap_gl cpp_gr_opengl_bitmap_gl
#define gr_opengl_set_color_gl cpp_gr_opengl_set_color_gl
#define gr_opengl_line_gl cpp_gr_opengl_line_gl
#define gr_opengl_line_3d_gl cpp_gr_opengl_line_3d_gl
#define gl_setup_multitexture_state cpp_gl_setup_multitexture_state
#define gr_opengl_tmapper_gl cpp_gr_opengl_tmapper_gl
#define gr_opengl_read_backbuffer_gl cpp_gr_opengl_read_backbuffer_gl
#define gr_opengl_set_fog_gl cpp_gr_opengl_set_fog_gl
#define gr_opengl_set_antialias_gl cpp_gr_opengl_set_antialias_gl
#define clamp_ubyte cpp_clamp_ubyte
#ifdef RUST_GL_BACKEND_CHECK
#define bm_lock gl_backend_w_bm_lock
#define bm_unlock gl_backend_w_bm_unlock
#undef SwapBuffers
#define SwapBuffers gl_backend_w_swap_buffers
#endif
#endif // GL_BACKEND_UNIT

#endif
