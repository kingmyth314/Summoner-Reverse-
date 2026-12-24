//! The callbacks of modern/rust_camera.cpp as Rust functions of the same symbols (round 15 stage 2, 2026-12-23). Compiled only with
//! `retired_camera`, under which the whole C++ file is empty. The comment over each is its C++ line.

/// `int rs_cb_camera_char_ai_target(Character *c) { return c->ai.target; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_char_ai_target(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x3b0) as *const u32).read() as i64) as i32
}

/// `float rs_cb_camera_char_forward_speed(Character *c) { return c->forward_speed; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_char_forward_speed(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x6fc) as *const f32).read()
}

/// `int rs_cb_camera_char_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `Character *rs_cb_camera_live_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `Character *rs_cb_camera_living_list() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_living_list() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `float rs_cb_camera_obj_bound_radius(obj *o) { return o->bound_radius; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_obj_bound_radius(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x98) as *const f32).read()
}

/// `const vector3 *rs_cb_camera_obj_centre_offset(obj *o) { return &o->centre_offset; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_obj_centre_offset(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x34) as *mut u8
}

/// `const matrix3 *rs_cb_camera_obj_orient(obj *o) { return &o->orient; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_obj_orient(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x48) as *mut u8
}

/// `const vector3 *rs_cb_camera_obj_pos(obj *o) { return &o->pos; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_obj_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x1c) as *mut u8
}

/// `float rs_cb_camera_shot_fov(cutscene_camera_sequence *s) { return s->fov; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_shot_fov(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0xc) as *const f32).read()
}

/// `void rs_cb_camera_matrix_mul(matrix3 *out, const matrix3 *a, const matrix3 *b) { *out = *a * *b; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_matrix_mul(out: *mut [f32; 9], a: *const [f32; 9], b: *const [f32; 9]) {
    extern "C" { fn rs_matrix_mul(s: *const [f32; 9], m: *const [f32; 9], out: *mut [f32; 9]); }
    let mut t = [0f32; 9];
    rs_matrix_mul(a, b, &mut t);
    *out = t;
}

/// `void rs_cb_camera_seq_delete(camera_sequence *s) { delete s; }`
/// The virtual destructor that also frees (table slot 1: +0x08), as `delete` of a polymorphic object.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_seq_delete(s: *mut u8) {
    if !s.is_null() {
        let vt = *(s as *const *const unsafe extern "C" fn(*mut u8));
        (*vt.add(1))(s)
    }
}

/// `matrix3 *rs_cb_camera_seq_get_orient(camera_sequence *s) { return s->get_orient(); }`
/// Table slot 3 (+0x18).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_seq_get_orient(s: *mut u8) -> *const u8 {
    let vt = *(s as *const *const unsafe extern "C" fn(*mut u8) -> *const u8);
    (*vt.add(3))(s)
}

/// `vector3 *rs_cb_camera_seq_get_pos(camera_sequence *s) { return s->get_pos(); }`
/// Table slot 2 (+0x10).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_camera_seq_get_pos(s: *mut u8) -> *const u8 {
    let vt = *(s as *const *const unsafe extern "C" fn(*mut u8) -> *const u8);
    (*vt.add(2))(s)
}

/// The two statics of camera::frame (last_pos, last_target_pos), which the glue held as `vector3 rs_camera_last_pos, rs_camera_last_target_pos;`.
#[no_mangle]
pub static mut rs_camera_last_pos: [f32; 3] = [0.0; 3];
#[no_mangle]
pub static mut rs_camera_last_target_pos: [f32; 3] = [0.0; 3];
