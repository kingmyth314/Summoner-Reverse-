// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module character_instance
// (vsdk/character_instance.cpp, the animation instances) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_CHARACTER_INSTANCE. Not original code. Notes: src/rust/notes/character_instance.md.
//
// With RUST_CHARACTER_INSTANCE the unit's 49 ported functions keep their C++ bodies as members cpp_<name> of
// character_instance_ci_cpp (free functions: cpp_<name>), see engine/rust/character_instance_rust.h. This file defines
// the public names.
//
// --rust: each public name forwards to the Rust export rs_ci_<name> (src/rust/pathfinding/src/character_instance.rs).
//
// --rust-check: an outermost call of a compared function saves what it can write (the snapshot: the instance, and for
// the functions that reach the anim state or the bone matrices also its four heap buffers: times[100], weights[100],
// the bone cache and the skinning matrices, per bone of the current mesh; plus the out-parameters), runs the Rust,
// writes the saved state back, runs the C++ (the game goes on with the C++ state and result), and compares results and
// state (floats by bits, NaNs equal). Bone poses and anim times are compared that way, which the state trace does not
// see. A call made while a comparison runs goes to the C++ body (the depth guard). Trace-only (the C++ alone):
// free_buffers and alloc_buffers (heap), reset_anims when it allocates, page_in_textures (textures), report_memory
// (the memory report file), ca_system_init / ca_system_close (the engine's character pools).
//
// Sampling ([Debug] RustCharacterInstanceCheckEvery=N, default 1): with N > 1 only every Nth outermost call of each
// function is compared; the others run the C++ alone (their nested calls of the unit's public names then compare on
// their own). Read at the first frame.
//
// No ported function draws random numbers; the shims below write only their out-parameters (or print / report), so a
// comparison changes nothing outside the snapshot. The counters, the report, the depth guard and the difference text
// are the shared ones (engine/rust/rust_glue.h).
#if defined(RUST_CHARACTER_INSTANCE) && !defined(RUST_CHARACTER_INSTANCE_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/character_instance.rs)

#include <string.h>
#include <stdio.h>
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "engine/rust/character_instance_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// ---- The shims: the Rust's way to the C++ of other units -------------------------------------------------------------

extern "C" {
#ifndef RUST_CHARACTER_INSTANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ci_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t) { quaternion_slerp(out, a, b, t); }
void rs_cb_ci_m43_set(matrix43 *m, const quaternion *q, const vector3 *p) { m->set(*q, *p); }
#endif
void rs_cb_ci_m43_mul(matrix43 *out, const matrix43 *a, const matrix43 *b) { *out = *a * *b; }
#ifndef RUST_CHARACTER_INSTANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ci_m43_get_rotation(const matrix43 *m, matrix *out) { m->get_rotation(out); }
#endif
void rs_cb_ci_m43_inverse(const matrix43 *m)
{
    matrix43 r = m->inverse();   // dropped, as in get_bone_bind_inverse
    (void)r;
}
#ifndef RUST_CHARACTER_INSTANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ci_mat_extract_angles(const matrix *m, float *p, float *b, float *h) { m->extract_angles(p, b, h); }
#endif
void rs_cb_ci_mat_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }
#ifndef RUST_CHARACTER_INSTANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_ci_v3_is_valid(const vector3 *v) { return v->is_valid(); }
void rs_cb_ci_v3_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
#endif
void rs_cb_ci_track_rotation(anim_track *t, int time, quaternion *out) { *out = t->get_rotation(time, 0); }
void rs_cb_ci_track_position(anim_track *t, int time, vector3 *out) { *out = t->get_position(time); }
void rs_cb_ci_skel_root_velocity(skeleton *s, vector3 *out) { *out = s->get_root_velocity(); }
void rs_cb_ci_print_bad_bone(const ca_character *ch) { printf("CHAR INST : %s\n", ch->name); }
void rs_cb_ci_null_anim(const ca_character *ch, int i)
{
    sprintf(string_buffer, "Character has NULL anim: %s (%d)\n", ch->name, i);
    VSDK_ERROR("D:\\projects\\Summoner\\pccode\\vsdk\\ca\\character_instance.cpp", 1435, string_buffer);
}
#ifndef RUST_CHARACTER_INSTANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ci_page_in(int bm) { gr_page_in(bm, 0); }
void rs_cb_ci_progress() { progress_update(0); }
#endif
void rs_cb_ci_mem_indent() { mem_report_indent(); }
void rs_cb_ci_mem_unindent() { mem_report_unindent(); }
int rs_cb_ci_mem_is_verbose() { return mem_report_is_verbose(); }
void rs_cb_ci_mem_line_empty(const char *label) { mem_report_line(label, ""); }
void rs_cb_ci_mem_line_int(const char *label, int value) { mem_report_line(label, "%d", value); }
#ifndef RUST_CHARACTER_INSTANCE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ci_ca_init(int arg) { ca_init(arg); }
void rs_cb_ci_ca_init_globals() { ca_init_globals_2ee4598(); }
void rs_cb_ci_ca_close() { ca_close(); }
void rs_cb_ci_ca_close_globals() { ca_close_globals_544a40(); }
#endif
// The unit's own allocations, as its new / delete expressions (scalar delete of the arrays, as the original).
ci_bone_matrix *rs_cb_ci_new_bone_cache(int n) { return new ci_bone_matrix[n]; }
matrix43 *rs_cb_ci_new_m43(int n) { return new matrix43[n]; }
int *rs_cb_ci_new_ints(int n) { return new int[n]; }
float *rs_cb_ci_new_floats(int n) { return new float[n]; }
void rs_cb_ci_delete_ints(int *p) { delete p; }
void rs_cb_ci_delete_floats(float *p) { delete p; }
void rs_cb_ci_delete_bone_cache(ci_bone_matrix *p) { delete p; }
void rs_cb_ci_delete_m43(matrix43 *p) { delete p; }
}

// ---- The function table (the order of rs_character_instance_counters) ---------------------------------------------

enum {
    F_FREE_BUFFERS, F_ALLOC_BUFFERS, F_RESET_ANIMS, F_REWIND_ANIM, F_BLEND_BONE_KEYS, F_BUILD_BONE_MATRICES,
    F_BLEND_WEIGHT, F_ADVANCE_ANIM_TIME, F_INCREMENT_TICK, F_GET_ACTIVE_ANIMS, F_SETUP_MATRICES, F_SETUP_MATRICES_B,
    F_NOOP_1ARG, F_NOOP_2ARG, F_PROCESS, F_GET_ROOT_VELOCITY, F_GET_MOTION_DELTA, F_GET_ROOT_OFFSET,
    F_SUM_ROOT_VELOCITY, F_TAKE_TURN_DELTA, F_GET_TAG_POS, F_GET_BOUNDING_SPHERE, F_GET_BONE_BIND_INVERSE,
    F_SYSTEM_INIT_STUB, F_SYSTEM_CLOSE_STUB, F_SET_STATE_WEIGHT, F_START_ANIM, F_SET_ANIM_SPEED, F_GET_SET_TIME,
    F_GET_ANIM_TIME_LEFT, F_GET_ANIM_ELAPSED, F_GET_ANIM_LENGTH, F_CLEAR_STATE_ANIMS, F_CLEAR_ACTION_ANIMS,
    F_STOP_ANIM, F_GET_ANIM_ROOT_VELOCITY, F_GET_ANIM_ROOT_SPEED, F_ANIM_TRIGGER_HIT, F_PAGE_IN_TEXTURES,
    F_STUB_RET30, F_SET_POS, F_COMPUTE_BONE_MATRIX, F_GET_BONE_WORLD_TRANSFORM, F_GET_BONE_TRANSFORM,
    F_REPORT_MEMORY, F_SYSTEM_INIT, F_SYSTEM_CLOSE, F_SET_TINT, F_IMAX, F_COUNT
};
static_assert(F_COUNT == RS_CI_FN_COUNT, "rust_character_instance: function table");
enum { E_BLEND_INDEX = F_COUNT, E_UNSET_QUAT, E_ANIM_RANGE };
static const char *const fn_names[F_COUNT] = {
    "free_buffers", "alloc_buffers", "reset_anims", "rewind_anim", "blend_bone_keys", "build_bone_matrices",
    "skeleton_get_bone_blend_weight", "advance_anim_time", "increment_tick", "get_active_anims", "setup_matrices",
    "setup_matrices_b", "ca_noop_1arg", "ca_noop_2arg", "process", "get_root_velocity", "get_motion_delta",
    "get_root_offset", "sum_root_velocity", "take_turn_delta", "get_tag_pos", "get_bounding_sphere",
    "get_bone_bind_inverse", "ca_system_init_stub", "ca_system_close_stub", "set_state_weight", "start_anim",
    "set_anim_speed", "get_set_time", "get_anim_time_left", "get_anim_elapsed", "get_anim_length",
    "clear_state_anims", "clear_action_anims", "stop_anim", "get_anim_root_velocity", "get_anim_root_speed",
    "anim_trigger_hit", "page_in_textures", "ca_stub_ret30_51b380", "set_pos", "compute_bone_matrix",
    "get_bone_world_transform", "get_bone_transform", "report_memory", "ca_system_init", "ca_system_close", "set_tint",
    "imax",
};
// 1 = compared in check mode, 0 = trace-only.
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1,
};

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "character_instance", F_COUNT, fn_names, rs_character_instance_counters, fn_checked);
#ifdef RUST_CHARACTER_INSTANCE_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static int check_every = 1;   // [Debug] RustCharacterInstanceCheckEvery (check mode)

unsigned long long rust_character_instance_differences() { return rg_total_diffs(&M); }
void rust_character_instance_function_counts(int f, unsigned long long *rust, unsigned long long *cpp,
                                             unsigned long long *checks, unsigned long long *diffs)
{
    *rust = rs_character_instance_counters[f];
    *cpp = f < F_COUNT ? cpp_calls[f] : 0;
    *checks = f < F_COUNT ? fn_checks[f] : 0;
    *diffs = f < F_COUNT ? fn_diffs[f] : 0;
}
const char *rust_character_instance_function_name(int f) { return f >= 0 && f < F_COUNT ? fn_names[f] : "?"; }

// ---- The counters' report (both modes) --------------------------------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[200];
    snprintf(extra, sizeof extra,
             "; events (Rust): blend index outside the array %llu, bone set from the never-written quaternion %llu, "
             "anim index outside 0..num_anims %llu%s",
             rs_character_instance_counters[E_BLEND_INDEX], rs_character_instance_counters[E_UNSET_QUAT],
             rs_character_instance_counters[E_ANIM_RANGE], check_build && check_every > 1 ? " (sampled)" : "");
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_character_instance_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build) {
            check_every = exp_ini_int("Debug", "RustCharacterInstanceCheckEvery", 1);
            if (check_every < 1)
                check_every = 1;
            exp_log("rust character_instance: check mode (--rust-check): every %d. outermost call of each of the "
                    "unit's 43 compared functions runs the Rust and the C++ (the C++ result is used); its 6 trace-only "
                    "functions run the C++ alone", check_every);
        } else {
            exp_log("rust character_instance: --rust: the animation instance unit's %d ported functions run in Rust",
                    F_COUNT);
        }
        break;
    case 2:
        report("5 s");
        break;
    }
}
#else
void rust_character_instance_frame() {}
#endif // FIXED_BUILD

void rust_character_instance_level_loaded() {}

#define CPP(p) RG_CPP_REF(character_instance_ci_cpp, p)

#ifndef RUST_CHARACTER_INSTANCE_CHECK

// ---- --rust: the Rust alone ---------------------------------------------------------------------------------------------

void character_instance::free_buffers(int unused) { rs_ci_free_buffers(this, unused); }
void character_instance::alloc_buffers() { rs_ci_alloc_buffers(this); }
void character_instance::reset_anims(bool clear_weights) { rs_ci_reset_anims(this, clear_weights); }
void character_instance::rewind_anim(int anim) { rs_ci_rewind_anim(this, anim); }
void character_instance::blend_bone_keys(matrix43 *out, quaternion *rots, vector3 *positions, float *weights, int count)
{
    rs_ci_blend_bone_keys(this, out, rots, positions, weights, count);
}
matrix43 character_instance::build_bone_matrices(int bone, int count, ubyte *anims)
{
    matrix43 r;
    rs_ci_build_bone_matrices(this, &r, bone, count, anims);
    return r;
}
float skeleton_get_bone_blend_weight(skeleton *s, int bone, int time) { return rs_ci_skeleton_get_bone_blend_weight(s, bone, time); }
void character_instance::advance_anim_time(int anim, int dt) { rs_ci_advance_anim_time(this, anim, dt); }
void character_instance::increment_tick(int dt) { rs_ci_increment_tick(this, dt); }
int character_instance::get_active_anims(character_instance *ci, ubyte *out) { return rs_ci_get_active_anims(ci, out); }
void character_instance::setup_matrices() { rs_ci_setup_matrices(this); }
void character_instance::setup_matrices_b() { rs_ci_setup_matrices_b(this); }
void character_instance::ca_noop_1arg(float frametime) { rs_ci_ca_noop_1arg(this, frametime); }
void character_instance::ca_noop_2arg(int a, int b) { rs_ci_ca_noop_2arg(this, a, b); }
void character_instance::process(float frametime, bool is_culled, int new_lod) { rs_ci_process(this, frametime, is_culled, new_lod); }
const vector3 &character_instance::get_root_velocity() { return *rs_ci_get_root_velocity(this); }
vector3 character_instance::get_motion_delta(float dt)
{
    vector3 r;
    rs_ci_get_motion_delta(this, &r, dt);
    return r;
}
vector3 character_instance::get_root_offset(float unused)
{
    vector3 r;
    rs_ci_get_root_offset(this, &r, unused);
    return r;
}
vector3 character_instance::sum_root_velocity()
{
    vector3 r;
    rs_ci_sum_root_velocity(this, &r);
    return r;
}
quaternion character_instance::take_turn_delta(float unused)
{
    quaternion r;
    rs_ci_take_turn_delta(this, &r, unused);
    return r;
}
void character_instance::get_tag_pos(vector3 *out, int *value, int bone) { rs_ci_get_tag_pos(this, out, value, bone); }
void character_instance::get_bounding_sphere(vector3 *center, float *radius) { rs_ci_get_bounding_sphere(this, center, radius); }
void character_instance::get_bone_bind_inverse(int unused1, int unused2, vector3 *pos, matrix43 *m, int bone)
{
    rs_ci_get_bone_bind_inverse(this, unused1, unused2, pos, m, bone);
}
void ca_system_init_stub() { rs_ci_ca_system_init_stub(); }
void ca_system_close_stub() { rs_ci_ca_system_close_stub(); }
void character_instance::set_state_weight(int anim, float weight) { rs_ci_set_state_weight(this, anim, weight); }
void character_instance::start_anim(int anim, float weight, bool held, float speed) { rs_ci_start_anim(this, anim, weight, held, speed); }
void character_instance::set_anim_speed(int anim, float scale) { rs_ci_set_anim_speed(this, anim, scale); }
void character_instance::get_set_time(float *value, bool set) { rs_ci_get_set_time(this, value, set); }
float character_instance::get_anim_time_left(int anim) { return rs_ci_get_anim_time_left(this, anim); }
float character_instance::get_anim_elapsed(int anim) { return rs_ci_get_anim_elapsed(this, anim); }
float character_instance::get_anim_length(int anim) { return rs_ci_get_anim_length(this, anim); }
void character_instance::clear_state_anims() { rs_ci_clear_state_anims(this); }
void character_instance::clear_action_anims() { rs_ci_clear_action_anims(this); }
void character_instance::stop_anim(int anim) { rs_ci_stop_anim(this, anim); }
void character_instance::get_anim_root_velocity(int anim, vector3 *out) { rs_ci_get_anim_root_velocity(this, anim, out); }
float character_instance::get_anim_root_speed(int anim) { return rs_ci_get_anim_root_speed(this, anim); }
bool character_instance::anim_trigger_hit(const char *name) { return rs_ci_anim_trigger_hit(this, name); }
void character_instance::page_in_textures() { rs_ci_page_in_textures(this); }
void character_instance::ca_stub_ret30_51b380(matrix43 m) { rs_ci_ca_stub_ret30(this, &m); }
void character_instance::set_pos(const vector3 *v) { rs_ci_set_pos(this, v); }
matrix43 character_instance::compute_bone_matrix(int bone)
{
    matrix43 r;
    rs_ci_compute_bone_matrix(this, &r, bone);
    return r;
}
void character_instance::get_bone_world_transform(int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                                  vector3 *out_pos)
{
    rs_ci_get_bone_world_transform(this, bone, inst_orient, inst_pos, out_orient, out_pos);
}
void character_instance::get_bone_transform(vector3 *out_pos, matrix *out_orient, int bone)
{
    rs_ci_get_bone_transform(this, out_pos, out_orient, bone);
}
int character_instance::report_memory() { return rs_ci_report_memory(this); }
void ca_system_init(int arg) { rs_ci_ca_system_init(arg); }
void ca_system_close() { rs_ci_ca_system_close(); }
void character_instance::set_tint(ubyte r, ubyte g, ubyte b) { rs_ci_set_tint(this, r, g, b); }
int imax(int a, int b) { return rs_ci_imax(a, b); }

#else // RUST_CHARACTER_INSTANCE_CHECK

// ---- --rust-check: both sides ---------------------------------------------------------------------------------------------

static rg_snapshot snap;
static unsigned long long seen[F_COUNT];

// True when this call is compared (outermost, and in the sample); otherwise the caller runs the C++ alone (counted).
static bool compare_now(int f)
{
    if (M.depth) {
        M.cpp[f]++;
        return false;
    }
    if (check_every > 1 && (seen[f]++ % (unsigned long long)check_every) != 0) {
        M.cpp[f]++;
        return false;
    }
    return true;
}
static int bones_of(const character_instance *ci)
{
    if (!ci->character || !ci->character->mesh || !ci->character->mesh->skin)
        return 0;
    return ci->character->mesh->skin->num_bones;
}
static void snap_inst(character_instance *ci) { rg_snap_add(&snap, "instance", ci, sizeof *ci); }
// The instance and its heap buffers (the anim state and the bone matrices).
static void snap_full(character_instance *ci)
{
    snap_inst(ci);
    rg_snap_add(&snap, "times", ci->times, CI_MAX_ANIMS * sizeof(int));
    rg_snap_add(&snap, "weights", ci->weights, CI_MAX_ANIMS * sizeof(float));
    int nb = bones_of(ci);
    if (nb > 0) {
        rg_snap_add(&snap, "bone_cache", ci->bone_cache, (size_t)nb * sizeof(ci_bone_matrix));
        rg_snap_add(&snap, "skin_matrices", ci->skin_matrices, (size_t)nb * sizeof(matrix43));
    }
}
#define BEGIN(F)                                                                                                       \
    rg_check k;                                                                                                        \
    rg_begin(&k, &M, F);                                                                                               \
    rg_snap_clear(&snap)
#define SAVE() rg_snap_save(&snap)
#define MID(F)                                                                                                         \
    do {                                                                                                               \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
    } while (0)
#define END()                                                                                                          \
    do {                                                                                                               \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
    } while (0)
#define CK_M43(what, a, b) rg_ck_floats(&k, what, (const float *)&(a), (const float *)&(b), 12)
#define CK_V3(what, a, b) rg_ck_floats(&k, what, (const float *)&(a), (const float *)&(b), 3)
#define CK_Q(what, a, b) rg_ck_floats(&k, what, (const float *)&(a), (const float *)&(b), 4)

// A void member compared over the whole state: FULL_VOID(F, rs_call, cpp_call).
#define FULL_VOID(F, rs_call, cpp_call)                                                                                \
    do {                                                                                                               \
        if (!compare_now(F)) {                                                                                         \
            cpp_call;                                                                                                  \
            return;                                                                                                    \
        }                                                                                                              \
        BEGIN(F);                                                                                                      \
        snap_full(this);                                                                                               \
        SAVE();                                                                                                        \
        rs_call;                                                                                                       \
        MID(F);                                                                                                        \
        cpp_call;                                                                                                      \
        END();                                                                                                         \
    } while (0)

void character_instance::free_buffers(int unused) { RG_TRACE_ONLY(&M, F_FREE_BUFFERS, CPP(this)->cpp_free_buffers(unused)); }
void character_instance::alloc_buffers() { RG_TRACE_ONLY(&M, F_ALLOC_BUFFERS, CPP(this)->cpp_alloc_buffers()); }
void character_instance::reset_anims(bool clear_weights)
{
    if (!weights)   // it allocates: trace-only
        RG_TRACE_ONLY(&M, F_RESET_ANIMS, CPP(this)->cpp_reset_anims(clear_weights));
    FULL_VOID(F_RESET_ANIMS, rs_ci_reset_anims(this, clear_weights), CPP(this)->cpp_reset_anims(clear_weights));
}
void character_instance::rewind_anim(int anim)
{
    FULL_VOID(F_REWIND_ANIM, rs_ci_rewind_anim(this, anim), CPP(this)->cpp_rewind_anim(anim));
}
void character_instance::blend_bone_keys(matrix43 *out, quaternion *rots, vector3 *positions, float *weights, int count)
{
    if (!compare_now(F_BLEND_BONE_KEYS)) {
        CPP(this)->cpp_blend_bone_keys(out, rots, positions, weights, count);
        return;
    }
    BEGIN(F_BLEND_BONE_KEYS);
    snap_inst(this);
    rg_snap_add(&snap, "out", out, sizeof *out);
    SAVE();
    rs_ci_blend_bone_keys(this, out, rots, positions, weights, count);
    MID(F_BLEND_BONE_KEYS);
    CPP(this)->cpp_blend_bone_keys(out, rots, positions, weights, count);
    END();
}
matrix43 character_instance::build_bone_matrices(int bone, int count, ubyte *anims)
{
    if (!compare_now(F_BUILD_BONE_MATRICES))
        return CPP(this)->cpp_build_bone_matrices(bone, count, anims);
    BEGIN(F_BUILD_BONE_MATRICES);
    snap_full(this);
    SAVE();
    matrix43 r;
    rs_ci_build_bone_matrices(this, &r, bone, count, anims);
    MID(F_BUILD_BONE_MATRICES);
    matrix43 c = CPP(this)->cpp_build_bone_matrices(bone, count, anims);
    CK_M43("result", r, c);
    END();
    return c;
}
float skeleton_get_bone_blend_weight(skeleton *s, int bone, int time)
{
    if (!compare_now(F_BLEND_WEIGHT))
        return cpp_skeleton_get_bone_blend_weight(s, bone, time);
    BEGIN(F_BLEND_WEIGHT);
    SAVE();
    float r = rs_ci_skeleton_get_bone_blend_weight(s, bone, time);
    MID(F_BLEND_WEIGHT);
    float c = cpp_skeleton_get_bone_blend_weight(s, bone, time);
    rg_ck_f(&k, "result", r, c);
    END();
    return c;
}
void character_instance::advance_anim_time(int anim, int dt)
{
    FULL_VOID(F_ADVANCE_ANIM_TIME, rs_ci_advance_anim_time(this, anim, dt), CPP(this)->cpp_advance_anim_time(anim, dt));
}
void character_instance::increment_tick(int dt)
{
    FULL_VOID(F_INCREMENT_TICK, rs_ci_increment_tick(this, dt), CPP(this)->cpp_increment_tick(dt));
}
int character_instance::get_active_anims(character_instance *ci, ubyte *out)
{
    if (!compare_now(F_GET_ACTIVE_ANIMS))
        return character_instance_ci_cpp::cpp_get_active_anims(CPP(ci), out);
    BEGIN(F_GET_ACTIVE_ANIMS);
    rg_snap_add(&snap, "out", out, CI_MAX_ACTIVE);
    SAVE();
    int r = rs_ci_get_active_anims(ci, out);
    MID(F_GET_ACTIVE_ANIMS);
    int c = character_instance_ci_cpp::cpp_get_active_anims(CPP(ci), out);
    rg_ck_i(&k, "result", r, c);
    END();
    return c;
}
void character_instance::setup_matrices()
{
    FULL_VOID(F_SETUP_MATRICES, rs_ci_setup_matrices(this), CPP(this)->cpp_setup_matrices());
}
void character_instance::setup_matrices_b()
{
    FULL_VOID(F_SETUP_MATRICES_B, rs_ci_setup_matrices_b(this), CPP(this)->cpp_setup_matrices_b());
}
void character_instance::ca_noop_1arg(float frametime)
{
    FULL_VOID(F_NOOP_1ARG, rs_ci_ca_noop_1arg(this, frametime), CPP(this)->cpp_ca_noop_1arg(frametime));
}
void character_instance::ca_noop_2arg(int a, int b)
{
    FULL_VOID(F_NOOP_2ARG, rs_ci_ca_noop_2arg(this, a, b), CPP(this)->cpp_ca_noop_2arg(a, b));
}
void character_instance::process(float frametime, bool is_culled, int new_lod)
{
    FULL_VOID(F_PROCESS, rs_ci_process(this, frametime, is_culled, new_lod), CPP(this)->cpp_process(frametime, is_culled, new_lod));
}
const vector3 &character_instance::get_root_velocity()
{
    if (!compare_now(F_GET_ROOT_VELOCITY))
        return CPP(this)->get_root_velocity();
    BEGIN(F_GET_ROOT_VELOCITY);
    snap_inst(this);
    SAVE();
    const vector3 *r = rs_ci_get_root_velocity(this);
    MID(F_GET_ROOT_VELOCITY);
    const vector3 &c = CPP(this)->get_root_velocity();
    rg_ck_p(&k, "result", r, &c);
    END();
    return c;
}
vector3 character_instance::get_motion_delta(float dt)
{
    if (!compare_now(F_GET_MOTION_DELTA))
        return CPP(this)->cpp_get_motion_delta(dt);
    BEGIN(F_GET_MOTION_DELTA);
    snap_inst(this);
    SAVE();
    vector3 r;
    rs_ci_get_motion_delta(this, &r, dt);
    MID(F_GET_MOTION_DELTA);
    vector3 c = CPP(this)->cpp_get_motion_delta(dt);
    CK_V3("result", r, c);
    END();
    return c;
}
vector3 character_instance::get_root_offset(float unused)
{
    if (!compare_now(F_GET_ROOT_OFFSET))
        return CPP(this)->cpp_get_root_offset(unused);
    BEGIN(F_GET_ROOT_OFFSET);
    snap_inst(this);
    SAVE();
    vector3 r;
    rs_ci_get_root_offset(this, &r, unused);
    MID(F_GET_ROOT_OFFSET);
    vector3 c = CPP(this)->cpp_get_root_offset(unused);
    CK_V3("result", r, c);
    END();
    return c;
}
vector3 character_instance::sum_root_velocity()
{
    if (!compare_now(F_SUM_ROOT_VELOCITY))
        return CPP(this)->cpp_sum_root_velocity();
    BEGIN(F_SUM_ROOT_VELOCITY);
    snap_inst(this);
    SAVE();
    vector3 r;
    rs_ci_sum_root_velocity(this, &r);
    MID(F_SUM_ROOT_VELOCITY);
    vector3 c = CPP(this)->cpp_sum_root_velocity();
    CK_V3("result", r, c);
    END();
    return c;
}
quaternion character_instance::take_turn_delta(float unused)
{
    if (!compare_now(F_TAKE_TURN_DELTA))
        return CPP(this)->cpp_take_turn_delta(unused);
    BEGIN(F_TAKE_TURN_DELTA);
    snap_inst(this);
    SAVE();
    quaternion r;
    rs_ci_take_turn_delta(this, &r, unused);
    MID(F_TAKE_TURN_DELTA);
    quaternion c = CPP(this)->cpp_take_turn_delta(unused);
    CK_Q("result", r, c);
    END();
    return c;
}
void character_instance::get_tag_pos(vector3 *out, int *value, int bone)
{
    if (!compare_now(F_GET_TAG_POS)) {
        CPP(this)->cpp_get_tag_pos(out, value, bone);
        return;
    }
    BEGIN(F_GET_TAG_POS);
    snap_inst(this);
    rg_snap_add(&snap, "out", out, sizeof *out);
    rg_snap_add(&snap, "value", value, sizeof *value);
    SAVE();
    rs_ci_get_tag_pos(this, out, value, bone);
    MID(F_GET_TAG_POS);
    CPP(this)->cpp_get_tag_pos(out, value, bone);
    END();
}
void character_instance::get_bounding_sphere(vector3 *center, float *radius)
{
    if (!compare_now(F_GET_BOUNDING_SPHERE)) {
        CPP(this)->cpp_get_bounding_sphere(center, radius);
        return;
    }
    BEGIN(F_GET_BOUNDING_SPHERE);
    snap_inst(this);
    rg_snap_add(&snap, "center", center, sizeof *center);
    rg_snap_add(&snap, "radius", radius, sizeof *radius);
    SAVE();
    rs_ci_get_bounding_sphere(this, center, radius);
    MID(F_GET_BOUNDING_SPHERE);
    CPP(this)->cpp_get_bounding_sphere(center, radius);
    END();
}
void character_instance::get_bone_bind_inverse(int unused1, int unused2, vector3 *pos, matrix43 *m, int bone)
{
    if (!compare_now(F_GET_BONE_BIND_INVERSE)) {
        CPP(this)->cpp_get_bone_bind_inverse(unused1, unused2, pos, m, bone);
        return;
    }
    BEGIN(F_GET_BONE_BIND_INVERSE);
    snap_inst(this);
    rg_snap_add(&snap, "pos", pos, sizeof *pos);
    rg_snap_add(&snap, "m", m, sizeof *m);
    SAVE();
    rs_ci_get_bone_bind_inverse(this, unused1, unused2, pos, m, bone);
    MID(F_GET_BONE_BIND_INVERSE);
    CPP(this)->cpp_get_bone_bind_inverse(unused1, unused2, pos, m, bone);
    END();
}
void ca_system_init_stub()
{
    if (!compare_now(F_SYSTEM_INIT_STUB)) {
        cpp_ca_system_init_stub();
        return;
    }
    BEGIN(F_SYSTEM_INIT_STUB);
    RG_SNAP_VAR(&snap, High_lod);   // nothing to write: the unit's globals, so a changed body would show
    RG_SNAP_VAR(&snap, ci_root_to_position);
    SAVE();
    rs_ci_ca_system_init_stub();
    MID(F_SYSTEM_INIT_STUB);
    cpp_ca_system_init_stub();
    END();
}
void ca_system_close_stub()
{
    if (!compare_now(F_SYSTEM_CLOSE_STUB)) {
        cpp_ca_system_close_stub();
        return;
    }
    BEGIN(F_SYSTEM_CLOSE_STUB);
    RG_SNAP_VAR(&snap, High_lod);   // nothing to write: the unit's globals, so a changed body would show
    RG_SNAP_VAR(&snap, ci_root_to_position);
    SAVE();
    rs_ci_ca_system_close_stub();
    MID(F_SYSTEM_CLOSE_STUB);
    cpp_ca_system_close_stub();
    END();
}
void character_instance::set_state_weight(int anim, float weight)
{
    FULL_VOID(F_SET_STATE_WEIGHT, rs_ci_set_state_weight(this, anim, weight), CPP(this)->cpp_set_state_weight(anim, weight));
}
void character_instance::start_anim(int anim, float weight, bool held, float speed)
{
    FULL_VOID(F_START_ANIM, rs_ci_start_anim(this, anim, weight, held, speed), CPP(this)->cpp_start_anim(anim, weight, held, speed));
}
void character_instance::set_anim_speed(int anim, float scale)
{
    FULL_VOID(F_SET_ANIM_SPEED, rs_ci_set_anim_speed(this, anim, scale), CPP(this)->cpp_set_anim_speed(anim, scale));
}
void character_instance::get_set_time(float *value, bool set)
{
    if (!compare_now(F_GET_SET_TIME)) {
        CPP(this)->cpp_get_set_time(value, set);
        return;
    }
    BEGIN(F_GET_SET_TIME);
    snap_inst(this);
    rg_snap_add(&snap, "value", value, sizeof *value);
    SAVE();
    rs_ci_get_set_time(this, value, set);
    MID(F_GET_SET_TIME);
    CPP(this)->cpp_get_set_time(value, set);
    END();
}
// A float query of one anim that writes nothing.
#define FLOAT_QUERY(F, rs_fn, cpp_fn)                                                                                  \
    do {                                                                                                               \
        if (!compare_now(F))                                                                                           \
            return CPP(this)->cpp_fn(anim);                                                                            \
        BEGIN(F);                                                                                                      \
        snap_inst(this);                                                                                               \
        SAVE();                                                                                                        \
        float r = rs_fn(this, anim);                                                                                   \
        MID(F);                                                                                                        \
        float c = CPP(this)->cpp_fn(anim);                                                                             \
        rg_ck_f(&k, "result", r, c);                                                                                   \
        END();                                                                                                         \
        return c;                                                                                                      \
    } while (0)
float character_instance::get_anim_time_left(int anim) { FLOAT_QUERY(F_GET_ANIM_TIME_LEFT, rs_ci_get_anim_time_left, cpp_get_anim_time_left); }
float character_instance::get_anim_elapsed(int anim) { FLOAT_QUERY(F_GET_ANIM_ELAPSED, rs_ci_get_anim_elapsed, cpp_get_anim_elapsed); }
float character_instance::get_anim_length(int anim) { FLOAT_QUERY(F_GET_ANIM_LENGTH, rs_ci_get_anim_length, cpp_get_anim_length); }
float character_instance::get_anim_root_speed(int anim) { FLOAT_QUERY(F_GET_ANIM_ROOT_SPEED, rs_ci_get_anim_root_speed, cpp_get_anim_root_speed); }
void character_instance::clear_state_anims()
{
    FULL_VOID(F_CLEAR_STATE_ANIMS, rs_ci_clear_state_anims(this), CPP(this)->cpp_clear_state_anims());
}
void character_instance::clear_action_anims()
{
    FULL_VOID(F_CLEAR_ACTION_ANIMS, rs_ci_clear_action_anims(this), CPP(this)->cpp_clear_action_anims());
}
void character_instance::stop_anim(int anim)
{
    FULL_VOID(F_STOP_ANIM, rs_ci_stop_anim(this, anim), CPP(this)->cpp_stop_anim(anim));
}
void character_instance::get_anim_root_velocity(int anim, vector3 *out)
{
    if (!compare_now(F_GET_ANIM_ROOT_VELOCITY)) {
        CPP(this)->cpp_get_anim_root_velocity(anim, out);
        return;
    }
    BEGIN(F_GET_ANIM_ROOT_VELOCITY);
    snap_inst(this);
    rg_snap_add(&snap, "out", out, sizeof *out);
    SAVE();
    rs_ci_get_anim_root_velocity(this, anim, out);
    MID(F_GET_ANIM_ROOT_VELOCITY);
    CPP(this)->cpp_get_anim_root_velocity(anim, out);
    END();
}
bool character_instance::anim_trigger_hit(const char *name)
{
    if (!compare_now(F_ANIM_TRIGGER_HIT))
        return CPP(this)->cpp_anim_trigger_hit(name);
    BEGIN(F_ANIM_TRIGGER_HIT);
    snap_inst(this);
    SAVE();
    bool r = rs_ci_anim_trigger_hit(this, name);
    MID(F_ANIM_TRIGGER_HIT);
    bool c = CPP(this)->cpp_anim_trigger_hit(name);
    rg_ck_i(&k, "result", r, c);
    END();
    return c;
}
void character_instance::page_in_textures() { RG_TRACE_ONLY(&M, F_PAGE_IN_TEXTURES, CPP(this)->cpp_page_in_textures()); }
void character_instance::ca_stub_ret30_51b380(matrix43 m)
{
    FULL_VOID(F_STUB_RET30, rs_ci_ca_stub_ret30(this, &m), CPP(this)->cpp_ca_stub_ret30_51b380(m));
}
void character_instance::set_pos(const vector3 *v)
{
    if (!compare_now(F_SET_POS)) {
        CPP(this)->cpp_set_pos(v);
        return;
    }
    BEGIN(F_SET_POS);
    snap_inst(this);
    SAVE();
    rs_ci_set_pos(this, v);
    MID(F_SET_POS);
    CPP(this)->cpp_set_pos(v);
    END();
}
matrix43 character_instance::compute_bone_matrix(int bone)
{
    if (!compare_now(F_COMPUTE_BONE_MATRIX))
        return CPP(this)->cpp_compute_bone_matrix(bone);
    BEGIN(F_COMPUTE_BONE_MATRIX);
    snap_full(this);
    SAVE();
    matrix43 r;
    rs_ci_compute_bone_matrix(this, &r, bone);
    MID(F_COMPUTE_BONE_MATRIX);
    matrix43 c = CPP(this)->cpp_compute_bone_matrix(bone);
    CK_M43("result", r, c);
    END();
    return c;
}
void character_instance::get_bone_world_transform(int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient,
                                                  vector3 *out_pos)
{
    if (!compare_now(F_GET_BONE_WORLD_TRANSFORM)) {
        CPP(this)->cpp_get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
        return;
    }
    BEGIN(F_GET_BONE_WORLD_TRANSFORM);
    snap_full(this);
    rg_snap_add(&snap, "out_orient", out_orient, sizeof *out_orient);
    rg_snap_add(&snap, "out_pos", out_pos, sizeof *out_pos);
    SAVE();
    rs_ci_get_bone_world_transform(this, bone, inst_orient, inst_pos, out_orient, out_pos);
    MID(F_GET_BONE_WORLD_TRANSFORM);
    CPP(this)->cpp_get_bone_world_transform(bone, inst_orient, inst_pos, out_orient, out_pos);
    END();
}
void character_instance::get_bone_transform(vector3 *out_pos, matrix *out_orient, int bone)
{
    if (!compare_now(F_GET_BONE_TRANSFORM)) {
        CPP(this)->cpp_get_bone_transform(out_pos, out_orient, bone);
        return;
    }
    BEGIN(F_GET_BONE_TRANSFORM);
    snap_full(this);
    rg_snap_add(&snap, "out_pos", out_pos, sizeof *out_pos);
    rg_snap_add(&snap, "out_orient", out_orient, sizeof *out_orient);
    SAVE();
    rs_ci_get_bone_transform(this, out_pos, out_orient, bone);
    MID(F_GET_BONE_TRANSFORM);
    CPP(this)->cpp_get_bone_transform(out_pos, out_orient, bone);
    END();
}
int character_instance::report_memory() { RG_TRACE_ONLY(&M, F_REPORT_MEMORY, CPP(this)->cpp_report_memory()); }
void ca_system_init(int arg) { RG_TRACE_ONLY(&M, F_SYSTEM_INIT, cpp_ca_system_init(arg)); }
void ca_system_close() { RG_TRACE_ONLY(&M, F_SYSTEM_CLOSE, cpp_ca_system_close()); }
void character_instance::set_tint(ubyte r, ubyte g, ubyte b)
{
    if (!compare_now(F_SET_TINT)) {
        CPP(this)->cpp_set_tint(r, g, b);
        return;
    }
    BEGIN(F_SET_TINT);
    snap_inst(this);
    SAVE();
    rs_ci_set_tint(this, r, g, b);
    MID(F_SET_TINT);
    CPP(this)->cpp_set_tint(r, g, b);
    END();
}
int imax(int a, int b)
{
    if (!compare_now(F_IMAX))
        return cpp_imax(a, b);
    BEGIN(F_IMAX);
    SAVE();
    int r = rs_ci_imax(a, b);
    MID(F_IMAX);
    int c = cpp_imax(a, b);
    rg_ck_i(&k, "result", r, c);
    END();
    return c;
}

#endif // RUST_CHARACTER_INSTANCE_CHECK

#endif // RUST_CHARACTER_INSTANCE
