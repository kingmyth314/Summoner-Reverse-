// engine/rust/camera_rust.h - the Rust port, round 1 (src/rust/notes/camera.md, 2026-12-13): the game camera
// (game/unnamed_camera_0x4778b0.cpp) also written in Rust (src/rust/pathfinding, module camera), for the 64-bit player
// build only. Not original source. Used only with RUST_CAMERA (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_CAMERA the unit renames its class cpp_camera (and three free functions cpp_*), and exports each body as an
// extern "C" cpp_camera_<name>; modern/rust_camera.cpp defines the public camera:: members and free functions: each
// forwards to the Rust export rs_camera_<name> (or, for the functions left in C++, to the C++ body), or with
// RUST_CAMERA_CHECK runs both and compares (experimental.log).
#ifndef ENGINE_RUST_CAMERA_RUST_H
#define ENGINE_RUST_CAMERA_RUST_H

#include <stddef.h>
#include "engine/camera/camera.h"
#include "engine/camera/camera_sequence.h"
#include "engine/rendering/levelrender.h"

// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/camera.rs has the same numbers).
#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(camera) == 0x2b8 && offsetof(camera, flags) == 0x0c && offsetof(camera, saved_states) == 0x14
              && offsetof(camera, zoom_high) == 0x134 && offsetof(camera, sequence) == 0x140
              && offsetof(camera, look_at) == 0x148 && offsetof(camera, target) == 0x158
              && offsetof(camera, fixed_eye) == 0x160 && offsetof(camera, orient_mode) == 0x178
              && offsetof(camera, yaw) == 0x190 && offsetof(camera, saved_zoom) == 0x1b0
              && offsetof(camera, eye_pos) == 0x1b4 && offsetof(camera, eye_orient) == 0x1c0
              && offsetof(camera, auto_view_timer) == 0x1e4 && offsetof(camera, enemy_near) == 0x1e8
              && offsetof(camera, dir_history) == 0x1ec && offsetof(camera, dt_history) == 0x21c
              && offsetof(camera, history_index) == 0x22c && offsetof(camera, eye_velocity) == 0x234
              && offsetof(camera, height) == 0x244 && offsetof(camera, input_yaw) == 0x24c
              && offsetof(camera, seq_origin) == 0x258 && offsetof(camera, seq_orient) == 0x264
              && offsetof(camera, view_pos) == 0x288 && offsetof(camera, view_orient) == 0x294, "camera_rust: camera");
static_assert(sizeof(GameTimer) == 4, "camera_rust: the Rust passes the timer as an int");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, min_radius) == 0x30, "camera_rust: lobj_ray");
static_assert(sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, face) == 0x24, "camera_rust: lobj_hit");
static_assert(sizeof(bool) == 1, "camera_rust: Ai_paused is a u8 in Rust");
#pragma clang diagnostic pop
#endif

extern "C" {
// The C++ reference bodies (game/unnamed_camera_0x4778b0.cpp under RUST_CAMERA).
void cpp_camera_ctor(void *c);
void cpp_camera_dtor(void *c);
void cpp_camera_free_sequence(void *c);
void cpp_camera_apply_input_deltas(void *c);
void cpp_camera_auto_rotate_update(void *c);
void cpp_camera_compute_eye_pos(void *c, vector3 *out);
void cpp_camera_get_target_offset(void *c, vector3 *out);
void cpp_camera_update_orientation(void *c);
void cpp_camera_update_eye_position(void *c);
void cpp_camera_approach_value_c(float *value, float *velocity, float accel, float dt, float target);
void cpp_camera_add_occluder(void *c, vector3 *a, int lobj_index, int start_count, float radius);
bool cpp_camera_find_occluders(void *c, vector3 *a, vector3 *b, float radius);
void cpp_camera_smooth_height(void *c, float h);
void cpp_camera_auto_view_update(void *c);
void cpp_camera_get_state(void *c, uint *out);
void cpp_camera_set_state(void *c, const uint *in);
void cpp_camera_view_high(void *c);
void cpp_camera_view_low(void *c);
void cpp_camera_frame(void *c);
void cpp_camera_level_reset_c();
void cpp_camera_leave_level_c();
void cpp_camera_update_target_pos(void *c);
void cpp_camera_snap_to_target(void *c, bool update_target, bool full);
void cpp_camera_reset_default(void *c);
void cpp_camera_set_height(void *c, float h);
void cpp_camera_set_target(void *c, Character *ch);
void cpp_camera_copy_follow_view(void *c);
void cpp_camera_set_input(void *c, float y, float z, float e);
void cpp_camera_free_look_update(void *c);
void cpp_camera_start_sequence(void *c, cutscene_camera_sequence *seq);
void cpp_camera_cut_to_view_stub(void *c, vector3 *pos, matrix3 *orient, float d, float a, float b);
void cpp_camera_update_sequence(void *c);
bool cpp_camera_enemy_near_leader(void *c);
void cpp_camera_set_follow_flags(void *c, bool a, bool b);
void cpp_camera_resume_follow(void *c);
void cpp_camera_push_state(void *c);
void cpp_camera_pop_state(void *c);
void cpp_camera_end_sequence(void *c, bool restore);
void cpp_camera_set_view_params(void *c, float d, float e, float z, float lh, float eo);
void cpp_camera_set_default_view_params(void *c, float d, float e, float z, float lh, float eo);
void cpp_camera_sync_yaw_to_target(void *c);
void cpp_camera_set_mode(void *c, int m);
bool cpp_camera_cycle_mode(void *c);
void cpp_camera_set_sequence_transform(void *c, vector3 *origin, matrix3 *orient);

// The Rust exports (src/rust/pathfinding/src/camera.rs).
#define RS_CAMERA_COUNTERS 41
extern unsigned long long rs_camera_counters[RS_CAMERA_COUNTERS];
void rs_camera_apply_input_deltas(camera *c);
void rs_camera_auto_rotate_update(camera *c);
void rs_camera_compute_eye_pos(camera *c, vector3 *out);
void rs_camera_get_target_offset(camera *c, vector3 *out);
void rs_camera_update_orientation(camera *c);
void rs_camera_update_eye_position(camera *c);
void rs_camera_approach_value(float *value, float *velocity, float accel, float dt, float target);
void rs_camera_add_occluder(camera *c, vector3 *a, int lobj_index, int start_count, float radius);
bool rs_camera_find_occluders(camera *c, vector3 *a, vector3 *b, float radius);
void rs_camera_smooth_height(camera *c, float h);
void rs_camera_auto_view_update(camera *c);
void rs_camera_get_state(camera *c, uint *out);
void rs_camera_set_state(camera *c, const uint *in);
void rs_camera_view_high(camera *c);
void rs_camera_view_low(camera *c);
void rs_camera_frame(camera *c);
void rs_camera_level_reset();
void rs_camera_leave_level();
void rs_camera_update_target_pos(camera *c);
void rs_camera_snap_to_target(camera *c, bool update_target, bool full);
void rs_camera_reset_default(camera *c);
void rs_camera_set_height(camera *c, float h);
void rs_camera_set_target(camera *c, Character *ch);
void rs_camera_copy_follow_view(camera *c);
void rs_camera_set_input(camera *c, float y, float z, float e);
void rs_camera_free_look_update(camera *c);
void rs_camera_start_sequence(camera *c, cutscene_camera_sequence *seq);
void rs_camera_cut_to_view_stub(camera *c, vector3 *pos, matrix3 *orient, float d, float a, float b);
void rs_camera_update_sequence(camera *c);
bool rs_camera_enemy_near_leader(camera *c);
void rs_camera_set_follow_flags(camera *c, bool a, bool b);
void rs_camera_resume_follow(camera *c);
void rs_camera_push_state(camera *c);
void rs_camera_pop_state(camera *c);
void rs_camera_end_sequence(camera *c, bool restore);
void rs_camera_set_view_params(camera *c, float d, float e, float z, float lh, float eo);
void rs_camera_set_default_view_params(camera *c, float d, float e, float z, float lh, float eo);
void rs_camera_sync_yaw_to_target(camera *c);
void rs_camera_set_mode(camera *c, int m);
bool rs_camera_cycle_mode(camera *c);
void rs_camera_set_sequence_transform(camera *c, vector3 *origin, matrix3 *orient);
void rs_camera_free_sequence(camera *c);   // called only under RUST_CAMERA_RETIRED
}

#endif
