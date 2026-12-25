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
    #[inline(always)]
    unsafe fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) { crate::character_instance::rs_ci_get_bone_transform(a0.cast(), a1.cast(), a2.cast(), a3) }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, (((((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read().wrapping_offset(0x378)).cast::<*mut u8>().read().wrapping_offset(0x8)).cast::<*mut u8>().read().wrapping_offset(0x14)).cast::<i32>().read())
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_fx.cpp is empty under
// `retired_fx`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `void rs_fx_cb_sound_delete(int e, int ms) { sound_emitter_delete(e, ms); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_sound_delete(a0: i32, a1: i32) {
    extern "C" { fn _Z20sound_emitter_deleteii(a0: i32, a1: i32) -> i32; }
    _Z20sound_emitter_deleteii(a0, a1);
}

/// `void rs_fx_cb_resolve_hit(Character *c) { c->combat.resolve_hit(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_resolve_hit(c: *mut u8) {
    extern "C" { fn rs_combat_resolve_hit(this: *mut u8) -> bool; }
    rs_combat_resolve_hit(c.add(0x5a8));
}

/// `matrix *rs_fx_cb_camera_view_orient() { return (matrix *)&camera_view_orient; }`
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_camera_view_orient() -> *mut u8 {
    extern "C" { static mut game_camera: u8; }
    (&raw mut game_camera).wrapping_add(0x294)
}

/// `vector3 *rs_fx_cb_camera_view_pos() { return &camera_view_pos; }`
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_camera_view_pos() -> *mut u8 {
    extern "C" { static mut game_camera: u8; }
    (&raw mut game_camera).wrapping_add(0x288)
}

/// `void rs_fx_cb_deinit(obj *o) { o->deinit(); }`
/// Table slot 0 (obj::deinit).
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_deinit(o: *mut u8) {
    let vt = *(o as *const *const unsafe extern "C" fn(*mut u8));
    (*vt)(o)
}

/// `void rs_fx_cb_link_hook(effect_object *fx, Character *c) { fx_link_hook(fx, c); }`
/// fx_link_hook is empty in the original too (folded into empty_function, 0x4f13e0).
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_link_hook(_fx: *mut u8, _c: *mut u8) {}

/// `void rs_fx_cb_matrix_angles(matrix *m, float p, float b, float h) { *m = matrix(p, b, h); }`
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_matrix_angles(m: *mut [f32; 9], p: f32, b: f32, h: f32) {
    extern "C" { fn rs_object_life_matrix_ctor_angles(m: *mut u8, p: f32, b: f32, h: f32); }
    let mut t = [0f32; 9];
    rs_object_life_matrix_ctor_angles(&raw mut t as *mut u8, p, b, h);
    *m = t;
}

/// `void rs_fx_cb_matrix_multiply(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }`
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_matrix_multiply(out: *mut [f32; 9], a: *const [f32; 9], b: *const [f32; 9]) {
    extern "C" { fn rs_matrix_mul(s: *const [f32; 9], m: *const [f32; 9], out: *mut [f32; 9]); }
    let mut t = [0f32; 9];
    rs_matrix_mul(a, b, &mut t);
    *out = t;
}

/// `bool rs_fx_cb_seg2d_intersect(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d) { return seg2d_intersect(a, b, *c, *d); }`
/// The C++ copies c and d for the by-value parameters; the Rust takes pointers and only reads them.
#[no_mangle]
pub unsafe extern "C" fn rs_fx_cb_seg2d_intersect(a: *const u8, b: *const u8, c: *const u8, d: *const u8) -> bool {
    extern "C" { fn rs_engine_misc_seg2d_intersect(a: *const u8, b: *const u8, c: *const u8, d: *const u8) -> bool; }
    rs_engine_misc_seg2d_intersect(a, b, c, d)
}
