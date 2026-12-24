//! The callbacks of modern/rust_fx.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_fx`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_fx_cb_begin_emerge(Character *c) { c->ai.begin_emerge(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_begin_emerge(a0: *mut u8) {
    extern "C" { fn rs_ai_begin_emerge(a0: *mut u8); }
    rs_ai_begin_emerge(a0.wrapping_offset(0x348))
}

/// `void rs_fx_cb_root_bone_transform(Character *c, vector3 *pos, matrix *orient) { c->instance->get_bone_transform(pos, orient, c->instance->character->mesh->skin->root_bone); }`: argument 1 = *(argument 1 + 0x328); argument 4 = *(*(*(*(*(argument 1 + 0x328) + 0x40) + 0x378) + 0x8) + 0x14).
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_root_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32); }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, (((((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read().wrapping_offset(0x378)).cast::<*mut u8>().read().wrapping_offset(0x8)).cast::<*mut u8>().read().wrapping_offset(0x14)).cast::<i32>().read())
}
