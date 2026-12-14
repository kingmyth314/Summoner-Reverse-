// The matrix module's differential test (Rust port round 1, 2026-12-13; src/rust/notes/matrix.md): the C++ reference
// bodies of vsdk/matrix.cpp (built with RUST_MATRIX, so they are cpp_matrix_ref::matrix / matrix43 members and
// cpp_matrix43_*) against the Rust exports (src/rust/pathfinding/src/matrix.rs, rs_matrix_*), on random inputs. The
// shims go to the real vector, floatmath and quaternion units, as in the game. No game files. Built and run by
// tools/rust-matrix-difftest.mjs with the 64-bit build's clang flags.
//
//   rust-matrix-difftest.exe [cases per function (100000)] [seed (1)]
//
// Each case gives both sides the same inputs, each its own copy of `this` and of the out-parameters; then results,
// `this` and out-parameters are compared: floats by bits, except that two NaNs count as equal (their payload depends
// on an SSE operation's operand order; such cases are counted). One case in eight passes an argument that points into
// `this` (m.set_from_forward(m.fvec)), so the order of reads and writes is compared too. Exit code 0 only when there is
// no difference.
//
// With RUST_MATRIX_CHECK (tools/rust-matrix-difftest.mjs --check-wrapper) it tests the check mode instead: it calls the
// public names (modern/rust_matrix.cpp in check mode), checks that each returns what the C++ reference returns, and
// prints the wrapper's difference count (0 with the plain library; more than 0 with the naive_f32 control).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include "engine/rust/matrix_rust.h"

using cpp_matrix_ref::ref;

// ---- What the linked units need and the test never reaches (or provides) ------------------------------------------

#include <stdarg.h>
#include "experimental/experimental.h"
static int exp_log_lines;
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    if (exp_log_lines++ < 60) {
        vprintf(fmt, ap);
        printf("\n");
    }
    va_end(ap);
}
int exp_ini_int(const char *, const char *, int def) { return def; }
unsigned long long rust_matrix_differences();
// (The vector unit's random_direction draws through frand / frand_range, which the floatmath unit defines.)
// rand / srand and the rand-state accessor the check-mode glue uses for set_random (2026-12-13): the game's
// algorithm (modern/repro.cpp), defined here because the test does not link repro.cpp.
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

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

static float rf()
{
    int k = rnd() % 100;
    if (k < 45) return uni(-1.0f, 1.0f);
    if (k < 62) return uni(-100.0f, 100.0f);
    if (k < 67) return 0.0f;
    if (k < 69) return -0.0f;
    if (k < 72) return 1.0f;
    if (k < 74) return -1.0f;
    if (k < 80) { uint32_t u = rnd() ^ (rnd() << 16); if (((u >> 23) & 0xff) == 0xff) u &= ~0x40000000u; return bits_f(u); }
    if (k < 84) return uni(-1e-3f, 1e-3f);
    if (k < 86) return bits_f((rnd() & 0x7fffff) | (rnd() & 1 ? 0x80000000u : 0));   // denormal
    if (k < 88) return rnd() & 1 ? INFINITY : -INFINITY;
    if (k < 89) return NAN;
    return uni(-2.0f, 2.0f);
}
static float angle() { return rnd() % 10 == 0 ? rf() : uni(-7.0f, 7.0f); }
static vector3 rv()
{
    int k = rnd() % 10;
    vector3 v;
    if (k < 5) { v.x = rf(); v.y = rf(); v.z = rf(); }
    else if (k < 7) { v.x = uni(-1, 1); v.y = uni(-1, 1); v.z = uni(-1, 1); }
    else if (k < 8) { v.x = 0.0f; v.y = rnd() & 1 ? rf() : 0.0f; v.z = 0.0f; }   // vertical or zero
    else if (k < 9) { v.x = rnd() & 1 ? 0.0f : -0.0f; v.y = rf(); v.z = rnd() & 1 ? 0.0f : rf(); }
    else { v.x = uni(-1e-4f, 1e-4f); v.y = uni(-1e-4f, 1e-4f); v.z = uni(-1e-4f, 1e-4f); }
    return v;
}
static void rotation(matrix *m)
{
    // a rotation from angles through the C++ reference (no Rust involved), sometimes with noise
    cpp_matrix_ref::matrix r;
    r.set_from_angles(uni(-4, 4), uni(-4, 4), uni(-4, 4));
    memcpy((void *)m, (const void *)&r, sizeof(matrix));
    if (rnd() % 3 == 0) {
        float *f = &m->rvec.x;
        float s = rnd() % 2 ? 1e-6f : 1e-3f;
        for (int i = 0; i < 9; i++)
            f[i] += uni(-s, s);
    }
}
static void rm(matrix *m)
{
    float *f = &m->rvec.x;
    int k = rnd() % 20;
    if (k < 6) {
        for (int i = 0; i < 9; i++) f[i] = rf();
    } else if (k < 11) {
        rotation(m);
    } else if (k < 13) {   // near the identity: get_axis_angle's 0.9999999 threshold
        float s = bits_f(0x33000000u + (rnd() % 0x02000000u));   // about 3e-8 .. 2e-6
        static const float id[9] = { 1, 0, 0, 0, 1, 0, 0, 0, 1 };
        for (int i = 0; i < 9; i++) f[i] = id[i] + uni(-s, s);
    } else if (k < 15) {   // near a half turn: the -0.9999999 threshold and the diagonal cases
        float d[3] = { 1, -1, -1 };
        int j = rnd() % 3;
        float t = d[0]; d[0] = d[j]; d[j] = t;
        float s = bits_f(0x33000000u + (rnd() % 0x03000000u));
        for (int i = 0; i < 9; i++) f[i] = (i % 4 == 0 ? d[i / 4] : 0.0f) + uni(-s, s);
    } else if (k < 17) {   // a zero row or column (has_zero_axis, the orthogonalize branches)
        rotation(m);
        int j = rnd() % 3;
        if (rnd() & 1) { f[3 * j] = f[3 * j + 1] = f[3 * j + 2] = rnd() & 1 ? 0.0f : -0.0f; }
        else { f[j] = f[3 + j] = f[6 + j] = 0.0f; }
        if (rnd() % 3 == 0) { int j2 = rnd() % 3; f[3 * j2] = f[3 * j2 + 1] = f[3 * j2 + 2] = 0.0f; }
    } else if (k < 18) {   // two equal rows (vector3_near_equal)
        rotation(m);
        int a = rnd() % 3, b = (a + 1 + rnd() % 2) % 3;
        memcpy(&f[3 * b], &f[3 * a], 12);
    } else if (k < 19) {   // a vertical forward
        rotation(m);
        m->fvec.x = 0.0f; m->fvec.z = 0.0f; m->fvec.y = rnd() & 1 ? 1.0f : -rf();
    } else {
        for (int i = 0; i < 9; i++) f[i] = uni(-1, 1);
    }
}
static void rm43(matrix43 *m)
{
    rm((matrix *)m);
    for (int c = 0; c < 3; c++) m->m[3][c] = rnd() % 4 ? uni(-500, 500) : rf();
}
static void rq(quaternion *q)
{
    int k = rnd() % 8;
    if (k < 6) {
        double x = uni(-1, 1), y = uni(-1, 1), z = uni(-1, 1), w = uni(-1, 1), l = sqrt(x * x + y * y + z * z + w * w);
        if (l == 0) l = 1;
        q->x = (float)(x / l); q->y = (float)(y / l); q->z = (float)(z / l); q->w = (float)(w / l);
    } else if (k < 7) {
        q->x = rf(); q->y = rf(); q->z = rf(); q->w = rf();
    } else {
        q->x = 0; q->y = 0; q->z = 0; q->w = 1;
    }
}
// The interpolation parameter. Finite and small: quaternion_slerp (quaternion unit, not ported) wraps t into 0..1 with
// `while (t < 0) t += 1` / `while (t > 1) t -= 1`, which never ends for an infinite t or one of 2^24 or more (a NaN
// leaves both loops at once). The first run of this test hung there (2026-12-13).
static float rt()
{
    int k = rnd() % 10;
    return k < 7 ? uni(0, 1) : k < 8 ? (rnd() & 1 ? 0.0f : 1.0f) : k < 9 ? uni(-3, 4) : (rnd() & 1 ? NAN : uni(-1e-3f, 1e-3f));
}

// ---- Comparison ---------------------------------------------------------------------------------------------------

enum {
    F_MUL, F_MULTIPLY_BY_TRANSPOSE, F_MULTIPLY_TRANSPOSED, F_ROWS_MATCH, F_SET_FROM_SINCOS, F_SET_FROM_ANGLES,
    F_SET_FROM_AXIS_ANGLE, F_EXTRACT_ANGLES, F_GET_AXIS_ANGLE, F_HAS_ZERO_AXIS, F_IS_VALID, F_DETERMINANT,
    F_ORTHOGONALIZED_FROM_FVEC, F_ORTHOGONALIZED, F_TRANSPOSE, F_INVERSE, F_ORTHOGONALIZE, F_ORTHOGONALIZE_B,
    F_TRANSPOSE_IN_PLACE, F_SET_RANDOM, F_INVERT, F_MAKE_IDENTITY, F_SET_FROM_FORWARD, F_SET_FROM_UNIT_FORWARD,
    F_SET_FROM_FORWARD_UP, F_SET_FROM_FORWARD_RIGHT, F_ROTATE_BETWEEN, F_M43_MUL, F_M43_EQUALS, F_M43_INVERSE,
    F_M43_MAKE_IDENTITY, F_M43_SET, F_M43_SET_PRODUCT_4X4, F_M43_GET_ROTATION, F_M43_TRANSPOSE_IN_PLACE,
    F_M43_INTERPOLATE, F_M43_INTERPOLATE_QUAT, F_M43_SET_INTERPOLATED, F_COUNT
};
static const char *const names[F_COUNT] = {
    "operator*", "multiply_by_transpose", "multiply_transposed", "rows_match", "set_from_sincos", "set_from_angles",
    "set_from_axis_angle", "extract_angles", "get_axis_angle", "has_zero_axis", "is_valid", "determinant",
    "orthogonalized_from_fvec", "orthogonalized", "transpose", "inverse", "orthogonalize", "orthogonalize_b",
    "transpose_in_place", "set_random", "invert", "make_identity", "set_from_forward", "set_from_unit_forward",
    "set_from_forward_up", "set_from_forward_right", "rotate_between", "m43 operator*", "m43 equals", "m43 inverse",
    "m43 make_identity", "m43 set", "m43 set_product_4x4", "m43 get_rotation", "m43 transpose_in_place",
    "matrix43_interpolate", "matrix43_interpolate_quat", "matrix43_set_interpolated",
};
static unsigned long long diffs[F_COUNT], nan_eq[F_COUNT], cases[F_COUNT], aliased[F_COUNT];
// get_axis_angle's paths around its thresholds (c > 0.9999999f: angle 0; c > -0.9999999f: acos; else pi), to show
// that the random matrices reach both sides of each: angle 0, angle in (0, 1e-3), angle in (pi - 1e-3, pi), angle pi.
static unsigned long long axis_paths[4];

static int cur_f;
static bool cur_bad;
static void same(const char *what, const float *r, const float *k, int n)
{
    for (int i = 0; i < n; i++) {
        if (fbits(r[i]) == fbits(k[i]))
            continue;
        if (r[i] != r[i] && k[i] != k[i]) {
            nan_eq[cur_f]++;
            continue;
        }
        if (!cur_bad && diffs[cur_f] < 5)
            printf("  %s: %s[%d] rs %08x cpp %08x\n", names[cur_f], what, i, fbits(r[i]), fbits(k[i]));
        cur_bad = true;
        return;
    }
}
static void same_i(const char *what, long long r, long long k)
{
    if (r != k) {
        if (!cur_bad && diffs[cur_f] < 5)
            printf("  %s: %s rs %lld cpp %lld\n", names[cur_f], what, r, k);
        cur_bad = true;
    }
}
static void dump(const char *what, const float *p, int n)
{
    printf("    %s", what);
    for (int i = 0; i < n; i++) printf(" %08x", fbits(p[i]));
    printf("\n");
}
#define M9(X) (&(X).rvec.x)
#define M12(X) (&(X).m[0][0])

#ifndef RUST_MATRIX_CHECK

// One case of each function. `a` / `b` are the Rust's and the C++'s copies of this (or of the out object).
static void one(int f)
{
    cur_f = f;
    cur_bad = false;
    cases[f]++;
    matrix m0, m1, m2, a, b;
    matrix43 q0, q1, qa, qb;
    vector3 v0, v1;
    quaternion u0, u1;
    float t;
    bool alias = rnd() % 8 == 0;
    rm(&m0); rm(&m1); rm(&m2);
    rm43(&q0); rm43(&q1);
    v0 = rv(); v1 = rv();
    rq(&u0); rq(&u1);
    t = rt();
    a = m0; b = m0;
    qa = q0; qb = q0;
    // alias: a pointer argument that points into this (same offset in each side's copy)
    int row = rnd() % 3;
    const vector3 *ar = alias ? &(&a.rvec)[row] : &v0, *br = alias ? &(&b.rvec)[row] : &v0;
    const vector3 *ar2 = alias && rnd() % 2 ? &(&a.rvec)[(row + 1) % 3] : &v1, *br2 = ar2 == &v1 ? &v1 : &(&b.rvec)[(row + 1) % 3];
    if (alias) aliased[f]++;
    switch (f) {
    case F_MUL: { matrix r, k; rs_matrix_mul(&m0, &m1, &r); k = ref(&m0)->operator*(*ref(&m1)); same("result", M9(r), M9(k), 9); break; }
    case F_MULTIPLY_BY_TRANSPOSE: { matrix r, k; rs_matrix_multiply_by_transpose(&m0, &m1, &r); k = ref(&m0)->multiply_by_transpose(*ref(&m1)); same("result", M9(r), M9(k), 9); break; }
    case F_MULTIPLY_TRANSPOSED: { matrix r, k; rs_matrix_multiply_transposed(&m0, &m1, &r); k = ref(&m0)->multiply_transposed(*ref(&m1)); same("result", M9(r), M9(k), 9); break; }
    case F_ROWS_MATCH: {
        if (rnd() % 2) { m1 = m0; float *p = M9(m1); p[rnd() % 9] += uni(-1e-6f, 1e-6f); }
        same_i("result", rs_matrix_rows_match(&m0, &m1), ref(&m0)->rows_match(*ref(&m1)));
        break;
    }
    case F_SET_FROM_SINCOS: {
        float s[6]; for (int i = 0; i < 6; i++) s[i] = rnd() % 4 ? uni(-1, 1) : rf();
        rs_matrix_set_from_sincos(&a, s[0], s[1], s[2], s[3], s[4], s[5]); ref(&b)->set_from_sincos(s[0], s[1], s[2], s[3], s[4], s[5]);
        same("this", M9(a), M9(b), 9);
        break;
    }
    case F_SET_FROM_ANGLES: { float p = angle(), bb = angle(), h = angle(); rs_matrix_set_from_angles(&a, p, bb, h); ref(&b)->set_from_angles(p, bb, h); same("this", M9(a), M9(b), 9); break; }
    case F_SET_FROM_AXIS_ANGLE: { float g = angle(); rs_matrix_set_from_axis_angle(&a, ar, g); ref(&b)->set_from_axis_angle(*br, g); same("this", M9(a), M9(b), 9); break; }
    case F_EXTRACT_ANGLES: {
        float r[3] = { 7, 7, 7 }, k[3] = { 7, 7, 7 };
        rs_matrix_extract_angles(&m0, &r[0], &r[1], &r[2]); ref(&m0)->extract_angles(&k[0], &k[1], &k[2]);
        same("p b h", r, k, 3);
        break;
    }
    case F_GET_AXIS_ANGLE: {
        float r[4] = { 7, 7, 7, 7 }, k[4] = { 7, 7, 7, 7 };
        rs_matrix_get_axis_angle(&m0, (vector3 *)r, &r[3]); ref(&m0)->get_axis_angle((vector3 *)k, &k[3]);
        same("axis angle", r, k, 4);
        if (k[3] == 0.0f) axis_paths[0]++;
        else if (k[3] > 0.0f && k[3] < 1e-3f) axis_paths[1]++;
        else if (k[3] == 3.14159274f) axis_paths[3]++;
        else if (k[3] > 3.14159274f - 1e-3f && k[3] < 3.14159274f) axis_paths[2]++;
        break;
    }
    case F_HAS_ZERO_AXIS: same_i("result", rs_matrix_has_zero_axis(&m0), ref(&m0)->has_zero_axis()); break;
    case F_IS_VALID: same_i("result", rs_matrix_is_valid(&m0), ref(&m0)->is_valid()); break;
    case F_DETERMINANT: { float r = rs_matrix_determinant(&m0), k = ref(&m0)->determinant(); same("result", &r, &k, 1); break; }
    case F_ORTHOGONALIZED_FROM_FVEC: { matrix r, k; rs_matrix_orthogonalized_from_fvec(&m0, &r); k = ref(&m0)->orthogonalized_from_fvec(); same("result", M9(r), M9(k), 9); break; }
    case F_ORTHOGONALIZED: { matrix r, k; rs_matrix_orthogonalized(&m0, &r); k = ref(&m0)->orthogonalized(); same("result", M9(r), M9(k), 9); break; }
    case F_TRANSPOSE: { matrix r, k; rs_matrix_transpose(&m0, &r); k = ref(&m0)->transpose(); same("result", M9(r), M9(k), 9); break; }
    case F_INVERSE: { matrix r, k; rs_matrix_inverse(&m0, &r); k = ref(&m0)->inverse(); same("result", M9(r), M9(k), 9); break; }
    case F_ORTHOGONALIZE: rs_matrix_orthogonalize(&a); ref(&b)->orthogonalize(); same("this", M9(a), M9(b), 9); break;
    case F_ORTHOGONALIZE_B: rs_matrix_orthogonalize_b(&a); ref(&b)->orthogonalize_b(); same("this", M9(a), M9(b), 9); break;
    case F_TRANSPOSE_IN_PLACE: rs_matrix_transpose_in_place(&a); ref(&b)->transpose_in_place(); same("this", M9(a), M9(b), 9); break;
    case F_SET_RANDOM: {
        unsigned seed = rnd();
        srand(seed); rs_matrix_set_random(&a);
        srand(seed); ref(&b)->set_random();
        same("this", M9(a), M9(b), 9);
        break;
    }
    case F_INVERT: rs_matrix_invert(&a); ref(&b)->invert(); same("this", M9(a), M9(b), 9); break;
    case F_MAKE_IDENTITY: rs_matrix_make_identity(&a); ref(&b)->make_identity(); same("this", M9(a), M9(b), 9); break;
    case F_SET_FROM_FORWARD: rs_matrix_set_from_forward(&a, ar); ref(&b)->set_from_forward(*br); same("this", M9(a), M9(b), 9); break;
    case F_SET_FROM_UNIT_FORWARD: rs_matrix_set_from_unit_forward(&a, ar); ref(&b)->set_from_unit_forward(*br); same("this", M9(a), M9(b), 9); break;
    case F_SET_FROM_FORWARD_UP: rs_matrix_set_from_forward_up(&a, ar, ar2); ref(&b)->set_from_forward_up(*br, *br2); same("this", M9(a), M9(b), 9); break;
    case F_SET_FROM_FORWARD_RIGHT: rs_matrix_set_from_forward_right(&a, ar, ar2); ref(&b)->set_from_forward_right(*br, *br2); same("this", M9(a), M9(b), 9); break;
    case F_ROTATE_BETWEEN: {
        if (alias && rnd() % 2) { rs_matrix_rotate_between(&a, &a, &m1); ref(&b)->rotate_between(*ref(&b), *ref(&m1)); }
        else { rs_matrix_rotate_between(&a, &m1, &m2); ref(&b)->rotate_between(*ref(&m1), *ref(&m2)); }
        same("this", M9(a), M9(b), 9);
        break;
    }
    case F_M43_MUL: { matrix43 r, k; rs_matrix43_mul(&q0, &q1, &r); k = ref(&q0)->operator*(*ref(&q1)); same("result", M12(r), M12(k), 12); break; }
    case F_M43_EQUALS: {
        if (rnd() % 2) { q1 = q0; float *p = M12(q1); int i = rnd() % 12; if (rnd() % 2) p[i] += uni(-1e-6f, 1e-6f); }
        same_i("result", rs_matrix43_equals(&q0, &q1), ref(&q0)->equals(*ref(&q1)));
        break;
    }
    case F_M43_INVERSE: { matrix43 r, k; rs_matrix43_inverse(&q0, &r); k = ref(&q0)->inverse(); same("result", M12(r), M12(k), 12); break; }
    case F_M43_MAKE_IDENTITY: rs_matrix43_make_identity(&qa); ref(&qb)->make_identity(); same("this", M12(qa), M12(qb), 12); break;
    case F_M43_SET: {
        const vector3 *pa = alias ? (const vector3 *)&qa.m[rnd() % 4][0] : &v0;
        const vector3 *pb = alias ? (const vector3 *)((const char *)pa - (const char *)&qa + (const char *)&qb) : &v0;
        rs_matrix43_set(&qa, &u0, pa); ref(&qb)->set(u0, *pb);
        same("this", M12(qa), M12(qb), 12);
        break;
    }
    case F_M43_SET_PRODUCT_4X4: {
        int k = alias ? rnd() % 3 : 3;   // 0: this = this * q1, 1: this = q1 * this, 2: this = this * this
        if (k == 0) { rs_matrix43_set_product_4x4(&qa, &qa, &q1); ref(&qb)->set_product_4x4(*ref(&qb), *ref(&q1)); }
        else if (k == 1) { rs_matrix43_set_product_4x4(&qa, &q1, &qa); ref(&qb)->set_product_4x4(*ref(&q1), *ref(&qb)); }
        else if (k == 2) { rs_matrix43_set_product_4x4(&qa, &qa, &qa); ref(&qb)->set_product_4x4(*ref(&qb), *ref(&qb)); }
        else { rs_matrix43_set_product_4x4(&qa, &q0, &q1); ref(&qb)->set_product_4x4(*ref(&q0), *ref(&q1)); }
        same("this", M12(qa), M12(qb), 12);
        break;
    }
    case F_M43_GET_ROTATION: rs_matrix43_get_rotation(&q0, &a); ref(&q0)->get_rotation(ref(&b)); same("out", M9(a), M9(b), 9); break;
    case F_M43_TRANSPOSE_IN_PLACE: rs_matrix43_transpose_in_place(&qa); ref(&qb)->transpose_in_place(); same("this", M12(qa), M12(qb), 12); break;
    case F_M43_INTERPOLATE: { matrix43 r, k; rs_matrix43_interpolate(&q0, &q1, t, &r); k = cpp_matrix43_interpolate(q0, q1, t); same("result", M12(r), M12(k), 12); break; }
    case F_M43_INTERPOLATE_QUAT: { matrix43 r, k; rs_matrix43_interpolate_quat(&u0, &u1, &v0, &v1, t, &r); k = cpp_matrix43_interpolate_quat(u0, u1, v0, v1, t); same("result", M12(r), M12(k), 12); break; }
    case F_M43_SET_INTERPOLATED: {
        if (alias) {   // the positions read from out's own position row, after to_matrix zeroed it
            rs_matrix43_set_interpolated(&qa, &u0, &u1, (const vector3 *)&qa.m[3][0], &v1, t);
            cpp_matrix43_set_interpolated(&qb, u0, u1, *(const vector3 *)&qb.m[3][0], v1, t);
        } else {
            rs_matrix43_set_interpolated(&qa, &u0, &u1, &v0, &v1, t);
            cpp_matrix43_set_interpolated(&qb, u0, u1, v0, v1, t);
        }
        same("out", M12(qa), M12(qb), 12);
        break;
    }
    }
    if (cur_bad) {
        if (diffs[f] < 5) {
            dump("m0", M9(m0), 9); dump("m1", M9(m1), 9); dump("q0", M12(q0), 12); dump("q1", M12(q1), 12);
            dump("v0", &v0.x, 3); dump("v1", &v1.x, 3); dump("t", &t, 1);
            printf("    alias %d row %d\n", alias, row);
        }
        diffs[f]++;
    }
}

int main(int argc, char **argv)
{
    long n = argc > 1 ? atol(argv[1]) : 100000;
    rng_state = argc > 2 ? strtoull(argv[2], 0, 10) * 0x9e3779b97f4a7c15ull + 1 : 1;
    for (long i = 0; i < n; i++)
        for (int f = 0; f < F_COUNT; f++)
            one(f);
    unsigned long long total = 0, nan = 0;
    for (int f = 0; f < F_COUNT; f++) {
        printf("%-26s %8llu cases (%6llu aliased) %6llu differences %6llu NaN-equal\n", names[f], cases[f], aliased[f], diffs[f], nan_eq[f]);
        total += diffs[f];
        nan += nan_eq[f];
    }
    unsigned long long rs_total = 0;
    for (int f = 0; f < F_COUNT; f++)
        rs_total += rs_matrix_counters[f];
    printf("get_axis_angle paths: angle 0 %llu, (0, 1e-3) %llu, (pi - 1e-3, pi) %llu, pi %llu\n", axis_paths[0], axis_paths[1],
           axis_paths[2], axis_paths[3]);
    printf("total: %llu differences in %llu cases x %d functions; %llu NaN-equal values; %llu Rust calls counted\n", total,
           (unsigned long long)n, F_COUNT, nan, rs_total);
    return total ? 1 : 0;
}

#else // RUST_MATRIX_CHECK: the check wrapper itself

// The public names, as the game calls them, against the reference called directly; the wrapper must return the C++
// result every time, and its own difference count is printed.
int main(int argc, char **argv)
{
    long n = argc > 1 ? atol(argv[1]) : 2000;
    unsigned long long wrong = 0;
    long rand_checks = 0;
    for (long i = 0; i < n; i++) {
        matrix m0, m1, a, b;
        matrix43 q0, q1, qa, qb;
        vector3 v0 = rv(), v1 = rv();
        quaternion u0, u1;
        rm(&m0); rm(&m1); rm43(&q0); rm43(&q1); rq(&u0); rq(&u1);
        float t = rt();
        cur_f = 0;
        cur_bad = false;
        { matrix r = m0 * m1, k = ref(&m0)->operator*(*ref(&m1)); same("operator*", M9(r), M9(k), 9); }
        { matrix r = m0.inverse(), k = ref(&m0)->inverse(); same("inverse", M9(r), M9(k), 9); }
        { a = m0; b = m0; a.orthogonalize(); ref(&b)->orthogonalize(); same("orthogonalize", M9(a), M9(b), 9); }
        { a = m0; b = m0; a.set_from_forward(a.fvec); ref(&b)->set_from_forward(b.fvec); same("set_from_forward aliased", M9(a), M9(b), 9); }
        { a = m0; b = m0; a.set_from_forward_up(v0, v1); ref(&b)->set_from_forward_up(v0, v1); same("set_from_forward_up", M9(a), M9(b), 9); }
        { float r[3], k[3]; m0.extract_angles(&r[0], &r[1], &r[2]); ref(&m0)->extract_angles(&k[0], &k[1], &k[2]); same("extract_angles", r, k, 3); }
        { float r[4], k[4]; m0.get_axis_angle((vector3 *)r, &r[3]); ref(&m0)->get_axis_angle((vector3 *)k, &k[3]); same("get_axis_angle", r, k, 4); }
        { float r = m0.determinant(), k = ref(&m0)->determinant(); same("determinant", &r, &k, 1); }
        { matrix43 r = q0 * q1, k = ref(&q0)->operator*(*ref(&q1)); same("m43 operator*", M12(r), M12(k), 12); }
        { qa = q0; qb = q0; qa.set_product_4x4(q1, qa); ref(&qb)->set_product_4x4(*ref(&q1), *ref(&qb)); same("set_product_4x4 aliased", M12(qa), M12(qb), 12); }
        { matrix43 r = matrix43_interpolate(q0, q1, t), k = cpp_matrix43_interpolate(q0, q1, t); same("interpolate", M12(r), M12(k), 12); }
        { qa = q0; qb = q0; matrix43_set_interpolated(&qa, u0, u1, v0, v1, t); cpp_matrix43_set_interpolated(&qb, u0, u1, v0, v1, t); same("set_interpolated", M12(qa), M12(qb), 12); }
        {
            // the wrapper runs both sides; afterwards the rand state and call count must be what the C++ alone leaves
            repro_rand_state ra, rb, r0;
            a = m0; b = m0;
            srand(5); repro_rand_get(&r0); a.set_random(); repro_rand_get(&ra);
            srand(5); ref(&b)->set_random(); repro_rand_get(&rb);
            same("set_random", M9(a), M9(b), 9);
            same_i("set_random rand state", ra.holdrand, rb.holdrand);
            same_i("set_random rand draws", ra.calls - r0.calls, rb.calls - ra.calls);
            rand_checks++;
        }
        if (cur_bad) wrong++;
    }
    unsigned long long d = rust_matrix_differences();
    printf("set_random through the wrapper: rand state and draw count compared with the C++ alone in %ld calls (a mismatch counts as a wrong round)\n", rand_checks);
    printf("check wrapper: %ld rounds; %llu rounds where a public name did not return the C++ result; the wrapper logged %llu differences\n", n, wrong, d);
    return wrong ? 1 : 0;
}

#endif
