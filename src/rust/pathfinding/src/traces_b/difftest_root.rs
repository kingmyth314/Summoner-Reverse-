//! The crate root of tools/rust-traces_b-difftest.mjs: traces_b's pure formatting module alone (rustc, no cargo, no
//! dependency), with C exports the C++ driver (traces_b/difftest.cpp) compares with the C runtime's printf. Not part
//! of the game's library (lib.rs does not name it).
#![no_std]
#![allow(clippy::missing_safety_doc)]

#[path = "fmt.rs"]
pub mod fmt;

use fmt::Buf;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

unsafe fn out(b: &[u8], dst: *mut u8) -> usize {
    core::ptr::copy_nonoverlapping(b.as_ptr(), dst, b.len());
    *dst.add(b.len()) = 0;
    b.len()
}

/// kind: 0 %.9g of v, 1 %d of i, 2 %u, 3 %lld, 4 %x, 5 %016llx, 6 %.6f of v.
#[no_mangle]
pub unsafe extern "C" fn tbt_num(kind: i32, v: f64, i: i64, dst: *mut u8) -> usize {
    let mut b: Buf<400> = Buf::new();
    match kind {
        0 => { b.g9(v); }
        1 => { b.dec(i as i32); }
        2 => { b.udec(i as u32); }
        3 => { b.dec64(i); }
        4 => { b.hex32(i as u32); }
        6 => { b.f6(v); }
        _ => { b.hex64_16(i as u64); }
    }
    out(b.as_bytes(), dst)
}

#[no_mangle]
pub unsafe extern "C" fn tbt_fnv(p: *const u8, n: usize) -> u64 {
    fmt::fnv1a(fmt::FNV0, core::slice::from_raw_parts(p, n))
}

/// kind 0: sl_word(t, max); 1: ft_word(out, cap, t, max).
#[no_mangle]
pub unsafe extern "C" fn tbt_word(kind: i32, t: *const u8, cap: usize, max: usize, dst: *mut u8) -> usize {
    let mut b: Buf<2048> = Buf::new();
    if kind == 0 {
        fmt::word_sl(&mut b, t, max);
    } else {
        fmt::word_ft(&mut b, cap, t, max);
    }
    out(b.as_bytes(), dst)
}
