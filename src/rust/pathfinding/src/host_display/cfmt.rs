//! The C++ host's printf conversions, as the lines of summonerfix.log and the host trace use them: `%s`, `%d`/`%ld`, `%lu`,
//! `%#lx`, `%08x`, `%.Nf` and `%g` (the badge's "FAST x%g"). A fixed buffer that counts what did not fit, so a log message can
//! be cut as the C++'s `_vsnprintf` cuts it. Checked against the C runtime by the difftest (host_display/difftest.cpp).
#![allow(dead_code)]

use core::fmt::Write;

pub struct Buf<const N: usize> {
    pub b: [u8; N],
    /// Bytes stored (at most N - 1: one is kept for the NUL).
    pub n: usize,
    /// Bytes asked for, stored or not.
    pub total: usize,
}

impl<const N: usize> Buf<N> {
    pub const fn new() -> Self {
        Buf { b: [0; N], n: 0, total: 0 }
    }
    pub fn s(&mut self, t: &[u8]) -> &mut Self {
        for &c in t {
            if self.n + 1 < N {
                self.b[self.n] = c;
                self.n += 1;
            }
            self.total += 1;
        }
        self
    }
    /// `%s` of a C string (stops at its NUL).
    pub fn c(&mut self, p: *const core::ffi::c_char) -> &mut Self {
        if !p.is_null() {
            let mut i = 0;
            unsafe {
                while *p.add(i) != 0 {
                    let c = *p.add(i) as u8;
                    self.s(&[c]);
                    i += 1;
                }
            }
        }
        self
    }
    /// `%s` of a C string in a buffer.
    pub fn cb(&mut self, t: &[u8]) -> &mut Self {
        let n = t.iter().position(|&c| c == 0).unwrap_or(t.len());
        self.s(&t[..n])
    }
    /// `%d` / `%ld`.
    pub fn d(&mut self, v: i64) -> &mut Self {
        let _ = write!(self, "{}", v);
        self
    }
    /// `%u` / `%lu`.
    pub fn u(&mut self, v: u64) -> &mut Self {
        let _ = write!(self, "{}", v);
        self
    }
    /// `%#lx`: "0x" and lower-case hex, but "0" for 0 (C's # flag adds no prefix to zero).
    pub fn hx(&mut self, v: u64) -> &mut Self {
        if v == 0 {
            return self.s(b"0");
        }
        let _ = write!(self, "0x{:x}", v);
        self
    }
    /// `%08x`.
    pub fn x08(&mut self, v: u32) -> &mut Self {
        let _ = write!(self, "{:08x}", v);
        self
    }
    /// `%.Nf`.
    pub fn f(&mut self, v: f64, prec: usize) -> &mut Self {
        let _ = write!(self, "{:.*}", prec, v);
        self
    }
    /// `%g` (precision 6).
    pub fn g(&mut self, v: f64) -> &mut Self {
        let mut t: Buf<64> = Buf::new();
        fmt_g(&mut t, v);
        let n = t.n;
        let b = t.b;
        self.s(&b[..n])
    }
    /// The bytes stored.
    pub fn bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
    /// A NUL-terminated pointer to the bytes stored.
    pub fn cstr(&mut self) -> *const core::ffi::c_char {
        self.b[self.n] = 0;
        self.b.as_ptr() as *const core::ffi::c_char
    }
}

impl<const N: usize> Write for Buf<N> {
    fn write_str(&mut self, t: &str) -> core::fmt::Result {
        self.s(t.as_bytes());
        Ok(())
    }
}

/// C's `%g` with the default precision 6: `%e` style when the exponent is below -4 or at least 6, else `%f`; trailing
/// zeros and a trailing point removed.
pub fn fmt_g<const N: usize>(out: &mut Buf<N>, v: f64) {
    if v.is_nan() {
        out.s(if v.is_sign_negative() { b"-nan" } else { b"nan" });
        return;
    }
    if v.is_infinite() {
        out.s(if v < 0.0 { b"-inf" } else { b"inf" });
        return;
    }
    if v == 0.0 {
        out.s(if v.is_sign_negative() { b"-0" } else { b"0" });
        return;
    }
    let mut e: Buf<64> = Buf::new();
    let _ = write!(e, "{:.5e}", v); // "d.ddddde[-]X": the exponent after rounding to 6 digits
    let eb = e.bytes();
    let epos = eb.iter().position(|&c| c == b'e').unwrap_or(eb.len());
    let mut x: i32 = 0;
    let mut neg = false;
    for &c in &eb[(epos + 1).min(eb.len())..] {
        if c == b'-' {
            neg = true;
        } else if c.is_ascii_digit() {
            x = x * 10 + (c - b'0') as i32;
        }
    }
    if neg {
        x = -x;
    }
    if !(-4..6).contains(&x) {
        let mut m = epos;
        strip_zeros(eb, &mut m);
        out.s(&eb[..m]);
        out.s(if x < 0 { b"e-" } else { b"e+" });
        let ax = x.unsigned_abs();
        if ax < 10 {
            out.s(b"0");
        }
        out.u(ax as u64);
    } else {
        let mut f: Buf<64> = Buf::new();
        let _ = write!(f, "{:.*}", (5 - x) as usize, v);
        let fb = f.bytes();
        let mut m = fb.len();
        strip_zeros(fb, &mut m);
        out.s(&fb[..m]);
    }
}

fn strip_zeros(b: &[u8], m: &mut usize) {
    if !b[..*m].contains(&b'.') {
        return;
    }
    while *m > 0 && b[*m - 1] == b'0' {
        *m -= 1;
    }
    if *m > 0 && b[*m - 1] == b'.' {
        *m -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn g(v: f64) -> std::string::String {
        let mut b: Buf<64> = Buf::new();
        b.g(v);
        std::string::String::from_utf8(b.bytes().to_vec()).unwrap()
    }
    #[test]
    fn g_like_c() {
        assert_eq!(g(2.0), "2");
        assert_eq!(g(1.5), "1.5");
        assert_eq!(g(0.25), "0.25");
        assert_eq!(g(100000.0), "100000");
        assert_eq!(g(1000000.0), "1e+06");
        assert_eq!(g(0.0001), "0.0001");
        assert_eq!(g(0.00001), "1e-05");
        assert_eq!(g(1.0 / 3.0), "0.333333");
        assert_eq!(g(999999.5), "1e+06");
        assert_eq!(g(123456789.0), "1.23457e+08");
    }
    #[test]
    fn hex_and_fixed() {
        let mut b: Buf<64> = Buf::new();
        b.hx(0).s(b" ").hx(0x9000_0000).s(b" ").x08(0xab).s(b" ").f(1.75f32 as f64, 4).s(b" ").f(1.45f32 as f64, 4);
        assert_eq!(b.bytes(), b"0 0x90000000 000000ab 1.7500 1.4500");
    }
    #[test]
    fn counts_what_does_not_fit() {
        let mut b: Buf<4> = Buf::new();
        b.s(b"abcdef");
        assert_eq!((b.n, b.total), (3, 6));
    }
}
