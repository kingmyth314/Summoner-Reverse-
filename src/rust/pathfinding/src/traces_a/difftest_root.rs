//! The crate root of tools/rust-traces_a-difftest.mjs (round 14 stage 1, 2026-12-22): traces_a's pure part (out.rs: the
//! hashes and the number printing) alone, compiled with rustc and linked with difftest.cpp, which runs the C++'s own
//! hashers (extracted from the three .cpp files by the tool) and the C runtime's printf on the same inputs. Not part of
//! the game's library (lib.rs does not name it).
#![no_std]
#![allow(clippy::missing_safety_doc)]

#[path = "out.rs"]
pub mod out;

use out::*;

/// The C++'s "%g" (prec 6) or "%.9g" (prec 9) of the double with these bits, into buf (NUL-terminated); its length.
#[no_mangle]
pub unsafe extern "C" fn ta_dt_fmt_g(bits: u64, prec: i32, buf: *mut u8, cap: usize) -> usize {
    let mut b = Fixed::<128>::new();
    g(&mut b, bits, prec as usize);
    copy_out(&b, buf, cap)
}
/// The same for a float argument (promoted as a variadic call does).
#[no_mangle]
pub unsafe extern "C" fn ta_dt_fmt_gf(fbits: u32, prec: i32, buf: *mut u8, cap: usize) -> usize {
    let mut b = Fixed::<128>::new();
    g(&mut b, f32_to_f64_bits(f32::from_bits(fbits)), prec as usize);
    copy_out(&b, buf, cap)
}
/// "%d %u %x %08x %016llx %lld" of one value, separated by spaces (v as int, unsigned, unsigned, unsigned, the 64 bits,
/// the 64 bits signed).
#[no_mangle]
pub unsafe extern "C" fn ta_dt_fmt_ints(v: u64, buf: *mut u8, cap: usize) -> usize {
    let mut b = Fixed::<128>::new();
    d(&mut b, v as u32 as i32 as i64);
    b.put(b" ");
    u(&mut b, v as u32 as u64);
    b.put(b" ");
    x(&mut b, v as u32 as u64, 0);
    b.put(b" ");
    x(&mut b, v as u32 as u64, 8);
    b.put(b" ");
    x(&mut b, v, 16);
    b.put(b" ");
    d(&mut b, v as i64);
    copy_out(&b, buf, cap)
}
unsafe fn copy_out(b: &Fixed<128>, buf: *mut u8, cap: usize) -> usize {
    let n = if b.n < cap { b.n } else { cap - 1 };
    core::ptr::copy_nonoverlapping(b.b.as_ptr(), buf, n);
    *buf.add(n) = 0;
    n
}

/// One hasher step sequence, as difftest.cpp drives the C++ one: op 0 bytes, 1 int, 2 float (grt f), 3 bulk, 4 reset;
/// returns the state.
#[no_mangle]
pub unsafe extern "C" fn ta_dt_hash(h: u64, op: i32, p: *const u8, n: usize, v: u32) -> u64 {
    let mut x = Fnv { h };
    match op {
        0 => x.raw(p, n),
        1 => x.i(v as i32),
        2 => x.fbits(v),
        3 => x.bulk(p, n),
        5 => x.s_max(p, n),
        6 => x.s_cstr(p),
        _ => x.reset(),
    }
    x.h
}
/// The picture hash: the 144 cells into cells (row by row), the whole picture's hash returned.
#[no_mangle]
pub unsafe extern "C" fn ta_dt_pix(px: *const u8, w: i32, h: i32, bottom_up: i32, cells: *mut u64) -> u64 {
    let mut c = [[0u64; PT_COLS]; PT_ROWS];
    let all = pix_cells(px, w, h, bottom_up != 0, &mut c);
    for r in 0..PT_ROWS {
        for k in 0..PT_COLS {
            *cells.add(r * PT_COLS + k) = c[r][k];
        }
    }
    all
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
