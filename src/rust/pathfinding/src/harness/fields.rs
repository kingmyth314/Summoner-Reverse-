//! Reading the C++'s data through the descriptor table rs_harness_fields[] (include/engine/rust/harness_rust.h): the
//! compiler's offsets, sizes and kinds, so each read converts the way the C++ expression does (a bool or a short
//! widened to int, an unsigned field to unsigned, an int field read as a float converted).
#![allow(dead_code)]

use core::ffi::c_char;
pub use super::fields_list::*;

#[repr(C)]
pub struct FieldDesc {
    pub name: *const c_char,
    pub v: i64,
    pub size: i32,
    pub kind: i32,
}
const _: () = assert!(core::mem::size_of::<FieldDesc>() == 24);

pub const HK_INT: i32 = 0;
pub const HK_UINT: i32 = 1;
pub const HK_F32: i32 = 2;
pub const HK_F64: i32 = 3;
pub const HK_PTR: i32 = 4;
pub const HK_BOOL: i32 = 5;
pub const HK_OTHER: i32 = 6;
pub const HK_CONST: i32 = 7;

extern "C" {
    static rs_harness_fields: [FieldDesc; COUNT];
    static rs_harness_field_count: i32;
}

/// The table matches this list (count and every name). Returns the index of the first mismatch, or -1.
pub unsafe fn check() -> i32 {
    if rs_harness_field_count as usize != COUNT {
        return COUNT as i32;
    }
    for i in 0..COUNT {
        let p = rs_harness_fields[i].name as *const u8;
        let want = NAMES[i].as_bytes();
        let mut k = 0;
        while k < want.len() {
            if *p.add(k) != want[k] {
                return i as i32;
            }
            k += 1;
        }
        if *p.add(k) != 0 {
            return i as i32;
        }
    }
    -1
}

#[inline(always)]
pub unsafe fn d(i: usize) -> &'static FieldDesc {
    &*core::ptr::addr_of!(rs_harness_fields).cast::<FieldDesc>().add(i)
}
/// An offset (F), an address (G), a size (S) or a constant (K).
#[inline(always)]
pub unsafe fn v(i: usize) -> i64 {
    d(i).v
}
#[inline(always)]
pub unsafe fn off(i: usize) -> usize {
    d(i).v as usize
}
/// The address of a global (G).
#[inline(always)]
pub unsafe fn ga(i: usize) -> *mut u8 {
    d(i).v as usize as *mut u8
}
/// A field's address: base + offset.
#[inline(always)]
pub unsafe fn at(base: *const u8, i: usize) -> *mut u8 {
    (base as *mut u8).add(off(i))
}

/// The integer value at p, as the field's type converts to a 64-bit integer (sign or zero extension; a pointer's bits).
pub unsafe fn load(p: *const u8, i: usize) -> i64 {
    let f = d(i);
    match (f.kind, f.size) {
        (HK_INT, 1) => *(p as *const i8) as i64,
        (HK_INT, 2) => (p as *const i16).read_unaligned() as i64,
        (HK_INT, 4) => (p as *const i32).read_unaligned() as i64,
        (HK_INT, 8) => (p as *const i64).read_unaligned(),
        (HK_UINT, 1) | (HK_BOOL, 1) => *p as i64,
        (HK_UINT, 2) => (p as *const u16).read_unaligned() as i64,
        (HK_UINT, 4) => (p as *const u32).read_unaligned() as i64,
        (HK_UINT, 8) | (HK_PTR, 8) => (p as *const u64).read_unaligned() as i64,
        // a PTR32 field of the 64-bit build (__ptr32 __uptr: zero-extended)
        (HK_PTR, 4) => (p as *const u32).read_unaligned() as i64,
        (HK_F32, 4) => crate::glue::cvtt((p as *const f32).read_unaligned() as f64) as i64,
        (HK_F64, 8) => crate::glue::cvtt((p as *const f64).read_unaligned()) as i64,
        _ => {
            unknown_shape(i);
            0
        }
    }
}

/// A scalar read of a field whose kind and size have no case above (an array or struct read as a number, or a kind
/// this side does not know): the read gives 0 and the field's name is logged once, so a descriptor bug cannot pass
/// unseen where the value happens to be 0 (two such bugs were found on 2026-12-16 only where it was not).
#[cold]
unsafe fn unknown_shape(i: usize) {
    static mut SEEN: [bool; COUNT] = [false; COUNT];
    let seen = &mut *core::ptr::addr_of_mut!(SEEN);
    if !seen[i] {
        seen[i] = true;
        hlog!("rust harness: field %s (kind %d, size %d) read as a number has no case: read as 0", d(i).name, d(i).kind,
              d(i).size);
    }
}
/// The float value at p (a float field's value; an integer field converted).
pub unsafe fn loadf(p: *const u8, i: usize) -> f32 {
    let f = d(i);
    match f.kind {
        HK_F32 => (p as *const f32).read_unaligned(),
        HK_F64 => (p as *const f64).read_unaligned() as f32,
        HK_UINT if f.size == 4 => (load(p, i) as u32) as f32,
        _ => load(p, i) as f32,
    }
}

/// Field i of the record at base, as int / unsigned / float / pointer.
#[inline(always)]
pub unsafe fn ri(base: *const u8, i: usize) -> i32 {
    load(at(base, i), i) as i32
}
#[inline(always)]
pub unsafe fn ru(base: *const u8, i: usize) -> u32 {
    load(at(base, i), i) as u32
}
#[inline(always)]
pub unsafe fn rf(base: *const u8, i: usize) -> f32 {
    loadf(at(base, i), i)
}
#[inline(always)]
pub unsafe fn rp(base: *const u8, i: usize) -> *mut u8 {
    load(at(base, i), i) as usize as *mut u8
}
/// Global i, as int / unsigned / float / pointer.
#[inline(always)]
pub unsafe fn gi(i: usize) -> i32 {
    load(ga(i), i) as i32
}
#[inline(always)]
pub unsafe fn gu(i: usize) -> u32 {
    load(ga(i), i) as u32
}
#[inline(always)]
pub unsafe fn gf(i: usize) -> f32 {
    loadf(ga(i), i)
}
#[inline(always)]
pub unsafe fn gp(i: usize) -> *mut u8 {
    load(ga(i), i) as usize as *mut u8
}
/// A string field: the pointer's target (a char * field) or the array's own bytes (a char[] field).
pub unsafe fn rs(base: *const u8, i: usize) -> *const c_char {
    if d(i).kind == HK_PTR {
        rp(base, i) as *const c_char
    } else {
        at(base, i) as *const c_char
    }
}
/// The same for a global.
pub unsafe fn gs(i: usize) -> *const c_char {
    if d(i).kind == HK_PTR {
        gp(i) as *const c_char
    } else {
        ga(i) as *const c_char
    }
}
/// n floats at a field (vector3 .x, matrix3, arrays).
#[inline(always)]
pub unsafe fn fptr(base: *const u8, i: usize) -> *const f32 {
    at(base, i) as *const f32
}
