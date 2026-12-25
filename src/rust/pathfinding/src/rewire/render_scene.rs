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
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(a0.cast_const(), a1) }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void render_scene_cb_raycast(int index, lobj_ray *ray, lobj_hit *hit) { lobj_raycast(index, ray, hit, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_raycast(a0: i32, a1: *mut u8, a2: *mut u8) {
    #[inline(always)]
    unsafe fn rs_game_misc_lobj_raycast(a0: i32, a1: *mut u8, a2: *mut u8, a3: bool) { crate::game_misc::lobj::rs_game_misc_lobj_raycast(a0, a1.cast(), a2.cast(), a3) }
    rs_game_misc_lobj_raycast(a0, a1, a2, true)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the callbacks that do work of their own; the C++ line stands above each body.

use core::ffi::{c_char, c_int, c_void};

/// The glue's planted fault (RENDER_SCENE_PLANT, a test build's define): none here.
#[no_mangle]
pub static render_scene_plant: i32 = 0;

/// `int render_scene_cb_mp_state() { return mp_netgame.state; }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_mp_state() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x54) as *const u32).read() as i64) as i32
}
/// `unsigned render_scene_cb_cutscene_flags() { return cutscene_data->flags; }` (a 16-bit field)
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_cutscene_flags() -> i32 {
    extern "C" { static mut the_cutscene: u8; }
    (((((((&raw const the_cutscene as i64)) as *const i64).read()) + 0x8) as *const u16).read() as i64) as i32
}
/// `const char *render_scene_cb_level_filename() { return level_filename; }` (level_info's first field, an array)
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}
/// `const char *render_scene_cb_char_model_prefix(Character *c) { return c->hero_model_prefix(); }`
/// (`const char *Character::hero_model_prefix() { return (const char *)(intptr_t)rs_char_records_model_prefix(this); }`: a mask, D1711)
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_char_model_prefix(c: *mut c_void) -> *const c_char {
    extern "C" { fn rs_char_records_model_prefix(c: *mut c_void) -> c_int; }
    rs_char_records_model_prefix(c) as isize as *const c_char
}
/// `void render_scene_cb_vif_update(vfx_inst21c *em, vfx_desc21c *rec, const vector3 *p, const matrix *o, int unk0c) { vif_emitter_update(em, rec, 1, p, o, unk0c); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_vif_update(em: *mut c_void, rec: *mut c_void, p: *const c_void, o: *const c_void, unk0c: c_int) {
    extern "C" { fn rs_engine_misc_vif_emitter_update(em: *mut c_void, rec: *mut c_void, flag: i32, pos: *const c_void, orient: *const c_void, unk0c: i32); }
    rs_engine_misc_vif_emitter_update(em, rec, 1, p, o, unk0c)
}
/// `int render_scene_cb_light_create_point(..) { return light_create_point(p, range_near, range_far, intensity, r, g, b, 1); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_light_create_point(p: *const c_void, range_near: f32, range_far: f32, intensity: f32, r: f32, g: f32, b: f32) -> c_int {
    extern "C" { fn rs_lights_create_point(pos: *const c_void, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32, dynamic: bool) -> i32; }
    rs_lights_create_point(p, range_near, range_far, intensity, r, g, b, true)
}
/// `void render_scene_cb_shadows_draw_characters(int count, levelrender_entry **list) { shadows_draw_characters(&levelrender_eye_pos, &levelrender_eye_orient, count, list); }`
/// (the scene_effects glue drops the first two arguments, which the function does not use)
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_shadows_draw_characters(count: c_int, list: *mut c_void) {
    extern "C" { fn rs_scene_effects_shadows_draw_characters(n: i32, list: *mut c_void); }
    rs_scene_effects_shadows_draw_characters(count, list)
}
/// `void render_scene_cb_shadow_collect(lobj *l, shadow_record **recs, int *count) { shadow_collect_for_lobj(l, recs, count); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_shadow_collect(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_scene_effects_shadow_collect_for_lobj(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32; }
    rs_scene_effects_shadow_collect_for_lobj(a0, a1, a2);
}
/// `void render_scene_cb_draw_lobj(int mode, lobj *l, int alpha, unsigned n, attached_light **lights) { switch (mode) { case 0x68: levelrender_draw_list_opengl(l, alpha, n, lights); break;
/// case 0x67: levelrender_draw_list_glide(l, alpha, n, lights); break; case 0x66: levelrender_draw_list_d3d(l, alpha, n, lights); break; } }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_draw_lobj(mode: c_int, l: *mut c_void, alpha: c_int, n: u32, lights: *mut c_void) {
    extern "C" {
        #[link_name = "_Z28levelrender_draw_list_openglP4lobjijPP14attached_light"] fn opengl(l: *mut c_void, alpha: c_int, n: u32, lights: *mut c_void);
        #[link_name = "_Z27levelrender_draw_list_glideP4lobjijPP14attached_light"] fn glide(l: *mut c_void, alpha: c_int, n: u32, lights: *mut c_void);
        #[link_name = "_Z25levelrender_draw_list_d3dP4lobjijPP14attached_light"] fn d3d(l: *mut c_void, alpha: c_int, n: u32, lights: *mut c_void);
    }
    match mode {
        0x68 => opengl(l, alpha, n, lights),
        0x67 => glide(l, alpha, n, lights),
        0x66 => d3d(l, alpha, n, lights),
        _ => {}
    }
}
/// `void render_scene_cb_mempool_level(bool on) { set_current_mempool(on ? &level_mempool : NULL); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_mempool_level(on: bool) {
    extern "C" {
        static mut level_mempool: u8;
    }
    #[inline(always)]
    unsafe fn rs_allocators_set_current_mempool(pool: *mut u8) { crate::allocators::rs_allocators_set_current_mempool(pool.cast()) }
    rs_allocators_set_current_mempool(if on { &raw mut level_mempool } else { core::ptr::null_mut() })
}
#[inline(always)]
unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
/// `void *render_scene_cb_new_lobj_states(int n) { return new lobj_render_state[n]; }`: 12 bytes each; the constructor is the GameTimer's at +8 (-1),
/// the other two words stay as the allocation had them. (n * 12 past size_t asks for size_t's -1, as the C++ compiler has it.)
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_new_lobj_states(n: c_int) -> *mut u8 {
    extern "C" { fn rs_file_objects_GameTimer_ctor(t: *mut i32); }
    let count = n as i64 as u64;
    let p = rs_allocators_new(count.checked_mul(12).unwrap_or(u64::MAX));
    for i in 0..count as usize {
        rs_file_objects_GameTimer_ctor(p.wrapping_add(i * 12 + 8).cast());
    }
    p
}
/// `void *render_scene_cb_new_lobj_glows(int n) { return new lobj_glow_ref[n]; }`: 4 bytes each, no constructor.
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_new_lobj_glows(n: c_int) -> *mut u8 {
    rs_allocators_new(if n < 0 { u64::MAX } else { n as u64 * 4 })
}
/// `void render_scene_cb_tf_ctor(TextFile *tf) { new (tf) TextFile(); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_tf_ctor(tf: *mut c_void) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_TextFile_ctor(t: *mut c_void) { crate::file_objects::rs_file_objects_TextFile_ctor(t.cast()) }
    rs_file_objects_TextFile_ctor(tf)
}
/// `void render_scene_cb_tf_dtor(TextFile *tf) { tf->~TextFile(); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_tf_dtor(tf: *mut c_void) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_TextFile_dtor(t: *mut c_void) { crate::file_objects::rs_file_objects_TextFile_dtor(t.cast()) }
    rs_file_objects_TextFile_dtor(tf)
}
/// `void render_scene_cb_tf_string(TextFile *tf, char *out, int size) { tf->ParseString(out, size, '"', '"'); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_tf_string(tf: *mut c_void, out: *mut c_char, size: c_int) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ParseString(t: *mut c_void, dest: *mut c_char, size: c_int, open_quote: c_char, close_quote: c_char) -> c_int { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest, size, open_quote, close_quote) }
    rs_parse_strings_ParseString(tf, out, size, b'"' as c_char, b'"' as c_char);
}
/// `void render_scene_cb_gr_rotate_vertex(gr_vertex *v, const vector3 *p) { gr_rotate_vertex(v, p); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_rotate_vertex(a0: *mut u8, a1: *mut u8) {
    #[inline(always)]
    unsafe fn rs_gr3d_rotate_vertex(a0: *mut u8, a1: *mut u8) -> u8 { crate::gr3d::rs_gr3d_rotate_vertex(a0.cast(), a1.cast_const().cast()) }
    rs_gr3d_rotate_vertex(a0, a1);
}
/// `void render_scene_cb_gr_project_vertex(gr_vertex *v) { gr_project_vertex(v); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_project_vertex(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_gr3d_project_vertex(a0: *mut u8) -> u8 { crate::gr3d::rs_gr3d_project_vertex(a0.cast()) }
    rs_gr3d_project_vertex(a0);
}
/// `void render_scene_cb_gr_set_tint(bool on, float r, float g, float b) { gr_set_tint(on, r, g, b); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_set_tint(a0: bool, a1: f32, a2: f32, a3: f32) {
    extern "C" { fn rs_gr2d_set_tint(a0: u8, a1: f32, a2: f32, a3: f32); }
    rs_gr2d_set_tint(a0 as u8, a1, a2, a3)
}
/// `void render_scene_cb_gr_set_fog(bool on, int r, int g, int b, float n, float f) { gr_set_fog(on, r, g, b, n, f); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_set_fog(a0: bool, a1: i32, a2: i32, a3: i32, a4: f32, a5: f32) {
    extern "C" { fn rs_gr2d_set_fog(a0: u8, a1: i32, a2: i32, a3: i32, a4: f32, a5: f32); }
    rs_gr2d_set_fog(a0 as u8, a1, a2, a3, a4, a5)
}
/// `void render_scene_cb_gr_set_antialias(bool on) { gr_set_antialias(on); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_set_antialias(a0: bool) {
    extern "C" { fn rs_gr2d_set_antialias(a0: u8); }
    rs_gr2d_set_antialias(a0 as u8)
}
/// `void render_scene_cb_gr_rect(int x, int y, int w, int h) { gr_rect(x, y, w, h, gr_rect_mode, 1.0f); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_rect(x: c_int, y: c_int, w: c_int, h: c_int) {
    extern "C" {
        static gr_rect_mode: u32;
        fn rs_gr2d_rect(x: i32, y: i32, width: i32, height: i32, mode: u32, z: f32);
    }
    rs_gr2d_rect(x, y, w, h, gr_rect_mode, 1.0)
}
/// `void render_scene_cb_gr_string(int x, int y, const char *s) { gr_string(x, y, s, -1, gr_string_mode); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_string(x: c_int, y: c_int, s: *const c_char) {
    extern "C" {
        static gr_string_mode: u32;
        fn rs_gr2d_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    }
    rs_gr2d_string(x, y, s, -1, gr_string_mode)
}
/// `void render_scene_cb_gr_string_size(int *w, int *h, const char *s) { gr_get_string_size(w, h, s, -1, -1); }`
#[no_mangle]
pub unsafe extern "C" fn render_scene_cb_gr_string_size(w: *mut c_int, h: *mut c_int, s: *const c_char) {
    extern "C" { fn rs_gr2d_get_string_size(out_w: *mut i32, out_h: *mut i32, s: *const c_char, len: i32, font: i32); }
    rs_gr2d_get_string_size(w, h, s, -1, -1)
}
