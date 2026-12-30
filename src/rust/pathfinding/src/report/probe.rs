//! The child of `-report-try opengl|vulkan`: starts one renderer in a window nobody sees, writes what it offers into the child's log, and ends.
use super::child::ANSWER;
use crate::host_display::host;
use alloc::format;
use alloc::string::String;
use core::ffi::{c_char, c_void, CStr};
use core::mem::zeroed;
use core::ptr::{null, null_mut};
use windows_sys::Win32::Graphics::Gdi::{GetDC, HDC};
use windows_sys::Win32::Graphics::OpenGL::{
    glGetIntegerv, glGetString, wglCreateContext, wglMakeCurrent, ChoosePixelFormat, DescribePixelFormat, SetPixelFormat, GL_EXTENSIONS, GL_MAX_TEXTURE_SIZE, GL_RENDERER, GL_VENDOR,
    GL_VERSION, PFD_DOUBLEBUFFER, PFD_DRAW_TO_WINDOW, PFD_GENERIC_ACCELERATED, PFD_GENERIC_FORMAT, PFD_SUPPORT_OPENGL, PIXELFORMATDESCRIPTOR,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExA, WS_POPUP};

const GL_MAX_TEXTURE_UNITS_ARB: u32 = 0x84E2;
const GL_MAX_ANISOTROPY: u32 = 0x84FF;

pub fn answer(text: &str) {
    host::log_msg(format!("{ANSWER}{text}").as_bytes());
}

/// The exit code: 0 it starts, 1 it does not.
pub unsafe fn run(renderer: &[u8]) -> i32 {
    host::paths();
    let w = CreateWindowExA(0, c"STATIC".as_ptr().cast(), c"Summoner".as_ptr().cast(), WS_POPUP, 0, 0, 64, 64, null_mut(), null_mut(), GetModuleHandleA(null()), null());
    if w.is_null() {
        answer("No window could be made for the test.");
        return 1;
    }
    if renderer.eq_ignore_ascii_case(b"vulkan") { vulkan(w) } else { opengl(GetDC(w)) }
}

unsafe fn vulkan(w: *mut c_void) -> i32 {
    // the lines about the cards and the driver are the renderer's own; they go into the report as they are
    host::ANSWERS = true;
    let ok = crate::host_vk_device::device::probe(w);
    host::ANSWERS = false;
    answer(if ok { "Starts." } else { "DOES NOT START: the game uses OpenGL instead. A newer driver for the graphics card may bring Vulkan 1.3." });
    !ok as i32
}

unsafe fn text(name: u32) -> String {
    let p = glGetString(name);
    if p.is_null() { "?".into() } else { CStr::from_ptr(p as *const c_char).to_string_lossy().into_owned() }
}

unsafe fn opengl(dc: HDC) -> i32 {
    let mut f: PIXELFORMATDESCRIPTOR = zeroed();
    f.nSize = 40;
    f.nVersion = 1;
    f.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER;
    f.cColorBits = 32;
    f.cDepthBits = 24;
    let n = ChoosePixelFormat(dc, &f);
    if n == 0 || SetPixelFormat(dc, n, &f) == 0 {
        answer("DOES NOT START: Windows has no picture format for it.");
        return 1;
    }
    DescribePixelFormat(dc, n, 40, &mut f);
    let c = wglCreateContext(dc);
    if c.is_null() || wglMakeCurrent(dc, c) == 0 {
        answer("DOES NOT START: the driver refused.");
        return 1;
    }
    let extensions = text(GL_EXTENSIONS);
    let has = |n: &str| extensions.split(' ').any(|e| e == n);
    let get = |n: u32| {
        let mut v = 0;
        glGetIntegerv(n, &mut v);
        v
    };
    let plain = f.dwFlags & PFD_GENERIC_FORMAT != 0 && f.dwFlags & PFD_GENERIC_ACCELERATED == 0;
    let enough = has("GL_ARB_multitexture") && get(GL_MAX_TEXTURE_UNITS_ARB) >= 2;
    answer(match (enough, plain) {
        (true, false) => "Starts.",
        (true, true) => "Starts, without help from the graphics card: very slow. Install the driver of the graphics card.",
        _ => "NOT ENOUGH FOR THE GAME: it draws one texture at a time. Install the driver of the graphics card.",
    });
    answer(&format!("Drawn by {}, {}, OpenGL {}", text(GL_RENDERER), text(GL_VENDOR), text(GL_VERSION)));
    let filter = if has("GL_EXT_texture_filter_anisotropic") { get(GL_MAX_ANISOTROPY) } else { 0 };
    answer(&format!("Textures up to {} pixels, anisotropic filter up to {filter}, multisampling {}", get(GL_MAX_TEXTURE_SIZE), if has("GL_ARB_multisample") { "yes" } else { "no" }));
    !enough as i32
}
