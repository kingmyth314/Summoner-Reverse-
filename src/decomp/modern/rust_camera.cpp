// The Rust port, round 1 (src/rust/notes/camera.md, 2026-12-13): the public names of the game camera
// (game/unnamed_camera_0x4778b0.cpp) in the 64-bit build made with tools/link-build.mjs --rust or --rust-check. Empty
// without RUST_CAMERA. Not original code.
//
// The unit, under RUST_CAMERA, calls its class cpp_camera and exports each body as extern "C" cpp_camera_<name>
// (engine/rust/camera_rust.h). This file defines the real camera:: members and the free functions camera_approach_value,
// camera_level_reset and camera_leave_level:
// - the constructor, the destructor and camera::free_sequence (left in C++) forward to the C++ bodies in every mode;
// - --rust (RUST_CAMERA): the 41 ported functions forward to the Rust exports rs_camera_<name>
//   (src/rust/pathfinding/src/camera.rs);
// - --rust-check (RUST_CAMERA_CHECK as well): each ported function runs both sides and the game keeps the C++ result.
//
// The check mode. Only the outermost entry compares (a depth counter; calls made while a comparison runs go straight to
// the C++ body and count as C++ calls). The state a call can write is saved first (S0): the camera object, the occluder
// list and its two counters, the fog distances (the view presets), game_flags (end_sequence clears 0x800), and the
// running sequence object and the shot passed to start_sequence (their size by their state). Then, in one of two
// orders:
// - Rust first (the default): the Rust runs; its state is kept; S0 is written back; the C++ runs on the real
//   arguments, and its state stays.
// - C++ first, when a cutscene shot will be sampled (start_sequence; any call while a shot, state 0, runs): sample()
//   reads timeGetTime, so a second sampling could see another millisecond. The C++ runs first; S0 is written back with
//   the shot's sampled view; the Rust runs with its sample() calls skipped (the shot already holds the view the C++
//   sampled at that time); then the C++ state is written back.
// Return values, out-parameters and the state are compared word by word (two NaNs count as equal).
//
// What the Rust side must not do twice, and how (Observed in the code, 2026-12-13):
// - camera::free_sequence deletes a blend (state 1). On the Rust side of a comparison the shim only clears the
//   camera's pointer, as free_sequence does; the C++ side then deletes it. A sequence the C++ deleted is not compared.
// - camera::free_look_update reads the Ctrl keys, the mouse and the movement keys (key_down_time consumes the time
//   held). On the Rust side the keys read as up and movement_read_controls is skipped; view_pos / view_orient are then
//   left out of that call's comparison ("free-look masked" in the report). Called on its own, free_look_update is
//   trace-only: the C++ runs alone.
// - start_sequence while a blend runs would delete the blend before sampling the new shot: trace-only (C++ alone).
// - Calls out that run on both sides and write nothing outside the snapshot: the timers (the camera's own), the fog
//   presets (fog distances, in the snapshot), lobj_raycast_draw_lists (writes the caller's ray, hit, index and stage
//   byte; Inferred for the geometry tests below lobj_raycast, which were not read line by line),
//   enemy_near_leader's character reads, the matrix and vector members, the blend's advance (its own fields, in the
//   snapshot). No rand call is reachable from the camera (Observed by grep of the callees' units for rand / frand /
//   SetRandomTimeout; src/rust/notes/camera.md lists them),
//   so the CRT rand state is not saved; repro.cpp keeps it static and thread-local, so it could not be read here
//   without a shared accessor.
// - camera::frame's two statics: the C++ body has its own (function-local, no linkable name); the Rust uses
//   rs_camera_last_pos / rs_camera_last_target_pos below. They cannot be compared directly; a drift would show in the
//   occluder list (the ray between them).
//
// Counters per function, every 5 s and at exit, in experimental.log ([Debug] ExperimentalLog=1): Rust invocations
// (nested calls included: the Rust's internal calls count there), C++ calls (outermost entries of the public names:
// the C++ bodies call each other directly, so the internal functions show 0 there), differences. A function nobody
// called gets a NOT CALLED line per side.
#ifdef RUST_CAMERA

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <new>
#include "engine/rust/camera_rust.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/rendering/unnamed_render_scene_0x481680.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/unnamed_input_0x4343a0.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "experimental/experimental.h"

enum {
    F_APPLY_INPUT_DELTAS, F_AUTO_ROTATE_UPDATE, F_COMPUTE_EYE_POS, F_GET_TARGET_OFFSET, F_UPDATE_ORIENTATION,
    F_UPDATE_EYE_POSITION, F_APPROACH_VALUE, F_ADD_OCCLUDER, F_FIND_OCCLUDERS, F_SMOOTH_HEIGHT, F_AUTO_VIEW_UPDATE,
    F_GET_STATE, F_SET_STATE, F_VIEW_HIGH, F_VIEW_LOW, F_FRAME, F_LEVEL_RESET, F_LEAVE_LEVEL, F_UPDATE_TARGET_POS,
    F_SNAP_TO_TARGET, F_RESET_DEFAULT, F_SET_HEIGHT, F_SET_TARGET, F_COPY_FOLLOW_VIEW, F_SET_INPUT, F_FREE_LOOK_UPDATE,
    F_START_SEQUENCE, F_CUT_TO_VIEW_STUB, F_UPDATE_SEQUENCE, F_ENEMY_NEAR_LEADER, F_SET_FOLLOW_FLAGS, F_RESUME_FOLLOW,
    F_PUSH_STATE, F_POP_STATE, F_END_SEQUENCE, F_SET_VIEW_PARAMS, F_SET_DEFAULT_VIEW_PARAMS, F_SYNC_YAW_TO_TARGET,
    F_SET_MODE, F_CYCLE_MODE, F_SET_SEQUENCE_TRANSFORM, F_COUNT
};
static_assert(F_COUNT == RS_CAMERA_COUNTERS, "rust_camera: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "apply_input_deltas", "auto_rotate_update", "compute_eye_pos", "get_target_offset", "update_orientation",
    "update_eye_position", "camera_approach_value", "add_occluder", "find_occluders", "smooth_height",
    "auto_view_update", "get_state", "set_state", "view_high", "view_low", "frame", "camera_level_reset",
    "camera_leave_level", "update_target_pos", "snap_to_target", "reset_default", "set_height", "set_target",
    "copy_follow_view", "set_input", "free_look_update", "start_sequence", "cut_to_view_stub", "update_sequence",
    "enemy_near_leader", "set_follow_flags", "resume_follow", "push_state", "pop_state", "end_sequence",
    "set_view_params", "set_default_view_params", "sync_yaw_to_target", "set_mode", "cycle_mode",
    "set_sequence_transform",
};

// camera::frame's statics for the Rust (C++ data, zero at start as the C++ statics' first value (0, 0, 0)).
extern "C" {
vector3 rs_camera_last_pos;
vector3 rs_camera_last_target_pos;
}

// ---- Check-mode flags read by the shims -----------------------------------------------------------------------------

#ifdef RUST_CAMERA_CHECK
static int cam_depth;               // > 0 while an outermost comparison runs
static int cam_side_rust;           // 1 while the Rust side of a comparison runs
static int cam_sample_noop;         // 1: the Rust side's shot sampling is skipped (C++-first order)
static int cam_free_look_suppressed; // the Rust side reached the free-look input in this comparison
#else
enum { cam_side_rust = 0, cam_sample_noop = 0 };
#endif

// ---- Shims ----------------------------------------------------------------------------------------------------------

extern "C" {
const vector3 *rs_cb_camera_obj_pos(obj *o) { return &o->pos; }
const vector3 *rs_cb_camera_obj_centre_offset(obj *o) { return &o->centre_offset; }
float rs_cb_camera_obj_bound_radius(obj *o) { return o->bound_radius; }
const matrix3 *rs_cb_camera_obj_orient(obj *o) { return &o->orient; }
bool rs_cb_camera_obj_is_living(obj *o) { return o->is_living(); }
float rs_cb_camera_char_forward_speed(Character *c) { return c->forward_speed; }
int rs_cb_camera_char_ai_target(Character *c) { return c->ai.target; }
int rs_cb_camera_char_type(Character *c) { return c->type; }
bool rs_cb_camera_char_is_enemy(Character *c, Character *other) { return c->is_enemy(other); }
Character *rs_cb_camera_living_from_handle(int h) { return living_from_handle(h); }
Character *rs_cb_camera_living_list() { return &living_list; }
Character *rs_cb_camera_live_next(Character *c) { return c->live_next; }
int rs_cb_camera_vector3_is_zero(const vector3 *v) { return v->is_zero(); }
void rs_cb_camera_vector3_unrotate(vector3 *v, const matrix3 *m) { v->unrotate(*m); }
float rs_cb_camera_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
float rs_cb_camera_distance_squared(const vector3 *a, const vector3 *b) { return distance_squared(a, b); }
void rs_cb_camera_matrix_copy(matrix3 *out, const matrix3 *m) { new (out) matrix(*m); }
void rs_cb_camera_matrix_from_angles(matrix3 *out, float p, float b, float h) { new (out) matrix(p, b, h); }
void rs_cb_camera_matrix_mul(matrix3 *out, const matrix3 *a, const matrix3 *b) { *out = *a * *b; }
void rs_cb_camera_matrix_set_from_forward(matrix3 *m, const vector3 *fwd) { m->set_from_forward(*fwd); }
void rs_cb_camera_matrix_set_from_forward_up(matrix3 *m, const vector3 *fwd, const vector3 *up) { m->set_from_forward_up(*fwd, *up); }
void rs_cb_camera_matrix_orthogonalize(matrix3 *m) { m->orthogonalize(); }
void rs_cb_camera_matrix_extract_angles(const matrix3 *m, float *p, float *b, float *h) { m->extract_angles(p, b, h); }
bool rs_cb_camera_timer_elapsed(GameTimer *t) { return t->elapsed(); }
void rs_cb_camera_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_cb_camera_fog_high() { fog_set_high_camera_default(); }
void rs_cb_camera_fog_low() { fog_set_low_camera_default(); }
int rs_cb_camera_raycast(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked, bool attach_only)
{
    return lobj_raycast_draw_lists(ray, hit, index, blocked, attach_only);
}
bool rs_cb_camera_key_is_down(int key)
{
#ifdef RUST_CAMERA_CHECK
    if (cam_side_rust) {
        cam_free_look_suppressed++;
        return false;
    }
#endif
    return key_is_down(key);
}
void rs_cb_camera_mouse_get_delta(int *dx, int *dy, int *dz) { mouse_get_delta(dx, dy, dz); }
void rs_cb_camera_movement_read_controls(vector3 *pos, matrix3 *orient, float dt)
{
#ifdef RUST_CAMERA_CHECK
    if (cam_side_rust) {
        cam_free_look_suppressed++;
        return;
    }
#endif
    movement_read_controls(pos, orient, dt);
}
int rs_cb_camera_seq_get_state(camera_sequence *s) { return s->get_state(); }
vector3 *rs_cb_camera_seq_get_pos(camera_sequence *s) { return s->get_pos(); }
matrix3 *rs_cb_camera_seq_get_orient(camera_sequence *s) { return s->get_orient(); }
void rs_cb_camera_shot_sample(cutscene_camera_sequence *s)
{
    if (!cam_sample_noop)
        s->sample();
}
float rs_cb_camera_shot_fov(cutscene_camera_sequence *s) { return s->fov; }
float rs_cb_camera_blend_time_left(camera_blend_sequence *s) { return s->time_left(); }
void rs_cb_camera_blend_advance(camera_blend_sequence *s, float dt) { s->advance(dt); }
void rs_cb_camera_free_sequence(camera *c)
{
#ifdef RUST_CAMERA_CHECK
    if (cam_side_rust) {
        // free_sequence's effect on the camera, without the delete (the C++ side does that).
        if (c->sequence) {
            int st = c->sequence->get_state();
            if (st == 0 || st == 1)
                c->sequence = NULL;
        }
        return;
    }
#endif
    cpp_camera_free_sequence(c);
}
}

// ---- Counters and the report ----------------------------------------------------------------------------------------

static unsigned long long cpp_calls[F_COUNT], fn_checks[F_COUNT], fn_diffs[F_COUNT], fn_trace[F_COUNT];
static unsigned long long cam_masked, cam_cpp_first;

static void rust_camera_report(const char *when)
{
#ifdef FIXED_BUILD
#ifdef RUST_CAMERA_CHECK
    const bool check = true;
#else
    const bool check = false;
#endif
    unsigned long long checks = 0, diffs = 0, rs = 0, cpp = 0, trace = 0;
    for (int f = 0; f < F_COUNT; f++) {
        checks += fn_checks[f];
        diffs += fn_diffs[f];
        rs += rs_camera_counters[f];
        cpp += cpp_calls[f];
        trace += fn_trace[f];
    }
    if (check)
        exp_log("rust camera: %s: %llu differences in %llu compared calls; %llu Rust calls (nested included), %llu C++ calls; "
                "trace-only (C++ alone) %llu; C++-first order (shot sampled) %llu; free-look masked %llu",
                when, diffs, checks, rs, cpp, trace, cam_cpp_first, cam_masked);
    else
        exp_log("rust camera: %s: %llu Rust calls (nested included)", when, rs);
    for (int f0 = 0; f0 < F_COUNT; f0 += 6) {
        char line[768];
        int n = 0;
        for (int f = f0; f < F_COUNT && f < f0 + 6; f++)
            n += check ? snprintf(line + n, sizeof line - n, " %s %llu/%llu/%llu", fn_names[f], rs_camera_counters[f],
                                  cpp_calls[f], fn_diffs[f])
                       : snprintf(line + n, sizeof line - n, " %s %llu", fn_names[f], rs_camera_counters[f]);
        exp_log("rust camera: %s: per function (%s):%s", when, check ? "Rust calls/C++ calls/differences" : "Rust calls", line);
    }
    for (int side = 0; side < (check ? 2 : 1); side++) {
        char line[1024];
        int n = 0, k = 0;
        for (int f = 0; f < F_COUNT; f++)
            if ((side ? cpp_calls[f] : rs_camera_counters[f]) == 0) {
                n += snprintf(line + n, sizeof line - n, "%s%s", k ? ", " : " ", fn_names[f]);
                k++;
            }
        if (k)
            exp_log("rust camera: %s: NOT CALLED (%s side, %d functions):%s", when, side ? "C++" : "Rust", k, line);
    }
#else
    (void)when;
#endif
}

#ifdef FIXED_BUILD
#include <windows.h>
static void rust_camera_atexit() { rust_camera_report("at exit"); }
void rust_camera_frame()
{
    static DWORD last;
    static bool started;
    DWORD now = GetTickCount();
    if (!started) {
        started = true;
        last = now;
        atexit(rust_camera_atexit);
#ifdef RUST_CAMERA_CHECK
        exp_log("rust camera: check mode (--rust-check): every outermost call of the camera unit's 41 ported functions runs the Rust and the C++, the C++ result is used");
#else
        exp_log("rust camera: --rust: the camera unit's 41 ported functions run in Rust");
#endif
        return;
    }
    if (now - last >= 5000) {
        last = now;
        rust_camera_report("5 s");
    }
}
#else
void rust_camera_frame() {}
#endif
void rust_camera_level_loaded() {}

// ---- The functions left in C++ ---------------------------------------------------------------------------------------

camera::camera() { cpp_camera_ctor(this); }
camera::~camera() { cpp_camera_dtor(this); }
void camera::free_sequence() { cpp_camera_free_sequence(this); }

#ifndef RUST_CAMERA_CHECK

// ---- --rust: the Rust alone -------------------------------------------------------------------------------------------

void camera::apply_input_deltas() { rs_camera_apply_input_deltas(this); }
void camera::auto_rotate_update() { rs_camera_auto_rotate_update(this); }
vector3 camera::compute_eye_pos() { vector3 v; rs_camera_compute_eye_pos(this, &v); return v; }
vector3 camera::get_target_offset() { vector3 v; rs_camera_get_target_offset(this, &v); return v; }
void camera::update_orientation() { rs_camera_update_orientation(this); }
void camera::update_eye_position() { rs_camera_update_eye_position(this); }
void camera_approach_value(float *value, float *velocity, float accel, float dt, float target) { rs_camera_approach_value(value, velocity, accel, dt, target); }
void camera::add_occluder(vector3 *a, int lobj_index, int start_count, float radius) { rs_camera_add_occluder(this, a, lobj_index, start_count, radius); }
bool camera::find_occluders(vector3 *a, vector3 *b, float radius) { return rs_camera_find_occluders(this, a, b, radius); }
void camera::smooth_height(float h) { rs_camera_smooth_height(this, h); }
void camera::auto_view_update() { rs_camera_auto_view_update(this); }
void camera::get_state(uint *out) { rs_camera_get_state(this, out); }
void camera::set_state(const uint *in) { rs_camera_set_state(this, in); }
void camera::view_high() { rs_camera_view_high(this); }
void camera::view_low() { rs_camera_view_low(this); }
void camera::frame() { rs_camera_frame(this); }
void camera_level_reset() { rs_camera_level_reset(); }
void camera_leave_level() { rs_camera_leave_level(); }
void camera::update_target_pos() { rs_camera_update_target_pos(this); }
void camera::snap_to_target(bool update_target, bool full) { rs_camera_snap_to_target(this, update_target, full); }
void camera::reset_default() { rs_camera_reset_default(this); }
void camera::set_height(float h) { rs_camera_set_height(this, h); }
void camera::set_target(Character *c) { rs_camera_set_target(this, c); }
void camera::copy_follow_view() { rs_camera_copy_follow_view(this); }
void camera::set_input(float y, float z, float e) { rs_camera_set_input(this, y, z, e); }
void camera::free_look_update() { rs_camera_free_look_update(this); }
void camera::start_sequence(cutscene_camera_sequence *seq) { rs_camera_start_sequence(this, seq); }
void camera::cut_to_view_stub(vector3 *pos, matrix3 *orient, float d, float a, float b) { rs_camera_cut_to_view_stub(this, pos, orient, d, a, b); }
void camera::update_sequence() { rs_camera_update_sequence(this); }
bool camera::enemy_near_leader() { return rs_camera_enemy_near_leader(this); }
void camera::set_follow_flags(bool a, bool b) { rs_camera_set_follow_flags(this, a, b); }
void camera::resume_follow() { rs_camera_resume_follow(this); }
void camera::push_state() { rs_camera_push_state(this); }
void camera::pop_state() { rs_camera_pop_state(this); }
void camera::end_sequence(bool restore) { rs_camera_end_sequence(this, restore); }
void camera::set_view_params(float d, float e, float z, float lh, float eo) { rs_camera_set_view_params(this, d, e, z, lh, eo); }
void camera::set_default_view_params(float d, float e, float z, float lh, float eo) { rs_camera_set_default_view_params(this, d, e, z, lh, eo); }
void camera::sync_yaw_to_target() { rs_camera_sync_yaw_to_target(this); }
void camera::set_mode(int m) { rs_camera_set_mode(this, m); }
bool camera::cycle_mode() { return rs_camera_cycle_mode(this); }
void camera::set_sequence_transform(vector3 *origin, matrix3 *orient) { rs_camera_set_sequence_transform(this, origin, orient); }

#else // RUST_CAMERA_CHECK

// ---- The snapshot ---------------------------------------------------------------------------------------------------

enum { SEQ_MAX = sizeof(cutscene_camera_sequence) > sizeof(camera_blend_sequence) ? sizeof(cutscene_camera_sequence) : sizeof(camera_blend_sequence) };
enum { OUT_MAX = 64 };

struct cam_snap {
    camera *c;                       // NULL for camera_approach_value
    unsigned char cam[sizeof(camera)];
    int occ[MAX_CAMERA_OCCLUDERS];
    int num, unk;
    float fog_near, fog_far;
    int flags;
    camera_sequence *seq[2];         // the running sequence, the shot passed to start_sequence
    size_t seq_n[2];
    bool seq_read[2];
    unsigned char seq_b[2][SEQ_MAX];
};

static size_t seq_size(camera_sequence *s)
{
    if (!s)
        return 0;
    switch (s->get_state()) {
    case 0: return sizeof(cutscene_camera_sequence);
    case 1: return sizeof(camera_blend_sequence);
    }
    return 0;
}

// Saves the state; the sequence objects are fixed by the first save (s0) and read only where live[i] says so.
static void snap_save(cam_snap *s, const cam_snap *s0, bool live0, bool live1)
{
    if (s->c)
        memcpy(s->cam, (void *)s->c, sizeof(camera));
    memcpy(s->occ, camera_occluders, sizeof s->occ);
    s->num = camera_num_occluders;
    s->unk = camera_occluders_unk;
    s->fog_near = fog_near_distance;
    s->fog_far = fog_far_distance;
    s->flags = game_flags;
    bool live[2] = { live0, live1 };
    for (int i = 0; i < 2; i++) {
        s->seq[i] = s0->seq[i];
        s->seq_n[i] = s0->seq_n[i];
        s->seq_read[i] = live[i] && s->seq[i] && s->seq_n[i];
        if (s->seq_read[i])
            memcpy(s->seq_b[i], (void *)s->seq[i], s->seq_n[i]);
    }
}
static void snap_load(const cam_snap *s)
{
    if (s->c)
        memcpy((void *)s->c, s->cam, sizeof(camera));
    memcpy(camera_occluders, s->occ, sizeof s->occ);
    camera_num_occluders = s->num;
    camera_occluders_unk = s->unk;
    fog_near_distance = s->fog_near;
    fog_far_distance = s->fog_far;
    game_flags = s->flags;
    for (int i = 0; i < 2; i++)
        if (s->seq_read[i])
            memcpy((void *)s->seq[i], s->seq_b[i], s->seq_n[i]);
}

static bool is_nan_bits(unsigned int w) { return (w & 0x7f800000u) == 0x7f800000u && (w & 0x007fffffu) != 0; }
// The first differing 4-byte word in [lo, hi) of a / b, skipping [mlo, mhi); two NaNs count as equal. -1 if none.
static long first_diff(const unsigned char *a, const unsigned char *b, size_t n, size_t mlo, size_t mhi)
{
    for (size_t o = 0; o + 4 <= n; o += 4) {
        if (o >= mlo && o < mhi)
            continue;
        unsigned int x, y;
        memcpy(&x, a + o, 4);
        memcpy(&y, b + o, 4);
        if (x != y && !(is_nan_bits(x) && is_nan_bits(y)))
            return (long)o;
    }
    return -1;
}

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
struct cam_field { size_t off; const char *name; };
#define CF(f) { offsetof(camera, f), #f }
static const cam_field cam_fields[] = {
    CF(mode), CF(prev_mode), CF(high_view_suppressed), CF(flags), CF(num_saved_states), CF(saved_states), CF(zoom_high),
    CF(zoom_low), CF(sequence), CF(look_at), CF(target), CF(fixed_eye), CF(wanted_dir), CF(orient_mode),
    CF(default_distance), CF(default_elevation), CF(default_zoom), CF(default_look_height), CF(default_eye_offset),
    CF(yaw), CF(zoom), CF(elevation), CF(fov), CF(distance), CF(look_height), CF(eye_offset), CF(eye_offset_wanted),
    CF(saved_zoom), CF(eye_pos), CF(eye_orient), CF(auto_view_timer), CF(enemy_near), CF(dir_history), CF(dt_history),
    CF(history_index), CF(history_count), CF(eye_velocity), CF(_unk230), CF(height), CF(input_yaw), CF(input_zoom),
    CF(input_elevation), CF(seq_origin), CF(seq_orient), CF(view_pos), CF(view_orient),
};
static const size_t VIEW_LO = offsetof(camera, view_pos), VIEW_HI = sizeof(camera);
#pragma clang diagnostic pop
static const char *cam_field_name(size_t off)
{
    const char *n = "?";
    for (size_t i = 0; i < sizeof cam_fields / sizeof cam_fields[0]; i++)
        if (cam_fields[i].off <= off)
            n = cam_fields[i].name;
    return n;
}

static unsigned long fn_logged[F_COUNT];
static cam_snap snap_s0, snap_rs, snap_cpp;

static void cam_log_diff(int f, const char *what, size_t off, const unsigned char *rs, const unsigned char *cpp)
{
    unsigned long k = ++fn_logged[f];
    if (k > 10 && k % 1000)
        return;
    unsigned int x, y;
    memcpy(&x, rs + off, 4);
    memcpy(&y, cpp + off, 4);
    exp_log("rust camera: %s differs (#%llu of %llu calls): %s +0x%zx: Rust %08x, C++ %08x", fn_names[f], fn_diffs[f],
            fn_checks[f], what, off, x, y);
}

// Compares the two runs; returns true when they differ (and logs the first difference).
static bool cam_compare(int f, const unsigned char *out_rs, const unsigned char *out_cpp, size_t out_n, bool mask_view)
{
    const cam_snap *a = &snap_rs, *b = &snap_cpp;
    long o;
    char what[96];
    const unsigned char *pa = NULL, *pb = NULL;
    size_t off = 0;
    if (out_n && (o = first_diff(out_rs, out_cpp, out_n, 0, 0)) >= 0) {
        snprintf(what, sizeof what, "result");
        pa = out_rs; pb = out_cpp; off = (size_t)o;
    } else if (a->c && (o = first_diff(a->cam, b->cam, sizeof(camera), mask_view ? VIEW_LO : 0, mask_view ? VIEW_HI : 0)) >= 0) {
        snprintf(what, sizeof what, "camera.%s", cam_field_name((size_t)o));
        pa = a->cam; pb = b->cam; off = (size_t)o;
    } else if ((o = first_diff((const unsigned char *)a->occ, (const unsigned char *)b->occ, sizeof a->occ, 0, 0)) >= 0) {
        snprintf(what, sizeof what, "camera_occluders");
        pa = (const unsigned char *)a->occ; pb = (const unsigned char *)b->occ; off = (size_t)o;
    } else if (a->num != b->num || a->unk != b->unk || a->flags != b->flags || memcmp(&a->fog_near, &b->fog_near, 4)
               || memcmp(&a->fog_far, &b->fog_far, 4)) {
        snprintf(what, sizeof what, "globals (occluder count %d/%d, game_flags %x/%x, fog)", a->num, b->num, a->flags, b->flags);
        pa = (const unsigned char *)&a->num; pb = (const unsigned char *)&b->num; off = 0;
    } else {
        for (int i = 0; i < 2 && !pa; i++)
            if (a->seq_read[i] && b->seq_read[i] && (o = first_diff(a->seq_b[i], b->seq_b[i], a->seq_n[i], 0, 0)) >= 0) {
                snprintf(what, sizeof what, i ? "start_sequence's shot" : "sequence object");
                pa = a->seq_b[i]; pb = b->seq_b[i]; off = (size_t)o;
            }
    }
    if (!pa)
        return false;
    fn_diffs[f]++;
    cam_log_diff(f, what, off, pa, pb);
    return true;
}

enum { M_RS_FIRST, M_CPP_FIRST, M_TRACE };

template <class RS, class CPP>
static void cam_run(int f, camera *c, cutscene_camera_sequence *seq_arg, size_t out_n, RS rs, CPP cpp)
{
    unsigned char out_rs[OUT_MAX], out_cpp[OUT_MAX];
    if (cam_depth) {
        cpp_calls[f]++;
        cpp(out_cpp);
        return;
    }
    camera_sequence *cur = (c && c->sequence) ? c->sequence : NULL;
    int cur_state = cur ? cur->get_state() : -1;
    int mode = M_RS_FIRST;
    if (f == F_FREE_LOOK_UPDATE)
        mode = M_TRACE;
    else if (seq_arg)
        mode = (c->flags & CAMF_SEQUENCE) && cur_state == 1 ? M_TRACE : M_CPP_FIRST;
    else if (c && (c->flags & CAMF_SEQUENCE) && cur_state == 0)
        mode = M_CPP_FIRST;
    if (mode == M_TRACE) {
        cpp_calls[f]++;
        fn_trace[f]++;
        cpp(out_cpp);
        return;
    }
    cam_depth++;
    cam_free_look_suppressed = 0;
    memset(out_rs, 0, sizeof out_rs);
    memset(out_cpp, 0, sizeof out_cpp);
    snap_s0.c = snap_rs.c = snap_cpp.c = c;
    snap_s0.seq[0] = cur;
    snap_s0.seq_n[0] = seq_size(cur);
    snap_s0.seq[1] = (seq_arg && (camera_sequence *)seq_arg != cur) ? seq_arg : NULL;
    snap_s0.seq_n[1] = seq_size(snap_s0.seq[1]);
    snap_save(&snap_s0, &snap_s0, true, true);
    if (mode == M_RS_FIRST) {
        cam_side_rust = 1;
        rs(out_rs);
        cam_side_rust = 0;
        snap_save(&snap_rs, &snap_s0, true, true);   // the Rust side never deletes
        snap_load(&snap_s0);
        cpp_calls[f]++;
        cpp(out_cpp);
        // A blend the C++ released was deleted; a shot (state 0) is only dropped.
        bool live0 = cur && (cur_state == 0 || c->sequence == cur);
        snap_save(&snap_cpp, &snap_s0, live0, true);
    } else {
        cam_cpp_first++;
        cpp_calls[f]++;
        cpp(out_cpp);
        snap_save(&snap_cpp, &snap_s0, true, true);  // a shot is never deleted
        // S0, but with the shots as the C++ sampled them.
        snap_load(&snap_s0);
        for (int i = 0; i < 2; i++)
            if (snap_cpp.seq_read[i])
                memcpy((void *)snap_cpp.seq[i], snap_cpp.seq_b[i], snap_cpp.seq_n[i]);
        cam_side_rust = 1;
        cam_sample_noop = 1;
        rs(out_rs);
        cam_sample_noop = 0;
        cam_side_rust = 0;
        snap_save(&snap_rs, &snap_s0, true, true);
        snap_load(&snap_cpp);
    }
    fn_checks[f]++;
    bool mask = cam_free_look_suppressed != 0;
    if (mask)
        cam_masked++;
    cam_compare(f, out_rs, out_cpp, out_n, mask);
    cam_depth--;
}

#define CAM_VOID(F, C, SEQ, RS, CPP) cam_run(F, C, SEQ, 0, [&](unsigned char *) { RS; }, [&](unsigned char *) { CPP; })

// ---- --rust-check: the public names -------------------------------------------------------------------------------------

void camera::apply_input_deltas() { CAM_VOID(F_APPLY_INPUT_DELTAS, this, NULL, rs_camera_apply_input_deltas(this), cpp_camera_apply_input_deltas(this)); }
void camera::auto_rotate_update() { CAM_VOID(F_AUTO_ROTATE_UPDATE, this, NULL, rs_camera_auto_rotate_update(this), cpp_camera_auto_rotate_update(this)); }
vector3 camera::compute_eye_pos()
{
    vector3 v;
    cam_run(F_COMPUTE_EYE_POS, this, NULL, sizeof(vector3),
            [&](unsigned char *o) { vector3 r; rs_camera_compute_eye_pos(this, &r); memcpy(o, &r, sizeof r); },
            [&](unsigned char *o) { cpp_camera_compute_eye_pos(this, &v); memcpy(o, &v, sizeof v); });
    return v;
}
vector3 camera::get_target_offset()
{
    vector3 v;
    cam_run(F_GET_TARGET_OFFSET, this, NULL, sizeof(vector3),
            [&](unsigned char *o) { vector3 r; rs_camera_get_target_offset(this, &r); memcpy(o, &r, sizeof r); },
            [&](unsigned char *o) { cpp_camera_get_target_offset(this, &v); memcpy(o, &v, sizeof v); });
    return v;
}
void camera::update_orientation() { CAM_VOID(F_UPDATE_ORIENTATION, this, NULL, rs_camera_update_orientation(this), cpp_camera_update_orientation(this)); }
void camera::update_eye_position() { CAM_VOID(F_UPDATE_EYE_POSITION, this, NULL, rs_camera_update_eye_position(this), cpp_camera_update_eye_position(this)); }
void camera_approach_value(float *value, float *velocity, float accel, float dt, float target)
{
    // The Rust works on copies; the C++ on the caller's floats (which may lie in the camera).
    float v0 = *value, vel0 = *velocity;
    cam_run(F_APPROACH_VALUE, NULL, NULL, 2 * sizeof(float),
            [&](unsigned char *o) {
                float v = v0, vel = vel0;
                rs_camera_approach_value(&v, &vel, accel, dt, target);
                memcpy(o, &v, 4);
                memcpy(o + 4, &vel, 4);
            },
            [&](unsigned char *o) {
                cpp_camera_approach_value_c(value, velocity, accel, dt, target);
                memcpy(o, value, 4);
                memcpy(o + 4, velocity, 4);
            });
}
void camera::add_occluder(vector3 *a, int lobj_index, int start_count, float radius)
{
    CAM_VOID(F_ADD_OCCLUDER, this, NULL, rs_camera_add_occluder(this, a, lobj_index, start_count, radius),
             cpp_camera_add_occluder(this, a, lobj_index, start_count, radius));
}
bool camera::find_occluders(vector3 *a, vector3 *b, float radius)
{
    bool r = false;
    cam_run(F_FIND_OCCLUDERS, this, NULL, 1, [&](unsigned char *o) { o[0] = rs_camera_find_occluders(this, a, b, radius); },
            [&](unsigned char *o) { o[0] = r = cpp_camera_find_occluders(this, a, b, radius); });
    return r;
}
void camera::smooth_height(float h) { CAM_VOID(F_SMOOTH_HEIGHT, this, NULL, rs_camera_smooth_height(this, h), cpp_camera_smooth_height(this, h)); }
void camera::auto_view_update() { CAM_VOID(F_AUTO_VIEW_UPDATE, this, NULL, rs_camera_auto_view_update(this), cpp_camera_auto_view_update(this)); }
void camera::get_state(uint *out)
{
    cam_run(F_GET_STATE, this, NULL, 9 * sizeof(uint),
            [&](unsigned char *o) { uint t[9]; rs_camera_get_state(this, t); memcpy(o, t, sizeof t); },
            [&](unsigned char *o) { cpp_camera_get_state(this, out); memcpy(o, out, 9 * sizeof(uint)); });
}
void camera::set_state(const uint *in) { CAM_VOID(F_SET_STATE, this, NULL, rs_camera_set_state(this, in), cpp_camera_set_state(this, in)); }
void camera::view_high() { CAM_VOID(F_VIEW_HIGH, this, NULL, rs_camera_view_high(this), cpp_camera_view_high(this)); }
void camera::view_low() { CAM_VOID(F_VIEW_LOW, this, NULL, rs_camera_view_low(this), cpp_camera_view_low(this)); }
void camera::frame() { CAM_VOID(F_FRAME, this, NULL, rs_camera_frame(this), cpp_camera_frame(this)); }
void camera_level_reset() { CAM_VOID(F_LEVEL_RESET, &game_camera, NULL, rs_camera_level_reset(), cpp_camera_level_reset_c()); }
void camera_leave_level() { CAM_VOID(F_LEAVE_LEVEL, &game_camera, NULL, rs_camera_leave_level(), cpp_camera_leave_level_c()); }
void camera::update_target_pos() { CAM_VOID(F_UPDATE_TARGET_POS, this, NULL, rs_camera_update_target_pos(this), cpp_camera_update_target_pos(this)); }
void camera::snap_to_target(bool update_target, bool full)
{
    CAM_VOID(F_SNAP_TO_TARGET, this, NULL, rs_camera_snap_to_target(this, update_target, full), cpp_camera_snap_to_target(this, update_target, full));
}
void camera::reset_default() { CAM_VOID(F_RESET_DEFAULT, this, NULL, rs_camera_reset_default(this), cpp_camera_reset_default(this)); }
void camera::set_height(float h) { CAM_VOID(F_SET_HEIGHT, this, NULL, rs_camera_set_height(this, h), cpp_camera_set_height(this, h)); }
void camera::set_target(Character *c) { CAM_VOID(F_SET_TARGET, this, NULL, rs_camera_set_target(this, c), cpp_camera_set_target(this, c)); }
void camera::copy_follow_view() { CAM_VOID(F_COPY_FOLLOW_VIEW, this, NULL, rs_camera_copy_follow_view(this), cpp_camera_copy_follow_view(this)); }
void camera::set_input(float y, float z, float e) { CAM_VOID(F_SET_INPUT, this, NULL, rs_camera_set_input(this, y, z, e), cpp_camera_set_input(this, y, z, e)); }
void camera::free_look_update() { CAM_VOID(F_FREE_LOOK_UPDATE, this, NULL, rs_camera_free_look_update(this), cpp_camera_free_look_update(this)); }
void camera::start_sequence(cutscene_camera_sequence *seq) { CAM_VOID(F_START_SEQUENCE, this, seq, rs_camera_start_sequence(this, seq), cpp_camera_start_sequence(this, seq)); }
void camera::cut_to_view_stub(vector3 *pos, matrix3 *orient, float d, float a, float b)
{
    CAM_VOID(F_CUT_TO_VIEW_STUB, this, NULL, rs_camera_cut_to_view_stub(this, pos, orient, d, a, b), cpp_camera_cut_to_view_stub(this, pos, orient, d, a, b));
}
void camera::update_sequence() { CAM_VOID(F_UPDATE_SEQUENCE, this, NULL, rs_camera_update_sequence(this), cpp_camera_update_sequence(this)); }
bool camera::enemy_near_leader()
{
    bool r = false;
    cam_run(F_ENEMY_NEAR_LEADER, this, NULL, 1, [&](unsigned char *o) { o[0] = rs_camera_enemy_near_leader(this); },
            [&](unsigned char *o) { o[0] = r = cpp_camera_enemy_near_leader(this); });
    return r;
}
void camera::set_follow_flags(bool a, bool b) { CAM_VOID(F_SET_FOLLOW_FLAGS, this, NULL, rs_camera_set_follow_flags(this, a, b), cpp_camera_set_follow_flags(this, a, b)); }
void camera::resume_follow() { CAM_VOID(F_RESUME_FOLLOW, this, NULL, rs_camera_resume_follow(this), cpp_camera_resume_follow(this)); }
void camera::push_state() { CAM_VOID(F_PUSH_STATE, this, NULL, rs_camera_push_state(this), cpp_camera_push_state(this)); }
void camera::pop_state() { CAM_VOID(F_POP_STATE, this, NULL, rs_camera_pop_state(this), cpp_camera_pop_state(this)); }
void camera::end_sequence(bool restore) { CAM_VOID(F_END_SEQUENCE, this, NULL, rs_camera_end_sequence(this, restore), cpp_camera_end_sequence(this, restore)); }
void camera::set_view_params(float d, float e, float z, float lh, float eo)
{
    CAM_VOID(F_SET_VIEW_PARAMS, this, NULL, rs_camera_set_view_params(this, d, e, z, lh, eo), cpp_camera_set_view_params(this, d, e, z, lh, eo));
}
void camera::set_default_view_params(float d, float e, float z, float lh, float eo)
{
    CAM_VOID(F_SET_DEFAULT_VIEW_PARAMS, this, NULL, rs_camera_set_default_view_params(this, d, e, z, lh, eo),
             cpp_camera_set_default_view_params(this, d, e, z, lh, eo));
}
void camera::sync_yaw_to_target() { CAM_VOID(F_SYNC_YAW_TO_TARGET, this, NULL, rs_camera_sync_yaw_to_target(this), cpp_camera_sync_yaw_to_target(this)); }
void camera::set_mode(int m) { CAM_VOID(F_SET_MODE, this, NULL, rs_camera_set_mode(this, m), cpp_camera_set_mode(this, m)); }
bool camera::cycle_mode()
{
    bool r = false;
    cam_run(F_CYCLE_MODE, this, NULL, 1, [&](unsigned char *o) { o[0] = rs_camera_cycle_mode(this); },
            [&](unsigned char *o) { o[0] = r = cpp_camera_cycle_mode(this); });
    return r;
}
void camera::set_sequence_transform(vector3 *origin, matrix3 *orient)
{
    CAM_VOID(F_SET_SEQUENCE_TRANSFORM, this, NULL, rs_camera_set_sequence_transform(this, origin, orient),
             cpp_camera_set_sequence_transform(this, origin, orient));
}

#endif // RUST_CAMERA_CHECK

#endif // RUST_CAMERA
