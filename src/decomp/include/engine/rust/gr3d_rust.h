// engine/rust/gr3d_rust.h - the Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the 3D view state,
// projection, clipping and polygons (vsdk/unnamed_gr_3d_0x50d9b0.cpp, unnamed_clip_0x5590b0.cpp,
// unnamed_poly_clip_0x5519c0.cpp, unnamed_poly_split_0x55f110.cpp, unnamed_gr_poly_0x5450c0.cpp) also written in Rust
// (src/rust/pathfinding/src/gr3d.rs), for the 64-bit player build only. Not original source. Used only with RUST_GR3D
// (tools/link-build.mjs --rust / --rust-check, clang x64). Notes: src/rust/notes/gr3d.md.
//
// With RUST_GR3D each ported body is renamed cpp_<name> in its unit (one window per function, so the bodies call each
// other by the public names), and modern/rust_gr3d.cpp defines the public names from the table below.
#ifndef ENGINE_RUST_GR3D_RUST_H
#define ENGINE_RUST_GR3D_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_poly_split_0x55f110.h"
#include "vsdk/gr/unnamed_gr_poly_0x5450c0.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"   // gr_vertex derives from vector3
// The layouts the Rust mirrors assume (gr3d.rs asserts the same numbers).
static_assert(sizeof(vector3) == 12 && sizeof(matrix) == 36 && sizeof(plane) == 16 && sizeof(class gr_clip_plane) == 0x1c &&
                  sizeof(gr_instance_entry) == 0x64 && sizeof(gr_sort_entry) == 8 && sizeof(ix_ray) == 0x18 &&
                  sizeof(gr_light_desc) == 40 && sizeof(gr_pass_vertex_data) == 12 && sizeof(gr_poly_vertex_rec) == 56 &&
                  sizeof(gr_tmapper_pass) == 0x14 && sizeof(gr_poly_split_rec) == 280 && sizeof(gr__Screen) == 0xa8 &&
                  sizeof(gr::Mode) == 4 && sizeof(gr_vertex) == 0x30,
              "gr3d_rust: sizes");
static_assert(offsetof(gr_vertex, sx) == 0x0c && offsetof(gr_vertex, sw) == 0x14 && offsetof(gr_vertex, codes) == 0x18 &&
                  offsetof(gr_vertex, flags) == 0x19 && offsetof(gr_vertex, _unk1a) == 0x1a && offsetof(gr_vertex, u) == 0x1c &&
                  offsetof(gr_vertex, u2) == 0x24 && offsetof(gr_vertex, r) == 0x2c && offsetof(class gr_clip_plane, pl) == 4 &&
                  offsetof(class gr_clip_plane, near_corner) == 0x14 && offsetof(gr_instance_entry, view_matrix) == 0x10 &&
                  offsetof(gr_instance_entry, light_base) == 0x34 && offsetof(gr_light_desc, appearance) == 16 &&
                  offsetof(gr_light_desc, f14) == 24 && offsetof(gr_light_desc, model_prefix) == 32 &&
                  offsetof(gr_poly_vertex_rec, pass) == 8 && offsetof(gr_multipass_vertex, pass) == 8 &&
                  offsetof(gr_poly_split_rec, verts) == 8 && offsetof(gr_poly_split_rec, next) == 264 &&
                  offsetof(gr_tmapper_pass, enabled) == 8 && offsetof(gr_tmapper_pass, sectioned) == 0x0c &&
                  offsetof(gr_tmapper_pass, r) == 0x0d && offsetof(gr_tmapper_pass, a) == 0x10 &&
                  offsetof(gr__Screen, mode) == 0x0c && offsetof(gr__Screen, aspect) == 0x18 &&
                  offsetof(gr__Screen, offset_x) == 0x2c && offsetof(gr__Screen, clip_height) == 0x38 &&
                  offsetof(gr__Screen, max_bitmap_w) == 0x3c && offsetof(gr__Screen, tint_enabled) == 0x90 &&
                  offsetof(gr__Screen, tint_b) == 0x9c,
              "gr3d_rust: offsets");
#pragma clang diagnostic pop
#endif

// The reference of the one ported member function (the window device, src/rust/notes/README.md).
struct gr3d_light_desc_cpp : gr_light_desc {
    void reset();
};

// Every ported function, in the order of gr3d.rs's table: X(checked, result, public name, rs_gr3d_ name, parameters,
// arguments). checked 1: compared in the check build; 0: trace-only (it draws).
#define GR3D_FUNCTIONS(X)                                                                                               \
    X(0, void, gr_setup_3d, setup_3d, (matrix *orient, vector3 *pos, float fov, bool zbuffer, int a5),                  \
      (orient, pos, fov, zbuffer, a5))                                                                                  \
    X(1, void, gr_setup_frustum, setup_frustum, (), ())                                                                 \
    X(1, void, gr_get_view_fov, get_view_fov, (float *h_fov, float *v_fov), (h_fov, v_fov))                             \
    X(1, float, gr_fov_to_vertical, fov_to_vertical, (float fov), (fov))                                                \
    X(1, void, gr_start_instance, start_instance, (const vector3 *pos, const matrix *orient, int lighting),             \
      (pos, orient, lighting))                                                                                          \
    X(1, void, gr_stop_instance, stop_instance, (), ())                                                                 \
    X(1, void, gr_set_far_clip, set_far_clip, (float dist), (dist))                                                     \
    X(1, ubyte, gr_code_vertex, code_vertex, (gr_vertex *v), (v))                                                       \
    X(1, ubyte, gr_rotate_vertex, rotate_vertex, (gr_vertex *out, const vector3 *p), (out, p))                          \
    X(1, void, gr_rotate_vertices, rotate_vertices, (gr_vertex *out, const vector3 *in, int count), (out, in, count))   \
    X(1, void, gr_offset_point_depth, offset_point_depth, (gr_vertex *v, float d), (v, d))                              \
    X(1, ubyte, gr_project_vertex, project_vertex, (gr_vertex *v), (v))                                                 \
    X(1, bool, gr_check_normal_facing, check_normal_facing, (const vector3 *normal, const vector3 *point),              \
      (normal, point))                                                                                                  \
    X(1, void, gr_screen_to_world_ray, screen_to_world_ray, (ix_ray *out, float sx, float sy), (out, sx, sy))           \
    X(1, float, gr_project_size, project_size, (const gr_vertex *v, const float *size), (v, size))                      \
    X(1, float, gr_scale_by_far_clip, scale_by_far_clip, (float f), (f))                                                \
    X(1, float, gr_vector_scaled_z, vector_scaled_z, (const gr_vertex *v), (v))                                         \
    X(1, bool, gr_cull_sphere, cull_sphere, (const vector3 *pos, float radius, bool ignore_far),                        \
      (pos, radius, ignore_far))                                                                                        \
    X(1, bool, gr_cull_bounding_box, cull_bounding_box, (vector3 *mins, vector3 *maxs), (mins, maxs))                   \
    X(1, void, gr_get_eye, get_eye, (vector3 *pos, matrix *orient), (pos, orient))                                      \
    X(1, void, sort_by_float_key, sort_by_float_key, (gr_sort_entry *entries, int n), (entries, n))                     \
    X(1, bool, float_key_less, float_key_less, (const gr_sort_entry *a, const gr_sort_entry *b), (a, b))                \
    X(1, void, matrix43_compose, matrix43_compose,                                                                      \
      (const matrix *orient_a, const vector3 *pos_a, matrix *orient_b, vector3 *pos_b),                                 \
      (orient_a, pos_a, orient_b, pos_b))                                                                               \
    X(1, void, gr3d_light_desc_reset, light_desc_reset, (gr_light_desc *d), (d))                                        \
    X(1, gr_vertex *, gr_clip_edge, clip_edge, (int plane, gr_vertex *on, gr_vertex *off), (plane, on, off))            \
    X(1, gr_vertex *, gr_clip_alloc_temp_vertex, clip_alloc_temp_vertex, (), ())                                        \
    X(1, void, gr_clip_line, clip_line, (gr_vertex **p0, gr_vertex **p1, ubyte codes), (p0, p1, codes))                 \
    X(1, int, gr_clip_plane, clip_plane, (int plane, gr_vertex **src, gr_vertex **dst, int *nv, ubyte *codes),          \
      (plane, src, dst, nv, codes))                                                                                     \
    X(1, gr_vertex **, gr_clip_polygon, clip_polygon, (gr_vertex **src, gr_vertex **tmp, int *nv, ubyte *codes),        \
      (src, tmp, nv, codes))                                                                                            \
    X(1, void, bbox_from_points, bbox_from_points,                                                                      \
      (vector3 *min, vector3 *max, const vector3 *a, const vector3 *b), (min, max, a, b))                               \
    X(1, void, bbox_expand_by_vector, bbox_expand_by_vector, (vector3 *min, vector3 *max, const vector3 *v),            \
      (min, max, v))                                                                                                    \
    X(1, void, bbox_get_corner, bbox_get_corner,                                                                        \
      (vector3 *out, int corner, const vector3 *min, const vector3 *max), (out, corner, min, max))                      \
    X(1, void, bbox_corner_indices_from_normal, bbox_corner_indices,                                                    \
      (const vector3 *n, int *near_corner, int *far_corner), (n, near_corner, far_corner))                              \
    X(1, int, polygon_clip_to_plane, polygon_clip_to_plane,                                                             \
      (int n, const vector3 *in, vector3 *out, const plane *pl), (n, in, out, pl))                                      \
    X(1, int, plane_classify_point, plane_classify_point, (const plane *pl, const vector3 *p, float offset),            \
      (pl, p, offset))                                                                                                  \
    X(1, int, polygon_clip_to_planes, polygon_clip_to_planes,                                                           \
      (int n, const vector3 *in, vector3 *out, const plane *planes, int num_planes), (n, in, out, planes, num_planes))  \
    X(1, int, polygon_touches_planes, polygon_touches_planes,                                                           \
      (int n, const vector3 *pts, const plane *planes, int num_planes, float offset),                                   \
      (n, pts, planes, num_planes, offset))                                                                             \
    X(0, void, gr_poly_split_sections_draw, split_sections_draw,                                                        \
      (int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes), (nv, verts, npasses, passes))        \
    X(1, bool, gr_poly_split_at_tex_line, split_at_tex_line,                                                            \
      (gr_poly_split_rec *p, gr_poly_split_rec *a, gr_poly_split_rec *b, int npasses, gr_tmapper_pass *passes,          \
       int pass, int axis, float line),                                                                                 \
      (p, a, b, npasses, passes, pass, axis, line))                                                                     \
    X(1, bool, float_strictly_between, float_strictly_between, (float a, float b, float x), (a, b, x))                  \
    X(1, gr_multipass_vertex *, gr_poly_split_edge_vertex, split_edge_vertex,                                           \
      (gr_multipass_vertex *a, gr_multipass_vertex *b, float t, int npasses, gr_tmapper_pass *passes),                  \
      (a, b, t, npasses, passes))                                                                                       \
    X(1, void, gr_poly_reset_clip_verts, poly_reset_clip_verts, (), ())                                                 \
    X(1, void, gr_poly_begin, poly_begin, (bool buffered, float z, int a2, bool fixed_depth, float depth),              \
      (buffered, z, a2, fixed_depth, depth))                                                                            \
    X(1, void, gr_poly_buffer_skip, buf_skip, (int n), (n))                                                             \
    X(1, void, gr_poly_buffer_put_byte, buf_put_byte, (ubyte b), (b))                                                   \
    X(1, void, gr_poly_buffer_put_float, buf_put_float, (float f), (f))                                                 \
    X(1, void, gr_poly_vertex, poly_vertex, (gr_vertex *v), (v))                                                        \
    X(1, void, gr_poly_buffer_put_vector, buf_put_vector, (const vector3 *v), (v))                                      \
    X(1, void, gr_poly_set_texture, poly_set_texture,                                                                   \
      (gr::Mode mode, int bm, ubyte r, ubyte g, ubyte b, ubyte a, int stage), (mode, bm, r, g, b, a, stage))            \
    X(1, void, gr_poly_buffer_put_int, buf_put_int, (int i), (i))                                                       \
    X(1, void, gr_poly_buffer_put_data, buf_put_data, (const void *src, int n), (src, n))                               \
    X(1, void, gr_poly_uv, poly_uv, (float u, float v), (u, v))                                                         \
    X(1, void, gr_poly_rgb, poly_rgb, (ubyte r, ubyte g, ubyte b), (r, g, b))                                           \
    X(1, void, gr_poly_alpha, poly_alpha, (ubyte a), (a))                                                               \
    X(0, bool, gr_poly_end, poly_end, (), ())                                                                           \
    X(0, bool, gr_poly_clip_and_draw, poly_clip_and_draw,                                                               \
      (ubyte *codes, gr_multipass_vertex **list, gr_multipass_vertex **tmp), (codes, list, tmp))                        \
    X(1, gr_multipass_vertex **, gr_poly_clip_planes, poly_clip_planes,                                                 \
      (gr_multipass_vertex **src, gr_multipass_vertex **tmp, int *nv, ubyte *codes), (src, tmp, nv, codes))             \
    X(1, int, gr_poly_clip_plane, poly_clip_plane,                                                                      \
      (int plane, gr_multipass_vertex **src, gr_multipass_vertex **dst, int *nv, ubyte *codes),                         \
      (plane, src, dst, nv, codes))                                                                                     \
    X(1, gr_multipass_vertex *, gr_poly_clip_edge, poly_clip_edge,                                                      \
      (int plane, gr_multipass_vertex *on, gr_multipass_vertex *off), (plane, on, off))                                 \
    X(0, void, gr_poly_buffer_flush, buf_flush, (), ())                                                                 \
    X(1, ubyte, gr_poly_buffer_get_byte, buf_get_byte, (), ())                                                          \
    X(1, float, gr_poly_buffer_get_float, buf_get_float, (), ())                                                        \
    X(1, int, gr_poly_buffer_get_int, buf_get_int, (), ())                                                              \
    X(1, void, gr_poly_buffer_get_vector, buf_get_vector, (vector3 *out), (out))                                        \
    X(1, void, gr_poly_buffer_get_data, buf_get_data, (void *dst, int n), (dst, n))

enum gr3d_fn {
#define X(checked, ret, name, rs, params, args) GR3D_F_##rs,
    GR3D_FUNCTIONS(X)
#undef X
    GR3D_F_COUNT
};
static_assert(GR3D_F_COUNT == 65, "gr3d_rust: the table and gr3d.rs's F_COUNT");

// The C++ reference bodies, and the Rust exports.
#define X(checked, ret, name, rs, params, args) ret cpp_##name params;
GR3D_FUNCTIONS(X)
#undef X
extern "C" {
#define X(checked, ret, name, rs, params, args) ret rs_gr3d_##rs params;
GR3D_FUNCTIONS(X)
#undef X
extern unsigned long long rs_gr3d_counters[GR3D_F_COUNT];
}
void gr3d_light_desc_reset(gr_light_desc *d);   // modern/rust_gr3d.cpp: gr_light_desc::reset as a free function

#endif // ENGINE_RUST_GR3D_RUST_H
