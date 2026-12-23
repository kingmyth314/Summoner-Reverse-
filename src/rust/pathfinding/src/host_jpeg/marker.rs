//! The marker writer (jcmarker.c), without the arithmetic-coding DAC marker (arith_code ends earlier, in
//! jinit_compress_master). Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::err::*;
use super::master::enc;
use super::messages::*;
use super::types::*;
use core::ffi::{c_int, c_uint};

const M_SOF0: c_int = 0xc0;
const M_SOF1: c_int = 0xc1;
const M_SOF2: c_int = 0xc2;
const M_DHT: c_int = 0xc4;
const M_SOI: c_int = 0xd8;
const M_EOI: c_int = 0xd9;
const M_SOS: c_int = 0xda;
const M_DQT: c_int = 0xdb;
const M_DRI: c_int = 0xdd;
const M_APP0: c_int = 0xe0;
const M_APP14: c_int = 0xee;

pub unsafe fn emit_byte(c: *mut Compress, val: c_int) {
    let dest = (*c).dest;
    *(*dest).next_output_byte = val as u8;
    (*dest).next_output_byte = (*dest).next_output_byte.add(1);
    (*dest).free_in_buffer -= 1;
    if (*dest).free_in_buffer == 0 {
        let ok = match (*dest).empty_output_buffer {
            Some(f) => f(c),
            None => FALSE,
        };
        if ok == 0 {
            errexit(c, JERR_CANT_SUSPEND);
        }
    }
}

unsafe fn emit_marker(c: *mut Compress, mark: c_int) {
    emit_byte(c, 0xFF);
    emit_byte(c, mark);
}

unsafe fn emit_2bytes(c: *mut Compress, value: c_int) {
    emit_byte(c, (value >> 8) & 0xFF);
    emit_byte(c, value & 0xFF);
}

unsafe fn emit_dqt(c: *mut Compress, index: c_int) -> c_int {
    let qtbl = (*c).quant_tbl_ptrs[index as usize];
    if qtbl.is_null() {
        errexit1(c, JERR_NO_QUANT_TABLE, index);
    }
    let mut prec = 0;
    for i in 0..DCTSIZE2 {
        if (*qtbl).quantval[i] > 255 {
            prec = 1;
        }
    }
    if (*qtbl).sent_table == 0 {
        emit_marker(c, M_DQT);
        emit_2bytes(c, if prec != 0 { DCTSIZE2 as c_int * 2 + 1 + 2 } else { DCTSIZE2 as c_int + 1 + 2 });
        emit_byte(c, index + (prec << 4));
        for i in 0..DCTSIZE2 {
            let qval = (*qtbl).quantval[NATURAL_ORDER[i]] as c_uint;
            if prec != 0 {
                emit_byte(c, (qval >> 8) as c_int);
            }
            emit_byte(c, (qval & 0xFF) as c_int);
        }
        (*qtbl).sent_table = TRUE;
    }
    prec
}

unsafe fn emit_dht(c: *mut Compress, mut index: c_int, is_ac: bool) {
    let htbl = if is_ac {
        let h = (*c).ac_huff_tbl_ptrs[index as usize];
        index += 0x10;
        h
    } else {
        (*c).dc_huff_tbl_ptrs[index as usize]
    };
    if htbl.is_null() {
        errexit1(c, JERR_NO_HUFF_TABLE, index);
    }
    if (*htbl).sent_table == 0 {
        emit_marker(c, M_DHT);
        let mut length = 0;
        for i in 1..=16 {
            length += (*htbl).bits[i] as c_int;
        }
        emit_2bytes(c, length + 2 + 1 + 16);
        emit_byte(c, index);
        for i in 1..=16 {
            emit_byte(c, (*htbl).bits[i] as c_int);
        }
        for i in 0..length as usize {
            emit_byte(c, (*htbl).huffval[i] as c_int);
        }
        (*htbl).sent_table = TRUE;
    }
}

unsafe fn emit_dri(c: *mut Compress) {
    emit_marker(c, M_DRI);
    emit_2bytes(c, 4);
    emit_2bytes(c, (*c).restart_interval as c_int);
}

unsafe fn emit_sof(c: *mut Compress, code: c_int) {
    emit_marker(c, code);
    emit_2bytes(c, 3 * (*c).num_components + 2 + 5 + 1);
    if (*c).image_height as i32 > 65535 || (*c).image_width as i32 > 65535 {
        errexit1(c, JERR_IMAGE_TOO_BIG, 65535);
    }
    emit_byte(c, (*c).data_precision);
    emit_2bytes(c, (*c).image_height as c_int);
    emit_2bytes(c, (*c).image_width as c_int);
    emit_byte(c, (*c).num_components);
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        emit_byte(c, (*p).component_id);
        emit_byte(c, ((*p).h_samp_factor << 4) + (*p).v_samp_factor);
        emit_byte(c, (*p).quant_tbl_no);
    }
}

unsafe fn emit_sos(c: *mut Compress) {
    emit_marker(c, M_SOS);
    emit_2bytes(c, 2 * (*c).comps_in_scan + 2 + 1 + 3);
    emit_byte(c, (*c).comps_in_scan);
    for i in 0..(*c).comps_in_scan as usize {
        let p = (*c).cur_comp_info[i];
        emit_byte(c, (*p).component_id);
        let mut td = (*p).dc_tbl_no;
        let mut ta = (*p).ac_tbl_no;
        if (*c).progressive_mode != 0 {
            if (*c).Ss == 0 {
                ta = 0;
                if (*c).Ah != 0 && (*c).arith_code == 0 {
                    td = 0;
                }
            } else {
                td = 0;
            }
        }
        emit_byte(c, (td << 4) + ta);
    }
    emit_byte(c, (*c).Ss);
    emit_byte(c, (*c).Se);
    emit_byte(c, ((*c).Ah << 4) + (*c).Al);
}

unsafe fn emit_jfif_app0(c: *mut Compress) {
    emit_marker(c, M_APP0);
    emit_2bytes(c, 2 + 4 + 1 + 2 + 1 + 2 + 2 + 1 + 1);
    emit_byte(c, 0x4A);
    emit_byte(c, 0x46);
    emit_byte(c, 0x49);
    emit_byte(c, 0x46);
    emit_byte(c, 0);
    emit_byte(c, (*c).JFIF_major_version as c_int);
    emit_byte(c, (*c).JFIF_minor_version as c_int);
    emit_byte(c, (*c).density_unit as c_int);
    emit_2bytes(c, (*c).X_density as c_int);
    emit_2bytes(c, (*c).Y_density as c_int);
    emit_byte(c, 0);
    emit_byte(c, 0);
}

unsafe fn emit_adobe_app14(c: *mut Compress) {
    emit_marker(c, M_APP14);
    emit_2bytes(c, 2 + 5 + 2 + 2 + 2 + 1);
    emit_byte(c, 0x41);
    emit_byte(c, 0x64);
    emit_byte(c, 0x6F);
    emit_byte(c, 0x62);
    emit_byte(c, 0x65);
    emit_2bytes(c, 100);
    emit_2bytes(c, 0);
    emit_2bytes(c, 0);
    emit_byte(
        c,
        match (*c).jpeg_color_space {
            JCS_YCBCR => 1,
            JCS_YCCK => 2,
            _ => 0,
        },
    );
}

pub unsafe fn write_marker_header(c: *mut Compress, marker: c_int, datalen: c_uint) {
    if datalen > 65533 {
        errexit(c, JERR_BAD_LENGTH);
    }
    emit_marker(c, marker);
    emit_2bytes(c, (datalen + 2) as c_int);
}

pub unsafe fn write_file_header(c: *mut Compress) {
    emit_marker(c, M_SOI);
    (*enc(c)).last_restart_interval = 0;
    if (*c).write_JFIF_header != 0 {
        emit_jfif_app0(c);
    }
    if (*c).write_Adobe_marker != 0 {
        emit_adobe_app14(c);
    }
}

pub unsafe fn write_frame_header(c: *mut Compress) {
    let mut prec = 0;
    for ci in 0..(*c).num_components as usize {
        prec += emit_dqt(c, (*(*c).comp_info.add(ci)).quant_tbl_no);
    }
    let mut is_baseline;
    if (*c).arith_code != 0 || (*c).progressive_mode != 0 || (*c).data_precision != 8 {
        is_baseline = false;
    } else {
        is_baseline = true;
        for ci in 0..(*c).num_components as usize {
            let p = (*c).comp_info.add(ci);
            if (*p).dc_tbl_no > 1 || (*p).ac_tbl_no > 1 {
                is_baseline = false;
            }
        }
        if prec != 0 && is_baseline {
            is_baseline = false;
            tracems(c, 0, JTRC_16BIT_TABLES);
        }
    }
    if (*c).progressive_mode != 0 {
        emit_sof(c, M_SOF2);
    } else if is_baseline {
        emit_sof(c, M_SOF0);
    } else {
        emit_sof(c, M_SOF1);
    }
}

pub unsafe fn write_scan_header(c: *mut Compress) {
    for i in 0..(*c).comps_in_scan as usize {
        let p = (*c).cur_comp_info[i];
        if (*c).progressive_mode != 0 {
            if (*c).Ss == 0 {
                if (*c).Ah == 0 {
                    emit_dht(c, (*p).dc_tbl_no, false);
                }
            } else {
                emit_dht(c, (*p).ac_tbl_no, true);
            }
        } else {
            emit_dht(c, (*p).dc_tbl_no, false);
            emit_dht(c, (*p).ac_tbl_no, true);
        }
    }
    let m = enc(c);
    if (*c).restart_interval != (*m).last_restart_interval {
        emit_dri(c);
        (*m).last_restart_interval = (*c).restart_interval;
    }
    emit_sos(c);
}

pub unsafe fn write_file_trailer(c: *mut Compress) {
    emit_marker(c, M_EOI);
}

pub unsafe fn write_tables_only(c: *mut Compress) {
    emit_marker(c, M_SOI);
    for i in 0..NUM_QUANT_TBLS {
        if !(*c).quant_tbl_ptrs[i].is_null() {
            emit_dqt(c, i as c_int);
        }
    }
    if (*c).arith_code == 0 {
        for i in 0..NUM_HUFF_TBLS {
            if !(*c).dc_huff_tbl_ptrs[i].is_null() {
                emit_dht(c, i as c_int, false);
            }
            if !(*c).ac_huff_tbl_ptrs[i].is_null() {
                emit_dht(c, i as c_int, true);
            }
        }
    }
    emit_marker(c, M_EOI);
}
