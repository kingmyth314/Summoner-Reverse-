//! The callbacks of modern/rust_vfile.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_vfile`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `file_find_node *vfile_new_find_node() { return new file_find_node; }`: argument 1 = 72.
#[no_mangle]
pub unsafe extern "C" fn vfile_new_find_node() -> *mut u8 {
    extern "C" { fn rs_allocators_new(a0: i64) -> *mut u8; }
    rs_allocators_new(72)
}

/// `char *vfile_pool_add(const char *s) { return file_string_pool.Add(s); }`: argument 1 = &file_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn vfile_pool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut file_string_pool: u8; fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add(&raw mut file_string_pool, a0)
}

/// `char *vfile_pool_add_unique(const char *s) { return (char *)file_string_pool.AddUnique(s); }`: argument 1 = &file_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn vfile_pool_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut file_string_pool: u8; fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add_unique(&raw mut file_string_pool, a0)
}
