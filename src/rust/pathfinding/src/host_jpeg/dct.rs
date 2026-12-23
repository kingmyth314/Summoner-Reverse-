//! The forward DCT manager (jcdctmgr.c) and the three DCTs (jfdctint.c, jfdctfst.c, jfdctflt.c).
//!
//! The float path follows the arithmetic of the game's C library, which link-build.mjs compiles with
//! `-ffp-eval-method=double` (FLT_EVAL_METHOD 1): each C expression is evaluated in double and rounded to float only
//! where it is stored. So `z2 = 0.5411961f * tmp10 + z5` is one double product and sum and one rounding, and the
//! quantiser's `(int)(temp + 16384.5f)` adds in double (Observed in jcdctmgr.obj: mulss, cvtss2sd, addsd, cvttsd2si,
//! 2026-12-22). A single float add, subtract or multiply is the same either way (double has more than twice float's
//! precision), so those are written as f32 operations. Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::err::*;
use super::master::enc;
use super::mem::*;
use super::messages::*;
use super::types::*;
use core::ffi::c_int;

pub unsafe fn start_pass_fdctmgr(c: *mut Compress) {
    let e = enc(c);
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        let qtblno = (*p).quant_tbl_no;
        if qtblno < 0 || qtblno >= NUM_QUANT_TBLS as c_int || (*c).quant_tbl_ptrs[qtblno as usize].is_null() {
            errexit1(c, JERR_NO_QUANT_TABLE, qtblno);
        }
        let qtbl = (*c).quant_tbl_ptrs[qtblno as usize];
        let q = qtblno as usize;
        match (*c).dct_method {
            JDCT_ISLOW => {
                if (*e).divisors[q].is_null() {
                    (*e).divisors[q] = alloc_small(c, JPOOL_IMAGE, DCTSIZE2 * 4) as *mut i32;
                }
                let dtbl = (*e).divisors[q];
                for i in 0..DCTSIZE2 {
                    *dtbl.add(i) = ((*qtbl).quantval[i] as i32) << 3;
                }
            }
            JDCT_IFAST => {
                if (*e).divisors[q].is_null() {
                    (*e).divisors[q] = alloc_small(c, JPOOL_IMAGE, DCTSIZE2 * 4) as *mut i32;
                }
                let dtbl = (*e).divisors[q];
                for i in 0..DCTSIZE2 {
                    // DESCALE(MULTIPLY16V16(quantval, aanscales), CONST_BITS-3), CONST_BITS 14
                    *dtbl.add(i) = (((*qtbl).quantval[i] as i32).wrapping_mul(AANSCALES[i] as i32) + (1 << 10)) >> 11;
                }
            }
            JDCT_FLOAT => {
                if (*e).float_divisors[q].is_null() {
                    (*e).float_divisors[q] = alloc_small(c, JPOOL_IMAGE, DCTSIZE2 * 4) as *mut f32;
                }
                let fdtbl = (*e).float_divisors[q];
                let mut i = 0;
                for row in 0..DCTSIZE {
                    for col in 0..DCTSIZE {
                        *fdtbl.add(i) = (1.0 / ((*qtbl).quantval[i] as f64 * AANSCALEFACTOR[row] * AANSCALEFACTOR[col] * 8.0)) as f32;
                        i += 1;
                    }
                }
            }
            _ => errexit(c, JERR_NOT_COMPILED),
        }
    }
}

static AANSCALES: [i16; DCTSIZE2] = [
    16384, 22725, 21407, 19266, 16384, 12873, 8867, 4520, 22725, 31521, 29692, 26722, 22725, 17855, 12299, 6270, 21407, 29692, 27969,
    25172, 21407, 16819, 11585, 5906, 19266, 26722, 25172, 22654, 19266, 15137, 10426, 5315, 16384, 22725, 21407, 19266, 16384, 12873,
    8867, 4520, 12873, 17855, 16819, 15137, 12873, 10114, 6967, 3552, 8867, 12299, 11585, 10426, 8867, 6967, 4799, 2446, 4520, 6270,
    5906, 5315, 4520, 3552, 2446, 1247,
];
static AANSCALEFACTOR: [f64; DCTSIZE] = [1.0, 1.387039845, 1.306562965, 1.175875602, 1.0, 0.785694958, 0.541196100, 0.275899379];

/// fdct->forward_DCT: forward_DCT or forward_DCT_float, by the method chosen at jinit_forward_dct.
pub unsafe fn forward_dct(c: *mut Compress, compptr: *mut ComponentInfo, sample_data: JSampArray, coef_blocks: JBlockRow, start_row: JDimension, mut start_col: JDimension, num_blocks: JDimension) {
    let e = enc(c);
    let sample_data = sample_data.add(start_row as usize);
    let q = (*compptr).quant_tbl_no as usize;
    if (*e).do_dct == JDCT_FLOAT {
        let divisors = (*e).float_divisors[q];
        for bi in 0..num_blocks as usize {
            let mut ws = [0f32; DCTSIZE2];
            for r in 0..DCTSIZE {
                let elem = (*sample_data.add(r)).add(start_col as usize);
                for k in 0..DCTSIZE {
                    ws[r * DCTSIZE + k] = (*elem.add(k) as i32 - CENTERJSAMPLE) as f32;
                }
            }
            fdct_float(&mut ws);
            let out = &mut *coef_blocks.add(bi);
            for i in 0..DCTSIZE2 {
                let temp: f32 = ws[i] * *divisors.add(i);
                out[i] = ((temp as f64 + 16384.5) as i32).wrapping_sub(16384) as i16;
            }
            start_col += DCTSIZE as u32;
        }
    } else {
        let divisors = (*e).divisors[q];
        for bi in 0..num_blocks as usize {
            let mut ws = [0i32; DCTSIZE2];
            for r in 0..DCTSIZE {
                let elem = (*sample_data.add(r)).add(start_col as usize);
                for k in 0..DCTSIZE {
                    ws[r * DCTSIZE + k] = *elem.add(k) as i32 - CENTERJSAMPLE;
                }
            }
            if (*e).do_dct == JDCT_ISLOW {
                fdct_islow(&mut ws);
            } else {
                fdct_ifast(&mut ws);
            }
            let out = &mut *coef_blocks.add(bi);
            for i in 0..DCTSIZE2 {
                let qval = *divisors.add(i);
                let mut temp = ws[i];
                if temp < 0 {
                    temp = -temp;
                    temp += qval >> 1;
                    temp = if temp >= qval { temp / qval } else { 0 };
                    temp = -temp;
                } else {
                    temp += qval >> 1;
                    temp = if temp >= qval { temp / qval } else { 0 };
                }
                out[i] = temp as i16;
            }
            start_col += DCTSIZE as u32;
        }
    }
}

pub unsafe fn jinit_forward_dct(c: *mut Compress) {
    let e = enc(c);
    match (*c).dct_method {
        JDCT_ISLOW | JDCT_IFAST | JDCT_FLOAT => (*e).do_dct = (*c).dct_method,
        _ => errexit(c, JERR_NOT_COMPILED),
    }
    for i in 0..NUM_QUANT_TBLS {
        (*e).divisors[i] = core::ptr::null_mut();
        (*e).float_divisors[i] = core::ptr::null_mut();
    }
}

// ---- jfdctflt.c ----------------------------------------------------------------------------------------------------------
const F0_382683433: f32 = 0.382683433;
const F0_541196100: f32 = 0.541196100;
const F0_707106781: f32 = 0.707106781;
const F1_306562965: f32 = 1.306562965;

#[inline(always)]
fn d(x: f32) -> f64 {
    x as f64
}

#[inline(always)]
fn float_pass(data: &mut [f32; DCTSIZE2], base: usize, step: usize) {
    let at = |k: usize| base + k * step;
    let tmp0 = data[at(0)] + data[at(7)];
    let tmp7 = data[at(0)] - data[at(7)];
    let tmp1 = data[at(1)] + data[at(6)];
    let tmp6 = data[at(1)] - data[at(6)];
    let tmp2 = data[at(2)] + data[at(5)];
    let tmp5 = data[at(2)] - data[at(5)];
    let tmp3 = data[at(3)] + data[at(4)];
    let tmp4 = data[at(3)] - data[at(4)];
    // even part
    let tmp10 = tmp0 + tmp3;
    let tmp13 = tmp0 - tmp3;
    let tmp11 = tmp1 + tmp2;
    let tmp12 = tmp1 - tmp2;
    data[at(0)] = tmp10 + tmp11;
    data[at(4)] = tmp10 - tmp11;
    let z1 = ((d(tmp12) + d(tmp13)) * d(F0_707106781)) as f32;
    data[at(2)] = tmp13 + z1;
    data[at(6)] = tmp13 - z1;
    // odd part
    let tmp10 = tmp4 + tmp5;
    let tmp11 = tmp5 + tmp6;
    let tmp12 = tmp6 + tmp7;
    let z5 = ((d(tmp10) - d(tmp12)) * d(F0_382683433)) as f32;
    let z2 = (d(F0_541196100) * d(tmp10) + d(z5)) as f32;
    let z4 = (d(F1_306562965) * d(tmp12) + d(z5)) as f32;
    let z3 = tmp11 * F0_707106781;
    let z11 = tmp7 + z3;
    let z13 = tmp7 - z3;
    data[at(5)] = z13 + z2;
    data[at(3)] = z13 - z2;
    data[at(1)] = z11 + z4;
    data[at(7)] = z11 - z4;
}

pub fn fdct_float(data: &mut [f32; DCTSIZE2]) {
    for row in 0..DCTSIZE {
        float_pass(data, row * DCTSIZE, 1);
    }
    for col in 0..DCTSIZE {
        float_pass(data, col, DCTSIZE);
    }
}

// ---- jfdctfst.c (CONST_BITS 8, DESCALE without rounding) -----------------------------------------------------------------
const FIX_0_382683433_8: i32 = 98;
const FIX_0_541196100_8: i32 = 139;
const FIX_0_707106781_8: i32 = 181;
const FIX_1_306562965_8: i32 = 334;

#[inline(always)]
fn mul8(var: i32, k: i32) -> i32 {
    var.wrapping_mul(k) >> 8
}

#[inline(always)]
fn ifast_pass(data: &mut [i32; DCTSIZE2], base: usize, step: usize) {
    let at = |k: usize| base + k * step;
    let tmp0 = data[at(0)] + data[at(7)];
    let tmp7 = data[at(0)] - data[at(7)];
    let tmp1 = data[at(1)] + data[at(6)];
    let tmp6 = data[at(1)] - data[at(6)];
    let tmp2 = data[at(2)] + data[at(5)];
    let tmp5 = data[at(2)] - data[at(5)];
    let tmp3 = data[at(3)] + data[at(4)];
    let tmp4 = data[at(3)] - data[at(4)];
    let tmp10 = tmp0 + tmp3;
    let tmp13 = tmp0 - tmp3;
    let tmp11 = tmp1 + tmp2;
    let tmp12 = tmp1 - tmp2;
    data[at(0)] = tmp10 + tmp11;
    data[at(4)] = tmp10 - tmp11;
    let z1 = mul8(tmp12 + tmp13, FIX_0_707106781_8);
    data[at(2)] = tmp13 + z1;
    data[at(6)] = tmp13 - z1;
    let tmp10 = tmp4 + tmp5;
    let tmp11 = tmp5 + tmp6;
    let tmp12 = tmp6 + tmp7;
    let z5 = mul8(tmp10 - tmp12, FIX_0_382683433_8);
    let z2 = mul8(tmp10, FIX_0_541196100_8) + z5;
    let z4 = mul8(tmp12, FIX_1_306562965_8) + z5;
    let z3 = mul8(tmp11, FIX_0_707106781_8);
    let z11 = tmp7 + z3;
    let z13 = tmp7 - z3;
    data[at(5)] = z13 + z2;
    data[at(3)] = z13 - z2;
    data[at(1)] = z11 + z4;
    data[at(7)] = z11 - z4;
}

pub fn fdct_ifast(data: &mut [i32; DCTSIZE2]) {
    for row in 0..DCTSIZE {
        ifast_pass(data, row * DCTSIZE, 1);
    }
    for col in 0..DCTSIZE {
        ifast_pass(data, col, DCTSIZE);
    }
}

// ---- jfdctint.c (CONST_BITS 13, PASS1_BITS 2) ----------------------------------------------------------------------------
const CONST_BITS: i32 = 13;
const PASS1_BITS: i32 = 2;
const FIX_0_298631336: i32 = 2446;
const FIX_0_390180644: i32 = 3196;
const FIX_0_541196100: i32 = 4433;
const FIX_0_765366865: i32 = 6270;
const FIX_0_899976223: i32 = 7373;
const FIX_1_175875602: i32 = 9633;
const FIX_1_501321110: i32 = 12299;
const FIX_1_847759065: i32 = 15137;
const FIX_1_961570560: i32 = 16069;
const FIX_2_053119869: i32 = 16819;
const FIX_2_562915447: i32 = 20995;
const FIX_3_072711026: i32 = 25172;

#[inline(always)]
fn descale(x: i32, n: i32) -> i32 {
    x.wrapping_add(1 << (n - 1)) >> n
}

#[inline(always)]
fn islow_pass(data: &mut [i32; DCTSIZE2], base: usize, step: usize, first: bool) {
    let at = |k: usize| base + k * step;
    let tmp0 = data[at(0)] + data[at(7)];
    let tmp7 = data[at(0)] - data[at(7)];
    let tmp1 = data[at(1)] + data[at(6)];
    let tmp6 = data[at(1)] - data[at(6)];
    let tmp2 = data[at(2)] + data[at(5)];
    let tmp5 = data[at(2)] - data[at(5)];
    let tmp3 = data[at(3)] + data[at(4)];
    let tmp4 = data[at(3)] - data[at(4)];
    let tmp10 = tmp0 + tmp3;
    let tmp13 = tmp0 - tmp3;
    let tmp11 = tmp1 + tmp2;
    let tmp12 = tmp1 - tmp2;
    let sh = if first { CONST_BITS - PASS1_BITS } else { CONST_BITS + PASS1_BITS };
    if first {
        data[at(0)] = (tmp10 + tmp11) << PASS1_BITS;
        data[at(4)] = (tmp10 - tmp11) << PASS1_BITS;
    } else {
        data[at(0)] = descale(tmp10 + tmp11, PASS1_BITS);
        data[at(4)] = descale(tmp10 - tmp11, PASS1_BITS);
    }
    let z1 = (tmp12 + tmp13).wrapping_mul(FIX_0_541196100);
    data[at(2)] = descale(z1.wrapping_add(tmp13.wrapping_mul(FIX_0_765366865)), sh);
    data[at(6)] = descale(z1.wrapping_add(tmp12.wrapping_mul(-FIX_1_847759065)), sh);
    let z1 = tmp4 + tmp7;
    let z2 = tmp5 + tmp6;
    let z3 = tmp4 + tmp6;
    let z4 = tmp5 + tmp7;
    let z5 = (z3 + z4).wrapping_mul(FIX_1_175875602);
    let tmp4 = tmp4.wrapping_mul(FIX_0_298631336);
    let tmp5 = tmp5.wrapping_mul(FIX_2_053119869);
    let tmp6 = tmp6.wrapping_mul(FIX_3_072711026);
    let tmp7 = tmp7.wrapping_mul(FIX_1_501321110);
    let z1 = z1.wrapping_mul(-FIX_0_899976223);
    let z2 = z2.wrapping_mul(-FIX_2_562915447);
    let z3 = z3.wrapping_mul(-FIX_1_961570560).wrapping_add(z5);
    let z4 = z4.wrapping_mul(-FIX_0_390180644).wrapping_add(z5);
    data[at(7)] = descale(tmp4.wrapping_add(z1).wrapping_add(z3), sh);
    data[at(5)] = descale(tmp5.wrapping_add(z2).wrapping_add(z4), sh);
    data[at(3)] = descale(tmp6.wrapping_add(z2).wrapping_add(z3), sh);
    data[at(1)] = descale(tmp7.wrapping_add(z1).wrapping_add(z4), sh);
}

pub fn fdct_islow(data: &mut [i32; DCTSIZE2]) {
    for row in 0..DCTSIZE {
        islow_pass(data, row * DCTSIZE, 1, true);
    }
    for col in 0..DCTSIZE {
        islow_pass(data, col, DCTSIZE, false);
    }
}
