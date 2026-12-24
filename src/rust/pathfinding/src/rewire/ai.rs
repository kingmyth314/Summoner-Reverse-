//! The callbacks of modern/rust_ai.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ai`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_ai_get_bounding_sphere(Character *c, vector3 *centre, float *radius) { c->instance->get_bounding_sphere(centre, radius); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_get_bounding_sphere(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_ci_get_bounding_sphere(a0: *mut u8, a1: *mut u8, a2: *mut u8); }
    rs_ci_get_bounding_sphere((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}

/// `void rs_cb_ai_hud_knocked_down() { hud_show_message(XSTR("Knocked Down!", 6)); }`: argument 1 = *(&localize_strings + 0x30).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_hud_knocked_down() {
    extern "C" { static mut localize_strings: u8; fn rs_ui_core_hud_show_message(a0: *mut u8); }
    rs_ui_core_hud_show_message(((&raw mut localize_strings).wrapping_offset(0x30)).cast::<*mut u8>().read())
}

/// `void rs_cb_ai_unrotate(vector3 *v, Character *c) { v->unrotate(c->orient); }`: argument 2 = argument 2 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_unrotate(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_vq_v3_unrotate(a0: *mut u8, a1: *mut u8); }
    rs_vq_v3_unrotate(a0, a1.wrapping_offset(0x48))
}
