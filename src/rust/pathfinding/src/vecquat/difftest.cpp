// The vecquat module's differential test (Rust port round 3, 2026-12-14; src/rust/notes/vecquat.md). Built and run by
// tools/rust-vecquat-difftest.mjs with the 64-bit build's clang flags. No game files.
//
// Default mode: the plain C++ units (vsdk/unnamed_vector_0x523f30.cpp and vsdk/unnamed_quaternion_0x5225b0.cpp
// compiled WITHOUT RUST_VECQUAT, exactly as the plain 64-bit build compiles them, in-unit inlining included; with the
// matrix and floatmath units their calls reach) against the Rust exports (src/rust/pathfinding/src/vecquat.rs,
// rs_vq_*). The shims rs_cb_vq_* are defined here and go to the same C++ the glue's go to.
//
//   rust-vecquat-difftest.exe [cases per function (100000)] [seed (1)] [--bench]
//
// Each case fills an arena (vectors, quaternions, cquats, matrices, floats, ints) with random values, gives both sides
// an identical copy, picks the arguments as pointers into the arena (so an output is sometimes also an input: about
// one case in six), and compares the return value and the whole arena after the call: floats by bits except that two
// NaNs count as equal (their payload depends on an SSE operation's operand order), shorts and ints exactly; for the
// four random functions also the rand state and draw count (REPRO_RAND_STANDIN: the game's algorithm). Exit code 0
// only when there is no difference.
//
// With VQ_CHECK_WRAPPER (tools/rust-vecquat-difftest.mjs --check-wrapper) it tests the check mode instead: the units are
// built WITH RUST_VECQUAT (their bodies are the cpp_vq / vq_*_cpp references) and the glue in check mode
// (modern/rust_vecquat.cpp, RUST_VECQUAT_CHECK). Each case calls the public name on arena A and the reference body on
// arena B; both must agree (the public name must return and leave the C++ result), and the glue's own difference count
// is printed (0 with the plain module, more than 0 when the Rust is wrong). VQ_CHECK_EVERY / VQ_CHECK_FIRST (environment)
// set the glue's sampling ([Debug] RustVecquatCheckEvery / First in the game).
//
// --bench: nanoseconds per call of the hottest functions, C++ against Rust (default mode) or the check glue (check mode).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <stdarg.h>
#include <windows.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/math/matrix.h"
#ifdef VQ_CHECK_WRAPPER
#include "engine/rust/vecquat_rust.h"
#else
// The exports (the declarations of engine/rust/vecquat_rust.h without its reference classes, which need RUST_VECQUAT).
extern "C" {
float rs_vq_v2_len(const vector2 *self);
float rs_vq_v2_len_sq(const vector2 *self);
float rs_vq_v2_normalize(vector2 *self);
void rs_vq_v2_negate(vector2 *self);
void rs_vq_v3_get_major_axis(const vector3 *self, int *axis, int *u, int *v);
float rs_vq_v3_length_quick(const vector3 *self);
float rs_vq_v3_dot_xyz(const vector3 *self, float x, float y, float z);
int rs_vq_v3_is_zero(const vector3 *self);
int rs_vq_v3_is_valid(const vector3 *self);
void rs_vq_v3_normalized(const vector3 *self, vector3 *out);
void rs_vq_v3_normalized_or_x(const vector3 *self, vector3 *out);
void rs_vq_v3_negated_b(const vector3 *self, vector3 *out);
void rs_vq_v3_rotated(const vector3 *self, const matrix *m, vector3 *out);
void rs_vq_v3_unrotated(const vector3 *self, const matrix *m, vector3 *out);
void rs_vq_v3_normalize(vector3 *self);
float rs_vq_v3_normalize_length(vector3 *self);
void rs_vq_v3_normalize_safe(vector3 *self);
float rs_vq_v3_normalize_safe_length(vector3 *self);
void rs_vq_v3_negate(vector3 *self);
void rs_vq_v3_rotate(vector3 *self, const matrix *m);
void rs_vq_v3_unrotate(vector3 *self, const matrix *m);
void rs_vq_v3_zero(vector3 *self);
void rs_vq_v3_random_unit_vector(vector3 *self);
void rs_vq_v3_random_direction(vector3 *self);
void rs_vq_v3_random_direction_in_cone(vector3 *self, float min_z);
void rs_vq_v3_random_direction_in_cone_axis(vector3 *self, const vector3 *axis, float min_z);
float rs_vq_project_onto_normal(vector3 *out, const vector3 *v, const vector3 *n);
void rs_vq_remove_normal_component(vector3 *out, const vector3 *v, const vector3 *n);
float rs_vq_distance(const vector3 *a, const vector3 *b);
float rs_vq_distance_squared(const vector3 *a, const vector3 *b);
float rs_vq_distance_quick(const vector3 *a, const vector3 *b);
float rs_vq_dot_of_difference(const vector3 *a, const vector3 *b, const vector3 *c);
float rs_vq_normalized_dir(vector3 *out, const vector3 *a, const vector3 *b);
int rs_vq_near_equal(const vector3 *a, const vector3 *b);
void rs_vq_normal(vector3 *out, const vector3 *p0, const vector3 *p1, const vector3 *p2);
void rs_vq_perp(vector3 *out, const vector3 *p0, const vector3 *p1, const vector3 *p2);
float rs_vq_angle_and_axis(const vector3 *a, const vector3 *b, const vector3 *axis);
float rs_vq_direction_dot(const vector3 *dir, const vector3 *from, const vector3 *to);
void rs_vq_project_onto_plane(vector3 *out, const vector3 *v, const vector3 *n, const vector3 *p);
void rs_vq_rotate_about_axis(vector3 *out, const vector3 *v, float angle, const vector3 *origin, const vector3 *axis);
void rs_vq_rotate_towards(vector3 *out, const vector3 *from, const vector3 *to, float t);
void rs_vq_rotate_towards_unit(vector3 *out, const vector3 *from, const vector3 *to, float t);
void rs_vq_bounding_sphere(const vector3 *pts, int n, vector3 *center, float *radius);
float rs_vq_polygon_centroid(int n, const vector3 *verts, vector3 *centroid);
void rs_vq_world_to_local(vector3 *v, const vector3 *origin, const matrix *orient);
void rs_vq_local_to_world(vector3 *v, const vector3 *origin, const matrix *orient);
float rs_vq_v2_distance(const vector2 *a, const vector2 *b);
float rs_vq_v2_distance_squared(const vector2 *a, const vector2 *b);
float rs_vq_v2_dist_sq_to_line(const vector2 *p, const vector2 *a, const vector2 *b);
float rs_vq_v2_closest_point(const vector2 *p, const vector2 *a, const vector2 *b, vector2 *out);
bool rs_vq_v2_segment_circle(const vector2 *a, const vector2 *b, const vector2 *p, float margin, float *t);
void rs_vq_q_multiply(const quaternion *self, const quaternion *q, quaternion *out);
void rs_vq_cq_multiply(const cquat *self, const cquat *q, cquat *out);
void rs_vq_q_to_matrix(const quaternion *self, matrix *out);
void rs_vq_q_to_matrix_b(const quaternion *self, matrix *out);
void rs_vq_q_normalized(const quaternion *self, quaternion *out);
void rs_vq_q_conjugate(const quaternion *self, quaternion *out);
void rs_vq_q_log(const quaternion *self, quaternion *out);
void rs_vq_q_exp(const quaternion *self, quaternion *out);
void rs_vq_q_normalize(quaternion *self);
void rs_vq_q_negate_xyz(quaternion *self);
void rs_vq_q_log_in_place(quaternion *self);
void rs_vq_q_exp_in_place(quaternion *self);
void rs_vq_cq_normalized(const cquat *self, cquat *out);
void rs_vq_cq_conjugate(const cquat *self, cquat *out);
void rs_vq_cq_log(const cquat *self, cquat *out);
void rs_vq_cq_exp(const cquat *self, cquat *out);
void rs_vq_cq_normalize(cquat *self);
void rs_vq_cq_negate_xyz(cquat *self);
void rs_vq_cq_log_in_place(cquat *self);
void rs_vq_cq_exp_in_place(cquat *self);
void rs_vq_q_make_identity(quaternion *self);
float rs_vq_q_dot(const quaternion *a, const quaternion *b);
float rs_vq_cq_dot(const cquat *a, const cquat *b);
void rs_vq_q_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t);
void rs_vq_cq_slerp(cquat *out, const cquat *a, const cquat *b, float t);
void rs_vq_q_squad(quaternion *out, const quaternion *p, const quaternion *a, const quaternion *b, const quaternion *q, float t);
void rs_vq_cq_squad(quaternion *out, const cquat *p, const cquat *a, const cquat *b, const cquat *q, float t);
void rs_vq_q_log_of_delta(const quaternion *a, const quaternion *b, quaternion *out);
void rs_vq_cq_log_of_delta(const cquat *a, const cquat *b, cquat *out);
void rs_vq_cq_set(cquat *self, const quaternion *q);
extern unsigned long long rs_vecquat_counters[82];
}
#endif

// ---- What the linked units need ------------------------------------------------------------------------------------

#include "experimental/experimental.h"
static int exp_log_lines;
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    if (exp_log_lines++ < 40) {
        vprintf(fmt, ap);
        printf("\n");
    }
    va_end(ap);
}
int exp_ini_int(const char *, const char *key, int def)
{
    const char *e = !strcmp(key, "RustVecquatCheckEvery") ? getenv("VQ_CHECK_EVERY")
                    : !strcmp(key, "RustVecquatCheckFirst") ? getenv("VQ_CHECK_FIRST") : NULL;
    return e ? atoi(e) : def;
}
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

#ifdef VQ_CHECK_WRAPPER
unsigned long long rust_vecquat_differences();
void rust_vecquat_frame();
#else
// The shims (the glue's are the same calls; the glue is not linked in this mode).
#include <new>
extern "C" float rs_cb_vq_frand() { return frand(); }
extern "C" float rs_cb_vq_frand_range(float lo, float hi) { return frand_range(lo, hi); }
extern "C" void rs_cb_vq_matrix_set_from_forward(matrix *m, const vector3 *fwd) { m->set_from_forward(*fwd); }
extern "C" void rs_cb_vq_matrix_set_from_unit_forward(matrix *m, const vector3 *fwd) { m->set_from_unit_forward(*fwd); }
extern "C" void rs_cb_vq_matrix_from_angles(matrix *m, float p, float b, float h) { new (m) matrix(p, b, h); }
#endif

// ---- Random inputs ----------------------------------------------------------------------------------------------

static uint64_t rng_state = 1;
static uint32_t rnd()
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)(rng_state >> 11);
}
static float uni(float lo, float hi) { return lo + (hi - lo) * ((float)(rnd() & 0xffffff) / 16777216.0f); }
static float bits_f(uint32_t u) { float f; memcpy(&f, &u, 4); return f; }
static uint32_t fbits(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static bool feq(uint32_t a, uint32_t b)
{
    return a == b || (((a & 0x7f800000u) == 0x7f800000u && (a & 0x7fffffu)) && ((b & 0x7f800000u) == 0x7f800000u && (b & 0x7fffffu)));
}

static float rf()
{
    int k = rnd() % 100;
    if (k < 40) return uni(-1.0f, 1.0f);
    if (k < 57) return uni(-100.0f, 100.0f);
    if (k < 62) return 0.0f;
    if (k < 64) return -0.0f;
    if (k < 67) return 1.0f;
    if (k < 69) return -1.0f;
    if (k < 75) { uint32_t u = rnd() ^ (rnd() << 16); if (((u >> 23) & 0xff) == 0xff) u &= ~0x40000000u; return bits_f(u); }
    if (k < 79) return uni(-1e-3f, 1e-3f);
    if (k < 81) return bits_f((rnd() & 0x7fffff) | (rnd() & 1 ? 0x80000000u : 0));   // denormal
    if (k < 83) return rnd() & 1 ? INFINITY : -INFINITY;
    if (k < 84) return NAN;
    if (k < 87) return uni(-1e30f, 1e30f);
    if (k < 90) return uni(-1e-19f, 1e-19f);
    return uni(-2.0f, 2.0f);
}
static vector3 unit3()
{
    for (;;) {
        float x = uni(-1, 1), y = uni(-1, 1), z = uni(-1, 1);
        float l = sqrtf(x * x + y * y + z * z);
        if (l > 0.01f && l <= 1.0f)
            return vector3(x / l, y / l, z / l);
    }
}
static void fill_v3(vector3 *v)
{
    int k = rnd() % 8;
    if (k < 4) { v->x = rf(); v->y = rf(); v->z = rf(); return; }
    if (k < 6) { *v = unit3(); if (k == 5) { v->x += uni(-1e-4f, 1e-4f); v->z += uni(-1e-4f, 1e-4f); } return; }
    if (k < 7) { v->x = uni(-1000, 1000); v->y = uni(-1000, 1000); v->z = uni(-1000, 1000); return; }
    v->x = (float)(int)(rnd() % 7) - 3; v->y = (float)(int)(rnd() % 7) - 3; v->z = (float)(int)(rnd() % 7) - 3;
}
static void fill_q(quaternion *q)
{
    int k = rnd() % 10;
    if (k < 4 || k >= 7) {
        float x = uni(-1, 1), y = uni(-1, 1), z = uni(-1, 1), w = uni(-1, 1);
        float l = sqrtf(x * x + y * y + z * z + w * w);
        if (l < 1e-3f) { x = 0; y = 0; z = 0; w = 1; l = 1; }
        *q = quaternion(x / l, y / l, z / l, w / l);
        if (k >= 7) { q->x += uni(-1e-3f, 1e-3f); q->w += uni(-1e-3f, 1e-3f); }
        if (k == 9 && (rnd() & 1)) { q->x = q->y = q->z = 0; q->w = rnd() & 1 ? 1.0f : -1.0f; }
        return;
    }
    q->x = rf(); q->y = rf(); q->z = rf(); q->w = rf();
}
static short rs16()
{
    int k = rnd() % 10;
    if (k < 6) return (short)(rnd() & 0xffff);
    if (k < 8) return (short)((int)(rnd() % 7) - 3);
    if (k < 9) return (short)(rnd() & 1 ? -32768 : 32767);
    return (short)((int)(rnd() % 32767) - 16383);
}
static void fill_cq(cquat *c)
{
    int k = rnd() % 10;
    if (k < 5) {
        quaternion q;
        fill_q(&q);
        if (!(fabsf(q.x) <= 1.001f && fabsf(q.y) <= 1.001f && fabsf(q.z) <= 1.001f && fabsf(q.w) <= 1.001f))
            q = quaternion(0, 0, 0, 1);
        c->x = (short)(q.x * 16383.0f); c->y = (short)(q.y * 16383.0f); c->z = (short)(q.z * 16383.0f); c->w = (short)(q.w * 16383.0f);
        if (k == 4) { c->x += (short)((int)(rnd() % 5) - 2); c->w += (short)((int)(rnd() % 5) - 2); }
        return;
    }
    c->x = rs16(); c->y = rs16(); c->z = rs16(); c->w = rs16();
}
static void fill_m(float *m)
{
    int k = rnd() % 10;
    if (k < 4) {
        quaternion q;
        float x = uni(-1, 1), y = uni(-1, 1), z = uni(-1, 1), w = uni(-1, 1);
        float l = sqrtf(x * x + y * y + z * z + w * w);
        if (l < 1e-3f) { x = 0; y = 0; z = 0; w = 1; l = 1; }
        q = quaternion(x / l, y / l, z / l, w / l);
        float yy = 2 * q.y * q.y, zz = 2 * q.z * q.z, xx = 2 * q.x * q.x;
        float r[12] = { 1 - yy - zz, 2 * (q.x * q.y - q.w * q.z), 2 * (q.x * q.z + q.w * q.y), 2 * (q.x * q.y + q.w * q.z), 1 - xx - zz,
                        2 * (q.y * q.z - q.w * q.x), 2 * (q.x * q.z - q.w * q.y), 2 * (q.y * q.z + q.w * q.x), 1 - xx - yy, rf(), rf(), rf() };
        memcpy(m, r, sizeof r);
        if (k == 3) for (int i = 0; i < 9; i++) m[i] += uni(-1e-3f, 1e-3f);
        return;
    }
    if (k < 8) { for (int i = 0; i < 12; i++) m[i] = rf(); return; }
    for (int i = 0; i < 12; i++) m[i] = (i % 4 == 0 && i < 12) ? 1.0f : 0.0f;
    for (int i = 0; i < 12; i++) m[i] += uni(-1e-2f, 1e-2f);
}

// ---- The arena and the cases -------------------------------------------------------------------------------------

enum { NV = 6, NV2 = 6, NQ = 4, NM = 3, NF = 4, NC = 4, NI = 3 };
struct Arena {
    vector3 v[NV];
    vector2 v2[NV2];
    quaternion q[NQ];
    float m[NM][12];     // a matrix43's room (quaternion::to_matrix writes 48 bytes)
    float f[NF];
    cquat c[NC];
    int i[NI];
};
// The raw (exactly compared) part starts at c.
static const size_t RAW_OFF = offsetof(Arena, c);

static void fill(Arena *A)
{
    for (int k = 0; k < NV; k++) fill_v3(&A->v[k]);
    for (int k = 0; k < NV2; k++) { if (rnd() & 1) { A->v2[k].x = rf(); A->v2[k].y = rf(); } else { A->v2[k].x = uni(-10, 10); A->v2[k].y = uni(-10, 10); } }
    for (int k = 0; k < NQ; k++) fill_q(&A->q[k]);
    for (int k = 0; k < NM; k++) fill_m(A->m[k]);
    for (int k = 0; k < NF; k++) A->f[k] = rf();
    for (int k = 0; k < NC; k++) fill_cq(&A->c[k]);
    for (int k = 0; k < NI; k++) A->i[k] = (int)rnd();
}

struct Pick {
    int a, b, c, d, e;   // vector / vector2 indexes (0..5)
    int qa, qb, qc, qd, qe;   // quaternion / cquat indexes (0..3)
    int ma;              // matrix index (0..2)
    int fa;              // float index (0..3)
    float s, t, u;       // scalars: s any float, t a slerp fraction (finite, small), u a cone min_z
    int n;
};
struct Res {
    uint32_t w[4];
    int nw;
    bool raw;
};
static void put_f(Res *r, float f) { r->w[r->nw++] = fbits(f); }
static void put_i(Res *r, int i) { r->w[r->nw++] = (uint32_t)i; r->raw = true; }
static void put_v3(Res *r, const vector3 &v) { put_f(r, v.x); put_f(r, v.y); put_f(r, v.z); }
static void put_q(Res *r, const quaternion &q) { put_f(r, q.x); put_f(r, q.y); put_f(r, q.z); put_f(r, q.w); }
static void put_c(Res *r, const cquat &c) { uint32_t a[2]; memcpy(a, &c, 8); put_i(r, (int)a[0]); put_i(r, (int)a[1]); }

static int cq_sum(const cquat &c) { return (int)((unsigned)(c.x * c.x) + (unsigned)(c.y * c.y) + (unsigned)(c.z * c.z) + (unsigned)(c.w * c.w)); }

typedef void (*case_fn)(Arena *A, const Pick &p, bool rs, Res *r);
struct Case {
    const char *name;
    case_fn fn;
    bool rnd;                         // draws rand()
    int (*skip)(Arena *A, const Pick &p);   // non-zero: inputs the test leaves out (division by zero)
};

#define V(k) (&A->v[(k)])
#define V2(k) (&A->v2[(k)])
#define Q(k) (&A->q[(k)])
#define C(k) (&A->c[(k)])
#define M(k) ((matrix *)A->m[(k)])
#define F(k) (&A->f[(k)])
#define I(k) (&A->i[(k)])

static int no_skip(Arena *, const Pick &) { return 0; }
static int skip_cq_a(Arena *A, const Pick &p) { return cq_sum(*C(p.qa)) == 0; }
// bounding_sphere_from_points: the C++ reads extreme points it never set when a point does not beat the 1e8 start;
// the test keeps the points finite and inside it (and n >= 1), see the notes.
// vector3_near_equal: one case in two compares a vector with a copy moved by about the threshold.
static int prep_near(Arena *A, const Pick &p)
{
    if (p.n & 1) {
        *V(p.b) = *V(p.a);
        V(p.b)->x += uni(-2e-4f, 2e-4f);
        V(p.b)->z += uni(-2e-4f, 2e-4f);
    }
    return 0;
}
static int prep_bounding(Arena *A, const Pick &p)
{
    for (int k = 0; k < p.n; k++)
        for (int j = 0; j < 3; j++) {
            float &x = (&A->v[k].x)[j];
            if (!(fabsf(x) < 1e7f))
                x = uni(-1e4f, 1e4f);
        }
    return 0;
}

#ifndef VQ_CHECK_WRAPPER
#define VQX(p) (p)
#define RV2(k) V2(k)
#define RV(k) V(k)
#define RQ(k) Q(k)
#define RC(k) C(k)
#define ref_distance distance
#define ref_distance_squared distance_squared
#define ref_distance_quick distance_quick
#define ref_dot_of_difference dot_of_difference
#define ref_vector3_project_onto_normal vector3_project_onto_normal
#define ref_vector3_remove_normal_component vector3_remove_normal_component
#define ref_vector3_normalized_dir vector3_normalized_dir
#define ref_vector3_near_equal vector3_near_equal
#define ref_vector3_normal vector3_normal
#define ref_vector3_perp vector3_perp
#define ref_vector3_angle_and_axis vector3_angle_and_axis
#define ref_direction_dot direction_dot
#define ref_project_onto_plane project_onto_plane
#define ref_vector3_rotate_about_axis vector3_rotate_about_axis
#define ref_vector3_rotate_towards vector3_rotate_towards
#define ref_vector3_rotate_towards_unit vector3_rotate_towards_unit
#define ref_bounding_sphere_from_points bounding_sphere_from_points
#define ref_polygon_calc_centroid polygon_calc_centroid
#define ref_vector3_world_to_local vector3_world_to_local
#define ref_vector3_local_to_world vector3_local_to_world
#define ref_vector2_distance vector2_distance
#define ref_vector2_distance_squared vector2_distance_squared
#define ref_vector2_dist_sq_to_line vector2_dist_sq_to_line
#define ref_vector2_closest_point_on_segment vector2_closest_point_on_segment
#define ref_vector2_segment_circle_intersect vector2_segment_circle_intersect
#define ref_quaternion_dot quaternion_dot
#define ref_cquat_dot cquat_dot
#define ref_quaternion_slerp quaternion_slerp
#define ref_cquat_slerp cquat_slerp
#define ref_quaternion_squad quaternion_squad
#define ref_cquat_squad cquat_squad
#define ref_quaternion_log_of_delta quaternion_log_of_delta
#define ref_cquat_log_of_delta cquat_log_of_delta
#else
#define VQX(p) vq(p)
#define RV2(k) vq(V2(k))
#define RV(k) vq(V(k))
#define RQ(k) vq(Q(k))
#define RC(k) vq(C(k))
#define ref_distance cpp_vq_distance
#define ref_distance_squared cpp_vq_distance_squared
#define ref_distance_quick cpp_vq_distance_quick
#define ref_dot_of_difference cpp_vq_dot_of_difference
#define ref_vector3_project_onto_normal cpp_vq_vector3_project_onto_normal
#define ref_vector3_remove_normal_component cpp_vq_vector3_remove_normal_component
#define ref_vector3_normalized_dir cpp_vq_vector3_normalized_dir
#define ref_vector3_near_equal cpp_vq_vector3_near_equal
#define ref_vector3_normal cpp_vq_vector3_normal
#define ref_vector3_perp cpp_vq_vector3_perp
#define ref_vector3_angle_and_axis cpp_vq_vector3_angle_and_axis
#define ref_direction_dot cpp_vq_direction_dot
#define ref_project_onto_plane cpp_vq_project_onto_plane
#define ref_vector3_rotate_about_axis cpp_vq_vector3_rotate_about_axis
#define ref_vector3_rotate_towards cpp_vq_vector3_rotate_towards
#define ref_vector3_rotate_towards_unit cpp_vq_vector3_rotate_towards_unit
#define ref_bounding_sphere_from_points cpp_vq_bounding_sphere_from_points
#define ref_polygon_calc_centroid cpp_vq_polygon_calc_centroid
#define ref_vector3_world_to_local cpp_vq_vector3_world_to_local
#define ref_vector3_local_to_world cpp_vq_vector3_local_to_world
#define ref_vector2_distance cpp_vq_vector2_distance
#define ref_vector2_distance_squared cpp_vq_vector2_distance_squared
#define ref_vector2_dist_sq_to_line cpp_vq_vector2_dist_sq_to_line
#define ref_vector2_closest_point_on_segment cpp_vq_vector2_closest_point_on_segment
#define ref_vector2_segment_circle_intersect cpp_vq_vector2_segment_circle_intersect
#define ref_quaternion_dot cpp_vq_quaternion_dot
#define ref_cquat_dot cpp_vq_cquat_dot
#define ref_quaternion_slerp cpp_vq_quaternion_slerp
#define ref_cquat_slerp cpp_vq_cquat_slerp
#define ref_quaternion_squad cpp_vq_quaternion_squad
#define ref_cquat_squad cpp_vq_cquat_squad
#define ref_quaternion_log_of_delta cpp_vq_quaternion_log_of_delta
#define ref_cquat_log_of_delta cpp_vq_cquat_log_of_delta
#endif

// In the default mode the "other side" is the Rust export; in check mode it is the public name. OS_* give it.
#ifndef VQ_CHECK_WRAPPER
#define OS_F(rsx, pubx) (rsx)
#define OS_V(rsx, pubx) rsx
#else
#define OS_F(rsx, pubx) (pubx)
#define OS_V(rsx, pubx) pubx
#endif

#define ENTRY(name, body) { name, [](Arena *A, const Pick &p, bool rs, Res *r) { (void)A; (void)p; (void)r; body; }, false, no_skip }
#define ENTRY_R(name, body) { name, [](Arena *A, const Pick &p, bool rs, Res *r) { (void)A; (void)p; (void)r; body; }, true, no_skip }
#define ENTRY_S(name, skipfn, body) { name, [](Arena *A, const Pick &p, bool rs, Res *r) { (void)A; (void)p; (void)r; body; }, false, skipfn }
// Float result: C++ (reference) expression, Rust expression, public expression.
#define RES_F(cpp, rsx, pubx) put_f(r, rs ? OS_F(rsx, pubx) : (cpp))
#define RES_I(cpp, rsx, pubx) put_i(r, rs ? (int)OS_F(rsx, pubx) : (int)(cpp))
#define DO(cpp, rsx, pubx) do { if (rs) { OS_V(rsx, pubx); } else { cpp; } } while (0)

static const Case cases[] = {
    ENTRY("vector2::len", RES_F(RV2(p.a)->len(), rs_vq_v2_len(V2(p.a)), V2(p.a)->len())),
    ENTRY("vector2::len_sq", RES_F(RV2(p.a)->len_sq(), rs_vq_v2_len_sq(V2(p.a)), V2(p.a)->len_sq())),
    ENTRY("vector2::normalize", RES_F(RV2(p.a)->normalize(), rs_vq_v2_normalize(V2(p.a)), V2(p.a)->normalize())),
    ENTRY("vector2::negate", DO(RV2(p.a)->negate(), rs_vq_v2_negate(V2(p.a)), V2(p.a)->negate())),
    ENTRY("vector3::get_major_axis", DO(RV(p.a)->get_major_axis(I(0), I(p.n % 3), I(2)), rs_vq_v3_get_major_axis(V(p.a), I(0), I(p.n % 3), I(2)),
                                        V(p.a)->get_major_axis(I(0), I(p.n % 3), I(2)))),
    ENTRY("vector3::length_quick", RES_F(RV(p.a)->length_quick(), rs_vq_v3_length_quick(V(p.a)), V(p.a)->length_quick())),
    ENTRY("vector3::dot_xyz", RES_F(RV(p.a)->dot_xyz(p.s, A->f[1], A->f[2]), rs_vq_v3_dot_xyz(V(p.a), p.s, A->f[1], A->f[2]),
                                    V(p.a)->dot_xyz(p.s, A->f[1], A->f[2]))),
    ENTRY("vector3::is_zero", RES_I(RV(p.a)->is_zero(), rs_vq_v3_is_zero(V(p.a)), V(p.a)->is_zero())),
    ENTRY("vector3::is_valid", RES_I(RV(p.a)->is_valid(), rs_vq_v3_is_valid(V(p.a)), V(p.a)->is_valid())),
    ENTRY("vector3::normalized", { vector3 o; DO(o = RV(p.a)->normalized(), rs_vq_v3_normalized(V(p.a), &o), o = V(p.a)->normalized()); put_v3(r, o); }),
    ENTRY("vector3::normalized_or_x", { vector3 o; DO(o = RV(p.a)->normalized_or_x(), rs_vq_v3_normalized_or_x(V(p.a), &o), o = V(p.a)->normalized_or_x()); put_v3(r, o); }),
    ENTRY("vector3::negated_b", { vector3 o; DO(o = RV(p.a)->negated_b(), rs_vq_v3_negated_b(V(p.a), &o), o = V(p.a)->negated_b()); put_v3(r, o); }),
    ENTRY("vector3::rotated", { vector3 o; DO(o = RV(p.a)->rotated(*M(p.ma)), rs_vq_v3_rotated(V(p.a), M(p.ma), &o), o = V(p.a)->rotated(*M(p.ma))); put_v3(r, o); }),
    ENTRY("vector3::unrotated", { vector3 o; DO(o = RV(p.a)->unrotated(*M(p.ma)), rs_vq_v3_unrotated(V(p.a), M(p.ma), &o), o = V(p.a)->unrotated(*M(p.ma))); put_v3(r, o); }),
    ENTRY("vector3::normalize", DO(RV(p.a)->normalize(), rs_vq_v3_normalize(V(p.a)), V(p.a)->normalize())),
    ENTRY("vector3::normalize_length", RES_F(RV(p.a)->normalize_length(), rs_vq_v3_normalize_length(V(p.a)), V(p.a)->normalize_length())),
    ENTRY("vector3::normalize_safe", DO(RV(p.a)->normalize_safe(), rs_vq_v3_normalize_safe(V(p.a)), V(p.a)->normalize_safe())),
    ENTRY("vector3::normalize_safe_length", RES_F(RV(p.a)->normalize_safe_length(), rs_vq_v3_normalize_safe_length(V(p.a)), V(p.a)->normalize_safe_length())),
    ENTRY("vector3::negate", DO(RV(p.a)->negate(), rs_vq_v3_negate(V(p.a)), V(p.a)->negate())),
    // rotate / unrotate: one case in four rotates a row of the matrix itself (v.rotate(m) with v inside m).
    ENTRY("vector3::rotate", { vector3 *v = (p.n & 3) == 0 ? (vector3 *)&A->m[p.ma][3 * (p.b % 3)] : V(p.a);
                               DO(VQX(v)->rotate(*M(p.ma)), rs_vq_v3_rotate(v, M(p.ma)), v->rotate(*M(p.ma))); }),
    ENTRY("vector3::unrotate", { vector3 *v = (p.n & 3) == 0 ? (vector3 *)&A->m[p.ma][3 * (p.b % 3)] : V(p.a);
                                 DO(VQX(v)->unrotate(*M(p.ma)), rs_vq_v3_unrotate(v, M(p.ma)), v->unrotate(*M(p.ma))); }),
    ENTRY("vector3::zero", DO(RV(p.a)->zero(), rs_vq_v3_zero(V(p.a)), V(p.a)->zero())),
    ENTRY_R("vector3::random_unit_vector", DO(RV(p.a)->random_unit_vector(), rs_vq_v3_random_unit_vector(V(p.a)), V(p.a)->random_unit_vector())),
    ENTRY_R("vector3::random_direction", DO(RV(p.a)->random_direction(), rs_vq_v3_random_direction(V(p.a)), V(p.a)->random_direction())),
    ENTRY_R("vector3::random_direction_in_cone", DO(RV(p.a)->random_direction_in_cone(p.u), rs_vq_v3_random_direction_in_cone(V(p.a), p.u),
                                                    V(p.a)->random_direction_in_cone(p.u))),
#ifndef VQ_CHECK_WRAPPER
    ENTRY_R("vector3::random_direction_in_cone_axis", { vector3 ax = *V(p.b);
            DO(V(p.a)->random_direction_in_cone_axis(ax, p.u), rs_vq_v3_random_direction_in_cone_axis(V(p.a), &ax, p.u), (void)0); }),
#else
    ENTRY_R("vector3::random_direction_in_cone_axis", { vector3 ax = *V(p.b);
            DO(RV(p.a)->random_direction_in_cone_axis(vq_vector3_cpp(ax), p.u), (void)0, V(p.a)->random_direction_in_cone_axis(ax, p.u)); }),
#endif
    ENTRY("vector3_project_onto_normal", RES_F(ref_vector3_project_onto_normal(RV(p.a), RV(p.b), RV(p.c)), rs_vq_project_onto_normal(V(p.a), V(p.b), V(p.c)),
                                               vector3_project_onto_normal(V(p.a), V(p.b), V(p.c)))),
    ENTRY("vector3_remove_normal_component", DO(ref_vector3_remove_normal_component(RV(p.a), RV(p.b), RV(p.c)), rs_vq_remove_normal_component(V(p.a), V(p.b), V(p.c)),
                                                vector3_remove_normal_component(V(p.a), V(p.b), V(p.c)))),
    ENTRY("distance", RES_F(ref_distance(RV(p.a), RV(p.b)), rs_vq_distance(V(p.a), V(p.b)), distance(V(p.a), V(p.b)))),
    ENTRY("distance_squared", RES_F(ref_distance_squared(RV(p.a), RV(p.b)), rs_vq_distance_squared(V(p.a), V(p.b)), distance_squared(V(p.a), V(p.b)))),
    ENTRY("distance_quick", RES_F(ref_distance_quick(RV(p.a), RV(p.b)), rs_vq_distance_quick(V(p.a), V(p.b)), distance_quick(V(p.a), V(p.b)))),
    ENTRY("dot_of_difference", RES_F(ref_dot_of_difference(RV(p.a), RV(p.b), RV(p.c)), rs_vq_dot_of_difference(V(p.a), V(p.b), V(p.c)),
                                     dot_of_difference(V(p.a), V(p.b), V(p.c)))),
    ENTRY("vector3_normalized_dir", RES_F(ref_vector3_normalized_dir(RV(p.a), RV(p.b), RV(p.c)), rs_vq_normalized_dir(V(p.a), V(p.b), V(p.c)),
                                          vector3_normalized_dir(V(p.a), V(p.b), V(p.c)))),
    ENTRY_S("vector3_near_equal", prep_near, RES_I(ref_vector3_near_equal(RV(p.a), RV(p.b)), rs_vq_near_equal(V(p.a), V(p.b)),
                                                  vector3_near_equal(V(p.a), V(p.b)))),
    ENTRY("vector3_normal", DO(ref_vector3_normal(RV(p.a), RV(p.b), RV(p.c), RV(p.d)), rs_vq_normal(V(p.a), V(p.b), V(p.c), V(p.d)),
                               vector3_normal(V(p.a), V(p.b), V(p.c), V(p.d)))),
    ENTRY("vector3_perp", DO(ref_vector3_perp(RV(p.a), RV(p.b), RV(p.c), RV(p.d)), rs_vq_perp(V(p.a), V(p.b), V(p.c), V(p.d)),
                             vector3_perp(V(p.a), V(p.b), V(p.c), V(p.d)))),
    ENTRY("vector3_angle_and_axis", RES_F(ref_vector3_angle_and_axis(RV(p.a), RV(p.b), RV(p.c)), rs_vq_angle_and_axis(V(p.a), V(p.b), V(p.c)),
                                          vector3_angle_and_axis(V(p.a), V(p.b), V(p.c)))),
    ENTRY("direction_dot", RES_F(ref_direction_dot(RV(p.a), RV(p.b), RV(p.c)), rs_vq_direction_dot(V(p.a), V(p.b), V(p.c)),
                                 direction_dot(V(p.a), V(p.b), V(p.c)))),
    ENTRY("project_onto_plane", DO(ref_project_onto_plane(RV(p.a), RV(p.b), RV(p.c), RV(p.d)), rs_vq_project_onto_plane(V(p.a), V(p.b), V(p.c), V(p.d)),
                                   project_onto_plane(V(p.a), V(p.b), V(p.c), V(p.d)))),
    ENTRY("vector3_rotate_about_axis", DO(ref_vector3_rotate_about_axis(RV(p.a), RV(p.b), p.s, RV(p.c), RV(p.d)),
                                          rs_vq_rotate_about_axis(V(p.a), V(p.b), p.s, V(p.c), V(p.d)),
                                          vector3_rotate_about_axis(V(p.a), V(p.b), p.s, V(p.c), V(p.d)))),
    ENTRY("vector3_rotate_towards", DO(ref_vector3_rotate_towards(RV(p.a), RV(p.b), RV(p.c), p.s), rs_vq_rotate_towards(V(p.a), V(p.b), V(p.c), p.s),
                                       vector3_rotate_towards(V(p.a), V(p.b), V(p.c), p.s))),
    ENTRY("vector3_rotate_towards_unit", DO(ref_vector3_rotate_towards_unit(RV(p.a), RV(p.b), RV(p.c), p.s), rs_vq_rotate_towards_unit(V(p.a), V(p.b), V(p.c), p.s),
                                            vector3_rotate_towards_unit(V(p.a), V(p.b), V(p.c), p.s))),
    ENTRY_S("bounding_sphere_from_points", prep_bounding,
            DO(ref_bounding_sphere_from_points(RV(0), p.n, RV(p.a), F(p.fa)), rs_vq_bounding_sphere(V(0), p.n, V(p.a), F(p.fa)),
               bounding_sphere_from_points(V(0), p.n, V(p.a), F(p.fa)))),
    ENTRY("polygon_calc_centroid", RES_F(ref_polygon_calc_centroid(p.n, RV(0), RV(p.a)), rs_vq_polygon_centroid(p.n, V(0), V(p.a)),
                                         polygon_calc_centroid(p.n, V(0), V(p.a)))),
    ENTRY("vector3_world_to_local", DO(ref_vector3_world_to_local(RV(p.a), RV(p.b), M(p.ma)), rs_vq_world_to_local(V(p.a), V(p.b), M(p.ma)),
                                       vector3_world_to_local(V(p.a), V(p.b), M(p.ma)))),
    ENTRY("vector3_local_to_world", DO(ref_vector3_local_to_world(RV(p.a), RV(p.b), M(p.ma)), rs_vq_local_to_world(V(p.a), V(p.b), M(p.ma)),
                                       vector3_local_to_world(V(p.a), V(p.b), M(p.ma)))),
    ENTRY("vector2_distance", RES_F(ref_vector2_distance(RV2(p.a), RV2(p.b)), rs_vq_v2_distance(V2(p.a), V2(p.b)), vector2_distance(V2(p.a), V2(p.b)))),
    ENTRY("vector2_distance_squared", RES_F(ref_vector2_distance_squared(RV2(p.a), RV2(p.b)), rs_vq_v2_distance_squared(V2(p.a), V2(p.b)),
                                            vector2_distance_squared(V2(p.a), V2(p.b)))),
    ENTRY("vector2_dist_sq_to_line", RES_F(ref_vector2_dist_sq_to_line(RV2(p.a), RV2(p.b), RV2(p.c)), rs_vq_v2_dist_sq_to_line(V2(p.a), V2(p.b), V2(p.c)),
                                           vector2_dist_sq_to_line(V2(p.a), V2(p.b), V2(p.c)))),
    ENTRY("vector2_closest_point_on_segment", RES_F(ref_vector2_closest_point_on_segment(RV2(p.a), RV2(p.b), RV2(p.c), RV2(p.d)),
                                                    rs_vq_v2_closest_point(V2(p.a), V2(p.b), V2(p.c), V2(p.d)),
                                                    vector2_closest_point_on_segment(V2(p.a), V2(p.b), V2(p.c), V2(p.d)))),
    ENTRY("vector2_segment_circle_intersect", RES_I(ref_vector2_segment_circle_intersect(RV2(p.a), RV2(p.b), RV2(p.c), p.s, F(p.fa)),
                                                    rs_vq_v2_segment_circle(V2(p.a), V2(p.b), V2(p.c), p.s, F(p.fa)),
                                                    vector2_segment_circle_intersect(V2(p.a), V2(p.b), V2(p.c), p.s, F(p.fa)))),
    ENTRY("quaternion::multiply", { quaternion o; DO(o = RQ(p.qa)->multiply(*RQ(p.qb)), rs_vq_q_multiply(Q(p.qa), Q(p.qb), &o), o = Q(p.qa)->multiply(*Q(p.qb))); put_q(r, o); }),
    ENTRY("cquat::multiply", { cquat o; DO(o = RC(p.qa)->multiply(*RC(p.qb)), rs_vq_cq_multiply(C(p.qa), C(p.qb), &o), o = C(p.qa)->multiply(*C(p.qb))); put_c(r, o); }),
    ENTRY("quaternion::to_matrix", DO(RQ(p.qa)->to_matrix(M(p.ma)), rs_vq_q_to_matrix(Q(p.qa), M(p.ma)), Q(p.qa)->to_matrix(M(p.ma)))),
    ENTRY("quaternion::to_matrix_b", DO(RQ(p.qa)->to_matrix_b(M(p.ma)), rs_vq_q_to_matrix_b(Q(p.qa), M(p.ma)), Q(p.qa)->to_matrix_b(M(p.ma)))),
    ENTRY("quaternion::normalized", { quaternion o; DO(o = RQ(p.qa)->normalized(), rs_vq_q_normalized(Q(p.qa), &o), o = Q(p.qa)->normalized()); put_q(r, o); }),
    ENTRY("quaternion::conjugate", { quaternion o; DO(o = RQ(p.qa)->conjugate(), rs_vq_q_conjugate(Q(p.qa), &o), o = Q(p.qa)->conjugate()); put_q(r, o); }),
    ENTRY("quaternion::log", { quaternion o; DO(o = RQ(p.qa)->log(), rs_vq_q_log(Q(p.qa), &o), o = Q(p.qa)->log()); put_q(r, o); }),
    ENTRY("quaternion::exp", { quaternion o; DO(o = RQ(p.qa)->exp(), rs_vq_q_exp(Q(p.qa), &o), o = Q(p.qa)->exp()); put_q(r, o); }),
    ENTRY("quaternion::normalize", DO(RQ(p.qa)->normalize(), rs_vq_q_normalize(Q(p.qa)), Q(p.qa)->normalize())),
    ENTRY("quaternion::negate_xyz", DO(RQ(p.qa)->negate_xyz(), rs_vq_q_negate_xyz(Q(p.qa)), Q(p.qa)->negate_xyz())),
    ENTRY("quaternion::log_in_place", DO(RQ(p.qa)->log_in_place(), rs_vq_q_log_in_place(Q(p.qa)), Q(p.qa)->log_in_place())),
    ENTRY("quaternion::exp_in_place", DO(RQ(p.qa)->exp_in_place(), rs_vq_q_exp_in_place(Q(p.qa)), Q(p.qa)->exp_in_place())),
    ENTRY_S("cquat::normalized", skip_cq_a, { cquat o; DO(o = RC(p.qa)->normalized(), rs_vq_cq_normalized(C(p.qa), &o), o = C(p.qa)->normalized()); put_c(r, o); }),
    ENTRY("cquat::conjugate", { cquat o; DO(o = RC(p.qa)->conjugate(), rs_vq_cq_conjugate(C(p.qa), &o), o = C(p.qa)->conjugate()); put_c(r, o); }),
    ENTRY("cquat::log", { cquat o; DO(o = RC(p.qa)->log(), rs_vq_cq_log(C(p.qa), &o), o = C(p.qa)->log()); put_c(r, o); }),
    ENTRY("cquat::exp", { cquat o; DO(o = RC(p.qa)->exp(), rs_vq_cq_exp(C(p.qa), &o), o = C(p.qa)->exp()); put_c(r, o); }),
    ENTRY_S("cquat::normalize", skip_cq_a, DO(RC(p.qa)->normalize(), rs_vq_cq_normalize(C(p.qa)), C(p.qa)->normalize())),
    ENTRY("cquat::negate_xyz", DO(RC(p.qa)->negate_xyz(), rs_vq_cq_negate_xyz(C(p.qa)), C(p.qa)->negate_xyz())),
    ENTRY("cquat::log_in_place", DO(RC(p.qa)->log_in_place(), rs_vq_cq_log_in_place(C(p.qa)), C(p.qa)->log_in_place())),
    ENTRY("cquat::exp_in_place", DO(RC(p.qa)->exp_in_place(), rs_vq_cq_exp_in_place(C(p.qa)), C(p.qa)->exp_in_place())),
    ENTRY("quaternion::make_identity", DO(RQ(p.qa)->make_identity(), rs_vq_q_make_identity(Q(p.qa)), Q(p.qa)->make_identity())),
    ENTRY("quaternion_dot", RES_F(ref_quaternion_dot(RQ(p.qa), RQ(p.qb)), rs_vq_q_dot(Q(p.qa), Q(p.qb)), quaternion_dot(Q(p.qa), Q(p.qb)))),
    ENTRY("cquat_dot", RES_F(ref_cquat_dot(RC(p.qa), RC(p.qb)), rs_vq_cq_dot(C(p.qa), C(p.qb)), cquat_dot(C(p.qa), C(p.qb)))),
    ENTRY("quaternion_slerp", DO(ref_quaternion_slerp(RQ(p.qa), RQ(p.qb), RQ(p.qc), p.t), rs_vq_q_slerp(Q(p.qa), Q(p.qb), Q(p.qc), p.t),
                                 quaternion_slerp(Q(p.qa), Q(p.qb), Q(p.qc), p.t))),
    ENTRY("cquat_slerp", DO(ref_cquat_slerp(RC(p.qa), RC(p.qb), RC(p.qc), p.t), rs_vq_cq_slerp(C(p.qa), C(p.qb), C(p.qc), p.t),
                            cquat_slerp(C(p.qa), C(p.qb), C(p.qc), p.t))),
    ENTRY("quaternion_squad", DO(ref_quaternion_squad(RQ(p.qa), RQ(p.qb), RQ(p.qc), RQ(p.qd), RQ(p.qe), p.t),
                                 rs_vq_q_squad(Q(p.qa), Q(p.qb), Q(p.qc), Q(p.qd), Q(p.qe), p.t),
                                 quaternion_squad(Q(p.qa), Q(p.qb), Q(p.qc), Q(p.qd), Q(p.qe), p.t))),
    ENTRY("cquat_squad", DO(ref_cquat_squad(RQ(p.qa), RC(p.qb), RC(p.qc), RC(p.qd), RC(p.qe), p.t),
                            rs_vq_cq_squad(Q(p.qa), C(p.qb), C(p.qc), C(p.qd), C(p.qe), p.t),
                            cquat_squad(Q(p.qa), C(p.qb), C(p.qc), C(p.qd), C(p.qe), p.t))),
    ENTRY("quaternion_log_of_delta", { quaternion o; DO(o = ref_quaternion_log_of_delta(RQ(p.qa), RQ(p.qb)), rs_vq_q_log_of_delta(Q(p.qa), Q(p.qb), &o),
                                                        o = quaternion_log_of_delta(Q(p.qa), Q(p.qb))); put_q(r, o); }),
    ENTRY_S("cquat_log_of_delta", skip_cq_a, { cquat o; DO(o = ref_cquat_log_of_delta(RC(p.qa), RC(p.qb)), rs_vq_cq_log_of_delta(C(p.qa), C(p.qb), &o),
                                                          o = cquat_log_of_delta(C(p.qa), C(p.qb))); put_c(r, o); }),
    ENTRY("cquat::set", DO(RC(p.qa)->set(*RQ(p.qb)), rs_vq_cq_set(C(p.qa), Q(p.qb)), C(p.qa)->set(*Q(p.qb)))),
};
static const int NCASES = sizeof cases / sizeof cases[0];
static_assert(sizeof cases / sizeof cases[0] == 81, "difftest: one case per ported function");

static float pick_t()
{
    int k = rnd() % 10;
    if (k == 0) return 0.0f;
    if (k == 1) return 1.0f;
    if (k == 2) return (float)(int)(rnd() % 5) - 2;
    if (k == 3) return uni(-1e-6f, 1e-6f);
    return uni(-2.0f, 3.0f);
}
static void pick(Pick *p)
{
    p->a = rnd() % NV; p->b = rnd() % NV; p->c = rnd() % NV; p->d = rnd() % NV; p->e = rnd() % NV;
    p->qa = rnd() % NQ; p->qb = rnd() % NQ; p->qc = rnd() % NQ; p->qd = rnd() % NQ; p->qe = rnd() % NQ;
    p->ma = rnd() % NM;
    p->fa = rnd() % NF;
    p->s = rnd() % 4 ? uni(-7.0f, 7.0f) : rf();
    p->t = pick_t();
    p->u = rnd() % 4 ? uni(-1.0f, 1.0f) : rf();
    p->n = (int)(rnd() % 7);   // 0..6 points (polygon); the bounding sphere uses 1..6
}

static bool compare_arenas(const Arena &a, const Arena &b, char *why, size_t cap)
{
    const unsigned char *x = (const unsigned char *)&a, *y = (const unsigned char *)&b;
    for (size_t o = 0; o < RAW_OFF; o += 4) {
        uint32_t u, v;
        memcpy(&u, x + o, 4);
        memcpy(&v, y + o, 4);
        if (!feq(u, v)) {
            snprintf(why, cap, "arena +%u: cpp %08x rs %08x", (unsigned)o, u, v);
            return false;
        }
    }
    if (memcmp(x + RAW_OFF, y + RAW_OFF, sizeof(Arena) - RAW_OFF)) {
        size_t o = RAW_OFF;
        while (x[o] == y[o]) o++;
        snprintf(why, cap, "arena raw +%u: cpp %02x rs %02x", (unsigned)o, x[o], y[o]);
        return false;
    }
    return true;
}

static double now_s()
{
    LARGE_INTEGER f, c;
    QueryPerformanceFrequency(&f);
    QueryPerformanceCounter(&c);
    return (double)c.QuadPart / (double)f.QuadPart;
}

static volatile float sink;
static void bench()
{
    static vector3 vs[1024];
    static matrix ms[16];
    static quaternion qs[64];
    static cquat cs[64];
    for (int i = 0; i < 1024; i++) vs[i] = unit3();
    for (int i = 0; i < 16; i++) { float m[12]; fill_m(m); if (!isfinite(m[0])) for (int k = 0; k < 12; k++) m[k] = k % 4 == 0; memcpy(&ms[i], m, 36); }
    for (int i = 0; i < 64; i++) { fill_q(&qs[i]); qs[i].normalize(); cquat c; c.set(qs[i]); cs[i] = c; }
    const int N = 2000000;
    struct { const char *name; void (*cpp)(int); void (*rs)(int); } b[] = {
        { "vector3::rotate", [](int i) { vs[i & 1023].rotate(ms[i & 15]); },
#ifndef VQ_CHECK_WRAPPER
          [](int i) { rs_vq_v3_rotate(&vs[i & 1023], &ms[i & 15]); } },
#else
          [](int i) { vq(&vs[i & 1023])->rotate(ms[i & 15]); } },
#endif
        { "vector3::normalize", [](int i) { vs[i & 1023].normalize(); },
#ifndef VQ_CHECK_WRAPPER
          [](int i) { rs_vq_v3_normalize(&vs[i & 1023]); } },
#else
          [](int i) { vq(&vs[i & 1023])->normalize(); } },
#endif
        { "distance", [](int i) { sink = distance(&vs[i & 1023], &vs[(i + 7) & 1023]); },
#ifndef VQ_CHECK_WRAPPER
          [](int i) { sink = rs_vq_distance(&vs[i & 1023], &vs[(i + 7) & 1023]); } },
#else
          [](int i) { sink = cpp_vq_distance(vq(&vs[i & 1023]), vq(&vs[(i + 7) & 1023])); } },
#endif
        { "cquat_slerp", [](int i) { cquat o; cquat_slerp(&o, &cs[i & 63], &cs[(i + 1) & 63], 0.3f); sink = o.w; },
#ifndef VQ_CHECK_WRAPPER
          [](int i) { cquat o; rs_vq_cq_slerp(&o, &cs[i & 63], &cs[(i + 1) & 63], 0.3f); sink = o.w; } },
#else
          [](int i) { vq_cquat_cpp o; cpp_vq_cquat_slerp(&o, vq(&cs[i & 63]), vq(&cs[(i + 1) & 63]), 0.3f); sink = o.w; } },
#endif
        { "quaternion::to_matrix", [](int i) { matrix43 m; qs[i & 63].to_matrix((matrix *)&m); sink = m.m[1][1]; },
#ifndef VQ_CHECK_WRAPPER
          [](int i) { matrix43 m; rs_vq_q_to_matrix(&qs[i & 63], (matrix *)&m); sink = m.m[1][1]; } },
#else
          [](int i) { matrix43 m; vq(&qs[i & 63])->to_matrix((matrix *)&m); sink = m.m[1][1]; } },
#endif
    };
#ifndef VQ_CHECK_WRAPPER
    const char *cols = "C++ (public) / Rust export";
#else
    const char *cols = "check glue (public) / C++ reference";
#endif
    printf("bench (%d calls each; ns per call, %s):\n", N, cols);
    for (auto &e : b) {
        for (int i = 0; i < 10000; i++) { e.cpp(i); e.rs(i); }
        double t0 = now_s();
        for (int i = 0; i < N; i++) e.cpp(i);
        double t1 = now_s();
        for (int i = 0; i < N; i++) e.rs(i);
        double t2 = now_s();
        printf("  %-24s %7.2f / %7.2f\n", e.name, (t1 - t0) * 1e9 / N, (t2 - t1) * 1e9 / N);
        for (int i = 0; i < 1024; i++) vs[i] = unit3();
    }
}

int main(int argc, char **argv)
{
    int ncases = argc > 1 ? atoi(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    bool do_bench = argc > 3 && !strcmp(argv[3], "--bench");
    rng_state = seed * 0x9E3779B97F4A7C15ull + 12345;
    srand((unsigned)seed);
#ifdef VQ_CHECK_WRAPPER
    rust_vecquat_frame();   // reads the sampling settings (VQ_CHECK_EVERY / VQ_CHECK_FIRST)
#endif
    if (do_bench) {
        bench();
        return 0;
    }
    long long total_diff = 0, total = 0, skipped = 0;
    static Arena A, B, A0;
    const char *only = getenv("VQ_ONLY");   // one function (tools/rust-vecquat-difftest.mjs --mutate)
    for (int f = 0; f < NCASES; f++) {
        if (only && strcmp(only, cases[f].name))
            continue;
        long long diffs = 0, n = 0;
        int shown = 0;
        for (int k = 0; k < ncases; k++) {
            Pick p;
            fill(&A);
            pick(&p);
            if (cases[f].skip == prep_bounding && p.n == 0)
                p.n = 1 + (int)(rnd() % 6);
            if (cases[f].skip(&A, p)) {
                skipped++;
                continue;
            }
            A0 = A;
            B = A;
            Res rc = {}, rr = {};
            repro_rand_state s0, s1, s2;
            repro_rand_get(&s0);
            cases[f].fn(&A, p, false, &rc);
            repro_rand_get(&s1);
            repro_rand_set(&s0);
            cases[f].fn(&B, p, true, &rr);
            repro_rand_get(&s2);
            n++;
            char why[160] = "";
            bool ok = rc.nw == rr.nw;
            for (int i = 0; ok && i < rc.nw; i++)
                if (rc.raw ? rc.w[i] != rr.w[i] : !feq(rc.w[i], rr.w[i])) {
                    snprintf(why, sizeof why, "result[%d]: cpp %08x rs %08x", i, rc.w[i], rr.w[i]);
                    ok = false;
                }
            if (ok && !compare_arenas(A, B, why, sizeof why))
                ok = false;
            if (ok && (s1.holdrand != s2.holdrand || s1.calls != s2.calls)) {
                snprintf(why, sizeof why, "rand: cpp %08x (%u) rs %08x (%u)", s1.holdrand, s1.calls - s0.calls, s2.holdrand, s2.calls - s0.calls);
                ok = false;
            }
            if (!ok) {
                diffs++;
                if (shown++ < 3) {
                    printf("  %s case %d: %s; picks a%d b%d c%d d%d q%d,%d,%d m%d f%d n%d s %08x t %08x u %08x\n", cases[f].name, k, why,
                           p.a, p.b, p.c, p.d, p.qa, p.qb, p.qc, p.ma, p.fa, p.n, fbits(p.s), fbits(p.t), fbits(p.u));
                    const uint32_t *w = (const uint32_t *)&A0;
                    printf("    inputs:");
                    for (size_t i = 0; i < sizeof(Arena) / 4; i++) printf(" %08x", w[i]);
                    printf("\n");
                }
            }
        }
        printf("%-34s %8lld cases %8lld differences\n", cases[f].name, n, diffs);
        total += n;
        total_diff += diffs;
    }
    printf("total: %lld cases, %lld differences (%lld cases left out: zero cquat sums)\n", total, total_diff, skipped);
#ifdef VQ_CHECK_WRAPPER
    unsigned long long wd = rust_vecquat_differences();
    printf("check glue: %llu differences logged by the wrapper\n", wd);
    return (total_diff == 0) ? 0 : 1;
#else
    unsigned long long ev = rs_vecquat_counters[81];
    printf("Rust event: cquat sums wrapped past 2^31: %llu\n", ev);
    return total_diff == 0 ? 0 : 1;
#endif
}
