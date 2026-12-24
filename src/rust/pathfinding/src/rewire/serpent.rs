//! The callbacks of modern/rust_serpent.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_serpent`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_sp_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_orient, inst`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    extern "C" { fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8); }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `void rs_cb_sp_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_clear_action_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_clear_action_anims(a0: *mut u8); }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `void rs_cb_sp_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_clear_state_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_clear_state_anims(a0: *mut u8); }
    rs_ci_clear_state_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `int rs_cb_sp_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `float rs_cb_sp_get_anim_length(Character *c, int anim) { return c->instance->get_anim_length(anim); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_get_anim_length(a0: *mut u8, a1: i32) -> f32 {
    extern "C" { fn rs_ci_get_anim_length(a0: *mut u8, a1: i32) -> f32; }
    rs_ci_get_anim_length((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1)
}

/// `void rs_cb_sp_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { fn rs_ci_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool); }
    rs_ci_get_set_time((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}
