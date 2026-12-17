//! The C string functions the module's units call, for their uses only (module game_misc, round 7; pure, tested by
//! `cargo test`). A copy of round 6's ls_world helpers (a module may not call another module's Rust), plus strcmp
//! and strncpy. The reads are volatile so that a NULL string faults exactly where the C runtime's would.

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

/// strcmp: 0 when equal (the callers test only for zero).
pub unsafe fn strcmp(a: *const u8, b: *const u8) -> i32 {
    let mut i = 0;
    loop {
        let x = at(a, i);
        let y = at(b, i);
        if x != y || x == 0 {
            return x as i32 - y as i32;
        }
        i += 1;
    }
}

/// strncpy: at most n bytes; a shorter source is padded with zeros up to n, a longer one is not terminated.
pub unsafe fn strncpy(dst: *mut u8, src: *const u8, n: usize) {
    let mut i = 0;
    while i < n {
        let c = at(src, i);
        *dst.add(i) = c;
        i += 1;
        if c == 0 {
            break;
        }
    }
    while i < n {
        *dst.add(i) = 0;
        i += 1;
    }
}
