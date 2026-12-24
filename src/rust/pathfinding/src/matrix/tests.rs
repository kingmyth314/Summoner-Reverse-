//! Unit tests of the matrix module (cargo test): hand-made cases with exact answers. The bit-for-bit comparison with
//! the C++ is tools/rust-matrix-difftest.mjs; these only catch gross mistakes (a swapped index, a wrong row).
//!
//! `cargo test` links no C++, so the shims and the one global the module uses get simple stand-ins here (the real
//! ones are the vector, floatmath and quaternion units, through modern/rust_matrix.cpp).

use super::*;

pub static Homogeneous_column: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

fn tlen(v: &vector3) -> f32 {
    ((v.x as f64) * (v.x as f64) + (v.y as f64) * (v.y as f64) + (v.z as f64) * (v.z as f64)).sqrt() as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_dot_xyz(v: *const vector3, x: f32, y: f32, z: f32) -> f32 {
    ((*v).x as f64 * x as f64 + (*v).y as f64 * y as f64 + (*v).z as f64 * z as f64) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_normalized(v: *const vector3, out: *mut vector3) {
    let l = tlen(&*v);
    *out = vector3 { x: (*v).x / l, y: (*v).y / l, z: (*v).z / l };
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_normalize(v: *mut vector3) {
    let c = *v;
    rs_cb_matrix_normalized(&c, v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_normalize_length(v: *mut vector3) -> f32 {
    let l = tlen(&*v);
    if l != 0.0 {
        rs_cb_matrix_normalize(v);
    }
    l
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_vector3_is_valid(v: *const vector3) -> i32 {
    ((*v).x.is_finite() && (*v).y.is_finite() && (*v).z.is_finite()) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_random_direction(v: *mut vector3) {
    *v = vector3 { x: 0.0, y: 0.0, z: 1.0 };
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_negated_b(v: *const vector3, out: *mut vector3) {
    *out = vector3 { x: -(*v).x, y: -(*v).y, z: -(*v).z };
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_near_equal(a: *const vector3, b: *const vector3) -> i32 {
    (((*a).x - (*b).x).abs() < 1e-4 && ((*a).y - (*b).y).abs() < 1e-4 && ((*a).z - (*b).z).abs() < 1e-4) as i32
}
#[export_name = "rs_engine_misc_atan2_fast"]
pub extern "C" fn rs_cb_matrix_atan2_fast(y: f32, x: f32) -> f32 {
    y.atan2(x)
}
#[export_name = "rs_engine_misc_cross_2d"]
pub extern "C" fn rs_cb_matrix_cross_2d(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ax * by - ay * bx
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_quat_from_matrix(out: *mut quaternion, _m: *const matrix) {
    *out = quaternion { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_quat_slerp(out: *mut quaternion, a: *const quaternion, _b: *const quaternion, _t: f32) {
    *out = *a;
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_quat_to_matrix(_q: *const quaternion, out: *mut matrix) {
    (*(out as *mut matrix43)).m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]];
}

fn m(r: [f32; 3], u: [f32; 3], f: [f32; 3]) -> matrix {
    from_rows([r, u, f])
}
const ID: matrix = matrix {
    rvec: vector3 { x: 1.0, y: 0.0, z: 0.0 },
    uvec: vector3 { x: 0.0, y: 1.0, z: 0.0 },
    fvec: vector3 { x: 0.0, y: 0.0, z: 1.0 },
};

#[test]
fn products() {
    let a = m([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 10.0]);
    let mut r = matrix::default();
    unsafe { rs_matrix_mul(&a, &ID, &mut r) };
    assert_eq!(r, a); // m * identity-as-this: rows of m
    unsafe { rs_matrix_mul(&ID, &a, &mut r) };
    assert_eq!(r, a);
    // multiply_transposed(m) = m * this^T; with this = identity it is m.
    unsafe { rs_matrix_multiply_transposed(&ID, &a, &mut r) };
    assert_eq!(r, a);
    // multiply_by_transpose(m) = m^T * this; with this = identity it is m^T.
    unsafe { rs_matrix_multiply_by_transpose(&ID, &a, &mut r) };
    assert_eq!(r, transpose(&a));
    // row 0 of a * b with this = a, m = b: b.r . columns of a
    let b = m([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    unsafe { rs_matrix_mul(&a, &b, &mut r) };
    assert_eq!(r, m([1.0, 2.0, 3.0], [7.0, 8.0, 10.0], [4.0, 5.0, 6.0]));
}

#[test]
fn determinant_and_inverse() {
    let a = m([2.0, 0.0, 0.0], [0.0, 4.0, 0.0], [0.0, 0.0, 8.0]);
    assert_eq!(unsafe { rs_matrix_determinant(&a) }, 64.0);
    let mut r = matrix::default();
    unsafe { rs_matrix_inverse(&a, &mut r) };
    assert_eq!(r, m([0.5, 0.0, 0.0], [0.0, 0.25, 0.0], [0.0, 0.0, 0.125]));
    let mut z = matrix::default();
    unsafe { rs_matrix_invert(&mut z) }; // singular: unchanged
    assert_eq!(z, matrix::default());
}

#[test]
fn transposes() {
    let a = m([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]);
    let mut t = a;
    unsafe { rs_matrix_transpose_in_place(&mut t) };
    assert_eq!(t, transpose(&a));
    let mut q = matrix43 { m: [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0], [10.0, 11.0, 12.0]] };
    unsafe { rs_matrix43_transpose_in_place(&mut q) };
    // the original's rotations: m11 <- m01 <- m10 <- m30 <- m12 <- old m11; m22 <- m02 <- m20 <- m21 <- m31 <- old m22
    assert_eq!(q.m, [[1.0, 4.0, 7.0], [10.0, 2.0, 5.0], [8.0, 11.0, 3.0], [6.0, 9.0, 12.0]]);
}

#[test]
fn forward_and_axes() {
    let mut a = matrix::default();
    let f = vector3 { x: 0.0, y: 0.0, z: 1.0 };
    unsafe { rs_matrix_set_from_forward(&mut a, &f) };
    assert_eq!(a, ID);
    let up = vector3 { x: 0.0, y: -1.0, z: 0.0 };
    unsafe { rs_matrix_set_from_forward(&mut a, &up) };
    assert_eq!(a, m([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]));
    assert_eq!(unsafe { rs_matrix_has_zero_axis(&ID) }, 0);
    assert_eq!(unsafe { rs_matrix_has_zero_axis(&matrix::default()) }, 1);
    let (mut axis, mut angle) = (vector3::default(), 1.0f32);
    unsafe { rs_matrix_get_axis_angle(&ID, &mut axis, &mut angle) };
    assert_eq!((axis, angle), (vector3 { x: 1.0, y: 0.0, z: 0.0 }, 0.0));
    let (mut p, mut b, mut h) = (9.0f32, 9.0f32, 9.0f32);
    unsafe { rs_matrix_extract_angles(&ID, &mut p, &mut b, &mut h) };
    assert_eq!((p, b, h), (0.0, 0.0, 0.0));
    unsafe { rs_matrix_set_from_angles(&mut a, 0.0, 0.0, 0.0) };
    assert_eq!(a, ID);
}

#[test]
fn matrix43_ops() {
    let a = matrix43 { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 2.0, 3.0]] };
    let b = matrix43 { m: [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [10.0, 20.0, 30.0]] };
    let mut r = matrix43::default();
    unsafe { rs_matrix43_mul(&a, &b, &mut r) };
    // position row: (1, 2, 3) rotated by b plus b's position
    assert_eq!(r.m[3], [8.0, 21.0, 33.0]);
    let mut s = a;
    unsafe { rs_matrix43_set_product_4x4(&mut s, &a, &b) };
    assert_eq!(s, r);
    let mut inv = matrix43::default();
    unsafe { rs_matrix43_inverse(&b, &mut inv) };
    let mut back = matrix43::default();
    unsafe { rs_matrix43_mul(&b, &inv, &mut back) };
    assert_eq!(back.m, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]]);
    assert!(unsafe { rs_matrix43_equals(&a, &a) });
    assert!(!unsafe { rs_matrix43_equals(&a, &b) });
}
