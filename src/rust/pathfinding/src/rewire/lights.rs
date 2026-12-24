//! The callbacks of modern/rust_lights.cpp that do work of their own, and the public names whose arguments the Rust export takes in another order,
//! as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with `retired_lights`, under which the whole glue file is empty.
//! The C++ line stands above each body.
use core::ffi::c_void;
use core::mem::MaybeUninit;

/// `void lights_cb_bm_size(int bm, int *w, int *h) { int num_pixels, num_levels; bm_get_mipmap_info(bm, w, h, &num_pixels, &num_levels); }`
#[no_mangle]
pub unsafe extern "C" fn lights_cb_bm_size(bm: i32, w: *mut i32, h: *mut i32) {
    extern "C" { fn rs_bitmaps_get_mipmap_info(bm: i32, w: *mut i32, h: *mut i32, num_pixels: *mut i32, num_levels: *mut i32); }
    let mut num_pixels = 0;
    let mut num_levels = 0;
    rs_bitmaps_get_mipmap_info(bm, w, h, &mut num_pixels, &mut num_levels);
}

/// `void lights_cb_bone_matrix(character_instance *owner, int bone, matrix43 *out) { *out = owner->compute_bone_matrix(bone); }`
#[no_mangle]
pub unsafe extern "C" fn lights_cb_bone_matrix(owner: *mut c_void, bone: i32, out: *mut [[f32; 3]; 4]) {
    extern "C" { fn rs_ci_compute_bone_matrix(ci: *mut c_void, out: *mut [[f32; 3]; 4], b: i32); }
    let mut r = MaybeUninit::<[[f32; 3]; 4]>::uninit();
    rs_ci_compute_bone_matrix(owner, r.as_mut_ptr(), bone);
    out.write(r.assume_init());
}
