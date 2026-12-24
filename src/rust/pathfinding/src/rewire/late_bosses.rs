//! The callbacks of modern/rust_late_bosses.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_late_bosses`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_late_bosses_cb_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_ori`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    extern "C" { fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8); }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `void rs_late_bosses_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_target(a0: *mut u8, a1: *mut u8); }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `int rs_late_bosses_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `bool rs_late_bosses_cb_fx_is_finished(int fx) { return fx_is_finished(fx, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_fx_is_finished(a0: i32) -> bool {
    extern "C" { fn rs_fx_fx_is_finished(a0: i32, a1: *mut u8) -> bool; }
    rs_fx_fx_is_finished(a0, core::ptr::null_mut())
}
