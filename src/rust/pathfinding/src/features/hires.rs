//! experimental/hires.cpp: [Experimental] HiResInterface, upscaled interface images and fonts on the OpenGL renderer. A bitmap
//! loaded from a loose file whose packfile copy is smaller by an even factor keeps the copy's size as its nominal size, which
//! bm_get_dimensions returns (OpenGL only); fonts take <font>-hires.tga at 2x or 4x their atlas.
use super::config::ini_int;
use super::pure;
use super::sys::*;
use super::host_cpp;
use core::ffi::{c_char, c_int, c_void};

/// bm_bitmaps' entries (vsdk/bmpman/bmpman.h MAX_BITMAPS; features.rs checks it against the glue's).
pub const MAX_BITMAPS: usize = 0xaf0;

// Per bm_bitmaps index: the nominal size, 0 when the entry uses its real size.
static mut NOMINAL_W: [u16; MAX_BITMAPS] = [0; MAX_BITMAPS];
static mut NOMINAL_H: [u16; MAX_BITMAPS] = [0; MAX_BITMAPS];
static mut ENABLED: c_int = -1; // -1 = not read yet

unsafe fn hires_on() -> bool {
    if ENABLED < 0 {
        ENABLED = (ini_int(cs!("Experimental"), cs!("HiResInterface"), 0) != 0) as c_int;
        if ENABLED != 0 {
            exp_log!(cs!("hires: HiResInterface on"));
        }
    }
    ENABLED != 0
}

/// The width and height in the packfile copy's header; None without a copy or for an unknown format.
unsafe fn packfile_size(filename: *const c_char) -> Option<(c_int, c_int)> {
    let entry = ft_packfile_find(filename);
    let dot = strrchr(filename, b'.' as c_int);
    if entry.is_null() || dot.is_null() {
        return None;
    }
    let mut hdr = [0u8; 20];
    let got = ft_packfile_read_header(entry, hdr.as_mut_ptr(), 20); // -1: packfile_fopen failed (the entry is open already)
    if got != 20 {
        return None;
    }
    let kind = if _stricmp(dot, cs!(".tga")) == 0 {
        1
    } else if _stricmp(dot, cs!(".vbm")) == 0 {
        2
    } else {
        0
    };
    pure::hires_header_size(kind, &hdr)
}

unsafe fn entries_allocated(index: c_int, count: c_int) {
    let mut i = index;
    while i < index + count && (i as usize) < MAX_BITMAPS {
        NOMINAL_W[i as usize] = 0;
        NOMINAL_H[i as usize] = 0;
        i += 1;
    }
}

#[export_name = "_Z24exp_bm_entries_allocatedii"]
pub unsafe extern "C" fn exp_bm_entries_allocated(index: c_int, count: c_int) {
    if host_cpp() {
        return (ft_cpp.exp_bm_entries_allocated.unwrap())(index, count);
    }
    entries_allocated(index, count);
}

#[export_name = "_Z13exp_bm_loadediiPKciib"]
pub unsafe extern "C" fn exp_bm_loaded(index: c_int, count: c_int, filename: *const c_char, w: c_int, h: c_int, reduced: bool) {
    if host_cpp() {
        return (ft_cpp.exp_bm_loaded.unwrap())(index, count, filename, w, h, reduced);
    }
    entries_allocated(index, count);
    if !hires_on() || reduced {
        return;
    }
    let Some((nw, nh)) = packfile_size(filename) else { return };
    if !pure::hires_is_upscale(nw, nh, w, h) {
        return;
    }
    let mut i = index;
    while i < index + count && (i as usize) < MAX_BITMAPS {
        NOMINAL_W[i as usize] = nw as u16;
        NOMINAL_H[i as usize] = nh as u16;
        i += 1;
    }
    exp_log!(cs!("hires: %s %dx%d drawn as %dx%d"), filename, w, h, nw, nh);
}

unsafe fn nominal_size(index: c_int, w: *mut c_int, h: *mut c_int) -> bool {
    if index < 0 || index as usize >= MAX_BITMAPS || NOMINAL_W[index as usize] == 0 {
        return false;
    }
    if ft_gr_mode() as i64 != k(K_GR_OPENGL) {
        return false;
    }
    *w = NOMINAL_W[index as usize] as c_int;
    *h = NOMINAL_H[index as usize] as c_int;
    true
}

#[export_name = "_Z19exp_bm_nominal_sizeiPiS_"]
pub unsafe extern "C" fn exp_bm_nominal_size(index: c_int, w: *mut c_int, h: *mut c_int) -> bool {
    if host_cpp() {
        return (ft_cpp.exp_bm_nominal_size.unwrap())(index, w, h);
    }
    nominal_size(index, w, h)
}

#[export_name = "_Z14exp_font_hiresP4Font"]
pub unsafe extern "C" fn exp_font_hires(f: *mut c_void) {
    if host_cpp() {
        return (ft_cpp.exp_font_hires.unwrap())(f);
    }
    if !hires_on() || ft_gr_mode() as i64 != k(K_GR_OPENGL) {
        return;
    }
    let mut name = [0 as c_char; 64];
    let filename = ft_font_filename(f);
    strncpy(name.as_mut_ptr(), filename, 64 - 16);
    name[64 - 16] = 0;
    let dot = strrchr(name.as_ptr(), b'.' as c_int);
    if !dot.is_null() {
        *dot = 0;
    }
    strcat(name.as_mut_ptr(), cs!("-hires.tga"));
    if ft_file_find_any(name.as_ptr()) == 0 {
        return;
    }
    let bm = bm_load(name.as_ptr(), -1, -1);
    let index = bm_get_current_frame(bm);
    if bm < 0 || index < 0 {
        return;
    }
    let (mut w, mut h, mut pixels, mut levels) = (0, 0, 0, 0);
    bm_get_mipmap_info(bm, &mut w, &mut h, &mut pixels, &mut levels);
    let (mut bw, mut bh) = (0, 0);
    ft_font_atlas(f, &mut bw, &mut bh);
    if !pure::hires_font_ok(w, h, bw, bh) {
        exp_log!(cs!("hires: %s is %dx%d, not 2x or 4x the font's %dx%d atlas; not used"), name.as_ptr(), w, h, bw, bh);
        return;
    }
    if (index as usize) < MAX_BITMAPS {
        // (the C++ writes without the test; bm_get_current_frame returns an index of bm_bitmaps)
        NOMINAL_W[index as usize] = bw as u16;
        NOMINAL_H[index as usize] = bh as u16;
    }
    ft_font_set_bm(f, bm);
    exp_log!(cs!("hires: font %s draws from %s (%dx%d as %dx%d)"), filename, name.as_ptr(), w, h, bw, bh);
}

#[export_name = "_Z17exp_bm_real_pointiPiS_i"]
pub unsafe extern "C" fn exp_bm_real_point(bm: c_int, x: *mut c_int, y: *mut c_int, nominal_w: c_int) -> c_int {
    if host_cpp() {
        return (ft_cpp.exp_bm_real_point.unwrap())(bm, x, y, nominal_w);
    }
    let index = bm_get_current_frame(bm);
    let (mut nw, mut nh) = (0, 0);
    if index < 0 || !nominal_size(index, &mut nw, &mut nh) {
        return nominal_w;
    }
    let (mut rw, mut rh) = (0, 0);
    ft_bm_real_size(index, &mut rw, &mut rh);
    *x = pure::hires_scale(*x, rw, nw);
    *y = pure::hires_scale(*y, rh, nh);
    rw
}
