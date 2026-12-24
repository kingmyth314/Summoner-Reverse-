//! The three writers' output: the hashes (FNV-1a 64 and the C++'s 8-byte step) and the number printing of the C++'s
//! `printf` conversions (`%d %u %x %08x %016llx %lld %g %.9g %s`), byte for byte. Pure Rust (no glue): `cargo test` and
//! tools/traces-a-difftest.mjs check it against the C runtime the game's C++ is built with.
#![allow(dead_code)]

pub const FNV_BASIS: u64 = 1469598103934665603;
pub const FNV_PRIME: u64 = 1099511628211;

/// FNV-1a 64 over bytes (st_hasher / grt_hasher::bytes).
#[derive(Clone, Copy)]
pub struct Fnv {
    pub h: u64,
}

impl Fnv {
    pub const fn new() -> Fnv {
        Fnv { h: FNV_BASIS }
    }
    #[inline]
    pub fn reset(&mut self) {
        self.h = FNV_BASIS;
    }
    #[inline]
    pub fn bytes(&mut self, b: &[u8]) {
        let mut h = self.h;
        for &c in b {
            h = (h ^ c as u64).wrapping_mul(FNV_PRIME);
        }
        self.h = h;
    }
    /// `bytes(p, n)` from a raw pointer (n bytes; p may be null only when n is 0).
    #[inline]
    pub unsafe fn raw(&mut self, p: *const u8, n: usize) {
        if n == 0 {
            return;
        }
        self.bytes(core::slice::from_raw_parts(p, n));
    }
    #[inline]
    pub fn i(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }
    /// Four raw bytes (a float by its bits, a bit field's dword).
    #[inline]
    pub fn u32b(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
    #[inline]
    pub fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    /// grt_hasher::bulk: the length as an int, then eight bytes a step (xor, multiply, fold by 29), then the tail.
    pub unsafe fn bulk(&mut self, p: *const u8, n: usize) {
        self.i(n as i32);
        if p.is_null() {
            return;
        }
        let mut k = 0;
        let mut h = self.h;
        while k + 8 <= n {
            let w = (p.add(k) as *const u64).read_unaligned();
            h = (h ^ w).wrapping_mul(FNV_PRIME);
            h ^= h >> 29;
            k += 8;
        }
        self.h = h;
        self.raw(p.add(k), n - k);
    }
    /// st_hasher::s(t, max): the length up to the first NUL within max bytes (max if none; 0 for NULL) as an int, then
    /// the bytes.
    pub unsafe fn s_max(&mut self, t: *const u8, max: usize) {
        if t.is_null() {
            self.i(0);
            return;
        }
        let mut n = 0;
        while n < max && *t.add(n) != 0 {
            n += 1;
        }
        self.i(n as i32);
        self.raw(t, n);
    }
    /// grt_hasher::s(t): strlen (0 for NULL) as an int, then the bytes.
    pub unsafe fn s_cstr(&mut self, t: *const u8) {
        let mut n = 0;
        if !t.is_null() {
            while *t.add(n) != 0 {
                n += 1;
            }
        }
        self.i(n as i32);
        self.raw(t, n);
    }
    /// grt_hasher::f: a float by its bits, every NaN as 0x7fc00000.
    #[inline]
    pub fn f(&mut self, v: f32) {
        self.fbits(v.to_bits());
    }
    #[inline]
    pub fn fbits(&mut self, mut u: u32) {
        if (u & 0x7fff_ffff) > 0x7f80_0000 {
            u = 0x7fc0_0000;
        }
        self.bytes(&u.to_le_bytes());
    }
}

/// The 32-bit fold the C++ prints (`(unsigned)(h ^ (h >> 32))`).
#[inline]
pub fn fold32(h: u64) -> u32 {
    (h ^ (h >> 32)) as u32
}

pub const PT_COLS: usize = 16;
pub const PT_ROWS: usize = 9;

/// The picture hash of modern_pix_trace_picture: px is B, G, R, x, w x h, rows from the top (bottom_up: from the
/// bottom); each cell of the 16 x 9 grid an FNV-style hash of its pixels two at a time (alpha masked), then the hash of
/// the cells. Returns the whole picture's hash and fills cell.
pub unsafe fn pix_cells(px: *const u8, w: i32, h: i32, bottom_up: bool, cell: &mut [[u64; PT_COLS]; PT_ROWS]) -> u64 {
    let mut edge = [0i32; PT_COLS + 1];
    for c in 0..=PT_COLS {
        edge[c] = ((w as i64 * c as i64) / PT_COLS as i64) as i32;
    }
    for r in cell.iter_mut() {
        for c in r.iter_mut() {
            *c = FNV_BASIS;
        }
    }
    for y in 0..h {
        let row = &mut cell[((y as i64 * PT_ROWS as i64) / h as i64) as usize];
        let ly = if bottom_up { h - 1 - y } else { y };
        let line = px.add(ly as usize * w as usize * 4);
        for c in 0..PT_COLS {
            let mut v = row[c];
            let mut x = edge[c];
            while x + 2 <= edge[c + 1] {
                let p = (line.add(x as usize * 4) as *const u64).read_unaligned();
                v = (v ^ (p & 0x00ff_ffff_00ff_ffff)).wrapping_mul(FNV_PRIME);
                v ^= v >> 29;
                x += 2;
            }
            if x < edge[c + 1] {
                let q = line.add(x as usize * 4);
                let p = *q as u64 | (*q.add(1) as u64) << 8 | (*q.add(2) as u64) << 16;
                v = (v ^ p).wrapping_mul(FNV_PRIME);
                v ^= v >> 29;
            }
            row[c] = v;
        }
    }
    let mut all = FNV_BASIS;
    for r in cell.iter() {
        for &c in r.iter() {
            all = (all ^ c).wrapping_mul(FNV_PRIME);
            all ^= all >> 29;
        }
    }
    all
}

/// A byte sink: the file writer or a bounded line buffer.
pub trait Sink {
    fn put(&mut self, b: &[u8]);
}

/// A bounded line buffer with the C++'s `char buf[N]` semantics: at most N - 1 bytes, always terminated.
pub struct Fixed<const N: usize> {
    pub b: [u8; N],
    pub n: usize,
}

impl<const N: usize> Fixed<N> {
    pub const fn new() -> Self {
        Fixed { b: [0; N], n: 0 }
    }
    pub fn clear(&mut self) {
        self.n = 0;
        self.b[0] = 0;
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
    pub fn as_ptr(&self) -> *const core::ffi::c_char {
        self.b.as_ptr() as *const core::ffi::c_char
    }
}

impl<const N: usize> Sink for Fixed<N> {
    fn put(&mut self, s: &[u8]) {
        let room = N - 1 - self.n;
        let k = if s.len() < room { s.len() } else { room };
        self.b[self.n..self.n + k].copy_from_slice(&s[..k]);
        self.n += k;
        self.b[self.n] = 0;
    }
}

/// core::fmt into a small stack buffer (the float digits).
struct Tmp {
    b: [u8; 400],
    n: usize,
}
impl core::fmt::Write for Tmp {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let k = s.len().min(self.b.len() - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
        Ok(())
    }
}

/// `%d` / `%lld`.
pub fn d<S: Sink + ?Sized>(o: &mut S, v: i64) {
    let mut b = [0u8; 24];
    let mut i = b.len();
    let neg = v < 0;
    let mut u = if neg { (v as i128).unsigned_abs() as u64 } else { v as u64 };
    loop {
        i -= 1;
        b[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    if neg {
        i -= 1;
        b[i] = b'-';
    }
    o.put(&b[i..]);
}

/// `%u`.
pub fn u<S: Sink + ?Sized>(o: &mut S, v: u64) {
    let mut b = [0u8; 24];
    let mut i = b.len();
    let mut u = v;
    loop {
        i -= 1;
        b[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    o.put(&b[i..]);
}

/// `%x` (width 0) / `%08x` (width 8) / `%016llx` (width 16): lower-case hex, zero-padded to width.
pub fn x<S: Sink + ?Sized>(o: &mut S, v: u64, width: usize) {
    let mut b = [0u8; 16];
    let mut i = b.len();
    let mut u = v;
    loop {
        i -= 1;
        b[i] = b"0123456789abcdef"[(u & 15) as usize];
        u >>= 4;
        if u == 0 {
            break;
        }
    }
    let n = b.len() - i;
    let zeros = [b'0'; 16];
    if width > n {
        o.put(&zeros[..width - n]);
    }
    o.put(&b[i..]);
}

/// `%s` of a C string (NULL prints "(null)", as the C runtime does).
pub unsafe fn cs<S: Sink + ?Sized>(o: &mut S, p: *const core::ffi::c_char) {
    if p.is_null() {
        o.put(b"(null)");
        return;
    }
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    o.put(core::slice::from_raw_parts(p as *const u8, n));
}

/// The double a float argument becomes in a variadic call (cvtss2sd: a NaN keeps its sign and payload and is quieted).
pub fn f32_to_f64_bits(f: f32) -> u64 {
    let b = f.to_bits();
    if (b & 0x7fff_ffff) > 0x7f80_0000 {
        let sign = ((b >> 31) as u64) << 63;
        let payload = (b & 0x007f_ffff) as u64;
        return sign | 0x7ff8_0000_0000_0000 | (payload << 29);
    }
    (f as f64).to_bits()
}

/// `%g` (prec 6) / `%.9g` (prec 9) of a double, as the Universal C runtime prints it: P significant digits, the
/// shorter of %e and %f by the C rule (%e when the exponent X < -4 or X >= P), trailing zeros removed, the exponent
/// with a sign and at least two digits; infinities "inf", NaNs "nan" / "-nan(ind)" (the default NaN) / "nan(snan)".
pub fn g<S: Sink + ?Sized>(o: &mut S, bits: u64, prec: usize) {
    let v = f64::from_bits(bits);
    let neg = bits >> 63 != 0;
    if v.is_nan() {
        let quiet = bits & 0x0008_0000_0000_0000 != 0;
        let payload = bits & 0x0007_ffff_ffff_ffff;
        if neg {
            o.put(b"-");
        }
        if !quiet {
            o.put(b"nan(snan)");
        } else if neg && payload == 0 {
            o.put(b"nan(ind)");
        } else {
            o.put(b"nan");
        }
        return;
    }
    if v.is_infinite() {
        o.put(if neg { b"-inf" } else { b"inf" });
        return;
    }
    let p = if prec == 0 { 1 } else { prec };
    use core::fmt::Write;
    let mut t = Tmp { b: [0; 400], n: 0 };
    let _ = write!(t, "{:.*e}", p - 1, v);
    let s = &t.b[..t.n];
    let epos = s.iter().position(|&c| c == b'e').unwrap_or(s.len());
    let mut x: i32 = 0;
    {
        let e = &s[epos + 1..];
        let (eneg, digits) = if !e.is_empty() && e[0] == b'-' { (true, &e[1..]) } else { (false, e) };
        for &c in digits {
            x = x * 10 + (c - b'0') as i32;
        }
        if eneg {
            x = -x;
        }
    }
    if x < -4 || x >= p as i32 {
        // e-style: the mantissa without trailing zeros
        let mut m = &s[..epos];
        if m.contains(&b'.') {
            while m.last() == Some(&b'0') {
                m = &m[..m.len() - 1];
            }
            if m.last() == Some(&b'.') {
                m = &m[..m.len() - 1];
            }
        }
        o.put(m);
        o.put(if x < 0 { b"e-" } else { b"e+" });
        let a = x.unsigned_abs();
        if a < 10 {
            o.put(b"0");
        }
        u(o, a as u64);
    } else {
        let decimals = (p as i32 - 1 - x) as usize;
        let mut t2 = Tmp { b: [0; 400], n: 0 };
        let _ = write!(t2, "{:.*}", decimals, v);
        let mut m = &t2.b[..t2.n];
        if m.contains(&b'.') {
            while m.last() == Some(&b'0') {
                m = &m[..m.len() - 1];
            }
            if m.last() == Some(&b'.') {
                m = &m[..m.len() - 1];
            }
        }
        o.put(m);
    }
}

/// `%g` of a float argument.
#[inline]
pub fn gf<S: Sink + ?Sized>(o: &mut S, f: f32) {
    g(o, f32_to_f64_bits(f), 6);
}

/// `%.9g` of a float argument.
#[inline]
pub fn g9f<S: Sink + ?Sized>(o: &mut S, f: f32) {
    g(o, f32_to_f64_bits(f), 9);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(f: impl Fn(&mut Fixed<128>)) -> std::string::String {
        let mut b = Fixed::<128>::new();
        f(&mut b);
        std::string::String::from_utf8(b.as_bytes().to_vec()).unwrap()
    }

    #[test]
    fn ints() {
        assert_eq!(s(|o| d(o, 0)), "0");
        assert_eq!(s(|o| d(o, -2147483648)), "-2147483648");
        assert_eq!(s(|o| d(o, i64::MIN)), "-9223372036854775808");
        assert_eq!(s(|o| x(o, 0xab, 8)), "000000ab");
        assert_eq!(s(|o| x(o, 0, 0)), "0");
        assert_eq!(s(|o| x(o, u64::MAX, 16)), "ffffffffffffffff");
        assert_eq!(s(|o| x(o, (-1i32) as u32 as u64, 0)), "ffffffff");
    }

    #[test]
    fn floats() {
        assert_eq!(s(|o| gf(o, 0.0)), "0");
        assert_eq!(s(|o| gf(o, -0.0)), "-0");
        assert_eq!(s(|o| gf(o, 1.5)), "1.5");
        assert_eq!(s(|o| gf(o, 512.0)), "512");
        assert_eq!(s(|o| gf(o, 1e6)), "1e+06");
        assert_eq!(s(|o| gf(o, 123456.0)), "123456");
        assert_eq!(s(|o| gf(o, 0.0001)), "0.0001");
        assert_eq!(s(|o| gf(o, 0.00001)), "1e-05");
        assert_eq!(s(|o| g9f(o, 0.1)), "0.100000001");
        assert_eq!(s(|o| gf(o, f32::INFINITY)), "inf");
        assert_eq!(s(|o| gf(o, f32::NEG_INFINITY)), "-inf");
        assert_eq!(s(|o| g(o, 1e300f64.to_bits(), 6)), "1e+300");
    }

    #[test]
    fn fixed_truncates() {
        let mut b = Fixed::<8>::new();
        b.put(b"abcdef");
        b.put(b"ghij");
        assert_eq!(b.as_bytes(), b"abcdefg");
        assert_eq!(b.b[7], 0);
    }

    #[test]
    fn fnv() {
        let mut h = Fnv::new();
        h.bytes(b"a");
        assert_eq!(h.h, 4953267810257967366); // with the traces' own basis (FNV_BASIS), not the published one
        let mut a = Fnv::new();
        a.fbits(0xffc0_0001);
        let mut b = Fnv::new();
        b.fbits(0x7fc0_0000);
        assert_eq!(a.h, b.h);
    }
}
