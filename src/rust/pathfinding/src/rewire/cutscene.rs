//! The callbacks of modern/rust_cutscene.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_cutscene`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cutscene_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `bool rs_cutscene_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void rs_cutscene_cb_camera_clear_transform() { game_camera.set_sequence_transform(NULL, NULL); }`: argument 1 = &game_camera; argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_camera_clear_transform() {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_sequence_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8); }
    rs_camera_set_sequence_transform(&raw mut game_camera, core::ptr::null_mut(), core::ptr::null_mut())
}

/// `void rs_cutscene_cb_camera_end_sequence(bool restore) { game_camera.end_sequence(restore); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_camera_end_sequence(a0: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_end_sequence(a0: *mut u8, a1: bool); }
    rs_camera_end_sequence(&raw mut game_camera, a0)
}

/// `void rs_cutscene_cb_camera_start_sequence(cutscene_camera_sequence *seq) { game_camera.start_sequence(seq); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_camera_start_sequence(a0: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_start_sequence(a0: *mut u8, a1: *mut u8); }
    rs_camera_start_sequence(&raw mut game_camera, a0)
}

/// `int rs_cutscene_cb_fx_add_effect_zero(const char *name) { return fx_add_effect(name, &vector3_zero, &identity_matrix, 0); }`: argument 2 = &vector3_zero; argument 3 = &identity_matrix; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_fx_add_effect_zero(a0: *mut u8) -> i32 {
    extern "C" { static mut vector3_zero: u8; static mut identity_matrix: u8; fn rs_fx_fx_add_effect(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_fx_fx_add_effect(a0, &raw mut vector3_zero, &raw mut identity_matrix, false)
}

/// `void rs_cutscene_cb_goals_mark_keep(Character *c) { c->ai.goals_mark_keep(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_goals_mark_keep(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_goals_mark_keep(a0: *mut u8); }
    rs_goals_doors_goals_mark_keep(a0.wrapping_offset(0x348))
}

/// `void *rs_cutscene_cb_pool_alloc(int size) { return cutscene_alloc_pool.Alloc(size); }`: argument 1 = &cutscene_alloc_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_pool_alloc(a0: i32) -> *mut u8 {
    extern "C" { static mut cutscene_alloc_pool: u8; fn rs_allocators_NoRlsAllocPool_Alloc(a0: *mut u8, a1: i32) -> *mut u8; }
    rs_allocators_NoRlsAllocPool_Alloc(&raw mut cutscene_alloc_pool, a0)
}

/// `void rs_cutscene_cb_vfx_preload(const char *name) { vfx_preload(name, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cutscene_cb_vfx_preload(a0: *mut u8) {
    extern "C" { fn rs_effect_mem_vfx_preload(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_effect_mem_vfx_preload(a0, core::ptr::null_mut());
}
