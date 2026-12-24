//! The callbacks of modern/rust_options.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_options`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `bool options_cb_lightmap_multitexture_supported() { return gr_is_mode_supported(&gr_mode_lightmap_multitexture); }`: argument 1 = &gr_mode_lightmap_multitexture.
#[no_mangle]
pub unsafe extern "C" fn options_cb_lightmap_multitexture_supported() -> bool {
    extern "C" { static mut gr_mode_lightmap_multitexture: u8; fn rs_gr2d_is_mode_supported(a0: *mut u8) -> u8; }
    rs_gr2d_is_mode_supported(&raw mut gr_mode_lightmap_multitexture) != 0
}

/// `unsigned int *options_cb_pxo_cfg_flags_ptr() { return &pxo_cfg_flags; }`
#[no_mangle]
pub unsafe extern "C" fn options_cb_pxo_cfg_flags_ptr() -> *mut u8 {
    extern "C" { static mut pxo_cfg: u8; }
    (&raw const pxo_cfg as i64) as *mut u8
}
