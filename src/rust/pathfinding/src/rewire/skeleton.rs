//! The callbacks of modern/rust_skeleton.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_skeleton`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `const char *skeleton_cb_add_unique(const char *s) { return ca_string_pool.AddUnique(s); }`: argument 1 = &ca_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut ca_string_pool: u8; fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add_unique(&raw mut ca_string_pool, a0)
}

/// `void skeleton_cb_pool_allocate(int n) { ca_string_pool.Allocate(n); }`: argument 1 = &ca_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_pool_allocate(a0: i32) {
    extern "C" { static mut ca_string_pool: u8; fn rs_files_sp_allocate(a0: *mut u8, a1: i32); }
    rs_files_sp_allocate(&raw mut ca_string_pool, a0)
}

/// `void skeleton_cb_pool_release() { ca_string_pool.Release(); }`: argument 1 = &ca_string_pool.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_pool_release() {
    extern "C" { static mut ca_string_pool: u8; fn rs_files_sp_release(a0: *mut u8); }
    rs_files_sp_release(&raw mut ca_string_pool)
}

/// `void skeleton_cb_progress() { progress_update(0); }`: argument 1 = 0.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_progress() {
    extern "C" { fn rs_ui_gadget_progress_update(a0: i32) -> bool; }
    rs_ui_gadget_progress_update(0);
}
