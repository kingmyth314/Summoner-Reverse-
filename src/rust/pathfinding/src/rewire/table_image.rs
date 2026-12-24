//! What is left of modern/rust_table_image.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_table_image`). The comment above each body is the C++ line.
use core::ffi::{c_char, c_int};
#[path = "tables_table_image.rs"]
mod tables; // rs_ti_globals, rs_ti_global_sizes, rs_ti_global_count
extern "C" {
    #[link_name = "_Z10modern_logPKcz"]
    fn modern_log(fmt: *const c_char, ...);
    fn rs_table_image_level(ok: c_int);
    fn rs_host_display_host() -> c_int;
}
/// `void modern_table_image_level(bool ok) { rs_table_image_level(ok ? 1 : 0); }`
#[export_name = "_Z24modern_table_image_levelb"]
pub unsafe extern "C" fn modern_table_image_level(ok: bool) {
    rs_table_image_level(ok as c_int)
}
/// `return modern_host() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ti_rs_host() -> c_int {
    (rs_host_display_host() != 0) as c_int
}
/// `modern_log("%s", s);`
#[no_mangle]
pub unsafe extern "C" fn ti_rs_log(s: *const c_char) {
    modern_log(c"%s".as_ptr(), s)
}
