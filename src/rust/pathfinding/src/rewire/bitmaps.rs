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
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_size(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 { crate::vfile::rs_vfile_File_size(a0.cast(), a1.cast_const(), a2) }
    rs_vfile_File_size(a0, core::ptr::null_mut(), 9999999)
}

/// `const char *bitmaps_r_names_add(const char *s) { return bm_name_string_pool.Add(s); }`: argument 1 = &bm_name_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_names_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut bm_name_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add(a0.cast(), a1.cast_const()) }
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
    extern "C" { static mut bm_name_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_reset(a0: *mut u8) { crate::files::rs_files_sp_reset(a0.cast()) }
    rs_files_sp_reset(&raw mut bm_name_string_pool)
}

/// `void bitmaps_r_names_set_length(unsigned int n) { bm_name_string_pool.SetLength(n); }`: argument 1 = &bm_name_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_names_set_length(a0: i32) {
    extern "C" { static mut bm_name_string_pool: u8; fn rs_files_sp_set_length(a0: *mut u8, a1: i32); }
    rs_files_sp_set_length(&raw mut bm_name_string_pool, a0)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the callbacks that do work of their own; the C++ line stands above each body.

use core::ffi::{c_char, c_int, c_void};

/// `void bm_init() { rs_bitmaps_init(); }`
#[export_name = "_Z7bm_initv"]
pub unsafe extern "C" fn bm_init() {
    extern "C" {
        fn rs_bitmaps_init();
    }
    rs_bitmaps_init()
}

/// `int bitmaps_f_path_id(File *f) { return f->path_id; }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_path_id(a0: *mut u8) -> i32 {
    ((((a0 as i64)) as *const u32).read() as i64) as i32
}

/// `int bitmaps_f_read(File *f, void *buf, int len) { .. f->read(buf, len, 0, 0) .. }` (without the check mode's record)
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_read(f: *mut c_void, buf: *mut c_void, len: i32) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_read(f: *mut c_void, buf: *mut c_void, len: i32, min_ver: i32, unused: i32) -> i32 { crate::vfile::rs_vfile_File_read(f.cast(), buf, len, min_ver, unused) }
    rs_vfile_File_read(f, buf, len, 0, 0)
}

/// `void *bitmaps_h_new(size_t size) { .. return ::operator new[](size); }` (without the check mode's record)
#[no_mangle]
pub unsafe extern "C" fn bitmaps_h_new(size: usize) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
    rs_allocators_new(size as u64)
}

/// `File f;`: a File on the stack, constructed; its destructor (which closes an open slot) runs when it is dropped.
#[repr(C, align(8))]
struct File(core::mem::MaybeUninit<[u8; 0x118]>);
#[inline(always)] #[allow(non_snake_case)]
unsafe fn rs_file_objects_File_ctor(f: *mut File) { crate::file_objects::rs_file_objects_File_ctor(f.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn rs_file_objects_File_dtor(f: *mut File) { crate::file_objects::rs_file_objects_File_dtor(f.cast()) }
/// `File f; return body(&f);`
#[inline(always)]
unsafe fn with_file<R>(body: impl FnOnce(*mut File) -> R) -> R {
    let mut f = File(core::mem::MaybeUninit::uninit());
    rs_file_objects_File_ctor(&mut f);
    let r = body(&mut f);
    rs_file_objects_File_dtor(&mut f);
    r
}

/// `static int file_exists(const char *name, int path_id) { File f; return f.find(name, path_id); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_f_exists(name: *const u8, path_id: i32) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_find(f: *mut File, name: *const u8, path_id: i32) -> bool { crate::vfile::rs_vfile_File_find(f.cast(), name, path_id) }
    with_file(|f| rs_vfile_File_find(f, name, path_id) as i32)
}
/// `void bitmaps_fr_read_vbm_header(..) { File f; rs_bitmaps_read_vbm_header(&f, name, w, h, format, num_frames, num_levels, fps, path_id); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_read_vbm_header(name: *const u8, w: *mut i32, h: *mut i32, format: *mut i32, num_frames: *mut i32, num_levels: *mut i32, fps: *mut i32, path_id: i32) {
    extern "C" { fn rs_bitmaps_read_vbm_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32, format: *mut i32, num_frames: *mut i32, num_levels: *mut i32, fps: *mut i32, path_id: i32); }
    with_file(|f| rs_bitmaps_read_vbm_header(f, name, w, h, format, num_frames, num_levels, fps, path_id))
}
/// `void bitmaps_fr_lock_vbm(int index) { File f; rs_bitmaps_lock_vbm(&f, index); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_lock_vbm(index: i32) {
    extern "C" { fn rs_bitmaps_lock_vbm(f: *mut File, index: i32); }
    with_file(|f| rs_bitmaps_lock_vbm(f, index))
}
/// `int bitmaps_fr_tga_read_header(..) { File f; return rs_bitmaps_tga_read_header(&f, name, w, h, bpp, path_id); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_tga_read_header(name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32, path_id: i32) -> i32 {
    extern "C" { fn rs_bitmaps_tga_read_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32, path_id: i32) -> i32; }
    with_file(|f| rs_bitmaps_tga_read_header(f, name, w, h, bpp, path_id))
}
/// `int bitmaps_fr_tga_read_bitmap(..) { File f; return rs_bitmaps_tga_read_bitmap(&f, name, data, palette, path_id); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_tga_read_bitmap(name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32 {
    extern "C" { fn rs_bitmaps_tga_read_bitmap(f: *mut File, name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32; }
    with_file(|f| rs_bitmaps_tga_read_bitmap(f, name, data, palette, path_id))
}
/// `int bitmaps_fr_pcx_read_header(..) { File f; return rs_bitmaps_pcx_read_header(&f, name, w, h, bpp, palette, path_id); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_pcx_read_header(name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32, palette: *mut u8, path_id: i32) -> i32 {
    extern "C" { fn rs_bitmaps_pcx_read_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32, palette: *mut u8, path_id: i32) -> i32; }
    with_file(|f| rs_bitmaps_pcx_read_header(f, name, w, h, bpp, palette, path_id))
}
/// `int bitmaps_fr_pcx_read_bitmap(..) { File f; return rs_bitmaps_pcx_read_bitmap(&f, name, data, palette, path_id); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_pcx_read_bitmap(name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32 {
    extern "C" { fn rs_bitmaps_pcx_read_bitmap(f: *mut File, name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32; }
    with_file(|f| rs_bitmaps_pcx_read_bitmap(f, name, data, palette, path_id))
}
/// `int bitmaps_fr_m2v_read_header(..) { File f; return rs_bitmaps_m2v_read_header(&f, name, w, h); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_m2v_read_header(name: *const u8, w: *mut i32, h: *mut i32) -> i32 {
    extern "C" { fn rs_bitmaps_m2v_read_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32) -> i32; }
    with_file(|f| rs_bitmaps_m2v_read_header(f, name, w, h))
}
/// `int bitmaps_fr_m2v_read_bitmap(..) { File f; return rs_bitmaps_m2v_read_bitmap(&f, name, data); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_fr_m2v_read_bitmap(name: *const u8, data: *mut *mut u8) -> i32 {
    extern "C" { fn rs_bitmaps_m2v_read_bitmap(f: *mut File, name: *const u8, data: *mut *mut u8) -> i32; }
    with_file(|f| rs_bitmaps_m2v_read_bitmap(f, name, data))
}

/// `void bitmaps_r_error(int unit, int line, const char *msg) { VSDK_ERROR(unit ? "..\\targautils.cpp" : "..\\bmpman.cpp", line, msg); }`
/// (VSDK_ERROR is `for (;;) DebugError(..)`)
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_error(unit: i32, line: i32, msg: *const c_char) -> ! {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: c_int, msg: *const c_char); }
    let file = if unit != 0 { c"D:\\projects\\Summoner\\pccode\\vsdk\\bmpman\\targautils.cpp" } else { c"D:\\projects\\Summoner\\pccode\\vsdk\\bmpman\\bmpman.cpp" };
    loop {
        rs_mem_time_DebugError(file.as_ptr(), line, msg);
    }
}

/// `int bitmaps_r_exp_bm_nominal_size(int index, int *w, int *h) { return exp_bm_nominal_size(index, w, h); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_r_exp_bm_nominal_size(index: i32, w: *mut i32, h: *mut i32) -> i32 {
    extern "C" { #[link_name = "_Z19exp_bm_nominal_sizeiPiS_"] fn exp_bm_nominal_size(index: i32, w: *mut i32, h: *mut i32) -> bool; }
    exp_bm_nominal_size(index, w, h) as i32
}

/// `void bitmaps_w_exp_bm_loaded(int index, int count, const char *filename, int w, int h, int reduced) { .. exp_bm_loaded(index, count, filename, w, h, reduced != 0); }`
#[no_mangle]
pub unsafe extern "C" fn bitmaps_w_exp_bm_loaded(index: i32, count: i32, filename: *const u8, w: i32, h: i32, reduced: i32) {
    extern "C" { #[link_name = "_Z13exp_bm_loadediiPKciib"] fn exp_bm_loaded(index: i32, count: i32, filename: *const u8, w: i32, h: i32, reduced: bool); }
    exp_bm_loaded(index, count, filename, w, h, reduced != 0)
}
