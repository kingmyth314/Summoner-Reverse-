//! Key names and the [KeyBindings] parser: `src/summonerfix/keynames.h` (KeyParse, KeyNameOf, Bindings, BindingsReset,
//! BindingsSet, KeyParseSection) and `experimental/controller.cpp`'s copy of it (pad_key_parse, the same table). Pure: no
//! `extern` item, so tools/rust-host_keys-difftest.mjs compiles it alone. Round 14 stage 2 (2026-12-22, notes/keys_host.md).
//!
//! Strings are the C++'s: NUL-terminated bytes, read through raw pointers (the ini buffers of GetPrivateProfileSection).
#![allow(dead_code)]

/// Mouse buttons use codes above the keyboard range (keynames.h KEY_MOUSE_BASE); Mouse4/5 only as binding sources.
pub const KEY_MOUSE_BASE: i32 = 0x100;
pub const KEY_MOUSE_COUNT: usize = 5;
/// A keyboard key bound to a mouse button is sent to the game as this unused code (KEY_DEAD).
pub const KEY_DEAD: u8 = 0x54;

/// k_keyNames, in keynames.h's order (KeyNameOf returns the first match; the order matters only for duplicates, of
/// which there are none).
pub static KEY_NAMES: [(&[u8], u16); 104] = [
    (b"Esc", 0x01), (b"1", 0x02), (b"2", 0x03), (b"3", 0x04), (b"4", 0x05), (b"5", 0x06),
    (b"6", 0x07), (b"7", 0x08), (b"8", 0x09), (b"9", 0x0a), (b"0", 0x0b), (b"Minus", 0x0c), (b"Equals", 0x0d),
    (b"Backspace", 0x0e), (b"Tab", 0x0f), (b"Q", 0x10), (b"W", 0x11), (b"E", 0x12), (b"R", 0x13), (b"T", 0x14),
    (b"Y", 0x15), (b"U", 0x16), (b"I", 0x17), (b"O", 0x18), (b"P", 0x19), (b"LBracket", 0x1a), (b"RBracket", 0x1b),
    (b"Enter", 0x1c), (b"LCtrl", 0x1d), (b"A", 0x1e), (b"S", 0x1f), (b"D", 0x20), (b"F", 0x21), (b"G", 0x22),
    (b"H", 0x23), (b"J", 0x24), (b"K", 0x25), (b"L", 0x26), (b"Semicolon", 0x27), (b"Apostrophe", 0x28),
    (b"Grave", 0x29), (b"LShift", 0x2a), (b"Backslash", 0x2b), (b"Z", 0x2c), (b"X", 0x2d), (b"C", 0x2e),
    (b"V", 0x2f), (b"B", 0x30), (b"N", 0x31), (b"M", 0x32), (b"Comma", 0x33), (b"Period", 0x34), (b"Slash", 0x35),
    (b"RShift", 0x36), (b"NumpadStar", 0x37), (b"LAlt", 0x38), (b"Space", 0x39), (b"CapsLock", 0x3a),
    (b"F1", 0x3b), (b"F2", 0x3c), (b"F3", 0x3d), (b"F4", 0x3e), (b"F5", 0x3f), (b"F6", 0x40), (b"F7", 0x41),
    (b"F8", 0x42), (b"F9", 0x43), (b"F10", 0x44), (b"NumLock", 0x45), (b"ScrollLock", 0x46), (b"Numpad7", 0x47),
    (b"Numpad8", 0x48), (b"Numpad9", 0x49), (b"NumpadMinus", 0x4a), (b"Numpad4", 0x4b), (b"Numpad5", 0x4c),
    (b"Numpad6", 0x4d), (b"NumpadPlus", 0x4e), (b"Numpad1", 0x4f), (b"Numpad2", 0x50), (b"Numpad3", 0x51),
    (b"Numpad0", 0x52), (b"NumpadPeriod", 0x53), (b"F11", 0x57), (b"F12", 0x58), (b"NumpadEnter", 0x9c),
    (b"RCtrl", 0x9d), (b"NumpadSlash", 0xb5), (b"RAlt", 0xb8), (b"Home", 0xc7), (b"Up", 0xc8), (b"PageUp", 0xc9),
    (b"Left", 0xcb), (b"Right", 0xcd), (b"End", 0xcf), (b"Down", 0xd0), (b"PageDown", 0xd1), (b"Insert", 0xd2),
    (b"Delete", 0xd3),
    (b"MouseLeft", 0x100), (b"MouseRight", 0x101), (b"MouseMiddle", 0x102), (b"Mouse4", 0x103), (b"Mouse5", 0x104),
];

use crate::host_keys::mutant;

/// The length of a NUL-terminated string.
#[inline]
pub unsafe fn cstrlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}

/// `_stricmp(a, b) == 0` in the C locale (ASCII letters only fold, as the CRT's "C" locale does).
pub fn ieq(a: &[u8], b: &[u8]) -> bool {
    if mutant(1) {
        return a == b;   // mutant 1: case-sensitive names
    }
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_ascii_lowercase() == y.to_ascii_lowercase())
}

/// `_stricmp(s, lit) == 0` for a NUL-terminated `s`.
pub unsafe fn cieq(s: *const u8, lit: &[u8]) -> bool {
    ieq(core::slice::from_raw_parts(s, cstrlen(s)), lit)
}

/// `strtol(buf, NULL, 16)` for a buffer that starts with "0x" or "0X" (KeyParse's only use): the hex digits after the
/// prefix, LONG_MAX on overflow (long is 32 bits on Windows); "0x" with no digit parses the "0" alone.
fn strtol_hex(buf: &[u8]) -> i64 {
    let digits = &buf[2..];
    let mut v: i64 = 0;
    let mut any = false;
    for &c in digits {
        let d = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => break,
        } as i64;
        any = true;
        v = v * 16 + d;
        if v > 0x7fff_ffff {
            v = 0x7fff_ffff;   // the CRT keeps reading digits and returns LONG_MAX
        }
    }
    if any { v } else { 0 }
}

/// KeyParse: "E", "escape", "0x17" -> code; -1 if unknown. Stops at whitespace, ';' or the end of the string.
pub unsafe fn key_parse(mut s: *const u8) -> i32 {
    while *s == b' ' || *s == b'\t' {
        s = s.add(1);
    }
    let mut n = 0usize;
    loop {
        let c = *s.add(n);
        if c == 0 || c == b' ' || c == b'\t' || c == b';' || c == b'\r' || c == b'\n' {
            break;
        }
        n += 1;
    }
    let limit = if mutant(2) { 33 } else { 32 };   // mutant 2: a 32-byte name accepted
    if n == 0 || n >= limit {
        return -1;
    }
    let buf = core::slice::from_raw_parts(s, n);
    if buf[0] == b'0' && n >= 2 && (buf[1] == b'x' || buf[1] == b'X') {
        let v = strtol_hex(buf);
        let hi = if mutant(3) { 257 } else { 256 };   // mutant 3: 0x100 accepted as a key
        return if v > 0 && v < hi { v as i32 } else { -1 };
    }
    if ieq(buf, b"Escape") {
        return 0x01;
    }
    for &(name, code) in KEY_NAMES.iter() {
        if ieq(buf, name) {
            return code as i32;
        }
    }
    -1
}

/// KeyNameOf: code -> name, or "0xNN" (of code & 0xff) written into `buf`. Returns the bytes (no NUL).
pub fn key_name_of(code: i32, buf: &mut [u8; 8]) -> &[u8] {
    for &(name, c) in KEY_NAMES.iter() {
        if c as i32 == code {
            return name;
        }
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let v = (code & 0xff) as usize;
    buf[0] = b'0';
    buf[1] = b'x';
    buf[2] = HEX[v >> 4];
    buf[3] = HEX[v & 15];
    buf[4] = 0;
    &buf[..4]
}

/// keynames.h's Bindings (the C++ layout: 256 + 256 + 5 shorts = 522 bytes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bindings {
    /// physical key -> game key (identity when unbound; KEY_DEAD when bound to a mouse button)
    pub map: [u8; 256],
    /// physical key -> mouse button 0-2 it presses, or -1
    pub key_mouse: [i8; 256],
    /// mouse button (left, right, middle, 4, 5) -> game key, or 0x100 + button, or -1 = default
    pub mouse_to: [i16; KEY_MOUSE_COUNT],
}
const _: () = assert!(core::mem::size_of::<Bindings>() == 522);

impl Bindings {
    pub const ZERO: Bindings = Bindings { map: [0; 256], key_mouse: [0; 256], mouse_to: [0; KEY_MOUSE_COUNT] };
}

/// BindingsReset.
pub fn bindings_reset(b: &mut Bindings) {
    for i in 0..256 {
        b.map[i] = i as u8;
        b.key_mouse[i] = -1;
    }
    for j in 0..KEY_MOUSE_COUNT {
        b.mouse_to[j] = -1;
    }
}

/// BindingsSet: apply one binding; false if the combination is not supported. `from` is 1..0x104 (KeyParse's range).
pub fn bindings_set(b: &mut Bindings, from: i32, to: i32) -> bool {
    let to_mouse = to >= KEY_MOUSE_BASE;
    let side = if mutant(4) { KEY_MOUSE_BASE + 4 } else { KEY_MOUSE_BASE + 3 };   // mutant 4: Mouse4 as a target
    if to_mouse && to >= side {
        return false; // the game has no side buttons to press
    }
    if from < KEY_MOUSE_BASE {
        let f = (from & 0xff) as usize;
        if to_mouse {
            b.key_mouse[f] = (to - KEY_MOUSE_BASE) as i8;
            b.map[f] = KEY_DEAD;
        } else {
            b.map[f] = to as u8;
            b.key_mouse[f] = -1;
        }
    } else {
        let m = ((from - KEY_MOUSE_BASE) as usize) % KEY_MOUSE_COUNT;
        b.mouse_to[m] = to as i16;
    }
    true
}

/// KeyParseSection: a GetPrivateProfileSection buffer (NUL-separated "A=B", a double NUL at the end); `bad(line)` for each
/// entry that does not parse. Returns the count.
pub unsafe fn key_parse_section(section: *const u8, b: &mut Bindings, bad: Option<unsafe fn(*const u8)>) -> i32 {
    bindings_reset(b);
    let mut count = 0;
    let mut line = section;
    while *line != 0 {
        let len = cstrlen(line);
        let next = line.add(len + 1);
        if *line == b';' || (*line == b'#' && !mutant(5)) {   // mutant 5: '#' comments parsed
            line = next;
            continue;
        }
        let mut eq = None;
        for k in 0..len {
            if *line.add(k) == b'=' {
                eq = Some(k);
                break;
            }
        }
        let Some(n) = eq else {
            line = next;
            continue;
        };
        if n >= 32 {
            line = next;
            continue;
        }
        let mut lhs = [0u8; 32];
        core::ptr::copy_nonoverlapping(line, lhs.as_mut_ptr(), n);
        lhs[n] = 0;
        let from = key_parse(lhs.as_ptr());
        let to = key_parse(line.add(n + 1));
        if from < 0 || to < 0 || !bindings_set(b, from, to) {
            if let Some(f) = bad {
                f(line);
            }
            line = next;
            continue;
        }
        count += 1;
        line = next;
    }
    count
}
