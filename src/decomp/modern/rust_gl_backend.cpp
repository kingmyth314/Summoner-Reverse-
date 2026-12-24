// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module gl_backend (the OpenGL back end:
// vsdk/gr_opengl.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_GL_BACKEND. Not original code.
// Notes: src/rust/notes/gl_backend.md.
//
// The public names of the 44 ported functions are defined here (the unit's own bodies are cpp_<name> under
// RUST_GL_BACKEND, include/engine/rust/gl_backend_rust.h). --rust: each forwards to the Rust export
// rs_gl_backend_<name>. Check build (--rust-check), the outermost call only:
// - the C++ runs first, for real; its OpenGL calls are recorded by modern/gl_shims.cpp (gl_shim_rec_begin), its bitmap
//   locks and the buffer swap here (gl_backend_w_*). Its end state is kept, the snapshot written back, and the Rust runs:
//   its OpenGL calls are matched with the record and never reach OpenGL, a bitmap is not read again (the lock gives the
//   C++'s pixels; the real unlock waits until the Rust is done) and nothing is swapped. Then results, the snapshot and the
//   calls are compared, and the C++'s state is written back.
// - the converters and the mipmap builder write memory only: the C++'s output is kept, the buffer put back, the Rust's
//   output compared (they run alone under Renderer=Vulkan, whose texture cache calls them).
// - sampled: one outermost call in 61 of gr_opengl_tcache_set, set_mode, page_in, set_bitmap and get_current_mode, one in
//   7 of gr_opengl_tmapper, and every call that uploads a texture.
// - trace-only (once a run, or ending the context): gr_opengl_init_context, gr_opengl_init, gr_opengl_close,
//   gr_opengl_tcache_close, gr_opengl_texture_init, gl_init_multitexture.
// When another module's comparison is recording or replaying (gl_shim_mode() != 0) the C++ runs alone.
// Differences go to experimental.log ("rust gl_backend: <name> differs ..."), with counters every 5 s and at exit.
//
// The planted faults (acceptance only): [Debug] RustGlBackendFault = 1 or 2 (gl_backend.rs, rs_gl_backend_fault), read
// when the back end starts and logged at the first frame.
#if defined(RUST_GL_BACKEND) && !defined(RUST_GL_BACKEND_RETIRED)

// The check build's snapshot holds the texture cache (2,800 slots, 78 KB).
#define RG_SNAP_BYTES (96 * 1024)

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/registry.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/opengl/gl_min.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "modern/modern.h"
#include "modern/gl_shims.h"
#include "engine/rust/gl_backend_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#ifndef REBUILT_OPENGL
#error "gl_backend.rs caps GL_MAX_TEXTURE_SIZE as REBUILT_OPENGL does (gr_opengl_texture_init)"
#endif

#define GR_OPENGL_CPP "D:\\projects\\Summoner\\pccode\\vsdk\\gr\\opengl\\gr_opengl.cpp"

static const char *const fn_names[GB_COUNT] = {
    "gl_convert_a8_to_rgba8888", "gl_convert_565_to_rgb888", "gl_convert_888_to_rgb888", "gl_convert_4444_to_rgba8888",
    "gl_convert_1555_to_rgba8888", "gl_convert_8888_to_rgba8888", "gl_convert_4444_to_rgba4444",
    "gl_convert_1555_to_rgba5551", "gl_convert_888_to_rgba5551", "gl_convert_8888_to_rgba4444", "gl_build_mipmaps",
    "gr_opengl_tcache_close", "gr_opengl_texture_init", "gr_opengl_delete_texture", "gr_opengl_tcache_flush",
    "gr_opengl_tcache_frame", "gr_opengl_create_texture", "gr_opengl_tcache_set", "gr_opengl_mark_texture_dirty",
    "gr_opengl_tcache_free", "gr_opengl_get_current_mode", "gr_opengl_set_mode", "gr_opengl_page_in", "gr_opengl_set_bitmap",
    "gl_init_multitexture", "gl_extension_supported", "gr_opengl_init_context", "gr_opengl_init", "gr_opengl_close",
    "gr_opengl_flip", "gr_opengl_clear", "gr_opengl_zbuffer_clear", "gr_opengl_set_viewport", "gr_opengl_apply_tint",
    "gr_opengl_bitmap", "gr_opengl_set_color", "gr_opengl_line", "gr_opengl_line_3d", "gl_setup_multitexture_state",
    "gr_opengl_tmapper", "gr_opengl_read_backbuffer", "gr_opengl_set_fog", "gr_opengl_set_antialias", "clamp_ubyte",
};
// 1 = compared, 0 = trace-only. The functions only the unit itself calls (delete_texture, create_texture,
// setup_multitexture_state, extension_supported, apply_tint, clamp_ubyte) are compared inside their callers.
static const unsigned char fn_checked[GB_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,        // the converters, the mipmaps
    0, 0, 1, 1, 1, 1, 1, 1, 1,              // tcache_close, texture_init
    1, 1, 1, 1, 0, 1, 0, 0, 0,              // init_multitexture; init_context, init, close
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
};
RG_COUNTERS(GB_COUNT);
RG_MODULE(M, "gl_backend", GB_COUNT, fn_names, rs_gl_backend_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_GL_BACKEND_CHECK
static const bool check = true;
static unsigned long long n_foreign, n_twice;
#else
static const bool check = false;
static const unsigned long long n_foreign = 0, n_twice = 0;
#endif

static void report(const char *when)
{
    char extra[400];
    _snprintf(extra, sizeof extra,
              "; events: over 30 vertices %llu, packed levels %llu, levels without a converter %llu, foreign %llu, locked twice "
              "%llu (tcache_set, set_mode, page_in, set_bitmap count only binds and changes)",
              rs_gl_backend_counters[GBE_TMAPPER_OVERFLOW], rs_gl_backend_counters[GBE_PACKED],
              rs_gl_backend_counters[GBE_NO_CONVERTER], n_foreign, n_twice);
    extra[sizeof extra - 1] = 0;
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

static void read_fault() { rs_gl_backend_fault = exp_ini_int("Debug", "RustGlBackendFault", 0); }

void rust_gl_backend_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        if (rs_gl_backend_fault)
            exp_log("rust gl_backend: PLANTED FAULT %d ([Debug] RustGlBackendFault): a test run, not a game", rs_gl_backend_fault);
        exp_log("rust gl_backend: %s", check ? "check mode (--rust-check), the hottest functions sampled" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_gl_backend_level_loaded() {}

static inline unsigned bits_of(gr::Mode m) { return (unsigned)m.value; }

// ---- The calls that must not run twice: recorded and replayed in the check build ----------------------------------------

#ifdef RUST_GL_BACKEND_CHECK

enum { W_OFF, W_REC, W_REPLAY };
enum { W_LOCK = 1, W_UNLOCK, W_SWAP };
#define W_MAX 16
static struct w_rec { int kind, bm, format; ubyte *data, *palette; } w_recs[W_MAX];
static int w_mode, w_n, w_pos, w_bad;
static bool w_twice;            // a bitmap was locked again after its unlock: no replay of this call

static void real_unlock(int bm)
{
    // As gr_opengl_create_texture: with no pool current.
    Mempool *pool = get_current_mempool();
    set_current_mempool(NULL);
    bm_unlock(bm);
    set_current_mempool(pool);
}
static w_rec *w_call(int kind, int bm)
{
    if (w_mode == W_REC) {
        if (w_n == W_MAX) {
            w_twice = true;     // cannot happen (two uploads a call at most): not replayed
            return NULL;
        }
        w_rec *r = &w_recs[w_n++];
        memset(r, 0, sizeof *r);
        r->kind = kind;
        r->bm = bm;
        return r;
    }
    w_rec *r = w_pos < w_n ? &w_recs[w_pos] : NULL;
    if (!r || r->kind != kind || r->bm != bm) {
        if (w_bad < 0)
            w_bad = w_pos;
        r = NULL;
    }
    w_pos++;
    return r;
}
int gl_backend_w_bm_lock(int bm, ubyte **data, ubyte **palette)
{
    if (w_mode == W_REPLAY) {
        w_rec *r = w_call(W_LOCK, bm);
        if (!r || !r->format)
            return 0;
        *data = r->data;
        *palette = r->palette;
        return r->format;
    }
    if (w_mode == W_REC)
        for (int i = 0; i < w_n; i++)
            if (w_recs[i].kind == W_UNLOCK && w_recs[i].bm == bm) {
                real_unlock(bm);                // the waiting unlock, now; the pixels the Rust would read are gone
                w_recs[i].kind = 0;
                w_twice = true;
            }
    // The lock reads files and makes no OpenGL call. The recorder is not suspended: its resume would hand the C++'s array
    // pointers to the replay, and a lock that fails twice comes after they are set (false differences, the difftest).
    int mode = w_mode;
    w_mode = W_OFF;
    int format = bm_lock(bm, data, palette);
    w_mode = mode;
    if (w_mode == W_REC) {
        w_rec *r = w_call(W_LOCK, bm);
        if (r) {
            r->format = format;
            r->data = *data;
            r->palette = *palette;
        }
    }
    return format;
}
void gl_backend_w_bm_unlock(int bm)
{
    if (w_mode == W_OFF)
        bm_unlock(bm);
    else if (!w_call(W_UNLOCK, bm) && w_mode == W_REC)
        bm_unlock(bm);                          // the record is full
}
void gl_backend_w_swap_buffers(HDC dc)
{
    if (w_mode != W_OFF)
        w_call(W_SWAP, 0);
    if (w_mode == W_REPLAY)
        return;
    int mode = w_mode;
    w_mode = W_OFF;
    if (mode == W_REC)
        gl_shim_suspend();
    modern_swap_buffers(dc);
    if (mode == W_REC)
        gl_shim_resume();
    w_mode = mode;
}
#else
#define gl_backend_w_bm_lock bm_lock
#define gl_backend_w_bm_unlock bm_unlock
#define gl_backend_w_swap_buffers modern_swap_buffers
#endif

// ---- The shims (the Rust's calls out of the unit) ------------------------------------------------------------------------

extern "C" {
#ifndef RUST_GL_BACKEND_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int gl_backend_cb_current_frame(int bm) { return bm_get_current_frame(bm); }
int gl_backend_cb_bytes_per_pixel(int format) { return bm_bytes_per_pixel(format); }
void gl_backend_cb_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
void gl_backend_cb_mipmap_info(int bm, int *w, int *h, int *pixels, int *levels) { bm_get_mipmap_info(bm, w, h, pixels, levels); }
int gl_backend_cb_bm_lock(int bm, ubyte **data, ubyte **palette) { return gl_backend_w_bm_lock(bm, data, palette); }
void gl_backend_cb_bm_unlock(int bm) { gl_backend_w_bm_unlock(bm); }
void *gl_backend_cb_get_mempool() { return get_current_mempool(); }
void gl_backend_cb_set_mempool(void *pool) { set_current_mempool((Mempool *)pool); }
void *gl_backend_cb_new(size_t size) { return operator new(size); }
void gl_backend_cb_delete(void *p) { operator delete(p); }
#endif
void gl_backend_cb_read_packed_pixels() { os_registry_read_dword(NULL, "PackedPixels", (DWORD *)&gr_opengl_packed_pixels, 1); }
void gl_backend_cb_exit(int code) { exit(code); }
void gl_backend_cb_message(int which, int n)
{
    sprintf(string_buffer, which ? "Couldn't lock bitmap %d\n" : "WARNING: VRAM is at %d instead of zero after flushing!\n", n);
}
#ifndef RUST_GL_BACKEND_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float gl_backend_cb_scale_by_far_clip(float f) { return gr_scale_by_far_clip(f); }
#endif
void gl_backend_cb_swap_buffers() { gl_backend_w_swap_buffers(gl_hdc); }
void *gl_backend_cb_get_proc(int client)
{
    return (void *)wglGetProcAddress(client ? "glClientActiveTextureARB" : "glActiveTextureARB");
}
void gl_backend_cb_no_multitexture()
{
    MessageBoxA(NULL, "OpenGl Driver or Card does not support multitexturing\n", "Error", MB_OK);
}
// gr_opengl_init_context's window and context calls (these and the pixel format stay C++ this round).
void gl_backend_cb_attach_window(HWND hwnd)
{
    RECT rect;

    if (gl_hdc) {
        wglMakeCurrent(NULL, NULL);
        ReleaseDC(gl_hwnd, gl_hdc);
    }
    gl_hwnd = hwnd;
    gl_hdc = GetDC(hwnd);
    GetClientRect(gl_hwnd, &rect);
    ClientToScreen(hwnd, (POINT *)&rect.left);
    ClientToScreen(hwnd, (POINT *)&rect.right);
    if (!gr_opengl_set_pixel_format(gl_hdc))
        exit(1);
    if (!gl_hglrc)
        gl_hglrc = wglCreateContext(gl_hdc);
    wglMakeCurrent(gl_hdc, gl_hglrc);
}
void gl_backend_cb_describe_pixel_format()
{
    PIXELFORMATDESCRIPTOR pfd;
    DescribePixelFormat(gl_hdc, gl_pixel_format, sizeof(pfd), &pfd);
}
void gl_backend_cb_close_context()
{
    wglMakeCurrent(NULL, NULL);
    wglDeleteContext(gl_hglrc);
    ReleaseDC(gl_hwnd, gl_hdc);
}
void gl_backend_cb_error(int which)
{
    if (which == 0)
        VSDK_ERROR(GR_OPENGL_CPP, 0x291, "OpenGl can only be used in windowed modes for now.\n");
    VSDK_ERROR(GR_OPENGL_CPP, 0x29c, "Invalid window_mode passed to gr_direct3d_init\n");
}
}

#ifndef RUST_GL_BACKEND_CHECK

// ---- The public names (--rust) --------------------------------------------------------------------------------------------

#define CONVERTER(name, rs)                                                                                            \
    void name(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst) { rs(tex_h, tex_w, bm_h, bm_w, src, dst); }
CONVERTER(gl_convert_a8_to_rgba8888, rs_gl_backend_a8_to_rgba8888)
CONVERTER(gl_convert_565_to_rgb888, rs_gl_backend_565_to_rgb888)
CONVERTER(gl_convert_888_to_rgb888, rs_gl_backend_888_to_rgb888)
CONVERTER(gl_convert_4444_to_rgba8888, rs_gl_backend_4444_to_rgba8888)
CONVERTER(gl_convert_1555_to_rgba8888, rs_gl_backend_1555_to_rgba8888)
CONVERTER(gl_convert_8888_to_rgba8888, rs_gl_backend_8888_to_rgba8888)
CONVERTER(gl_convert_4444_to_rgba4444, rs_gl_backend_4444_to_rgba4444)
CONVERTER(gl_convert_1555_to_rgba5551, rs_gl_backend_1555_to_rgba5551)
CONVERTER(gl_convert_888_to_rgba5551, rs_gl_backend_888_to_rgba5551)
CONVERTER(gl_convert_8888_to_rgba4444, rs_gl_backend_8888_to_rgba4444)
ubyte *gl_build_mipmaps(int format, int levels, int w, int h, ubyte *src, ubyte *dst)
{
    return rs_gl_backend_build_mipmaps(format, levels, w, h, src, dst);
}
void gr_opengl_tcache_close_gl() { rs_gl_backend_tcache_close(); }
void gr_opengl_texture_init_gl() { rs_gl_backend_texture_init(); }
void gr_opengl_delete_texture(gl_tcache_entry *e) { rs_gl_backend_delete_texture(e); }
void gr_opengl_tcache_flush_gl() { rs_gl_backend_tcache_flush(); }
void gr_opengl_tcache_frame_gl() { rs_gl_backend_tcache_frame(); }
void gr_opengl_create_texture(int bm, gl_tcache_entry *e, int update, int unused) { rs_gl_backend_create_texture(bm, e, update, unused); }
int gr_opengl_tcache_set_gl(int bm, float *u_scale, float *v_scale, int stage) { return rs_gl_backend_tcache_set(bm, u_scale, v_scale, stage); }
void gr_opengl_mark_texture_dirty_gl(int bm) { rs_gl_backend_mark_texture_dirty(bm); }
void gr_opengl_tcache_free_gl(int bm) { rs_gl_backend_tcache_free(bm); }
gr::Mode *gr_opengl_get_current_mode_gl() { return rs_gl_backend_get_current_mode(); }
void gr_opengl_set_mode_gl(gr::Mode mode) { rs_gl_backend_set_mode(bits_of(mode)); }
void gr_opengl_page_in_gl(int bm, int stage) { rs_gl_backend_page_in(bm, stage); }
void gr_opengl_set_bitmap_gl(gr::Mode mode, int bm, int stage) { rs_gl_backend_set_bitmap(bits_of(mode), bm, stage); }
void gl_init_multitexture() { rs_gl_backend_init_multitexture(); }
bool gl_extension_supported(const char *name, const char *extensions) { return rs_gl_backend_extension_supported(name, extensions); }
void gr_opengl_init_context_gl(HWND hwnd) { read_fault(); rs_gl_backend_init_context(hwnd); }
void gr_opengl_init_gl(HWND hwnd) { read_fault(); rs_gl_backend_init(hwnd); }
void gr_opengl_close_gl() { rs_gl_backend_close(); }
void gr_opengl_flip_gl() { rs_gl_backend_flip(); }
void gr_opengl_clear_gl() { rs_gl_backend_clear(); }
void gr_opengl_zbuffer_clear_gl() { rs_gl_backend_zbuffer_clear(); }
void gr_opengl_set_viewport_gl() { rs_gl_backend_set_viewport(); }
void gr_opengl_apply_tint_gl(ubyte *rgb) { rs_gl_backend_apply_tint(rgb); }
void gr_opengl_bitmap_gl(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
{
    rs_gl_backend_bitmap(bm, x, y, w, h, sx, sy, sw, sh, bits_of(mode));
}
void gr_opengl_set_color_gl() { rs_gl_backend_set_color(); }
void gr_opengl_line_gl(float x1, float y1, float x2, float y2, gr::Mode mode) { rs_gl_backend_line(x1, y1, x2, y2, bits_of(mode)); }
void gr_opengl_line_3d_gl(gr_vertex *v1, gr_vertex *v2, gr::Mode mode) { rs_gl_backend_line_3d(v1, v2, bits_of(mode)); }
void gl_setup_multitexture_state() { rs_gl_backend_setup_multitexture_state(); }
void gr_opengl_tmapper_gl(int nv, gr_vertex **verts, gr::Mode mode) { rs_gl_backend_tmapper(nv, verts, bits_of(mode)); }
int gr_opengl_read_backbuffer_gl(int x, int y, int w, int h, ubyte *buf) { return rs_gl_backend_read_backbuffer(x, y, w, h, buf); }
void gr_opengl_set_fog_gl(int set_range) { rs_gl_backend_set_fog(set_range); }
void gr_opengl_set_antialias_gl(bool on) { rs_gl_backend_set_antialias(on); }
void clamp_ubyte(ubyte *v, ubyte lo, ubyte hi) { rs_gl_backend_clamp_ubyte(v, lo, hi); }

#else

// ---- The check build --------------------------------------------------------------------------------------------------------

static rg_snapshot snap;

// A large block (the conversion buffer, the pixels read back): as it was before, and as the C++ left it. C memory, kept for
// the next call; never from the game's pools.
static ubyte *big_before, *big_cpp;
static size_t big_cap;
static bool big_room(size_t n)
{
    if (n <= big_cap)
        return true;
    ubyte *a = (ubyte *)realloc(big_before, n);
    if (a)
        big_before = a;
    ubyte *b = (ubyte *)realloc(big_cpp, n);
    if (b)
        big_cpp = b;
    if (!a || !b)
        return false;
    big_cap = n;
    return true;
}

static gl_tcache_entry *entry_of(int bm) { return bm >= 0 && gl_tcache_entries ? &gl_tcache_entries[bm_get_current_frame(bm)] : NULL; }
// gr_opengl_tcache_set(bm) will upload.
static bool uploads(int bm)
{
    const gl_tcache_entry *e = entry_of(bm);
    return e && (e->bitmap < 0 || e->dirty);
}

// One comparison: the C++ first (recorded), then the Rust (replayed); see the head of the file.
struct gb_cmp {
    rg_check k;
    Mempool *pool0, *pool_cpp;
    ubyte *big;
    size_t big_n;
    bool big_compare;
    gb_cmp(int f) : big(NULL), big_n(0), big_compare(false)
    {
        rg_begin(&k, &M, f);
        rg_snap_clear(&snap);
        RG_SNAP_VAR(&snap, gr_opengl_bound_texture);
        RG_SNAP_VAR(&snap, gr_opengl_next_texture_id);
        RG_SNAP_VAR(&snap, gl_frame_count);
        RG_SNAP_VAR(&snap, gl_texture_mem_used);
        RG_SNAP_VAR(&snap, gl_texture_mem_frame);
        RG_SNAP_VAR(&snap, gr_opengl_current_mode);
        RG_SNAP_VAR(&snap, gr_opengl_vertex_color);
        RG_SNAP_VAR(&snap, gr_opengl_vertex_alpha);
        RG_SNAP_VAR(&snap, gr_opengl_texture_u_scale);
        RG_SNAP_VAR(&snap, gr_opengl_texture_v_scale);
    }
    void add(const char *name, void *p, size_t n) { rg_snap_add(&snap, name, p, n); }
    void add_all() { add("gl_tcache_entries", gl_tcache_entries, MAX_BITMAPS * sizeof(gl_tcache_entry)); add("string_buffer", string_buffer, 96); }
    void block(ubyte *p, size_t n, bool compare)
    {
        if (big_room(n)) {
            big = p;
            big_n = n;
            big_compare = compare;
        } else {
            rg_note(&k, " no memory for %llu bytes;", (unsigned long long)n);
        }
    }
    // The slot of a bitmap the call sets, and for an upload the part of the conversion buffer it can read or write:
    // the texture is at most 4 times the bitmap, the levels and what is read past them at most twice, 4 bytes a texel.
    void texture(int bm, bool always = false)
    {
        gl_tcache_entry *e = entry_of(bm);
        if (!e)
            return;
        add("slot", e, sizeof *e);
        add("string_buffer", string_buffer, 96);
        if (always || uploads(bm)) {
            int w = 0, h = 0, pixels = 0, levels = 0;
            bm_get_mipmap_info(bm, &w, &h, &pixels, &levels);
            size_t n = 24 * (size_t)w * h + 64 * ((size_t)w + h) + 1024;
            size_t all = (size_t)gr_screen.max_bitmap_w * gr_screen.max_bitmap_h * 4;
            block(gl_convert_buffer, n < all ? n : all, false);
        }
    }
    void cpp()
    {
        rg_snap_save(&snap);
        if (big)
            memcpy(big_before, big, big_n);
        pool0 = get_current_mempool();
        M.cpp[k.f]++;
        w_n = 0;
        w_twice = false;
        w_mode = W_REC;
        gl_shim_rec_begin();
    }
    // False: the call is not to be repeated by the Rust.
    bool rust()
    {
        gl_shim_rec_end();
        w_mode = W_OFF;
        pool_cpp = get_current_mempool();
        if (w_twice) {
            n_twice++;
            gl_shim_rec_abandon();
            unlock_waiting();
            --M.checks[k.f];
            rg_end(&k);
            return false;
        }
        rg_snap_mid(&snap);
        if (big) {
            if (big_compare)
                memcpy(big_cpp, big, big_n);
            memcpy(big, big_before, big_n);
        }
        set_current_mempool(pool0);
        w_pos = 0;
        w_bad = -1;
        w_mode = W_REPLAY;
        gl_shim_replay_begin();
        return true;
    }
    void unlock_waiting()
    {
        for (int i = 0; i < w_n; i++)
            if (w_recs[i].kind == W_UNLOCK)
                real_unlock(w_recs[i].bm);
    }
    void done()
    {
        char why[200];
        why[0] = 0;
        int bad = gl_shim_replay_end(why, sizeof why);
        w_mode = W_OFF;
        if (bad)
            rg_note(&k, " %d OpenGL calls differ: %s;", bad, why);
        if (w_bad >= 0)
            rg_note(&k, " lock / unlock / swap call %d is another one;", w_bad);
        rg_ck_i(&k, "lock / unlock / swap calls", w_pos, w_n);
        rg_ck_p(&k, "memory pool", get_current_mempool(), pool_cpp);
        rg_snap_compare(&snap, &k, false);
        if (big && big_compare) {
            for (size_t i = 0; i < big_n; i++)
                if (big[i] != big_cpp[i]) {
                    rg_note(&k, " byte %llu of the block rs %02x cpp %02x;", (unsigned long long)i, big[i], big_cpp[i]);
                    break;
                }
            memcpy(big, big_cpp, big_n);
        }
        rg_snap_copy_in(&snap, snap.first);   // the game goes on with the C++'s state
        set_current_mempool(pool_cpp);
        unlock_waiting();
        if (rg_end(&k))
            rg_log_diff(&k, "compared calls):%s", k.why);
    }
};

#define TRACE_ONLY(id, call) RG_TRACE_ONLY(&M, id, call)
// The C++ alone: another module's comparison is recording or replaying OpenGL, or a call inside one of ours.
#define GUARD(id, call)                                                                                                \
    if (gl_shim_mode() != 0) {                                                                                         \
        n_foreign++;                                                                                                   \
        M.cpp[id]++;                                                                                                   \
        return call;                                                                                                   \
    }                                                                                                                  \
    RG_NESTED(&M, id, call)
// The hottest functions: one outermost call in n goes on to the comparison, and each one that `always` asks for.
#define SAMPLED(n, id, always, call)                                                                                   \
    static unsigned sample_n;                                                                                          \
    if (M.depth || (++sample_n % (n) && !(always))) {                                                                  \
        M.cpp[id]++;                                                                                                   \
        return call;                                                                                                   \
    }
enum { HOT = 61, DRAW = 7 };
#define COMPARE(id, setup, rs_call, cpp_call)                                                                          \
    GUARD(id, cpp_call);                                                                                               \
    gb_cmp c(id);                                                                                                      \
    setup;                                                                                                             \
    c.cpp();                                                                                                           \
    cpp_call;                                                                                                          \
    if (c.rust()) {                                                                                                    \
        rs_call;                                                                                                       \
        c.done();                                                                                                      \
    }

// The bytes gl_build_mipmaps writes at most (the 565 filter rounds an odd side up).
static size_t mipmap_bytes(int format, int levels, int w, int h)
{
    size_t n = 0, bpp = bm_bytes_per_pixel(format);
    for (int i = 0; i < levels; i++) {
        n += (size_t)w * h * bpp;
        w /= 2;
        h /= 2;
    }
    while (w > 1 || h > 1) {
        n += (size_t)(w + 1) * (h + 1) * bpp;
        w /= 2;
        h /= 2;
    }
    return n + 8 * bpp;
}
// The converters write max(bitmap, texture) rows at most, each of the texture's width, or the bitmap's when that is larger.
static size_t converted_bytes(int tex_h, int tex_w, int bm_h, int bm_w, int px)
{
    int w = tex_w > bm_w ? tex_w : bm_w, h = tex_h > bm_h ? tex_h : bm_h;
    return w > 0 && h > 0 ? (size_t)w * h * px : 0;
}
#define CONVERTER(id, name, rs, px)                                                                                    \
    void name(int tex_h, int tex_w, int bm_h, int bm_w, ubyte *src, ubyte *dst)                                        \
    {                                                                                                                  \
        COMPARE(id, c.block(dst, converted_bytes(tex_h, tex_w, bm_h, bm_w, px), true),                                 \
                rs(tex_h, tex_w, bm_h, bm_w, src, dst), cpp_##name(tex_h, tex_w, bm_h, bm_w, src, dst))                \
    }
CONVERTER(GB_CONVERT_A8_RGBA8888, gl_convert_a8_to_rgba8888, rs_gl_backend_a8_to_rgba8888, 4)
CONVERTER(GB_CONVERT_565_RGB888, gl_convert_565_to_rgb888, rs_gl_backend_565_to_rgb888, 3)
CONVERTER(GB_CONVERT_888_RGB888, gl_convert_888_to_rgb888, rs_gl_backend_888_to_rgb888, 3)
CONVERTER(GB_CONVERT_4444_RGBA8888, gl_convert_4444_to_rgba8888, rs_gl_backend_4444_to_rgba8888, 4)
CONVERTER(GB_CONVERT_1555_RGBA8888, gl_convert_1555_to_rgba8888, rs_gl_backend_1555_to_rgba8888, 4)
CONVERTER(GB_CONVERT_8888_RGBA8888, gl_convert_8888_to_rgba8888, rs_gl_backend_8888_to_rgba8888, 4)
CONVERTER(GB_CONVERT_4444_RGBA4444, gl_convert_4444_to_rgba4444, rs_gl_backend_4444_to_rgba4444, 2)
CONVERTER(GB_CONVERT_1555_RGBA5551, gl_convert_1555_to_rgba5551, rs_gl_backend_1555_to_rgba5551, 2)
CONVERTER(GB_CONVERT_888_RGBA5551, gl_convert_888_to_rgba5551, rs_gl_backend_888_to_rgba5551, 2)
CONVERTER(GB_CONVERT_8888_RGBA4444, gl_convert_8888_to_rgba4444, rs_gl_backend_8888_to_rgba4444, 2)
ubyte *gl_build_mipmaps(int format, int levels, int w, int h, ubyte *src, ubyte *dst)
{
    GUARD(GB_BUILD_MIPMAPS, cpp_gl_build_mipmaps(format, levels, w, h, src, dst));
    gb_cmp c(GB_BUILD_MIPMAPS);
    c.block(dst, mipmap_bytes(format, levels, w, h), true);
    c.cpp();
    ubyte *v = cpp_gl_build_mipmaps(format, levels, w, h, src, dst);
    if (c.rust()) {
        rg_ck_p(&c.k, "end", rs_gl_backend_build_mipmaps(format, levels, w, h, src, dst), v);
        c.done();
    }
    return v;
}

// Trace-only.
void gr_opengl_tcache_close_gl() { TRACE_ONLY(GB_TCACHE_CLOSE, cpp_gr_opengl_tcache_close_gl()); }
void gr_opengl_texture_init_gl() { TRACE_ONLY(GB_TEXTURE_INIT, cpp_gr_opengl_texture_init_gl()); }
void gl_init_multitexture() { TRACE_ONLY(GB_INIT_MULTITEXTURE, cpp_gl_init_multitexture()); }
void gr_opengl_init_context_gl(HWND hwnd) { read_fault(); TRACE_ONLY(GB_INIT_CONTEXT, cpp_gr_opengl_init_context_gl(hwnd)); }
void gr_opengl_init_gl(HWND hwnd) { read_fault(); TRACE_ONLY(GB_INIT, cpp_gr_opengl_init_gl(hwnd)); }
void gr_opengl_close_gl() { TRACE_ONLY(GB_CLOSE, cpp_gr_opengl_close_gl()); }

// Compared.
void gr_opengl_delete_texture(gl_tcache_entry *e)
{
    COMPARE(GB_DELETE_TEXTURE, c.add("slot", e, sizeof *e), rs_gl_backend_delete_texture(e), cpp_gr_opengl_delete_texture(e))
}
void gr_opengl_tcache_flush_gl() { COMPARE(GB_TCACHE_FLUSH, c.add_all(), rs_gl_backend_tcache_flush(), cpp_gr_opengl_tcache_flush_gl()) }
void gr_opengl_tcache_frame_gl() { COMPARE(GB_TCACHE_FRAME, c.add_all(), rs_gl_backend_tcache_frame(), cpp_gr_opengl_tcache_frame_gl()) }
void gr_opengl_create_texture(int bm, gl_tcache_entry *e, int update, int unused)
{
    COMPARE(GB_CREATE_TEXTURE, c.add("slot", e, sizeof *e); c.texture(bm, true), rs_gl_backend_create_texture(bm, e, update, unused),
            cpp_gr_opengl_create_texture(bm, e, update, unused))
}
int gr_opengl_tcache_set_gl(int bm, float *u_scale, float *v_scale, int stage)
{
    SAMPLED(HOT, GB_TCACHE_SET, uploads(bm), cpp_gr_opengl_tcache_set_gl(bm, u_scale, v_scale, stage));
    GUARD(GB_TCACHE_SET, cpp_gr_opengl_tcache_set_gl(bm, u_scale, v_scale, stage));
    gb_cmp c(GB_TCACHE_SET);
    if (bm >= 0) {                              // not written, and perhaps NULL, for an unbind
        c.add("u_scale", u_scale, sizeof *u_scale);
        c.add("v_scale", v_scale, sizeof *v_scale);
    }
    c.texture(bm);
    c.cpp();
    int r = cpp_gr_opengl_tcache_set_gl(bm, u_scale, v_scale, stage);
    if (c.rust()) {
        rg_ck_i(&c.k, "result", rs_gl_backend_tcache_set(bm, u_scale, v_scale, stage), r);
        c.done();
    }
    return r;
}
void gr_opengl_mark_texture_dirty_gl(int bm)
{
    COMPARE(GB_MARK_TEXTURE_DIRTY, c.add("slot", &gl_tcache_entries[bm_get_current_frame(bm)], sizeof(gl_tcache_entry)),
            rs_gl_backend_mark_texture_dirty(bm), cpp_gr_opengl_mark_texture_dirty_gl(bm))
}
void gr_opengl_tcache_free_gl(int bm)
{
    COMPARE(GB_TCACHE_FREE, c.add("slot", &gl_tcache_entries[bm_get_current_frame(bm)], sizeof(gl_tcache_entry)),
            rs_gl_backend_tcache_free(bm), cpp_gr_opengl_tcache_free_gl(bm))
}
gr::Mode *gr_opengl_get_current_mode_gl()
{
    SAMPLED(HOT, GB_GET_CURRENT_MODE, false, cpp_gr_opengl_get_current_mode_gl());
    GUARD(GB_GET_CURRENT_MODE, cpp_gr_opengl_get_current_mode_gl());
    gb_cmp c(GB_GET_CURRENT_MODE);
    c.cpp();
    gr::Mode *v = cpp_gr_opengl_get_current_mode_gl();
    if (c.rust()) {
        rg_ck_p(&c.k, "result", rs_gl_backend_get_current_mode(), v);
        c.done();
    }
    return v;
}
void gr_opengl_set_mode_gl(gr::Mode mode)
{
    SAMPLED(HOT, GB_SET_MODE, false, cpp_gr_opengl_set_mode_gl(mode));
    COMPARE(GB_SET_MODE, (void)0, rs_gl_backend_set_mode(bits_of(mode)), cpp_gr_opengl_set_mode_gl(mode))
}
void gr_opengl_page_in_gl(int bm, int stage)
{
    SAMPLED(HOT, GB_PAGE_IN, uploads(bm), cpp_gr_opengl_page_in_gl(bm, stage));
    COMPARE(GB_PAGE_IN, c.texture(bm), rs_gl_backend_page_in(bm, stage), cpp_gr_opengl_page_in_gl(bm, stage))
}
void gr_opengl_set_bitmap_gl(gr::Mode mode, int bm, int stage)
{
    SAMPLED(HOT, GB_SET_BITMAP, uploads(bm), cpp_gr_opengl_set_bitmap_gl(mode, bm, stage));
    COMPARE(GB_SET_BITMAP, c.texture(bm), rs_gl_backend_set_bitmap(bits_of(mode), bm, stage), cpp_gr_opengl_set_bitmap_gl(mode, bm, stage))
}
bool gl_extension_supported(const char *name, const char *extensions)
{
    GUARD(GB_EXTENSION_SUPPORTED, cpp_gl_extension_supported(name, extensions));
    gb_cmp c(GB_EXTENSION_SUPPORTED);
    c.cpp();
    bool v = cpp_gl_extension_supported(name, extensions);
    if (c.rust()) {
        rg_ck_i(&c.k, "result", rs_gl_backend_extension_supported(name, extensions), v);
        c.done();
    }
    return v;
}
void gr_opengl_flip_gl() { COMPARE(GB_FLIP, if (gl_tcache_entries) c.add_all(), rs_gl_backend_flip(), cpp_gr_opengl_flip_gl()) }
void gr_opengl_clear_gl() { COMPARE(GB_CLEAR, (void)0, rs_gl_backend_clear(), cpp_gr_opengl_clear_gl()) }
void gr_opengl_zbuffer_clear_gl() { COMPARE(GB_ZBUFFER_CLEAR, (void)0, rs_gl_backend_zbuffer_clear(), cpp_gr_opengl_zbuffer_clear_gl()) }
void gr_opengl_set_viewport_gl() { COMPARE(GB_SET_VIEWPORT, (void)0, rs_gl_backend_set_viewport(), cpp_gr_opengl_set_viewport_gl()) }
void gr_opengl_apply_tint_gl(ubyte *rgb)
{
    COMPARE(GB_APPLY_TINT, c.add("rgb", rgb, 3), rs_gl_backend_apply_tint(rgb), cpp_gr_opengl_apply_tint_gl(rgb))
}
void gr_opengl_bitmap_gl(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
{
    COMPARE(GB_BITMAP, c.texture(bm), rs_gl_backend_bitmap(bm, x, y, w, h, sx, sy, sw, sh, bits_of(mode)),
            cpp_gr_opengl_bitmap_gl(bm, x, y, w, h, sx, sy, sw, sh, mode))
}
void gr_opengl_set_color_gl()
{
    SAMPLED(HOT, GB_SET_COLOR, false, cpp_gr_opengl_set_color_gl());
    COMPARE(GB_SET_COLOR, (void)0, rs_gl_backend_set_color(), cpp_gr_opengl_set_color_gl())
}
void gr_opengl_line_gl(float x1, float y1, float x2, float y2, gr::Mode mode)
{
    COMPARE(GB_LINE, (void)0, rs_gl_backend_line(x1, y1, x2, y2, bits_of(mode)), cpp_gr_opengl_line_gl(x1, y1, x2, y2, mode))
}
void gr_opengl_line_3d_gl(gr_vertex *v1, gr_vertex *v2, gr::Mode mode)
{
    COMPARE(GB_LINE_3D, (void)0, rs_gl_backend_line_3d(v1, v2, bits_of(mode)), cpp_gr_opengl_line_3d_gl(v1, v2, mode))
}
void gl_setup_multitexture_state()
{
    COMPARE(GB_SETUP_MULTITEXTURE_STATE, (void)0, rs_gl_backend_setup_multitexture_state(), cpp_gl_setup_multitexture_state())
}
void gr_opengl_tmapper_gl(int nv, gr_vertex **verts, gr::Mode mode)
{
    SAMPLED(DRAW, GB_TMAPPER, uploads(gr_texture), cpp_gr_opengl_tmapper_gl(nv, verts, mode));
    COMPARE(GB_TMAPPER, c.texture(gr_texture), rs_gl_backend_tmapper(nv, verts, bits_of(mode)), cpp_gr_opengl_tmapper_gl(nv, verts, mode))
}
int gr_opengl_read_backbuffer_gl(int x, int y, int w, int h, ubyte *buf)
{
    GUARD(GB_READ_BACKBUFFER, cpp_gr_opengl_read_backbuffer_gl(x, y, w, h, buf));
    gb_cmp c(GB_READ_BACKBUFFER);
    c.block(buf, w > 0 && h > 0 ? (size_t)w * h * 4 : 0, true);
    c.cpp();
    int v = cpp_gr_opengl_read_backbuffer_gl(x, y, w, h, buf);
    if (c.rust()) {
        rg_ck_i(&c.k, "result", rs_gl_backend_read_backbuffer(x, y, w, h, buf), v);
        c.done();
    }
    return v;
}
void gr_opengl_set_fog_gl(int set_range) { COMPARE(GB_SET_FOG, (void)0, rs_gl_backend_set_fog(set_range), cpp_gr_opengl_set_fog_gl(set_range)) }
void gr_opengl_set_antialias_gl(bool on) { COMPARE(GB_SET_ANTIALIAS, (void)0, rs_gl_backend_set_antialias(on), cpp_gr_opengl_set_antialias_gl(on)) }
void clamp_ubyte(ubyte *v, ubyte lo, ubyte hi)
{
    COMPARE(GB_CLAMP_UBYTE, c.add("v", v, 1), rs_gl_backend_clamp_ubyte(v, lo, hi), cpp_clamp_ubyte(v, lo, hi))
}

#endif // RUST_GL_BACKEND_CHECK

#endif // RUST_GL_BACKEND
