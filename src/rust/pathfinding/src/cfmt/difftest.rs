//! The differential test of cfmt.rs against the C runtime the game links (tools/rust-format-difftest.mjs builds it with
//! llvm-mingw's libraries: the same sprintf, _snprintf, vsprintf, fprintf, sscanf, atof, atoi, strtol, strtoul). The
//! only place where the crate still names those C functions. Arguments: rounds, seed, and a file of formats (one per
//! line, C escapes already resolved except \n, \r, \t and \\, which the runner writes escaped).
#![allow(static_mut_refs)]
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;
use glue::cfmt::{self, Arg};
use std::ffi::{c_char, c_int, c_void, VaList};

extern "C" {
    fn sprintf(b: *mut c_char, f: *const c_char, ...) -> c_int;
    fn _snprintf(b: *mut c_char, n: usize, f: *const c_char, ...) -> c_int;
    fn snprintf(b: *mut c_char, n: usize, f: *const c_char, ...) -> c_int;
    fn vsprintf(b: *mut c_char, f: *const c_char, a: VaList<'_>) -> c_int;
    fn fprintf(fp: *mut c_void, f: *const c_char, ...) -> c_int;
    fn sscanf(s: *const c_char, f: *const c_char, ...) -> c_int;
    fn atof(s: *const c_char) -> f64;
    fn atoi(s: *const c_char) -> c_int;
    fn strtol(s: *const c_char, e: *mut *mut c_char, b: c_int) -> i32;
    fn strtoul(s: *const c_char, e: *mut *mut c_char, b: c_int) -> u32;
    fn tmpfile() -> *mut c_void;
    fn fclose(f: *mut c_void) -> c_int;
    fn fflush(f: *mut c_void) -> c_int;
    fn rewind(f: *mut c_void);
    fn fread(p: *mut c_void, s: usize, n: usize, f: *mut c_void) -> usize;
    fn _set_invalid_parameter_handler(h: Option<unsafe extern "C" fn(*const u16, *const u16, *const u16, u32, usize)>) -> *mut c_void;
}
static mut INVALID: u64 = 0;
unsafe extern "C" fn on_invalid(_: *const u16, _: *const u16, _: *const u16, _: u32, _: usize) {
    INVALID += 1;
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d049bb133111eb);
        z ^ z >> 31
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick<'a, T>(&mut self, s: &'a [T]) -> &'a T {
        &s[self.below(s.len() as u64) as usize]
    }
}

const CAP: usize = 12000;
struct Test {
    r: Rng,
    names: Vec<(&'static str, u64, u64)>,
    a: Vec<u8>,
    b: Vec<u8>,
}
fn show(b: &[u8]) -> String {
    b.iter().take(160).flat_map(|c| std::ascii::escape_default(*c)).map(|c| c as char).collect()
}
const STRINGS: [&[u8]; 9] = [b"\0", b"a\0", b"Joseph\0", b"%d%s\0", b"M\xe9lange \xfc\xdf\0", b"C:\\data\\x.tbl\0", b"0123456789012345678901234567890123456789\0",
    b"\t\n\0", b" \0"];

impl Test {
    fn row(&mut self, name: &'static str, bad: bool, what: impl FnOnce(&Test) -> String) {
        let i = match self.names.iter().position(|n| n.0 == name) {
            Some(i) => i,
            None => {
                self.names.push((name, 0, 0));
                self.names.len() - 1
            }
        };
        self.names[i].1 += 1;
        if bad {
            self.names[i].2 += 1;
            if self.names[i].2 <= 12 {
                println!("  {name}: {}", what(self));
            }
        }
    }

    fn double(&mut self) -> f64 {
        let r = &mut self.r;
        let v = match r.below(16) {
            0 | 1 => f64::from_bits(r.next()),
            2 | 3 => f32::from_bits(r.next() as u32) as f64,
            // Ties: k / 2^n.
            4 | 5 | 6 => (r.below(1 << 12) as f64) / (1u64 << r.below(12)) as f64,
            // Decimals as a float holds them, and as a double.
            7 | 8 => (r.below(100000) as f32 / 10f32.powi(r.below(6) as i32)) as f64,
            9 => r.below(1000000) as f64 / 10f64.powi(r.below(8) as i32),
            10 => r.below(1 << 30) as f64,
            11 => 10f64.powi(r.below(40) as i32 - 20) * *r.pick(&[1.0, 0.5, 9.5, 0.99999999, 9.9999995, 0.95]),
            12 => f64::from_bits(r.below(1 << 20)),
            13 => *r.pick(&[0.0, 1.0, f64::MAX, f64::MIN_POSITIVE, f32::MAX as f64, 0.5, 1.5, 2.5, 1e15, 1e16, 1e21, 1e22, 123456.5, 999999.5, 0.0001, 0.00001]),
            14 => f64::from_bits(0x7ff << 52 | *r.pick(&[0, 1, 1 << 51, (1 << 51) + 1, (1 << 52) - 1, (1 << 51) - 1])),
            _ => (r.next() as i64 as f64) * 2f64.powi(r.below(100) as i32 - 80),
        };
        if r.below(3) == 0 { -v } else { v }
    }

    fn int(&mut self) -> u64 {
        let r = &mut self.r;
        match r.below(6) {
            0 => r.next(),
            1 => r.next() as i32 as i64 as u64,
            2 => *r.pick(&[0, 1, u64::MAX, i32::MAX as u64, i32::MIN as i64 as u64, i64::MIN as u64, u32::MAX as u64, 255, 256, 32768, 65535]),
            _ => (r.below(20000) as i64 - 10000) as u64,
        }
    }

    /// The argument slots a format takes, by the C runtime's grammar. None: it asks for wide text, which cfmt refuses.
    fn args(&mut self, f: &[u8]) -> Option<Vec<Arg>> {
        let mut v = Vec::new();
        let at = |i: usize| f.get(i).copied().unwrap_or(0);
        let size = |c: u8| c != 0 && b"hljztILwT".contains(&c);
        let mut i = 0;
        while i < f.len() {
            i += 1;
            if f[i - 1] != b'%' {
                continue;
            }
            if at(i) == b'%' {
                i += 1;
                continue;
            }
            while b"-+ #0".contains(&at(i)) {
                i += 1;
            }
            for part in 0..2 {
                if part == 1 {
                    if at(i) != b'.' {
                        break;
                    }
                    i += 1;
                }
                if at(i) == b'*' {
                    v.push(Arg { bits: (self.r.below(40) as i64 - 12) as u64, num: true });
                    i += 1;
                }
                let digits = i;
                while at(i).is_ascii_digit() {
                    i += 1;
                }
                if (5..10).contains(&(i - digits)) {
                    return None; // longer than the test's buffers
                }
            }
            while at(i) == b'I' && size(at(i + 1)) {
                i += 1;
            }
            let c = at(i);
            if size(c) {
                i += 1;
                if (c == b'h' || c == b'l') && at(i) == c {
                    i += 1;
                } else if c == b'I' && (at(i) == b'6' && at(i + 1) == b'4' || at(i) == b'3' && at(i + 1) == b'2') {
                    i += 2;
                }
                if size(at(i)) {
                    return Some(v); // invalid
                }
            }
            match at(i) {
                b's' | b'c' if c == b'l' || c == b'w' => return None,
                b's' => {
                    let s = if self.r.below(20) == 0 { std::ptr::null() } else { self.r.pick(&STRINGS).as_ptr() };
                    v.push(Arg { bits: s as u64, num: false });
                }
                b'a' | b'A' | b'e' | b'E' | b'f' | b'F' | b'g' | b'G' => v.push(Arg { bits: self.double().to_bits(), num: true }),
                b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'c' | b'p' | b'n' => v.push(Arg { bits: self.int(), num: true }),
                _ => {}
            }
            i += 1;
        }
        Some(v)
    }

    unsafe fn sprintf(&mut self, name: &'static str, f: &[u8], v: &[Arg]) {
        let mut s = [0u64; 32];
        for (i, a) in v.iter().take(32).enumerate() {
            s[i] = a.bits;
        }
        self.a.fill(0xcc);
        self.b.fill(0xcc);
        let fp = f.as_ptr() as *const c_char;
        let ra = sprintf(self.a.as_mut_ptr() as *mut c_char, fp, s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7], s[8], s[9], s[10], s[11],
            s[12], s[13], s[14], s[15], s[16], s[17], s[18], s[19], s[20], s[21], s[22], s[23], s[24], s[25], s[26], s[27], s[28], s[29], s[30], s[31]);
        let rb = cfmt::sprintf_args(self.b.as_mut_ptr() as *mut c_char, fp, v);
        let n = (ra.max(rb).max(0) as usize + 64).min(CAP);
        let bad = ra != rb || self.a[..n] != self.b[..n];
        self.row(name, bad, |t| format!("\"{}\" {:x?}: C {ra} \"{}\", Rust {rb} \"{}\"", show(f), v.iter().map(|a| a.bits).collect::<Vec<_>>(),
            show(&t.a[..ra.max(0) as usize + 1]), show(&t.b[..rb.max(0) as usize + 1])));
    }

    unsafe fn snprintf(&mut self, f: &[u8], v: &[Arg]) {
        let mut s = [0u64; 8];
        for (i, a) in v.iter().take(8).enumerate() {
            s[i] = a.bits;
        }
        let fp = f.as_ptr() as *const c_char;
        let len = _snprintf(std::ptr::null_mut(), 0, fp, s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]);
        let l2 = cfmt::snprintf_ms_args(std::ptr::null_mut(), 0, fp, v);
        self.row("_snprintf length", len != l2, |_| format!("\"{}\": C {len}, Rust {l2}", show(f)));
        let cap = match self.r.below(4) {
            0 => len as i64,
            1 => self.r.below(len.max(1) as u64) as i64,
            2 => len as i64 + 1,
            _ => len as i64 - 1,
        }
        .clamp(0, CAP as i64 - 64) as usize;
        self.a.fill(0xcc);
        self.b.fill(0xcc);
        let ra = _snprintf(self.a.as_mut_ptr() as *mut c_char, cap, fp, s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]);
        let rb = cfmt::snprintf_ms_args(self.b.as_mut_ptr() as *mut c_char, cap, fp, v);
        let bad = ra != rb || self.a[..cap + 64] != self.b[..cap + 64];
        self.row("_snprintf", bad, |t| format!("\"{}\" cap {cap}: C {ra} \"{}\", Rust {rb} \"{}\"", show(f), show(&t.a[..cap + 2]), show(&t.b[..cap + 2])));
        self.a.fill(0xcc);
        self.b.fill(0xcc);
        let ra = snprintf(self.a.as_mut_ptr() as *mut c_char, cap, fp, s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]);
        let rb = cfmt::snprintf_args(self.b.as_mut_ptr() as *mut c_char, cap, fp, v);
        let bad = ra != rb || self.a[..cap + 64] != self.b[..cap + 64];
        self.row("snprintf (C99)", bad, |t| format!("\"{}\" cap {cap}: C {ra} \"{}\", Rust {rb} \"{}\"", show(f), show(&t.a[..cap + 2]), show(&t.b[..cap + 2])));
    }

    fn spec(&mut self, convs: &[u8]) -> Vec<u8> {
        let r = &mut self.r;
        let mut f = vec![b'%'];
        for c in b"-+ #0" {
            if r.below(4) == 0 {
                f.push(*c);
            }
        }
        match r.below(5) {
            0 | 1 => {}
            2 => f.push(b'*'),
            3 => f.extend(r.below(40).to_string().bytes()),
            _ => f.extend(r.below(12).to_string().bytes()),
        }
        match r.below(7) {
            0 | 1 => {}
            2 => f.extend(b".*"),
            3 => f.push(b'.'),
            4 => {
                let most = if r.below(4) == 0 { 1100 } else { 400 }; // the smallest number has 1,074 decimals
                f.extend(format!(".{}", r.below(most)).bytes())
            }
            _ => f.extend(format!(".{}", r.below(20)).bytes()),
        }
        let c = *r.pick(convs);
        if b"diouxX".contains(&c) {
            f.extend(*r.pick(&[&b""[..], b"", b"", b"h", b"hh", b"l", b"ll", b"I64", b"I32", b"I", b"z", b"j", b"t"]));
        }
        f.push(c);
        f
    }

    fn number(&mut self) -> Vec<u8> {
        let mut s = Vec::new();
        for _ in 0..self.r.below(3) {
            s.push(*self.r.pick(b" \t\n\r\x0b\x0c \xa0"));
        }
        if self.r.below(3) == 0 {
            s.push(*self.r.pick(b"-+-+-"));
        }
        match self.r.below(12) {
            0 => {
                let v = self.double();
                s.extend(format!("{v}").bytes().take(1200));
            }
            1 => {
                let v = self.double();
                s.extend(format!("{v:e}").bytes());
            }
            2 => s.extend(self.int().to_string().bytes()),
            3 => s.extend(format!("0x{:x}", self.int()).bytes()),
            4 => s.extend(*self.r.pick(&[&b"inf"[..], b"INFinity", b"infin", b"nan", b"NaN(1)", b"nan(snan)", b"nan(ind)", b"nan(", b"nan(x y)", b"nan(SNAN)", b"nan(Ind)", b"nan(_a1)", b"nan()", b"nan(snan", b"nan(ind1)", b"0x1.fffffffffffff8", b"0x1.fffffff8p-1", b"0x1.0000000000000800000000000001", b"0x0.00000001p-1060", b"0x1.8p-1074", b"0x1p-1075", b"0x1p99999999999999999999", b"0x1p+", b"0x1.8p-149", b"0x1ffffffp-150", b"in", b"na", b"0x", b"0X1p4",
                b"0x1.8p1", b".", b"-.", b"e5", b".e5", b"1e", b"1e+", b"1e-", b"1.e", b"1d5", b"1D5", b"", b"0x.8", b"1e99999999999999999999", b"1e-99999999999999999999",
                b"0e99999999999", b"2147483648", b"4294967296", b"99999999999999999999999", b"08", b"0", b"00x1"])),
            5 => {
                // Near a tie between two doubles: a midpoint's exact digits, cut or extended.
                let b = self.r.next() & !(0x7ff << 52 | 1 << 63) | (900 + self.r.below(250)) << 52;
                let (x, y) = (f64::from_bits(b), f64::from_bits(b + 1));
                let mut t = format!("{:.1100}", x);
                let _ = y;
                let k = self.r.below(t.len() as u64) as usize;
                t.truncate(k);
                s.extend(t.bytes());
            }
            6 => {
                // The exact midpoint of two floats (a double), one digit more or not.
                let b = self.r.next() as u32 & 0x007f_ffff | (100 + self.r.below(60) as u32) << 23;
                let m = (f32::from_bits(b) as f64 + f32::from_bits(b + 1) as f64) / 2.0;
                s.extend(format!("{m:.170}").bytes());
                if self.r.below(2) == 0 {
                    s.push(b'1');
                }
            }
            9 => {
                // A whole number and k / 2^n: ties between two floats, or two doubles, with few decimals.
                let whole = self.r.next() >> *self.r.pick(&[9u32, 10, 11, 12, 13, 15, 17, 19, 21, 38, 40, 41, 43, 45, 47, 49, 53, 57]);
                let n = 1 + self.r.below(12) as u32;
                let part = (self.r.below(1 << n) | 1) as u128 * 5u128.pow(n);
                let t = format!("{whole}.{part:0w$}", w = n as usize);
                match self.r.below(4) {
                    0 => s.extend(format!("{t}000").bytes()),
                    1 => s.extend(format!("00{t}e0").bytes()),
                    2 => {
                        let k = t.find('.').unwrap();
                        s.extend(format!("{}.{}{}e{}", &t[..1], &t[1..k], &t[k + 1..], k - 1).bytes());
                    }
                    _ => s.extend(t.bytes()),
                }
            }
            7 => {
                for _ in 0..self.r.below(900) {
                    s.push(b'0' + self.r.below(10) as u8);
                    if self.r.below(300) == 0 {
                        s.push(b'.');
                    }
                }
            }
            8 => {
                s.extend(format!("0x{:x}.{:x}p{}", self.r.next() >> self.r.below(64), self.r.next() >> self.r.below(64), self.r.below(2400) as i64 - 1200).bytes());
            }
            _ => {
                for _ in 0..self.r.below(9) {
                    s.push(*self.r.pick(b"0123456789012345678901234567890...eE+-xXafp "));
                }
            }
        }
        if self.r.below(3) == 0 {
            s.push(*self.r.pick(b" xef.-+9,\"\0"));
        }
        s.push(0);
        s
    }

    unsafe fn read(&mut self) {
        let s = self.number();
        let p = s.as_ptr() as *const c_char;
        let (x, y) = (atof(p), cfmt::atof(p));
        self.row("atof", x.to_bits() != y.to_bits(), |_| format!("\"{}\": C {x:e} {:x}, Rust {y:e} {:x}", show(&s), x.to_bits(), y.to_bits()));
        let (x, y) = (atoi(p), cfmt::atoi(p));
        self.row("atoi", x != y, |_| format!("\"{}\": C {x}, Rust {y}", show(&s)));
        let base = *self.r.pick(&[0, 0, 10, 16, 8, 16]);
        let (mut e, mut g) = (std::ptr::null_mut(), std::ptr::null_mut());
        let (x, y) = (strtol(p, &mut e, base), cfmt::strtol(p, &mut g, base));
        self.row("strtol", x != y || e != g, |_| format!("\"{}\" base {base}: C {x} +{}, Rust {y} +{}", show(&s), e.offset_from(p), g.offset_from(p)));
        let (x, y) = (strtoul(p, &mut e, base), cfmt::strtoul(p, &mut g, base));
        self.row("strtoul", x != y || e != g, |_| format!("\"{}\" base {base}: C {x} +{}, Rust {y} +{}", show(&s), e.offset_from(p), g.offset_from(p)));
    }

    unsafe fn scan(&mut self, f: &[u8]) {
        let mut text = Vec::new();
        for _ in 0..self.r.below(16) {
            let mut n = self.number();
            n.pop();
            if self.r.below(4) > 0 {
                n = if self.r.below(2) == 0 { self.int().to_string().into_bytes() } else { n };
            }
            text.extend(n);
            if self.r.below(12) > 0 {
                text.push(*self.r.pick(b" \t "));
            }
        }
        text.push(0);
        let mut a = [[0xccu8; 256]; 16];
        let mut b = a;
        let d: Vec<*mut c_void> = b.iter_mut().map(|x| x.as_mut_ptr() as *mut c_void).collect();
        let m: Vec<*mut u8> = a.iter_mut().map(|x| x.as_mut_ptr()).collect();
        let (p, fp) = (text.as_ptr() as *const c_char, f.as_ptr() as *const c_char);
        let ra = sscanf(p, fp, m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10], m[11], m[12], m[13], m[14], m[15]);
        let rb = cfmt::sscanf_args(p, fp, &d);
        self.row("sscanf", ra != rb || a != b, |_| {
            let k = (0..16).find(|i| a[*i] != b[*i]);
            format!("\"{}\" of \"{}\": C {ra}, Rust {rb}, value {k:?} {:x?} {:x?}", show(f), text.iter().flat_map(|c| std::ascii::escape_default(*c)).map(|c| c as char).collect::<String>(), k.map(|k| &a[k][..8]), k.map(|k| &b[k][..8]))
        });
    }
}

unsafe extern "C" fn list_c(b: *mut c_char, f: *const c_char, a: ...) -> c_int {
    vsprintf(b, f, a)
}
unsafe extern "C" fn list_rust(b: *mut c_char, f: *const c_char, a: ...) -> c_int {
    cfmt::vsprintf(b, f, a)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rounds: u64 = a.get(1).map_or(1_000_000, |s| s.parse().unwrap());
    let seed: u64 = a.get(2).map_or(1, |s| s.parse().unwrap());
    let mut t = Test { r: Rng(seed), names: Vec::new(), a: vec![0; CAP], b: vec![0; CAP] };
    unsafe {
        _set_invalid_parameter_handler(Some(on_invalid));
        // 1. Every format of up to four characters after the %, and longer random ones: the format's grammar.
        let set = b"%.*059-+ #hlI6432zLwTndscfxyg";
        let one = |t: &mut Test, tail: &[u8]| {
            let mut f = b"<%".to_vec();
            f.extend(tail);
            f.extend(b">\0");
            if let Some(v) = t.args(&f[..f.len() - 1]) {
                t.sprintf("format grammar", &f, &v);
            }
        };
        for len in 0..=4u32 {
            for k in 0..(set.len() as u64).pow(len) {
                let mut k = k;
                let tail: Vec<u8> = (0..len).map(|_| { let c = set[(k % set.len() as u64) as usize]; k /= set.len() as u64; c }).collect();
                one(&mut t, &tail);
            }
        }
        for tail in [&b"2147483648d"[..], b"99999999999d", b".2147483648f", b"5.99999999999s", b"99999999999>"] {
            one(&mut t, tail);
        }
        for _ in 0..rounds / 4 {
            let n = 5 + t.r.below(4);
            let tail: Vec<u8> = (0..n).map(|_| *t.r.pick(set)).collect();
            one(&mut t, &tail);
        }
        // 2. Random conversions and values.
        for _ in 0..rounds {
            for (name, convs) in [("floats", &b"fFeEgGaA"[..]), ("integers", b"diouxXp"), ("text", b"sc")] {
                let mut f = t.spec(convs);
                f.push(0);
                let v = t.args(&f[..f.len() - 1]).unwrap();
                t.sprintf(name, &f, &v);
                if t.r.below(4) == 0 {
                    t.snprintf(&f, &v);
                }
            }
            t.read();
        }
        // 3. The formats of the game: the crate's literals and those of its text tables.
        if let Some(p) = a.get(3) {
            let raw = std::fs::read(p).unwrap();
            let list: Vec<Vec<u8>> = raw.split(|c| *c == b'\n').filter(|l| !l.is_empty()).map(|l| {
                let mut o = Vec::new();
                let mut i = 0;
                while i < l.len() {
                    if l[i] == b'\\' && i + 1 < l.len() {
                        i += 1;
                        o.push(match l[i] { b'n' => b'\n', b't' => b'\t', b'r' => b'\r', c => c });
                    } else {
                        o.push(l[i]);
                    }
                    i += 1;
                }
                o.push(0);
                o
            }).collect();
            println!("{} formats in the list", list.len());
            for f in &list {
                for _ in 0..(rounds / 1000).clamp(20, 2000) {
                    match t.args(&f[..f.len() - 1]) {
                        Some(v) if v.len() <= 32 => t.sprintf("the game's formats", f, &v),
                        _ => println!("  not tested: {}", show(f)),
                    }
                }
            }
        }
        // 4. sscanf: the game's formats and more of the same conversions.
        for _ in 0..rounds {
            let f: &[u8] = *t.r.pick(&[&b"%d%7s\0"[..], b"%d %d %f %f %f %d %f %d %f %d %f %f %f %d\0", b"%f\0", b"%d %hd\0", b"%x %x %I64x\0", b"%lf %s\0", b"%i,%u\0", b"%3d%2x%5f\0",
                b" %hhd %o\0", b"%lld %ld\0", b"%31s %31s\0", b"%d%%%d\0", b"%4e%s\0", b"%2i%s\0", b"%1f%s\0"]);
            t.scan(f);
        }
        // 5. A C va_list, a buffer that is its own argument, and a FILE in text mode.
        for _ in 0..rounds / 20 {
            let mut f = Vec::new();
            for _ in 0..4 {
                f.extend(t.spec(b"dfgsxce"));
                f.extend(b", \n");
            }
            f.push(0);
            let v = t.args(&f[..f.len() - 1]).unwrap();
            let mut s = [0u64; 12];
            for (i, a) in v.iter().enumerate() {
                s[i] = a.bits;
            }
            let fp = f.as_ptr() as *const c_char;
            t.a.fill(0xcc);
            t.b.fill(0xcc);
            let ra = list_c(t.a.as_mut_ptr() as *mut c_char, fp, s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7], s[8], s[9], s[10], s[11]);
            let rb = list_rust(t.b.as_mut_ptr() as *mut c_char, fp, s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7], s[8], s[9], s[10], s[11]);
            let bad = ra != rb || t.a != t.b;
            t.row("vsprintf", bad, |_| format!("\"{}\"", show(&f)));
        }
        for f in [&b"%s\0"[..], b"%s, more\0", b"%.3s!\0", b"%s%s\0", b"x%s\0"] {
            for s in &STRINGS[1..] {
                t.a.fill(0xcc);
                t.a[..s.len()].copy_from_slice(s);
                t.b.copy_from_slice(&t.a);
                let fp = f.as_ptr() as *const c_char;
                if f[0] == b'x' {
                    // Text written before the argument is read: only the first bytes are defined to be the same.
                    t.a[s.len() + 8] = 0;
                    t.b[s.len() + 8] = 0;
                }
                let (pa, pb) = (t.a.as_mut_ptr() as *mut c_char, t.b.as_mut_ptr() as *mut c_char);
                let ra = sprintf(pa, fp, pa, pa);
                let rb = cfmt::sprintf!(pb, fp, pb, pb);
                let bad = ra != rb || t.a != t.b;
                t.row("overlap", bad, |t| format!("\"{}\" \"{}\": C {ra} \"{}\", Rust {rb} \"{}\"", show(f), show(s), show(&t.a[..64]), show(&t.b[..64])));
            }
        }
        let (fa, fb) = (tmpfile(), tmpfile());
        if fa.is_null() || fb.is_null() {
            println!("  fprintf: tmpfile failed");
            t.row("fprintf", true, |_| "no temporary file".into());
        } else {
            for _ in 0..rounds / 50 {
                let mut f = b"line\n".to_vec();
                f.extend(t.spec(b"dfgsxc"));
                f.extend(*t.r.pick(&[&b"\n\0"[..], b"\r\n\0", b"\0", b"\n%1500d\n\0"]));
                let v = t.args(&f[..f.len() - 1]).unwrap();
                let s: Vec<u64> = v.iter().map(|a| a.bits).chain([0; 8]).collect();
                let fp = f.as_ptr() as *const c_char;
                let ra = fprintf(fa, fp, s[0], s[1], s[2], s[3], s[4]);
                let rb = cfmt::fprintf_args(fb, fp, &v);
                t.row("fprintf", ra != rb, |_| format!("\"{}\": C {ra}, Rust {rb}", show(&f)));
            }
            let read = |f| {
                fflush(f);
                rewind(f);
                let mut all: Vec<u8> = Vec::new();
                let mut b = vec![0u8; 1 << 16];
                loop {
                    let n = fread(b.as_mut_ptr() as *mut c_void, 1, b.len(), f);
                    if n == 0 {
                        break;
                    }
                    all.extend(&b[..n]);
                }
                fclose(f);
                all
            };
            let (x, y) = (read(fa), read(fb));
            let k = x.iter().zip(&y).position(|(a, b)| a != b).unwrap_or(0);
            println!("  fprintf: {} and {} bytes written", x.len(), y.len());
            if x != y {
                println!("  first difference at {k}: {:?} {:?}", show(&x[k.saturating_sub(20)..]), show(&y[k.saturating_sub(20)..]));
            }
            t.row("fprintf's file", x.is_empty() || x != y, |_| "the two files differ".into());
        }
        // 6. What cfmt defines and C does not: no argument is read that was not given.
        for (f, want) in [(&b"a%db\0"[..], &b"ab"[..]), (b"%s|%.3f|%*d|%c\0", b"|||"), (b"%s\0", b"")] {
            t.b.fill(0xcc);
            let n = cfmt::sprintf_args(t.b.as_mut_ptr() as *mut c_char, f.as_ptr() as *const c_char, &[]);
            let bad = n != want.len() as c_int || &t.b[..want.len()] != want || t.b[want.len()] != 0;
            t.row("missing arguments", bad, |t| show(&t.b[..20]));
        }
        let n = cfmt::sprintf!(t.b.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), 5);
        t.row("missing arguments", n != 6 || &t.b[..7] != b"(null)\0", |t| show(&t.b[..20]));
        println!("invalid parameter handler calls: {INVALID}");
    }
    let mut bad = 0;
    for (n, c, d) in &t.names {
        println!("  {n:<20} {c:>10} cases {d:>8} differences");
        bad += d;
    }
    println!("format difftest: {bad} differences");
    std::process::exit((bad > 0) as i32);
}
