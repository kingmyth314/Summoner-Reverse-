// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module vecquat
// (vsdk/unnamed_vector_0x523f30.cpp, vsdk/unnamed_quaternion_0x5225b0.cpp) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_VECQUAT. Not original code. Notes: src/rust/notes/vecquat.md.
//
// With RUST_VECQUAT the units' 81 ported functions keep their C++ bodies as members of vq_vector2_cpp /
// vq_vector3_cpp / vq_quaternion_cpp / vq_cquat_cpp and as cpp_vq_* free functions (engine/rust/vecquat_rust.h). This
// file defines the public names.
//
// --rust (RUST_VECQUAT): each public name forwards to the Rust export rs_vq_<name> (src/rust/pathfinding, module
// vecquat). A result returned by value comes back through an out pointer; a by-value argument goes by pointer.
//
// --rust-check (RUST_VECQUAT_CHECK as well): a compared call runs both sides on the caller's real objects and returns
// the C++ result. The units write no global; a call writes only `this` and its out-parameters (and draws rand() in
// the four random functions). So:
//   1. the bytes the call can write are saved on the stack (and the rand state, modern/repro_rand.h);
//   2. the Rust runs; its written bytes are kept and the saved ones written back (the rand state too);
//   3. the C++ runs on the same objects (the game goes on with its results);
//   4. results and written bytes are compared: floats by bits, two NaNs counting as equal (their payload depends on
//      an SSE operation's operand order), shorts and ints exactly; and the two sides' rand end states.
// Running both on the real objects keeps every aliasing case (an output that is also an input) the same on both sides.
// Only the outermost call compares: a call made while a comparison of this module runs (a C++ reference body calling
// a public name, as `(*a - *b).length_quick()` does on a temporary of the public type) runs the C++ body alone. The
// depth guard is per thread (thread_local, as the matrix module's): the sound code calls vector3_normalized_dir.
// Nested comparisons of other modules (the matrix shims called from the Rust side) restore what they change.
//
// Sampling ([Debug] RustVecquatCheckEvery=N, default 64; RustVecquatCheckFirst=K, default 2000): these functions run
// hundreds of millions of times per scenario (vector3::rotate about 20 million per 3,600-frame run, reach.md), so
// each function compares its first K outermost calls and then every Nth; the others run the C++ alone and count as
// C++ calls. Read at the first frame.
//
// The counters, the report, the depth guard and the difference text are the shared ones (engine/rust/rust_glue.h).
// The snapshot is this file's own, on the stack (rg_snapshot is a 64 KB static and not per thread).
#if defined(RUST_VECQUAT) && !defined(RUST_VECQUAT_RETIRED)

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <new>
#include <initializer_list>
#include "engine/rust/vecquat_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// ---- The shims: the Rust's way to the C++ of other units -------------------------------------------------------------

#ifndef RUST_VECQUAT_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" float rs_cb_vq_frand() { return frand(); }
extern "C" float rs_cb_vq_frand_range(float lo, float hi) { return frand_range(lo, hi); }
extern "C" void rs_cb_vq_matrix_set_from_forward(matrix *m, const vector3 *fwd) { m->set_from_forward(*fwd); }
extern "C" void rs_cb_vq_matrix_set_from_unit_forward(matrix *m, const vector3 *fwd) { m->set_from_unit_forward(*fwd); }
#endif
extern "C" void rs_cb_vq_matrix_from_angles(matrix *m, float p, float b, float h) { new (m) matrix(p, b, h); }

// ---- The module record --------------------------------------------------------------------------------------------------

#define VQ_NAME(id, name) name,
static const char *const fn_names[VQ_F_COUNT] = { VQ_FUNCTIONS(VQ_NAME) };
#undef VQ_NAME

RG_COUNTERS(VQ_F_COUNT);
// thread_local: the depth guard is per thread (the counters are shared; a lost count would be harmless).
static thread_local rg_module M = { "vecquat", VQ_F_COUNT, fn_names, rs_vecquat_counters, cpp_calls, fn_checks, fn_diffs, NULL, 0 };

unsigned long long rust_vecquat_differences() { return rg_total_diffs(&M); }

#ifdef RUST_VECQUAT_CHECK
static int check_every = 64;                       // [Debug] RustVecquatCheckEvery
static unsigned long long check_first = 2000;      // [Debug] RustVecquatCheckFirst
static const bool check = true;
#else
static const bool check = false;
#endif

static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void vq_report(const char *when)
{
    char extra[160];
#ifdef RUST_VECQUAT_CHECK
    snprintf(extra, sizeof extra, " (the first %llu calls of each function compared, then every %d.); cquat sums wrapped %llu",
             check_first, check_every, rs_vecquat_counters[VQ_EV_CQ_SUM_WRAPPED]);
#else
    snprintf(extra, sizeof extra, "; cquat sums wrapped %llu", rs_vecquat_counters[VQ_EV_CQ_SUM_WRAPPED]);
#endif
    rg_report(&M, &report_fmt, check, when, extra);
}
static void vq_report_at_exit() { vq_report("at exit"); }

void rust_vecquat_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, vq_report_at_exit)) {
    case 1:
#ifdef RUST_VECQUAT_CHECK
        check_every = exp_ini_int("Debug", "RustVecquatCheckEvery", 64);
        if (check_every < 1)
            check_every = 1;
        {
            int first = exp_ini_int("Debug", "RustVecquatCheckFirst", 2000);
            check_first = first < 0 ? 0 : (unsigned long long)first;
        }
        exp_log("rust vecquat: check mode (--rust-check): the first %llu outermost calls of each of the vector and "
                "quaternion units' 81 ported functions, then every %d., run the Rust and the C++; the C++ result is used",
                check_first, check_every);
#else
        exp_log("rust vecquat: --rust: the vector and quaternion units' 81 ported functions run in Rust");
#endif
        break;
    case 2:
        vq_report("5 s");
        break;
    }
}
void rust_vecquat_level_loaded() {}

#ifndef RUST_VECQUAT_CHECK

// ---- --rust: the public names forward to the Rust ---------------------------------------------------------------------

float vector2::len() const { return rs_vq_v2_len(this); }
float vector2::len_sq() const { return rs_vq_v2_len_sq(this); }
float vector2::normalize() { return rs_vq_v2_normalize(this); }
void vector2::negate() { rs_vq_v2_negate(this); }
void vector3::get_major_axis(int *axis, int *u, int *v) const { rs_vq_v3_get_major_axis(this, axis, u, v); }
float vector3::length_quick() const { return rs_vq_v3_length_quick(this); }
float vector3::dot_xyz(float x, float y, float z) const { return rs_vq_v3_dot_xyz(this, x, y, z); }
int vector3::is_zero() const { return rs_vq_v3_is_zero(this); }
int vector3::is_valid() const { return rs_vq_v3_is_valid(this); }
vector3 vector3::normalized() const { vector3 r; rs_vq_v3_normalized(this, &r); return r; }
vector3 vector3::normalized_or_x() const { vector3 r; rs_vq_v3_normalized_or_x(this, &r); return r; }
vector3 vector3::negated_b() const { vector3 r; rs_vq_v3_negated_b(this, &r); return r; }
vector3 vector3::rotated(const matrix &m) const { vector3 r; rs_vq_v3_rotated(this, &m, &r); return r; }
vector3 vector3::unrotated(const matrix &m) const { vector3 r; rs_vq_v3_unrotated(this, &m, &r); return r; }
void vector3::normalize() { rs_vq_v3_normalize(this); }
float vector3::normalize_length() { return rs_vq_v3_normalize_length(this); }
void vector3::normalize_safe() { rs_vq_v3_normalize_safe(this); }
float vector3::normalize_safe_length() { return rs_vq_v3_normalize_safe_length(this); }
void vector3::negate() { rs_vq_v3_negate(this); }
void vector3::rotate(const matrix &m) { rs_vq_v3_rotate(this, &m); }
void vector3::unrotate(const matrix &m) { rs_vq_v3_unrotate(this, &m); }
void vector3::zero() { rs_vq_v3_zero(this); }
void vector3::random_unit_vector() { rs_vq_v3_random_unit_vector(this); }
void vector3::random_direction() { rs_vq_v3_random_direction(this); }
void vector3::random_direction_in_cone(float min_z) { rs_vq_v3_random_direction_in_cone(this, min_z); }
void vector3::random_direction_in_cone_axis(vector3 axis, float min_z) { rs_vq_v3_random_direction_in_cone_axis(this, &axis, min_z); }
float vector3_project_onto_normal(vector3 *out, const vector3 *v, const vector3 *n) { return rs_vq_project_onto_normal(out, v, n); }
void vector3_remove_normal_component(vector3 *out, const vector3 *v, const vector3 *n) { rs_vq_remove_normal_component(out, v, n); }
float distance(const vector3 *a, const vector3 *b) { return rs_vq_distance(a, b); }
float distance_squared(const vector3 *a, const vector3 *b) { return rs_vq_distance_squared(a, b); }
float distance_quick(const vector3 *a, const vector3 *b) { return rs_vq_distance_quick(a, b); }
float dot_of_difference(const vector3 *a, const vector3 *b, const vector3 *c) { return rs_vq_dot_of_difference(a, b, c); }
float vector3_normalized_dir(vector3 *out, const vector3 *a, const vector3 *b) { return rs_vq_normalized_dir(out, a, b); }
int vector3_near_equal(const vector3 *a, const vector3 *b) { return rs_vq_near_equal(a, b); }
void vector3_normal(vector3 *out, const vector3 *p0, const vector3 *p1, const vector3 *p2) { rs_vq_normal(out, p0, p1, p2); }
void vector3_perp(vector3 *out, const vector3 *p0, const vector3 *p1, const vector3 *p2) { rs_vq_perp(out, p0, p1, p2); }
float vector3_angle_and_axis(const vector3 *a, const vector3 *b, const vector3 *axis) { return rs_vq_angle_and_axis(a, b, axis); }
float direction_dot(const vector3 *dir, const vector3 *from, const vector3 *to) { return rs_vq_direction_dot(dir, from, to); }
void project_onto_plane(vector3 *out, const vector3 *v, const vector3 *n, const vector3 *p) { rs_vq_project_onto_plane(out, v, n, p); }
void vector3_rotate_about_axis(vector3 *out, const vector3 *v, float angle, const vector3 *origin, const vector3 *axis)
{
    rs_vq_rotate_about_axis(out, v, angle, origin, axis);
}
void vector3_rotate_towards(vector3 *out, const vector3 *from, const vector3 *to, float t) { rs_vq_rotate_towards(out, from, to, t); }
void vector3_rotate_towards_unit(vector3 *out, const vector3 *from, const vector3 *to, float t) { rs_vq_rotate_towards_unit(out, from, to, t); }
void bounding_sphere_from_points(const vector3 *pts, int n, vector3 *center, float *radius) { rs_vq_bounding_sphere(pts, n, center, radius); }
float polygon_calc_centroid(int n, const vector3 *verts, vector3 *centroid) { return rs_vq_polygon_centroid(n, verts, centroid); }
void vector3_world_to_local(vector3 *v, const vector3 *origin, const matrix *orient) { rs_vq_world_to_local(v, origin, orient); }
void vector3_local_to_world(vector3 *v, const vector3 *origin, const matrix *orient) { rs_vq_local_to_world(v, origin, orient); }
float vector2_distance(const vector2 *a, const vector2 *b) { return rs_vq_v2_distance(a, b); }
float vector2_distance_squared(const vector2 *a, const vector2 *b) { return rs_vq_v2_distance_squared(a, b); }
float vector2_dist_sq_to_line(const vector2 *p, const vector2 *a, const vector2 *b) { return rs_vq_v2_dist_sq_to_line(p, a, b); }
float vector2_closest_point_on_segment(const vector2 *p, const vector2 *a, const vector2 *b, vector2 *out)
{
    return rs_vq_v2_closest_point(p, a, b, out);
}
bool vector2_segment_circle_intersect(const vector2 *a, const vector2 *b, const vector2 *p, float margin, float *t)
{
    return rs_vq_v2_segment_circle(a, b, p, margin, t);
}
quaternion quaternion::multiply(const quaternion &q) const { quaternion r; rs_vq_q_multiply(this, &q, &r); return r; }
cquat cquat::multiply(const cquat &q) const { cquat r; rs_vq_cq_multiply(this, &q, &r); return r; }
void quaternion::to_matrix(matrix *out) const { rs_vq_q_to_matrix(this, out); }
void quaternion::to_matrix_b(matrix *out) const { rs_vq_q_to_matrix_b(this, out); }
quaternion quaternion::normalized() const { quaternion r; rs_vq_q_normalized(this, &r); return r; }
quaternion quaternion::conjugate() const { quaternion r; rs_vq_q_conjugate(this, &r); return r; }
quaternion quaternion::log() const { quaternion r; rs_vq_q_log(this, &r); return r; }
quaternion quaternion::exp() const { quaternion r; rs_vq_q_exp(this, &r); return r; }
void quaternion::normalize() { rs_vq_q_normalize(this); }
void quaternion::negate_xyz() { rs_vq_q_negate_xyz(this); }
void quaternion::log_in_place() { rs_vq_q_log_in_place(this); }
void quaternion::exp_in_place() { rs_vq_q_exp_in_place(this); }
cquat cquat::normalized() const { cquat r; rs_vq_cq_normalized(this, &r); return r; }
cquat cquat::conjugate() const { cquat r; rs_vq_cq_conjugate(this, &r); return r; }
cquat cquat::log() const { cquat r; rs_vq_cq_log(this, &r); return r; }
cquat cquat::exp() const { cquat r; rs_vq_cq_exp(this, &r); return r; }
void cquat::normalize() { rs_vq_cq_normalize(this); }
void cquat::negate_xyz() { rs_vq_cq_negate_xyz(this); }
void cquat::log_in_place() { rs_vq_cq_log_in_place(this); }
void cquat::exp_in_place() { rs_vq_cq_exp_in_place(this); }
void quaternion::make_identity() { rs_vq_q_make_identity(this); }
float quaternion_dot(const quaternion *a, const quaternion *b) { return rs_vq_q_dot(a, b); }
float cquat_dot(const cquat *a, const cquat *b) { return rs_vq_cq_dot(a, b); }
void quaternion_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t) { rs_vq_q_slerp(out, a, b, t); }
void cquat_slerp(cquat *out, const cquat *a, const cquat *b, float t) { rs_vq_cq_slerp(out, a, b, t); }
void quaternion_squad(quaternion *out, const quaternion *p, const quaternion *a, const quaternion *b, const quaternion *q, float t)
{
    rs_vq_q_squad(out, p, a, b, q, t);
}
void cquat_squad(quaternion *out, const cquat *p, const cquat *a, const cquat *b, const cquat *q, float t)
{
    rs_vq_cq_squad(out, p, a, b, q, t);
}
quaternion quaternion_log_of_delta(const quaternion *a, const quaternion *b) { quaternion r; rs_vq_q_log_of_delta(a, b, &r); return r; }
cquat cquat_log_of_delta(const cquat *a, const cquat *b) { cquat r; rs_vq_cq_log_of_delta(a, b, &r); return r; }
void cquat::set(const quaternion &q) { rs_vq_cq_set(this, &q); }

#else // RUST_VECQUAT_CHECK

// ---- --rust-check: both sides, compared -------------------------------------------------------------------------------

static unsigned long long seen[VQ_F_COUNT];   // outermost calls per function (shared; a lost count is harmless)

// True when this call runs the C++ alone: nested in a comparison of this module, or not a sampled call.
static inline bool vq_cpp_only(int f)
{
    if (rg_nested(&M, f))
        return true;
    unsigned long long s = ++seen[f];
    if (s <= check_first || s % (unsigned long long)check_every == 0)
        return false;
    M.cpp[f]++;
    return true;
}

// A byte range one call can write: raw = compared byte for byte (shorts, ints), else as floats (NaN-equal).
struct vq_rg {
    void *p;
    unsigned n;
    bool raw;
};
enum { VQ_MAX_RANGES = 4, VQ_MAX_BYTES = 48 };

static inline void vq_ck(rg_check *k, float r, float c) { rg_ck_f(k, "result", r, c); }
static inline void vq_ck(rg_check *k, int r, int c) { rg_ck_i(k, "result", r, c); }
static inline void vq_ck(rg_check *k, bool r, bool c) { rg_ck_i(k, "result", r, c); }
static inline void vq_ck(rg_check *k, const vector2 &r, const vector2 &c) { rg_ck_floats(k, "result", &r.x, &c.x, 2); }
static inline void vq_ck(rg_check *k, const vector3 &r, const vector3 &c) { rg_ck_floats(k, "result", &r.x, &c.x, 3); }
static inline void vq_ck(rg_check *k, const quaternion &r, const quaternion &c) { rg_ck_floats(k, "result", &r.x, &c.x, 4); }
static inline void vq_ck(rg_check *k, const cquat &r, const cquat &c)
{
    if (memcmp(&r, &c, sizeof r))
        rg_note(k, " result rs %d %d %d %d cpp %d %d %d %d;", r.x, r.y, r.z, r.w, c.x, c.y, c.z, c.w);
}

// One compared call (Rust first). `outs`: every byte range the call can write.
template <class R, class FR, class FC>
static R vq_compare(int f, std::initializer_list<vq_rg> outs, bool rnd, FR rs_side, FC cpp_side)
{
    rg_check k;
    rg_begin(&k, &M, f);
    const vq_rg *g = outs.begin();
    const int nr = (int)outs.size();
    unsigned char s0[VQ_MAX_RANGES][VQ_MAX_BYTES], first[VQ_MAX_RANGES][VQ_MAX_BYTES];
    for (int i = 0; i < nr; i++)
        memcpy(s0[i], g[i].p, g[i].n);
#ifdef _WIN64
    rg_rand rr;
    if (rnd)
        rg_rand_save(&rr);
#endif
    R r = rs_side();
    for (int i = 0; i < nr; i++)
        memcpy(first[i], g[i].p, g[i].n);
    for (int i = nr - 1; i >= 0; i--)
        memcpy(g[i].p, s0[i], g[i].n);
#ifdef _WIN64
    if (rnd)
        rg_rand_mid(&rr);
#endif
    M.cpp[f]++;
    R c = cpp_side();
#ifdef _WIN64
    if (rnd)
        rg_rand_compare(&rr, &k, true);
#endif
    vq_ck(&k, r, c);
    for (int i = 0; i < nr; i++) {
        const unsigned char *a = first[i], *b = (const unsigned char *)g[i].p;
        if (!memcmp(a, b, g[i].n))
            continue;
        if (g[i].raw) {
            unsigned o = 0;
            while (o < g[i].n && a[o] == b[o])
                o++;
            rg_note(&k, " out%d +%u rs %02x cpp %02x;", i, o, a[o], b[o]);
            continue;
        }
        for (unsigned o = 0; o + 4 <= g[i].n; o += 4) {
            float x, y;
            memcpy(&x, a + o, 4);
            memcpy(&y, b + o, 4);
            if (!rg_feq(x, y)) {
                rg_note(&k, " out%d +%u rs %08x cpp %08x;", i, o, rg_fbits(x), rg_fbits(y));
                break;
            }
        }
    }
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}

#define VQ_ONLY(F, expr)                                                                                                 \
    do {                                                                                                                 \
        if (vq_cpp_only(VQ_F_##F))                                                                                       \
            return expr;                                                                                                 \
    } while (0)
// The argument lists of the void functions' two sides.
#define VQ_VOID(F, outs, rnd, rs_call, cpp_call)                                                                         \
    vq_compare<int>(VQ_F_##F, VQ_L outs, rnd, [&]() -> int { rs_call; return 0; }, [&]() -> int { cpp_call; return 0; })
#define VQ_RES(T, F, outs, rs_expr, cpp_expr)                                                                            \
    return vq_compare<T>(VQ_F_##F, VQ_L outs, false, [&]() -> T { return rs_expr; }, [&]() -> T { return cpp_expr; })
#define VQ_OUT(T, F, outs, rs_call, cpp_expr)                                                                            \
    return vq_compare<T>(VQ_F_##F, VQ_L outs, false, [&]() -> T { T r; rs_call; return r; }, [&]() -> T { return cpp_expr; })
#define R3(p) vq_rg{ (void *)(p), 12, false }
#define R2(p) vq_rg{ (void *)(p), 8, false }
#define RQ(p) vq_rg{ (void *)(p), 16, false }
#define RC(p) vq_rg{ (void *)(p), 8, true }
#define RI(p) vq_rg{ (void *)(p), 4, true }
#define RF(p) vq_rg{ (void *)(p), 4, false }
#define NONE ()
#define VQ_L(...) { __VA_ARGS__ }

float vector2::len() const { VQ_ONLY(V2_LEN, vq(this)->len()); VQ_RES(float, V2_LEN, NONE, rs_vq_v2_len(this), vq(this)->len()); }
float vector2::len_sq() const { VQ_ONLY(V2_LEN_SQ, vq(this)->len_sq()); VQ_RES(float, V2_LEN_SQ, NONE, rs_vq_v2_len_sq(this), vq(this)->len_sq()); }
float vector2::normalize()
{
    VQ_ONLY(V2_NORMALIZE, vq(this)->normalize());
    VQ_RES(float, V2_NORMALIZE, (R2(this)), rs_vq_v2_normalize(this), vq(this)->normalize());
}
void vector2::negate() { VQ_ONLY(V2_NEGATE, vq(this)->negate()); VQ_VOID(V2_NEGATE, (R2(this)), false, rs_vq_v2_negate(this), vq(this)->negate()); }
void vector3::get_major_axis(int *axis, int *u, int *v) const
{
    VQ_ONLY(V3_GET_MAJOR_AXIS, vq(this)->get_major_axis(axis, u, v));
    VQ_VOID(V3_GET_MAJOR_AXIS, (RI(axis), RI(u), RI(v)), false, rs_vq_v3_get_major_axis(this, axis, u, v),
            vq(this)->get_major_axis(axis, u, v));
}
float vector3::length_quick() const
{
    VQ_ONLY(V3_LENGTH_QUICK, vq(this)->length_quick());
    VQ_RES(float, V3_LENGTH_QUICK, NONE, rs_vq_v3_length_quick(this), vq(this)->length_quick());
}
float vector3::dot_xyz(float x, float y, float z) const
{
    VQ_ONLY(V3_DOT_XYZ, vq(this)->dot_xyz(x, y, z));
    VQ_RES(float, V3_DOT_XYZ, NONE, rs_vq_v3_dot_xyz(this, x, y, z), vq(this)->dot_xyz(x, y, z));
}
int vector3::is_zero() const { VQ_ONLY(V3_IS_ZERO, vq(this)->is_zero()); VQ_RES(int, V3_IS_ZERO, NONE, rs_vq_v3_is_zero(this), vq(this)->is_zero()); }
int vector3::is_valid() const { VQ_ONLY(V3_IS_VALID, vq(this)->is_valid()); VQ_RES(int, V3_IS_VALID, NONE, rs_vq_v3_is_valid(this), vq(this)->is_valid()); }
vector3 vector3::normalized() const
{
    VQ_ONLY(V3_NORMALIZED, vq(this)->normalized());
    VQ_OUT(vector3, V3_NORMALIZED, NONE, rs_vq_v3_normalized(this, &r), vq(this)->normalized());
}
vector3 vector3::normalized_or_x() const
{
    VQ_ONLY(V3_NORMALIZED_OR_X, vq(this)->normalized_or_x());
    VQ_OUT(vector3, V3_NORMALIZED_OR_X, NONE, rs_vq_v3_normalized_or_x(this, &r), vq(this)->normalized_or_x());
}
vector3 vector3::negated_b() const
{
    VQ_ONLY(V3_NEGATED_B, vq(this)->negated_b());
    VQ_OUT(vector3, V3_NEGATED_B, NONE, rs_vq_v3_negated_b(this, &r), vq(this)->negated_b());
}
vector3 vector3::rotated(const matrix &m) const
{
    VQ_ONLY(V3_ROTATED, vq(this)->rotated(m));
    VQ_OUT(vector3, V3_ROTATED, NONE, rs_vq_v3_rotated(this, &m, &r), vq(this)->rotated(m));
}
vector3 vector3::unrotated(const matrix &m) const
{
    VQ_ONLY(V3_UNROTATED, vq(this)->unrotated(m));
    VQ_OUT(vector3, V3_UNROTATED, NONE, rs_vq_v3_unrotated(this, &m, &r), vq(this)->unrotated(m));
}
void vector3::normalize() { VQ_ONLY(V3_NORMALIZE, vq(this)->normalize()); VQ_VOID(V3_NORMALIZE, (R3(this)), false, rs_vq_v3_normalize(this), vq(this)->normalize()); }
float vector3::normalize_length()
{
    VQ_ONLY(V3_NORMALIZE_LENGTH, vq(this)->normalize_length());
    VQ_RES(float, V3_NORMALIZE_LENGTH, (R3(this)), rs_vq_v3_normalize_length(this), vq(this)->normalize_length());
}
void vector3::normalize_safe()
{
    VQ_ONLY(V3_NORMALIZE_SAFE, vq(this)->normalize_safe());
    VQ_VOID(V3_NORMALIZE_SAFE, (R3(this)), false, rs_vq_v3_normalize_safe(this), vq(this)->normalize_safe());
}
float vector3::normalize_safe_length()
{
    VQ_ONLY(V3_NORMALIZE_SAFE_LENGTH, vq(this)->normalize_safe_length());
    VQ_RES(float, V3_NORMALIZE_SAFE_LENGTH, (R3(this)), rs_vq_v3_normalize_safe_length(this), vq(this)->normalize_safe_length());
}
void vector3::negate() { VQ_ONLY(V3_NEGATE, vq(this)->negate()); VQ_VOID(V3_NEGATE, (R3(this)), false, rs_vq_v3_negate(this), vq(this)->negate()); }
void vector3::rotate(const matrix &m) { VQ_ONLY(V3_ROTATE, vq(this)->rotate(m)); VQ_VOID(V3_ROTATE, (R3(this)), false, rs_vq_v3_rotate(this, &m), vq(this)->rotate(m)); }
void vector3::unrotate(const matrix &m)
{
    VQ_ONLY(V3_UNROTATE, vq(this)->unrotate(m));
    VQ_VOID(V3_UNROTATE, (R3(this)), false, rs_vq_v3_unrotate(this, &m), vq(this)->unrotate(m));
}
void vector3::zero() { VQ_ONLY(V3_ZERO, vq(this)->zero()); VQ_VOID(V3_ZERO, (R3(this)), false, rs_vq_v3_zero(this), vq(this)->zero()); }
void vector3::random_unit_vector()
{
    VQ_ONLY(V3_RANDOM_UNIT_VECTOR, vq(this)->random_unit_vector());
    VQ_VOID(V3_RANDOM_UNIT_VECTOR, (R3(this)), true, rs_vq_v3_random_unit_vector(this), vq(this)->random_unit_vector());
}
void vector3::random_direction()
{
    VQ_ONLY(V3_RANDOM_DIRECTION, vq(this)->random_direction());
    VQ_VOID(V3_RANDOM_DIRECTION, (R3(this)), true, rs_vq_v3_random_direction(this), vq(this)->random_direction());
}
void vector3::random_direction_in_cone(float min_z)
{
    VQ_ONLY(V3_RANDOM_DIRECTION_IN_CONE, vq(this)->random_direction_in_cone(min_z));
    VQ_VOID(V3_RANDOM_DIRECTION_IN_CONE, (R3(this)), true, rs_vq_v3_random_direction_in_cone(this, min_z),
            vq(this)->random_direction_in_cone(min_z));
}
void vector3::random_direction_in_cone_axis(vector3 axis, float min_z)
{
    VQ_ONLY(V3_RANDOM_DIRECTION_IN_CONE_AXIS, vq(this)->random_direction_in_cone_axis(vq_vector3_cpp(axis), min_z));
    VQ_VOID(V3_RANDOM_DIRECTION_IN_CONE_AXIS, (R3(this)), true, rs_vq_v3_random_direction_in_cone_axis(this, &axis, min_z),
            vq(this)->random_direction_in_cone_axis(vq_vector3_cpp(axis), min_z));
}
float vector3_project_onto_normal(vector3 *out, const vector3 *v, const vector3 *n)
{
    VQ_ONLY(PROJECT_ONTO_NORMAL, cpp_vq_vector3_project_onto_normal(vq(out), vq(v), vq(n)));
    VQ_RES(float, PROJECT_ONTO_NORMAL, (R3(out)), rs_vq_project_onto_normal(out, v, n),
           cpp_vq_vector3_project_onto_normal(vq(out), vq(v), vq(n)));
}
void vector3_remove_normal_component(vector3 *out, const vector3 *v, const vector3 *n)
{
    VQ_ONLY(REMOVE_NORMAL_COMPONENT, cpp_vq_vector3_remove_normal_component(vq(out), vq(v), vq(n)));
    VQ_VOID(REMOVE_NORMAL_COMPONENT, (R3(out)), false, rs_vq_remove_normal_component(out, v, n),
            cpp_vq_vector3_remove_normal_component(vq(out), vq(v), vq(n)));
}
float distance(const vector3 *a, const vector3 *b)
{
    VQ_ONLY(DISTANCE, cpp_vq_distance(vq(a), vq(b)));
    VQ_RES(float, DISTANCE, NONE, rs_vq_distance(a, b), cpp_vq_distance(vq(a), vq(b)));
}
float distance_squared(const vector3 *a, const vector3 *b)
{
    VQ_ONLY(DISTANCE_SQUARED, cpp_vq_distance_squared(vq(a), vq(b)));
    VQ_RES(float, DISTANCE_SQUARED, NONE, rs_vq_distance_squared(a, b), cpp_vq_distance_squared(vq(a), vq(b)));
}
float distance_quick(const vector3 *a, const vector3 *b)
{
    VQ_ONLY(DISTANCE_QUICK, cpp_vq_distance_quick(vq(a), vq(b)));
    VQ_RES(float, DISTANCE_QUICK, NONE, rs_vq_distance_quick(a, b), cpp_vq_distance_quick(vq(a), vq(b)));
}
float dot_of_difference(const vector3 *a, const vector3 *b, const vector3 *c)
{
    VQ_ONLY(DOT_OF_DIFFERENCE, cpp_vq_dot_of_difference(vq(a), vq(b), vq(c)));
    VQ_RES(float, DOT_OF_DIFFERENCE, NONE, rs_vq_dot_of_difference(a, b, c), cpp_vq_dot_of_difference(vq(a), vq(b), vq(c)));
}
float vector3_normalized_dir(vector3 *out, const vector3 *a, const vector3 *b)
{
    VQ_ONLY(NORMALIZED_DIR, cpp_vq_vector3_normalized_dir(vq(out), vq(a), vq(b)));
    VQ_RES(float, NORMALIZED_DIR, (R3(out)), rs_vq_normalized_dir(out, a, b), cpp_vq_vector3_normalized_dir(vq(out), vq(a), vq(b)));
}
int vector3_near_equal(const vector3 *a, const vector3 *b)
{
    VQ_ONLY(NEAR_EQUAL, cpp_vq_vector3_near_equal(vq(a), vq(b)));
    VQ_RES(int, NEAR_EQUAL, NONE, rs_vq_near_equal(a, b), cpp_vq_vector3_near_equal(vq(a), vq(b)));
}
void vector3_normal(vector3 *out, const vector3 *p0, const vector3 *p1, const vector3 *p2)
{
    VQ_ONLY(NORMAL, cpp_vq_vector3_normal(vq(out), vq(p0), vq(p1), vq(p2)));
    VQ_VOID(NORMAL, (R3(out)), false, rs_vq_normal(out, p0, p1, p2), cpp_vq_vector3_normal(vq(out), vq(p0), vq(p1), vq(p2)));
}
void vector3_perp(vector3 *out, const vector3 *p0, const vector3 *p1, const vector3 *p2)
{
    VQ_ONLY(PERP, cpp_vq_vector3_perp(vq(out), vq(p0), vq(p1), vq(p2)));
    VQ_VOID(PERP, (R3(out)), false, rs_vq_perp(out, p0, p1, p2), cpp_vq_vector3_perp(vq(out), vq(p0), vq(p1), vq(p2)));
}
float vector3_angle_and_axis(const vector3 *a, const vector3 *b, const vector3 *axis)
{
    VQ_ONLY(ANGLE_AND_AXIS, cpp_vq_vector3_angle_and_axis(vq(a), vq(b), vq(axis)));
    VQ_RES(float, ANGLE_AND_AXIS, NONE, rs_vq_angle_and_axis(a, b, axis), cpp_vq_vector3_angle_and_axis(vq(a), vq(b), vq(axis)));
}
float direction_dot(const vector3 *dir, const vector3 *from, const vector3 *to)
{
    VQ_ONLY(DIRECTION_DOT, cpp_vq_direction_dot(vq(dir), vq(from), vq(to)));
    VQ_RES(float, DIRECTION_DOT, NONE, rs_vq_direction_dot(dir, from, to), cpp_vq_direction_dot(vq(dir), vq(from), vq(to)));
}
void project_onto_plane(vector3 *out, const vector3 *v, const vector3 *n, const vector3 *p)
{
    VQ_ONLY(PROJECT_ONTO_PLANE, cpp_vq_project_onto_plane(vq(out), vq(v), vq(n), vq(p)));
    VQ_VOID(PROJECT_ONTO_PLANE, (R3(out)), false, rs_vq_project_onto_plane(out, v, n, p),
            cpp_vq_project_onto_plane(vq(out), vq(v), vq(n), vq(p)));
}
void vector3_rotate_about_axis(vector3 *out, const vector3 *v, float angle, const vector3 *origin, const vector3 *axis)
{
    VQ_ONLY(ROTATE_ABOUT_AXIS, cpp_vq_vector3_rotate_about_axis(vq(out), vq(v), angle, vq(origin), vq(axis)));
    VQ_VOID(ROTATE_ABOUT_AXIS, (R3(out)), false, rs_vq_rotate_about_axis(out, v, angle, origin, axis),
            cpp_vq_vector3_rotate_about_axis(vq(out), vq(v), angle, vq(origin), vq(axis)));
}
void vector3_rotate_towards(vector3 *out, const vector3 *from, const vector3 *to, float t)
{
    VQ_ONLY(ROTATE_TOWARDS, cpp_vq_vector3_rotate_towards(vq(out), vq(from), vq(to), t));
    VQ_VOID(ROTATE_TOWARDS, (R3(out)), false, rs_vq_rotate_towards(out, from, to, t),
            cpp_vq_vector3_rotate_towards(vq(out), vq(from), vq(to), t));
}
void vector3_rotate_towards_unit(vector3 *out, const vector3 *from, const vector3 *to, float t)
{
    VQ_ONLY(ROTATE_TOWARDS_UNIT, cpp_vq_vector3_rotate_towards_unit(vq(out), vq(from), vq(to), t));
    VQ_VOID(ROTATE_TOWARDS_UNIT, (R3(out)), false, rs_vq_rotate_towards_unit(out, from, to, t),
            cpp_vq_vector3_rotate_towards_unit(vq(out), vq(from), vq(to), t));
}
void bounding_sphere_from_points(const vector3 *pts, int n, vector3 *center, float *radius)
{
    VQ_ONLY(BOUNDING_SPHERE, cpp_vq_bounding_sphere_from_points(vq(pts), n, vq(center), radius));
    VQ_VOID(BOUNDING_SPHERE, (R3(center), RF(radius)), false, rs_vq_bounding_sphere(pts, n, center, radius),
            cpp_vq_bounding_sphere_from_points(vq(pts), n, vq(center), radius));
}
float polygon_calc_centroid(int n, const vector3 *verts, vector3 *centroid)
{
    VQ_ONLY(POLYGON_CENTROID, cpp_vq_polygon_calc_centroid(n, vq(verts), vq(centroid)));
    VQ_RES(float, POLYGON_CENTROID, (R3(centroid)), rs_vq_polygon_centroid(n, verts, centroid),
           cpp_vq_polygon_calc_centroid(n, vq(verts), vq(centroid)));
}
void vector3_world_to_local(vector3 *v, const vector3 *origin, const matrix *orient)
{
    VQ_ONLY(WORLD_TO_LOCAL, cpp_vq_vector3_world_to_local(vq(v), vq(origin), orient));
    VQ_VOID(WORLD_TO_LOCAL, (R3(v)), false, rs_vq_world_to_local(v, origin, orient), cpp_vq_vector3_world_to_local(vq(v), vq(origin), orient));
}
void vector3_local_to_world(vector3 *v, const vector3 *origin, const matrix *orient)
{
    VQ_ONLY(LOCAL_TO_WORLD, cpp_vq_vector3_local_to_world(vq(v), vq(origin), orient));
    VQ_VOID(LOCAL_TO_WORLD, (R3(v)), false, rs_vq_local_to_world(v, origin, orient), cpp_vq_vector3_local_to_world(vq(v), vq(origin), orient));
}
float vector2_distance(const vector2 *a, const vector2 *b)
{
    VQ_ONLY(V2_DISTANCE, cpp_vq_vector2_distance(vq(a), vq(b)));
    VQ_RES(float, V2_DISTANCE, NONE, rs_vq_v2_distance(a, b), cpp_vq_vector2_distance(vq(a), vq(b)));
}
float vector2_distance_squared(const vector2 *a, const vector2 *b)
{
    VQ_ONLY(V2_DISTANCE_SQUARED, cpp_vq_vector2_distance_squared(vq(a), vq(b)));
    VQ_RES(float, V2_DISTANCE_SQUARED, NONE, rs_vq_v2_distance_squared(a, b), cpp_vq_vector2_distance_squared(vq(a), vq(b)));
}
float vector2_dist_sq_to_line(const vector2 *p, const vector2 *a, const vector2 *b)
{
    VQ_ONLY(V2_DIST_SQ_TO_LINE, cpp_vq_vector2_dist_sq_to_line(vq(p), vq(a), vq(b)));
    VQ_RES(float, V2_DIST_SQ_TO_LINE, NONE, rs_vq_v2_dist_sq_to_line(p, a, b), cpp_vq_vector2_dist_sq_to_line(vq(p), vq(a), vq(b)));
}
float vector2_closest_point_on_segment(const vector2 *p, const vector2 *a, const vector2 *b, vector2 *out)
{
    VQ_ONLY(V2_CLOSEST_POINT, cpp_vq_vector2_closest_point_on_segment(vq(p), vq(a), vq(b), vq(out)));
    VQ_RES(float, V2_CLOSEST_POINT, (R2(out)), rs_vq_v2_closest_point(p, a, b, out),
           cpp_vq_vector2_closest_point_on_segment(vq(p), vq(a), vq(b), vq(out)));
}
bool vector2_segment_circle_intersect(const vector2 *a, const vector2 *b, const vector2 *p, float margin, float *t)
{
    VQ_ONLY(V2_SEGMENT_CIRCLE, cpp_vq_vector2_segment_circle_intersect(vq(a), vq(b), vq(p), margin, t));
    VQ_RES(bool, V2_SEGMENT_CIRCLE, (RF(t)), rs_vq_v2_segment_circle(a, b, p, margin, t),
           cpp_vq_vector2_segment_circle_intersect(vq(a), vq(b), vq(p), margin, t));
}
quaternion quaternion::multiply(const quaternion &q) const
{
    VQ_ONLY(Q_MULTIPLY, vq(this)->multiply(*vq(&q)));
    VQ_OUT(quaternion, Q_MULTIPLY, NONE, rs_vq_q_multiply(this, &q, &r), vq(this)->multiply(*vq(&q)));
}
cquat cquat::multiply(const cquat &q) const
{
    VQ_ONLY(CQ_MULTIPLY, vq(this)->multiply(*vq(&q)));
    VQ_OUT(cquat, CQ_MULTIPLY, NONE, rs_vq_cq_multiply(this, &q, &r), vq(this)->multiply(*vq(&q)));
}
void quaternion::to_matrix(matrix *out) const
{
    VQ_ONLY(Q_TO_MATRIX, vq(this)->to_matrix(out));
    VQ_VOID(Q_TO_MATRIX, (vq_rg{ out, 48, false }), false, rs_vq_q_to_matrix(this, out), vq(this)->to_matrix(out));
}
void quaternion::to_matrix_b(matrix *out) const
{
    VQ_ONLY(Q_TO_MATRIX_B, vq(this)->to_matrix_b(out));
    VQ_VOID(Q_TO_MATRIX_B, (vq_rg{ out, 36, false }), false, rs_vq_q_to_matrix_b(this, out), vq(this)->to_matrix_b(out));
}
quaternion quaternion::normalized() const
{
    VQ_ONLY(Q_NORMALIZED, vq(this)->normalized());
    VQ_OUT(quaternion, Q_NORMALIZED, NONE, rs_vq_q_normalized(this, &r), vq(this)->normalized());
}
quaternion quaternion::conjugate() const
{
    VQ_ONLY(Q_CONJUGATE, vq(this)->conjugate());
    VQ_OUT(quaternion, Q_CONJUGATE, NONE, rs_vq_q_conjugate(this, &r), vq(this)->conjugate());
}
quaternion quaternion::log() const { VQ_ONLY(Q_LOG, vq(this)->log()); VQ_OUT(quaternion, Q_LOG, NONE, rs_vq_q_log(this, &r), vq(this)->log()); }
quaternion quaternion::exp() const { VQ_ONLY(Q_EXP, vq(this)->exp()); VQ_OUT(quaternion, Q_EXP, NONE, rs_vq_q_exp(this, &r), vq(this)->exp()); }
void quaternion::normalize() { VQ_ONLY(Q_NORMALIZE, vq(this)->normalize()); VQ_VOID(Q_NORMALIZE, (RQ(this)), false, rs_vq_q_normalize(this), vq(this)->normalize()); }
void quaternion::negate_xyz()
{
    VQ_ONLY(Q_NEGATE_XYZ, vq(this)->negate_xyz());
    VQ_VOID(Q_NEGATE_XYZ, (RQ(this)), false, rs_vq_q_negate_xyz(this), vq(this)->negate_xyz());
}
void quaternion::log_in_place()
{
    VQ_ONLY(Q_LOG_IN_PLACE, vq(this)->log_in_place());
    VQ_VOID(Q_LOG_IN_PLACE, (RQ(this)), false, rs_vq_q_log_in_place(this), vq(this)->log_in_place());
}
void quaternion::exp_in_place()
{
    VQ_ONLY(Q_EXP_IN_PLACE, vq(this)->exp_in_place());
    VQ_VOID(Q_EXP_IN_PLACE, (RQ(this)), false, rs_vq_q_exp_in_place(this), vq(this)->exp_in_place());
}
cquat cquat::normalized() const
{
    VQ_ONLY(CQ_NORMALIZED, vq(this)->normalized());
    VQ_OUT(cquat, CQ_NORMALIZED, NONE, rs_vq_cq_normalized(this, &r), vq(this)->normalized());
}
cquat cquat::conjugate() const
{
    VQ_ONLY(CQ_CONJUGATE, vq(this)->conjugate());
    VQ_OUT(cquat, CQ_CONJUGATE, NONE, rs_vq_cq_conjugate(this, &r), vq(this)->conjugate());
}
cquat cquat::log() const { VQ_ONLY(CQ_LOG, vq(this)->log()); VQ_OUT(cquat, CQ_LOG, NONE, rs_vq_cq_log(this, &r), vq(this)->log()); }
cquat cquat::exp() const { VQ_ONLY(CQ_EXP, vq(this)->exp()); VQ_OUT(cquat, CQ_EXP, NONE, rs_vq_cq_exp(this, &r), vq(this)->exp()); }
void cquat::normalize() { VQ_ONLY(CQ_NORMALIZE, vq(this)->normalize()); VQ_VOID(CQ_NORMALIZE, (RC(this)), false, rs_vq_cq_normalize(this), vq(this)->normalize()); }
void cquat::negate_xyz()
{
    VQ_ONLY(CQ_NEGATE_XYZ, vq(this)->negate_xyz());
    VQ_VOID(CQ_NEGATE_XYZ, (RC(this)), false, rs_vq_cq_negate_xyz(this), vq(this)->negate_xyz());
}
void cquat::log_in_place()
{
    VQ_ONLY(CQ_LOG_IN_PLACE, vq(this)->log_in_place());
    VQ_VOID(CQ_LOG_IN_PLACE, (RC(this)), false, rs_vq_cq_log_in_place(this), vq(this)->log_in_place());
}
void cquat::exp_in_place()
{
    VQ_ONLY(CQ_EXP_IN_PLACE, vq(this)->exp_in_place());
    VQ_VOID(CQ_EXP_IN_PLACE, (RC(this)), false, rs_vq_cq_exp_in_place(this), vq(this)->exp_in_place());
}
void quaternion::make_identity()
{
    VQ_ONLY(Q_MAKE_IDENTITY, vq(this)->make_identity());
    VQ_VOID(Q_MAKE_IDENTITY, (RQ(this)), false, rs_vq_q_make_identity(this), vq(this)->make_identity());
}
float quaternion_dot(const quaternion *a, const quaternion *b)
{
    VQ_ONLY(Q_DOT, cpp_vq_quaternion_dot(vq(a), vq(b)));
    VQ_RES(float, Q_DOT, NONE, rs_vq_q_dot(a, b), cpp_vq_quaternion_dot(vq(a), vq(b)));
}
float cquat_dot(const cquat *a, const cquat *b)
{
    VQ_ONLY(CQ_DOT, cpp_vq_cquat_dot(vq(a), vq(b)));
    VQ_RES(float, CQ_DOT, NONE, rs_vq_cq_dot(a, b), cpp_vq_cquat_dot(vq(a), vq(b)));
}
void quaternion_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t)
{
    VQ_ONLY(Q_SLERP, cpp_vq_quaternion_slerp(vq(out), vq(a), vq(b), t));
    VQ_VOID(Q_SLERP, (RQ(out)), false, rs_vq_q_slerp(out, a, b, t), cpp_vq_quaternion_slerp(vq(out), vq(a), vq(b), t));
}
void cquat_slerp(cquat *out, const cquat *a, const cquat *b, float t)
{
    VQ_ONLY(CQ_SLERP, cpp_vq_cquat_slerp(vq(out), vq(a), vq(b), t));
    VQ_VOID(CQ_SLERP, (RC(out)), false, rs_vq_cq_slerp(out, a, b, t), cpp_vq_cquat_slerp(vq(out), vq(a), vq(b), t));
}
void quaternion_squad(quaternion *out, const quaternion *p, const quaternion *a, const quaternion *b, const quaternion *q, float t)
{
    VQ_ONLY(Q_SQUAD, cpp_vq_quaternion_squad(vq(out), vq(p), vq(a), vq(b), vq(q), t));
    VQ_VOID(Q_SQUAD, (RQ(out)), false, rs_vq_q_squad(out, p, a, b, q, t), cpp_vq_quaternion_squad(vq(out), vq(p), vq(a), vq(b), vq(q), t));
}
void cquat_squad(quaternion *out, const cquat *p, const cquat *a, const cquat *b, const cquat *q, float t)
{
    VQ_ONLY(CQ_SQUAD, cpp_vq_cquat_squad(vq(out), vq(p), vq(a), vq(b), vq(q), t));
    VQ_VOID(CQ_SQUAD, (RQ(out)), false, rs_vq_cq_squad(out, p, a, b, q, t), cpp_vq_cquat_squad(vq(out), vq(p), vq(a), vq(b), vq(q), t));
}
quaternion quaternion_log_of_delta(const quaternion *a, const quaternion *b)
{
    VQ_ONLY(Q_LOG_OF_DELTA, cpp_vq_quaternion_log_of_delta(vq(a), vq(b)));
    VQ_OUT(quaternion, Q_LOG_OF_DELTA, NONE, rs_vq_q_log_of_delta(a, b, &r), cpp_vq_quaternion_log_of_delta(vq(a), vq(b)));
}
cquat cquat_log_of_delta(const cquat *a, const cquat *b)
{
    VQ_ONLY(CQ_LOG_OF_DELTA, cpp_vq_cquat_log_of_delta(vq(a), vq(b)));
    VQ_OUT(cquat, CQ_LOG_OF_DELTA, NONE, rs_vq_cq_log_of_delta(a, b, &r), cpp_vq_cquat_log_of_delta(vq(a), vq(b)));
}
void cquat::set(const quaternion &q) { VQ_ONLY(CQ_SET, vq(this)->set(*vq(&q))); VQ_VOID(CQ_SET, (RC(this)), false, rs_vq_cq_set(this, &q), vq(this)->set(*vq(&q))); }

#endif // RUST_VECQUAT_CHECK

#endif // RUST_VECQUAT
