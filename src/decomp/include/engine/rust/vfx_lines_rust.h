// engine/rust/vfx_lines_rust.h - the Rust port, round 10 (docs/future/rust-port.md, src/rust/notes/vfx_lines.md,
// 2026-12-18): the effect channels, force states, dummies, materials and cameras, and the 3D line / quad helpers
// (vsdk/unnamed_vfx_channel_0x55b440.cpp, unnamed_vfx_dummy_0x55fc70.cpp, unnamed_vfx_material_0x564d70.cpp,
// unnamed_gr_line_0x53e520.cpp) also written in Rust (src/rust/pathfinding/src/vfx_lines.rs), for the 64-bit player
// build only. Not original source. Used only with RUST_VFX_LINES and by tools/rust-vfx_lines-difftest.mjs.
//
// With RUST_VFX_LINES each ported member's C++ body sits in a window of its unit that renames only the class: it
// becomes a member of the same name of the reference classes below (no data of their own), which hides the public one.
// Only the class is renamed because most bodies call another class's member of the same name (eval, relocate). A free
// function's body becomes cpp_<name>. modern/rust_vfx_lines.cpp defines the public names.
#ifndef ENGINE_RUST_VFX_LINES_RUST_H
#define ENGINE_RUST_VFX_LINES_RUST_H

#include <stddef.h>
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_gr_line_0x53e520.h"

#ifdef _WIN64
// What the Rust's mirrors assume (it asserts the sizes on its side).
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(vfx_channel) == 0xc && offsetof(vfx_channel, size) == 4 && offsetof(vfx_channel, cursor) == 8, "vfx_lines_rust: vfx_channel");
static_assert(sizeof(vfx_node) == 0x64 && offsetof(vfx_node, pos) == 0x10 && offsetof(vfx_node, orient) == 0x34
              && offsetof(vfx_node_header, frame_word) == 0xc, "vfx_lines_rust: vfx_node");
static_assert(sizeof(vfx_dummy_desc) == 0x64 && offsetof(vfx_dummy_desc, flags) == 0xc && offsetof(vfx_dummy_desc, pos) == 0x10
              && offsetof(vfx_dummy_desc, orient) == 0x34, "vfx_lines_rust: vfx_dummy_desc");
static_assert(sizeof(vfx_camera_desc) == 0x64 && offsetof(vfx_camera_desc, start_frame) == 0xc
              && offsetof(vfx_camera_desc, end_frame) == 0xe && offsetof(vfx_camera_desc, pos) == 0x10
              && offsetof(vfx_camera_desc, orient) == 0x34, "vfx_lines_rust: vfx_camera_desc");
static_assert(sizeof(vfx_force_desc) == 0xa0 && offsetof(vfx_force_desc, ch64) == 0x64 && offsetof(vfx_force_desc, ch94) == 0x94,
              "vfx_lines_rust: vfx_force_desc");
static_assert(sizeof(vfx_force_params) == 0x2c && offsetof(vfx_force_params, strength) == 0x18, "vfx_lines_rust: vfx_force_params");
static_assert(sizeof(fx_rec4c) == 0x4c && offsetof(fx_rec4c, time) == 8 && offsetof(fx_rec4c, rot) == 0x18
              && offsetof(fx_rec4c, prev_rot) == 0x34, "vfx_lines_rust: fx_rec4c");
static_assert(sizeof(fx_rec2c) == 0x2c && offsetof(fx_rec2c, v08) == 8 && offsetof(fx_rec2c, q14) == 0x14, "vfx_lines_rust: fx_rec2c");
static_assert(sizeof(vfx_tex_layer) == 0x14 && offsetof(vfx_tex_layer, start) == 8 && offsetof(vfx_tex_layer, mode) == 0x10,
              "vfx_lines_rust: vfx_tex_layer");
static_assert(sizeof(vfx_material) == 0x4c && offsetof(vfx_material, layers) == 0xc && offsetof(vfx_material, curve34) == 0x34
              && offsetof(vfx_material, bitmap) == 0x3c && offsetof(vfx_material, curve48) == 0x48, "vfx_lines_rust: vfx_material");
static_assert(sizeof(vfx_base_tag) == 0x14 && offsetof(vfx_base_tag, count) == 0xc && offsetof(vfx_base_tag, refs) == 0x10
              && sizeof(vfx_tag_ref) == 8, "vfx_lines_rust: vfx_base_tag");
static_assert(sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, sx) == 0xc && offsetof(gr_vertex, codes) == 0x18
              && offsetof(gr_vertex, _unk1a) == 0x1a && offsetof(gr_vertex, u) == 0x1c && offsetof(gr_vertex, r) == 0x2c,
              "vfx_lines_rust: gr_vertex");
static_assert(sizeof(gr__Screen) == 0xa8 && offsetof(gr__Screen, current_color) == 0x54 && offsetof(gr__Screen, current_bitmap) == 0x58
              && offsetof(gr__Screen, poly_arg_a4) == 0xa4, "vfx_lines_rust: gr__Screen");
#pragma clang diagnostic pop
#endif

// ---- The C++ reference bodies (the units' windows) --------------------------------------------------------------------
struct fx_rec4c_vl_cpp : fx_rec4c {
    void clear();
    void update(vfx_force_desc *f, float t);
    void get_transform(vfx_force_desc *f, vfx_force_params *out, float t);
};
class vfx_force_desc_vl_cpp : public vfx_force_desc {
public:
    void relocate(char *header_base, char *base);
    float get_channel64(int frame);
    float get_channel70(int frame);
    float get_channel7c(int frame);
    float get_channel88(int frame);
    float get_channel94(int frame);
};
class vfx_node_vl_cpp : public vfx_node {
public:
    vector3 get_pos(int frame);
    cquat get_orient(int frame);
};
class vfx_vec_channel_vl_cpp : public vfx_vec_channel {
public:
    void relocate(char *base);
    vector3 eval(int frame);
};
class vfx_quat_channel_vl_cpp : public vfx_quat_channel {
public:
    void relocate(char *base);
    cquat eval(int frame);
};
class vfx_node_header_vl_cpp : public vfx_node_header {
public:
    void relocate(char *header_base, char *base);
};
class vfx_channel_vl_cpp : public vfx_channel {
public:
    short eval(int frame);
};
struct fx_rec2c_vl_cpp : fx_rec2c {
    void reset();
    void update(vfx_dummy_desc *desc, float t);
};
struct vfx_dummy_desc_vl_cpp : vfx_dummy_desc {
    void relocate(char *header_base, char *base);
};
struct vfx_tex_layer_vl_cpp : vfx_tex_layer {
    int get_frame_bitmap(float t);
    int get_frame_bitmap_frac(float f);
    void relocate(char *header_base);
    void load_bitmap(int flags);
};
struct vfx_material_vl_cpp : vfx_material {
    float eval_curve34(float t);
    float eval_curve44(float t);
    float eval_curve48(float t);
    void relocate(char *header_base, char *base);
    void load_bitmaps(int flags);
};
struct vfx_base_tag_vl_cpp : vfx_base_tag {
    void relocate(char *header_base, char *base);
};
struct vfx_camera_desc_vl_cpp : vfx_camera_desc {
    bool get_transform(float t, vector3 *pos, quaternion *rot);
    void relocate(char *header_base, char *base);
};
bool cpp_gr_line_3d(gr_vertex *p0, gr_vertex *p1, gr::Mode mode);
void cpp_gr_line_3d_world(const vector3 *a, const vector3 *b, gr::Mode mode);
void cpp_cmd_use_buffered_alpha_polys();
void cpp_gr_set_use_buffered_alpha_polys(bool on);
bool cpp_gr_poly(int n, gr_vertex **verts, gr::Mode mode, bool fixed_depth, float depth);
int cpp_gr_clip_and_project_poly(int n, gr_vertex **verts);
bool cpp_gr_bitmap_3d_projected(gr_vertex *pnt, float angle, float size, gr::Mode mode);
bool cpp_gr_bitmap_3d_oriented_quad(gr_vertex *pnt, float angle, float width, float height, gr::Mode mode);
bool cpp_gr_bitmap_3d(vector3 *pos, float angle, float size, gr::Mode mode);
bool cpp_gr_bitmap_3d_oriented(const vector3 *pos, float angle, float width, float height, gr::Mode mode);
bool cpp_gr_line_quad_3d(const vector3 *p0, const vector3 *p1, float width, gr::Mode mode);

// ---- The Rust (src/rust/pathfinding/src/vfx_lines.rs) -------------------------------------------------------------------
#define RS_VFX_LINES_COUNT 43
extern "C" {
extern unsigned long long rs_vfx_lines_counters[RS_VFX_LINES_COUNT];
void rs_vfx_lines_force_clear(fx_rec4c *r);
void rs_vfx_lines_force_update(fx_rec4c *r, vfx_force_desc *f, float t);
void rs_vfx_lines_force_get_transform(const fx_rec4c *r, vfx_force_desc *f, vfx_force_params *out, float t);
void rs_vfx_lines_force_relocate(vfx_force_desc *f, char *header_base, char *base);
void rs_vfx_lines_node_get_pos(vfx_node *n, int frame, vector3 *out);
void rs_vfx_lines_vec_eval(vfx_vec_channel *c, int frame, vector3 *out);
void rs_vfx_lines_node_get_orient(vfx_node *n, int frame, cquat *out);
void rs_vfx_lines_quat_eval(vfx_quat_channel *c, int frame, cquat *out);
float rs_vfx_lines_get_channel64(vfx_force_desc *f, int frame);
float rs_vfx_lines_get_channel70(vfx_force_desc *f, int frame);
float rs_vfx_lines_get_channel7c(vfx_force_desc *f, int frame);
float rs_vfx_lines_get_channel88(vfx_force_desc *f, int frame);
float rs_vfx_lines_get_channel94(vfx_force_desc *f, int frame);
void rs_vfx_lines_vec_relocate(vfx_vec_channel *c, char *base);
void rs_vfx_lines_quat_relocate(vfx_quat_channel *c, char *base);
void rs_vfx_lines_header_relocate(vfx_node_header *h, char *header_base, char *base);
short rs_vfx_lines_channel_eval(vfx_channel *c, int frame);
void rs_vfx_lines_dummy_reset(fx_rec2c *d);
void rs_vfx_lines_dummy_update(fx_rec2c *d, vfx_dummy_desc *desc, float t);
void rs_vfx_lines_dummy_relocate(vfx_dummy_desc *d, char *header_base, char *base);
int rs_vfx_lines_frame_bitmap(const vfx_tex_layer *l, float t);
int rs_vfx_lines_frame_bitmap_frac(const vfx_tex_layer *l, float frac);
float rs_vfx_lines_curve34(const vfx_material *m, float t);
float rs_vfx_lines_curve44(const vfx_material *m, float t);
float rs_vfx_lines_curve48(const vfx_material *m, float t);
void rs_vfx_lines_material_relocate(vfx_material *m, char *header_base, char *base);
void rs_vfx_lines_material_load_bitmaps(vfx_material *m, int flags);
void rs_vfx_lines_tex_relocate(vfx_tex_layer *l, char *header_base);
void rs_vfx_lines_tex_load_bitmap(vfx_tex_layer *l, int flags);
void rs_vfx_lines_tag_relocate(vfx_base_tag *t, char *header_base, char *base);
bool rs_vfx_lines_camera_get_transform(vfx_camera_desc *c, float t, vector3 *pos, quaternion *rot);
void rs_vfx_lines_camera_relocate(vfx_camera_desc *c, char *header_base, char *base);
bool rs_vfx_lines_line_3d(gr_vertex *p0, gr_vertex *p1, unsigned mode);
void rs_vfx_lines_line_3d_world(const vector3 *a, const vector3 *b, unsigned mode);
void rs_vfx_lines_cmd_buffered();
void rs_vfx_lines_set_buffered(bool on);
bool rs_vfx_lines_poly(int n, gr_vertex **verts, unsigned mode, bool fixed_depth, float depth);
int rs_vfx_lines_clip_and_project(int n, gr_vertex **verts);
bool rs_vfx_lines_bitmap_3d_projected(gr_vertex *pnt, float angle, float size, unsigned mode);
bool rs_vfx_lines_oriented_quad(gr_vertex *pnt, float angle, float width, float height, unsigned mode);
bool rs_vfx_lines_bitmap_3d(const vector3 *pos, float angle, float size, unsigned mode);
bool rs_vfx_lines_bitmap_3d_oriented(const vector3 *pos, float angle, float width, float height, unsigned mode);
bool rs_vfx_lines_line_quad_3d(const vector3 *p0, const vector3 *p1, float width, unsigned mode);
}

#endif
