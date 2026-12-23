// gr_trace.cpp - the renderer call hash (Rust port round 6 pilot "gr_hash", 2026-12-16; src/rust/notes/gr_hash.md).
// Not original source. The 64-bit host only (FIXED_BUILD, MODERN_BUILD and _WIN64).
//
// [Debug] GrTrace=1 (off by default; with it off this file opens nothing and each back-end call costs one compare):
// a hash of every call the game makes into the renderer back end, per game frame, in agent\grtrace.txt (or
// [Debug] GrTraceFile, relative to the game folder, or absolute). The calls are taken where both back ends meet:
// modern/vk_dispatch.cpp, which defines the OpenGL back end's entry points (include/modern/gl_redirect.h) and sends
// each to OpenGL or Vulkan. So the hash covers what the game asks for, not what a back end does with it, and is the
// same for [Display] Renderer=OpenGL and Renderer=Vulkan (the acceptance check; docs/future/vulkan-renderer.md).
//
// What each call contributes (FNV-1a 64; floats by their bits; never a pointer, a handle's address or a clock):
//   - its kind and its value arguments; a bitmap by its file name and size (bm_get_filename), not its handle;
//   - the gr_screen state it reads (clip and offset, colour, the two current textures, fog, tint): a "state" record
//     whenever it changed since the last record, before the call;
//   - gr_tmapper: per vertex what the OpenGL tmapper reads: sx, sy, z, the flags byte, u / v / sw with flag 1,
//     r g b with flag 4, a with flag 8, u2 / v2 in a multitexture mode, and the current texture(s) by name;
//   - levelrender_draw_list_opengl (the level geometry) and gr_opengl_render_character_mesh (the characters), which
//     do part of the game's own work inside the back end (transform, lighting, skinning): their inputs, the object's
//     name, flags, alpha, lights, vertices, normals, uvs, vertex colours, faces, the view and projection; for a mesh,
//     the position, orientation, light description, textures by name, the sub-meshes' vertex data, triangles and, with
//     an animation instance, its anim state and skin matrices. Calls they make into the back end themselves (the
//     OpenGL versions call gr_opengl_set_mode / tcache_set) are not counted: a depth counter records the outermost
//     call only, so the two back ends, whose level and mesh paths differ in what they call, hash the same.
// Not covered (Inferred from the code, 2026-12-16): what happens inside the two composite calls (a fault in the C++
// or Rust body of the character mesh renderer, or in vk_scene_*.cpp, changes no input); the pixels of bitmaps the game
// rewrites (gr_opengl_mark_texture_dirty is recorded, the new pixels are not); the waving vertices of lobj flag 0x20
// (computed inside the level call from the base vertices, which are hashed).
//
// File format (text, one record per line; "# grtrace 1" first):
//   E <epoch>                                       a save load (modern/repro.cpp's epochs; frame numbers restart)
//   F <frame> h <hash> n <calls> | <kind> <count> <hash8> | ...
//                                                   every frame from the first epoch on: the frame's hash over its
//                                                   calls in order, their count, and per kind used its count and an
//                                                   order-dependent 32-bit sub-hash (so a diff can name the kind)
//   C <frame> <i> <kind> <hash> <readable arguments>
//                                                   each call, for frames from GrTraceDumpFrom to GrTraceDumpTo and,
//                                                   with GrTraceCalls=1, for every frame (large: about 30 bytes a call)
// Keys: GrTraceLast=N (no lines after frame N), GrTraceBeforeEpoch=1 (also before the first epoch, whose frame numbers
// depend on load times). tools/gr-trace-diff.mjs A B names the first frame, kind and (with C lines) call that differ.
#if defined(FIXED_BUILD) && defined(MODERN_BUILD) && defined(_WIN64) && !defined(RUST_TRACES_A_RETIRED)
// (Not with RUST_TRACES_A_RETIRED: link-build --retire traces_a, the rehearsal exe without the C++ writer; round 14, 2026-12-22.) grt_on and grt_depth are then
// the glue's.

#include <windows.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdint.h>
#include <string.h>
#include "vsdk/vsdk.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "vsdk/gr/unnamed_gr_3d_0x50d9b0.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/unnamed_ca_mesh_0x50af80.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "vsdk/geom/vfx.h"
#include "modern/modern.h"
#include "modern/gl_shims.h"
#include "experimental/experimental.h"

#ifdef RUST_TRACES_A
// Round 14 stage 1 (2026-12-22, src/rust/notes/traces_a.md): the glue modern/rust_traces_a.cpp owns the entry points and
// calls this writer, the Rust one, or both ([Debug] RustTraces); this writer is unchanged under its cpp_ names. grt_on
// and grt_depth stay here.
#define grt_gr_opengl_tcache_close cpp_grt_gr_opengl_tcache_close
#define grt_gr_opengl_texture_init cpp_grt_gr_opengl_texture_init
#define grt_gr_opengl_tcache_flush cpp_grt_gr_opengl_tcache_flush
#define grt_gr_opengl_tcache_frame cpp_grt_gr_opengl_tcache_frame
#define grt_gr_opengl_get_current_mode cpp_grt_gr_opengl_get_current_mode
#define grt_gr_opengl_close cpp_grt_gr_opengl_close
#define grt_gr_opengl_flip cpp_grt_gr_opengl_flip
#define grt_gr_opengl_clear cpp_grt_gr_opengl_clear
#define grt_gr_opengl_zbuffer_clear cpp_grt_gr_opengl_zbuffer_clear
#define grt_gr_opengl_set_viewport cpp_grt_gr_opengl_set_viewport
#define grt_gr_opengl_set_color cpp_grt_gr_opengl_set_color
#define grt_gr_opengl_init_context cpp_grt_gr_opengl_init_context
#define grt_gr_opengl_init cpp_grt_gr_opengl_init
#define grt_gr_opengl_tcache_set cpp_grt_gr_opengl_tcache_set
#define grt_gr_opengl_mark_texture_dirty cpp_grt_gr_opengl_mark_texture_dirty
#define grt_gr_opengl_tcache_free cpp_grt_gr_opengl_tcache_free
#define grt_gr_opengl_set_mode cpp_grt_gr_opengl_set_mode
#define grt_gr_opengl_page_in cpp_grt_gr_opengl_page_in
#define grt_gr_opengl_set_bitmap cpp_grt_gr_opengl_set_bitmap
#define grt_gr_opengl_apply_tint cpp_grt_gr_opengl_apply_tint
#define grt_gr_opengl_bitmap cpp_grt_gr_opengl_bitmap
#define grt_gr_opengl_line cpp_grt_gr_opengl_line
#define grt_gr_opengl_line_3d cpp_grt_gr_opengl_line_3d
#define grt_gr_opengl_tmapper cpp_grt_gr_opengl_tmapper
#define grt_gr_opengl_read_backbuffer cpp_grt_gr_opengl_read_backbuffer
#define grt_gr_opengl_set_fog cpp_grt_gr_opengl_set_fog
#define grt_gr_opengl_set_antialias cpp_grt_gr_opengl_set_antialias
#define grt_levelrender_draw_list cpp_grt_levelrender_draw_list
#define grt_gr_opengl_render_character_mesh cpp_grt_gr_opengl_render_character_mesh
#define modern_gr_trace_frame cpp_modern_gr_trace_frame
#endif

int grt_on = -1;            // -1: the keys not read yet; 0 off; 1 on (vk_dispatch.cpp tests it before each call)
int grt_depth;              // vk_dispatch.cpp: the nesting of back-end calls; only depth 0 is recorded

static FILE *grt_file;
static int grt_last, grt_before_epoch, grt_calls_all, grt_dump_from = -1, grt_dump_to = -1;
static int grt_epoch_seen = -1;

enum grt_kind {
    K_STATE, K_TCACHE_CLOSE, K_TEXTURE_INIT, K_TCACHE_FLUSH, K_TCACHE_FRAME, K_TCACHE_SET, K_MARK_DIRTY, K_TCACHE_FREE,
    K_GET_MODE, K_SET_MODE, K_PAGE_IN, K_SET_BITMAP, K_CLOSE, K_FLIP, K_CLEAR, K_ZCLEAR, K_SET_VIEWPORT, K_APPLY_TINT,
    K_BITMAP, K_SET_COLOR, K_LINE, K_LINE_3D, K_TMAPPER, K_READ_BACK, K_SET_FOG, K_SET_AA, K_INIT_CONTEXT, K_INIT,
    K_LEVEL, K_MESH, K_COUNT
};
static const char *const grt_names[K_COUNT] = {
    "state", "tcache_close", "texture_init", "tcache_flush", "tcache_frame", "tcache_set", "mark_dirty", "tcache_free",
    "get_mode", "set_mode", "page_in", "set_bitmap", "close", "flip", "clear", "zclear", "set_viewport", "apply_tint",
    "bitmap", "set_color", "line", "line_3d", "tmapper", "read_back", "set_fog", "set_aa", "init_context", "init",
    "level", "mesh"
};

struct grt_hasher {
    unsigned long long h;
    void reset() { h = 1469598103934665603ull; }
    void bytes(const void *p, size_t n)
    {
        const unsigned char *b = (const unsigned char *)p;
        for (size_t k = 0; k < n; k++)
            h = (h ^ b[k]) * 1099511628211ull;
    }
    // Bulk data (vertex arrays): eight bytes a step, then the tail; still order- and value-exact.
    void bulk(const void *p, size_t n)
    {
        i((int)n);
        if (!p)
            return;
        const unsigned char *b = (const unsigned char *)p;
        size_t k = 0;
        for (; k + 8 <= n; k += 8) {
            unsigned long long w;
            memcpy(&w, b + k, 8);
            h = (h ^ w) * 1099511628211ull;
            h ^= h >> 29;
        }
        bytes(b + k, n - k);
    }
    void i(int v) { bytes(&v, sizeof v); }
    // Every NaN alike: its sign and payload follow the compiler's order of operands, not the game (the world map's landmark
    // arrow has NaN corners for one frame after the load; writer-ls-worldmap-khosani frame 305, 2026-12-18).
    void f(float v)
    {
        unsigned u;
        memcpy(&u, &v, 4);
        if ((u & 0x7fffffff) > 0x7f800000)
            u = 0x7fc00000;
        bytes(&u, 4);
    }
    void s(const char *t)
    {
        size_t n = t ? strlen(t) : 0;
        i((int)n);
        bytes(t, n);
    }
};

static grt_hasher grt_frame, grt_call;
static int grt_frame_calls;
static int grt_kind_n[K_COUNT];
static unsigned long long grt_kind_h[K_COUNT];
static int grt_cur_kind;
static bool grt_dumping;           // C lines for this frame
static char grt_det[640];          // the current call's readable arguments (only while dumping)
static int grt_detn;

// The gr_screen fields the back ends read for drawing: offset_x .. clip_height and clip_left .. tint_b (not the
// back-end-set sizes, bit depth or max bitmap size).
struct grt_state_t {
    unsigned char a[0x3c - 0x2c];
    unsigned char b[0xa0 - 0x44];
};
static grt_state_t grt_last_state;
static bool grt_have_state;
static int grt_state_epoch = -1;

static void grt_det_add(const char *fmt, ...)
{
    if (!grt_dumping || grt_detn >= (int)sizeof grt_det - 1)
        return;
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(grt_det + grt_detn, sizeof grt_det - 1 - grt_detn, fmt, ap);
    va_end(ap);
    if (n < 0)
        grt_detn = sizeof grt_det - 1;
    else
        grt_detn += n;
    grt_det[grt_detn] = 0;
}

static const char *grt_bm_name(int bm)
{
    if (bm < 0 || bm >= MAX_BITMAPS)
        return "-";
    const char *n = bm_get_filename(bm);
    return n && n[0] ? n : "?";
}

// A bitmap by name and size (the handle itself may differ between builds that create bitmaps in another order).
static void grt_bm(int bm)
{
    grt_call.i(bm < 0 ? -1 : 0);
    if (bm < 0 || bm >= MAX_BITMAPS)
        return;
    grt_call.s(grt_bm_name(bm));
    int w = 0, h = 0;
    bm_get_dimensions(bm, &w, &h);
    grt_call.i(w);
    grt_call.i(h);
    // An animated texture: which of its frames is shown now (1..n; round 10). The name alone hid a clock that differed
    // between runs: the water and the glows drew other pixels under an identical trace.
    int anim = bm_get_current_frame(bm) - bm_handle_to_index(bm);
    if (anim > 0)
        grt_call.i(anim);
    char word[48];
    const char *n = grt_bm_name(bm);
    size_t k = 0;
    for (; n[k] && k < sizeof word - 1; k++)
        word[k] = (n[k] <= ' ' || n[k] >= 0x7f) ? '_' : n[k];
    word[k] = 0;
    grt_det_add(" bm %d:%s:%dx%d", bm, word, w, h);
    if (anim > 0)
        grt_det_add(" frame %d", anim);
}

static void grt_mode(gr::Mode m)
{
    unsigned v;
    memcpy(&v, &m, sizeof v);
    grt_call.i((int)v);
    grt_det_add(" mode %x", v);
}

static void grt_init()
{
    grt_on = 0;
    if (!modern_host() || modern_ini_int("Debug", "GrTrace", 0) == 0)
        return;
    grt_last = modern_ini_int("Debug", "GrTraceLast", 0);
    grt_before_epoch = modern_ini_int("Debug", "GrTraceBeforeEpoch", 0);
    grt_calls_all = modern_ini_int("Debug", "GrTraceCalls", 0);
    grt_dump_from = modern_ini_int("Debug", "GrTraceDumpFrom", -1);
    grt_dump_to = modern_ini_int("Debug", "GrTraceDumpTo", -1);
    char name[MAX_PATH], path[MAX_PATH];
    modern_ini_str("Debug", "GrTraceFile", "agent\\grtrace.txt", name, sizeof name);
    if (name[0] && (name[1] == ':' || (name[0] == '\\' && name[1] == '\\')))
        _snprintf(path, MAX_PATH, "%s", name);
    else {
        char dir[MAX_PATH];
        _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
        dir[MAX_PATH - 1] = 0;
        CreateDirectoryA(dir, NULL);
        _snprintf(path, MAX_PATH, "%s\\%s", modern_dir(), name);
    }
    path[MAX_PATH - 1] = 0;
    grt_file = fopen(path, "w");
    if (!grt_file) {
        modern_log("gr trace: cannot write %s", path);
        return;
    }
    setvbuf(grt_file, NULL, _IOFBF, 1 << 20);
    fprintf(grt_file, "# grtrace 1\n");
    modern_log("gr trace: %s", path);
    grt_frame.reset();
    grt_on = 1;
}

static bool grt_recording()
{
    if (grt_on < 0)
        grt_init();
    if (grt_on <= 0)
        return false;
    if (gl_shim_mode() == 2)        // check mode's Rust side (modern/gl_shims.h): the C++ side's calls were recorded
        return false;
    if (exp_repro_epochs == 0 && !grt_before_epoch)
        return false;
    if (grt_last > 0 && exp_repro_frame > grt_last)
        return false;
    if (exp_repro_epochs != grt_state_epoch) {
        grt_state_epoch = exp_repro_epochs;
        grt_have_state = false;     // each epoch's first record states the drawing state in full
    }
    return true;
}

static void grt_end();

static void grt_begin_raw(int kind)
{
    grt_cur_kind = kind;
    grt_call.reset();
    grt_call.i(kind);
    grt_detn = 0;
    grt_det[0] = 0;
}

// Before each call: the drawing state, when it changed since the last record.
static void grt_begin(int kind)
{
    grt_dumping = grt_calls_all || (exp_repro_frame >= grt_dump_from && exp_repro_frame <= grt_dump_to);
    grt_state_t st;
    memcpy(st.a, (const unsigned char *)&gr_screen + 0x2c, sizeof st.a);
    memcpy(st.b, (const unsigned char *)&gr_screen + 0x44, sizeof st.b);
    if (!grt_have_state || memcmp(&st, &grt_last_state, sizeof st)) {
        grt_last_state = st;
        grt_have_state = true;
        grt_begin_raw(K_STATE);
        grt_call.bytes(&st, sizeof st);
        grt_det_add(" off %d,%d clip %d,%d,%d,%d wh %d,%d color %d,%d,%d,%d tex %d,%d fog %d %d,%d,%d %g,%g tint %d %g,%g,%g",
                    gr_screen.offset_x, gr_screen.offset_y, gr_screen.clip_left, gr_screen.clip_top,
                    gr_screen.clip_right, gr_screen.clip_bottom, gr_screen.clip_width, gr_screen.clip_height,
                    gr_color.r, gr_color.g, gr_color.b, gr_color.a, gr_texture, gr_texture_2, gr_fog_enabled ? 1 : 0,
                    gr_fog_color.r, gr_fog_color.g, gr_fog_color.b, gr_fog_near, gr_fog_far, gr_tint_enabled ? 1 : 0,
                    gr_tint_r, gr_tint_g, gr_tint_b);
        grt_end();
    }
    grt_begin_raw(kind);
}

static void grt_end()
{
    unsigned long long h = grt_call.h;
    grt_frame.bytes(&h, sizeof h);
    int k = grt_cur_kind;
    grt_kind_n[k]++;
    grt_kind_h[k] = (grt_kind_h[k] ^ h) * 1099511628211ull;
    if (grt_dumping)
        fprintf(grt_file, "C %d %d %s %016llx%s\n", exp_repro_frame, grt_frame_calls, grt_names[k], h, grt_det);
    grt_frame_calls++;
}

static void grt_simple(int kind)
{
    if (!grt_recording())
        return;
    grt_begin(kind);
    grt_end();
}

// Parts of a composite call (level, mesh): each hashed on its own, folded into the call's hash, and printed in the C
// lines as label:hash8, so a dump names the part that differs.
static grt_hasher grt_saved;
static void grt_part_begin()
{
    grt_saved = grt_call;
    grt_call.reset();
}
static void grt_part_end(const char *label)
{
    unsigned long long p = grt_call.h;
    grt_call = grt_saved;
    grt_call.bytes(&p, sizeof p);
    grt_det_add(" %s:%08x", label, (unsigned)(p ^ (p >> 32)));
}

static void grt_view()
{
    grt_call.bytes(&gr_view_pos, sizeof gr_view_pos);
    grt_call.bytes(&gr_view_matrix, sizeof gr_view_matrix);
    grt_call.f(gr_projection_xmul);
    grt_call.f(gr_projection_ymul);
    grt_call.i(gr_far_clip_enabled ? 1 : 0);
    grt_call.f(gr_far_clip_z);
}

// ---- the entry points (called by modern/vk_dispatch.cpp at depth 0, before the call) --------------------------------

void grt_gr_opengl_tcache_close() { grt_simple(K_TCACHE_CLOSE); }
void grt_gr_opengl_texture_init() { grt_simple(K_TEXTURE_INIT); }
void grt_gr_opengl_tcache_flush() { grt_simple(K_TCACHE_FLUSH); }
void grt_gr_opengl_tcache_frame() { grt_simple(K_TCACHE_FRAME); }
void grt_gr_opengl_get_current_mode() { grt_simple(K_GET_MODE); }
void grt_gr_opengl_close() { grt_simple(K_CLOSE); }
void grt_gr_opengl_flip() { grt_simple(K_FLIP); }
void grt_gr_opengl_clear() { grt_simple(K_CLEAR); }
void grt_gr_opengl_zbuffer_clear() { grt_simple(K_ZCLEAR); }
void grt_gr_opengl_set_viewport() { grt_simple(K_SET_VIEWPORT); }
void grt_gr_opengl_set_color() { grt_simple(K_SET_COLOR); }
void grt_gr_opengl_init_context(HWND) { grt_simple(K_INIT_CONTEXT); }
void grt_gr_opengl_init(HWND) { grt_simple(K_INIT); }

void grt_gr_opengl_tcache_set(int bm, float *, float *, int stage)
{
    if (!grt_recording())
        return;
    grt_begin(K_TCACHE_SET);
    grt_bm(bm);
    grt_call.i(stage);
    grt_det_add(" stage %d", stage);
    grt_end();
}

static void grt_bm_call(int kind, int bm)
{
    if (!grt_recording())
        return;
    grt_begin(kind);
    grt_bm(bm);
    grt_end();
}
void grt_gr_opengl_mark_texture_dirty(int bm) { grt_bm_call(K_MARK_DIRTY, bm); }
void grt_gr_opengl_tcache_free(int bm) { grt_bm_call(K_TCACHE_FREE, bm); }

void grt_gr_opengl_set_mode(gr::Mode mode)
{
    if (!grt_recording())
        return;
    grt_begin(K_SET_MODE);
    grt_mode(mode);
    grt_end();
}

void grt_gr_opengl_page_in(int bm, int stage)
{
    if (!grt_recording())
        return;
    grt_begin(K_PAGE_IN);
    grt_bm(bm);
    grt_call.i(stage);
    grt_det_add(" stage %d", stage);
    grt_end();
}

void grt_gr_opengl_set_bitmap(gr::Mode mode, int bm, int stage)
{
    if (!grt_recording())
        return;
    grt_begin(K_SET_BITMAP);
    grt_mode(mode);
    grt_bm(bm);
    grt_call.i(stage);
    grt_det_add(" stage %d", stage);
    grt_end();
}

void grt_gr_opengl_apply_tint(ubyte *rgb)
{
    if (!grt_recording())
        return;
    grt_begin(K_APPLY_TINT);
    if (rgb) {
        grt_call.bytes(rgb, 3);
        grt_det_add(" rgb %d,%d,%d", rgb[0], rgb[1], rgb[2]);
    }
    grt_end();
}

void grt_gr_opengl_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
{
    if (!grt_recording())
        return;
    grt_begin(K_BITMAP);
    int v[8] = { x, y, w, h, sx, sy, sw, sh };
    grt_call.bytes(v, sizeof v);
    grt_det_add(" at %d,%d %dx%d src %d,%d %dx%d", x, y, w, h, sx, sy, sw, sh);
    grt_bm(bm);
    grt_mode(mode);
    grt_end();
}

void grt_gr_opengl_line(float x1, float y1, float x2, float y2, gr::Mode mode)
{
    if (!grt_recording())
        return;
    grt_begin(K_LINE);
    grt_call.f(x1); grt_call.f(y1); grt_call.f(x2); grt_call.f(y2);
    grt_det_add(" %g,%g %g,%g", x1, y1, x2, y2);
    grt_mode(mode);
    grt_end();
}

// The fields of a projected vertex the OpenGL back end reads (gr_opengl_tmapper / gr_opengl_line_3d); the rest may
// be stale stack data.
static void grt_vertex(const gr_vertex *v, bool multi, int idx)
{
    if (!v) {
        grt_call.i(-1);
        return;
    }
    int fl = v->_unk1a;
    grt_call.f(v->sx); grt_call.f(v->sy); grt_call.f(v->z);
    grt_call.i(fl);
    if (fl & 1) {
        grt_call.f(v->u); grt_call.f(v->v); grt_call.f(v->sw);
    }
    if (fl & 4) {
        grt_call.i(v->r); grt_call.i(v->g); grt_call.i(v->b);
    }
    if (fl & 8)
        grt_call.i(v->a);
    if (multi) {
        grt_call.f(v->u2); grt_call.f(v->v2);
    }
    if (idx < 4) {
        grt_det_add(" v%d %g,%g,%g f%x", idx, v->sx, v->sy, v->z, fl);
        if (fl & 1)
            grt_det_add(" uv %g,%g", v->u, v->v);
        if (fl & 4)
            grt_det_add(" rgb %d,%d,%d", v->r, v->g, v->b);
        if (fl & 8)
            grt_det_add(" a %d", v->a);
    }
}

void grt_gr_opengl_line_3d(gr_vertex *v1, gr_vertex *v2, gr::Mode mode)
{
    if (!grt_recording())
        return;
    grt_begin(K_LINE_3D);
    grt_mode(mode);
    grt_vertex(v1, false, 0);
    grt_vertex(v2, false, 1);
    grt_end();
}

void grt_gr_opengl_tmapper(int nv, gr_vertex **verts, gr::Mode mode)
{
    if (!grt_recording())
        return;
    grt_begin(K_TMAPPER);
    grt_call.i(nv);
    grt_det_add(" nv %d", nv);
    grt_mode(mode);
    bool multi = mode.is_multitexture();
    grt_bm(gr_texture);
    if (multi)
        grt_bm(gr_texture_2);
    for (int k = 0; k < nv && verts; k++)
        grt_vertex(verts[k], multi, k);
    grt_end();
}

void grt_gr_opengl_read_backbuffer(int x, int y, int w, int h, ubyte *)
{
    if (!grt_recording())
        return;
    grt_begin(K_READ_BACK);
    int v[4] = { x, y, w, h };
    grt_call.bytes(v, sizeof v);
    grt_det_add(" %d,%d %dx%d", x, y, w, h);
    grt_end();
}

void grt_gr_opengl_set_fog(int set_range)
{
    if (!grt_recording())
        return;
    grt_begin(K_SET_FOG);
    grt_call.i(set_range);
    grt_det_add(" range %d", set_range);
    grt_end();
}

void grt_gr_opengl_set_antialias(bool on)
{
    if (!grt_recording())
        return;
    grt_begin(K_SET_AA);
    grt_call.i(on ? 1 : 0);
    grt_end();
}

// The level geometry: everything levelrender_draw_list_opengl reads from its object and the view.
void grt_levelrender_draw_list(lobj *l, int alpha, unsigned int num_lights, attached_light **lights)
{
    if (!grt_recording())
        return;
    grt_begin(K_LEVEL);
    grt_call.i(alpha);
    grt_call.i((int)num_lights);
    if (!l) {
        grt_call.i(-1);
        grt_end();
        return;
    }
    grt_call.s(l->name);
    grt_call.i((int)l->flags);
    grt_part_begin();
    grt_view();
    grt_call.f(Small_mesh_threshold);
    grt_part_end("view");
    grt_part_begin();
    for (unsigned int k = 0; k < num_lights && lights; k++) {
        const gr_light *g = (const gr_light *)lights[k];
        if (!g) {
            grt_call.i(-1);
            continue;
        }
        grt_call.bytes(&g->pos, sizeof g->pos);
        grt_call.f(g->r); grt_call.f(g->g); grt_call.f(g->b);
        grt_call.f(g->intensity);
        grt_call.i(g->has_range ? 1 : 0);
        grt_call.f(g->range_near); grt_call.f(g->range_far);
    }
    grt_part_end("lights");
    const s3d_geometry *m = l->mesh;
    int nv = 0, nf = 0;
    if (m) {
        nv = m->num_vertices;
        nf = m->num_faces;
        grt_call.i(nv); grt_call.i(nf); grt_call.i(m->num_groups);
        grt_call.f(m->_unk30);
        grt_part_begin();
        if (nv > 0) {
            grt_call.bulk(m->vertices, (size_t)nv * sizeof(vector3));
            grt_call.bulk(m->normals, (size_t)nv * sizeof(vector3));
            grt_call.bulk(m->uvs, (size_t)nv * sizeof(vector2));
            grt_call.bulk(m->vertex_dup, (size_t)nv * sizeof(short));
        }
        grt_part_end("geom");
        grt_part_begin();
        if (nv > 0)
            grt_call.bulk(l->vertex_rgb, (size_t)nv * 3);
        grt_part_end("rgb");
        grt_part_begin();
        if (nf > 0) {
            // Field by field (round 9, 2026-12-18): the loader never writes lobj_face::_pad2, so its 8 raw bytes
            // carried stale mempool contents that differed between test folders (R9 game agent's GrTrace finding).
            for (int f = 0; f < nf; f++) {
                grt_call.i(l->faces[f].texture);
                grt_call.i(l->faces[f].lightmap);
                grt_call.i(l->faces[f]._unk7);
            }
            grt_call.bulk(m->faces, (size_t)nf * sizeof(s3d_face));
        }
        grt_part_end("faces");
        if (m->num_groups > 0)
            grt_call.bulk(m->groups, (size_t)m->num_groups * sizeof(s3d_render_group));
        // Each group's texture, as the draw list picks it (the first face's), with an animated one's current frame.
        grt_part_begin();
        for (int g = 0, fb = 0; g < m->num_groups; fb += m->groups[g].num_faces, g++)
            if (fb < nf && l->faces[fb].texture)
                grt_bm(level_texture_bms[l->faces[fb].texture - 1]);
        grt_part_end("tex");
    }
    char word[40];
    size_t k = 0;
    for (const char *n = l->name ? l->name : "~"; n[k] && k < sizeof word - 1; k++)
        word[k] = (n[k] <= ' ' || n[k] >= 0x7f) ? '_' : n[k];
    word[k] = 0;
    grt_det_add(" lobj %s flags %x alpha %d lights %u verts %d faces %d", word, l->flags, alpha, num_lights, nv, nf);
    grt_end();
}

// The characters: what gr_opengl_render_character_mesh reads besides the light table.
void grt_gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                         int has_instance, int a7, int a8)
{
    if (!grt_recording())
        return;
    grt_begin(K_MESH);
    int v[4] = { a5, has_instance, a7, a8 };
    grt_call.bytes(v, sizeof v);
    if (!mesh) {
        grt_call.i(-1);
        grt_end();
        return;
    }
    grt_part_begin();
    if (pos)
        grt_call.bytes(pos, sizeof *pos);
    if (orient)
        grt_call.bytes(orient, sizeof *orient);
    grt_part_end("place");
    grt_part_begin();
    grt_view();
    grt_part_end("view");
    grt_part_begin();
    // Only the fields the renderer reads: _unk08 (alpha), model_prefix (an int mask in a pointer field, D1711), the
    // appearance table, and the tint only for the effect pass (vfx_render_bitmap). The constructor leaves +0x0c and
    // the tint unset, and the item meshes' descriptions are stack locals: hashing them gave run-to-run differences
    // (Observed 2026-12-16, frames 1-4 of combat-golems).
    if (light) {
        grt_call.i(light->_unk08);
        grt_call.i((int)(intptr_t)light->model_prefix);
        grt_call.i(light->appearance ? 1 : 0);
    }
    grt_call.i(vfx_render_bitmap >= 0 ? 1 : 0);
    if (vfx_render_bitmap >= 0) {
        grt_bm(vfx_render_bitmap);
        if (light)
            grt_call.bytes(light->tint, 3);
    }
    grt_part_end("light");
    // A mesh without submeshes draws nothing, and its loader may leave num_vertices unset (heap bytes: the same in every run
    // of one exe in one folder, other in another; writer-spells-summon-console from frame 1,440, 2026-12-18).
    int nv = mesh->num_submeshes > 0 ? mesh->num_vertices : 0;
    grt_call.i(nv);
    grt_call.i(mesh->num_submeshes);
    if (mesh->num_submeshes > 0) {
        grt_call.bytes(&mesh->center, sizeof mesh->center);
        grt_call.f(mesh->radius);
    } else {
        grt_det_add(" (no submeshes; not hashed: center %g,%g,%g radius %g)", mesh->center.x, mesh->center.y, mesh->center.z, mesh->radius);
    }
    for (int k = 0; k < mesh->num_submeshes && mesh->submeshes; k++) {
        const vim_submesh *sm = &mesh->submeshes[k];
        grt_call.i(sm->_unk18);
        grt_call.i(sm->size0); grt_call.i(sm->size1);
        if (sm->size1 == 0 || sm->_unk18 < 0)
            continue;
        grt_part_begin();
        int tex = light && light->appearance ? ((int *)light->appearance)[sm->_unk18] : mesh->textures[sm->_unk18];
        grt_bm(tex);
        int n = sm->size0 <= CA_MAX_MESH_VERTS ? sm->size0 : CA_MAX_MESH_VERTS;
        grt_call.bulk(sm->block0, (size_t)n * sizeof(vector3));
        grt_call.bulk(sm->block1, (size_t)n * sizeof(vector3));
        grt_call.bulk(sm->block2, (size_t)n * 2 * sizeof(float));
        grt_call.bulk(sm->block4, (size_t)n * sizeof(short));
        if (sm->block5)
            grt_call.bulk(sm->block5, (size_t)n * 8);
        grt_call.bulk(sm->block3, (size_t)sm->size1 * sizeof(ca_mesh_tri));
        char lab[8];
        _snprintf(lab, sizeof lab, "s%d", k);
        lab[sizeof lab - 1] = 0;
        grt_part_end(lab);
    }
    character_instance *ci = has_instance ? ca_render_instance : NULL;
    if (ci) {
        grt_part_begin();
        grt_call.i(ci->action_anim); grt_call.i(ci->state_anim); grt_call.i(ci->frame);
        grt_call.f(ci->phase);
        int anim = ci->action_anim > -1 ? ci->action_anim : ci->state_anim;
        // Only the character's own animations: alloc_buffers sets no other entry of times[] (heap bytes; 2026-12-18).
        if (ci->times && ci->character && anim > -1 && anim < ci->character->num_anims)
            grt_call.i(ci->times[anim]);
        grt_part_end("anim");
        // The skin matrices: as many as the instance allocated (character_instance::alloc_buffers: its character's
        // current mesh's bones), not more than this mesh has.
        int nb = mesh->skin.num_bones, nc = -1;
        if (ci->character && ci->character->mesh && ci->character->mesh->skin)
            nc = ci->character->mesh->skin->num_bones;
        if (nc >= 0 && nc < nb)
            nb = nc;
        grt_part_begin();
        if (ci->skin_matrices && nb > 0 && nb <= 512)
            grt_call.bulk(ci->skin_matrices, (size_t)nb * sizeof(matrix43));
        grt_part_end("skin");
        grt_det_add(" bones %d/%d", mesh->skin.num_bones, nc);
    }
    grt_det_add(" verts %d subs %d inst %d a5 %d a7 %d a8 %d", nv, mesh->num_submeshes,
                ci ? 1 : 0, a5, a7, a8);
    if (pos)
        grt_det_add(" pos %g,%g,%g", pos->x, pos->y, pos->z);
    if (ci)
        grt_det_add(" anim %d/%d frame %d", ci->action_anim, ci->state_anim, ci->frame);
    grt_end();
}

// ---- once per game frame, from exp_frame_end (experimental/exp_hooks.cpp) -------------------------------------------

static void grt_frame_reset()
{
    grt_frame.reset();
    grt_frame_calls = 0;
    memset(grt_kind_n, 0, sizeof grt_kind_n);
    for (int k = 0; k < K_COUNT; k++)
        grt_kind_h[k] = 1469598103934665603ull;
}

void modern_gr_trace_frame()
{
    gl_trace_frame();       // [Debug] GlTrace (modern/gl_shims.cpp), at the same frame boundary
    if (grt_on < 0)
        grt_init();
    if (grt_on <= 0)
        return;
    int epoch = exp_repro_epochs, frame = exp_repro_frame;
    if ((epoch == 0 && !grt_before_epoch) || (grt_last > 0 && frame > grt_last)) {
        grt_frame_reset();
        return;
    }
    if (epoch != grt_epoch_seen) {
        grt_epoch_seen = epoch;
        fprintf(grt_file, "E %d\n", epoch);
    }
    fprintf(grt_file, "F %d h %016llx n %d", frame, grt_frame.h, grt_frame_calls);
    for (int k = 0; k < K_COUNT; k++)
        if (grt_kind_n[k])
            fprintf(grt_file, " | %s %d %08x", grt_names[k], grt_kind_n[k],
                    (unsigned)(grt_kind_h[k] ^ (grt_kind_h[k] >> 32)));
    fputc('\n', grt_file);
    grt_frame_reset();
    fflush(grt_file);   // every frame: the run may end by the process being stopped
}

#endif // FIXED_BUILD && MODERN_BUILD && _WIN64
