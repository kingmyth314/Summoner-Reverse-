// engine/rust/levelrender_rust.h - the Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the level drawing
// (game/levelrender.cpp) also written in Rust (src/rust/pathfinding/src/levelrender.rs), for the 64-bit player build only.
// Not original source. Used only with RUST_LEVELRENDER (tools/link-build.mjs --rust / --rust-check, clang x64). Notes:
// src/rust/notes/levelrender.md.
//
// With RUST_LEVELRENDER each ported body of the unit is renamed cpp_<name> (one window per function, so the bodies and the
// Direct3D and Glide draw lists, which stay C++, call the public names), and modern/rust_levelrender.cpp defines the
// public names. The draw list's function-local arrays and the waving objects' timer move to the glue, so that check
// mode's two sides share them.
#ifndef ENGINE_RUST_LEVELRENDER_RUST_H
#define ENGINE_RUST_LEVELRENDER_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "vsdk/os/timestamp.h"
#include "engine/s3d/s3d.h"
#include "engine/rendering/levelrender.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"   // gr_vertex derives from vector3
// The layouts the Rust mirrors assume (levelrender.rs asserts the same numbers).
static_assert(sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, sx) == 0x0c && offsetof(gr_vertex, sw) == 0x14 &&
                  offsetof(gr_vertex, codes) == 0x18 && offsetof(gr_vertex, index) == 0x1b && offsetof(gr_vertex, u) == 0x1c &&
                  offsetof(gr_vertex, u2) == 0x24 && offsetof(gr_vertex, r) == 0x2c,
              "levelrender_rust: gr_vertex");
static_assert(sizeof(s3d_face) == 0x14 && offsetof(s3d_face, v) == 2 && offsetof(s3d_face, normal) == 8 &&
                  sizeof(lobj_face) == 8 && sizeof(s3d_box) == 0x18 && sizeof(s3d_render_group) == 4 &&
                  offsetof(s3d_render_group, num_vertices) == 2,
              "levelrender_rust: faces");
static_assert(sizeof(s3d_geometry) == 136 && offsetof(s3d_geometry, num_vertices) == 12 && offsetof(s3d_geometry, vertices) == 16 &&
                  offsetof(s3d_geometry, normals) == 24 && offsetof(s3d_geometry, uvs) == 32 &&
                  offsetof(s3d_geometry, vertex_dup) == 40 && offsetof(s3d_geometry, num_faces) == 48 &&
                  offsetof(s3d_geometry, faces) == 56 && offsetof(s3d_geometry, _unk30) == 76 &&
                  offsetof(s3d_geometry, groups) == 120 && offsetof(s3d_geometry, num_groups) == 128,
              "levelrender_rust: s3d_geometry");
static_assert(sizeof(lobj) == 144 && offsetof(lobj, mesh) == 8 && offsetof(lobj, flags) == 16 && offsetof(lobj, faces) == 24 &&
                  offsetof(lobj, lightmap_boxes) == 32 && offsetof(lobj, pos) == 40 && offsetof(lobj, orient) == 52 &&
                  offsetof(lobj, vertex_rgb) == 128,
              "levelrender_rust: lobj");
static_assert(sizeof(s3d_textured_record) == 40 && offsetof(s3d_textured_record, scale_x) == 4 &&
                  offsetof(s3d_textured_record, amplitude) == 12 && offsetof(s3d_textured_record, period) == 16 &&
                  offsetof(s3d_textured_record, weights) == 32,
              "levelrender_rust: s3d_textured_record");
static_assert(sizeof(s3d_light) == 76 && offsetof(s3d_light, pos) == 20 && offsetof(s3d_light, r) == 32 &&
                  offsetof(s3d_light, intensity) == 44 && offsetof(s3d_light, range_a) == 56 && offsetof(s3d_light, flags) == 64 &&
                  offsetof(s3d_light, texture) == 72,
              "levelrender_rust: s3d_light");
static_assert(sizeof(gr_light) == 0x98 && offsetof(gr_light, pos) == 0x20 && offsetof(gr_light, r) == 0x2c &&
                  offsetof(gr_light, intensity) == 0x38 && offsetof(gr_light, has_range) == 0x48 &&
                  offsetof(gr_light, range_near) == 0x4c && offsetof(gr_light, range_far) == 0x50,
              "levelrender_rust: gr_light");
static_assert(sizeof(gr__Screen) == 0xa8 && offsetof(gr__Screen, mode) == 0x0c && offsetof(gr__Screen, offset_x) == 0x2c &&
                  offsetof(gr__Screen, fog_alpha_near) == 0x7c && offsetof(gr__Screen, fog_vertex_far) == 0x8c &&
                  offsetof(gr__Screen, tint_enabled) == 0x90 && offsetof(gr__Screen, tint_b) == 0x9c,
              "levelrender_rust: gr__Screen");
static_assert(sizeof(s3d_level) == 368 && offsetof(s3d_level, meshes) == 64 && offsetof(s3d_level, num_lights) == 120 &&
                  offsetof(s3d_level, lights) == 128 && offsetof(s3d_level, num_textures) == 212 &&
                  offsetof(s3d_level, lightmap_bms) == 216 && offsetof(s3d_level, texture_bms) == 224 &&
                  offsetof(s3d_level, ambient) == 356,
              "levelrender_rust: s3d_level");
#pragma clang diagnostic pop
#endif

// The functions, in levelrender.rs's order.
enum {
    LEVELRENDER_F_CMD_TIME_MULT, LEVELRENDER_F_CMD_SPACE_MULT, LEVELRENDER_F_CMD_SMALL_MESH_THRESHOLD,
    LEVELRENDER_F_WAVE_LOBJ, LEVELRENDER_F_CREATE_VERTEX_BUFFER, LEVELRENDER_F_FREE_VERTEX_BUFFER,
    LEVELRENDER_F_LEVEL_LIGHTS_SETUP, LEVELRENDER_F_DEPTH, LEVELRENDER_F_FACE_VERTEX_COLORS,
    LEVELRENDER_F_SUM_POINT_LIGHTS, LEVELRENDER_F_DRAW_LIST_OPENGL, LEVELRENDER_F_COUNT,
    LEVELRENDER_E_FAN_RANGE = LEVELRENDER_F_COUNT, LEVELRENDER_C_COUNT
};

// The C++ bodies (game/levelrender.cpp's windows).
void cpp_cmd_time_mult();
void cpp_cmd_space_mult();
void cpp_cmd_small_mesh_threshold();
void cpp_levelrender_wave_lobj(lobj *l, vector3 *out);
void cpp_levelrender_create_vertex_buffer();
void cpp_levelrender_free_d3d_vertex_buffer();
void cpp_level_lights_setup();
gr_vertex **cpp_levelrender_face_vertex_colors(lobj *l, s3d_face *face, int unused, float *lightmap_uv, ubyte *codes,
                                               vector3 *verts, int *num_out, vector3 *colors, int lit);
int cpp_levelrender_sum_point_lights(vector3 *out, const vector3 *pos, const vector3 *normal, int count, gr_light **lights);
void cpp_levelrender_draw_list_opengl_gl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights);

// The glue's: the draw list's two function-local arrays and the waving objects' timer.
#define LEVELRENDER_RS_MAX_VERTS 4000           // LEVELRENDER_MAX_VERTS
extern vector3 levelrender_gl_proj_verts[LEVELRENDER_RS_MAX_VERTS];
extern vector3 levelrender_gl_vert_colors[LEVELRENDER_RS_MAX_VERTS];
GameTimer &levelrender_wave_timer_shared();

// The Rust (src/rust/pathfinding/src/levelrender.rs).
extern "C" {
extern unsigned long long rs_levelrender_counters[LEVELRENDER_C_COUNT];
void rs_levelrender_cmd_time_mult();
void rs_levelrender_cmd_space_mult();
void rs_levelrender_cmd_small_mesh_threshold();
void rs_levelrender_wave_lobj(lobj *l, vector3 *out);
void rs_levelrender_create_vertex_buffer();
void rs_levelrender_free_d3d_vertex_buffer();
void rs_levelrender_level_lights_setup();
float rs_levelrender_depth(float w);
gr_vertex **rs_levelrender_face_vertex_colors(lobj *l, s3d_face *face, float *lightmap_uv, ubyte *codes, vector3 *verts,
                                              int *num_out, vector3 *colors, int lit);
int rs_levelrender_sum_point_lights(vector3 *out, const vector3 *pos, const vector3 *normal, int count, gr_light **lights);
void rs_levelrender_draw_list_opengl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights);
}

// ---- Check mode's recorder (the glue) ------------------------------------------------------------------------------------
// The world calls of level_lights_setup and the draw list, as both sides make them in --rust-check: the C++'s through the
// macros of engine/rust/levelrender_record.h in its windows, the Rust's through the glue's shims. Recording: the call is
// made and noted; replaying: it is compared with the note, gets its answer, and is not made; else it is only made.
void lr_light_reset_all();
void lr_light_set_ambient(float r, float g, float b);
int lr_light_create_spot(const vector3 *pos, const vector3 *dir, float angle_a, float angle_b, float inner, float outer,
                         float intensity, float r, float g, float b, bool dynamic, int bm, const quaternion *orient);
int lr_light_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b, bool dynamic);
void lr_glVertexPointer(int size, unsigned type, int stride, const void *p);
void lr_glColorPointer(int size, unsigned type, int stride, const void *p);
void lr_glTexCoordPointer(int size, unsigned type, int stride, const void *p);
void lr_active_texture(unsigned unit);
void lr_client_active_texture(unsigned unit);
void lr_set_mode(gr::Mode mode);
int lr_tcache_set(int bm, float *u_scale, float *v_scale, int stage);
void lr_glDrawArrays(unsigned mode, int first, int count);
void lr_glDrawElements(unsigned mode, int count, unsigned type, const void *indices);

// For the out-of-game test (src/rust/pathfinding/src/levelrender/difftest.cpp).
void rust_levelrender_test_sampling(unsigned long long first, unsigned long long every);
unsigned long long rust_levelrender_test_compared(int f);
unsigned long long rust_levelrender_differences();

#endif // ENGINE_RUST_LEVELRENDER_RUST_H
