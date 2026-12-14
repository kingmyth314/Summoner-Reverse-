// engine/rust/character_instance_rust.h - the Rust port, round 3 (docs/future/rust-port.md,
// src/rust/notes/character_instance.md, 2026-12-14): the animation instances (vsdk/character_instance.cpp) also
// written in Rust (src/rust/pathfinding/src/character_instance.rs), for the 64-bit player build only. Not original
// source. Used only with RUST_CHARACTER_INSTANCE (tools/link-build.mjs --rust / --rust-check, clang x64) and by
// tools/rust-character_instance-difftest.mjs.
//
// With RUST_CHARACTER_INSTANCE each ported function of the unit (49 of 53: all but the two constructors, the
// destructor and the console command) sits in a window: a member's C++ body becomes a member cpp_<name> of
// character_instance_ci_cpp below (derived from character_instance, no data of its own: the window device of
// src/rust/notes/README.md, "Shared helpers"), a free function's becomes cpp_<name>. The calls inside the bodies keep
// the public names, which modern/rust_character_instance.cpp defines (forwarding to the Rust export rs_ci_<name>, or
// with RUST_CHARACTER_INSTANCE_CHECK running both sides). One exception: get_root_velocity's body calls
// skeleton::get_root_velocity, so its name is not renamed; the reference class's member of that name hides the public
// one, and the C++ bodies of get_motion_delta reach it directly (it is nested there in any case).
//
// The Rust reads ca_character and ca_mesh through byte offsets and mirrors character_instance, skeleton, ca_skin,
// ca_bone, ca_bone_ext and vim; the asserts below hold those numbers (64-bit), and character_instance.rs carries the
// same ones.
#ifndef ENGINE_RUST_CHARACTER_INSTANCE_RUST_H
#define ENGINE_RUST_CHARACTER_INSTANCE_RUST_H

#include <stddef.h>
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/skeleton.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(character_instance) == 232 && offsetof(character_instance, pos) == 40
              && offsetof(character_instance, character) == 64 && offsetof(character_instance, times) == 72
              && offsetof(character_instance, weights) == 80 && offsetof(character_instance, bone_cache) == 88
              && offsetof(character_instance, skin_matrices) == 96 && offsetof(character_instance, frame) == 104
              && offsetof(character_instance, held_anim) == 108 && offsetof(character_instance, action_anim) == 112
              && offsetof(character_instance, state_anim) == 116 && offsetof(character_instance, phase) == 120
              && offsetof(character_instance, root_velocity) == 124 && offsetof(character_instance, motion_valid) == 136
              && offsetof(character_instance, turn_from) == 140 && offsetof(character_instance, turn_to) == 144
              && offsetof(character_instance, motion_cur) == 148 && offsetof(character_instance, motion_prev) == 160
              && offsetof(character_instance, root_offset) == 172 && offsetof(character_instance, turn_start) == 184
              && offsetof(character_instance, turn_end) == 188 && offsetof(character_instance, trigger_hit) == 192
              && offsetof(character_instance, trigger_anim) == 200 && offsetof(character_instance, _unkb4) == 204
              && offsetof(character_instance, lod) == 208 && offsetof(character_instance, _unkbc) == 212
              && offsetof(character_instance, _unkc0) == 216 && offsetof(character_instance, _unkc4) == 220
              && offsetof(character_instance, culled) == 224 && offsetof(character_instance, tint_r) == 225
              && offsetof(character_instance, tint_b) == 227,
              "character_instance_rust: character_instance");
static_assert(sizeof(ci_bone_matrix) == 52 && sizeof(matrix43) == 48 && sizeof(matrix) == 36 && sizeof(quaternion) == 16
              && sizeof(vector3) == 12, "character_instance_rust: maths");
static_assert(offsetof(ca_character, num_anims) == 72 && offsetof(ca_character, skeletons) == 88
              && offsetof(ca_character, mesh) == 888 && offsetof(ca_mesh, skin) == 8 && offsetof(ca_mesh, vim) == 48,
              "character_instance_rust: ca_character / ca_mesh");
static_assert(sizeof(skeleton) == 0xd0 && offsetof(skeleton, is_state) == 0x5c && offsetof(skeleton, start) == 0x60
              && offsetof(skeleton, bone_weights) == 0x88 && offsetof(skeleton, tracks) == 0x8c
              && offsetof(skeleton, fade_in) == 0xa0 && offsetof(skeleton, triggers) == 0xa8 && sizeof(anim_track) == 0x2c,
              "character_instance_rust: skeleton");
static_assert(sizeof(ca_skin) == 0x18 && offsetof(ca_skin, ext) == 0x10 && offsetof(ca_skin, root_bone) == 0x14
              && sizeof(ca_bone) == 0xa0 && offsetof(ca_bone, parent) == 0x80 && offsetof(ca_bone, base_pos) == 0x94
              && sizeof(ca_bone_ext) == 0x38 && offsetof(ca_bone_ext, parent) == 0x34 && sizeof(vim) == 0x68
              && offsetof(vim, skin) == 0x38 && offsetof(vim, center) == 0x50 && offsetof(vim, num_textures) == 0x28,
              "character_instance_rust: skin / bones / vim");
#pragma clang diagnostic pop
#endif

// The C++ reference bodies of the ported members (vsdk/character_instance.cpp under RUST_CHARACTER_INSTANCE).
struct character_instance_ci_cpp : character_instance {
    void cpp_free_buffers(int unused);
    void cpp_alloc_buffers();
    void cpp_reset_anims(bool clear_weights);
    void cpp_rewind_anim(int anim);
    void cpp_blend_bone_keys(matrix43 *out, quaternion *rots, vector3 *positions, float *weights, int count);
    matrix43 cpp_build_bone_matrices(int bone, int count, ubyte *anims);
    void cpp_advance_anim_time(int anim, int dt);
    void cpp_increment_tick(int dt);
    static int cpp_get_active_anims(character_instance_ci_cpp *ci, ubyte *out);
    void cpp_setup_matrices();
    void cpp_setup_matrices_b();
    void cpp_ca_noop_1arg(float frametime);
    void cpp_ca_noop_2arg(int a, int b);
    void cpp_process(float frametime, bool culled, int lod);
    const vector3 &get_root_velocity();               // not renamed (see above)
    vector3 cpp_get_motion_delta(float dt);
    vector3 cpp_get_root_offset(float unused);
    vector3 cpp_sum_root_velocity();
    quaternion cpp_take_turn_delta(float unused);
    void cpp_get_tag_pos(vector3 *out, int *value, int bone);
    void cpp_get_bounding_sphere(vector3 *center, float *radius);
    void cpp_get_bone_bind_inverse(int unused1, int unused2, vector3 *pos, matrix43 *m, int bone);
    void cpp_set_state_weight(int anim, float weight);
    void cpp_start_anim(int anim, float weight, bool held, float speed);
    void cpp_set_anim_speed(int anim, float scale);
    void cpp_get_set_time(float *value, bool set);
    float cpp_get_anim_time_left(int anim);
    float cpp_get_anim_elapsed(int anim);
    float cpp_get_anim_length(int anim);
    void cpp_clear_state_anims();
    void cpp_clear_action_anims();
    void cpp_stop_anim(int anim);
    void cpp_get_anim_root_velocity(int anim, vector3 *out);
    float cpp_get_anim_root_speed(int anim);
    bool cpp_anim_trigger_hit(const char *name);
    void cpp_page_in_textures();
    void cpp_ca_stub_ret30_51b380(matrix43 m);
    void cpp_set_pos(const vector3 *v);
    matrix43 cpp_compute_bone_matrix(int bone);
    void cpp_get_bone_world_transform(int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                      vector3 *out_pos);
    void cpp_get_bone_transform(vector3 *out_pos, matrix *out_orient, int bone);
    int cpp_report_memory();
    void cpp_set_tint(ubyte r, ubyte g, ubyte b);
};
float cpp_skeleton_get_bone_blend_weight(skeleton *s, int bone, int time);
void cpp_ca_system_init_stub();
void cpp_ca_system_close_stub();
void cpp_ca_system_init(int arg);
void cpp_ca_system_close();
int cpp_imax(int a, int b);

// The Rust exports (src/rust/pathfinding/src/character_instance.rs). `this` first; a result returned by value comes
// back through an out pointer after it.
#define RS_CI_FN_COUNT 49        // functions; the counters array has 3 event slots after them
#define RS_CI_COUNTERS 52
extern "C" {
extern unsigned long long rs_character_instance_counters[RS_CI_COUNTERS];
void rs_ci_free_buffers(character_instance *ci, int unused);
void rs_ci_alloc_buffers(character_instance *ci);
void rs_ci_reset_anims(character_instance *ci, bool clear_weights);
void rs_ci_rewind_anim(character_instance *ci, int anim);
void rs_ci_blend_bone_keys(character_instance *ci, matrix43 *out, quaternion *rots, vector3 *positions, float *weights,
                           int count);
void rs_ci_build_bone_matrices(character_instance *ci, matrix43 *out, int bone, int count, ubyte *anims);
float rs_ci_skeleton_get_bone_blend_weight(skeleton *s, int bone, int time);
void rs_ci_advance_anim_time(character_instance *ci, int anim, int dt);
void rs_ci_increment_tick(character_instance *ci, int dt);
int rs_ci_get_active_anims(character_instance *ci, ubyte *out);
void rs_ci_setup_matrices(character_instance *ci);
void rs_ci_setup_matrices_b(character_instance *ci);
void rs_ci_ca_noop_1arg(character_instance *ci, float frametime);
void rs_ci_ca_noop_2arg(character_instance *ci, int a, int b);
void rs_ci_process(character_instance *ci, float frametime, bool culled, int lod);
const vector3 *rs_ci_get_root_velocity(character_instance *ci);
void rs_ci_get_motion_delta(character_instance *ci, vector3 *out, float dt);
void rs_ci_get_root_offset(character_instance *ci, vector3 *out, float unused);
void rs_ci_sum_root_velocity(character_instance *ci, vector3 *out);
void rs_ci_take_turn_delta(character_instance *ci, quaternion *out, float unused);
void rs_ci_get_tag_pos(character_instance *ci, vector3 *out, int *value, int bone);
void rs_ci_get_bounding_sphere(character_instance *ci, vector3 *center, float *radius);
void rs_ci_get_bone_bind_inverse(character_instance *ci, int unused1, int unused2, vector3 *pos, matrix43 *m, int bone);
void rs_ci_ca_system_init_stub();
void rs_ci_ca_system_close_stub();
void rs_ci_set_state_weight(character_instance *ci, int anim, float weight);
void rs_ci_start_anim(character_instance *ci, int anim, float weight, bool held, float speed);
void rs_ci_set_anim_speed(character_instance *ci, int anim, float scale);
void rs_ci_get_set_time(character_instance *ci, float *value, bool set);
float rs_ci_get_anim_time_left(character_instance *ci, int anim);
float rs_ci_get_anim_elapsed(character_instance *ci, int anim);
float rs_ci_get_anim_length(character_instance *ci, int anim);
void rs_ci_clear_state_anims(character_instance *ci);
void rs_ci_clear_action_anims(character_instance *ci);
void rs_ci_stop_anim(character_instance *ci, int anim);
void rs_ci_get_anim_root_velocity(character_instance *ci, int anim, vector3 *out);
float rs_ci_get_anim_root_speed(character_instance *ci, int anim);
bool rs_ci_anim_trigger_hit(character_instance *ci, const char *name);
void rs_ci_page_in_textures(character_instance *ci);
void rs_ci_ca_stub_ret30(character_instance *ci, const matrix43 *m);
void rs_ci_set_pos(character_instance *ci, const vector3 *v);
void rs_ci_compute_bone_matrix(character_instance *ci, matrix43 *out, int bone);
void rs_ci_get_bone_world_transform(character_instance *ci, int bone, matrix *inst_orient, vector3 *inst_pos,
                                    matrix *out_orient, vector3 *out_pos);
void rs_ci_get_bone_transform(character_instance *ci, vector3 *out_pos, matrix *out_orient, int bone);
int rs_ci_report_memory(character_instance *ci);
void rs_ci_ca_system_init(int arg);
void rs_ci_ca_system_close();
void rs_ci_set_tint(character_instance *ci, ubyte r, ubyte g, ubyte b);
int rs_ci_imax(int a, int b);
}

// The check build's difference count and per-function counters (modern/rust_character_instance.cpp; the difftest
// reads them).
unsigned long long rust_character_instance_differences();
void rust_character_instance_function_counts(int f, unsigned long long *rust, unsigned long long *cpp,
                                             unsigned long long *checks, unsigned long long *diffs);
const char *rust_character_instance_function_name(int f);

#endif
