//! The engine's matrix maths (vsdk/matrix.cpp, Sum.exe 0x50f9d0-0x511c06) in Rust: round 1 of the parallel Rust
//! port (docs/future/rust-port.md, 2026-12-13; notes in src/rust/notes/matrix.md).
//!
//! Each `rs_matrix_<name>` export behaves as the C++ member or function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), bit for bit. The C++ stays the reference: src/decomp/modern/rust_matrix.cpp defines
//! the public C++ names and forwards them here (`--rust`), or runs both and compares (`--rust-check`). The ABI:
//! `this` is the first argument, and a result returned by value in C++ comes back through an out pointer, the last
//! argument (no struct return across the C ABI).
//!
//! Floating point, read from the clang x64 assembly of the unit (2026-12-13), as in the pilot:
//! - every float expression of more than one operation is evaluated in f64 and rounded to f32 only where C++ stores
//!   it (an assignment, a float parameter such as vector3's constructor, a return): `w()` widens, `as f32` rounds;
//! - a single operation on two floats is written in f32 (one rounding of the exact result either way);
//! - a math call on a float variable is the float function (`sinf`, `cosf`, `acosf`), but on a float expression it is
//!   the double one: `sqrt(rvec.x + 1.0f)` in get_axis_angle is `sqrt` of the unrounded double sum (with
//!   -ffp-eval-method=double the expression's type is double). The CRT's own `sinf` / `cosf` / `acosf` / `sqrt` are
//!   called, so the results are those of the C++ build;
//! - `(1.0f - t) * a + t * b` (the interpolations): `1.0 - t` stays a double inside the expression;
//! - clang compares some rounded floats on the unrounded double against an adjusted constant (`c > 0.9999999f` in
//!   get_axis_angle, `len() <= 0.0f`); that is the same result as comparing the float, which is what this file does.
//!
//! Calls out of the unit (the vector unit, `atan2_fast` / `cross_2d`, the quaternion unit) go through `extern "C"`
//! shims `rs_cb_matrix_*` in the glue. The header inlines the unit's bodies use (vector3's constructor, `cross`, `len`,
//! `set`, `==`, matrix43's `transform` / `set_position` / `get_position` / `set_rotation`) are inlined by clang into
//! the C++, so their arithmetic is repeated here. The one global, `Homogeneous_column`, stays C++'s.
//!
//! Aliasing: the C++ reads and writes through its pointers in source order, and a caller may pass a row of `this`
//! as an argument (`m.set_from_forward(m.fvec)`). The functions that write through pointers therefore use raw
//! pointers in the same order as the C++ and never hold a Rust reference across a write.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, unexpected_cfgs)]

use core::mem::{offset_of, size_of};
use core::ptr::{addr_of, addr_of_mut};

// ---- The C++ layouts (64-bit) ---------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct matrix {
    pub rvec: vector3,
    pub uvec: vector3,
    pub fvec: vector3,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct matrix43 {
    pub m: [[f32; 3]; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

// The same numbers are static_asserts in src/decomp/include/engine/rust/matrix_rust.h.
const _: () = assert!(size_of::<vector3>() == 12);
const _: () = assert!(size_of::<matrix>() == 36);
const _: () = assert!(offset_of!(matrix, uvec) == 12 && offset_of!(matrix, fvec) == 24);
const _: () = assert!(size_of::<matrix43>() == 48);
const _: () = assert!(size_of::<quaternion>() == 16);

// ---- What the C++ owns, and the shims -----------------------------------------------------------------------------

extern "C" {
    /// matrix.cpp's {0, 0, 0, 1} (0x5a7480), the implicit fourth column of matrix43::operator*.
    static Homogeneous_column: [f32; 4];

    // The C runtime's, as the C++ calls them.
    fn sinf(x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn acosf(x: f32) -> f32;
    fn sqrt(x: f64) -> f64;

    // modern/rust_matrix.cpp: the C++ functions of other units.
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_v3_dot_xyz")] fn rs_cb_matrix_dot_xyz(v: *const vector3, x: f32, y: f32, z: f32) -> f32;
    fn rs_cb_matrix_normalized(v: *const vector3, out: *mut vector3);
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_v3_normalize")] fn rs_cb_matrix_normalize(v: *mut vector3);
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_v3_normalize_length")] fn rs_cb_matrix_normalize_length(v: *mut vector3) -> f32;
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_v3_is_valid")] fn rs_cb_matrix_vector3_is_valid(v: *const vector3) -> i32;
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_v3_random_direction")] fn rs_cb_matrix_random_direction(v: *mut vector3);
    fn rs_cb_matrix_negated_b(v: *const vector3, out: *mut vector3);
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_near_equal")] fn rs_cb_matrix_near_equal(a: *const vector3, b: *const vector3) -> i32;
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_engine_misc_atan2_fast")] fn rs_cb_matrix_atan2_fast(y: f32, x: f32) -> f32;
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_engine_misc_cross_2d")] fn rs_cb_matrix_cross_2d(ax: f32, ay: f32, bx: f32, by: f32) -> f32;
    fn rs_cb_matrix_quat_from_matrix(out: *mut quaternion, m: *const matrix);
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_q_slerp")] fn rs_cb_matrix_quat_slerp(out: *mut quaternion, a: *const quaternion, b: *const quaternion, t: f32);
    /// Writes a whole matrix43 (rotation rows, position zeroed: 48 bytes) through a matrix pointer.
    #[cfg_attr(feature = "retired_matrix", link_name = "rs_vq_q_to_matrix")] fn rs_cb_matrix_quat_to_matrix(q: *const quaternion, out: *mut matrix);
}

// ---- The call counters ----------------------------------------------------------------------------------------------

/// One counter per export, in the order of the C_* indexes (the glue's tables use the same order).
pub const C_COUNT: usize = 38;
pub const C_MUL: usize = 0;
pub const C_MULTIPLY_BY_TRANSPOSE: usize = 1;
pub const C_MULTIPLY_TRANSPOSED: usize = 2;
pub const C_ROWS_MATCH: usize = 3;
pub const C_SET_FROM_SINCOS: usize = 4;
pub const C_SET_FROM_ANGLES: usize = 5;
pub const C_SET_FROM_AXIS_ANGLE: usize = 6;
pub const C_EXTRACT_ANGLES: usize = 7;
pub const C_GET_AXIS_ANGLE: usize = 8;
pub const C_HAS_ZERO_AXIS: usize = 9;
pub const C_IS_VALID: usize = 10;
pub const C_DETERMINANT: usize = 11;
pub const C_ORTHOGONALIZED_FROM_FVEC: usize = 12;
pub const C_ORTHOGONALIZED: usize = 13;
pub const C_TRANSPOSE: usize = 14;
pub const C_INVERSE: usize = 15;
pub const C_ORTHOGONALIZE: usize = 16;
pub const C_ORTHOGONALIZE_B: usize = 17;
pub const C_TRANSPOSE_IN_PLACE: usize = 18;
pub const C_SET_RANDOM: usize = 19;
pub const C_INVERT: usize = 20;
pub const C_MAKE_IDENTITY: usize = 21;
pub const C_SET_FROM_FORWARD: usize = 22;
pub const C_SET_FROM_UNIT_FORWARD: usize = 23;
pub const C_SET_FROM_FORWARD_UP: usize = 24;
pub const C_SET_FROM_FORWARD_RIGHT: usize = 25;
pub const C_ROTATE_BETWEEN: usize = 26;
pub const C_M43_MUL: usize = 27;
pub const C_M43_EQUALS: usize = 28;
pub const C_M43_INVERSE: usize = 29;
pub const C_M43_MAKE_IDENTITY: usize = 30;
pub const C_M43_SET: usize = 31;
pub const C_M43_SET_PRODUCT_4X4: usize = 32;
pub const C_M43_GET_ROTATION: usize = 33;
pub const C_M43_TRANSPOSE_IN_PLACE: usize = 34;
pub const C_M43_INTERPOLATE: usize = 35;
pub const C_M43_INTERPOLATE_QUAT: usize = 36;
pub const C_M43_SET_INTERPOLATED: usize = 37;

// 16-byte aligned: clang assumes that an `extern` array of 16 bytes or more is (the x86-64 ABI's rule for arrays),
// and the C++ that sums the counters loads them with `movdqa`. With Rust's own alignment of 8 the first difftest
// run crashed there (2026-12-13).
rs_counters!(safe rs_matrix_counters, Counters, C_COUNT);

// ---- Arithmetic helpers ---------------------------------------------------------------------------------------------

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

// SSE2's sqrtsd (what clang emits for a sqrt it knows cannot set errno, e.g. vector3::len's sum of squares) and
// fabsf: the shared helpers (glue.rs) since 2026-12-13.
use crate::glue::{fabsf, sqrt_f64 as sqrtsd};

/// C's sqrt as clang calls it with math-errno: sqrtsd when x >= 0, the CRT's sqrt otherwise (negative or NaN, so
/// that errno and the NaN it returns are the CRT's).
#[inline(always)]
fn sqrt_errno(x: f64) -> f64 {
    if x >= 0.0 {
        sqrtsd(x)
    } else {
        unsafe { sqrt(x) }
    }
}

#[inline(always)]
fn v3(x: f32, y: f32, z: f32) -> vector3 {
    vector3 { x, y, z }
}

/// vector3::cross (inline): each component in double, rounded at the constructor's float parameters.
#[cfg(not(matrix_naive_f32))]
#[inline(always)]
fn cross(a: vector3, v: vector3) -> vector3 {
    v3(
        (w(a.y) * w(v.z) - w(a.z) * w(v.y)) as f32,
        (w(a.z) * w(v.x) - w(a.x) * w(v.z)) as f32,
        (w(a.x) * w(v.y) - w(a.y) * w(v.x)) as f32,
    )
}

/// vector3::len (inline): (float)sqrt of the double sum of squares.
#[inline(always)]
fn len(v: vector3) -> f32 {
    sqrtsd(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32
}

/// a0 * b0 + a1 * b1 + a2 * b2 in double, left to right, rounded once.
#[cfg(not(matrix_naive_f32))]
#[inline(always)]
fn sum3(a0: f32, b0: f32, a1: f32, b1: f32, a2: f32, b2: f32) -> f32 {
    (w(a0) * w(b0) + w(a1) * w(b1) + w(a2) * w(b2)) as f32
}

#[inline(always)]
fn rows(m: &matrix) -> [[f32; 3]; 3] {
    [[m.rvec.x, m.rvec.y, m.rvec.z], [m.uvec.x, m.uvec.y, m.uvec.z], [m.fvec.x, m.fvec.y, m.fvec.z]]
}

#[inline(always)]
fn from_rows(r: [[f32; 3]; 3]) -> matrix {
    matrix { rvec: v3(r[0][0], r[0][1], r[0][2]), uvec: v3(r[1][0], r[1][1], r[1][2]), fvec: v3(r[2][0], r[2][1], r[2][2]) }
}

#[inline(always)]
unsafe fn normalized(v: *const vector3) -> vector3 {
    let mut r = vector3::default();
    rs_cb_matrix_normalized(v, &mut r);
    r
}

// The negative control of tools/rust-matrix-difftest.mjs (--naive, rustc --cfg matrix_naive_f32; never for the game):
// the "obvious" port with every operation rounded to f32, to show what the differential test catches.
#[cfg(matrix_naive_f32)]
fn cross(a: vector3, v: vector3) -> vector3 {
    v3(a.y * v.z - a.z * v.y, a.z * v.x - a.x * v.z, a.x * v.y - a.y * v.x)
}
#[cfg(matrix_naive_f32)]
fn sum3(a0: f32, b0: f32, a1: f32, b1: f32, a2: f32, b2: f32) -> f32 {
    a0 * b0 + a1 * b1 + a2 * b2
}
#[cfg(matrix_naive_f32)]
fn lerp_d(t: f32, a: f32, b: f32) -> f32 {
    (1.0 - t) * a + t * b
}

// ---- matrix (3x3) ---------------------------------------------------------------------------------------------------

/// 0x50fbc0 matrix::operator*: result[i][c] = m[i][0] * this[0][c] + m[i][1] * this[1][c] + m[i][2] * this[2][c].
fn mul(s: &matrix, m: &matrix) -> matrix {
    let (s, m) = (rows(s), rows(m));
    let mut r = [[0f32; 3]; 3];
    for i in 0..3 {
        for c in 0..3 {
            r[i][c] = sum3(m[i][0], s[0][c], m[i][1], s[1][c], m[i][2], s[2][c]);
        }
    }
    from_rows(r)
}

/// 0x50fcf0 matrix::multiply_by_transpose: result[i][c] = this[0][c] * m[0][i] + this[1][c] * m[1][i] + this[2][c] * m[2][i].
fn multiply_by_transpose(s: &matrix, m: &matrix) -> matrix {
    let (s, m) = (rows(s), rows(m));
    let mut r = [[0f32; 3]; 3];
    for i in 0..3 {
        for c in 0..3 {
            r[i][c] = sum3(s[0][c], m[0][i], s[1][c], m[1][i], s[2][c], m[2][i]);
        }
    }
    from_rows(r)
}

/// 0x50fe20 matrix::multiply_transposed: result[i][c] = m[i] . this[c].
fn multiply_transposed(s: &matrix, m: &matrix) -> matrix {
    let (s, m) = (rows(s), rows(m));
    let mut r = [[0f32; 3]; 3];
    for i in 0..3 {
        for c in 0..3 {
            r[i][c] = sum3(m[i][0], s[c][0], m[i][1], s[c][1], m[i][2], s[c][2]);
        }
    }
    from_rows(r)
}

const MATRIX_ROW_EPSILON: f32 = 5e-7;

/// 0x50ff50 matrix::rows_match.
unsafe fn rows_match(s: *const matrix, m: *const matrix) -> bool {
    let pairs = [
        (addr_of!((*m).rvec), (*s).rvec),
        (addr_of!((*m).uvec), (*s).uvec),
        (addr_of!((*m).fvec), (*s).fvec),
    ];
    for (mrow, srow) in pairs {
        let d = rs_cb_matrix_dot_xyz(mrow, srow.x, srow.y, srow.z);
        if fabsf(d - 1.0) > MATRIX_ROW_EPSILON {
            return false;
        }
    }
    true
}

/// 0x510020 matrix::set_from_sincos.
unsafe fn set_from_sincos(s: *mut matrix, sp: f32, cp: f32, sb: f32, cb: f32, sh: f32, ch: f32) {
    let sbsh = sb * sh;
    let cbch = cb * ch;
    let cbsh = cb * sh;
    let sbch = sb * ch;
    (*s).rvec.x = (w(cbch) + w(sp) * w(sbsh)) as f32;
    (*s).uvec.z = (w(sbsh) + w(sp) * w(cbch)) as f32;
    (*s).uvec.x = (w(sp) * w(cbsh) - w(sbch)) as f32;
    (*s).rvec.z = (w(sp) * w(sbch) - w(cbsh)) as f32;
    (*s).fvec.x = sh * cp;
    (*s).rvec.y = sb * cp;
    (*s).uvec.y = cb * cp;
    (*s).fvec.z = ch * cp;
    (*s).fvec.y = -sp;
}

/// 0x5100c0 matrix::set_from_angles (sinf / cosf of the float parameters).
unsafe fn set_from_angles(s: *mut matrix, p: f32, b: f32, h: f32) {
    set_from_sincos(s, sinf(p), cosf(p), sinf(b), cosf(b), sinf(h), cosf(h));
}

/// 0x510110 matrix::set_from_axis_angle.
unsafe fn set_from_axis_angle(s: *mut matrix, axis: *const vector3, angle: f32) {
    let half = angle * 0.5;
    let sn = sinf(half);
    let x = sn * (*axis).x;
    let y = sn * (*axis).y;
    let z = sn * (*axis).z;
    let wq = cosf(half);
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz) = (y * x, z * x, z * y);
    let (wx, wy, wz) = (wq * x, wq * y, wq * z);
    (*s).rvec.x = (1.0 - 2.0 * w(yy) - 2.0 * w(zz)) as f32;
    (*s).rvec.y = (2.0 * (w(wz) + w(xy))) as f32;
    (*s).rvec.z = (2.0 * w(xz) - 2.0 * w(wy)) as f32;
    (*s).uvec.x = (2.0 * w(xy) - 2.0 * w(wz)) as f32;
    (*s).uvec.y = (1.0 - 2.0 * w(xx) - 2.0 * w(zz)) as f32;
    (*s).uvec.z = (2.0 * (w(wx) + w(yz))) as f32;
    (*s).fvec.x = (2.0 * (w(wy) + w(xz))) as f32;
    (*s).fvec.y = (2.0 * w(yz) - 2.0 * w(wx)) as f32;
    (*s).fvec.z = (1.0 - 2.0 * w(xx) - 2.0 * w(yy)) as f32;
}

/// 0x510240 matrix::extract_angles (with the original's latent pitch bug: cos p from a product, see the C++).
unsafe fn extract_angles(s: *const matrix, p: *mut f32, b: *mut f32, h: *mut f32) {
    if (*s).fvec.x == 0.0 && (*s).fvec.z == 0.0 {
        *h = 0.0;
    } else {
        *h = rs_cb_matrix_atan2_fast((*s).fvec.x, (*s).fvec.z);
    }
    let sinh = sinf(*h);
    let cosh = cosf(*h);
    let cosp = if fabsf(sinh) > fabsf(cosh) { sinh * (*s).fvec.x } else { cosh * (*s).fvec.z };
    if cosp == 0.0 && (*s).fvec.y == 0.0 {
        *p = 0.0;
    } else {
        *p = rs_cb_matrix_atan2_fast(-(*s).fvec.y, cosp);
    }
    if cosp == 0.0 {
        *b = 0.0;
        return;
    }
    let sinb = (*s).rvec.y / cosp;
    let cosb = (*s).uvec.y / cosp;
    if sinb == 0.0 && cosb == 0.0 {
        *b = 0.0;
        return;
    }
    *b = rs_cb_matrix_atan2_fast(sinb, cosb);
}

/// 0x510390 matrix::get_axis_angle.
unsafe fn get_axis_angle(s: *const matrix, axis: *mut vector3, angle: *mut f32) {
    let c = ((w((*s).rvec.x) + w((*s).uvec.y) + w((*s).fvec.z) - 1.0) * 0.5) as f32;
    if c > 0.9999999f32 {
        *angle = 0.0;
        (*axis).x = 1.0;
        (*axis).y = 0.0;
        (*axis).z = 0.0;
        return;
    }
    if c > -0.9999999f32 {
        *angle = acosf(c);
        (*axis).x = (*s).uvec.z - (*s).fvec.y;
        (*axis).y = (*s).fvec.x - (*s).rvec.z;
        (*axis).z = (*s).rvec.y - (*s).uvec.x;
        rs_cb_matrix_normalize(axis);
        return;
    }
    *angle = f32::from_bits(0x40490fdb); // 3.14159274f
    let mut i = 0;
    if (*s).uvec.y > (*s).rvec.x {
        i = 1;
        if (*s).fvec.z > (*s).uvec.y {
            i = 2;
        }
    } else if (*s).fvec.z > (*s).rvec.x {
        i = 2;
    }
    // sqrt of a float expression: the double sqrt of the unrounded sum (see the module comment).
    match i {
        0 => {
            let sq = sqrt_errno(w((*s).rvec.x) + 1.0) as f32;
            (*axis).x = sq;
            (*axis).y = (*s).rvec.y / sq;
            (*axis).z = (*s).rvec.z / sq;
        }
        1 => {
            let sq = sqrt_errno(w((*s).uvec.y) + 1.0) as f32;
            (*axis).y = sq;
            (*axis).x = (*s).uvec.x / sq;
            (*axis).z = (*s).uvec.z / sq;
        }
        _ => {
            let sq = sqrt_errno(w((*s).fvec.z) + 1.0) as f32;
            (*axis).z = sq;
            (*axis).x = (*s).fvec.x / sq;
            (*axis).y = (*s).fvec.y / sq;
        }
    }
    // (The C++'s default case, VSDK_ERROR "invalid index", cannot be reached: i is 0, 1 or 2.)
    rs_cb_matrix_normalize(axis);
}

/// 0x510510 matrix::has_zero_axis.
fn has_zero_axis(m: &matrix) -> i32 {
    let (r, u, f) = (m.rvec, m.uvec, m.fvec);
    let any = (f.x == 0.0 && f.y == 0.0 && f.z == 0.0)
        || (r.x == 0.0 && r.y == 0.0 && r.z == 0.0)
        || (u.x == 0.0 && u.y == 0.0 && u.z == 0.0)
        || (f.x == 0.0 && r.x == 0.0 && u.x == 0.0)
        || (f.y == 0.0 && r.y == 0.0 && u.y == 0.0)
        || (f.z == 0.0 && r.z == 0.0 && u.z == 0.0);
    any as i32
}

/// 0x510660 matrix::is_valid.
unsafe fn is_valid(s: *const matrix) -> i32 {
    (rs_cb_matrix_vector3_is_valid(addr_of!((*s).fvec)) != 0
        && rs_cb_matrix_vector3_is_valid(addr_of!((*s).uvec)) != 0
        && rs_cb_matrix_vector3_is_valid(addr_of!((*s).rvec)) != 0) as i32
}

/// 0x5106a0 matrix::determinant: six float products (each rounded), summed in double.
fn determinant(m: &matrix) -> f32 {
    let (r, u, f) = (m.rvec, m.uvec, m.fvec);
    let a = (w(r.x) * w(u.y) * w(f.z)) as f32;
    let b = (w(r.z) * w(u.x) * w(f.y)) as f32;
    let c = (w(r.y) * w(u.z) * w(f.x)) as f32;
    let d = (w(r.z) * w(u.y) * w(f.x)) as f32;
    let e = (w(r.x) * w(u.z) * w(f.y)) as f32;
    let g = (w(r.y) * w(u.x) * w(f.z)) as f32;
    (w(a) + w(b) + w(c) - w(d) - w(e) - w(g)) as f32
}

/// The body shared by orthogonalized_from_fvec (0x5106e0) and orthogonalize (0x510b40): the new matrix from this.
unsafe fn orthogonal_from_fvec(s: *const matrix) -> matrix {
    let mut m = matrix::default();
    m.fvec = normalized(addr_of!((*s).fvec));
    let ulen = len((*s).uvec);
    let rlen = len((*s).rvec);
    if ulen <= 0.0 {
        if rlen <= 0.0 {
            if m.fvec.x == 0.0 && m.fvec.z == 0.0 && m.fvec.y != 0.0 {
                m.uvec = v3(0.0, 0.0, 1.0);
            } else {
                m.uvec = v3(0.0, 1.0, 0.0);
            }
        } else {
            m.uvec = cross(m.fvec, (*s).rvec);
        }
    } else {
        m.uvec = normalized(addr_of!((*s).uvec));
    }
    m.rvec = cross(m.uvec, m.fvec);
    m.uvec = cross(m.fvec, m.rvec);
    m
}

/// The body shared by orthogonalized (0x510830, on a copy) and orthogonalize_b (0x510c90, in place).
unsafe fn orthogonalize_b(m: *mut matrix) {
    let flen = len((*m).fvec);
    let ulen = len((*m).uvec);
    let rlen = len((*m).rvec);
    let (f, u, r) = (addr_of_mut!((*m).fvec), addr_of_mut!((*m).uvec), addr_of_mut!((*m).rvec));
    if flen <= 0.0 {
        if ulen > 0.0 {
            if rlen > 0.0 && rs_cb_matrix_near_equal(u, r) == 0 {
                *f = cross(*u, *r);
                rs_cb_matrix_normalize(f);
            } else if (*u).x == 0.0 && (*u).y == 0.0 && (*u).z != 0.0 {
                *f = v3(1.0, 0.0, 0.0);
            } else {
                *f = v3(0.0, 0.0, 1.0);
            }
        }
    } else {
        rs_cb_matrix_normalize(f);
    }
    if ulen > 0.0 && rs_cb_matrix_near_equal(f, u) == 0 {
        rs_cb_matrix_normalize(u);
    } else if rlen > 0.0 && rs_cb_matrix_near_equal(f, r) == 0 {
        *u = cross(*f, *r);
        rs_cb_matrix_normalize(u);
    } else if (*f).x == 0.0 && (*f).y != 0.0 && (*f).z == 0.0 {
        *u = v3(0.0, 0.0, -1.0);
    } else {
        *u = v3(0.0, 1.0, 0.0);
    }
    *r = cross(*u, *f);
    rs_cb_matrix_normalize(r);
    *u = cross(*f, *r);
}

/// 0x510a80 matrix::transpose.
fn transpose(m: &matrix) -> matrix {
    matrix {
        rvec: v3(m.rvec.x, m.uvec.x, m.fvec.x),
        uvec: v3(m.rvec.y, m.uvec.y, m.fvec.y),
        fvec: v3(m.rvec.z, m.uvec.z, m.fvec.z),
    }
}

/// 0x510e70 matrix::transpose_in_place.
unsafe fn transpose_in_place(s: *mut matrix) {
    let t = (*s).uvec.x;
    (*s).uvec.x = (*s).rvec.y;
    (*s).rvec.y = t;
    let t = (*s).fvec.x;
    (*s).fvec.x = (*s).rvec.z;
    (*s).rvec.z = t;
    let t = (*s).fvec.y;
    (*s).fvec.y = (*s).uvec.z;
    (*s).uvec.z = t;
}

/// 0x510ed0 matrix::invert: the adjugate through cross_2d, divided by the determinant; nothing when it is 0.
unsafe fn invert(s: *mut matrix) {
    let m = *s;
    let det = determinant(&m);
    if det == 0.0 {
        return;
    }
    let (r, u, f) = (m.rvec, m.uvec, m.fvec);
    let c2 = |a, b, c, d| rs_cb_matrix_cross_2d(a, b, c, d);
    let t = [
        c2(u.y, u.z, f.y, f.z),
        -c2(r.y, r.z, f.y, f.z),
        c2(r.y, r.z, u.y, u.z),
        -c2(u.x, u.z, f.x, f.z),
        c2(r.x, r.z, f.x, f.z),
        -c2(r.x, r.z, u.x, u.z),
        c2(u.x, u.y, f.x, f.y),
        -c2(r.x, r.y, f.x, f.y),
        c2(r.x, r.y, u.x, u.y),
    ];
    (*s).rvec = v3(t[0] / det, t[1] / det, t[2] / det);
    (*s).uvec = v3(t[3] / det, t[4] / det, t[5] / det);
    (*s).fvec = v3(t[6] / det, t[7] / det, t[8] / det);
}

/// 0x511050 matrix::make_identity.
unsafe fn make_identity(s: *mut matrix) {
    *s = matrix { rvec: v3(1.0, 0.0, 0.0), uvec: v3(0.0, 1.0, 0.0), fvec: v3(0.0, 0.0, 1.0) };
}

/// The tail shared by set_from_forward (0x511080) and set_from_unit_forward (0x511140), after fvec is set.
unsafe fn right_up_from_fvec(s: *mut matrix) {
    if (*s).fvec.x == 0.0 && (*s).fvec.z == 0.0 {
        (*s).rvec.x = 1.0;
        (*s).uvec.z = if (*s).fvec.y < 0.0 { 1.0 } else { -1.0 };
        // rvec.y = rvec.z = uvec.x = uvec.y = 0.0f (assigned right to left)
        (*s).uvec.y = 0.0;
        (*s).uvec.x = 0.0;
        (*s).rvec.z = 0.0;
        (*s).rvec.y = 0.0;
    } else {
        (*s).rvec.z = -(*s).fvec.x;
        (*s).rvec.x = (*s).fvec.z;
        (*s).rvec.y = 0.0;
        rs_cb_matrix_normalize(addr_of_mut!((*s).rvec));
        (*s).uvec = cross((*s).fvec, (*s).rvec);
    }
}

unsafe fn set_from_forward(s: *mut matrix, fwd: *const vector3) {
    (*s).fvec = normalized(fwd);
    right_up_from_fvec(s);
}

unsafe fn set_from_unit_forward(s: *mut matrix, fwd: *const vector3) {
    (*s).fvec = *fwd;
    right_up_from_fvec(s);
}

/// 0x511200 matrix::set_from_forward_up.
unsafe fn set_from_forward_up(s: *mut matrix, fwd: *const vector3, up: *const vector3) {
    (*s).fvec = normalized(fwd);
    (*s).uvec = *up;
    if rs_cb_matrix_normalize_length(addr_of_mut!((*s).uvec)) == 0.0 {
        set_from_forward(s, fwd);
        return;
    }
    (*s).rvec = cross((*s).uvec, (*s).fvec);
    if rs_cb_matrix_normalize_length(addr_of_mut!((*s).rvec)) == 0.0 {
        set_from_forward(s, fwd);
        return;
    }
    (*s).uvec = cross((*s).fvec, (*s).rvec);
}

/// 0x5112d0 matrix::set_from_forward_right.
unsafe fn set_from_forward_right(s: *mut matrix, fwd: *const vector3, right: *const vector3) {
    (*s).fvec = normalized(fwd);
    (*s).rvec = *right;
    if rs_cb_matrix_normalize_length(addr_of_mut!((*s).rvec)) == 0.0 {
        set_from_forward(s, fwd);
        return;
    }
    (*s).uvec = cross((*s).fvec, (*s).rvec);
    if rs_cb_matrix_normalize_length(addr_of_mut!((*s).uvec)) == 0.0 {
        set_from_forward(s, fwd);
        return;
    }
    (*s).rvec = cross((*s).uvec, (*s).fvec);
}

/// 0x511a40 matrix::rotate_between: t = a.multiply_by_transpose(b), t = t.multiply_by_transpose(a),
/// this = t * this, then orthogonalize.
unsafe fn rotate_between(s: *mut matrix, a: *const matrix, b: *const matrix) {
    let t = multiply_by_transpose(&*a, &*b);
    let t = multiply_by_transpose(&t, &*a);
    let cur = *s;
    *s = mul(&t, &cur);
    let m = orthogonal_from_fvec(s);
    *s = m;
}

// ---- matrix43 -------------------------------------------------------------------------------------------------------

/// The product of matrix43::operator* (0x5114b0, column h = Homogeneous_column) and set_product_4x4 (0x511ab0, its
/// own static copy): r[i][c] = a[i][0] b[0][c] + a[i][1] b[1][c] + a[i][2] b[2][c] + h[i] b[3][c], in double.
fn product_4x4(a: &matrix43, b: &matrix43, h: &[f32; 4]) -> matrix43 {
    let mut r = matrix43::default();
    for i in 0..4 {
        for c in 0..3 {
            r.m[i][c] = (w(a.m[i][0]) * w(b.m[0][c]) + w(a.m[i][1]) * w(b.m[1][c]) + w(a.m[i][2]) * w(b.m[2][c])
                + w(h[i]) * w(b.m[3][c])) as f32;
        }
    }
    r
}

/// 0x511570 matrix43::equals.
unsafe fn m43_equals(s: *const matrix43, o: *const matrix43) -> bool {
    let (sm, om) = (&(*s).m, &(*o).m);
    let r = v3(om[0][0], om[0][1], om[0][2]);
    let u = v3(om[1][0], om[1][1], om[1][2]);
    let f = v3(om[2][0], om[2][1], om[2][2]);
    let dr = fabsf(rs_cb_matrix_dot_xyz(&r, sm[0][0], sm[0][1], sm[0][2]) - 1.0);
    let du = fabsf(rs_cb_matrix_dot_xyz(&u, sm[1][0], sm[1][1], sm[1][2]) - 1.0);
    let df = fabsf(rs_cb_matrix_dot_xyz(&f, sm[2][0], sm[2][1], sm[2][2]) - 1.0);
    if dr > MATRIX_ROW_EPSILON || du > MATRIX_ROW_EPSILON || df > MATRIX_ROW_EPSILON {
        return false;
    }
    om[3][0] == sm[3][0] && om[3][1] == sm[3][1] && om[3][2] == sm[3][2]
}

/// matrix43::transform (inline): rotation rows times v plus the position row, in double.
#[inline(always)]
fn transform(m: &matrix43, v: vector3) -> vector3 {
    let m = &m.m;
    v3(
        (w(v.x) * w(m[0][0]) + w(v.y) * w(m[1][0]) + w(v.z) * w(m[2][0]) + w(m[3][0])) as f32,
        (w(v.x) * w(m[0][1]) + w(v.y) * w(m[1][1]) + w(v.z) * w(m[2][1]) + w(m[3][1])) as f32,
        (w(v.x) * w(m[0][2]) + w(v.y) * w(m[1][2]) + w(v.z) * w(m[2][2]) + w(m[3][2])) as f32,
    )
}

/// 0x5116f0 matrix43::inverse (of a rigid transform).
unsafe fn m43_inverse(s: *const matrix43) -> matrix43 {
    let mut r = matrix43 { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]] };
    for i in 0..3 {
        for j in 0..3 {
            r.m[i][j] = (*s).m[j][i];
        }
    }
    let p = v3((*s).m[3][0], (*s).m[3][1], (*s).m[3][2]);
    let mut pos = vector3::default();
    rs_cb_matrix_negated_b(&p, &mut pos);
    let pos = transform(&r, pos);
    r.m[3] = [pos.x, pos.y, pos.z];
    r
}

/// The position lerp of matrix43_interpolate / matrix43_set_interpolated: (1 - t) a + t b, all in double.
#[cfg(not(matrix_naive_f32))]
#[inline(always)]
fn lerp_d(t: f32, a: f32, b: f32) -> f32 {
    ((1.0 - w(t)) * w(a) + w(t) * w(b)) as f32
}

// ---- The exports ----------------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_mul(s: *const matrix, m: *const matrix, out: *mut matrix) {
    count(C_MUL);
    *out = mul(&*s, &*m);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_multiply_by_transpose(s: *const matrix, m: *const matrix, out: *mut matrix) {
    count(C_MULTIPLY_BY_TRANSPOSE);
    *out = multiply_by_transpose(&*s, &*m);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_multiply_transposed(s: *const matrix, m: *const matrix, out: *mut matrix) {
    count(C_MULTIPLY_TRANSPOSED);
    *out = multiply_transposed(&*s, &*m);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_rows_match(s: *const matrix, m: *const matrix) -> bool {
    count(C_ROWS_MATCH);
    rows_match(s, m)
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_from_sincos(s: *mut matrix, sp: f32, cp: f32, sb: f32, cb: f32, sh: f32, ch: f32) {
    count(C_SET_FROM_SINCOS);
    set_from_sincos(s, sp, cp, sb, cb, sh, ch);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_from_angles(s: *mut matrix, p: f32, b: f32, h: f32) {
    count(C_SET_FROM_ANGLES);
    set_from_angles(s, p, b, h);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_from_axis_angle(s: *mut matrix, axis: *const vector3, angle: f32) {
    count(C_SET_FROM_AXIS_ANGLE);
    set_from_axis_angle(s, axis, angle);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_extract_angles(s: *const matrix, p: *mut f32, b: *mut f32, h: *mut f32) {
    count(C_EXTRACT_ANGLES);
    extract_angles(s, p, b, h);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_get_axis_angle(s: *const matrix, axis: *mut vector3, angle: *mut f32) {
    count(C_GET_AXIS_ANGLE);
    get_axis_angle(s, axis, angle);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_has_zero_axis(s: *const matrix) -> i32 {
    count(C_HAS_ZERO_AXIS);
    has_zero_axis(&*s)
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_is_valid(s: *const matrix) -> i32 {
    count(C_IS_VALID);
    is_valid(s)
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_determinant(s: *const matrix) -> f32 {
    count(C_DETERMINANT);
    determinant(&*s)
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_orthogonalized_from_fvec(s: *const matrix, out: *mut matrix) {
    count(C_ORTHOGONALIZED_FROM_FVEC);
    *out = orthogonal_from_fvec(s);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_orthogonalized(s: *const matrix, out: *mut matrix) {
    count(C_ORTHOGONALIZED);
    let mut m = *s;
    orthogonalize_b(&mut m);
    *out = m;
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_transpose(s: *const matrix, out: *mut matrix) {
    count(C_TRANSPOSE);
    *out = transpose(&*s);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_inverse(s: *const matrix, out: *mut matrix) {
    count(C_INVERSE);
    let mut m = *s;
    invert(&mut m);
    *out = m;
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_orthogonalize(s: *mut matrix) {
    count(C_ORTHOGONALIZE);
    let m = orthogonal_from_fvec(s);
    *s = m;
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_orthogonalize_b(s: *mut matrix) {
    count(C_ORTHOGONALIZE_B);
    orthogonalize_b(s);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_transpose_in_place(s: *mut matrix) {
    count(C_TRANSPOSE_IN_PLACE);
    transpose_in_place(s);
}

/// 0x510ea0 matrix::set_random: a random direction (the vector unit's random_direction, which draws rand()), then
/// set_from_unit_forward. Trace-only in the check mode (rand must not be drawn twice).
#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_random(s: *mut matrix) {
    count(C_SET_RANDOM);
    let mut v = vector3::default();
    rs_cb_matrix_random_direction(&mut v);
    set_from_unit_forward(s, &v);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_invert(s: *mut matrix) {
    count(C_INVERT);
    invert(s);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_make_identity(s: *mut matrix) {
    count(C_MAKE_IDENTITY);
    make_identity(s);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_from_forward(s: *mut matrix, fwd: *const vector3) {
    count(C_SET_FROM_FORWARD);
    set_from_forward(s, fwd);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_from_unit_forward(s: *mut matrix, fwd: *const vector3) {
    count(C_SET_FROM_UNIT_FORWARD);
    set_from_unit_forward(s, fwd);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_from_forward_up(s: *mut matrix, fwd: *const vector3, up: *const vector3) {
    count(C_SET_FROM_FORWARD_UP);
    set_from_forward_up(s, fwd, up);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_set_from_forward_right(s: *mut matrix, fwd: *const vector3, right: *const vector3) {
    count(C_SET_FROM_FORWARD_RIGHT);
    set_from_forward_right(s, fwd, right);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix_rotate_between(s: *mut matrix, a: *const matrix, b: *const matrix) {
    count(C_ROTATE_BETWEEN);
    rotate_between(s, a, b);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_mul(s: *const matrix43, b: *const matrix43, out: *mut matrix43) {
    count(C_M43_MUL);
    let h = *addr_of!(Homogeneous_column);
    *out = product_4x4(&*s, &*b, &h);
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_equals(s: *const matrix43, o: *const matrix43) -> bool {
    count(C_M43_EQUALS);
    m43_equals(s, o)
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_inverse(s: *const matrix43, out: *mut matrix43) {
    count(C_M43_INVERSE);
    *out = m43_inverse(s);
}

/// 0x5117e0 matrix43::make_identity: set_rotation(identity), which also zeroes the position.
#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_make_identity(s: *mut matrix43) {
    count(C_M43_MAKE_IDENTITY);
    (*s).m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]];
}

/// 0x511840 matrix43::set: the quaternion's rotation (to_matrix fills all 48 bytes), then the position.
#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_set(s: *mut matrix43, q: *const quaternion, pos: *const vector3) {
    count(C_M43_SET);
    rs_cb_matrix_quat_to_matrix(q, s as *mut matrix);
    (*s).m[3][0] = (*pos).x;
    (*s).m[3][1] = (*pos).y;
    (*s).m[3][2] = (*pos).z;
}

#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_set_product_4x4(s: *mut matrix43, a: *const matrix43, b: *const matrix43) {
    count(C_M43_SET_PRODUCT_4X4);
    // The function's own static {0, 0, 0, 1} (0x5a7490), never written.
    let r = product_4x4(&*a, &*b, &[0.0, 0.0, 0.0, 1.0]);
    *s = r;
}

/// 0x511b70 matrix43::get_rotation.
#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_get_rotation(s: *const matrix43, out: *mut matrix) {
    count(C_M43_GET_ROTATION);
    (*out).rvec.x = (*s).m[0][0];
    (*out).rvec.y = (*s).m[0][1];
    (*out).rvec.z = (*s).m[0][2];
    (*out).uvec.x = (*s).m[1][0];
    (*out).uvec.y = (*s).m[1][1];
    (*out).uvec.z = (*s).m[1][2];
    (*out).fvec.x = (*s).m[2][0];
    (*out).fvec.y = (*s).m[2][1];
    (*out).fvec.z = (*s).m[2][2];
}

/// 0x511bb0 matrix43::transpose_in_place: not a transpose (the original's two five-element rotations, see the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_transpose_in_place(s: *mut matrix43) {
    count(C_M43_TRANSPOSE_IN_PLACE);
    let m = addr_of_mut!((*s).m) as *mut [f32; 3];
    let t = (*m.add(1))[1];
    (*m.add(1))[1] = (*m.add(0))[1];
    (*m.add(0))[1] = (*m.add(1))[0];
    (*m.add(1))[0] = (*m.add(3))[0];
    (*m.add(3))[0] = (*m.add(1))[2];
    (*m.add(1))[2] = t;
    let t = (*m.add(2))[2];
    (*m.add(2))[2] = (*m.add(0))[2];
    (*m.add(0))[2] = (*m.add(2))[0];
    (*m.add(2))[0] = (*m.add(2))[1];
    (*m.add(2))[1] = (*m.add(3))[1];
    (*m.add(3))[1] = t;
}

/// 0x511860 matrix43_interpolate: slerp of the rotations, double lerp of the positions.
#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_interpolate(from: *const matrix43, to: *const matrix43, t: f32, out: *mut matrix43) {
    count(C_M43_INTERPOLATE);
    let mut r = matrix43::default();
    let mut qa = quaternion::default();
    let mut qb = quaternion::default();
    let mut q = quaternion::default();
    rs_cb_matrix_quat_from_matrix(&mut qa, from as *const matrix);
    rs_cb_matrix_quat_from_matrix(&mut qb, to as *const matrix);
    rs_cb_matrix_quat_slerp(&mut q, &qa, &qb, t);
    rs_cb_matrix_quat_to_matrix(&q, addr_of_mut!(r) as *mut matrix);
    for c in 0..3 {
        r.m[3][c] = lerp_d(t, (*from).m[3][c], (*to).m[3][c]);
    }
    *out = r;
}

/// 0x511920 matrix43_interpolate_quat: here each product of the lerp is its own float local (D13900), and the sum
/// of the two is a float addition.
#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_interpolate_quat(qa: *const quaternion, qb: *const quaternion, pa: *const vector3,
                                                      pb: *const vector3, t: f32, out: *mut matrix43) {
    count(C_M43_INTERPOLATE_QUAT);
    let mut r = matrix43::default();
    let mut q = quaternion::default();
    rs_cb_matrix_quat_slerp(&mut q, qa, qb, t);
    rs_cb_matrix_quat_to_matrix(&q, addr_of_mut!(r) as *mut matrix);
    let ax = ((1.0 - w(t)) * w((*pa).x)) as f32;
    let bx = t * (*pb).x;
    let ay = ((1.0 - w(t)) * w((*pa).y)) as f32;
    let by = t * (*pb).y;
    let az = ((1.0 - w(t)) * w((*pa).z)) as f32;
    let bz = t * (*pb).z;
    r.m[3] = [ax + bx, ay + by, az + bz];
    *out = r;
}

/// 0x5119c0 matrix43_set_interpolated: as matrix43_interpolate, into *out, from quaternions.
#[no_mangle]
pub unsafe extern "C" fn rs_matrix43_set_interpolated(out: *mut matrix43, qa: *const quaternion, qb: *const quaternion,
                                                      pa: *const vector3, pb: *const vector3, t: f32) {
    count(C_M43_SET_INTERPOLATED);
    let mut q = quaternion::default();
    rs_cb_matrix_quat_slerp(&mut q, qa, qb, t);
    rs_cb_matrix_quat_to_matrix(&q, out as *mut matrix);
    (*out).m[3][0] = lerp_d(t, (*pa).x, (*pb).x);
    (*out).m[3][1] = lerp_d(t, (*pa).y, (*pb).y);
    (*out).m[3][2] = lerp_d(t, (*pa).z, (*pb).z);
}

#[cfg(test)]
#[path = "matrix/tests.rs"]
mod tests;
