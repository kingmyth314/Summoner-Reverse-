//! The callbacks of modern/rust_vfx_lines.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_vfx_lines`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void vfx_lines_cb_process_command() { process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); }`: argument 1 = 193.
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_process_command() {
    extern "C" { fn rs_console_saves_process_command(a0: i32); }
    rs_console_saves_process_command(193)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the callbacks that do work of their own; the C++ line stands above each body.

use core::ffi::{c_char, c_void};
use core::mem::MaybeUninit;

/// `void vfx_lines_cb_bone(unsigned ci, int bone, matrix43 *out) { matrix43 m = ((character_instance *)(uintptr_t)ci)->compute_bone_matrix(bone); *out = m; }`
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_bone(ci: u32, bone: i32, out: *mut [f32; 12]) {
    extern "C" { fn rs_ci_compute_bone_matrix(ci: *mut c_void, out: *mut [f32; 12], b: i32); }
    let mut m = MaybeUninit::<[f32; 12]>::uninit();
    rs_ci_compute_bone_matrix(ci as usize as *mut c_void, m.as_mut_ptr(), bone);
    out.write(m.assume_init());
}
/// `void vfx_lines_cb_quat_from(quaternion *q, const matrix43 *m) { quaternion r(*(const matrix *)m); *q = r; }`
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_quat_from(q: *mut [f32; 4], m: *const f32) {
    extern "C" { fn rs_object_life_quat_from_matrix_ref(q: *mut [f32; 4], m: *const f32); }
    let mut r = MaybeUninit::<[f32; 4]>::uninit();
    rs_object_life_quat_from_matrix_ref(r.as_mut_ptr(), m);
    q.write(r.assume_init());
}
/// `void vfx_lines_cb_rotated(const vector3 *v, const matrix *m, vector3 *out) { *out = v->rotated(*m); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_rotated(v: *const [f32; 3], m: *const c_void, out: *mut [f32; 3]) {
    extern "C" { fn rs_vq_v3_rotated(s: *const [f32; 3], m: *const c_void, out: *mut [f32; 3]); }
    let mut r = MaybeUninit::<[f32; 3]>::uninit();
    rs_vq_v3_rotated(v, m, r.as_mut_ptr());
    out.write(r.assume_init());
}
/// `void vfx_lines_cb_back_line_3d(gr_vertex *a, gr_vertex *b, unsigned mode) { switch (gr_screen.mode) { case GR_DIRECT3D: gr_d3d_line_3d(a, b, mode_of(mode)); break;
/// case GR_GLIDE: gr_glide_line_3d(a, b, mode_of(mode)); break; case GR_OPENGL: gr_opengl_line_3d(a, b, mode_of(mode)); break; } }`
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_back_line_3d(a: *mut c_void, b: *mut c_void, mode: u32) {
    extern "C" {
        static mut gr_screen: u8;
        #[link_name = "_Z14gr_d3d_line_3dP9gr_vertexS0_N2gr4ModeE"] fn d3d(a: *mut c_void, b: *mut c_void, mode: u32);
        #[link_name = "_Z16gr_glide_line_3dP9gr_vertexS0_N2gr4ModeE"] fn glide(a: *mut c_void, b: *mut c_void, mode: u32);
        #[link_name = "_Z17gr_opengl_line_3dP9gr_vertexS0_N2gr4ModeE"] fn opengl(a: *mut c_void, b: *mut c_void, mode: u32);
    }
    match (&raw const gr_screen).add(0xc).cast::<i32>().read() {
        0x66 => d3d(a, b, mode),
        0x67 => glide(a, b, mode),
        0x68 => opengl(a, b, mode),
        _ => {}
    }
}
/// `void vfx_lines_cb_free_temp_verts() { gr_clip_free_temp_verts(); }` (inline: `gr_clip_num_temp_verts = 0;`)
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_free_temp_verts() {
    extern "C" { static mut gr_clip_num_temp_verts: i32; }
    gr_clip_num_temp_verts = 0;
}
/// `void vfx_lines_cb_poly_set_texture(unsigned mode, int bm, ubyte r, ubyte g, ubyte b, ubyte a) { gr_poly_set_texture(mode_of(mode), bm, r, g, b, a, 0); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_poly_set_texture(mode: u32, bm: i32, r: u8, g: u8, b: u8, a: u8) {
    extern "C" { fn rs_gr3d_poly_set_texture(mode: u32, bm: i32, r: u8, g: u8, b: u8, a: u8, stage: i32); }
    rs_gr3d_poly_set_texture(mode, bm, r, g, b, a, 0)
}
/// `float vfx_lines_cb_sin(float angle) { return (float)sin(angle); }` (C++'s sin(float): sinf)
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_sin(angle: f32) -> f32 {
    extern "C" { fn sinf(x: f32) -> f32; }
    sinf(angle)
}
/// `float vfx_lines_cb_cos(float angle) { return (float)cos(angle); }` (cosf)
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_cos(angle: f32) -> f32 {
    extern "C" { fn cosf(x: f32) -> f32; }
    cosf(angle)
}
extern "C" {
    static mut string_buffer: [c_char; 0];
}
#[inline(always)]
unsafe fn rs_engine_misc_print_to_console(text: *const c_char, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast(), flags) }
/// `void vfx_lines_cb_print_usage() { sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n",
/// "use_buffered_alpha_polys", "Use_buffered_alpha_polys"); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_print_usage() {
    let buffer: *mut c_char = (&raw mut string_buffer).cast();
    crate::glue::cfmt::sprintf!(buffer, c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(),
        c"use_buffered_alpha_polys".as_ptr(), c"Use_buffered_alpha_polys".as_ptr());
    rs_engine_misc_print_to_console(buffer, 0);
}
/// `void vfx_lines_cb_print_status() { sprintf(string_buffer, "%s is %s\n", "use_buffered_alpha_polys", Use_buffered_alpha_polys ? "TRUE" : "FALSE"); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_lines_cb_print_status() {
    extern "C" { static Use_buffered_alpha_polys: i32; }
    let buffer: *mut c_char = (&raw mut string_buffer).cast();
    crate::glue::cfmt::sprintf!(buffer, c"%s is %s\n".as_ptr(), c"use_buffered_alpha_polys".as_ptr(),
        if Use_buffered_alpha_polys != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() });
    rs_engine_misc_print_to_console(buffer, 0);
}
