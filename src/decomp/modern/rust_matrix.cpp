// The Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the glue of the module matrix (vsdk/matrix.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_MATRIX. Not original code. Notes:
// src/rust/notes/matrix.md.
//
// With RUST_MATRIX the unit's 38 ported functions keep their C++ bodies as members of cpp_matrix_ref::matrix /
// matrix43 (and the three free functions as cpp_*), see engine/rust/matrix_rust.h. This file defines the public names.
//
// --rust (RUST_MATRIX): each public name forwards to the Rust export rs_matrix_<name> (src/rust/pathfinding, module
// matrix). A result returned by value comes back through an out pointer.
//
// --rust-check (RUST_MATRIX_CHECK as well): a call runs both and returns the C++ result. The unit writes no global,
// so the state of a call is `this` and its out-parameters:
//   1. `this` (when the function writes it) and the out-parameters are copied; the Rust runs on the copies. An
//      argument that points into `this` (m.set_from_forward(m.fvec), rm.set_product_4x4(world, rm)) is moved to the
//      same offset in the copy, so the Rust sees what the C++ sees;
//   2. the C++ runs on the caller's real objects (the game continues with exactly the C++ results);
//   3. results, `this` and out-parameters are compared: floats by bits, except that two NaNs count as equal (the NaN
//      payload depends on an SSE operation's operand order, which neither compiler promises).
// Only the outermost call compares: a thread-local depth counter sends a call made while a comparison runs straight
// to the C++ body. The C++ reference bodies call each other directly (cpp_matrix_ref), and neither side calls a public
// matrix function through the shims (the vector, floatmath and quaternion units call none; read 2026-12-13), so the
// guard is a safety net. A difference goes to experimental.log ("rust matrix: <name> differs: ...", the inputs in hex;
// the first 10 per function, then every 1000th). The counters (Rust calls / C++ calls / differences per function) are
// logged every 5 s and at exit ([Debug] ExperimentalLog=1), with a NOT CALLED line per side.
//
// Sampling ([Debug] RustMatrixCheckEvery=N, default 1): the matrix functions are hot (the bone matrices of every
// visible character each frame), so only every Nth call of each function may be compared; the others run the C++
// alone and count as C++ calls. Read at the first frame; calls before it compare every time.
//
// matrix::set_random draws rand() through vector3::random_direction. Until 2026-12-13 it was trace-only (the C++
// alone in the check mode); since then the rand state is saved before the Rust side and written back before the C++
// (the shared accessor, modern/repro_rand.h), and the two sides' end states are compared, so it is compared like the
// others. No other ported function has a side effect outside `this` and its out-parameters: the shims below are pure
// (or write only their out-parameter), so running them once per side changes nothing.
//
// The counters, the report, the depth guard and the difference text are the shared ones (engine/rust/rust_glue.h,
// 2026-12-13); the module record is thread_local, so each thread has its own depth guard, as before.
#if defined(RUST_MATRIX) && !defined(RUST_MATRIX_RETIRED)

#include <string.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdlib.h>
#include <stdint.h>
#include "engine/rust/matrix_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

using cpp_matrix_ref::ref;

// ---- The shims: the Rust's way to the C++ of other units -------------------------------------------------------------

#ifndef RUST_MATRIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" float rs_cb_matrix_dot_xyz(const vector3 *v, float x, float y, float z) { return v->dot_xyz(x, y, z); }
#endif
extern "C" void rs_cb_matrix_normalized(const vector3 *v, vector3 *out) { *out = v->normalized(); }
#ifndef RUST_MATRIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void rs_cb_matrix_normalize(vector3 *v) { v->normalize(); }
extern "C" float rs_cb_matrix_normalize_length(vector3 *v) { return v->normalize_length(); }
extern "C" int rs_cb_matrix_vector3_is_valid(const vector3 *v) { return v->is_valid(); }
extern "C" void rs_cb_matrix_random_direction(vector3 *v) { v->random_direction(); }
#endif
extern "C" void rs_cb_matrix_negated_b(const vector3 *v, vector3 *out) { *out = v->negated_b(); }
#ifndef RUST_MATRIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int rs_cb_matrix_near_equal(const vector3 *a, const vector3 *b) { return vector3_near_equal(a, b); }
extern "C" float rs_cb_matrix_atan2_fast(float y, float x) { return atan2_fast(y, x); }
extern "C" float rs_cb_matrix_cross_2d(float ax, float ay, float bx, float by) { return cross_2d(ax, ay, bx, by); }
#endif
extern "C" void rs_cb_matrix_quat_from_matrix(quaternion *out, const matrix *m) { *out = quaternion(*m); }
#ifndef RUST_MATRIX_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void rs_cb_matrix_quat_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t)
{
    quaternion_slerp(out, a, b, t);
}
extern "C" void rs_cb_matrix_quat_to_matrix(const quaternion *q, matrix *out) { q->to_matrix(out); }
#endif

// ---- The function table (the order of rs_matrix_counters) ------------------------------------------------------------

enum {
    F_MUL, F_MULTIPLY_BY_TRANSPOSE, F_MULTIPLY_TRANSPOSED, F_ROWS_MATCH, F_SET_FROM_SINCOS, F_SET_FROM_ANGLES,
    F_SET_FROM_AXIS_ANGLE, F_EXTRACT_ANGLES, F_GET_AXIS_ANGLE, F_HAS_ZERO_AXIS, F_IS_VALID, F_DETERMINANT,
    F_ORTHOGONALIZED_FROM_FVEC, F_ORTHOGONALIZED, F_TRANSPOSE, F_INVERSE, F_ORTHOGONALIZE, F_ORTHOGONALIZE_B,
    F_TRANSPOSE_IN_PLACE, F_SET_RANDOM, F_INVERT, F_MAKE_IDENTITY, F_SET_FROM_FORWARD, F_SET_FROM_UNIT_FORWARD,
    F_SET_FROM_FORWARD_UP, F_SET_FROM_FORWARD_RIGHT, F_ROTATE_BETWEEN, F_M43_MUL, F_M43_EQUALS, F_M43_INVERSE,
    F_M43_MAKE_IDENTITY, F_M43_SET, F_M43_SET_PRODUCT_4X4, F_M43_GET_ROTATION, F_M43_TRANSPOSE_IN_PLACE,
    F_M43_INTERPOLATE, F_M43_INTERPOLATE_QUAT, F_M43_SET_INTERPOLATED, F_COUNT
};
static_assert(F_COUNT == RS_MATRIX_FN_COUNT, "rust_matrix: function table");
static const char *const fn_names[F_COUNT] = {
    "matrix::operator*", "matrix::multiply_by_transpose", "matrix::multiply_transposed", "matrix::rows_match",
    "matrix::set_from_sincos", "matrix::set_from_angles", "matrix::set_from_axis_angle", "matrix::extract_angles",
    "matrix::get_axis_angle", "matrix::has_zero_axis", "matrix::is_valid", "matrix::determinant",
    "matrix::orthogonalized_from_fvec", "matrix::orthogonalized", "matrix::transpose", "matrix::inverse",
    "matrix::orthogonalize", "matrix::orthogonalize_b", "matrix::transpose_in_place", "matrix::set_random",
    "matrix::invert", "matrix::make_identity", "matrix::set_from_forward", "matrix::set_from_unit_forward",
    "matrix::set_from_forward_up", "matrix::set_from_forward_right", "matrix::rotate_between", "matrix43::operator*",
    "matrix43::equals", "matrix43::inverse", "matrix43::make_identity", "matrix43::set", "matrix43::set_product_4x4",
    "matrix43::get_rotation", "matrix43::transpose_in_place", "matrix43_interpolate", "matrix43_interpolate_quat",
    "matrix43_set_interpolated",
};

RG_COUNTERS(F_COUNT);
// thread_local: the depth guard is per thread (the counters are shared; a lost count would be harmless).
static thread_local rg_module M = { "matrix", F_COUNT, fn_names, rs_matrix_counters, cpp_calls, fn_checks, fn_diffs, NULL, 0 };
static int check_every = 1;   // [Debug] RustMatrixCheckEvery (check mode)

unsigned long long rust_matrix_differences() { return rg_total_diffs(&M); }

// ---- The counters' report (both modes) --------------------------------------------------------------------------------

static const rg_report_fmt report_fmt = { 5, false, false, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, false, NULL, NULL, true };
static void rust_matrix_report(const char *when)
{
#ifdef RUST_MATRIX_CHECK
    char extra[64];
    snprintf(extra, sizeof extra, " (every %d. call compared)", check_every);
    rg_report(&M, &report_fmt, true, when, extra);
#else
    rg_report(&M, &report_fmt, false, when, NULL);
#endif
}
static void rust_matrix_atexit() { rust_matrix_report("at exit"); }

void rust_matrix_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_matrix_atexit)) {
    case 1:
#ifdef RUST_MATRIX_CHECK
        check_every = exp_ini_int("Debug", "RustMatrixCheckEvery", 1);
        if (check_every < 1)
            check_every = 1;
        exp_log("rust matrix: check mode (--rust-check): every %d. outermost call of each of the matrix unit's 38 ported "
                "functions runs the Rust and the C++, the C++ result is used", check_every);
#else
        exp_log("rust matrix: --rust: the matrix unit's 38 ported functions run in Rust");
#endif
        break;
    case 2:
        rust_matrix_report("5 s");
        break;
    }
}
void rust_matrix_level_loaded() {}

#ifndef RUST_MATRIX_CHECK

// ---- --rust: the public names forward to the Rust ---------------------------------------------------------------------

matrix matrix::operator*(const matrix &m) const { matrix r; rs_matrix_mul(this, &m, &r); return r; }
matrix matrix::multiply_by_transpose(const matrix &m) const { matrix r; rs_matrix_multiply_by_transpose(this, &m, &r); return r; }
matrix matrix::multiply_transposed(const matrix &m) const { matrix r; rs_matrix_multiply_transposed(this, &m, &r); return r; }
bool matrix::rows_match(const matrix &m) const { return rs_matrix_rows_match(this, &m); }
void matrix::set_from_sincos(float sp, float cp, float sb, float cb, float sh, float ch) { rs_matrix_set_from_sincos(this, sp, cp, sb, cb, sh, ch); }
void matrix::set_from_angles(float p, float b, float h) { rs_matrix_set_from_angles(this, p, b, h); }
void matrix::set_from_axis_angle(const vector3 &axis, float angle) { rs_matrix_set_from_axis_angle(this, &axis, angle); }
void matrix::extract_angles(float *p, float *b, float *h) const { rs_matrix_extract_angles(this, p, b, h); }
void matrix::get_axis_angle(vector3 *axis, float *angle) const { rs_matrix_get_axis_angle(this, axis, angle); }
int matrix::has_zero_axis() const { return rs_matrix_has_zero_axis(this); }
int matrix::is_valid() const { return rs_matrix_is_valid(this); }
float matrix::determinant() const { return rs_matrix_determinant(this); }
matrix matrix::orthogonalized_from_fvec() const { matrix r; rs_matrix_orthogonalized_from_fvec(this, &r); return r; }
matrix matrix::orthogonalized() const { matrix r; rs_matrix_orthogonalized(this, &r); return r; }
matrix matrix::transpose() const { matrix r; rs_matrix_transpose(this, &r); return r; }
matrix matrix::inverse() const { matrix r; rs_matrix_inverse(this, &r); return r; }
void matrix::orthogonalize() { rs_matrix_orthogonalize(this); }
void matrix::orthogonalize_b() { rs_matrix_orthogonalize_b(this); }
void matrix::transpose_in_place() { rs_matrix_transpose_in_place(this); }
void matrix::set_random() { rs_matrix_set_random(this); }
void matrix::invert() { rs_matrix_invert(this); }
void matrix::make_identity() { rs_matrix_make_identity(this); }
void matrix::set_from_forward(const vector3 &fwd) { rs_matrix_set_from_forward(this, &fwd); }
void matrix::set_from_unit_forward(const vector3 &fwd) { rs_matrix_set_from_unit_forward(this, &fwd); }
void matrix::set_from_forward_up(const vector3 &fwd, const vector3 &up) { rs_matrix_set_from_forward_up(this, &fwd, &up); }
void matrix::set_from_forward_right(const vector3 &fwd, const vector3 &right) { rs_matrix_set_from_forward_right(this, &fwd, &right); }
void matrix::rotate_between(const matrix &a, const matrix &b) { rs_matrix_rotate_between(this, &a, &b); }
matrix43 matrix43::operator*(const matrix43 &b) const { matrix43 r; rs_matrix43_mul(this, &b, &r); return r; }
bool matrix43::equals(const matrix43 &o) const { return rs_matrix43_equals(this, &o); }
matrix43 matrix43::inverse() const { matrix43 r; rs_matrix43_inverse(this, &r); return r; }
void matrix43::make_identity() { rs_matrix43_make_identity(this); }
void matrix43::set(const quaternion &q, const vector3 &pos) { rs_matrix43_set(this, &q, &pos); }
void matrix43::set_product_4x4(const matrix43 &a, const matrix43 &b) { rs_matrix43_set_product_4x4(this, &a, &b); }
void matrix43::get_rotation(matrix *out) const { rs_matrix43_get_rotation(this, out); }
void matrix43::transpose_in_place() { rs_matrix43_transpose_in_place(this); }
matrix43 matrix43_interpolate(const matrix43 &from, const matrix43 &to, float t) { matrix43 r; rs_matrix43_interpolate(&from, &to, t, &r); return r; }
matrix43 matrix43_interpolate_quat(const quaternion &qa, const quaternion &qb, const vector3 &pa, const vector3 &pb, float t)
{
    matrix43 r;
    rs_matrix43_interpolate_quat(&qa, &qb, &pa, &pb, t, &r);
    return r;
}
void matrix43_set_interpolated(matrix43 *out, const quaternion &qa, const quaternion &qb, const vector3 &pa, const vector3 &pb, float t)
{
    rs_matrix43_set_interpolated(out, &qa, &qb, &pa, &pb, t);
}

#else // RUST_MATRIX_CHECK

// ---- --rust-check: both sides, compared ---------------------------------------------------------------------------------

static unsigned long long seen[F_COUNT];

// True when this call runs the C++ alone: nested in a comparison, or not this function's every Nth call.
static inline bool mx_cpp_only(int f)
{
    if (rg_nested(&M, f))
        return true;
    if (check_every > 1 && ++seen[f] % (unsigned long long)check_every) {
        cpp_calls[f]++;
        return true;
    }
    return false;
}

static unsigned fbits(float f) { return rg_fbits(f); }

typedef rg_check mx_check;
static void ck_begin(mx_check *c, int f) { rg_begin(c, &M, f); }
static void ck_mid(mx_check *c) { cpp_calls[c->f]++; }
static void ck_fs(mx_check *c, const char *what, const float *r, const float *k, int count) { rg_ck_floats(c, what, r, k, count); }
static void ck_f(mx_check *c, const char *what, float r, float k) { ck_fs(c, what, &r, &k, 1); }
static void ck_m(mx_check *c, const char *what, const matrix &r, const matrix &k) { ck_fs(c, what, &r.rvec.x, &k.rvec.x, 9); }
static void ck_m43(mx_check *c, const char *what, const matrix43 &r, const matrix43 &k) { ck_fs(c, what, &r.m[0][0], &k.m[0][0], 12); }
static void ck_v3(mx_check *c, const char *what, const vector3 &r, const vector3 &k) { ck_fs(c, what, &r.x, &k.x, 3); }
static void ck_i(mx_check *c, const char *what, long long r, long long k) { rg_ck_i(c, what, r, k); }
// After the C++ ran: true when the difference is to be logged (then call ck_log with the inputs).
static bool ck_end(mx_check *c) { return rg_end(c); }
// The inputs as (name, const float *, count) triples, ended by a null name; floats in hex.
static void ck_log(mx_check *c, ...)
{
    char in[600];
    int n = 0;
    va_list ap;
    va_start(ap, c);
    for (;;) {
        const char *name = va_arg(ap, const char *);
        if (!name)
            break;
        const float *p = va_arg(ap, const float *);
        int count = va_arg(ap, int);
        if (n < (int)sizeof in - 16)
            n += snprintf(in + n, sizeof in - n, " %s", name);
        for (int i = 0; i < count && n < (int)sizeof in - 16; i++)
            n += snprintf(in + n, sizeof in - n, " %08x", fbits(p[i]));
    }
    va_end(ap);
    rg_log_diff(c, "compared calls):%s inputs%s", c->why, in);
}

// Plain copies (matrix's copy constructor is a ported unit's out-of-line function; a byte copy is what it does).
template <class T> static inline void cp(T *dst, const T *src) { memcpy((void *)dst, (const void *)src, sizeof(T)); }
// An argument that points into the object the Rust gets a copy of is moved to the same offset in the copy.
template <class T> static inline const T *rebase(const T *p, const void *real, void *copy, size_t size)
{
    uintptr_t a = (uintptr_t)p, r = (uintptr_t)real;
    if (a >= r && a < r + size)
        return (const T *)((char *)copy + (a - r));
    return p;
}
#define F9(X) "" #X, &(X).rvec.x, 9
#define F12(X) "" #X, &(X).m[0][0], 12
#define F3(X) "" #X, &(X).x, 3
#define F1(X) "" #X, &(X), 1

// ---- matrix ---------------------------------------------------------------------------------------------------------

// A const member returning a matrix: (name, F_ index, rs export, ...args as in C++).
#define CONST_M_RESULT(F, RS, CALL_REF, ...)                                                                           \
    if (mx_cpp_only(F))                                                                                                \
        return CALL_REF;                                                                                               \
    mx_check c;                                                                                                        \
    ck_begin(&c, F);                                                                                                   \
    matrix r;                                                                                                          \
    RS;                                                                                                                \
    ck_mid(&c);                                                                                                        \
    matrix k = CALL_REF;                                                                                               \
    ck_m(&c, "result", r, k)

matrix matrix::operator*(const matrix &m) const
{
    CONST_M_RESULT(F_MUL, rs_matrix_mul(this, &m, &r), ref(this)->operator*(*ref(&m)));
    if (ck_end(&c)) ck_log(&c, F9(*this), F9(m), (const char *)0);
    return k;
}
matrix matrix::multiply_by_transpose(const matrix &m) const
{
    CONST_M_RESULT(F_MULTIPLY_BY_TRANSPOSE, rs_matrix_multiply_by_transpose(this, &m, &r), ref(this)->multiply_by_transpose(*ref(&m)));
    if (ck_end(&c)) ck_log(&c, F9(*this), F9(m), (const char *)0);
    return k;
}
matrix matrix::multiply_transposed(const matrix &m) const
{
    CONST_M_RESULT(F_MULTIPLY_TRANSPOSED, rs_matrix_multiply_transposed(this, &m, &r), ref(this)->multiply_transposed(*ref(&m)));
    if (ck_end(&c)) ck_log(&c, F9(*this), F9(m), (const char *)0);
    return k;
}
matrix matrix::orthogonalized_from_fvec() const
{
    CONST_M_RESULT(F_ORTHOGONALIZED_FROM_FVEC, rs_matrix_orthogonalized_from_fvec(this, &r), ref(this)->orthogonalized_from_fvec());
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
    return k;
}
matrix matrix::orthogonalized() const
{
    CONST_M_RESULT(F_ORTHOGONALIZED, rs_matrix_orthogonalized(this, &r), ref(this)->orthogonalized());
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
    return k;
}
matrix matrix::transpose() const
{
    CONST_M_RESULT(F_TRANSPOSE, rs_matrix_transpose(this, &r), ref(this)->transpose());
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
    return k;
}
matrix matrix::inverse() const
{
    CONST_M_RESULT(F_INVERSE, rs_matrix_inverse(this, &r), ref(this)->inverse());
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
    return k;
}

bool matrix::rows_match(const matrix &m) const
{
    if (mx_cpp_only(F_ROWS_MATCH))
        return ref(this)->rows_match(*ref(&m));
    mx_check c;
    ck_begin(&c, F_ROWS_MATCH);
    bool r = rs_matrix_rows_match(this, &m);
    ck_mid(&c);
    bool k = ref(this)->rows_match(*ref(&m));
    ck_i(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F9(*this), F9(m), (const char *)0);
    return k;
}
int matrix::has_zero_axis() const
{
    if (mx_cpp_only(F_HAS_ZERO_AXIS))
        return ref(this)->has_zero_axis();
    mx_check c;
    ck_begin(&c, F_HAS_ZERO_AXIS);
    int r = rs_matrix_has_zero_axis(this);
    ck_mid(&c);
    int k = ref(this)->has_zero_axis();
    ck_i(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
    return k;
}
int matrix::is_valid() const
{
    if (mx_cpp_only(F_IS_VALID))
        return ref(this)->is_valid();
    mx_check c;
    ck_begin(&c, F_IS_VALID);
    int r = rs_matrix_is_valid(this);
    ck_mid(&c);
    int k = ref(this)->is_valid();
    ck_i(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
    return k;
}
float matrix::determinant() const
{
    if (mx_cpp_only(F_DETERMINANT))
        return ref(this)->determinant();
    mx_check c;
    ck_begin(&c, F_DETERMINANT);
    float r = rs_matrix_determinant(this);
    ck_mid(&c);
    float k = ref(this)->determinant();
    ck_f(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
    return k;
}

void matrix::extract_angles(float *p, float *b, float *h) const
{
    if (mx_cpp_only(F_EXTRACT_ANGLES)) {
        ref(this)->extract_angles(p, b, h);
        return;
    }
    mx_check c;
    ck_begin(&c, F_EXTRACT_ANGLES);
    float rp = *p, rb = *b, rh = *h;
    rs_matrix_extract_angles(this, &rp, &rb, &rh);
    ck_mid(&c);
    ref(this)->extract_angles(p, b, h);
    ck_f(&c, "p", rp, *p);
    ck_f(&c, "b", rb, *b);
    ck_f(&c, "h", rh, *h);
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
}
void matrix::get_axis_angle(vector3 *axis, float *angle) const
{
    if (mx_cpp_only(F_GET_AXIS_ANGLE)) {
        ref(this)->get_axis_angle(axis, angle);
        return;
    }
    mx_check c;
    ck_begin(&c, F_GET_AXIS_ANGLE);
    vector3 raxis;
    cp(&raxis, axis);
    float rangle = *angle;
    rs_matrix_get_axis_angle(this, &raxis, &rangle);
    ck_mid(&c);
    ref(this)->get_axis_angle(axis, angle);
    ck_v3(&c, "axis", raxis, *axis);
    ck_f(&c, "angle", rangle, *angle);
    if (ck_end(&c)) ck_log(&c, F9(*this), (const char *)0);
}

// A member that writes this: the Rust runs on a copy (rs), the C++ on this; `in` keeps the inputs for the log.
#define MUT_BEGIN(F, CALL_REF)                                                                                         \
    if (mx_cpp_only(F)) {                                                                                              \
        CALL_REF;                                                                                                      \
        return;                                                                                                        \
    }                                                                                                                  \
    mx_check c;                                                                                                        \
    ck_begin(&c, F);                                                                                                   \
    matrix in, rs;                                                                                                     \
    cp(&in, this);                                                                                                     \
    cp(&rs, this)
#define MUT_END(CALL_REF)                                                                                              \
    ck_mid(&c);                                                                                                        \
    CALL_REF;                                                                                                          \
    ck_m(&c, "this", rs, *this)
#define REB(p) rebase(p, this, &rs, sizeof(matrix))

void matrix::set_from_sincos(float sp, float cp_, float sb, float cb, float sh, float ch)
{
    MUT_BEGIN(F_SET_FROM_SINCOS, ref(this)->set_from_sincos(sp, cp_, sb, cb, sh, ch));
    rs_matrix_set_from_sincos(&rs, sp, cp_, sb, cb, sh, ch);
    MUT_END(ref(this)->set_from_sincos(sp, cp_, sb, cb, sh, ch));
    if (ck_end(&c)) ck_log(&c, F1(sp), F1(cp_), F1(sb), F1(cb), F1(sh), F1(ch), (const char *)0);
}
void matrix::set_from_angles(float p, float b, float h)
{
    MUT_BEGIN(F_SET_FROM_ANGLES, ref(this)->set_from_angles(p, b, h));
    rs_matrix_set_from_angles(&rs, p, b, h);
    MUT_END(ref(this)->set_from_angles(p, b, h));
    if (ck_end(&c)) ck_log(&c, F1(p), F1(b), F1(h), (const char *)0);
}
void matrix::set_from_axis_angle(const vector3 &axis, float angle)
{
    MUT_BEGIN(F_SET_FROM_AXIS_ANGLE, ref(this)->set_from_axis_angle(axis, angle));
    vector3 a0;
    cp(&a0, &axis);
    rs_matrix_set_from_axis_angle(&rs, REB(&axis), angle);
    MUT_END(ref(this)->set_from_axis_angle(axis, angle));
    if (ck_end(&c)) ck_log(&c, F3(a0), F1(angle), (const char *)0);
}
void matrix::orthogonalize()
{
    MUT_BEGIN(F_ORTHOGONALIZE, ref(this)->orthogonalize());
    rs_matrix_orthogonalize(&rs);
    MUT_END(ref(this)->orthogonalize());
    if (ck_end(&c)) ck_log(&c, F9(in), (const char *)0);
}
void matrix::orthogonalize_b()
{
    MUT_BEGIN(F_ORTHOGONALIZE_B, ref(this)->orthogonalize_b());
    rs_matrix_orthogonalize_b(&rs);
    MUT_END(ref(this)->orthogonalize_b());
    if (ck_end(&c)) ck_log(&c, F9(in), (const char *)0);
}
void matrix::transpose_in_place()
{
    MUT_BEGIN(F_TRANSPOSE_IN_PLACE, ref(this)->transpose_in_place());
    rs_matrix_transpose_in_place(&rs);
    MUT_END(ref(this)->transpose_in_place());
    if (ck_end(&c)) ck_log(&c, F9(in), (const char *)0);
}
// rand() is drawn by both sides: the rand state is saved before the Rust and written back before the C++, and the two
// end states are compared (trace-only until 2026-12-13).
void matrix::set_random()
{
    MUT_BEGIN(F_SET_RANDOM, ref(this)->set_random());
    rg_rand rnd;
    rg_rand_save(&rnd);
    rs_matrix_set_random(&rs);
    rg_rand_mid(&rnd);
    MUT_END(ref(this)->set_random());
    rg_rand_compare(&rnd, &c, true);
    if (ck_end(&c)) ck_log(&c, F9(in), (const char *)0);
}
void matrix::invert()
{
    MUT_BEGIN(F_INVERT, ref(this)->invert());
    rs_matrix_invert(&rs);
    MUT_END(ref(this)->invert());
    if (ck_end(&c)) ck_log(&c, F9(in), (const char *)0);
}
void matrix::make_identity()
{
    MUT_BEGIN(F_MAKE_IDENTITY, ref(this)->make_identity());
    rs_matrix_make_identity(&rs);
    MUT_END(ref(this)->make_identity());
    if (ck_end(&c)) ck_log(&c, F9(in), (const char *)0);
}
void matrix::set_from_forward(const vector3 &fwd)
{
    MUT_BEGIN(F_SET_FROM_FORWARD, ref(this)->set_from_forward(fwd));
    vector3 f0;
    cp(&f0, &fwd);
    rs_matrix_set_from_forward(&rs, REB(&fwd));
    MUT_END(ref(this)->set_from_forward(fwd));
    if (ck_end(&c)) ck_log(&c, F3(f0), F9(in), (const char *)0);
}
void matrix::set_from_unit_forward(const vector3 &fwd)
{
    MUT_BEGIN(F_SET_FROM_UNIT_FORWARD, ref(this)->set_from_unit_forward(fwd));
    vector3 f0;
    cp(&f0, &fwd);
    rs_matrix_set_from_unit_forward(&rs, REB(&fwd));
    MUT_END(ref(this)->set_from_unit_forward(fwd));
    if (ck_end(&c)) ck_log(&c, F3(f0), F9(in), (const char *)0);
}
void matrix::set_from_forward_up(const vector3 &fwd, const vector3 &up)
{
    MUT_BEGIN(F_SET_FROM_FORWARD_UP, ref(this)->set_from_forward_up(fwd, up));
    vector3 f0, u0;
    cp(&f0, &fwd);
    cp(&u0, &up);
    rs_matrix_set_from_forward_up(&rs, REB(&fwd), REB(&up));
    MUT_END(ref(this)->set_from_forward_up(fwd, up));
    if (ck_end(&c)) ck_log(&c, F3(f0), F3(u0), F9(in), (const char *)0);
}
void matrix::set_from_forward_right(const vector3 &fwd, const vector3 &right)
{
    MUT_BEGIN(F_SET_FROM_FORWARD_RIGHT, ref(this)->set_from_forward_right(fwd, right));
    vector3 f0, r0;
    cp(&f0, &fwd);
    cp(&r0, &right);
    rs_matrix_set_from_forward_right(&rs, REB(&fwd), REB(&right));
    MUT_END(ref(this)->set_from_forward_right(fwd, right));
    if (ck_end(&c)) ck_log(&c, F3(f0), F3(r0), F9(in), (const char *)0);
}
void matrix::rotate_between(const matrix &a, const matrix &b)
{
    MUT_BEGIN(F_ROTATE_BETWEEN, ref(this)->rotate_between(*ref(&a), *ref(&b)));
    matrix a0, b0;
    cp(&a0, &a);
    cp(&b0, &b);
    rs_matrix_rotate_between(&rs, REB(&a), REB(&b));
    MUT_END(ref(this)->rotate_between(*ref(&a), *ref(&b)));
    if (ck_end(&c)) ck_log(&c, F9(in), F9(a0), F9(b0), (const char *)0);
}
#undef MUT_BEGIN
#undef MUT_END
#undef REB

// ---- matrix43 -------------------------------------------------------------------------------------------------------

matrix43 matrix43::operator*(const matrix43 &b) const
{
    if (mx_cpp_only(F_M43_MUL))
        return ref(this)->operator*(*ref(&b));
    mx_check c;
    ck_begin(&c, F_M43_MUL);
    matrix43 r;
    rs_matrix43_mul(this, &b, &r);
    ck_mid(&c);
    matrix43 k = ref(this)->operator*(*ref(&b));
    ck_m43(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F12(*this), F12(b), (const char *)0);
    return k;
}
bool matrix43::equals(const matrix43 &o) const
{
    if (mx_cpp_only(F_M43_EQUALS))
        return ref(this)->equals(*ref(&o));
    mx_check c;
    ck_begin(&c, F_M43_EQUALS);
    bool r = rs_matrix43_equals(this, &o);
    ck_mid(&c);
    bool k = ref(this)->equals(*ref(&o));
    ck_i(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F12(*this), F12(o), (const char *)0);
    return k;
}
matrix43 matrix43::inverse() const
{
    if (mx_cpp_only(F_M43_INVERSE))
        return ref(this)->inverse();
    mx_check c;
    ck_begin(&c, F_M43_INVERSE);
    matrix43 r;
    rs_matrix43_inverse(this, &r);
    ck_mid(&c);
    matrix43 k = ref(this)->inverse();
    ck_m43(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F12(*this), (const char *)0);
    return k;
}

#define MUT43_BEGIN(F, CALL_REF)                                                                                       \
    if (mx_cpp_only(F)) {                                                                                              \
        CALL_REF;                                                                                                      \
        return;                                                                                                        \
    }                                                                                                                  \
    mx_check c;                                                                                                        \
    ck_begin(&c, F);                                                                                                   \
    matrix43 in, rs;                                                                                                   \
    cp(&in, this);                                                                                                     \
    cp(&rs, this)
#define MUT43_END(CALL_REF)                                                                                            \
    ck_mid(&c);                                                                                                        \
    CALL_REF;                                                                                                          \
    ck_m43(&c, "this", rs, *this)
#define REB(p) rebase(p, this, &rs, sizeof(matrix43))

void matrix43::make_identity()
{
    MUT43_BEGIN(F_M43_MAKE_IDENTITY, ref(this)->make_identity());
    rs_matrix43_make_identity(&rs);
    MUT43_END(ref(this)->make_identity());
    if (ck_end(&c)) ck_log(&c, F12(in), (const char *)0);
}
void matrix43::set(const quaternion &q, const vector3 &pos)
{
    MUT43_BEGIN(F_M43_SET, ref(this)->set(q, pos));
    vector3 p0;
    cp(&p0, &pos);
    float q0[4] = { q.x, q.y, q.z, q.w };
    rs_matrix43_set(&rs, REB(&q), REB(&pos));
    MUT43_END(ref(this)->set(q, pos));
    if (ck_end(&c)) ck_log(&c, "q", q0, 4, F3(p0), (const char *)0);
}
void matrix43::set_product_4x4(const matrix43 &a, const matrix43 &b)
{
    MUT43_BEGIN(F_M43_SET_PRODUCT_4X4, ref(this)->set_product_4x4(*ref(&a), *ref(&b)));
    matrix43 a0, b0;
    cp(&a0, &a);
    cp(&b0, &b);
    rs_matrix43_set_product_4x4(&rs, REB(&a), REB(&b));
    MUT43_END(ref(this)->set_product_4x4(*ref(&a), *ref(&b)));
    if (ck_end(&c)) ck_log(&c, F12(a0), F12(b0), (const char *)0);
}
void matrix43::transpose_in_place()
{
    MUT43_BEGIN(F_M43_TRANSPOSE_IN_PLACE, ref(this)->transpose_in_place());
    rs_matrix43_transpose_in_place(&rs);
    MUT43_END(ref(this)->transpose_in_place());
    if (ck_end(&c)) ck_log(&c, F12(in), (const char *)0);
}
#undef MUT43_BEGIN
#undef MUT43_END
#undef REB

void matrix43::get_rotation(matrix *out) const
{
    if (mx_cpp_only(F_M43_GET_ROTATION)) {
        ref(this)->get_rotation(ref(out));
        return;
    }
    mx_check c;
    ck_begin(&c, F_M43_GET_ROTATION);
    matrix r;
    cp(&r, out);
    rs_matrix43_get_rotation(this, &r);
    ck_mid(&c);
    ref(this)->get_rotation(ref(out));
    ck_m(&c, "out", r, *out);
    if (ck_end(&c)) ck_log(&c, F12(*this), (const char *)0);
}

matrix43 matrix43_interpolate(const matrix43 &from, const matrix43 &to, float t)
{
    if (mx_cpp_only(F_M43_INTERPOLATE))
        return cpp_matrix43_interpolate(from, to, t);
    mx_check c;
    ck_begin(&c, F_M43_INTERPOLATE);
    matrix43 r;
    rs_matrix43_interpolate(&from, &to, t, &r);
    ck_mid(&c);
    matrix43 k = cpp_matrix43_interpolate(from, to, t);
    ck_m43(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, F12(from), F12(to), F1(t), (const char *)0);
    return k;
}
matrix43 matrix43_interpolate_quat(const quaternion &qa, const quaternion &qb, const vector3 &pa, const vector3 &pb, float t)
{
    if (mx_cpp_only(F_M43_INTERPOLATE_QUAT))
        return cpp_matrix43_interpolate_quat(qa, qb, pa, pb, t);
    mx_check c;
    ck_begin(&c, F_M43_INTERPOLATE_QUAT);
    matrix43 r;
    rs_matrix43_interpolate_quat(&qa, &qb, &pa, &pb, t, &r);
    ck_mid(&c);
    matrix43 k = cpp_matrix43_interpolate_quat(qa, qb, pa, pb, t);
    ck_m43(&c, "result", r, k);
    if (ck_end(&c)) ck_log(&c, "qa", &qa.x, 4, "qb", &qb.x, 4, F3(pa), F3(pb), F1(t), (const char *)0);
    return k;
}
void matrix43_set_interpolated(matrix43 *out, const quaternion &qa, const quaternion &qb, const vector3 &pa, const vector3 &pb, float t)
{
    if (mx_cpp_only(F_M43_SET_INTERPOLATED)) {
        cpp_matrix43_set_interpolated(out, qa, qb, pa, pb, t);
        return;
    }
    mx_check c;
    ck_begin(&c, F_M43_SET_INTERPOLATED);
    matrix43 rs;
    cp(&rs, out);
    float qa0[4] = { qa.x, qa.y, qa.z, qa.w }, qb0[4] = { qb.x, qb.y, qb.z, qb.w };
    vector3 pa0, pb0;
    cp(&pa0, &pa);
    cp(&pb0, &pb);
    rs_matrix43_set_interpolated(&rs, rebase(&qa, out, &rs, sizeof(matrix43)), rebase(&qb, out, &rs, sizeof(matrix43)),
                                 rebase(&pa, out, &rs, sizeof(matrix43)), rebase(&pb, out, &rs, sizeof(matrix43)), t);
    ck_mid(&c);
    cpp_matrix43_set_interpolated(out, qa, qb, pa, pb, t);
    ck_m43(&c, "out", rs, *out);
    if (ck_end(&c)) ck_log(&c, "qa", qa0, 4, "qb", qb0, 4, F3(pa0), F3(pb0), F1(t), (const char *)0);
}

#endif // RUST_MATRIX_CHECK

#endif // RUST_MATRIX
