//! The callbacks of modern/rust_parse_strings.cpp as Rust, written by hand (round 15 stage 2, 2026-12-23). Compiled only with
//! `retired_parse_strings`, under which the glue file is empty. The C++ line stands above each.
use core::ffi::c_void;

/// `return new char[n];` (operator new[] is the game's operator new, `_Znay` in repro_host.rs).
#[no_mangle]
pub unsafe extern "C" fn parse_strings_new_chars(n: i32) -> *mut c_void {
    extern "C" { fn rs_allocators_new(size: u64) -> *mut c_void; }
    rs_allocators_new(n as i64 as u64)
}

/// `delete (char *)p;` (nothing for NULL)
#[no_mangle]
pub unsafe extern "C" fn parse_strings_delete(p: *mut c_void) {
    extern "C" { fn rs_allocators_delete(p: *mut c_void); }
    if !p.is_null() {
        rs_allocators_delete(p);
    }
}
