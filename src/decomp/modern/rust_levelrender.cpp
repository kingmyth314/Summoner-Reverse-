// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module levelrender (the level drawing:
// game/levelrender.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_LEVELRENDER. Not original code.
// Notes: src/rust/notes/levelrender.md.
//
// The unit's eleven ported functions keep their C++ bodies as cpp_<name> (engine/rust/levelrender_rust.h); this file defines
// the public names and the shims the Rust calls. --rust: each public name forwards to its Rust export.
//
// --rust-check (RUST_LEVELRENDER_CHECK): the C++ first, with its real world calls, noted one by one (the recorder below);
// then the saved state back, the Rust, whose world calls are compared with the notes and answered from them, never made;
// then both sides' memory is compared and the C++'s put back. So nothing reaches OpenGL, the texture cache or the light
// table twice, and the recorder of modern/gl_shims.cpp is not needed here (the module gl_backend compares its own calls,
// made by the C++ side, as usual).
// - compared, every call: levelrender_wave_lobj, level_lights_setup, the two vertex buffer functions (outside Direct3D, where
//   they do nothing; with Direct3D the C++ alone).
// - compared, sampled (the first 2000 outermost calls, then one in 64; [Debug] RustLevelrenderCheckFirst,
//   RustLevelrenderCheckEvery): levelrender_draw_list_opengl, levelrender_face_vertex_colors, levelrender_sum_point_lights.
//   Inside a compared draw list the other two run the same side's body.
// - trace-only: the three console commands (they parse the console's input and print).
// No function of the unit draws a random number.
//
// Planted faults for the acceptance runs (link-build --define ...; never in a player build):
//   LEVELRENDER_FAULT_DRAW  one draw of lightmapped triangles in 64 loses its last triangle
//   LEVELRENDER_FAULT_WAVE  the waving objects' noise is 2% too large
#if defined(RUST_LEVELRENDER) && !defined(RUST_LEVELRENDER_RETIRED)

#include <string.h>
#include <windows.h>
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/os/console.h"
#include "vsdk/os/debug.h"
#include "vsdk/math/unnamed_perlin_0x546d00.h"
#include "vsdk/math/quaternion.h"
#include "engine/rust/levelrender_rust.h"
#include "vsdk/gr/unnamed_clip_0x5590b0.h"
#define RG_SNAP_BYTES 800000               // a waving object's draw list: about 650 KB
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#define GL_SHIM_UNIT
#include "modern/gl_shims.h"                // the OpenGL calls below go through the shims, as the C++ unit's (round 10)

#define LEVELRENDER_MAX_VERTS 4000
#define LEVELRENDER_MAX_POLY_VERTS 4512
#define LEVELRENDER_MAX_INDICES 9000
#define LEVELRENDER_MAX_WAVE_NORMALS 12000
static_assert(LEVELRENDER_RS_MAX_VERTS == LEVELRENDER_MAX_VERTS, "levelrender: array sizes");

// levelrender.cpp's arrays (not in its header).
extern float levelrender_wave_vertex_face_count[LEVELRENDER_MAX_WAVE_NORMALS];
extern gr_vertex levelrender_face_verts[3];
extern gr_vertex *levelrender_face_vert_list[10];
extern void *levelrender_d3d_vertex_buffer;
extern vector3 levelrender_wave_vertex_normals[LEVELRENDER_MAX_WAVE_NORMALS];
extern vector3 levelrender_wave_vertices[LEVELRENDER_MAX_VERTS];
extern vector3 levelrender_view_verts[LEVELRENDER_MAX_VERTS];
extern ubyte levelrender_gl_vert_lit[LEVELRENDER_MAX_VERTS];
extern ubyte levelrender_gl_vert_point_light[LEVELRENDER_MAX_VERTS];
extern float levelrender_gl_texcoords0[LEVELRENDER_MAX_POLY_VERTS][4];
extern float levelrender_gl_texcoords1[LEVELRENDER_MAX_POLY_VERTS][4];
extern ubyte levelrender_gl_color_array[LEVELRENDER_MAX_POLY_VERTS][4];
extern vector3 levelrender_gl_vertex_array[LEVELRENDER_MAX_POLY_VERTS];
extern ushort levelrender_gl_indices[LEVELRENDER_MAX_INDICES];

// ---- What the two sides share --------------------------------------------------------------------------------------------

// levelrender_draw_list_opengl's function-local arrays (0x240d9f0, 0x24268f8) and levelrender_wave_lobj's timer (0x23eb688;
// constructed at the first call, as there).
vector3 levelrender_gl_proj_verts[LEVELRENDER_MAX_VERTS];
vector3 levelrender_gl_vert_colors[LEVELRENDER_MAX_VERTS];
GameTimer &levelrender_wave_timer_shared()
{
    static GameTimer timer;
    return timer;
}

// ---- The recorder (check mode) -----------------------------------------------------------------------------------------------

#ifdef RUST_LEVELRENDER_CHECK
enum { LR_OFF, LR_RECORD, LR_REPLAY };
enum lr_op {
    LR_LIGHT_RESET, LR_LIGHT_AMBIENT, LR_LIGHT_SPOT, LR_LIGHT_POINT, LR_VERTEX_POINTER, LR_COLOR_POINTER,
    LR_TEXCOORD_POINTER, LR_ACTIVE_TEXTURE, LR_CLIENT_ACTIVE_TEXTURE, LR_SET_MODE, LR_TCACHE_SET, LR_DRAW_ARRAYS,
    LR_DRAW_ELEMENTS
};
static const char *const lr_op_names[] = {
    "light_reset_all", "light_set_ambient", "light_create_spot", "light_create_point", "glVertexPointer", "glColorPointer",
    "glTexCoordPointer", "gl_active_texture_arb", "gl_client_active_texture_arb", "gr_opengl_set_mode",
    "gr_opengl_tcache_set", "glDrawArrays", "glDrawElements",
};
enum { LR_MAX_EVENTS = 16384, LR_MAX_WORDS = 22 };
struct lr_event {
    int op, n;
    unsigned a[LR_MAX_WORDS];
    unsigned answer[3];
};
static lr_event lr_events[LR_MAX_EVENTS];       // .bss, never the game's pools
static int lr_mode, lr_count, lr_at;            // events noted (past the maximum: only counted), and replayed
static unsigned long long lr_overflow;          // calls past the maximum: not compared
static int lr_diffs;
static char lr_why[200];

// One world call's words. A float goes in by its bits, every NaN alike (its sign is not part of either side's meaning).
struct lr_words {
    unsigned a[LR_MAX_WORDS];
    int n;
    lr_words() { n = 0; }
    lr_words &i(int v) { a[n++] = (unsigned)v; return *this; }
    lr_words &f(float v)
    {
        a[n] = rg_fbits(v);
        if (rg_is_nan_bits(a[n]))
            a[n] = 0x7fc00000;
        n++;
        return *this;
    }
    lr_words &v3(const vector3 *v) { return f(v->x).f(v->y).f(v->z); }
    lr_words &p(const void *v) { return i((int)(size_t)v).i((int)((size_t)v >> 32)); }
    lr_words &h(unsigned long long v) { return i((int)v).i((int)(v >> 32)); }
};
static void lr_note(const char *fmt, ...)
{
    if (lr_diffs++)
        return;
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(lr_why, sizeof lr_why, fmt, ap);
    va_end(ap);
}
// Null: make the call (and put its answer in the returned event's answer, if recording; `rec` tells). Replaying: the event
// the call stands for (its answer), or a blank one.
static lr_event *lr_call(int op, const lr_words &w, bool *make)
{
    static lr_event blank;
    *make = lr_mode != LR_REPLAY;
    if (lr_mode == LR_OFF)
        return NULL;
    if (lr_mode == LR_RECORD) {
        int k = lr_count++;
        if (k >= LR_MAX_EVENTS) {
            lr_overflow++;
            return NULL;
        }
        lr_event *e = &lr_events[k];
        e->op = op;
        e->n = w.n;
        memcpy(e->a, w.a, sizeof e->a[0] * w.n);
        return e;
    }
    int k = lr_at++;
    if (k >= lr_count) {
        lr_note("call %d: rs %s cpp (no more calls)", k, lr_op_names[op]);
        memset(&blank, 0, sizeof blank);
        return &blank;
    }
    if (k >= LR_MAX_EVENTS) {
        memset(&blank, 0, sizeof blank);
        return &blank;
    }
    lr_event *e = &lr_events[k];
    if (e->op != op) {
        lr_note("call %d: rs %s cpp %s", k, lr_op_names[op], lr_op_names[e->op]);
        return e;
    }
    for (int i = 0; i < w.n; i++)
        if (e->a[i] != w.a[i]) {
            lr_note("call %d: %s argument word %d rs %08x cpp %08x", k, lr_op_names[op], i, w.a[i], e->a[i]);
            break;
        }
    return e;
}
static void lr_record() { lr_mode = LR_RECORD; lr_count = 0; }
static void lr_replay() { lr_mode = LR_REPLAY; lr_at = 0; lr_diffs = 0; lr_why[0] = 0; }
static void lr_end(rg_check *k)
{
    lr_mode = LR_OFF;
    if (lr_at < lr_count)
        lr_note("%d calls less than the cpp's %d (next: %s)", lr_count - lr_at, lr_count,
                lr_at < LR_MAX_EVENTS ? lr_op_names[lr_events[lr_at].op] : "not kept");
    if (lr_diffs)
        rg_note(k, " world calls: %d differences, the first: %s;", lr_diffs, lr_why);
}

// The vertices a draw reads, every client array of them (a running hash; the words of floats with every NaN alike).
static unsigned long long lr_mix(unsigned long long h, unsigned v) { return (h ^ v) * 0x9e3779b97f4a7c15ull ^ h >> 29; }
static unsigned long long lr_mix_f(unsigned long long h, const float *f, int n)
{
    for (int i = 0; i < n; i++) {
        unsigned v = rg_fbits(f[i]);
        h = lr_mix(h, rg_is_nan_bits(v) ? 0x7fc00000u : v);
    }
    return h;
}
static bool lr_stage1;                          // the draw list set the second texture coordinate array
static unsigned long long lr_vertex(unsigned long long h, int i)
{
    if (i < 0 || i >= LEVELRENDER_MAX_POLY_VERTS)
        return lr_mix(h, 0xdeadbeef);
    unsigned c;
    memcpy(&c, levelrender_gl_color_array[i], 4);
    h = lr_mix(lr_mix_f(h, &levelrender_gl_vertex_array[i].x, 3), c);
    h = lr_mix_f(h, levelrender_gl_texcoords0[i], 4);
    return lr_stage1 ? lr_mix_f(h, levelrender_gl_texcoords1[i], 4) : h;
}

void lr_light_reset_all()
{
    bool make;
    lr_call(LR_LIGHT_RESET, lr_words(), &make);
    if (make)
        light_reset_all();
}
void lr_light_set_ambient(float r, float g, float b)
{
    bool make;
    lr_call(LR_LIGHT_AMBIENT, lr_words().f(r).f(g).f(b), &make);
    if (make)
        light_set_ambient(r, g, b);
}
int lr_light_create_spot(const vector3 *pos, const vector3 *dir, float angle_a, float angle_b, float inner, float outer,
                         float intensity, float r, float g, float b, bool dynamic, int bm, const quaternion *orient)
{
    bool make;
    lr_event *e = lr_call(LR_LIGHT_SPOT, lr_words().v3(pos).v3(dir).f(angle_a).f(angle_b).f(inner).f(outer).f(intensity)
                          .f(r).f(g).f(b).i(dynamic).i(bm).p(orient), &make);
    if (!make)
        return (int)e->answer[0];
    int v = light_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, dynamic, bm, orient);
    if (e)
        e->answer[0] = (unsigned)v;
    return v;
}
int lr_light_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b, bool dynamic)
{
    bool make;
    lr_event *e = lr_call(LR_LIGHT_POINT, lr_words().v3(pos).f(inner).f(outer).f(intensity).f(r).f(g).f(b).i(dynamic), &make);
    if (!make)
        return (int)e->answer[0];
    int v = light_create_point(pos, inner, outer, intensity, r, g, b, dynamic);
    if (e)
        e->answer[0] = (unsigned)v;
    return v;
}
void lr_glVertexPointer(int size, unsigned type, int stride, const void *p)
{
    bool make;
    lr_stage1 = false;
    lr_call(LR_VERTEX_POINTER, lr_words().i(size).i(type).i(stride).p(p), &make);
    if (make)
        glVertexPointer(size, type, stride, p);
}
void lr_glColorPointer(int size, unsigned type, int stride, const void *p)
{
    bool make;
    lr_call(LR_COLOR_POINTER, lr_words().i(size).i(type).i(stride).p(p), &make);
    if (make)
        glColorPointer(size, type, stride, p);
}
void lr_glTexCoordPointer(int size, unsigned type, int stride, const void *p)
{
    bool make;
    if (p == levelrender_gl_texcoords1)
        lr_stage1 = true;
    lr_call(LR_TEXCOORD_POINTER, lr_words().i(size).i(type).i(stride).p(p), &make);
    if (make)
        glTexCoordPointer(size, type, stride, p);
}
void lr_active_texture(unsigned unit)
{
    bool make;
    lr_call(LR_ACTIVE_TEXTURE, lr_words().i(unit), &make);
    if (make)
        gl_active_texture_arb(unit);
}
void lr_client_active_texture(unsigned unit)
{
    bool make;
    lr_call(LR_CLIENT_ACTIVE_TEXTURE, lr_words().i(unit), &make);
    if (make)
        gl_client_active_texture_arb(unit);
}
void lr_set_mode(gr::Mode mode)
{
    bool make;
    lr_call(LR_SET_MODE, lr_words().i((int)mode.value), &make);
    if (make)
        gr_opengl_set_mode(mode);
}
int lr_tcache_set(int bm, float *u_scale, float *v_scale, int stage)
{
    bool make;
    lr_event *e = lr_call(LR_TCACHE_SET, lr_words().i(bm).f(*u_scale).f(*v_scale).i(stage), &make);
    if (!make) {
        memcpy(u_scale, &e->answer[0], 4);
        memcpy(v_scale, &e->answer[1], 4);
        return (int)e->answer[2];
    }
    int v = gr_opengl_tcache_set(bm, u_scale, v_scale, stage);
    if (e) {
        memcpy(&e->answer[0], u_scale, 4);
        memcpy(&e->answer[1], v_scale, 4);
        e->answer[2] = (unsigned)v;
    }
    return v;
}
void lr_glDrawArrays(unsigned mode, int first, int count)
{
    bool make;
    unsigned long long h = 0;
    if (lr_mode != LR_OFF)
        for (int i = first; i < first + count; i++)
            h = lr_vertex(h, i);
    lr_call(LR_DRAW_ARRAYS, lr_words().i(mode).i(first).i(count).h(h), &make);
    if (make)
        glDrawArrays(mode, first, count);
}
void lr_glDrawElements(unsigned mode, int count, unsigned type, const void *indices)
{
    bool make;
    unsigned long long h = 0;
    if (lr_mode != LR_OFF)
        for (int i = 0; i < count; i++)
            h = lr_vertex(lr_mix(h, levelrender_gl_indices[i]), levelrender_gl_indices[i]);
    lr_call(LR_DRAW_ELEMENTS, lr_words().i(mode).i(count).i(type).p(indices).h(h), &make);
    if (make)
        glDrawElements(mode, count, type, indices);
}
#include "engine/rust/levelrender_record.h" // from here on the names are the recorder's: the shims below use them
#endif // RUST_LEVELRENDER_CHECK

// ---- The shims: the Rust's way to the C++ outside the unit --------------------------------------------------------------------

extern "C" {
#ifndef RUST_LEVELRENDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void levelrender_cb_process_float_argument() { process_command(ARG_FLOAT); }
void levelrender_cb_print(const char *s) { print_to_console(s, 0); }
#endif
bool levelrender_cb_d3d_uses_vertex_buffer() { return d3d_use_vertex_buffer; }
void levelrender_cb_create_vertex_buffer(const unsigned *words)
{
    D3DVERTEXBUFFERDESC desc = { words[0], words[1], words[2], words[3] };
    if (IDirect3D7_CreateVertexBuffer(D3D_DIRECT3D, &desc, (IDirect3DVertexBuffer7 **)&levelrender_d3d_vertex_buffer, 0) < 0)
        VSDK_ERROR("D:\\projects\\Summoner\\pccode\\Engine\\rendering\\levelrender.cpp", 0x450,
                   "Unable to create level vertex buffer for D3d!");
}
void levelrender_cb_release_vertex_buffer()
{
    ((IDirect3DVertexBuffer7 *)levelrender_d3d_vertex_buffer)->lpVtbl->Release(
        (IDirect3DVertexBuffer7 *)levelrender_d3d_vertex_buffer);
}
#ifndef RUST_LEVELRENDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void levelrender_cb_light_reset_all() { light_reset_all(); }
void levelrender_cb_light_set_ambient(float r, float g, float b) { light_set_ambient(r, g, b); }
#endif
void levelrender_cb_light_create_spot(const vector3 *pos, const vector3 *dir, float angle_a, float angle_b, float inner,
                                      float outer, float intensity, float r, float g, float b, int bm, const quaternion *orient)
{
    light_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, 0, bm, orient);
}
void levelrender_cb_light_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b)
{
    light_create_point(pos, inner, outer, intensity, r, g, b, 0);
}
#ifndef RUST_LEVELRENDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void levelrender_cb_to_matrix_b(const quaternion *q, matrix *out) { q->to_matrix_b(out); }
s3d_textured_record *levelrender_cb_find_textured_record(int index) { return lobj_find_textured_record(index); }
#endif
int levelrender_cb_wave_elapsed()
{
    GameTimer &timer = levelrender_wave_timer_shared();
    if (!timer.valid())
        timer.SetTimeout(0);
    return timer.GetElapsedTime();
}
float levelrender_cb_perlin_noise3(const vector3 *v)
{
#ifdef LEVELRENDER_FAULT_WAVE
    return perlin_noise3(*v) * 1.02f;
#else
    return perlin_noise3(*v);
#endif
}
#ifndef RUST_LEVELRENDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int levelrender_cb_clip_and_project(int n, gr_vertex **verts) { return gr_clip_and_project_poly(n, verts); }
#endif
void levelrender_cb_gl_setup()
{
    glVertexPointer(3, GL_FLOAT, 0, levelrender_gl_vertex_array);
    glColorPointer(4, GL_UNSIGNED_BYTE, 0, levelrender_gl_color_array);
    gl_active_texture_arb(GL_TEXTURE0_ARB);
    gl_client_active_texture_arb(GL_TEXTURE0_ARB);
    glTexCoordPointer(4, GL_FLOAT, 0, levelrender_gl_texcoords0);
}
void levelrender_cb_gl_stage(int stage)
{
    gl_active_texture_arb(GL_TEXTURE0_ARB + stage);
    gl_client_active_texture_arb(GL_TEXTURE0_ARB + stage);
}
void levelrender_cb_gl_setup_stage1()
{
    gl_active_texture_arb(GL_TEXTURE1_ARB);
    gl_client_active_texture_arb(GL_TEXTURE1_ARB);
    glTexCoordPointer(4, GL_FLOAT, 0, levelrender_gl_texcoords1);
}
void levelrender_cb_set_mode(int which)
{
    switch (which) {                        // levelrender.rs, MODE_*
    case 0: gr_opengl_set_mode(gr_mode_lightmap_multitexture); break;
    case 1: gr_opengl_set_mode(gr_mode_level_alpha_add); break;
    case 2: gr_opengl_set_mode(gr_mode_mesh_alpha); break;
    default: gr_opengl_set_mode(gr_mode_flat_alpha); break;
    }
}
void levelrender_cb_tcache_set(int bm, float *u_scale, float *v_scale, int stage)
{
    gr_opengl_tcache_set(bm, u_scale, v_scale, stage);
}
#ifndef RUST_LEVELRENDER_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void levelrender_cb_draw_arrays(int start, int count)
{
#ifdef LEVELRENDER_FAULT_DRAW
    static unsigned calls;
    if (++calls % 64 == 0 && count >= 6)
        count -= 3;
#endif
    glDrawArrays(GL_TRIANGLES, start, count);
}
void levelrender_cb_draw_elements(int count) { glDrawElements(GL_TRIANGLES, count, GL_UNSIGNED_SHORT, levelrender_gl_indices); }
#endif
}

// tools/rust-levelrender-difftest.mjs's plain mode links the shims above and the plain unit, which has the public names.
#ifndef LEVELRENDER_DIFFTEST

// ---- The module record ------------------------------------------------------------------------------------------------------------

static const char *const fn_names[LEVELRENDER_F_COUNT] = {
    "cmd_time_mult", "cmd_space_mult", "cmd_small_mesh_threshold", "levelrender_wave_lobj", "levelrender_create_vertex_buffer",
    "levelrender_free_d3d_vertex_buffer", "level_lights_setup", "levelrender_depth", "levelrender_face_vertex_colors",
    "levelrender_sum_point_lights", "levelrender_draw_list_opengl",
};
// 1 = compared, 0 = trace-only (levelrender_depth, inline: inside the draw list's comparison).
static const unsigned char fn_checked[LEVELRENDER_F_COUNT] = { 0, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1 };
RG_COUNTERS(LEVELRENDER_F_COUNT);
RG_MODULE(M, "levelrender", LEVELRENDER_F_COUNT, fn_names, rs_levelrender_counters, fn_checked);
unsigned long long rust_levelrender_differences() { return rg_total_diffs(&M); }

#ifdef RUST_LEVELRENDER_CHECK
static const bool check = true;
static unsigned long long check_first = 2000;   // [Debug] RustLevelrenderCheckFirst
static unsigned long long check_every = 64;     // [Debug] RustLevelrenderCheckEvery
void rust_levelrender_test_sampling(unsigned long long first, unsigned long long every)
{
    check_first = first;
    check_every = every;
}
unsigned long long rust_levelrender_test_compared(int f) { return fn_checks[f]; }
#else
static const bool check = false;
#endif

static const rg_report_fmt fmt = { 6, false, true, NULL, " (the per-vertex functions and the draw list sampled)",
                                   " (the per-vertex functions: the calls inside Rust's draw lists)", NULL, RG_NC_PER_SIDE, true,
                                   NULL, NULL, false };
static void report(const char *when)
{
    char extra[200];
#ifdef RUST_LEVELRENDER_CHECK
    snprintf(extra, sizeof extra, "; polygons past the fan tables %llu; world calls not kept %llu",
             rs_levelrender_counters[LEVELRENDER_E_FAN_RANGE], lr_overflow);
#else
    snprintf(extra, sizeof extra, "; polygons past the fan tables %llu", rs_levelrender_counters[LEVELRENDER_E_FAN_RANGE]);
#endif
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_levelrender_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
#ifdef RUST_LEVELRENDER_CHECK
        {
            int first = exp_ini_int("Debug", "RustLevelrenderCheckFirst", 2000);
            int every = exp_ini_int("Debug", "RustLevelrenderCheckEvery", 64);
            rust_levelrender_test_sampling(first < 0 ? 0 : first, every < 1 ? 1 : every);
            exp_log("rust levelrender: check mode (--rust-check): the C++ draws, the Rust's calls are compared with its calls and "
                    "never made; the draw list and the per-vertex functions: the first %llu outermost calls, then every %llu.",
                    check_first, check_every);
        }
#else
        exp_log("rust levelrender: --rust: the level drawing's %d ported functions run in Rust", (int)LEVELRENDER_F_COUNT);
#endif
        break;
    case 2:
        report("5 s");
        break;
    }
}
void rust_levelrender_level_loaded() {}

// The draw list's public name: levelrender_draw_list_opengl_gl, the OpenGL side of modern/vk_dispatch.cpp.
void levelrender_draw_list_opengl_gl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights);

#ifndef RUST_LEVELRENDER_CHECK

// ---- --rust: the public names forward to the Rust ----------------------------------------------------------------------------------

void cmd_time_mult() { rs_levelrender_cmd_time_mult(); }
void cmd_space_mult() { rs_levelrender_cmd_space_mult(); }
void cmd_small_mesh_threshold() { rs_levelrender_cmd_small_mesh_threshold(); }
void levelrender_wave_lobj(lobj *l, vector3 *out) { rs_levelrender_wave_lobj(l, out); }
void levelrender_create_vertex_buffer() { rs_levelrender_create_vertex_buffer(); }
void levelrender_free_d3d_vertex_buffer() { rs_levelrender_free_d3d_vertex_buffer(); }
void level_lights_setup() { rs_levelrender_level_lights_setup(); }
gr_vertex **levelrender_face_vertex_colors(lobj *l, s3d_face *face, int, float *lightmap_uv, ubyte *codes, vector3 *verts,
                                           int *num_out, vector3 *colors, int lit)
{
    return rs_levelrender_face_vertex_colors(l, face, lightmap_uv, codes, verts, num_out, colors, lit);
}
int levelrender_sum_point_lights(vector3 *out, const vector3 *pos, const vector3 *normal, int count, gr_light **lights)
{
    return rs_levelrender_sum_point_lights(out, pos, normal, count, lights);
}
void levelrender_draw_list_opengl_gl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights)
{
    rs_levelrender_draw_list_opengl(l, alpha, num_lights, lights);
}

#else // RUST_LEVELRENDER_CHECK

// ---- --rust-check: the C++, then the Rust against it --------------------------------------------------------------------------------

static rg_snapshot snap;

// The ranges a call can write, each with what its words are.
enum { BYTES, FLOATS, VERTICES };               // VERTICES: gr_vertex (its colour and code bytes are no floats)
static unsigned char kind[RG_SNAP_RANGES];
static void add(int k, const char *name, void *p, size_t n)
{
    int before = snap.nr;
    rg_snap_add(&snap, name, p, n);
    if (snap.nr > before)
        kind[before] = (unsigned char)k;
}
#define ADD(k, v) add(k, #v, (void *)&(v), sizeof(v))

static void snap_faces()
{
    ADD(VERTICES, levelrender_face_verts);
    ADD(BYTES, levelrender_face_vert_list);
    ADD(VERTICES, gr_clip_temp_verts);
    ADD(BYTES, gr_clip_num_temp_verts);
    ADD(BYTES, gr_clip_vlist_a);
    ADD(BYTES, gr_clip_vlist_b);
}
static void snap_wave()
{
    ADD(FLOATS, levelrender_wave_vertex_face_count);
    ADD(FLOATS, levelrender_wave_vertex_normals);
    ADD(FLOATS, levelrender_wave_vertices);
    add(BYTES, "wave timer", &levelrender_wave_timer_shared(), sizeof(GameTimer));
}
static void snap_draw_list(lobj *l)
{
    if (l->flags & 0x20)
        snap_wave();
    snap_faces();
    ADD(FLOATS, levelrender_view_verts);
    ADD(BYTES, levelrender_gl_vert_lit);
    ADD(BYTES, levelrender_gl_vert_point_light);
    ADD(FLOATS, levelrender_gl_proj_verts);
    ADD(FLOATS, levelrender_gl_vert_colors);
    ADD(FLOATS, levelrender_gl_texcoords0);
    ADD(FLOATS, levelrender_gl_texcoords1);
    ADD(BYTES, levelrender_gl_color_array);
    ADD(FLOATS, levelrender_gl_vertex_array);
    ADD(BYTES, levelrender_gl_indices);
}
// After the Rust: its memory (live) against the C++'s (kept by rg_snap_mid), then the C++'s back.
static void compare_and_restore(rg_check *k)
{
    if (snap.overflow != snap.overflow0)
        rg_note(k, " snapshot full (raise RG_SNAP_BYTES);");
    for (int i = 0; i < snap.nr; i++) {
        const unsigned char *c = snap.first + snap.r[i].off, *r = (const unsigned char *)snap.r[i].p;
        size_t n = snap.r[i].n;
        if (!memcmp(c, r, n))
            continue;
        for (size_t o = 0; o < n; o += 4) {
            unsigned x = 0, y = 0;
            size_t m = n - o < 4 ? n - o : 4, word = o / 4 % 12;
            memcpy(&x, r + o, m);
            memcpy(&y, c + o, m);
            bool is_float = kind[i] == FLOATS || (kind[i] == VERTICES && word != 6 && word != 11);
            if (x == y || (is_float && rg_is_nan_bits(x) && rg_is_nan_bits(y)))
                continue;
            rg_note(k, " %s +0x%x rs %08x cpp %08x;", snap.r[i].name, (unsigned)o, x, y);
            break;
        }
    }
    rg_snap_copy_in(&snap, snap.first);
}
static void finish(rg_check *k)
{
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

// A sampled function: true when this call runs the C++ alone (inside a comparison, or not a sampled call).
static unsigned long long calls_seen[LEVELRENDER_F_COUNT], next_check[LEVELRENDER_F_COUNT];
static inline bool cpp_only(int f)
{
    if (M.depth == 0) {
        unsigned long long s = ++calls_seen[f];
        if (s >= next_check[f]) {
            next_check[f] = s + (s < check_first ? 1 : check_every);
            return rg_nested(&M, f);
        }
    }
    M.cpp[f]++;
    return true;
}

void cmd_time_mult() { RG_TRACE_ONLY(&M, LEVELRENDER_F_CMD_TIME_MULT, cpp_cmd_time_mult()); }
void cmd_space_mult() { RG_TRACE_ONLY(&M, LEVELRENDER_F_CMD_SPACE_MULT, cpp_cmd_space_mult()); }
void cmd_small_mesh_threshold()
{
    RG_TRACE_ONLY(&M, LEVELRENDER_F_CMD_SMALL_MESH_THRESHOLD, cpp_cmd_small_mesh_threshold());
}

void levelrender_wave_lobj(lobj *l, vector3 *out)
{
    RG_NESTED(&M, LEVELRENDER_F_WAVE_LOBJ, cpp_levelrender_wave_lobj(l, out));
    rg_check k;
    rg_begin(&k, &M, LEVELRENDER_F_WAVE_LOBJ);
    rg_snap_clear(&snap);
    snap_wave();
    if (out != levelrender_wave_vertices)
        add(FLOATS, "out", out, (size_t)(l->mesh->num_vertices > 0 ? l->mesh->num_vertices : 0) * sizeof(vector3));
    rg_snap_save(&snap);
    M.cpp[LEVELRENDER_F_WAVE_LOBJ]++;
    cpp_levelrender_wave_lobj(l, out);
    rg_snap_mid(&snap);
    rs_levelrender_wave_lobj(l, out);
    compare_and_restore(&k);
    finish(&k);
}

static void vertex_buffer_call(int f, void (*cpp)(), void (*rs)())
{
    if (rg_nested(&M, f)) {
        cpp();
        return;
    }
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    ADD(BYTES, levelrender_d3d_vertex_buffer);
    rg_snap_save(&snap);
    M.cpp[f]++;
    cpp();
    rg_snap_mid(&snap);
    rs();
    compare_and_restore(&k);
    finish(&k);
}
void levelrender_create_vertex_buffer()
{
    if (gr_screen.mode == GR_DIRECT3D)
        RG_TRACE_ONLY(&M, LEVELRENDER_F_CREATE_VERTEX_BUFFER, cpp_levelrender_create_vertex_buffer());
    vertex_buffer_call(LEVELRENDER_F_CREATE_VERTEX_BUFFER, cpp_levelrender_create_vertex_buffer, rs_levelrender_create_vertex_buffer);
}
void levelrender_free_d3d_vertex_buffer()
{
    if (gr_screen.mode == GR_DIRECT3D)
        RG_TRACE_ONLY(&M, LEVELRENDER_F_FREE_VERTEX_BUFFER, cpp_levelrender_free_d3d_vertex_buffer());
    vertex_buffer_call(LEVELRENDER_F_FREE_VERTEX_BUFFER, cpp_levelrender_free_d3d_vertex_buffer,
                       rs_levelrender_free_d3d_vertex_buffer);
}

void level_lights_setup()
{
    RG_NESTED(&M, LEVELRENDER_F_LEVEL_LIGHTS_SETUP, cpp_level_lights_setup());
    rg_check k;
    rg_begin(&k, &M, LEVELRENDER_F_LEVEL_LIGHTS_SETUP);
    M.cpp[LEVELRENDER_F_LEVEL_LIGHTS_SETUP]++;
    lr_record();
    cpp_level_lights_setup();
    lr_replay();
    rs_levelrender_level_lights_setup();
    lr_end(&k);
    finish(&k);
}

gr_vertex **levelrender_face_vertex_colors(lobj *l, s3d_face *face, int unused, float *lightmap_uv, ubyte *codes,
                                           vector3 *verts, int *num_out, vector3 *colors, int lit)
{
    if (cpp_only(LEVELRENDER_F_FACE_VERTEX_COLORS))
        return cpp_levelrender_face_vertex_colors(l, face, unused, lightmap_uv, codes, verts, num_out, colors, lit);
    rg_check k;
    rg_begin(&k, &M, LEVELRENDER_F_FACE_VERTEX_COLORS);
    rg_snap_clear(&snap);
    snap_faces();
    add(BYTES, "num_out", num_out, sizeof *num_out);
    rg_snap_save(&snap);
    M.cpp[LEVELRENDER_F_FACE_VERTEX_COLORS]++;
    gr_vertex **v = cpp_levelrender_face_vertex_colors(l, face, unused, lightmap_uv, codes, verts, num_out, colors, lit);
    rg_snap_mid(&snap);
    gr_vertex **r = rs_levelrender_face_vertex_colors(l, face, lightmap_uv, codes, verts, num_out, colors, lit);
    rg_ck_p(&k, "result", r, v);
    compare_and_restore(&k);
    finish(&k);
    return v;
}

int levelrender_sum_point_lights(vector3 *out, const vector3 *pos, const vector3 *normal, int count, gr_light **lights)
{
    if (cpp_only(LEVELRENDER_F_SUM_POINT_LIGHTS))
        return cpp_levelrender_sum_point_lights(out, pos, normal, count, lights);
    rg_check k;
    rg_begin(&k, &M, LEVELRENDER_F_SUM_POINT_LIGHTS);
    vector3 mine(0.0f, 0.0f, 0.0f);
    M.cpp[LEVELRENDER_F_SUM_POINT_LIGHTS]++;
    int v = cpp_levelrender_sum_point_lights(out, pos, normal, count, lights);
    int r = rs_levelrender_sum_point_lights(&mine, pos, normal, count, lights);
    rg_ck_i(&k, "result", r, v);
    rg_ck_floats(&k, "out", &mine.x, &out->x, 3);
    finish(&k);
    return v;
}

void levelrender_draw_list_opengl_gl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights)
{
    M.cpp[LEVELRENDER_F_DEPTH]++;               // inline in the C++ body: counted once a draw list
    if (cpp_only(LEVELRENDER_F_DRAW_LIST_OPENGL)) {
        cpp_levelrender_draw_list_opengl_gl(l, alpha, num_lights, lights);
        return;
    }
    rg_check k;
    rg_begin(&k, &M, LEVELRENDER_F_DRAW_LIST_OPENGL);
    rg_snap_clear(&snap);
    snap_draw_list(l);
    rg_snap_save(&snap);
    M.cpp[LEVELRENDER_F_DRAW_LIST_OPENGL]++;
    lr_record();
    cpp_levelrender_draw_list_opengl_gl(l, alpha, num_lights, lights);
    rg_snap_mid(&snap);
    lr_replay();
    rs_levelrender_draw_list_opengl(l, alpha, num_lights, lights);
    lr_end(&k);
    compare_and_restore(&k);
    finish(&k);
}

#endif // RUST_LEVELRENDER_CHECK
#endif // LEVELRENDER_DIFFTEST

#endif // RUST_LEVELRENDER
