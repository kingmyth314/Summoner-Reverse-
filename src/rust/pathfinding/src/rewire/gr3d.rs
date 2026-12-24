//! The callbacks of modern/rust_gr3d.cpp that do work of their own, and the public names whose arguments the Rust export takes in another order,
//! as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with `retired_gr3d`, under which the whole glue file is empty.
//! The C++ line stands above each body.
use core::ffi::c_void;

/// `extern "C" void gr3d_cb_zbuffer_clear(bool on) { gr_zbuffer_clear(on); }`
#[no_mangle]
pub unsafe extern "C" fn gr3d_cb_zbuffer_clear(on: bool) {
    extern "C" { fn rs_gr2d_zbuffer_clear(enable: u8); }
    rs_gr2d_zbuffer_clear(on as u8)
}

/// `extern "C" void gr3d_cb_d3d_default_transforms(float zfar) { gr_d3d_set_default_transforms(d3d_device, zfar); }`
#[no_mangle]
pub unsafe extern "C" fn gr3d_cb_d3d_default_transforms(zfar: f32) {
    extern "C" {
        static d3d_device: *mut c_void;
        #[link_name = "_Z29gr_d3d_set_default_transformsP16IDirect3DDevice7f"]
        fn gr_d3d_set_default_transforms(device: *mut c_void, zfar: f32);
    }
    gr_d3d_set_default_transforms(d3d_device, zfar)
}
