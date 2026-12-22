//! Reading the game's data through the descriptor table rs_traces_a_fields[] (include/engine/rust/traces_a_rust.h): the
//! compiler's offsets, sizes and kinds, so each read converts the way the C++ expression does (round 6's harness device,
//! harness/fields.rs).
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

pub const TK_INT: i32 = 0;
pub const TK_UINT: i32 = 1;
pub const TK_F32: i32 = 2;
pub const TK_F64: i32 = 3;
pub const TK_PTR: i32 = 4;
pub const TK_BOOL: i32 = 5;
pub const TK_OTHER: i32 = 6;
pub const TK_CONST: i32 = 7;

extern "C" {
    static rs_traces_a_fields: [FieldDesc; COUNT];
    static rs_traces_a_field_count: i32;
}

/// The table matches this list (count and every name). The index of the first mismatch, or -1.
pub unsafe fn check() -> i32 {
    if rs_traces_a_field_count as usize != COUNT {
        return COUNT as i32;
    }
    for i in 0..COUNT {
        let p = d(i).name as *const u8;
        let want = NAMES[i].as_bytes();
        for (k, &c) in want.iter().enumerate() {
            if *p.add(k) != c {
                return i as i32;
            }
        }
        if *p.add(want.len()) != 0 {
            return i as i32;
        }
    }
    -1
}

#[inline(always)]
pub unsafe fn d(i: usize) -> &'static FieldDesc {
    &*core::ptr::addr_of!(rs_traces_a_fields).cast::<FieldDesc>().add(i)
}
/// An offset (F), a size (S) or a constant (K).
#[inline(always)]
pub unsafe fn v(i: usize) -> i64 {
    d(i).v
}
#[inline(always)]
pub unsafe fn size(i: usize) -> usize {
    d(i).size as usize
}
/// The address of a global (G).
#[inline(always)]
pub unsafe fn ga(i: usize) -> *mut u8 {
    d(i).v as usize as *mut u8
}
/// A field's address: base + offset.
#[inline(always)]
pub unsafe fn at(base: *const u8, i: usize) -> *mut u8 {
    (base as *mut u8).add(d(i).v as usize)
}

/// The integer value at p, as the field's type converts to a 64-bit integer (sign or zero extension; a pointer's bits;
/// a PTR32 field zero-extended).
pub unsafe fn load(p: *const u8, i: usize) -> i64 {
    let f = d(i);
    match (f.kind, f.size) {
        (TK_INT, 1) => *(p as *const i8) as i64,
        (TK_INT, 2) => (p as *const i16).read_unaligned() as i64,
        (TK_INT, 4) => (p as *const i32).read_unaligned() as i64,
        (TK_INT, 8) => (p as *const i64).read_unaligned(),
        (TK_UINT, 1) | (TK_BOOL, 1) => *p as i64,
        (TK_UINT, 2) => (p as *const u16).read_unaligned() as i64,
        (TK_UINT, 4) => (p as *const u32).read_unaligned() as i64,
        (TK_UINT, 8) | (TK_PTR, 8) => (p as *const u64).read_unaligned() as i64,
        (TK_PTR, 4) => (p as *const u32).read_unaligned() as i64,
        _ => {
            unknown_shape(i);
            0
        }
    }
}

/// A read whose kind and size have no case above: 0, and the field's name is logged once.
#[cold]
unsafe fn unknown_shape(i: usize) {
    static mut SEEN: [bool; COUNT] = [false; COUNT];
    let seen = &mut *core::ptr::addr_of_mut!(SEEN);
    if !seen[i] {
        seen[i] = true;
        let mut b = super::out::Fixed::<200>::new();
        use super::out::Sink;
        b.put(b"rust traces_a: field ");
        super::out::cs(&mut b, d(i).name);
        b.put(b" read as a number has no case (kind ");
        super::out::d(&mut b, d(i).kind as i64);
        b.put(b", size ");
        super::out::d(&mut b, d(i).size as i64);
        b.put(b"): read as 0");
        super::sys::ta_log(b.as_ptr());
    }
}

/// A float field's value (an integer field converted, as the C++'s implicit conversion).
pub unsafe fn loadf(p: *const u8, i: usize) -> f32 {
    let f = d(i);
    match f.kind {
        TK_F32 => (p as *const f32).read_unaligned(),
        TK_F64 => (p as *const f64).read_unaligned() as f32,
        TK_UINT if f.size == 4 => (load(p, i) as u32) as f32,
        _ => load(p, i) as f32,
    }
}
/// Four raw bytes (a float's bits).
#[inline(always)]
pub unsafe fn bits(p: *const u8) -> u32 {
    (p as *const u32).read_unaligned()
}

/// Field i of the record at base: int (the C++'s `(int)` of it), raw 4-byte bits, float, pointer, truth.
#[inline(always)]
pub unsafe fn ri(base: *const u8, i: usize) -> i32 {
    load(at(base, i), i) as i32
}
#[inline(always)]
pub unsafe fn rb(base: *const u8, i: usize) -> u32 {
    bits(at(base, i))
}
#[inline(always)]
pub unsafe fn rf(base: *const u8, i: usize) -> f32 {
    loadf(at(base, i), i)
}
#[inline(always)]
pub unsafe fn rp(base: *const u8, i: usize) -> *mut u8 {
    load(at(base, i), i) as usize as *mut u8
}
#[inline(always)]
pub unsafe fn rt(base: *const u8, i: usize) -> bool {
    load(at(base, i), i) != 0
}
/// Global i: int, raw bits, float, pointer, truth.
#[inline(always)]
pub unsafe fn gi(i: usize) -> i32 {
    load(ga(i), i) as i32
}
#[inline(always)]
pub unsafe fn gb(i: usize) -> u32 {
    bits(ga(i))
}
#[inline(always)]
pub unsafe fn gf(i: usize) -> f32 {
    loadf(ga(i), i)
}
#[inline(always)]
pub unsafe fn gp(i: usize) -> *mut u8 {
    load(ga(i), i) as usize as *mut u8
}
#[inline(always)]
pub unsafe fn gt(i: usize) -> bool {
    load(ga(i), i) != 0
}
/// Element k of an array global entered by its first element (G(N, a[0])): int, truth, pointer.
#[inline(always)]
pub unsafe fn gai(i: usize, k: usize) -> i32 {
    load(ga(i).add(k * size(i)), i) as i32
}
#[inline(always)]
pub unsafe fn gat(i: usize, k: usize) -> bool {
    load(ga(i).add(k * size(i)), i) != 0
}
#[inline(always)]
pub unsafe fn gap(i: usize, k: usize) -> *mut u8 {
    load(ga(i).add(k * size(i)), i) as usize as *mut u8
}
/// A string field: the pointer's target (a char * field) or the array's own bytes (a char[] field).
pub unsafe fn rs(base: *const u8, i: usize) -> *const u8 {
    if d(i).kind == TK_PTR {
        rp(base, i)
    } else {
        at(base, i)
    }
}
/// The same for a global.
pub unsafe fn gs(i: usize) -> *const u8 {
    if d(i).kind == TK_PTR {
        gp(i)
    } else {
        ga(i)
    }
}
/// Record k of an array of records at base with the stride S (an S entry).
#[inline(always)]
pub unsafe fn rec(base: *const u8, stride: usize, k: usize) -> *const u8 {
    base.add(k * v(stride) as usize)
}
