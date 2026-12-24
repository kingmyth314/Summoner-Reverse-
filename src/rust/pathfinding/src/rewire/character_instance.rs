//! The callbacks of modern/rust_character_instance.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_character_instance`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt::{printf, sprintf};

/// `void rs_cb_ci_page_in(int bm) { gr_page_in(bm, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_page_in(a0: i32) {
    extern "C" { fn rs_gr2d_page_in(a0: i32, a1: i32); }
    rs_gr2d_page_in(a0, 0)
}

/// `void rs_cb_ci_progress() { progress_update(0); }`: argument 1 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_progress() {
    extern "C" { fn rs_ui_gadget_progress_update(a0: i32) -> bool; }
    rs_ui_gadget_progress_update(0);
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_character_instance.cpp is empty under
// `retired_character_instance`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `void rs_cb_ci_delete_bone_cache(ci_bone_matrix *p) { delete p; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_delete_bone_cache(p: *mut u8) { delete(p) }

/// `void rs_cb_ci_delete_floats(float *p) { delete p; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_delete_floats(p: *mut u8) { delete(p) }

/// `void rs_cb_ci_delete_ints(int *p) { delete p; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_delete_ints(p: *mut u8) { delete(p) }

/// `void rs_cb_ci_delete_m43(matrix43 *p) { delete p; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_delete_m43(p: *mut u8) { delete(p) }

/// `void rs_cb_ci_m43_inverse(const matrix43 *m) { matrix43 r = m->inverse(); // dropped, as in get_bone_bind_inverse (void)r; }`
/// The result is dropped and matrix43::inverse writes nothing else: no call.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_m43_inverse(_m: *const u8) {}

/// `void rs_cb_ci_m43_mul(matrix43 *out, const matrix43 *a, const matrix43 *b) { *out = *a * *b; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_m43_mul(out: *mut [f32; 12], a: *const [f32; 12], b: *const [f32; 12]) {
    extern "C" { fn rs_matrix43_mul(s: *const [f32; 12], b: *const [f32; 12], out: *mut [f32; 12]); }
    let mut t = [0f32; 12];
    rs_matrix43_mul(a, b, &mut t);
    *out = t;
}

/// `void rs_cb_ci_mat_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_mat_mul(out: *mut [f32; 9], a: *const [f32; 9], b: *const [f32; 9]) {
    extern "C" { fn rs_matrix_mul(s: *const [f32; 9], m: *const [f32; 9], out: *mut [f32; 9]); }
    let mut t = [0f32; 9];
    rs_matrix_mul(a, b, &mut t);
    *out = t;
}

/// `void rs_cb_ci_mem_indent() { mem_report_indent(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_mem_indent() { super::skeleton::mem_report_indent() }

/// `int rs_cb_ci_mem_is_verbose() { return mem_report_is_verbose(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_mem_is_verbose() -> i32 {
    extern "C" { static mut mem_report_verbose: i32; }
    mem_report_verbose
}

/// `void rs_cb_ci_mem_line_empty(const char *label) { mem_report_line(label, ""); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_mem_line_empty(label: *const c_char) { super::skeleton::mem_report_line(label, c"".as_ptr()) }

/// `void rs_cb_ci_mem_line_int(const char *label, int value) { mem_report_line(label, "%d", value); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_mem_line_int(label: *const c_char, value: i32) {
    let mut t = [0 as c_char; 16];
    sprintf!(t.as_mut_ptr(), c"%d".as_ptr(), value);
    super::skeleton::mem_report_line(label, t.as_ptr())
}

/// `void rs_cb_ci_mem_unindent() { mem_report_unindent(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_mem_unindent() { super::skeleton::mem_report_unindent() }

/// `ci_bone_matrix *rs_cb_ci_new_bone_cache(int n) { return new ci_bone_matrix[n]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_new_bone_cache(n: i32) -> *mut u8 { new_array(n, 0x34) }

/// `float *rs_cb_ci_new_floats(int n) { return new float[n]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_new_floats(n: i32) -> *mut u8 { new_array(n, 4) }

/// `int *rs_cb_ci_new_ints(int n) { return new int[n]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_new_ints(n: i32) -> *mut u8 { new_array(n, 4) }

/// `matrix43 *rs_cb_ci_new_m43(int n) { return new matrix43[n]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_new_m43(n: i32) -> *mut u8 { new_array(n, 0x30) }

/// `void rs_cb_ci_null_anim(const ca_character *ch, int i) { sprintf(string_buffer, "Character has NULL anim: %s (%d)\n", ch->name, i); VSDK_ERROR("D:\\projects\\Summoner\\pccode\\vsdk\\ca\\character_instance.cpp", 1435, string_buffer); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_null_anim(ch: *const c_char, i: i32) {
    extern "C" { static mut string_buffer: c_char; fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    sprintf!(&raw mut string_buffer, c"Character has NULL anim: %s (%d)\n".as_ptr(), ch, i);
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\vsdk\\ca\\character_instance.cpp".as_ptr(), 1435, &raw const string_buffer)
    }
}

/// `void rs_cb_ci_print_bad_bone(const ca_character *ch) { printf("CHAR INST : %s\n", ch->name); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_print_bad_bone(ch: *const c_char) {
    printf!(c"CHAR INST : %s\n".as_ptr(), ch);
}

/// `void rs_cb_ci_skel_root_velocity(skeleton *s, vector3 *out) { *out = s->get_root_velocity(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_skel_root_velocity(s: *mut u8, out: *mut [f32; 3]) {
    extern "C" { fn rs_skeleton_get_root_velocity(s: *mut u8, out: *mut [f32; 3]); }
    let mut t = [0f32; 3];
    rs_skeleton_get_root_velocity(s, &mut t);
    *out = t;
}

/// `void rs_cb_ci_track_position(anim_track *t, int time, vector3 *out) { *out = t->get_position(time); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_track_position(track: *mut u8, time: i32, out: *mut [f32; 3]) {
    extern "C" { fn rs_engine_misc_get_position(t: *mut u8, time: i32, out: *mut [f32; 3]); }
    let mut t = [0f32; 3];
    rs_engine_misc_get_position(track, time, &mut t);
    *out = t;
}

/// `void rs_cb_ci_track_rotation(anim_track *t, int time, quaternion *out) { *out = t->get_rotation(time, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_track_rotation(track: *mut u8, time: i32, out: *mut [f32; 4]) {
    extern "C" { fn rs_engine_misc_get_rotation(t: *mut u8, time: i32, squad: bool, out: *mut [f32; 4]); }
    let mut t = [0f32; 4];
    rs_engine_misc_get_rotation(track, time, false, &mut t);
    *out = t;
}

use super::skeleton::{delete, new_array};

/// `vector3 character_instance::sum_root_velocity()`: the C++ forwarder's symbol for other units' C++ (result pointer first, returned).
#[no_mangle]
pub unsafe extern "C" fn _ZN18character_instance17sum_root_velocityEv(out: *mut u8, ci: *mut u8) -> *mut u8 {
    extern "C" { fn rs_ci_sum_root_velocity(ci: *mut u8, out: *mut u8); }
    rs_ci_sum_root_velocity(ci, out);
    out
}

/// `matrix43 character_instance::compute_bone_matrix(int bone)`: as above.
#[no_mangle]
pub unsafe extern "C" fn _ZN18character_instance19compute_bone_matrixEi(out: *mut u8, ci: *mut u8, bone: i32) -> *mut u8 {
    extern "C" { fn rs_ci_compute_bone_matrix(ci: *mut u8, out: *mut u8, b: i32); }
    rs_ci_compute_bone_matrix(ci, out, bone);
    out
}
