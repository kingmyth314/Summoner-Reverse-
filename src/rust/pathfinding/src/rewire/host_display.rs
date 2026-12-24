//! What is left of modern/rust_host_display.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_host_display`): modern_log, the public names whose types differ (bool against int) and the callbacks that read the game.
//! DH_CPP (the C++ host) is empty in a retired build. The comment above each body is the C++ line.
#![allow(clashing_extern_declarations)]
use core::ffi::{c_char, c_int, c_void};
extern "C" {
    static gr_screen: u8; // max_w +4, max_h +8, mode +0xc
    static gr_gamma: f32;
    static gr_gamma_ramp: c_int; // [256]
    static gameseq_state_cur: c_int;
    fn rs_host_display_log(msg: *const c_char);
    fn rs_host_display_host() -> c_int;
    fn rs_host_display_exclusive() -> c_int;
    fn rs_host_display_map(cw: *mut c_int, ch: *mut c_int, scale: *mut f64, off_x: *mut c_int, off_y: *mut c_int, menu_shift: *mut c_int) -> c_int;
    fn rs_host_display_window_activate(hwnd: *mut c_void, active: c_int) -> c_int;
    fn rs_host_display_request_capture(path: *const c_char, full: c_int);
    fn rs_host_display_capture_pending() -> c_int;
    fn rs_host_display_capture_wanted() -> c_int;
    fn rs_host_keys_speed_badge() -> c_int;
    #[link_name = "_Z17exp_ws_full_panelv"]
    fn exp_ws_full_panel() -> bool;
    #[link_name = "_Z20modern_host_trace_onv"]
    fn modern_host_trace_on() -> bool;
}

/// `void modern_log(const char *fmt, ...) { char msg[2048]; .. int r = _vsnprintf(msg, sizeof msg - 1, fmt, ap); ..
/// msg[r < 0 ? sizeof msg - 1 : r] = 0; .. rs_host_display_log(msg); }`
#[export_name = "_Z10modern_logPKcz"]
pub unsafe extern "C" fn modern_log(fmt: *const c_char, args: ...) {
    let mut msg = [0 as c_char; 2048];
    let r = crate::glue::cfmt::vsnprintf_ms(msg.as_mut_ptr(), msg.len() - 1, fmt, args);
    msg[if r < 0 { 2047 } else { r as usize }] = 0;
    rs_host_display_log(msg.as_ptr())
}
/// `modern_log("%s", s)`, which every instrument's log callback is: the text, cut at 2,047 bytes.
pub(super) unsafe fn log_text(s: *const c_char) {
    let mut msg = [0 as c_char; 2048];
    crate::glue::cfmt::snprintf_ms!(msg.as_mut_ptr(), 2047, c"%s".as_ptr(), s);
    msg[2047] = 0;
    rs_host_display_log(msg.as_ptr())
}

/// `return rs_host_display_host() != 0;`
#[export_name = "_Z11modern_hostv"]
pub unsafe extern "C" fn modern_host() -> bool {
    rs_host_display_host() != 0
}
/// `return rs_host_display_exclusive() != 0;`
#[export_name = "_Z24modern_display_exclusivev"]
pub unsafe extern "C" fn modern_display_exclusive() -> bool {
    rs_host_display_exclusive() != 0
}
/// `int shift = 0; if (!rs_host_display_map(cw, ch, scale, off_x, off_y, &shift)) return false; *menu_shift = shift != 0; return true;`
#[export_name = "_Z18modern_display_mapPiS_PdS_S_Pb"]
pub unsafe extern "C" fn modern_display_map(cw: *mut c_int, ch: *mut c_int, scale: *mut f64, off_x: *mut c_int, off_y: *mut c_int,
                                            menu_shift: *mut bool) -> bool {
    let mut shift = 0;
    if rs_host_display_map(cw, ch, scale, off_x, off_y, &mut shift) == 0 {
        return false;
    }
    menu_shift.write(shift != 0);
    true
}
/// `return rs_host_display_window_activate(hwnd, active ? 1 : 0) != 0;`
#[export_name = "_Z22modern_window_activateP6HWND__b"]
pub unsafe extern "C" fn modern_window_activate(hwnd: *mut c_void, active: bool) -> bool {
    rs_host_display_window_activate(hwnd, active as c_int) != 0
}
/// `rs_host_display_request_capture(path, full ? 1 : 0);`
#[export_name = "_Z22modern_request_capturePKcb"]
pub unsafe extern "C" fn modern_request_capture(path: *const c_char, full: bool) {
    rs_host_display_request_capture(path, full as c_int)
}
/// `return rs_host_display_capture_pending() != 0;`
#[export_name = "_Z22modern_capture_pendingv"]
pub unsafe extern "C" fn modern_capture_pending() -> bool {
    rs_host_display_capture_pending() != 0
}
/// `return rs_host_display_capture_wanted() != 0;`
#[export_name = "_Z21modern_capture_wantedv"]
pub unsafe extern "C" fn modern_capture_wanted() -> bool {
    rs_host_display_capture_wanted() != 0
}

/// `return gr_screen.max_w;`
#[no_mangle]
pub unsafe extern "C" fn dh_game_w() -> c_int {
    (&raw const gr_screen).add(4).cast::<c_int>().read()
}
/// `return gr_screen.max_h;`
#[no_mangle]
pub unsafe extern "C" fn dh_game_h() -> c_int {
    (&raw const gr_screen).add(8).cast::<c_int>().read()
}
/// `return gameseq_state_cur;`
#[no_mangle]
pub unsafe extern "C" fn dh_state() -> c_int {
    (&raw const gameseq_state_cur).read()
}
/// `return gr_gamma;`
#[no_mangle]
pub unsafe extern "C" fn dh_gamma() -> f32 {
    (&raw const gr_gamma).read()
}
/// `return gr_gamma_ramp;`
#[no_mangle]
pub unsafe extern "C" fn dh_gamma_ramp() -> *const c_int {
    &raw const gr_gamma_ramp
}
/// `return exp_ws_full_panel() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn dh_full_panel() -> c_int {
    exp_ws_full_panel() as c_int
}
/// `return modern_host_trace_on() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn dh_host_trace_on() -> c_int {
    modern_host_trace_on() as c_int
}
/// `return modern_keys_speed_badge() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn dh_keys_speed_badge() -> c_int {
    (rs_host_keys_speed_badge() != 0) as c_int
}
/// `if (modern_pix_trace_wanted()) modern_pix_trace_gl(w, h);`
#[no_mangle]
pub unsafe extern "C" fn dh_pix_trace_gl(w: c_int, h: c_int) {
    extern "C" {
        #[link_name = "_Z23modern_pix_trace_wantedv"]
        fn wanted() -> bool;
        #[link_name = "_Z19modern_pix_trace_glii"]
        fn gl(w: c_int, h: c_int);
    }
    if wanted() {
        gl(w, h)
    }
}
/// `return modern_vk_active ? 1 : 0;`
#[cfg(feature = "host_vulkan")]
#[no_mangle]
pub unsafe extern "C" fn dh_vk_active() -> c_int {
    extern "C" { static modern_vk_active: u8; }
    ((&raw const modern_vk_active).read() != 0) as c_int
}
/// `vk_window_active(active != 0);`, `rs_vk_window_active(active ? 1 : 0)` (rust_host_vk_device.cpp)
#[cfg(feature = "host_vulkan")]
#[no_mangle]
pub unsafe extern "C" fn dh_vk_window_active(active: c_int) {
    extern "C" { fn rs_vk_window_active(active: c_int); }
    rs_vk_window_active((active != 0) as c_int)
}
