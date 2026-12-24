//! Unit tests of the vecquat module (cargo test): hand-made cases with exact answers. The bit-for-bit comparison with
//! the C++ is tools/rust-vecquat-difftest.mjs; these only catch gross mistakes (a swapped component, a wrong sign).
//!
//! `cargo test` links no C++, so the shims get simple stand-ins here (the real ones are the matrix and floatmath
//! units, through modern/rust_vecquat.cpp).

use super::*;

static mut FRAND_NEXT: f32 = 0.5;

#[export_name = "rs_engine_misc_frand"]
pub unsafe extern "C" fn rs_cb_vq_frand() -> f32 {
    FRAND_NEXT
}
#[export_name = "rs_engine_misc_frand_range"]
pub unsafe extern "C" fn rs_cb_vq_frand_range(lo: f32, hi: f32) -> f32 {
    lo + FRAND_NEXT * (hi - lo)
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_vq_matrix_set_from_forward(m: *mut matrix, _f: *const vector3) {
    *m = ident();
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_vq_matrix_set_from_unit_forward(m: *mut matrix, _f: *const vector3) {
    *m = ident();
}
#[no_mangle]
pub unsafe extern "C" fn rs_cb_vq_matrix_from_angles(m: *mut matrix, _p: f32, b: f32, _h: f32) {
    // A bank about z (the stand-in only needs a rotation).
    let (s, c) = ((b as f64).sin() as f32, (b as f64).cos() as f32);
    *m = matrix { rvec: v3(c, s, 0.0), uvec: v3(-s, c, 0.0), fvec: v3(0.0, 0.0, 1.0) };
}

fn ident() -> matrix {
    matrix { rvec: v3(1.0, 0.0, 0.0), uvec: v3(0.0, 1.0, 0.0), fvec: v3(0.0, 0.0, 1.0) }
}

#[test]
fn constants_are_the_folded_doubles() {
    assert_eq!(CQ.to_bits(), 0x3f10004001000400);
    assert_eq!(CQ2.to_bits(), 0x3e30008003001000);
    assert_eq!((w(QUAT_EPSILON)).to_bits(), 0x3eb0c6f7a0000000);
    assert_eq!((w(QUAT_HALF_PI)).to_bits(), 0x3ff921fb60000000);
}

#[test]
fn short_conversions() {
    assert_eq!(trunc16(40000.0), (40000i32 as i16));
    assert_eq!(sat16(40000.0), 32767);
    assert_eq!(sat16(-40000.0), -32768);
    assert_eq!(sat16(f64::NAN), -32768);
    assert_eq!(trunc16(f64::NAN), 0);
    assert_eq!(trunc16(-1.9), -1);
}

#[test]
fn vectors() {
    unsafe {
        let mut v = v3(3.0, 0.0, 4.0);
        assert_eq!(rs_vq_v3_normalize_length(&mut v), 5.0);
        assert_eq!(v, v3(0.6, 0.0, 0.8));
        let mut z = v3(0.0, 0.0, 0.0);
        assert_eq!(rs_vq_v3_normalize_safe_length(&mut z), 1.0);
        assert_eq!(z, v3(1.0, 0.0, 0.0));
        let a = v3(1.0, 2.0, 3.0);
        let b = v3(4.0, 6.0, 3.0);
        assert_eq!(rs_vq_distance(&a, &b), 5.0);
        assert_eq!(rs_vq_distance_squared(&a, &b), 25.0);
        let (mut ax, mut u, mut vv) = (0, 0, 0);
        rs_vq_v3_get_major_axis(&v3(0.5, -3.0, 1.0), &mut ax, &mut u, &mut vv);
        assert_eq!((ax, u, vv), (1, 2, 0));
        let mut out = v3(0.0, 0.0, 0.0);
        rs_vq_perp(&mut out, &v3(0.0, 0.0, 0.0), &v3(1.0, 0.0, 0.0), &v3(1.0, 1.0, 0.0));
        assert_eq!(out, v3(0.0, 0.0, 1.0));
        // Aliasing: project v onto the plane through p with normal n, in place.
        let mut v = v3(1.0, 5.0, 1.0);
        let n = v3(0.0, 1.0, 0.0);
        let vp: *mut vector3 = &mut v;
        rs_vq_project_onto_plane(vp, vp, &n, &v3(0.0, 2.0, 0.0));
        assert_eq!(v, v3(1.0, 2.0, 1.0));
        let m = matrix { rvec: v3(0.0, 1.0, 0.0), uvec: v3(-1.0, 0.0, 0.0), fvec: v3(0.0, 0.0, 1.0) };
        let mut r = v3(1.0, 0.0, 0.0);
        rs_vq_v3_rotate(&mut r, &m);
        assert_eq!(r, v3(0.0, -1.0, 0.0));
        rs_vq_v3_unrotate(&mut r, &m);
        assert_eq!(r, v3(1.0, 0.0, 0.0));
        let mut t = 0.0f32;
        let hit = rs_vq_v2_segment_circle(&vector2 { x: -2.0, y: 0.0 }, &vector2 { x: 2.0, y: 0.0 },
                                          &vector2 { x: 0.0, y: 0.0 }, 1.0, &mut t);
        assert!(hit);
        assert_eq!(t, 0.25);
        let mut o = vector2::default();
        let d = rs_vq_v2_closest_point(&vector2 { x: 1.0, y: 3.0 }, &vector2 { x: 0.0, y: 0.0 }, &vector2 { x: 2.0, y: 0.0 }, &mut o);
        assert_eq!((o, d), (vector2 { x: 1.0, y: 0.0 }, 9.0));
        let mut rv = v3(0.0, 0.0, 0.0);
        rs_vq_v3_random_unit_vector(&mut rv);
        assert_eq!(rv.z, 0.0);
        assert!((rv.x + 1.0).abs() < 1e-6);
    }
}

#[test]
fn quaternions() {
    unsafe {
        let id = quaternion { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        let mut m = [7.0f32; 12];
        rs_vq_q_to_matrix(&id, m.as_mut_ptr() as *mut matrix);
        assert_eq!(m, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
        let mut p = quaternion::default();
        rs_vq_q_multiply(&id, &id, &mut p);
        assert_eq!(p, id);
        let a = quaternion { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        let b = quaternion { x: 0.0, y: 0.0, z: 1.0, w: 0.0 };
        let mut s = quaternion::default();
        rs_vq_q_slerp(&mut s, &a, &b, 0.5);
        assert!((s.z.abs() - 0.70710677).abs() < 1e-6 && (s.w.abs() - 0.70710677).abs() < 1e-6);
        let c = cquat { x: 0, y: 0, z: 0, w: 16383 };
        assert_eq!(rs_vq_cq_dot(&c, &c), 1.0);
        let mut n = cquat::default();
        rs_vq_cq_normalized(&c, &mut n);
        assert_eq!(n, c);
        let mut cm = cquat::default();
        rs_vq_cq_multiply(&c, &c, &mut cm);
        assert_eq!(cm, c);
        let mut set = cquat::default();
        rs_vq_cq_set(&mut set, &quaternion { x: 0.5, y: -0.5, z: 0.0, w: 1.0 });
        assert_eq!(set, cquat { x: 8191, y: -8191, z: 0, w: 16383 });
        let mut l = cquat::default();
        rs_vq_cq_log(&c, &mut l);
        assert_eq!(l, cquat::default());
    }
}
