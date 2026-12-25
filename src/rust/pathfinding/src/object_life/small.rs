//! The small rest: the quaternion constructors (vsdk/unnamed_quaternion_0x5225b0.cpp), cutscene_camera_sequence's
//! get_pos / get_orient, operator*(float, vector3) (game/combat.cpp), Color::Color (vsdk/gr.cpp) and the empty
//! function the linker folds several empty members into (game/level_script_lenele2aa.cpp).

use super::lay::*;
use super::maths;
use super::*;

#[inline(always)]
unsafe fn object_life_cb_quat_normalize(q: *mut f32) { crate::vecquat::rs_vq_q_normalize(q.cast()) }

// cutscene_camera_sequence (64-bit): vtable, state, the shot fields, pos (+0x44) and orient (+0x50).
const CS_POS: usize = 0x44;
const CS_ORIENT: usize = 0x50;

/// quaternion::quaternion(const matrix &) 0x522610: writes the quaternion at `q` (x, y, z, w).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_quat_from_matrix_ref(q: *mut f32, m: *const f32) {
    count(C_QUAT_FROM_MATRIX_REF);
    let mm: maths::M = core::ptr::read_unaligned(m as *const maths::M);
    let old: maths::Q = core::ptr::read_unaligned(q as *const maths::Q);
    core::ptr::write_unaligned(q as *mut maths::Q, maths::quat_from_matrix_ref(&mm, old));
}

/// quaternion::quaternion(const matrix *) 0x522790: the conversion, then quaternion::normalize on every path.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_quat_from_matrix_ptr(q: *mut f32, m: *const f32) {
    count(C_QUAT_FROM_MATRIX_PTR);
    let mm: maths::M = core::ptr::read_unaligned(m as *const maths::M);
    let old: maths::Q = core::ptr::read_unaligned(q as *const maths::Q);
    core::ptr::write_unaligned(q as *mut maths::Q, maths::quat_from_matrix_ptr_raw(&mm, old));
    object_life_cb_quat_normalize(q);
}

/// cutscene_camera_sequence::get_pos 0x4943d0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_camseq_get_pos(s: *mut u8) -> *mut V3 {
    count(C_CAMSEQ_GET_POS);
    s.add(CS_POS) as *mut V3
}

/// cutscene_camera_sequence::get_orient 0x4943e0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_camseq_get_orient(s: *mut u8) -> *mut M3 {
    count(C_CAMSEQ_GET_ORIENT);
    s.add(CS_ORIENT) as *mut M3
}

/// operator*(float, const vector3 &) 0x468a90.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_op_mul_fv(out: *mut V3, s: f32, v: *const V3) {
    count(C_OP_MUL_FV);
    let r = maths::scale(s, [(*v).x, (*v).y, (*v).z]);
    *out = V3 { x: r[0], y: r[1], z: r[2] };
}

/// Color::Color(int, int, int, int) 0x5067f0: four bytes, each the low byte of its int.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_color_ctor(c: *mut u8, r: i32, g: i32, b: i32, a: i32) {
    count(C_COLOR_CTOR);
    *c = r as u8;
    *c.add(1) = g as u8;
    *c.add(2) = b as u8;
    *c.add(3) = a as u8;
}

/// empty_function 0x4f13e0 (folded with ai_state::~ai_state, fx_summon_hook, fx_link_hook): nothing.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_empty_function() {
    count(C_EMPTY_FUNCTION);
}

/// fx_summon_hook (folded into empty_function 0x4f13e0 in Sum.exe; its own function in this build): nothing.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_fx_summon_hook(_fx: *mut u8, _arg: i32) {
    count(C_FX_SUMMON_HOOK);
}

// ---- gr_screenshot (vsdk/gr.cpp) -----------------------------------------------------------------------------------
extern "C" {
    static mut gr_screen: u8; // gr__Screen
    fn object_life_cb_delete_array(p: *mut u8);
    fn object_life_cb_screenshot_error();
    #[link_name = "rs_bitmaps_tga_rle_encode_row"] fn object_life_cb_tga_rle_encode_row(dst: *mut u8, src: *mut u8, dst_bpp: i32, src_bpp: i32, row_bytes: i32) -> i32;
    #[link_name = "rs_bitmaps_jpeg_write_file"] fn object_life_cb_jpeg_write_file(name: *const i8, rgb: *mut u8, w: i32, h: i32);
    #[link_name = "rs_vfile_File_write_uint8"] fn object_life_cb_file_write_uint8(f: *mut u8, v: u8);
    fn strcpy(d: *mut i8, s: *const i8) -> *mut i8;
    fn strcat(d: *mut i8, s: *const i8) -> *mut i8;
}
#[inline(always)]
unsafe fn object_life_cb_new_array(n: usize) -> *mut u8 { crate::allocators::rs_allocators_new(n as _).cast() }
#[inline(always)]
unsafe fn object_life_cb_read_backbuffer(x: i32, y: i32, w: i32, h: i32, buf: *mut u8) -> i32 { crate::gr2d::rs_gr2d_read_backbuffer(x, y, w, h, buf.cast()) }
#[inline(always)]
unsafe fn file_objects_File_ctor(p: *mut u8) { crate::file_objects::rs_file_objects_File_ctor(p.cast()) }
#[inline(always)]
unsafe fn file_objects_File_dtor(p: *mut u8) { crate::file_objects::rs_file_objects_File_dtor(p.cast()) }
#[inline(always)]
unsafe fn object_life_cb_file_open(f: *mut u8, name: *const i8, mode: i32, path_id: i32) -> i32 { crate::vfile::rs_vfile_File_open(f.cast(), name.cast(), mode, path_id) }
#[inline(always)]
unsafe fn object_life_cb_file_write_uint16(f: *mut u8, v: u16) { crate::vfile::rs_vfile_File_write_uint16(f.cast(), v) }
#[inline(always)]
unsafe fn object_life_cb_file_write(f: *mut u8, buf: *const u8, len: i32) { crate::vfile::rs_vfile_File_write(f.cast(), buf.cast(), len) }
#[inline(always)]
unsafe fn object_life_cb_file_close(f: *mut u8) -> i32 { crate::vfile::rs_vfile_File_close(f.cast()) }
const GS_CLIP_WIDTH: usize = 0x34;
const GS_CLIP_HEIGHT: usize = 0x38;
const GS_CLIP_LEFT: usize = 0x44;
const GS_CLIP_TOP: usize = 0x4c;
const FILE_SIZE: usize = 0x118;

/// gr_screenshot 0x5061f0: the clip rectangle as name.tga (format 0: 24-bit RLE, rows bottom-up) or name.jpg. The
/// File is the C++ object (helper_a's device 1: built and destroyed through its C names, in the C++ order).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_gr_screenshot(name: *const i8, format: i32, path_id: i32) {
    count(C_GR_SCREENSHOT);
    let gs = core::ptr::addr_of_mut!(gr_screen) as *mut u8;
    let w: i32 = rd(gs, GS_CLIP_WIDTH);
    let h: i32 = rd(gs, GS_CLIP_HEIGHT);
    let mut filename = [0i8; 512];
    let buf = object_life_cb_new_array(w.wrapping_mul(h).wrapping_mul(4) as isize as usize);
    if buf.is_null() {
        return;
    }
    let (bpp, pitch): (i32, i32) =
        match object_life_cb_read_backbuffer(rd(gs, GS_CLIP_LEFT), rd(gs, GS_CLIP_TOP), w, h, buf) {
            3 => (2, w.wrapping_mul(2)),
            6 => (3, w.wrapping_mul(3)),
            7 => (4, w.wrapping_mul(4)),
            _ => loop {
                // VSDK_ERROR: for (;;) DebugError(...)
                object_life_cb_screenshot_error();
            },
        };
    strcpy(filename.as_mut_ptr(), name);
    if format == 0 {
        strcat(filename.as_mut_ptr(), b".tga\0".as_ptr() as *const i8);
        let rle = object_life_cb_new_array(w.wrapping_mul(8) as isize as usize);
        if rle.is_null() {
            object_life_cb_delete_array(buf);
            return;
        }
        #[repr(C, align(8))]
        struct FileStore([u8; FILE_SIZE]);
        let mut fs = core::mem::MaybeUninit::<FileStore>::uninit();
        let f = fs.as_mut_ptr() as *mut u8;
        file_objects_File_ctor(f);
        object_life_cb_file_open(f, filename.as_ptr(), 2, path_id);
        object_life_cb_file_write_uint8(f, 0);
        object_life_cb_file_write_uint8(f, 0);
        object_life_cb_file_write_uint8(f, 10);
        object_life_cb_file_write_uint16(f, 0);
        object_life_cb_file_write_uint16(f, 0);
        object_life_cb_file_write_uint8(f, 0);
        object_life_cb_file_write_uint16(f, 0);
        object_life_cb_file_write_uint16(f, 0);
        object_life_cb_file_write_uint16(f, w as u16);
        object_life_cb_file_write_uint16(f, h as u16);
        object_life_cb_file_write_uint8(f, 24);
        object_life_cb_file_write_uint8(f, 0);
        let mut y = h - 1;
        while y >= 0 {
            let len = object_life_cb_tga_rle_encode_row(rle, buf.offset(y.wrapping_mul(pitch) as isize), 3, bpp, pitch);
            object_life_cb_file_write(f, rle, len);
            y -= 1;
        }
        object_life_cb_file_close(f);
        object_life_cb_delete_array(rle);
        file_objects_File_dtor(f);
    } else {
        strcat(filename.as_mut_ptr(), b".jpg\0".as_ptr() as *const i8);
        match bpp {
            2 => {
                let rgb = object_life_cb_new_array(w.wrapping_mul(h).wrapping_mul(3) as isize as usize);
                let mut row = buf as *const u16;
                let mut d = rgb;
                for _y in 0..h {
                    let mut s = row;
                    for _x in 0..w {
                        let p = *s as i32;
                        s = s.add(1);
                        *d = ((p >> 8) & 0xf8) as u8;
                        *d.add(1) = ((p >> 3) & 0xfc) as u8;
                        *d.add(2) = (p << 3) as u8;
                        d = d.add(3);
                    }
                    row = row.offset((pitch / 2) as isize);
                }
                object_life_cb_jpeg_write_file(filename.as_ptr(), rgb, w, h);
                object_life_cb_delete_array(rgb);
            }
            3 => {
                let mut p = buf;
                for _y in 0..h {
                    for _x in 0..w {
                        let t = *p;
                        *p = *p.add(2);
                        *p.add(2) = t;
                        p = p.add(3);
                    }
                }
                object_life_cb_jpeg_write_file(filename.as_ptr(), buf, w, h);
            }
            4 => {
                let mut s = buf as *const u8;
                let mut d = buf;
                for _y in 0..h {
                    for _x in 0..w {
                        *d = *s;
                        *d.add(1) = *s.add(1);
                        *d.add(2) = *s.add(2);
                        s = s.add(4);
                        d = d.add(3);
                    }
                }
                object_life_cb_jpeg_write_file(filename.as_ptr(), buf, w, h);
            }
            _ => {}
        }
    }
    object_life_cb_delete_array(buf);
}

// ---- the camera sequences' constructors (game/unnamed_cutscene_camera_0x493e50.cpp) -------------------------------
/// camera_sequence::camera_sequence(int) 0x493f20: state at +0x8.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_camera_sequence_ctor(p: *mut u8, state: i32) {
    count(C_CAMERA_SEQUENCE_CTOR);
    wr::<i32>(p, 0x8, state);
}
/// cutscene_camera_sequence::cutscene_camera_sequence 0x493f80: an empty body (the base call is the compiler's).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_cutscene_camera_sequence_ctor(_p: *mut u8) {
    count(C_CUTSCENE_CAMERA_SEQUENCE_CTOR);
}

// ---- snd_file_exists (vsdk/unnamed_snd_0x5204c0.cpp) ----------------------------------------------------------------
extern "C" {
    fn strrchr(s: *const i8, c: i32) -> *const i8;
}
#[inline(always)]
unsafe fn object_life_cb_file_find(f: *mut u8, name: *const i8, path_id: i32) -> bool { crate::vfile::rs_vfile_File_find(f.cast(), name.cast(), path_id) }
/// snd_file_exists 0x5219a0: the name after its last backslash, searched in every path (9999999); its File is the C++
/// object, built and destroyed through helper_a's C names around the search.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_snd_file_exists(name: *const i8) -> bool {
    count(C_SND_FILE_EXISTS);
    #[repr(C, align(8))]
    struct FileStore([u8; FILE_SIZE]);
    let mut fs = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = fs.as_mut_ptr() as *mut u8;
    file_objects_File_ctor(f);
    let p = strrchr(name, b'\\' as i32);
    let r = object_life_cb_file_find(f, if p.is_null() { name } else { p.add(1) }, 9999999);
    file_objects_File_dtor(f);
    r
}
