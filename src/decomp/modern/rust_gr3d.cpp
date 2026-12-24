// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module gr3d (3D projection, clipping
// and polygons: unnamed_gr_3d_0x50d9b0, unnamed_clip_0x5590b0, unnamed_poly_clip_0x5519c0, unnamed_poly_split_0x55f110,
// unnamed_gr_poly_0x5450c0) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_GR3D. Not original code.
// Notes: src/rust/notes/gr3d.md.
//
// The public names come from the table in engine/rust/gr3d_rust.h. --rust: each forwards to its Rust export (a tail
// jump). --rust-check (RUST_GR3D_CHECK): a compared call saves every byte the call can write (the snap_* functions
// below), runs the Rust, writes the bytes back, runs the C++, compares, and returns the C++ result. The five functions
// that draw are trace-only (the C++ alone), and so is a gr_poly_begin that would flush the full buffer.
//
// Sampling: these functions run over 100 million times a scenario, so each compares its first K outermost calls, then
// every Nth ([Debug] RustGr3dCheckFirst, default 2000; RustGr3dCheckEvery, default 64). The test for that comes before
// the depth guard's claim, so an unsampled call costs a counter and a compare. Rendering runs on the main thread only.
//
// Planted faults for the acceptance runs (link-build --define ...; never in a player build):
//   GR3D_FAULT_PROJECT  a vertex projected through the public name lands 0.25 pixels to the right (GrTrace must catch it)
//   GR3D_FAULT_FACING   one gr_check_normal_facing answer in 64 (by the point's bits) is inverted (hidden from GrTrace
//                       in the level and character mesh calls: check mode, GlTrace and the captures must catch it)
#if defined(RUST_GR3D) && !defined(RUST_GR3D_RETIRED)

#include <string.h>
#include "engine/rust/gr3d_rust.h"
#include "vsdk/gr/unnamed_clip_0x5590b0.h"   // here, not in the header: its function gr_clip_plane hides the class
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/directx/gr_direct3d.h"

// ---- The shims: the back end and the bitmap table, by their C++ names --------------------------------------------------

extern "C" void gr3d_cb_zbuffer_clear(bool on) { gr_zbuffer_clear(on); }
extern "C" void gr3d_cb_d3d_default_transforms(float zfar) { gr_d3d_set_default_transforms(d3d_device, zfar); }
#ifndef RUST_GR3D_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void gr3d_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
extern "C" void gr3d_cb_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes)
{
    gr_tmapper_multipass(nv, verts, npasses, passes);
}
#endif

#ifndef RUST_GR3D_RETIRED   // link-build --retire: src/rust/notes/retire.md
void cpp_gr3d_light_desc_reset(gr_light_desc *d) { RG_CPP_REF(gr3d_light_desc_cpp, d)->reset(); }
#endif
void gr_light_desc::reset() { gr3d_light_desc_reset(this); }

// ---- The planted faults ------------------------------------------------------------------------------------------------

#ifdef GR3D_FAULT_PROJECT
static inline ubyte rs_gr3d_fault_project_vertex(gr_vertex *v)
{
    ubyte before = v->flags, r = rs_gr3d_project_vertex(v);
    if (!(before & 3) && (r & 1))
        v->sx += 0.25f;
    return r;
}
#endif
#ifdef GR3D_FAULT_FACING
static inline bool rs_gr3d_fault_check_normal_facing(const vector3 *normal, const vector3 *point)
{
    return rs_gr3d_check_normal_facing(normal, point) != ((rg_fbits(point->x) & 63) == 0);
}
#endif
// From here on the glue calls the faulty versions.
#ifdef GR3D_FAULT_PROJECT
#define rs_gr3d_project_vertex rs_gr3d_fault_project_vertex
#endif
#ifdef GR3D_FAULT_FACING
#define rs_gr3d_check_normal_facing rs_gr3d_fault_check_normal_facing
#endif
#define RS_CALL(rs) RS_CALL_(rs_gr3d_##rs)
#define RS_CALL_(f) f

// ---- The module record -------------------------------------------------------------------------------------------------

#define X(checked, ret, name, rs, params, args) #name,
static const char *const fn_names[GR3D_F_COUNT] = { GR3D_FUNCTIONS(X) };
#undef X
#define X(checked, ret, name, rs, params, args) checked,
static const unsigned char fn_checked[GR3D_F_COUNT] = { GR3D_FUNCTIONS(X) };
#undef X
RG_COUNTERS(GR3D_F_COUNT);
RG_MODULE(M, "gr3d", GR3D_F_COUNT, fn_names, rs_gr3d_counters, fn_checked);

unsigned long long rust_gr3d_differences() { return rg_total_diffs(&M); }

#ifdef RUST_GR3D_CHECK
static const bool check = true;
static unsigned long long check_first = 2000;   // [Debug] RustGr3dCheckFirst
static unsigned long long check_every = 64;     // [Debug] RustGr3dCheckEvery
// For the out-of-game test (src/rust/pathfinding/src/gr3d/difftest.cpp).
void rust_gr3d_test_sampling(unsigned long long first, unsigned long long every)
{
    check_first = first;
    check_every = every;
}
unsigned long long rust_gr3d_test_compared(int f) { return fn_checks[f]; }
#else
static const bool check = false;
#endif

static const rg_report_fmt fmt = { 6, false, true, NULL, " (sampled)", " (1 = called, not counted, for the per-vertex functions)",
                                   NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_gr3d_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
#ifdef RUST_GR3D_CHECK
        {
            int first = exp_ini_int("Debug", "RustGr3dCheckFirst", 2000), every = exp_ini_int("Debug", "RustGr3dCheckEvery", 64);
            check_first = first < 0 ? 0 : (unsigned long long)first;
            check_every = every < 1 ? 1 : (unsigned long long)every;
            exp_log("rust gr3d: check mode (--rust-check): the first %llu outermost calls of each function, then every %llu., "
                    "run the Rust and the C++; the C++ result is used", check_first, check_every);
        }
#else
        exp_log("rust gr3d: --rust: the 3D view, clipping and polygon units' %d ported functions run in Rust", (int)GR3D_F_COUNT);
#endif
        break;
    case 2:
        rg_report(&M, &fmt, check, "5 s", NULL);
        break;
    }
}
void rust_gr3d_level_loaded() {}

#ifndef RUST_GR3D_CHECK

// ---- --rust: the public names forward to the Rust -----------------------------------------------------------------------

#define X(checked, ret, name, rs, params, args) ret name params { return RS_CALL(rs) args; }
GR3D_FUNCTIONS(X)
#undef X

#else // RUST_GR3D_CHECK

// ---- --rust-check: both sides, compared --------------------------------------------------------------------------------

static rg_snapshot snap;
static unsigned long long calls_seen[GR3D_F_COUNT], next_check[GR3D_F_COUNT];

// True when this call runs the C++ alone: nested in a comparison of this module, or not a sampled call.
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

// What each call can write. A false return: this call is not compared.
#define ADD(what, p, n) rg_snap_add(&snap, what, (void *)(p), n)
#define VAR(v) RG_SNAP_VAR(&snap, v)

static void snap_frustum()
{
    VAR(gr_far_clip_z);
    VAR(gr_num_frustum_planes);
    VAR(gr_frustum_planes);
    VAR(gr_frustum_fog_plane);
}
static void snap_view_light()
{
    VAR(gr_view_pos);
    VAR(gr_view_matrix);
    VAR(gr_light_base);
    VAR(gr_light_matrix);
    VAR(gr_instance_depth);
}
// The two pointer lists of a clipping pass: one more entry a plane, and the two repeated ones.
static void snap_lists(void *src, void *dst, int nv)
{
    size_t n = (size_t)((nv < 0 ? 0 : nv) + 8) * sizeof(void *);
    ADD("src", src, n);
    ADD("dst", dst, n);
}
static void snap_temp_verts()
{
    VAR(gr_clip_num_temp_verts);
    VAR(gr_clip_temp_verts);
}
static void snap_poly_pool()
{
    VAR(gr_poly_clip_vertex_count);
    VAR(gr_poly_clip_vertices);
    VAR(gr_poly_clip_records);
}
// The command buffer's cursor and its next n bytes.
static void snap_buffer(int n)
{
    VAR(gr_poly_buffer_ptr);
    long long room = gr_poly_buffer + GR_POLY_BUFFER_SIZE - gr_poly_buffer_ptr;
    if (room > 0)
        ADD("buffer", gr_poly_buffer_ptr, room < n ? (size_t)room : (size_t)n);
}
// The vertex record a cursor is at.
static void snap_cursor(gr_poly_vertex_rec *c) { ADD("vertex pass", c->pass, sizeof c->pass); }

static bool snap_gr_setup_3d(matrix *, vector3 *, float, bool, int) { return false; }
static bool snap_gr_setup_frustum() { snap_frustum(); return true; }
static bool snap_gr_get_view_fov(float *h, float *v) { ADD("h_fov", h, 4); ADD("v_fov", v, 4); return true; }
static bool snap_gr_fov_to_vertical(float) { return true; }
static bool snap_gr_start_instance(const vector3 *, const matrix *, int)
{
    snap_view_light();
    ADD("instance", &gr_instance_stack[gr_instance_depth], sizeof(gr_instance_entry));
    return true;
}
static bool snap_gr_stop_instance() { snap_view_light(); return true; }
static bool snap_gr_set_far_clip(float)
{
    snap_frustum();
    VAR(gr_far_clip_enabled);
    VAR(gr_far_clip_dist);
    VAR(gr_depth_scale);
    return true;
}
static bool snap_gr_code_vertex(gr_vertex *v) { ADD("vertex", v, sizeof *v); return true; }
static bool snap_gr_rotate_vertex(gr_vertex *v, const vector3 *) { ADD("vertex", v, sizeof *v); return true; }
static bool snap_gr_rotate_vertices(gr_vertex *v, const vector3 *, int n)
{
    if (n < 0 || (size_t)n * sizeof *v > RG_SNAP_BYTES)
        return false;
    ADD("vertices", v, n * sizeof *v);
    return true;
}
static bool snap_gr_offset_point_depth(gr_vertex *v, float) { ADD("vertex", v, sizeof *v); return true; }
static bool snap_gr_project_vertex(gr_vertex *v) { ADD("vertex", v, sizeof *v); return true; }
static bool snap_gr_check_normal_facing(const vector3 *, const vector3 *) { return true; }
static bool snap_gr_screen_to_world_ray(ix_ray *out, float, float) { ADD("ray", out, sizeof *out); return true; }
static bool snap_gr_project_size(const gr_vertex *, const float *) { return true; }
static bool snap_gr_scale_by_far_clip(float) { return true; }
static bool snap_gr_vector_scaled_z(const gr_vertex *) { return true; }
static bool snap_gr_cull_sphere(const vector3 *, float, bool) { return true; }
static bool snap_gr_cull_bounding_box(vector3 *, vector3 *) { return true; }
static bool snap_gr_get_eye(vector3 *pos, matrix *orient)
{
    ADD("pos", pos, sizeof *pos);
    ADD("orient", orient, sizeof *orient);
    return true;
}
static bool snap_sort_by_float_key(gr_sort_entry *e, int n)
{
    if (n > 0 && (size_t)n * sizeof *e > RG_SNAP_BYTES)
        return false;
    ADD("entries", e, n > 0 ? n * sizeof *e : 0);
    return true;
}
static bool snap_float_key_less(const gr_sort_entry *, const gr_sort_entry *) { return true; }
static bool snap_matrix43_compose(const matrix *, const vector3 *, matrix *o, vector3 *p)
{
    ADD("orient", o, sizeof *o);
    ADD("pos", p, sizeof *p);
    return true;
}
static bool snap_gr3d_light_desc_reset(gr_light_desc *d) { ADD("desc", d, sizeof *d); return true; }
static bool snap_gr_clip_edge(int, gr_vertex *, gr_vertex *)
{
    VAR(gr_clip_num_temp_verts);
    ADD("temp vertex", &gr_clip_temp_verts[gr_clip_num_temp_verts], sizeof(gr_vertex));
    return true;
}
static bool snap_gr_clip_alloc_temp_vertex() { return snap_gr_clip_edge(0, NULL, NULL); }
static bool snap_gr_clip_line(gr_vertex **p0, gr_vertex **p1, ubyte)
{
    ADD("p0", p0, sizeof *p0);
    ADD("p1", p1, sizeof *p1);
    snap_temp_verts();
    return true;
}
static bool snap_gr_clip_polygon(gr_vertex **src, gr_vertex **tmp, int *nv, ubyte *codes)
{
    snap_lists(src, tmp, *nv);
    ADD("nv", nv, 4);
    ADD("codes", codes, 2);
    snap_temp_verts();
    return true;
}
static bool snap_gr_clip_plane(int, gr_vertex **src, gr_vertex **dst, int *nv, ubyte *codes)
{
    return snap_gr_clip_polygon(src, dst, nv, codes);
}
static bool snap_bbox_from_points(vector3 *a, vector3 *b, const vector3 *, const vector3 *)
{
    ADD("min", a, sizeof *a);
    ADD("max", b, sizeof *b);
    return true;
}
static bool snap_bbox_expand_by_vector(vector3 *a, vector3 *b, const vector3 *) { return snap_bbox_from_points(a, b, NULL, NULL); }
static bool snap_bbox_get_corner(vector3 *out, int, const vector3 *, const vector3 *) { ADD("out", out, sizeof *out); return true; }
static bool snap_bbox_corner_indices_from_normal(const vector3 *, int *a, int *b) { ADD("near", a, 4); ADD("far", b, 4); return true; }
static bool snap_polygon_clip_to_plane(int n, const vector3 *, vector3 *out, const plane *)
{
    ADD("out", out, n > 0 ? (n + 1) * sizeof *out : 0);
    return true;
}
static bool snap_plane_classify_point(const plane *, const vector3 *, float) { return true; }
static bool snap_polygon_clip_to_planes(int n, const vector3 *, vector3 *out, const plane *, int num_planes)
{
    // Both sides leave an intermediate polygon in out when the result is empty: n + one vertex a plane at most.
    if (n > 0 && n < 32)
        ADD("out", out, (n + num_planes) * sizeof *out);
    return true;
}
static bool snap_polygon_touches_planes(int, const vector3 *, const plane *, int, float) { return true; }
static bool snap_gr_poly_split_sections_draw(int, gr_multipass_vertex **, int, gr_tmapper_pass *) { return false; }
static bool snap_gr_poly_split_at_tex_line(gr_poly_split_rec *, gr_poly_split_rec *a, gr_poly_split_rec *b, int, gr_tmapper_pass *,
                                           int, int, float)
{
    snap_poly_pool();
    ADD("a", a, sizeof *a);
    ADD("b", b, sizeof *b);
    return true;
}
static bool snap_float_strictly_between(float, float, float) { return true; }
static bool snap_gr_poly_split_edge_vertex(gr_multipass_vertex *, gr_multipass_vertex *, float, int, gr_tmapper_pass *)
{
    snap_poly_pool();
    return true;
}
static bool snap_gr_poly_reset_clip_verts() { snap_poly_pool(); VAR(gr_poly_clip_vertex_ptrs); return true; }
static void snap_cursors()
{
    VAR(gr_poly_uv_cursor);
    VAR(gr_poly_rgb_cursor);
    VAR(gr_poly_alpha_cursor);
    VAR(gr_poly_multitexture);
    VAR(gr_poly_num_textures);
}
static bool snap_gr_poly_begin(bool buffered, float, int, bool, float)
{
    if (buffered) {
        if (gr_poly_buffer_ptr >= gr_poly_buffer_limit || gr_poly_buffer_count >= GR_POLY_BUFFER_MAX_POLYS)
            return false;                         // it flushes: draws
        snap_buffer(16);
        VAR(gr_poly_active);
        ADD("polys", &gr_poly_buffer_polys[gr_poly_buffer_count], sizeof(ubyte *));
        VAR(gr_poly_buffer_count);
        return true;
    }
    snap_cursors();
    VAR(gr_poly_in_progress);
    VAR(gr_poly_num_vertices);
    VAR(gr_poly_arg2);
    VAR(gr_poly_fixed_depth);
    VAR(gr_poly_depth);
    return true;
}
static bool snap_gr_poly_buffer_skip(int) { snap_buffer(0); return true; }
static bool snap_gr_poly_buffer_put_byte(ubyte) { snap_buffer(1); return true; }
static bool snap_gr_poly_buffer_put_float(float) { snap_buffer(4); return true; }
static bool snap_gr_poly_vertex(gr_vertex *)
{
    snap_buffer(16);
    VAR(gr_poly_num_vertices);
    ADD("vertex", &gr_poly_vertices[gr_poly_num_vertices], sizeof(gr_poly_vertex_rec));
    return true;
}
static bool snap_gr_poly_buffer_put_vector(const vector3 *) { snap_buffer(12); return true; }
static bool snap_gr_poly_set_texture(gr::Mode, int, ubyte, ubyte, ubyte, ubyte, int)
{
    snap_buffer(16);
    if (gr_poly_active)
        return true;
    snap_cursors();
    VAR(gr_poly_cur_texture);
    VAR(gr_poly_cur_texture_index);
    ADD("pass", &gr_poly_texture_slots[gr_poly_num_textures], sizeof(gr_tmapper_pass));
    return true;
}
static bool snap_gr_poly_buffer_put_int(int) { snap_buffer(4); return true; }
static bool snap_gr_poly_buffer_put_data(const void *, int n) { snap_buffer(n); return true; }
static bool snap_gr_poly_uv(float, float)
{
    snap_buffer(12);
    if (!gr_poly_active) {
        VAR(gr_poly_uv_cursor);
        VAR(*gr_poly_cur_texture);
        snap_cursor(gr_poly_uv_cursor);
    }
    return true;
}
static bool snap_gr_poly_rgb(ubyte, ubyte, ubyte)
{
    snap_buffer(4);
    if (!gr_poly_active) {
        VAR(gr_poly_rgb_cursor);
        VAR(*gr_poly_cur_texture);
        snap_cursor(gr_poly_rgb_cursor);
    }
    return true;
}
static bool snap_gr_poly_alpha(ubyte)
{
    snap_buffer(4);
    if (!gr_poly_active) {
        VAR(gr_poly_alpha_cursor);
        VAR(*gr_poly_cur_texture);
        snap_cursor(gr_poly_alpha_cursor);
    }
    return true;
}
static bool snap_gr_poly_end() { return false; }
static bool snap_gr_poly_clip_and_draw(ubyte *, gr_multipass_vertex **, gr_multipass_vertex **) { return false; }
static bool snap_gr_poly_clip_planes(gr_multipass_vertex **src, gr_multipass_vertex **tmp, int *nv, ubyte *codes)
{
    snap_lists(src, tmp, *nv);
    ADD("nv", nv, 4);
    ADD("codes", codes, 2);
    snap_poly_pool();
    return true;
}
static bool snap_gr_poly_clip_plane(int, gr_multipass_vertex **src, gr_multipass_vertex **dst, int *nv, ubyte *codes)
{
    return snap_gr_poly_clip_planes(src, dst, nv, codes);
}
static bool snap_gr_poly_clip_edge(int, gr_multipass_vertex *, gr_multipass_vertex *) { snap_poly_pool(); return true; }
static bool snap_gr_poly_buffer_flush() { return false; }
static bool snap_gr_poly_buffer_get_byte() { snap_buffer(0); return true; }
static bool snap_gr_poly_buffer_get_float() { snap_buffer(0); return true; }
static bool snap_gr_poly_buffer_get_int() { snap_buffer(0); return true; }
static bool snap_gr_poly_buffer_get_vector(vector3 *out) { snap_buffer(0); ADD("out", out, sizeof *out); return true; }
static bool snap_gr_poly_buffer_get_data(void *dst, int n) { snap_buffer(0); ADD("out", dst, n); return true; }

static inline void ck(rg_check *k, float r, float c) { rg_ck_f(k, "result", r, c); }
static inline void ck(rg_check *k, int r, int c) { rg_ck_i(k, "result", r, c); }
static inline void ck(rg_check *k, ubyte r, ubyte c) { rg_ck_i(k, "result", r, c); }
static inline void ck(rg_check *k, bool r, bool c) { rg_ck_i(k, "result", r, c); }
static inline void ck(rg_check *k, const void *r, const void *c) { rg_ck_p(k, "result", r, c); }

// Two NaNs that differ in the sign alone count as equal: `1 - k * y` is compiled as `1 + (-k) * y` on one side (the
// difftest, 2026-12-18). Not any two NaNs: four colour bytes can look like one (alpha 255, blue from 128).
static void forgive_nan_signs()
{
    for (int i = 0; i < snap.nr; i++)
        for (size_t o = 0; o + 4 <= snap.r[i].n; o += 4) {
            unsigned a, b;
            memcpy(&a, snap.first + snap.r[i].off + o, 4);
            memcpy(&b, (const unsigned char *)snap.r[i].p + o, 4);
            if ((a ^ b) == 0x80000000u && rg_is_nan_bits(a))
                memcpy(snap.first + snap.r[i].off + o, &b, 4);
        }
}
static void finish(rg_check *k)
{
    forgive_nan_signs();
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}
// One compared call, Rust first; the snapshot's ranges are already listed.
template <class R> struct both {
    template <class FR, class FC> static R run(int f, FR rs_side, FC cpp_side)
    {
        rg_check k;
        rg_begin(&k, &M, f);
        rg_snap_save(&snap);
        R r = rs_side();
        rg_snap_mid(&snap);
        M.cpp[f]++;
        R c = cpp_side();
        ck(&k, r, c);
        finish(&k);
        return c;
    }
};
template <> struct both<void> {
    template <class FR, class FC> static void run(int f, FR rs_side, FC cpp_side)
    {
        rg_check k;
        rg_begin(&k, &M, f);
        rg_snap_save(&snap);
        rs_side();
        rg_snap_mid(&snap);
        M.cpp[f]++;
        cpp_side();
        finish(&k);
    }
};

// A call that snap_* declines was already claimed by rg_nested: the claim is let go again before the C++ runs.
#define X(checked, ret, name, rs, params, args)                                                                        \
    ret name params                                                                                                    \
    {                                                                                                                  \
        if (!checked)                                                                                                  \
            RG_TRACE_ONLY(&M, GR3D_F_##rs, cpp_##name args);                                                           \
        if (cpp_only(GR3D_F_##rs))                                                                                     \
            return cpp_##name args;                                                                                    \
        rg_snap_clear(&snap);                                                                                          \
        if (!snap_##name args) {                                                                                       \
            rg_release(&M);                                                                                            \
            RG_TRACE_ONLY(&M, GR3D_F_##rs, cpp_##name args);                                                           \
        }                                                                                                              \
        return both<ret>::run(GR3D_F_##rs, [&]() -> ret { return RS_CALL(rs) args; },                                  \
                              [&]() -> ret { return cpp_##name args; });                                               \
    }
GR3D_FUNCTIONS(X)
#undef X

#endif // RUST_GR3D_CHECK
#endif // RUST_GR3D
