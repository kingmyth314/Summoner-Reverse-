//! host_gl's pure parts (round 14 stage 2, gl2, 2026-12-22; src/rust/notes/gl_host.md): the planted faults of
//! `[Debug] RustGlFault` and the pixel format request of `gr_opengl_set_pixel_format`. No C++ here, so `cargo test` runs them.
use windows_sys::Win32::Graphics::OpenGL as gl;

const GL_ONE: u32 = 1;
const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
const GL_TEXTURE_ENV_MODE: u32 = 0x2200;
const GL_MODULATE: i32 = 0x2100;
const GL_REPLACE: i32 = 0x1E01;
const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
const GL_LINEAR: i32 = 0x2601;
const GL_NEAREST: i32 = 0x2600;

/// The planted faults (forwarding only). Pure, so the unit test sees each mutant.
#[inline]
pub fn fault_blend(f: i32, s: u32, d: u32) -> (u32, u32) {
    if f == 1 && d == GL_ONE_MINUS_SRC_ALPHA {
        (s, GL_ONE)
    } else {
        (s, d)
    }
}
#[inline]
pub fn fault_tex_env(f: i32, pname: u32, param: i32) -> i32 {
    if f == 2 && pname == GL_TEXTURE_ENV_MODE && param == GL_MODULATE {
        GL_REPLACE
    } else {
        param
    }
}
#[inline]
pub fn fault_tex_param(f: i32, pname: u32, param: i32) -> i32 {
    if f == 3 && pname == GL_TEXTURE_MAG_FILTER && param == GL_LINEAR {
        GL_NEAREST
    } else {
        param
    }
}

/// The descriptor the original asks for: double-buffered RGBA, 16-bit colour and depth (the rest zero).
pub fn pixel_format_request() -> gl::PIXELFORMATDESCRIPTOR {
    // SAFETY: a plain C struct of integers; all zero is its memset.
    let mut pfd: gl::PIXELFORMATDESCRIPTOR = unsafe { core::mem::zeroed() };
    pfd.nSize = core::mem::size_of::<gl::PIXELFORMATDESCRIPTOR>() as u16;
    pfd.nVersion = 1;
    pfd.dwFlags = gl::PFD_DRAW_TO_WINDOW | gl::PFD_SUPPORT_OPENGL | gl::PFD_DOUBLEBUFFER;
    pfd.iPixelType = gl::PFD_TYPE_RGBA;
    pfd.cColorBits = 16;
    pfd.cDepthBits = 16;
    pfd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout() {
        // The descriptor is the Win32 one (40 bytes), as the C++ memsets and fills it.
        assert_eq!(core::mem::size_of::<gl::PIXELFORMATDESCRIPTOR>(), 40);
        let p = pixel_format_request();
        assert_eq!((p.nSize, p.nVersion, p.dwFlags, p.iPixelType, p.cColorBits, p.cDepthBits), (40, 1, 0x25, 0, 16, 16));
        assert_eq!((p.cAlphaBits, p.cStencilBits, p.cAccumBits, p.iLayerType, p.dwLayerMask), (0, 0, 0, 0, 0));
    }

    #[test]
    fn faults() {
        // fault 0 passes every argument on; each fault changes only its own call and value.
        for f in 0..4 {
            for &d in &[0u32, 1, 0x0302, 0x0303, 0x0304] {
                let (s2, d2) = fault_blend(f, 0x0302, d);
                assert_eq!(s2, 0x0302);
                assert_eq!(d2, if f == 1 && d == 0x0303 { 1 } else { d });
            }
            for &(pn, pv) in &[(0x2200u32, 0x2100i32), (0x2200, 0x1E01), (0x2201, 0x2100), (0x2800, 0x2601), (0x2801, 0x2601), (0x2800, 0x2600)] {
                assert_eq!(fault_tex_env(f, pn, pv), if f == 2 && pn == 0x2200 && pv == 0x2100 { 0x1E01 } else { pv });
                assert_eq!(fault_tex_param(f, pn, pv), if f == 3 && pn == 0x2800 && pv == 0x2601 { 0x2600 } else { pv });
            }
        }
    }
}
