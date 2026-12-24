//! The engine's vector and quaternion maths in Rust: round 3 of the parallel Rust port (docs/future/rust-port.md,
//! 2026-12-14; notes in src/rust/notes/vecquat.md). Two C++ units: vsdk/unnamed_vector_0x523f30.cpp (vector2 /
//! vector3, Sum.exe 0x523f80-0x525650) and vsdk/unnamed_quaternion_0x5225b0.cpp (quaternion / cquat, 0x522930-0x523d20).
//!
//! Each `rs_vq_<name>` export behaves as the C++ member or function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), bit for bit; src/decomp/modern/rust_vecquat.cpp defines the public C++ names and
//! forwards them here (`--rust`), or runs both and compares (`--rust-check`). ABI: `this` first, a by-value argument
//! by pointer, a by-value result through an out pointer as the last argument.
//!
//! Floating point, read from the clang x64 assembly of both units (2026-12-14):
//! - an expression of more than one operation is evaluated in f64 and rounded to f32 where C++ stores it (assignment,
//!   a float parameter such as vector3's constructor, a return): `w()` widens, `as f32` rounds. A single operation on
//!   two floats is written in f32 (one rounding either way). Every vector operator of the header (`-`, `+`, `* s`,
//!   `cross`, `dot`, `len`, `len_sq`) rounds its result, because it is a function returning floats;
//! - `CQUAT_TO_FLOAT` (`1.0f / 16383.0f`) is folded in double: 6.1038881767686015e-5 = 0x3f10004001000400, not the
//!   float; `cquat_dot`'s `1.0f / (16383.0f * 16383.0f)` likewise (0x3e30008003001000);
//! - math calls follow the argument's type: a float variable calls the float function (`sinf`, `cosf`, `acosf`,
//!   `atan2f`, `sqrtf` = sqrtss), a float expression the double one (`sqrt` = sqrtsd, `sin`, `atan2`). The CRT's
//!   own functions are called, as the C++ does;
//! - float to short: clang lowers each conversion its own way, and the out-of-range results differ: `cvttpd2dq` +
//!   `packssdw` saturates (`sat16`: cquat::multiply, normalized, normalize, exp), `cvttsd2si` / `pshuflw` + a word
//!   store keeps the low 16 bits (`trunc16`: log, log_in_place, exp_in_place, cquat_slerp, set). Both give
//!   0x80000000's low word or -32768 for NaN and out-of-int-range values, as the C++;
//! - `cquat::normalized` / `normalize`: the four squares are summed in 32 bits with wrap-around and divided
//!   **unsigned** (clang assumes the signed sum cannot overflow); a zero sum faults (`div`), as in the C++.
//!
//! Aliasing: every function reads and writes through raw pointers in the C++'s order, so an output that is also an
//! input (`project_onto_plane(&v, &v, ...)`, a quaternion slerped into its own input) behaves as in the C++.
//!
//! Calls out of the units go through `extern "C"` shims `rs_cb_vq_*` (the glue): the matrix unit
//! (`set_from_forward`, `set_from_unit_forward`, the angles constructor) and the floatmath unit (`frand`,
//! `frand_range`). The header inlines are repeated here.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, unexpected_cfgs)]

use crate::glue::{cvtt, fabsf, sqrt_f64};
use core::mem::{offset_of, size_of};

// ---- The C++ layouts (64-bit) ---------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct vector2 {
    pub x: f32,
    pub y: f32,
}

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
pub struct quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct cquat {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub w: i16,
}

// The same numbers are static_asserts in src/decomp/include/engine/rust/vecquat_rust.h.
const _: () = assert!(size_of::<vector2>() == 8 && size_of::<vector3>() == 12 && offset_of!(vector3, z) == 8);
const _: () = assert!(size_of::<matrix>() == 36 && offset_of!(matrix, uvec) == 12 && offset_of!(matrix, fvec) == 24);
const _: () = assert!(size_of::<quaternion>() == 16 && offset_of!(quaternion, w) == 12);
const _: () = assert!(size_of::<cquat>() == 8 && offset_of!(cquat, w) == 6);

// ---- The C runtime and the shims -------------------------------------------------------------------------------------

extern "C" {
    fn sinf(x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn acosf(x: f32) -> f32;
    fn atan2f(y: f32, x: f32) -> f32;
    fn atan2(y: f64, x: f64) -> f64;
    fn sin(x: f64) -> f64;

    // modern/rust_vecquat.cpp: the C++ of other units.
    #[cfg_attr(feature = "retired_vecquat", link_name = "rs_engine_misc_frand")] fn rs_cb_vq_frand() -> f32;
    #[cfg_attr(feature = "retired_vecquat", link_name = "rs_engine_misc_frand_range")] fn rs_cb_vq_frand_range(lo: f32, hi: f32) -> f32;
    #[cfg_attr(feature = "retired_vecquat", link_name = "rs_matrix_set_from_forward")] fn rs_cb_vq_matrix_set_from_forward(m: *mut matrix, fwd: *const vector3);
    #[cfg_attr(feature = "retired_vecquat", link_name = "rs_matrix_set_from_unit_forward")] fn rs_cb_vq_matrix_set_from_unit_forward(m: *mut matrix, fwd: *const vector3);
    /// matrix(p, b, h): the angles constructor (vsdk/matrix.cpp), into *m.
    fn rs_cb_vq_matrix_from_angles(m: *mut matrix, p: f32, b: f32, h: f32);
}

// ---- The call counters ----------------------------------------------------------------------------------------------

// One counter per export, in the order of VQ_FUNCTIONS in vecquat_rust.h; then the event counters.
pub const C_V2_LEN: usize = 0;
pub const C_V2_LEN_SQ: usize = 1;
pub const C_V2_NORMALIZE: usize = 2;
pub const C_V2_NEGATE: usize = 3;
pub const C_V3_GET_MAJOR_AXIS: usize = 4;
pub const C_V3_LENGTH_QUICK: usize = 5;
pub const C_V3_DOT_XYZ: usize = 6;
pub const C_V3_IS_ZERO: usize = 7;
pub const C_V3_IS_VALID: usize = 8;
pub const C_V3_NORMALIZED: usize = 9;
pub const C_V3_NORMALIZED_OR_X: usize = 10;
pub const C_V3_NEGATED_B: usize = 11;
pub const C_V3_ROTATED: usize = 12;
pub const C_V3_UNROTATED: usize = 13;
pub const C_V3_NORMALIZE: usize = 14;
pub const C_V3_NORMALIZE_LENGTH: usize = 15;
pub const C_V3_NORMALIZE_SAFE: usize = 16;
pub const C_V3_NORMALIZE_SAFE_LENGTH: usize = 17;
pub const C_V3_NEGATE: usize = 18;
pub const C_V3_ROTATE: usize = 19;
pub const C_V3_UNROTATE: usize = 20;
pub const C_V3_ZERO: usize = 21;
pub const C_V3_RANDOM_UNIT_VECTOR: usize = 22;
pub const C_V3_RANDOM_DIRECTION: usize = 23;
pub const C_V3_RANDOM_DIRECTION_IN_CONE: usize = 24;
pub const C_V3_RANDOM_DIRECTION_IN_CONE_AXIS: usize = 25;
pub const C_PROJECT_ONTO_NORMAL: usize = 26;
pub const C_REMOVE_NORMAL_COMPONENT: usize = 27;
pub const C_DISTANCE: usize = 28;
pub const C_DISTANCE_SQUARED: usize = 29;
pub const C_DISTANCE_QUICK: usize = 30;
pub const C_DOT_OF_DIFFERENCE: usize = 31;
pub const C_NORMALIZED_DIR: usize = 32;
pub const C_NEAR_EQUAL: usize = 33;
pub const C_NORMAL: usize = 34;
pub const C_PERP: usize = 35;
pub const C_ANGLE_AND_AXIS: usize = 36;
pub const C_DIRECTION_DOT: usize = 37;
pub const C_PROJECT_ONTO_PLANE: usize = 38;
pub const C_ROTATE_ABOUT_AXIS: usize = 39;
pub const C_ROTATE_TOWARDS: usize = 40;
pub const C_ROTATE_TOWARDS_UNIT: usize = 41;
pub const C_BOUNDING_SPHERE: usize = 42;
pub const C_POLYGON_CENTROID: usize = 43;
pub const C_WORLD_TO_LOCAL: usize = 44;
pub const C_LOCAL_TO_WORLD: usize = 45;
pub const C_V2_DISTANCE: usize = 46;
pub const C_V2_DISTANCE_SQUARED: usize = 47;
pub const C_V2_DIST_SQ_TO_LINE: usize = 48;
pub const C_V2_CLOSEST_POINT: usize = 49;
pub const C_V2_SEGMENT_CIRCLE: usize = 50;
pub const C_Q_MULTIPLY: usize = 51;
pub const C_CQ_MULTIPLY: usize = 52;
pub const C_Q_TO_MATRIX: usize = 53;
pub const C_Q_TO_MATRIX_B: usize = 54;
pub const C_Q_NORMALIZED: usize = 55;
pub const C_Q_CONJUGATE: usize = 56;
pub const C_Q_LOG: usize = 57;
pub const C_Q_EXP: usize = 58;
pub const C_Q_NORMALIZE: usize = 59;
pub const C_Q_NEGATE_XYZ: usize = 60;
pub const C_Q_LOG_IN_PLACE: usize = 61;
pub const C_Q_EXP_IN_PLACE: usize = 62;
pub const C_CQ_NORMALIZED: usize = 63;
pub const C_CQ_CONJUGATE: usize = 64;
pub const C_CQ_LOG: usize = 65;
pub const C_CQ_EXP: usize = 66;
pub const C_CQ_NORMALIZE: usize = 67;
pub const C_CQ_NEGATE_XYZ: usize = 68;
pub const C_CQ_LOG_IN_PLACE: usize = 69;
pub const C_CQ_EXP_IN_PLACE: usize = 70;
pub const C_Q_MAKE_IDENTITY: usize = 71;
pub const C_Q_DOT: usize = 72;
pub const C_CQ_DOT: usize = 73;
pub const C_Q_SLERP: usize = 74;
pub const C_CQ_SLERP: usize = 75;
pub const C_Q_SQUAD: usize = 76;
pub const C_CQ_SQUAD: usize = 77;
pub const C_Q_LOG_OF_DELTA: usize = 78;
pub const C_CQ_LOG_OF_DELTA: usize = 79;
pub const C_CQ_SET: usize = 80;
/// Functions.
pub const C_FUNCTIONS: usize = 81;
/// Event: a cquat normalisation whose sum of squares passed 2^31 (wrapped in 32 bits, as the C++ does).
pub const C_EV_CQ_SUM_WRAPPED: usize = 81;
pub const C_COUNT: usize = 82;

rs_counters!(rs_vecquat_counters, VecquatCounters, C_COUNT);

// ---- Constants and small helpers ------------------------------------------------------------------------------------

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// CQUAT_TO_FLOAT, folded in double by clang (-ffp-eval-method=double).
const CQ: f64 = 1.0 / 16383.0;
/// cquat_dot's scale, folded in double.
const CQ2: f64 = 1.0 / (16383.0 * 16383.0);
const QUAT_EPSILON: f32 = 1.0e-6;
const QUAT_HALF_PI: f32 = 1.5707964;
const TWO_PI_F: f32 = 6.2831855;

/// sqrtf of a float variable (sqrtss).
#[inline(always)]
fn sqrtf(x: f32) -> f32 {
    use core::arch::x86_64::{_mm_cvtss_f32, _mm_set_ss, _mm_sqrt_ss};
    #[allow(unused_unsafe)]
    unsafe {
        _mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(x)))
    }
}

/// (short) of a double, lowered as cvttsd2si + a word store: the low 16 bits of the x86 conversion.
#[inline(always)]
fn trunc16(x: f64) -> i16 {
    cvtt(x) as i16
}

/// (short) of a double, lowered as cvttpd2dq + packssdw: the x86 conversion saturated to 16 bits.
#[inline(always)]
fn sat16(x: f64) -> i16 {
    let i = cvtt(x);
    if i > 32767 {
        32767
    } else if i < -32768 {
        -32768
    } else {
        i as i16
    }
}

/// x86 `div r32` of edx:eax = 0:n by d: faults on d = 0, as the C++'s division does.
#[inline(always)]
unsafe fn udiv_fault(n: u32, d: u32) -> u32 {
    let q: u32;
    core::arch::asm!("div {d:e}", d = in(reg) d, inout("eax") n => q, inout("edx") 0u32 => _, options(nomem, nostack));
    q
}

// The header inlines (vsdk/math/vector.h, quaternion.h), each rounding its result as the function does.
#[inline(always)]
fn v3(x: f32, y: f32, z: f32) -> vector3 {
    vector3 { x, y, z }
}
#[inline(always)]
fn sub3(a: vector3, b: vector3) -> vector3 {
    v3(a.x - b.x, a.y - b.y, a.z - b.z)
}
#[inline(always)]
fn add3(a: vector3, b: vector3) -> vector3 {
    v3(a.x + b.x, a.y + b.y, a.z + b.z)
}
#[inline(always)]
fn scale3(a: vector3, s: f32) -> vector3 {
    v3(a.x * s, a.y * s, a.z * s)
}
#[inline(always)]
fn cross3(a: vector3, v: vector3) -> vector3 {
    v3(
        (w(a.y) * w(v.z) - w(a.z) * w(v.y)) as f32,
        (w(a.z) * w(v.x) - w(a.x) * w(v.z)) as f32,
        (w(a.x) * w(v.y) - w(a.y) * w(v.x)) as f32,
    )
}
#[inline(always)]
fn dot3(a: vector3, v: vector3) -> f32 {
    (w(a.x) * w(v.x) + w(a.y) * w(v.y) + w(a.z) * w(v.z)) as f32
}
#[inline(always)]
fn len_sq3(a: vector3) -> f32 {
    (w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
}
#[inline(always)]
fn len3(a: vector3) -> f32 {
    sqrt_f64(w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
}
#[inline(always)]
fn sub2(a: vector2, b: vector2) -> vector2 {
    vector2 { x: a.x - b.x, y: a.y - b.y }
}
#[inline(always)]
fn len_sq2(a: vector2) -> f32 {
    (w(a.x) * w(a.x) + w(a.y) * w(a.y)) as f32
}
#[inline(always)]
fn len2(a: vector2) -> f32 {
    sqrt_f64(w(a.x) * w(a.x) + w(a.y) * w(a.y)) as f32
}
#[inline(always)]
fn qsub(a: quaternion, q: quaternion) -> quaternion {
    quaternion { x: a.x - q.x, y: a.y - q.y, z: a.z - q.z, w: a.w - q.w }
}
#[inline(always)]
fn qadd(a: quaternion, q: quaternion) -> quaternion {
    quaternion { x: q.x + a.x, y: q.y + a.y, z: q.z + a.z, w: q.w + a.w }
}
#[inline(always)]
fn qneg(a: quaternion) -> quaternion {
    quaternion { x: -a.x, y: -a.y, z: -a.z, w: -a.w }
}
// cquat's operators: the int results narrowed to short (wrap-around).
#[inline(always)]
fn cqneg(a: cquat) -> cquat {
    cquat { x: a.x.wrapping_neg(), y: a.y.wrapping_neg(), z: a.z.wrapping_neg(), w: a.w.wrapping_neg() }
}
#[inline(always)]
fn cqsub(a: cquat, q: cquat) -> cquat {
    cquat { x: a.x.wrapping_sub(q.x), y: a.y.wrapping_sub(q.y), z: a.z.wrapping_sub(q.z), w: a.w.wrapping_sub(q.w) }
}
#[inline(always)]
fn cqadd(a: cquat, q: cquat) -> cquat {
    cquat { x: q.x.wrapping_add(a.x), y: q.y.wrapping_add(a.y), z: q.z.wrapping_add(a.z), w: q.w.wrapping_add(a.w) }
}

// ---- vector2 ----------------------------------------------------------------------------------------------------------

unsafe fn v2_normalize(s: *mut vector2) -> f32 {
    let l = len2(*s);
    if l == 0.0 {
        (*s).x = 1.0;
        (*s).y = 0.0;
        return 1.0;
    }
    (*s).x /= l;
    (*s).y /= l;
    l
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_len(s: *const vector2) -> f32 {
    count(C_V2_LEN);
    len2(*s)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_len_sq(s: *const vector2) -> f32 {
    count(C_V2_LEN_SQ);
    len_sq2(*s)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_normalize(s: *mut vector2) -> f32 {
    count(C_V2_NORMALIZE);
    v2_normalize(s)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_negate(s: *mut vector2) {
    count(C_V2_NEGATE);
    (*s).x = -(*s).x;
    (*s).y = -(*s).y;
}

// ---- vector3 members ---------------------------------------------------------------------------------------------------

static MAJOR_AXIS_PAIRS: [[i32; 2]; 3] = [[2, 1], [0, 2], [1, 0]];

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_get_major_axis(s: *const vector3, axis: *mut i32, u: *mut i32, v: *mut i32) {
    count(C_V3_GET_MAJOR_AXIS);
    let ax = fabsf((*s).x);
    let ay = fabsf((*s).y);
    let az = fabsf((*s).z);
    let c;
    if ax > ay {
        if ax > az {
            *axis = 0;
            c = (*s).x;
        } else {
            *axis = 2;
            c = (*s).z;
        }
    } else if ay > az {
        *axis = 1;
        c = (*s).y;
    } else {
        *axis = 2;
        c = (*s).z;
    }
    // The table index is read back from *axis (it is always 0..2: the values just written).
    let p = MAJOR_AXIS_PAIRS.as_ptr() as *const i32;
    if c > 0.0 {
        *u = *p.add(*axis as usize * 2);
        *v = *p.add(*axis as usize * 2 + 1);
    } else {
        *u = *p.add(*axis as usize * 2 + 1);
        *v = *p.add(*axis as usize * 2);
    }
}

fn length_quick(s: vector3) -> f32 {
    let mut a = if s.x < 0.0 { -s.x } else { s.x };
    let mut b = if s.y < 0.0 { -s.y } else { s.y };
    let mut c = if s.z < 0.0 { -s.z } else { s.z };
    if a < b {
        core::mem::swap(&mut a, &mut b);
    }
    if b < c {
        core::mem::swap(&mut b, &mut c);
        if a < b {
            core::mem::swap(&mut a, &mut b);
        }
    }
    let t = (w(c) * 0.125 + w(b) * 0.25) as f32;
    ((w(t) + w(t) * 0.5) + w(a)) as f32
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_length_quick(s: *const vector3) -> f32 {
    count(C_V3_LENGTH_QUICK);
    length_quick(*s)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_dot_xyz(s: *const vector3, x: f32, y: f32, z: f32) -> f32 {
    count(C_V3_DOT_XYZ);
    (w(y) * w((*s).y) + w(z) * w((*s).z) + w(x) * w((*s).x)) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_is_zero(s: *const vector3) -> i32 {
    count(C_V3_IS_ZERO);
    ((*s).x == 0.0 && (*s).y == 0.0 && (*s).z == 0.0) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_is_valid(s: *const vector3) -> i32 {
    count(C_V3_IS_VALID);
    let v = *s;
    (!v.x.is_nan() && !v.y.is_nan() && !v.z.is_nan()) as i32
}

fn normalized(v: vector3) -> vector3 {
    let s = 1.0f32 / sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32;
    v3(v.x * s, v.y * s, v.z * s)
}
fn normalized_or_x(v: vector3) -> vector3 {
    let l = sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32;
    if l <= 0.0 {
        return v3(1.0, 0.0, 0.0);
    }
    let s = 1.0f32 / l;
    v3(v.x * s, v.y * s, v.z * s)
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_normalized(s: *const vector3, out: *mut vector3) {
    count(C_V3_NORMALIZED);
    *out = normalized(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_normalized_or_x(s: *const vector3, out: *mut vector3) {
    count(C_V3_NORMALIZED_OR_X);
    *out = normalized_or_x(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_negated_b(s: *const vector3, out: *mut vector3) {
    count(C_V3_NEGATED_B);
    let v = *s;
    *out = v3(-v.x, -v.y, -v.z);
}

fn rotated(v: vector3, m: &matrix) -> vector3 {
    let (r, u, f) = (m.rvec, m.uvec, m.fvec);
    v3(
        (w(v.x) * w(r.x) + w(v.y) * w(r.y) + w(v.z) * w(r.z)) as f32,
        (w(v.x) * w(u.x) + w(v.y) * w(u.y) + w(v.z) * w(u.z)) as f32,
        (w(v.x) * w(f.x) + w(v.y) * w(f.y) + w(v.z) * w(f.z)) as f32,
    )
}
fn unrotated(v: vector3, m: &matrix) -> vector3 {
    v3(
        (w(v.x) * w(m.rvec.x) + (w(v.y) * w(m.uvec.x) + w(v.z) * w(m.fvec.x))) as f32,
        (w(v.x) * w(m.rvec.y) + (w(v.y) * w(m.uvec.y) + w(v.z) * w(m.fvec.y))) as f32,
        (w(v.x) * w(m.rvec.z) + (w(v.y) * w(m.uvec.z) + w(v.z) * w(m.fvec.z))) as f32,
    )
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_rotated(s: *const vector3, m: *const matrix, out: *mut vector3) {
    count(C_V3_ROTATED);
    *out = rotated(*s, &*m);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_unrotated(s: *const vector3, m: *const matrix, out: *mut vector3) {
    count(C_V3_UNROTATED);
    *out = unrotated(*s, &*m);
}

unsafe fn normalize(s: *mut vector3) {
    let v = *s;
    let k = 1.0f32 / sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32;
    (*s).x *= k;
    (*s).y *= k;
    (*s).z *= k;
}
unsafe fn normalize_length(s: *mut vector3) -> f32 {
    let v = *s;
    let l = sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32;
    let k = 1.0f32 / l;
    (*s).x *= k;
    (*s).y *= k;
    (*s).z *= k;
    l
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_normalize(s: *mut vector3) {
    count(C_V3_NORMALIZE);
    normalize(s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_normalize_length(s: *mut vector3) -> f32 {
    count(C_V3_NORMALIZE_LENGTH);
    normalize_length(s)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_normalize_safe(s: *mut vector3) {
    count(C_V3_NORMALIZE_SAFE);
    let v = *s;
    let l = sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32;
    if l <= 0.0 {
        *s = v3(1.0, 0.0, 0.0);
        return;
    }
    let k = 1.0f32 / l;
    (*s).x *= k;
    (*s).y *= k;
    (*s).z *= k;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_normalize_safe_length(s: *mut vector3) -> f32 {
    count(C_V3_NORMALIZE_SAFE_LENGTH);
    let v = *s;
    let l = sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32;
    if l <= 0.0 {
        *s = v3(1.0, 0.0, 0.0);
        return 1.0;
    }
    let k = 1.0f32 / l;
    (*s).x *= k;
    (*s).y *= k;
    (*s).z *= k;
    l
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_negate(s: *mut vector3) {
    count(C_V3_NEGATE);
    (*s).x = -(*s).x;
    (*s).y = -(*s).y;
    (*s).z = -(*s).z;
}

/// In place, dot with each row; m is read after each store (it may contain `this`).
unsafe fn rotate(s: *mut vector3, m: *const matrix) {
    let (vx, vy, vz) = ((*s).x, (*s).y, (*s).z);
    (*s).x = (w(vx) * w((*m).rvec.x) + w(vy) * w((*m).rvec.y) + w(vz) * w((*m).rvec.z)) as f32;
    (*s).y = (w(vx) * w((*m).uvec.x) + w(vy) * w((*m).uvec.y) + w(vz) * w((*m).uvec.z)) as f32;
    (*s).z = (w(vx) * w((*m).fvec.x) + w(vy) * w((*m).fvec.y) + w(vz) * w((*m).fvec.z)) as f32;
}
unsafe fn unrotate(s: *mut vector3, m: *const matrix) {
    let (vx, vy, vz) = ((*s).x, (*s).y, (*s).z);
    (*s).x = (w(vx) * w((*m).rvec.x) + w(vy) * w((*m).uvec.x) + w(vz) * w((*m).fvec.x)) as f32;
    (*s).y = (w(vx) * w((*m).rvec.y) + w(vy) * w((*m).uvec.y) + w(vz) * w((*m).fvec.y)) as f32;
    (*s).z = (w(vx) * w((*m).rvec.z) + w(vy) * w((*m).uvec.z) + w(vz) * w((*m).fvec.z)) as f32;
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_rotate(s: *mut vector3, m: *const matrix) {
    count(C_V3_ROTATE);
    rotate(s, m);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_unrotate(s: *mut vector3, m: *const matrix) {
    count(C_V3_UNROTATE);
    unrotate(s, m);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_zero(s: *mut vector3) {
    count(C_V3_ZERO);
    (*s).x = 0.0;
    (*s).y = 0.0;
    (*s).z = 0.0;
}

/// random_unit_vector, random_direction and random_direction_in_cone: z from frand_range(lo, 1), the angle from
/// frand(); z is read back from memory.
unsafe fn random_on_cap(s: *mut vector3, lo: f32) {
    (*s).z = rs_cb_vq_frand_range(lo, 1.0);
    let a = (w(rs_cb_vq_frand()) * w(TWO_PI_F)) as f32;
    let z = (*s).z;
    let r = sqrt_f64(1.0 - w(z) * w(z)) as f32;
    (*s).x = cosf(a) * r;
    (*s).y = sinf(a) * r;
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_random_unit_vector(s: *mut vector3) {
    count(C_V3_RANDOM_UNIT_VECTOR);
    random_on_cap(s, -1.0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_random_direction(s: *mut vector3) {
    count(C_V3_RANDOM_DIRECTION);
    random_on_cap(s, -1.0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_random_direction_in_cone(s: *mut vector3, min_z: f32) {
    count(C_V3_RANDOM_DIRECTION_IN_CONE);
    random_on_cap(s, min_z);
}
/// `axis`: the by-value argument's copy.
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v3_random_direction_in_cone_axis(s: *mut vector3, axis: *const vector3, min_z: f32) {
    count(C_V3_RANDOM_DIRECTION_IN_CONE_AXIS);
    let mut m = matrix::default();
    rs_cb_vq_matrix_set_from_unit_forward(&mut m, axis);
    random_on_cap(s, min_z);
    unrotate(s, &m);
}

// ---- vector free functions --------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_vq_project_onto_normal(out: *mut vector3, v: *const vector3, n: *const vector3) -> f32 {
    count(C_PROJECT_ONTO_NORMAL);
    let d = dot3(*v, *n);
    *out = scale3(*n, d);
    d
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_remove_normal_component(out: *mut vector3, v: *const vector3, n: *const vector3) {
    count(C_REMOVE_NORMAL_COMPONENT);
    let d = dot3(*v, *n);
    *out = *v;
    let t = scale3(*n, -d);
    (*out).x += t.x;
    (*out).y += t.y;
    (*out).z += t.z;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_distance(a: *const vector3, b: *const vector3) -> f32 {
    count(C_DISTANCE);
    len3(sub3(*a, *b))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_distance_squared(a: *const vector3, b: *const vector3) -> f32 {
    count(C_DISTANCE_SQUARED);
    len_sq3(sub3(*a, *b))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_distance_quick(a: *const vector3, b: *const vector3) -> f32 {
    count(C_DISTANCE_QUICK);
    length_quick(sub3(*a, *b))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_dot_of_difference(a: *const vector3, b: *const vector3, c: *const vector3) -> f32 {
    count(C_DOT_OF_DIFFERENCE);
    dot3(*b, sub3(*a, *c))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_normalized_dir(out: *mut vector3, a: *const vector3, b: *const vector3) -> f32 {
    count(C_NORMALIZED_DIR);
    *out = sub3(*a, *b);
    normalize_length(out)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_near_equal(a: *const vector3, b: *const vector3) -> i32 {
    count(C_NEAR_EQUAL);
    let (a, b) = (*a, *b);
    (fabsf(a.x - b.x) < 0.0001 && fabsf(a.y - b.y) < 0.0001 && fabsf(a.z - b.z) < 0.0001) as i32
}

unsafe fn perp(out: *mut vector3, p0: *const vector3, p1: *const vector3, p2: *const vector3) {
    let e1 = sub3(*p1, *p0);
    let e2 = sub3(*p2, *p1);
    *out = cross3(e1, e2);
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_normal(out: *mut vector3, p0: *const vector3, p1: *const vector3, p2: *const vector3) {
    count(C_NORMAL);
    perp(out, p0, p1, p2);
    normalize(out);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_perp(out: *mut vector3, p0: *const vector3, p1: *const vector3, p2: *const vector3) {
    count(C_PERP);
    perp(out, p0, p1, p2);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_angle_and_axis(a: *const vector3, b: *const vector3, axis: *const vector3) -> f32 {
    count(C_ANGLE_AND_AXIS);
    let nb = normalized(*a);
    let nc = normalized(*b);
    let na = normalized(*axis);
    let angle = acosf(dot3(nb, nc));
    if dot3(cross3(*a, *b), na) < 0.0 {
        return -angle;
    }
    angle
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_direction_dot(dir: *const vector3, from: *const vector3, to: *const vector3) -> f32 {
    count(C_DIRECTION_DOT);
    dot3(*dir, normalized(sub3(*to, *from)))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_project_onto_plane(out: *mut vector3, v: *const vector3, n: *const vector3, p: *const vector3) {
    count(C_PROJECT_ONTO_PLANE);
    let mut d = -dot3(*p, *n);
    d = dot3(*v, *n) + d;
    *out = *v;
    d = -d;
    let t = scale3(*n, d);
    (*out).x += t.x;
    (*out).y += t.y;
    (*out).z += t.z;
}

unsafe fn rotate_about_axis(out: *mut vector3, v: *const vector3, angle: f32, origin: *const vector3, axis: *const vector3) {
    let mut frame = matrix::default();
    rs_cb_vq_matrix_set_from_forward(&mut frame, axis);
    let mut spin = matrix::default();
    rs_cb_vq_matrix_from_angles(&mut spin, 0.0, angle, 0.0);
    let mut p = sub3(*v, *origin);
    rotate(&mut p, &frame);
    rotate(&mut p, &spin);
    unrotate(&mut p, &frame);
    *out = add3(p, *origin);
}
unsafe fn rotate_towards_unit(out: *mut vector3, from: *const vector3, to: *const vector3, t: f32) {
    let mut axis = cross3(*from, *to);
    normalize(&mut axis);
    let angle = -acosf(dot3(*from, *to));
    let zero = v3(0.0, 0.0, 0.0);
    rotate_about_axis(out, from, angle * t, &zero, &axis);
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_rotate_about_axis(out: *mut vector3, v: *const vector3, angle: f32, origin: *const vector3,
                                                 axis: *const vector3) {
    count(C_ROTATE_ABOUT_AXIS);
    rotate_about_axis(out, v, angle, origin, axis);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_rotate_towards(out: *mut vector3, from: *const vector3, to: *const vector3, t: f32) {
    count(C_ROTATE_TOWARDS);
    let a = normalized_or_x(*from);
    let b = normalized_or_x(*to);
    rotate_towards_unit(out, &a, &b, t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_rotate_towards_unit(out: *mut vector3, from: *const vector3, to: *const vector3, t: f32) {
    count(C_ROTATE_TOWARDS_UNIT);
    rotate_towards_unit(out, from, to, t);
}

/// Ritter's sphere. The C++ leaves the components of the six extreme points that it does not set uninitialised (read
/// when a point never beats the 1e8 start, e.g. n = 0); here they start at 0 (notes: undefined behaviour).
#[no_mangle]
pub unsafe extern "C" fn rs_vq_bounding_sphere(pts: *const vector3, n: i32, center: *mut vector3, radius: *mut f32) {
    count(C_BOUNDING_SPHERE);
    let mut xmin = vector3::default();
    let mut xmax = vector3::default();
    let mut ymin = vector3::default();
    let mut ymax = vector3::default();
    let mut zmin = vector3::default();
    let mut zmax = vector3::default();
    xmin.x = 1.0e8;
    ymin.y = 1.0e8;
    zmin.z = 1.0e8;
    xmax.x = -1.0e8;
    ymax.y = -1.0e8;
    zmax.z = -1.0e8;
    let mut i = 0;
    while i < n {
        let p = pts.offset(i as isize);
        if (*p).x < xmin.x {
            xmin = *p;
        }
        if (*p).x > xmax.x {
            xmax = *p;
        }
        if (*p).y < ymin.y {
            ymin = *p;
        }
        if (*p).y > ymax.y {
            ymax = *p;
        }
        if (*p).z < zmin.z {
            zmin = *p;
        }
        if (*p).z > zmax.z {
            zmax = *p;
        }
        i += 1;
    }
    let dx2 = len_sq3(sub3(xmax, xmin));
    let dy2 = len_sq3(sub3(ymax, ymin));
    let dz2 = len_sq3(sub3(zmax, zmin));
    let mut dia1 = xmin;
    let mut dia2 = xmax;
    let mut maxspan = dx2;
    if dy2 > maxspan {
        maxspan = dy2;
        dia1 = ymin;
        dia2 = ymax;
    }
    if dz2 > maxspan {
        dia1 = zmin;
        dia2 = zmax;
    }
    *center = add3(dia1, dia2);
    (*center).x *= 0.5;
    (*center).y *= 0.5;
    (*center).z *= 0.5;
    let mut rad_sq = len_sq3(sub3(dia2, *center));
    let mut rad = sqrtf(rad_sq);
    let mut i = 0;
    while i < n {
        let p = pts.offset(i as isize);
        let old_to_p_sq = len_sq3(sub3(*p, *center));
        if old_to_p_sq > rad_sq {
            let old_to_p = sqrtf(old_to_p_sq);
            rad = ((w(rad) + w(old_to_p)) * 0.5) as f32;
            rad_sq = rad * rad;
            let old_to_new = old_to_p - rad;
            (*center).x = ((w(rad) * w((*center).x) + w(old_to_new) * w((*p).x)) / w(old_to_p)) as f32;
            (*center).y = ((w(old_to_new) * w((*p).y) + w(rad) * w((*center).y)) / w(old_to_p)) as f32;
            (*center).z = ((w(rad) * w((*center).z) + w(old_to_new) * w((*p).z)) / w(old_to_p)) as f32;
        }
        i += 1;
    }
    *radius = rad;
}

/// c /= 3.0f (vector3::operator/=: times the float 1 / s).
#[inline(always)]
fn div3(c: vector3, s: f32) -> vector3 {
    let r = 1.0f32 / s;
    v3(c.x * r, c.y * r, c.z * r)
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_polygon_centroid(n: i32, verts: *const vector3, centroid: *mut vector3) -> f32 {
    count(C_POLYGON_CENTROID);
    let vtx = |i: i32| verts.offset(i as isize);
    *centroid = v3(0.0, 0.0, 0.0);
    let mut normal = vector3::default();
    perp(&mut normal, vtx(0), vtx(1), vtx(2));
    let mut area = (w(len3(normal)) * 0.5) as f32;
    let mut i = 2;
    while i < n - 1 {
        perp(&mut normal, vtx(0), vtx(i), vtx(i + 1));
        area = (w(area) + w(len3(normal)) * 0.5) as f32;
        i += 1;
    }
    perp(&mut normal, vtx(0), vtx(1), vtx(2));
    let mut a = (w(len3(normal)) * 0.5) as f32;
    let mut c = v3(0.0, 0.0, 0.0);
    for k in 0..3 {
        let p = *vtx(k);
        c = v3(c.x + p.x, c.y + p.y, c.z + p.z);
    }
    c = div3(c, 3.0);
    let t = scale3(c, a / area);
    (*centroid).x += t.x;
    (*centroid).y += t.y;
    (*centroid).z += t.z;
    let mut i = 2;
    while i < n - 1 {
        perp(&mut normal, vtx(0), vtx(i), vtx(i + 1));
        a = (w(len3(normal)) * 0.5) as f32;
        c = v3(0.0, 0.0, 0.0);
        for k in [0, i, i + 1] {
            let p = *vtx(k);
            c = v3(c.x + p.x, c.y + p.y, c.z + p.z);
        }
        c = div3(c, 3.0);
        let t = scale3(c, a / area);
        (*centroid).x += t.x;
        (*centroid).y += t.y;
        (*centroid).z += t.z;
        i += 1;
    }
    area
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_world_to_local(v: *mut vector3, origin: *const vector3, orient: *const matrix) {
    count(C_WORLD_TO_LOCAL);
    *v = sub3(*v, *origin);
    rotate(v, orient);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_local_to_world(v: *mut vector3, origin: *const vector3, orient: *const matrix) {
    count(C_LOCAL_TO_WORLD);
    *v = add3(unrotated(*v, &*orient), *origin);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_distance(a: *const vector2, b: *const vector2) -> f32 {
    count(C_V2_DISTANCE);
    len2(sub2(*b, *a))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_distance_squared(a: *const vector2, b: *const vector2) -> f32 {
    count(C_V2_DISTANCE_SQUARED);
    len_sq2(sub2(*b, *a))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_dist_sq_to_line(p: *const vector2, a: *const vector2, b: *const vector2) -> f32 {
    count(C_V2_DIST_SQ_TO_LINE);
    let ab = sub2(*b, *a);
    let ap = sub2(*p, *a);
    let d = ap.x * ab.x;
    let e = w(d) + w(ap.y) * w(ab.y);
    (w(len_sq2(ap)) - e * e / w(len_sq2(ab))) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_closest_point(p: *const vector2, a: *const vector2, b: *const vector2, out: *mut vector2) -> f32 {
    count(C_V2_CLOSEST_POINT);
    let ab = sub2(*b, *a);
    let ap = sub2(*p, *a);
    let mut t = ap.x * ab.x;
    t = ((w(t) + w(ap.y) * w(ab.y)) / w(len_sq2(ab))) as f32;
    t = if t > 0.0 { t } else { 0.0 };   // float_max
    t = if t < 1.0 { t } else { 1.0 };   // float_min
    let s = vector2 { x: t * ab.x, y: t * ab.y };
    let av = *a;
    *out = vector2 { x: av.x + s.x, y: av.y + s.y };
    len_sq2(sub2(*out, *p))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_v2_segment_circle(a: *const vector2, b: *const vector2, p: *const vector2, margin: f32, t: *mut f32) -> bool {
    count(C_V2_SEGMENT_CIRCLE);
    let d = sub2(*a, *p);
    let c = len_sq2(d);
    let r2 = margin * margin;
    if c <= r2 {
        *t = 0.0;
        return true;
    }
    let e = sub2(*b, *a);
    let e2 = len_sq2(e);
    let k = (w(d.x) * w(e.x) + w(d.y) * w(e.y)) as f32;
    let disc = (w(k) * w(k) - (w(c) - w(r2)) * w(e2)) as f32;
    if disc < 0.0 {
        return false;
    }
    let s = sqrtf(disc);
    let mut t1 = ((w(s) - w(k)) / w(e2)) as f32;
    let mut t2 = ((-w(k) - w(s)) / w(e2)) as f32;
    if t2 < t1 {
        core::mem::swap(&mut t1, &mut t2);
    }
    if t1 >= 0.0 && t1 <= 1.0 {
        *t = t1;
        return true;
    }
    if t2 >= 0.0 && t2 <= 1.0 {
        *t = t2;
        return true;
    }
    false
}

// ---- quaternion ----------------------------------------------------------------------------------------------------------

fn q_multiply(a: quaternion, q: quaternion) -> quaternion {
    let v1 = v3(a.x, a.y, a.z);
    let v2 = v3(q.x, q.y, q.z);
    let (w1, w2) = (a.w, q.w);
    let c = cross3(v1, v2);
    let v = add3(add3(scale3(v2, w1), scale3(v1, w2)), c);
    quaternion { x: v.x, y: v.y, z: v.z, w: (w(w1) * w(w2) - w(dot3(v1, v2))) as f32 }
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_multiply(s: *const quaternion, q: *const quaternion, out: *mut quaternion) {
    count(C_Q_MULTIPLY);
    *out = q_multiply(*s, *q);
}

/// D27204 (round 4 step 0): cquat::multiply's own scale, the float 1/16383 widened (0x3f10004000000000), as Sum.exe's
/// `fmul dword [0x581d78]`; the C++ writes `(float)CQUAT_TO_FLOAT` under MODERN_BUILD. The other cquat functions keep CQ.
const CQ_MULTIPLY: f64 = (1.0f64 / 16383.0) as f32 as f64;

fn cq_multiply(a: cquat, q: cquat) -> cquat {
    let v1 = v3((w(a.x as f32) * CQ_MULTIPLY) as f32, (w(a.y as f32) * CQ_MULTIPLY) as f32, (w(a.z as f32) * CQ_MULTIPLY) as f32);
    let v2 = v3((w(q.x as f32) * CQ_MULTIPLY) as f32, (w(q.y as f32) * CQ_MULTIPLY) as f32, (w(q.z as f32) * CQ_MULTIPLY) as f32);
    let w1 = (w(a.w as f32) * CQ_MULTIPLY) as f32;
    let w2 = (w(q.w as f32) * CQ_MULTIPLY) as f32;
    let c = cross3(v1, v2);
    let v = add3(add3(scale3(v2, w1), scale3(v1, w2)), c);
    // D27204: w1 * w2 rounded to a float (the original's spill before the dot call), the dot unrounded, summed z, y, x.
    let ww = (w(w1) * w(w2)) as f32;
    let dot = w(v1.z) * w(v2.z) + w(v1.y) * w(v2.y) + w(v1.x) * w(v2.x);
    cquat {
        // D27204: (short)(int) in the C++, the low 16 bits (the original's _ftol and word store).
        w: trunc16((w(ww) - dot) * 16383.0),
        x: trunc16(w(v.x) * 16383.0),
        y: trunc16(w(v.y) * 16383.0),
        z: trunc16(w(v.z) * 16383.0),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_multiply(s: *const cquat, q: *const cquat, out: *mut cquat) {
    count(C_CQ_MULTIPLY);
    *out = cq_multiply(*s, *q);
}

/// to_matrix's and to_matrix_b's rows, written in the C++'s order through `put` (row, column); the quaternion is
/// read from memory as the C++ reads it.
unsafe fn q_rows(q: *const quaternion, mut put: impl FnMut(usize, usize, f32)) {
    let (y, z) = ((*q).y, (*q).z);
    let yy2 = (w(y) * w(y) * 2.0) as f32;
    let zz2 = (w(z) * w(z) * 2.0) as f32;
    put(0, 0, ((1.0 - w(yy2)) - w(zz2)) as f32);
    let xy = (*q).x * (*q).y;
    let wz = (*q).w * (*q).z;
    put(0, 1, (w(xy) * 2.0 - w(wz) * 2.0) as f32);
    let wy = (*q).w * (*q).y;
    let xz = (*q).z * (*q).x;
    put(0, 2, ((w(xz) + w(wy)) * 2.0) as f32);
    put(1, 0, ((w(wz) + w(xy)) * 2.0) as f32);
    let x = (*q).x;
    let xx = (1.0 - w(x) * w(x) * 2.0) as f32;
    put(1, 1, xx - zz2);
    let yz = (*q).z * (*q).y;
    let wx = (*q).w * (*q).x;
    put(1, 2, (w(yz) * 2.0 - w(wx) * 2.0) as f32);
    put(2, 0, (w(xz) * 2.0 - w(wy) * 2.0) as f32);
    put(2, 1, ((w(wx) + w(yz)) * 2.0) as f32);
    put(2, 2, xx - yy2);
}

/// Writes a matrix43 (48 bytes: the rotation rows, the position zeroed) through the matrix pointer, as the C++.
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_to_matrix(s: *const quaternion, out: *mut matrix) {
    count(C_Q_TO_MATRIX);
    let m = out as *mut f32;
    q_rows(s, |r, c, v| *m.add(r * 3 + c) = v);
    *m.add(9) = 0.0;
    *m.add(10) = 0.0;
    *m.add(11) = 0.0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_to_matrix_b(s: *const quaternion, out: *mut matrix) {
    count(C_Q_TO_MATRIX_B);
    let m = out as *mut f32;
    q_rows(s, |r, c, v| *m.add(r * 3 + c) = v);
}

fn q_normalized(q: quaternion) -> quaternion {
    let k = sqrt_f64(1.0 / (w(q.x) * w(q.x) + w(q.y) * w(q.y) + w(q.z) * w(q.z) + w(q.w) * w(q.w))) as f32;
    quaternion { x: q.x * k, y: q.y * k, z: q.z * k, w: q.w * k }
}
fn q_conjugate(q: quaternion) -> quaternion {
    quaternion { x: -q.x, y: -q.y, z: -q.z, w: q.w }
}
unsafe fn q_log(q: quaternion) -> quaternion {
    let mut s = sqrt_f64(w(q.x) * w(q.x) + w(q.y) * w(q.y) + w(q.z) * w(q.z)) as f32;
    if s > 0.0 {
        s = atan2f(s, q.w) / s;
    }
    quaternion { x: q.x * s, y: q.y * s, z: q.z * s, w: 0.0 }
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_normalized(s: *const quaternion, out: *mut quaternion) {
    count(C_Q_NORMALIZED);
    *out = q_normalized(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_conjugate(s: *const quaternion, out: *mut quaternion) {
    count(C_Q_CONJUGATE);
    *out = q_conjugate(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_log(s: *const quaternion, out: *mut quaternion) {
    count(C_Q_LOG);
    *out = q_log(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_exp(s: *const quaternion, out: *mut quaternion) {
    count(C_Q_EXP);
    let q = *s;
    let mut k = sqrt_f64(w(q.x) * w(q.x) + w(q.y) * w(q.y) + w(q.z) * w(q.z)) as f32;
    let a = k;
    if a > 1.0e-10 {
        k = sinf(a) / a;
    } else {
        k = 1.0;
    }
    *out = quaternion { x: q.x * k, y: q.y * k, z: q.z * k, w: cosf(a) };
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_normalize(s: *mut quaternion) {
    count(C_Q_NORMALIZE);
    let q = *s;
    let k = sqrt_f64(1.0 / (w(q.x) * w(q.x) + w(q.y) * w(q.y) + w(q.z) * w(q.z) + w(q.w) * w(q.w))) as f32;
    (*s).x *= k;
    (*s).y *= k;
    (*s).z *= k;
    (*s).w *= k;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_negate_xyz(s: *mut quaternion) {
    count(C_Q_NEGATE_XYZ);
    (*s).x = -(*s).x;
    (*s).y = -(*s).y;
    (*s).z = -(*s).z;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_log_in_place(s: *mut quaternion) {
    count(C_Q_LOG_IN_PLACE);
    let q = *s;
    let mut k = sqrt_f64(w(q.x) * w(q.x) + w(q.y) * w(q.y) + w(q.z) * w(q.z)) as f32;
    if k > 0.0 {
        k = atan2f(k, q.w) / k;
    }
    (*s).x *= k;
    (*s).w = 0.0;
    (*s).y *= k;
    (*s).z *= k;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_exp_in_place(s: *mut quaternion) {
    count(C_Q_EXP_IN_PLACE);
    let q = *s;
    let a = sqrt_f64(w(q.x) * w(q.x) + w(q.y) * w(q.y) + w(q.z) * w(q.z)) as f32;
    let k = if a > 1.0e-10 { sinf(a) / a } else { 1.0 };
    (*s).x *= k;
    (*s).y *= k;
    (*s).z *= k;
    (*s).w = cosf(a);
}

// ---- cquat --------------------------------------------------------------------------------------------------------------

/// The scale of cquat::normalized / normalize: sqrt(16383^2 / |q|^2) with the 32-bit wrap-around sum and the
/// unsigned division of the 64-bit build.
unsafe fn cq_norm_scale(q: cquat) -> f32 {
    let (ix, iy, iz, iw) = (q.x as i32, q.y as i32, q.z as i32, q.w as i32);
    let true_sum = (ix * ix) as i64 + (iy * iy) as i64 + (iz * iz) as i64 + (iw * iw) as i64;
    if true_sum >= 1 << 31 {
        count(C_EV_CQ_SUM_WRAPPED);
    }
    let sum = (ix * ix).wrapping_add(iy * iy).wrapping_add(iz * iz).wrapping_add(iw * iw);
    let quot = udiv_fault((16383 * 16383) as u32, sum as u32);
    sqrtf(quot as i32 as f32)
}
unsafe fn cq_normalized(q: cquat) -> cquat {
    let s = cq_norm_scale(q);
    cquat {
        x: sat16(q.x as f64 * w(s)),
        y: sat16(q.y as f64 * w(s)),
        z: sat16(q.z as f64 * w(s)),
        w: sat16(q.w as f64 * w(s)),
    }
}
fn cq_conjugate(q: cquat) -> cquat {
    cquat { x: q.x.wrapping_neg(), y: q.y.wrapping_neg(), z: q.z.wrapping_neg(), w: q.w }
}
/// The scaled components' length (float), as log / exp compute it.
#[inline(always)]
fn cq_len(q: cquat) -> f32 {
    let sx = (w(q.x as f32) * CQ) as f32;
    let sy = (w(q.y as f32) * CQ) as f32;
    let sz = (w(q.z as f32) * CQ) as f32;
    sqrt_f64(w(sx) * w(sx) + w(sy) * w(sy) + w(sz) * w(sz)) as f32
}
/// log's scale: atan2(|v|, w / 16383) / |v| (the double atan2: its second argument is a double expression).
unsafe fn cq_log_scale(q: cquat) -> f32 {
    let mut s = cq_len(q);
    if s > 0.0 {
        s = atan2(w(s), q.w as f64 * CQ) as f32 / s;
    }
    s
}
unsafe fn cq_log(q: cquat) -> cquat {
    let s = cq_log_scale(q);
    cquat {
        x: trunc16(w(q.x as f32) * w(s)),
        y: trunc16(w(q.y as f32) * w(s)),
        z: trunc16(w(q.z as f32) * w(s)),
        w: 0,
    }
}
/// exp's scale and cos: (sin(a) / a or 1, cos(a)) for a = |v|.
unsafe fn cq_exp_parts(q: cquat) -> (f32, f32) {
    let a = cq_len(q);
    let s = if a > 1.0e-10 { sinf(a) / a } else { 1.0 };
    (s, cosf(a))
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_normalized(s: *const cquat, out: *mut cquat) {
    count(C_CQ_NORMALIZED);
    *out = cq_normalized(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_conjugate(s: *const cquat, out: *mut cquat) {
    count(C_CQ_CONJUGATE);
    *out = cq_conjugate(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_log(s: *const cquat, out: *mut cquat) {
    count(C_CQ_LOG);
    *out = cq_log(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_exp(s: *const cquat, out: *mut cquat) {
    count(C_CQ_EXP);
    let q = *s;
    let (k, c) = cq_exp_parts(q);
    *out = cquat {
        x: sat16(w(q.x as f32) * w(k)),
        y: sat16(w(q.y as f32) * w(k)),
        z: sat16(w(q.z as f32) * w(k)),
        w: sat16(w(c) * 16383.0),
    };
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_normalize(s: *mut cquat) {
    count(C_CQ_NORMALIZE);
    *s = cq_normalized(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_negate_xyz(s: *mut cquat) {
    count(C_CQ_NEGATE_XYZ);
    (*s).x = (*s).x.wrapping_neg();
    (*s).y = (*s).y.wrapping_neg();
    (*s).z = (*s).z.wrapping_neg();
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_log_in_place(s: *mut cquat) {
    count(C_CQ_LOG_IN_PLACE);
    *s = cq_log(*s);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_exp_in_place(s: *mut cquat) {
    count(C_CQ_EXP_IN_PLACE);
    let q = *s;
    let (k, c) = cq_exp_parts(q);
    *s = cquat {
        x: trunc16(w(q.x as f32) * w(k)),
        y: trunc16(w(q.y as f32) * w(k)),
        z: trunc16(w(q.z as f32) * w(k)),
        w: trunc16(w(c) * 16383.0),
    };
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_make_identity(s: *mut quaternion) {
    count(C_Q_MAKE_IDENTITY);
    (*s).w = 1.0;
    (*s).x = 0.0;
    (*s).y = 0.0;
    (*s).z = 0.0;
}

// ---- dot, slerp, squad -----------------------------------------------------------------------------------------------

fn q_dot(a: quaternion, b: quaternion) -> f32 {
    (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z) + w(a.w) * w(b.w)) as f32
}
fn cq_dot(a: cquat, b: cquat) -> f32 {
    let m = |p: i16, q: i16| (p as i32) * (q as i32);
    let sum = m(a.x, b.x).wrapping_add(m(a.y, b.y)).wrapping_add(m(a.z, b.z)).wrapping_add(m(a.w, b.w));
    (sum as f64 * CQ2) as f32
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_dot(a: *const quaternion, b: *const quaternion) -> f32 {
    count(C_Q_DOT);
    q_dot(*a, *b)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_dot(a: *const cquat, b: *const cquat) -> f32 {
    count(C_CQ_DOT);
    cq_dot(*a, *b)
}

/// t wrapped into 0..1 as the C++'s loops do (they never end for an infinite t or one of magnitude 2^24 or more,
/// on both sides).
#[inline(always)]
fn wrap_t(mut t: f32) -> f32 {
    while t < 0.0 {
        t += 1.0;
    }
    while t > 1.0 {
        t -= 1.0;
    }
    t
}

/// The slerp weights: (scale0, scale1, near-opposite?).
unsafe fn slerp_weights(cosom: f32, t: f32) -> (f32, f32, bool) {
    if 1.0 + w(cosom) > w(QUAT_EPSILON) {
        if 1.0 - w(cosom) <= w(QUAT_EPSILON) {
            (0.0, 1.0, false)
        } else {
            let omega = acosf(cosom);
            let sinom_inv = 1.0f32 / sinf(omega);
            let s0 = sin((1.0 - w(t)) * w(omega)) as f32 * sinom_inv;
            let s1 = sin(w(omega) * w(t)) as f32 * sinom_inv;
            (s0, s1, false)
        }
    } else {
        (sin((1.0 - w(t)) * w(QUAT_HALF_PI)) as f32, sin(w(t) * w(QUAT_HALF_PI)) as f32, true)
    }
}

unsafe fn q_slerp(out: *mut quaternion, a: *const quaternion, b: *const quaternion, t: f32) {
    let t = wrap_t(t);
    let diff = qsub(*a, *b);
    let d_diff = q_dot(diff, diff);
    let sum = qadd(*a, *b);
    let d_sum = q_dot(sum, sum);
    let q = if d_diff < d_sum { *b } else { qneg(*b) };
    let cosom = q_dot(*a, q);
    let (s0, s1, opposite) = slerp_weights(cosom, t);
    if !opposite {
        (*out).x = (w(s0) * w((*a).x) + w(q.x) * w(s1)) as f32;
        (*out).y = (w(s0) * w((*a).y) + w(q.y) * w(s1)) as f32;
        (*out).z = (w(s0) * w((*a).z) + w(q.z) * w(s1)) as f32;
        (*out).w = (w(s0) * w((*a).w) + w(q.w) * w(s1)) as f32;
    } else {
        (*out).x = (w(s0) * w((*a).x) - w(q.y) * w(s1)) as f32;
        (*out).y = (w(s0) * w((*a).y) + w(q.x) * w(s1)) as f32;
        (*out).z = (w(s0) * w((*a).z) - w(q.w) * w(s1)) as f32;
        (*out).w = (w(s0) * w((*a).w) + w(q.z) * w(s1)) as f32;
    }
    if (*out).w == 0.0 {
        (*out).w = QUAT_EPSILON;
    }
}

unsafe fn cq_slerp(out: *mut cquat, a: *const cquat, b: *const cquat, t: f32) {
    let t = wrap_t(t);
    let diff = cqsub(*a, *b);
    let d_diff = cq_dot(diff, diff);
    let sum = cqadd(*a, *b);
    let q = if cq_dot(sum, sum) > d_diff { *b } else { cqneg(*b) };
    let cosom = cq_dot(*a, q);
    let (s0, s1, opposite) = slerp_weights(cosom, t);
    let f = |v: i16| v as f64;
    if !opposite {
        (*out).x = trunc16(f((*a).x) * w(s0) + f(q.x) * w(s1));
        (*out).y = trunc16(f((*a).y) * w(s0) + f(q.y) * w(s1));
        (*out).z = trunc16(f((*a).z) * w(s0) + f(q.z) * w(s1));
        (*out).w = trunc16(f((*a).w) * w(s0) + f(q.w) * w(s1));
    } else {
        (*out).x = trunc16(f((*a).x) * w(s0) - f(q.y) * w(s1));
        (*out).y = trunc16(f((*a).y) * w(s0) + f(q.x) * w(s1));
        (*out).z = trunc16(f((*a).z) * w(s0) - f(q.w) * w(s1));
        (*out).w = trunc16(f((*a).w) * w(s0) + f(q.z) * w(s1));
    }
    if (*out).w == 0 {
        (*out).w = 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_slerp(out: *mut quaternion, a: *const quaternion, b: *const quaternion, t: f32) {
    count(C_Q_SLERP);
    q_slerp(out, a, b, t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_slerp(out: *mut cquat, a: *const cquat, b: *const cquat, t: f32) {
    count(C_CQ_SLERP);
    cq_slerp(out, a, b, t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_squad(out: *mut quaternion, p: *const quaternion, a: *const quaternion, b: *const quaternion,
                                       q: *const quaternion, t: f32) {
    count(C_Q_SQUAD);
    let mut pq = quaternion::default();
    let mut ab = quaternion::default();
    q_slerp(&mut pq, p, q, t);
    q_slerp(&mut ab, a, b, t);
    q_slerp(out, &pq, &ab, ((1.0 - w(t)) * w(t) * 2.0) as f32);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_squad(out: *mut quaternion, p: *const cquat, a: *const cquat, b: *const cquat, q: *const cquat,
                                        t: f32) {
    count(C_CQ_SQUAD);
    let mut pq = cquat::default();
    let mut ab = cquat::default();
    let mut r = cquat::default();
    cq_slerp(&mut pq, p, q, t);
    cq_slerp(&mut ab, a, b, t);
    cq_slerp(&mut r, &pq, &ab, ((1.0 - w(t)) * w(t) * 2.0) as f32);
    (*out).x = (r.x as f64 * CQ) as f32;
    (*out).y = (r.y as f64 * CQ) as f32;
    (*out).z = (r.z as f64 * CQ) as f32;
    if r.w == 0 {
        (*out).w = QUAT_EPSILON;
    } else {
        (*out).w = (r.w as f64 * CQ) as f32;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_q_log_of_delta(a: *const quaternion, b: *const quaternion, out: *mut quaternion) {
    count(C_Q_LOG_OF_DELTA);
    let r = q_conjugate(*a);
    let n = q_normalized(r);
    *out = q_log(q_multiply(n, *b));
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_log_of_delta(a: *const cquat, b: *const cquat, out: *mut cquat) {
    count(C_CQ_LOG_OF_DELTA);
    let r = cq_conjugate(*a);
    let n = cq_normalized(r);
    *out = cq_log(cq_multiply(n, *b));
}
#[no_mangle]
pub unsafe extern "C" fn rs_vq_cq_set(s: *mut cquat, q: *const quaternion) {
    count(C_CQ_SET);
    (*s).x = trunc16(w((*q).x) * 16383.0);
    (*s).y = trunc16(w((*q).y) * 16383.0);
    (*s).z = trunc16(w((*q).z) * 16383.0);
    (*s).w = trunc16(w((*q).w) * 16383.0);
}

#[cfg(test)]
#[path = "vecquat/tests.rs"]
mod tests;
