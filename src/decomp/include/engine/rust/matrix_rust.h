// engine/rust/matrix_rust.h - the Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the engine's matrix
// maths (vsdk/matrix.cpp) also written in Rust (src/rust/pathfinding, module matrix), for the 64-bit player build
// only. Not original source. Used only with RUST_MATRIX (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// The unit's functions are almost all members of matrix / matrix43, and a member cannot be renamed by a #define of
// its name without a declaration in the class (vsdk/math/matrix.h, a shared header). So the C++ reference bodies are
// renamed by their class instead: with RUST_MATRIX, vsdk/matrix.cpp #defines `matrix` to `cpp_matrix_ref::matrix`
// (and `matrix43` to `cpp_matrix_ref::matrix43`) around each ported function, which makes each body a member of the
// empty derived classes below (same layout, no virtuals). The bodies are unchanged and call each other through the
// reference classes, as the pilot's cpp_* bodies do. The three free functions use the pilot's rename
// (`#define matrix43_interpolate cpp_matrix43_interpolate`). Without RUST_MATRIX the unit's preprocessed text is
// unchanged (the windows sit above the address comments, as the sweep needs).
//
// modern/rust_matrix.cpp then defines the public members: each forwards to the Rust export rs_matrix_<name> (--rust),
// or runs both and compares (--rust-check). The glue calls a reference body by casting `this` to the derived class.
// Constructors stay C++ (rust-port.md: constructors are not ported), and so do the header inlines (vector3::set,
// operator==, matrix43::transform / set_position / get_position / set_rotation): the Rust repeats their arithmetic
// where a ported body uses them, as clang inlines them there.
//
// Returns by value: every Rust export that returns a matrix / matrix43 takes an out pointer as its last argument
// (no struct return across the C ABI), and `this` is the first argument.
#ifndef ENGINE_RUST_MATRIX_RUST_H
#define ENGINE_RUST_MATRIX_RUST_H

#include <stddef.h>
#include "vsdk/math/matrix.h"

#ifdef _WIN64
// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/matrix.rs has the same numbers).
static_assert(sizeof(vector3) == 12 && sizeof(matrix) == 36 && sizeof(matrix43) == 48 && sizeof(quaternion) == 16,
              "matrix_rust: sizes");
static_assert(offsetof(matrix, uvec) == 12 && offsetof(matrix, fvec) == 24, "matrix_rust: matrix rows");
#endif

namespace cpp_matrix_ref {

// The reference bodies of the matrix members (vsdk/matrix.cpp under RUST_MATRIX). Inside this namespace `matrix` is
// the derived class, so the declarations read as the originals in vsdk/math/matrix.h.
struct matrix : ::matrix {
    using ::matrix::matrix;
    matrix() {}
    matrix operator*(const matrix &m) const;
    matrix multiply_by_transpose(const matrix &m) const;
    matrix multiply_transposed(const matrix &m) const;
    bool rows_match(const matrix &m) const;
    void set_from_sincos(float sp, float cp, float sb, float cb, float sh, float ch);
    void set_from_angles(float p, float b, float h);
    void set_from_axis_angle(const vector3 &axis, float angle);
    void extract_angles(float *p, float *b, float *h) const;
    void get_axis_angle(vector3 *axis, float *angle) const;
    int has_zero_axis() const;
    int is_valid() const;
    float determinant() const;
    matrix orthogonalized_from_fvec() const;
    matrix orthogonalized() const;
    matrix transpose() const;
    matrix inverse() const;
    void orthogonalize();
    void orthogonalize_b();
    void transpose_in_place();
    void set_random();
    void invert();
    void make_identity();
    void set_from_forward(const vector3 &fwd);
    void set_from_unit_forward(const vector3 &fwd);
    void set_from_forward_up(const vector3 &fwd, const vector3 &up);
    void set_from_forward_right(const vector3 &fwd, const vector3 &right);
    void rotate_between(const matrix &a, const matrix &b);
};

struct matrix43 : ::matrix43 {
    using ::matrix43::matrix43;
    matrix43() {}
    matrix43 operator*(const matrix43 &m) const;
    bool equals(const matrix43 &m) const;
    matrix43 inverse() const;
    void make_identity();
    void set(const quaternion &q, const vector3 &pos);
    void set_product_4x4(const matrix43 &a, const matrix43 &b);
    void get_rotation(matrix *out) const;
    void transpose_in_place();
};

static inline matrix *ref(::matrix *m) { return static_cast<matrix *>(m); }
static inline const matrix *ref(const ::matrix *m) { return static_cast<const matrix *>(m); }
static inline matrix43 *ref(::matrix43 *m) { return static_cast<matrix43 *>(m); }
static inline const matrix43 *ref(const ::matrix43 *m) { return static_cast<const matrix43 *>(m); }

} // namespace cpp_matrix_ref

// The free functions' reference bodies (renamed in vsdk/matrix.cpp under RUST_MATRIX).
matrix43 cpp_matrix43_interpolate(const matrix43 &from, const matrix43 &to, float t);
matrix43 cpp_matrix43_interpolate_quat(const quaternion &qa, const quaternion &qb, const vector3 &pa, const vector3 &pb,
                                       float t);
void cpp_matrix43_set_interpolated(matrix43 *out, const quaternion &qa, const quaternion &qb, const vector3 &pa,
                                   const vector3 &pb, float t);

// The Rust exports (src/rust/pathfinding/src/matrix.rs). `self` = this; `out` = the by-value result.
extern "C" {
void rs_matrix_mul(const matrix *self, const matrix *m, matrix *out);
void rs_matrix_multiply_by_transpose(const matrix *self, const matrix *m, matrix *out);
void rs_matrix_multiply_transposed(const matrix *self, const matrix *m, matrix *out);
bool rs_matrix_rows_match(const matrix *self, const matrix *m);
void rs_matrix_set_from_sincos(matrix *self, float sp, float cp, float sb, float cb, float sh, float ch);
void rs_matrix_set_from_angles(matrix *self, float p, float b, float h);
void rs_matrix_set_from_axis_angle(matrix *self, const vector3 *axis, float angle);
void rs_matrix_extract_angles(const matrix *self, float *p, float *b, float *h);
void rs_matrix_get_axis_angle(const matrix *self, vector3 *axis, float *angle);
int rs_matrix_has_zero_axis(const matrix *self);
int rs_matrix_is_valid(const matrix *self);
float rs_matrix_determinant(const matrix *self);
void rs_matrix_orthogonalized_from_fvec(const matrix *self, matrix *out);
void rs_matrix_orthogonalized(const matrix *self, matrix *out);
void rs_matrix_transpose(const matrix *self, matrix *out);
void rs_matrix_inverse(const matrix *self, matrix *out);
void rs_matrix_orthogonalize(matrix *self);
void rs_matrix_orthogonalize_b(matrix *self);
void rs_matrix_transpose_in_place(matrix *self);
void rs_matrix_set_random(matrix *self);
void rs_matrix_invert(matrix *self);
void rs_matrix_make_identity(matrix *self);
void rs_matrix_set_from_forward(matrix *self, const vector3 *fwd);
void rs_matrix_set_from_unit_forward(matrix *self, const vector3 *fwd);
void rs_matrix_set_from_forward_up(matrix *self, const vector3 *fwd, const vector3 *up);
void rs_matrix_set_from_forward_right(matrix *self, const vector3 *fwd, const vector3 *right);
void rs_matrix_rotate_between(matrix *self, const matrix *a, const matrix *b);
void rs_matrix43_mul(const matrix43 *self, const matrix43 *b, matrix43 *out);
bool rs_matrix43_equals(const matrix43 *self, const matrix43 *o);
void rs_matrix43_inverse(const matrix43 *self, matrix43 *out);
void rs_matrix43_make_identity(matrix43 *self);
void rs_matrix43_set(matrix43 *self, const quaternion *q, const vector3 *pos);
void rs_matrix43_set_product_4x4(matrix43 *self, const matrix43 *a, const matrix43 *b);
void rs_matrix43_get_rotation(const matrix43 *self, matrix *out);
void rs_matrix43_transpose_in_place(matrix43 *self);
void rs_matrix43_interpolate(const matrix43 *from, const matrix43 *to, float t, matrix43 *out);
void rs_matrix43_interpolate_quat(const quaternion *qa, const quaternion *qb, const vector3 *pa, const vector3 *pb, float t,
                                  matrix43 *out);
void rs_matrix43_set_interpolated(matrix43 *out, const quaternion *qa, const quaternion *qb, const vector3 *pa,
                                  const vector3 *pb, float t);
// One counter per export (the order of RS_MATRIX_FN below), bumped by the Rust on each call.
extern unsigned long long rs_matrix_counters[38];
}

// The ported functions, in the order of rs_matrix_counters (the glue's tables use the same order).
#define RS_MATRIX_FN_COUNT 38

#endif
