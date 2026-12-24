//! The callbacks of modern/rust_pyrul_machival.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_pyrul_machival`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void pyrul_machival_cb_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_ori`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    extern "C" { fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8); }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `int pyrul_machival_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}
