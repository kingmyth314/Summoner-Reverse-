//! The callbacks of modern/rust_vecquat.cpp that do work of their own, and the public names whose arguments the Rust export takes in another order,
//! as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with `retired_vecquat`, under which the whole glue file is empty.
//! The C++ line stands above each body.
use crate::vecquat::{cquat, matrix, vector3};

extern "C" {
    fn rs_object_life_matrix_ctor_angles(m: *mut matrix, p: f32, b: f32, h: f32);
    fn rs_vq_v3_normalized(s: *const vector3, out: *mut vector3);
    fn rs_vq_v3_rotated(s: *const vector3, m: *const matrix, out: *mut vector3);
    fn rs_vq_v3_unrotated(s: *const vector3, m: *const matrix, out: *mut vector3);
    fn rs_vq_cq_multiply(s: *const cquat, q: *const cquat, out: *mut cquat);
    fn rs_vq_cq_exp(s: *const cquat, out: *mut cquat);
    fn rs_vq_cq_log_of_delta(a: *const cquat, b: *const cquat, out: *mut cquat);
}

/// `void rs_cb_vq_matrix_from_angles(matrix *m, float p, float b, float h) { new (m) matrix(p, b, h); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_vq_matrix_from_angles(m: *mut matrix, p: f32, b: f32, h: f32) {
    rs_object_life_matrix_ctor_angles(m, p, b, h)
}

// The functions that other C++ still calls and that return a class by value (Itanium names on Win64: the result's address is the first
// argument and is returned, `this` the second); the Rust export takes it last.

/// `vector3 vector3::normalized() const { vector3 r; rs_vq_v3_normalized(this, &r); return r; }`
#[export_name = "_ZNK7vector310normalizedEv"]
pub unsafe extern "C" fn v3_normalized(ret: *mut vector3, s: *const vector3) -> *mut vector3 {
    rs_vq_v3_normalized(s, ret);
    ret
}

/// `vector3 vector3::rotated(const matrix &m) const { vector3 r; rs_vq_v3_rotated(this, &m, &r); return r; }`
#[export_name = "_ZNK7vector37rotatedERK6matrix"]
pub unsafe extern "C" fn v3_rotated(ret: *mut vector3, s: *const vector3, m: *const matrix) -> *mut vector3 {
    rs_vq_v3_rotated(s, m, ret);
    ret
}

/// `vector3 vector3::unrotated(const matrix &m) const { vector3 r; rs_vq_v3_unrotated(this, &m, &r); return r; }`
#[export_name = "_ZNK7vector39unrotatedERK6matrix"]
pub unsafe extern "C" fn v3_unrotated(ret: *mut vector3, s: *const vector3, m: *const matrix) -> *mut vector3 {
    rs_vq_v3_unrotated(s, m, ret);
    ret
}

/// `cquat cquat::multiply(const cquat &q) const { cquat r; rs_vq_cq_multiply(this, &q, &r); return r; }`
#[export_name = "_ZNK5cquat8multiplyERKS_"]
pub unsafe extern "C" fn cq_multiply(ret: *mut cquat, s: *const cquat, q: *const cquat) -> *mut cquat {
    rs_vq_cq_multiply(s, q, ret);
    ret
}

/// `cquat cquat::exp() const { cquat r; rs_vq_cq_exp(this, &r); return r; }`
#[export_name = "_ZNK5cquat3expEv"]
pub unsafe extern "C" fn cq_exp(ret: *mut cquat, s: *const cquat) -> *mut cquat {
    rs_vq_cq_exp(s, ret);
    ret
}

/// `cquat cquat_log_of_delta(const cquat *a, const cquat *b) { cquat r; rs_vq_cq_log_of_delta(a, b, &r); return r; }`
#[export_name = "_Z18cquat_log_of_deltaPK5cquatS1_"]
pub unsafe extern "C" fn cq_log_of_delta(ret: *mut cquat, a: *const cquat, b: *const cquat) -> *mut cquat {
    rs_vq_cq_log_of_delta(a, b, ret);
    ret
}
