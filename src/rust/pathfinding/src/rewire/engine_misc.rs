//! What is left of modern/rust_engine_misc.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_engine_misc`): callbacks that are more than a call, and four public names whose C++ calling convention differs (a result
//! through memory, structs by value). The comment above each body is the C++ line.
#![allow(clashing_extern_declarations)]
use core::ffi::c_void;

extern "C" {
    static gr_mode_particle_additive: u32; // gr::Mode, one word
    static gr_mode_particle_alpha: u32;
    static gr_view_pos: [f32; 3];
    static gr_view_matrix: u8;
    static gr_screen: u8;
    static mut string_buffer: u8;
    static ui_current_gadget: *mut c_void;
    fn rs_ci_compute_bone_matrix(ci: *mut u8, out: *mut c_void, bone: i32);
    fn rs_vfx_lines_bitmap_3d(pos: *const [f32; 3], angle: f32, size: f32, mode: u32) -> bool;
    fn rs_vq_v3_rotate(v: *mut [f32; 3], m: *const u8);
    fn rs_input_os_key_is_down(key: i32) -> bool;
    fn rs_files_lf_read_line(lf: *mut u8, buf: *mut u8, n: i32) -> *mut u8;
    fn rs_files_lf_close(lf: *mut u8);
    fn rs_file_objects_LineFile_dtor(lf: *mut u8);
    fn rs_ui_gadget_get_type(g: *mut c_void) -> i32;
    fn rs_engine_misc_get_position(t: *mut c_void, time: i32, out: *mut c_void);
    fn rs_engine_misc_get_rotation(t: *mut c_void, time: i32, squad: bool, out: *mut c_void);
    fn rs_engine_misc_get_scale(t: *mut c_void, time: i32, out: *mut c_void);
    fn rs_engine_misc_seg2d_intersect(a: *const u64, b: *const u64, c: *const u64, d: *const u64) -> bool;
}
#[inline(always)]
unsafe fn rs_allocators_delete(p: *mut u8) { crate::allocators::rs_allocators_delete(p.cast()) }

/// `*out = ci->compute_bone_matrix(bone);`: the Rust writes the result itself (a matrix43 the caller owns).
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_compute_bone_matrix(ci: *mut u8, bone: i32, out: *mut c_void) {
    rs_ci_compute_bone_matrix(ci, out, bone)
}
/// `if (additive) gr_bitmap_3d(pos, angle, size, gr_mode_particle_additive); else gr_bitmap_3d(pos, angle, size, gr_mode_particle_alpha);`
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_gr_bitmap_3d(pos: *mut [f32; 3], angle: f32, size: f32, additive: i32) {
    let mode = if additive != 0 { (&raw const gr_mode_particle_additive).read() } else { (&raw const gr_mode_particle_alpha).read() };
    rs_vfx_lines_bitmap_3d(pos, angle, size, mode);
}
/// `return gr_get_point_fog_value(value, pos);` (inline, gr/unnamed_gr_3d_0x50d9b0.h):
/// `vector3 v = *pos - gr_view_pos; v.rotate(gr_view_matrix); return gr_get_fog_value(value, v.z);` and
/// `if (gr_fog_enabled && z > gr_fog_alpha_near) return (int)(float_max(0.0f, (gr_fog_alpha_far - z) * gr_fog_alpha_inv_range) * value);
/// return value;` with `float_max(a, b) = a > b ? a : b`. gr_screen: fog_enabled +0x60, alpha near +0x7c, far +0x80, inverse range +0x84.
/// The difference and the products are in double, the clamp's argument is a float (the callback's machine code: subsd, mulsd, cvtsd2ss).
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_gr_point_fog_value(value: i32, pos: *const [f32; 3]) -> i32 {
    let (p, o) = (pos.read_unaligned(), (&raw const gr_view_pos).read());
    let mut v = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    rs_vq_v3_rotate(&mut v, &raw const gr_view_matrix);
    let (z, s) = (v[2], &raw const gr_screen);
    let f = |at: usize| s.add(at).cast::<f32>().read();
    if s.add(0x60).read() == 1 && z > f(0x7c) {
        let x = ((f(0x80) as f64 - z as f64) * f(0x84) as f64) as f32;
        let m = if 0.0 > x { 0.0 } else { x };
        return crate::glue::cvtt(m as f64 * value as f64);
    }
    value
}
/// `return (int)key_is_down(key);`
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_key_is_down(key: i32) -> i32 {
    rs_input_os_key_is_down(key) as i32
}
/// `lf->close(); delete lf;`
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_linefile_close_delete(lf: *mut u8) {
    rs_files_lf_close(lf);
    if !lf.is_null() {
        rs_file_objects_LineFile_dtor(lf);
        rs_allocators_delete(lf);
    }
}
/// `return lf->read_line(buf, n) != NULL;`
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_linefile_read_line(lf: *mut u8, buf: *mut u8, n: i32) -> i32 {
    !rs_files_lf_read_line(lf, buf, n).is_null() as i32
}
/// `return string_buffer;`
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_string_buffer() -> *mut u8 {
    &raw mut string_buffer
}
/// `return ui_current_gadget && ui_current_gadget->get_type() == 6;`
#[no_mangle]
pub unsafe extern "C" fn engine_misc_cb_text_box_focused() -> i32 {
    let g = (&raw const ui_current_gadget).read();
    (!g.is_null() && rs_ui_gadget_get_type(g) == 6) as i32
}

// ---- Public names for other modules' C++: a class result comes back through memory (rcx = the result, rdx = this) --------------
/// `vector3 anim_track::get_position(int time) { vector3 v; rs_engine_misc_get_position(this, time, &v); return v; }`
#[export_name = "_ZN10anim_track12get_positionEi"]
pub unsafe extern "C" fn anim_track_get_position(out: *mut c_void, t: *mut c_void, time: i32) -> *mut c_void {
    rs_engine_misc_get_position(t, time, out);
    out
}
/// `quaternion anim_track::get_rotation(int time, bool squad) { quaternion q; rs_engine_misc_get_rotation(this, time, squad, &q); return q; }`
#[export_name = "_ZN10anim_track12get_rotationEib"]
pub unsafe extern "C" fn anim_track_get_rotation(out: *mut c_void, t: *mut c_void, time: i32, squad: bool) -> *mut c_void {
    rs_engine_misc_get_rotation(t, time, squad, out);
    out
}
/// `vector3 anim_track::get_scale(int time) { vector3 v; rs_engine_misc_get_scale(this, time, &v); return v; }`
#[export_name = "_ZN10anim_track9get_scaleEi"]
pub unsafe extern "C" fn anim_track_get_scale(out: *mut c_void, t: *mut c_void, time: i32) -> *mut c_void {
    rs_engine_misc_get_scale(t, time, out);
    out
}
/// `bool seg2d_intersect(const vector2 *a, const vector2 *b, vector2 c, vector2 d) { return rs_engine_misc_seg2d_intersect(a, b, &c, &d); }`
/// (a vector2 by value is its 8 bytes in a register)
#[export_name = "_Z15seg2d_intersectPK7vector2S1_S_S_"]
pub unsafe extern "C" fn seg2d_intersect(a: *const u64, b: *const u64, c: u64, d: u64) -> bool {
    rs_engine_misc_seg2d_intersect(a, b, &c, &d)
}

// ---- vsdk/console.cpp and vsdk/unnamed_bezier_0x558a30.cpp ----------------------------------------------------------------------
extern "C" {
    #[link_name = "vsdk_console$_ZL19command_line_cursor"]
    static mut con_command_line_cursor: *const u8;
    #[link_name = "vsdk_console$_ZL5token"]
    static mut con_token: u8;
    #[link_name = "vsdk_console$_ZL15token_write_ptr"]
    static mut con_token_write_ptr: *mut u8;
    #[link_name = "vsdk_console$_ZL10token_type"]
    static mut con_token_type: i32;
    #[link_name = "vsdk_console$_ZL10char_types"]
    static mut con_char_types: i32;
    #[link_name = "vsdk_console$_ZL12current_char"]
    static mut con_current_char: i8;
    #[link_name = "vsdk_console$_ZL15lowercase_token"]
    static mut con_lowercase_token: u8;
    #[link_name = "vsdk_console$_ZL22char_types_initialized"]
    static mut con_char_types_initialized: bool;
    static mut console_font: i32;
    static vector3_zero: [f32; 3];
}
/// `v->command_line_cursor = &command_line_cursor; v->token = token; v->token_write_ptr = &token_write_ptr; v->token_type = &token_type;
/// v->char_types = char_types; v->current_char = &current_char; v->lowercase_token = lowercase_token;
/// v->char_types_initialized = &char_types_initialized; v->console_font = &console_font;`
#[no_mangle]
pub unsafe extern "C" fn engine_misc_console_statics(v: *mut crate::engine_misc::console::ConsoleVars) {
    *v = crate::engine_misc::console::ConsoleVars {
        command_line_cursor: &raw mut con_command_line_cursor,
        token: &raw mut con_token,
        token_write_ptr: &raw mut con_token_write_ptr,
        token_type: &raw mut con_token_type,
        char_types: &raw mut con_char_types,
        current_char: &raw mut con_current_char,
        lowercase_token: &raw mut con_lowercase_token,
        char_types_initialized: &raw mut con_char_types_initialized,
        console_font: &raw mut console_font,
    };
}
