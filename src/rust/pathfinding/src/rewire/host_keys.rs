//! What is left of modern/rust_host_keys.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_host_keys`). The comment above each body is the C++ line. The C++ exported ExpControllerSetSynthetic and
//! ExpControllerSyntheticDone from the exe (__declspec(dllexport)) for SummonerFix's agent; a 64-bit exe cannot load that 32-bit DLL
//! and the harness calls the Rust, so the retired build has no such exports.
use core::ffi::{c_char, c_int};
#[path = "tables_host_keys.rs"]
mod tables;
extern "C" {
    #[link_name = "_Z10modern_logPKcz"]
    fn modern_log(fmt: *const c_char, ...);
    fn rs_host_keys_mouse_button(button: c_int, down: c_int);
    fn rs_host_keys_agent_speed(on: c_int);
    fn rs_host_keys_speed_badge() -> c_int;
    fn rs_host_display_host() -> c_int;
    fn rs_input_os_mouse_mark_button(button: c_int, down: bool);
    fn rs_input_os_os_foreground() -> bool;
    #[link_name = "_Z20modern_host_trace_onv"]
    fn modern_host_trace_on() -> bool;
    #[link_name = "_Z7exp_logPKcz"]
    fn exp_log(fmt: *const c_char, ...);
}
/// `rs_host_keys_mouse_button(button, down ? 1 : 0);`
#[export_name = "_Z19modern_mouse_buttonib"]
pub unsafe extern "C" fn modern_mouse_button(button: c_int, down: bool) {
    rs_host_keys_mouse_button(button, down as c_int)
}
/// `rs_host_keys_agent_speed(on ? 1 : 0);`
#[export_name = "_Z23modern_keys_agent_speedb"]
pub unsafe extern "C" fn modern_keys_agent_speed(on: bool) {
    rs_host_keys_agent_speed(on as c_int)
}
/// `return rs_host_keys_speed_badge() != 0;`
#[export_name = "_Z23modern_keys_speed_badgev"]
pub unsafe extern "C" fn modern_keys_speed_badge() -> bool {
    rs_host_keys_speed_badge() != 0
}
/// `modern_log("%s", s);`
#[no_mangle]
pub unsafe extern "C" fn host_keys_c_log(s: *const c_char) {
    modern_log(c"%s".as_ptr(), s)
}
/// `exp_log("%s", s);`
#[no_mangle]
pub unsafe extern "C" fn host_keys_c_exp_log(s: *const c_char) {
    exp_log(c"%s".as_ptr(), s)
}
/// `return modern_host() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn host_keys_c_host() -> c_int {
    (rs_host_display_host() != 0) as c_int
}
/// `return modern_host_trace_on() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn host_keys_c_trace_on() -> c_int {
    modern_host_trace_on() as c_int
}
/// `mouse_mark_button(button, down != 0);`
#[no_mangle]
pub unsafe extern "C" fn host_keys_c_mouse_mark_button(button: c_int, down: c_int) {
    rs_input_os_mouse_mark_button(button, down != 0)
}
/// `return os_foreground() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn host_keys_c_foreground() -> c_int {
    rs_input_os_os_foreground() as c_int
}
/// `static const host_keys_globals g = { &gameseq_state_cur, &game_flags, .. &mouse_y }; return &g;`
#[no_mangle]
pub unsafe extern "C" fn host_keys_c_globals() -> *const crate::host_keys::sys::HostKeysGlobals {
    (&raw const tables::host_keys_globals_table).cast()
}
