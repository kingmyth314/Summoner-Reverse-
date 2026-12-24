//! The callbacks of modern/rust_ca_mesh.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ca_mesh`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ca_mesh_cb_gl_draw(int count) { glDrawElements(GL_TRIANGLES, count, GL_UNSIGNED_SHORT, ca_mesh_indices); }`: argument 1 = 4; argument 2 = argument 1; argument 3 = 5123; argument 4 = &ca_mesh_indices.
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_gl_draw(a0: i32) {
    extern "C" { static mut ca_mesh_indices: u8; fn gl_shim_glDrawElements(a0: i32, a1: i32, a2: i32, a3: *mut u8); }
    gl_shim_glDrawElements(4, a0, 5123, &raw mut ca_mesh_indices)
}

/// `void ca_mesh_cb_gl_set_bitmap(int bm, int stage) { gr_opengl_set_bitmap(gr_mode_mesh_alpha, bm, stage); }`: argument 1 = *(&gr_mode_mesh_alpha); argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_gl_set_bitmap(a0: i32, a1: i32) {
    extern "C" { static mut gr_mode_mesh_alpha: u8; fn _Z20gr_opengl_set_bitmapN2gr4ModeEii(a0: i32, a1: i32, a2: i32); }
    _Z20gr_opengl_set_bitmapN2gr4ModeEii(((&raw mut gr_mode_mesh_alpha)).cast::<i32>().read(), a0, a1)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the callbacks that do work of their own; the C++ line stands above each body.

use core::ffi::{c_int, c_void};

/// The Direct3D and Glide parts are not in the 64-bit game (gr_stub.rs): a call, which the renderer's choice rules out, is logged and does nothing.
unsafe fn no_direct3d(name: &core::ffi::CStr) {
    let mut line = crate::host_api::Text::<128>::new();
    line.s(b"the 64-bit game has no Direct3D or Glide: ").s(name.to_bytes()).s(b" called");
    crate::host_api::log(line.as_ptr());
}

/// `void ca_mesh_cb_bezier_init(bezier *curve) { new (curve) bezier(); }`: `for (i = 0; i < BEZIER_MAX_POINTS; i++) points[i] = vector3_zero; count = 0;`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_bezier_init(curve: *mut u8) {
    extern "C" { static vector3_zero: [f32; 3]; }
    const BEZIER_MAX_POINTS: usize = 20;
    for i in 0..BEZIER_MAX_POINTS {
        curve.cast::<[f32; 3]>().add(i).write(vector3_zero);
    }
    curve.cast::<[f32; 3]>().add(BEZIER_MAX_POINTS).cast::<i32>().write(0);
}

/// `void ca_mesh_cb_gl_setup() { gl_active_texture_arb(GL_TEXTURE0_ARB); gl_client_active_texture_arb(GL_TEXTURE0_ARB); glTexCoordPointer(4, GL_FLOAT, 0, ca_gl_mesh_texcoords);
/// glColorPointer(4, GL_UNSIGNED_BYTE, 0, ca_gl_mesh_colors); glVertexPointer(3, GL_FLOAT, 0, ca_skin_positions); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_gl_setup() {
    extern "C" {
        fn gl_shim_glVertexPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
        fn gl_shim_glColorPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
        fn gl_shim_glTexCoordPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
        fn gl_shim_gl_active_texture_arb(texture: u32);
        fn gl_shim_gl_client_active_texture_arb(texture: u32);
        static ca_gl_mesh_texcoords: u8;
        static ca_gl_mesh_colors: u8;
        static ca_skin_positions: u8;
    }
    const GL_TEXTURE0_ARB: u32 = 0x84c0;
    const GL_FLOAT: u32 = 0x1406;
    const GL_UNSIGNED_BYTE: u32 = 0x1401;
    gl_shim_gl_active_texture_arb(GL_TEXTURE0_ARB);
    gl_shim_gl_client_active_texture_arb(GL_TEXTURE0_ARB);
    gl_shim_glTexCoordPointer(4, GL_FLOAT, 0, (&raw const ca_gl_mesh_texcoords).cast());
    gl_shim_glColorPointer(4, GL_UNSIGNED_BYTE, 0, (&raw const ca_gl_mesh_colors).cast());
    gl_shim_glVertexPointer(3, GL_FLOAT, 0, (&raw const ca_skin_positions).cast());
}

extern "C" {
    static gr_mode_particle_additive: u32;
    static gr_mode_mesh_alpha: u32;
}
/// `additive ? gr_mode_particle_additive : gr_mode_mesh_alpha`
unsafe fn mesh_mode(additive: i32) -> u32 {
    if additive != 0 { gr_mode_particle_additive } else { gr_mode_mesh_alpha }
}
/// `void ca_mesh_cb_glide_set_mode(int additive) { gr_glide_set_mode(additive ? gr_mode_particle_additive : gr_mode_mesh_alpha); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_glide_set_mode(additive: i32) {
    extern "C" { #[link_name = "_Z17gr_glide_set_modeN2gr4ModeE"] fn gr_glide_set_mode(mode: u32); }
    gr_glide_set_mode(mesh_mode(additive))
}
/// `void ca_mesh_cb_d3d_set_state(int additive) { gr_d3d_set_state(additive ? gr_mode_particle_additive : gr_mode_mesh_alpha); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_d3d_set_state(additive: i32) {
    extern "C" { #[link_name = "_Z16gr_d3d_set_stateN2gr4ModeE"] fn gr_d3d_set_state(mode: u32); }
    gr_d3d_set_state(mesh_mode(additive))
}
/// `int ca_mesh_cb_glide_tcache_set(int tmu, int bm, int section, float *us, float *vs, bool load) { return gr_glide_tcache_set(tmu, bm, section, us, vs, load); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_glide_tcache_set(tmu: i32, bm: i32, section: i32, us: *mut f32, vs: *mut f32, load: bool) -> i32 {
    extern "C" { #[link_name = "_Z19gr_glide_tcache_setiiiPfS_b"] fn gr_glide_tcache_set(tmu: i32, bm: i32, section: i32, us: *mut f32, vs: *mut f32, load: bool) -> i32; }
    gr_glide_tcache_set(tmu, bm, section, us, vs, load)
}
/// `int ca_mesh_cb_d3d_tcache_set(int stage, int bm, int section, float *us, float *vs, bool bind) { return gr_d3d_tcache_set(stage, bm, section, us, vs, bind); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_d3d_tcache_set(stage: i32, bm: i32, section: i32, us: *mut f32, vs: *mut f32, bind: bool) -> i32 {
    extern "C" { #[link_name = "_Z17gr_d3d_tcache_setiiiPfS_b"] fn gr_d3d_tcache_set(stage: i32, bm: i32, section: i32, us: *mut f32, vs: *mut f32, bind: bool) -> i32; }
    gr_d3d_tcache_set(stage, bm, section, us, vs, bind)
}
/// `void ca_mesh_cb_glide_draw(int n, const int *ilist, const GrVertex *vlist) { glide_grDrawPlanarPolygon(n, ilist, vlist); }` (the Glide DLL's entry: none in the 64-bit game)
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_glide_draw(_n: i32, _ilist: *const i32, _vlist: *const c_void) {
    no_direct3d(c"grDrawPlanarPolygon");
}
/// `void ca_mesh_cb_vb_lock(DWORD flags, d3d_tlvertex **data) { IDirect3DVertexBuffer7_Lock(d3d_vertex_buffer, flags, (void **)data, NULL); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_vb_lock(_flags: u32, _data: *mut c_void) {
    no_direct3d(c"IDirect3DVertexBuffer7::Lock");
}
/// `void ca_mesh_cb_vb_unlock() { IDirect3DVertexBuffer7_Unlock(d3d_vertex_buffer); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_vb_unlock() {
    no_direct3d(c"IDirect3DVertexBuffer7::Unlock");
}
/// `void ca_mesh_cb_d3d_draw(..) { IDirect3DDevice7_DrawIndexedPrimitiveVB(d3d_device, D3DPT_TRIANGLELIST, d3d_vertex_buffer, vb_pos, nverts, indices, nindices, 0); }`
#[no_mangle]
pub unsafe extern "C" fn ca_mesh_cb_d3d_draw(_vb_pos: i32, _nverts: i32, _indices: *mut u16, _nindices: c_int) {
    no_direct3d(c"IDirect3DDevice7::DrawIndexedPrimitiveVB");
}
