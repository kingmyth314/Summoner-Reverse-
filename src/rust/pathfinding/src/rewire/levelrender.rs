//! The callbacks of modern/rust_levelrender.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_levelrender`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void levelrender_cb_draw_arrays(int start, int count) { #ifdef LEVELRENDER_FAULT_DRAW static unsigned calls; if (++calls % 64 == 0 && count >= 6) count -= 3; #endif glDrawArrays(GL_TRIANGLES, start, c`: argument 1 = 4; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_draw_arrays(a0: i32, a1: i32) {
    extern "C" { fn gl_shim_glDrawArrays(a0: i32, a1: i32, a2: i32); }
    gl_shim_glDrawArrays(4, a0, a1)
}

/// `void levelrender_cb_draw_elements(int count) { glDrawElements(GL_TRIANGLES, count, GL_UNSIGNED_SHORT, levelrender_gl_indices); }`: argument 1 = 4; argument 2 = argument 1; argument 3 = 5123; argument 4 = &levelrender_gl_indices.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_draw_elements(a0: i32) {
    extern "C" { static mut levelrender_gl_indices: u8; fn gl_shim_glDrawElements(a0: i32, a1: i32, a2: i32, a3: *mut u8); }
    gl_shim_glDrawElements(4, a0, 5123, &raw mut levelrender_gl_indices)
}

/// `void levelrender_cb_print(const char *s) { print_to_console(s, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_print(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(a0.cast_const(), a1) }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void levelrender_cb_process_float_argument() { process_command(ARG_FLOAT); }`: argument 1 = 16.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_process_float_argument() {
    extern "C" { fn rs_console_saves_process_command(a0: i32); }
    rs_console_saves_process_command(16)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the callbacks that do work of their own; the C++ line stands above each body.

use core::ffi::{c_int, c_void};

// What both sides of levelrender_draw_list_opengl shared (the original's function-local arrays, 0x240d9f0 and 0x24268f8).
#[repr(C, align(16))]
pub struct VertArray([[f32; 3]; 4000]);
#[no_mangle]
pub static mut levelrender_gl_proj_verts: VertArray = VertArray([[0.0; 3]; 4000]);
#[no_mangle]
pub static mut levelrender_gl_vert_colors: VertArray = VertArray([[0.0; 3]; 4000]);
/// `GameTimer &levelrender_wave_timer_shared() { static GameTimer timer; return timer; }`: levelrender_wave_lobj's timer (0x23eb688);
/// its constructor sets -1 (not valid) at the first call, and nothing reads it before.
static mut WAVE_TIMER: i32 = -1;

/// `int levelrender_cb_wave_elapsed() { GameTimer &timer = levelrender_wave_timer_shared(); if (!timer.valid()) timer.SetTimeout(0); return timer.GetElapsedTime(); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_wave_elapsed() -> c_int {
    extern "C" {
        fn rs_mem_time_gt_valid(t: *const i32) -> bool;
        fn rs_mem_time_gt_SetTimeout(t: *mut i32, ms: c_int);
        fn rs_mem_time_gt_GetElapsedTime(t: *const i32) -> c_int;
    }
    let timer = &raw mut WAVE_TIMER;
    if !rs_mem_time_gt_valid(timer) {
        rs_mem_time_gt_SetTimeout(timer, 0);
    }
    rs_mem_time_gt_GetElapsedTime(timer)
}

/// `gr_vertex **levelrender_face_vertex_colors(lobj *l, s3d_face *face, int, float *lightmap_uv, ubyte *codes, vector3 *verts, int *num_out, vector3 *colors, int lit)
/// { return rs_levelrender_face_vertex_colors(l, face, lightmap_uv, codes, verts, num_out, colors, lit); }` (the third argument is not used)
#[export_name = "_Z30levelrender_face_vertex_colorsP4lobjP8s3d_faceiPfPhP7vector3PiS6_i"]
pub unsafe extern "C" fn face_vertex_colors(l: *const c_void, face: *const c_void, _unused: i32, lightmap_uv: *const f32, codes: *const u8, verts: *const c_void, num_out: *mut c_int, colors: *const c_void, lit: c_int) -> *mut c_void {
    extern "C" { fn rs_levelrender_face_vertex_colors(l: *const c_void, face: *const c_void, lightmap_uv: *const f32, codes: *const u8, verts: *const c_void, num_out: *mut c_int, colors: *const c_void, lit: c_int) -> *mut c_void; }
    rs_levelrender_face_vertex_colors(l, face, lightmap_uv, codes, verts, num_out, colors, lit)
}

/// The Direct3D parts are not in the 64-bit game (gr_stub.rs): a call, which the renderer's choice rules out, is logged and does nothing.
unsafe fn no_direct3d(name: &core::ffi::CStr) {
    let mut line = crate::host_api::Text::<128>::new();
    line.s(b"the 64-bit game has no Direct3D or Glide: ").s(name.to_bytes()).s(b" called");
    crate::host_api::log(line.as_ptr());
}
/// `bool levelrender_cb_d3d_uses_vertex_buffer() { return d3d_use_vertex_buffer; }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_d3d_uses_vertex_buffer() -> bool {
    extern "C" { static mut d3d_use_vertex_buffer: u8; }
    ((((&raw const d3d_use_vertex_buffer as i64)) as *const u8).read() as i64) as u8 != 0
}
/// `void levelrender_cb_create_vertex_buffer(const unsigned *words) { .. IDirect3D7_CreateVertexBuffer(D3D_DIRECT3D, &desc, &levelrender_d3d_vertex_buffer, 0) .. }`:
/// Direct3D is not in the 64-bit game (gr_stub.rs): only d3d_use_vertex_buffer, false there, leads here.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_create_vertex_buffer(_words: *const u32) {
    no_direct3d(c"levelrender_create_vertex_buffer");
}
/// `void levelrender_cb_release_vertex_buffer() { levelrender_d3d_vertex_buffer->lpVtbl->Release(levelrender_d3d_vertex_buffer); }`: as above.
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_release_vertex_buffer() {
    no_direct3d(c"levelrender_free_d3d_vertex_buffer");
}

/// `void levelrender_cb_light_create_spot(..) { light_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, 0, bm, orient); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_light_create_spot(pos: *const c_void, dir: *const c_void, angle_a: f32, angle_b: f32, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32, bm: i32, orient: *const c_void) {
    extern "C" { fn rs_lights_create_spot(pos: *const c_void, dir: *const c_void, angle_a: f32, angle_b: f32, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32, dynamic: bool, bm: i32, orient: *const c_void) -> i32; }
    rs_lights_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, false, bm, orient);
}
/// `void levelrender_cb_light_create_point(..) { light_create_point(pos, inner, outer, intensity, r, g, b, 0); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_light_create_point(pos: *const c_void, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32) {
    extern "C" { fn rs_lights_create_point(pos: *const c_void, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32, dynamic: bool) -> i32; }
    rs_lights_create_point(pos, inner, outer, intensity, r, g, b, false);
}

/// `float levelrender_cb_perlin_noise3(const vector3 *v) { return perlin_noise3(*v); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_perlin_noise3(v: *const [f32; 3]) -> f32 {
    extern "C" { fn rs_engine_misc_perlin_noise3(vec: *const [f32; 3]) -> f32; }
    let copy = *v;
    rs_engine_misc_perlin_noise3(&copy)
}

const GL_TEXTURE0_ARB: u32 = 0x84c0;
const GL_TEXTURE1_ARB: u32 = 0x84c1;
const GL_FLOAT: u32 = 0x1406;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
extern "C" {
    fn gl_shim_glVertexPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
    fn gl_shim_glColorPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
    fn gl_shim_glTexCoordPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
    fn gl_shim_gl_active_texture_arb(texture: u32);
    fn gl_shim_gl_client_active_texture_arb(texture: u32);
    static levelrender_gl_vertex_array: u8;
    static levelrender_gl_color_array: u8;
    static levelrender_gl_texcoords0: u8;
    static levelrender_gl_texcoords1: u8;
}
/// `void levelrender_cb_gl_setup() { glVertexPointer(3, GL_FLOAT, 0, levelrender_gl_vertex_array); glColorPointer(4, GL_UNSIGNED_BYTE, 0, levelrender_gl_color_array);
/// gl_active_texture_arb(GL_TEXTURE0_ARB); gl_client_active_texture_arb(GL_TEXTURE0_ARB); glTexCoordPointer(4, GL_FLOAT, 0, levelrender_gl_texcoords0); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_gl_setup() {
    gl_shim_glVertexPointer(3, GL_FLOAT, 0, (&raw const levelrender_gl_vertex_array).cast());
    gl_shim_glColorPointer(4, GL_UNSIGNED_BYTE, 0, (&raw const levelrender_gl_color_array).cast());
    gl_shim_gl_active_texture_arb(GL_TEXTURE0_ARB);
    gl_shim_gl_client_active_texture_arb(GL_TEXTURE0_ARB);
    gl_shim_glTexCoordPointer(4, GL_FLOAT, 0, (&raw const levelrender_gl_texcoords0).cast());
}
/// `void levelrender_cb_gl_setup_stage1() { gl_active_texture_arb(GL_TEXTURE1_ARB); gl_client_active_texture_arb(GL_TEXTURE1_ARB); glTexCoordPointer(4, GL_FLOAT, 0, levelrender_gl_texcoords1); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_gl_setup_stage1() {
    gl_shim_gl_active_texture_arb(GL_TEXTURE1_ARB);
    gl_shim_gl_client_active_texture_arb(GL_TEXTURE1_ARB);
    gl_shim_glTexCoordPointer(4, GL_FLOAT, 0, (&raw const levelrender_gl_texcoords1).cast());
}
/// `void levelrender_cb_gl_stage(int stage) { gl_active_texture_arb(GL_TEXTURE0_ARB + stage); gl_client_active_texture_arb(GL_TEXTURE0_ARB + stage); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_gl_stage(stage: c_int) {
    gl_shim_gl_active_texture_arb(GL_TEXTURE0_ARB.wrapping_add(stage as u32));
    gl_shim_gl_client_active_texture_arb(GL_TEXTURE0_ARB.wrapping_add(stage as u32));
}

/// `void levelrender_cb_set_mode(int which) { switch (which) { case 0: gr_opengl_set_mode(gr_mode_lightmap_multitexture); break; case 1: gr_opengl_set_mode(gr_mode_level_alpha_add); break;
/// case 2: gr_opengl_set_mode(gr_mode_mesh_alpha); break; default: gr_opengl_set_mode(gr_mode_flat_alpha); break; } }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_set_mode(which: c_int) {
    extern "C" {
        static gr_mode_lightmap_multitexture: u32;
        static gr_mode_level_alpha_add: u32;
        static gr_mode_mesh_alpha: u32;
        static gr_mode_flat_alpha: u32;
        #[link_name = "_Z18gr_opengl_set_modeN2gr4ModeE"] fn gr_opengl_set_mode(mode: u32);
    }
    gr_opengl_set_mode(match which {
        0 => gr_mode_lightmap_multitexture,
        1 => gr_mode_level_alpha_add,
        2 => gr_mode_mesh_alpha,
        _ => gr_mode_flat_alpha,
    })
}
/// `void levelrender_cb_tcache_set(int bm, float *u_scale, float *v_scale, int stage) { gr_opengl_tcache_set(bm, u_scale, v_scale, stage); }`
#[no_mangle]
pub unsafe extern "C" fn levelrender_cb_tcache_set(a0: i32, a1: *mut u8, a2: *mut u8, a3: i32) {
    extern "C" { fn _Z20gr_opengl_tcache_setiPfS_i(a0: i32, a1: *mut u8, a2: *mut u8, a3: i32) -> i32; }
    _Z20gr_opengl_tcache_setiPfS_i(a0, a1, a2, a3);
}
