//! host_display's calls out: Win32 and OpenGL 1.1 (declared here with the C prototypes the C++ host calls; the structures that
//! windows-sys has are taken from it), the C runtime, and the glue's `dh_*` shims (src/decomp/modern/rust_host_display.cpp: the
//! game's data with C++ names, the other lanes' public C++ functions, the host trace).
#![allow(dead_code, clippy::upper_case_acronyms)]

use core::ffi::{c_char, c_int, c_void};
pub use windows_sys::Win32::Foundation::{POINT, RECT};
pub use windows_sys::Win32::Graphics::Gdi::DEVMODEA;
pub use windows_sys::Win32::UI::WindowsAndMessaging::WINDOWPLACEMENT;
pub use windows_sys::Win32::Graphics::OpenGL::PIXELFORMATDESCRIPTOR;
pub use windows_sys::Win32::Foundation::SYSTEMTIME;

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HGLRC = *mut c_void;
pub type HANDLE = *mut c_void;
pub type BOOL = i32;
pub type WndProc = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

#[repr(C)]
pub struct WNDCLASSA {
    pub style: u32,
    pub lpfn_wnd_proc: Option<WndProc>,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: *mut c_void,
    pub h_icon: *mut c_void,
    pub h_cursor: *mut c_void,
    pub hbr_background: *mut c_void,
    pub lpsz_menu_name: *const c_char,
    pub lpsz_class_name: *const c_char,
}
const _: () = assert!(core::mem::size_of::<WNDCLASSA>() == 72);
const _: () = assert!(core::mem::size_of::<DEVMODEA>() == 156);
const _: () = assert!(core::mem::size_of::<PIXELFORMATDESCRIPTOR>() == 40);

pub const MAX_PATH: usize = 260;
pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
pub const FILE_APPEND_DATA: u32 = 4;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const FILE_SHARE_READ: u32 = 1;
pub const FILE_SHARE_WRITE: u32 = 2;
pub const OPEN_ALWAYS: u32 = 4;
pub const CREATE_ALWAYS: u32 = 2;
pub const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;

pub const ENUM_CURRENT_SETTINGS: u32 = 0xFFFF_FFFF;
pub const CDS_FULLSCREEN: u32 = 4;
pub const CDS_TEST: u32 = 2;
pub const DISP_CHANGE_SUCCESSFUL: i32 = 0;
pub const DM_PELSWIDTH: u32 = 0x0008_0000;
pub const DM_PELSHEIGHT: u32 = 0x0010_0000;
pub const DM_DISPLAYFREQUENCY: u32 = 0x0040_0000;

pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SPI_GETWORKAREA: u32 = 0x30;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_MINIMIZE: u32 = 0x2000_0000;
pub const GWL_STYLE: i32 = -16;
pub const GWL_EXSTYLE: i32 = -20;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOWMINNOACTIVE: i32 = 7;
pub const SW_RESTORE: i32 = 9;
pub const HWND_TOP: HWND = core::ptr::null_mut();
pub const HWND_BOTTOM: HWND = 1 as HWND;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_NOOWNERZORDER: u32 = 0x0200;
pub const SWP_FRAMECHANGED: u32 = 0x0020;
pub const SWP_SHOWWINDOW: u32 = 0x0040;

pub const PFD_DOUBLEBUFFER: u32 = 1;
pub const PFD_DRAW_TO_WINDOW: u32 = 4;
pub const PFD_SUPPORT_OPENGL: u32 = 0x20;
pub const PFD_TYPE_RGBA: u8 = 0;

pub const FW_BOLD: i32 = 700;
pub const ANSI_CHARSET: u32 = 0;
pub const OUT_DEFAULT_PRECIS: u32 = 0;
pub const CLIP_DEFAULT_PRECIS: u32 = 0;
pub const ANTIALIASED_QUALITY: u32 = 4;
pub const DEFAULT_PITCH: u32 = 0;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleFileNameA(m: *mut c_void, out: *mut c_char, n: u32) -> u32;
    pub fn GetModuleHandleA(name: *const c_char) -> *mut c_void;
    pub fn GetProcAddress(m: *mut c_void, name: *const c_char) -> *mut c_void;
    pub fn GetLocalTime(t: *mut SYSTEMTIME);
    pub fn CreateFileA(name: *const c_char, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32, tmpl: HANDLE) -> HANDLE;
    pub fn WriteFile(f: HANDLE, p: *const c_void, n: u32, written: *mut u32, ov: *mut c_void) -> BOOL;
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn DeleteFileA(name: *const c_char) -> BOOL;
    pub fn CreateDirectoryA(name: *const c_char, sa: *mut c_void) -> BOOL;
    pub fn GetPrivateProfileIntA(sec: *const c_char, key: *const c_char, def: i32, file: *const c_char) -> u32;
    pub fn GetPrivateProfileStringA(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, n: u32, file: *const c_char) -> u32;
    pub fn lstrcpynA(dst: *mut u8, src: *const u8, n: i32) -> *mut u8;
    pub fn lstrcmpiA(a: *const c_char, b: *const c_char) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub fn GetClientRect(w: HWND, r: *mut RECT) -> BOOL;
    pub fn GetWindowRect(w: HWND, r: *mut RECT) -> BOOL;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn SystemParametersInfoA(action: u32, p: u32, pv: *mut c_void, win_ini: u32) -> BOOL;
    pub fn AdjustWindowRect(r: *mut RECT, style: u32, menu: BOOL) -> BOOL;
    pub fn SetRect(r: *mut RECT, l: i32, t: i32, rr: i32, b: i32) -> BOOL;
    pub fn ShowWindow(w: HWND, cmd: i32) -> BOOL;
    pub fn SetWindowLongA(w: HWND, i: i32, v: i32) -> i32;
    pub fn GetWindowLongA(w: HWND, i: i32) -> i32;
    pub fn SetWindowPos(w: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> BOOL;
    pub fn SetActiveWindow(w: HWND) -> HWND;
    pub fn SetForegroundWindow(w: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, proc_: Option<unsafe extern "system" fn(HWND, u32, usize, u32)>) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    pub fn IsIconic(w: HWND) -> BOOL;
    pub fn GetWindowPlacement(w: HWND, p: *mut WINDOWPLACEMENT) -> BOOL;
    pub fn SetWindowPlacement(w: HWND, p: *const WINDOWPLACEMENT) -> BOOL;
    pub fn ChangeDisplaySettingsA(dm: *mut DEVMODEA, flags: u32) -> i32;
    pub fn EnumDisplaySettingsA(dev: *const c_char, mode: u32, dm: *mut DEVMODEA) -> BOOL;
    pub fn RegisterClassA(wc: *const WNDCLASSA) -> u16;
    pub fn UnregisterClassA(name: *const c_char, inst: *mut c_void) -> BOOL;
    pub fn CreateWindowExA(ex: u32, cls: *const c_char, name: *const c_char, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND,
                           menu: *mut c_void, inst: *mut c_void, param: *mut c_void) -> HWND;
    pub fn DestroyWindow(w: HWND) -> BOOL;
    pub fn DefWindowProcA(w: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn GetDC(w: HWND) -> HDC;
    pub fn ReleaseDC(w: HWND, dc: HDC) -> i32;
    pub fn ScreenToClient(w: HWND, p: *mut POINT) -> BOOL;
    pub fn ClientToScreen(w: HWND, p: *mut POINT) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn ChoosePixelFormat(dc: HDC, pfd: *const PIXELFORMATDESCRIPTOR) -> i32;
    pub fn SetPixelFormat(dc: HDC, f: i32, pfd: *const PIXELFORMATDESCRIPTOR) -> BOOL;
    pub fn DescribePixelFormat(dc: HDC, f: i32, n: u32, pfd: *mut PIXELFORMATDESCRIPTOR) -> i32;
    pub fn SwapBuffers(dc: HDC) -> BOOL;
    pub fn GetDeviceGammaRamp(dc: HDC, ramp: *mut c_void) -> BOOL;
    pub fn SetDeviceGammaRamp(dc: HDC, ramp: *const c_void) -> BOOL;
    pub fn CreateFontA(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, under: u32, strike: u32, charset: u32,
                       out_prec: u32, clip_prec: u32, quality: u32, pitch: u32, face: *const c_char) -> *mut c_void;
    pub fn SelectObject(dc: HDC, o: *mut c_void) -> *mut c_void;
    pub fn DeleteObject(o: *mut c_void) -> BOOL;
}

#[link(name = "opengl32")]
extern "system" {
    pub fn wglCreateContext(dc: HDC) -> HGLRC;
    pub fn wglDeleteContext(rc: HGLRC) -> BOOL;
    pub fn wglMakeCurrent(dc: HDC, rc: HGLRC) -> BOOL;
    pub fn wglGetCurrentDC() -> HDC;
    pub fn wglGetCurrentContext() -> HGLRC;
    pub fn wglGetProcAddress(name: *const c_char) -> *mut c_void;
    pub fn wglUseFontBitmapsA(dc: HDC, first: u32, count: u32, base: u32) -> BOOL;
    pub fn glViewport(x: i32, y: i32, w: i32, h: i32);
    pub fn glReadPixels(x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32, data: *mut c_void);
    pub fn glGetIntegerv(pname: u32, out: *mut i32);
    pub fn glGetFloatv(pname: u32, out: *mut f32);
    pub fn glPixelStorei(pname: u32, v: i32);
    pub fn glReadBuffer(mode: u32);
    pub fn glScissor(x: i32, y: i32, w: i32, h: i32);
    pub fn glClear(mask: u32);
    pub fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    pub fn glIsEnabled(cap: u32) -> u8;
    pub fn glEnable(cap: u32);
    pub fn glDisable(cap: u32);
    pub fn glPushAttrib(mask: u32);
    pub fn glPopAttrib();
    pub fn glBindTexture(target: u32, tex: u32);
    pub fn glGenTextures(n: i32, out: *mut u32);
    pub fn glTexImage2D(target: u32, level: i32, internal: i32, w: i32, h: i32, border: i32, format: u32, ty: u32, p: *const c_void);
    pub fn glTexParameteri(target: u32, pname: u32, v: i32);
    pub fn glCopyTexSubImage2D(target: u32, level: i32, xo: i32, yo: i32, x: i32, y: i32, w: i32, h: i32);
    pub fn glMatrixMode(mode: u32);
    pub fn glPushMatrix();
    pub fn glPopMatrix();
    pub fn glLoadIdentity();
    pub fn glOrtho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64);
    pub fn glColor4f(r: f32, g: f32, b: f32, a: f32);
    pub fn glBegin(mode: u32);
    pub fn glEnd();
    pub fn glTexCoord2f(s: f32, t: f32);
    pub fn glVertex2f(x: f32, y: f32);
    pub fn glRasterPos2i(x: i32, y: i32);
    pub fn glGenLists(n: i32) -> u32;
    pub fn glListBase(base: u32);
    pub fn glCallLists(n: i32, ty: u32, lists: *const c_void);
}

// GL enums (gl.h; the OpenGL 2.0 ones as gamma.cpp defines them).
pub const GL_RGBA: u32 = 0x1908;
pub const GL_RGB: u32 = 0x1907;
pub const GL_UNSIGNED_BYTE: u32 = 0x1401;
pub const GL_BGR_EXT: u32 = 0x80E0;
pub const GL_PACK_ALIGNMENT: u32 = 0x0D05;
pub const GL_READ_BUFFER: u32 = 0x0C02;
pub const GL_BACK: u32 = 0x0405;
pub const GL_SCISSOR_TEST: u32 = 0x0C11;
pub const GL_COLOR_CLEAR_VALUE: u32 = 0x0C22;
pub const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
pub const GL_ALL_ATTRIB_BITS: u32 = 0x000F_FFFF;
pub const GL_TEXTURE_2D: u32 = 0x0DE1;
pub const GL_TEXTURE_BINDING_2D: u32 = 0x8069;
pub const GL_DEPTH_TEST: u32 = 0x0B71;
pub const GL_BLEND: u32 = 0x0BE2;
pub const GL_ALPHA_TEST: u32 = 0x0BC0;
pub const GL_FOG: u32 = 0x0B60;
pub const GL_LIGHTING: u32 = 0x0B50;
pub const GL_CULL_FACE: u32 = 0x0B44;
pub const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
pub const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
pub const GL_NEAREST: i32 = 0x2600;
pub const GL_TEXTURE_WRAP_S: u32 = 0x2802;
pub const GL_TEXTURE_WRAP_T: u32 = 0x2803;
pub const GL_CLAMP_TO_EDGE: i32 = 0x812F;
pub const GL_MODELVIEW: u32 = 0x1700;
pub const GL_PROJECTION: u32 = 0x1701;
pub const GL_TEXTURE: u32 = 0x1702;
pub const GL_QUADS: u32 = 7;
pub const GL_RGB8_: i32 = 0x8051;
pub const GL_ACTIVE_TEXTURE_: u32 = 0x84E0;
pub const GL_TEXTURE0_: u32 = 0x84C0;
pub const GL_TEXTURE1_: u32 = 0x84C1;
pub const GL_CURRENT_PROGRAM_: u32 = 0x8B8D;
pub const GL_FRAGMENT_SHADER_: u32 = 0x8B30;
pub const GL_COMPILE_STATUS_: u32 = 0x8B81;
pub const GL_LINK_STATUS_: u32 = 0x8B82;

// The C runtime (the same functions the C++ calls).
#[repr(C)]
pub struct File {
    _opaque: [u8; 0],
}
extern "C" {
    pub fn malloc(n: usize) -> *mut c_void;
    pub fn calloc(n: usize, size: usize) -> *mut c_void;
    pub fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    pub fn free(p: *mut c_void);
    pub fn atexit(f: extern "C" fn()) -> c_int;
    pub fn fopen(name: *const c_char, mode: *const c_char) -> *mut File;
    pub fn fread(p: *mut c_void, size: usize, n: usize, f: *mut File) -> usize;
    pub fn fclose(f: *mut File) -> c_int;
    pub fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
}

// The glue (modern/rust_host_display.cpp).
extern "C" {
    pub fn dh_game_w() -> c_int;
    pub fn dh_game_h() -> c_int;
    pub fn dh_state() -> c_int;
    pub fn dh_full_panel() -> c_int;
    pub fn dh_gamma() -> f32;
    pub fn dh_gamma_ramp() -> *const c_int;
    pub fn dh_vk_active() -> c_int;
    pub fn dh_vk_window_active(active: c_int);
    #[link_name = "rs_host_keys_speed_active"] pub fn dh_keys_speed_active() -> f32;
    pub fn dh_keys_speed_badge() -> c_int;
    pub fn dh_host_trace_on() -> c_int;
    /// modern_host_trace("%s", line).
    #[link_name = "rs_host_trace_line"] pub fn dh_host_trace(line: *const c_char);
    #[link_name = "_Z22modern_host_trace_initv"] pub fn dh_host_trace_init();
    #[link_name = "_Z28modern_globals_image_winmainv"] pub fn dh_globals_image_winmain();
    #[link_name = "rs_tb_startup_lists"] pub fn dh_startup_lists_winmain();
    /// [Debug] PixTrace's OpenGL reading, when it wants this frame (modern/pix_trace.cpp).
    pub fn dh_pix_trace_gl(w: c_int, h: c_int);
}

/// A C string literal.
macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}
pub(crate) use cs;

/// strlen of a C string in a buffer (or the buffer's length when it has no NUL).
pub fn clen(b: &[u8]) -> usize {
    b.iter().position(|&c| c == 0).unwrap_or(b.len())
}
/// strlen of a C string.
pub unsafe fn cstrlen(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
