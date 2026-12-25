//! The callbacks of modern/rust_vfile.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_vfile`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `file_find_node *vfile_new_find_node() { return new file_find_node; }`: argument 1 = 72.
#[no_mangle]
pub unsafe extern "C" fn vfile_new_find_node() -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(a0: i64) -> *mut u8 { crate::allocators::rs_allocators_new(a0 as _).cast() }
    rs_allocators_new(72)
}

/// `char *vfile_pool_add(const char *s) { return file_string_pool.Add(s); }`: argument 1 = &file_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn vfile_pool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut file_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add(a0.cast(), a1.cast_const()) }
    rs_files_sp_add(&raw mut file_string_pool, a0)
}

/// `char *vfile_pool_add_unique(const char *s) { return (char *)file_string_pool.AddUnique(s); }`: argument 1 = &file_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn vfile_pool_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut file_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add_unique(a0.cast(), a1.cast_const()).cast_mut() }
    rs_files_sp_add_unique(&raw mut file_string_pool, a0)
}

// ---- Round 15 stage 2 (s2_system, 2026-12-23), written by hand: the rest of the file. Its file calls record and replay in check mode;
// outside it (W_PASS) a wrapper is the call. The comment above each body is the C++ line.
extern "C" {
    static mut file_zero_vector: u8;
    static mut file_identity_quaternion: u8;
    static mut file_default_matrix: u8;
    fn rs_vq_v3_zero(v: *mut u8);
    fn rs_vq_q_make_identity(q: *mut u8);
    fn rs_vfile_file_shutdown();
    fn rs_files_packfile_fclose(e: *mut u8);
    fn rs_ui_gadget_progress_update(flags: i32) -> bool;
    fn atexit(f: unsafe extern "C" fn()) -> i32;
    fn GetModuleFileNameA(m: *mut u8, buf: *mut u8, size: u32) -> u32;
    fn _stat64i32(path: *const u8, st: *mut u8) -> i32;
}
#[inline(always)]
unsafe fn rs_matrix_make_identity(m: *mut u8) { crate::matrix::rs_matrix_make_identity(m.cast()) }
/// `file_zero_vector.zero(); file_identity_quaternion.make_identity(); file_default_matrix.make_identity();`
#[no_mangle]
pub unsafe extern "C" fn vfile_init_defaults() {
    rs_vq_v3_zero(&raw mut file_zero_vector);
    rs_vq_q_make_identity(&raw mut file_identity_quaternion);
    rs_matrix_make_identity(&raw mut file_default_matrix);
}
/// `atexit(file_shutdown);`
#[no_mangle]
pub unsafe extern "C" fn vfile_atexit_shutdown() {
    atexit(rs_vfile_file_shutdown);
}
/// `return GetModuleFileNameA(NULL, buf, size);`
#[no_mangle]
pub unsafe extern "C" fn vfile_w_get_module_file_name(buf: *mut u8, size: u32) -> u32 {
    GetModuleFileNameA(core::ptr::null_mut(), buf, size)
}
/// `if (w_mode == W_PASS) { packfile_fclose(e); return 0; }`
#[no_mangle]
pub unsafe extern "C" fn vfile_w_packfile_fclose(e: *mut u8) -> i32 {
    rs_files_packfile_fclose(e);
    0
}
/// `progress_update(flags)` as an int
#[no_mangle]
pub unsafe extern "C" fn vfile_w_progress_update(flags: i32) -> i32 {
    rs_ui_gadget_progress_update(flags) as i32
}
/// `struct _stat64i32 local; struct _stat64i32 *s = st ? st : &local; if (w_mode == W_PASS) return _stat64i32(path, s);`
#[no_mangle]
pub unsafe extern "C" fn vfile_w_stat(path: *const u8, st: *mut u8) -> i32 {
    let mut local = [0u64; 8]; // struct _stat64i32 is 48 bytes
    _stat64i32(path, if st.is_null() { local.as_mut_ptr().cast() } else { st })
}
