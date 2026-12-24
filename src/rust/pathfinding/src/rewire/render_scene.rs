//! The callbacks of modern/rust_render_scene.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_render_scene`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void render_scene_cb_camera_set_mode(int mode) { game_camera.set_mode(mode); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_camera_set_mode(a0: i32) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_mode(a0: *mut u8, a1: i32); }
    rs_camera_set_mode(&raw mut game_camera, a0)
}

/// `bool render_scene_cb_conversation_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_conversation_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `void *render_scene_cb_find_speaker(const char *name) { return conversation_db.find_speaker(name); }`: argument 1 = &conversation_db; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_find_speaker(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_find_speaker(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_conversation_find_speaker(&raw mut conversation_db, a0)
}

/// `void render_scene_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }`: argument 4 = *(&gr_bitmap_wrap_mode).
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_bitmap(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_bitmap_wrap_mode: u8; fn rs_gr2d_bitmap(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_gr2d_bitmap(a0, a1, a2, ((&raw mut gr_bitmap_wrap_mode)).cast::<i32>().read())
}

/// `void render_scene_cb_gr_line_quad_3d(const vector3 *a, const vector3 *b, float width) { gr_line_quad_3d(a, b, width, gr_mode_line_quad); }`: argument 4 = *(&gr_mode_line_quad).
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_line_quad_3d(a0: *mut u8, a1: *mut u8, a2: f32) {
    extern "C" { static mut gr_mode_line_quad: u8; fn rs_vfx_lines_line_quad_3d(a0: *mut u8, a1: *mut u8, a2: f32, a3: i32) -> bool; }
    rs_vfx_lines_line_quad_3d(a0, a1, a2, ((&raw mut gr_mode_line_quad)).cast::<i32>().read());
}

/// `void render_scene_cb_gr_set_texture(int bm) { gr_set_texture(bm, -1); }`: argument 2 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_set_texture(a0: i32) {
    extern "C" { fn rs_gr2d_set_texture(a0: i32, a1: i32); }
    rs_gr2d_set_texture(a0, -1)
}

/// `void render_scene_cb_gr_zbuffer_clear() { gr_zbuffer_clear(1); }`: argument 1 = 1.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_zbuffer_clear() {
    extern "C" { fn rs_gr2d_zbuffer_clear(a0: u8); }
    rs_gr2d_zbuffer_clear(1)
}

/// `bool render_scene_cb_has_speaker(const char *name) { return conversation_db.has_speaker(name); }`: argument 1 = &conversation_db; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_has_speaker(a0: *mut u8) -> bool {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_has_speaker(a0: *mut u8, a1: *mut u8) -> bool; }
    rs_conversation_has_speaker(&raw mut conversation_db, a0)
}

/// `int render_scene_cb_inst_mesh_tag(character_instance *i, const char *name) { return i->character->find_mesh_tag(name); }`: argument 1 = *(argument 1 + 0x40).
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_inst_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag((a0.wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `void render_scene_cb_print(const char *s) { print_to_console(s, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_print(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void render_scene_cb_raycast(int index, lobj_ray *ray, lobj_hit *hit) { lobj_raycast(index, ray, hit, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_raycast(a0: i32, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_game_misc_lobj_raycast(a0: i32, a1: *mut u8, a2: *mut u8, a3: bool); }
    rs_game_misc_lobj_raycast(a0, a1, a2, true)
}
