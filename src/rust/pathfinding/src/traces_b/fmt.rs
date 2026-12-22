//! The pure part of the traces_b writers (round 14, stage 1, 2026-12-22): a line buffer and the number printing of the
//! C++ writers' printf calls, in Rust (no C runtime formatting). `tools/rust-traces_b-difftest.mjs` compares every
//! function here with the C++ `printf` of the 64-bit build (llvm-mingw, the same flags) on random and on edge values.
//!
//! - `Buf<N>`: a fixed byte buffer that drops what does not fit (the writers size theirs above their longest line);
//! - `g9`: `%.9g` of a double (the sound trace's floats, `(double)` of a float);
//! - `dec`/`udec`/`dec64`: `%d`, `%u`, `%lld`; `hex32`: `%x`; `hex64_16`: `%016llx`;
//! - `fnv1a`: the FNV-1a 64-bit hash of both writers (seed 1469598103934665603, prime 1099511628211);
//! - `word_sl` / `word_ft`: the two writers' "printable, no white space" words.
#![allow(dead_code)]

use core::fmt::Write;

pub const FNV0: u64 = 1469598103934665603;
pub const FNV_PRIME: u64 = 1099511628211;

/// FNV-1a over `b`, from `h`.
#[inline]
pub fn fnv1a(mut h: u64, b: &[u8]) -> u64 {
    for &c in b {
        h = (h ^ c as u64).wrapping_mul(FNV_PRIME);
    }
    h
}

/// A fixed buffer. Bytes past the capacity are dropped (`full` records it).
pub struct Buf<const N: usize> {
    pub b: [u8; N],
    pub n: usize,
    pub full: bool,
}

impl<const N: usize> Buf<N> {
    pub const fn new() -> Self {
        Buf { b: [0; N], n: 0, full: false }
    }
    #[inline]
    pub fn clear(&mut self) {
        self.n = 0;
        self.full = false;
    }
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
    #[inline]
    pub fn c(&mut self, c: u8) -> &mut Self {
        if self.n < N {
            self.b[self.n] = c;
            self.n += 1;
        } else {
            self.full = true;
        }
        self
    }
    #[inline]
    pub fn s(&mut self, s: &[u8]) -> &mut Self {
        for &c in s {
            self.c(c);
        }
        self
    }
    /// A C string (NUL-terminated); NULL writes nothing.
    pub unsafe fn cstr(&mut self, p: *const u8) -> &mut Self {
        if !p.is_null() {
            let mut i = 0;
            while *p.add(i) != 0 {
                self.c(*p.add(i));
                i += 1;
            }
        }
        self
    }
    pub fn dec(&mut self, v: i32) -> &mut Self {
        self.dec64(v as i64)
    }
    pub fn udec(&mut self, v: u32) -> &mut Self {
        self.udec64(v as u64)
    }
    pub fn dec64(&mut self, v: i64) -> &mut Self {
        if v < 0 {
            self.c(b'-');
            self.udec64((v as i128).unsigned_abs() as u64)
        } else {
            self.udec64(v as u64)
        }
    }
    pub fn udec64(&mut self, mut v: u64) -> &mut Self {
        let mut t = [0u8; 20];
        let mut k = 0;
        loop {
            t[k] = b'0' + (v % 10) as u8;
            k += 1;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        while k > 0 {
            k -= 1;
            self.c(t[k]);
        }
        self
    }
    /// `%x` of an unsigned int.
    pub fn hex32(&mut self, v: u32) -> &mut Self {
        let mut started = false;
        for i in (0..8).rev() {
            let d = ((v >> (i * 4)) & 15) as usize;
            if d != 0 || started || i == 0 {
                started = true;
                self.c(b"0123456789abcdef"[d]);
            }
        }
        self
    }
    /// `%016llx`.
    pub fn hex64_16(&mut self, v: u64) -> &mut Self {
        for i in (0..16).rev() {
            self.c(b"0123456789abcdef"[((v >> (i * 4)) & 15) as usize]);
        }
        self
    }
    /// Two hex digits per byte, lower case.
    pub fn hexbytes(&mut self, d: &[u8]) -> &mut Self {
        for &x in d {
            self.c(b"0123456789abcdef"[(x >> 4) as usize]);
            self.c(b"0123456789abcdef"[(x & 15) as usize]);
        }
        self
    }
    /// `%.6f` (core's exact formatting, ties to even, as UCRT, "-0.000000" included; infinities and NaNs as `g9` prints them).
    pub fn f6(&mut self, v: f64) -> &mut Self {
        if !v.is_finite() {
            return self.g9(v);
        }
        let _ = write!(self, "{:.6}", v);
        self
    }
    /// `%.9g`.
    pub fn g9(&mut self, v: f64) -> &mut Self {
        let mut t = [0u8; 40];
        let n = g9(v, &mut t);
        self.s(&t[..n])
    }
}

impl<const N: usize> Write for Buf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.s(s.as_bytes());
        Ok(())
    }
}

/// `%.9g` of `v` into `out` (at least 40 bytes); the length. The C runtime of the 64-bit build (UCRT) prints a
/// correctly rounded result; so does core's `{:.8e}` (exact, ties to even), from which this takes the 9 digits and
/// the exponent, then lays them out as `%g` does (C99 7.19.6.1): `%e` style when the exponent is below -4 or at least
/// 9, else `%f` style, trailing zeros and a trailing point removed, the exponent with a sign and at least 2 digits.
/// Infinities and NaNs as UCRT prints them: "inf", "nan", "-nan(ind)" (the default NaN), "nan(snan)" (signalling).
pub fn g9(v: f64, out: &mut [u8]) -> usize {
    let bits = v.to_bits();
    let neg = bits >> 63 != 0;
    let mut n = 0;
    let mut put = |c: u8, n: &mut usize| {
        out[*n] = c;
        *n += 1;
    };
    if v.is_nan() {
        if neg {
            put(b'-', &mut n);
        }
        let quiet = bits & (1u64 << 51) != 0;
        let payload = bits & ((1u64 << 51) - 1);
        let tail: &[u8] = if !quiet {
            b"nan(snan)"
        } else if neg && payload == 0 {
            b"nan(ind)"
        } else {
            b"nan"
        };
        for &c in tail {
            put(c, &mut n);
        }
        return n;
    }
    if neg {
        put(b'-', &mut n);
    }
    let a = if neg { -v } else { v };
    if a.is_infinite() {
        for &c in b"inf" {
            put(c, &mut n);
        }
        return n;
    }
    if a == 0.0 {
        put(b'0', &mut n);
        return n;
    }
    // "d.ddddddddeX" from core (exact digits, the exponent without '+').
    let mut e: Buf<40> = Buf::new();
    let _ = write!(e, "{:.8e}", a);
    let s = e.as_bytes();
    let mut digits = [0u8; 9];
    let mut nd = 0;
    let mut i = 0;
    while i < s.len() && s[i] != b'e' {
        if s[i] != b'.' && nd < 9 {
            digits[nd] = s[i];
            nd += 1;
        }
        i += 1;
    }
    let mut x: i32 = 0;
    let mut xneg = false;
    i += 1;
    if i < s.len() && s[i] == b'-' {
        xneg = true;
        i += 1;
    }
    while i < s.len() {
        x = x * 10 + (s[i] - b'0') as i32;
        i += 1;
    }
    if xneg {
        x = -x;
    }
    // The significant digits without trailing zeros (at least one).
    let mut keep = nd;
    while keep > 1 && digits[keep - 1] == b'0' {
        keep -= 1;
    }
    if x < -4 || x >= 9 {
        put(digits[0], &mut n);
        if keep > 1 {
            put(b'.', &mut n);
            for &d in &digits[1..keep] {
                put(d, &mut n);
            }
        }
        put(b'e', &mut n);
        put(if x < 0 { b'-' } else { b'+' }, &mut n);
        let ax = x.unsigned_abs();
        if ax >= 100 {
            put(b'0' + (ax / 100) as u8, &mut n);
        }
        put(b'0' + ((ax / 10) % 10) as u8, &mut n);
        put(b'0' + (ax % 10) as u8, &mut n);
    } else if x >= 0 {
        let int_digits = (x + 1) as usize;
        for k in 0..int_digits {
            put(if k < nd { digits[k] } else { b'0' }, &mut n);
        }
        if keep > int_digits {
            put(b'.', &mut n);
            for &d in &digits[int_digits..keep] {
                put(d, &mut n);
            }
        }
    } else {
        put(b'0', &mut n);
        put(b'.', &mut n);
        for _ in 0..(-x - 1) {
            put(b'0', &mut n);
        }
        for &d in &digits[..keep] {
            put(d, &mut n);
        }
    }
    n
}

/// sound_trace.cpp's `sl_word`: at most `max` bytes of `t`, white space and bytes >= 0x7f as '_', "~" when empty.
pub unsafe fn word_sl<const N: usize>(o: &mut Buf<N>, t: *const u8, max: usize) {
    let mut k = 0;
    if !t.is_null() {
        while k < max && *t.add(k) != 0 {
            let c = *t.add(k);
            o.c(if c <= b' ' || c >= 0x7f { b'_' } else { c });
            k += 1;
        }
    }
    if k == 0 {
        o.c(b'~');
    }
}

/// file_trace.cpp's `ft_word(out, cap, t, max)`: as `word_sl`, '%' also as '_', and at most `cap - 1` bytes.
pub unsafe fn word_ft<const N: usize>(o: &mut Buf<N>, cap: usize, t: *const u8, max: usize) {
    let mut k = 0;
    if !t.is_null() {
        let mut j = 0;
        while *t.add(j) != 0 && j < max && k + 1 < cap {
            let c = *t.add(j);
            o.c(if c <= b' ' || c >= 0x7f || c == b'%' { b'_' } else { c });
            k += 1;
            j += 1;
        }
    }
    if k == 0 && k + 1 < cap {
        o.c(b'~');
    }
}
