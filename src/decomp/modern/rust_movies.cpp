// The Rust port, round 14 stage 2 (2026-12-22; src/rust/notes/movies_host.md): the glue of the movie host
// (src/rust/pathfinding/src/movies.rs: modern/bink.cpp's eight Bink calls and vsdk/unnamed_movie_0x5172f0.cpp's
// movie_play / movie_blit_frame) for tools/link-build.mjs --rust. Empty without RUST_HOST_MOVIES. Not original code.
//
// The Rust owns the public Bink names (host-cnames.md rule 1); each picks the side by [Debug] RustHost and calls the
// C++'s cpp_Bink* under 0. movie_play and movie_blit_frame keep their C++ names here, which pick the side the same way
// (the C++ unit's are cpp_movie_play / cpp_movie_blit_frame). Under RUST_HOST_MOVIES_RETIRED only the Rust is left.
//
// This file gives the Rust: the host's settings and log, and the game functions movie_play / movie_blit_frame call,
// by their C++ names (thin calls: every decision is the Rust's).
#if defined(RUST_HOST_MOVIES) && !defined(RUST_HOST_MOVIES_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <new>
#include <stddef.h>
#include <string.h>
#include "modern/modern.h"
#include "vsdk/os/os.h"
#include "vsdk/os/key.h"
#include "vsdk/os/movie.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/directx/d3d_min.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/glide/glide_min.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "summoner/summoner.h"
#ifdef FIXED_BUILD
#include "vsdk/bmpman/bmpman.h"
#endif

struct BINK;
#ifndef RUST_HOST_MOVIES_RETIRED
void cpp_movie_play(const char *filename);
int cpp_movie_blit_frame(BINK *bink);
#endif

extern "C" {
void rs_movie_play(const char *filename);
int rs_movie_blit_frame(void *bink);

// ---- the host ----
int mv_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
void mv_ini_str(const char *sec, const char *key, const char *def, char *out, int size) { modern_ini_str(sec, key, def, out, size); }
const char *mv_dir() { return modern_dir(); }
void mv_log(const char *s) { modern_log("%s", s); }

// ---- the game, for movie_play / movie_blit_frame ----
// The constants the Rust compares with (gr.h, bmpman.h, the unit's MOVIE_GL_*).
extern const int mv_consts[] = {
    GR_GLIDE, GR_DIRECT3D, GR_OPENGL, KEY_ESC,
#ifdef FIXED_BUILD
    1, BM_FORMAT_888,
#else
    0, 0,
#endif
    (int)sizeof(File), (int)alignof(File),
};
static_assert(sizeof(File) <= 0x10000 && alignof(File) <= 16, "movies.rs keeps the File in a 64 KiB, 16-aligned buffer");

#ifndef RUST_HOST_MOVIES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *mv_main_wnd() { return os_get_main_wnd(); }
void mv_make_movie_path(const char *filename, char *out) { file_make_path(path_movies, filename, out); }
#endif
void mv_file_construct(void *p) { new (p) File(); }
void mv_file_destruct(void *p) { ((File *)p)->~File(); }
#ifndef RUST_HOST_MOVIES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void mv_reset_clip() { gr::reset_clip(); }
void mv_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void mv_clear() { gr_clear(); }
void mv_flip() { gr_flip(); }
void mv_os_poll() { os_poll(); }
int mv_key_inkey() { return key_inkey(); }
#endif
int mv_gr_mode() { return gr_screen.mode; }
#ifndef RUST_HOST_MOVIES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int mv_screen_width() { return gr_screen_width(); }
int mv_screen_height() { return gr_screen_height(); }
#endif
int mv_gameseq_state() { return gameseq_state_cur; }

// Glide: grLfbLock (write only, back buffer, 565, upper left, no pixel pipeline) and its unlock.
int mv_glide_lock(void **dest, int *pitch)
{
    GrLfbInfo_t info;
    info.size = sizeof(info);
    if (!glide_grLfbLock(GR_LFB_WRITE_ONLY, GR_BUFFER_BACKBUFFER, 0 /* GR_LFBWRITEMODE_565 */, GR_ORIGIN_UPPER_LEFT, FXFALSE, &info))
        return 0;
    *pitch = info.strideInBytes;
    *dest = info.lfbPtr;
    return 1;
}
void mv_glide_unlock() { glide_grLfbUnlock(GR_LFB_WRITE_ONLY, GR_BUFFER_BACKBUFFER); }

// Direct3D: one surface description per movie_blit_frame (cleared by mv_d3d_begin), the lock and its retry by the Rust.
static DDSURFACEDESC2 mv_desc;
void mv_d3d_begin()
{
    memset(&mv_desc, 0, sizeof(mv_desc));
    mv_desc.dwSize = sizeof(mv_desc);
}
long mv_d3d_lock() { return (long)IDirectDrawSurface7_Lock(d3d_back_surface, NULL, &mv_desc, DDLOCK_WAIT | DDLOCK_WRITEONLY, NULL); }
void mv_d3d_restore() { IDirectDrawSurface7_Restore(d3d_back_surface); }
void mv_d3d_unlock() { IDirectDrawSurface7_Unlock(d3d_back_surface, NULL); }
extern const long mv_d3d_codes[] = { (long)DDERR_SURFACELOST, (long)DD_OK };
// The locked surface: its pointer, pitch and pixel format (flags, bits, the red and green masks; DDPF_RGB).
void mv_d3d_desc(void **dest, int *pitch, unsigned *pf)
{
    *dest = mv_desc.lpSurface;
    *pitch = mv_desc.lPitch;
    pf[0] = mv_desc.ddpfPixelFormat.dwFlags;
    pf[1] = mv_desc.ddpfPixelFormat.dwRGBBitCount;
    pf[2] = mv_desc.ddpfPixelFormat.dwRBitMask;
    pf[3] = mv_desc.ddpfPixelFormat.dwGBitMask;
    pf[4] = DDPF_RGB;
}

#ifdef FIXED_BUILD
// OpenGL: the movie bitmap (the game's operator new[] and bm_create, as the C++).
unsigned char *mv_new_pixels(size_t n) { return new unsigned char[n]; }
void mv_delete_pixels(unsigned char *p) { delete[] p; }
int mv_bm_create(int format, int w, int h, unsigned char *pixels) { return bm_create(format, w, h, pixels, NULL, -1); }
#ifndef RUST_HOST_MOVIES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void mv_bm_release(int bm) { bm_release(bm); }
void mv_mark_texture_dirty(int bm) { gr_mark_texture_dirty(bm); }
void mv_gr_bitmap_ui(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_mode_ui_bitmap); }
#endif
#else
unsigned char **mv_gl_pixels_ptr() { return NULL; }
int *mv_gl_bitmap_ptr() { return NULL; }
unsigned char *mv_new_pixels(size_t) { return NULL; }
void mv_delete_pixels(unsigned char *) {}
int mv_bm_create(int, int, int, unsigned char *) { return -1; }
void mv_bm_release(int) {}
void mv_mark_texture_dirty(int) {}
void mv_gr_bitmap_ui(int, int, int) {}
#endif
}   // extern "C"

// ---- the public C++ names: [Debug] RustHost picks the side ----
#ifdef RUST_HOST_MOVIES_RETIRED
void movie_play(const char *filename) { rs_movie_play(filename); }
int movie_blit_frame(BINK *bink) { return rs_movie_blit_frame(bink); }
#else
void movie_play(const char *filename)
{
    if (modern_rust_host())
        rs_movie_play(filename);
    else
        cpp_movie_play(filename);
}
int movie_blit_frame(BINK *bink) { return modern_rust_host() ? rs_movie_blit_frame(bink) : cpp_movie_blit_frame(bink); }
#endif

#endif   // RUST_HOST_MOVIES
