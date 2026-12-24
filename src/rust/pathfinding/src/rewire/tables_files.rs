//! Written by tools/retired-tables.mjs from the objects of a --rust build; do not edit (--check compares). The tables the C++ glue of
//! this module fills with the compiler's offsetof, sizeof and addresses, for the --retire build, which has no glue.
#![allow(non_upper_case_globals, dead_code)]

/// Words of 8 bytes: an address, a string or a number.
#[repr(C, align(16))]
pub struct Table<const N: usize>([*const u8; N]);
unsafe impl<const N: usize> Sync for Table<N> {}
const fn n(v: usize) -> *const u8 {
    core::ptr::without_provenance(v)
}
const fn s(v: &'static core::ffi::CStr) -> *const u8 {
    v.as_ptr().cast()
}
const fn a(v: *const u8, off: isize) -> *const u8 {
    v.wrapping_offset(off)
}

extern "C" {
    #[link_name = "vsdk_cmdline$_ZL14cmdline_params"] static d0: u8;
}

/// vsdk/cmdline.cpp's `files_cmdline_head`: the head of the list of parameters (vsdk_cmdline.obj).
#[no_mangle]
pub static files_cmdline_head: Table<1> = Table([
    a(&raw const d0, 0),
]);
