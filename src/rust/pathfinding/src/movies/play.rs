//! movie_play (0x5172f0) and movie_blit_frame (0x517430) of vsdk/unnamed_movie_0x5172f0.cpp in Rust (round 14 stage 2,
//! notes/movies_host.md), with the 64-bit FIXED_BUILD's paths: the OpenGL movie bitmap (MoviesOpenGL, 24-bit BGR from
//! FFmpeg) and the Direct3D surface type (MovieSurfaceFormat). The game functions are called through the glue
//! (modern/rust_movies.cpp, `mv_*`); the unit's data through its accessors (movie_bink_handle, movie_gl_pixels,
//! movie_gl_bitmap: Rust statics under the data groups, C++ under --data none, so always by address).
#![allow(clippy::missing_safety_doc)]

use core::ffi::{c_char, c_int, c_long, c_void};
use core::mem::MaybeUninit;
use core::ptr::null_mut;

extern "C" {
    static mv_consts: [c_int; 8];
    static mv_d3d_codes: [c_long; 2];
    fn mv_bink_handle_ptr() -> *mut *mut c_void;
    fn mv_gl_pixels_ptr() -> *mut *mut u8;
    fn mv_gl_bitmap_ptr() -> *mut c_int;
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_input_os_os_get_main_wnd")] fn mv_main_wnd() -> *mut c_void;
    fn mv_make_movie_path(filename: *const c_char, out: *mut c_char);
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_file_objects_File_ctor")] fn mv_file_construct(p: *mut c_void);
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_file_objects_File_dtor")] fn mv_file_destruct(p: *mut c_void);
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_gr2d_reset_clip")] fn mv_reset_clip();
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_gr2d_set_color")] fn mv_set_color(r: c_int, g: c_int, b: c_int, a: c_int);
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_gr2d_clear")] fn mv_clear();
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_gr2d_flip")] fn mv_flip();
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_input_os_os_poll")] fn mv_os_poll();
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_input_os_key_inkey")] fn mv_key_inkey() -> c_int;
    fn mv_gr_mode() -> c_int;
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_gr2d_screen_width")] fn mv_screen_width() -> c_int;
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_gr2d_screen_height")] fn mv_screen_height() -> c_int;
    fn mv_gameseq_state() -> c_int;
    fn mv_glide_lock(dest: *mut *mut c_void, pitch: *mut c_int) -> c_int;
    fn mv_glide_unlock();
    fn mv_d3d_begin();
    fn mv_d3d_lock() -> c_long;
    fn mv_d3d_restore();
    fn mv_d3d_unlock();
    fn mv_d3d_desc(dest: *mut *mut c_void, pitch: *mut c_int, pf: *mut u32);
    #[cfg_attr(feature = "retired_host_movies", link_name = "_Znay")] fn mv_new_pixels(n: usize) -> *mut u8;
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_allocators_delete_array")] fn mv_delete_pixels(p: *mut u8);
    fn mv_bm_create(format: c_int, w: c_int, h: c_int, pixels: *mut u8) -> c_int;
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_bitmaps_release")] fn mv_bm_release(bm: c_int);
    #[cfg_attr(feature = "retired_host_movies", link_name = "rs_gr2d_mark_texture_dirty")] fn mv_mark_texture_dirty(bm: c_int);
    fn mv_gr_bitmap_ui(bm: c_int, x: c_int, y: c_int);
}

use super::{BinkClose, BinkCopyToBuffer, BinkDoFrame, BinkNextFrame, BinkOpen, BinkOpenDirectSound, BinkSetSoundSystem, BinkWait};

const C_GLIDE: usize = 0;
const C_D3D: usize = 1;
const C_OPENGL: usize = 2;
const C_KEY_ESC: usize = 3;
const C_FIXED: usize = 4;
const C_BM_888: usize = 5;
const C_FILE_SIZE: usize = 6;

const BINKSURFACE565: u32 = 0x0000_000a;
const BINKSURFACE24: u32 = 0x0000_0001;
const BINKCOPYALL: u32 = 0x8000_0000;
const MAX_PATH: usize = 260;
// The 64-bit build's movie bitmap (MOVIE_GL_*): 640x480 at 24 bits (BGR, BM_FORMAT_888).
const MOVIE_GL_BPP: usize = 3;
const DDPF_INDEX_FLAGS: usize = 0;

/// The game reads the first four fields of a Bink handle (the unit's BINK).
#[repr(C)]
struct BinkView {
    width: u32,
    height: u32,
    frames: u32,
    frame_num: u32,
}

#[repr(C, align(16))]
struct FileBuf([u8; 0x10000]);

/// The FIXED_BUILD Direct3D surface type from the locked surface's pixel format (the unit's movie_d3d_surface_type);
/// pf = flags, bits, red mask, green mask, DDPF_RGB.
fn d3d_surface_type(pf: &[u32; 5]) -> u32 {
    if pf[DDPF_INDEX_FLAGS] & pf[4] == 0 {
        return BINKSURFACE565;
    }
    if pf[1] == 32 {
        return if pf[2] == 0xff { 4 } else { 3 }; // BINKSURFACE32R (R, G, B, x) or BINKSURFACE32 (B, G, R, x)
    }
    if pf[1] == 24 {
        return if pf[2] == 0xff { 2 } else { 1 }; // BINKSURFACE24R or BINKSURFACE24
    }
    if pf[1] == 16 && pf[3] == 0x3e0 {
        return 9; // BINKSURFACE555
    }
    BINKSURFACE565
}

unsafe fn movie_gl_release() {
    let bm = mv_gl_bitmap_ptr();
    if *bm >= 0 {
        mv_bm_release(*bm);
        *bm = -1;
    }
    let px = mv_gl_pixels_ptr();
    mv_delete_pixels(*px);
    *px = null_mut();
}

/// 0x5172f0: plays movies\<filename> until it ends or Escape is pressed, on a cleared screen, with Bink's DirectSound
/// output (the 64-bit Bink's waveOut). Nothing happens without a main window. The File is constructed and destroyed
/// but never used, as in the original.
#[no_mangle]
pub unsafe extern "C" fn rs_movie_play(filename: *const c_char) {
    let mut unused: MaybeUninit<FileBuf> = MaybeUninit::uninit();
    let fp = unused.as_mut_ptr() as *mut c_void;
    let _ = mv_consts[C_FILE_SIZE]; // (sizeof(File), checked by the glue's static_assert)
    mv_file_construct(fp);
    if !mv_main_wnd().is_null() {
        let mut path = [0u8; MAX_PATH];
        mv_make_movie_path(filename, path.as_mut_ptr() as *mut c_char);
        BinkSetSoundSystem(BinkOpenDirectSound as *mut c_void, 0);
        let handle = mv_bink_handle_ptr();
        *handle = BinkOpen(path.as_ptr() as *const c_char, 0);
        if !(*handle).is_null() {
            mv_reset_clip();
            mv_set_color(0, 0, 0, 255);
            mv_clear();
            mv_flip();
            mv_clear();
            mv_flip();
            let mut done = 0;
            while done == 0 {
                mv_os_poll();
                if mv_key_inkey() == mv_consts[C_KEY_ESC] {
                    break;
                }
                if BinkWait(*handle) == 0 {
                    done = rs_movie_blit_frame(*handle);
                }
            }
            if !(*handle).is_null() {
                BinkClose(*handle);
                *handle = null_mut();
            }
            if mv_consts[C_FIXED] != 0 {
                movie_gl_release();
            }
        }
    }
    mv_file_destruct(fp);
}

/// 0x517430: decodes the frame and copies it, centred as 640x480, into the locked back buffer (Glide or Direct3D) or,
/// in FIXED_BUILD under OpenGL, into the movie bitmap drawn centred; then flips. Returns 1 after the last frame (or
/// under another renderer), else 0 after advancing to the next frame. A failed lock or copy skips the flip.
#[no_mangle]
pub unsafe extern "C" fn rs_movie_blit_frame(bink: *mut c_void) -> c_int {
    let fixed = mv_consts[C_FIXED] != 0;
    let mut surface = BINKSURFACE565;
    let mut dest: *mut c_void = null_mut();
    let mut pitch: c_int = 0;
    BinkDoFrame(bink);
    let mode = mv_gr_mode();
    'next: {
        if mode == mv_consts[C_GLIDE] {
            if mv_glide_lock(&mut dest, &mut pitch) == 0 {
                break 'next;
            }
        } else if mode == mv_consts[C_D3D] {
            mv_d3d_begin();
            let mut hr = mv_d3d_lock();
            while hr == mv_d3d_codes[0] {
                mv_d3d_restore();
                hr = mv_d3d_lock();
            }
            if hr != mv_d3d_codes[1] {
                break 'next;
            }
            let mut pf = [0u32; 5];
            mv_d3d_desc(&mut dest, &mut pitch, pf.as_mut_ptr());
            if fixed {
                surface = d3d_surface_type(&pf);
            }
        } else if fixed && mode == mv_consts[C_OPENGL] {
            let px = mv_gl_pixels_ptr();
            let bm = mv_gl_bitmap_ptr();
            if (*px).is_null() {
                *px = mv_new_pixels(640 * 480 * MOVIE_GL_BPP);
                core::ptr::write_bytes(*px, 0, 640 * 480 * MOVIE_GL_BPP);
                *bm = mv_bm_create(mv_consts[C_BM_888], 640, 480, *px);
            }
            let skipped = BinkCopyToBuffer(bink, *px as *mut c_void, (640 * MOVIE_GL_BPP) as c_int, 480, 0, 0, BINKSURFACE24 | BINKCOPYALL);
            if skipped == 0 && *bm >= 0 {
                mv_mark_texture_dirty(*bm);
                mv_set_color(0, 0, 0, 255);
                mv_clear();
                // Centred in the menu layout: outside gameplay a game wider than 1024 shows its 1024-wide menu layout
                // centred, and taller than 768 its 768 lines centred.
                let mut w = mv_screen_width();
                if w > 1024 && mv_gameseq_state() != 4 {
                    w = 1024;
                }
                let mut h = mv_screen_height();
                if h > 768 && mv_gameseq_state() != 4 {
                    h = 768;
                }
                mv_gr_bitmap_ui(*bm, (w - 640) / 2, (h - 480) / 2);
                mv_flip();
            }
            break 'next;
        } else {
            return 1;
        }
        if dest.is_null() {
            break 'next;
        }
        let skipped = BinkCopyToBuffer(bink, dest, pitch, 480, ((mv_screen_width() - 640) / 2) as u32,
            ((mv_screen_height() - 480) / 2) as u32, surface | BINKCOPYALL);
        if mode == mv_consts[C_GLIDE] {
            mv_glide_unlock();
        } else if mode == mv_consts[C_D3D] {
            mv_d3d_unlock();
        }
        if skipped == 0 {
            mv_flip();
        }
    }
    let b = bink as *mut BinkView;
    if (*b).frame_num != (*b).frames {
        BinkNextFrame(bink);
        return 0;
    }
    1
}
