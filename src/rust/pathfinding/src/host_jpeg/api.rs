//! The application interface: jcapimin.c, jcapistd.c, jcomapi.c, jcparam.c (without jpeg_simple_progression) and
//! jdatadst.c (the stdio destination). Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::err::*;
use super::master::{enc, jinit_compress_master};
use super::mem::*;
use super::messages::*;
use super::types::*;
use core::ffi::{c_int, c_uint, c_void};
use core::ptr::{null, null_mut};

extern "C" {
    fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn fflush(f: *mut c_void) -> c_int;
    fn ferror(f: *mut c_void) -> c_int;
}

// ---- jcomapi.c -----------------------------------------------------------------------------------------------------------
pub unsafe fn jpeg_abort(c: *mut Compress) {
    if (*c).mem.is_null() {
        return;
    }
    free_pool(c, JPOOL_IMAGE);
    (*c).global_state = CSTATE_START;
}

pub unsafe fn jpeg_destroy(c: *mut Compress) {
    if !(*c).mem.is_null() {
        self_destruct(c);
    }
    (*c).mem = null_mut();
    (*c).global_state = 0;
}

pub unsafe fn alloc_quant_table(c: *mut Compress) -> *mut JQuantTbl {
    let t = alloc_small(c, JPOOL_PERMANENT, core::mem::size_of::<JQuantTbl>()) as *mut JQuantTbl;
    (*t).sent_table = FALSE;
    t
}

pub unsafe fn alloc_huff_table(c: *mut Compress) -> *mut JHuffTbl {
    let t = alloc_small(c, JPOOL_PERMANENT, core::mem::size_of::<JHuffTbl>()) as *mut JHuffTbl;
    (*t).sent_table = FALSE;
    t
}

// ---- jcapimin.c ----------------------------------------------------------------------------------------------------------
pub unsafe fn create_compress(c: *mut Compress, version: c_int, structsize: usize) {
    (*c).mem = null_mut();
    if version != JPEG_LIB_VERSION {
        errexit2(c, JERR_BAD_LIB_VERSION, JPEG_LIB_VERSION, version);
    }
    // The C compares the whole size_t; the game's two callers declare it unsigned int (jpeg_min.h, bitmaps/port.rs), so only
    // its low 32 bits are defined on x64: they are what is compared here (notes/jpeg.md).
    let structsize = structsize as u32 as usize;
    if structsize != core::mem::size_of::<Compress>() {
        errexit2(c, JERR_BAD_STRUCT_SIZE, core::mem::size_of::<Compress>() as c_int, structsize as c_int);
    }
    {
        let err = (*c).err;
        let client_data = (*c).client_data;
        core::ptr::write_bytes(c as *mut u8, 0, core::mem::size_of::<Compress>());
        (*c).err = err;
        (*c).client_data = client_data;
    }
    (*c).is_decompressor = FALSE;
    jinit_memory_mgr(c);
    (*c).progress = null_mut();
    (*c).dest = null_mut();
    (*c).comp_info = null_mut();
    for i in 0..NUM_QUANT_TBLS {
        (*c).quant_tbl_ptrs[i] = null_mut();
    }
    for i in 0..NUM_HUFF_TBLS {
        (*c).dc_huff_tbl_ptrs[i] = null_mut();
        (*c).ac_huff_tbl_ptrs[i] = null_mut();
    }
    (*c).script_space = null_mut();
    (*c).input_gamma = 1.0;
    (*c).global_state = CSTATE_START;
}

pub unsafe fn suppress_tables(c: *mut Compress, suppress: Boolean) {
    for i in 0..NUM_QUANT_TBLS {
        let q = (*c).quant_tbl_ptrs[i];
        if !q.is_null() {
            (*q).sent_table = suppress;
        }
    }
    for i in 0..NUM_HUFF_TBLS {
        let h = (*c).dc_huff_tbl_ptrs[i];
        if !h.is_null() {
            (*h).sent_table = suppress;
        }
        let h = (*c).ac_huff_tbl_ptrs[i];
        if !h.is_null() {
            (*h).sent_table = suppress;
        }
    }
}

pub unsafe fn finish_compress(c: *mut Compress) {
    if (*c).global_state == CSTATE_SCANNING || (*c).global_state == CSTATE_RAW_OK {
        if (*c).next_scanline < (*c).image_height {
            errexit(c, JERR_TOO_LITTLE_DATA);
        }
        super::master::finish_pass_master(c);
    } else if (*c).global_state != CSTATE_WRCOEFS {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    while (*enc(c)).is_last_pass == FALSE {
        super::master::prepare_for_pass(c);
        for imcu_row in 0..(*c).total_iMCU_rows {
            let p = (*c).progress;
            if !p.is_null() {
                (*p).pass_counter = imcu_row as i32;
                (*p).pass_limit = (*c).total_iMCU_rows as i32;
                if let Some(f) = (*p).progress_monitor {
                    f(c);
                }
            }
            if !super::coef::compress_data(c, null_mut()) {
                errexit(c, JERR_CANT_SUSPEND);
            }
        }
        super::master::finish_pass_master(c);
    }
    super::marker::write_file_trailer(c);
    if let Some(f) = (*(*c).dest).term_destination {
        f(c);
    }
    jpeg_abort(c);
}

pub unsafe fn write_marker(c: *mut Compress, marker: c_int, dataptr: *const u8, datalen: c_uint) {
    check_marker_state(c);
    super::marker::write_marker_header(c, marker, datalen);
    for i in 0..datalen as usize {
        super::marker::emit_byte(c, *dataptr.add(i) as c_int);
    }
}

unsafe fn check_marker_state(c: *mut Compress) {
    let s = (*c).global_state;
    if (*c).next_scanline != 0 || (s != CSTATE_SCANNING && s != CSTATE_RAW_OK && s != CSTATE_WRCOEFS) {
        errexit1(c, JERR_BAD_STATE, s);
    }
}

pub unsafe fn write_m_header(c: *mut Compress, marker: c_int, datalen: c_uint) {
    check_marker_state(c);
    super::marker::write_marker_header(c, marker, datalen);
}

pub unsafe fn write_m_byte(c: *mut Compress, val: c_int) {
    super::marker::emit_byte(c, val);
}

pub unsafe fn write_tables(c: *mut Compress) {
    if (*c).global_state != CSTATE_START {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    if let Some(f) = (*(*c).err).reset_error_mgr {
        f(c);
    }
    if let Some(f) = (*(*c).dest).init_destination {
        f(c);
    }
    // jinit_marker_writer: only its last_restart_interval, which write_tables_only does not use
    super::marker::write_tables_only(c);
    if let Some(f) = (*(*c).dest).term_destination {
        f(c);
    }
}

// ---- jcapistd.c ----------------------------------------------------------------------------------------------------------
pub unsafe fn start_compress(c: *mut Compress, write_all_tables: Boolean) {
    if (*c).global_state != CSTATE_START {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    if write_all_tables != 0 {
        suppress_tables(c, FALSE);
    }
    if let Some(f) = (*(*c).err).reset_error_mgr {
        f(c);
    }
    if let Some(f) = (*(*c).dest).init_destination {
        f(c);
    }
    jinit_compress_master(c);
    super::master::prepare_for_pass(c);
    (*c).next_scanline = 0;
    (*c).global_state = if (*c).raw_data_in != 0 { CSTATE_RAW_OK } else { CSTATE_SCANNING };
}

pub unsafe fn write_scanlines(c: *mut Compress, scanlines: JSampArray, mut num_lines: JDimension) -> JDimension {
    if (*c).global_state != CSTATE_SCANNING {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    if (*c).next_scanline >= (*c).image_height {
        warnms(c, JWRN_TOO_MUCH_DATA);
    }
    let p = (*c).progress;
    if !p.is_null() {
        (*p).pass_counter = (*c).next_scanline as i32;
        (*p).pass_limit = (*c).image_height as i32;
        if let Some(f) = (*p).progress_monitor {
            f(c);
        }
    }
    if (*enc(c)).call_pass_startup != 0 {
        super::master::pass_startup(c);
    }
    let rows_left = (*c).image_height.wrapping_sub((*c).next_scanline);
    if num_lines > rows_left {
        num_lines = rows_left;
    }
    let mut row_ctr: JDimension = 0;
    super::prep::process_data_simple_main(c, scanlines, &mut row_ctr, num_lines);
    (*c).next_scanline = (*c).next_scanline.wrapping_add(row_ctr);
    row_ctr
}

pub unsafe fn write_raw_data(c: *mut Compress, data: JSampImage, num_lines: JDimension) -> JDimension {
    if (*c).global_state != CSTATE_RAW_OK {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    if (*c).next_scanline >= (*c).image_height {
        warnms(c, JWRN_TOO_MUCH_DATA);
        return 0;
    }
    let p = (*c).progress;
    if !p.is_null() {
        (*p).pass_counter = (*c).next_scanline as i32;
        (*p).pass_limit = (*c).image_height as i32;
        if let Some(f) = (*p).progress_monitor {
            f(c);
        }
    }
    if (*enc(c)).call_pass_startup != 0 {
        super::master::pass_startup(c);
    }
    let lines_per_imcu_row = ((*c).max_v_samp_factor * DCTSIZE as c_int) as JDimension;
    if num_lines < lines_per_imcu_row {
        errexit(c, JERR_BUFFER_SIZE);
    }
    if !super::coef::compress_data(c, data) {
        return 0;
    }
    (*c).next_scanline = (*c).next_scanline.wrapping_add(lines_per_imcu_row);
    lines_per_imcu_row
}

// ---- jcparam.c -----------------------------------------------------------------------------------------------------------
pub unsafe fn add_quant_table(c: *mut Compress, which_tbl: c_int, basic_table: *const c_uint, scale_factor: c_int, force_baseline: Boolean) {
    if (*c).global_state != CSTATE_START {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    if which_tbl < 0 || which_tbl >= NUM_QUANT_TBLS as c_int {
        errexit1(c, JERR_DQT_INDEX, which_tbl);
    }
    let qtblptr = &mut (*c).quant_tbl_ptrs[which_tbl as usize] as *mut *mut JQuantTbl;
    if (*qtblptr).is_null() {
        *qtblptr = alloc_quant_table(c);
    }
    let fault = super::fault() == 1;
    for i in 0..DCTSIZE2 {
        let mut temp: i32 = ((*basic_table.add(i) as i32).wrapping_mul(scale_factor).wrapping_add(50)) / 100;
        if temp <= 0 {
            temp = 1;
        }
        if temp > 32767 {
            temp = 32767;
        }
        if force_baseline != 0 && temp > 255 {
            temp = 255;
        }
        // [Debug] RustJpegFault=1 (test only): the luminance table's DC step one larger
        if fault && which_tbl == 0 && i == 0 {
            temp += 1;
        }
        (**qtblptr).quantval[i] = temp as u16;
    }
    (**qtblptr).sent_table = FALSE;
}

static STD_LUMINANCE_QUANT_TBL: [c_uint; DCTSIZE2] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62,
    18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112,
    100, 103, 99,
];
static STD_CHROMINANCE_QUANT_TBL: [c_uint; DCTSIZE2] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99, 47, 66, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];

pub unsafe fn set_linear_quality(c: *mut Compress, scale_factor: c_int, force_baseline: Boolean) {
    add_quant_table(c, 0, STD_LUMINANCE_QUANT_TBL.as_ptr(), scale_factor, force_baseline);
    add_quant_table(c, 1, STD_CHROMINANCE_QUANT_TBL.as_ptr(), scale_factor, force_baseline);
}

pub fn quality_scaling(mut quality: c_int) -> c_int {
    if quality <= 0 {
        quality = 1;
    }
    if quality > 100 {
        quality = 100;
    }
    if quality < 50 {
        5000 / quality
    } else {
        200 - quality * 2
    }
}

pub unsafe fn set_quality(c: *mut Compress, quality: c_int, force_baseline: Boolean) {
    set_linear_quality(c, quality_scaling(quality), force_baseline);
}

unsafe fn add_huff_table(c: *mut Compress, htblptr: *mut *mut JHuffTbl, bits: &[u8; 17], val: &[u8]) {
    if (*htblptr).is_null() {
        *htblptr = alloc_huff_table(c);
    }
    (**htblptr).bits = *bits;
    let mut nsymbols = 0usize;
    for len in 1..=16 {
        nsymbols += bits[len] as usize;
    }
    if nsymbols < 1 || nsymbols > 256 {
        errexit(c, JERR_BAD_HUFF_TABLE);
    }
    core::ptr::copy_nonoverlapping(val.as_ptr(), (**htblptr).huffval.as_mut_ptr(), nsymbols);
    (**htblptr).sent_table = FALSE;
}

static BITS_DC_LUMINANCE: [u8; 17] = [0, 0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
static VAL_DC_LUMINANCE: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
static BITS_DC_CHROMINANCE: [u8; 17] = [0, 0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
static VAL_DC_CHROMINANCE: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
static BITS_AC_LUMINANCE: [u8; 17] = [0, 0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d];
static VAL_AC_LUMINANCE: [u8; 162] = [
    0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07, 0x22, 0x71, 0x14, 0x32, 0x81,
    0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0, 0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18,
    0x19, 0x1a, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
    0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75,
    0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99,
    0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3,
    0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5,
    0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
];
static BITS_AC_CHROMINANCE: [u8; 17] = [0, 0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77];
static VAL_AC_CHROMINANCE: [u8; 162] = [
    0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71, 0x13, 0x22, 0x32, 0x81, 0x08,
    0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0, 0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25,
    0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47,
    0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74,
    0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97,
    0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba,
    0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe2, 0xe3, 0xe4,
    0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
];

unsafe fn std_huff_tables(c: *mut Compress) {
    add_huff_table(c, &mut (*c).dc_huff_tbl_ptrs[0], &BITS_DC_LUMINANCE, &VAL_DC_LUMINANCE);
    add_huff_table(c, &mut (*c).ac_huff_tbl_ptrs[0], &BITS_AC_LUMINANCE, &VAL_AC_LUMINANCE);
    add_huff_table(c, &mut (*c).dc_huff_tbl_ptrs[1], &BITS_DC_CHROMINANCE, &VAL_DC_CHROMINANCE);
    add_huff_table(c, &mut (*c).ac_huff_tbl_ptrs[1], &BITS_AC_CHROMINANCE, &VAL_AC_CHROMINANCE);
}

pub unsafe fn set_defaults(c: *mut Compress) {
    if (*c).global_state != CSTATE_START {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    if (*c).comp_info.is_null() {
        (*c).comp_info = alloc_small(c, JPOOL_PERMANENT, MAX_COMPONENTS * core::mem::size_of::<ComponentInfo>()) as *mut ComponentInfo;
    }
    (*c).data_precision = BITS_IN_JSAMPLE;
    set_quality(c, 75, TRUE);
    std_huff_tables(c);
    for i in 0..NUM_ARITH_TBLS {
        (*c).arith_dc_L[i] = 0;
        (*c).arith_dc_U[i] = 1;
        (*c).arith_ac_K[i] = 5;
    }
    (*c).scan_info = null();
    (*c).num_scans = 0;
    (*c).raw_data_in = FALSE;
    (*c).arith_code = FALSE;
    (*c).optimize_coding = FALSE;
    if (*c).data_precision > 8 {
        (*c).optimize_coding = TRUE;
    }
    (*c).CCIR601_sampling = FALSE;
    (*c).smoothing_factor = 0;
    (*c).dct_method = JDCT_ISLOW;
    (*c).restart_interval = 0;
    (*c).restart_in_rows = 0;
    (*c).JFIF_major_version = 1;
    (*c).JFIF_minor_version = 1;
    (*c).density_unit = 0;
    (*c).X_density = 1;
    (*c).Y_density = 1;
    default_colorspace(c);
}

pub unsafe fn default_colorspace(c: *mut Compress) {
    match (*c).in_color_space {
        JCS_GRAYSCALE => set_colorspace(c, JCS_GRAYSCALE),
        JCS_RGB => set_colorspace(c, JCS_YCBCR),
        JCS_YCBCR => set_colorspace(c, JCS_YCBCR),
        JCS_CMYK => set_colorspace(c, JCS_CMYK),
        JCS_YCCK => set_colorspace(c, JCS_YCCK),
        JCS_UNKNOWN => set_colorspace(c, JCS_UNKNOWN),
        _ => errexit(c, JERR_BAD_IN_COLORSPACE),
    }
}

unsafe fn set_comp(c: *mut Compress, index: usize, id: c_int, hsamp: c_int, vsamp: c_int, quant: c_int, dctbl: c_int, actbl: c_int) {
    let p = (*c).comp_info.add(index);
    (*p).component_id = id;
    (*p).h_samp_factor = hsamp;
    (*p).v_samp_factor = vsamp;
    (*p).quant_tbl_no = quant;
    (*p).dc_tbl_no = dctbl;
    (*p).ac_tbl_no = actbl;
}

pub unsafe fn set_colorspace(c: *mut Compress, colorspace: c_int) {
    if (*c).global_state != CSTATE_START {
        errexit1(c, JERR_BAD_STATE, (*c).global_state);
    }
    (*c).jpeg_color_space = colorspace;
    (*c).write_JFIF_header = FALSE;
    (*c).write_Adobe_marker = FALSE;
    match colorspace {
        JCS_GRAYSCALE => {
            (*c).write_JFIF_header = TRUE;
            (*c).num_components = 1;
            set_comp(c, 0, 1, 1, 1, 0, 0, 0);
        }
        JCS_RGB => {
            (*c).write_Adobe_marker = TRUE;
            (*c).num_components = 3;
            set_comp(c, 0, 0x52, 1, 1, 0, 0, 0);
            set_comp(c, 1, 0x47, 1, 1, 0, 0, 0);
            set_comp(c, 2, 0x42, 1, 1, 0, 0, 0);
        }
        JCS_YCBCR => {
            (*c).write_JFIF_header = TRUE;
            (*c).num_components = 3;
            set_comp(c, 0, 1, 2, 2, 0, 0, 0);
            set_comp(c, 1, 2, 1, 1, 1, 1, 1);
            set_comp(c, 2, 3, 1, 1, 1, 1, 1);
        }
        JCS_CMYK => {
            (*c).write_Adobe_marker = TRUE;
            (*c).num_components = 4;
            set_comp(c, 0, 0x43, 1, 1, 0, 0, 0);
            set_comp(c, 1, 0x4D, 1, 1, 0, 0, 0);
            set_comp(c, 2, 0x59, 1, 1, 0, 0, 0);
            set_comp(c, 3, 0x4B, 1, 1, 0, 0, 0);
        }
        JCS_YCCK => {
            (*c).write_Adobe_marker = TRUE;
            (*c).num_components = 4;
            set_comp(c, 0, 1, 2, 2, 0, 0, 0);
            set_comp(c, 1, 2, 1, 1, 1, 1, 1);
            set_comp(c, 2, 3, 1, 1, 1, 1, 1);
            set_comp(c, 3, 4, 2, 2, 0, 0, 0);
        }
        JCS_UNKNOWN => {
            (*c).num_components = (*c).input_components;
            if (*c).num_components < 1 || (*c).num_components > MAX_COMPONENTS as c_int {
                errexit2(c, JERR_COMPONENT_COUNT, (*c).num_components, MAX_COMPONENTS as c_int);
            }
            for ci in 0..(*c).num_components {
                set_comp(c, ci as usize, ci, 1, 1, 0, 0, 0);
            }
        }
        _ => errexit(c, JERR_BAD_J_COLORSPACE),
    }
}

// ---- jdatadst.c ----------------------------------------------------------------------------------------------------------
#[repr(C)]
struct StdioDest {
    pub_: DestMgr,
    outfile: *mut c_void,
    buffer: *mut u8,
}
const OUTPUT_BUF_SIZE: usize = 4096;

unsafe extern "C" fn init_destination(c: *mut Compress) {
    let dest = (*c).dest as *mut StdioDest;
    (*dest).buffer = alloc_small(c, JPOOL_IMAGE, OUTPUT_BUF_SIZE);
    (*dest).pub_.next_output_byte = (*dest).buffer;
    (*dest).pub_.free_in_buffer = OUTPUT_BUF_SIZE;
}

unsafe extern "C" fn empty_output_buffer(c: *mut Compress) -> Boolean {
    let dest = (*c).dest as *mut StdioDest;
    if fwrite((*dest).buffer as *const c_void, 1, OUTPUT_BUF_SIZE, (*dest).outfile) != OUTPUT_BUF_SIZE {
        errexit(c, JERR_FILE_WRITE);
    }
    (*dest).pub_.next_output_byte = (*dest).buffer;
    (*dest).pub_.free_in_buffer = OUTPUT_BUF_SIZE;
    TRUE
}

unsafe extern "C" fn term_destination(c: *mut Compress) {
    let dest = (*c).dest as *mut StdioDest;
    let mut datacount = OUTPUT_BUF_SIZE - (*dest).pub_.free_in_buffer;
    // [Debug] RustJpegFault=3 (test only, the file write alone): the file's last byte is not written
    if super::fault() == 3 && datacount > 0 {
        datacount -= 1;
    }
    if datacount > 0 && fwrite((*dest).buffer as *const c_void, 1, datacount, (*dest).outfile) != datacount {
        errexit(c, JERR_FILE_WRITE);
    }
    fflush((*dest).outfile);
    if ferror((*dest).outfile) != 0 {
        errexit(c, JERR_FILE_WRITE);
    }
}

pub unsafe fn stdio_dest(c: *mut Compress, outfile: *mut c_void) {
    if (*c).dest.is_null() {
        (*c).dest = alloc_small(c, JPOOL_PERMANENT, core::mem::size_of::<StdioDest>()) as *mut DestMgr;
    }
    let dest = (*c).dest as *mut StdioDest;
    (*dest).pub_.init_destination = Some(init_destination);
    (*dest).pub_.empty_output_buffer = Some(empty_output_buffer);
    (*dest).pub_.term_destination = Some(term_destination);
    (*dest).outfile = outfile;
}
