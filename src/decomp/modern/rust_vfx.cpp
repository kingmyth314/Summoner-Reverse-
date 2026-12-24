// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module vfx (vsdk/unnamed_vfx_0x536950.cpp,
// unnamed_vfx_emitter_0x55ff00.cpp and unnamed_vfx_mesh_0x562a30.cpp) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_VFX. Not original code. Notes: src/rust/notes/vfx.md.
//
// With RUST_VFX the three units' 45 ported functions keep their C++ bodies as members cpp_<name> of the reference
// classes (free functions: cpp_<name>; four windows rename only the class), see engine/rust/vfx_rust.h. This file
// defines the public names.
//
// --rust: each public name forwards to the Rust export rs_vfx_<name> (src/rust/pathfinding/src/vfx.rs).
//
// --rust-check: an outermost call of a compared function (30) saves what it can write (the snapshot: the record and
// its rings, the emitter's particles, force states and descriptors, the out-parameters, the render-state globals, the
// mesh scratch arrays and the key-channel records whose caches eval moves, the rand state), runs the Rust, writes the
// saved state back, runs the C++ (the game goes on with the C++ state and result), and compares results and state. A
// call made while a comparison runs goes to the C++ body (the depth guard). Trace-only (the C++ alone, 15): what
// allocates or frees records or lights (init_nodes, release_nodes), relocates or loads a whole base (relocate_node,
// load_bitmaps, the mesh descriptor's relocate and load_bitmap, init_vis_flags), runs the instance (process: lights,
// vif records, cameras), and every renderer (render_node, the emitter's and the mesh's render, render_billboards,
// render_mesh, page_in_particle_bitmaps) and the console command. Inside a trace-only C++ body the compared callees
// (fx_recb0::update, init, fx_rec98::update_frame, ...) are called by their public names, so they are compared there.
//
// Not covered by the snapshot (Inferred from the code): a bound emitter's or mesh's character_instance bone cache,
// which compute_bone_matrix fills on the first side (both sides get the same matrix; the cache ends as after the C++
// alone). find_tag's ">>> FAILED TO GET TAG" line is printed by the C++ side only (the Rust side runs quiet).
#if defined(RUST_VFX) && !defined(RUST_VFX_RETIRED)

#include <string.h>
#include <stdio.h>
#include <stdint.h>
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_gr_3d_0x50d9b0.h"
#include "vsdk/gr/unnamed_lights_0x51e070.h"
#include "vsdk/gr/unnamed_gr_line_0x53e520.h"
#include "vsdk/gr/unnamed_gr_poly_0x5450c0.h"
#include "vsdk/gr/unnamed_clip_0x5590b0.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/math/unnamed_perlin_0x546d00.h"
#include "vsdk/os/console.h"
#include <math.h>
#define RG_SNAP_RANGES 1024
#define RG_SNAP_BYTES (512 * 1024)
#include "engine/rust/vfx_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// ---- The shims: the Rust's way to the C++ outside the ported functions --------------------------------------------------

extern bool Dump_mesh_frames;   // the mesh unit's .bss (no header declares it)
static bool vfx_quiet;   // the Rust side of a compared find_tag: no print
static unsigned long long nan_sign_diffs;   // check mode: particle words NaN on both sides, but different NaNs (below)

extern "C" {
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
vfx_base *vfx_cb_get_base(int id) { return effect_get_base(id); }
void vfx_cb_light_create(vfx_light_desc *l, void *track, bool no_light) { l->create_light((vfx_light_track *)track, no_light); }
void vfx_cb_light_free(vfx_light_desc *l) { l->free_light(); }
void vfx_cb_light_update(vfx_light_desc *l, void *track, float t, const vector3 *pos, const matrix *orient)
{ l->update_light(track, t, pos, orient); }
void vfx_cb_dummy_reset(fx_rec2c *d) { d->reset(); }
void vfx_cb_dummy_update(fx_rec2c *d, void *desc, float t) { d->update((vfx_dummy_desc *)desc, t); }
vfx_inst21c *vfx_cb_vif_instantiate(void *desc, bool level) { return vif_instantiate_level((vfx_desc21c *)desc, level); }
void vfx_cb_vif_release(vfx_inst21c *rec, void *desc) { vif_record_release(rec, (vfx_desc21c *)desc); }
void vfx_cb_vif_update(vfx_inst21c *rec, void *desc, int flag, const vector3 *pos, const matrix *orient, int unk0c)
{ vif_emitter_update(rec, (vfx_desc21c *)desc, flag, pos, orient, unk0c); }
bool vfx_cb_camera_get_transform(void *cam, float t, vector3 *pos, quaternion *rot)
{ return ((vfx_camera_desc *)cam)->get_transform(t, pos, rot); }
void vfx_cb_attached_light_free(int slot) { attached_light_free(slot); }
void vfx_cb_gr_page_in(int bm, int a) { gr_page_in(bm, a); }
#endif
// the public names of the ported functions
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_pub_node_init(fx_rec98 *m, vfx_node_desc *d) { m->init(d); }
void vfx_cb_pub_node_render(fx_rec98 *m, vfx_node_desc *d, float t, const vector3 *pos, const matrix *orient)
{ m->render(d, t, pos, orient); }
void vfx_cb_pub_em_init(fx_recb0 *e, vfx_emitter_desc *d) { e->init(d); }
void vfx_cb_pub_em_update(fx_recb0 *e, vfx_emitter_desc *d, float t, const vector3 *pos, const matrix *orient, bool wrapped)
{ e->update(d, t, pos, orient, wrapped); }
void vfx_cb_pub_em_render(fx_recb0 *e, vfx_emitter_desc *d, float t) { e->render(d, t); }
void vfx_cb_pub_stop(vfx_instance *vi) { vi->stop(); }
void vfx_cb_pub_emd_relocate(vfx_emitter_desc *d, char *hb, char *b) { d->relocate(hb, b); }
void vfx_cb_pub_nd_relocate(vfx_node_desc *d, char *hb, char *b) { d->relocate(hb, b); }
void vfx_cb_pub_nd_load_bitmap(vfx_node_desc *d, int flags) { d->load_bitmap(flags); }
void vfx_cb_pub_update_frame(fx_rec98 *m, vfx_node_desc *d, float t) { m->update_frame(d, t); }
void vfx_cb_pub_render_billboards(fx_rec98 *m, vfx_node_desc *d, float t) { m->render_billboards(d, t); }
void vfx_cb_pub_render_mesh(fx_rec98 *m, vfx_node_desc *d, float t) { m->render_mesh(d, t); }
#endif
// relocation and bitmaps of the other record kinds
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_reloc_ptr(void *p, char *base) { reloc_ptr(p, base); }
void vfx_cb_light_track_relocate(void *t, char *hb, char *b) { ((vfx_light_track *)t)->relocate(hb, b); }
void vfx_cb_desc21c_relocate(void *d, char *hb) { ((vfx_desc21c *)d)->relocate(hb); }
void vfx_cb_dummy_relocate(void *d, char *hb, char *b) { ((vfx_dummy_desc *)d)->relocate(hb, b); }
void vfx_cb_force_relocate(void *d, char *hb, char *b) { ((vfx_force_desc *)d)->relocate(hb, b); }
void vfx_cb_camera_relocate(void *d, char *hb, char *b) { ((vfx_camera_desc *)d)->relocate(hb, b); }
void vfx_cb_tag_relocate(void *d, char *hb, char *b) { ((vfx_base_tag *)d)->relocate(hb, b); }
void vfx_cb_material_relocate(vfx_material *m, char *hb, char *b) { m->relocate(hb, b); }
void vfx_cb_material_load_bitmaps(vfx_material *m, int flags) { m->load_bitmaps(flags); }
void vfx_cb_desc21c_load_bitmap(void *d, int flags) { ((vfx_desc21c *)d)->load_bitmap(flags); }
void vfx_cb_node_header_relocate(void *h, char *hb, char *b) { ((vfx_node_header *)h)->relocate(hb, b); }
void vfx_cb_vec_channel_relocate(void *c, char *b) { ((vfx_vec_channel *)c)->relocate(b); }
void vfx_cb_quat_channel_relocate(void *c, char *b) { ((vfx_quat_channel *)c)->relocate(b); }
#endif
#ifdef RUST_PATH_ASSETS
void path_assets_face_uv_anim_relocate(void *c, char *base);
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_face_uv_anim_relocate(void *c, char *b) { path_assets_face_uv_anim_relocate(c, b); }   // round 12: path_assets.md
#endif
#else
void vfx_cb_face_uv_anim_relocate(void *c, char *b) { ((vfx_face_uv_anim *)c)->relocate(b); }
#endif
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_anim_track_relocate(void *c, char *b) { ((anim_track *)c)->relocate(b); }
int vfx_cb_bm_load(const char *name, int path, int flags) { return bm_load(name, path, flags); }
#endif
// strings
int vfx_cb_strnicmp_vis(const char *s) { return _strnicmp(s, "$vis", 4); }
int vfx_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
int vfx_cb_strcmp(const char *a, const char *b) { return strcmp(a, b); }
void vfx_cb_strcpy(char *d, const char *s) { strcpy(d, s); }
void vfx_cb_print_failed_tag(const char *name)
{
    if (!vfx_quiet)
        printf(">>> FAILED TO GET TAG %s\n", name);
}
// maths
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_v_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
#endif
void vfx_cb_v_rotate(vector3 *v, const matrix *m) { v->rotate(*m); }
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_v_normalize_safe(vector3 *v) { v->normalize_safe(); }
void vfx_cb_v_normalize(vector3 *v) { v->normalize(); }
void vfx_cb_v_random_unit_vector(vector3 *v) { v->random_unit_vector(); }
void vfx_cb_v_zero(vector3 *v) { v->zero(); }
void vfx_cb_m_make_identity(matrix *m) { m->make_identity(); }
void vfx_cb_q_to_matrix_b(const quaternion *q, matrix *m) { q->to_matrix_b(m); }
#endif
void vfx_cb_q_from_matrix_ptr(quaternion *q, const matrix *m) { *q = quaternion(m); }
void vfx_cb_q_from_matrix_ref(quaternion *q, const matrix *m) { quaternion r(*m); *q = r; }
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_q_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t) { quaternion_slerp(out, a, b, t); }
#endif
void vfx_cb_m43_bone(void *ci, int tag, matrix43 *out) { *out = ((character_instance *)ci)->compute_bone_matrix(tag); }
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_m43_get_rotation(const matrix43 *m, matrix *out) { m->get_rotation(out); }
#endif
void vfx_cb_m43_from_pos_rot(matrix43 *out, const vector3 *pos, const matrix *rot) { matrix43 w(*pos, *rot); *out = w; }
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_m43_set(matrix43 *m, const quaternion *q, const vector3 *pos) { m->set(*q, *pos); }
void vfx_cb_m43_set_product(matrix43 *m, const matrix43 *a, const matrix43 *b) { m->set_product_4x4(*a, *b); }
float vfx_cb_frand_range(float lo, float hi) { return frand_range(lo, hi); }
#endif
float vfx_cb_perlin_noise3(const vector3 *v) { return perlin_noise3(*v); }
double vfx_cb_exp(double x) { return exp(x); }
// the key channels, materials, bit arrays, force states, tracks
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
short vfx_cb_ch_eval(vfx_channel *c, int frame) { return c->eval(frame); }
#endif
void vfx_cb_vec_ch_eval(void *c, int frame, vector3 *out) { *out = ((vfx_vec_channel *)c)->eval(frame); }
void vfx_cb_quat_ch_eval(void *c, int frame, cquat *out) { *out = ((vfx_quat_channel *)c)->eval(frame); }
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float vfx_cb_mat_curve34(vfx_material *m, float t) { return m->eval_curve34(t); }
float vfx_cb_mat_curve44(vfx_material *m, float t) { return m->eval_curve44(t); }
float vfx_cb_mat_curve48(vfx_material *m, float t) { return m->eval_curve48(t); }
int vfx_cb_layer_frame_bitmap(vfx_tex_layer *l, float t) { return l->get_frame_bitmap(t); }
int vfx_cb_layer_frame_bitmap_frac(vfx_tex_layer *l, float f) { return l->get_frame_bitmap_frac(f); }
int vfx_cb_bitarray_get(void *b, int bit) { return ((BitArray *)b)->get(bit); }
void vfx_cb_force_state_update(void *r, void *f, float t) { ((fx_rec4c *)r)->update((vfx_force_desc *)f, t); }
void vfx_cb_force_state_get_transform(void *r, void *f, vfx_force_params *out, float t)
{ ((fx_rec4c *)r)->get_transform((vfx_force_desc *)f, out, t); }
#endif
int vfx_cb_track_num_keys(void *t, int which)
{
    anim_track *a = (anim_track *)t;
    return which == 0 ? a->num_pos_keys : which == 1 ? a->num_rot_keys : a->num_scale_keys;
}
void vfx_cb_track_get_position(void *t, int time, vector3 *out) { *out = ((anim_track *)t)->get_position(time); }
void vfx_cb_track_get_rotation(void *t, int time, quaternion *out) { *out = ((anim_track *)t)->get_rotation(time, false); }
void vfx_cb_track_get_scale(void *t, int time, vector3 *out) { *out = ((anim_track *)t)->get_scale(time); }
// drawing: the modes by number (0 particle additive, 1 particle alpha, 2 flat additive, 3 flat alpha, 4 level alpha
// add, 5 mesh alpha, 6 mesh opaque)
unsigned vfx_cb_mode(int which)
{
    switch (which) {
    case 0: return (unsigned)gr_mode_particle_additive.value;
    case 1: return (unsigned)gr_mode_particle_alpha.value;
    case 2: return (unsigned)gr_mode_vfx_flat_additive.value;
    case 3: return (unsigned)gr_mode_vfx_flat_alpha.value;
    case 4: return (unsigned)gr_mode_level_alpha_add.value;
    case 5: return (unsigned)gr_mode_mesh_alpha.value;
    default: return (unsigned)gr_mode_vfx_mesh_opaque.value;
    }
}
static gr::Mode vfx_mode(unsigned v)
{
    gr::Mode m;
    m.value = (gr_mode)v;
    return m;
}
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_gr_start_instance(const vector3 *pos, const matrix *orient, int a) { gr_start_instance(pos, orient, a); }
void vfx_cb_gr_stop_instance() { gr_stop_instance(); }
void vfx_cb_gr_set_texture(int bm, int a) { gr_set_texture(bm, a); }
void vfx_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
#endif
void vfx_cb_gr_bitmap_3d(vector3 *pos, float angle, float size, unsigned mode) { gr_bitmap_3d(pos, angle, size, vfx_mode(mode)); }
void vfx_cb_gr_bitmap_3d_oriented(const vector3 *pos, float angle, float w, float h, unsigned mode)
{ gr_bitmap_3d_oriented(pos, angle, w, h, vfx_mode(mode)); }
void vfx_cb_gr_line_quad_3d(const vector3 *p0, const vector3 *p1, float w, unsigned mode)
{ gr_line_quad_3d(p0, p1, w, vfx_mode(mode)); }
int vfx_cb_gr_get_point_fog_value(int a, const vector3 *p) { return gr_get_point_fog_value(a, p); }
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_gr_get_eye(vector3 *pos, matrix *m) { gr_get_eye(pos, m); }
#endif
// fx_recb0::render's flat particle: the three corners rotated and projected, the tip black, then gr_poly.
void vfx_cb_gr_flat_triangle(const vector3 *va, const vector3 *vb, const vector3 *vc, const ubyte *rgb, ubyte a, unsigned mode)
{
    gr_vertex v0;
    gr_vertex v1;
    gr_vertex v2;
    gr_rotate_vertex(&v0, va);
    gr_rotate_vertex(&v1, vb);
    gr_rotate_vertex(&v2, vc);
    gr_project_vertex(&v0);
    gr_project_vertex(&v1);
    gr_project_vertex(&v2);
    gr_vertex *verts[3] = { &v0, &v1, &v2 };
    for (int i = 0; i < 3; i++) {
        gr_vertex *vt = verts[i];
        vt->_unk1a = 0xc;
        if (i == 2) {
            vt->r = 0;
            vt->g = 0;
            vt->b = 0;
        } else {
            vt->r = rgb[0];
            vt->g = rgb[1];
            vt->b = rgb[2];
        }
        vt->a = a;
    }
    gr_poly(3, verts, vfx_mode(mode), 0, 0);
}
// render_mesh
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void vfx_cb_lights_collect_enabled() { lights_collect_enabled(); }
int vfx_cb_lights_select_nearest(int a, const vector3 *pos, float radius) { return lights_select_nearest(a, pos, radius); }
void vfx_cb_lights_transform_selection() { lights_transform_selection(); }
void vfx_cb_lights_pop_selection() { lights_pop_selection(); }
void vfx_cb_lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *n, bool dynamic,
                                  bool dynamic_only, int colour)
{ lights_shade_vertices(r, g, b, pos, n, dynamic, dynamic_only, colour); }
void vfx_cb_gr_rotate_vertices(gr_vertex *out, const vector3 *in, int n) { gr_rotate_vertices(out, in, n); }
void vfx_cb_vector3_perp(vector3 *out, const vector3 *p0, const vector3 *p1, const vector3 *p2) { vector3_perp(out, p0, p1, p2); }
bool vfx_cb_gr_check_normal_facing(const vector3 *n, const vector3 *p) { return gr_check_normal_facing(n, p); }
void vfx_cb_sort_by_float_key(gr_sort_entry *e, int n) { sort_by_float_key(e, n); }
void vfx_cb_gr_poly_begin(bool buffered, float z, int a2, bool fixed_depth, float depth) { gr_poly_begin(buffered, z, a2, fixed_depth, depth); }
void vfx_cb_gr_poly_vertex(gr_vertex *v) { gr_poly_vertex(v); }
void vfx_cb_gr_env_map_uv(float *u, float *v, const vector3 *pos, const vector3 *n) { gr_env_map_uv(u, v, pos, n); }
void vfx_cb_gr_poly_set_texture(unsigned mode, int bm, ubyte r, ubyte g, ubyte b, ubyte a, int stage)
{ gr_poly_set_texture(vfx_mode(mode), bm, r, g, b, a, stage); }
void vfx_cb_gr_poly_uv(float u, float v) { gr_poly_uv(u, v); }
void vfx_cb_gr_poly_rgb(ubyte r, ubyte g, ubyte b) { gr_poly_rgb(r, g, b); }
void vfx_cb_gr_poly_alpha(ubyte a) { gr_poly_alpha(a); }
#endif
int vfx_cb_gr_get_fog_value(int a, float z) { return gr_get_fog_value(a, z); }
#ifndef RUST_VFX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool vfx_cb_bm_has_alpha(int bm) { return bm_has_alpha(bm); }
bool vfx_cb_gr_poly_end() { return gr_poly_end(); }
#endif
// the console (cmd_dump_mesh_frames)
int vfx_cb_dump_mesh_frames_command(int which)
{
    switch (which) {
    case 0: return calling_a_command_function;
    case 1: process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); return (int)arg_type;
    case 2: return doing_help_for_comand;
    case 3:
        sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n",
                "dump_mesh_frames", "Dump_mesh_frames");
        print_to_console(string_buffer, 0);
        return 0;
    case 4: return checking_status_for_command;
    default:
        sprintf(string_buffer, "%s is %s\n", "dump_mesh_frames", Dump_mesh_frames ? "TRUE" : "FALSE");
        print_to_console(string_buffer, 0);
        return 0;
    }
}
}

// ---- The function table (the order of rs_vfx_counters) ---------------------------------------------------------------

enum {
    F_BASE_CLEAR, F_RELEASE_NODES, F_INIT_NODES, F_RELOCATE_NODE, F_LOAD_BITMAPS, F_INIT_VIS_FLAGS, F_PROCESS, F_STOP,
    F_IS_STOPPED, F_SET_STOPPED, F_DECODE_TAG, F_GET_NODE_NAME, F_GET_TAG_NAME, F_BIND_NODE, F_NODE_CAN_BIND,
    F_RESET_FLAGS, F_GET_NODE_TRANSFORM, F_GET_NODE_WORLD_TRANSFORM, F_FIND_TAG, F_GET_TAG_TRANSFORM, F_RENDER_NODE,
    F_GET_NUM_TAGS, F_PAGE_IN, F_GET_CAMERA, F_SETUP_RENDER_STATE, F_RENDER_STATE_RESET, F_GET_TIME_LEFT, F_EM_SPAWN,
    F_EM_INIT_PARTICLE, F_EM_APPLY_FORCES, F_EM_MOVE_PARTICLES, F_EMD_RELOCATE, F_EM_INIT, F_EM_GET_TRANSFORM,
    F_EM_UPDATE, F_EM_RENDER, F_CMD_DUMP_MESH_FRAMES, F_M_INIT, F_M_STUB_RET10, F_M_RENDER, F_M_RENDER_BILLBOARDS,
    F_M_UPDATE_FRAME, F_ND_RELOCATE, F_ND_LOAD_BITMAP, F_M_RENDER_MESH, F_COUNT
};
static_assert(F_COUNT == RS_VFX_F_COUNT, "rust_vfx: the function table");
static const char *const fn_names[F_COUNT] = {
    "vfx_base_clear", "release_nodes", "init_nodes", "relocate_node", "load_bitmaps", "init_vis_flags", "process", "stop",
    "is_stopped", "set_stopped", "decode_tag", "get_node_name", "get_tag_name", "bind_node", "node_can_bind",
    "reset_flags", "get_node_transform", "get_node_world_transform", "find_tag", "get_tag_transform", "render_node",
    "get_num_tags", "page_in_particle_bitmaps", "vfx_get_camera", "setup_render_state", "render_state_reset",
    "get_time_left", "emitter_spawn", "emitter_init_particle", "emitter_apply_forces", "emitter_move_particles",
    "emitter_desc_relocate", "emitter_init", "emitter_get_transform", "emitter_update", "emitter_render",
    "cmd_dump_mesh_frames", "mesh_init", "mesh_stub_ret10", "mesh_render", "mesh_render_billboards", "mesh_update_frame",
    "mesh_desc_relocate", "mesh_desc_load_bitmap", "mesh_render_mesh"
};
static const unsigned char fn_checked[F_COUNT] = {
    1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
    0, 1, 1, 0, 0, 1, 0, 0, 0
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "vfx", F_COUNT, fn_names, rs_vfx_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };

#ifdef RUST_VFX_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit()
{
    char extra[96];
    snprintf(extra, sizeof extra, "; long tag names %llu; particle NaNs that differ only as NaNs %llu",
             rs_vfx_counters[RS_VFX_F_COUNT], nan_sign_diffs);
    rg_report(&M, &fmt, check, "at exit", extra);
}
void rust_vfx_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust vfx: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2) {
        char extra[96];
        snprintf(extra, sizeof extra, "; long tag names %llu; particle NaNs that differ only as NaNs %llu",
             rs_vfx_counters[RS_VFX_F_COUNT], nan_sign_diffs);
        rg_report(&M, &fmt, check, "5 s", extra);
    }
}
void rust_vfx_level_loaded() {}
// For tools/rust-vfx-difftest.mjs.
void rust_vfx_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                              unsigned long long *diffs)
{
    *rust = rs_vfx_counters[f];
    *cpp = cpp_calls[f];
    *checks = fn_checks[f];
    *diffs = fn_diffs[f];
}
const char *rust_vfx_function_name(int f) { return f >= 0 && f < F_COUNT ? fn_names[f] : "?"; }
unsigned long long rust_vfx_nan_sign_diffs() { return nan_sign_diffs; }

// ---- The public names ---------------------------------------------------------------------------------------------------

#ifndef RUST_VFX_CHECK

void vfx_base::clear() { rs_vfx_base_clear(this); }
void vfx_instance::release_nodes() { rs_vfx_release_nodes(this); }
int vfx_instance::init_nodes(vfx_base *base, bool no_light, bool level) { return rs_vfx_init_nodes(this, base, no_light, level); }
void vfx_base::relocate_node(char *header_base, char *base) { rs_vfx_relocate_node(this, header_base, base); }
void vfx_base::load_bitmaps(int flag) { rs_vfx_load_bitmaps(this, flag); }
void vfx_base::init_vis_flags() { rs_vfx_init_vis_flags(this); }
bool vfx_instance::process(float frametime, const vector3 *pos, const matrix *orient) { return rs_vfx_process(this, frametime, pos, orient); }
void vfx_instance::stop() { rs_vfx_stop(this); }
bool vfx_instance::is_stopped() { return rs_vfx_is_stopped(this); }
void vfx_instance::set_stopped(bool stopped) { rs_vfx_set_stopped(this, stopped); }
void vfx_base::decode_tag(int index, int *kind, int *list, int *sub) { rs_vfx_decode_tag(this, index, kind, list, sub); }
const char *vfx_instance::get_node_name(int node) { return rs_vfx_get_node_name(this, node); }
const char *vfx_instance::get_tag_name(int tag) { return rs_vfx_get_tag_name(this, tag); }
void vfx_instance::bind_node(int node, character_instance *ci, int tag) { rs_vfx_bind_node(this, node, ci, tag); }
bool vfx_instance::node_can_bind(int node) { return rs_vfx_node_can_bind(this, node); }
void vfx_instance::reset_flags(bool a, bool b) { rs_vfx_reset_flags(this, a, b); }
void vfx_instance::get_node_transform(vector3 *pos, matrix *orient, int node) { rs_vfx_get_node_transform(this, pos, orient, node); }
void vfx_instance::get_node_world_transform(int node, vector3 pos, matrix orient, int a, int b, bool c)
{ rs_vfx_get_node_world_transform(this, node, &pos, &orient, a, b, c); }
int vfx_instance::find_tag(const char *name) { return rs_vfx_find_tag(this, name); }
void vfx_instance::get_tag_transform(int tag, bool a, bool b) { rs_vfx_get_tag_transform(this, tag, a, b); }
void vfx_instance::render_node(vfx_node_ref *ref, const vector3 *pos, const matrix *orient) { rs_vfx_render_node(this, ref, pos, orient); }
int vfx_base::get_num_tags() { return rs_vfx_get_num_tags(this); }
void vfx_base::page_in_particle_bitmaps() { rs_vfx_page_in_particle_bitmaps(this); }
void vfx_get_camera(vector3 *pos, quaternion *rot) { rs_vfx_get_camera(pos, rot); }
void vfx_instance__setup_render_state(ubyte *out, vfx_instance *vi) { rs_vfx_setup_render_state(out, vi); }
void vfx_render_state_reset() { rs_vfx_render_state_reset(); }
float vfx_instance::get_time_left() { return rs_vfx_get_time_left(this); }
void fx_recb0::spawn(vfx_emitter_desc *desc, float t, float dt, const vector3 &vel) { rs_vfx_em_spawn(this, desc, t, dt, &vel); }
void fx_recb0::init_particle(vfx_emitter_desc *desc, fx_rec28 *p, float frac, float age, const vector3 &vel)
{ rs_vfx_em_init_particle(this, desc, p, frac, age, &vel); }
void fx_recb0::apply_forces(vfx_emitter_desc *desc, fx_rec28 *p, vfx_force_params *forces, int count, float dt)
{ rs_vfx_em_apply_forces(this, desc, p, forces, count, dt); }
void fx_recb0::move_particles(vfx_emitter_desc *desc, float t, float dt) { rs_vfx_em_move_particles(this, desc, t, dt); }
void vfx_emitter_desc::relocate(char *header_base, char *base) { rs_vfx_emd_relocate(this, header_base, base); }
void fx_recb0::init(vfx_emitter_desc *desc) { rs_vfx_em_init(this, desc); }
void fx_recb0::get_transform(vfx_emitter_desc *desc, float t, bool wrapped) { rs_vfx_em_get_transform(this, desc, t, wrapped); }
void fx_recb0::update(vfx_emitter_desc *desc, float t, const vector3 *pos, const matrix *orient, bool wrapped)
{ rs_vfx_em_update(this, desc, t, pos, orient, wrapped); }
void fx_recb0::render(vfx_emitter_desc *desc, float t) { rs_vfx_em_render(this, desc, t); }
void cmd_dump_mesh_frames() { rs_vfx_cmd_dump_mesh_frames(); }
void fx_rec98::init(vfx_node_desc *desc) { rs_vfx_m_init(this, desc); }
void fx_rec98::stub_ret10(int a, int b, int c, int d) { rs_vfx_m_stub_ret10(this, a, b, c, d); }
void fx_rec98::render(vfx_node_desc *desc, float t, const vector3 *pos, const matrix *orient) { rs_vfx_m_render(this, desc, t, pos, orient); }
void fx_rec98::render_billboards(vfx_node_desc *desc, float t) { rs_vfx_m_render_billboards(this, desc, t); }
void fx_rec98::render_mesh(vfx_node_desc *desc, float t) { rs_vfx_m_render_mesh(this, desc, t); }
void fx_rec98::update_frame(vfx_node_desc *desc, float t) { rs_vfx_m_update_frame(this, desc, t); }
void vfx_node_desc::relocate(char *header_base, char *base) { rs_vfx_nd_relocate(this, header_base, base); }
void vfx_node_desc::load_bitmap(int flags) { rs_vfx_nd_load_bitmap(this, flags); }

#else // RUST_VFX_CHECK

static rg_snapshot snap;

// perlin_noise3 (the turbulence of apply_forces) initialises its tables on its first call, drawing 1,791 random numbers
// (vsdk/unnamed_perlin_0x546d00.cpp, perlin_init). Run twice, the first side would initialise them and the second not:
// the game's rand stream would then differ from the plain build's. A call that may reach perlin_noise3 while its tables
// are not yet made runs the C++ alone (counted as a C++ call).
extern int perlin_needs_init;
#define PERLIN_FIRST(F, expr) do { if (perlin_needs_init) { M.cpp[F]++; return expr; } } while (0)

// A ring of records (PTR32 next at next_off), added as runs of adjacent records.
static void snap_ring(const char *name, void *head, size_t size, size_t next_off)
{
    char *h = (char *)head;
    if (!h)
        return;
    char *run = h, *prev = h;
    size_t n = size;
    for (int guard = 0; guard < 100000; guard++) {
        char *nx = (char *)(uintptr_t) * (unsigned *)(prev + next_off);
        if (!nx || nx == h)
            break;
        if (nx == prev + size) {
            n += size;
        } else {
            rg_snap_add(&snap, name, run, n);
            run = nx;
            n = size;
        }
        prev = nx;
    }
    rg_snap_add(&snap, name, run, n);
}
static void snap_instance(vfx_instance *vi)
{
    rg_snap_add(&snap, "instance", vi, sizeof *vi);
    snap_ring("meshes", vi->nodes, sizeof(fx_rec98), offsetof(fx_rec98, next));
    snap_ring("lights", vi->lights, sizeof(vfx_light_desc), offsetof(vfx_light_desc, next));
    snap_ring("emitters", vi->emitters, sizeof(fx_recb0), offsetof(fx_recb0, next));
    snap_ring("vif records", vi->insts21c, sizeof(vfx_inst21c), offsetof(vfx_inst21c, next));
    snap_ring("dummies", vi->rec2c_list, sizeof(fx_rec2c), offsetof(fx_rec2c, next));
}
static void snap_emitter(fx_recb0 *e, vfx_emitter_desc *d)
{
    rg_snap_add(&snap, "emitter", e, sizeof *e);
    rg_snap_add(&snap, "emitter desc", d, sizeof *d);
    snap_ring("particles", e->particles, sizeof(fx_rec28), offsetof(fx_rec28, next));
    for (int i = 0; i < 3; i++) {
        rg_snap_add(&snap, "force state", e->links[i], sizeof(fx_rec4c));
        rg_snap_add(&snap, "force desc", d->links[i], sizeof(vfx_force_desc));
    }
    rg_snap_rand(&snap);
}
static void snap_mesh_frame(fx_rec98 *m, vfx_node_desc *d)
{
    rg_snap_add(&snap, "mesh", m, sizeof *m);
    int nv = d->num_verts < 1820 ? d->num_verts : 1820;
    int nf = d->num_faces < 2200 ? d->num_faces : 2200;
    rg_snap_add(&snap, "vfx_mesh_verts", vfx_mesh_verts, nv * sizeof(vector3));
    rg_snap_add(&snap, "vfx_mesh_face_uvs", vfx_mesh_face_uvs, nf * sizeof(vfx_face_uv));
    if (d->anim)
        rg_snap_add(&snap, "mesh anim", d->anim, sizeof(vfx_mesh_anim));
    if (d->morph && d->morph->channels)
        rg_snap_add(&snap, "morph channels", d->morph->channels, d->num_verts * sizeof(vfx_vec_channel));
    if (d->uv_anims)
        rg_snap_add(&snap, "uv anims", d->uv_anims, d->num_faces * sizeof(vfx_face_uv_anim));
    if (d->xform)
        rg_snap_add(&snap, "xform", d->xform, sizeof(vfx_mesh_xform));
}

#define CHECK_BEGIN(F)                                                                                                \
    rg_check k;                                                                                                       \
    rg_begin(&k, &M, F);                                                                                              \
    rg_snap_clear(&snap)
#define CHECK_RUST() rg_snap_save(&snap)
#define CHECK_CPP(F)                                                                                                  \
    rg_snap_mid(&snap);                                                                                               \
    M.cpp[F]++
// A particle's velocity and position words where both sides hold a NaN, but different ones (the sign or payload: which
// operand's NaN an SSE add keeps depends on the operand order the compilers chose, which neither language fixes):
// counted, and the Rust side's copy made the C++'s, so the comparison does not report them. A NaN is a NaN for every
// later use in the units (comparisons false, conversions INT_MIN): Inferred from the code.
static void nan_equalize()
{
    for (int i = 0; i < snap.nr; i++) {
        const rg_snapshot::range &g = snap.r[i];
        if (strcmp(g.name, "particles") != 0 && strcmp(g.name, "particle") != 0)
            continue;
        for (size_t o = 0; o + sizeof(fx_rec28) <= g.n; o += sizeof(fx_rec28))
            for (size_t w = offsetof(fx_rec28, vel); w < offsetof(fx_rec28, next); w += 4) {
                unsigned a, b;
                memcpy(&a, snap.first + g.off + o + w, 4);
                memcpy(&b, (const unsigned char *)g.p + o + w, 4);
                if (a != b && rg_is_nan_bits(a) && rg_is_nan_bits(b)) {
                    memcpy(snap.first + g.off + o + w, &b, 4);
                    nan_sign_diffs++;
                }
            }
    }
}
#define CHECK_END()                                                                                                   \
    nan_equalize();                                                                                                   \
    rg_snap_compare(&snap, &k, true);                                                                                 \
    if (rg_end(&k))                                                                                                   \
        rg_log_diff(&k, "compared calls):%s", k.why)

#define REF_BASE RG_CPP_REF(vfx_base_vfx_cpp, this)
#define REF_INST RG_CPP_REF(vfx_instance_vfx_cpp, this)
#define REF_EM RG_CPP_REF(fx_recb0_vfx_cpp, this)
#define REF_MESH RG_CPP_REF(fx_rec98_vfx_cpp, this)

void vfx_base::clear()
{
    RG_NESTED(&M, F_BASE_CLEAR, REF_BASE->cpp_clear());
    CHECK_BEGIN(F_BASE_CLEAR);
    rg_snap_add(&snap, "base", this, sizeof *this);
    CHECK_RUST();
    rs_vfx_base_clear(this);
    CHECK_CPP(F_BASE_CLEAR);
    REF_BASE->cpp_clear();
    CHECK_END();
}
void vfx_instance::release_nodes() { RG_TRACE_ONLY(&M, F_RELEASE_NODES, REF_INST->cpp_release_nodes()); }
int vfx_instance::init_nodes(vfx_base *base, bool no_light, bool level)
{ RG_TRACE_ONLY(&M, F_INIT_NODES, REF_INST->cpp_init_nodes(base, no_light, level)); }
void vfx_base::relocate_node(char *header_base, char *base) { RG_TRACE_ONLY(&M, F_RELOCATE_NODE, REF_BASE->cpp_relocate_node(header_base, base)); }
void vfx_base::load_bitmaps(int flag) { RG_TRACE_ONLY(&M, F_LOAD_BITMAPS, REF_BASE->load_bitmaps(flag)); }
void vfx_base::init_vis_flags() { RG_TRACE_ONLY(&M, F_INIT_VIS_FLAGS, REF_BASE->cpp_init_vis_flags()); }
bool vfx_instance::process(float frametime, const vector3 *pos, const matrix *orient)
{ RG_TRACE_ONLY(&M, F_PROCESS, REF_INST->cpp_process(frametime, pos, orient)); }
void vfx_instance::stop()
{
    RG_NESTED(&M, F_STOP, REF_INST->cpp_stop());
    CHECK_BEGIN(F_STOP);
    snap_instance(this);
    CHECK_RUST();
    rs_vfx_stop(this);
    CHECK_CPP(F_STOP);
    REF_INST->cpp_stop();
    CHECK_END();
}
bool vfx_instance::is_stopped()
{
    RG_NESTED(&M, F_IS_STOPPED, REF_INST->cpp_is_stopped());
    CHECK_BEGIN(F_IS_STOPPED);
    CHECK_RUST();
    bool r = rs_vfx_is_stopped(this);
    CHECK_CPP(F_IS_STOPPED);
    bool v = REF_INST->cpp_is_stopped();
    rg_ck_i(&k, "result", r, v);
    CHECK_END();
    return v;
}
void vfx_instance::set_stopped(bool stopped)
{
    RG_NESTED(&M, F_SET_STOPPED, REF_INST->cpp_set_stopped(stopped));
    CHECK_BEGIN(F_SET_STOPPED);
    rg_snap_add(&snap, "instance", this, sizeof *this);
    CHECK_RUST();
    rs_vfx_set_stopped(this, stopped);
    CHECK_CPP(F_SET_STOPPED);
    REF_INST->cpp_set_stopped(stopped);
    CHECK_END();
}
void vfx_base::decode_tag(int index, int *kind, int *list, int *sub)
{
    RG_NESTED(&M, F_DECODE_TAG, REF_BASE->cpp_decode_tag(index, kind, list, sub));
    CHECK_BEGIN(F_DECODE_TAG);
    rg_snap_add(&snap, "kind", kind, sizeof *kind);
    rg_snap_add(&snap, "list", list, sizeof *list);
    rg_snap_add(&snap, "sub", sub, sizeof *sub);
    CHECK_RUST();
    rs_vfx_decode_tag(this, index, kind, list, sub);
    CHECK_CPP(F_DECODE_TAG);
    REF_BASE->cpp_decode_tag(index, kind, list, sub);
    CHECK_END();
}
const char *vfx_instance::get_node_name(int node)
{
    RG_NESTED(&M, F_GET_NODE_NAME, REF_INST->cpp_get_node_name(node));
    CHECK_BEGIN(F_GET_NODE_NAME);
    CHECK_RUST();
    const char *r = rs_vfx_get_node_name(this, node);
    CHECK_CPP(F_GET_NODE_NAME);
    const char *v = REF_INST->cpp_get_node_name(node);
    rg_ck_p(&k, "result", r, v);
    CHECK_END();
    return v;
}
const char *vfx_instance::get_tag_name(int tag)
{
    RG_NESTED(&M, F_GET_TAG_NAME, REF_INST->cpp_get_tag_name(tag));
    CHECK_BEGIN(F_GET_TAG_NAME);
    CHECK_RUST();
    const char *r = rs_vfx_get_tag_name(this, tag);
    CHECK_CPP(F_GET_TAG_NAME);
    const char *v = REF_INST->cpp_get_tag_name(tag);
    rg_ck_p(&k, "result", r, v);
    CHECK_END();
    return v;
}
void vfx_instance::bind_node(int node, character_instance *ci, int tag)
{
    RG_NESTED(&M, F_BIND_NODE, REF_INST->cpp_bind_node(node, ci, tag));
    CHECK_BEGIN(F_BIND_NODE);
    snap_instance(this);
    CHECK_RUST();
    rs_vfx_bind_node(this, node, ci, tag);
    CHECK_CPP(F_BIND_NODE);
    REF_INST->cpp_bind_node(node, ci, tag);
    CHECK_END();
}
bool vfx_instance::node_can_bind(int node)
{
    RG_NESTED(&M, F_NODE_CAN_BIND, REF_INST->cpp_node_can_bind(node));
    CHECK_BEGIN(F_NODE_CAN_BIND);
    CHECK_RUST();
    bool r = rs_vfx_node_can_bind(this, node);
    CHECK_CPP(F_NODE_CAN_BIND);
    bool v = REF_INST->cpp_node_can_bind(node);
    rg_ck_i(&k, "result", r, v);
    CHECK_END();
    return v;
}
void vfx_instance::reset_flags(bool a, bool b)
{
    RG_NESTED(&M, F_RESET_FLAGS, REF_INST->cpp_reset_flags(a, b));
    CHECK_BEGIN(F_RESET_FLAGS);
    rg_snap_add(&snap, "instance", this, sizeof *this);
    CHECK_RUST();
    rs_vfx_reset_flags(this, a, b);
    CHECK_CPP(F_RESET_FLAGS);
    REF_INST->cpp_reset_flags(a, b);
    CHECK_END();
}
void vfx_instance::get_node_transform(vector3 *pos, matrix *orient, int node)
{
    RG_NESTED(&M, F_GET_NODE_TRANSFORM, REF_INST->cpp_get_node_transform(pos, orient, node));
    CHECK_BEGIN(F_GET_NODE_TRANSFORM);
    rg_snap_add(&snap, "pos", pos, sizeof *pos);
    rg_snap_add(&snap, "orient", orient, sizeof *orient);
    CHECK_RUST();
    rs_vfx_get_node_transform(this, pos, orient, node);
    CHECK_CPP(F_GET_NODE_TRANSFORM);
    REF_INST->cpp_get_node_transform(pos, orient, node);
    CHECK_END();
}
void vfx_instance::get_node_world_transform(int node, vector3 pos, matrix orient, int a, int b, bool c)
{
    RG_NESTED(&M, F_GET_NODE_WORLD_TRANSFORM, REF_INST->cpp_get_node_world_transform(node, pos, orient, a, b, c));
    CHECK_BEGIN(F_GET_NODE_WORLD_TRANSFORM);
    snap_instance(this);
    CHECK_RUST();
    rs_vfx_get_node_world_transform(this, node, &pos, &orient, a, b, c);
    CHECK_CPP(F_GET_NODE_WORLD_TRANSFORM);
    REF_INST->cpp_get_node_world_transform(node, pos, orient, a, b, c);
    CHECK_END();
}
int vfx_instance::find_tag(const char *name)
{
    RG_NESTED(&M, F_FIND_TAG, REF_INST->cpp_find_tag(name));
    CHECK_BEGIN(F_FIND_TAG);
    CHECK_RUST();
    vfx_quiet = true;
    int r = rs_vfx_find_tag(this, name);
    vfx_quiet = false;
    CHECK_CPP(F_FIND_TAG);
    int v = REF_INST->cpp_find_tag(name);
    rg_ck_i(&k, "result", r, v);
    CHECK_END();
    return v;
}
void vfx_instance::get_tag_transform(int tag, bool a, bool b)
{
    RG_NESTED(&M, F_GET_TAG_TRANSFORM, REF_INST->cpp_get_tag_transform(tag, a, b));
    CHECK_BEGIN(F_GET_TAG_TRANSFORM);
    snap_instance(this);
    rg_snap_add(&snap, "attached_light_slots", attached_light_slots, sizeof attached_light_slots);
    CHECK_RUST();
    rs_vfx_get_tag_transform(this, tag, a, b);
    CHECK_CPP(F_GET_TAG_TRANSFORM);
    REF_INST->cpp_get_tag_transform(tag, a, b);
    CHECK_END();
}
void vfx_instance::render_node(vfx_node_ref *ref, const vector3 *pos, const matrix *orient)
{ RG_TRACE_ONLY(&M, F_RENDER_NODE, REF_INST->cpp_render_node(ref, pos, orient)); }
int vfx_base::get_num_tags()
{
    RG_NESTED(&M, F_GET_NUM_TAGS, REF_BASE->cpp_get_num_tags());
    CHECK_BEGIN(F_GET_NUM_TAGS);
    CHECK_RUST();
    int r = rs_vfx_get_num_tags(this);
    CHECK_CPP(F_GET_NUM_TAGS);
    int v = REF_BASE->cpp_get_num_tags();
    rg_ck_i(&k, "result", r, v);
    CHECK_END();
    return v;
}
void vfx_base::page_in_particle_bitmaps() { RG_TRACE_ONLY(&M, F_PAGE_IN, REF_BASE->cpp_page_in_particle_bitmaps()); }
void vfx_get_camera(vector3 *pos, quaternion *rot)
{
    RG_NESTED(&M, F_GET_CAMERA, cpp_vfx_get_camera(pos, rot));
    CHECK_BEGIN(F_GET_CAMERA);
    rg_snap_add(&snap, "pos", pos, sizeof *pos);
    rg_snap_add(&snap, "rot", rot, sizeof *rot);
    CHECK_RUST();
    rs_vfx_get_camera(pos, rot);
    CHECK_CPP(F_GET_CAMERA);
    cpp_vfx_get_camera(pos, rot);
    CHECK_END();
}
static void snap_render_state()
{
    RG_SNAP_VAR(&snap, vfx_render_alpha);
    RG_SNAP_VAR(&snap, vfx_render_value_b);
    RG_SNAP_VAR(&snap, vfx_render_bitmap);
    RG_SNAP_VAR(&snap, vfx_render_blend);
    RG_SNAP_VAR(&snap, vfx_render_flag);
}
void vfx_instance__setup_render_state(ubyte *out, vfx_instance *vi)
{
    RG_NESTED(&M, F_SETUP_RENDER_STATE, cpp_vfx_instance__setup_render_state(out, vi));
    CHECK_BEGIN(F_SETUP_RENDER_STATE);
    snap_render_state();
    rg_snap_add(&snap, "out", out, 1);
    CHECK_RUST();
    rs_vfx_setup_render_state(out, vi);
    CHECK_CPP(F_SETUP_RENDER_STATE);
    cpp_vfx_instance__setup_render_state(out, vi);
    CHECK_END();
}
void vfx_render_state_reset()
{
    RG_NESTED(&M, F_RENDER_STATE_RESET, cpp_vfx_render_state_reset());
    CHECK_BEGIN(F_RENDER_STATE_RESET);
    snap_render_state();
    CHECK_RUST();
    rs_vfx_render_state_reset();
    CHECK_CPP(F_RENDER_STATE_RESET);
    cpp_vfx_render_state_reset();
    CHECK_END();
}
float vfx_instance::get_time_left()
{
    RG_NESTED(&M, F_GET_TIME_LEFT, REF_INST->cpp_get_time_left());
    CHECK_BEGIN(F_GET_TIME_LEFT);
    CHECK_RUST();
    float r = rs_vfx_get_time_left(this);
    CHECK_CPP(F_GET_TIME_LEFT);
    float v = REF_INST->cpp_get_time_left();
    rg_ck_f(&k, "result", r, v);
    CHECK_END();
    return v;
}

// The emitter: every compared function saves the emitter, its descriptor, particles, force states and their
// descriptors (the channel caches), and the rand state.
void fx_recb0::spawn(vfx_emitter_desc *desc, float t, float dt, const vector3 &vel)
{
    RG_NESTED(&M, F_EM_SPAWN, REF_EM->cpp_spawn(desc, t, dt, vel));
    CHECK_BEGIN(F_EM_SPAWN);
    snap_emitter(this, desc);
    CHECK_RUST();
    rs_vfx_em_spawn(this, desc, t, dt, &vel);
    CHECK_CPP(F_EM_SPAWN);
    REF_EM->cpp_spawn(desc, t, dt, vel);
    CHECK_END();
}
void fx_recb0::init_particle(vfx_emitter_desc *desc, fx_rec28 *p, float frac, float age, const vector3 &vel)
{
    RG_NESTED(&M, F_EM_INIT_PARTICLE, REF_EM->cpp_init_particle(desc, p, frac, age, vel));
    CHECK_BEGIN(F_EM_INIT_PARTICLE);
    snap_emitter(this, desc);
    rg_snap_add(&snap, "particle", p, sizeof *p);
    CHECK_RUST();
    rs_vfx_em_init_particle(this, desc, p, frac, age, &vel);
    CHECK_CPP(F_EM_INIT_PARTICLE);
    REF_EM->cpp_init_particle(desc, p, frac, age, vel);
    CHECK_END();
}
void fx_recb0::apply_forces(vfx_emitter_desc *desc, fx_rec28 *p, vfx_force_params *forces, int count, float dt)
{
    RG_NESTED(&M, F_EM_APPLY_FORCES, REF_EM->cpp_apply_forces(desc, p, forces, count, dt));
    PERLIN_FIRST(F_EM_APPLY_FORCES, REF_EM->cpp_apply_forces(desc, p, forces, count, dt));
    CHECK_BEGIN(F_EM_APPLY_FORCES);
    rg_snap_add(&snap, "particle", p, sizeof *p);
    CHECK_RUST();
    rs_vfx_em_apply_forces(this, desc, p, forces, count, dt);
    CHECK_CPP(F_EM_APPLY_FORCES);
    REF_EM->cpp_apply_forces(desc, p, forces, count, dt);
    CHECK_END();
}
void fx_recb0::move_particles(vfx_emitter_desc *desc, float t, float dt)
{
    RG_NESTED(&M, F_EM_MOVE_PARTICLES, REF_EM->cpp_move_particles(desc, t, dt));
    PERLIN_FIRST(F_EM_MOVE_PARTICLES, REF_EM->cpp_move_particles(desc, t, dt));
    CHECK_BEGIN(F_EM_MOVE_PARTICLES);
    snap_emitter(this, desc);
    CHECK_RUST();
    rs_vfx_em_move_particles(this, desc, t, dt);
    CHECK_CPP(F_EM_MOVE_PARTICLES);
    REF_EM->cpp_move_particles(desc, t, dt);
    CHECK_END();
}
void vfx_emitter_desc::relocate(char *header_base, char *base)
{
    RG_NESTED(&M, F_EMD_RELOCATE, RG_CPP_REF(vfx_emitter_desc_vfx_cpp, this)->relocate(header_base, base));
    CHECK_BEGIN(F_EMD_RELOCATE);
    rg_snap_add(&snap, "emitter desc", this, sizeof *this);
    CHECK_RUST();
    rs_vfx_emd_relocate(this, header_base, base);
    CHECK_CPP(F_EMD_RELOCATE);
    RG_CPP_REF(vfx_emitter_desc_vfx_cpp, this)->relocate(header_base, base);
    CHECK_END();
}
void fx_recb0::init(vfx_emitter_desc *desc)
{
    RG_NESTED(&M, F_EM_INIT, REF_EM->cpp_init(desc));
    CHECK_BEGIN(F_EM_INIT);
    snap_emitter(this, desc);
    CHECK_RUST();
    rs_vfx_em_init(this, desc);
    CHECK_CPP(F_EM_INIT);
    REF_EM->cpp_init(desc);
    CHECK_END();
}
void fx_recb0::get_transform(vfx_emitter_desc *desc, float t, bool wrapped)
{
    RG_NESTED(&M, F_EM_GET_TRANSFORM, REF_EM->cpp_get_transform(desc, t, wrapped));
    CHECK_BEGIN(F_EM_GET_TRANSFORM);
    snap_emitter(this, desc);
    CHECK_RUST();
    rs_vfx_em_get_transform(this, desc, t, wrapped);
    CHECK_CPP(F_EM_GET_TRANSFORM);
    REF_EM->cpp_get_transform(desc, t, wrapped);
    CHECK_END();
}
void fx_recb0::update(vfx_emitter_desc *desc, float t, const vector3 *pos, const matrix *orient, bool wrapped)
{
    RG_NESTED(&M, F_EM_UPDATE, REF_EM->update(desc, t, pos, orient, wrapped));
    PERLIN_FIRST(F_EM_UPDATE, REF_EM->update(desc, t, pos, orient, wrapped));
    CHECK_BEGIN(F_EM_UPDATE);
    snap_emitter(this, desc);
    CHECK_RUST();
    rs_vfx_em_update(this, desc, t, pos, orient, wrapped);
    CHECK_CPP(F_EM_UPDATE);
    REF_EM->update(desc, t, pos, orient, wrapped);
    CHECK_END();
}
void fx_recb0::render(vfx_emitter_desc *desc, float t) { RG_TRACE_ONLY(&M, F_EM_RENDER, REF_EM->cpp_render(desc, t)); }
void cmd_dump_mesh_frames() { RG_TRACE_ONLY(&M, F_CMD_DUMP_MESH_FRAMES, cpp_cmd_dump_mesh_frames()); }
void fx_rec98::init(vfx_node_desc *desc)
{
    RG_NESTED(&M, F_M_INIT, REF_MESH->cpp_init(desc));
    CHECK_BEGIN(F_M_INIT);
    rg_snap_add(&snap, "mesh", this, sizeof *this);
    CHECK_RUST();
    rs_vfx_m_init(this, desc);
    CHECK_CPP(F_M_INIT);
    REF_MESH->cpp_init(desc);
    CHECK_END();
}
void fx_rec98::stub_ret10(int a, int b, int c, int d)
{
    RG_NESTED(&M, F_M_STUB_RET10, REF_MESH->cpp_stub_ret10(a, b, c, d));
    CHECK_BEGIN(F_M_STUB_RET10);
    rg_snap_add(&snap, "mesh", this, sizeof *this);
    CHECK_RUST();
    rs_vfx_m_stub_ret10(this, a, b, c, d);
    CHECK_CPP(F_M_STUB_RET10);
    REF_MESH->cpp_stub_ret10(a, b, c, d);
    CHECK_END();
}
void fx_rec98::render(vfx_node_desc *desc, float t, const vector3 *pos, const matrix *orient)
{ RG_TRACE_ONLY(&M, F_M_RENDER, REF_MESH->cpp_render(desc, t, pos, orient)); }
void fx_rec98::render_billboards(vfx_node_desc *desc, float t) { RG_TRACE_ONLY(&M, F_M_RENDER_BILLBOARDS, REF_MESH->cpp_render_billboards(desc, t)); }
void fx_rec98::render_mesh(vfx_node_desc *desc, float t) { RG_TRACE_ONLY(&M, F_M_RENDER_MESH, REF_MESH->cpp_render_mesh(desc, t)); }
void fx_rec98::update_frame(vfx_node_desc *desc, float t)
{
    RG_NESTED(&M, F_M_UPDATE_FRAME, REF_MESH->cpp_update_frame(desc, t));
    CHECK_BEGIN(F_M_UPDATE_FRAME);
    snap_mesh_frame(this, desc);
    CHECK_RUST();
    rs_vfx_m_update_frame(this, desc, t);
    CHECK_CPP(F_M_UPDATE_FRAME);
    REF_MESH->cpp_update_frame(desc, t);
    CHECK_END();
}
void vfx_node_desc::relocate(char *header_base, char *base)
{ RG_TRACE_ONLY(&M, F_ND_RELOCATE, RG_CPP_REF(vfx_node_desc_vfx_cpp, this)->relocate(header_base, base)); }
void vfx_node_desc::load_bitmap(int flags) { RG_TRACE_ONLY(&M, F_ND_LOAD_BITMAP, RG_CPP_REF(vfx_node_desc_vfx_cpp, this)->cpp_load_bitmap(flags)); }

#endif // RUST_VFX_CHECK

#endif // RUST_VFX
