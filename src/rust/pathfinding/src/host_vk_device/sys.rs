//! What the Rust device and post passes call outside themselves: the glue's shims (modern/rust_host_vk_device.cpp) to the
//! C++ host's functions, the C runtime, and the log line (vk_log's bytes).
#![allow(dead_code)]

use core::ffi::{c_char, c_int, c_void};

extern "C" {
    pub fn vkh_ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int;
    pub fn vkh_ini_str(section: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int);
    pub fn vkh_log_line(line: *const c_char);
    pub fn vkh_host_trace_on() -> c_int;
    pub fn vkh_host_trace_line(line: *const c_char);
    pub fn vkh_display_exclusive() -> c_int;
    pub fn vkh_display_map(cw: *mut c_int, ch: *mut c_int, scale: *mut f64, off_x: *mut c_int, off_y: *mut c_int, menu_shift: *mut c_int) -> c_int;
    pub fn vkh_capture_wanted() -> c_int;
    pub fn vkh_capture_bgra(bgra: *const u8, w: c_int, h: c_int);
    pub fn vkh_pix_trace_wanted() -> c_int;
    pub fn vkh_pix_trace_buffer(w: c_int, h: c_int) -> *mut u8;
    pub fn vkh_pix_trace_picture(px: *const u8, w: c_int, h: c_int, bottom_up: c_int, renderer: *const c_char);
    pub fn vkh_brightness_pass_gamma(wnd: *mut c_void) -> f32;
    pub fn vkh_speed_badge_factor() -> f32;
    pub fn vkh_gr_screen_max_h() -> c_int;
    pub fn vkh_mode_invalidate();
    pub fn vkh_tcache_unbind(stage: c_int);
    #[cfg_attr(feature = "retired_host_vk_device", link_name = "vk_gr_opengl_set_viewport")] pub fn vkh_set_viewport();
    #[cfg_attr(feature = "retired_host_vk_device", link_name = "vk_gr_opengl_texture_init")] pub fn vkh_texture_init();
    #[cfg_attr(feature = "retired_host_vk_device", link_name = "vk_gr_opengl_tcache_frame")] pub fn vkh_tcache_frame();

    // the C runtime
    pub fn sqrt(x: f64) -> f64;
    pub fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn strlen(s: *const c_char) -> usize;
    pub fn malloc(n: usize) -> *mut c_void;
    pub fn free(p: *mut c_void);
}
pub(crate) use crate::glue::cfmt::atof;

/// vk_log(fmt, ...): formatted as vk_log does (MS _vsnprintf into 1024 bytes, 1023 written at most), logged with the
/// "vulkan: " prefix by modern_log. The arguments are what a C variadic call takes (glue::cfmt).
macro_rules! vlog {
    ($fmt:literal $(, $a:expr)* $(,)?) => {{
        let mut b = [0 as core::ffi::c_char; 1024];
        $crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 1023, concat!($fmt, "\0").as_ptr() as *const core::ffi::c_char $(, $a)*);
        b[1023] = 0;
        $crate::host_vk_device::sys::vkh_log_line(b.as_ptr());
    }};
}


/// modern_host_trace(fmt, ...) when modern_host_trace_on(): the line formatted here, written with "%s".
macro_rules! htrace {
    ($fmt:literal $(, $a:expr)* $(,)?) => {{
        if $crate::host_vk_device::sys::vkh_host_trace_on() != 0 {
            let mut b = [0 as core::ffi::c_char; 1024];
            $crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 1023, concat!($fmt, "\0").as_ptr() as *const core::ffi::c_char $(, $a)*);
            b[1023] = 0;
            $crate::host_vk_device::sys::vkh_host_trace_line(b.as_ptr());
        }
    }};
}


/// modern_ini_int.
pub unsafe fn ini_int(section: &core::ffi::CStr, key: &core::ffi::CStr, def: i32) -> i32 {
    vkh_ini_int(section.as_ptr(), key.as_ptr(), def)
}

/// modern_ini_str into a 32-byte buffer (every caller here has `char x[32]`).
pub unsafe fn ini_str32(section: &core::ffi::CStr, key: &core::ffi::CStr, def: &core::ffi::CStr) -> [c_char; 32] {
    let mut b = [0 as c_char; 32];
    vkh_ini_str(section.as_ptr(), key.as_ptr(), def.as_ptr(), b.as_mut_ptr(), 32);
    b
}

/// modern_display_map; menu_shift is not used here.
pub unsafe fn display_map(cw: &mut i32, ch: &mut i32, scale: &mut f64, off_x: &mut i32, off_y: &mut i32) -> bool {
    let mut ms = 0;
    vkh_display_map(cw, ch, scale, off_x, off_y, &mut ms) != 0
}
