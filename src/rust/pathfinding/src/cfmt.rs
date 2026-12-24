//! The C runtime's number formatting and reading in Rust (round 15 stage 1, 2026-12-23; src/rust/notes/format.md):
//! sprintf, _snprintf, vsprintf, printf, fprintf, sscanf, atof, atoi, strtol and strtoul as the Universal C Runtime of
//! llvm-mingw's libraries does them (ucrtbase.dll, the "C" locale, rounding to nearest), byte for byte. The proof is
//! tools/rust-format-difftest.mjs, the only place that still calls the C functions beside these.
//!
//! - A format is read at run time (some come from strings.tbl), its arguments are 64-bit slots, as the Windows x64
//!   convention passes variadic arguments: `%d` of a wider value takes its low 32 bits, `%f` of an integer slot its bits.
//!   The macros `sprintf!`, `snprintf_ms!`, `printf!`, `fprintf!` build the slots on the caller's stack.
//! - Nothing is allocated and nothing is shared between threads. `printf!` and `fprintf!` collect up to 1 KB on the stack
//!   and hand it to fwrite: writing a FILE stays the C runtime's.
//! - Where C is undefined or stops the process, this is bounded: a conversion without an argument writes nothing, `%s`
//!   of a number writes "(null)", and an invalid conversion gives an empty text and the result -1 (the C runtime calls its invalid
//!   parameter handler, which ends the process; with a handler set, its result is the same).
//!   A C va_list has no count: `vsprintf` of one reads what the format asks for, as C.
//!
//! No `crate::` path but the macros' `$crate::glue::cfmt`: glue.rs names this file, so every stand-alone difftest root
//! that has the helpers has it too. The only `extern` items are fwrite and __acrt_iob_func, used by printf and fprintf.
#![allow(dead_code)]

use core::ffi::{c_char, c_int, c_void, VaList};

// ---- Arguments --------------------------------------------------------------------------------------------------------

/// One argument: the 8 bytes of its slot. `num`: it was an integer or a float, never a pointer (`%s` refuses it).
#[derive(Clone, Copy)]
pub struct Arg {
    pub bits: u64,
    pub num: bool,
}

/// What a C variadic call takes (after the default promotions: an f32 widens to f64, a small integer to 32 bits).
pub trait ToArg {
    fn arg(self) -> Arg;
}
macro_rules! to_arg_int {
    ($($t:ty)*) => { $(impl ToArg for $t {
        #[inline(always)]
        fn arg(self) -> Arg { Arg { bits: self as i64 as u64, num: true } }
    })* };
}
to_arg_int!(i8 u8 i16 u16 i32 u32 i64 u64 isize bool);
impl ToArg for usize {
    // An address travels as usize in places, so `%s` accepts it.
    #[inline(always)]
    fn arg(self) -> Arg {
        Arg { bits: self as u64, num: false }
    }
}
impl ToArg for f64 {
    #[inline(always)]
    fn arg(self) -> Arg {
        Arg { bits: self.to_bits(), num: true }
    }
}
impl ToArg for f32 {
    #[inline(always)]
    fn arg(self) -> Arg {
        (self as f64).arg()
    }
}
impl<T> ToArg for *const T {
    #[inline(always)]
    fn arg(self) -> Arg {
        Arg { bits: self as usize as u64, num: false }
    }
}
impl<T> ToArg for *mut T {
    #[inline(always)]
    fn arg(self) -> Arg {
        (self as *const T).arg()
    }
}

/// Where the arguments come from: a slice (the macros), or a C va_list (a Rust variadic called from C++).
pub trait Args {
    /// The next slot; None when there is none.
    unsafe fn next(&mut self) -> Option<Arg>;
}
pub struct SliceArgs<'a>(pub &'a [Arg]);
impl Args for SliceArgs<'_> {
    #[inline]
    unsafe fn next(&mut self) -> Option<Arg> {
        let (a, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(*a)
    }
}
struct ListArgs<'a>(VaList<'a>);
impl Args for ListArgs<'_> {
    #[inline]
    unsafe fn next(&mut self) -> Option<Arg> {
        Some(Arg { bits: self.0.next_arg::<u64>(), num: false })
    }
}

// ---- Where the text goes ----------------------------------------------------------------------------------------------

pub trait Sink {
    unsafe fn put(&mut self, p: *const u8, n: usize);
    unsafe fn fill(&mut self, b: u8, n: usize);
}

/// A caller's buffer: at most `cap` bytes, written front to back (an argument that lies in the buffer reads as in C).
struct Buf {
    p: *mut u8,
    cap: usize,
    n: usize,
}
impl Sink for Buf {
    #[inline]
    unsafe fn put(&mut self, p: *const u8, n: usize) {
        let room = n.min(self.cap - self.n);
        core::ptr::copy(p, self.p.add(self.n), room); // an argument may lie in the buffer
        self.n += room;
    }
    #[inline]
    unsafe fn fill(&mut self, b: u8, n: usize) {
        let room = n.min(self.cap - self.n);
        for i in 0..room {
            self.p.add(self.n + i).write(b);
        }
        self.n += room;
    }
}

extern "C" {
    fn fwrite(p: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn __acrt_iob_func(i: u32) -> *mut c_void;
}
/// A FILE, through a stack buffer: a text up to 1 KB is one fwrite.
struct File {
    f: *mut c_void,
    n: usize,
    b: [u8; 1024],
}
impl File {
    unsafe fn flush(&mut self) {
        if self.n > 0 {
            fwrite(self.b.as_ptr() as *const c_void, 1, self.n, self.f);
            self.n = 0;
        }
    }
    unsafe fn byte(&mut self, b: u8) {
        if self.n == self.b.len() {
            self.flush();
        }
        self.b[self.n] = b;
        self.n += 1;
    }
}
impl Sink for File {
    unsafe fn put(&mut self, p: *const u8, n: usize) {
        for i in 0..n {
            self.byte(*p.add(i));
        }
    }
    unsafe fn fill(&mut self, b: u8, n: usize) {
        for _ in 0..n {
            self.byte(b);
        }
    }
}

/// The text's length so far beside the sink.
struct Out<'a> {
    s: &'a mut dyn Sink,
    n: usize,
}
impl Out<'_> {
    unsafe fn put(&mut self, b: &[u8]) {
        self.raw(b.as_ptr(), b.len());
    }
    unsafe fn raw(&mut self, p: *const u8, n: usize) {
        if n > 0 {
            self.s.put(p, n);
            self.n += n;
        }
    }
    unsafe fn fill(&mut self, b: u8, n: usize) {
        if n > 0 {
            self.s.fill(b, n);
            self.n += n;
        }
    }
}

// ---- Exact decimal digits of a double ---------------------------------------------------------------------------------

const BASE: u32 = 1_000_000_000;
/// 2^53 * 2^971 has 35 groups of 9 digits, 2^-1074 has 120 after the point.
const GROUPS: usize = 160;
const DIGITS: usize = 800; // the most significant digits a double has is 767

/// 0.d1 d2 d3 ... * 10^point, no trailing zeros (n = 0: zero, with point 1, as one digit 0).
struct Dec {
    d: [u8; DIGITS],
    n: usize,
    point: i32,
}

impl Dec {
    /// The exact value of a finite double's magnitude.
    fn new(x: f64) -> Dec {
        let mut r = Dec { d: [0; DIGITS], n: 0, point: 1 };
        let bits = x.to_bits();
        let e = (bits >> 52 & 0x7ff) as i32;
        let frac = bits & ((1 << 52) - 1);
        let (mut m, mut e2) = if e == 0 { (frac, -1074) } else { (frac | 1 << 52, e - 1075) };
        if m == 0 {
            return r;
        }
        let z = m.trailing_zeros() as i32;
        m >>= z;
        e2 += z;
        // Groups of nine digits, most significant first; `unit` is the group of the ones.
        let mut g = [0u32; GROUPS];
        let unit = if e2 > 0 { GROUPS - 1 } else { 36 };
        let (mut a, mut b) = (unit + 1, unit + 1); // the groups in use: a..b
        while m != 0 {
            a -= 1;
            g[a] = (m % BASE as u64) as u32;
            m /= BASE as u64;
        }
        while e2 > 0 {
            let sh = e2.min(29);
            let mut carry = 0u64;
            for k in (a..b).rev() {
                let v = ((g[k] as u64) << sh) + carry;
                g[k] = (v % BASE as u64) as u32;
                carry = v / BASE as u64;
            }
            if carry != 0 {
                a -= 1;
                g[a] = carry as u32;
            }
            e2 -= sh;
        }
        while e2 < 0 {
            let sh = (-e2).min(9);
            let mut carry = 0u32;
            for k in a..b {
                let rem = g[k] & ((1 << sh) - 1);
                g[k] = (g[k] >> sh) + carry;
                carry = (BASE >> sh) * rem;
            }
            if carry != 0 {
                g[b] = carry;
                b += 1;
            }
            if g[a] == 0 {
                a += 1;
            }
            e2 += sh;
        }
        // The digits, without leading and trailing zeros.
        r.point = (unit as i32 + 1 - a as i32) * 9;
        for k in a..b {
            let mut v = g[k];
            let mut t = [0u8; 9];
            for c in t.iter_mut().rev() {
                *c = (v % 10) as u8;
                v /= 10;
            }
            for c in t {
                if r.n == 0 && c == 0 {
                    r.point -= 1;
                } else if r.n < DIGITS {
                    r.d[r.n] = c;
                    r.n += 1;
                }
            }
        }
        r.strip();
        r
    }

    fn strip(&mut self) {
        while self.n > 0 && self.d[self.n - 1] == 0 {
            self.n -= 1;
        }
    }

    /// Round to the first `keep` digits: to nearest, a tie to the even digit (what the options of llvm-mingw's
    /// sprintf ask of ucrtbase; without them it rounds a tie away from zero).
    fn round(&mut self, keep: i64) {
        if self.n == 0 || keep >= self.n as i64 {
            return;
        }
        if keep < 0 {
            self.n = 0;
            self.point = 1;
            return;
        }
        let k = keep as usize;
        let odd = k > 0 && self.d[k - 1] & 1 == 1;
        let up = self.d[k] > 5 || self.d[k] == 5 && (self.n > k + 1 || odd);
        self.n = k;
        if up {
            while self.n > 0 && self.d[self.n - 1] == 9 {
                self.n -= 1;
            }
            if self.n == 0 {
                self.d[0] = 1;
                self.n = 1;
                self.point += 1;
            } else {
                self.d[self.n - 1] += 1;
            }
        }
        self.strip();
        if self.n == 0 {
            self.point = 1;
        }
    }

    /// `count` digits from digit `from` on (from < 0: zeros before the first one), zeros after the last.
    unsafe fn emit(&self, o: &mut Out, from: i64, count: usize) {
        let lead = ((-from).max(0) as usize).min(count);
        o.fill(b'0', lead);
        let from = from.max(0) as usize;
        let have = self.n.saturating_sub(from).min(count - lead);
        let mut t = [0u8; 64];
        let mut i = 0;
        while i < have {
            let c = (have - i).min(64);
            for k in 0..c {
                t[k] = self.d[from + i + k] + b'0';
            }
            o.put(&t[..c]);
            i += c;
        }
        o.fill(b'0', count - lead - have);
    }
}

// ---- One conversion ---------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Size {
    Int,
    Char,
    Short,
    Long,
    Quad,
    /// L, w, T: no integer has it.
    Other,
}

struct Spec {
    minus: bool,
    plus: bool,
    space: bool,
    alt: bool,
    zero: bool,
    width: usize,
    prec: Option<usize>,
    size: Size,
}

impl Spec {
    /// The room around `len` bytes of prefix and body: spaces before, zeros after the prefix, spaces behind.
    fn pads(&self, len: usize, zero: bool) -> (usize, usize, usize) {
        let room = self.width.saturating_sub(len);
        if self.minus {
            (0, 0, room)
        } else if zero {
            (0, room, 0)
        } else {
            (room, 0, 0)
        }
    }

    fn sign(&self, negative: bool) -> &'static [u8] {
        if negative {
            b"-"
        } else if self.plus {
            b"+"
        } else if self.space {
            b" "
        } else {
            b""
        }
    }

    unsafe fn text(&self, o: &mut Out, p: *const u8, n: usize) {
        let (l, z, r) = self.pads(n, self.zero);
        o.fill(b' ', l);
        o.fill(b'0', z);
        o.raw(p, n);
        o.fill(b' ', r);
    }

    unsafe fn integer(&self, o: &mut Out, conv: u8, bits: u64) {
        let signed = conv == b'd' || conv == b'i';
        let v = match (self.size, signed) {
            (Size::Char, true) => bits as i8 as i64 as u64,
            (Size::Char, false) => bits as u8 as u64,
            (Size::Short, true) => bits as i16 as i64 as u64,
            (Size::Short, false) => bits as u16 as u64,
            (Size::Quad, _) => bits,
            (_, true) => bits as i32 as i64 as u64,
            (_, false) => bits as u32 as u64,
        };
        let negative = signed && (v as i64) < 0;
        let mut m = if negative { v.wrapping_neg() } else { v };
        let radix = match conv {
            b'o' => 8,
            b'x' | b'X' => 16,
            _ => 10,
        };
        let set: &[u8; 16] = if conv == b'X' { b"0123456789ABCDEF" } else { b"0123456789abcdef" };
        let mut t = [0u8; 24];
        let mut a = t.len();
        while m != 0 {
            a -= 1;
            t[a] = set[(m % radix) as usize];
            m /= radix;
        }
        let digits = t.len() - a;
        let mut zeros = self.prec.unwrap_or(1).saturating_sub(digits);
        if self.alt && conv == b'o' && zeros == 0 {
            zeros = 1; // a leading 0
        }
        let prefix: &[u8] = match conv {
            b'd' | b'i' => self.sign(negative),
            b'x' if self.alt && v != 0 => b"0x",
            b'X' if self.alt && v != 0 => b"0X",
            _ => b"",
        };
        let (l, z, r) = self.pads(prefix.len() + zeros + digits, self.zero && self.prec.is_none());
        o.fill(b' ', l);
        o.put(prefix);
        o.fill(b'0', z + zeros);
        o.put(&t[a..]);
        o.fill(b' ', r);
    }

    unsafe fn float(&self, o: &mut Out, conv: u8, x: f64) {
        let upper = conv.is_ascii_uppercase();
        let sign = self.sign(x.is_sign_negative());
        if !x.is_finite() {
            let m = x.to_bits() & ((1 << 52) - 1);
            let quiet = m >> 51 != 0;
            let s: &[u8] = match (m, x.is_sign_negative() && m == 1 << 51, quiet) {
                (0, _, _) => if upper { b"INF" } else { b"inf" },
                (_, true, _) => if upper { b"NAN(IND)" } else { b"nan(ind)" },
                (_, _, false) => if upper { b"NAN(SNAN)" } else { b"nan(snan)" },
                _ => if upper { b"NAN" } else { b"nan" },
            };
            // The C runtime puts the point that # asks for behind the text's first character, a minus included. Behind a
            // minus it then no longer sees an infinity or NaN: %a adds its 0x, and 0 pads with zeros.
            let dot = self.alt && self.prec == Some(0) && conv | 32 != b'g';
            let hex: &[u8] = match conv {
                b'a' if dot && x.is_sign_negative() => b"0x",
                b'A' if dot && x.is_sign_negative() => b"0X",
                _ => b"",
            };
            let (l, z, r) = self.pads(sign.len() + s.len() + dot as usize + hex.len(), self.zero && dot && x.is_sign_negative());
            o.fill(b' ', l);
            o.put(sign);
            let first = if dot && !x.is_sign_negative() { 1 } else { 0 };
            o.put(hex);
            o.fill(b'0', z);
            o.put(&s[..first]);
            if dot {
                o.put(b".");
            }
            o.put(&s[first..]);
            o.fill(b' ', r);
            return;
        }
        if conv | 32 == b'a' {
            return self.hex_float(o, upper, sign, x);
        }
        let mut d = Dec::new(x);
        let mut prec = self.prec.unwrap_or(6);
        let mut exp_form = conv | 32 == b'e';
        match conv | 32 {
            b'f' => d.round(d.point as i64 + prec as i64),
            b'e' => d.round(prec as i64 + 1),
            _ => {
                let p = prec.max(1);
                d.round(p as i64);
                let e = d.point as i64 - 1;
                exp_form = e < -4 || e >= p as i64;
                prec = if exp_form { p - 1 } else { (p as i64 - 1 - e) as usize };
                if !self.alt {
                    let used = if exp_form { d.n as i64 - 1 } else { d.n as i64 - d.point as i64 };
                    prec = prec.min(used.max(0) as usize);
                }
            }
        }
        let dot = prec > 0 || self.alt;
        let zero = self.zero;
        if exp_form {
            let e = d.point - 1;
            let mut t = [0u8; 5];
            t[0] = if upper { b'E' } else { b'e' };
            t[1] = if e < 0 { b'-' } else { b'+' };
            let m = e.unsigned_abs();
            let tail: &[u8] = if m >= 100 {
                t[2] = b'0' + (m / 100) as u8;
                t[3] = b'0' + (m / 10 % 10) as u8;
                t[4] = b'0' + (m % 10) as u8;
                &t[..5]
            } else {
                t[2] = b'0' + (m / 10) as u8;
                t[3] = b'0' + (m % 10) as u8;
                &t[..4]
            };
            let (l, z, r) = self.pads(sign.len() + 1 + dot as usize + prec + tail.len(), zero);
            o.fill(b' ', l);
            o.put(sign);
            o.fill(b'0', z);
            d.emit(o, 0, 1);
            if dot {
                o.put(b".");
            }
            d.emit(o, 1, prec);
            o.put(tail);
            o.fill(b' ', r);
        } else {
            let int = d.point.max(1) as usize;
            let (l, z, r) = self.pads(sign.len() + int + dot as usize + prec, zero);
            o.fill(b' ', l);
            o.put(sign);
            o.fill(b'0', z);
            d.emit(o, d.point as i64 - int as i64, int);
            if dot {
                o.put(b".");
            }
            d.emit(o, d.point as i64, prec);
            o.fill(b' ', r);
        }
    }

    unsafe fn hex_float(&self, o: &mut Out, upper: bool, sign: &[u8], x: f64) {
        let bits = x.to_bits();
        let mut m = bits & ((1 << 52) - 1);
        let mut e = (bits >> 52 & 0x7ff) as i32;
        if e == 0 {
            e = if m == 0 { 0 } else { -1022 };
        } else {
            m |= 1 << 52;
            e -= 1023;
        }
        let prec = self.prec.unwrap_or(13);
        if prec < 13 {
            let sh = 52 - 4 * prec as u32;
            let (half, rest) = (1u64 << (sh - 1), m & ((1 << sh) - 1));
            m >>= sh;
            if rest > half || rest == half && m & 1 == 1 {
                m += 1;
            }
            m <<= sh;
        }
        let set: &[u8; 16] = if upper { b"0123456789ABCDEF" } else { b"0123456789abcdef" };
        let mut t = [0u8; 13];
        for (i, c) in t.iter_mut().enumerate() {
            *c = set[(m >> (48 - 4 * i) & 15) as usize];
        }
        let mut u = [0u8; 6];
        let mut a = u.len();
        let mut v = e.unsigned_abs();
        loop {
            a -= 1;
            u[a] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        a -= 1;
        u[a] = if e < 0 { b'-' } else { b'+' };
        a -= 1;
        u[a] = if upper { b'P' } else { b'p' };
        let dot = prec > 0 || self.alt;
        let (l, z, r) = self.pads(sign.len() + 3 + dot as usize + prec + u.len() - a, self.zero);
        o.fill(b' ', l);
        o.put(sign);
        o.put(if upper { b"0X" } else { b"0x" });
        o.fill(b'0', z);
        o.put(&[b'0' + (m >> 52) as u8]);
        if dot {
            o.put(b".");
        }
        o.put(&t[..prec.min(13)]);
        o.fill(b'0', prec.saturating_sub(13));
        o.put(&u[a..]);
        o.fill(b' ', r);
    }
}

unsafe fn strnlen(s: *const u8, max: usize) -> usize {
    let mut n = 0;
    while n < max && *s.add(n) != 0 {
        n += 1;
    }
    n
}

/// A decimal number of the format; too large is invalid.
unsafe fn number(f: &mut *const u8) -> Option<usize> {
    let mut v = 0usize;
    while (**f).is_ascii_digit() {
        v = v * 10 + (**f - b'0') as usize;
        if v > i32::MAX as usize {
            return None;
        }
        *f = f.add(1);
    }
    Some(v)
}

fn is_size(c: u8) -> bool {
    matches!(c, b'h' | b'l' | b'j' | b'z' | b't' | b'I' | b'L' | b'w' | b'T')
}

/// The text of `fmt` into `o`. False after an invalid conversion (what came before it is written).
unsafe fn run(o: &mut Out, fmt: *const c_char, args: &mut dyn Args) -> bool {
    let mut f = fmt as *const u8;
    loop {
        let start = f;
        while *f != 0 && *f != b'%' {
            f = f.add(1);
        }
        o.raw(start, f.offset_from(start) as usize);
        if *f == 0 {
            return true;
        }
        f = f.add(1);
        if *f == b'%' {
            o.put(b"%");
            f = f.add(1);
            continue;
        }
        let mut s = Spec { minus: false, plus: false, space: false, alt: false, zero: false, width: 0, prec: None, size: Size::Int };
        loop {
            match *f {
                b'-' => s.minus = true,
                b'+' => s.plus = true,
                b' ' => s.space = true,
                b'#' => s.alt = true,
                b'0' => s.zero = true,
                _ => break,
            }
            f = f.add(1);
        }
        if *f == b'*' {
            f = f.add(1);
            let w = args.next().map_or(0, |a| a.bits as i32);
            s.minus |= w < 0;
            s.width = w.unsigned_abs() as usize;
        }
        if (*f).is_ascii_digit() {
            match number(&mut f) {
                Some(w) => s.width = w,
                None => return false,
            }
        }
        if *f == b'.' {
            f = f.add(1);
            s.prec = Some(0);
            if *f == b'*' {
                f = f.add(1);
                let p = args.next().map_or(-1, |a| a.bits as i32);
                s.prec = if p < 0 { None } else { Some(p as usize) };
            }
            if (*f).is_ascii_digit() {
                match number(&mut f) {
                    Some(p) => s.prec = Some(p),
                    None => return false,
                }
            }
        }
        // An I that is neither I32 nor I64 and stands before another size is skipped: %Ihd is %hd.
        while *f == b'I' && is_size(*f.add(1)) {
            f = f.add(1);
        }
        if is_size(*f) {
            let c = *f;
            f = f.add(1);
            s.size = match c {
                b'h' if *f == b'h' => Size::Char,
                b'h' => Size::Short,
                b'l' if *f == b'l' => Size::Quad,
                b'l' => Size::Long,
                b'I' if *f == b'3' && *f.add(1) == b'2' => Size::Int,
                b'I' | b'j' | b'z' | b't' => Size::Quad,
                _ => Size::Other,
            };
            if c == *f && (c == b'h' || c == b'l') {
                f = f.add(1);
            } else if c == b'I' && (*f == b'3' && *f.add(1) == b'2' || *f == b'6' && *f.add(1) == b'4') {
                f = f.add(2);
            }
            if is_size(*f) {
                return false;
            }
        }
        let conv = *f;
        let wide = s.size == Size::Long || conv != 0 && matches!(*f.sub(1), b'l' | b'w');
        match conv {
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' => {
                if s.size == Size::Other {
                    return false;
                }
                if let Some(a) = args.next() {
                    s.integer(o, conv, a.bits);
                }
            }
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => {
                if let Some(a) = args.next() {
                    s.float(o, conv, f64::from_bits(a.bits));
                }
            }
            b's' if !wide => {
                if let Some(a) = args.next() {
                    let p = if a.num || a.bits == 0 { b"(null)\0".as_ptr() } else { a.bits as usize as *const u8 };
                    s.text(o, p, strnlen(p, s.prec.unwrap_or(i32::MAX as usize)));
                }
            }
            b'c' if !wide => {
                if let Some(a) = args.next() {
                    s.text(o, &(a.bits as u8), 1);
                }
            }
            b'p' => {
                if let Some(a) = args.next() {
                    s.size = Size::Quad;
                    s.prec = Some(16);
                    s.alt = false;
                    s.integer(o, b'X', a.bits);
                }
            }
            // %n (which the C runtime refuses too) and wide text (nothing in the game formats any).
            b'n' | b's' | b'c' | b'S' | b'C' | b'Z' => return false,
            // Not a conversion: the text ends here, or the character stands for itself.
            0 => return true,
            _ => o.raw(f, 1),
        }
        f = f.add(1);
    }
}

// ---- The C functions --------------------------------------------------------------------------------------------------

#[inline(never)]
unsafe fn unbounded(buf: *mut c_char, fmt: *const c_char, args: &mut dyn Args) -> c_int {
    let mut b = Buf { p: buf as *mut u8, cap: usize::MAX, n: 0 };
    let mut o = Out { s: &mut b, n: 0 };
    let ok = run(&mut o, fmt, args);
    let n = o.n;
    if !ok {
        *buf = 0;
        return -1;
    }
    *buf.add(n) = 0;
    n as c_int
}

/// sprintf. Use `sprintf!`.
#[inline(never)]
pub unsafe fn sprintf_args(buf: *mut c_char, fmt: *const c_char, args: &[Arg]) -> c_int {
    unbounded(buf, fmt, &mut SliceArgs(args))
}

/// vsprintf, for a Rust variadic called from C++.
#[inline(never)]
pub unsafe fn vsprintf(buf: *mut c_char, fmt: *const c_char, args: VaList<'_>) -> c_int {
    unbounded(buf, fmt, &mut ListArgs(args))
}

/// _snprintf: at most `cap` bytes; the text's length, with a terminator only if there is room for it; -1 when the text
/// is longer than `cap` (the buffer is then full and not terminated). Use `snprintf_ms!`.
#[inline(never)]
pub unsafe fn snprintf_ms_args(buf: *mut c_char, cap: usize, fmt: *const c_char, args: &[Arg]) -> c_int {
    let mut b = Buf { p: buf as *mut u8, cap: if buf.is_null() { 0 } else { cap }, n: 0 };
    let mut o = Out { s: &mut b, n: 0 };
    let ok = run(&mut o, fmt, &mut SliceArgs(args));
    let n = o.n;
    if !buf.is_null() && b.n < cap {
        *buf.add(if ok { b.n } else { 0 }) = 0;
    }
    if !ok || !buf.is_null() && n > cap { -1 } else { n as c_int }
}

/// C99's snprintf: always terminated when `cap` is not 0; the whole text's length. Use `snprintf!`.
#[inline(never)]
pub unsafe fn snprintf_args(buf: *mut c_char, cap: usize, fmt: *const c_char, args: &[Arg]) -> c_int {
    let mut b = Buf { p: buf as *mut u8, cap: if buf.is_null() { 0 } else { cap }, n: 0 };
    let mut o = Out { s: &mut b, n: 0 };
    let ok = run(&mut o, fmt, &mut SliceArgs(args));
    let n = o.n;
    if !buf.is_null() && cap > 0 {
        *buf.add(if ok { b.n.min(cap - 1) } else { 0 }) = 0;
    }
    if ok { n as c_int } else { -1 }
}

/// fprintf. Use `fprintf!`.
#[inline(never)]
pub unsafe fn fprintf_args(f: *mut c_void, fmt: *const c_char, args: &[Arg]) -> c_int {
    let mut b = File { f, n: 0, b: [0; 1024] };
    let mut o = Out { s: &mut b, n: 0 };
    let ok = run(&mut o, fmt, &mut SliceArgs(args));
    let n = o.n;
    b.flush();
    if ok { n as c_int } else { -1 }
}

/// printf. Use `printf!`.
#[inline(never)]
pub unsafe fn printf_args(fmt: *const c_char, args: &[Arg]) -> c_int {
    fprintf_args(__acrt_iob_func(1), fmt, args)
}

/// puts: the text and a line feed.
pub unsafe fn puts(s: *const c_char) -> c_int {
    printf_args(c"%s\n".as_ptr(), &[s.arg()])
}

#[allow(unused_macros)]
macro_rules! cfmt_sprintf {
    ($buf:expr, $fmt:expr $(, $a:expr)* $(,)?) => {
        $crate::glue::cfmt::sprintf_args($buf, $fmt, &[$($crate::glue::cfmt::ToArg::arg($a)),*])
    };
}
#[allow(unused_macros)]
macro_rules! cfmt_snprintf_ms {
    ($buf:expr, $cap:expr, $fmt:expr $(, $a:expr)* $(,)?) => {
        $crate::glue::cfmt::snprintf_ms_args($buf, $cap, $fmt, &[$($crate::glue::cfmt::ToArg::arg($a)),*])
    };
}
#[allow(unused_macros)]
macro_rules! cfmt_snprintf {
    ($buf:expr, $cap:expr, $fmt:expr $(, $a:expr)* $(,)?) => {
        $crate::glue::cfmt::snprintf_args($buf, $cap, $fmt, &[$($crate::glue::cfmt::ToArg::arg($a)),*])
    };
}
#[allow(unused_macros)]
macro_rules! cfmt_printf {
    ($fmt:expr $(, $a:expr)* $(,)?) => {
        $crate::glue::cfmt::printf_args($fmt, &[$($crate::glue::cfmt::ToArg::arg($a)),*])
    };
}
#[allow(unused_macros)]
macro_rules! cfmt_fprintf {
    ($f:expr, $fmt:expr $(, $a:expr)* $(,)?) => {
        $crate::glue::cfmt::fprintf_args($f as *mut core::ffi::c_void, $fmt, &[$($crate::glue::cfmt::ToArg::arg($a)),*])
    };
}
#[allow(unused_imports)]
pub(crate) use {cfmt_fprintf as fprintf, cfmt_printf as printf, cfmt_snprintf as snprintf, cfmt_snprintf_ms as snprintf_ms, cfmt_sprintf as sprintf};

// ---- Reading numbers --------------------------------------------------------------------------------------------------

#[inline]
fn is_space(c: u8) -> bool {
    c == b' ' || (9..=13).contains(&c)
}

fn digit(c: u8) -> u32 {
    match c {
        b'0'..=b'9' => (c - b'0') as u32,
        b'a'..=b'z' => (c - b'a') as u32 + 10,
        b'A'..=b'Z' => (c - b'A') as u32 + 10,
        _ => 99,
    }
}

/// What an integer read found: the magnitude (saturated), its sign, the bytes used (0: no number).
struct Int {
    // seen: the bytes read, also when they make no number
    m: u64,
    over: bool,
    neg: bool,
    len: usize,
    seen: usize,
}

/// strtol's reading of at most `max` bytes (white space first; it counts).
unsafe fn read_int(s: *const u8, max: usize, mut base: u32) -> Int {
    let at = |i: usize| if i < max { *s.add(i) } else { 0 };
    let mut i = 0;
    while is_space(at(i)) {
        i += 1;
    }
    let neg = at(i) == b'-';
    if neg || at(i) == b'+' {
        i += 1;
    }
    let mut r = Int { m: 0, over: false, neg, len: 0, seen: 0 };
    r.seen = i;
    if (base == 0 || base == 16) && at(i) == b'0' && at(i + 1) | 32 == b'x' {
        i += 2; // without a digit behind it, no number at all
        r.seen = i;
        base = 16;
    } else if base == 0 {
        base = if at(i) == b'0' { 8 } else { 10 };
    }
    while digit(at(i)) < base {
        match r.m.checked_mul(base as u64).and_then(|v| v.checked_add(digit(at(i)) as u64)) {
            Some(v) => r.m = v,
            None => {
                r.over = true;
                r.m = u64::MAX;
            }
        }
        i += 1;
        r.len = i;
        r.seen = i;
    }
    r
}

/// strtol (32-bit long; out of range saturates).
pub unsafe fn strtol(s: *const c_char, end: *mut *mut c_char, base: c_int) -> i32 {
    let r = read_int(s as *const u8, usize::MAX, base as u32);
    if !end.is_null() {
        *end = s.add(r.len) as *mut c_char;
    }
    if r.neg {
        if r.m > 1 << 31 { i32::MIN } else { (r.m as u32).wrapping_neg() as i32 }
    } else {
        r.m.min(i32::MAX as u64) as i32
    }
}

/// strtoul (32-bit long; a minus negates; out of range is u32::MAX).
pub unsafe fn strtoul(s: *const c_char, end: *mut *mut c_char, base: c_int) -> u32 {
    let r = read_int(s as *const u8, usize::MAX, base as u32);
    if !end.is_null() {
        *end = s.add(r.len) as *mut c_char;
    }
    if r.m > u32::MAX as u64 {
        u32::MAX
    } else if r.neg {
        (r.m as u32).wrapping_neg()
    } else {
        r.m as u32
    }
}

/// atoi: strtol in base 10.
pub unsafe fn atoi(s: *const c_char) -> c_int {
    strtol(s, core::ptr::null_mut(), 10)
}

/// The two float types a number is read into, each rounded once from the text.
pub trait Real: Copy + core::str::FromStr {
    /// The significand's bits with the leading one, the exponent's bias.
    const BITS: u32;
    const BIAS: i64;
    fn of(bits: u64) -> Self;
    /// The neighbour away from zero.
    fn next(self) -> Self;
}
impl Real for f64 {
    const BITS: u32 = 53;
    const BIAS: i64 = 1023;
    fn of(bits: u64) -> f64 {
        f64::from_bits(bits)
    }
    fn next(self) -> f64 {
        f64::from_bits(self.to_bits() + 1)
    }
}
impl Real for f32 {
    const BITS: u32 = 24;
    const BIAS: i64 = 127;
    fn of(bits: u64) -> f32 {
        f32::from_bits(bits as u32)
    }
    fn next(self) -> f32 {
        f32::from_bits(self.to_bits() + 1)
    }
}

/// sign, exponent field and fraction as T.
fn pack<T: Real>(neg: bool, magnitude: u64) -> T {
    let sign = if T::BITS == 53 { 63 } else { 31 };
    T::of((neg as u64) << sign | magnitude)
}

/// m * 2^e (more = there was something below m's last bit), to nearest, a tie to even.
fn scale<T: Real>(neg: bool, m: u64, more: bool, e: i64) -> T {
    let infinity = (2 * T::BIAS as u64 + 1) << (T::BITS - 1);
    if m == 0 {
        return pack(neg, 0);
    }
    let lz = m.leading_zeros();
    let m = m << lz;
    let top = e - lz as i64 + 63; // the value is 1.xxx * 2^top
    if top > T::BIAS {
        return pack(neg, infinity);
    }
    let low = (1 - T::BIAS - top).max(0); // the bits a denormal lacks
    if low > T::BITS as i64 {
        return pack(neg, 0);
    }
    let shift = 64 - T::BITS + low as u32;
    let (q, rem) = if shift == 64 { (0, m) } else { (m >> shift, m << (64 - shift)) };
    let up = rem > 1 << 63 || rem == 1 << 63 && (more || q & 1 == 1);
    // A normal number's leading one adds 1 to the exponent field below; rounding up may carry into it.
    let field = if low > 0 { 0 } else { (top + T::BIAS - 1) as u64 };
    pack(neg, (field << (T::BITS - 1)) + q + up as u64)
}

/// A slip of ucrtbase's reading, kept because tables and typed numbers go through it: an exact tie between two T, given with
/// one to nine decimals, is rounded up even when the lower neighbour is the even one (50358.931640625 as a float). Its long
/// division by a denominator of one 32-bit word leaves a remainder 0 that does not compare equal to zero, if the numerator
/// had more than one word. True for the texts where that changes the result. `text`: a decimal number, without a sign.
fn tie_goes_up<T: Real>(text: &[u8], exponent: i64) -> bool {
    // The digits without leading and trailing zeros: at most 17 before the point and 9 behind it are of interest.
    let (mut v, mut n, mut zeros, mut point, mut dot) = (0u128, 0i64, 0u32, 0i64, false);
    for &c in text {
        match c {
            b'.' => dot = true,
            b'0'..=b'9' => {
                point += !dot as i64;
                if c == b'0' {
                    zeros += 1;
                    if v == 0 {
                        zeros = 0;
                        point -= 1;
                    }
                    continue;
                }
                n += zeros as i64 + 1;
                if n > 26 {
                    return false;
                }
                v = v * 10u128.pow(zeros + 1) + (c - b'0') as u128;
                zeros = 0;
            }
            _ => break,
        }
    }
    let decimals = n - (point + exponent);
    if !(1..=9).contains(&decimals) || n <= decimals {
        return false;
    }
    let unit = 10u128.pow(decimals as u32);
    let (whole, part) = (v / unit, v % unit);
    let bits = 128 - whole.leading_zeros();
    if bits > T::BITS {
        return false;
    }
    let need = T::BITS + 1 - bits; // one bit more than T holds: the tie's
    let part = part << need;
    let m = (whole << need) + part / unit;
    part % unit == 0 && part >> 32 != 0 && m & 3 == 1
}

/// A number's text: its value and length; Err: none, and how many bytes were read to know.
type Found<T> = Result<(T, usize), usize>;

/// Reads a real number from at most `max` bytes, white space first. strtod's way goes back to the longest text that is a
/// number ("1e+" is 1); sscanf's (`strict`) does not: a text that starts like a longer number and is none fails.
unsafe fn read_real<T: Real>(s: *const u8, max: usize, strict: bool) -> Found<T> {
    let at = |i: usize| if i < max { *s.add(i) } else { 0 };
    let mut i = 0;
    while is_space(at(i)) {
        i += 1;
    }
    let start = i;
    let neg = at(i) == b'-';
    if neg || at(i) == b'+' {
        i += 1;
    }
    let same = |i: usize, w: &[u8]| w.iter().enumerate().take_while(|(k, c)| at(i + k) | 32 == **c).count();
    let infinity = (2 * T::BIAS as u64 + 1) << (T::BITS - 1);
    if at(i) | 32 == b'i' {
        return match same(i, b"infinity") {
            8 => Ok((pack(neg, infinity), i + 8)),
            n if n == 3 || n > 3 && !strict => Ok((pack(neg, infinity), i + 3)),
            n => Err(i + n),
        };
    }
    if at(i) | 32 == b'n' {
        let n = same(i, b"nan");
        if n < 3 {
            return Err(i + n);
        }
        i += 3;
        let quiet = pack(neg, (1 << (T::BITS - 1)) - 1 | infinity);
        if at(i) != b'(' {
            return Ok((quiet, i));
        }
        let mut k = i + 1;
        if same(k, b"snan") == 4 && at(k + 4) == b')' {
            return Ok((pack(neg, infinity | 1), k + 5));
        }
        if same(k, b"ind") == 3 && at(k + 3) == b')' {
            return Ok((pack(true, infinity | 1 << (T::BITS - 2)), k + 4));
        }
        while at(k).is_ascii_alphanumeric() || at(k) == b'_' {
            k += 1;
        }
        return if at(k) == b')' {
            Ok((quiet, k + 1))
        } else if strict {
            Err(k)
        } else {
            Ok((quiet, i))
        };
    }
    let digits = i;
    let hex = at(i) == b'0' && at(i + 1) | 32 == b'x';
    let zero = i + 1; // the end of the 0 of a bare "0x"
    if hex {
        i += 2;
    }
    let base = if hex { 16 } else { 10 };
    let (mut any, mut point) = (false, false);
    let (mut m, mut more, mut e) = (0u64, false, 0i64); // hexadecimal: the value is m * 2^e
    loop {
        let c = at(i);
        if c == b'.' && !point {
            point = true;
        } else if digit(c) < base {
            any = true;
            if hex {
                if m >> 60 == 0 {
                    m = m << 4 | digit(c) as u64;
                    e -= 4 * point as i64;
                } else {
                    more |= c != b'0';
                    e += 4 * !point as i64;
                }
            }
        } else {
            break;
        }
        i += 1;
    }
    if !any {
        return if hex && !strict { Ok((pack(neg, 0), zero)) } else { Err(i) };
    }
    if at(i) | 32 == if hex { b'p' } else { b'e' } {
        let mut k = i + 1;
        let minus = at(k) == b'-';
        if minus || at(k) == b'+' {
            k += 1;
        }
        if at(k).is_ascii_digit() {
            let mut v = 0i64;
            while at(k).is_ascii_digit() {
                v = (v * 10 + (at(k) - b'0') as i64).min(1 << 40);
                k += 1;
            }
            e += if minus { -v } else { v };
            i = k;
        } else if strict {
            return Err(k);
        }
    }
    if hex {
        return Ok((scale(neg, m, more, e), i));
    }
    let text = core::str::from_utf8_unchecked(core::slice::from_raw_parts(s.add(start), i - start));
    match text.parse::<T>() {
        Ok(v) if tie_goes_up::<T>(&text.as_bytes()[(digits - start)..], e) => Ok((v.next(), i)),
        Ok(v) => Ok((v, i)),
        Err(_) => Err(i),
    }
}

/// atof.
pub unsafe fn atof(s: *const c_char) -> f64 {
    read_real::<f64>(s as *const u8, usize::MAX, false).map_or(0.0, |r| r.0)
}

/// Where `sscanf!` puts a value: the address and the bytes that belong to it.
pub type Dest = *mut c_void;

/// sscanf for the conversions the game's formats use: %d %i %u %o %x (h, hh, l, ll, I64), %e %f %g (l: a double) and %s,
/// each with an optional width, and white space and plain characters. Any other conversion ends the reading. The result
/// is the number of values stored; -1 when the text ends before the first value is complete.
#[inline(never)]
pub unsafe fn sscanf_args(text: *const c_char, fmt: *const c_char, dest: &[Dest]) -> c_int {
    let mut s = text as *const u8;
    let mut f = fmt as *const u8;
    let mut got = 0;
    let mut dest = dest.iter();
    // No match, with the next character at p.
    let fail = |got: c_int, p: *const u8| if got == 0 && *p == 0 { -1 } else { got };
    loop {
        if is_space(*f) {
            while is_space(*f) {
                f = f.add(1);
            }
            while is_space(*s) {
                s = s.add(1);
            }
            continue;
        }
        if *f == 0 {
            return got;
        }
        if *f != b'%' || *f.add(1) == b'%' {
            if *f == b'%' {
                f = f.add(1);
            }
            if *s != *f {
                return fail(got, s);
            }
            s = s.add(1);
            f = f.add(1);
            continue;
        }
        f = f.add(1);
        let width = match number(&mut f) {
            Some(0) => usize::MAX,
            Some(w) => w,
            None => return got,
        };
        let mut size = Size::Int;
        match *f {
            b'h' => {
                f = f.add(1);
                size = Size::Short;
                if *f == b'h' {
                    f = f.add(1);
                    size = Size::Char;
                }
            }
            b'l' => {
                f = f.add(1);
                size = Size::Long;
                if *f == b'l' {
                    f = f.add(1);
                    size = Size::Quad;
                }
            }
            b'I' if *f.add(1) == b'6' && *f.add(2) == b'4' => {
                f = f.add(3);
                size = Size::Quad;
            }
            _ => {}
        }
        while is_space(*s) {
            s = s.add(1);
        }
        let conv = *f;
        f = f.add(1);
        if !matches!(conv, b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'e' | b'f' | b'g' | b'E' | b'G' | b's') {
            return got;
        }
        if *s == 0 {
            return fail(got, s);
        }
        let Some(&to) = dest.next() else { return got };
        match conv {
            b's' => {
                let to = to as *mut u8;
                let mut n = 0;
                while n < width && *s != 0 && !is_space(*s) {
                    *to.add(n) = *s;
                    n += 1;
                    s = s.add(1);
                }
                *to.add(n) = 0;
            }
            b'e' | b'f' | b'g' | b'E' | b'G' => {
                if size == Size::Long {
                    let (v, n) = match read_real::<f64>(s, width, true) {
                        Ok(r) => r,
                        Err(n) => return fail(got, s.add(n)),
                    };
                    (to as *mut f64).write_unaligned(v);
                    s = s.add(n);
                } else {
                    let (v, n) = match read_real::<f32>(s, width, true) {
                        Ok(r) => r,
                        Err(n) => return fail(got, s.add(n)),
                    };
                    (to as *mut f32).write_unaligned(v);
                    s = s.add(n);
                }
            }
            _ => {
                let base = match conv {
                    b'i' => 0,
                    b'o' => 8,
                    b'x' | b'X' => 16,
                    _ => 10,
                };
                let r = read_int(s, width, base);
                if r.len == 0 {
                    return fail(got, s.add(r.seen));
                }
                s = s.add(r.len);
                // Read as 64 bits (out of range saturates), stored as the size says.
                let v = if matches!(conv, b'd' | b'i') {
                    let limit = i64::MAX as u64 + r.neg as u64;
                    if r.neg { r.m.min(limit).wrapping_neg() } else { r.m.min(limit) }
                } else if r.over || !r.neg {
                    r.m
                } else {
                    r.m.wrapping_neg()
                };
                match size {
                    Size::Char => (to as *mut u8).write_unaligned(v as u8),
                    Size::Short => (to as *mut u16).write_unaligned(v as u16),
                    Size::Quad => (to as *mut u64).write_unaligned(v),
                    _ => (to as *mut u32).write_unaligned(v as u32),
                }
            }
        }
        got += 1;
    }
}
#[allow(unused_macros)]
macro_rules! cfmt_sscanf {
    ($s:expr, $fmt:expr $(, $a:expr)* $(,)?) => {
        $crate::glue::cfmt::sscanf_args($s, $fmt, &[$($a as *mut _ as *mut core::ffi::c_void),*])
    };
}
#[allow(unused_imports)]
pub(crate) use cfmt_sscanf as sscanf;

/// `_vsnprintf`, for a Rust variadic of a retired build (at the end: a line added above moves the panic locations of every build).
#[cfg(any(feature = "retired_files", feature = "retired_host_display"))]
#[inline(never)]
pub unsafe fn vsnprintf_ms(buf: *mut c_char, cap: usize, fmt: *const c_char, args: VaList<'_>) -> c_int {
    let mut b = Buf { p: buf as *mut u8, cap: if buf.is_null() { 0 } else { cap }, n: 0 };
    let mut o = Out { s: &mut b, n: 0 };
    let ok = run(&mut o, fmt, &mut ListArgs(args));
    let n = o.n;
    if !buf.is_null() && b.n < cap {
        *buf.add(if ok { b.n } else { 0 }) = 0;
    }
    if !ok || !buf.is_null() && n > cap { -1 } else { n as c_int }
}
