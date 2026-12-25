//! What is left of modern/rust_files.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_files`). The wrappers of files and Windows record and replay in check mode; outside it (W_PASS) a wrapper is the call. The
//! comment above each body is the C++ line.
#![allow(clashing_extern_declarations)]
use core::ffi::{c_char, c_int};
#[path = "tables_files.rs"]
mod tables; // files_cmdline_head

extern "C" {
    static localize_strings: [*const c_char; 1000];
    static install_path: u8;
    static cd_root_path: u8;
    static path_models_levels_copy: c_int;
    static gr_string_mode: u32; // gr::Mode, one word
    fn rs_file_objects_LineFile_ctor(f: *mut u8);
    fn rs_file_objects_LineFile_dtor(f: *mut u8);
    fn rs_gr2d_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    fn printf(f: *const c_char, ...) -> c_int;
}
#[inline(always)]
unsafe fn rs_allocators_new(n: usize) -> *mut u8 { crate::allocators::rs_allocators_new(n as _).cast() }
#[inline(always)]
unsafe fn rs_allocators_delete(p: *mut u8) { crate::allocators::rs_allocators_delete(p.cast()) }
#[inline(always)]
unsafe fn rs_allocators_delete_array(p: *mut u8) { crate::allocators::rs_allocators_delete_array(p.cast()) }

/// `return cd_root_path;`
#[no_mangle]
pub unsafe extern "C" fn files_cb_cd_root_path() -> *const u8 {
    &raw const cd_root_path
}
/// `return install_path;`
#[no_mangle]
pub unsafe extern "C" fn files_cb_install_path() -> *const u8 {
    &raw const install_path
}
/// `return path_models_levels_copy;`
#[no_mangle]
pub unsafe extern "C" fn files_cb_path_models_levels_copy() -> c_int {
    (&raw const path_models_levels_copy).read()
}
/// `return localize_strings[id];`
#[no_mangle]
pub unsafe extern "C" fn files_cb_xstr(id: c_int) -> *const c_char {
    (&raw const localize_strings).cast::<*const c_char>().offset(id as isize).read()
}
/// `if (array_form) delete[] (char *)p; else delete (char *)p;`
#[no_mangle]
pub unsafe extern "C" fn files_w_delete_chars(p: *mut u8, array_form: c_int) {
    if array_form != 0 {
        rs_allocators_delete_array(p)
    } else {
        rs_allocators_delete(p)
    }
}
/// `gr_string(x, y, text, len, gr_string_mode);`
#[no_mangle]
pub unsafe extern "C" fn files_w_gr_string(x: c_int, y: c_int, text: *const c_char, len: c_int) {
    rs_gr2d_string(x, y, text, len, (&raw const gr_string_mode).read())
}
/// `return new LineFile;`
#[no_mangle]
pub unsafe extern "C" fn files_w_linefile_new() -> *mut u8 {
    let p = rs_allocators_new(core::mem::size_of::<crate::file_objects::LineFile>());
    if !p.is_null() {
        rs_file_objects_LineFile_ctor(p);
    }
    p
}
/// `delete f;`
#[no_mangle]
pub unsafe extern "C" fn files_w_linefile_delete(f: *mut u8) {
    if !f.is_null() {
        rs_file_objects_LineFile_dtor(f);
        rs_allocators_delete(f);
    }
}
/// `char text[1024]; .. int n = _vsnprintf(text, sizeof text - 1, f, ap); .. text[sizeof text - 1] = 0; .. int v = printf("%s", text); return v;`
#[no_mangle]
pub unsafe extern "C" fn files_w_printf(f: *const c_char, args: ...) -> c_int {
    let mut text = [0 as c_char; 1024];
    crate::glue::cfmt::vsnprintf_ms(text.as_mut_ptr(), text.len() - 1, f, args);
    text[1023] = 0;
    printf(c"%s".as_ptr(), text.as_ptr())
}

// ---- vsdk/unnamed_build_stamp_0x52f450.cpp's data ---------------------------------------------------------------------------------
/// `int build_stamp_checksum = 0x01010101;` (0x5a9604)
#[no_mangle]
pub static mut build_stamp_checksum: i32 = 0x01010101;
/// `long build_stamp_expiry = 0x02020202;` (0x5a9608)
#[no_mangle]
pub static mut build_stamp_expiry: i32 = 0x02020202;
/// `char build_stamp_name[72] = "Read the Foundation Novels from Asimov.  I liked them.";` (0x5a960c)
#[no_mangle]
pub static mut build_stamp_name: [u8; 72] = {
    let (s, mut o, mut i) = (b"Read the Foundation Novels from Asimov.  I liked them.", [0; 72], 0);
    while i < s.len() {
        o[i] = s[i];
        i += 1;
    }
    o
};
