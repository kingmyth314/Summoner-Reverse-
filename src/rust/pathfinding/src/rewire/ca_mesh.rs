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
