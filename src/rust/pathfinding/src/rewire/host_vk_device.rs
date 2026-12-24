//! The callbacks of modern/rust_host_vk_device.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_host_vk_device`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void vkh_tcache_unbind(int stage) { vk_gr_opengl_tcache_set(-1, NULL, NULL, stage); }`: argument 1 = 4294967295; argument 2 = 0; argument 3 = 0; argument 4 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn vkh_tcache_unbind(a0: i32) {
    extern "C" { fn vk_gr_opengl_tcache_set(a0: i32, a1: *mut u8, a2: *mut u8, a3: i32) -> i32; }
    vk_gr_opengl_tcache_set(-1, core::ptr::null_mut(), core::ptr::null_mut(), a0);
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the rest of the glue file, which is empty under this feature; the C++ line stands above each
// body. The host's display and [Debug] PixTrace are named by their Rust exports: --retire takes this module only with them.

use core::ffi::{c_char, c_int, c_void};

/// `int vkh_ini_int(const char *section, const char *key, int def) { return modern_ini_int(section, key, def); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int {
    crate::host_api::ini_int(section, key, def)
}
/// `void vkh_ini_str(..) { modern_ini_str(section, key, def, out, size); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_ini_str(section: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int) {
    crate::host_api::ini_str(section, key, def, out, size)
}
/// `void vkh_log_line(const char *line) { modern_log("vulkan: %s", line); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_log_line(line: *const c_char) {
    let mut text = crate::host_api::Text::<1040>::new();
    text.s(b"vulkan: ").s(core::ffi::CStr::from_ptr(line).to_bytes());
    crate::host_api::log(text.as_ptr());
}
/// ```text
/// void vk_log(const char *fmt, ...) {
///     char buf[1024]; va_list ap;
///     va_start(ap, fmt); _vsnprintf(buf, sizeof buf - 1, fmt, ap); va_end(ap);
///     buf[sizeof buf - 1] = 0; modern_log("vulkan: %s", buf);
/// }
/// ```
#[no_mangle]
pub unsafe extern "C" fn vk_log(fmt: *const c_char, args: ...) {
    extern "C" { fn _vsnprintf(buf: *mut c_char, count: usize, fmt: *const c_char, args: core::ffi::VaList<'_>) -> c_int; }
    let mut buf = [0 as c_char; 1024];
    _vsnprintf(buf.as_mut_ptr(), 1023, fmt, args);
    buf[1023] = 0;
    vkh_log_line(buf.as_ptr());
}
/// `int vkh_host_trace_on() { return modern_host_trace_on() ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn vkh_host_trace_on() -> c_int {
    extern "C" { #[link_name = "_Z20modern_host_trace_onv"] fn modern_host_trace_on() -> bool; }
    modern_host_trace_on() as c_int
}
/// `void vkh_host_trace_line(const char *line) { rs_host_trace_line(line); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_host_trace_line(line: *const c_char) {
    extern "C" { fn rs_host_trace_line(line: *const c_char); }
    rs_host_trace_line(line)
}
/// `int vkh_display_exclusive() { return modern_display_exclusive() ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn vkh_display_exclusive() -> c_int {
    extern "C" { fn rs_host_display_exclusive() -> c_int; }
    (rs_host_display_exclusive() != 0) as c_int
}
/// `int vkh_display_map(..) { bool ms = false; bool r = modern_display_map(cw, ch, scale, off_x, off_y, &ms); *menu_shift = ms ? 1 : 0; return r ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn vkh_display_map(cw: *mut c_int, ch: *mut c_int, scale: *mut f64, off_x: *mut c_int, off_y: *mut c_int, menu_shift: *mut c_int) -> c_int {
    extern "C" { fn rs_host_display_map(cw: *mut c_int, ch: *mut c_int, scale: *mut f64, off_x: *mut c_int, off_y: *mut c_int, menu_shift: *mut c_int) -> c_int; }
    let mut ms: c_int = 0;
    let r = rs_host_display_map(cw, ch, scale, off_x, off_y, &mut ms);
    *menu_shift = (ms != 0) as c_int;
    (r != 0) as c_int
}
/// `int vkh_capture_wanted() { return modern_capture_wanted() ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn vkh_capture_wanted() -> c_int {
    extern "C" { fn rs_host_display_capture_wanted() -> c_int; }
    (rs_host_display_capture_wanted() != 0) as c_int
}
/// `void vkh_capture_bgra(const unsigned char *bgra, int w, int h) { modern_capture_bgra(bgra, w, h); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_capture_bgra(bgra: *const u8, w: c_int, h: c_int) {
    extern "C" { fn rs_host_display_capture_bgra(bgra: *const u8, w: c_int, h: c_int); }
    rs_host_display_capture_bgra(bgra, w, h)
}
/// `int vkh_pix_trace_wanted() { return modern_pix_trace_wanted() ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn vkh_pix_trace_wanted() -> c_int {
    extern "C" { fn rs_pix_trace_wanted() -> i32; }
    (rs_pix_trace_wanted() != 0) as c_int
}
/// `unsigned char *vkh_pix_trace_buffer(int w, int h) { return modern_pix_trace_buffer(w, h); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_pix_trace_buffer(w: c_int, h: c_int) -> *mut u8 {
    extern "C" { fn rs_pix_trace_buffer(w: i32, h: i32) -> *mut u8; }
    rs_pix_trace_buffer(w, h)
}
/// `void vkh_pix_trace_picture(..) { modern_pix_trace_picture(px, w, h, bottom_up != 0, renderer); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_pix_trace_picture(px: *const u8, w: c_int, h: c_int, bottom_up: c_int, renderer: *const c_char) {
    extern "C" { fn rs_pix_trace_picture(px: *const u8, w: i32, h: i32, bottom_up: i32, renderer: *const c_char); }
    rs_pix_trace_picture(px, w, h, (bottom_up != 0) as i32, renderer)
}
/// `float vkh_brightness_pass_gamma(HWND wnd) { return modern_brightness_pass_gamma(wnd); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_brightness_pass_gamma(wnd: *mut c_void) -> f32 {
    extern "C" { fn rs_host_display_brightness_pass_gamma(wnd: *mut c_void) -> f32; }
    rs_host_display_brightness_pass_gamma(wnd)
}
/// `float vkh_speed_badge_factor() { return modern_speed_badge_factor(); }`
#[no_mangle]
pub unsafe extern "C" fn vkh_speed_badge_factor() -> f32 {
    extern "C" { fn rs_host_display_speed_badge_factor() -> f32; }
    rs_host_display_speed_badge_factor()
}
/// `int vkh_gr_screen_max_h() { return gr_screen.max_h; }`
#[no_mangle]
pub unsafe extern "C" fn vkh_gr_screen_max_h() -> i32 {
    extern "C" { static mut gr_screen: u8; }
    ((((&raw const gr_screen as i64) + 0x8) as *const u32).read() as i64) as i32
}
/// `void vkh_mode_invalidate() { vk_gr_opengl_get_current_mode()->invalidate(); }` (gr::Mode::invalidate: `value = -1`)
#[no_mangle]
pub unsafe extern "C" fn vkh_mode_invalidate() {
    extern "C" { fn vk_gr_opengl_get_current_mode() -> *mut u32; }
    *vk_gr_opengl_get_current_mode() = u32::MAX;
}

// vk.h's six entries.

/// `bool vk_init(HWND hwnd) { return rs_vk_init(hwnd) != 0; }`
#[no_mangle]
pub unsafe extern "C" fn vk_init(hwnd: *mut c_void) -> bool {
    extern "C" { fn rs_vk_init(hwnd: *mut c_void) -> c_int; }
    rs_vk_init(hwnd) != 0
}
/// `void vk_init_context(HWND hwnd) { rs_vk_init_context(hwnd); }`
#[no_mangle]
pub unsafe extern "C" fn vk_init_context(hwnd: *mut c_void) {
    extern "C" { fn rs_vk_init_context(hwnd: *mut c_void); }
    rs_vk_init_context(hwnd)
}
/// `void vk_gr_init(HWND hwnd) { rs_vk_gr_init(hwnd); }`
#[no_mangle]
pub unsafe extern "C" fn vk_gr_init(hwnd: *mut c_void) {
    extern "C" { fn rs_vk_gr_init(hwnd: *mut c_void); }
    rs_vk_gr_init(hwnd)
}
/// `void vk_window_active(bool active) { rs_vk_window_active(active ? 1 : 0); }`
#[no_mangle]
pub unsafe extern "C" fn vk_window_active(active: bool) {
    extern "C" { fn rs_vk_window_active(active: c_int); }
    rs_vk_window_active(active as c_int)
}
/// `void vk_gr_opengl_close() { rs_vk_gr_opengl_close(); }`
#[no_mangle]
pub unsafe extern "C" fn vk_gr_opengl_close() {
    extern "C" { fn rs_vk_gr_opengl_close(); }
    rs_vk_gr_opengl_close()
}
/// `void vk_gr_opengl_flip() { rs_vk_gr_opengl_flip(); }`
#[no_mangle]
pub unsafe extern "C" fn vk_gr_opengl_flip() {
    extern "C" { fn rs_vk_gr_opengl_flip(); }
    rs_vk_gr_opengl_flip()
}
