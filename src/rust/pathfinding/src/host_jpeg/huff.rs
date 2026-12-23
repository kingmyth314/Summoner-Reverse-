//! The sequential Huffman entropy encoder (jchuff.c): the output pass, the statistics pass and the optimal tables.
//! Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::api::alloc_huff_table;
use super::err::*;
use super::master::*;
use super::mem::*;
use super::messages::*;
use super::types::*;
use core::ffi::{c_int, c_long};

const MAX_COEF_BITS: c_int = 10;

/// c_derived_tbl.
#[repr(C)]
pub struct Derived {
    pub ehufco: [u32; 256],
    pub ehufsi: [i8; 256],
}

pub unsafe fn start_pass_huff(c: *mut Compress, gather_statistics: bool) {
    let e = enc(c);
    (*e).gather = gather_statistics;
    for ci in 0..(*c).comps_in_scan as usize {
        let p = (*c).cur_comp_info[ci];
        let dctbl = (*p).dc_tbl_no;
        let actbl = (*p).ac_tbl_no;
        if gather_statistics {
            if dctbl < 0 || dctbl >= NUM_HUFF_TBLS as c_int {
                errexit1(c, JERR_NO_HUFF_TABLE, dctbl);
            }
            if actbl < 0 || actbl >= NUM_HUFF_TBLS as c_int {
                errexit1(c, JERR_NO_HUFF_TABLE, actbl);
            }
            if (*e).dc_count_ptrs[dctbl as usize].is_null() {
                (*e).dc_count_ptrs[dctbl as usize] = alloc_small(c, JPOOL_IMAGE, 257 * 4) as *mut c_long;
            }
            core::ptr::write_bytes((*e).dc_count_ptrs[dctbl as usize], 0, 257);
            if (*e).ac_count_ptrs[actbl as usize].is_null() {
                (*e).ac_count_ptrs[actbl as usize] = alloc_small(c, JPOOL_IMAGE, 257 * 4) as *mut c_long;
            }
            core::ptr::write_bytes((*e).ac_count_ptrs[actbl as usize], 0, 257);
        } else {
            make_c_derived_tbl(c, true, dctbl, &mut (*e).dc_derived_tbls);
            make_c_derived_tbl(c, false, actbl, &mut (*e).ac_derived_tbls);
        }
        (*e).saved.last_dc_val[ci] = 0;
    }
    (*e).saved.put_buffer = 0;
    (*e).saved.put_bits = 0;
    (*e).restarts_to_go = (*c).restart_interval;
    (*e).next_restart_num = 0;
}

unsafe fn make_c_derived_tbl(c: *mut Compress, is_dc: bool, tblno: c_int, tbls: &mut [*mut Derived; NUM_HUFF_TBLS]) {
    if tblno < 0 || tblno >= NUM_HUFF_TBLS as c_int {
        errexit1(c, JERR_NO_HUFF_TABLE, tblno);
    }
    let htbl = if is_dc { (*c).dc_huff_tbl_ptrs[tblno as usize] } else { (*c).ac_huff_tbl_ptrs[tblno as usize] };
    if htbl.is_null() {
        errexit1(c, JERR_NO_HUFF_TABLE, tblno);
    }
    let pd = &mut tbls[tblno as usize];
    if pd.is_null() {
        *pd = alloc_small(c, JPOOL_IMAGE, core::mem::size_of::<Derived>()) as *mut Derived;
    }
    let dtbl = *pd;
    let mut huffsize = [0i8; 257];
    let mut huffcode = [0u32; 257];
    let mut p = 0usize;
    for l in 1..=16usize {
        let mut i = (*htbl).bits[l] as c_int;
        if i < 0 || p as c_int + i > 256 {
            errexit(c, JERR_BAD_HUFF_TABLE);
        }
        while i > 0 {
            i -= 1;
            huffsize[p] = l as i8;
            p += 1;
        }
    }
    huffsize[p] = 0;
    let lastp = p;
    let mut code: u32 = 0;
    let mut si = huffsize[0] as c_int;
    p = 0;
    while huffsize[p] != 0 {
        while huffsize[p] as c_int == si {
            huffcode[p] = code;
            p += 1;
            code = code.wrapping_add(1);
        }
        if code as i32 >= (1i32 << si) {
            errexit(c, JERR_BAD_HUFF_TABLE);
        }
        code <<= 1;
        si += 1;
    }
    (*dtbl).ehufsi = [0; 256];
    let maxsymbol = if is_dc { 15 } else { 255 };
    for p in 0..lastp {
        let i = (*htbl).huffval[p] as c_int;
        if i > maxsymbol || (*dtbl).ehufsi[i as usize] != 0 {
            errexit(c, JERR_BAD_HUFF_TABLE);
        }
        (*dtbl).ehufco[i as usize] = huffcode[p];
        (*dtbl).ehufsi[i as usize] = huffsize[p];
    }
}

/// working_state.
struct Working {
    next_output_byte: *mut u8,
    free_in_buffer: usize,
    cur: Savable,
    cinfo: *mut Compress,
    fault: bool,
}

impl Working {
    #[inline]
    unsafe fn emit_byte(&mut self, val: c_int) -> bool {
        *self.next_output_byte = val as u8;
        self.next_output_byte = self.next_output_byte.add(1);
        self.free_in_buffer -= 1;
        if self.free_in_buffer == 0 {
            return self.dump_buffer();
        }
        true
    }

    unsafe fn dump_buffer(&mut self) -> bool {
        let dest = (*self.cinfo).dest;
        let ok = match (*dest).empty_output_buffer {
            Some(f) => f(self.cinfo),
            None => FALSE,
        };
        if ok == 0 {
            return false;
        }
        self.next_output_byte = (*dest).next_output_byte;
        self.free_in_buffer = (*dest).free_in_buffer;
        true
    }

    #[inline]
    unsafe fn emit_bits(&mut self, code: u32, size: c_int) -> bool {
        let mut put_buffer = code as i32;
        let mut put_bits = self.cur.put_bits;
        if size == 0 {
            errexit(self.cinfo, JERR_HUFF_MISSING_CODE);
        }
        put_buffer &= (1i32 << size) - 1;
        put_bits += size;
        put_buffer <<= 24 - put_bits;
        put_buffer |= self.cur.put_buffer;
        while put_bits >= 8 {
            let ch = (put_buffer >> 16) & 0xFF;
            if !self.emit_byte(ch) {
                return false;
            }
            // [Debug] RustJpegFault=2 (test only): the 0x00 stuffed after a 0xFF data byte is left out
            if ch == 0xFF && !self.fault && !self.emit_byte(0) {
                return false;
            }
            put_buffer <<= 8;
            put_bits -= 8;
        }
        self.cur.put_buffer = put_buffer;
        self.cur.put_bits = put_bits;
        true
    }

    unsafe fn flush_bits(&mut self) -> bool {
        if !self.emit_bits(0x7F, 7) {
            return false;
        }
        self.cur.put_buffer = 0;
        self.cur.put_bits = 0;
        true
    }

    unsafe fn encode_one_block(&mut self, block: *const JCoef, last_dc_val: c_int, dctbl: *const Derived, actbl: *const Derived) -> bool {
        let mut temp = *block as c_int - last_dc_val;
        let mut temp2 = temp;
        if temp < 0 {
            temp = -temp;
            temp2 -= 1;
        }
        let mut nbits = 0;
        while temp != 0 {
            nbits += 1;
            temp >>= 1;
        }
        if nbits > MAX_COEF_BITS + 1 {
            errexit(self.cinfo, JERR_BAD_DCT_COEF);
        }
        if !self.emit_bits((*dctbl).ehufco[nbits as usize], (*dctbl).ehufsi[nbits as usize] as c_int) {
            return false;
        }
        if nbits != 0 && !self.emit_bits(temp2 as u32, nbits) {
            return false;
        }
        let mut r = 0;
        for k in 1..DCTSIZE2 {
            temp = *block.add(NATURAL_ORDER[k]) as c_int;
            if temp == 0 {
                r += 1;
            } else {
                while r > 15 {
                    if !self.emit_bits((*actbl).ehufco[0xF0], (*actbl).ehufsi[0xF0] as c_int) {
                        return false;
                    }
                    r -= 16;
                }
                temp2 = temp;
                if temp < 0 {
                    temp = -temp;
                    temp2 -= 1;
                }
                nbits = 1;
                loop {
                    temp >>= 1;
                    if temp == 0 {
                        break;
                    }
                    nbits += 1;
                }
                if nbits > MAX_COEF_BITS {
                    errexit(self.cinfo, JERR_BAD_DCT_COEF);
                }
                let i = ((r << 4) + nbits) as usize;
                if !self.emit_bits((*actbl).ehufco[i], (*actbl).ehufsi[i] as c_int) {
                    return false;
                }
                if !self.emit_bits(temp2 as u32, nbits) {
                    return false;
                }
                r = 0;
            }
        }
        if r > 0 && !self.emit_bits((*actbl).ehufco[0], (*actbl).ehufsi[0] as c_int) {
            return false;
        }
        true
    }

    unsafe fn emit_restart(&mut self, restart_num: c_int) -> bool {
        if !self.flush_bits() {
            return false;
        }
        if !self.emit_byte(0xFF) {
            return false;
        }
        if !self.emit_byte(0xD0 + restart_num) {
            return false;
        }
        for ci in 0..(*self.cinfo).comps_in_scan as usize {
            self.cur.last_dc_val[ci] = 0;
        }
        true
    }
}

unsafe fn working(c: *mut Compress) -> Working {
    Working {
        next_output_byte: (*(*c).dest).next_output_byte,
        free_in_buffer: (*(*c).dest).free_in_buffer,
        cur: (*enc(c)).saved,
        cinfo: c,
        fault: super::fault() == 2,
    }
}

/// entropy->encode_mcu.
pub unsafe fn encode_mcu(c: *mut Compress, mcu_data: *mut JBlockRow) -> bool {
    if (*enc(c)).gather {
        encode_mcu_gather(c, mcu_data)
    } else {
        encode_mcu_huff(c, mcu_data)
    }
}

/// entropy->finish_pass.
pub unsafe fn finish_pass(c: *mut Compress) {
    if (*enc(c)).gather {
        finish_pass_gather(c)
    } else {
        finish_pass_huff(c)
    }
}

unsafe fn encode_mcu_huff(c: *mut Compress, mcu_data: *mut JBlockRow) -> bool {
    let e = enc(c);
    let mut state = working(c);
    if (*c).restart_interval != 0 && (*e).restarts_to_go == 0 && !state.emit_restart((*e).next_restart_num) {
        return false;
    }
    for blkn in 0..(*c).blocks_in_MCU as usize {
        let ci = (*c).MCU_membership[blkn] as usize;
        let p = (*c).cur_comp_info[ci];
        let block = (**mcu_data.add(blkn)).as_ptr();
        if !state.encode_one_block(block, state.cur.last_dc_val[ci], (*e).dc_derived_tbls[(*p).dc_tbl_no as usize], (*e).ac_derived_tbls[(*p).ac_tbl_no as usize]) {
            return false;
        }
        state.cur.last_dc_val[ci] = *block as c_int;
    }
    (*(*c).dest).next_output_byte = state.next_output_byte;
    (*(*c).dest).free_in_buffer = state.free_in_buffer;
    (*e).saved = state.cur;
    if (*c).restart_interval != 0 {
        if (*e).restarts_to_go == 0 {
            (*e).restarts_to_go = (*c).restart_interval;
            (*e).next_restart_num += 1;
            (*e).next_restart_num &= 7;
        }
        (*e).restarts_to_go -= 1;
    }
    true
}

unsafe fn finish_pass_huff(c: *mut Compress) {
    let e = enc(c);
    let mut state = working(c);
    if !state.flush_bits() {
        errexit(c, JERR_CANT_SUSPEND);
    }
    (*(*c).dest).next_output_byte = state.next_output_byte;
    (*(*c).dest).free_in_buffer = state.free_in_buffer;
    (*e).saved = state.cur;
}

unsafe fn htest_one_block(c: *mut Compress, block: *const JCoef, last_dc_val: c_int, dc_counts: *mut c_long, ac_counts: *mut c_long) {
    let mut temp = *block as c_int - last_dc_val;
    if temp < 0 {
        temp = -temp;
    }
    let mut nbits = 0;
    while temp != 0 {
        nbits += 1;
        temp >>= 1;
    }
    if nbits > MAX_COEF_BITS + 1 {
        errexit(c, JERR_BAD_DCT_COEF);
    }
    *dc_counts.add(nbits as usize) += 1;
    let mut r = 0;
    for k in 1..DCTSIZE2 {
        temp = *block.add(NATURAL_ORDER[k]) as c_int;
        if temp == 0 {
            r += 1;
        } else {
            while r > 15 {
                *ac_counts.add(0xF0) += 1;
                r -= 16;
            }
            if temp < 0 {
                temp = -temp;
            }
            nbits = 1;
            loop {
                temp >>= 1;
                if temp == 0 {
                    break;
                }
                nbits += 1;
            }
            if nbits > MAX_COEF_BITS {
                errexit(c, JERR_BAD_DCT_COEF);
            }
            *ac_counts.add(((r << 4) + nbits) as usize) += 1;
            r = 0;
        }
    }
    if r > 0 {
        *ac_counts += 1;
    }
}

unsafe fn encode_mcu_gather(c: *mut Compress, mcu_data: *mut JBlockRow) -> bool {
    let e = enc(c);
    if (*c).restart_interval != 0 {
        if (*e).restarts_to_go == 0 {
            for ci in 0..(*c).comps_in_scan as usize {
                (*e).saved.last_dc_val[ci] = 0;
            }
            (*e).restarts_to_go = (*c).restart_interval;
        }
        (*e).restarts_to_go -= 1;
    }
    for blkn in 0..(*c).blocks_in_MCU as usize {
        let ci = (*c).MCU_membership[blkn] as usize;
        let p = (*c).cur_comp_info[ci];
        let block = (**mcu_data.add(blkn)).as_ptr();
        htest_one_block(c, block, (*e).saved.last_dc_val[ci], (*e).dc_count_ptrs[(*p).dc_tbl_no as usize], (*e).ac_count_ptrs[(*p).ac_tbl_no as usize]);
        (*e).saved.last_dc_val[ci] = *block as c_int;
    }
    true
}

/// jpeg_gen_optimal_table.
unsafe fn gen_optimal_table(c: *mut Compress, htbl: *mut JHuffTbl, freq: *mut c_long) {
    const MAX_CLEN: usize = 32;
    let mut bits = [0u8; MAX_CLEN + 1];
    let mut codesize = [0 as c_int; 257];
    let mut others = [-1 as c_int; 257];
    let f = |i: usize| -> *mut c_long { freq.add(i) };
    *f(256) = 1;
    loop {
        let mut c1: c_int = -1;
        let mut v: c_long = 1_000_000_000;
        for i in 0..=256 {
            if *f(i) != 0 && *f(i) <= v {
                v = *f(i);
                c1 = i as c_int;
            }
        }
        let mut c2: c_int = -1;
        v = 1_000_000_000;
        for i in 0..=256 {
            if *f(i) != 0 && *f(i) <= v && i as c_int != c1 {
                v = *f(i);
                c2 = i as c_int;
            }
        }
        if c2 < 0 {
            break;
        }
        *f(c1 as usize) += *f(c2 as usize);
        *f(c2 as usize) = 0;
        codesize[c1 as usize] += 1;
        while others[c1 as usize] >= 0 {
            c1 = others[c1 as usize];
            codesize[c1 as usize] += 1;
        }
        others[c1 as usize] = c2;
        codesize[c2 as usize] += 1;
        while others[c2 as usize] >= 0 {
            c2 = others[c2 as usize];
            codesize[c2 as usize] += 1;
        }
    }
    for i in 0..=256 {
        if codesize[i] != 0 {
            if codesize[i] > MAX_CLEN as c_int {
                errexit(c, JERR_HUFF_CLEN_OVERFLOW);
            }
            bits[codesize[i] as usize] = bits[codesize[i] as usize].wrapping_add(1);
        }
    }
    let mut i = MAX_CLEN;
    while i > 16 {
        while bits[i] > 0 {
            let mut j = i - 2;
            while bits[j] == 0 {
                j -= 1;
            }
            bits[i] -= 2;
            bits[i - 1] += 1;
            bits[j + 1] += 2;
            bits[j] -= 1;
        }
        i -= 1;
    }
    while bits[i] == 0 {
        i -= 1;
    }
    bits[i] -= 1;
    (*htbl).bits.copy_from_slice(&bits[..17]);
    let mut p = 0usize;
    for i in 1..=MAX_CLEN as c_int {
        for j in 0..=255usize {
            if codesize[j] == i {
                (*htbl).huffval[p] = j as u8;
                p += 1;
            }
        }
    }
    (*htbl).sent_table = FALSE;
}

unsafe fn finish_pass_gather(c: *mut Compress) {
    let e = enc(c);
    let mut did_dc = [false; NUM_HUFF_TBLS];
    let mut did_ac = [false; NUM_HUFF_TBLS];
    for ci in 0..(*c).comps_in_scan as usize {
        let p = (*c).cur_comp_info[ci];
        let dctbl = (*p).dc_tbl_no as usize;
        let actbl = (*p).ac_tbl_no as usize;
        if !did_dc[dctbl] {
            if (*c).dc_huff_tbl_ptrs[dctbl].is_null() {
                (*c).dc_huff_tbl_ptrs[dctbl] = alloc_huff_table(c);
            }
            gen_optimal_table(c, (*c).dc_huff_tbl_ptrs[dctbl], (*e).dc_count_ptrs[dctbl]);
            did_dc[dctbl] = true;
        }
        if !did_ac[actbl] {
            if (*c).ac_huff_tbl_ptrs[actbl].is_null() {
                (*c).ac_huff_tbl_ptrs[actbl] = alloc_huff_table(c);
            }
            gen_optimal_table(c, (*c).ac_huff_tbl_ptrs[actbl], (*e).ac_count_ptrs[actbl]);
            did_ac[actbl] = true;
        }
    }
}

pub unsafe fn jinit_huff_encoder(c: *mut Compress) {
    let e = enc(c);
    for i in 0..NUM_HUFF_TBLS {
        (*e).dc_derived_tbls[i] = core::ptr::null_mut();
        (*e).ac_derived_tbls[i] = core::ptr::null_mut();
        (*e).dc_count_ptrs[i] = core::ptr::null_mut();
        (*e).ac_count_ptrs[i] = core::ptr::null_mut();
    }
}
