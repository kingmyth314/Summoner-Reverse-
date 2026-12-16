// engine/rust/ca_mesh_rust.h - the Rust port, round 5 (2026-12-15): the module ca_mesh (vsdk/unnamed_ca_mesh_0x50af80.cpp,
// the character mesh renderer). Not original code. Notes: src/rust/notes/ca_mesh.md.
//
// With RUST_CA_MESH the unit's twelve ported functions keep their C++ bodies as cpp_<name> (rename windows in the
// unit); modern/rust_ca_mesh.cpp defines the public names. The Rust (src/rust/pathfinding/src/ca_mesh.rs) reads the
// unit's records at the 64-bit offsets asserted below.
#ifndef ENGINE_RUST_CA_MESH_RUST_H
#define ENGINE_RUST_CA_MESH_RUST_H

#include <stddef.h>
#include "vsdk/ca/character_instance.h"
#include "vsdk/gr/gr.h"

// The functions and the event slots after them (ca_mesh.rs's F_* / E_* numbers).
enum {
    CA_MESH_F_LOAD_REFLECTION_MAP, CA_MESH_F_MORPH, CA_MESH_F_RAMP, CA_MESH_F_GLIDE, CA_MESH_F_D3D, CA_MESH_F_OPENGL,
    CA_MESH_F_SET_INSTANCE, CA_MESH_F_SET_MESH, CA_MESH_F_RENDER_MESH, CA_MESH_F_HAS_MESH, CA_MESH_F_SET_FLAGS,
    CA_MESH_F_STUB_RET, CA_MESH_F_COUNT,
    CA_MESH_E_SEAM_BEFORE = CA_MESH_F_COUNT, CA_MESH_E_VERTS_RANGE, CA_MESH_E_INDICES_RANGE, CA_MESH_E_MORPH_KEYS,
    CA_MESH_E_MORPH_VERTEX, CA_MESH_E_MORPH_ZERO_LENGTH, CA_MESH_C_COUNT
};

// The C++ bodies (the unit's windows).
void cpp_gr_load_reflection_map();
void cpp_ca_render_morph_vertices(vim_submesh *sm);
int cpp_ca_ramp_curve_eval(float t);
void cpp_gr_glide_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                        int has_instance, int a7, int a8);
void cpp_gr_d3d_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                      int has_instance, int a7, int a8);
void cpp_gr_opengl_render_character_mesh_gl(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                            int has_instance, int a7, int a8);
void cpp_ca_render_set_instance(ca_character *character, character_instance *instance);
void cpp_ca_render_set_mesh(void *mesh);
void cpp_ca_render_mesh(vector3 *pos, matrix *orient, gr_light_desc *light);
int cpp_ca_render_has_mesh();
void cpp_ca_render_set_flags(int flags);
void cpp_ca_render_stub_ret();

// The Rust.
extern "C" {
extern unsigned long long rs_ca_mesh_counters[CA_MESH_C_COUNT];
void rs_ca_mesh_load_reflection_map();
void rs_ca_mesh_morph_vertices(vim_submesh *sm);
int rs_ca_mesh_ramp_curve_eval(float t);
void rs_ca_mesh_glide_render(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                             int a7, int a8);
void rs_ca_mesh_d3d_render(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                           int a7, int a8);
void rs_ca_mesh_opengl_render(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                              int a7, int a8);
void rs_ca_mesh_set_instance(ca_character *character, character_instance *instance);
void rs_ca_mesh_set_mesh(void *mesh);
void rs_ca_mesh_render_mesh(vector3 *pos, matrix *orient, gr_light_desc *light);
int rs_ca_mesh_has_mesh();
void rs_ca_mesh_set_flags(int flags);
void rs_ca_mesh_stub_ret();
}

// The layouts ca_mesh.rs reads (64-bit build).
#ifdef _WIN64
static_assert(offsetof(character_instance, times) == 0x48, "ca_mesh.rs CI_TIMES");
static_assert(offsetof(character_instance, skin_matrices) == 0x60, "ca_mesh.rs CI_SKIN");
static_assert(offsetof(character_instance, action_anim) == 0x70, "ca_mesh.rs CI_ACTION_ANIM");
static_assert(offsetof(character_instance, state_anim) == 0x74, "ca_mesh.rs CI_STATE_ANIM");
static_assert(offsetof(ca_character, num_anims) == 0x48, "ca_mesh.rs CH_NUM_ANIMS");
static_assert(offsetof(ca_character, skeletons) == 0x58, "ca_mesh.rs CH_SKELETONS");
static_assert(offsetof(gr_light_desc, _unk08) == 0x08, "ca_mesh.rs LD_UNK08");
static_assert(offsetof(gr_light_desc, appearance) == 0x10, "ca_mesh.rs LD_APPEARANCE");
static_assert(offsetof(gr_light_desc, tint) == 0x1c, "ca_mesh.rs LD_TINT");
static_assert(offsetof(gr_light_desc, model_prefix) == 0x20, "ca_mesh.rs LD_MODEL_PREFIX");
static_assert(offsetof(gr__Screen, mode) == 0x0c, "ca_mesh.rs SC_MODE");
static_assert(offsetof(gr__Screen, offset_x) == 0x2c && offsetof(gr__Screen, offset_y) == 0x30, "ca_mesh.rs SC_OFFSET");
static_assert(offsetof(gr__Screen, fog_enabled) == 0x60, "ca_mesh.rs SC_FOG_ENABLED");
static_assert(offsetof(gr__Screen, fog_z_near) == 0x70 && offsetof(gr__Screen, fog_z_far) == 0x74
              && offsetof(gr__Screen, fog_z_inv_range) == 0x78, "ca_mesh.rs SC_FOG_Z");
static_assert(offsetof(gr__Screen, fog_alpha_near) == 0x7c && offsetof(gr__Screen, fog_alpha_far) == 0x80
              && offsetof(gr__Screen, fog_alpha_inv_range) == 0x84, "ca_mesh.rs SC_FOG_A");
static_assert(offsetof(gr__Screen, tint_enabled) == 0x90 && offsetof(gr__Screen, tint_r) == 0x94
              && offsetof(gr__Screen, tint_g) == 0x98 && offsetof(gr__Screen, tint_b) == 0x9c, "ca_mesh.rs SC_TINT");
#endif
static_assert(offsetof(skeleton, start) == 0x60 && offsetof(skeleton, end) == 0x64, "ca_mesh.rs SK_START / SK_END");
static_assert(offsetof(skeleton, num_morph_frames) == 0x90 && offsetof(skeleton, num_morphs) == 0x94
              && offsetof(skeleton, morph_ids) == 0x98 && offsetof(skeleton, morphs) == 0x9c, "ca_mesh.rs SK_MORPH*");
static_assert(sizeof(skeleton_morph) == 0xc && offsetof(skeleton_morph, _unk08) == 8, "ca_mesh.rs Morph");
static_assert(sizeof(anim_vec_key) == 0x10 && offsetof(anim_vec_key, v) == 4, "ca_mesh.rs VecKey");
static_assert(sizeof(vim) == 0x68 && offsetof(vim, submeshes) == 8 && offsetof(vim, center) == 0x50
              && offsetof(vim, radius) == 0x5c && offsetof(vim, textures) == 0x10, "ca_mesh.rs Vim");
static_assert(sizeof(vim_submesh) == 0x30 && offsetof(vim_submesh, _unk18) == 0x18
              && offsetof(vim_submesh, vertex_extra) == 0x1c && offsetof(vim_submesh, size0) == 0x20, "ca_mesh.rs Submesh");
static_assert(sizeof(matrix) == 0x24 && offsetof(matrix, uvec) == 0xc && offsetof(matrix, fvec) == 0x18, "ca_mesh.rs Matrix");
static_assert(sizeof(matrix43) == 0x30, "ca_mesh.rs M43");

#endif
