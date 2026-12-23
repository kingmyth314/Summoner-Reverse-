//! The coefficient buffer controller (jccoefct.c): the single-pass form and the whole-image form for optimised
//! tables and multi-scan files. Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::err::*;
use super::master::*;
use super::mem::*;
use super::messages::*;
use super::types::*;
use core::ffi::{c_int, c_long};

unsafe fn start_imcu_row(c: *mut Compress) {
    let e = enc(c);
    if (*c).comps_in_scan > 1 {
        (*e).mcu_rows_per_imcu_row = 1;
    } else if (*e).imcu_row_num < (*c).total_iMCU_rows - 1 {
        (*e).mcu_rows_per_imcu_row = (*(*c).cur_comp_info[0]).v_samp_factor;
    } else {
        (*e).mcu_rows_per_imcu_row = (*(*c).cur_comp_info[0]).last_row_height;
    }
    (*e).mcu_ctr = 0;
    (*e).mcu_vert_offset = 0;
}

pub unsafe fn start_pass_coef(c: *mut Compress, mode: u8) {
    let e = enc(c);
    (*e).imcu_row_num = 0;
    start_imcu_row(c);
    let full = !(*e).whole_image[0].is_null();
    if (mode == COEF_PASS_THRU) == full {
        errexit(c, JERR_BAD_BUFFER_MODE);
    }
    (*e).coef_mode = mode;
}

/// coef->pub.compress_data.
pub unsafe fn compress_data(c: *mut Compress, input_buf: JSampImage) -> bool {
    match (*enc(c)).coef_mode {
        COEF_PASS_THRU => compress_pass_thru(c, input_buf),
        COEF_FIRST_PASS => compress_first_pass(c, input_buf),
        _ => compress_output(c),
    }
}

#[inline]
unsafe fn jzero_blocks(p: JBlockRow, n: usize) {
    core::ptr::write_bytes(p, 0, n);
}

unsafe fn compress_pass_thru(c: *mut Compress, input_buf: JSampImage) -> bool {
    let e = enc(c);
    let last_mcu_col = (*c).MCUs_per_row - 1;
    let last_imcu_row = (*c).total_iMCU_rows - 1;
    let mut yoffset = (*e).mcu_vert_offset;
    while yoffset < (*e).mcu_rows_per_imcu_row {
        let mut mcu_col_num = (*e).mcu_ctr;
        while mcu_col_num <= last_mcu_col {
            let mut blkn = 0usize;
            for ci in 0..(*c).comps_in_scan as usize {
                let p = (*c).cur_comp_info[ci];
                let blockcnt = if mcu_col_num < last_mcu_col { (*p).MCU_width } else { (*p).last_col_width };
                let xpos = mcu_col_num * (*p).MCU_sample_width as u32;
                let mut ypos = yoffset as u32 * DCTSIZE as u32;
                for yindex in 0..(*p).MCU_height {
                    if (*e).imcu_row_num < last_imcu_row || yoffset + yindex < (*p).last_row_height {
                        super::dct::forward_dct(c, p, *input_buf.add((*p).component_index as usize), (*e).mcu_buffer[blkn], ypos, xpos, blockcnt as u32);
                        if blockcnt < (*p).MCU_width {
                            jzero_blocks((*e).mcu_buffer[blkn + blockcnt as usize], ((*p).MCU_width - blockcnt) as usize);
                            for bi in blockcnt as usize..(*p).MCU_width as usize {
                                (*(*e).mcu_buffer[blkn + bi])[0] = (*(*e).mcu_buffer[blkn + bi - 1])[0];
                            }
                        }
                    } else {
                        jzero_blocks((*e).mcu_buffer[blkn], (*p).MCU_width as usize);
                        for bi in 0..(*p).MCU_width as usize {
                            (*(*e).mcu_buffer[blkn + bi])[0] = (*(*e).mcu_buffer[blkn - 1])[0];
                        }
                    }
                    blkn += (*p).MCU_width as usize;
                    ypos += DCTSIZE as u32;
                }
            }
            if !super::huff::encode_mcu(c, (*e).mcu_buffer.as_mut_ptr()) {
                (*e).mcu_vert_offset = yoffset;
                (*e).mcu_ctr = mcu_col_num;
                return false;
            }
            mcu_col_num += 1;
        }
        (*e).mcu_ctr = 0;
        yoffset += 1;
    }
    (*e).imcu_row_num += 1;
    start_imcu_row(c);
    true
}

unsafe fn compress_first_pass(c: *mut Compress, input_buf: JSampImage) -> bool {
    let e = enc(c);
    let last_imcu_row = (*c).total_iMCU_rows - 1;
    for ci in 0..(*c).num_components as usize {
        let p = (*c).comp_info.add(ci);
        let buffer = (*e).whole_image[ci].add(((*e).imcu_row_num * (*p).v_samp_factor as u32) as usize);
        let block_rows = if (*e).imcu_row_num < last_imcu_row {
            (*p).v_samp_factor
        } else {
            let mut b = ((*p).height_in_blocks % (*p).v_samp_factor as u32) as c_int;
            if b == 0 {
                b = (*p).v_samp_factor;
            }
            b
        };
        let mut blocks_across = (*p).width_in_blocks;
        let h_samp_factor = (*p).h_samp_factor;
        let mut ndummy = (blocks_across % h_samp_factor as u32) as c_int;
        if ndummy > 0 {
            ndummy = h_samp_factor - ndummy;
        }
        for block_row in 0..block_rows {
            let mut thisblockrow = *buffer.add(block_row as usize);
            super::dct::forward_dct(c, p, *input_buf.add(ci), thisblockrow, block_row as u32 * DCTSIZE as u32, 0, blocks_across);
            if ndummy > 0 {
                thisblockrow = thisblockrow.add(blocks_across as usize);
                jzero_blocks(thisblockrow, ndummy as usize);
                let last_dc = (*thisblockrow.offset(-1))[0];
                for bi in 0..ndummy as usize {
                    (*thisblockrow.add(bi))[0] = last_dc;
                }
            }
        }
        if (*e).imcu_row_num == last_imcu_row {
            blocks_across += ndummy as u32;
            let mcus_across = blocks_across / h_samp_factor as u32;
            for block_row in block_rows..(*p).v_samp_factor {
                let mut thisblockrow = *buffer.add(block_row as usize);
                let mut lastblockrow = *buffer.add(block_row as usize - 1);
                jzero_blocks(thisblockrow, blocks_across as usize);
                for _ in 0..mcus_across {
                    let last_dc = (*lastblockrow.add(h_samp_factor as usize - 1))[0];
                    for bi in 0..h_samp_factor as usize {
                        (*thisblockrow.add(bi))[0] = last_dc;
                    }
                    thisblockrow = thisblockrow.add(h_samp_factor as usize);
                    lastblockrow = lastblockrow.add(h_samp_factor as usize);
                }
            }
        }
    }
    compress_output(c)
}

unsafe fn compress_output(c: *mut Compress) -> bool {
    let e = enc(c);
    let mut buffer: [JBlockArray; MAX_COMPS_IN_SCAN] = [core::ptr::null_mut(); MAX_COMPS_IN_SCAN];
    for ci in 0..(*c).comps_in_scan as usize {
        let p = (*c).cur_comp_info[ci];
        buffer[ci] = (*e).whole_image[(*p).component_index as usize].add(((*e).imcu_row_num * (*p).v_samp_factor as u32) as usize);
    }
    let mut yoffset = (*e).mcu_vert_offset;
    while yoffset < (*e).mcu_rows_per_imcu_row {
        let mut mcu_col_num = (*e).mcu_ctr;
        while mcu_col_num < (*c).MCUs_per_row {
            let mut blkn = 0usize;
            for ci in 0..(*c).comps_in_scan as usize {
                let p = (*c).cur_comp_info[ci];
                let start_col = mcu_col_num as usize * (*p).MCU_width as usize;
                for yindex in 0..(*p).MCU_height {
                    let mut bp = (*buffer[ci].add((yindex + yoffset) as usize)).add(start_col);
                    for _ in 0..(*p).MCU_width {
                        (*e).mcu_buffer[blkn] = bp;
                        blkn += 1;
                        bp = bp.add(1);
                    }
                }
            }
            if !super::huff::encode_mcu(c, (*e).mcu_buffer.as_mut_ptr()) {
                (*e).mcu_vert_offset = yoffset;
                (*e).mcu_ctr = mcu_col_num;
                return false;
            }
            mcu_col_num += 1;
        }
        (*e).mcu_ctr = 0;
        yoffset += 1;
    }
    (*e).imcu_row_num += 1;
    start_imcu_row(c);
    true
}

pub unsafe fn jinit_c_coef_controller(c: *mut Compress, need_full_buffer: bool) {
    let e = enc(c);
    if need_full_buffer {
        for ci in 0..(*c).num_components as usize {
            let p = (*c).comp_info.add(ci);
            (*e).whole_image[ci] = alloc_barray(
                c,
                JPOOL_IMAGE,
                jround_up((*p).width_in_blocks as c_long, (*p).h_samp_factor as c_long) as JDimension,
                jround_up((*p).height_in_blocks as c_long, (*p).v_samp_factor as c_long) as JDimension,
            );
        }
    } else {
        let buffer = alloc_large(c, JPOOL_IMAGE, C_MAX_BLOCKS_IN_MCU * core::mem::size_of::<JBlock>()) as JBlockRow;
        for i in 0..C_MAX_BLOCKS_IN_MCU {
            (*e).mcu_buffer[i] = buffer.add(i);
        }
        (*e).whole_image[0] = core::ptr::null_mut();
    }
}
