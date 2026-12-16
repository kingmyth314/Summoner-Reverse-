// engine/rust/vfx_rust.h - the Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/vfx.md, 2026-12-15): the
// particle systems (vsdk/unnamed_vfx_0x536950.cpp, unnamed_vfx_emitter_0x55ff00.cpp, unnamed_vfx_mesh_0x562a30.cpp)
// also written in Rust (src/rust/pathfinding/src/vfx.rs), for the 64-bit player build only. Not original source.
// Used only with RUST_VFX (tools/link-build.mjs --rust / --rust-check, clang x64) and by tools/rust-vfx-difftest.mjs.
//
// With RUST_VFX each ported member's C++ body sits in a window of its unit: it becomes a member cpp_<name> of the
// reference classes below (derived from the public class, no data of their own: the window device of
// src/rust/notes/README.md, "Shared helpers"); a free function's becomes cpp_<name>. Four windows rename only the
// class, because their bodies call another class's member of the same name: fx_recb0::update (fx_rec4c::update),
// vfx_base::load_bitmaps (vfx_material::load_bitmaps), vfx_emitter_desc::relocate and vfx_node_desc::relocate (the
// channels' relocate); the reference classes declare those four under the public name, hiding it. modern/rust_vfx.cpp defines the public names.
#ifndef ENGINE_RUST_VFX_RUST_H
#define ENGINE_RUST_VFX_RUST_H

#include <stddef.h>
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(vfx_instance) == 0x48 && offsetof(vfx_instance, elapsed) == 0xc && offsetof(vfx_instance, nodes) == 0x18
              && offsetof(vfx_instance, rec4c_list) == 0x2c && offsetof(vfx_instance, next) == 0x40, "vfx_rust: vfx_instance");
static_assert(sizeof(vfx_base) == 0x58 && offsetof(vfx_base, num_desc21c) == 0x16 && offsetof(vfx_base, node_descs) == 0x20
              && offsetof(vfx_base, materials) == 0x44 && offsetof(vfx_base, pos) == 0x48, "vfx_rust: vfx_base");
static_assert(sizeof(fx_recb0) == 0xb0 && offsetof(fx_recb0, ci) == 0x14 && offsetof(fx_recb0, m28) == 0x28
              && offsetof(fx_recb0, q7c) == 0x7c && offsetof(fx_recb0, num_live) == 0x96
              && offsetof(fx_recb0, particles) == 0x9c && offsetof(fx_recb0, next) == 0xa8, "vfx_rust: fx_recb0");
static_assert(sizeof(fx_rec28) == 0x28 && offsetof(fx_rec28, vel) == 8 && offsetof(fx_rec28, pos) == 0x14
              && offsetof(fx_rec28, next) == 0x20, "vfx_rust: fx_rec28");
static_assert(sizeof(fx_rec98) == 0x98 && offsetof(fx_rec98, ci) == 0x18 && offsetof(fx_rec98, m2c) == 0x2c
              && offsetof(fx_rec98, m5c) == 0x5c && offsetof(fx_rec98, next) == 0x90, "vfx_rust: fx_rec98");
static_assert(sizeof(fx_rec2c) == 0x2c && offsetof(fx_rec2c, q14) == 0x14 && offsetof(fx_rec2c, next) == 0x24, "vfx_rust: fx_rec2c");
static_assert(sizeof(vfx_inst21c) == 0xe8 && offsetof(vfx_inst21c, flags) == 0x68 && offsetof(vfx_inst21c, ci) == 0x6c
              && offsetof(vfx_inst21c, num_live) == 0x72 && offsetof(vfx_inst21c, next) == 0xe0, "vfx_rust: vfx_inst21c");
static_assert(sizeof(vfx_emitter_desc) == 0xe8 && offsetof(vfx_emitter_desc, frames) == 0x20
              && offsetof(vfx_emitter_desc, vis_flags) == 0x28 && offsetof(vfx_emitter_desc, stretch) == 0x32
              && offsetof(vfx_emitter_desc, offset) == 0x4c && offsetof(vfx_emitter_desc, orient) == 0x70
              && offsetof(vfx_emitter_desc, ch_a0) == 0xa0 && offsetof(vfx_emitter_desc, rate_ch) == 0xdc,
              "vfx_rust: vfx_emitter_desc");
static_assert(sizeof(vfx_node_desc) == 0xa8 && offsetof(vfx_node_desc, flags) == 0x18 && offsetof(vfx_node_desc, faces) == 0x38
              && offsetof(vfx_node_desc, frames_data) == 0x44 && offsetof(vfx_node_desc, morph) == 0x50
              && offsetof(vfx_node_desc, track) == 0x6c && offsetof(vfx_node_desc, rest_rot) == 0x7c
              && offsetof(vfx_node_desc, glow_name) == 0x94 && offsetof(vfx_node_desc, line_axis) == 0x9c,
              "vfx_rust: vfx_node_desc");
static_assert(sizeof(vfx_material) == 0x4c && offsetof(vfx_material, layers) == 0xc && offsetof(vfx_material, bitmap) == 0x3c
              && offsetof(vfx_material, curve48) == 0x48 && sizeof(vfx_tex_layer) == 0x14, "vfx_rust: vfx_material");
static_assert(sizeof(vfx_light_desc) == 0x30 && offsetof(vfx_light_desc, pos) == 8 && offsetof(vfx_light_desc, next) == 0x28,
              "vfx_rust: vfx_light_desc");
static_assert(sizeof(vfx_force_params) == 0x2c && sizeof(vfx_force_desc) == 0xa0 && sizeof(fx_rec4c) == 0x4c
              && sizeof(vfx_light_track) == 0x70 && sizeof(vfx_dummy_desc) == 0x64 && sizeof(vfx_camera_desc) == 0x64
              && sizeof(vfx_desc21c) == 0x21c && sizeof(vfx_node_ref) == 8 && sizeof(vfx_face_uv) == 0xc
              && sizeof(vfx_face_uv_anim) == 0x48 && sizeof(vfx_mesh_xform) == 0x84 && sizeof(vfx_vec_channel) == 0x24,
              "vfx_rust: the other records");
#pragma clang diagnostic pop
#endif

// ---- The C++ reference bodies (the three units under RUST_VFX) ----------------------------------------------------------
class vfx_base_vfx_cpp : public vfx_base {
public:
    void cpp_clear();
    void cpp_relocate_node(char *header_base, char *base);
    void load_bitmaps(int flag);   // class rename only (the body calls vfx_material::load_bitmaps)
    void cpp_init_vis_flags();
    void cpp_decode_tag(int index, int *kind, int *list, int *sub);
    int cpp_get_num_tags();
    void cpp_page_in_particle_bitmaps();
};
class vfx_instance_vfx_cpp : public vfx_instance {
public:
    void cpp_release_nodes();
    int cpp_init_nodes(vfx_base *base, bool no_light, bool level);
    bool cpp_process(float frametime, const vector3 *pos, const matrix *orient);
    void cpp_stop();
    bool cpp_is_stopped();
    void cpp_set_stopped(bool stopped);
    const char *cpp_get_node_name(int node);
    const char *cpp_get_tag_name(int tag);
    void cpp_bind_node(int node, character_instance *ci, int tag);
    bool cpp_node_can_bind(int node);
    void cpp_reset_flags(bool a, bool b);
    void cpp_get_node_transform(vector3 *pos, matrix *orient, int node);
    void cpp_get_node_world_transform(int node, vector3 pos, matrix orient, int a, int b, bool c);
    int cpp_find_tag(const char *name);
    void cpp_get_tag_transform(int tag, bool a, bool b);
    void cpp_render_node(vfx_node_ref *ref, const vector3 *pos, const matrix *orient);
    float cpp_get_time_left();
};
struct fx_recb0_vfx_cpp : fx_recb0 {
    void cpp_spawn(vfx_emitter_desc *desc, float t, float dt, const vector3 &vel);
    void cpp_init_particle(vfx_emitter_desc *desc, fx_rec28 *p, float frac, float age, const vector3 &vel);
    void cpp_apply_forces(vfx_emitter_desc *desc, fx_rec28 *p, vfx_force_params *forces, int count, float dt);
    void cpp_move_particles(vfx_emitter_desc *desc, float t, float dt);
    void cpp_init(vfx_emitter_desc *desc);
    void cpp_get_transform(vfx_emitter_desc *desc, float t, bool wrapped);
    void update(vfx_emitter_desc *desc, float t, const vector3 *pos, const matrix *orient, bool wrapped);   // class rename only
    void cpp_render(vfx_emitter_desc *desc, float t);
};
class vfx_emitter_desc_vfx_cpp : public vfx_emitter_desc {
public:
    void relocate(char *header_base, char *base);   // class rename only
};
struct fx_rec98_vfx_cpp : fx_rec98 {
    void cpp_init(vfx_node_desc *desc);
    void cpp_stub_ret10(int a, int b, int c, int d);
    void cpp_render(vfx_node_desc *desc, float t, const vector3 *pos, const matrix *orient);
    void cpp_render_billboards(vfx_node_desc *desc, float t);
    void cpp_render_mesh(vfx_node_desc *desc, float t);
    void cpp_update_frame(vfx_node_desc *desc, float t);
};
struct vfx_node_desc_vfx_cpp : vfx_node_desc {
    void relocate(char *header_base, char *base);   // class rename only
    void cpp_load_bitmap(int flags);
};
void cpp_vfx_get_camera(vector3 *pos, quaternion *rot);
void cpp_vfx_instance__setup_render_state(ubyte *out, vfx_instance *vi);
void cpp_vfx_render_state_reset();
void cpp_cmd_dump_mesh_frames();

// ---- The Rust (src/rust/pathfinding/src/vfx.rs) ----------------------------------------------------------------------------
#define RS_VFX_F_COUNT 45
#define RS_VFX_C_COUNT 46
extern "C" {
extern unsigned long long rs_vfx_counters[RS_VFX_C_COUNT];
void rs_vfx_base_clear(vfx_base *b);
void rs_vfx_release_nodes(vfx_instance *vi);
int rs_vfx_init_nodes(vfx_instance *vi, vfx_base *base, bool no_light, bool level);
void rs_vfx_relocate_node(vfx_base *b, char *header_base, char *base);
void rs_vfx_load_bitmaps(vfx_base *b, int flag);
void rs_vfx_init_vis_flags(vfx_base *b);
bool rs_vfx_process(vfx_instance *vi, float frametime, const vector3 *pos, const matrix *orient);
void rs_vfx_stop(vfx_instance *vi);
bool rs_vfx_is_stopped(vfx_instance *vi);
void rs_vfx_set_stopped(vfx_instance *vi, bool stopped);
void rs_vfx_decode_tag(vfx_base *b, int index, int *kind, int *list, int *sub);
const char *rs_vfx_get_node_name(vfx_instance *vi, int node);
const char *rs_vfx_get_tag_name(vfx_instance *vi, int tag);
void rs_vfx_bind_node(vfx_instance *vi, int node, character_instance *ci, int tag);
bool rs_vfx_node_can_bind(vfx_instance *vi, int node);
void rs_vfx_reset_flags(vfx_instance *vi, bool a, bool b);
void rs_vfx_get_node_transform(vfx_instance *vi, vector3 *pos, matrix *orient, int node);
void rs_vfx_get_node_world_transform(vfx_instance *vi, int node, const vector3 *pos, const matrix *orient, int a, int b, bool c);
int rs_vfx_find_tag(vfx_instance *vi, const char *name);
void rs_vfx_get_tag_transform(vfx_instance *vi, int tag, bool a, bool b);
void rs_vfx_render_node(vfx_instance *vi, vfx_node_ref *ref, const vector3 *pos, const matrix *orient);
int rs_vfx_get_num_tags(vfx_base *b);
void rs_vfx_page_in_particle_bitmaps(vfx_base *b);
void rs_vfx_get_camera(vector3 *pos, quaternion *rot);
void rs_vfx_setup_render_state(ubyte *out, vfx_instance *vi);
void rs_vfx_render_state_reset();
float rs_vfx_get_time_left(vfx_instance *vi);
void rs_vfx_em_spawn(fx_recb0 *e, vfx_emitter_desc *desc, float t, float dt, const vector3 *vel);
void rs_vfx_em_init_particle(fx_recb0 *e, vfx_emitter_desc *desc, fx_rec28 *p, float frac, float age, const vector3 *vel);
void rs_vfx_em_apply_forces(fx_recb0 *e, vfx_emitter_desc *desc, fx_rec28 *p, vfx_force_params *forces, int count, float dt);
void rs_vfx_em_move_particles(fx_recb0 *e, vfx_emitter_desc *desc, float t, float dt);
void rs_vfx_emd_relocate(vfx_emitter_desc *d, char *header_base, char *base);
void rs_vfx_em_init(fx_recb0 *e, vfx_emitter_desc *desc);
void rs_vfx_em_get_transform(fx_recb0 *e, vfx_emitter_desc *desc, float t, bool wrapped);
void rs_vfx_em_update(fx_recb0 *e, vfx_emitter_desc *desc, float t, const vector3 *pos, const matrix *orient, bool wrapped);
void rs_vfx_em_render(fx_recb0 *e, vfx_emitter_desc *desc, float t);
void rs_vfx_cmd_dump_mesh_frames();
void rs_vfx_m_init(fx_rec98 *m, vfx_node_desc *desc);
void rs_vfx_m_stub_ret10(fx_rec98 *m, int a, int b, int c, int d);
void rs_vfx_m_render(fx_rec98 *m, vfx_node_desc *desc, float t, const vector3 *pos, const matrix *orient);
void rs_vfx_m_render_billboards(fx_rec98 *m, vfx_node_desc *desc, float t);
void rs_vfx_m_render_mesh(fx_rec98 *m, vfx_node_desc *desc, float t);
void rs_vfx_m_update_frame(fx_rec98 *m, vfx_node_desc *desc, float t);
void rs_vfx_nd_relocate(vfx_node_desc *d, char *header_base, char *base);
void rs_vfx_nd_load_bitmap(vfx_node_desc *d, int flags);
}

#endif
