//! The callbacks of modern/rust_ai_move.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ai_move`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_am_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_clear_action_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_clear_action_anims(a0: *mut u8); }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `float rs_cb_am_fx_time_left(effect_object *fx) { return fx->instance->get_time_left(); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_fx_time_left(a0: *mut u8) -> f32 {
    extern "C" { fn rs_vfx_get_time_left(a0: *mut u8) -> f32; }
    rs_vfx_get_time_left((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read())
}

/// `void rs_cb_am_get_root_velocity(Character *c) { c->instance->get_root_velocity(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_get_root_velocity(a0: *mut u8) {
    extern "C" { fn rs_ci_get_root_velocity(a0: *mut u8) -> *mut u8; }
    rs_ci_get_root_velocity((a0.wrapping_offset(0x328)).cast::<*mut u8>().read());
}

/// `void rs_cb_am_orthogonalize(Character *c) { c->orient.orthogonalize(); }`: argument 1 = argument 1 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_orthogonalize(a0: *mut u8) {
    extern "C" { fn rs_matrix_orthogonalize(a0: *mut u8); }
    rs_matrix_orthogonalize(a0.wrapping_offset(0x48))
}

/// `void rs_cb_am_set_anim_speed(Character *c, int anim, float scale) { c->instance->set_anim_speed(anim, scale); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_set_anim_speed(a0: *mut u8, a1: i32, a2: f32) {
    extern "C" { fn rs_ci_set_anim_speed(a0: *mut u8, a1: i32, a2: f32); }
    rs_ci_set_anim_speed((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}
