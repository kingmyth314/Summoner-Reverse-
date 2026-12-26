//! The callbacks of modern/rust_host_movies.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_host_movies`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void mv_gr_bitmap_ui(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_mode_ui_bitmap); }`: argument 4 = *(&gr_mode_ui_bitmap).
#[no_mangle]
pub unsafe extern "C" fn mv_gr_bitmap_ui(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_mode_ui_bitmap: u8; fn rs_gr2d_bitmap(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_gr2d_bitmap(a0, a1, a2, ((&raw mut gr_mode_ui_bitmap)).cast::<i32>().read())
}

/// `void mv_make_movie_path(const char *filename, char *out) { file_make_path(path_movies, filename, out); }`: argument 1 = *(&path_movies); argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn mv_make_movie_path(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut path_movies: u8; fn rs_vfile_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) -> *mut u8; }
    rs_vfile_file_make_path(((&raw mut path_movies)).cast::<i32>().read(), a0, a1);
    // a mod's movie (at most 250 bytes; the buffer has 260)
    if let Some(p) = crate::mods::game::loose(a0) {
        core::ptr::copy_nonoverlapping(p, a1, core::ffi::CStr::from_ptr(p.cast()).count_bytes() + 1);
    }
}

// ---- Round 15 stage 2 (s2_system, 2026-12-23), written by hand: the rest of the file. The comment above each body is the C++ line.
use core::ffi::{c_char, c_int, c_long, c_void};
use core::ptr::null_mut;
#[path = "tables_host_movies.rs"]
mod tables; // mv_consts, mv_d3d_codes
extern "C" {
    #[link_name = "_Z10modern_logPKcz"]
    fn modern_log(fmt: *const c_char, ...);
    static gr_screen: u8; // mode +0xc
    static gameseq_state_cur: c_int;
    fn rs_bitmaps_create(format: c_int, w: c_int, h: c_int, data: *mut u8, palette: *mut u8, a6: c_int) -> c_int;
    static glide_grLfbLock: unsafe extern "C" fn(c_int, c_int, c_int, c_int, c_int, *mut LfbInfo) -> c_int;
    static glide_grLfbUnlock: unsafe extern "C" fn(c_int, c_int) -> c_int;
    static d3d_back_surface: *mut c_void;
}
/// Glide's GrLfbInfo_t.
#[repr(C)]
struct LfbInfo {
    size: c_int,
    ptr: *mut c_void,
    stride: u32,
    write_mode: c_int,
    origin: c_int,
}
/// `return bm_create(format, w, h, pixels, NULL, -1);`
#[no_mangle]
pub unsafe extern "C" fn mv_bm_create(format: c_int, w: c_int, h: c_int, pixels: *mut u8) -> c_int {
    rs_bitmaps_create(format, w, h, pixels, null_mut(), -1)
}
/// `return gr_screen.mode;`
#[no_mangle]
pub unsafe extern "C" fn mv_gr_mode() -> c_int {
    (&raw const gr_screen).add(0xc).cast::<c_int>().read()
}
/// `return gameseq_state_cur;`
#[no_mangle]
pub unsafe extern "C" fn mv_gameseq_state() -> c_int {
    (&raw const gameseq_state_cur).read()
}
/// `modern_log("%s", s);`
#[no_mangle]
pub unsafe extern "C" fn mv_log(s: *const c_char) {
    modern_log(c"%s".as_ptr(), s)
}
/// `GrLfbInfo_t info; info.size = sizeof(info); if (!glide_grLfbLock(GR_LFB_WRITE_ONLY, GR_BUFFER_BACKBUFFER, 0, GR_ORIGIN_UPPER_LEFT,
/// FXFALSE, &info)) return 0; *pitch = info.strideInBytes; *dest = info.lfbPtr; return 1;`
#[no_mangle]
pub unsafe extern "C" fn mv_glide_lock(dest: *mut *mut c_void, pitch: *mut c_int) -> c_int {
    let mut info = LfbInfo { size: core::mem::size_of::<LfbInfo>() as c_int, ptr: null_mut(), stride: 0, write_mode: 0, origin: 0 };
    if glide_grLfbLock(1, 1, 0, 0, 0, &mut info) == 0 {
        return 0;
    }
    *pitch = info.stride as c_int;
    *dest = info.ptr;
    1
}
/// `glide_grLfbUnlock(GR_LFB_WRITE_ONLY, GR_BUFFER_BACKBUFFER);`
#[no_mangle]
pub unsafe extern "C" fn mv_glide_unlock() {
    glide_grLfbUnlock(1, 1);
}
/// `static DDSURFACEDESC2 mv_desc;` (0x88 bytes in 64 bits)
static mut MV_DESC: [u64; 17] = [0; 17];
/// Entry `byte / 8` of d3d_back_surface's table.
unsafe fn surface_slot(byte: usize) -> *const c_void {
    *(*(d3d_back_surface as *const *const u8)).add(byte).cast::<*const c_void>()
}
/// `memset(&mv_desc, 0, sizeof(mv_desc)); mv_desc.dwSize = sizeof(mv_desc);`
#[no_mangle]
pub unsafe extern "C" fn mv_d3d_begin() {
    MV_DESC = [0; 17];
    (&raw mut MV_DESC).cast::<u32>().write(0x88);
}
/// `return (long)IDirectDrawSurface7_Lock(d3d_back_surface, NULL, &mv_desc, DDLOCK_WAIT | DDLOCK_WRITEONLY, NULL);`
#[no_mangle]
pub unsafe extern "C" fn mv_d3d_lock() -> c_long {
    type F = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, u32, *mut c_void) -> c_long;
    core::mem::transmute::<_, F>(surface_slot(0xc8))(d3d_back_surface, null_mut(), (&raw mut MV_DESC).cast(), 0x21, null_mut())
}
/// `IDirectDrawSurface7_Restore(d3d_back_surface);`
#[no_mangle]
pub unsafe extern "C" fn mv_d3d_restore() {
    type F = unsafe extern "C" fn(*mut c_void) -> c_long;
    core::mem::transmute::<_, F>(surface_slot(0xd8))(d3d_back_surface);
}
/// `IDirectDrawSurface7_Unlock(d3d_back_surface, NULL);`
#[no_mangle]
pub unsafe extern "C" fn mv_d3d_unlock() {
    type F = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_long;
    core::mem::transmute::<_, F>(surface_slot(0x100))(d3d_back_surface, null_mut());
}
/// `*dest = mv_desc.lpSurface; *pitch = mv_desc.lPitch; pf[0] = mv_desc.ddpfPixelFormat.dwFlags; pf[1] = ..dwRGBBitCount;
/// pf[2] = ..dwRBitMask; pf[3] = ..dwGBitMask; pf[4] = DDPF_RGB;`
#[no_mangle]
pub unsafe extern "C" fn mv_d3d_desc(dest: *mut *mut c_void, pitch: *mut c_int, pf: *mut u32) {
    let d = (&raw const MV_DESC).cast::<u8>();
    *dest = d.add(0x28).cast::<*mut c_void>().read();
    *pitch = d.add(0x10).cast::<c_int>().read();
    for (i, at) in [0x54, 0x5c, 0x60, 0x64].into_iter().enumerate() {
        *pf.add(i) = d.add(at).cast::<u32>().read();
    }
    *pf.add(4) = 0x40;
}

// ---- vsdk/unnamed_movie_0x5172f0.cpp's accessors ----------------------------------------------------------------------------------
extern "C" {
    static mut movie_bink_handle: *mut c_void;
    #[link_name = "vsdk_unnamed_movie_0x5172f0$_ZL15movie_gl_pixels"]
    static mut movie_gl_pixels: *mut u8;
    #[link_name = "vsdk_unnamed_movie_0x5172f0$_ZL15movie_gl_bitmap"]
    static mut movie_gl_bitmap: c_int;
}
/// `return (void **)&movie_bink_handle;`
#[no_mangle]
pub unsafe extern "C" fn mv_bink_handle_ptr() -> *mut *mut c_void {
    &raw mut movie_bink_handle
}
/// `return &movie_gl_pixels;`
#[no_mangle]
pub unsafe extern "C" fn mv_gl_pixels_ptr() -> *mut *mut u8 {
    &raw mut movie_gl_pixels
}
/// `return &movie_gl_bitmap;`
#[no_mangle]
pub unsafe extern "C" fn mv_gl_bitmap_ptr() -> *mut c_int {
    &raw mut movie_gl_bitmap
}
