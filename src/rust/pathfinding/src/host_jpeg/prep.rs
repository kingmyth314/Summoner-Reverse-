//! The input side: colour conversion (jccolor.c), downsampling with and without smoothing (jcsample.c), the
//! preprocessing controller with its context rows (jcprepct.c) and the main buffer controller (jcmainct.c, the
//! pass-through form, the only one compression builds). Sample arrays are row-pointer arrays, as in the C, so the
//! context buffer's wrap-around rows alias the same memory.
//! Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::err::*;
use super::master::enc;
use super::mem::*;
use super::messages::*;
use super::types::*;
use core::ffi::c_int;

// ---- jccolor.c -----------------------------------------------------------------------------------------------------------
const SCALEBITS: i32 = 16;
const CBCR_OFFSET: i32 = CENTERJSAMPLE << SCALEBITS;
const ONE_HALF: i32 = 1 << (SCALEBITS - 1);
const R_Y_OFF: usize = 0;
const G_Y_OFF: usize = 256;
const B_Y_OFF: usize = 2 * 256;
const R_CB_OFF: usize = 3 * 256;
const G_CB_OFF: usize = 4 * 256;
const B_CB_OFF: usize = 5 * 256;
const R_CR_OFF: usize = B_CB_OFF;
const G_CR_OFF: usize = 6 * 256;
const B_CR_OFF: usize = 7 * 256;
const TABLE_SIZE: usize = 8 * 256;

#[inline]
fn fix(x: f64) -> i32 {
    (x * (1i32 << SCALEBITS) as f64 + 0.5) as i32
}

unsafe fn rgb_ycc_start(c: *mut Compress) {
    let tab = alloc_small(c, JPOOL_IMAGE, TABLE_SIZE * 4) as *mut i32;
    (*enc(c)).rgb_ycc_tab = tab;
    for i in 0..=MAXJSAMPLE {
        let u = i as usize;
        *tab.add(u + R_Y_OFF) = fix(0.29900).wrapping_mul(i);
        *tab.add(u + G_Y_OFF) = fix(0.58700).wrapping_mul(i);
        *tab.add(u + B_Y_OFF) = fix(0.11400).wrapping_mul(i) + ONE_HALF;
        *tab.add(u + R_CB_OFF) = (-fix(0.16874)).wrapping_mul(i);
        *tab.add(u + G_CB_OFF) = (-fix(0.33126)).wrapping_mul(i);
        *tab.add(u + B_CB_OFF) = fix(0.50000).wrapping_mul(i) + CBCR_OFFSET + ONE_HALF - 1;
        *tab.add(u + G_CR_OFF) = (-fix(0.41869)).wrapping_mul(i);
        *tab.add(u + B_CR_OFF) = (-fix(0.08131)).wrapping_mul(i);
    }
}

pub unsafe fn color_start_pass(c: *mut Compress) {
    if (*enc(c)).cc_start == 1 {
        rgb_ycc_start(c);
    }
}

unsafe fn color_convert(c: *mut Compress, mut input_buf: JSampArray, output_buf: *mut JSampArray, mut output_row: JDimension, mut num_rows: c_int) {
    let e = enc(c);
    let ctab = (*e).rgb_ycc_tab;
    let num_cols = (*c).image_width as usize;
    let t = |o: usize| -> i32 { *ctab.add(o) };
    match (*e).cc_convert {
        1 | 3 => {
            let four = (*e).cc_convert == 3;
            while num_rows > 0 {
                num_rows -= 1;
                let mut inptr = *input_buf;
                input_buf = input_buf.add(1);
                let o0 = *(*output_buf.add(0)).add(output_row as usize);
                let o1 = *(*output_buf.add(1)).add(output_row as usize);
                let o2 = *(*output_buf.add(2)).add(output_row as usize);
                let o3 = if four { *(*output_buf.add(3)).add(output_row as usize) } else { core::ptr::null_mut() };
                output_row += 1;
                for col in 0..num_cols {
                    let (r, g, b);
                    if four {
                        r = (MAXJSAMPLE - *inptr as i32) as usize;
                        g = (MAXJSAMPLE - *inptr.add(1) as i32) as usize;
                        b = (MAXJSAMPLE - *inptr.add(2) as i32) as usize;
                        *o3.add(col) = *inptr.add(3);
                        inptr = inptr.add(4);
                    } else {
                        r = *inptr as usize;
                        g = *inptr.add(1) as usize;
                        b = *inptr.add(2) as usize;
                        inptr = inptr.add(3);
                    }
                    *o0.add(col) = ((t(r + R_Y_OFF) + t(g + G_Y_OFF) + t(b + B_Y_OFF)) >> SCALEBITS) as u8;
                    *o1.add(col) = ((t(r + R_CB_OFF) + t(g + G_CB_OFF) + t(b + B_CB_OFF)) >> SCALEBITS) as u8;
                    *o2.add(col) = ((t(r + R_CR_OFF) + t(g + G_CR_OFF) + t(b + B_CR_OFF)) >> SCALEBITS) as u8;
                }
            }
        }
        2 => {
            while num_rows > 0 {
                num_rows -= 1;
                let mut inptr = *input_buf;
                input_buf = input_buf.add(1);
                let o = *(*output_buf).add(output_row as usize);
                output_row += 1;
                for col in 0..num_cols {
                    let r = *inptr as usize;
                    let g = *inptr.add(1) as usize;
                    let b = *inptr.add(2) as usize;
                    inptr = inptr.add(3);
                    *o.add(col) = ((t(r + R_Y_OFF) + t(g + G_Y_OFF) + t(b + B_Y_OFF)) >> SCALEBITS) as u8;
                }
            }
        }
        4 => {
            let instride = (*c).input_components as usize;
            while num_rows > 0 {
                num_rows -= 1;
                let mut inptr = *input_buf;
                input_buf = input_buf.add(1);
                let o = *(*output_buf).add(output_row as usize);
                output_row += 1;
                for col in 0..num_cols {
                    *o.add(col) = *inptr;
                    inptr = inptr.add(instride);
                }
            }
        }
        _ => {
            // null_convert
            let nc = (*c).num_components as usize;
            while num_rows > 0 {
                num_rows -= 1;
                for ci in 0..nc {
                    let mut inptr = *input_buf;
                    let o = *(*output_buf.add(ci)).add(output_row as usize);
                    for col in 0..num_cols {
                        *o.add(col) = *inptr.add(ci);
                        inptr = inptr.add(nc);
                    }
                }
                input_buf = input_buf.add(1);
                output_row += 1;
            }
        }
    }
}

pub unsafe fn jinit_color_converter(c: *mut Compress) {
    let e = enc(c);
    (*e).cc_start = 0;
    match (*c).in_color_space {
        JCS_GRAYSCALE => {
            if (*c).input_components != 1 {
                errexit(c, JERR_BAD_IN_COLORSPACE);
            }
        }
        JCS_RGB | JCS_YCBCR => {
            if (*c).input_components != 3 {
                errexit(c, JERR_BAD_IN_COLORSPACE);
            }
        }
        JCS_CMYK | JCS_YCCK => {
            if (*c).input_components != 4 {
                errexit(c, JERR_BAD_IN_COLORSPACE);
            }
        }
        _ => {
            if (*c).input_components < 1 {
                errexit(c, JERR_BAD_IN_COLORSPACE);
            }
        }
    }
    let ics = (*c).in_color_space;
    match (*c).jpeg_color_space {
        JCS_GRAYSCALE => {
            if (*c).num_components != 1 {
                errexit(c, JERR_BAD_J_COLORSPACE);
            }
            if ics == JCS_GRAYSCALE || ics == JCS_YCBCR {
                (*e).cc_convert = 4;
            } else if ics == JCS_RGB {
                (*e).cc_start = 1;
                (*e).cc_convert = 2;
            } else {
                errexit(c, JERR_CONVERSION_NOTIMPL);
            }
        }
        JCS_RGB => {
            if (*c).num_components != 3 {
                errexit(c, JERR_BAD_J_COLORSPACE);
            }
            if ics == JCS_RGB {
                (*e).cc_convert = 0;
            } else {
                errexit(c, JERR_CONVERSION_NOTIMPL);
            }
        }
        JCS_YCBCR => {
            if (*c).num_components != 3 {
                errexit(c, JERR_BAD_J_COLORSPACE);
            }
            if ics == JCS_RGB {
                (*e).cc_start = 1;
                (*e).cc_convert = 1;
            } else if ics == JCS_YCBCR {
                (*e).cc_convert = 0;
            } else {
                errexit(c, JERR_CONVERSION_NOTIMPL);
            }
        }
        JCS_CMYK => {
            if (*c).num_components != 4 {
                errexit(c, JERR_BAD_J_COLORSPACE);
            }
            if ics == JCS_CMYK {
                (*e).cc_convert = 0;
            } else {
                errexit(c, JERR_CONVERSION_NOTIMPL);
            }
        }
        JCS_YCCK => {
            if (*c).num_components != 4 {
                errexit(c, JERR_BAD_J_COLORSPACE);
            }
            if ics == JCS_CMYK {
                (*e).cc_start = 1;
                (*e).cc_convert = 3;
            } else if ics == JCS_YCCK {
                (*e).cc_convert = 0;
            } else {
                errexit(c, JERR_CONVERSION_NOTIMPL);
            }
        }
        _ => {
            if (*c).jpeg_color_space != ics || (*c).num_components != (*c).input_components {
                errexit(c, JERR_CONVERSION_NOTIMPL);
            }
            (*e).cc_convert = 0;
        }
    }
}

// ---- jcsample.c ----------------------------------------------------------------------------------------------------------
const DS_FULLSIZE: u8 = 0;
const DS_FULLSIZE_SMOOTH: u8 = 1;
const DS_H2V1: u8 = 2;
const DS_H2V2: u8 = 3;
const DS_H2V2_SMOOTH: u8 = 4;
const DS_INT: u8 = 5;

unsafe fn expand_right_edge(image_data: JSampArray, num_rows: c_int, input_cols: JDimension, output_cols: JDimension) {
    let numcols = output_cols as i32 - input_cols as i32;
    if numcols > 0 {
        for row in 0..num_rows as isize {
            let mut ptr = (*image_data.offset(row)).add(input_cols as usize);
            let pixval = *ptr.offset(-1);
            for _ in 0..numcols {
                *ptr = pixval;
                ptr = ptr.add(1);
            }
        }
    }
}

/// jcopy_sample_rows (jutils.c).
pub unsafe fn jcopy_sample_rows(input_array: JSampArray, source_row: c_int, output_array: JSampArray, dest_row: c_int, num_rows: c_int, num_cols: JDimension) {
    let mut ip = input_array.offset(source_row as isize);
    let mut op = output_array.offset(dest_row as isize);
    for _ in 0..num_rows {
        core::ptr::copy(*ip, *op, num_cols as usize);
        ip = ip.add(1);
        op = op.add(1);
    }
}

#[inline]
unsafe fn g(p: JSampRow, i: isize) -> i32 {
    *p.offset(i) as i32
}

unsafe fn downsample1(c: *mut Compress, method: u8, compptr: *mut ComponentInfo, input_data: JSampArray, output_data: JSampArray) {
    let output_cols = (*compptr).width_in_blocks * DCTSIZE as u32;
    let maxv = (*c).max_v_samp_factor;
    match method {
        DS_FULLSIZE => {
            jcopy_sample_rows(input_data, 0, output_data, 0, maxv, (*c).image_width);
            expand_right_edge(output_data, maxv, (*c).image_width, output_cols);
        }
        DS_H2V1 => {
            expand_right_edge(input_data, maxv, (*c).image_width, output_cols * 2);
            for outrow in 0..(*compptr).v_samp_factor as usize {
                let mut outptr = *output_data.add(outrow);
                let mut inptr = *input_data.add(outrow);
                let mut bias = 0;
                for _ in 0..output_cols {
                    *outptr = ((g(inptr, 0) + g(inptr, 1) + bias) >> 1) as u8;
                    outptr = outptr.add(1);
                    bias ^= 1;
                    inptr = inptr.add(2);
                }
            }
        }
        DS_H2V2 => {
            expand_right_edge(input_data, maxv, (*c).image_width, output_cols * 2);
            let mut inrow = 0usize;
            for outrow in 0..(*compptr).v_samp_factor as usize {
                let mut outptr = *output_data.add(outrow);
                let mut in0 = *input_data.add(inrow);
                let mut in1 = *input_data.add(inrow + 1);
                let mut bias = 1;
                for _ in 0..output_cols {
                    *outptr = ((g(in0, 0) + g(in0, 1) + g(in1, 0) + g(in1, 1) + bias) >> 2) as u8;
                    outptr = outptr.add(1);
                    bias ^= 3;
                    in0 = in0.add(2);
                    in1 = in1.add(2);
                }
                inrow += 2;
            }
        }
        DS_INT => {
            let h_expand = (*c).max_h_samp_factor / (*compptr).h_samp_factor;
            let v_expand = (*c).max_v_samp_factor / (*compptr).v_samp_factor;
            let numpix = h_expand * v_expand;
            let numpix2 = numpix / 2;
            expand_right_edge(input_data, maxv, (*c).image_width, output_cols * h_expand as u32);
            let mut inrow = 0;
            for outrow in 0..(*compptr).v_samp_factor as usize {
                let mut outptr = *output_data.add(outrow);
                let mut outcol_h = 0usize;
                for _ in 0..output_cols {
                    let mut outvalue: i32 = 0;
                    for v in 0..v_expand {
                        let mut inptr = (*input_data.add((inrow + v) as usize)).add(outcol_h);
                        for _ in 0..h_expand {
                            outvalue += *inptr as i32;
                            inptr = inptr.add(1);
                        }
                    }
                    *outptr = ((outvalue + numpix2) / numpix) as u8;
                    outptr = outptr.add(1);
                    outcol_h += h_expand as usize;
                }
                inrow += v_expand;
            }
        }
        DS_H2V2_SMOOTH => {
            expand_right_edge(input_data.offset(-1), maxv + 2, (*c).image_width, output_cols * 2);
            let memberscale: i32 = 16384 - (*c).smoothing_factor * 80;
            let neighscale: i32 = (*c).smoothing_factor * 16;
            let mut inrow = 0isize;
            for outrow in 0..(*compptr).v_samp_factor as usize {
                let mut outptr = *output_data.add(outrow);
                let mut in0 = *input_data.offset(inrow);
                let mut in1 = *input_data.offset(inrow + 1);
                let mut above = *input_data.offset(inrow - 1);
                let mut below = *input_data.offset(inrow + 2);
                // first column
                let mut membersum = g(in0, 0) + g(in0, 1) + g(in1, 0) + g(in1, 1);
                let mut neighsum = g(above, 0) + g(above, 1) + g(below, 0) + g(below, 1) + g(in0, 0) + g(in0, 2) + g(in1, 0) + g(in1, 2);
                neighsum += neighsum;
                neighsum += g(above, 0) + g(above, 2) + g(below, 0) + g(below, 2);
                membersum = membersum * memberscale + neighsum * neighscale;
                *outptr = ((membersum + 32768) >> 16) as u8;
                outptr = outptr.add(1);
                in0 = in0.add(2);
                in1 = in1.add(2);
                above = above.add(2);
                below = below.add(2);
                let mut colctr = output_cols.wrapping_sub(2);
                while colctr > 0 {
                    membersum = g(in0, 0) + g(in0, 1) + g(in1, 0) + g(in1, 1);
                    neighsum = g(above, 0) + g(above, 1) + g(below, 0) + g(below, 1) + g(in0, -1) + g(in0, 2) + g(in1, -1) + g(in1, 2);
                    neighsum += neighsum;
                    neighsum += g(above, -1) + g(above, 2) + g(below, -1) + g(below, 2);
                    membersum = membersum * memberscale + neighsum * neighscale;
                    *outptr = ((membersum + 32768) >> 16) as u8;
                    outptr = outptr.add(1);
                    in0 = in0.add(2);
                    in1 = in1.add(2);
                    above = above.add(2);
                    below = below.add(2);
                    colctr -= 1;
                }
                // last column
                membersum = g(in0, 0) + g(in0, 1) + g(in1, 0) + g(in1, 1);
                neighsum = g(above, 0) + g(above, 1) + g(below, 0) + g(below, 1) + g(in0, -1) + g(in0, 1) + g(in1, -1) + g(in1, 1);
                neighsum += neighsum;
                neighsum += g(above, -1) + g(above, 1) + g(below, -1) + g(below, 1);
                membersum = membersum * memberscale + neighsum * neighscale;
                *outptr = ((membersum + 32768) >> 16) as u8;
                inrow += 2;
            }
        }
        _ => {
            // DS_FULLSIZE_SMOOTH
            expand_right_edge(input_data.offset(-1), maxv + 2, (*c).image_width, output_cols);
            let memberscale: i32 = 65536 - (*c).smoothing_factor * 512;
            let neighscale: i32 = (*c).smoothing_factor * 64;
            for outrow in 0..(*compptr).v_samp_factor as isize {
                let mut outptr = *output_data.offset(outrow);
                let mut inptr = *input_data.offset(outrow);
                let mut above = *input_data.offset(outrow - 1);
                let mut below = *input_data.offset(outrow + 1);
                let mut colsum = g(above, 0) + g(below, 0) + g(inptr, 0);
                above = above.add(1);
                below = below.add(1);
                let mut membersum = g(inptr, 0);
                inptr = inptr.add(1);
                let mut nextcolsum = g(above, 0) + g(below, 0) + g(inptr, 0);
                let mut neighsum = colsum + (colsum - membersum) + nextcolsum;
                membersum = membersum * memberscale + neighsum * neighscale;
                *outptr = ((membersum + 32768) >> 16) as u8;
                outptr = outptr.add(1);
                let mut lastcolsum = colsum;
                colsum = nextcolsum;
                let mut colctr = output_cols.wrapping_sub(2);
                while colctr > 0 {
                    membersum = g(inptr, 0);
                    inptr = inptr.add(1);
                    above = above.add(1);
                    below = below.add(1);
                    nextcolsum = g(above, 0) + g(below, 0) + g(inptr, 0);
                    neighsum = lastcolsum + (colsum - membersum) + nextcolsum;
                    membersum = membersum * memberscale + neighsum * neighscale;
                    *outptr = ((membersum + 32768) >> 16) as u8;
                    outptr = outptr.add(1);
                    lastcolsum = colsum;
                    colsum = nextcolsum;
                    colctr -= 1;
                }
                membersum = g(inptr, 0);
                neighsum = lastcolsum + (colsum - membersum) + colsum;
                membersum = membersum * memberscale + neighsum * neighscale;
                *outptr = ((membersum + 32768) >> 16) as u8;
            }
        }
    }
}

/// sep_downsample.
unsafe fn downsample(c: *mut Compress, input_buf: *mut JSampArray, in_row_index: JDimension, output_buf: *mut JSampArray, out_row_group_index: JDimension) {
    let e = enc(c);
    for ci in 0..(*c).num_components as usize {
        let compptr = (*c).comp_info.add(ci);
        let in_ptr = (*input_buf.add(ci)).add(in_row_index as usize);
        let out_ptr = (*output_buf.add(ci)).add((out_row_group_index * (*compptr).v_samp_factor as u32) as usize);
        downsample1(c, (*e).ds_methods[ci], compptr, in_ptr, out_ptr);
    }
}

pub unsafe fn jinit_downsampler(c: *mut Compress) {
    let e = enc(c);
    let mut smoothok = true;
    (*e).need_context_rows = FALSE;
    if (*c).CCIR601_sampling != 0 {
        errexit(c, JERR_CCIR601_NOTIMPL);
    }
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        let (h, v, mh, mv) = ((*p).h_samp_factor, (*p).v_samp_factor, (*c).max_h_samp_factor, (*c).max_v_samp_factor);
        (*e).ds_methods[ci] = if h == mh && v == mv {
            if (*c).smoothing_factor != 0 {
                (*e).need_context_rows = TRUE;
                DS_FULLSIZE_SMOOTH
            } else {
                DS_FULLSIZE
            }
        } else if h * 2 == mh && v == mv {
            smoothok = false;
            DS_H2V1
        } else if h * 2 == mh && v * 2 == mv {
            if (*c).smoothing_factor != 0 {
                (*e).need_context_rows = TRUE;
                DS_H2V2_SMOOTH
            } else {
                DS_H2V2
            }
        } else if mh % h == 0 && mv % v == 0 {
            smoothok = false;
            DS_INT
        } else {
            errexit(c, JERR_FRACT_SAMPLE_NOTIMPL)
        };
    }
    if (*c).smoothing_factor != 0 && !smoothok {
        tracems(c, 0, JTRC_SMOOTH_NOTIMPL);
    }
}

// ---- jcprepct.c ----------------------------------------------------------------------------------------------------------
pub unsafe fn start_pass_prep(c: *mut Compress) {
    let e = enc(c);
    (*e).rows_to_go = (*c).image_height;
    (*e).next_buf_row = 0;
    (*e).this_row_group = 0;
    (*e).next_buf_stop = 2 * (*c).max_v_samp_factor;
}

unsafe fn expand_bottom_edge(image_data: JSampArray, num_cols: JDimension, input_rows: c_int, output_rows: c_int) {
    for row in input_rows..output_rows {
        jcopy_sample_rows(image_data, input_rows - 1, image_data, row, 1, num_cols);
    }
}

unsafe fn pre_process_data(c: *mut Compress, input_buf: JSampArray, in_row_ctr: &mut JDimension, in_rows_avail: JDimension, output_buf: *mut JSampArray, out_row_group_ctr: &mut JDimension, out_row_groups_avail: JDimension) {
    let e = enc(c);
    let maxv = (*c).max_v_samp_factor;
    let color_buf = (*e).color_buf.as_mut_ptr();
    while *in_row_ctr < in_rows_avail && *out_row_group_ctr < out_row_groups_avail {
        let inrows = in_rows_avail - *in_row_ctr;
        let numrows = ((maxv - (*e).next_buf_row) as JDimension).min(inrows) as c_int;
        color_convert(c, input_buf.add(*in_row_ctr as usize), color_buf, (*e).next_buf_row as JDimension, numrows);
        *in_row_ctr += numrows as JDimension;
        (*e).next_buf_row += numrows;
        (*e).rows_to_go -= numrows as JDimension;
        if (*e).rows_to_go == 0 && (*e).next_buf_row < maxv {
            for ci in 0..(*c).num_components as usize {
                expand_bottom_edge((*e).color_buf[ci], (*c).image_width, (*e).next_buf_row, maxv);
            }
            (*e).next_buf_row = maxv;
        }
        if (*e).next_buf_row == maxv {
            downsample(c, color_buf, 0, output_buf, *out_row_group_ctr);
            (*e).next_buf_row = 0;
            *out_row_group_ctr += 1;
        }
        if (*e).rows_to_go == 0 && *out_row_group_ctr < out_row_groups_avail {
            for ci in 0..(*c).num_components as usize {
                let p = (*c).comp_info.add(ci);
                expand_bottom_edge(
                    *output_buf.add(ci),
                    (*p).width_in_blocks * DCTSIZE as u32,
                    (*out_row_group_ctr * (*p).v_samp_factor as u32) as c_int,
                    (out_row_groups_avail * (*p).v_samp_factor as u32) as c_int,
                );
            }
            *out_row_group_ctr = out_row_groups_avail;
            break;
        }
    }
}

unsafe fn pre_process_context(c: *mut Compress, input_buf: JSampArray, in_row_ctr: &mut JDimension, in_rows_avail: JDimension, output_buf: *mut JSampArray, out_row_group_ctr: &mut JDimension, out_row_groups_avail: JDimension) {
    let e = enc(c);
    let maxv = (*c).max_v_samp_factor;
    let buf_height = maxv * 3;
    let color_buf = (*e).color_buf.as_mut_ptr();
    while *out_row_group_ctr < out_row_groups_avail {
        if *in_row_ctr < in_rows_avail {
            let inrows = in_rows_avail - *in_row_ctr;
            let numrows = (((*e).next_buf_stop - (*e).next_buf_row) as JDimension).min(inrows) as c_int;
            color_convert(c, input_buf.add(*in_row_ctr as usize), color_buf, (*e).next_buf_row as JDimension, numrows);
            if (*e).rows_to_go == (*c).image_height {
                for ci in 0..(*c).num_components as usize {
                    for row in 1..=maxv {
                        jcopy_sample_rows((*e).color_buf[ci], 0, (*e).color_buf[ci], -row, 1, (*c).image_width);
                    }
                }
            }
            *in_row_ctr += numrows as JDimension;
            (*e).next_buf_row += numrows;
            (*e).rows_to_go -= numrows as JDimension;
        } else {
            if (*e).rows_to_go != 0 {
                break;
            }
            if (*e).next_buf_row < (*e).next_buf_stop {
                for ci in 0..(*c).num_components as usize {
                    expand_bottom_edge((*e).color_buf[ci], (*c).image_width, (*e).next_buf_row, (*e).next_buf_stop);
                }
                (*e).next_buf_row = (*e).next_buf_stop;
            }
        }
        if (*e).next_buf_row == (*e).next_buf_stop {
            downsample(c, color_buf, (*e).this_row_group as JDimension, output_buf, *out_row_group_ctr);
            *out_row_group_ctr += 1;
            (*e).this_row_group += maxv;
            if (*e).this_row_group >= buf_height {
                (*e).this_row_group = 0;
            }
            if (*e).next_buf_row >= buf_height {
                (*e).next_buf_row = 0;
            }
            (*e).next_buf_stop = (*e).next_buf_row + maxv;
        }
    }
}

unsafe fn create_context_buffer(c: *mut Compress) {
    let e = enc(c);
    let rgroup_height = (*c).max_v_samp_factor as usize;
    let mut fake_buffer = alloc_small(c, JPOOL_IMAGE, (*c).num_components as usize * 5 * rgroup_height * core::mem::size_of::<JSampRow>()) as JSampArray;
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        let true_buffer = alloc_sarray(
            c,
            JPOOL_IMAGE,
            (((*p).width_in_blocks as i32 * DCTSIZE as i32 * (*c).max_h_samp_factor) / (*p).h_samp_factor) as JDimension,
            (3 * rgroup_height) as JDimension,
        );
        core::ptr::copy_nonoverlapping(true_buffer, fake_buffer.add(rgroup_height), 3 * rgroup_height);
        for i in 0..rgroup_height {
            *fake_buffer.add(i) = *true_buffer.add(2 * rgroup_height + i);
            *fake_buffer.add(4 * rgroup_height + i) = *true_buffer.add(i);
        }
        (*e).color_buf[ci] = fake_buffer.add(rgroup_height);
        fake_buffer = fake_buffer.add(5 * rgroup_height);
    }
}

pub unsafe fn jinit_c_prep_controller(c: *mut Compress) {
    let e = enc(c);
    if (*e).need_context_rows != 0 {
        (*e).prep_context = true;
        create_context_buffer(c);
    } else {
        (*e).prep_context = false;
        for ci in 0..(*c).num_components as usize {
            let p = (*c).comp_info.add(ci);
            (*e).color_buf[ci] = alloc_sarray(
                c,
                JPOOL_IMAGE,
                (((*p).width_in_blocks as i32 * DCTSIZE as i32 * (*c).max_h_samp_factor) / (*p).h_samp_factor) as JDimension,
                (*c).max_v_samp_factor as JDimension,
            );
        }
    }
}

// ---- jcmainct.c (pass-through) -------------------------------------------------------------------------------------------
pub unsafe fn start_pass_main(c: *mut Compress) {
    if (*c).raw_data_in != 0 {
        return;
    }
    let e = enc(c);
    (*e).main_cur_imcu_row = 0;
    (*e).rowgroup_ctr = 0;
    (*e).main_suspended = false;
}

pub unsafe fn process_data_simple_main(c: *mut Compress, input_buf: JSampArray, in_row_ctr: &mut JDimension, in_rows_avail: JDimension) {
    let e = enc(c);
    while (*e).main_cur_imcu_row < (*c).total_iMCU_rows {
        if (*e).rowgroup_ctr < DCTSIZE as u32 {
            let buf = (*e).main_buffer.as_mut_ptr();
            let mut rg = (*e).rowgroup_ctr;
            if (*e).prep_context {
                pre_process_context(c, input_buf, in_row_ctr, in_rows_avail, buf, &mut rg, DCTSIZE as u32);
            } else {
                pre_process_data(c, input_buf, in_row_ctr, in_rows_avail, buf, &mut rg, DCTSIZE as u32);
            }
            (*e).rowgroup_ctr = rg;
        }
        if (*e).rowgroup_ctr != DCTSIZE as u32 {
            return;
        }
        if !super::coef::compress_data(c, (*e).main_buffer.as_mut_ptr()) {
            if !(*e).main_suspended {
                *in_row_ctr = in_row_ctr.wrapping_sub(1);
                (*e).main_suspended = true;
            }
            return;
        }
        if (*e).main_suspended {
            *in_row_ctr += 1;
            (*e).main_suspended = false;
        }
        (*e).rowgroup_ctr = 0;
        (*e).main_cur_imcu_row += 1;
    }
}

pub unsafe fn jinit_c_main_controller(c: *mut Compress) {
    if (*c).raw_data_in != 0 {
        return;
    }
    let e = enc(c);
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        (*e).main_buffer[ci] = alloc_sarray(c, JPOOL_IMAGE, (*p).width_in_blocks * DCTSIZE as u32, ((*p).v_samp_factor * DCTSIZE as c_int) as JDimension);
    }
}
