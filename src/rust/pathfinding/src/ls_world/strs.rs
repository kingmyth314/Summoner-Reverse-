//! The C string functions the seven units call, for their uses only (module ls_world, round 6; pure, tested by
//! `cargo test`). The reads are volatile so that a NULL string faults exactly where the C runtime's would (the stage 4
//! picker can pass one; the compiler may not assume it away).

/// The C locale's tolower (the game never sets another locale; Inferred, as khosani_lab).
#[inline]
pub fn lower(c: u8) -> u8 {
    if c.is_ascii_uppercase() {
        c + 32
    } else {
        c
    }
}

#[inline]
unsafe fn at(p: *const u8, i: usize) -> u8 {
    core::ptr::read_volatile(p.add(i))
}

/// _stricmp: 0 when equal ignoring ASCII case, else the difference of the first folded bytes that differ.
pub unsafe fn stricmp(a: *const u8, b: *const u8) -> i32 {
    let mut i = 0;
    loop {
        let x = lower(at(a, i));
        let y = lower(at(b, i));
        if x != y || x == 0 {
            return x as i32 - y as i32;
        }
        i += 1;
    }
}

/// _strnicmp over at most n bytes.
pub unsafe fn strnicmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        let x = lower(at(a, i));
        let y = lower(at(b, i));
        if x != y || x == 0 {
            return x as i32 - y as i32;
        }
        i += 1;
    }
    0
}

/// strcpy of a C string (NUL-terminated `src`).
pub unsafe fn strcpy(dst: *mut u8, src: *const u8) {
    let mut i = 0;
    loop {
        let c = at(src, i);
        *dst.add(i) = c;
        if c == 0 {
            return;
        }
        i += 1;
    }
}

/// strcat of a C string.
pub unsafe fn strcat(dst: *mut u8, src: *const u8) {
    let mut n = 0;
    while *dst.add(n) != 0 {
        n += 1;
    }
    strcpy(dst.add(n), src);
}

/// sprintf(buf, "<prefix>%d", n): the prefix (a C string) and the decimal number, NUL-terminated.
pub unsafe fn fmt_prefix_int(buf: *mut u8, prefix: *const u8, n: i32) {
    strcpy(buf, prefix);
    let mut len = 0;
    while *buf.add(len) != 0 {
        len += 1;
    }
    let mut digits = [0u8; 12];
    let mut k = 0;
    let neg = n < 0;
    let mut v = (n as i64).unsigned_abs();
    loop {
        digits[k] = b'0' + (v % 10) as u8;
        k += 1;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    if neg {
        *buf.add(len) = b'-';
        len += 1;
    }
    while k > 0 {
        k -= 1;
        *buf.add(len) = digits[k];
        len += 1;
    }
    *buf.add(len) = 0;
}

/// Appends C strings into a byte buffer (the console's sprintf with %s arguments); returns the new length.
pub unsafe fn append(buf: *mut u8, len: usize, s: *const u8) -> usize {
    let mut i = 0;
    loop {
        let c = at(s, i);
        *buf.add(len + i) = c;
        if c == 0 {
            return len + i;
        }
        i += 1;
    }
}
