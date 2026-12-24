// unnamed_movie_0x5172f0.cpp - Sum.exe v1.40, code 0x5172f0-0x517583: Bink movie playback (module "-" in
// sum.symbols). Written from the Sum.exe disassembly (tools/asm.mjs; the Bink entry points from the import
// table, binkw32.dll 0x57e488-0x57e4a4). Target: VC++ 6.0 (cl 12.00.8966), /O2 /GX. Confidence per function:
// exact = expect identical code, likely = same semantics, small layout risk, unsure = the source shape is a
// guess.
//
// File name not known (no path string, no strings.tbl block), so a placeholder; the header is
// vsdk/os/movie.h (directory guessed by an earlier pilot). The unit lies between parse.cpp (its last RET
// 0x5172eb) and the network code (0x517590); its one global, movie_bink_handle 0x26b63e4, follows parse.cpp's
// .bss. movie_play shows vlogo.bik / eaxlogo.bik at start-up and the credits movies.
//
// Bink (RAD Game Tools, bink.h of 1999-2000): only the five frame fields the code reads are declared; the
// entry points are __stdcall (_BinkOpen@8 ...).

#include <stddef.h>
#include <string.h>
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

// ---- the Bink API (binkw32.dll) -------------------------------------------------------------------------
struct BINK {
    unsigned int Width;                  // +0x00
    unsigned int Height;                 // +0x04
    unsigned int Frames;                 // +0x08
    unsigned int FrameNum;               // +0x0c the current frame, 1-based
};
typedef BINK *HBINK;
typedef void *(__stdcall *BINKSNDSYSOPEN)(unsigned int param);

#define BINKSURFACE565   0x0000000a
#define BINKCOPYALL      0x80000000

extern "C" {
__declspec(dllimport) HBINK __stdcall BinkOpen(const char *name, unsigned int flags);                     // 0x57e488
__declspec(dllimport) void __stdcall BinkClose(HBINK bink);                                                // 0x57e48c
__declspec(dllimport) int __stdcall BinkCopyToBuffer(HBINK bink, void *dest, int destpitch, unsigned int destheight,
                               unsigned int destx, unsigned int desty, unsigned int flags);   // 0x57e490
__declspec(dllimport) void __stdcall BinkNextFrame(HBINK bink);                                            // 0x57e494
__declspec(dllimport) void *__stdcall BinkOpenDirectSound(unsigned int param);                             // 0x57e498
__declspec(dllimport) int __stdcall BinkSetSoundSystem(BINKSNDSYSOPEN open, unsigned int param);           // 0x57e49c
__declspec(dllimport) int __stdcall BinkWait(HBINK bink);                                                  // 0x57e4a0
__declspec(dllimport) int __stdcall BinkDoFrame(HBINK bink);                                               // 0x57e4a4
}

#define GR_LFBWRITEMODE_565   0                      // Glide 2 GrLfbWriteMode_t

#ifdef RUST_HOST_MOVIES
// Round 14 stage 2 (movies, src/rust/notes/movies_host.md): the Rust host's movie_play / movie_blit_frame
// (src/rust/pathfinding/src/movies.rs); these two are the C++ reference, cpp_*, which the glue (modern/rust_movies.cpp)
// calls under [Debug] RustHost=0. Under RUST_HOST_MOVIES_RETIRED (link-build --retire movies) the functions are compiled
// out and only the data stays.
#define movie_play cpp_movie_play
#define movie_blit_frame cpp_movie_blit_frame
#endif

int movie_blit_frame(HBINK bink);

// ---- .bss ----------------------------------------------------------------------------------------------
#ifdef RUST_DATA_GR_AUTO   // data-to-rust
extern HBINK movie_bink_handle;
#else
HBINK movie_bink_handle;                             // 0x26b63e4
#endif   // data-to-rust

#if defined(RUST_HOST_MOVIES) && !defined(RUST_HOST_MOVIES_RETIRED)
// The Rust host's view of this unit's data (movie_gl_pixels and movie_gl_bitmap are file statics).
extern "C" void **mv_bink_handle_ptr() { return (void **)&movie_bink_handle; }
#endif

#ifdef FIXED_BUILD
// FIXED_BUILD: movies MoviesOpenGL (not a numbered bug; docs/fixed-build.md): movies under OpenGL. The original copies each frame into the locked back
// buffer of Glide or Direct3D only; under OpenGL (SummonerFix's renderer and the rebuilt builds' only one) every
// movie ended at once without a picture. Here the frame goes into a 640x480 RGB565 user bitmap that is drawn
// centred like any interface bitmap, so the output window's scaling applies to it too.
#if defined(MODERN_BUILD) && defined(_WIN64)
// MODERN_BUILD: the 64-bit build's Bink calls are FFmpeg's (modern/bink.cpp), which decode to full colour, so the
// frame is kept at 24 bits (BGR, BM_FORMAT_888) rather than cut to RGB565: no banding in the movies' gradients.
#define BINKSURFACE24    0x00000001
#define MOVIE_GL_FORMAT  BM_FORMAT_888
#define MOVIE_GL_BPP     3
#define MOVIE_GL_SURFACE BINKSURFACE24
#else
#define MOVIE_GL_FORMAT  BM_FORMAT_565
#define MOVIE_GL_BPP     2
#define MOVIE_GL_SURFACE BINKSURFACE565
#endif
#ifdef RUST_DATA_GR_AUTO   // data-to-rust
extern unsigned char *movie_gl_pixels __asm__("vsdk_unnamed_movie_0x5172f0$_ZL15movie_gl_pixels");
extern int movie_gl_bitmap __asm__("vsdk_unnamed_movie_0x5172f0$_ZL15movie_gl_bitmap");
#else
static unsigned char *movie_gl_pixels;
static int movie_gl_bitmap = -1;
#endif   // data-to-rust
#if defined(RUST_HOST_MOVIES) && !defined(RUST_HOST_MOVIES_RETIRED)
extern "C" unsigned char **mv_gl_pixels_ptr() { return &movie_gl_pixels; }
extern "C" int *mv_gl_bitmap_ptr() { return &movie_gl_bitmap; }
#endif
#ifndef RUST_HOST_MOVIES_RETIRED

// FIXED_BUILD: movies MovieSurfaceFormat (not a numbered bug; docs/future/dgvoodoo.md): the original copies the frame
// as RGB565 into the locked Direct3D back buffer whatever its format. Fullscreen asks for a 16-bit mode, but the window
// mode (200, [Display] Windowed=1) renders into a surface in the desktop's format, 32-bit today, so the movie came out
// as garbage. The Bink surface type now follows the locked surface's pixel format (565 stays 565).
static unsigned int movie_d3d_surface_type(const DDPIXELFORMAT *pf)
{
    if (!(pf->dwFlags & DDPF_RGB))
        return BINKSURFACE565;
    if (pf->dwRGBBitCount == 32)
        return pf->dwRBitMask == 0xff ? 4 : 3;       // BINKSURFACE32R (R, G, B, x) or BINKSURFACE32 (B, G, R, x)
    if (pf->dwRGBBitCount == 24)
        return pf->dwRBitMask == 0xff ? 2 : 1;       // BINKSURFACE24R or BINKSURFACE24
    if (pf->dwRGBBitCount == 16 && pf->dwGBitMask == 0x3e0)
        return 9;                                    // BINKSURFACE555
    return BINKSURFACE565;
}

static void movie_gl_release()
{
    if (movie_gl_bitmap >= 0) {
        bm_release(movie_gl_bitmap);
        movie_gl_bitmap = -1;
    }
    delete[] movie_gl_pixels;
    movie_gl_pixels = NULL;
}
#endif   // RUST_HOST_MOVIES_RETIRED
#endif
#ifndef RUST_HOST_MOVIES_RETIRED

// 0x5172f0  Confidence: exact (VC6 8966 byte match, w1 / D11001: the missing window is an early return and the
// path buffer is declared after it, which puts the File at [esp] as in the original; D5607). The File
// object is constructed and destroyed but never used: the EH frame is for it. Plays movies\<filename> until it ends or Escape is pressed, on a cleared screen,
// with Bink's DirectSound output. Nothing happens without a main window.
void movie_play(const char *filename)
{
    File unused;
    int done;

    if (os_get_main_wnd() == NULL)
        return;
    char path[MAX_PATH];
    file_make_path(path_movies, filename, path);
    BinkSetSoundSystem(BinkOpenDirectSound, 0);
    movie_bink_handle = BinkOpen(path, 0);
    if (movie_bink_handle != NULL) {
        gr::reset_clip();
        gr_set_color(0, 0, 0, 255);
        gr_clear();
        gr_flip();
        gr_clear();
        gr_flip();
        done = 0;
        while (!done) {
            os_poll();
            if (key_inkey() == KEY_ESC)
                break;
            if (!BinkWait(movie_bink_handle))
                done = movie_blit_frame(movie_bink_handle);
        }
        if (movie_bink_handle) {
            BinkClose(movie_bink_handle);
            movie_bink_handle = NULL;
        }
#ifdef FIXED_BUILD
        movie_gl_release();
#endif
    }
}

// 0x517430  Confidence: exact (VC6 byte match; the Direct3D lock retry as a while loop; the shared failure
// path). Decodes
// the frame and copies it, centred as 640x480 RGB565, into the locked back buffer (Glide or Direct3D; the
// OpenGL renderer shows nothing and the movie ends at once), then flips. Returns 1 after the last frame (or
// under OpenGL), else 0 after advancing to the next frame. A failed lock or copy skips the flip.
int movie_blit_frame(HBINK bink)
{
    GrLfbInfo_t info;
    DDSURFACEDESC2 desc;
    HRESULT hr;
    void *dest;
    int pitch;
    int skipped;
#ifdef FIXED_BUILD
    unsigned int surface = BINKSURFACE565;
#endif

    BinkDoFrame(bink);
    switch (gr_screen.mode) {
    case GR_GLIDE:
        info.size = sizeof(info);
        if (!glide_grLfbLock(GR_LFB_WRITE_ONLY, GR_BUFFER_BACKBUFFER, GR_LFBWRITEMODE_565, GR_ORIGIN_UPPER_LEFT,
                             FXFALSE, &info))
            goto next;
        pitch = info.strideInBytes;
        dest = info.lfbPtr;
        break;
    case GR_DIRECT3D:
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        hr = IDirectDrawSurface7_Lock(d3d_back_surface, NULL, &desc, DDLOCK_WAIT | DDLOCK_WRITEONLY, NULL);
        while (hr == DDERR_SURFACELOST) {
            IDirectDrawSurface7_Restore(d3d_back_surface);
            hr = IDirectDrawSurface7_Lock(d3d_back_surface, NULL, &desc, DDLOCK_WAIT | DDLOCK_WRITEONLY, NULL);
        }
        if (hr != DD_OK)
            goto next;
        dest = desc.lpSurface;
        pitch = desc.lPitch;
#ifdef FIXED_BUILD
        surface = movie_d3d_surface_type(&desc.ddpfPixelFormat);
#endif
        break;
#ifdef FIXED_BUILD
    case GR_OPENGL:
        if (movie_gl_pixels == NULL) {
            movie_gl_pixels = new unsigned char[640 * 480 * MOVIE_GL_BPP];
            memset(movie_gl_pixels, 0, 640 * 480 * MOVIE_GL_BPP);
            movie_gl_bitmap = bm_create(MOVIE_GL_FORMAT, 640, 480, movie_gl_pixels, NULL, -1);
        }
        skipped = BinkCopyToBuffer(bink, movie_gl_pixels, 640 * MOVIE_GL_BPP, 480, 0, 0, MOVIE_GL_SURFACE | BINKCOPYALL);
        if (!skipped && movie_gl_bitmap >= 0) {
            gr_mark_texture_dirty(movie_gl_bitmap);
            gr_set_color(0, 0, 0, 255);
            gr_clear();
            // Centred in the menu layout: outside gameplay a game wider than 1024 (SummonerFix's GameWidth) shows its
            // 1024-wide menu layout centred, so the frame is centred in those 1024 pixels.
            // The same in y for a game taller than 768 ([Display] InterfaceScale, 2026-11-10): the menu layout is
            // centred in y, so the frame is centred in its 768 lines.
            int w = gr_screen_width();
            if (w > 1024 && gameseq_state_cur != 4)
                w = 1024;
            int h = gr_screen_height();
            if (h > 768 && gameseq_state_cur != 4)
                h = 768;
            gr_bitmap(movie_gl_bitmap, (w - 640) / 2, (h - 480) / 2, gr_mode_ui_bitmap);
            gr_flip();
        }
        goto next;
#endif
    default:
        return 1;
    }
    if (dest == NULL)
        goto next;
#ifdef FIXED_BUILD
    skipped = BinkCopyToBuffer(bink, dest, pitch, 480, (gr_screen_width() - 640) / 2,
                               (gr_screen_height() - 480) / 2, surface | BINKCOPYALL);
#else
    skipped = BinkCopyToBuffer(bink, dest, pitch, 480, (gr_screen_width() - 640) / 2,
                               (gr_screen_height() - 480) / 2, BINKSURFACE565 | BINKCOPYALL);
#endif
    switch (gr_screen.mode) {
    case GR_GLIDE:
        glide_grLfbUnlock(GR_LFB_WRITE_ONLY, GR_BUFFER_BACKBUFFER);
        break;
    case GR_DIRECT3D:
        IDirectDrawSurface7_Unlock(d3d_back_surface, NULL);
        break;
    }
    if (!skipped)
        gr_flip();
next:
    if (bink->FrameNum != bink->Frames) {
        BinkNextFrame(bink);
        return 0;
    }
    return 1;
}
#endif   // RUST_HOST_MOVIES_RETIRED
#ifdef RUST_HOST_MOVIES
#undef movie_play
#undef movie_blit_frame
#endif
