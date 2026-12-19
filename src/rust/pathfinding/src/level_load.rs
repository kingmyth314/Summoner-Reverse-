//! Round 10 of the parallel Rust port (2026-12-18): level loading and the frame unit: game/s3d.cpp,
//! game/unnamed_alt_textures_0x4aac10.cpp, game/unnamed_frame_0x4323e0.cpp. Notes: src/rust/notes/level_load.md; glue:
//! src/decomp/modern/rust_level_load.cpp.
//!
//! - The data stays the C++'s (`level_s3d`, the cursors, the level pool, the flags of the frame unit): plain global
//!   names. The structures are mirrored with size and offset asserts (the glue asserts the C++'s).
//! - `level_load_f_*`: File's members; `level_load_r_*`: calls made live in every mode (reads and pure helpers);
//!   `level_load_w_*`: calls that act on the world, recorded and replayed in --rust-check; `level_load_h_*`: the heap.
//! - Every array is reached through raw pointers, so an index out of range reads what the C++ reads.
//! - `File f` (level_load_s3d) and `TextFile tf` (alt_textures_parse_table) have destructors: the glue owns the objects.
//!
//! The functions: level_load/port.rs; the structures and the extern declarations: level_load/decl.rs; here the pure helpers,
//! which the crate's unit tests can reach.
#![allow(dead_code, clippy::all)]

use core::mem::size_of;

#[cfg(not(test))]
#[path = "level_load/port.rs"]
mod port;
#[cfg(not(test))]
pub use port::*;

// ---- Small helpers --------------------------------------------------------------------------------------------------------
#[inline(always)]
pub(crate) fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
pub(crate) fn low(c: u8) -> u8 {
    if c >= b'A' && c <= b'Z' {
        c + 32
    } else {
        c
    }
}
/// _strnicmp in the C locale, as "equal or not" (the only use here).
pub(crate) unsafe fn same_n(a: *const u8, b: *const u8, n: usize) -> bool {
    let mut i = 0;
    while i < n {
        let (x, y) = (low(*a.add(i)), low(*b.add(i)));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
    true
}
pub(crate) unsafe fn same(a: *const u8, b: *const u8) -> bool {
    same_n(a, b, usize::MAX)
}
pub(crate) unsafe fn strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
pub(crate) unsafe fn strcpy(d: *mut u8, s: *const u8) {
    let mut n = 0;
    loop {
        let c = *s.add(n);
        *d.add(n) = c;
        if c == 0 {
            return;
        }
        n += 1;
    }
}
/// sprintf into a buffer: the parts in order, then the terminator.
pub(crate) struct Out(pub(crate) *mut u8);
impl Out {
    pub(crate) unsafe fn s(&mut self, t: &[u8]) -> &mut Self {
        core::ptr::copy_nonoverlapping(t.as_ptr(), self.0, t.len());
        self.0 = self.0.add(t.len());
        self
    }
    pub(crate) unsafe fn z(&mut self, t: *const u8) -> &mut Self {
        let n = strlen(t);
        core::ptr::copy_nonoverlapping(t, self.0, n);
        self.0 = self.0.add(n);
        self
    }
    /// %0<width>d
    pub(crate) unsafe fn d(&mut self, v: i32, width: usize) -> &mut Self {
        let mut b = [0u8; 12];
        let digits = b.as_mut_ptr();
        let mut n = 0;
        let mut u = v.unsigned_abs();
        loop {
            *digits.add(n) = b'0' + (u % 10) as u8;
            n += 1;
            u /= 10;
            if u == 0 {
                break;
            }
        }
        let mut k = n;
        if v < 0 {
            self.s(b"-");
            k += 1;
        }
        while k < width {
            self.s(b"0");
            k += 1;
        }
        while n > 0 {
            n -= 1;
            *self.0 = *digits.add(n);
            self.0 = self.0.add(1);
        }
        self
    }
    pub(crate) unsafe fn end(&mut self) {
        *self.0 = 0;
    }
}
#[inline(always)]
pub(crate) fn at<T>(p: *mut T, i: i32) -> *mut T {
    p.wrapping_offset(i as isize)
}
/// n * sizeof(T) of `new T[n]` as clang computes it: the count sign-extended; a negative one (only the arrays without
/// a test of their own count) asks for SIZE_MAX, except for one-byte elements.
pub(crate) fn bytes_of<T>(n: i32) -> usize {
    if n < 0 && size_of::<T>() != 1 {
        usize::MAX
    } else {
        (n as isize as usize).wrapping_mul(size_of::<T>())
    }
}

/// float_min(float_max(x, 0), hi)
pub(crate) fn clamp(x: f32, hi: f32) -> f32 {
    let m = if x > 0.0 { x } else { 0.0 };
    if m < hi {
        m
    } else {
        hi
    }
}

/// lobj_face's signed 24-bit `lightmap` field (the low bits of the word at +4).
#[inline(always)]
pub(crate) fn lightmap_bits(bits: u32) -> i32 {
    ((bits << 8) as i32) >> 8
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn text(b: &[u8]) -> &[u8] {
        &b[..strlen(b.as_ptr())]
    }

    #[test]
    fn name_tests_are_strnicmp() {
        unsafe {
            assert!(same_n(b"S1-Sewer9\0".as_ptr(), b"s1-sewercanal\0".as_ptr(), 7));
            assert!(!same_n(b"s1-sewe\0".as_ptr(), b"s1-sewercanal\0".as_ptr(), 8));
            assert!(same_n(b"ab\0x".as_ptr(), b"AB\0y".as_ptr(), 9));
            assert!(!same_n(b"\0".as_ptr(), b"$npc".as_ptr(), 4));
            assert!(same(b"IonaExt.s3d\0".as_ptr(), b"ionaext.s3d\0".as_ptr()));
            assert!(!same(b"ionaext.s3dx\0".as_ptr(), b"ionaext.s3d\0".as_ptr()));
            assert!(!same_n(b"[\0".as_ptr(), b"{\0".as_ptr(), 1));
        }
    }

    #[test]
    fn numbers_print_as_sprintf() {
        let mut b = [0xffu8; 64];
        unsafe {
            Out(b.as_mut_ptr()).s(b"screen").d(7, 3).end();
            assert_eq!(text(&b), b"screen007");
            Out(b.as_mut_ptr()).d(1234, 3).s(b"%").end();
            assert_eq!(text(&b), b"1234%");
            Out(b.as_mut_ptr()).d(-5, 3).z(b"x\0".as_ptr()).end();
            assert_eq!(text(&b), b"-05x");
            Out(b.as_mut_ptr()).d(i32::MIN, 0).s(b" ").d(0, 0).end();
            assert_eq!(text(&b), b"-2147483648 0");
        }
    }

    #[test]
    fn lightmap_field_is_signed() {
        assert_eq!(lightmap_bits(0xab00_0005), 5);
        assert_eq!(lightmap_bits(0x00ff_ffff), -1);
        assert_eq!(lightmap_bits(0xff80_0000), -0x80_0000);
    }

    #[test]
    fn colour_clamp() {
        assert_eq!(clamp(-1.0, 1.0), 0.0);
        assert_eq!(clamp(2.0, 0.998), 0.998);
        assert_eq!(clamp(0.5, 1.0), 0.5);
        assert_eq!(clamp(f32::NAN, 1.0), 0.0);
        assert_eq!(clamp(-0.0, 1.0).to_bits(), 0);
    }

    #[test]
    fn array_sizes() {
        assert_eq!(bytes_of::<[f32; 3]>(5), 60);
        assert_eq!(bytes_of::<u16>(-1), usize::MAX);
        assert_eq!(bytes_of::<u8>(-2), usize::MAX - 1);
    }
}
