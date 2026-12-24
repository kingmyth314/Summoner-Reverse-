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

}
