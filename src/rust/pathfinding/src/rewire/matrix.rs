//! The callbacks of modern/rust_matrix.cpp that do work of their own, and the public names whose arguments the Rust export takes in another order,
//! as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with `retired_matrix`, under which the whole glue file is empty.
//! The C++ line stands above each body.
use crate::matrix::{matrix, matrix43, quaternion, vector3};
use core::mem::MaybeUninit;

extern "C" {
    fn rs_vq_v3_normalized(s: *const vector3, out: *mut vector3);
    fn rs_vq_v3_negated_b(s: *const vector3, out: *mut vector3);
    fn rs_object_life_quat_from_matrix_ref(q: *mut quaternion, m: *const matrix);
    fn rs_matrix_mul(s: *const matrix, m: *const matrix, out: *mut matrix);
    fn rs_matrix43_mul(s: *const matrix43, b: *const matrix43, out: *mut matrix43);
    fn rs_matrix43_inverse(s: *const matrix43, out: *mut matrix43);
}

/// `void rs_cb_matrix_normalized(const vector3 *v, vector3 *out) { *out = v->normalized(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_normalized(v: *const vector3, out: *mut vector3) {
    let mut r = MaybeUninit::<vector3>::uninit();
    rs_vq_v3_normalized(v, r.as_mut_ptr());
    out.write(r.assume_init());
}

/// `void rs_cb_matrix_negated_b(const vector3 *v, vector3 *out) { *out = v->negated_b(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_negated_b(v: *const vector3, out: *mut vector3) {
    let mut r = MaybeUninit::<vector3>::uninit();
    rs_vq_v3_negated_b(v, r.as_mut_ptr());
    out.write(r.assume_init());
}

/// `void rs_cb_matrix_quat_from_matrix(quaternion *out, const matrix *m) { *out = quaternion(*m); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_matrix_quat_from_matrix(out: *mut quaternion, m: *const matrix) {
    let mut r = MaybeUninit::<quaternion>::uninit();
    rs_object_life_quat_from_matrix_ref(r.as_mut_ptr(), m);
    out.write(r.assume_init());
}

// The three operators that other C++ still calls: a class returned by value (Itanium names on Win64: the result's address is the
// first argument and is returned, `this` the second), the Rust export takes it last.

/// `matrix matrix::operator*(const matrix &m) const { matrix r; rs_matrix_mul(this, &m, &r); return r; }`
#[export_name = "_ZNK6matrixmlERKS_"]
pub unsafe extern "C" fn matrix_mul(ret: *mut matrix, s: *const matrix, m: *const matrix) -> *mut matrix {
    rs_matrix_mul(s, m, ret);
    ret
}

/// `matrix43 matrix43::operator*(const matrix43 &b) const { matrix43 r; rs_matrix43_mul(this, &b, &r); return r; }`
#[export_name = "_ZNK8matrix43mlERKS_"]
pub unsafe extern "C" fn matrix43_mul(ret: *mut matrix43, s: *const matrix43, b: *const matrix43) -> *mut matrix43 {
    rs_matrix43_mul(s, b, ret);
    ret
}

/// `matrix43 matrix43::inverse() const { matrix43 r; rs_matrix43_inverse(this, &r); return r; }`
#[export_name = "_ZNK8matrix437inverseEv"]
pub unsafe extern "C" fn matrix43_inverse(ret: *mut matrix43, s: *const matrix43) -> *mut matrix43 {
    rs_matrix43_inverse(s, ret);
    ret
}
