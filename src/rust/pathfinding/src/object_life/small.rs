//! The small rest: the quaternion constructors (vsdk/unnamed_quaternion_0x5225b0.cpp), cutscene_camera_sequence's
//! get_pos / get_orient, operator*(float, vector3) (game/combat.cpp), Color::Color (vsdk/gr.cpp) and the empty
//! function the linker folds several empty members into (game/level_script_lenele2aa.cpp).

use super::lay::*;
use super::maths;
use super::*;

extern "C" {
    fn object_life_cb_quat_normalize(q: *mut f32);
}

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
