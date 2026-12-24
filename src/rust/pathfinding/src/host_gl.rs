//! host_gl: the OpenGL shims' forwarding in Rust (round 14 stage 2, gl2, 2026-12-22; src/rust/notes/gl_host.md). Define
//! `RUST_HOST_GL`, cargo feature `host_gl`.
//!
//! The 47 `gl_shim_*` entry points of `include/modern/gl_shims.h` (the X-macro `GL_SHIM_VOID_ENTRIES`), `gl_shim_glGetString`
//! and `gr_opengl_set_pixel_format` (`vsdk/gr_opengl.cpp`, 0x54f680). The public C names are these (`host-cnames.md`): every
//! caller, the C++ units and the Rust ports alike, keeps calling them. Each picks `[Debug] RustHost`:
//! - 0: the C++ shim, now `cpp_gl_shim_<name>` in `modern/gl_shims.cpp` (whole, the reference);
//! - 1: `gl_shim_pre_<name>` (C++: the record of both GlTrace writers and of the check-mode recorder, exactly the part of the
//!   C++ shim before its call; 0 back means a replay, whose call is not made), then the call itself, through `windows-sys`
//!   (opengl32.dll's OpenGL 1.1), the two ARB pointers that `gl_init_multitexture` took from `wglGetProcAddress`, or the
//!   host's `modern_gl_viewport` / `modern_gl_read_pixels`; then the answers to the recorder (`gl_shim_post_*`).
//!
//! Since round 15 (harness, 2026-12-23) the Rust writer is fed here (`trace_on`, `gl_trace_frame`), not by the C++ record, and under
//! `retired_gl_trace` there is no C++ record at all.
//!
//! In round 14 the instruments (GlTrace in both writers, the recorder) did not move: they are the witness of the
//! forwarding, with PixTrace and the captures, which see what the calls drew.
//!
//! The rehearsal (`--retire host_gl`, feature `retired_host_gl`): no `cpp_*`, the Rust body only.
#![allow(non_snake_case, clashing_extern_declarations, static_mut_refs)]

use core::ffi::{c_int, c_void};
use core::sync::atomic::{AtomicI32, Ordering};
use windows_sys::Win32::Graphics::Gdi::HDC;
use windows_sys::Win32::Graphics::OpenGL as gl;

// The pure parts (the planted faults, the descriptor), compiled alone for `cargo test` (no C++ to link there).
#[path = "host_gl/pure.rs"]
pub mod pure;
use pure::pixel_format_request;

// ---- the C++ ------------------------------------------------------------------------------------------------------------
// The C++ record (the C++ GlTrace writer's and the check-mode recorder's); neither is in the `--retire gl_trace` exe.
#[no_mangle]
pub static mut gl_shim_clears: u32 = 0;
extern "C" {
    /// vsdk/gr_opengl.cpp's (or the data group's) two pointers, set by gl_init_multitexture from wglGetProcAddress.
    static mut gl_active_texture_arb: *const c_void;
    static mut gl_client_active_texture_arb: *const c_void;
    /// vsdk/gr_opengl.cpp (0x2f13358).
    static mut gl_pixel_format: i32;

    // modern/display.cpp, by their C++ symbols (the display lane keeps them).
    #[link_name = "rs_host_display_gl_viewport"]
    fn modern_gl_viewport(x: c_int, y: c_int, w: c_int, h: c_int);
    #[link_name = "rs_host_display_gl_read_pixels"]
    fn modern_gl_read_pixels(x: c_int, y: c_int, w: c_int, h: c_int, format: u32, type_: u32, data: *mut c_void);
}
extern "system" {
    #[link_name = "rs_host_display_choose_pixel_format"]
    fn modern_choose_pixel_format(dc: HDC, pfd: *const gl::PIXELFORMATDESCRIPTOR) -> c_int;
}

// ---- the Rust GlTrace writer's entry (round 15, harness; src/rust/notes/harness_r15.md) -------------------------------------
/// Whether the Rust writer logs. In the `--retire gl_trace` build the first call opens its file; else the C++ record before each
/// call (or cpp_gl_trace_frame) has done so in gls_init, by `[Debug] RustTraces`.
#[inline]
unsafe fn trace_on() -> bool {
    {
        static STARTED: AtomicI32 = AtomicI32::new(0);
        if STARTED.load(Ordering::Relaxed) == 0 {
            STARTED.store(1, Ordering::Relaxed);
            crate::gl_trace::rs_gl_trace_init();
        }
    }
    crate::gl_trace::on()
}

/// `gl_trace_frame`, once per game frame: the C++ writer's line, then the Rust's.
#[no_mangle]
pub unsafe extern "C" fn gl_trace_frame() {
    if trace_on() {
        crate::gl_trace::rs_gl_trace_frame();
    }
}


// ---- the 47 shims -----------------------------------------------------------------------------------------------------
// shim!(public, trace, (params), body): GlTrace's line, then the call.
macro_rules! shim {
    ($name:ident, $rec:ident, ($($p:ident : $t:ty),*), $body:block) => {
        #[no_mangle]
        pub unsafe extern "C" fn $name($($p: $t),*) {
            if trace_on() {
                crate::gl_trace::$rec($($p),*);
            }
            $body
        }
    };
}

shim!(gl_shim_glAlphaFunc, rs_gl_trace_glAlphaFunc, (func: u32, r: f32), { gl::glAlphaFunc(func, r) });
shim!(gl_shim_glArrayElement, rs_gl_trace_glArrayElement, (i: i32), { gl::glArrayElement(i) });
shim!(gl_shim_glBegin, rs_gl_trace_glBegin, (mode: u32), { gl::glBegin(mode) });
shim!(gl_shim_glBindTexture, rs_gl_trace_glBindTexture, (target: u32, texture: u32), {
    gl::glBindTexture(target, texture)
});
shim!(gl_shim_glBlendFunc, rs_gl_trace_glBlendFunc, (sfactor: u32, dfactor: u32), {
    gl::glBlendFunc(sfactor, dfactor)
});
shim!(gl_shim_glClear, rs_gl_trace_glClear, (mask: u32), {
    gl_shim_clears = gl_shim_clears.wrapping_add(1);
    gl::glClear(mask)
});
shim!(gl_shim_glClearDepth, rs_gl_trace_glClearDepth, (depth: f64), { gl::glClearDepth(depth) });
shim!(gl_shim_glColor4ub, rs_gl_trace_glColor4ub, (r: u8, g: u8, b: u8, a: u8), {
    gl::glColor4ub(r, g, b, a)
});
shim!(gl_shim_glColor4ubv, rs_gl_trace_glColor4ubv, (v: *const u8), { gl::glColor4ubv(v) });
shim!(gl_shim_glColorPointer, rs_gl_trace_glColorPointer,
    (size: i32, type_: u32, stride: i32, p: *const c_void), { gl::glColorPointer(size, type_, stride, p) });
shim!(gl_shim_glCullFace, rs_gl_trace_glCullFace, (mode: u32), { gl::glCullFace(mode) });
shim!(gl_shim_glDeleteTextures, rs_gl_trace_glDeleteTextures, (n: i32, textures: *const u32), {
    gl::glDeleteTextures(n, textures)
});
shim!(gl_shim_glDepthFunc, rs_gl_trace_glDepthFunc, (func: u32), { gl::glDepthFunc(func) });
shim!(gl_shim_glDepthMask, rs_gl_trace_glDepthMask, (flag: u8), { gl::glDepthMask(flag) });
shim!(gl_shim_glDepthRange, rs_gl_trace_glDepthRange, (z_near: f64, z_far: f64), {
    gl::glDepthRange(z_near, z_far)
});
shim!(gl_shim_glDisable, rs_gl_trace_glDisable, (cap: u32), { gl::glDisable(cap) });
shim!(gl_shim_glDisableClientState, rs_gl_trace_glDisableClientState, (array: u32), {
    gl::glDisableClientState(array)
});
shim!(gl_shim_glDrawArrays, rs_gl_trace_glDrawArrays, (mode: u32, first: i32, count: i32), {
    gl::glDrawArrays(mode, first, count)
});
shim!(gl_shim_glDrawElements, rs_gl_trace_glDrawElements,
    (mode: u32, count: i32, type_: u32, indices: *const c_void), { gl::glDrawElements(mode, count, type_, indices) });
shim!(gl_shim_glEnable, rs_gl_trace_glEnable, (cap: u32), { gl::glEnable(cap) });
shim!(gl_shim_glEnableClientState, rs_gl_trace_glEnableClientState, (array: u32), {
    gl::glEnableClientState(array)
});
shim!(gl_shim_glEnd, rs_gl_trace_glEnd, (), { gl::glEnd() });
shim!(gl_shim_glFinish, rs_gl_trace_glFinish, (), { gl::glFinish() });
shim!(gl_shim_glFogf, rs_gl_trace_glFogf, (pname: u32, param: f32), { gl::glFogf(pname, param) });
shim!(gl_shim_glFogfv, rs_gl_trace_glFogfv, (pname: u32, params: *const f32), { gl::glFogfv(pname, params) });
shim!(gl_shim_glFogi, rs_gl_trace_glFogi, (pname: u32, param: i32), { gl::glFogi(pname, param) });
shim!(gl_shim_glGetIntegerv, rs_gl_trace_glGetIntegerv, (pname: u32, params: *mut i32), {
    gl::glGetIntegerv(pname, params);
});
shim!(gl_shim_glHint, rs_gl_trace_glHint, (target: u32, mode: u32), { gl::glHint(target, mode) });
shim!(gl_shim_glLoadIdentity, rs_gl_trace_glLoadIdentity, (), { gl::glLoadIdentity() });
shim!(gl_shim_glMatrixMode, rs_gl_trace_glMatrixMode, (mode: u32), { gl::glMatrixMode(mode) });
shim!(gl_shim_glOrtho, rs_gl_trace_glOrtho, (l: f64, r: f64, b: f64, t: f64, n: f64, f: f64), {
    gl::glOrtho(l, r, b, t, n, f)
});
shim!(gl_shim_glPixelStorei, rs_gl_trace_glPixelStorei, (pname: u32, param: i32), {
    gl::glPixelStorei(pname, param)
});
shim!(gl_shim_glPushMatrix, rs_gl_trace_glPushMatrix, (), { gl::glPushMatrix() });
shim!(gl_shim_glReadBuffer, rs_gl_trace_glReadBuffer, (mode: u32), { gl::glReadBuffer(mode) });
shim!(gl_shim_glReadPixels, rs_gl_trace_glReadPixels,
    (x: i32, y: i32, w: i32, h: i32, format: u32, type_: u32, pixels: *mut c_void), {
    modern_gl_read_pixels(x, y, w, h, format, type_, pixels);
});
shim!(gl_shim_glRecti, rs_gl_trace_glRecti, (x1: i32, y1: i32, x2: i32, y2: i32), {
    gl::glRecti(x1, y1, x2, y2)
});
shim!(gl_shim_glTexCoordPointer, rs_gl_trace_glTexCoordPointer,
    (size: i32, type_: u32, stride: i32, p: *const c_void), { gl::glTexCoordPointer(size, type_, stride, p) });
shim!(gl_shim_glTexEnvi, rs_gl_trace_glTexEnvi, (target: u32, pname: u32, param: i32), {
    gl::glTexEnvi(target, pname, param)
});
shim!(gl_shim_glTexImage2D, rs_gl_trace_glTexImage2D,
    (target: u32, level: i32, internal: i32, w: i32, h: i32, border: i32, format: u32, type_: u32, pixels: *const c_void), {
    gl::glTexImage2D(target, level, internal, w, h, border, format, type_, pixels)
});
shim!(gl_shim_glTexParameteri, rs_gl_trace_glTexParameteri, (target: u32, pname: u32, param: i32), {
    gl::glTexParameteri(target, pname, param)
});
shim!(gl_shim_glTexSubImage2D, rs_gl_trace_glTexSubImage2D,
    (target: u32, level: i32, x: i32, y: i32, w: i32, h: i32, format: u32, type_: u32, pixels: *const c_void), {
    gl::glTexSubImage2D(target, level, x, y, w, h, format, type_, pixels)
});
shim!(gl_shim_glVertex2i, rs_gl_trace_glVertex2i, (x: i32, y: i32), { gl::glVertex2i(x, y) });
shim!(gl_shim_glVertex3f, rs_gl_trace_glVertex3f, (x: f32, y: f32, z: f32), { gl::glVertex3f(x, y, z) });
shim!(gl_shim_glVertexPointer, rs_gl_trace_glVertexPointer,
    (size: i32, type_: u32, stride: i32, p: *const c_void), { gl::glVertexPointer(size, type_, stride, p) });
shim!(gl_shim_glViewport, rs_gl_trace_glViewport, (x: i32, y: i32, w: i32, h: i32), {
    modern_gl_viewport(x, y, w, h)
});
shim!(gl_shim_gl_active_texture_arb, rs_gl_trace_gl_active_texture_arb, (unit: u32), {
    // a NULL pointer faults here as in the C++ (gl_init_multitexture leaves it NULL only without the extension, and then the
    // back end never calls it)
    let f: unsafe extern "system" fn(u32) = core::mem::transmute(gl_active_texture_arb);
    f(unit)
});
shim!(gl_shim_gl_client_active_texture_arb, rs_gl_trace_gl_client_active_texture_arb,
    (unit: u32), {
    let f: unsafe extern "system" fn(u32) = core::mem::transmute(gl_client_active_texture_arb);
    f(unit)
});

/// `glGetString`: the record before the call (a replay's answer from it), the answer noted after it.
#[no_mangle]
pub unsafe extern "C" fn gl_shim_glGetString(name: u32) -> *const u8 {
    if trace_on() {
        crate::gl_trace::rs_gl_trace_glGetString(name);
    }
    let s = gl::glGetString(name) as *const u8;
    s
}

// ---- gr_opengl_set_pixel_format (0x54f680) -----------------------------------------------------------------------------
/// `int gr_opengl_set_pixel_format(HDC hdc)`: 1 on success. `ChoosePixelFormat` is the host's (`[Display] Antialiasing`).
#[export_name = "_Z26gr_opengl_set_pixel_formatP5HDC__"]
pub unsafe extern "C" fn gr_opengl_set_pixel_format(hdc: HDC) -> c_int {
    let pfd = pixel_format_request();
    gl_pixel_format = modern_choose_pixel_format(hdc, &pfd);
    if gl_pixel_format == 0 {
        return 0;
    }
    (gl::SetPixelFormat(hdc, gl_pixel_format, &pfd) != 0) as c_int
}

