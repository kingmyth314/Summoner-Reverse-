//! The one callback of modern/rust_host_jpeg.cpp as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with
//! `retired_host_jpeg`, under which the glue file is empty.
use core::ffi::{c_char, c_int};

/// `int host_jpeg_ini_int(const char *section, const char *key, int def) { return modern_ini_int(section, key, def); }`
#[no_mangle]
pub unsafe extern "C" fn host_jpeg_ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int {
    crate::host_api::ini_int(section, key, def)
}
