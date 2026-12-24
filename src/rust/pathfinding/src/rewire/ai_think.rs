//! The callbacks of modern/rust_ai_think.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ai_think`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_at_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_clear_action_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_clear_action_anims(a0: *mut u8); }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `float rs_cb_at_distance_between_edges(Character *c, Character *o) { return c->distance_between_edges(o, false, -1); }`: argument 3 = 0; argument 4 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_distance_between_edges(a0: *mut u8, a1: *mut u8) -> f32 {
    extern "C" { fn rs_char_motion_distance_between_edges(a0: *mut u8, a1: *mut u8, a2: bool, a3: i32) -> f32; }
    rs_char_motion_distance_between_edges(a0, a1, false, -1)
}
