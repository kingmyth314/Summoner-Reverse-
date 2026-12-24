//! The callbacks of modern/rust_char_motion.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_char_motion`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `bool char_motion_cb_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `bool char_motion_cb_cull_sphere(const vector3 *pos, float radius) { return gr_cull_sphere(pos, radius, 0); }`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_cull_sphere(a0: *mut u8, a1: f32) -> bool {
    extern "C" { fn rs_gr3d_cull_sphere(a0: *mut u8, a1: f32, a2: bool) -> bool; }
    rs_gr3d_cull_sphere(a0, a1, false)
}

/// `float char_motion_cb_effect_time_left(obj *fx) { return ((effect_object *)fx)->instance->get_time_left(); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_effect_time_left(a0: *mut u8) -> f32 {
    extern "C" { fn rs_vfx_get_time_left(a0: *mut u8) -> f32; }
    rs_vfx_get_time_left((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read())
}

/// `move_info *char_motion_cb_find_move(char_info *info, int category, int id) { return charinfo_find_move(info, category, id, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_find_move(a0: *mut u8, a1: i32, a2: i32) -> *mut u8 {
    extern "C" { fn rs_characterinfo_charinfo_find_move(a0: *mut u8, a1: i32, a2: i32, a3: bool) -> *mut u8; }
    rs_characterinfo_charinfo_find_move(a0, a1, a2, true)
}

/// `move_info *char_motion_cb_find_move_alt(char_info *info, int category, int id) { return charinfo_find_move_alt(info, category, id, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_find_move_alt(a0: *mut u8, a1: i32, a2: i32) -> *mut u8 {
    extern "C" { fn rs_characterinfo_charinfo_find_move_alt(a0: *mut u8, a1: i32, a2: i32, a3: bool) -> *mut u8; }
    rs_characterinfo_charinfo_find_move_alt(a0, a1, a2, true)
}

/// `int char_motion_cb_fx_add(const char *effect, const vector3 *pos, const matrix *orient) { return fx_add_effect(effect, pos, orient, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_fx_add(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32 {
    extern "C" { fn rs_fx_fx_add_effect(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_fx_fx_add_effect(a0, a1, a2, true)
}

/// `bool char_motion_cb_fx_is_finished(int fx) { return fx_is_finished(fx, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_fx_is_finished(a0: i32) -> bool {
    extern "C" { fn rs_fx_fx_is_finished(a0: i32, a1: *mut u8) -> bool; }
    rs_fx_fx_is_finished(a0, core::ptr::null_mut())
}

/// `void char_motion_cb_process(character_instance *i, float dt) { i->process(dt, false, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_process(a0: *mut u8, a1: f32) {
    extern "C" { fn rs_ci_process(a0: *mut u8, a1: f32, a2: bool, a3: i32); }
    rs_ci_process(a0, a1, false, 0)
}

/// `void char_motion_cb_raycast(int index, lobj_ray *ray, lobj_hit *hit) { lobj_raycast(index, ray, hit, true); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_raycast(a0: i32, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_game_misc_lobj_raycast(a0: i32, a1: *mut u8, a2: *mut u8, a3: bool); }
    rs_game_misc_lobj_raycast(a0, a1, a2, true)
}
