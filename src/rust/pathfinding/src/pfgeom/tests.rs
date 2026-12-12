//! Hand-made cases for the pure 2D functions (cargo test, on the host). The expected values are worked out from the
//! C++ by hand; the differential test (difftest/) is what compares against the C++ itself.

use super::*;
use std::sync::Mutex;

// The functions write the C++-style globals (seg2d_denom ...): one test at a time.
static LOCK: Mutex<()> = Mutex::new(());

fn v(x: f32, y: f32) -> vector2 {
    vector2 { x, y }
}

fn inter(a0: vector2, a1: vector2, b0: vector2, b1: vector2) -> (i32, vector2) {
    let (mut a0, mut a1, mut b0, mut b1) = (a0, a1, b0, b1);
    let sa = seg2d { a: &mut a0, b: &mut a1 };
    let sb = seg2d { a: &mut b0, b: &mut b1 };
    let mut out = v(-777.0, -777.0);
    let r = unsafe { rs_seg2d_segment_intersect(&sa, &sb, &mut out) };
    (r, out)
}

#[test]
fn segment_intersect_proper_crossing() {
    let _g = LOCK.lock().unwrap();
    let (r, out) = inter(v(0.0, 0.0), v(2.0, 2.0), v(0.0, 2.0), v(2.0, 0.0));
    assert_eq!(r, 1);
    assert_eq!(out, v(1.0, 1.0));
    unsafe {
        // dax = day = 2, dbx = 2, dby = -2, cx = 0, cy = 2: denom = -2*2 - 2*2 = -8, cross = 0*2 - 2*2 = -4,
        // param = 0*-2 - 2*2 = -4.
        assert_eq!((*addr_of!(seg2d_denom), *addr_of!(seg2d_cross), *addr_of!(seg2d_param)), (-8.0, -4.0, -4.0));
    }
}

#[test]
fn segment_intersect_touch_and_miss() {
    let _g = LOCK.lock().unwrap();
    // b starts on the inside of a: cross = 0 -> 4 (a touch), out = that point.
    let (r, out) = inter(v(0.0, 0.0), v(4.0, 0.0), v(2.0, 0.0), v(2.0, 3.0));
    assert_eq!((r, out), (4, v(2.0, 0.0)));
    // Apart: 0, out untouched.
    let (r, out) = inter(v(0.0, 0.0), v(1.0, 0.0), v(2.0, -1.0), v(2.0, 1.0));
    assert_eq!((r, out), (0, v(-777.0, -777.0)));
}

#[test]
fn segment_intersect_shared_end_points() {
    let _g = LOCK.lock().unwrap();
    assert_eq!(inter(v(1.0, 1.0), v(5.0, 0.0), v(1.0, 1.0), v(3.0, 9.0)), (3, v(1.0, 1.0)));
    assert_eq!(inter(v(1.0, 1.0), v(5.0, 0.0), v(3.0, 9.0), v(1.0, 1.0)), (3, v(1.0, 1.0)));
    // a->b == b->a: the game bug reports b->b, the far end of b.
    assert_eq!(inter(v(0.0, 0.0), v(2.0, 2.0), v(2.0, 2.0), v(7.0, 3.0)), (3, v(7.0, 3.0)));
    assert_eq!(inter(v(0.0, 0.0), v(2.0, 2.0), v(7.0, 3.0), v(2.0, 2.0)), (3, v(2.0, 2.0)));
}

#[test]
fn segment_intersect_parallel_and_collinear() {
    let _g = LOCK.lock().unwrap();
    // Parallel, apart: denom 0, cross != 0 -> -1.
    assert_eq!(inter(v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0), v(1.0, 1.0)).0, -1);
    // Collinear (horizontal), a starts inside b: 2 with a->a.
    assert_eq!(inter(v(1.0, 0.0), v(5.0, 0.0), v(0.0, 0.0), v(3.0, 0.0)), (2, v(1.0, 0.0)));
    // Collinear, apart on the same side: -1.
    assert_eq!(inter(v(5.0, 0.0), v(6.0, 0.0), v(0.0, 0.0), v(3.0, 0.0)).0, -1);
    // Collinear vertical, a overlaps b's top: a->a below lo, a->b inside: |(int)(2 - 0)| = 2 vs |(int)(2 - 3)| = 1 -> hi.
    assert_eq!(inter(v(0.0, -1.0), v(0.0, 2.0), v(0.0, 3.0), v(0.0, 0.0)), (2, v(0.0, 3.0)));
    // Collinear horizontal, the near end is lo: |(int)(0.5 - 0)| = 0 < |(int)(0.5 - 3)| = 2 -> lo.
    assert_eq!(inter(v(-1.0, 0.0), v(0.5, 0.0), v(3.0, 0.0), v(0.0, 0.0)), (2, v(0.0, 0.0)));
}

#[test]
fn segment_intersect_int_min_compare() {
    let _g = LOCK.lock().unwrap();
    // The distance to hi does not fit an int: cvttsd2si gives INT_MIN, abs keeps it, and clang's unsigned compare
    // makes it the larger one, so lo wins (a saturating Rust `as i32` would make it i32::MAX: the same answer here,
    // but abs(i32::MIN) in Rust would panic in a debug build).
    assert_eq!(inter(v(-1.0, 0.0), v(1.0, 0.0), v(3.0e9, 0.0), v(0.0, 0.0)), (2, v(0.0, 0.0)));
}

#[test]
fn point_left_of() {
    let _g = LOCK.lock().unwrap();
    let (mut a, mut b) = (v(0.0, 0.0), v(1.0, 0.0));
    let s = seg2d { a: &mut a, b: &mut b };
    unsafe {
        // n = (b.y - a.y, a.x - b.x) = (0, -1): (p - a) . n > 0 for y < 0.
        assert!(rs_seg2d_point_left_of(&v(0.5, -1.0), &s, 0));
        assert!(!rs_seg2d_point_left_of(&v(0.5, 1.0), &s, 0));
        assert!(!rs_seg2d_point_left_of(&v(7.0, 0.0), &s, 0)); // on the line: not > 0
    }
}

#[test]
fn point_left_of_double_evaluation() {
    let _g = LOCK.lock().unwrap();
    // In f32 arithmetic the two products round so that their sum is 0 (false); evaluated in double, as the C++
    // build does (-ffp-eval-method=double), the sum is 5.06e-5 > 0 (found by a search over sevenths and thirds).
    let (mut a, mut b) = (v(0.0, 0.0), v(34.0 / 3.0, 17.0));
    let s = seg2d { a: &mut a, b: &mut b };
    let p = v(426.0 / 7.0, 639.0 / 7.0);
    let (nx, ny) = (b.y - a.y, a.x - b.x);
    assert_eq!(p.x * nx + p.y * ny, 0.0);
    assert!((p.x as f64) * (nx as f64) + (p.y as f64) * (ny as f64) > 0.0);
    unsafe { assert!(rs_seg2d_point_left_of(&p, &s, 0)) };
}

#[test]
fn lerp_range() {
    assert_eq!(rs_float_lerp_range(5.0, 0.0, 10.0, 10.0, 20.0), 15.0);
    assert_eq!(rs_float_lerp_range(0.0, 0.0, 10.0, 10.0, 20.0), 10.0);
    // x1 == x0: (y1 - y0) / 0 = inf, * 0 = NaN.
    assert!(rs_float_lerp_range(0.0, 0.0, 1.0, 0.0, 2.0).is_nan());
}

#[test]
fn intersect_params() {
    let (mut t, mut u) = (0.0f32, 0.0f32);
    unsafe {
        assert!(rs_seg2d_intersect_params(&v(0.0, 0.0), &v(2.0, 0.0), &v(1.0, -1.0), &v(1.0, 1.0), &mut t, &mut u));
        assert_eq!((t, u), (0.5, 0.5));
        // Parallel: false, t and u untouched.
        t = 9.0;
        assert!(!rs_seg2d_intersect_params(&v(0.0, 0.0), &v(2.0, 0.0), &v(0.0, 1.0), &v(2.0, 1.0), &mut t, &mut u));
        assert_eq!(t, 9.0);
    }
}

#[test]
fn line_intersect_with_bias() {
    let _g = LOCK.lock().unwrap();
    let (mut a, mut b, mut c, mut d) = (v(0.0, 0.0), v(4.0, 0.0), v(1.0, -1.0), v(1.0, 1.0));
    let s = seg2d { a: &mut a, b: &mut b };
    let l = seg2d { a: &mut c, b: &mut d };
    let mut out = v(0.0, 0.0);
    unsafe {
        rs_seg2d_line_intersect(&s, &l, &mut out, 0.0);
        assert_eq!(out, v(1.0, 0.0));
        assert_eq!(*addr_of!(seg2d_param), 0.25);
        rs_seg2d_line_intersect(&s, &l, &mut out, 0.25);
        assert_eq!(out, v(2.0, 0.0));
    }
}

#[test]
fn near_middle() {
    let (mut a, mut b) = (v(0.0, 0.0), v(10.0, 0.0));
    let s = seg2d { a: &mut a, b: &mut b };
    unsafe {
        assert_eq!(rs_seg2d_point_near_middle(&v(5.0, 1.0), &s, 3.0), 1);
        assert_eq!(rs_seg2d_point_near_middle(&v(5.0, 3.0), &s, 3.0), 0); // not closer than dist
        assert_eq!(rs_seg2d_point_near_middle(&v(10.5, 0.0), &s, 3.0), 0); // past the end
        assert_eq!(rs_seg2d_point_near_middle(&v(9.5, 0.0), &s, 3.0), 1);
    }
    // A zero-length segment: normalize gives (1, 0) and length 1.
    let (mut a, mut b) = (v(2.0, 2.0), v(2.0, 2.0));
    let s = seg2d { a: &mut a, b: &mut b };
    unsafe { assert_eq!(rs_seg2d_point_near_middle(&v(2.5, 2.0), &s, 3.0), 1) };
}

#[test]
fn x86_conversions() {
    assert_eq!(cvtt(2.9), 2);
    assert_eq!(cvtt(-2.9), -2);
    assert_eq!(cvtt(f64::NAN), i32::MIN);
    assert_eq!(cvtt(3.0e9), i32::MIN);
    assert_eq!(cvtt(-2147483648.9), i32::MIN); // truncates to -2^31, in range
    assert_eq!(cvtt(2147483647.9), i32::MAX);
    assert_eq!(floor_i32(-0.5), -1);
    assert_eq!(floor_i32(-0.0), 0);
    assert_eq!(floor_i32(2.0), 2);
    assert_eq!(floor_i32(-2147483648.5), i32::MIN); // floor is -2^31 - 1: out of range
    assert_eq!(ceil_i32(0.25), 1);
    assert_eq!(ceil_i32(-0.75), 0);
    assert_eq!(ceil_i32(2147483647.5), i32::MIN); // ceil is 2^31: out of range
}

#[test]
fn grid_hash() {
    assert_eq!(rs_grid_linear_index(3, 2, 10), 23);
    assert_eq!(rs_grid_hash_bucket(3, 2, 10, 7), 2);
    // Wrapping like the C++'s imul: the bucket of an overflowed index is negative (C's % truncates).
    assert_eq!(rs_grid_hash_bucket(0, 0x4000_0000, 4, 7), 0);
    assert_eq!(rs_grid_hash_bucket(-1, 0, 4, 7), -1);
}
