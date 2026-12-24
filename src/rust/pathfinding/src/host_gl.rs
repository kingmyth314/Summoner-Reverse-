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
//! `[Debug] RustGlFault=1..3` (test only; the Rust host only, so the trace never sees them): 1 the blend function's
//! `GL_ONE_MINUS_SRC_ALPHA` destination factor passed as `GL_ONE`; 2 `GL_TEXTURE_ENV_MODE` `GL_MODULATE` passed as
//! `GL_REPLACE`; 3 `GL_TEXTURE_MAG_FILTER` `GL_LINEAR` passed as `GL_NEAREST`.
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
use pure::{fault_blend, fault_tex_env, fault_tex_param, pixel_format_request};

// ---- the C++ ------------------------------------------------------------------------------------------------------------
// The C++ record (the C++ GlTrace writer's and the check-mode recorder's); neither is in the `--retire gl_trace` exe.
#[cfg(not(feature = "retired_gl_trace"))]
extern "C" {
    fn gl_shim_rs_fault() -> c_int;
    fn gl_shim_post_glReadPixels(w: i32, h: i32, format: u32, type_: u32, pixels: *mut c_void);
    fn gl_shim_post_glGetIntegerv(pname: u32, params: *mut i32);
    fn gl_shim_pre_glGetString(name: u32, answer: *mut *const u8) -> c_int;
    fn gl_shim_post_glGetString(s: *const u8);
    /// modern/gl_shims.cpp: the game's glClear calls so far (modern/pix_trace.cpp and the Rust PixTrace read it).
    static mut gl_shim_clears: u32;
    fn cpp_gl_trace_frame();
}
#[cfg(feature = "retired_gl_trace")]
#[no_mangle]
pub static mut gl_shim_clears: u32 = 0;
#[cfg(feature = "retired_gl_trace")]
unsafe fn gl_shim_rs_fault() -> c_int {
    use crate::host_api as api;
    if api::host() != 0 { api::ini_int(c"Debug".as_ptr(), c"RustGlFault".as_ptr(), 0) } else { 0 }
}
extern "C" {
    /// vsdk/gr_opengl.cpp's (or the data group's) two pointers, set by gl_init_multitexture from wglGetProcAddress.
    static mut gl_active_texture_arb: *const c_void;
    static mut gl_client_active_texture_arb: *const c_void;
    /// vsdk/gr_opengl.cpp (0x2f13358).
    static mut gl_pixel_format: i32;

    // modern/display.cpp, by their C++ symbols (the display lane keeps them).
    #[link_name = "_Z18modern_gl_viewportiiii"]
    fn modern_gl_viewport(x: c_int, y: c_int, w: c_int, h: c_int);
    #[link_name = "_Z21modern_gl_read_pixelsiiiijjPv"]
    fn modern_gl_read_pixels(x: c_int, y: c_int, w: c_int, h: c_int, format: u32, type_: u32, data: *mut c_void);
}
extern "system" {
    #[link_name = "_Z26modern_choose_pixel_formatP5HDC__PK24tagPIXELFORMATDESCRIPTOR"]
    fn modern_choose_pixel_format(dc: HDC, pfd: *const gl::PIXELFORMATDESCRIPTOR) -> c_int;
}
#[cfg(not(feature = "retired_host_gl"))]
extern "C" {
    fn cpp_gl_shim_glGetString(name: u32) -> *const u8;
    #[link_name = "_Z30cpp_gr_opengl_set_pixel_formatP5HDC__"]
    fn cpp_gr_opengl_set_pixel_format(hdc: HDC) -> c_int;
}

// ---- the switches ---------------------------------------------------------------------------------------------------------
/// -1 not read yet; else `[Debug] RustHost` (read once: host.cpp reads the key once at start-up, before any OpenGL call).
static HOST: AtomicI32 = AtomicI32::new(-1);
static FAULT: AtomicI32 = AtomicI32::new(-1);

/// The Rust host (1) or the C++ shims (0). The rehearsal has no C++ shims: always 1.
#[inline(always)]
fn rust_host() -> bool {
    #[cfg(feature = "retired_host_gl")]
    {
        true
    }
    #[cfg(not(feature = "retired_host_gl"))]
    {
        let h = HOST.load(Ordering::Relaxed);
        if h >= 0 {
            return h != 0;
        }
        let h = if crate::glue::rust_host() != 0 { 1 } else { 0 };
        HOST.store(h, Ordering::Relaxed);
        h != 0
    }
}

// ---- the Rust GlTrace writer's entry (round 15, harness; src/rust/notes/harness_r15.md) -------------------------------------
/// Whether the Rust writer logs. In the `--retire gl_trace` build the first call opens its file; else the C++ record before each
/// call (or cpp_gl_trace_frame) has done so in gls_init, by `[Debug] RustTraces`.
#[inline]
unsafe fn trace_on() -> bool {
    #[cfg(feature = "retired_gl_trace")]
    {
        static STARTED: AtomicI32 = AtomicI32::new(0);
        if STARTED.load(Ordering::Relaxed) == 0 {
            STARTED.store(1, Ordering::Relaxed);
            crate::gl_trace::rs_gl_trace_init(0);
        }
    }
    crate::gl_trace::on()
}

/// `[Debug] RustHarnessFault=6` (test only): glBindTexture is not given to the Rust writer.
#[inline(always)]
fn left_out(_name: &str) -> bool {
    #[cfg(feature = "repro_host")]
    if _name == "gl_shim_glBindTexture" {
        return crate::repro_host::fault() == 6;
    }
    false
}

/// `gl_trace_frame`, once per game frame: the C++ writer's line, then the Rust's.
#[no_mangle]
pub unsafe extern "C" fn gl_trace_frame() {
    #[cfg(not(feature = "retired_gl_trace"))]
    cpp_gl_trace_frame();
    if trace_on() {
        crate::gl_trace::rs_gl_trace_frame();
    }
}

#[inline]
fn fault() -> i32 {
    let f = FAULT.load(Ordering::Relaxed);
    if f >= 0 {
        return f;
    }
    let f = unsafe { gl_shim_rs_fault() }.max(0);
    FAULT.store(f, Ordering::Relaxed);
    f
}

// ---- the 47 shims -----------------------------------------------------------------------------------------------------
// shim!(public, cpp, pre, rec, (params), body): RustHost=0 calls cpp (the C++ shim whole); 1 the C++ record (pre; 0 back: a
// replay, nothing more), the Rust writer's (rec), then body.
macro_rules! shim {
    ($name:ident, $cpp:ident, $pre:ident, $rec:ident, ($($p:ident : $t:ty),*), $body:block) => {
        #[cfg(not(feature = "retired_host_gl"))]
        extern "C" {
            fn $cpp($($p: $t),*);
        }
        #[cfg(not(feature = "retired_gl_trace"))]
        extern "C" {
            fn $pre($($p: $t),*) -> c_int;
        }
        #[no_mangle]
        pub unsafe extern "C" fn $name($($p: $t),*) {
            #[cfg(not(feature = "retired_host_gl"))]
            if !rust_host() {
                return $cpp($($p),*);
            }
            #[cfg(not(feature = "retired_gl_trace"))]
            if $pre($($p),*) == 0 {
                return;
            }
            if trace_on() && !left_out(stringify!($name)) {
                crate::gl_trace::$rec($($p),*);
            }
            $body
        }
    };
}

shim!(gl_shim_glAlphaFunc, cpp_gl_shim_glAlphaFunc, gl_shim_pre_glAlphaFunc, rs_gl_trace_glAlphaFunc, (func: u32, r: f32), { gl::glAlphaFunc(func, r) });
shim!(gl_shim_glArrayElement, cpp_gl_shim_glArrayElement, gl_shim_pre_glArrayElement, rs_gl_trace_glArrayElement, (i: i32), { gl::glArrayElement(i) });
shim!(gl_shim_glBegin, cpp_gl_shim_glBegin, gl_shim_pre_glBegin, rs_gl_trace_glBegin, (mode: u32), { gl::glBegin(mode) });
shim!(gl_shim_glBindTexture, cpp_gl_shim_glBindTexture, gl_shim_pre_glBindTexture, rs_gl_trace_glBindTexture, (target: u32, texture: u32), {
    gl::glBindTexture(target, texture)
});
shim!(gl_shim_glBlendFunc, cpp_gl_shim_glBlendFunc, gl_shim_pre_glBlendFunc, rs_gl_trace_glBlendFunc, (sfactor: u32, dfactor: u32), {
    let (s, d) = fault_blend(fault(), sfactor, dfactor);
    gl::glBlendFunc(s, d)
});
shim!(gl_shim_glClear, cpp_gl_shim_glClear, gl_shim_pre_glClear, rs_gl_trace_glClear, (mask: u32), {
    gl_shim_clears = gl_shim_clears.wrapping_add(1);
    gl::glClear(mask)
});
shim!(gl_shim_glClearDepth, cpp_gl_shim_glClearDepth, gl_shim_pre_glClearDepth, rs_gl_trace_glClearDepth, (depth: f64), { gl::glClearDepth(depth) });
shim!(gl_shim_glColor4ub, cpp_gl_shim_glColor4ub, gl_shim_pre_glColor4ub, rs_gl_trace_glColor4ub, (r: u8, g: u8, b: u8, a: u8), {
    gl::glColor4ub(r, g, b, a)
});
shim!(gl_shim_glColor4ubv, cpp_gl_shim_glColor4ubv, gl_shim_pre_glColor4ubv, rs_gl_trace_glColor4ubv, (v: *const u8), { gl::glColor4ubv(v) });
shim!(gl_shim_glColorPointer, cpp_gl_shim_glColorPointer, gl_shim_pre_glColorPointer, rs_gl_trace_glColorPointer,
    (size: i32, type_: u32, stride: i32, p: *const c_void), { gl::glColorPointer(size, type_, stride, p) });
shim!(gl_shim_glCullFace, cpp_gl_shim_glCullFace, gl_shim_pre_glCullFace, rs_gl_trace_glCullFace, (mode: u32), { gl::glCullFace(mode) });
shim!(gl_shim_glDeleteTextures, cpp_gl_shim_glDeleteTextures, gl_shim_pre_glDeleteTextures, rs_gl_trace_glDeleteTextures, (n: i32, textures: *const u32), {
    gl::glDeleteTextures(n, textures)
});
shim!(gl_shim_glDepthFunc, cpp_gl_shim_glDepthFunc, gl_shim_pre_glDepthFunc, rs_gl_trace_glDepthFunc, (func: u32), { gl::glDepthFunc(func) });
shim!(gl_shim_glDepthMask, cpp_gl_shim_glDepthMask, gl_shim_pre_glDepthMask, rs_gl_trace_glDepthMask, (flag: u8), { gl::glDepthMask(flag) });
shim!(gl_shim_glDepthRange, cpp_gl_shim_glDepthRange, gl_shim_pre_glDepthRange, rs_gl_trace_glDepthRange, (z_near: f64, z_far: f64), {
    gl::glDepthRange(z_near, z_far)
});
shim!(gl_shim_glDisable, cpp_gl_shim_glDisable, gl_shim_pre_glDisable, rs_gl_trace_glDisable, (cap: u32), { gl::glDisable(cap) });
shim!(gl_shim_glDisableClientState, cpp_gl_shim_glDisableClientState, gl_shim_pre_glDisableClientState, rs_gl_trace_glDisableClientState, (array: u32), {
    gl::glDisableClientState(array)
});
shim!(gl_shim_glDrawArrays, cpp_gl_shim_glDrawArrays, gl_shim_pre_glDrawArrays, rs_gl_trace_glDrawArrays, (mode: u32, first: i32, count: i32), {
    gl::glDrawArrays(mode, first, count)
});
shim!(gl_shim_glDrawElements, cpp_gl_shim_glDrawElements, gl_shim_pre_glDrawElements, rs_gl_trace_glDrawElements,
    (mode: u32, count: i32, type_: u32, indices: *const c_void), { gl::glDrawElements(mode, count, type_, indices) });
shim!(gl_shim_glEnable, cpp_gl_shim_glEnable, gl_shim_pre_glEnable, rs_gl_trace_glEnable, (cap: u32), { gl::glEnable(cap) });
shim!(gl_shim_glEnableClientState, cpp_gl_shim_glEnableClientState, gl_shim_pre_glEnableClientState, rs_gl_trace_glEnableClientState, (array: u32), {
    gl::glEnableClientState(array)
});
shim!(gl_shim_glEnd, cpp_gl_shim_glEnd, gl_shim_pre_glEnd, rs_gl_trace_glEnd, (), { gl::glEnd() });
shim!(gl_shim_glFinish, cpp_gl_shim_glFinish, gl_shim_pre_glFinish, rs_gl_trace_glFinish, (), { gl::glFinish() });
shim!(gl_shim_glFogf, cpp_gl_shim_glFogf, gl_shim_pre_glFogf, rs_gl_trace_glFogf, (pname: u32, param: f32), { gl::glFogf(pname, param) });
shim!(gl_shim_glFogfv, cpp_gl_shim_glFogfv, gl_shim_pre_glFogfv, rs_gl_trace_glFogfv, (pname: u32, params: *const f32), { gl::glFogfv(pname, params) });
shim!(gl_shim_glFogi, cpp_gl_shim_glFogi, gl_shim_pre_glFogi, rs_gl_trace_glFogi, (pname: u32, param: i32), { gl::glFogi(pname, param) });
shim!(gl_shim_glGetIntegerv, cpp_gl_shim_glGetIntegerv, gl_shim_pre_glGetIntegerv, rs_gl_trace_glGetIntegerv, (pname: u32, params: *mut i32), {
    gl::glGetIntegerv(pname, params);
    #[cfg(not(feature = "retired_gl_trace"))]
    gl_shim_post_glGetIntegerv(pname, params);
});
shim!(gl_shim_glHint, cpp_gl_shim_glHint, gl_shim_pre_glHint, rs_gl_trace_glHint, (target: u32, mode: u32), { gl::glHint(target, mode) });
shim!(gl_shim_glLoadIdentity, cpp_gl_shim_glLoadIdentity, gl_shim_pre_glLoadIdentity, rs_gl_trace_glLoadIdentity, (), { gl::glLoadIdentity() });
shim!(gl_shim_glMatrixMode, cpp_gl_shim_glMatrixMode, gl_shim_pre_glMatrixMode, rs_gl_trace_glMatrixMode, (mode: u32), { gl::glMatrixMode(mode) });
shim!(gl_shim_glOrtho, cpp_gl_shim_glOrtho, gl_shim_pre_glOrtho, rs_gl_trace_glOrtho, (l: f64, r: f64, b: f64, t: f64, n: f64, f: f64), {
    gl::glOrtho(l, r, b, t, n, f)
});
shim!(gl_shim_glPixelStorei, cpp_gl_shim_glPixelStorei, gl_shim_pre_glPixelStorei, rs_gl_trace_glPixelStorei, (pname: u32, param: i32), {
    gl::glPixelStorei(pname, param)
});
shim!(gl_shim_glPushMatrix, cpp_gl_shim_glPushMatrix, gl_shim_pre_glPushMatrix, rs_gl_trace_glPushMatrix, (), { gl::glPushMatrix() });
shim!(gl_shim_glReadBuffer, cpp_gl_shim_glReadBuffer, gl_shim_pre_glReadBuffer, rs_gl_trace_glReadBuffer, (mode: u32), { gl::glReadBuffer(mode) });
shim!(gl_shim_glReadPixels, cpp_gl_shim_glReadPixels, gl_shim_pre_glReadPixels, rs_gl_trace_glReadPixels,
    (x: i32, y: i32, w: i32, h: i32, format: u32, type_: u32, pixels: *mut c_void), {
    modern_gl_read_pixels(x, y, w, h, format, type_, pixels);
    #[cfg(not(feature = "retired_gl_trace"))]
    gl_shim_post_glReadPixels(w, h, format, type_, pixels);
});
shim!(gl_shim_glRecti, cpp_gl_shim_glRecti, gl_shim_pre_glRecti, rs_gl_trace_glRecti, (x1: i32, y1: i32, x2: i32, y2: i32), {
    gl::glRecti(x1, y1, x2, y2)
});
shim!(gl_shim_glTexCoordPointer, cpp_gl_shim_glTexCoordPointer, gl_shim_pre_glTexCoordPointer, rs_gl_trace_glTexCoordPointer,
    (size: i32, type_: u32, stride: i32, p: *const c_void), { gl::glTexCoordPointer(size, type_, stride, p) });
shim!(gl_shim_glTexEnvi, cpp_gl_shim_glTexEnvi, gl_shim_pre_glTexEnvi, rs_gl_trace_glTexEnvi, (target: u32, pname: u32, param: i32), {
    gl::glTexEnvi(target, pname, fault_tex_env(fault(), pname, param))
});
shim!(gl_shim_glTexImage2D, cpp_gl_shim_glTexImage2D, gl_shim_pre_glTexImage2D, rs_gl_trace_glTexImage2D,
    (target: u32, level: i32, internal: i32, w: i32, h: i32, border: i32, format: u32, type_: u32, pixels: *const c_void), {
    gl::glTexImage2D(target, level, internal, w, h, border, format, type_, pixels)
});
shim!(gl_shim_glTexParameteri, cpp_gl_shim_glTexParameteri, gl_shim_pre_glTexParameteri, rs_gl_trace_glTexParameteri, (target: u32, pname: u32, param: i32), {
    gl::glTexParameteri(target, pname, fault_tex_param(fault(), pname, param))
});
shim!(gl_shim_glTexSubImage2D, cpp_gl_shim_glTexSubImage2D, gl_shim_pre_glTexSubImage2D, rs_gl_trace_glTexSubImage2D,
    (target: u32, level: i32, x: i32, y: i32, w: i32, h: i32, format: u32, type_: u32, pixels: *const c_void), {
    gl::glTexSubImage2D(target, level, x, y, w, h, format, type_, pixels)
});
shim!(gl_shim_glVertex2i, cpp_gl_shim_glVertex2i, gl_shim_pre_glVertex2i, rs_gl_trace_glVertex2i, (x: i32, y: i32), { gl::glVertex2i(x, y) });
shim!(gl_shim_glVertex3f, cpp_gl_shim_glVertex3f, gl_shim_pre_glVertex3f, rs_gl_trace_glVertex3f, (x: f32, y: f32, z: f32), { gl::glVertex3f(x, y, z) });
shim!(gl_shim_glVertexPointer, cpp_gl_shim_glVertexPointer, gl_shim_pre_glVertexPointer, rs_gl_trace_glVertexPointer,
    (size: i32, type_: u32, stride: i32, p: *const c_void), { gl::glVertexPointer(size, type_, stride, p) });
shim!(gl_shim_glViewport, cpp_gl_shim_glViewport, gl_shim_pre_glViewport, rs_gl_trace_glViewport, (x: i32, y: i32, w: i32, h: i32), {
    modern_gl_viewport(x, y, w, h)
});
shim!(gl_shim_gl_active_texture_arb, cpp_gl_shim_gl_active_texture_arb, gl_shim_pre_gl_active_texture_arb, rs_gl_trace_gl_active_texture_arb, (unit: u32), {
    // a NULL pointer faults here as in the C++ (gl_init_multitexture leaves it NULL only without the extension, and then the
    // back end never calls it)
    let f: unsafe extern "system" fn(u32) = core::mem::transmute(gl_active_texture_arb);
    f(unit)
});
shim!(gl_shim_gl_client_active_texture_arb, cpp_gl_shim_gl_client_active_texture_arb, gl_shim_pre_gl_client_active_texture_arb, rs_gl_trace_gl_client_active_texture_arb,
    (unit: u32), {
    let f: unsafe extern "system" fn(u32) = core::mem::transmute(gl_client_active_texture_arb);
    f(unit)
});

/// `glGetString`: the record before the call (a replay's answer from it), the answer noted after it.
#[no_mangle]
pub unsafe extern "C" fn gl_shim_glGetString(name: u32) -> *const u8 {
    #[cfg(not(feature = "retired_host_gl"))]
    if !rust_host() {
        return cpp_gl_shim_glGetString(name);
    }
    #[cfg(not(feature = "retired_gl_trace"))]
    {
        let mut answer: *const u8 = core::ptr::null();
        if gl_shim_pre_glGetString(name, &mut answer) == 0 {
            return answer;
        }
    }
    if trace_on() {
        crate::gl_trace::rs_gl_trace_glGetString(name);
    }
    let s = gl::glGetString(name) as *const u8;
    #[cfg(not(feature = "retired_gl_trace"))]
    gl_shim_post_glGetString(s);
    s
}

// ---- gr_opengl_set_pixel_format (0x54f680) -----------------------------------------------------------------------------
/// `int gr_opengl_set_pixel_format(HDC hdc)`: 1 on success. `ChoosePixelFormat` is the host's (`[Display] Antialiasing`).
#[export_name = "_Z26gr_opengl_set_pixel_formatP5HDC__"]
pub unsafe extern "C" fn gr_opengl_set_pixel_format(hdc: HDC) -> c_int {
    #[cfg(not(feature = "retired_host_gl"))]
    if !rust_host() {
        return cpp_gr_opengl_set_pixel_format(hdc);
    }
    let pfd = pixel_format_request();
    gl_pixel_format = modern_choose_pixel_format(hdc, &pfd);
    if gl_pixel_format == 0 {
        return 0;
    }
    (gl::SetPixelFormat(hdc, gl_pixel_format, &pfd) != 0) as c_int
}

