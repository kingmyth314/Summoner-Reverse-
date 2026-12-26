//! Latin-1 text: putting messages together, the name hash, the numbers of the edit options.
use alloc::vec::Vec;

/// Latin-1 bytes, without a closing zero.
pub type Text = Vec<u8>;

/// Why an edit, a save or a file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The wording of the C engine and its command line (`--gold needs a whole number ...`): for logs and comparisons.
    pub engine: Text,
    /// The same for a player.
    pub plain: Text,
}

impl Refused {
    /// One wording for both.
    pub fn same(text: Text) -> Refused {
        Refused { plain: text.clone(), engine: text }
    }
    pub fn new(engine: Text, plain: Text) -> Refused {
        Refused { engine, plain }
    }
}

/// The parts one after the other.
pub fn cat(parts: &[&[u8]]) -> Text {
    let mut out = Text::new();
    for p in parts {
        out.extend_from_slice(p);
    }
    out
}

/// A whole number as decimal text.
pub fn num(v: i64) -> Text {
    alloc::format!("{v}").into_bytes()
}

/// `0x` and eight hexadecimal digits, as the C engine shows a name hash.
pub fn hex8(v: u32) -> Text {
    alloc::format!("0x{v:08x}").into_bytes()
}

/// JavaScript's toLowerCase within Latin-1 (the C engine's lc1).
pub fn lower(c: u8) -> u8 {
    match c {
        b'A'..=b'Z' | 0xc0..=0xd6 | 0xd8..=0xde => c | 0x20,
        _ => c,
    }
}

pub fn same_name(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| lower(*x) == lower(*y))
}

/// White space as JavaScript's `\s` within Latin-1.
pub fn is_blank(c: u8) -> bool {
    matches!(c, 9..=13 | b' ' | 0xa0)
}

pub fn trim(mut s: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = s {
        if !is_blank(*first) {
            break;
        }
        s = rest;
    }
    while let [rest @ .., last] = s {
        if !is_blank(*last) {
            break;
        }
        s = rest;
    }
    s
}

pub fn has_line_end(s: &[u8]) -> bool {
    s.iter().any(|c| matches!(c, b'\n' | b'\r'))
}

/// A name an edit can use: not empty, no blanks around it, no line end.
pub fn usable_name(s: &[u8]) -> bool {
    !s.is_empty() && trim(s).len() == s.len() && !has_line_end(s)
}

/// The game's name_hash_nocase: Crc32 (polynomial 0xedb88320, start 0, no final inversion) of the lower-cased name.
pub fn name_hash(s: &[u8]) -> u32 {
    let mut v = 0u32;
    for c in s {
        v ^= lower(*c) as u32;
        for _ in 0..8 {
            v = if v & 1 != 0 { (v >> 1) ^ 0xedb8_8320 } else { v >> 1 };
        }
    }
    v
}

pub fn all_digits(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(|c| c.is_ascii_digit())
}

/// Larger than every limit here; more digits stay at it.
const DIGITS_MAX: i64 = 1 << 53;

/// The value of a text of digits.
pub fn digits(s: &[u8]) -> Option<i64> {
    if !all_digits(s) {
        return None;
    }
    let mut v = 0i64;
    for c in s {
        v = v.saturating_mul(10).saturating_add(c.wrapping_sub(b'0') as i64).min(DIGITS_MAX);
    }
    Some(v)
}

/// `-?digits`.
pub fn whole(s: &[u8]) -> Option<i64> {
    match s {
        [b'-', rest @ ..] => digits(rest).map(|v| v.saturating_neg()),
        _ => digits(s),
    }
}

/// `-?digits(.digits)?`, no exponent.
pub fn decimal(s: &[u8]) -> Option<f64> {
    let body = match s {
        [b'-', rest @ ..] => rest,
        _ => s,
    };
    let mut parts = body.splitn(2, |c| *c == b'.');
    if !parts.next().is_some_and(all_digits) || !parts.next().is_none_or(all_digits) {
        return None;
    }
    core::str::from_utf8(s).ok()?.parse().ok()
}

/// The shortest decimal without exponent (at most 12 places) that reads back as `f`.
pub fn float_text(f: f32) -> Text {
    if f.is_nan() {
        return cat(&[b"nan"]);
    }
    if f.is_infinite() {
        return cat(&[if f > 0.0 { b"inf" } else { b"-inf" }]);
    }
    let mut out = alloc::string::String::new();
    for places in 0..=12usize {
        out = alloc::format!("{:.*}", places, f as f64);
        if out.parse::<f64>().is_ok_and(|v| v as f32 == f) {
            break;
        }
    }
    out.into_bytes()
}

/// Numbers by name hash. Its own small table, because the ones of `alloc` have panics inside (never reached, but
/// tools/saveedit-compare.mjs shows that the engine has none at all).
#[derive(Clone, Debug, Default)]
pub struct ByHash {
    /// A power of two of them, at most half in use.
    slots: Vec<Option<(u32, i64)>>,
    used: usize,
}

impl ByHash {
    fn places(&self, key: u32) -> impl Iterator<Item = usize> {
        let mask = self.slots.len().wrapping_sub(1);
        let first = (key.wrapping_mul(0x9e37_79b1) >> 7) as usize;
        (0..self.slots.len()).map(move |i| first.wrapping_add(i) & mask)
    }
    pub fn get(&self, key: u32) -> Option<i64> {
        for at in self.places(key) {
            match self.slots.get(at) {
                Some(Some((k, v))) if *k == key => return Some(*v),
                Some(Some(_)) => {}
                _ => return None,
            }
        }
        None
    }
    pub fn has(&self, key: u32) -> bool {
        self.get(key).is_some()
    }
    /// True when the key is new.
    pub fn set(&mut self, key: u32, value: i64) -> bool {
        if self.used >= self.slots.len() / 2 {
            let mut more = Vec::new();
            more.resize(self.slots.len().saturating_mul(2).max(64), None);
            for (k, v) in core::mem::replace(&mut self.slots, more).into_iter().flatten() {
                self.place(k, v);
            }
        }
        let new = self.place(key, value);
        self.used = self.used.saturating_add(new as usize);
        new
    }
    fn place(&mut self, key: u32, value: i64) -> bool {
        for at in self.places(key) {
            if let Some(slot) = self.slots.get_mut(at) {
                let new = slot.is_none();
                if new || slot.is_some_and(|(k, _)| k == key) {
                    *slot = Some((key, value));
                    return new;
                }
            }
        }
        false
    }
}
