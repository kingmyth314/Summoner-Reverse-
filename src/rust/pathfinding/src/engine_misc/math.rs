//! The small maths units of engine_misc: floatmath (frand, frand_range, atan2_fast, cross_2d), perlin (init, the two
//! normalisers, noise3), bezier (the Bezier curve and the Catmull-Rom spline), BitArray (get, free) and lfsr_cipher.
use super::*;

// ---- floatmath (vsdk/unnamed_floatmath_0x542500.cpp) -----------------------------------------------------------------

/// rand() * (1 / 32768), the int converted to double (cvtsi2sd), rounded to float.
#[inline(always)]
pub(crate) unsafe fn frand_body() -> f32 {
    (rand() as f64 * (1.0 / 32768.0)) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_frand() -> f32 {
    cnt(C_FRAND);
    frand_body()
}
#[inline(always)]
pub(crate) unsafe fn frand_range_body(lo: f32, hi: f32) -> f32 {
    let f = frand_body();
    (w(f) * (w(hi) - w(lo)) + w(lo)) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_frand_range(lo: f32, hi: f32) -> f32 {
    cnt(C_FRAND_RANGE);
    frand_range_body(lo, hi)
}
/// atan of the unrounded double quotient; the pi added in float.
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_atan2_fast(y: f32, x: f32) -> f32 {
    cnt(C_ATAN2_FAST);
    if x == 0.0 {
        if y == 0.0 {
            return 0.0;
        }
        if y > 0.0 {
            return 1.5707964;
        }
        return -1.5707964;
    }
    let mut a = atan(w(y) / w(x)) as f32;
    if x < 0.0 {
        a += 3.1415927;
    }
    a
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_cross_2d(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    cnt(C_CROSS_2D);
    (w(ax) * w(by) - w(ay) * w(bx)) as f32
}

// ---- perlin (vsdk/unnamed_perlin_0x546d00.cpp) -------------------------------------------------------------------------
const PB: usize = 0x100;
const PBM: i32 = 0xff;
const PN: f32 = 4096.0;
extern "C" {
    static mut perlin_needs_init: i32;
    static mut perlin_perm: [i32; PB + PB + 2];
    static mut perlin_g1: [f32; PB + PB + 2];
    static mut perlin_g2: [[f32; 2]; PB + PB + 2];
    static mut perlin_g3: [[f32; 3]; PB + PB + 2];
}

/// ((rand() % 512) - 256) / 256 in float.
#[inline(always)]
unsafe fn perlin_rand_unit() -> f32 {
    let r = rand();
    ((r % (PB as i32 + PB as i32)) - PB as i32) as f32 * (1.0 / 256.0)
}
#[inline(always)]
pub(crate) unsafe fn normalize2(v: *mut f32) {
    let a = *v;
    let b = *v.add(1);
    let s = crate::glue::sqrt_f64(w(a) * w(a) + w(b) * w(b)) as f32;
    *v = a / s;
    *v.add(1) = b / s;
}
#[inline(always)]
pub(crate) unsafe fn normalize3(v: *mut f32) {
    let a = *v;
    let b = *v.add(1);
    let c = *v.add(2);
    let s = crate::glue::sqrt_f64(w(a) * w(a) + w(b) * w(b) + w(c) * w(c)) as f32;
    *v = a / s;
    *v.add(1) = b / s;
    *v.add(2) = c / s;
}
pub(crate) unsafe fn perlin_init_body() {
    let perm = core::ptr::addr_of_mut!(perlin_perm) as *mut i32;
    let g1 = core::ptr::addr_of_mut!(perlin_g1) as *mut f32;
    let g2 = core::ptr::addr_of_mut!(perlin_g2) as *mut f32;
    let g3 = core::ptr::addr_of_mut!(perlin_g3) as *mut f32;
    let mut i = 0usize;
    while i < PB {
        *perm.add(i) = i as i32;
        *g1.add(i) = perlin_rand_unit();
        *g2.add(i * 2) = perlin_rand_unit();
        *g2.add(i * 2 + 1) = perlin_rand_unit();
        cnt(C_PERLIN_NORMALIZE2);
        normalize2(g2.add(i * 2));
        *g3.add(i * 3) = perlin_rand_unit();
        *g3.add(i * 3 + 1) = perlin_rand_unit();
        *g3.add(i * 3 + 2) = perlin_rand_unit();
        cnt(C_PERLIN_NORMALIZE3);
        normalize3(g3.add(i * 3));
        i += 1;
    }
    // while (--i): i = 255 .. 1
    let mut i = PB - 1;
    while i != 0 {
        let k = *perm.add(i);
        let j = (rand() % PB as i32) as isize;
        *perm.add(i) = *perm.offset(j);
        *perm.offset(j) = k;
        i -= 1;
    }
    for i in 0..PB + 2 {
        *perm.add(PB + i) = *perm.add(i);
        *g1.add(PB + i) = *g1.add(i);
        for j in 0..2 {
            *g2.add((PB + i) * 2 + j) = *g2.add(i * 2 + j);
        }
        for j in 0..3 {
            *g3.add((PB + i) * 3 + j) = *g3.add(i * 3 + j);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_perlin_init() {
    cnt(C_PERLIN_INIT);
    perlin_init_body();
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_perlin_normalize2(v: *mut f32) {
    cnt(C_PERLIN_NORMALIZE2);
    normalize2(v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_perlin_normalize3(v: *mut f32) {
    cnt(C_PERLIN_NORMALIZE3);
    normalize3(v);
}

/// PERLIN_SETUP: t = x + N (float), b0 = (int)t & BM, b1 = (b0 + 1) & BM, r0 = t - (float)(int)t, r1 = r0 - 1.
#[inline(always)]
fn setup(x: f32) -> (i32, i32, f32, f32) {
    let t = x + PN;
    let it = crate::glue::cvtt(t as f64);
    let b0 = it & PBM;
    let b1 = (b0 + 1) & PBM;
    let r0 = t - it as f32;
    let r1 = r0 - 1.0;
    (b0, b1, r0, r1)
}
/// t * t * (3 - 2t) in double, rounded to float.
#[inline(always)]
fn s_curve(t: f32) -> f32 {
    (w(t) * w(t) * (3.0 - 2.0 * w(t))) as f32
}
#[inline(always)]
fn lerp(t: f32, a: f32, b: f32) -> f32 {
    (w(a) + w(t) * (w(b) - w(a))) as f32
}
#[inline(always)]
unsafe fn at3(q: *const f32, rx: f32, ry: f32, rz: f32) -> f32 {
    (w(rx) * w(*q) + w(ry) * w(*q.add(1)) + w(rz) * w(*q.add(2))) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_perlin_noise3(vec: *const V3) -> f32 {
    cnt(C_PERLIN_NOISE3);
    if perlin_needs_init != 0 {
        perlin_needs_init = 0;
        cnt(C_PERLIN_INIT);
        perlin_init_body();
    }
    let vec = *vec;
    let perm = core::ptr::addr_of!(perlin_perm) as *const i32;
    let g3 = core::ptr::addr_of!(perlin_g3) as *const f32;
    let (bx0, bx1, rx0, rx1) = setup(vec.x);
    let (by0, by1, ry0, ry1) = setup(vec.y);
    let (bz0, bz1, rz0, rz1) = setup(vec.z);
    let i = *perm.offset(bx0 as isize);
    let j = *perm.offset(bx1 as isize);
    let b00 = *perm.offset((i + by0) as isize);
    let b10 = *perm.offset((j + by0) as isize);
    let b01 = *perm.offset((i + by1) as isize);
    let b11 = *perm.offset((j + by1) as isize);
    let t = s_curve(rx0);
    let sy = s_curve(ry0);
    let sz = s_curve(rz0);
    let g = |k: i32| g3.offset(k as isize * 3);
    let u = at3(g(b00 + bz0), rx0, ry0, rz0);
    let v = at3(g(b10 + bz0), rx1, ry0, rz0);
    let a = lerp(t, u, v);
    let u = at3(g(b01 + bz0), rx0, ry1, rz0);
    let v = at3(g(b11 + bz0), rx1, ry1, rz0);
    let b = lerp(t, u, v);
    let c = lerp(sy, a, b);
    let u = at3(g(b00 + bz1), rx0, ry0, rz1);
    let v = at3(g(b10 + bz1), rx1, ry0, rz1);
    let a = lerp(t, u, v);
    let u = at3(g(b01 + bz1), rx0, ry1, rz1);
    let v = at3(g(b11 + bz1), rx1, ry1, rz1);
    let b = lerp(t, u, v);
    let d = lerp(sy, a, b);
    lerp(sz, c, d)
}

// ---- bezier (vsdk/unnamed_bezier_0x558a30.cpp) -----------------------------------------------------------------------
pub const BEZIER_MAX_POINTS: usize = 20;
pub const SPLINE_MAX_POINTS: usize = 20;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bezier {
    pub points: [V3; BEZIER_MAX_POINTS],
    pub count: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spline {
    pub points: [V3; SPLINE_MAX_POINTS + 2],
    pub num_points: i32,
}
const _: () = assert!(size_of::<Bezier>() == 0xf4 && size_of::<Spline>() == 0x10c && offset_of!(Spline, num_points) == 0x108);

#[inline(always)]
fn factorial_body(n: i32) -> i32 {
    let mut r: i32 = 1;
    let mut i = 1;
    while i <= n {
        r = r.wrapping_mul(i);
        i += 1;
    }
    r
}
#[no_mangle]
pub extern "C" fn rs_engine_misc_factorial(n: i32) -> i32 {
    unsafe { cnt(C_FACTORIAL) };
    factorial_body(n)
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_bezier_set_points(s: *mut Bezier, n: i32, pts: *const *const V3) {
    cnt(C_BEZIER_SET_POINTS);
    let p = s as *mut V3;
    (*s).count = n;
    let mut i = 0;
    while i < n {
        let q = *pts.offset(i as isize);
        if !q.is_null() {
            *p.offset(i as isize) = *q;
        }
        i += 1;
    }
}
#[inline(always)]
unsafe fn blend_body(i: i32, n: i32, t: f32) -> f32 {
    cnt(C_FACTORIAL);
    let fnn = factorial_body(n);
    cnt(C_FACTORIAL);
    let fni = factorial_body(n.wrapping_sub(i));
    cnt(C_FACTORIAL);
    let fi = factorial_body(i);
    let coef = fnn as f32 / fni.wrapping_mul(fi) as f32;
    let a = pow(1.0 - w(t), n.wrapping_sub(i) as f64) as f32;
    let b = pow(w(t), i as f64) as f32;
    (w(coef) * w(a) * w(b)) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_bezier_blend(_s: *mut Bezier, i: i32, n: i32, t: f32) -> f32 {
    cnt(C_BEZIER_BLEND);
    blend_body(i, n, t)
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_bezier_eval(s: *mut Bezier, out: *mut V3, t: f32) {
    cnt(C_BEZIER_EVAL);
    if out.is_null() {
        return;
    }
    (*out).x = 0.0;
    (*out).y = 0.0;
    (*out).z = 0.0;
    let p = s as *const V3;
    let mut i = 0;
    while i < (*s).count {
        cnt(C_BEZIER_BLEND);
        let b = blend_body(i, (*s).count.wrapping_sub(1), t);
        let q = *p.offset(i as isize);
        (*out).x = (w((*out).x) + w(b) * w(q.x)) as f32;
        (*out).y = (w((*out).y) + w(b) * w(q.y)) as f32;
        (*out).z = (w((*out).z) + w(b) * w(q.z)) as f32;
        i += 1;
    }
}
pub(crate) unsafe fn spline_set_points_body(s: *mut Spline, n: i32, pts: *const V3) {
    let p = s as *mut V3;
    if n > SPLINE_MAX_POINTS as i32 {
        (*s).num_points = 0;
        return;
    }
    (*s).num_points = n;
    let mut i = 0;
    while i < n {
        *p.offset(i as isize + 1) = *pts.offset(i as isize);
        i += 1;
    }
    let p1 = *p.add(1);
    let p2 = *p.add(2);
    *p = add(p1, scale(sub(p1, p2), 0.1));
    let np = (*s).num_points as isize;
    let pn = *p.offset(np);
    let pm = *p.offset(np - 1);
    *p.offset(np + 1) = add(pn, scale(sub(pn, pm), 0.1));
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_spline_set_points(s: *mut Spline, n: i32, pts: *const V3) {
    cnt(C_SPLINE_SET_POINTS);
    spline_set_points_body(s, n, pts);
}
pub(crate) unsafe fn spline_eval_body(s: *mut Spline, out: *mut V3, t: f32) {
    let pts = s as *const V3;
    let np = (*s).num_points;
    if np <= 0 {
        *out = V3::default(); // vector3_zero
        return;
    }
    if crate::glue::cvtt(t as f64) >= np {
        *out = *pts.offset(np as isize);
        return;
    }
    let fl = floorf(t);
    let mut i = crate::glue::cvtt(fl as f64);
    let u = t - i as f32;
    i += 1;
    let u2 = u * u;
    let u3 = u2 * u;
    let b0 = ((-0.5 * w(u3)) + w(u2) - 0.5 * w(u)) as f32;
    let b1 = ((1.5 * w(u3)) + (-2.5 * w(u2)) + 1.0) as f32;
    let b2 = ((-1.5 * w(u3)) + (w(u2) + w(u2)) + 0.5 * w(u)) as f32;
    let b3 = (0.5 * w(u3) - 0.5 * w(u2)) as f32;
    let p = pts.offset(i as isize);
    let pm1 = *p.offset(-1);
    let p0 = *p;
    let p1 = *p.offset(1);
    let p2 = *p.offset(2);
    (*out).x = (w(b3) * w(p2.x) + w(b2) * w(p1.x) + w(b0) * w(pm1.x) + w(b1) * w(p0.x)) as f32;
    (*out).y = (w(b3) * w(p2.y) + w(b2) * w(p1.y) + w(b1) * w(p0.y) + w(b0) * w(pm1.y)) as f32;
    (*out).z = (w(b3) * w(p2.z) + w(b2) * w(p1.z) + w(b1) * w(p0.z) + w(b0) * w(pm1.z)) as f32;
}
extern "C" {
    fn floorf(x: f32) -> f32;
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_spline_eval(s: *mut Spline, out: *mut V3, t: f32) {
    cnt(C_SPLINE_EVAL);
    spline_eval_body(s, out, t);
}

// ---- BitArray (vsdk/unnamed_bitarray_0x55bd80.cpp) -------------------------------------------------------------------
#[repr(C)]
pub struct BitArray {
    pub data: u32, // PTR32
    pub num_bytes: u32,
    pub owned: u8,
    pub _pad: [u8; 3],
}
const _: () = assert!(size_of::<BitArray>() == 0xc);
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_bitarray_get(s: *mut BitArray, bit: i32) -> i32 {
    cnt(C_BITARRAY_GET);
    let d = p32::<u8>((*s).data);
    ((*d.offset((bit >> 3) as isize) as i32 & (1 << (bit & 7))) != 0) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_bitarray_free(s: *mut BitArray) {
    cnt(C_BITARRAY_FREE);
    if (*s).data != 0 && (*s).owned != 0 {
        engine_misc_cb_operator_delete(p32::<u8>((*s).data));
        (*s).data = 0;
    }
}

// ---- lfsr_cipher (vsdk/unnamed_lfsr_0x559db0.cpp) --------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_lfsr_set_key(regs: *mut u32, key: *const u32) {
    cnt(C_LFSR_SET_KEY);
    *regs = *key;
    if *regs == 0 {
        *regs = 0x891e7682;
    }
    *regs.add(1) = *key.add(1);
    if *regs.add(1) == 0 {
        *regs.add(1) = 0x6c485f72;
    }
    *regs.add(2) = *key.add(2);
    if *regs.add(2) == 0 {
        *regs.add(2) = 0x5bd48e3a;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_lfsr_get_key(regs: *mut u32, key: *mut u32) {
    cnt(C_LFSR_GET_KEY);
    *key = *regs;
    *key.add(1) = *regs.add(1);
    *key.add(2) = *regs.add(2);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_lfsr_crypt(regs: *mut u32, buf: *mut u8, len: i32) {
    cnt(C_LFSR_CRYPT);
    let mut r0 = *regs;
    let mut r1 = *regs.add(1);
    let mut r2 = *regs.add(2);
    let mut key: u8 = 0;
    let mut n: isize = 0;
    let mut left = len;
    while left != 0 {
        left = left.wrapping_sub(1);
        for _ in 0..8 {
            let mut bit = 0u8;
            if r0 & 1 != 0 {
                r0 = (r0 ^ (0x80000062u32 >> 1)) | 0x80000000;
                if r1 & 1 != 0 {
                    r1 = (r1 ^ (0x40000020u32 >> 1)) | 0x40000000;
                    bit = 1;
                } else {
                    r1 = ((r1 as i32) >> 1) as u32;
                }
            } else {
                r0 = ((r0 as i32) >> 1) as u32;
                if r2 & 1 != 0 {
                    r2 = (r2 ^ (0x10000002u32 >> 1)) | 0x10000000;
                    bit = 1;
                } else {
                    r2 = ((r2 as i32) >> 1) as u32;
                }
            }
            key = (key << 1) | bit;
        }
        *buf.offset(n) ^= key;
        n += 1;
    }
    *regs = r0;
    *regs.add(1) = r1;
    *regs.add(2) = r2;
}
