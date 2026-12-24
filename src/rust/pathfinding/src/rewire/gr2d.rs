//! The callbacks of modern/rust_gr2d.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_gr2d`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void gr2d_cb_print_to_console(const char *text) { print_to_console(text, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_print_to_console(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the callbacks that do work of their own; the C++ line stands above each body.

use core::ffi::{c_char, c_int, c_void};

const GR_DIRECT3D: i32 = 0x66;
const GR_GLIDE: i32 = 0x67;
/// gr_screen.mode
unsafe fn screen_mode() -> i32 {
    extern "C" { static mut gr_screen: u8; }
    (&raw const gr_screen).add(0xc).cast::<i32>().read()
}

/// `int gr_init(int w, int h, int mode, int window_mode, HWND hwnd, float far_z, bool vsync) { read_fault(); return rs_gr2d_init(w, h, mode, window_mode, hwnd, far_z, vsync); }`
/// (read_fault: `rs_gr2d_fault = exp_ini_int("Debug", "RustGr2dFault", 0);`)
#[export_name = "_Z7gr_initiiiiP6HWND__fb"]
pub unsafe extern "C" fn gr_init(w: i32, h: i32, mode: i32, window_mode: i32, hwnd: *mut c_void, far_z: f32, vsync: u8) -> i32 {
    extern "C" {
        #[link_name = "_Z11exp_ini_intPKcS0_i"] fn exp_ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int;
        static mut rs_gr2d_fault: i32;
        fn rs_gr2d_init(w: i32, h: i32, mode: i32, window_mode: i32, hwnd: *mut c_void, far_z: f32, vsync: u8) -> i32;
    }
    rs_gr2d_fault = exp_ini_int(c"Debug".as_ptr(), c"RustGr2dFault".as_ptr(), 0);
    rs_gr2d_init(w, h, mode, window_mode, hwnd, far_z, vsync)
}

/// `void gr2d_cb_gl_set_antialias(bool on) { gr_opengl_set_antialias(on); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_gl_set_antialias(on: u8) {
    extern "C" { #[link_name = "_Z23gr_opengl_set_antialiasb"] fn gr_opengl_set_antialias(on: bool); }
    gr_opengl_set_antialias(on != 0)
}

/// `void gr2d_cb_other_deactivate() { gr_glide_deactivate(); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_deactivate() {
    extern "C" { #[link_name = "_Z19gr_glide_deactivatev"] fn glide(); }
    glide()
}

/// `void gr2d_cb_other_init(HWND hwnd) { OTHER(gr_d3d_init(hwnd), gr_glide_init(hwnd)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_init(hwnd: *mut c_void) {
    extern "C" {
        #[link_name = "_Z11gr_d3d_initP6HWND__"] fn d3d(hwnd: *mut c_void);
        #[link_name = "_Z13gr_glide_initP6HWND__"] fn glide(hwnd: *mut c_void);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(hwnd),
        GR_GLIDE => glide(hwnd),
        _ => {},
    }
}

/// `void gr2d_cb_other_close() { OTHER(gr_d3d_close_thunk(), gr_glide_close()) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_close() {
    extern "C" {
        #[link_name = "_Z18gr_d3d_close_thunkv"] fn d3d();
        #[link_name = "_Z14gr_glide_closev"] fn glide();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => {},
    }
}

/// `void gr2d_cb_other_flip() { OTHER(gr_d3d_flip_thunk(), gr_glide_flip()) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_flip() {
    extern "C" {
        #[link_name = "_Z17gr_d3d_flip_thunkv"] fn d3d();
        #[link_name = "_Z13gr_glide_flipv"] fn glide();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => {},
    }
}

/// `void gr2d_cb_other_clear() { OTHER(gr_d3d_clear(), gr_glide_clear()) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_clear() {
    extern "C" {
        #[link_name = "_Z12gr_d3d_clearv"] fn d3d();
        #[link_name = "_Z14gr_glide_clearv"] fn glide();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => {},
    }
}

/// `void gr2d_cb_other_zbuffer_clear() { OTHER(gr_d3d_zbuffer_clear(), gr_glide_zbuffer_clear()) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_zbuffer_clear() {
    extern "C" {
        #[link_name = "_Z20gr_d3d_zbuffer_clearv"] fn d3d();
        #[link_name = "_Z22gr_glide_zbuffer_clearv"] fn glide();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => {},
    }
}

/// `void gr2d_cb_other_set_viewport() { OTHER(gr_d3d_set_viewport(), gr_glide_set_viewport()) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_set_viewport() {
    extern "C" {
        #[link_name = "_Z19gr_d3d_set_viewportv"] fn d3d();
        #[link_name = "_Z21gr_glide_set_viewportv"] fn glide();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => {},
    }
}

/// `void gr2d_cb_other_set_color() { OTHER(gr_d3d_set_color(), (void)0) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_set_color() {
    extern "C" {
        #[link_name = "_Z16gr_d3d_set_colorv"] fn d3d();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        _ => {},
    }
}

/// `void gr2d_cb_other_set_gamma() { OTHER(gr_d3d_set_gamma(), gr_glide_set_gamma()) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_set_gamma() {
    extern "C" {
        #[link_name = "_Z16gr_d3d_set_gammav"] fn d3d();
        #[link_name = "_Z18gr_glide_set_gammav"] fn glide();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => {},
    }
}

/// `void gr2d_cb_other_page_in(int bm, int flags) { OTHER(gr_d3d_page_in(bm), gr_glide_page_in(bm, flags)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_page_in(bm: i32, flags: i32) {
    extern "C" {
        #[link_name = "_Z14gr_d3d_page_ini"] fn d3d(bm: i32);
        #[link_name = "_Z16gr_glide_page_inii"] fn glide(bm: i32, flags: i32);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(bm),
        GR_GLIDE => glide(bm, flags),
        _ => {},
    }
}

/// `void gr2d_cb_other_mark_texture_dirty(int bm) { OTHER(gr_d3d_mark_texture_dirty(bm), gr_glide_mark_texture_dirty(bm)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_mark_texture_dirty(bm: i32) {
    extern "C" {
        #[link_name = "_Z25gr_d3d_mark_texture_dirtyi"] fn d3d(bm: i32);
        #[link_name = "_Z27gr_glide_mark_texture_dirtyi"] fn glide(bm: i32);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(bm),
        GR_GLIDE => glide(bm),
        _ => {},
    }
}

/// `void gr2d_cb_other_tcache_flush() { OTHER(gr_d3d_tcache_flush(), gr_glide_tcache_flush()) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_tcache_flush() {
    extern "C" {
        #[link_name = "_Z19gr_d3d_tcache_flushv"] fn d3d();
        #[link_name = "_Z21gr_glide_tcache_flushv"] fn glide();
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => {},
    }
}

/// `void gr2d_cb_other_tcache_free(int bm) { OTHER(gr_d3d_tcache_free(bm), gr_glide_tcache_free(bm)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_tcache_free(bm: i32) {
    extern "C" {
        #[link_name = "_Z18gr_d3d_tcache_freei"] fn d3d(bm: i32);
        #[link_name = "_Z20gr_glide_tcache_freei"] fn glide(bm: i32);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(bm),
        GR_GLIDE => glide(bm),
        _ => {},
    }
}

/// `void gr2d_cb_other_set_fog(int set_range) { OTHER(gr_d3d_set_fog(set_range), gr_glide_set_fog(set_range)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_set_fog(set_range: i32) {
    extern "C" {
        #[link_name = "_Z14gr_d3d_set_fogi"] fn d3d(set_range: i32);
        #[link_name = "_Z16gr_glide_set_fogi"] fn glide(set_range: i32);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(set_range),
        GR_GLIDE => glide(set_range),
        _ => {},
    }
}

/// `void gr2d_cb_other_set_antialias(bool on) { OTHER(gr_d3d_set_antialias(on), gr_glide_set_antialias(on)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_set_antialias(on: u8) {
    extern "C" {
        #[link_name = "_Z20gr_d3d_set_antialiasb"] fn d3d(on: u8);
        #[link_name = "_Z22gr_glide_set_antialiasb"] fn glide(on: u8);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(on),
        GR_GLIDE => glide(on),
        _ => {},
    }
}

/// `void gr2d_cb_other_set_alpha_test(bool enable) { OTHER(gr_d3d_set_alpha_test(enable), gr_glide_set_alpha_test(enable)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_set_alpha_test(enable: u8) {
    extern "C" {
        #[link_name = "_Z21gr_d3d_set_alpha_testb"] fn d3d(enable: u8);
        #[link_name = "_Z23gr_glide_set_alpha_testb"] fn glide(enable: u8);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(enable),
        GR_GLIDE => glide(enable),
        _ => {},
    }
}

/// `void gr2d_cb_other_bitmap(..) { OTHER(gr_d3d_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode)), gr_glide_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode))) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_bitmap(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32) {
    extern "C" {
        #[link_name = "_Z13gr_d3d_bitmapiiiiiiiiiN2gr4ModeE"] fn d3d(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
        #[link_name = "_Z15gr_glide_bitmapiiiiiiiiiN2gr4ModeE"] fn glide(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(bm, x, y, w, h, sx, sy, sw, sh, mode),
        GR_GLIDE => glide(bm, x, y, w, h, sx, sy, sw, sh, mode),
        _ => {},
    }
}

/// `void gr2d_cb_other_line(..) { OTHER(gr_d3d_line(x1, y1, x2, y2, mode_of(mode)), gr_glide_line(x1, y1, x2, y2, mode_of(mode))) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32) {
    extern "C" {
        #[link_name = "_Z11gr_d3d_lineffffN2gr4ModeE"] fn d3d(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
        #[link_name = "_Z13gr_glide_lineffffN2gr4ModeE"] fn glide(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(x1, y1, x2, y2, mode),
        GR_GLIDE => glide(x1, y1, x2, y2, mode),
        _ => {},
    }
}

/// `void gr2d_cb_other_tmapper(..) { OTHER(gr_d3d_tmapper(nv, verts, mode_of(mode)), gr_glide_tmapper(nv, verts, mode_of(mode))) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_tmapper(nv: i32, verts: *mut c_void, mode: u32) {
    extern "C" {
        #[link_name = "_Z14gr_d3d_tmapperiPP9gr_vertexN2gr4ModeE"] fn d3d(nv: i32, verts: *mut c_void, mode: u32);
        #[link_name = "_Z16gr_glide_tmapperiPP9gr_vertexN2gr4ModeE"] fn glide(nv: i32, verts: *mut c_void, mode: u32);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(nv, verts, mode),
        GR_GLIDE => glide(nv, verts, mode),
        _ => {},
    }
}

/// `void gr2d_cb_other_tmapper_multipass(..) { OTHER(gr_d3d_tmapper_multipass(nv, verts, npasses, passes), gr_glide_tmapper_multitexture(nv, verts, npasses, passes)) }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_tmapper_multipass(nv: i32, verts: *mut c_void, npasses: i32, passes: *mut c_void) {
    extern "C" {
        #[link_name = "_Z24gr_d3d_tmapper_multipassiPP19gr_multipass_vertexiP15gr_tmapper_pass"] fn d3d(nv: i32, verts: *mut c_void, npasses: i32, passes: *mut c_void);
        #[link_name = "_Z29gr_glide_tmapper_multitextureiPP19gr_multipass_vertexiP15gr_tmapper_pass"] fn glide(nv: i32, verts: *mut c_void, npasses: i32, passes: *mut c_void);
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(nv, verts, npasses, passes),
        GR_GLIDE => glide(nv, verts, npasses, passes),
        _ => {},
    }
}

/// `int gr2d_cb_other_read_backbuffer(..) { OTHER(return gr_d3d_read_backbuffer(x, y, w, h, buf), return gr_glide_read_backbuffer(x, y, w, h, buf)) return 0; }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_read_backbuffer(x: i32, y: i32, w: i32, h: i32, buf: *mut c_void) -> i32 {
    extern "C" {
        #[link_name = "_Z22gr_d3d_read_backbufferiiiiPv"] fn d3d(x: i32, y: i32, w: i32, h: i32, buf: *mut c_void) -> i32;
        #[link_name = "_Z24gr_glide_read_backbufferiiiiPv"] fn glide(x: i32, y: i32, w: i32, h: i32, buf: *mut c_void) -> i32;
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(x, y, w, h, buf),
        GR_GLIDE => glide(x, y, w, h, buf),
        _ => 0,
    }
}

/// `bool gr2d_cb_other_is_mode_supported(gr::Mode *mode) { OTHER(return gr_d3d_is_mode_supported(mode), return gr_glide_is_mode_supported(mode)) return false; }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_is_mode_supported(mode: *mut u32) -> u8 {
    extern "C" {
        #[link_name = "_Z24gr_d3d_is_mode_supportedPN2gr4ModeE"] fn d3d(mode: *mut u32) -> u8;
        #[link_name = "_Z26gr_glide_is_mode_supportedPN2gr4ModeE"] fn glide(mode: *mut u32) -> u8;
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(mode),
        GR_GLIDE => glide(mode),
        _ => 0,
    }
}

/// `int gr2d_cb_other_get_video_memory_mb() { OTHER(return gr_d3d_get_video_memory_mb(), return gr_glide_get_video_memory_mb()) return 0; }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_other_get_video_memory_mb() -> i32 {
    extern "C" {
        #[link_name = "_Z26gr_d3d_get_video_memory_mbv"] fn d3d() -> i32;
        #[link_name = "_Z28gr_glide_get_video_memory_mbv"] fn glide() -> i32;
    }
    match screen_mode() {
        GR_DIRECT3D => d3d(),
        GR_GLIDE => glide(),
        _ => 0,
    }
}

/// `int gr2d_cb_bm_create(int format, int w, int h, ushort *bits) { return bm_create(format, w, h, bits, NULL, -1); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_bm_create(format: i32, w: i32, h: i32, bits: *mut u16) -> i32 {
    extern "C" { fn rs_bitmaps_create(format: i32, w: i32, h: i32, data: *mut u16, palette: *mut u8, a6: i32) -> i32; }
    rs_bitmaps_create(format, w, h, bits, core::ptr::null_mut(), -1)
}

/// `bool gr2d_cb_font_read_file(const char *name, Font *f) { return gr_font_read_file(name, f); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_font_read_file(name: *const c_char, f: *mut c_void) -> u8 {
    extern "C" { fn rs_path_assets_gr_font_read_file(name: *const c_char, fo: *mut c_void) -> bool; }
    rs_path_assets_gr_font_read_file(name, f) as u8
}

/// The size of `new T[n]` for a T of `size` bytes: a negative n asks for size_t's -1, as the C++ compiler has it.
fn array_size(n: i32, size: u64) -> u64 {
    if n < 0 { u64::MAX } else { n as u64 * size }
}
extern "C" { fn rs_allocators_new(size: u64) -> *mut c_void; }
/// `ushort *gr2d_cb_new_u16(int n) { return new ushort[n]; }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_new_u16(n: i32) -> *mut u16 {
    rs_allocators_new(array_size(n, 2)).cast()
}
/// `int *gr2d_cb_new_int(int n) { return new int[n]; }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_new_int(n: i32) -> *mut i32 {
    rs_allocators_new(array_size(n, 4)).cast()
}

extern "C" { static mut string_buffer: [c_char; 0]; }
/// `print_to_console(string_buffer, 0);`
unsafe fn print_buffer() {
    gr2d_cb_print_to_console((&raw mut string_buffer).cast());
}
/// `void gr2d_cb_cmd_help_float(const char *cmd, const char *var) { sprintf(string_buffer, "Usage: %s [float]\nSets %s to the specified value.\n", cmd, var); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_cmd_help_float(cmd: *const c_char, var: *const c_char) {
    crate::glue::cfmt::sprintf!((&raw mut string_buffer).cast(), c"Usage: %s [float]\nSets %s to the specified value.\n".as_ptr(), cmd, var);
    print_buffer();
}
/// `void gr2d_cb_cmd_status_float(const char *cmd, float v) { sprintf(string_buffer, "%s is %f\n", cmd, v); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_cmd_status_float(cmd: *const c_char, v: f32) {
    crate::glue::cfmt::sprintf!((&raw mut string_buffer).cast(), c"%s is %f\n".as_ptr(), cmd, v as f64);
    print_buffer();
}
/// `void gr2d_cb_cmd_help_bool(const char *cmd, const char *var) { sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n", cmd, var); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_cmd_help_bool(cmd: *const c_char, var: *const c_char) {
    crate::glue::cfmt::sprintf!((&raw mut string_buffer).cast(), c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(), cmd, var);
    print_buffer();
}
/// `void gr2d_cb_cmd_status_bool(const char *cmd, int v) { sprintf(string_buffer, "%s is %s\n", cmd, v ? "TRUE" : "FALSE"); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_cmd_status_bool(cmd: *const c_char, v: i32) {
    crate::glue::cfmt::sprintf!((&raw mut string_buffer).cast(), c"%s is %s\n".as_ptr(), cmd, if v != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() });
    print_buffer();
}

/// `bool gr2d_cb_dualhead_env() { char value[32]; DWORD len = GetEnvironmentVariableA("SST_DUALHEAD", value, 31); return len >= 1 && atoi(value) != 0; }`
/// (a longer value: the function returns the size it needs and value is left as it was, not written; zero here)
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_dualhead_env() -> u8 {
    extern "system" { fn GetEnvironmentVariableA(name: *const c_char, buffer: *mut c_char, size: u32) -> u32; }
    let mut value = [0 as c_char; 32];
    let len = GetEnvironmentVariableA(c"SST_DUALHEAD".as_ptr(), value.as_mut_ptr(), 31);
    (len >= 1 && crate::glue::cfmt::atoi(value.as_ptr()) != 0) as u8
}

/// `void gr2d_cb_error(int which) { switch (which) { case 0: VSDK_ERROR(GR_CPP, 0x183, ..); case 1: VSDK_ERROR(GR_FONT_CPP, 676, ..); default: VSDK_ERROR(GR_FONT_CPP, 731, ..); } }`
/// (VSDK_ERROR is `for (;;) DebugError(..)`, so no case falls into the next)
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_error(which: i32) -> ! {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: c_int, msg: *const c_char); }
    const GR_CPP: *const c_char = c"D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr.cpp".as_ptr();
    const GR_FONT_CPP: *const c_char = c"D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr_font.cpp".as_ptr();
    let (file, line, msg) = match which {
        0 => (GR_CPP, 0x183, c"Invalid window_mode passed to gr_init\n".as_ptr()),
        1 => (GR_FONT_CPP, 676, c"Too many fonts!\nSee John, or change MAX_FONTS in Graphics\\Font.h\n".as_ptr()),
        _ => (GR_FONT_CPP, 731, c"Font too big!\n".as_ptr()),
    };
    loop {
        rs_mem_time_DebugError(file, line, msg);
    }
}

// gr_init's window calls.

/// `bool gr2d_cb_modern_window(HWND hwnd) { if (!modern_host()) return false; modern_window_setup(hwnd); return true; }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_modern_window(hwnd: *mut c_void) -> u8 {
    extern "C" {
        #[cfg_attr(not(feature = "retired_host_display"), link_name = "_Z19modern_window_setupP6HWND__")]
        #[cfg_attr(feature = "retired_host_display", link_name = "rs_host_display_window_setup")]
        fn modern_window_setup(hwnd: *mut c_void);
    }
    if crate::host_api::host() == 0 {
        return 0;
    }
    modern_window_setup(hwnd);
    1
}

#[link(name = "user32")]
extern "system" {
    fn AdjustWindowRect(rect: *mut [i32; 4], style: u32, menu: i32) -> i32;
    fn SystemParametersInfoA(action: u32, param: u32, data: *mut c_void, ini: u32) -> i32;
    fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
    fn SetWindowLongA(hwnd: *mut c_void, index: i32, value: i32) -> i32;
    fn SetWindowPos(hwnd: *mut c_void, after: *mut c_void, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn SetActiveWindow(hwnd: *mut c_void) -> *mut c_void;
    fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
}
/// `void gr2d_cb_adjust_window_rect(RECT *rect) { AdjustWindowRect(rect, WS_CAPTION, FALSE); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_adjust_window_rect(rect: *mut [i32; 4]) {
    AdjustWindowRect(rect, 0x00c0_0000, 0);
}
/// `void gr2d_cb_work_area(RECT *work) { SystemParametersInfoA(SPI_GETWORKAREA, 0, work, 0); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_work_area(rect: *mut [i32; 4]) {
    SystemParametersInfoA(0x30, 0, rect.cast(), 0);
}
/// `void gr2d_cb_show_window(HWND hwnd) { ShowWindow(hwnd, SW_SHOWNORMAL); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_show_window(hwnd: *mut c_void) {
    ShowWindow(hwnd, 1);
}
/// `void gr2d_cb_set_window_style(HWND hwnd, bool ex, unsigned style) { SetWindowLongA(hwnd, ex ? GWL_EXSTYLE : GWL_STYLE, (LONG)style); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_set_window_style(hwnd: *mut c_void, ex: u8, style: u32) {
    SetWindowLongA(hwnd, if ex != 0 { -20 } else { -16 }, style as i32);
}
/// `void gr2d_cb_set_window_pos(HWND hwnd, bool topmost, ..) { SetWindowPos(hwnd, topmost ? HWND_TOPMOST : HWND_NOTOPMOST, x, y, w, h, flags); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_set_window_pos(hwnd: *mut c_void, topmost: u8, x: i32, y: i32, w: i32, h: i32, flags: u32) {
    let after = if topmost != 0 { -1isize } else { -2 };
    SetWindowPos(hwnd, after as usize as *mut c_void, x, y, w, h, flags);
}
/// `void gr2d_cb_activate_window(HWND hwnd) { SetActiveWindow(hwnd); SetForegroundWindow(hwnd); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_activate_window(hwnd: *mut c_void) {
    SetActiveWindow(hwnd);
    SetForegroundWindow(hwnd);
}
/// `int gr2d_cb_screen_metric(bool height) { return GetSystemMetrics(height ? SM_CYSCREEN : SM_CXSCREEN); }`
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_screen_metric(height: u8) -> i32 {
    GetSystemMetrics((height != 0) as i32)
}
