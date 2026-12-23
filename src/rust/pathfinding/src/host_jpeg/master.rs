//! The master control (jcmaster.c, jcinit.c) and the encoder's state. The C keeps one object per module behind
//! cinfo->master, ->main, ->prep ... ; this port keeps all of them in one `Enc` from the image pool, behind
//! cinfo->master (notes/jpeg.md). Progressive scripts (jcphuff.c) are not ported: a script with Ss != 0 or Se != 63
//! ends with JERR_NOT_COMPILED, as a C library built without C_PROGRESSIVE_SUPPORTED would.
//! Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::err::*;
use super::huff::Derived;
use super::mem::*;
use super::messages::*;
use super::types::*;
use core::ffi::{c_int, c_long};

pub const MAIN_PASS: c_int = 0;
pub const HUFF_OPT_PASS: c_int = 1;
pub const OUTPUT_PASS: c_int = 2;

/// The coefficient controller's modes (start_pass_coef).
pub const COEF_PASS_THRU: u8 = 0;
pub const COEF_FIRST_PASS: u8 = 1;
pub const COEF_OUTPUT: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Savable {
    pub put_buffer: i32,
    pub put_bits: c_int,
    pub last_dc_val: [c_int; MAX_COMPS_IN_SCAN],
}

#[repr(C)]
pub struct Enc {
    // jcmaster.c (my_comp_master)
    pub call_pass_startup: Boolean,
    pub is_last_pass: Boolean,
    pub pass_type: c_int,
    pub pass_number: c_int,
    pub total_passes: c_int,
    pub scan_number: c_int,
    // jcmarker.c
    pub last_restart_interval: u32,
    // jccolor.c: color_convert 0 null, 1 rgb_ycc, 2 rgb_gray, 3 cmyk_ycck, 4 grayscale; start 1 = rgb_ycc_start
    pub cc_start: u8,
    pub cc_convert: u8,
    pub rgb_ycc_tab: *mut i32,
    // jcsample.c: 0 fullsize, 1 fullsize_smooth, 2 h2v1, 3 h2v2, 4 h2v2_smooth, 5 int
    pub ds_methods: [u8; MAX_COMPONENTS],
    pub need_context_rows: Boolean,
    // jcprepct.c
    pub prep_context: bool,
    pub color_buf: [JSampArray; MAX_COMPONENTS],
    pub rows_to_go: JDimension,
    pub next_buf_row: c_int,
    pub this_row_group: c_int,
    pub next_buf_stop: c_int,
    // jcmainct.c
    pub main_cur_imcu_row: JDimension,
    pub rowgroup_ctr: JDimension,
    pub main_suspended: bool,
    pub main_buffer: [JSampArray; MAX_COMPONENTS],
    // jccoefct.c
    pub coef_mode: u8,
    pub imcu_row_num: JDimension,
    pub mcu_ctr: JDimension,
    pub mcu_vert_offset: c_int,
    pub mcu_rows_per_imcu_row: c_int,
    pub mcu_buffer: [JBlockRow; C_MAX_BLOCKS_IN_MCU],
    pub whole_image: [JBlockArray; MAX_COMPONENTS],
    // jcdctmgr.c
    pub do_dct: c_int,
    pub divisors: [*mut i32; NUM_QUANT_TBLS],
    pub float_divisors: [*mut f32; NUM_QUANT_TBLS],
    // jchuff.c
    pub gather: bool,
    pub saved: Savable,
    pub restarts_to_go: u32,
    pub next_restart_num: c_int,
    pub dc_derived_tbls: [*mut Derived; NUM_HUFF_TBLS],
    pub ac_derived_tbls: [*mut Derived; NUM_HUFF_TBLS],
    pub dc_count_ptrs: [*mut c_long; NUM_HUFF_TBLS],
    pub ac_count_ptrs: [*mut c_long; NUM_HUFF_TBLS],
}

#[inline]
pub unsafe fn enc(c: *mut Compress) -> *mut Enc {
    (*c).master as *mut Enc
}

pub fn jdiv_round_up(a: c_long, b: c_long) -> c_long {
    (a + b - 1) / b
}
pub fn jround_up(mut a: c_long, b: c_long) -> c_long {
    a += b - 1;
    a - (a % b)
}

unsafe fn initial_setup(c: *mut Compress) {
    if (*c).image_height == 0 || (*c).image_width == 0 || (*c).num_components <= 0 || (*c).input_components <= 0 {
        errexit(c, JERR_EMPTY_IMAGE);
    }
    if (*c).image_height as c_long > JPEG_MAX_DIMENSION || (*c).image_width as c_long > JPEG_MAX_DIMENSION {
        errexit1(c, JERR_IMAGE_TOO_BIG, JPEG_MAX_DIMENSION as c_int);
    }
    // samplesperrow = image_width * input_components as long (32 bits): checked against JDIMENSION as in the C
    let samplesperrow = ((*c).image_width as c_long).wrapping_mul((*c).input_components as c_long);
    let jd = samplesperrow as JDimension;
    if jd as c_long != samplesperrow {
        errexit(c, JERR_WIDTH_OVERFLOW);
    }
    if (*c).data_precision != BITS_IN_JSAMPLE {
        errexit1(c, JERR_BAD_PRECISION, (*c).data_precision);
    }
    if (*c).num_components > MAX_COMPONENTS as c_int {
        errexit2(c, JERR_COMPONENT_COUNT, (*c).num_components, MAX_COMPONENTS as c_int);
    }
    (*c).max_h_samp_factor = 1;
    (*c).max_v_samp_factor = 1;
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        if (*p).h_samp_factor <= 0 || (*p).h_samp_factor > MAX_SAMP_FACTOR || (*p).v_samp_factor <= 0 || (*p).v_samp_factor > MAX_SAMP_FACTOR {
            errexit(c, JERR_BAD_SAMPLING);
        }
        (*c).max_h_samp_factor = (*c).max_h_samp_factor.max((*p).h_samp_factor);
        (*c).max_v_samp_factor = (*c).max_v_samp_factor.max((*p).v_samp_factor);
    }
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        (*p).component_index = ci as c_int;
        (*p).DCT_scaled_size = DCTSIZE as c_int;
        let w = (*c).image_width as c_long;
        let h = (*c).image_height as c_long;
        (*p).width_in_blocks = jdiv_round_up(w * (*p).h_samp_factor as c_long, ((*c).max_h_samp_factor * DCTSIZE as c_int) as c_long) as JDimension;
        (*p).height_in_blocks = jdiv_round_up(h * (*p).v_samp_factor as c_long, ((*c).max_v_samp_factor * DCTSIZE as c_int) as c_long) as JDimension;
        (*p).downsampled_width = jdiv_round_up(w * (*p).h_samp_factor as c_long, (*c).max_h_samp_factor as c_long) as JDimension;
        (*p).downsampled_height = jdiv_round_up(h * (*p).v_samp_factor as c_long, (*c).max_v_samp_factor as c_long) as JDimension;
        (*p).component_needed = TRUE;
    }
    (*c).total_iMCU_rows = jdiv_round_up((*c).image_height as c_long, ((*c).max_v_samp_factor * DCTSIZE as c_int) as c_long) as JDimension;
}

/// validate_script for sequential scripts (the progressive check is not ported: JERR_NOT_COMPILED).
unsafe fn validate_script(c: *mut Compress) {
    let mut component_sent = [false; MAX_COMPONENTS];
    if (*c).num_scans <= 0 {
        errexit1(c, JERR_BAD_SCAN_SCRIPT, 0);
    }
    let mut scanptr = (*c).scan_info;
    if (*scanptr).Ss != 0 || (*scanptr).Se != DCTSIZE2 as c_int - 1 {
        errexit(c, JERR_NOT_COMPILED);
    }
    (*c).progressive_mode = FALSE;
    for scanno in 1..=(*c).num_scans {
        let ncomps = (*scanptr).comps_in_scan;
        if ncomps <= 0 || ncomps > MAX_COMPS_IN_SCAN as c_int {
            errexit2(c, JERR_COMPONENT_COUNT, ncomps, MAX_COMPS_IN_SCAN as c_int);
        }
        for ci in 0..ncomps as usize {
            let thisi = (*scanptr).component_index[ci];
            if thisi < 0 || thisi >= (*c).num_components {
                errexit1(c, JERR_BAD_SCAN_SCRIPT, scanno);
            }
            if ci > 0 && thisi <= (*scanptr).component_index[ci - 1] {
                errexit1(c, JERR_BAD_SCAN_SCRIPT, scanno);
            }
        }
        if (*scanptr).Ss != 0 || (*scanptr).Se != DCTSIZE2 as c_int - 1 || (*scanptr).Ah != 0 || (*scanptr).Al != 0 {
            errexit1(c, JERR_BAD_PROG_SCRIPT, scanno);
        }
        for ci in 0..ncomps as usize {
            let thisi = (*scanptr).component_index[ci] as usize;
            if component_sent[thisi] {
                errexit1(c, JERR_BAD_SCAN_SCRIPT, scanno);
            }
            component_sent[thisi] = true;
        }
        scanptr = scanptr.add(1);
    }
    for ci in 0..(*c).num_components as usize {
        if !component_sent[ci] {
            errexit(c, JERR_MISSING_DATA);
        }
    }
}

unsafe fn select_scan_parameters(c: *mut Compress) {
    if !(*c).scan_info.is_null() {
        let scanptr = (*c).scan_info.add((*enc(c)).scan_number as usize);
        (*c).comps_in_scan = (*scanptr).comps_in_scan;
        for ci in 0..(*scanptr).comps_in_scan as usize {
            (*c).cur_comp_info[ci] = (*c).comp_info.add((*scanptr).component_index[ci] as usize);
        }
        (*c).Ss = (*scanptr).Ss;
        (*c).Se = (*scanptr).Se;
        (*c).Ah = (*scanptr).Ah;
        (*c).Al = (*scanptr).Al;
    } else {
        if (*c).num_components > MAX_COMPS_IN_SCAN as c_int {
            errexit2(c, JERR_COMPONENT_COUNT, (*c).num_components, MAX_COMPS_IN_SCAN as c_int);
        }
        (*c).comps_in_scan = (*c).num_components;
        for ci in 0..(*c).num_components as usize {
            (*c).cur_comp_info[ci] = (*c).comp_info.add(ci);
        }
        (*c).Ss = 0;
        (*c).Se = DCTSIZE2 as c_int - 1;
        (*c).Ah = 0;
        (*c).Al = 0;
    }
}

unsafe fn per_scan_setup(c: *mut Compress) {
    if (*c).comps_in_scan == 1 {
        let p = (*c).cur_comp_info[0];
        (*c).MCUs_per_row = (*p).width_in_blocks;
        (*c).MCU_rows_in_scan = (*p).height_in_blocks;
        (*p).MCU_width = 1;
        (*p).MCU_height = 1;
        (*p).MCU_blocks = 1;
        (*p).MCU_sample_width = DCTSIZE as c_int;
        (*p).last_col_width = 1;
        let mut tmp = ((*p).height_in_blocks % (*p).v_samp_factor as u32) as c_int;
        if tmp == 0 {
            tmp = (*p).v_samp_factor;
        }
        (*p).last_row_height = tmp;
        (*c).blocks_in_MCU = 1;
        (*c).MCU_membership[0] = 0;
    } else {
        if (*c).comps_in_scan <= 0 || (*c).comps_in_scan > MAX_COMPS_IN_SCAN as c_int {
            errexit2(c, JERR_COMPONENT_COUNT, (*c).comps_in_scan, MAX_COMPS_IN_SCAN as c_int);
        }
        (*c).MCUs_per_row = jdiv_round_up((*c).image_width as c_long, ((*c).max_h_samp_factor * DCTSIZE as c_int) as c_long) as JDimension;
        (*c).MCU_rows_in_scan = jdiv_round_up((*c).image_height as c_long, ((*c).max_v_samp_factor * DCTSIZE as c_int) as c_long) as JDimension;
        (*c).blocks_in_MCU = 0;
        for ci in 0..(*c).comps_in_scan as usize {
            let p = (*c).cur_comp_info[ci];
            (*p).MCU_width = (*p).h_samp_factor;
            (*p).MCU_height = (*p).v_samp_factor;
            (*p).MCU_blocks = (*p).MCU_width * (*p).MCU_height;
            (*p).MCU_sample_width = (*p).MCU_width * DCTSIZE as c_int;
            let mut tmp = ((*p).width_in_blocks % (*p).MCU_width as u32) as c_int;
            if tmp == 0 {
                tmp = (*p).MCU_width;
            }
            (*p).last_col_width = tmp;
            let mut tmp = ((*p).height_in_blocks % (*p).MCU_height as u32) as c_int;
            if tmp == 0 {
                tmp = (*p).MCU_height;
            }
            (*p).last_row_height = tmp;
            let mut mcublks = (*p).MCU_blocks;
            if (*c).blocks_in_MCU + mcublks > C_MAX_BLOCKS_IN_MCU as c_int {
                errexit(c, JERR_BAD_MCU_SIZE);
            }
            while mcublks > 0 {
                mcublks -= 1;
                (*c).MCU_membership[(*c).blocks_in_MCU as usize] = ci as c_int;
                (*c).blocks_in_MCU += 1;
            }
        }
    }
    if (*c).restart_in_rows > 0 {
        let nominal = ((*c).restart_in_rows as c_long).wrapping_mul((*c).MCUs_per_row as c_long);
        (*c).restart_interval = nominal.min(65535) as u32;
    }
}

pub unsafe fn prepare_for_pass(c: *mut Compress) {
    let m = enc(c);
    let mut pt = (*m).pass_type;
    if pt == MAIN_PASS {
        select_scan_parameters(c);
        per_scan_setup(c);
        if (*c).raw_data_in == 0 {
            super::prep::color_start_pass(c);
            // start_pass_downsample: nothing
            super::prep::start_pass_prep(c);
        }
        super::dct::start_pass_fdctmgr(c);
        super::huff::start_pass_huff(c, (*c).optimize_coding != 0);
        super::coef::start_pass_coef(c, if (*m).total_passes > 1 { COEF_FIRST_PASS } else { COEF_PASS_THRU });
        super::prep::start_pass_main(c);
        (*m).call_pass_startup = if (*c).optimize_coding != 0 { FALSE } else { TRUE };
    } else {
        if pt == HUFF_OPT_PASS {
            select_scan_parameters(c);
            per_scan_setup(c);
            if (*c).Ss != 0 || (*c).Ah == 0 || (*c).arith_code != 0 {
                super::huff::start_pass_huff(c, true);
                super::coef::start_pass_coef(c, COEF_OUTPUT);
                (*m).call_pass_startup = FALSE;
                pt = -1;
            } else {
                (*m).pass_type = OUTPUT_PASS;
                (*m).pass_number += 1;
                pt = OUTPUT_PASS;
            }
        }
        if pt == OUTPUT_PASS {
            if (*c).optimize_coding == 0 {
                select_scan_parameters(c);
                per_scan_setup(c);
            }
            super::huff::start_pass_huff(c, false);
            super::coef::start_pass_coef(c, COEF_OUTPUT);
            if (*m).scan_number == 0 {
                super::marker::write_frame_header(c);
            }
            super::marker::write_scan_header(c);
            (*m).call_pass_startup = FALSE;
        } else if pt != -1 {
            errexit(c, JERR_NOT_COMPILED);
        }
    }
    (*m).is_last_pass = ((*m).pass_number == (*m).total_passes - 1) as Boolean;
    let p = (*c).progress;
    if !p.is_null() {
        (*p).completed_passes = (*m).pass_number;
        (*p).total_passes = (*m).total_passes;
    }
}

pub unsafe fn pass_startup(c: *mut Compress) {
    (*enc(c)).call_pass_startup = FALSE;
    super::marker::write_frame_header(c);
    super::marker::write_scan_header(c);
}

pub unsafe fn finish_pass_master(c: *mut Compress) {
    let m = enc(c);
    super::huff::finish_pass(c);
    match (*m).pass_type {
        MAIN_PASS => {
            (*m).pass_type = OUTPUT_PASS;
            if (*c).optimize_coding == 0 {
                (*m).scan_number += 1;
            }
        }
        HUFF_OPT_PASS => (*m).pass_type = OUTPUT_PASS,
        OUTPUT_PASS => {
            if (*c).optimize_coding != 0 {
                (*m).pass_type = HUFF_OPT_PASS;
            }
            (*m).scan_number += 1;
        }
        _ => {}
    }
    (*m).pass_number += 1;
}

unsafe fn jinit_c_master_control(c: *mut Compress) {
    let m = alloc_small(c, JPOOL_IMAGE, core::mem::size_of::<Enc>()) as *mut Enc;
    core::ptr::write_bytes(m as *mut u8, 0, core::mem::size_of::<Enc>());
    (*c).master = m as *mut core::ffi::c_void;
    (*m).is_last_pass = FALSE;
    initial_setup(c);
    if !(*c).scan_info.is_null() {
        validate_script(c);
    } else {
        (*c).progressive_mode = FALSE;
        (*c).num_scans = 1;
    }
    if (*c).progressive_mode != 0 {
        (*c).optimize_coding = TRUE;
    }
    (*m).pass_type = MAIN_PASS;
    (*m).scan_number = 0;
    (*m).pass_number = 0;
    (*m).total_passes = if (*c).optimize_coding != 0 { (*c).num_scans * 2 } else { (*c).num_scans };
}

/// jinit_compress_master (jcinit.c).
pub unsafe fn jinit_compress_master(c: *mut Compress) {
    jinit_c_master_control(c);
    if (*c).raw_data_in == 0 {
        super::prep::jinit_color_converter(c);
        super::prep::jinit_downsampler(c);
        super::prep::jinit_c_prep_controller(c);
    }
    super::dct::jinit_forward_dct(c);
    if (*c).arith_code != 0 {
        errexit(c, JERR_ARITH_NOTIMPL);
    }
    // progressive_mode is never set here (validate_script above), so always the sequential Huffman encoder
    super::huff::jinit_huff_encoder(c);
    super::coef::jinit_c_coef_controller(c, (*c).num_scans > 1 || (*c).optimize_coding != 0);
    super::prep::jinit_c_main_controller(c);
    (*enc(c)).last_restart_interval = 0; // jinit_marker_writer
    super::marker::write_file_header(c);
}
