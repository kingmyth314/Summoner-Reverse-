//! The callbacks of modern/rust_vfx.cpp that do work of their own, as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only
//! with `retired_vfx`, under which the whole glue file is empty. The C++ line stands above each body.
use core::ffi::{c_char, c_int, c_void};
use core::mem::MaybeUninit;

type V3 = [f32; 3];
type Q4 = [f32; 4];
type M3 = [f32; 9];
type M43 = [f32; 12];
type CQ = [f32; 4];

/// `*out = f(..)` as the C++ has it: the result goes through a temporary.
#[inline(always)]
unsafe fn through<T>(out: *mut T, body: impl FnOnce(*mut T)) {
    let mut t = MaybeUninit::<T>::uninit();
    body(t.as_mut_ptr());
    out.cast::<MaybeUninit<T>>().write(t);
}

// strings

/// `int vfx_cb_strnicmp_vis(const char *s) { return _strnicmp(s, "$vis", 4); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_strnicmp_vis(s: *const c_char) -> i32 {
    extern "C" { fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int; }
    _strnicmp(s, c"$vis".as_ptr(), 4)
}
/// `int vfx_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> c_int; }
    _stricmp(a, b)
}
/// `int vfx_cb_strcmp(const char *a, const char *b) { return strcmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_strcmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn strcmp(a: *const c_char, b: *const c_char) -> c_int; }
    strcmp(a, b)
}
/// `void vfx_cb_strcpy(char *d, const char *s) { strcpy(d, s); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_strcpy(d: *mut c_char, s: *const c_char) {
    extern "C" { fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char; }
    strcpy(d, s);
}
/// `void vfx_cb_print_failed_tag(const char *name) { if (!vfx_quiet) printf(">>> FAILED TO GET TAG %s\n", name); }` (vfx_quiet: the check build's)
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_print_failed_tag(name: *const c_char) {
    crate::glue::cfmt::printf!(c">>> FAILED TO GET TAG %s\n".as_ptr(), name);
}

// maths

/// `void vfx_cb_v_rotate(vector3 *v, const matrix *m) { v->rotate(*m); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_v_rotate(v: *mut V3, m: *const M3) {
    v3_rotate(v, m)
}
extern "C" { #[link_name = "rs_vq_v3_rotate"] fn v3_rotate(v: *mut V3, m: *const M3); }
/// `void vfx_cb_q_from_matrix_ptr(quaternion *q, const matrix *m) { *q = quaternion(m); }`
/// (the constructor sets all four on every path; the temporary's old bytes, which the Rust constructor copies first, are zero here)
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_q_from_matrix_ptr(q: *mut Q4, m: *const M3) {
    extern "C" { fn rs_object_life_quat_from_matrix_ptr(q: *mut Q4, m: *const M3); }
    let mut t: Q4 = [0.0; 4];
    rs_object_life_quat_from_matrix_ptr(&mut t, m);
    *q = t;
}
/// `void vfx_cb_q_from_matrix_ref(quaternion *q, const matrix *m) { quaternion r(*m); *q = r; }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_q_from_matrix_ref(q: *mut Q4, m: *const M3) {
    extern "C" { fn rs_object_life_quat_from_matrix_ref(q: *mut Q4, m: *const M3); }
    let mut t: Q4 = [0.0; 4];
    rs_object_life_quat_from_matrix_ref(&mut t, m);
    *q = t;
}
/// `void vfx_cb_m43_bone(void *ci, int tag, matrix43 *out) { *out = ((character_instance *)ci)->compute_bone_matrix(tag); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_m43_bone(ci: *mut c_void, tag: i32, out: *mut M43) {
    extern "C" { fn rs_ci_compute_bone_matrix(ci: *mut c_void, out: *mut M43, b: i32); }
    through(out, |t| rs_ci_compute_bone_matrix(ci, t, tag))
}
/// `void vfx_cb_m43_from_pos_rot(matrix43 *out, const vector3 *pos, const matrix *rot) { matrix43 w(*pos, *rot); *out = w; }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_m43_from_pos_rot(out: *mut M43, pos: *const V3, rot: *const M3) {
    extern "C" { fn rs_object_life_matrix43_ctor_pos_rot(m: *mut M43, pos: *const V3, rot: *const M3); }
    through(out, |t| rs_object_life_matrix43_ctor_pos_rot(t, pos, rot))
}
/// `float vfx_cb_perlin_noise3(const vector3 *v) { return perlin_noise3(*v); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_perlin_noise3(v: *const V3) -> f32 {
    extern "C" { fn rs_engine_misc_perlin_noise3(vec: *const V3) -> f32; }
    let copy = *v;
    rs_engine_misc_perlin_noise3(&copy)
}
/// `double vfx_cb_exp(double x) { return exp(x); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_exp(x: f64) -> f64 {
    extern "C" { fn exp(x: f64) -> f64; }
    exp(x)
}

// the key channels and tracks

/// `void vfx_cb_vec_ch_eval(void *c, int frame, vector3 *out) { *out = ((vfx_vec_channel *)c)->eval(frame); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_vec_ch_eval(c: *mut c_void, frame: i32, out: *mut V3) {
    extern "C" { fn rs_vfx_lines_vec_eval(c: *mut c_void, frame: i32, out: *mut V3); }
    through(out, |t| rs_vfx_lines_vec_eval(c, frame, t))
}
/// `void vfx_cb_quat_ch_eval(void *c, int frame, cquat *out) { *out = ((vfx_quat_channel *)c)->eval(frame); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_quat_ch_eval(c: *mut c_void, frame: i32, out: *mut CQ) {
    extern "C" { fn rs_vfx_lines_quat_eval(c: *mut c_void, frame: i32, out: *mut CQ); }
    through(out, |t| rs_vfx_lines_quat_eval(c, frame, t))
}
/// `int vfx_cb_track_num_keys(void *t, int which) { anim_track *a = (anim_track *)t; return which == 0 ? a->num_pos_keys : which == 1 ? a->num_rot_keys : a->num_scale_keys; }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_track_num_keys(track: *const u16, which: i32) -> i32 {
    let field = match which { 0 => 0, 1 => 1, _ => 2 };
    *track.add(field) as i32
}
/// `void vfx_cb_track_get_position(void *t, int time, vector3 *out) { *out = ((anim_track *)t)->get_position(time); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_track_get_position(track: *mut c_void, time: i32, out: *mut V3) {
    extern "C" { fn rs_engine_misc_get_position(t: *mut c_void, time: i32, out: *mut V3); }
    through(out, |t| rs_engine_misc_get_position(track, time, t))
}
/// `void vfx_cb_track_get_rotation(void *t, int time, quaternion *out) { *out = ((anim_track *)t)->get_rotation(time, false); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_track_get_rotation(track: *mut c_void, time: i32, out: *mut Q4) {
    extern "C" { fn rs_engine_misc_get_rotation(t: *mut c_void, time: i32, squad: bool, out: *mut Q4); }
    through(out, |t| rs_engine_misc_get_rotation(track, time, false, t))
}
/// `void vfx_cb_track_get_scale(void *t, int time, vector3 *out) { *out = ((anim_track *)t)->get_scale(time); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_track_get_scale(track: *mut c_void, time: i32, out: *mut V3) {
    extern "C" { fn rs_engine_misc_get_scale(t: *mut c_void, time: i32, out: *mut V3); }
    through(out, |t| rs_engine_misc_get_scale(track, time, t))
}

// drawing

/// `unsigned vfx_cb_mode(int which) { switch (which) { case 0: return (unsigned)gr_mode_particle_additive.value; case 1: .. particle_alpha; case 2: .. vfx_flat_additive;
/// case 3: .. vfx_flat_alpha; case 4: .. level_alpha_add; case 5: .. mesh_alpha; default: .. vfx_mesh_opaque; } }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_mode(which: i32) -> u32 {
    extern "C" {
        static gr_mode_particle_additive: u32;
        static gr_mode_particle_alpha: u32;
        static gr_mode_vfx_flat_additive: u32;
        static gr_mode_vfx_flat_alpha: u32;
        static gr_mode_level_alpha_add: u32;
        static gr_mode_mesh_alpha: u32;
        static gr_mode_vfx_mesh_opaque: u32;
    }
    match which {
        0 => gr_mode_particle_additive,
        1 => gr_mode_particle_alpha,
        2 => gr_mode_vfx_flat_additive,
        3 => gr_mode_vfx_flat_alpha,
        4 => gr_mode_level_alpha_add,
        5 => gr_mode_mesh_alpha,
        _ => gr_mode_vfx_mesh_opaque,
    }
}
/// `void vfx_cb_gr_bitmap_3d(vector3 *pos, float angle, float size, unsigned mode) { gr_bitmap_3d(pos, angle, size, vfx_mode(mode)); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_gr_bitmap_3d(a0: *mut u8, a1: f32, a2: f32, a3: i32) {
    extern "C" { fn rs_vfx_lines_bitmap_3d(a0: *mut u8, a1: f32, a2: f32, a3: i32) -> bool; }
    rs_vfx_lines_bitmap_3d(a0, a1, a2, a3);
}
/// `void vfx_cb_gr_bitmap_3d_oriented(..) { gr_bitmap_3d_oriented(pos, angle, w, h, vfx_mode(mode)); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_gr_bitmap_3d_oriented(a0: *mut u8, a1: f32, a2: f32, a3: f32, a4: i32) {
    extern "C" { fn rs_vfx_lines_bitmap_3d_oriented(a0: *mut u8, a1: f32, a2: f32, a3: f32, a4: i32) -> bool; }
    rs_vfx_lines_bitmap_3d_oriented(a0, a1, a2, a3, a4);
}
/// `void vfx_cb_gr_line_quad_3d(..) { gr_line_quad_3d(p0, p1, w, vfx_mode(mode)); }`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_gr_line_quad_3d(a0: *mut u8, a1: *mut u8, a2: f32, a3: i32) {
    extern "C" { fn rs_vfx_lines_line_quad_3d(a0: *mut u8, a1: *mut u8, a2: f32, a3: i32) -> bool; }
    rs_vfx_lines_line_quad_3d(a0, a1, a2, a3);
}
/// `int vfx_cb_gr_get_fog_value(int a, float z) { return gr_get_fog_value(a, z); }`, inline in gr_3d.h:
/// `if (gr_screen.fog_enabled == 1 && z > gr_fog_alpha_near) { float f = (float)(((double)far - z) * inv_range); value = (int)(value * max(0, f)) }`.
/// The operations and widths are the machine code's: the difference and the product in double, rounded to float, the maximum in float.
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_gr_get_fog_value(a: i32, z: f32) -> i32 {
    extern "C" { static mut gr_screen: u8; }
    let screen = &raw const gr_screen;
    let field = |offset: usize| unsafe { screen.add(offset).cast::<f32>().read() };
    if screen.add(0x60).read() == 1 && z > field(0x7c) {
        let f = ((field(0x80) as f64 - z as f64) * field(0x84) as f64) as f32;
        let f = if 0.0 > f { 0.0 } else { f };
        return crate::glue::cvtt(a as f64 * f as f64);
    }
    a
}
/// `int vfx_cb_gr_get_point_fog_value(int a, const vector3 *p) { return gr_get_point_fog_value(a, p); }`, inline:
/// `vector3 v = *p - gr_view_pos; v.rotate(gr_view_matrix); return gr_get_fog_value(a, v.z);`
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_gr_get_point_fog_value(a: i32, p: *const V3) -> i32 {
    extern "C" {
        static mut gr_view_pos: V3;
        static mut gr_view_matrix: M3;
    }
    let p = *p;
    let eye = gr_view_pos;
    let mut v = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
    v3_rotate(&mut v, &raw const gr_view_matrix);
    vfx_cb_gr_get_fog_value(a, v[2])
}
/// ```text
/// void vfx_cb_gr_flat_triangle(const vector3 *va, const vector3 *vb, const vector3 *vc, const ubyte *rgb, ubyte a, unsigned mode) {
///     gr_vertex v0, v1, v2;
///     gr_rotate_vertex(&v0, va); gr_rotate_vertex(&v1, vb); gr_rotate_vertex(&v2, vc);
///     gr_project_vertex(&v0); gr_project_vertex(&v1); gr_project_vertex(&v2);
///     gr_vertex *verts[3] = { &v0, &v1, &v2 };
///     for (int i = 0; i < 3; i++) { vt->_unk1a = 0xc; if (i == 2) r, g, b = 0; else r, g, b = rgb[0..2]; vt->a = a; }
///     gr_poly(3, verts, vfx_mode(mode), 0, 0);
/// }
/// ```
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_gr_flat_triangle(va: *const V3, vb: *const V3, vc: *const V3, rgb: *const u8, a: u8, mode: u32) {
    #[repr(C, align(16))]
    struct Vertex(MaybeUninit<[u8; 0x30]>);
    extern "C" {
        fn rs_vfx_lines_poly(n: i32, verts: *const *mut Vertex, mode: u32, fixed_depth: bool, depth: f32) -> bool;
    }
    #[inline(always)]
    unsafe fn rs_gr3d_rotate_vertex(out: *mut Vertex, p: *const V3) -> u8 { crate::gr3d::rs_gr3d_rotate_vertex(out.cast(), p.cast()) }
    #[inline(always)]
    unsafe fn rs_gr3d_project_vertex(v: *mut Vertex) -> u8 { crate::gr3d::rs_gr3d_project_vertex(v.cast()) }
    let mut v = [const { Vertex(MaybeUninit::uninit()) }; 3];
    let p = v.as_mut_ptr();
    let verts = [p, p.add(1), p.add(2)];
    rs_gr3d_rotate_vertex(verts[0], va);
    rs_gr3d_rotate_vertex(verts[1], vb);
    rs_gr3d_rotate_vertex(verts[2], vc);
    rs_gr3d_project_vertex(verts[0]);
    rs_gr3d_project_vertex(verts[1]);
    rs_gr3d_project_vertex(verts[2]);
    for (i, vt) in verts.iter().enumerate() {
        let vt = vt.cast::<u8>();
        vt.add(0x1a).write(0xc);
        for c in 0..3 {
            vt.add(0x2c + c).write(if i == 2 { 0 } else { *rgb.add(c) });
        }
        vt.add(0x2f).write(a);
    }
    rs_vfx_lines_poly(3, verts.as_ptr(), mode, false, 0.0);
}

// the console (cmd_dump_mesh_frames)

/// ```text
/// int vfx_cb_dump_mesh_frames_command(int which) {
///     switch (which) {
///     case 0: return calling_a_command_function;
///     case 1: process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); return (int)arg_type;
///     case 2: return doing_help_for_comand;
///     case 3: sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n", "dump_mesh_frames", "Dump_mesh_frames");
///             print_to_console(string_buffer, 0); return 0;
///     case 4: return checking_status_for_command;
///     default: sprintf(string_buffer, "%s is %s\n", "dump_mesh_frames", Dump_mesh_frames ? "TRUE" : "FALSE"); print_to_console(string_buffer, 0); return 0;
///     }
/// }
/// ```
/// process_command can jump out of the command (the console's error jump), so nothing here needs a destructor.
#[no_mangle]
pub unsafe extern "C" fn vfx_cb_dump_mesh_frames_command(which: i32) -> i32 {
    extern "C" {
        static calling_a_command_function: i32;
        static doing_help_for_comand: i32;
        static checking_status_for_command: i32;
        static arg_type: u32;
        static Dump_mesh_frames: u8;
        static mut string_buffer: [c_char; 0];
        #[link_name = "rs_console_saves_process_command"] fn process_command(mask: c_int);
    }
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(text: *const c_char, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast(), flags) }
    let buffer: *mut c_char = (&raw mut string_buffer).cast();
    match which {
        0 => return calling_a_command_function,
        1 => {
            process_command(0x40 | 0x80 | 0x01);
            return arg_type as i32;
        }
        2 => return doing_help_for_comand,
        3 => {
            crate::glue::cfmt::sprintf!(buffer, c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(),
                c"dump_mesh_frames".as_ptr(), c"Dump_mesh_frames".as_ptr());
        }
        4 => return checking_status_for_command,
        _ => {
            crate::glue::cfmt::sprintf!(buffer, c"%s is %s\n".as_ptr(), c"dump_mesh_frames".as_ptr(),
                if Dump_mesh_frames != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() });
        }
    }
    rs_engine_misc_print_to_console(buffer, 0);
    0
}
