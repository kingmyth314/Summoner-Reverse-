//! The callbacks of modern/rust_path_assets.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_path_assets`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `bool path_assets_File_read_bool(File *f, bool def) { return f->read_bool(0, def); }`: argument 2 = 0; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_bool(a0: *mut u8, a1: bool) -> bool {
    extern "C" { fn rs_vfile_File_read_bool(a0: *mut u8, a1: i32, a2: bool) -> bool; }
    rs_vfile_File_read_bool(a0, 0, a1)
}

/// `int path_assets_File_read_int(File *f) { return f->read_int(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_int(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_int(a0, 0, 0)
}

/// `short path_assets_File_read_int16(File *f) { return f->read_int16(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_int16(a0: *mut u8) -> i16 {
    extern "C" { fn rs_vfile_File_read_int16(a0: *mut u8, a1: i32, a2: i16) -> i16; }
    rs_vfile_File_read_int16(a0, 0, 0)
}

/// `char path_assets_File_read_int8(File *f) { return f->read_int8(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_int8(a0: *mut u8) -> i8 {
    extern "C" { fn rs_vfile_File_read_int8(a0: *mut u8, a1: i32, a2: i8) -> i8; }
    rs_vfile_File_read_int8(a0, 0, 0)
}

/// `unsigned int path_assets_File_read_uint(File *f) { return f->read_uint(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_uint(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_uint(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_uint(a0, 0, 0)
}

/// `unsigned short path_assets_File_read_uint16(File *f) { return f->read_uint16(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_uint16(a0: *mut u8) -> u16 {
    extern "C" { fn rs_vfile_File_read_uint16(a0: *mut u8, a1: i32, a2: u16) -> u16; }
    rs_vfile_File_read_uint16(a0, 0, 0)
}

/// `int path_assets_cutscene_script_stringpool_length() { return cutscene_script_stringpool.GetLength(); }`: argument 1 = &cutscene_script_stringpool.
#[no_mangle]
pub unsafe extern "C" fn path_assets_cutscene_script_stringpool_length() -> i32 {
    extern "C" { static mut cutscene_script_stringpool: u8; fn rs_files_sp_get_length(a0: *mut u8) -> i32; }
    rs_files_sp_get_length(&raw mut cutscene_script_stringpool)
}

/// `const char *path_assets_effects_add_unique(const char *s) { return effects_string_pool.AddUnique(s); }`: argument 1 = &effects_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn path_assets_effects_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut effects_string_pool: u8; fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add_unique(&raw mut effects_string_pool, a0)
}

/// `const char *path_assets_script_anim_pool_add(const char *s) { return charinfo_script_anim_pool.Add(s); }`: argument 1 = &charinfo_script_anim_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn path_assets_script_anim_pool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut charinfo_script_anim_pool: u8; fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add(&raw mut charinfo_script_anim_pool, a0)
}
