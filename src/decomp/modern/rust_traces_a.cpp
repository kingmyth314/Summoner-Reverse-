// The Rust port, round 14 stage 1 (2026-12-22): the glue of the instrument lane traces_a, the screen trace
// (modern/screen_trace.cpp), GrTrace (modern/gr_trace.cpp) and PixTrace (modern/pix_trace.cpp), for tools/link-build.mjs
// --rust / --rust-check / --retire. Empty without RUST_TRACES_A. Not original code. Notes: src/rust/notes/traces_a.md.
//
// Under RUST_TRACES_A the three C++ writers stay compiled whole, their public names renamed cpp_* (a #define block at
// the top of each), and this file defines the public names. [Debug] RustTraces (helper_a's switch, read once at
// start-up) picks the writer:
//   0  the C++ writers alone (the default during stage 1), as without RUST_TRACES_A;
//   1  the Rust writers alone (src/rust/pathfinding/src/traces_a.rs);
//   2  both: the same calls go to both writers, each writes its own file; the Rust one has ".rs" before the
//      extension (agent\screentrace.rs.txt, agent\grtrace.rs.txt, agent\pixtrace.rs.txt). The files must be equal.
// The game's data is read by the Rust through rs_traces_a_fields[] (include/engine/rust/traces_a_rust.h); the C++
// functions it needs (the ini, the log, the bitmap manager, a timer member) through the ta_* shims below.
#if defined(RUST_TRACES_A) && !defined(RUST_TRACES_A_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <stddef.h>
#include <type_traits>
#include "vsdk/vsdk.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "vsdk/gr/unnamed_gr_3d_0x50d9b0.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/unnamed_ca_mesh_0x50af80.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "vsdk/geom/vfx.h"
#include "modern/modern.h"
#include "modern/gl_shims.h"
#include "experimental/experimental.h"
#include "vsdk/ui/ui.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/unnamed_item_info_popup_0x418580.h"
#include "summoner/interface/new_pickup.h"
#include "vsdk/ui/window.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "vsdk/os/timestamp.h"
#include "summoner/automap.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"
#include "summoner/interface/new_automap.h"
#include "summoner/interface/new_tutorial.h"
#include "summoner/multi/multisave.h"
#include "modern/screen_trace_data.h"
#include "engine/rust/traces_a_rust.h"

extern "C" unsigned gl_shim_clears;     // modern/gl_shims.cpp

// The game state both screen-trace writers read (round 14 stage 2, 2026-12-22, helper): one copy per frame, taken in
// modern_screen_trace_frame before either writer runs; the C++ writer and the Rust one (G_STATE, G_STATE_PENDING of the
// field table) read the copy. gameseq_state_cur / _pending can change between the two writers' reads: the agent thread's
// quit command calls gameseq_set_state(3) on its own thread (stage 1's gate: writer-files-save-reload, frame 2042, after
// the scenario's end: the C++ read pending 0, the Rust pending 1).
extern "C" {
int st_snap_state_cur;
bool st_snap_state_pending;
}

// ---- the shims ----
extern "C" int ta_host(void) { return modern_host() ? 1 : 0; }
extern "C" int ta_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
extern "C" void ta_ini_str(const char *sec, const char *key, const char *def, char *out, int size)
{
    modern_ini_str(sec, key, def, out, size);
}
extern "C" const char *ta_dir(void) { return modern_dir(); }
extern "C" void ta_log(const char *line) { modern_log("%s", line); }
extern "C" int ta_gl_shim_mode(void) { return gl_shim_mode(); }
#ifndef RUST_TRACES_A_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" const char *ta_bm_filename(int bm) { return bm_get_filename(bm); }
extern "C" void ta_bm_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
#endif
extern "C" int ta_bm_anim_frame(int bm) { return bm_get_current_frame(bm) - bm_handle_to_index(bm); }
extern "C" int ta_credits_timer_valid(void) { return credits_timer.valid() ? 1 : 0; }
// The bit fields of lobj_face (+0x04: lightmap, 24 bits, then _unk7, 8 bits), which offsetof cannot name: the dword a
// face with lightmap -2 and _unk7 5 holds. The Rust reads the dword and checks this value first (0x05fffffe).
extern "C" int ta_lobj_face_probe(void)
{
    lobj_face f;
    memset(&f, 0, sizeof f);
    f.lightmap = -2;
    f._unk7 = 5;
    int w;
    memcpy(&w, (const char *)&f + 4, 4);
    return w;
}

// [Debug] RustTraces, once. With RUST_TRACES_A_RETIRED (link-build --retire traces_a: the C++ writers are not compiled, the
// rehearsal of round 14) always 1, and every call of a C++ writer below (CPP_W) is left out.
#ifdef RUST_TRACES_A_RETIRED
#define CPP_W(call) ((void)0)
#define CPP_W_BOOL(call) false
#else
#define CPP_W(call) call
#define CPP_W_BOOL(call) (call)
#endif
extern "C" int ta_rust_traces(void)
{
    static int mode = -1;
    if (mode < 0) {
        mode = modern_rust_traces();
        if (mode < 0 || mode > 2)
            mode = 0;
#ifdef RUST_TRACES_A_RETIRED
        mode = 1;
#endif
    }
    return mode;
}

// ---- the field table (the harness's device, engine/rust/harness_rust.h) ----
enum { TK_INT, TK_UINT, TK_F32, TK_F64, TK_PTR, TK_BOOL, TK_OTHER, TK_CONST };
struct ta_field {
    const char *name;
    long long v;
    int size;
    int kind;
};
template <class T, bool E = std::is_enum<T>::value> struct ta_int { static const int k = std::is_signed<T>::value ? TK_INT : TK_UINT; };
template <class T> struct ta_int<T, true> { static const int k = std::is_signed<typename std::underlying_type<T>::type>::value ? TK_INT : TK_UINT; };
template <class T> constexpr int ta_kind()
{
    typedef typename std::remove_cv<T>::type U;
    return std::is_same<U, bool>::value ? TK_BOOL
         : std::is_same<U, float>::value ? TK_F32
         : std::is_same<U, double>::value ? TK_F64
         : std::is_pointer<U>::value ? TK_PTR
         : (std::is_integral<U>::value || std::is_enum<U>::value) ? ta_int<U>::k
         : TK_OTHER;
}
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
#define TA_F(N, T, M) { #N, (long long)offsetof(T, M), (int)sizeof(((T *)0)->M), ta_kind<std::remove_reference<decltype(((T *)0)->M)>::type>() },
#define TA_G(N, X) { #N, (long long)(size_t)&(X), (int)sizeof(X), ta_kind<std::remove_reference<decltype(X)>::type>() },
#define TA_S(N, T) { #N, (long long)sizeof(T), 0, TK_CONST },
#define TA_K(N, V) { #N, (long long)(V), 0, TK_CONST },
extern "C" const ta_field rs_traces_a_fields[] = { TRACES_A_FIELDS(TA_F, TA_G, TA_S, TA_K) };
#pragma clang diagnostic pop
extern "C" const int rs_traces_a_field_count = (int)(sizeof rs_traces_a_fields / sizeof rs_traces_a_fields[0]);
static_assert(sizeof(ta_field) == 24, "ta_field");

// ---- the screen trace ----
void cpp_modern_screen_trace_frame();
#ifndef RUST_TRACES_A_RETIRED
extern void (*cpp_exp_ui_draw_hook)(char kind, int bm, const char *text, const int *iv, int ni, const float *fv, int nf,
                                    const gr::Mode *mode);
#else
static void (*const cpp_exp_ui_draw_hook)(char, int, const char *, const int *, int, const float *, int, const gr::Mode *) = NULL;
#endif
void (*exp_ui_draw_hook)(char kind, int bm, const char *text, const int *iv, int ni, const float *fv, int nf,
                         const gr::Mode *mode);
static bool ta_rs_draws;

// Both writers' draw records, the C++ one first (the order of the two does not matter: each keeps its own).
static void ta_draw(char kind, int bm, const char *text, const int *iv, int ni, const float *fv, int nf,
                    const gr::Mode *mode)
{
    if (cpp_exp_ui_draw_hook)
        CPP_W(cpp_exp_ui_draw_hook(kind, bm, text, iv, ni, fv, nf, mode));
    if (ta_rs_draws)
        rs_screen_trace_draw(kind, bm, text, iv, ni, fv, nf, (const unsigned *)mode);
}

void modern_screen_trace_frame()
{
    st_snap_state_cur = gameseq_state_cur;
    st_snap_state_pending = gameseq_state_pending;
    int m = ta_rust_traces();
    if (m != 1)
        CPP_W(cpp_modern_screen_trace_frame());   // its first call reads the keys and sets cpp_exp_ui_draw_hook
    if (m != 0) {
        rs_screen_trace_frame();
        ta_rs_draws = rs_screen_trace_draws_on() != 0;
    }
    exp_ui_draw_hook = cpp_exp_ui_draw_hook || ta_rs_draws ? ta_draw : NULL;
}

// ---- GrTrace (vk_dispatch.cpp calls these at depth 0 while grt_on != 0) ----
#ifdef RUST_TRACES_A_RETIRED
int grt_on = -1;            // gr_trace.cpp's, which is not compiled then
int grt_depth;
#else
extern int grt_on;
#endif
#define GRT_SIDES(cpp_call, rs_call) \
    { \
        int m = ta_rust_traces(); \
        if (m != 1) \
            CPP_W(cpp_call); \
        if (m != 0) { \
            rs_call; \
            if (m == 1) \
                grt_on = rs_gr_trace_on(); \
        } \
    }
enum { K_STATE, K_TCACHE_CLOSE, K_TEXTURE_INIT, K_TCACHE_FLUSH, K_TCACHE_FRAME, K_TCACHE_SET, K_MARK_DIRTY, K_TCACHE_FREE,
       K_GET_MODE, K_SET_MODE, K_PAGE_IN, K_SET_BITMAP, K_CLOSE, K_FLIP, K_CLEAR, K_ZCLEAR, K_SET_VIEWPORT, K_APPLY_TINT,
       K_BITMAP, K_SET_COLOR, K_LINE, K_LINE_3D, K_TMAPPER, K_READ_BACK, K_SET_FOG, K_SET_AA, K_INIT_CONTEXT, K_INIT,
       K_LEVEL, K_MESH };
#define GRT_SIMPLE(name, kind) \
    void cpp_grt_##name(); \
    void grt_##name() GRT_SIDES(cpp_grt_##name(), rs_grt_simple(kind))
GRT_SIMPLE(gr_opengl_tcache_close, K_TCACHE_CLOSE)
GRT_SIMPLE(gr_opengl_texture_init, K_TEXTURE_INIT)
GRT_SIMPLE(gr_opengl_tcache_flush, K_TCACHE_FLUSH)
GRT_SIMPLE(gr_opengl_tcache_frame, K_TCACHE_FRAME)
GRT_SIMPLE(gr_opengl_get_current_mode, K_GET_MODE)
GRT_SIMPLE(gr_opengl_close, K_CLOSE)
GRT_SIMPLE(gr_opengl_flip, K_FLIP)
GRT_SIMPLE(gr_opengl_clear, K_CLEAR)
GRT_SIMPLE(gr_opengl_zbuffer_clear, K_ZCLEAR)
GRT_SIMPLE(gr_opengl_set_viewport, K_SET_VIEWPORT)
GRT_SIMPLE(gr_opengl_set_color, K_SET_COLOR)
void cpp_grt_gr_opengl_init_context(HWND);
void grt_gr_opengl_init_context(HWND h) GRT_SIDES(cpp_grt_gr_opengl_init_context(h), rs_grt_simple(K_INIT_CONTEXT))
void cpp_grt_gr_opengl_init(HWND);
void grt_gr_opengl_init(HWND h) GRT_SIDES(cpp_grt_gr_opengl_init(h), rs_grt_simple(K_INIT))
void cpp_grt_gr_opengl_tcache_set(int bm, float *u, float *v, int stage);
void grt_gr_opengl_tcache_set(int bm, float *u, float *v, int stage)
    GRT_SIDES(cpp_grt_gr_opengl_tcache_set(bm, u, v, stage), rs_grt_tcache_set(bm, stage))
void cpp_grt_gr_opengl_mark_texture_dirty(int bm);
void grt_gr_opengl_mark_texture_dirty(int bm)
    GRT_SIDES(cpp_grt_gr_opengl_mark_texture_dirty(bm), rs_grt_bm_call(K_MARK_DIRTY, bm))
void cpp_grt_gr_opengl_tcache_free(int bm);
void grt_gr_opengl_tcache_free(int bm) GRT_SIDES(cpp_grt_gr_opengl_tcache_free(bm), rs_grt_bm_call(K_TCACHE_FREE, bm))
void cpp_grt_gr_opengl_set_mode(gr::Mode mode);
void grt_gr_opengl_set_mode(gr::Mode mode) GRT_SIDES(cpp_grt_gr_opengl_set_mode(mode), rs_grt_set_mode(mode.value))
void cpp_grt_gr_opengl_page_in(int bm, int stage);
void grt_gr_opengl_page_in(int bm, int stage) GRT_SIDES(cpp_grt_gr_opengl_page_in(bm, stage), rs_grt_page_in(bm, stage))
void cpp_grt_gr_opengl_set_bitmap(gr::Mode mode, int bm, int stage);
void grt_gr_opengl_set_bitmap(gr::Mode mode, int bm, int stage)
    GRT_SIDES(cpp_grt_gr_opengl_set_bitmap(mode, bm, stage), rs_grt_set_bitmap(mode.value, bm, stage))
void cpp_grt_gr_opengl_apply_tint(ubyte *rgb);
void grt_gr_opengl_apply_tint(ubyte *rgb) GRT_SIDES(cpp_grt_gr_opengl_apply_tint(rgb), rs_grt_apply_tint(rgb))
void cpp_grt_gr_opengl_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode);
void grt_gr_opengl_bitmap(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode)
    GRT_SIDES(cpp_grt_gr_opengl_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode),
              rs_grt_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode.value))
void cpp_grt_gr_opengl_line(float x1, float y1, float x2, float y2, gr::Mode mode);
void grt_gr_opengl_line(float x1, float y1, float x2, float y2, gr::Mode mode)
    GRT_SIDES(cpp_grt_gr_opengl_line(x1, y1, x2, y2, mode), rs_grt_line(x1, y1, x2, y2, mode.value))
void cpp_grt_gr_opengl_line_3d(gr_vertex *v1, gr_vertex *v2, gr::Mode mode);
void grt_gr_opengl_line_3d(gr_vertex *v1, gr_vertex *v2, gr::Mode mode)
    GRT_SIDES(cpp_grt_gr_opengl_line_3d(v1, v2, mode), rs_grt_line_3d(v1, v2, mode.value))
void cpp_grt_gr_opengl_tmapper(int nv, gr_vertex **verts, gr::Mode mode);
void grt_gr_opengl_tmapper(int nv, gr_vertex **verts, gr::Mode mode)
    GRT_SIDES(cpp_grt_gr_opengl_tmapper(nv, verts, mode), rs_grt_tmapper(nv, (void *const *)verts, mode.value))
void cpp_grt_gr_opengl_read_backbuffer(int x, int y, int w, int h, ubyte *buf);
void grt_gr_opengl_read_backbuffer(int x, int y, int w, int h, ubyte *buf)
    GRT_SIDES(cpp_grt_gr_opengl_read_backbuffer(x, y, w, h, buf), rs_grt_read_back(x, y, w, h))
void cpp_grt_gr_opengl_set_fog(int set_range);
void grt_gr_opengl_set_fog(int set_range) GRT_SIDES(cpp_grt_gr_opengl_set_fog(set_range), rs_grt_set_fog(set_range))
void cpp_grt_gr_opengl_set_antialias(bool on);
void grt_gr_opengl_set_antialias(bool on) GRT_SIDES(cpp_grt_gr_opengl_set_antialias(on), rs_grt_set_aa(on ? 1 : 0))
void cpp_grt_levelrender_draw_list(lobj *l, int alpha, unsigned int num_lights, attached_light **lights);
void grt_levelrender_draw_list(lobj *l, int alpha, unsigned int num_lights, attached_light **lights)
    GRT_SIDES(cpp_grt_levelrender_draw_list(l, alpha, num_lights, lights),
              rs_grt_level(l, alpha, num_lights, (void *const *)lights))
void cpp_grt_gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                             int has_instance, int a7, int a8);
void grt_gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                         int has_instance, int a7, int a8)
    GRT_SIDES(cpp_grt_gr_opengl_render_character_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8),
              rs_grt_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8))

void cpp_modern_gr_trace_frame();
void modern_gr_trace_frame()
{
    int m = ta_rust_traces();
    if (m != 1)
        CPP_W(cpp_modern_gr_trace_frame());   // also [Debug] GlTrace's frame (gl_trace_frame)
    else
        gl_trace_frame();
    if (m != 0) {
        rs_gr_trace_frame();
        if (m == 1)
            grt_on = rs_gr_trace_on();
    }
}

// ---- PixTrace ----
bool cpp_modern_pix_trace_wanted();
unsigned char *cpp_modern_pix_trace_buffer(int w, int h);
void cpp_modern_pix_trace_picture(const unsigned char *px, int w, int h, bool bottom_up, const char *renderer);
void cpp_modern_pix_trace_gl(int w, int h);
static bool ta_pix_cpp, ta_pix_rs;   // this picture is wanted by the C++ / the Rust writer

bool modern_pix_trace_wanted()
{
    int m = ta_rust_traces();
    ta_pix_cpp = m != 1 && CPP_W_BOOL(cpp_modern_pix_trace_wanted());
    ta_pix_rs = m != 0 && rs_pix_trace_wanted() != 0;
    return ta_pix_cpp || ta_pix_rs;
}

// The buffer the caller reads the picture into: the C++ writer's unless the Rust writer is alone.
unsigned char *modern_pix_trace_buffer(int w, int h)
{
#ifdef RUST_TRACES_A_RETIRED
    return rs_pix_trace_buffer(w, h);
#else
    return ta_rust_traces() == 1 ? rs_pix_trace_buffer(w, h) : cpp_modern_pix_trace_buffer(w, h);
#endif
}

void modern_pix_trace_picture(const unsigned char *px, int w, int h, bool bottom_up, const char *renderer)
{
    if (ta_pix_cpp)
        CPP_W(cpp_modern_pix_trace_picture(px, w, h, bottom_up, renderer));
    if (ta_pix_rs)
        rs_pix_trace_picture(px, w, h, bottom_up ? 1 : 0, renderer);
}

// OpenGL: each writer reads the back buffer itself. In dual mode the C++ one first; its PixTracePlant change stays in the
// buffer, so the Rust one (which plants nothing then) reads the same pixels.
void modern_pix_trace_gl(int w, int h)
{
    if (ta_pix_cpp)
        CPP_W(cpp_modern_pix_trace_gl(w, h));
    if (ta_pix_rs)
        rs_pix_trace_gl(w, h);
}

#endif // RUST_TRACES_A
