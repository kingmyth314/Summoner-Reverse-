//! The callbacks of modern/rust_effect_mem.cpp that do work of their own, and the public names whose arguments the Rust export takes in another order,
//! as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with `retired_effect_mem`, under which the whole glue file is empty.
//! The C++ line stands above each body.
use core::ffi::c_int;

/// `int rs_effect_mem_cb_init_nodes(vfx_instance *vi, vfx_base *b, int a, bool level) { return vi->init_nodes(b, a, level); }`
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_cb_init_nodes(vi: *mut u8, base: *mut u8, a: c_int, level: bool) -> c_int {
    extern "C" { fn rs_vfx_init_nodes(vi: *mut u8, base: *mut u8, no_light: bool, level: bool) -> i32; }
    rs_vfx_init_nodes(vi, base, a != 0, level)
}

/// `char *rs_effect_mem_cb_new_chars(int n) { return new char[n]; }` (n sign-extended to size_t)
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_cb_new_chars(n: c_int) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
    rs_allocators_new(n as i64 as u64)
}

// effects_load_bases' first statements on this unit's arrays: rewire/path_assets.rs.
