// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module vfx_lines (effect channels and
// materials, lines: vsdk/unnamed_vfx_channel_0x55b440.cpp, unnamed_vfx_dummy_0x55fc70.cpp, unnamed_vfx_material_0x564d70.cpp,
// unnamed_gr_line_0x53e520.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_VFX_LINES. Not original
// code. Notes: src/rust/notes/vfx_lines.md. The reference bodies and the Rust's exports: engine/rust/vfx_lines_rust.h.
//
// --rust: each public name forwards to its Rust export.
// --rust-check: an outermost call of a compared function saves what it can write (the record, the descriptor with its key
// channels' caches, the out-parameters), runs the Rust, writes the saved state back, runs the C++ (the game goes on with
// its state and result) and compares both. The hottest are sampled, one call in N by count (SAMPLE below). Trace-only
// (the C++ alone): what draws (the back end must not run twice), what loads bitmaps, and the console command.
// Not covered by the snapshot (Inferred from the code): the bone cache of a bound character_instance, which
// compute_bone_matrix fills on the first side; both sides get the same matrix, and the cache ends as after the C++ alone.
#if defined(RUST_VFX_LINES) && !defined(RUST_VFX_LINES_RETIRED)

#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_gr_3d_0x50d9b0.h"
#include "vsdk/gr/unnamed_clip_0x5590b0.h"
#include "vsdk/gr/unnamed_gr_line_0x53e520.h"
#include "vsdk/gr/unnamed_gr_poly_0x5450c0.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/os/console.h"
#define RG_SNAP_RANGES 64
#define RG_SNAP_BYTES (256 * 1024)
#include "engine/rust/vfx_lines_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// ---- The shims: the Rust's way to the C++ outside the ported functions --------------------------------------------------

static inline gr::Mode mode_of(unsigned v)
{
    gr::Mode m;
    m.value = (gr_mode)v;
    return m;
}

extern "C" {
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_lines_cb_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t) { quaternion_slerp(out, a, b, t); }
#endif
void vfx_lines_cb_bone(unsigned ci, int bone, matrix43 *out)
{
    matrix43 m = ((character_instance *)(uintptr_t)ci)->compute_bone_matrix(bone);
    *out = m;
}
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_lines_cb_m43_set(matrix43 *m, const quaternion *q, const vector3 *pos) { m->set(*q, *pos); }
void vfx_lines_cb_m43_product(matrix43 *m, const matrix43 *a, const matrix43 *b) { m->set_product_4x4(*a, *b); }
#endif
void vfx_lines_cb_quat_from(quaternion *q, const matrix43 *m)
{
    quaternion r(*(const matrix *)m);
    *q = r;
}
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_lines_cb_to_matrix_b(const quaternion *q, matrix *m) { q->to_matrix_b(m); }
void vfx_lines_cb_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
void vfx_lines_cb_normalize_safe(vector3 *v) { v->normalize_safe(); }
#endif
void vfx_lines_cb_rotated(const vector3 *v, const matrix *m, vector3 *out) { *out = v->rotated(*m); }
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_lines_cb_reloc_ptr(void *slot, char *base) { reloc_ptr(slot, base); }
int vfx_lines_cb_num_frames(int bm, float *secs) { return bm_get_num_frames(bm, secs); }
void vfx_lines_cb_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
int vfx_lines_cb_bm_load(const char *name, int path, int flags) { return bm_load(name, path, flags); }
#endif
// The back end's choice of gr_line_3d. The 64-bit build always has GR_OPENGL here (vk_dispatch.cpp then picks OpenGL or
// Vulkan); the other two are the original's and stay C++.
void vfx_lines_cb_back_line_3d(gr_vertex *a, gr_vertex *b, unsigned mode)
{
    switch (gr_screen.mode) {
    case GR_DIRECT3D:
        gr_d3d_line_3d(a, b, mode_of(mode));
        break;
    case GR_GLIDE:
        gr_glide_line_3d(a, b, mode_of(mode));
        break;
    case GR_OPENGL:
        gr_opengl_line_3d(a, b, mode_of(mode));
        break;
    }
}
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
ubyte vfx_lines_cb_rotate_vertex(gr_vertex *out, const vector3 *p) { return gr_rotate_vertex(out, p); }
ubyte vfx_lines_cb_project_vertex(gr_vertex *v) { return gr_project_vertex(v); }
ubyte vfx_lines_cb_code_vertex(gr_vertex *v) { return gr_code_vertex(v); }
float vfx_lines_cb_scale_by_far_clip(float f) { return gr_scale_by_far_clip(f); }
void vfx_lines_cb_clip_line(gr_vertex **a, gr_vertex **b, ubyte codes) { gr_clip_line(a, b, codes); }
gr_vertex **vfx_lines_cb_clip_polygon(gr_vertex **src, gr_vertex **tmp, int *n, ubyte *codes)
{ return gr_clip_polygon(src, tmp, n, codes); }
#endif
void vfx_lines_cb_free_temp_verts() { gr_clip_free_temp_verts(); }
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_lines_cb_poly_begin(bool buffered, float z, int a2, bool fixed_depth, float depth)
{ gr_poly_begin(buffered, z, a2, fixed_depth, depth); }
#endif
void vfx_lines_cb_poly_set_texture(unsigned mode, int bm, ubyte r, ubyte g, ubyte b, ubyte a)
{ gr_poly_set_texture(mode_of(mode), bm, r, g, b, a, 0); }
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_lines_cb_poly_vertex(gr_vertex *v) { gr_poly_vertex(v); }
void vfx_lines_cb_poly_uv(float u, float v) { gr_poly_uv(u, v); }
void vfx_lines_cb_poly_rgb(ubyte r, ubyte g, ubyte b) { gr_poly_rgb(r, g, b); }
void vfx_lines_cb_poly_alpha(ubyte a) { gr_poly_alpha(a); }
bool vfx_lines_cb_poly_end() { return gr_poly_end(); }
#endif
// clang compiles (float)sin(angle) of a float angle to sinf: the same expression here, so both sides call the same function.
float vfx_lines_cb_sin(float angle) { return (float)sin(angle); }
float vfx_lines_cb_cos(float angle) { return (float)cos(angle); }
// The console command's C parts: the argument parse and the two messages (sprintf).
#ifndef RUST_VFX_LINES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_lines_cb_process_command() { process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); }
#endif
void vfx_lines_cb_print_usage()
{
    sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n",
            "use_buffered_alpha_polys", "Use_buffered_alpha_polys");
    print_to_console(string_buffer, 0);
}
void vfx_lines_cb_print_status()
{
    sprintf(string_buffer, "%s is %s\n", "use_buffered_alpha_polys", Use_buffered_alpha_polys ? "TRUE" : "FALSE");
    print_to_console(string_buffer, 0);
}
}

// ---- The module ---------------------------------------------------------------------------------------------------------

// The order of enum F in vfx_lines.rs.
enum {
    F_FORCE_CLEAR, F_FORCE_UPDATE, F_FORCE_GET_TRANSFORM, F_FORCE_RELOCATE, F_NODE_GET_POS, F_VEC_EVAL, F_NODE_GET_ORIENT,
    F_QUAT_EVAL, F_CH64, F_CH70, F_CH7C, F_CH88, F_CH94, F_VEC_RELOCATE, F_QUAT_RELOCATE, F_HEADER_RELOCATE, F_CHANNEL_EVAL,
    F_DUMMY_RESET, F_DUMMY_UPDATE, F_DUMMY_RELOCATE,
    F_FRAME_BITMAP, F_FRAME_BITMAP_FRAC, F_CURVE34, F_CURVE44, F_CURVE48, F_MATERIAL_RELOCATE, F_MATERIAL_LOAD_BITMAPS,
    F_TEX_RELOCATE, F_TEX_LOAD_BITMAP, F_TAG_RELOCATE, F_CAMERA_GET_TRANSFORM, F_CAMERA_RELOCATE,
    F_LINE_3D, F_LINE_3D_WORLD, F_CMD_BUFFERED, F_SET_BUFFERED, F_POLY, F_CLIP_AND_PROJECT, F_BITMAP_3D_PROJECTED,
    F_ORIENTED_QUAD, F_BITMAP_3D, F_BITMAP_3D_ORIENTED, F_LINE_QUAD_3D, F_COUNT
};
static_assert(F_COUNT == RS_VFX_LINES_COUNT, "vfx_lines: function count");
static const char *const fn_names[F_COUNT] = {
    "force_clear", "force_update", "force_get_transform", "force_relocate", "node_get_pos", "vec_eval", "node_get_orient",
    "quat_eval", "get_channel64", "get_channel70", "get_channel7c", "get_channel88", "get_channel94", "vec_relocate",
    "quat_relocate", "header_relocate", "channel_eval",
    "dummy_reset", "dummy_update", "dummy_relocate",
    "frame_bitmap", "frame_bitmap_frac", "curve34", "curve44", "curve48", "material_relocate", "material_load_bitmaps",
    "tex_relocate", "tex_load_bitmap", "tag_relocate", "camera_get_transform", "camera_relocate",
    "line_3d", "line_3d_world", "cmd_buffered", "set_buffered", "poly", "clip_and_project", "bitmap_3d_projected",
    "oriented_quad", "bitmap_3d", "bitmap_3d_oriented", "line_quad_3d",
};
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,   // the channels and force states
    1, 1, 1,                                             // the dummies
    1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 1, 1,                  // the materials (the two bitmap loaders trace-only), tags, cameras
    0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0,                     // the drawing ones trace-only
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "vfx_lines", F_COUNT, fn_names, rs_vfx_lines_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_VFX_LINES_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_vfx_lines_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust vfx_lines: %s", check ? "check mode (--rust-check); compared one call in N: channel_eval 17, "
                                              "vec_eval and clip_and_project 7" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_vfx_lines_level_loaded() {}
// The difftest's view of the counters.
void rust_vfx_lines_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                                    unsigned long long *diffs)
{
    *rust = rs_vfx_lines_counters[f];
    *cpp = cpp_calls[f];
    *checks = fn_checks[f];
    *diffs = fn_diffs[f];
}
const char *rust_vfx_lines_function_name(int f) { return f >= 0 && f < F_COUNT ? fn_names[f] : NULL; }

// ---- Planted faults (link-build --define; never in a normal build) --------------------------------------------------------
// VFX_LINES_FAULT_QUAD (--rust): every camera-facing quad a thousandth too large; GrTrace must catch it.
// VFX_LINES_FAULT_FRAME (both): an animated effect texture shows its next frame; GrTrace cannot see it (a frame has its
// header's name there), so check mode, GlTrace or a capture must.
#ifdef VFX_LINES_FAULT_QUAD
#define FAULT_QUAD 1.001f
#else
#define FAULT_QUAD 1.0f
#endif
static inline int frame_bitmap(const vfx_tex_layer *l, float t)
{
    int r = rs_vfx_lines_frame_bitmap(l, t);
#ifdef VFX_LINES_FAULT_FRAME
    int n = l->bitmap > 0 ? bm_get_num_frames(l->bitmap, NULL) : 1;
    if (n > 1)
        r = l->bitmap + 1 + (r - l->bitmap) % n;
#endif
    return r;
}

// ---- The public names ---------------------------------------------------------------------------------------------------

#ifndef RUST_VFX_LINES_CHECK

void fx_rec4c::clear() { rs_vfx_lines_force_clear(this); }
void fx_rec4c::update(vfx_force_desc *f, float t) { rs_vfx_lines_force_update(this, f, t); }
void fx_rec4c::get_transform(vfx_force_desc *f, vfx_force_params *out, float t) { rs_vfx_lines_force_get_transform(this, f, out, t); }
void vfx_force_desc::relocate(char *header_base, char *base) { rs_vfx_lines_force_relocate(this, header_base, base); }
vector3 vfx_node::get_pos(int frame) { vector3 v; rs_vfx_lines_node_get_pos(this, frame, &v); return v; }
vector3 vfx_vec_channel::eval(int frame) { vector3 v; rs_vfx_lines_vec_eval(this, frame, &v); return v; }
cquat vfx_node::get_orient(int frame) { cquat q; rs_vfx_lines_node_get_orient(this, frame, &q); return q; }
cquat vfx_quat_channel::eval(int frame) { cquat q; rs_vfx_lines_quat_eval(this, frame, &q); return q; }
float vfx_force_desc::get_channel64(int frame) { return rs_vfx_lines_get_channel64(this, frame); }
float vfx_force_desc::get_channel70(int frame) { return rs_vfx_lines_get_channel70(this, frame); }
float vfx_force_desc::get_channel7c(int frame) { return rs_vfx_lines_get_channel7c(this, frame); }
float vfx_force_desc::get_channel88(int frame) { return rs_vfx_lines_get_channel88(this, frame); }
float vfx_force_desc::get_channel94(int frame) { return rs_vfx_lines_get_channel94(this, frame); }
void vfx_vec_channel::relocate(char *base) { rs_vfx_lines_vec_relocate(this, base); }
void vfx_quat_channel::relocate(char *base) { rs_vfx_lines_quat_relocate(this, base); }
void vfx_node_header::relocate(char *header_base, char *base) { rs_vfx_lines_header_relocate(this, header_base, base); }
short vfx_channel::eval(int frame) { return rs_vfx_lines_channel_eval(this, frame); }
void fx_rec2c::reset() { rs_vfx_lines_dummy_reset(this); }
void fx_rec2c::update(vfx_dummy_desc *desc, float t) { rs_vfx_lines_dummy_update(this, desc, t); }
void vfx_dummy_desc::relocate(char *header_base, char *base) { rs_vfx_lines_dummy_relocate(this, header_base, base); }
int vfx_tex_layer::get_frame_bitmap(float t) { return frame_bitmap(this, t); }
int vfx_tex_layer::get_frame_bitmap_frac(float frac) { return rs_vfx_lines_frame_bitmap_frac(this, frac); }
float vfx_material::eval_curve34(float t) { return rs_vfx_lines_curve34(this, t); }
float vfx_material::eval_curve44(float t) { return rs_vfx_lines_curve44(this, t); }
float vfx_material::eval_curve48(float t) { return rs_vfx_lines_curve48(this, t); }
void vfx_material::relocate(char *header_base, char *base) { rs_vfx_lines_material_relocate(this, header_base, base); }
void vfx_material::load_bitmaps(int flags) { rs_vfx_lines_material_load_bitmaps(this, flags); }
void vfx_tex_layer::relocate(char *header_base) { rs_vfx_lines_tex_relocate(this, header_base); }
void vfx_tex_layer::load_bitmap(int flags) { rs_vfx_lines_tex_load_bitmap(this, flags); }
void vfx_base_tag::relocate(char *header_base, char *base) { rs_vfx_lines_tag_relocate(this, header_base, base); }
bool vfx_camera_desc::get_transform(float t, vector3 *pos, quaternion *rot)
{ return rs_vfx_lines_camera_get_transform(this, t, pos, rot); }
void vfx_camera_desc::relocate(char *header_base, char *base) { rs_vfx_lines_camera_relocate(this, header_base, base); }
bool gr_line_3d(gr_vertex *p0, gr_vertex *p1, gr::Mode mode) { return rs_vfx_lines_line_3d(p0, p1, mode.value); }
void gr_line_3d_world(const vector3 *a, const vector3 *b, gr::Mode mode) { rs_vfx_lines_line_3d_world(a, b, mode.value); }
void cmd_use_buffered_alpha_polys() { rs_vfx_lines_cmd_buffered(); }
void gr_set_use_buffered_alpha_polys(bool on) { rs_vfx_lines_set_buffered(on); }
bool gr_poly(int n, gr_vertex **verts, gr::Mode mode, bool fixed_depth, float depth)
{ return rs_vfx_lines_poly(n, verts, mode.value, fixed_depth, depth); }
int gr_clip_and_project_poly(int n, gr_vertex **verts) { return rs_vfx_lines_clip_and_project(n, verts); }
bool gr_bitmap_3d_projected(gr_vertex *pnt, float angle, float size, gr::Mode mode)
{ return rs_vfx_lines_bitmap_3d_projected(pnt, angle, size, mode.value); }
bool gr_bitmap_3d_oriented_quad(gr_vertex *pnt, float angle, float width, float height, gr::Mode mode)
{ return rs_vfx_lines_oriented_quad(pnt, angle, width, height, mode.value); }
bool gr_bitmap_3d(vector3 *pos, float angle, float size, gr::Mode mode) { return rs_vfx_lines_bitmap_3d(pos, angle, size * FAULT_QUAD, mode.value); }
bool gr_bitmap_3d_oriented(const vector3 *pos, float angle, float width, float height, gr::Mode mode)
{ return rs_vfx_lines_bitmap_3d_oriented(pos, angle, width, height, mode.value); }
bool gr_line_quad_3d(const vector3 *p0, const vector3 *p1, float width, gr::Mode mode)
{ return rs_vfx_lines_line_quad_3d(p0, p1, width, mode.value); }

#else // RUST_VFX_LINES_CHECK

static rg_snapshot snap;

// Results: compared by value, floats by bits.
static void ck(rg_check *k, int r, int v) { rg_ck_i(k, "result", r, v); }
static void ck(rg_check *k, short r, short v) { rg_ck_i(k, "result", r, v); }
static void ck(rg_check *k, bool r, bool v) { rg_ck_i(k, "result", r, v); }
static void ck(rg_check *k, float r, float v) { rg_ck_f(k, "result", r, v); }
static void ck(rg_check *k, const vector3 &r, const vector3 &v) { rg_ck_floats(k, "result", &r.x, &v.x, 3); }
static void ck(rg_check *k, const cquat &r, const cquat &v)
{
    if (memcmp(&r, &v, sizeof r))
        rg_note(k, " result rs %d %d %d %d cpp %d %d %d %d;", r.x, r.y, r.z, r.w, v.x, v.y, v.z, v.w);
}
#define SNAP(p, n) rg_snap_add(&snap, #p, (void *)(p), n)

// One comparison: `ranges` adds what the call can write, then the Rust, the saved state back, the C++.
template <class T, class Ranges, class Rs, class Cpp> static T compared(int f, Ranges ranges, Rs rs, Cpp cpp)
{
    if (rg_nested(&M, f))
        return cpp();
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    ranges();
    rg_snap_save(&snap);
    T r = rs();
    rg_snap_mid(&snap);
    M.cpp[f]++;
    T v = cpp();
    ck(&k, r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
template <class Ranges, class Rs, class Cpp> static void compared_void(int f, Ranges ranges, Rs rs, Cpp cpp)
{
    compared<int>(f, ranges, [&] { rs(); return 0; }, [&] { cpp(); return 0; });
}
// Sampling: one call in n is compared (by count, never by time); the rest run the C++ alone.
static bool skip(int f, unsigned n)
{
    static unsigned calls[F_COUNT];
    if (calls[f]++ % n == 0)
        return false;
    M.cpp[f]++;
    return true;
}
#ifdef VFX_LINES_COMPARE_ALL   // the difftest
enum { SAMPLE_CHANNEL = 1, SAMPLE_VEC = 1, SAMPLE_CLIP = 1 };
#else
enum { SAMPLE_CHANNEL = 17, SAMPLE_VEC = 7, SAMPLE_CLIP = 7 };
#endif

// `CPP(Class)->member(...)`: the C++ reference body on this object.
#define CPP(Class) RG_CPP_REF(Class##_vl_cpp, this)

void fx_rec4c::clear()
{
    compared_void(F_FORCE_CLEAR, [&] { SNAP(this, sizeof *this); }, [&] { rs_vfx_lines_force_clear(this); },
                  [&] { CPP(fx_rec4c)->clear(); });
}
void fx_rec4c::update(vfx_force_desc *f, float t)
{
    compared_void(F_FORCE_UPDATE, [&] { SNAP(this, sizeof *this); SNAP(f, sizeof *f); },
                  [&] { rs_vfx_lines_force_update(this, f, t); }, [&] { CPP(fx_rec4c)->update(f, t); });
}
void fx_rec4c::get_transform(vfx_force_desc *f, vfx_force_params *out, float t)
{
    compared_void(F_FORCE_GET_TRANSFORM, [&] { SNAP(this, sizeof *this); SNAP(f, sizeof *f); SNAP(out, sizeof *out); },
                  [&] { rs_vfx_lines_force_get_transform(this, f, out, t); }, [&] { CPP(fx_rec4c)->get_transform(f, out, t); });
}
void vfx_force_desc::relocate(char *header_base, char *base)
{
    compared_void(F_FORCE_RELOCATE, [&] { SNAP(this, sizeof *this); },
                  [&] { rs_vfx_lines_force_relocate(this, header_base, base); },
                  [&] { CPP(vfx_force_desc)->relocate(header_base, base); });
}
vector3 vfx_node::get_pos(int frame)
{
    return compared<vector3>(F_NODE_GET_POS, [&] { SNAP(&pos, sizeof pos); },
                             [&] { vector3 v; rs_vfx_lines_node_get_pos(this, frame, &v); return v; },
                             [&] { return CPP(vfx_node)->get_pos(frame); });
}
vector3 vfx_vec_channel::eval(int frame)
{
    if (skip(F_VEC_EVAL, SAMPLE_VEC))
        return CPP(vfx_vec_channel)->eval(frame);
    return compared<vector3>(F_VEC_EVAL, [&] { SNAP(this, sizeof *this); },
                             [&] { vector3 v; rs_vfx_lines_vec_eval(this, frame, &v); return v; },
                             [&] { return CPP(vfx_vec_channel)->eval(frame); });
}
cquat vfx_node::get_orient(int frame)
{
    return compared<cquat>(F_NODE_GET_ORIENT, [&] { SNAP(&orient, sizeof orient); },
                           [&] { cquat q; rs_vfx_lines_node_get_orient(this, frame, &q); return q; },
                           [&] { return CPP(vfx_node)->get_orient(frame); });
}
cquat vfx_quat_channel::eval(int frame)
{
    return compared<cquat>(F_QUAT_EVAL, [&] { SNAP(this, sizeof *this); },
                           [&] { cquat q; rs_vfx_lines_quat_eval(this, frame, &q); return q; },
                           [&] { return CPP(vfx_quat_channel)->eval(frame); });
}
#define FORCE_CHANNEL(F, N)                                                                                            \
    float vfx_force_desc::get_channel##N(int frame)                                                                    \
    {                                                                                                                  \
        return compared<float>(F, [&] { SNAP(&ch##N, sizeof ch##N); },                                                 \
                               [&] { return rs_vfx_lines_get_channel##N(this, frame); },                               \
                               [&] { return CPP(vfx_force_desc)->get_channel##N(frame); });                            \
    }
FORCE_CHANNEL(F_CH64, 64)
FORCE_CHANNEL(F_CH70, 70)
FORCE_CHANNEL(F_CH7C, 7c)
FORCE_CHANNEL(F_CH88, 88)
FORCE_CHANNEL(F_CH94, 94)
void vfx_vec_channel::relocate(char *base)
{
    compared_void(F_VEC_RELOCATE, [&] { SNAP(this, sizeof *this); }, [&] { rs_vfx_lines_vec_relocate(this, base); },
                  [&] { CPP(vfx_vec_channel)->relocate(base); });
}
void vfx_quat_channel::relocate(char *base)
{
    compared_void(F_QUAT_RELOCATE, [&] { SNAP(this, sizeof *this); }, [&] { rs_vfx_lines_quat_relocate(this, base); },
                  [&] { CPP(vfx_quat_channel)->relocate(base); });
}
void vfx_node_header::relocate(char *header_base, char *base)
{
    // The first 0xc bytes only: a vfx_base_tag is relocated through this too, and the word after them is its own.
    compared_void(F_HEADER_RELOCATE, [&] { SNAP(this, 0xc); }, [&] { rs_vfx_lines_header_relocate(this, header_base, base); },
                  [&] { CPP(vfx_node_header)->relocate(header_base, base); });
}
short vfx_channel::eval(int frame_)
{
    if (skip(F_CHANNEL_EVAL, SAMPLE_CHANNEL))
        return CPP(vfx_channel)->eval(frame_);
    return compared<short>(F_CHANNEL_EVAL, [&] { SNAP(this, sizeof *this); },
                           [&] { return rs_vfx_lines_channel_eval(this, frame_); },
                           [&] { return CPP(vfx_channel)->eval(frame_); });
}
void fx_rec2c::reset()
{
    compared_void(F_DUMMY_RESET, [&] { SNAP(this, sizeof *this); }, [&] { rs_vfx_lines_dummy_reset(this); },
                  [&] { CPP(fx_rec2c)->reset(); });
}
void fx_rec2c::update(vfx_dummy_desc *desc, float t)
{
    compared_void(F_DUMMY_UPDATE, [&] { SNAP(this, sizeof *this); SNAP(desc, sizeof *desc); },
                  [&] { rs_vfx_lines_dummy_update(this, desc, t); }, [&] { CPP(fx_rec2c)->update(desc, t); });
}
void vfx_dummy_desc::relocate(char *header_base, char *base)
{
    compared_void(F_DUMMY_RELOCATE, [&] { SNAP(this, sizeof *this); },
                  [&] { rs_vfx_lines_dummy_relocate(this, header_base, base); },
                  [&] { CPP(vfx_dummy_desc)->relocate(header_base, base); });
}
// The samplers read only (the layer, the material, the bitmap table): no range.
int vfx_tex_layer::get_frame_bitmap(float t)
{
    return compared<int>(F_FRAME_BITMAP, [] {}, [&] { return frame_bitmap(this, t); },
                         [&] { return CPP(vfx_tex_layer)->get_frame_bitmap(t); });
}
int vfx_tex_layer::get_frame_bitmap_frac(float frac)
{
    return compared<int>(F_FRAME_BITMAP_FRAC, [] {}, [&] { return rs_vfx_lines_frame_bitmap_frac(this, frac); },
                         [&] { return CPP(vfx_tex_layer)->get_frame_bitmap_frac(frac); });
}
float vfx_material::eval_curve34(float t)
{
    return compared<float>(F_CURVE34, [] {}, [&] { return rs_vfx_lines_curve34(this, t); },
                           [&] { return CPP(vfx_material)->eval_curve34(t); });
}
float vfx_material::eval_curve44(float t)
{
    return compared<float>(F_CURVE44, [] {}, [&] { return rs_vfx_lines_curve44(this, t); },
                           [&] { return CPP(vfx_material)->eval_curve44(t); });
}
float vfx_material::eval_curve48(float t)
{
    return compared<float>(F_CURVE48, [] {}, [&] { return rs_vfx_lines_curve48(this, t); },
                           [&] { return CPP(vfx_material)->eval_curve48(t); });
}
void vfx_material::relocate(char *header_base, char *base)
{
    compared_void(F_MATERIAL_RELOCATE, [&] { SNAP(this, sizeof *this); },
                  [&] { rs_vfx_lines_material_relocate(this, header_base, base); },
                  [&] { CPP(vfx_material)->relocate(header_base, base); });
}
void vfx_material::load_bitmaps(int flags) { RG_TRACE_ONLY(&M, F_MATERIAL_LOAD_BITMAPS, CPP(vfx_material)->load_bitmaps(flags)); }
void vfx_tex_layer::relocate(char *header_base)
{
    compared_void(F_TEX_RELOCATE, [&] { SNAP(this, sizeof *this); }, [&] { rs_vfx_lines_tex_relocate(this, header_base); },
                  [&] { CPP(vfx_tex_layer)->relocate(header_base); });
}
void vfx_tex_layer::load_bitmap(int flags) { RG_TRACE_ONLY(&M, F_TEX_LOAD_BITMAP, CPP(vfx_tex_layer)->load_bitmap(flags)); }
void vfx_base_tag::relocate(char *header_base, char *base)
{
    compared_void(F_TAG_RELOCATE,
                  [&] {
                      SNAP(this, sizeof *this);
                      unsigned slot = *(unsigned *)&refs;   // where the entries are once refs is relocated
                      if (slot && count > 0)
                          rg_snap_add(&snap, "entries", (void *)(uintptr_t)(slot + (unsigned)(uintptr_t)base), count * sizeof(vfx_tag_ref));
                  },
                  [&] { rs_vfx_lines_tag_relocate(this, header_base, base); },
                  [&] { CPP(vfx_base_tag)->relocate(header_base, base); });
}
bool vfx_camera_desc::get_transform(float t, vector3 *out_pos, quaternion *rot)
{
    return compared<bool>(F_CAMERA_GET_TRANSFORM,
                          [&] { SNAP(this, sizeof *this); SNAP(out_pos, sizeof *out_pos); SNAP(rot, sizeof *rot); },
                          [&] { return rs_vfx_lines_camera_get_transform(this, t, out_pos, rot); },
                          [&] { return CPP(vfx_camera_desc)->get_transform(t, out_pos, rot); });
}
void vfx_camera_desc::relocate(char *header_base, char *base)
{
    compared_void(F_CAMERA_RELOCATE, [&] { SNAP(this, sizeof *this); },
                  [&] { rs_vfx_lines_camera_relocate(this, header_base, base); },
                  [&] { CPP(vfx_camera_desc)->relocate(header_base, base); });
}

bool gr_line_3d(gr_vertex *p0, gr_vertex *p1, gr::Mode mode) { RG_TRACE_ONLY(&M, F_LINE_3D, cpp_gr_line_3d(p0, p1, mode)); }
void gr_line_3d_world(const vector3 *a, const vector3 *b, gr::Mode mode) { RG_TRACE_ONLY(&M, F_LINE_3D_WORLD, cpp_gr_line_3d_world(a, b, mode)); }
void cmd_use_buffered_alpha_polys() { RG_TRACE_ONLY(&M, F_CMD_BUFFERED, cpp_cmd_use_buffered_alpha_polys()); }
void gr_set_use_buffered_alpha_polys(bool on)
{
    compared_void(F_SET_BUFFERED, [&] { RG_SNAP_VAR(&snap, Use_buffered_alpha_polys); }, [&] { rs_vfx_lines_set_buffered(on); },
                  [&] { cpp_gr_set_use_buffered_alpha_polys(on); });
}
bool gr_poly(int n, gr_vertex **verts, gr::Mode mode, bool fixed_depth, float depth)
{ RG_TRACE_ONLY(&M, F_POLY, cpp_gr_poly(n, verts, mode, fixed_depth, depth)); }
int gr_clip_and_project_poly(int n, gr_vertex **verts)
{
    // The Rust works on a copy of the pointer list (the caller's room behind its n entries is not known), the vertices
    // themselves, the two clip lists and the temporary vertices are saved and written back.
    gr_vertex *list[64];
    if (n > 24 || skip(F_CLIP_AND_PROJECT, SAMPLE_CLIP))
        return cpp_gr_clip_and_project_poly(n, verts);
    if (rg_nested(&M, F_CLIP_AND_PROJECT))
        return cpp_gr_clip_and_project_poly(n, verts);
    rg_check k;
    rg_begin(&k, &M, F_CLIP_AND_PROJECT);
    rg_snap_clear(&snap);
    for (int i = 0; i < n; i++) {
        list[i] = verts[i];
        rg_snap_add(&snap, "vertex", verts[i], sizeof(gr_vertex));
    }
    RG_SNAP_VAR(&snap, gr_clip_temp_verts);
    RG_SNAP_VAR(&snap, gr_clip_num_temp_verts);
    RG_SNAP_VAR(&snap, gr_clip_vlist_a);
    RG_SNAP_VAR(&snap, gr_clip_vlist_b);
    rg_snap_save(&snap);
    int r = rs_vfx_lines_clip_and_project(n, list);
    rg_snap_mid(&snap);
    M.cpp[F_CLIP_AND_PROJECT]++;
    int v = cpp_gr_clip_and_project_poly(n, verts);
    ck(&k, r, v);
    for (int i = 0; i < r && r == v; i++)
        if (list[i] != verts[i])
            rg_note(&k, " list[%d] rs %p cpp %p;", i, (void *)list[i], (void *)verts[i]);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
bool gr_bitmap_3d_projected(gr_vertex *pnt, float angle, float size, gr::Mode mode)
{ RG_TRACE_ONLY(&M, F_BITMAP_3D_PROJECTED, cpp_gr_bitmap_3d_projected(pnt, angle, size, mode)); }
bool gr_bitmap_3d_oriented_quad(gr_vertex *pnt, float angle, float width, float height, gr::Mode mode)
{ RG_TRACE_ONLY(&M, F_ORIENTED_QUAD, cpp_gr_bitmap_3d_oriented_quad(pnt, angle, width, height, mode)); }
bool gr_bitmap_3d(vector3 *pos, float angle, float size, gr::Mode mode)
{ RG_TRACE_ONLY(&M, F_BITMAP_3D, cpp_gr_bitmap_3d(pos, angle, size, mode)); }
bool gr_bitmap_3d_oriented(const vector3 *pos, float angle, float width, float height, gr::Mode mode)
{ RG_TRACE_ONLY(&M, F_BITMAP_3D_ORIENTED, cpp_gr_bitmap_3d_oriented(pos, angle, width, height, mode)); }
bool gr_line_quad_3d(const vector3 *p0, const vector3 *p1, float width, gr::Mode mode)
{ RG_TRACE_ONLY(&M, F_LINE_QUAD_3D, cpp_gr_line_quad_3d(p0, p1, width, mode)); }

#endif // RUST_VFX_LINES_CHECK

#endif // RUST_VFX_LINES
