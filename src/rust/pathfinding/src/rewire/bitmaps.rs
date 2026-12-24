//! The callbacks of modern/rust_bitmaps.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_bitmaps`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int bitmaps_f_read_int(File *f) { SHIM(K_read_int, FNV0, f->read_int(0, 0)); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_read_int(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_int(a0, 0, 0)
}

/// `short bitmaps_f_read_int16(File *f) { SHIM(K_read_int16, FNV0, f->read_int16(0, 0)); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_read_int16(a0: *mut u8) -> i16 {
    extern "C" { fn rs_vfile_File_read_int16(a0: *mut u8, a1: i32, a2: i16) -> i16; }
    rs_vfile_File_read_int16(a0, 0, 0)
}

/// `signed char bitmaps_f_read_int8(File *f) { SHIM(K_read_int8, FNV0, f->read_int8(0, 0)); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_read_int8(a0: *mut u8) -> i8 {
    extern "C" { fn rs_vfile_File_read_int8(a0: *mut u8, a1: i32, a2: i8) -> i8; }
    rs_vfile_File_read_int8(a0, 0, 0)
}

/// `ubyte bitmaps_f_read_uint8(File *f) { SHIM(K_read_uint8, FNV0, f->read_uint8(0, 0)); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_read_uint8(a0: *mut u8) -> u8 {
    extern "C" { fn rs_vfile_File_read_uint8(a0: *mut u8, a1: i32, a2: u8) -> u8; }
    rs_vfile_File_read_uint8(a0, 0, 0)
}

/// `int bitmaps_f_size(File *f) { SHIM(K_size, FNV0, f->size(NULL, PATH_ANY)); }`: argument 2 = 0; argument 3 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_size(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_size(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_vfile_File_size(a0, core::ptr::null_mut(), 9999999)
}

/// `const char *bitmaps_r_names_add(const char *s) { return bm_name_string_pool.Add(s); }`: argument 1 = &bm_name_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_names_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut bm_name_string_pool: u8; fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add(&raw mut bm_name_string_pool, a0)
}

/// `int bitmaps_r_names_get_length() { return bm_name_string_pool.GetLength(); }`: argument 1 = &bm_name_string_pool.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_names_get_length() -> i32 {
    extern "C" { static mut bm_name_string_pool: u8; fn rs_files_sp_get_length(a0: *mut u8) -> i32; }
    rs_files_sp_get_length(&raw mut bm_name_string_pool)
}

/// `void bitmaps_r_names_reset() { bm_name_string_pool.Reset(); }`: argument 1 = &bm_name_string_pool.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_names_reset() {
    extern "C" { static mut bm_name_string_pool: u8; fn rs_files_sp_reset(a0: *mut u8); }
    rs_files_sp_reset(&raw mut bm_name_string_pool)
}

/// `void bitmaps_r_names_set_length(unsigned int n) { bm_name_string_pool.SetLength(n); }`: argument 1 = &bm_name_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_names_set_length(a0: i32) {
    extern "C" { static mut bm_name_string_pool: u8; fn rs_files_sp_set_length(a0: *mut u8, a1: i32); }
    rs_files_sp_set_length(&raw mut bm_name_string_pool, a0)
}
