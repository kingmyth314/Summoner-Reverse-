//! The callbacks of modern/rust_gl_backend.cpp as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with
//! `retired_gl_backend`, under which the whole glue file is empty. The C++ line stands above each body.
use core::ffi::{c_char, c_int, c_void};

extern "C" {
    static mut gl_hdc: *mut c_void;
    static mut gl_hwnd: *mut c_void;
    static mut gl_hglrc: *mut c_void;
    static mut gl_pixel_format: i32;
    static mut string_buffer: [c_char; 0];
    fn exit(code: c_int) -> !;
}
#[link(name = "user32")]
extern "system" {
    fn GetDC(hwnd: *mut c_void) -> *mut c_void;
    fn ReleaseDC(hwnd: *mut c_void, dc: *mut c_void) -> i32;
    fn GetClientRect(hwnd: *mut c_void, rect: *mut [i32; 4]) -> i32;
    fn ClientToScreen(hwnd: *mut c_void, point: *mut [i32; 2]) -> i32;
    fn MessageBoxA(hwnd: *mut c_void, text: *const c_char, caption: *const c_char, ty: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn DescribePixelFormat(dc: *mut c_void, format: i32, bytes: u32, pfd: *mut u8) -> i32;
}
#[link(name = "opengl32")]
extern "system" {
    fn wglMakeCurrent(dc: *mut c_void, rc: *mut c_void) -> i32;
    fn wglCreateContext(dc: *mut c_void) -> *mut c_void;
    fn wglDeleteContext(rc: *mut c_void) -> i32;
    fn wglGetProcAddress(name: *const c_char) -> *const c_void;
}

/// `static void read_fault() { rs_gl_backend_fault = exp_ini_int("Debug", "RustGlBackendFault", 0); }`
unsafe fn read_fault() {
    extern "C" {
        #[link_name = "_Z11exp_ini_intPKcS0_i"] fn exp_ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int;
        static mut rs_gl_backend_fault: i32;
    }
    rs_gl_backend_fault = exp_ini_int(c"Debug".as_ptr(), c"RustGlBackendFault".as_ptr(), 0);
}
/// `void gr_opengl_init_context_gl(HWND hwnd) { read_fault(); rs_gl_backend_init_context(hwnd); }`
#[export_name = "_Z25gr_opengl_init_context_glP6HWND__"]
pub unsafe extern "C" fn gr_opengl_init_context_gl(hwnd: *mut c_void) {
    extern "C" { fn rs_gl_backend_init_context(hwnd: *mut c_void); }
    read_fault();
    rs_gl_backend_init_context(hwnd)
}
/// `void gr_opengl_init_gl(HWND hwnd) { read_fault(); rs_gl_backend_init(hwnd); }`
#[export_name = "_Z17gr_opengl_init_glP6HWND__"]
pub unsafe extern "C" fn gr_opengl_init_gl(hwnd: *mut c_void) {
    extern "C" { fn rs_gl_backend_init(hwnd: *mut c_void); }
    read_fault();
    rs_gl_backend_init(hwnd)
}

/// `void gl_backend_cb_read_packed_pixels() { os_registry_read_dword(NULL, "PackedPixels", (DWORD *)&gr_opengl_packed_pixels, 1); }`
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_read_packed_pixels() {
    extern "C" {
        static mut gr_opengl_packed_pixels: u32;
        fn rs_files_reg_read_dword(subkey: *const c_char, name: *const c_char, out: *mut u32, default: u32) -> c_int;
    }
    rs_files_reg_read_dword(core::ptr::null(), c"PackedPixels".as_ptr(), &raw mut gr_opengl_packed_pixels, 1);
}

/// `void gl_backend_cb_exit(int code) { exit(code); }`
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_exit(code: i32) {
    exit(code)
}

/// `void gl_backend_cb_message(int which, int n) { sprintf(string_buffer, which ? "Couldn't lock bitmap %d\n" : "WARNING: VRAM is at %d instead of zero after flushing!\n", n); }`
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_message(which: i32, n: i32) {
    let fmt = if which != 0 { c"Couldn't lock bitmap %d\n" } else { c"WARNING: VRAM is at %d instead of zero after flushing!\n" };
    crate::glue::cfmt::sprintf!((&raw mut string_buffer).cast(), fmt.as_ptr(), n);
}

/// `void gl_backend_cb_swap_buffers() { gl_backend_w_swap_buffers(gl_hdc); }` (modern_swap_buffers)
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_swap_buffers() {
    extern "C" {
        #[cfg_attr(not(feature = "retired_host_display"), link_name = "_Z19modern_swap_buffersP5HDC__")]
        #[cfg_attr(feature = "retired_host_display", link_name = "rs_host_display_swap_buffers")]
        fn modern_swap_buffers(dc: *mut c_void) -> i32;
    }
    modern_swap_buffers(gl_hdc);
}

/// `void *gl_backend_cb_get_proc(int client) { return (void *)wglGetProcAddress(client ? "glClientActiveTextureARB" : "glActiveTextureARB"); }`
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_get_proc(client: i32) -> *const c_void {
    wglGetProcAddress(if client != 0 { c"glClientActiveTextureARB".as_ptr() } else { c"glActiveTextureARB".as_ptr() })
}

/// `void gl_backend_cb_no_multitexture() { MessageBoxA(NULL, "OpenGl Driver or Card does not support multitexturing\n", "Error", MB_OK); }`
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_no_multitexture() {
    MessageBoxA(core::ptr::null_mut(), c"OpenGl Driver or Card does not support multitexturing\n".as_ptr(), c"Error".as_ptr(), 0);
}

/// ```text
/// void gl_backend_cb_attach_window(HWND hwnd) {
///     RECT rect;
///     if (gl_hdc) { wglMakeCurrent(NULL, NULL); ReleaseDC(gl_hwnd, gl_hdc); }
///     gl_hwnd = hwnd; gl_hdc = GetDC(hwnd); GetClientRect(gl_hwnd, &rect);
///     ClientToScreen(hwnd, (POINT *)&rect.left); ClientToScreen(hwnd, (POINT *)&rect.right);
///     if (!gr_opengl_set_pixel_format(gl_hdc)) exit(1);
///     if (!gl_hglrc) gl_hglrc = wglCreateContext(gl_hdc);
///     wglMakeCurrent(gl_hdc, gl_hglrc);
/// }
/// ```
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_attach_window(hwnd: *mut c_void) {
    extern "C" { #[link_name = "_Z26gr_opengl_set_pixel_formatP5HDC__"] fn gr_opengl_set_pixel_format(dc: *mut c_void) -> i32; }
    let mut rect = [0i32; 4];
    if !gl_hdc.is_null() {
        wglMakeCurrent(core::ptr::null_mut(), core::ptr::null_mut());
        ReleaseDC(gl_hwnd, gl_hdc);
    }
    gl_hwnd = hwnd;
    gl_hdc = GetDC(hwnd);
    GetClientRect(gl_hwnd, &mut rect);
    ClientToScreen(hwnd, (&raw mut rect).cast());
    ClientToScreen(hwnd, (&raw mut rect).cast::<[i32; 2]>().add(1));
    if gr_opengl_set_pixel_format(gl_hdc) == 0 {
        exit(1);
    }
    if gl_hglrc.is_null() {
        gl_hglrc = wglCreateContext(gl_hdc);
    }
    wglMakeCurrent(gl_hdc, gl_hglrc);
}

/// `void gl_backend_cb_describe_pixel_format() { PIXELFORMATDESCRIPTOR pfd; DescribePixelFormat(gl_hdc, gl_pixel_format, sizeof(pfd), &pfd); }`
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_describe_pixel_format() {
    let mut pfd = [0u32; 10]; // PIXELFORMATDESCRIPTOR: 40 bytes
    DescribePixelFormat(gl_hdc, gl_pixel_format, 40, pfd.as_mut_ptr().cast());
}

/// `void gl_backend_cb_close_context() { wglMakeCurrent(NULL, NULL); wglDeleteContext(gl_hglrc); ReleaseDC(gl_hwnd, gl_hdc); }`
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_close_context() {
    wglMakeCurrent(core::ptr::null_mut(), core::ptr::null_mut());
    wglDeleteContext(gl_hglrc);
    ReleaseDC(gl_hwnd, gl_hdc);
}

/// `void gl_backend_cb_error(int which) { if (which == 0) VSDK_ERROR(GR_OPENGL_CPP, 0x291, ..); VSDK_ERROR(GR_OPENGL_CPP, 0x29c, ..); }`
/// (VSDK_ERROR is `for (;;) DebugError(..)`)
#[no_mangle]
pub unsafe extern "C" fn gl_backend_cb_error(which: i32) {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: c_int, msg: *const c_char); }
    let (line, msg) = if which == 0 {
        (0x291, c"OpenGl can only be used in windowed modes for now.\n")
    } else {
        (0x29c, c"Invalid window_mode passed to gr_direct3d_init\n")
    };
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\vsdk\\gr\\opengl\\gr_opengl.cpp".as_ptr(), line, msg.as_ptr());
    }
}
