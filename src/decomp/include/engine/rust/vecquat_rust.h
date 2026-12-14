// engine/rust/vecquat_rust.h - the Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the engine's vector and
// quaternion maths (vsdk/unnamed_vector_0x523f30.cpp, vsdk/unnamed_quaternion_0x5225b0.cpp) also written in Rust
// (src/rust/pathfinding/src/vecquat.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_VECQUAT (tools/link-build.mjs --rust / --rust-check, clang x64). Notes: src/rust/notes/vecquat.md.
//
// The window device (src/rust/notes/README.md, "Shared helpers"): with RUST_VECQUAT the two units #define
// `vector3`, `vector2`, `quaternion` and `cquat` to the data-less derived classes below around their ported functions,
// and each ported free function to its cpp_vq_ name, so every unchanged body becomes a C++ reference body. Inside the
// windows the bodies call each other's reference versions (the same class or the cpp_vq_ name). The constructors
// (quaternion(const matrix &), quaternion(const matrix *)) and the static initialisers stay outside the windows and
// call the public names. Without RUST_VECQUAT the units' preprocessed text is unchanged.
//
// modern/rust_vecquat.cpp defines the public names: each forwards to rs_vq_<name> (--rust), or runs both and compares
// (--rust-check). ABI of the Rust exports: `this` first, a by-value argument by pointer, a result returned by value
// through an out pointer as the last argument.
#ifndef ENGINE_RUST_VECQUAT_RUST_H
#define ENGINE_RUST_VECQUAT_RUST_H

#include <stddef.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/math/matrix.h"

#ifdef _WIN64
// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/vecquat.rs has the same numbers).
static_assert(sizeof(vector2) == 8 && sizeof(vector3) == 12 && sizeof(matrix) == 36 && sizeof(matrix43) == 48 &&
                  sizeof(quaternion) == 16 && sizeof(cquat) == 8,
              "vecquat_rust: sizes");
static_assert(offsetof(vector3, z) == 8 && offsetof(quaternion, w) == 12 && offsetof(cquat, w) == 6 &&
                  offsetof(matrix, uvec) == 12 && offsetof(matrix, fvec) == 24,
              "vecquat_rust: offsets");
#endif

// ---- The reference classes (the units' bodies under RUST_VECQUAT) --------------------------------------------------

struct vq_vector2_cpp : ::vector2 {
    using ::vector2::vector2;
    using ::vector2::operator=;
    vq_vector2_cpp() {}
    vq_vector2_cpp(const ::vector2 &v) : ::vector2(v) {}
    float len() const;
    float len_sq() const;
    float normalize();
    void negate();
};

struct vq_vector3_cpp : ::vector3 {
    using ::vector3::vector3;
    using ::vector3::operator=;
    vq_vector3_cpp() {}
    vq_vector3_cpp(const ::vector3 &v) : ::vector3(v) {}
    void get_major_axis(int *axis, int *u, int *v) const;
    float length_quick() const;
    float dot_xyz(float x, float y, float z) const;
    int is_zero() const;
    int is_valid() const;
    vq_vector3_cpp normalized() const;
    vq_vector3_cpp normalized_or_x() const;
    vq_vector3_cpp negated_b() const;
    vq_vector3_cpp rotated(const matrix &m) const;
    vq_vector3_cpp unrotated(const matrix &m) const;
    void normalize();
    float normalize_length();
    void normalize_safe();
    float normalize_safe_length();
    void negate();
    void rotate(const matrix &m);
    void unrotate(const matrix &m);
    void zero();
    void random_unit_vector();
    void random_direction();
    void random_direction_in_cone(float min_z);
    void random_direction_in_cone_axis(vq_vector3_cpp axis, float min_z);
};

struct vq_quaternion_cpp : ::quaternion {
    using ::quaternion::quaternion;
    using ::quaternion::operator=;
    vq_quaternion_cpp() {}
    vq_quaternion_cpp(const ::quaternion &q) : ::quaternion(q) {}
    vq_quaternion_cpp multiply(const vq_quaternion_cpp &q) const;
    void to_matrix(matrix *out) const;
    void to_matrix_b(matrix *out) const;
    vq_quaternion_cpp normalized() const;
    vq_quaternion_cpp conjugate() const;
    vq_quaternion_cpp log() const;
    vq_quaternion_cpp exp() const;
    void normalize();
    void negate_xyz();
    void log_in_place();
    void exp_in_place();
    void make_identity();
};

struct vq_cquat_cpp : ::cquat {
    using ::cquat::cquat;
    using ::cquat::operator=;
    vq_cquat_cpp() {}
    vq_cquat_cpp(const ::cquat &q) : ::cquat(q) {}
    vq_cquat_cpp multiply(const vq_cquat_cpp &q) const;
    vq_cquat_cpp normalized() const;
    vq_cquat_cpp conjugate() const;
    vq_cquat_cpp log() const;
    vq_cquat_cpp exp() const;
    void normalize();
    void negate_xyz();
    void log_in_place();
    void exp_in_place();
    void set(const vq_quaternion_cpp &q);
};

static inline vq_vector2_cpp *vq(::vector2 *p) { return static_cast<vq_vector2_cpp *>(p); }
static inline const vq_vector2_cpp *vq(const ::vector2 *p) { return static_cast<const vq_vector2_cpp *>(p); }
static inline vq_vector3_cpp *vq(::vector3 *p) { return static_cast<vq_vector3_cpp *>(p); }
static inline const vq_vector3_cpp *vq(const ::vector3 *p) { return static_cast<const vq_vector3_cpp *>(p); }
static inline vq_quaternion_cpp *vq(::quaternion *p) { return static_cast<vq_quaternion_cpp *>(p); }
static inline const vq_quaternion_cpp *vq(const ::quaternion *p) { return static_cast<const vq_quaternion_cpp *>(p); }
static inline vq_cquat_cpp *vq(::cquat *p) { return static_cast<vq_cquat_cpp *>(p); }
static inline const vq_cquat_cpp *vq(const ::cquat *p) { return static_cast<const vq_cquat_cpp *>(p); }

// The free functions' reference bodies (renamed in the units under RUST_VECQUAT).
float cpp_vq_vector3_project_onto_normal(vq_vector3_cpp *out, const vq_vector3_cpp *v, const vq_vector3_cpp *n);
void cpp_vq_vector3_remove_normal_component(vq_vector3_cpp *out, const vq_vector3_cpp *v, const vq_vector3_cpp *n);
float cpp_vq_distance(const vq_vector3_cpp *a, const vq_vector3_cpp *b);
float cpp_vq_distance_squared(const vq_vector3_cpp *a, const vq_vector3_cpp *b);
float cpp_vq_distance_quick(const vq_vector3_cpp *a, const vq_vector3_cpp *b);
float cpp_vq_dot_of_difference(const vq_vector3_cpp *a, const vq_vector3_cpp *b, const vq_vector3_cpp *c);
float cpp_vq_vector3_normalized_dir(vq_vector3_cpp *out, const vq_vector3_cpp *a, const vq_vector3_cpp *b);
int cpp_vq_vector3_near_equal(const vq_vector3_cpp *a, const vq_vector3_cpp *b);
void cpp_vq_vector3_normal(vq_vector3_cpp *out, const vq_vector3_cpp *p0, const vq_vector3_cpp *p1, const vq_vector3_cpp *p2);
void cpp_vq_vector3_perp(vq_vector3_cpp *out, const vq_vector3_cpp *p0, const vq_vector3_cpp *p1, const vq_vector3_cpp *p2);
float cpp_vq_vector3_angle_and_axis(const vq_vector3_cpp *a, const vq_vector3_cpp *b, const vq_vector3_cpp *axis);
float cpp_vq_direction_dot(const vq_vector3_cpp *dir, const vq_vector3_cpp *from, const vq_vector3_cpp *to);
void cpp_vq_project_onto_plane(vq_vector3_cpp *out, const vq_vector3_cpp *v, const vq_vector3_cpp *n, const vq_vector3_cpp *p);
void cpp_vq_vector3_rotate_about_axis(vq_vector3_cpp *out, const vq_vector3_cpp *v, float angle, const vq_vector3_cpp *origin,
                                      const vq_vector3_cpp *axis);
void cpp_vq_vector3_rotate_towards(vq_vector3_cpp *out, const vq_vector3_cpp *from, const vq_vector3_cpp *to, float t);
void cpp_vq_vector3_rotate_towards_unit(vq_vector3_cpp *out, const vq_vector3_cpp *from, const vq_vector3_cpp *to, float t);
void cpp_vq_bounding_sphere_from_points(const vq_vector3_cpp *pts, int n, vq_vector3_cpp *center, float *radius);
float cpp_vq_polygon_calc_centroid(int n, const vq_vector3_cpp *verts, vq_vector3_cpp *centroid);
void cpp_vq_vector3_world_to_local(vq_vector3_cpp *v, const vq_vector3_cpp *origin, const matrix *orient);
void cpp_vq_vector3_local_to_world(vq_vector3_cpp *v, const vq_vector3_cpp *origin, const matrix *orient);
float cpp_vq_vector2_distance(const vq_vector2_cpp *a, const vq_vector2_cpp *b);
float cpp_vq_vector2_distance_squared(const vq_vector2_cpp *a, const vq_vector2_cpp *b);
float cpp_vq_vector2_dist_sq_to_line(const vq_vector2_cpp *p, const vq_vector2_cpp *a, const vq_vector2_cpp *b);
float cpp_vq_vector2_closest_point_on_segment(const vq_vector2_cpp *p, const vq_vector2_cpp *a, const vq_vector2_cpp *b,
                                              vq_vector2_cpp *out);
bool cpp_vq_vector2_segment_circle_intersect(const vq_vector2_cpp *a, const vq_vector2_cpp *b, const vq_vector2_cpp *p,
                                             float margin, float *t);
float cpp_vq_quaternion_dot(const vq_quaternion_cpp *a, const vq_quaternion_cpp *b);
float cpp_vq_cquat_dot(const vq_cquat_cpp *a, const vq_cquat_cpp *b);
void cpp_vq_quaternion_slerp(vq_quaternion_cpp *out, const vq_quaternion_cpp *a, const vq_quaternion_cpp *b, float t);
void cpp_vq_cquat_slerp(vq_cquat_cpp *out, const vq_cquat_cpp *a, const vq_cquat_cpp *b, float t);
void cpp_vq_quaternion_squad(vq_quaternion_cpp *out, const vq_quaternion_cpp *p, const vq_quaternion_cpp *a,
                             const vq_quaternion_cpp *b, const vq_quaternion_cpp *q, float t);
void cpp_vq_cquat_squad(vq_quaternion_cpp *out, const vq_cquat_cpp *p, const vq_cquat_cpp *a, const vq_cquat_cpp *b,
                        const vq_cquat_cpp *q, float t);
vq_quaternion_cpp cpp_vq_quaternion_log_of_delta(const vq_quaternion_cpp *a, const vq_quaternion_cpp *b);
vq_cquat_cpp cpp_vq_cquat_log_of_delta(const vq_cquat_cpp *a, const vq_cquat_cpp *b);

// ---- The Rust exports (src/rust/pathfinding/src/vecquat.rs), in the order of rs_vecquat_counters -------------------

#define VQ_FUNCTIONS(X)                                                                                                  \
    X(V2_LEN, "vector2::len")                                                                                            \
    X(V2_LEN_SQ, "vector2::len_sq")                                                                                      \
    X(V2_NORMALIZE, "vector2::normalize")                                                                                \
    X(V2_NEGATE, "vector2::negate")                                                                                      \
    X(V3_GET_MAJOR_AXIS, "vector3::get_major_axis")                                                                      \
    X(V3_LENGTH_QUICK, "vector3::length_quick")                                                                          \
    X(V3_DOT_XYZ, "vector3::dot_xyz")                                                                                    \
    X(V3_IS_ZERO, "vector3::is_zero")                                                                                    \
    X(V3_IS_VALID, "vector3::is_valid")                                                                                  \
    X(V3_NORMALIZED, "vector3::normalized")                                                                              \
    X(V3_NORMALIZED_OR_X, "vector3::normalized_or_x")                                                                    \
    X(V3_NEGATED_B, "vector3::negated_b")                                                                                \
    X(V3_ROTATED, "vector3::rotated")                                                                                    \
    X(V3_UNROTATED, "vector3::unrotated")                                                                                \
    X(V3_NORMALIZE, "vector3::normalize")                                                                                \
    X(V3_NORMALIZE_LENGTH, "vector3::normalize_length")                                                                  \
    X(V3_NORMALIZE_SAFE, "vector3::normalize_safe")                                                                      \
    X(V3_NORMALIZE_SAFE_LENGTH, "vector3::normalize_safe_length")                                                        \
    X(V3_NEGATE, "vector3::negate")                                                                                      \
    X(V3_ROTATE, "vector3::rotate")                                                                                      \
    X(V3_UNROTATE, "vector3::unrotate")                                                                                  \
    X(V3_ZERO, "vector3::zero")                                                                                          \
    X(V3_RANDOM_UNIT_VECTOR, "vector3::random_unit_vector")                                                              \
    X(V3_RANDOM_DIRECTION, "vector3::random_direction")                                                                  \
    X(V3_RANDOM_DIRECTION_IN_CONE, "vector3::random_direction_in_cone")                                                  \
    X(V3_RANDOM_DIRECTION_IN_CONE_AXIS, "vector3::random_direction_in_cone_axis")                                        \
    X(PROJECT_ONTO_NORMAL, "vector3_project_onto_normal")                                                                \
    X(REMOVE_NORMAL_COMPONENT, "vector3_remove_normal_component")                                                        \
    X(DISTANCE, "distance")                                                                                              \
    X(DISTANCE_SQUARED, "distance_squared")                                                                              \
    X(DISTANCE_QUICK, "distance_quick")                                                                                  \
    X(DOT_OF_DIFFERENCE, "dot_of_difference")                                                                            \
    X(NORMALIZED_DIR, "vector3_normalized_dir")                                                                          \
    X(NEAR_EQUAL, "vector3_near_equal")                                                                                  \
    X(NORMAL, "vector3_normal")                                                                                          \
    X(PERP, "vector3_perp")                                                                                              \
    X(ANGLE_AND_AXIS, "vector3_angle_and_axis")                                                                          \
    X(DIRECTION_DOT, "direction_dot")                                                                                    \
    X(PROJECT_ONTO_PLANE, "project_onto_plane")                                                                          \
    X(ROTATE_ABOUT_AXIS, "vector3_rotate_about_axis")                                                                    \
    X(ROTATE_TOWARDS, "vector3_rotate_towards")                                                                          \
    X(ROTATE_TOWARDS_UNIT, "vector3_rotate_towards_unit")                                                                \
    X(BOUNDING_SPHERE, "bounding_sphere_from_points")                                                                    \
    X(POLYGON_CENTROID, "polygon_calc_centroid")                                                                         \
    X(WORLD_TO_LOCAL, "vector3_world_to_local")                                                                          \
    X(LOCAL_TO_WORLD, "vector3_local_to_world")                                                                          \
    X(V2_DISTANCE, "vector2_distance")                                                                                   \
    X(V2_DISTANCE_SQUARED, "vector2_distance_squared")                                                                   \
    X(V2_DIST_SQ_TO_LINE, "vector2_dist_sq_to_line")                                                                     \
    X(V2_CLOSEST_POINT, "vector2_closest_point_on_segment")                                                              \
    X(V2_SEGMENT_CIRCLE, "vector2_segment_circle_intersect")                                                             \
    X(Q_MULTIPLY, "quaternion::multiply")                                                                                \
    X(CQ_MULTIPLY, "cquat::multiply")                                                                                    \
    X(Q_TO_MATRIX, "quaternion::to_matrix")                                                                              \
    X(Q_TO_MATRIX_B, "quaternion::to_matrix_b")                                                                          \
    X(Q_NORMALIZED, "quaternion::normalized")                                                                            \
    X(Q_CONJUGATE, "quaternion::conjugate")                                                                              \
    X(Q_LOG, "quaternion::log")                                                                                          \
    X(Q_EXP, "quaternion::exp")                                                                                          \
    X(Q_NORMALIZE, "quaternion::normalize")                                                                              \
    X(Q_NEGATE_XYZ, "quaternion::negate_xyz")                                                                            \
    X(Q_LOG_IN_PLACE, "quaternion::log_in_place")                                                                        \
    X(Q_EXP_IN_PLACE, "quaternion::exp_in_place")                                                                        \
    X(CQ_NORMALIZED, "cquat::normalized")                                                                                \
    X(CQ_CONJUGATE, "cquat::conjugate")                                                                                  \
    X(CQ_LOG, "cquat::log")                                                                                              \
    X(CQ_EXP, "cquat::exp")                                                                                              \
    X(CQ_NORMALIZE, "cquat::normalize")                                                                                  \
    X(CQ_NEGATE_XYZ, "cquat::negate_xyz")                                                                                \
    X(CQ_LOG_IN_PLACE, "cquat::log_in_place")                                                                            \
    X(CQ_EXP_IN_PLACE, "cquat::exp_in_place")                                                                            \
    X(Q_MAKE_IDENTITY, "quaternion::make_identity")                                                                      \
    X(Q_DOT, "quaternion_dot")                                                                                           \
    X(CQ_DOT, "cquat_dot")                                                                                               \
    X(Q_SLERP, "quaternion_slerp")                                                                                       \
    X(CQ_SLERP, "cquat_slerp")                                                                                           \
    X(Q_SQUAD, "quaternion_squad")                                                                                       \
    X(CQ_SQUAD, "cquat_squad")                                                                                           \
    X(Q_LOG_OF_DELTA, "quaternion_log_of_delta")                                                                         \
    X(CQ_LOG_OF_DELTA, "cquat_log_of_delta")                                                                             \
    X(CQ_SET, "cquat::set")

#define VQ_ENUM(id, name) VQ_F_##id,
enum { VQ_FUNCTIONS(VQ_ENUM) VQ_F_COUNT };
#undef VQ_ENUM
// Event counters after the functions (the Rust's): cquat normalisations whose squared length wrapped past 2^31.
#define VQ_EV_CQ_SUM_WRAPPED VQ_F_COUNT
#define RS_VECQUAT_COUNTERS (VQ_F_COUNT + 1)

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
// One counter per export (the order of VQ_FUNCTIONS), then the event counters; bumped by the Rust.
extern unsigned long long rs_vecquat_counters[RS_VECQUAT_COUNTERS];
}

#endif
